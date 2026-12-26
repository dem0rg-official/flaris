use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU8, Ordering};

use flaris_core::{
    Cct, DeviceCapabilities, FirmwareSceneMeta, LocalClock, ProtocolKind, Rgb, ScheduleAction,
    ScheduleRule,
};

use crate::zengge_scenes::{find_zengge_scene, ZenggeFirmwareScene, ZENGGE_FIRMWARE_SCENES};
use crate::{DeviceStatusUpdate, LedDevice};

/// `com.zengge.blev2` / `lednetwf_ble` GATT UUIDs.
pub const SERVICE_UUID: &str = "0000ffff-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID: &str = "0000ff01-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_UUID: &str = "0000ff02-0000-1000-8000-00805f9b34fb";

/// `LowerTransportLayer` cmdId constants from `com.zengge.blev2` / `lednetwf_ble`.
pub const CMD_ID_SYSTEM: u8 = 0x0A;
pub const CMD_ID_CONTROL: u8 = 0x0B;

/// Packs Hue (0..359) and Saturation (0..100) into the 2-byte Zengge format:
/// `packed = (hue << 7) | sat` -> `(hs_hi, hs_lo)`.
pub fn pack_hue_saturation(hue_deg: u16, sat_pct: u8) -> (u8, u8) {
    let h = hue_deg % 360;
    let s = sat_pct.min(100) as u16;
    let packed = (h << 7) | s;
    (((packed >> 8) & 0xFF) as u8, (packed & 0xFF) as u8)
}

/// Driver for Zengge BLE v2 (`LEDnetWF`, `IOTWF`, `IOTBT`, Symphony RGBIC `0xAD` / `0x80`).
#[derive(Debug)]
pub struct ZenggeLednetWfDevice {
    seq: AtomicU8,
}

impl Default for ZenggeLednetWfDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl ZenggeLednetWfDevice {
    pub fn new() -> Self {
        Self {
            seq: AtomicU8::new(1),
        }
    }

    fn next_seq(&self) -> u8 {
        self.seq.fetch_add(1, Ordering::Relaxed)
    }

    /// Standard Zengge additive 8-bit checksum (`sum & 0xFF`).
    pub fn checksum(bytes: &[u8]) -> u8 {
        bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
    }

    /// Appends the Zengge payload checksum byte (for `0x71`, `0x31`, `0x3B`, `0x62`, `0xEA`, `0x10`, `0x21`).
    pub fn with_checksum(mut payload: Vec<u8>) -> Vec<u8> {
        let sum = Self::checksum(&payload);
        payload.push(sum);
        payload
    }

    /// Wraps raw bytes (WITHOUT adding a checksum) in the exact 8-byte BLE v2 LowerTransportLayer header:
    /// `[0x00, seq, 0x80, 0x00, len_hi, len_lo, (len + 1), cmd_id, ...raw_payload]`
    pub fn wrap_ble_v2_raw(seq: u8, cmd_id: u8, raw_payload: &[u8]) -> Vec<u8> {
        let len = raw_payload.len() as u16;
        let mut frame = Vec::with_capacity(8 + raw_payload.len());
        frame.push(0x00);
        frame.push(seq);
        frame.push(0x80);
        frame.push(0x00);
        frame.push((len >> 8) as u8);
        frame.push((len & 0xFF) as u8);
        frame.push(((len + 1) & 0xFF) as u8);
        frame.push(cmd_id);
        frame.extend_from_slice(raw_payload);
        frame
    }

    /// Wraps a checksummed payload in the 8-byte BLE v2 header.
    pub fn wrap_ble_v2_cmd(seq: u8, cmd_id: u8, payload: &[u8]) -> Vec<u8> {
        let inner = Self::with_checksum(payload.to_vec());
        Self::wrap_ble_v2_raw(seq, cmd_id, &inner)
    }

    /// Handshake / status request (`0xEA 0x81 0x8A 0x8B` + checksum).
    pub fn packet_handshake(&self) -> Vec<u8> {
        Self::wrap_ble_v2_cmd(self.next_seq(), CMD_ID_SYSTEM, &[0xEA, 0x81, 0x8A, 0x8B])
    }

