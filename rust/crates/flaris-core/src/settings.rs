use serde::{Deserialize, Serialize};

use crate::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
    Amoled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentPalette {
    SystemDynamic,
    Monochrome,
    FlarisCoral,
    AuroraCyan,
    ElectricViolet,
    SolarAmber,
    EmeraldMint,
    CrimsonRose,
    OceanCobalt,
    NordicSlate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorOrder {
    Rgb,
    Rbg,
    Grb,
    Gbr,
    Brg,
    Bgr,
}

impl ColorOrder {
    pub fn remap(self, c: Rgb) -> Rgb {
        match self {
            ColorOrder::Rgb => c,
            ColorOrder::Rbg => Rgb::new(c.r, c.b, c.g),
            ColorOrder::Grb => Rgb::new(c.g, c.r, c.b),
            ColorOrder::Gbr => Rgb::new(c.g, c.b, c.r),
            ColorOrder::Brg => Rgb::new(c.b, c.r, c.g),
            ColorOrder::Bgr => Rgb::new(c.b, c.g, c.r),
        }
    }

    pub fn code(self) -> u8 {
        match self {
            ColorOrder::Rgb => 0x00,
            ColorOrder::Rbg => 0x01,
            ColorOrder::Grb => 0x02,
            ColorOrder::Gbr => 0x03,
            ColorOrder::Brg => 0x04,
            ColorOrder::Bgr => 0x05,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StripHardwareConfig {
    pub ic_type: u8,
    pub color_order: ColorOrder,
    pub leds_per_segment: u16,
    pub segment_count: u8,
}

impl Default for StripHardwareConfig {
    fn default() -> Self {
        Self {
            ic_type: 0x05, // IC2811F
            color_order: ColorOrder::Rgb,
            leds_per_segment: 148,
            segment_count: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme_mode: ThemeMode,
    pub accent_palette: AccentPalette,
    pub sync_accent_with_strip: bool,
    pub frosted_glass_enabled: bool,
    pub gamma: f32,
    pub recent_colors: Vec<Rgb>,
    #[serde(default)]
    pub hardware_config: StripHardwareConfig,
    /// `"system"`, `"ru"`, or `"en"`.
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_language() -> String {
    "system".into()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::System,
            accent_palette: AccentPalette::SystemDynamic,
            sync_accent_with_strip: false,
            frosted_glass_enabled: false,
            gamma: 2.2,
            recent_colors: vec![
                Rgb::from_hex(0xFF4D79),
                Rgb::from_hex(0xFFB84D),
                Rgb::from_hex(0x38E8FF),
                Rgb::from_hex(0x9D6BFF),
                Rgb::from_hex(0x32E875),
                Rgb::from_hex(0xFFFFFF),
            ],
            hardware_config: StripHardwareConfig::default(),
            language: default_language(),
        }
    }
}
