use flaris_core::{Cct, DeviceCapabilities, FirmwareSceneMeta, PixelBuffer, ProtocolKind, Rgb};

use crate::LedDevice;

/// SP110E / SP105E / SP107E / BanlanX SPI Addressable BLE GATT UUIDs.
pub const SERVICE_UUID: &str = "0000ffe0-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID: &str = "0000ffe1-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_UUID: &str = "0000ffe2-0000-1000-8000-00805f9b34fb";

struct SpEffectDef {
    id: u8,
    key: &'static str,
    name_ru: &'static str,
    name_en: &'static str,
    category: &'static str,
    style: &'static str,
    palette: &'static [u32],
}

/// Curated addressable firmware patterns on SP110E/SP105E (`id == 0` triggers Auto mode `0x06`).
const SP110E_EFFECTS: &[SpEffectDef] = &[
    SpEffectDef { id: 0, key: "sp_auto", name_ru: "Авто-режим (все 120)", name_en: "Auto Cycle (All 120)", category: "auto", style: "wave", palette: &[0xFF1744, 0xFFD600, 0x00E676, 0x00E5FF, 0x7C4DFF] },
    SpEffectDef { id: 1, key: "sp_rainbow_flow", name_ru: "Поток радуги", name_en: "Rainbow Flow", category: "rainbow", style: "wave", palette: &[0xFF0000, 0xFF9100, 0xFFD600, 0x00E676, 0x00E5FF, 0x7C4DFF] },
    SpEffectDef { id: 2, key: "sp_rainbow_chase", name_ru: "Бегущая радуга", name_en: "Rainbow Chase", category: "rainbow", style: "chase", palette: &[0xFF0000, 0xFFD600, 0x00E676, 0x00E5FF, 0xD500F9] },
    SpEffectDef { id: 5, key: "sp_meteor_7", name_ru: "Метеоры 7 цветов", name_en: "7-Color Meteor", category: "chase", style: "chase", palette: &[0xFF4D79, 0x00E5FF, 0xFFD600] },
    SpEffectDef { id: 10, key: "sp_meteor_white", name_ru: "Белый метеор", name_en: "White Meteor", category: "chase", style: "chase", palette: &[0xFFFFFF, 0x80DEEA] },
    SpEffectDef { id: 14, key: "sp_comet_rgb", name_ru: "Комета RGB", name_en: "RGB Comet", category: "chase", style: "chase", palette: &[0xFF1744, 0x00E676, 0x2979FF] },
    SpEffectDef { id: 22, key: "sp_wave_7", name_ru: "Цветовая волна", name_en: "7-Color Wave", category: "fade", style: "wave", palette: &[0xFF4D79, 0xFF9100, 0x00E5FF, 0x9D6BFF] },
    SpEffectDef { id: 30, key: "sp_stack_7", name_ru: "Накопление", name_en: "Color Stack", category: "chase", style: "chase", palette: &[0x00E676, 0x00E5FF, 0x7C4DFF] },
    SpEffectDef { id: 42, key: "sp_fade_7", name_ru: "Плавный перелив", name_en: "Smooth Crossfade", category: "fade", style: "fade", palette: &[0xFF1744, 0xFFD600, 0x00E676, 0x2979FF, 0xD500F9] },
    SpEffectDef { id: 54, key: "sp_breathe_7", name_ru: "Дыхание 7 цветов", name_en: "7-Color Breathing", category: "breathe", style: "breathe", palette: &[0xFF4D79, 0x9D6BFF, 0x38E8FF] },
    SpEffectDef { id: 66, key: "sp_sparkle_7", name_ru: "Искры и звёзды", name_en: "Twinkle Sparkle", category: "strobe", style: "strobe", palette: &[0xFFFFFF, 0xFFD600, 0x00E5FF] },
    SpEffectDef { id: 78, key: "sp_strobe_7", name_ru: "Стробоскоп 7 цветов", name_en: "7-Color Strobe", category: "strobe", style: "strobe", palette: &[0xFF1744, 0x00E676, 0x2979FF, 0xFFFFFF] },
    SpEffectDef { id: 90, key: "sp_fire_flow", name_ru: "Огненный поток", name_en: "Fire Flow", category: "fade", style: "wave", palette: &[0xFF1744, 0xFF6D00, 0xFFD600] },
    SpEffectDef { id: 102, key: "sp_ocean_wave", name_ru: "Океанская волна", name_en: "Ocean Wave", category: "fade", style: "wave", palette: &[0x00E5FF, 0x2979FF, 0x00F5A0] },
    SpEffectDef { id: 112, key: "sp_neon_chase", name_ru: "Неоновый бег", name_en: "Neon Chase", category: "chase", style: "chase", palette: &[0xFF007F, 0x7C4DFF, 0x00E5FF] },
    SpEffectDef { id: 120, key: "sp_prism_cycle", name_ru: "Призма", name_en: "Prism Cycle", category: "rainbow", style: "wave", palette: &[0xFF4D79, 0xFFB84D, 0x38E8FF, 0x9D6BFF] },
];

