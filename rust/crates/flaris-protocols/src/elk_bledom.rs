use flaris_core::{
    Cct, DeviceCapabilities, FirmwareSceneMeta, LocalClock, PixelBuffer, ProtocolKind, Rgb,
    ScheduleAction, ScheduleRule,
};

use crate::{DeviceStatusUpdate, LedDevice};

/// `wl.smartled` / ELK-BLEDOM / ELK-BLEDDM / MELK BLE GATT UUIDs.
pub const SERVICE_UUID: &str = "0000fff0-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID_PRIMARY: &str = "0000fff3-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID_ALT: &str = "0000ffe1-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_UUID_PRIMARY: &str = "0000fff4-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_UUID_ALT: &str = "0000ffe2-0000-1000-8000-00805f9b34fb";

struct ElkEffectDef {
    id: u8,
    key: &'static str,
    name_ru: &'static str,
    name_en: &'static str,
    category: &'static str,
    style: &'static str,
    palette: &'static [u32],
}

/// Official 22 dynamic firmware effects (`0x87..=0x9C`) built into ELK-BLEDDM / ELK-BLEDOM / ELK-BLEDOB chips.
const ELK_FIRMWARE_EFFECTS: &[ElkEffectDef] = &[
    // Переключение (Jump)
    ElkEffectDef { id: 0x87, key: "elk_jump_rgb", name_ru: "Переключение RGB", name_en: "3-Color Jump (RGB)", category: "jump", style: "jump", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
    ElkEffectDef { id: 0x88, key: "elk_jump_7", name_ru: "Переключение 7 цветов", name_en: "7-Color Jump", category: "jump", style: "jump", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
    // Перелив (Crossfade)
    ElkEffectDef { id: 0x89, key: "elk_fade_rgb", name_ru: "Перелив RGB", name_en: "3-Color Crossfade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
    ElkEffectDef { id: 0x8A, key: "elk_fade_7", name_ru: "Перелив 7 цветов", name_en: "7-Color Crossfade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
    ElkEffectDef { id: 0x92, key: "elk_fade_rg", name_ru: "Перелив Красный–Зелёный", name_en: "Red–Green Crossfade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676] },
    ElkEffectDef { id: 0x93, key: "elk_fade_rb", name_ru: "Перелив Красный–Синий", name_en: "Red–Blue Crossfade", category: "fade", style: "fade", palette: &[0xFF1744, 0x2979FF] },
    ElkEffectDef { id: 0x94, key: "elk_fade_gb", name_ru: "Перелив Зелёный–Синий", name_en: "Green–Blue Crossfade", category: "fade", style: "fade", palette: &[0x00E676, 0x2979FF] },
    // Дыхание (Single-color breathing / pulse)
    ElkEffectDef { id: 0x8B, key: "elk_breathe_r", name_ru: "Дыхание Красный", name_en: "Red Breathing", category: "breathe", style: "breathe", palette: &[0xFF1744] },
    ElkEffectDef { id: 0x8C, key: "elk_breathe_g", name_ru: "Дыхание Зелёный", name_en: "Green Breathing", category: "breathe", style: "breathe", palette: &[0x00E676] },
    ElkEffectDef { id: 0x8D, key: "elk_breathe_b", name_ru: "Дыхание Синий", name_en: "Blue Breathing", category: "breathe", style: "breathe", palette: &[0x2979FF] },
    ElkEffectDef { id: 0x8E, key: "elk_breathe_y", name_ru: "Дыхание Жёлтый", name_en: "Yellow Breathing", category: "breathe", style: "breathe", palette: &[0xFFD600] },
    ElkEffectDef { id: 0x8F, key: "elk_breathe_c", name_ru: "Дыхание Бирюзовый", name_en: "Cyan Breathing", category: "breathe", style: "breathe", palette: &[0x00E5FF] },
    ElkEffectDef { id: 0x90, key: "elk_breathe_m", name_ru: "Дыхание Пурпурный", name_en: "Magenta Breathing", category: "breathe", style: "breathe", palette: &[0xD500F9] },
    ElkEffectDef { id: 0x91, key: "elk_breathe_w", name_ru: "Дыхание Белый", name_en: "White Breathing", category: "breathe", style: "breathe", palette: &[0xFFFFFF] },
    // Вспышки / Стробоскоп (Blink / Strobe)
    ElkEffectDef { id: 0x95, key: "elk_strobe_7", name_ru: "Стробоскоп 7 цветов", name_en: "7-Color Strobe", category: "strobe", style: "strobe", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
    ElkEffectDef { id: 0x96, key: "elk_strobe_r", name_ru: "Вспышки Красный", name_en: "Red Flash", category: "strobe", style: "strobe", palette: &[0xFF1744] },
    ElkEffectDef { id: 0x97, key: "elk_strobe_g", name_ru: "Вспышки Зелёный", name_en: "Green Flash", category: "strobe", style: "strobe", palette: &[0x00E676] },
    ElkEffectDef { id: 0x98, key: "elk_strobe_b", name_ru: "Вспышки Синий", name_en: "Blue Flash", category: "strobe", style: "strobe", palette: &[0x2979FF] },
    ElkEffectDef { id: 0x99, key: "elk_strobe_y", name_ru: "Вспышки Жёлтый", name_en: "Yellow Flash", category: "strobe", style: "strobe", palette: &[0xFFD600] },
    ElkEffectDef { id: 0x9A, key: "elk_strobe_c", name_ru: "Вспышки Бирюзовый", name_en: "Cyan Flash", category: "strobe", style: "strobe", palette: &[0x00E5FF] },
    ElkEffectDef { id: 0x9B, key: "elk_strobe_m", name_ru: "Вспышки Пурпурный", name_en: "Magenta Flash", category: "strobe", style: "strobe", palette: &[0xD500F9] },
    ElkEffectDef { id: 0x9C, key: "elk_strobe_w", name_ru: "Вспышки Белый", name_en: "White Flash", category: "strobe", style: "strobe", palette: &[0xFFFFFF] },
];

/// Curated MELK / StripX firmware effects (`0x7e 0x05 0x03 mode 0x06 0xff 0xff 0x00 0xef`).
const MELK_FIRMWARE_EFFECTS: &[ElkEffectDef] = &[
    ElkEffectDef { id: 0x00, key: "melk_auto", name_ru: "Авто-режим", name_en: "Auto Cycle", category: "auto", style: "wave", palette: &[0xFF1744, 0xFFD600, 0x00E676, 0x00E5FF, 0xD500F9] },
    ElkEffectDef { id: 0x01, key: "melk_rainbow_up", name_ru: "Радуга вверх", name_en: "Rainbow Up", category: "rainbow", style: "wave", palette: &[0xFF0000, 0xFF9100, 0xFFD600, 0x00E676, 0x00E5FF, 0x7C4DFF] },
    ElkEffectDef { id: 0x02, key: "melk_rainbow_down", name_ru: "Радуга вниз", name_en: "Rainbow Down", category: "rainbow", style: "wave", palette: &[0x7C4DFF, 0x00E5FF, 0x00E676, 0xFFD600, 0xFF9100, 0xFF0000] },
    ElkEffectDef { id: 0x05, key: "melk_fade_rgb_l", name_ru: "Перелив RGB", name_en: "RGB Fade Flow", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
    ElkEffectDef { id: 0x0A, key: "melk_chase_all", name_ru: "Бегущие огни", name_en: "Color Chase", category: "chase", style: "chase", palette: &[0xFF4D79, 0x00E5FF, 0xFFD600] },
    ElkEffectDef { id: 0x10, key: "melk_rainbow_cycle", name_ru: "Цикл радуги", name_en: "Rainbow Cycle", category: "rainbow", style: "wave", palette: &[0xFF1744, 0xFFD600, 0x00E676, 0x2979FF, 0xD500F9] },
    ElkEffectDef { id: 0x16, key: "melk_fade_all_r", name_ru: "Плавная волна", name_en: "Smooth Wave", category: "fade", style: "wave", palette: &[0x00F5A0, 0x00D9F5, 0x9D6BFF] },
    ElkEffectDef { id: 0x1A, key: "melk_fade_red", name_ru: "Красная волна", name_en: "Red Wave", category: "fade", style: "breathe", palette: &[0xFF1744, 0xFF6D00] },
    ElkEffectDef { id: 0x1C, key: "melk_fade_green", name_ru: "Зелёная волна", name_en: "Green Wave", category: "fade", style: "breathe", palette: &[0x00E676, 0x00E5FF] },
    ElkEffectDef { id: 0x20, key: "melk_color_wave", name_ru: "Цветовая волна", name_en: "Color Wave", category: "fade", style: "wave", palette: &[0xFF4D79, 0x9D6BFF, 0x38E8FF] },
    ElkEffectDef { id: 0x21, key: "melk_fade_cyan", name_ru: "Бирюзовый поток", name_en: "Cyan Flow", category: "fade", style: "wave", palette: &[0x00E5FF, 0x2979FF] },
    ElkEffectDef { id: 0x30, key: "melk_breathing", name_ru: "Дыхание", name_en: "Breathing", category: "breathe", style: "breathe", palette: &[0x9D6BFF, 0x38E8FF] },
    ElkEffectDef { id: 0x3A, key: "melk_chase_out", name_ru: "Разлёт из центра", name_en: "Center Out Chase", category: "chase", style: "chase", palette: &[0xFFD600, 0xFF4D79, 0x00E5FF] },
    ElkEffectDef { id: 0x40, key: "melk_strobe", name_ru: "Стробоскоп", name_en: "Strobe", category: "strobe", style: "strobe", palette: &[0xFFFFFF, 0xFF1744, 0x00E5FF] },
    ElkEffectDef { id: 0x80, key: "melk_jump_rgb", name_ru: "Переключение RGB", name_en: "RGB Jump", category: "jump", style: "jump", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
    ElkEffectDef { id: 0x90, key: "melk_fade_rgb", name_ru: "Градиент RGB", name_en: "RGB Gradient", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
];

/// Driver for `wl.smartled` / ELK-BLEDDM / ELK-BLEDOM / ELK-BLEDOB / MELK 9-byte (`0x7e ... 0xef`) controllers.
#[derive(Debug, Clone)]
pub struct ElkBledomDevice {
    variant: ProtocolKind,
    use_alt_characteristics: bool,
}

impl Default for ElkBledomDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl ElkBledomDevice {
    pub fn new() -> Self {
        Self::new_variant(ProtocolKind::ElkBledom)
    }

    pub fn new_variant(variant: ProtocolKind) -> Self {
        Self {
            variant,
            use_alt_characteristics: false,
        }
    }

    pub fn with_alt_characteristics(mut self, alt: bool) -> Self {
        self.use_alt_characteristics = alt;
        self
    }

    /// 9-byte power command (`0x7e ... 0xef`).
    pub fn packet_power_for(variant: ProtocolKind, on: bool) -> [u8; 9] {
        match variant {
            ProtocolKind::ElkBledob => {
                if on {
                    [0x7e, 0x07, 0x04, 0xff, 0x00, 0x01, 0x02, 0x01, 0xef]
                } else {
                    [0x7e, 0x07, 0x04, 0x00, 0x00, 0x00, 0x02, 0x01, 0xef]
                }
            }
            _ => {
                if on {
                    [0x7e, 0x04, 0x04, 0xf0, 0x00, 0x01, 0xff, 0x00, 0xef]
                } else {
                    [0x7e, 0x04, 0x04, 0x00, 0x00, 0x00, 0xff, 0x00, 0xef]
                }
            }
        }
    }

    pub fn packet_power(on: bool) -> [u8; 9] {
        Self::packet_power_for(ProtocolKind::ElkBledom, on)
    }

    /// 9-byte RGB color command (`0x7e [0x00|0x07] 0x05 0x03 R G B [0x00|0x10] 0xef`).
    pub fn packet_rgb_for(variant: ProtocolKind, rgb: Rgb) -> [u8; 9] {
        match variant {
            ProtocolKind::ElkBleddm | ProtocolKind::MelkStrip => {
                [0x7e, 0x00, 0x05, 0x03, rgb.r, rgb.g, rgb.b, 0x00, 0xef]
            }
            _ => [0x7e, 0x07, 0x05, 0x03, rgb.r, rgb.g, rgb.b, 0x10, 0xef],
        }
    }

    pub fn packet_rgb(rgb: Rgb) -> [u8; 9] {
        Self::packet_rgb_for(ProtocolKind::ElkBledom, rgb)
    }

    /// 9-byte brightness command (`percent` in `0..=100`).
    pub fn packet_brightness_for(variant: ProtocolKind, percent: u8) -> [u8; 9] {
        let level = percent.min(100);
        match variant {
            ProtocolKind::ElkBleddm => [0x7e, 0x04, 0x01, level, 0xff, 0x00, 0xff, 0x00, 0xef],
            _ => [0x7e, 0x04, 0x01, level, 0xff, 0xff, 0xff, 0x00, 0xef],
        }
    }

    pub fn packet_brightness(percent: u8) -> [u8; 9] {
        Self::packet_brightness_for(ProtocolKind::ElkBledom, percent)
    }

    /// 9-byte built-in effect command.
    pub fn packet_effect_for(variant: ProtocolKind, mode: u8) -> [u8; 9] {
        match variant {
            ProtocolKind::MelkStrip => [0x7e, 0x05, 0x03, mode, 0x06, 0xff, 0xff, 0x00, 0xef],
            ProtocolKind::ElkBledob => {
                let clamped = mode.clamp(0x80, 0x9c);
                [0x7e, 0x07, 0x03, clamped, 0x03, 0xff, 0xff, 0x00, 0xef]
            }
            _ => {
                let clamped = if mode < 0x80 {
                    0x80 + (mode % 29)
                } else {
                    mode.min(0x9c)
                };
                [0x7e, 0x05, 0x03, clamped, 0x03, 0xff, 0xff, 0x00, 0xef]
            }
        }
    }

    pub fn packet_effect(mode: u8) -> [u8; 9] {
        Self::packet_effect_for(ProtocolKind::ElkBledom, mode)
    }

    /// 9-byte effect speed command (`speed` in `0..=100`).
    pub fn packet_speed(speed: u8) -> [u8; 9] {
        [0x7e, 0x04, 0x02, speed.min(100), 0xff, 0xff, 0xff, 0x00, 0xef]
    }

    /// 9-byte hardware RTC clock sync (`0x7e 0x00 0x83 HH MM SS WD 0x00 0xef`).
    /// `weekday_1_mon` is ISO weekday: `1` = Monday .. `7` = Sunday.
    pub fn packet_time_sync(clock: LocalClock) -> [u8; 9] {
        [
            0x7e,
            0x00,
            0x83,
            clock.hour.min(23),
            clock.minute.min(59),
            clock.second.min(59),
            clock.weekday_1_mon.clamp(1, 7),
            0x00,
            0xef,
        ]
    }

    /// 9-byte hardware on-chip schedule command (`0x7e 0x00 0x82 HH MM 0x00 TYPE MASK 0xef`).
    /// - `is_off`: `false` = ON slot (`0x00`), `true` = OFF slot (`0x01`)
    /// - `days_mask_0_mon`: bit 0 = Mon (`0x01`) .. bit 6 = Sun (`0x40`)
    /// - `enabled`: sets bit 7 (`0x80`) to arm the chip timer, clears it to disarm
    pub fn packet_schedule(
        hour: u8,
        minute: u8,
        is_off: bool,
        days_mask_0_mon: u8,
        enabled: bool,
    ) -> [u8; 9] {
        let mask = (days_mask_0_mon & 0x7F) | if enabled { 0x80 } else { 0x00 };
        [
            0x7e,
            0x00,
            0x82,
            hour.min(23),
            minute.min(59),
            0x00,
            if is_off { 0x01 } else { 0x00 },
            mask,
            0xef,
        ]
    }

    fn brightness_to_percent(brightness: u8) -> u8 {
        ((brightness as u16 * 100) / 255) as u8
    }

    fn effects_table(&self) -> &'static [ElkEffectDef] {
        if self.variant == ProtocolKind::MelkStrip {
            MELK_FIRMWARE_EFFECTS
        } else {
            ELK_FIRMWARE_EFFECTS
        }
    }
}

impl LedDevice for ElkBledomDevice {
    fn protocol(&self) -> ProtocolKind {
        self.variant
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::for_protocol(self.variant)
    }

    fn service_uuid(&self) -> &'static str {
        SERVICE_UUID
    }

    fn write_uuid(&self) -> &'static str {
        if self.use_alt_characteristics {
            WRITE_UUID_ALT
        } else {
            WRITE_UUID_PRIMARY
        }
    }

    fn notify_uuid(&self) -> Option<&'static str> {
        Some(if self.use_alt_characteristics {
            NOTIFY_UUID_ALT
        } else {
            NOTIFY_UUID_PRIMARY
        })
    }

    fn handshake_packets(&self) -> Vec<Vec<u8>> {
        // Query physical ON/OFF & color status on connect (supported by ELK-BLEDOM/ELK-BLEDDM models)
        if self.variant == ProtocolKind::ElkBledob {
            Vec::new()
        } else {
            vec![vec![0x7e, 0x00, 0x01, 0xfa, 0x00, 0x00, 0x00, 0x00, 0xef]]
        }
    }

    fn parse_notification(&self, data: &[u8]) -> Option<DeviceStatusUpdate> {
        // ELK-BLEDOB echoes commands back; skip parsing to avoid misreading echoes
        if self.variant == ProtocolKind::ElkBledob {
            return None;
        }
        if data.len() >= 9 && data[0] == 0x7e && data[8] == 0xef {
            let cmd = data[2];
            if cmd == 0x01 || cmd == 0x04 {
                let power_on = match data[3] {
                    0x23 | 0xf0 | 0x01 => Some(true),
                    0x24 | 0x00 => Some(false),
                    _ => None,
                };
                let color = if cmd == 0x01 && (data[4] != 0xff || data[5] != 0xff || data[6] != 0xff) {
                    Some(Rgb::new(data[4], data[5], data[6]))
                } else {
                    None
                };
                let brightness = if cmd == 0x01 && data[7] <= 100 {
                    Some(((data[7] as u16 * 255) / 100) as u8)
                } else {
                    None
                };
                if power_on.is_some() || color.is_some() || brightness.is_some() {
                    return Some(DeviceStatusUpdate {
                        power_on,
                        brightness,
                        color,
                    });
                }
            }
        }
        None
    }

    fn firmware_scenes(&self) -> Vec<FirmwareSceneMeta> {
        self.effects_table()
            .iter()
            .map(|e| FirmwareSceneMeta {
                id: e.id,
                key: e.key.to_string(),
                name_ru: e.name_ru.to_string(),
                name_en: e.name_en.to_string(),
                category: e.category.to_string(),
                default_speed: 65,
                preview_style: e.style.to_string(),
                preview_palette: e.palette.iter().copied().map(Rgb::from_hex).collect(),
            })
            .collect()
    }

    fn encode_power(&self, on: bool) -> Vec<Vec<u8>> {
        vec![Self::packet_power_for(self.variant, on).to_vec()]
    }

    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>> {
        let scaled = rgb.scale(brightness);
        vec![Self::packet_rgb_for(self.variant, scaled).to_vec()]
    }

    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>> {
        vec![Self::packet_brightness_for(self.variant, Self::brightness_to_percent(brightness)).to_vec()]
    }

    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>> {
        let approx = Cct::new(kelvin, brightness).to_rgb();
        vec![Self::packet_rgb_for(self.variant, approx).to_vec()]
    }

    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, brightness: u8) -> Vec<Vec<u8>> {
        // Send effect + speed only (avoid sending a redundant 0x01 brightness packet right after 0x03
        // when at full brightness, which can stall/reset effects on ELK-BLEDDM chips).
        let mut pkts = vec![
            Self::packet_effect_for(self.variant, effect_id).to_vec(),
            Self::packet_speed(speed).to_vec(),
        ];
        if brightness < 250 {
            pkts.push(
                Self::packet_brightness_for(self.variant, Self::brightness_to_percent(brightness))
                    .to_vec(),
            );
        }
        pkts
    }

    fn encode_effect_speed(&self, speed_pct: u8) -> Option<Vec<Vec<u8>>> {
        Some(vec![Self::packet_speed(speed_pct).to_vec()])
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        let avg = PixelBuffer {
            pixels: pixels.to_vec(),
        }
        .average_color()
        .scale(brightness);
        vec![Self::packet_rgb_for(self.variant, avg).to_vec()]
    }

    fn encode_time_sync(&self, clock: LocalClock) -> Option<Vec<u8>> {
        Some(Self::packet_time_sync(clock).to_vec())
    }

    fn encode_hardware_schedules(
        &self,
        clock: LocalClock,
        rules: &[ScheduleRule],
        sleep_off: Option<LocalClock>,
    ) -> Vec<Vec<u8>> {
        let mut pkts = Vec::with_capacity(3);
        // 1. Always sync the controller's onboard RTC first!
        pkts.push(Self::packet_time_sync(clock).to_vec());

        // 2. ON hardware slot (ELK chips hold 1 ON schedule slot)
        let on_rule = rules
            .iter()
            .find(|r| r.enabled && matches!(r.action, ScheduleAction::PowerOn | ScheduleAction::SetColor { .. } | ScheduleAction::SunriseFade { .. }));
        if let Some(r) = on_rule {
            let days = if r.weekdays.0 == 0 {
                1u8 << clock.weekday_zero_mon()
            } else {
                r.weekdays.0
            };
            pkts.push(Self::packet_schedule(r.hour, r.minute, false, days, true).to_vec());
        } else {
            pkts.push(Self::packet_schedule(0, 0, false, 0, false).to_vec());
        }

        // 3. OFF hardware slot (sleep timer takes priority over recurring OFF rule while active)
        if let Some(target) = sleep_off {
            let day_bit = 1u8 << target.weekday_zero_mon();
            pkts.push(Self::packet_schedule(target.hour, target.minute, true, day_bit, true).to_vec());
        } else if let Some(r) = rules
            .iter()
            .find(|r| r.enabled && matches!(r.action, ScheduleAction::PowerOff | ScheduleAction::SunsetFade { .. }))
        {
            let days = if r.weekdays.0 == 0 {
                1u8 << clock.weekday_zero_mon()
            } else {
                r.weekdays.0
            };
            pkts.push(Self::packet_schedule(r.hour, r.minute, true, days, true).to_vec());
        } else {
            pkts.push(Self::packet_schedule(0, 0, true, 0, false).to_vec());
        }

        pkts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flaris_core::WeekdayMask;

    #[test]
    fn elk_power_and_bleddm_rgb_packets_are_exact() {
        let on = ElkBledomDevice::packet_power(true);
        let off = ElkBledomDevice::packet_power(false);
        assert_eq!(on, [0x7e, 0x04, 0x04, 0xf0, 0x00, 0x01, 0xff, 0x00, 0xef]);
        assert_eq!(off, [0x7e, 0x04, 0x04, 0x00, 0x00, 0x00, 0xff, 0x00, 0xef]);

        let rgb_dm = ElkBledomDevice::packet_rgb_for(ProtocolKind::ElkBleddm, Rgb::new(0xFF, 0x5C, 0x7C));
        assert_eq!(rgb_dm, [0x7e, 0x00, 0x05, 0x03, 0xFF, 0x5C, 0x7C, 0x00, 0xef]);
    }

    #[test]
    fn elk_hardware_timer_and_rtc_sync_encode_exact_bytes() {
        let dev = ElkBledomDevice::new_variant(ProtocolKind::ElkBleddm);
        let clock = LocalClock {
            year: 2026,
            month: 12,
            day: 26,
            hour: 16,
            minute: 45,
            second: 12,
            weekday_1_mon: 6, // Saturday
        };
        let off_rule = ScheduleRule {
            id: "r1".into(),
            name: "Выкл".into(),
            enabled: true,
            target_device_or_group_id: "AA:BB".into(),
            hour: 23,
            minute: 30,
            weekdays: WeekdayMask::EVERY_DAY,
            action: ScheduleAction::PowerOff,
        };
        let pkts = dev.encode_hardware_schedules(clock, &[off_rule], None);
        assert_eq!(pkts.len(), 3);
        assert_eq!(pkts[0], vec![0x7e, 0x00, 0x83, 16, 45, 12, 6, 0x00, 0xef]);
        assert_eq!(pkts[1], vec![0x7e, 0x00, 0x82, 0, 0, 0x00, 0x00, 0x00, 0xef]); // ON disarmed
        assert_eq!(pkts[2], vec![0x7e, 0x00, 0x82, 23, 30, 0x00, 0x01, 0xFF, 0xef]); // OFF armed everyday
    }

    #[test]
    fn elk_bleddm_exposes_22_authentic_firmware_scenes() {
        let dev = ElkBledomDevice::new_variant(ProtocolKind::ElkBleddm);
        let scenes = dev.firmware_scenes();
        assert_eq!(scenes.len(), 22);
        assert_eq!(scenes[0].id, 0x87);
        assert_eq!(scenes[0].key, "elk_jump_rgb");
    }
}
