use serde::{Deserialize, Serialize};

use crate::{CustomScene, ProtocolKind, Rgb};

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

    pub fn as_str(self) -> &'static str {
        match self {
            ColorOrder::Rgb => "rgb",
            ColorOrder::Rbg => "rbg",
            ColorOrder::Grb => "grb",
            ColorOrder::Gbr => "gbr",
            ColorOrder::Brg => "brg",
            ColorOrder::Bgr => "bgr",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "rbg" => ColorOrder::Rbg,
            "grb" => ColorOrder::Grb,
            "gbr" => ColorOrder::Gbr,
            "brg" => ColorOrder::Brg,
            "bgr" => ColorOrder::Bgr,
            _ => ColorOrder::Rgb,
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
            ic_type: 0x00,
            color_order: ColorOrder::Rgb,
            leds_per_segment: 30,
            segment_count: 1,
        }
    }
}

impl StripHardwareConfig {
    /// Clean, neutral per-protocol default hardware configuration for a brand-new strip.
    pub fn for_protocol(protocol: ProtocolKind) -> Self {
        match protocol {
            ProtocolKind::ZenggeLednetWf => Self {
                ic_type: 0x05, // IC2811F
                color_order: ColorOrder::Rgb,
                leds_per_segment: 30,
                segment_count: 1,
            },
            ProtocolKind::Sp110e => Self {
                ic_type: 0x01, // WS2811 / WS2812B
                color_order: ColorOrder::Grb,
                leds_per_segment: 60,
                segment_count: 1,
            },
            _ => Self {
                ic_type: 0x00,
                color_order: ColorOrder::Rgb,
                leds_per_segment: 1,
                segment_count: 1,
            },
        }
    }
}

/// Individual persisted profile for a single physical BLE strip (keyed by BLE MAC address).
/// Every newly discovered strip gets a clean, empty profile with zero leakage from other strips.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceProfile {
    #[serde(default)]
    pub custom_name: Option<String>,
    #[serde(default)]
    pub hardware_config: StripHardwareConfig,
    #[serde(default = "default_gamma")]
    pub gamma: f32,
    #[serde(default)]
    pub recent_colors: Vec<Rgb>,
    #[serde(default)]
    pub custom_scenes: Vec<CustomScene>,
}

fn default_gamma() -> f32 {
    2.2
}

impl DeviceProfile {
    pub fn clean_for_protocol(protocol: ProtocolKind) -> Self {
        Self {
            custom_name: None,
            hardware_config: StripHardwareConfig::for_protocol(protocol),
            gamma: 2.2,
            recent_colors: Vec::new(),
            custom_scenes: Vec::new(),
        }
    }
}

impl Default for DeviceProfile {
    fn default() -> Self {
        Self::clean_for_protocol(ProtocolKind::Unknown)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme_mode: ThemeMode,
    pub accent_palette: AccentPalette,
    pub sync_accent_with_strip: bool,
    pub frosted_glass_enabled: bool,
    #[serde(default = "default_gamma")]
    pub gamma: f32,
    #[serde(default)]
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
            recent_colors: Vec::new(),
            hardware_config: StripHardwareConfig::default(),
            language: default_language(),
        }
    }
}
