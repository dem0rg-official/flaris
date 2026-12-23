pub mod detector;
pub mod elk_bledom;
pub mod zengge_lednetwf;
pub mod zengge_scenes;

use flaris_core::{DeviceCapabilities, ProtocolKind, Rgb};

pub use detector::{detect_protocol, detect_protocol_full};
pub use elk_bledom::ElkBledomDevice;
pub use zengge_lednetwf::ZenggeLednetWfDevice;
pub use zengge_scenes::{find_zengge_scene, scene_palette_rgbs, ZenggeFirmwareScene, ZENGGE_FIRMWARE_SCENES};

/// Abstract driver trait for all BLE LED strip controllers.
pub trait LedDevice: Send + Sync {
    fn protocol(&self) -> ProtocolKind;
    fn capabilities(&self) -> DeviceCapabilities;
    fn service_uuid(&self) -> &'static str;
    fn write_uuid(&self) -> &'static str;
    fn notify_uuid(&self) -> Option<&'static str>;

    /// Optional packets sent right after connecting to initialize/query state.
    fn handshake_packets(&self) -> Vec<Vec<u8>> {
        Vec::new()
    }

    fn encode_power(&self, on: bool) -> Vec<Vec<u8>>;
    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>>;
    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>>;
    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>>;
    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, brightness: u8) -> Vec<Vec<u8>>;
    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>>;

    /// Optional hardware clock sync for controllers supporting on-device schedules.
    fn encode_time_sync(
        &self,
        _year: u16,
        _month: u8,
        _day: u8,
        _hour: u8,
        _minute: u8,
        _second: u8,
        _weekday: u8,
    ) -> Option<Vec<u8>> {
        None
    }

    /// Optional IC/LED/Color-Order hardware setup for addressable RGBIC strips (e.g. Zengge 0x62).
    fn encode_ic_config(
        &self,
        _leds_per_segment: u16,
        _segment_count: u8,
        _ic_type: u8,
        _color_order_code: u8,
    ) -> Vec<Vec<u8>> {
        Vec::new()
    }
}

/// Factory creating the appropriate `LedDevice` driver for a detected protocol.
pub fn create_driver(protocol: ProtocolKind) -> Box<dyn LedDevice> {
    match protocol {
        ProtocolKind::ElkBledom | ProtocolKind::Unknown => Box::new(ElkBledomDevice::new()),
        ProtocolKind::ZenggeLednetWf => Box::new(ZenggeLednetWfDevice::new()),
    }
}
