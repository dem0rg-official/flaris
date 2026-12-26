pub mod bj_led;
pub mod detector;
pub mod elk_bledom;
pub mod govee_ble;
pub mod sp110e;
pub mod triones;
pub mod zengge_lednetwf;
pub mod zengge_scenes;

use flaris_core::{DeviceCapabilities, FirmwareSceneMeta, LocalClock, ProtocolKind, Rgb, ScheduleRule};

pub use bj_led::BjLedDevice;
pub use detector::{detect_protocol, detect_protocol_full};
pub use elk_bledom::ElkBledomDevice;
pub use govee_ble::GoveeBleDevice;
pub use sp110e::Sp110eDevice;
pub use triones::TrionesDevice;
pub use zengge_lednetwf::ZenggeLednetWfDevice;
pub use zengge_scenes::{find_zengge_scene, scene_palette_rgbs, ZenggeFirmwareScene, ZENGGE_FIRMWARE_SCENES};

/// Live status parsed from a controller's BLE GATT notification (e.g. Zengge `EA 81`, ELK `7E .. 01`, Triones `66 ..`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceStatusUpdate {
    pub power_on: Option<bool>,
    pub brightness: Option<u8>,
    pub color: Option<Rgb>,
}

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

    /// Parses an incoming BLE notification from the strip to synchronize real physical power/color state.
    fn parse_notification(&self, _data: &[u8]) -> Option<DeviceStatusUpdate> {
        None
    }

    /// Authentic native firmware scenes/effects belonging strictly to this controller's firmware.
    fn firmware_scenes(&self) -> Vec<FirmwareSceneMeta> {
        Vec::new()
    }

    fn encode_power(&self, on: bool) -> Vec<Vec<u8>>;
    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>>;
    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>>;
    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>>;
    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, brightness: u8) -> Vec<Vec<u8>>;

    /// Dedicated speed-only command for controllers that adjust speed WITHOUT restarting the active effect.
    /// Returns `None` if speed must be sent inside the full scene command (e.g. Zengge `0xE1 0x01`).
    fn encode_effect_speed(&self, _speed_pct: u8) -> Option<Vec<Vec<u8>>> {
        None
    }

    /// Plays a firmware scene identified by its unique `scene_key` from `firmware_scenes()`.
    fn encode_firmware_scene(
        &self,
        scene_key: &str,
        speed_pct: u8,
        brightness: u8,
        _direction: Option<u8>,
        _custom_palette: &[Rgb],
    ) -> Vec<Vec<u8>> {
        if let Some(meta) = self.firmware_scenes().into_iter().find(|s| s.key == scene_key) {
            self.encode_builtin_effect(meta.id, speed_pct, brightness)
        } else {
            Vec::new()
        }
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>>;

    /// Hardware real-time clock sync for controllers with onboard RTC/schedules.
    fn encode_time_sync(&self, _clock: LocalClock) -> Option<Vec<u8>> {
        None
    }

    /// Programs hardware schedules (and optional one-shot sleep OFF timer) directly into the chip.
    /// Automatically prepends a hardware RTC sync packet when supported.
    fn encode_hardware_schedules(
        &self,
        _clock: LocalClock,
        _rules: &[ScheduleRule],
        _sleep_off: Option<LocalClock>,
    ) -> Vec<Vec<u8>> {
        Vec::new()
    }

    /// Optional IC/LED/Color-Order hardware setup for addressable RGBIC/SPI strips.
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
        ProtocolKind::ZenggeLednetWf => Box::new(ZenggeLednetWfDevice::new()),
        ProtocolKind::ElkBleddm => Box::new(ElkBledomDevice::new_variant(ProtocolKind::ElkBleddm)),
        ProtocolKind::ElkBledob => Box::new(ElkBledomDevice::new_variant(ProtocolKind::ElkBledob)),
        ProtocolKind::ElkBledom => Box::new(ElkBledomDevice::new_variant(ProtocolKind::ElkBledom)),
        ProtocolKind::MelkStrip => Box::new(ElkBledomDevice::new_variant(ProtocolKind::MelkStrip)),
        ProtocolKind::Triones => Box::new(TrionesDevice::new()),
        ProtocolKind::Sp110e => Box::new(Sp110eDevice::new()),
        ProtocolKind::BjLed => Box::new(BjLedDevice::new()),
        ProtocolKind::GoveeBle => Box::new(GoveeBleDevice::new()),
        ProtocolKind::Unknown => Box::new(ElkBledomDevice::new_variant(ProtocolKind::ElkBledom)),
    }
}
