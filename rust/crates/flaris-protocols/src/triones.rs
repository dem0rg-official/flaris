use flaris_core::{DeviceCapabilities, FirmwareSceneMeta, PixelBuffer, ProtocolKind, Rgb};

use crate::{DeviceStatusUpdate, LedDevice};

/// Triones / HappyLighting / QHM / LEDBlue BLE GATT UUIDs.
pub const SERVICE_UUID: &str = "0000ffd5-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID: &str = "0000ffd9-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_UUID: &str = "0000ffd4-0000-1000-8000-00805f9b34fb";

struct TrionesEffectDef {
    id: u8,
    key: &'static str,
    name_ru: &'static str,
    name_en: &'static str,
    category: &'static str,
    style: &'static str,
    palette: &'static [u32],
}

/// Official 20 built-in modes (`0x25..=0x38`) of Triones / HappyLighting controllers.
const TRIONES_EFFECTS: &[TrionesEffectDef] = &[
    TrionesEffectDef { id: 0x25, key: "tri_fade_7", name_ru: "Перелив 7 цветов", name_en: "7-Color Crossfade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
    TrionesEffectDef { id: 0x26, key: "tri_breathe_r", name_ru: "Дыхание Красный", name_en: "Red Gradual", category: "breathe", style: "breathe", palette: &[0xFF1744] },
    TrionesEffectDef { id: 0x27, key: "tri_breathe_g", name_ru: "Дыхание Зелёный", name_en: "Green Gradual", category: "breathe", style: "breathe", palette: &[0x00E676] },
    TrionesEffectDef { id: 0x28, key: "tri_breathe_b", name_ru: "Дыхание Синий", name_en: "Blue Gradual", category: "breathe", style: "breathe", palette: &[0x2979FF] },
    TrionesEffectDef { id: 0x29, key: "tri_breathe_y", name_ru: "Дыхание Жёлтый", name_en: "Yellow Gradual", category: "breathe", style: "breathe", palette: &[0xFFD600] },
    TrionesEffectDef { id: 0x2A, key: "tri_breathe_c", name_ru: "Дыхание Бирюзовый", name_en: "Cyan Gradual", category: "breathe", style: "breathe", palette: &[0x00E5FF] },
    TrionesEffectDef { id: 0x2B, key: "tri_breathe_m", name_ru: "Дыхание Пурпурный", name_en: "Purple Gradual", category: "breathe", style: "breathe", palette: &[0xD500F9] },
    TrionesEffectDef { id: 0x2C, key: "tri_breathe_w", name_ru: "Дыхание Белый", name_en: "White Gradual", category: "breathe", style: "breathe", palette: &[0xFFFFFF] },
    TrionesEffectDef { id: 0x2D, key: "tri_fade_rg", name_ru: "Перелив Красный–Зелёный", name_en: "Red–Green Fade", category: "fade", style: "fade", palette: &[0xFF1744, 0x00E676] },
    TrionesEffectDef { id: 0x2E, key: "tri_fade_rb", name_ru: "Перелив Красный–Синий", name_en: "Red–Blue Fade", category: "fade", style: "fade", palette: &[0xFF1744, 0x2979FF] },
    TrionesEffectDef { id: 0x2F, key: "tri_fade_gb", name_ru: "Перелив Зелёный–Синий", name_en: "Green–Blue Fade", category: "fade", style: "fade", palette: &[0x00E676, 0x2979FF] },
    TrionesEffectDef { id: 0x30, key: "tri_strobe_7", name_ru: "Стробоскоп 7 цветов", name_en: "7-Color Strobe", category: "strobe", style: "strobe", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
    TrionesEffectDef { id: 0x31, key: "tri_strobe_r", name_ru: "Строб Красный", name_en: "Red Strobe", category: "strobe", style: "strobe", palette: &[0xFF1744] },
    TrionesEffectDef { id: 0x32, key: "tri_strobe_g", name_ru: "Строб Зелёный", name_en: "Green Strobe", category: "strobe", style: "strobe", palette: &[0x00E676] },
    TrionesEffectDef { id: 0x33, key: "tri_strobe_b", name_ru: "Строб Синий", name_en: "Blue Strobe", category: "strobe", style: "strobe", palette: &[0x2979FF] },
    TrionesEffectDef { id: 0x34, key: "tri_strobe_y", name_ru: "Строб Жёлтый", name_en: "Yellow Strobe", category: "strobe", style: "strobe", palette: &[0xFFD600] },
    TrionesEffectDef { id: 0x35, key: "tri_strobe_c", name_ru: "Строб Бирюзовый", name_en: "Cyan Strobe", category: "strobe", style: "strobe", palette: &[0x00E5FF] },
    TrionesEffectDef { id: 0x36, key: "tri_strobe_m", name_ru: "Строб Пурпурный", name_en: "Purple Strobe", category: "strobe", style: "strobe", palette: &[0xD500F9] },
    TrionesEffectDef { id: 0x37, key: "tri_strobe_w", name_ru: "Строб Белый", name_en: "White Strobe", category: "strobe", style: "strobe", palette: &[0xFFFFFF] },
    TrionesEffectDef { id: 0x38, key: "tri_jump_7", name_ru: "Переключение 7 цветов", name_en: "7-Color Jump", category: "jump", style: "jump", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFD600, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
];

#[derive(Debug, Clone, Default)]
pub struct TrionesDevice;

impl TrionesDevice {
    pub fn new() -> Self {
        Self
    }
}

impl LedDevice for TrionesDevice {
    fn protocol(&self) -> ProtocolKind {
        ProtocolKind::Triones
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::for_protocol(ProtocolKind::Triones)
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
        vec![vec![0xEF, 0x01, 0x77]]
    }

    fn parse_notification(&self, data: &[u8]) -> Option<DeviceStatusUpdate> {
        if data.len() >= 12 && data[0] == 0x66 && data[11] == 0x99 {
            let power_on = match data[2] {
                0x23 => Some(true),
                0x24 => Some(false),
                _ => None,
            };
            let color = if data[3] == 0x41 {
                Some(Rgb::new(data[6], data[7], data[8]))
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
        TRIONES_EFFECTS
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
        vec![vec![0xCC, if on { 0x23 } else { 0x24 }, 0x33]]
    }

    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>> {
        let s = rgb.scale(brightness);
        vec![vec![0x56, s.r, s.g, s.b, 0x00, 0xF0, 0xAA]]
    }

    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>> {
        // Triones scales RGB directly for color brightness, or white channel in white mode
        vec![vec![0x56, 0x00, 0x00, 0x00, brightness, 0x0F, 0xAA]]
    }

    fn encode_cct(&self, _kelvin: u16, brightness: u8) -> Vec<Vec<u8>> {
        // Dedicated warm-white channel in Triones RGBW controllers
        vec![vec![0x56, 0x00, 0x00, 0x00, brightness, 0x0F, 0xAA]]
    }

    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, _brightness: u8) -> Vec<Vec<u8>> {
        // Triones speed byte: 0x01 = fastest .. 0x3F = slowest
        let clamped_spd = speed.clamp(1, 100);
        let wire_speed = (1 + ((100 - clamped_spd) as u16 * 62) / 99) as u8;
        vec![vec![0xBB, effect_id.clamp(0x25, 0x38), wire_speed, 0x44]]
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        let avg = PixelBuffer {
            pixels: pixels.to_vec(),
        }
        .average_color();
        self.encode_rgb(avg, brightness)
    }
}
