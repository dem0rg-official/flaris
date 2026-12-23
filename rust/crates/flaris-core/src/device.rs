use serde::{Deserialize, Serialize};

use crate::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProtocolKind {
    /// `wl.smartled` (ELK-BLEDOM and compatible 9-byte 0x7e..0xef controllers).
    ElkBledom,
    /// `com.zengge.blev2` (Zengge / Magic Home / LEDnetWF / IOTWF / IOTBT).
    ZenggeLednetWf,
    /// Unrecognized device.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCapabilities {
    pub supports_rgb: bool,
    pub supports_cct: bool,
    pub supports_addressable: bool,
    pub default_pixel_count: u16,
    pub supports_hardware_schedule: bool,
}

impl DeviceCapabilities {
    pub fn for_protocol(protocol: ProtocolKind) -> Self {
        match protocol {
            ProtocolKind::ElkBledom => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                default_pixel_count: 24,
                supports_hardware_schedule: false,
            },
            ProtocolKind::ZenggeLednetWf => Self {
                supports_rgb: true,
                supports_cct: true,
                supports_addressable: true,
                default_pixel_count: 30,
                supports_hardware_schedule: true,
            },
            ProtocolKind::Unknown => Self {
                supports_rgb: true,
                supports_cct: false,
                supports_addressable: false,
                default_pixel_count: 16,
                supports_hardware_schedule: false,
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