    /// Power ON (`0x71 0x23 0x0F`) / OFF (`0x71 0x24 0x0F`).
    pub fn packet_power(&self, on: bool) -> Vec<u8> {
        let state = if on { 0x23 } else { 0x24 };
        Self::wrap_ble_v2_cmd(self.next_seq(), CMD_ID_SYSTEM, &[0x71, state, 0x0F])
    }

    /// Power ON/OFF via modern Zengge IOTBT 13-byte `0x3B` command (`cmdId = 0x0B`).
    pub fn packet_power_v2(&self, on: bool) -> Vec<u8> {
        let state = if on { 0x23 } else { 0x24 };
        Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[0x3B, state, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        )
    }

    /// Classic RGB command (`0x31, r, g, b, 0x00, 0x00, 0xF0, 0x0F`, `cmdId = 0x0B`).
    pub fn packet_rgb(&self, rgb: Rgb) -> Vec<u8> {
        Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[0x31, rgb.r, rgb.g, rgb.b, 0x00, 0x00, 0xF0, 0x0F],
        )
    }

    /// Modern Zengge IOTBT / Symphony (`0xAD`) HSV color command (`cmdId = 0x0B`):
    /// `3B A1 <hs_hi> <hs_lo> <V 0-100> 00 00 00 00 00 00 00 <cks>`
    pub fn packet_hsv_v2(&self, rgb: Rgb, brightness: u8) -> Vec<u8> {
        let hsv = rgb.to_hsv();
        let (hs_hi, hs_lo) = pack_hue_saturation(
            hsv.h.round() as u16,
            (hsv.s * 100.0).round().clamp(0.0, 100.0) as u8,
        );
        let v_pct = ((hsv.v * (brightness as f32 / 255.0)) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[0x3B, 0xA1, hs_hi, hs_lo, v_pct, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        )
    }

    /// Dual-white CCT command (`0x31, 0x00, 0x00, 0x00, warm, cool, 0x0F, 0x0F`, `cmdId = 0x0B`).
    pub fn packet_cct(&self, kelvin: u16, brightness: u8) -> Vec<u8> {
        let (warm, cool) = Cct::new(kelvin, brightness).to_warm_cool();
        Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[0x31, 0x00, 0x00, 0x00, warm, cool, 0x0F, 0x0F],
        )
    }

    /// **Native IOTBT Segment Firmware Scene (`0xE1 0x01`, `cmdId = 0x0B`, NO trailing checksum!)**
    pub fn packet_segment_scene(
        &self,
        scene: &ZenggeFirmwareScene,
        speed_pct: u8,
        brightness_255: u8,
        direction_override: Option<u8>,
        custom_palette: &[Rgb],
    ) -> Vec<u8> {
        let bright = ((brightness_255 as u16 * 100) / 255).clamp(1, 100) as u8;
        let spd = speed_pct.clamp(1, 100);
        let dir = direction_override.unwrap_or(scene.direction).clamp(1, 4);

        let colors: Vec<Rgb> = if !custom_palette.is_empty() {
            custom_palette.to_vec()
        } else {
            scene.default_palette.iter().copied().map(Rgb::from_hex).collect()
        };

        let mut payload = Vec::with_capacity(15 + colors.len() * 4);
        payload.extend_from_slice(&[
            0xE1,
            0x01,
            0x00, // isPreview = 0
            bright,
            scene.perform_mode,
            scene.other_mode,
            dir,
            scene.density,
            spd,
            0x00, // rotate = 0
            0xA1,
            0x00,
            0x00,
            0x00, // background = black
            colors.len().min(16) as u8,
        ]);

        for c in colors.iter().take(16) {
            let hsv = c.to_hsv();
            let (hs_hi, hs_lo) = pack_hue_saturation(
                hsv.h.round() as u16,
                (hsv.s * 100.0).round().clamp(0.0, 100.0) as u8,
            );
            let v = (hsv.v * 100.0).round().clamp(1.0, 100.0) as u8;
            payload.extend_from_slice(&[0xA1, hs_hi, hs_lo, v]);
        }

        Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_CONTROL, &payload)
    }

    /// **Real Per-LED Pixel Paint & Eraser (`0xE1 0x0D`, `cmdId = 0x0A`, NO trailing checksum!)**
    pub fn packets_segment_paint(
        &self,
        pixels: &[Rgb],
        led_count: u16,
        brightness_255: u8,
        motion: u8,
        direction: u8,
        speed_pct: u8,
    ) -> Vec<Vec<u8>> {
        if pixels.is_empty() {
            return Vec::new();
        }
        let total_leds = (led_count as usize).clamp(1, 300);
        let mask_len = (total_leds + 7) / 8;

        let mut color_masks: BTreeMap<(u8, u8, u8), Vec<u8>> = BTreeMap::new();
        let mut off_mask = vec![0u8; mask_len];
        let mut any_off = false;

        for led_idx in 0..total_leds {
            let src_idx = (led_idx * pixels.len()) / total_leds;
            let px = pixels[src_idx.min(pixels.len() - 1)];
            let byte_pos = led_idx / 8;
            let bit = 0x80u8 >> (led_idx % 8);

            if px.r == 0 && px.g == 0 && px.b == 0 {
                off_mask[byte_pos] |= bit;
                any_off = true;
            } else {
                let q = |v: u8| if v >= 248 { 255 } else { v & 0xF8 };
                let key = (q(px.r), q(px.g), q(px.b));
                let mask = color_masks.entry(key).or_insert_with(|| vec![0u8; mask_len]);
                mask[byte_pos] |= bit;
            }
        }

        let mut packets = Vec::new();
        let dir = direction.clamp(1, 2);
        let spd = speed_pct.clamp(1, 100);

        if any_off {
            let (hs_hi, hs_lo) = pack_hue_saturation(0, 100);
            let mut payload = Vec::with_capacity(11 + mask_len);
            payload.extend_from_slice(&[0xE1, 0x0D, motion, dir, 80, spd, 0x00, hs_hi, hs_lo, 0x00, 0x64]);
            payload.extend_from_slice(&off_mask);
            packets.push(Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_SYSTEM, &payload));
        }

        for ((r, g, b), mask) in color_masks {
            let hsv = Rgb::new(r, g, b).to_hsv();
            let (hs_hi, hs_lo) = pack_hue_saturation(
                hsv.h.round() as u16,
                (hsv.s * 100.0).round().clamp(0.0, 100.0) as u8,
            );
            let v = ((hsv.v * (brightness_255 as f32 / 255.0)) * 100.0)
                .round()
                .clamp(1.0, 100.0) as u8;
            let mut payload = Vec::with_capacity(11 + mask_len);
            payload.extend_from_slice(&[0xE1, 0x0D, motion, dir, 80, spd, 0x00, hs_hi, hs_lo, v, 0x64]);
            payload.extend_from_slice(&mask);
            packets.push(Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_SYSTEM, &payload));
        }

        packets
    }

    /// IOTBT Segment LED length settings (`0xE1 0x08`, `cmdId = 0x0B`, NO trailing checksum).
    pub fn packet_segment_led_settings(&self, leds_per_segment: u16, segment_count: u8) -> Vec<u8> {
        let leds = leds_per_segment.clamp(1, 1024);
        let segs = segment_count.clamp(1, 32);
        let payload = [
            0xE1,
            0x08,
            0xFF,
            (leds >> 8) as u8,
            (leds & 0xFF) as u8,
            0x00,
            0x64,
            0x3C,
            0x64,
            0x78,
            0x64,
            0x00,
            0x00,
            segs,
        ];
        Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_CONTROL, &payload)
    }

    /// Legacy/Symphony IC + Color Order config (`0x62`, `cmdId = 0x0B`).
    pub fn packet_ic_config(
        &self,
        leds_per_segment: u16,
        segment_count: u8,
        ic_type: u8,
        color_order_code: u8,
    ) -> Vec<u8> {
        let leds = leds_per_segment.clamp(1, 1024);
        let segs = segment_count.clamp(1, 32);
        Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[
                0x62,
                (leds >> 8) as u8,
                (leds & 0xFF) as u8,
                segs,
                ic_type,
                color_order_code,
                0x00,
                0x00,
                0x00,
                0x00,
                0x00,
                0xF0,
            ],
        )
    }

    /// Hardware clock sync (`0x10 0x14 YY MM DD HH mm ss WD 0x00 0x0F`, `cmdId = 0x0B`).
    pub fn packet_time_sync(&self, clock: LocalClock) -> Vec<u8> {
        let yy = clock.year.saturating_sub(2000).min(99) as u8;
        Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[
                0x10,
                0x14,
                yy,
                clock.month.clamp(1, 12),
                clock.day.clamp(1, 31),
                clock.hour.min(23),
                clock.minute.min(59),
                clock.second.min(59),
                clock.weekday_1_mon.clamp(1, 7),
                0x00,
                0x0F,
            ],
        )
    }

    /// Query hardware RTC clock (`0x11 0x1A 0x1B 0x0F`, `cmdId = 0x0A`) for verification.
    pub fn packet_query_time(&self) -> Vec<u8> {
        Self::wrap_ble_v2_cmd(self.next_seq(), CMD_ID_SYSTEM, &[0x11, 0x1A, 0x1B, 0x0F])
    }

    /// Query modern Zengge/Surplife (`0xAD`/`0xB6`/`IOTBT`) 6 hardware timer slots (`0xE0 0x06`, NO inner checksum).
    pub fn packet_query_timers_e0(&self) -> Vec<u8> {
        Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_SYSTEM, &[0xE0, 0x06])
    }

    /// Write a single modern Zengge/Surplife (`0xAD`/`0xB6`/`IOTBT`) hardware timer slot (`0xE0 0x05 <slot 1..6> <20-byte record>`, NO inner checksum).
    pub fn packet_set_timer_slot_e0(
        &self,
        slot: u8,
        active: bool,
        hour: u8,
        minute: u8,
        repeat_mask: u8,
        action: u8,
        color: Option<Rgb>,
    ) -> Vec<u8> {
        let mut payload = vec![0u8; 23];
        payload[0] = 0xE0;
        payload[1] = 0x05;
        payload[2] = slot.clamp(1, 6);
        if active {
            let rec = &mut payload[3..23];
            rec[0] = 0xF0;
            rec[1] = hour.min(23);
            rec[2] = minute.min(59);
            rec[3] = 0x00;
            rec[4] = repeat_mask;
            rec[5] = 0x0E;
            rec[6] = 0xE0;
            rec[7] = 0x01;
            rec[8] = 0x00;
            rec[9] = action;
            if action == 0xA1 {
                if let Some(rgb) = color {
                    let hsv = rgb.to_hsv();
                    rec[10] = ((hsv.h / 2.0).round() as u16).min(180) as u8;
                    rec[11] = (hsv.s * 100.0).round().clamp(0.0, 100.0) as u8;
                    rec[12] = (hsv.v * 100.0).round().clamp(1.0, 100.0) as u8;
                }
            }
        }
        Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_SYSTEM, &payload)
    }

    /// Encodes all 6 slots via modern `0xE0 0x05` (IOTBT/0xAD/Surplife).
    pub fn packets_set_timers_e0(
        &self,
        rules: &[ScheduleRule],
        sleep_off: Option<LocalClock>,
    ) -> Vec<Vec<u8>> {
        let mut pkts = Vec::with_capacity(6);
        let mut slot: u8 = 1;

        if let Some(target) = sleep_off {
            // One-shot OFF timer (`repeat_mask = 0x00`, action = `0x24` OFF)
            pkts.push(self.packet_set_timer_slot_e0(
                slot,
                true,
                target.hour,
                target.minute,
                0x00,
                0x24,
                None,
            ));
            slot += 1;
        }

        for rule in rules.iter().filter(|r| r.enabled) {
            if slot > 6 {
                break;
            }
            let repeat_mask = (rule.weekdays.0 & 0x7F) << 1;
            let (action, color) = match &rule.action {
                ScheduleAction::PowerOff | ScheduleAction::SunsetFade { .. } => (0x24, None),
                ScheduleAction::SetColor { color, brightness } => (0xA1, Some(color.scale(*brightness))),
                ScheduleAction::PowerOn | ScheduleAction::SunriseFade { .. } | _ => (0x23, None),
            };
            pkts.push(self.packet_set_timer_slot_e0(
                slot,
                true,
                rule.hour,
                rule.minute,
                repeat_mask,
                action,
                color,
            ));
            slot += 1;
        }

        while slot <= 6 {
            pkts.push(self.packet_set_timer_slot_e0(slot, false, 0, 0, 0, 0x24, None));
            slot += 1;
        }
        pkts
    }

    /// Encodes a single 14-byte Zengge/MagicHome hardware timer slot (`0x21` table entry).
    fn encode_timer_slot(rule: &ScheduleRule) -> [u8; 14] {
        let mut slot = [0u8; 14];
        if !rule.enabled {
            slot[0] = 0x0F;
            return slot;
        }
        slot[0] = 0xF0;
        slot[4] = rule.hour.min(23);
        slot[5] = rule.minute.min(59);
        // Zengge weekday bitmask: Mo=0x02 .. Su=0x80 (Flaris mask shifted left by 1)
        slot[7] = (rule.weekdays.0 & 0x7F) << 1;

        match &rule.action {
            ScheduleAction::PowerOff => {
                slot[13] = 0x0F;
            }
            ScheduleAction::PowerOn => {
                slot[8] = 0x00;
                slot[13] = 0xF0;
            }
            ScheduleAction::SetColor { color, brightness } => {
                let c = color.scale(*brightness);
                slot[8] = 0x61;
                slot[9] = c.r;
                slot[10] = c.g;
                slot[11] = c.b;
                slot[12] = 0x00;
                slot[13] = 0xF0;
            }
            ScheduleAction::SunriseFade { duration_minutes, .. } => {
                slot[8] = 0xA1; // Built-in Sunrise
                slot[9] = (*duration_minutes).clamp(1, 60) as u8;
                slot[10] = 0x01; // start brightness 1%
                slot[11] = 0x64; // end brightness 100%
                slot[13] = 0xF0;
            }
            ScheduleAction::SunsetFade { duration_minutes } => {
                slot[8] = 0xA2; // Built-in Sunset
                slot[9] = (*duration_minutes).clamp(1, 60) as u8;
                slot[10] = 0x64; // start brightness 100%
                slot[11] = 0x00; // end brightness 0%
                slot[13] = 0xF0;
            }
            _ => {
                slot[8] = 0x00;
                slot[13] = 0xF0;
            }
        }
        slot
    }

    /// Encodes a one-shot OFF slot (exact YY MM DD HH mm, repeat_mask = 0) for Sleep Timer.
    fn encode_one_shot_off_slot(target: LocalClock) -> [u8; 14] {
        let mut slot = [0u8; 14];
        slot[0] = 0xF0;
        slot[1] = target.year.saturating_sub(2000).min(99) as u8;
        slot[2] = target.month.clamp(1, 12);
        slot[3] = target.day.clamp(1, 31);
        slot[4] = target.hour.min(23);
        slot[5] = target.minute.min(59);
        slot[6] = 0x00;
        slot[7] = 0x00; // one-shot date trigger
        slot[13] = 0x0F; // OFF
        slot
    }

    /// Full 6-slot Zengge hardware timer packet (`0x21` + 6×14 bytes + `0x00 0xF0` + checksum).
    pub fn packet_set_timers(
        &self,
        rules: &[ScheduleRule],
        sleep_off: Option<LocalClock>,
    ) -> Vec<u8> {
        let mut slots: Vec<[u8; 14]> = Vec::with_capacity(6);
        if let Some(target) = sleep_off {
            slots.push(Self::encode_one_shot_off_slot(target));
        }
        for rule in rules.iter().filter(|r| r.enabled) {
            if slots.len() >= 6 {
                break;
            }
            slots.push(Self::encode_timer_slot(rule));
        }
        while slots.len() < 6 {
            let mut empty = [0u8; 14];
            empty[0] = 0x0F;
            slots.push(empty);
        }

        let mut payload = Vec::with_capacity(1 + 6 * 14 + 2);
        payload.push(0x21);
        for s in &slots {
            payload.extend_from_slice(s);
        }
        payload.extend_from_slice(&[0x00, 0xF0]);

        Self::wrap_ble_v2_cmd(self.next_seq(), CMD_ID_CONTROL, &payload)
    }
}