#[derive(Debug, Clone, Default)]
pub struct Sp110eDevice;

impl Sp110eDevice {
    pub fn new() -> Self {
        Self
    }
}

impl LedDevice for Sp110eDevice {
    fn protocol(&self) -> ProtocolKind {
        ProtocolKind::Sp110e
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::for_protocol(ProtocolKind::Sp110e)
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

    fn firmware_scenes(&self) -> Vec<FirmwareSceneMeta> {
        SP110E_EFFECTS
            .iter()
            .map(|e| FirmwareSceneMeta {
                id: e.id,
                key: e.key.to_string(),
                name_ru: e.name_ru.to_string(),
                name_en: e.name_en.to_string(),
                category: e.category.to_string(),
                default_speed: 70,
                preview_style: e.style.to_string(),
                preview_palette: e.palette.iter().copied().map(Rgb::from_hex).collect(),
            })
            .collect()
    }

    fn encode_power(&self, on: bool) -> Vec<Vec<u8>> {
        if on {
            vec![vec![0xFA, 0x0E, 0xC7, 0xAA]]
        } else {
            vec![vec![0xB0, 0x4F, 0xC2, 0xAB]]
        }
    }

    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>> {
        vec![
            vec![rgb.r, rgb.g, rgb.b, 0x1E],
            vec![brightness, 0x00, 0x00, 0x2A],
        ]
    }

    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>> {
        vec![vec![brightness, 0x00, 0x00, 0x2A]]
    }

    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>> {
        let rgb = Cct::new(kelvin, 255).to_rgb();
        self.encode_rgb(rgb, brightness)
    }

    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, brightness: u8) -> Vec<Vec<u8>> {
        let mode_pkt = if effect_id == 0 {
            vec![0x00, 0x00, 0x00, 0x06] // Auto cycle
        } else {
            vec![effect_id.clamp(1, 120), 0x00, 0x00, 0x02]
        };
        let wire_speed = ((speed.clamp(1, 100) as u16 * 255) / 100) as u8;
        vec![
            mode_pkt,
            vec![wire_speed, 0x00, 0x00, 0x03],
            vec![brightness, 0x00, 0x00, 0x2A],
        ]
    }

    fn encode_effect_speed(&self, speed_pct: u8) -> Option<Vec<Vec<u8>>> {
        let wire_speed = ((speed_pct.clamp(1, 100) as u16 * 255) / 100) as u8;
        Some(vec![vec![wire_speed, 0x00, 0x00, 0x03]])
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        let avg = PixelBuffer {
            pixels: pixels.to_vec(),
        }
        .average_color();
        self.encode_rgb(avg, brightness)
    }

    fn encode_ic_config(
        &self,
        leds_per_segment: u16,
        segment_count: u8,
        ic_type: u8,
        color_order_code: u8,
    ) -> Vec<Vec<u8>> {
        let total = leds_per_segment
            .saturating_mul(segment_count.max(1) as u16)
            .clamp(1, 1024);
        vec![
            vec![ic_type, 0x00, 0x00, 0x1C],
            vec![color_order_code.min(5), 0x00, 0x00, 0x3C],
            vec![(total >> 8) as u8, (total & 0xFF) as u8, 0x00, 0x2D],
        ]
    }
}
