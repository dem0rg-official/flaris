use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU8, Ordering};

use flaris_core::{Cct, DeviceCapabilities, ProtocolKind, Rgb};

use crate::zengge_scenes::ZenggeFirmwareScene;
use crate::LedDevice;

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

    /// Appends the Zengge payload checksum byte (for `0x71`, `0x31`, `0x3B`, `0x62`, `0xEA`).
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
    /// Runs 100% natively on the controller MCU — zero phone load, keeps running when Bluetooth is OFF!
    /// If `custom_palette` is non-empty, paints this firmware animation in the user's chosen colors!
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

        // Exact protocol: 0xE1 0x01 uses cmdId = 0x0B and NO checksum byte.
        Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_CONTROL, &payload)
    }

    /// **Real Per-LED Pixel Paint & Eraser (`0xE1 0x0D`, `cmdId = 0x0A`, NO trailing checksum!)**
    /// Groups the canvas into color bitmasks + an explicit `V = 0` OFF bitmask for erased LEDs,
    /// stretched cleanly across `led_count` physical LEDs (e.g. 148 LEDs -> 19-byte bitmask).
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

        // Quantize colors into buckets so a multi-color canvas sends compactly (one 0xE1 0x0D per unique color + 1 OFF mask)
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

        // 1. Turn off erased LEDs explicitly (V = 0, hue = 0, sat = 100)
        if any_off {
            let (hs_hi, hs_lo) = pack_hue_saturation(0, 100);
            let mut payload = Vec::with_capacity(11 + mask_len);
            payload.extend_from_slice(&[0xE1, 0x0D, motion, dir, 80, spd, 0x00, hs_hi, hs_lo, 0x00, 0x64]);
            payload.extend_from_slice(&off_mask);
            packets.push(Self::wrap_ble_v2_raw(self.next_seq(), CMD_ID_SYSTEM, &payload));
        }

        // 2. Paint each lit color's exact LED bitmask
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
    pub fn packet_time_sync(
        &self,
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        weekday: u8,
    ) -> Vec<u8> {
        let yy = year.saturating_sub(2000).min(99) as u8;
        Self::wrap_ble_v2_cmd(
            self.next_seq(),
            CMD_ID_CONTROL,
            &[
                0x10,
                0x14,
                yy,
                month.clamp(1, 12),
                day.clamp(1, 31),
                hour.min(23),
                minute.min(59),
                second.min(59),
                weekday.clamp(1, 7),
                0x00,
                0x0F,
            ],
        )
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
        if let Some(scene) = crate::zengge_scenes::ZENGGE_FIRMWARE_SCENES
            .iter()
            .find(|s| s.id == effect_id)
        {
            vec![self.packet_segment_scene(scene, speed, brightness, None, &[])]
        } else {
            Vec::new()
        }
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        // Real per-LED bitmask paint (`0xE1 0x0D`) with explicit OFF mask for erased diodes!
        self.packets_segment_paint(pixels, 148, brightness, 0, 1, 80)
    }

    fn encode_time_sync(
        &self,
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        weekday: u8,
    ) -> Option<Vec<u8>> {
        Some(self.packet_time_sync(year, month, day, hour, minute, second, weekday))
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
    use crate::zengge_scenes::ZENGGE_FIRMWARE_SCENES;

    #[test]
    fn zengge_power_packet_envelope_and_checksum() {
        let dev = ZenggeLednetWfDevice::new();
        let pkt = dev.packet_power(true);
        assert_eq!(&pkt[0..8], &[0x00, 0x01, 0x80, 0x00, 0x00, 0x04, 0x05, 0x0A]);
        assert_eq!(&pkt[8..11], &[0x71, 0x23, 0x0F]);
        assert_eq!(pkt[11], 0xA3);
    }

    #[test]
    fn zengge_e1_01_firmware_scene_uses_0x0b_and_custom_palette() {
        let dev = ZenggeLednetWfDevice::new();
        let scene = &ZENGGE_FIRMWARE_SCENES[0]; // Game
        let pkt = dev.packet_segment_scene(scene, 80, 255, None, &[Rgb::new(255, 0, 0)]);
        assert_eq!(pkt[7], 0x0B);
        assert_eq!(pkt[8], 0xE1);
        assert_eq!(pkt[9], 0x01);
        assert_eq!(pkt[11], 100); // brightness
        assert_eq!(pkt[16], 80); // speed
        assert_eq!(pkt[22], 1); // 1 custom palette color
        assert_eq!(pkt[23], 0xA1);
    }

    #[test]
    fn zengge_e1_0d_paint_separates_lit_and_erased_leds() {
        let dev = ZenggeLednetWfDevice::new();
        // Half lit red, half erased black across 148 LEDs
        let mut canvas = vec![Rgb::new(255, 0, 0); 15];
        canvas.extend(vec![Rgb::BLACK; 15]);
        let pkts = dev.packets_segment_paint(&canvas, 148, 255, 0, 1, 80);
        // Expect 2 packets: 1 OFF mask (V=0) + 1 Red mask (V=100)
        assert_eq!(pkts.len(), 2);
        assert_eq!(pkts[0][7], 0x0A);
        assert_eq!(&pkts[0][8..10], &[0xE1, 0x0D]);
        assert_eq!(pkts[0][17], 0x00); // V = 0 (OFF)
        assert_eq!(pkts[1][17], 100); // V = 100 (lit)
        // Bitmask length for 148 LEDs = ceil(148 / 8) = 19 bytes -> payload 11 + 19 = 30 bytes -> total 38 bytes
        assert_eq!(pkts[0].len(), 8 + 11 + 19);
    }

    #[test]
    fn zengge_e1_08_led_settings_encodes_148_leds() {
        let dev = ZenggeLednetWfDevice::new();
        let pkt = dev.packet_segment_led_settings(148, 1);
        assert_eq!(pkt[7], 0x0B);
        assert_eq!(&pkt[8..13], &[0xE1, 0x08, 0xFF, 0x00, 148]);
        assert_eq!(*pkt.last().unwrap(), 1);
    }
}
