use serde::{Deserialize, Serialize};

use crate::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProtocolKind {
    /// `com.zengge.blev2` (Zengge / Magic Home / Surplife / LEDnetWF / IOTWF / IOTBT RGBIC).
    ZenggeLednetWf,
    /// `ELK-BLEDDM` 9-byte `0x7e..0xef` controller (22 firmware effects, 300ms settle pacing, RTC + ON/OFF timers).
    ElkBleddm,
    /// `ELK-BLEDOB` 9-byte `0x7e..0xef` controller (100ms settle pacing, RTC + ON/OFF timers).
    ElkBledob,
    /// Standard `ELK-BLEDOM` / `ELK-BLE` / `ELK-BULB` / `LED-*` / `JACKYLED` 9-byte `0x7e..0xef` controller.
    ElkBledom,
    /// `MELK-*` / `MODELX*` / StripX 9-byte `0x7e..0xef` controller (uses effect subtype `0x06` + MELK modes).
    MelkStrip,
    /// `Triones` / `HappyLighting` / `QHM-*` / `LEDBlue` (`0xCC`/`0x56`/`0xBB` on `ffd5`/`ffd9`, 20 modes `0x25..0x38`).
    Triones,
    /// `SP110E` / `SP105E` / `SP107E` / `SP611E` (BanlanX / LED Hue SPI addressable 4-byte protocol on `ffe0`/`ffe1`).
    Sp110e,
    /// `BJ_LED` / `BJ-LED` / MohuanLED (`0x69 0x96` protocol, 16 built-in modes).
    BjLed,
    /// `Govee_*` / `ihoment_*` / `GBK_*` (20-byte XOR-checksummed BLE frames, RGB + brightness).
    GoveeBle,
    /// Unrecognized BLE device.
    Unknown,
}

impl ProtocolKind {
    pub fn display_label(self) -> &'static str {
        match self {
            ProtocolKind::ZenggeLednetWf => "LEDnetWF / Zengge",
            ProtocolKind::ElkBleddm => "ELK-BLEDDM",
            ProtocolKind::ElkBledob => "ELK-BLEDOB",
            ProtocolKind::ElkBledom => "ELK-BLEDOM",
            ProtocolKind::MelkStrip => "MELK / StripX",
            ProtocolKind::Triones => "Triones",
            ProtocolKind::Sp110e => "SP110E / BanlanX",
            ProtocolKind::BjLed => "BJ_LED",
            ProtocolKind::GoveeBle => "Govee BLE",
            ProtocolKind::Unknown => "BLE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCapabilities {
    pub supports_rgb: bool,
    pub supports_cct: bool,
    pub supports_addressable: bool,
    pub supports_firmware_effects: bool,
    pub supports_effect_speed: bool,
    pub supports_scene_custom_palette: bool,
    pub supports_scene_direction: bool,
    pub supports_ic_config: bool,
    pub supports_color_order: bool,
    pub supports_hardware_schedule: bool,
    /// Number of hardware timer slots inside the controller chip (e.g. 6 for Zengge, 2 for ELK: 1 ON + 1 OFF, 0 if none).
    pub hardware_schedule_slots: u8,
    pub supports_hardware_sunrise: bool,
    pub default_pixel_count: u16,
    /// Required inter-command settle delay in milliseconds (e.g. 300ms for ELK-BLEDDM to prevent dropped frames).
    pub command_settle_ms: u16,
}

impl DeviceCapabilities {
    pub fn for_protocol(protocol: ProtocolKind) -> Self {
        match protocol {
            ProtocolKind::ZenggeLednetWf => Self {
                supports_rgb: true,
                supports_cct: true,
                supports_addressable: true,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: true,
                supports_scene_direction: true,
                supports_ic_config: true,
                supports_color_order: true,
                supports_hardware_schedule: true,
                hardware_schedule_slots: 6,
                supports_hardware_sunrise: true,
                default_pixel_count: 30,
                command_settle_ms: 25,
            },
            ProtocolKind::ElkBleddm => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: true,
                supports_hardware_schedule: true,
                hardware_schedule_slots: 2,
                supports_hardware_sunrise: false,
                default_pixel_count: 24,
                command_settle_ms: 300,
            },
            ProtocolKind::ElkBledob => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: true,
                supports_hardware_schedule: true,
                hardware_schedule_slots: 2,
                supports_hardware_sunrise: false,
                default_pixel_count: 24,
                command_settle_ms: 110,
            },
            ProtocolKind::ElkBledom => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: true,
                supports_hardware_schedule: true,
                hardware_schedule_slots: 2,
                supports_hardware_sunrise: false,
                default_pixel_count: 24,
                command_settle_ms: 45,
            },
            ProtocolKind::MelkStrip => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: true,
                supports_hardware_schedule: true,
                hardware_schedule_slots: 2,
                supports_hardware_sunrise: false,
                default_pixel_count: 24,
                command_settle_ms: 50,
            },
            ProtocolKind::Triones => Self {
                supports_rgb: true,
                supports_cct: true,
                supports_addressable: false,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: true,
                supports_hardware_schedule: false,
                hardware_schedule_slots: 0,
                supports_hardware_sunrise: false,
                default_pixel_count: 20,
                command_settle_ms: 35,
            },
            ProtocolKind::Sp110e => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: true,
                supports_color_order: true,
                supports_hardware_schedule: false,
                hardware_schedule_slots: 0,
                supports_hardware_sunrise: false,
                default_pixel_count: 60,
                command_settle_ms: 35,
            },
            ProtocolKind::BjLed => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: true,
                supports_effect_speed: true,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: true,
                supports_hardware_schedule: false,
                hardware_schedule_slots: 0,
                supports_hardware_sunrise: false,
                default_pixel_count: 20,
                command_settle_ms: 40,
            },
            ProtocolKind::GoveeBle => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: false,
                supports_effect_speed: false,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: false,
                supports_hardware_schedule: false,
                hardware_schedule_slots: 0,
                supports_hardware_sunrise: false,
                default_pixel_count: 20,
                command_settle_ms: 35,
            },
            ProtocolKind::Unknown => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                supports_firmware_effects: false,
                supports_effect_speed: false,
                supports_scene_custom_palette: false,
                supports_scene_direction: false,
                supports_ic_config: false,
                supports_color_order: true,
                supports_hardware_schedule: false,
                hardware_schedule_slots: 0,
                supports_hardware_sunrise: false,
                default_pixel_count: 16,
                command_settle_ms: 40,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub advertised_name: String,
    pub protocol: ProtocolKind,
    pub capabilities: DeviceCapabilities,
    pub state: ConnectionState,
    pub rssi: i16,
    pub is_mock: bool,
    pub power_on: bool,
    pub brightness: u8,
    pub current_color: Rgb,
    pub pixel_count: u16,
    pub group_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceGroup {
    pub id: String,
    pub name: String,
    pub room_icon: String,
    pub device_ids: Vec<String>,
}
