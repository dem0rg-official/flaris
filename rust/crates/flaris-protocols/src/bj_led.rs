use flaris_core::{Cct, DeviceCapabilities, FirmwareSceneMeta, PixelBuffer, ProtocolKind, Rgb};

use crate::LedDevice;

/// BJ_LED / MohuanLED BLE GATT UUIDs.
pub const SERVICE_UUID: &str = "0000ee01-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID: &str = "0000ee02-0000-1000-8000-00805f9b34fb";

struct BjEffectDef {
    id: u8,
    key: &'static str,
    name_ru: &'static str,
    name_en: &'static str,
    category: &'static str,
    style: &'static str,
    palette: &'static [u32],
}

/// Official 16 modes (`0x00..=0x0F`) of BJ_LED / MohuanLED controllers (`69 96 03 03 mode speed`).
const BJ_LED_EFFECTS: &[BjEffectDef] = &[
    BjEffectDef { id: 0x00, key: "bj_fade_7", name_ru: "Перелив 7 цветов", name_en: "7-Color Fade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9] },
    BjEffectDef { id: 0x01, key: "bj_jump_rgb", name_ru: "Переключение RGB", name_en: "RGB Jump", category: "jump", style: "jump", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
    BjEffectDef { id: 0x02, key: "bj_jump_7", name_ru: "Переключение 7 цветов", name_en: "7-Color Jump", category: "jump", style: "jump", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
    BjEffectDef { id: 0x03, key: "bj_fade_rgb", name_ru: "Перелив RGB", name_en: "RGB Fade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
    BjEffectDef { id: 0x04, key: "bj_breathe_r", name_ru: "Дыхание Красный", name_en: "Red Breathing", category: "breathe", style: "breathe", palette: &[0xFF1744] },
    BjEffectDef { id: 0x05, key: "bj_breathe_g", name_ru: "Дыхание Зелёный", name_en: "Green Breathing", category: "breathe", style: "breathe", palette: &[0x00E676] },
    BjEffectDef { id: 0x06, key: "bj_breathe_b", name_ru: "Дыхание Синий", name_en: "Blue Breathing", category: "breathe", style: "breathe", palette: &[0x2979FF] },
    BjEffectDef { id: 0x07, key: "bj_breathe_y", name_ru: "Дыхание Жёлтый", name_en: "Yellow Breathing", category: "breathe", style: "breathe", palette: &[0xFFD600] },
    BjEffectDef { id: 0x08, key: "bj_breathe_c", name_ru: "Дыхание Бирюзовый", name_en: "Cyan Breathing", category: "breathe", style: "breathe", palette: &[0x00E5FF] },
    BjEffectDef { id: 0x09, key: "bj_breathe_m", name_ru: "Дыхание Пурпурный", name_en: "Purple Breathing", category: "breathe", style: "breathe", palette: &[0xD500F9] },
    BjEffectDef { id: 0x0A, key: "bj_breathe_w", name_ru: "Дыхание Белый", name_en: "White Breathing", category: "breathe", style: "breathe", palette: &[0xFFFFFF] },
    BjEffectDef { id: 0x0B, key: "bj_fade_rg", name_ru: "Перелив Красный–Зелёный", name_en: "Red–Green Fade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676] },
    BjEffectDef { id: 0x0C, key: "bj_fade_rb", name_ru: "Перелив Красный–Синий", name_en: "Red–Blue Fade", category: "fade", style: "fade", palette: &[0xFF1744, 0x2979FF] },
    BjEffectDef { id: 0x0D, key: "bj_fade_gb", name_ru: "Перелив Зелёный–Синий", name_en: "Green–Blue Fade", category: "fade", style: "fade", palette: &[0x00E676, 0x2979FF] },
    BjEffectDef { id: 0x0E, key: "bj_strobe_7", name_ru: "Стробоскоп 7 цветов", name_en: "7-Color Strobe", category: "strobe", style: "strobe", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0xFFFFFF] },
    BjEffectDef { id: 0x0F, key: "bj_strobe_w", name_ru: "Вспышки Белый", name_en: "White Strobe", category: "strobe", style: "strobe", palette: &[0xFFFFFF] },
];

#[derive(Debug, Clone, Default)]
pub struct BjLedDevice;

impl BjLedDevice {
    pub fn new() -> Self {
        Self
    }
}

impl LedDevice for BjLedDevice {
    fn protocol(&self) -> ProtocolKind {
        ProtocolKind::BjLed
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::for_protocol(ProtocolKind::BjLed)
    }

    fn service_uuid(&self) -> &'static str {
        SERVICE_UUID
    }

    fn write_uuid(&self) -> &'static str {
        WRITE_UUID
    }

    fn notify_uuid(&self) -> Option<&'static str> {
        None
    }

    fn firmware_scenes(&self) -> Vec<FirmwareSceneMeta> {
        BJ_LED_EFFECTS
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
        if on {
            vec![vec![0x69, 0x96, 0x06, 0x01, 0x01]]
        } else {
            vec![vec![0x69, 0x96, 0x02, 0x01, 0x00]]
        }
    }

    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>> {
        let s = rgb.scale(brightness);
        vec![vec![0x69, 0x96, 0x05, 0x02, s.r, s.g, s.b, 0x7F]]
    }

    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>> {
        let pct = ((brightness as u16 * 100) / 255).clamp(1, 100) as u8;
        vec![vec![0x69, 0x96, 0x04, 0x01, pct]]
    }

    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>> {
        let rgb = Cct::new(kelvin, brightness).to_rgb();
        vec![vec![0x69, 0x96, 0x05, 0x02, rgb.r, rgb.g, rgb.b, 0x7F]]
    }

    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, _brightness: u8) -> Vec<Vec<u8>> {
        // BJ_LED speed byte: 0x01 = fastest .. 0x0A = slowest
        let s = speed.clamp(1, 100);
        let wire_speed = (1 + ((100 - s) as u16 * 9) / 99) as u8;
        vec![vec![0x69, 0x96, 0x03, 0x03, effect_id.min(0x0F), wire_speed]]
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        let avg = PixelBuffer {
            pixels: pixels.to_vec(),
        }
        .average_color();
        self.encode_rgb(avg, brightness)
    }
}