impl LedDevice for ZenggeLednetWfDevice {
    fn protocol(&self) -> ProtocolKind {
        ProtocolKind::ZenggeLednetWf
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::for_protocol(ProtocolKind::ZenggeLednetWf)
    }

    fn service_uuid(&self) -> &'static str {
        SERVICE_UUID
    }

    fn write_uuid(&self) -> &'static str {
        WRITE_UUID
    }

    fn notify_uuid(&self) -> Option<&'static str> {
        Some(NOTIFY_UUID)
    }

    fn handshake_packets(&self) -> Vec<Vec<u8>> {
        vec![self.packet_handshake()]
    }

    fn parse_notification(&self, data: &[u8]) -> Option<DeviceStatusUpdate> {
        // Unwrap Zengge BLE v2 8-byte transport header (`04 seq 80 00 len_hi len_lo len+1 cmd_id ...`)
        let inner = if data.len() >= 10 && data[2] == 0x80 {
            &data[8..]
        } else {
            data
        };
        // Modern IOTBT / 0xAD status reply: `EA 81 <ver_hi> <ver_lo> <model> <fw> <power 0x23|0x24> ...`
        if inner.len() >= 7 && inner[0] == 0xEA && inner[1] == 0x81 {
            let power_on = match inner[6] {
                0x23 => Some(true),
                0x24 => Some(false),
                _ => None,
            };
            if power_on.is_some() {
                return Some(DeviceStatusUpdate {
                    power_on,
                    brightness: None,
                    color: None,
                });
            }
        }
        // Classic 14-byte MagicHome status reply: `81 <dev> <power 0x23|0x24> <mode> ... <R> <G> <B> ...`
        if inner.len() >= 10 && inner[0] == 0x81 {
            let power_on = match inner[2] {
                0x23 => Some(true),
                0x24 => Some(false),
                _ => None,
            };
            let color = if inner[3] == 0x61 {
                Some(Rgb::new(inner[6], inner[7], inner[8]))
            } else {
                None
            };
            if power_on.is_some() || color.is_some() {
                return Some(DeviceStatusUpdate {
                    power_on,
                    brightness: None,
                    color,
                });
            }
        }
        None
    }

    fn firmware_scenes(&self) -> Vec<FirmwareSceneMeta> {
        ZENGGE_FIRMWARE_SCENES
            .iter()
            .map(|s| FirmwareSceneMeta {
                id: s.id,
                key: s.key.to_string(),
                name_ru: s.name.to_string(),
                name_en: s.name_en.to_string(),
                category: s.category.to_string(),
                default_speed: s.default_speed,
                preview_style: "wave".to_string(),
                preview_palette: s.default_palette.iter().copied().map(Rgb::from_hex).collect(),
            })
            .collect()
    }

    fn encode_power(&self, on: bool) -> Vec<Vec<u8>> {
        vec![self.packet_power(on), self.packet_power_v2(on)]
    }

    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>> {
        vec![self.packet_hsv_v2(rgb, brightness)]
    }

    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>> {
        let level = ((brightness as u16 * 100) / 255) as u8;
        vec![Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[0x3B, 0x01, level, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        )]
    }

    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>> {
        vec![self.packet_cct(kelvin, brightness)]
    }

    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, brightness: u8) -> Vec<Vec<u8>> {
        if let Some(scene) = ZENGGE_FIRMWARE_SCENES.iter().find(|s| s.id == effect_id) {
            vec![self.packet_segment_scene(scene, speed, brightness, None, &[])]
        } else {
            Vec::new()
        }
    }

    fn encode_firmware_scene(
        &self,
        scene_key: &str,
        speed_pct: u8,
        brightness: u8,
        direction: Option<u8>,
        custom_palette: &[Rgb],
    ) -> Vec<Vec<u8>> {
        if let Some(scene) = find_zengge_scene(scene_key) {
            vec![self.packet_segment_scene(scene, speed_pct, brightness, direction, custom_palette)]
        } else {
            Vec::new()
        }
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        self.packets_segment_paint(pixels, 148, brightness, 0, 1, 80)
    }

    fn encode_time_sync(&self, clock: LocalClock) -> Option<Vec<u8>> {
        Some(self.packet_time_sync(clock))
    }

    fn encode_hardware_schedules(
        &self,
        clock: LocalClock,
        rules: &[ScheduleRule],
        sleep_off: Option<LocalClock>,
    ) -> Vec<Vec<u8>> {
        let mut pkts = Vec::with_capacity(9);
        // 1. Always sync hardware RTC clock first (`0x10 0x14`)
        pkts.push(self.packet_time_sync(clock));
        // 2. Write all 6 slots using modern Zengge IOTBT / 0xAD / Surplife protocol (`0xE0 0x05`)
        pkts.extend(self.packets_set_timers_e0(rules, sleep_off));
        // 3. Also write legacy MagicHome `0x21` table for older Zengge BLE v2 firmware
        pkts.push(self.packet_set_timers(rules, sleep_off));
        // 4. Query back `0xE0 0x06` for diagnostic confirmation
        pkts.push(self.packet_query_timers_e0());
        pkts
    }

    fn encode_ic_config(
        &self,
        leds_per_segment: u16,
        segment_count: u8,
        ic_type: u8,
        color_order_code: u8,
    ) -> Vec<Vec<u8>> {
        vec![
            self.packet_segment_led_settings(leds_per_segment, segment_count),
            self.packet_ic_config(leds_per_segment, segment_count, ic_type, color_order_code),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flaris_core::WeekdayMask;

    #[test]
    fn zengge_power_packet_envelope_and_checksum() {
        let dev = ZenggeLednetWfDevice::new();
        let pkt = dev.packet_power(true);
        assert_eq!(&pkt[0..8], &[0x00, 0x01, 0x80, 0x00, 0x00, 0x04, 0x05, 0x0A]);
        assert_eq!(&pkt[8..11], &[0x71, 0x23, 0x0F]);
        assert_eq!(pkt[11], 0xA3);
    }

    #[test]
    fn zengge_timers_encode_rtc_sync_and_6_slots() {
        let dev = ZenggeLednetWfDevice::new();
        let clock = LocalClock {
            year: 2026,
            month: 12,
            day: 26,
            hour: 22,
            minute: 10,
            second: 5,
            weekday_1_mon: 6,
        };
        let rule = ScheduleRule {
            id: "r1".into(),
            name: "Sleep".into(),
            enabled: true,
            target_device_or_group_id: "dev".into(),
            hour: 23,
            minute: 0,
            weekdays: WeekdayMask::EVERY_DAY,
            action: ScheduleAction::PowerOff,
        };
        let pkts = dev.encode_hardware_schedules(clock, &[rule], None);
        // 1 RTC sync + 6 E0 05 slots + 1 legacy 0x21 + 1 E0 06 query = 9 packets
        assert_eq!(pkts.len(), 9);
        // Packet 0: RTC sync 0x10 0x14
        assert_eq!(pkts[0][8], 0x10);
        assert_eq!(pkts[0][9], 0x14);
        assert_eq!(pkts[0][10], 26); // year 2026 -> 26
        // Packet 1: modern E0 05 slot 1 active OFF at 23:00 everyday
        assert_eq!(&pkts[1][8..11], &[0xE0, 0x05, 0x01]);
        assert_eq!(pkts[1][11], 0xF0);
        assert_eq!(pkts[1][12], 23);
        assert_eq!(pkts[1][15], 0xFE);
        assert_eq!(pkts[1][20], 0x24); // OFF
        // Packet 7: legacy 0x21 + 6*14 + 2 + 1 checksum = 88 inner bytes -> 96 total bytes
        assert_eq!(pkts[7].len(), 96);
        assert_eq!(pkts[7][8], 0x21);
        assert_eq!(pkts[7][9], 0xF0);
        assert_eq!(pkts[7][9 + 4], 23);
        assert_eq!(pkts[7][9 + 7], 0xFE);
        assert_eq!(pkts[7][9 + 13], 0x0F);
        assert_eq!(pkts[7][9 + 14], 0x0F);
    }
}
