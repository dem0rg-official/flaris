use flaris_core::{Cct, DeviceCapabilities, PixelBuffer, ProtocolKind, Rgb};

use crate::LedDevice;

/// `wl.smartled` / ELK-BLEDOM BLE GATT UUIDs.
pub const SERVICE_UUID: &str = "0000fff0-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID_PRIMARY: &str = "0000fff3-0000-1000-8000-00805f9b34fb";
pub const WRITE_UUID_ALT: &str = "0000ffe1-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_UUID_PRIMARY: &str = "0000fff4-0000-1000-8000-00805f9b34fb";
pub const NOTIFY_UUID_ALT: &str = "0000ffe2-0000-1000-8000-00805f9b34fb";

/// Driver for `wl.smartled` / ELK-BLEDOM 9-byte (`0x7e ... 0xef`) controllers.
#[derive(Debug, Clone, Default)]
pub struct ElkBledomDevice {
    use_alt_characteristics: bool,
}

impl ElkBledomDevice {
    pub fn new() -> Self {
        Self {
            use_alt_characteristics: false,
        }
    }

    pub fn with_alt_characteristics(mut self, alt: bool) -> Self {
        self.use_alt_characteristics = alt;
        self
    }

    /// 9-byte power command (`0x7e 0x04 0x04 ... 0xef`).
    pub fn packet_power(on: bool) -> [u8; 9] {
        if on {
            [0x7e, 0x04, 0x04, 0xf0, 0x00, 0x01, 0xff, 0x00, 0xef]
        } else {
            [0x7e, 0x04, 0x04, 0x00, 0x00, 0x00, 0xff, 0x00, 0xef]
        }
    }

    /// 9-byte RGB color command (`0x7e 0x07 0x05 0x03 R G B 0x10 0xef`).
    pub fn packet_rgb(rgb: Rgb) -> [u8; 9] {
        [0x7e, 0x07, 0x05, 0x03, rgb.r, rgb.g, rgb.b, 0x10, 0xef]
    }

    /// 9-byte brightness command (`0x7e 0x04 0x01 LEVEL 0xff 0xff 0xff 0x00 0xef`), `percent` in `0..=100`.
    pub fn packet_brightness(percent: u8) -> [u8; 9] {
        let level = percent.min(100);
        [0x7e, 0x04, 0x01, level, 0xff, 0xff, 0xff, 0x00, 0xef]
    }

    /// 9-byte built-in effect command (`mode` typically `0x80..=0x9c`).
    pub fn packet_effect(mode: u8) -> [u8; 9] {
        let clamped = if mode < 0x80 {
            0x80 + (mode % 29)
        } else {
            mode.min(0x9c)
        };
        [0x7e, 0x05, 0x03, clamped, 0x03, 0xff, 0xff, 0x00, 0xef]
    }

    /// 9-byte effect speed command (`speed` in `0..=100`).
    pub fn packet_speed(speed: u8) -> [u8; 9] {
        [0x7e, 0x04, 0x02, speed.min(100), 0xff, 0xff, 0xff, 0x00, 0xef]
    }

    fn brightness_to_percent(brightness: u8) -> u8 {
        ((brightness as u16 * 100) / 255) as u8
    }
}

impl LedDevice for ElkBledomDevice {
    fn protocol(&self) -> ProtocolKind {
        ProtocolKind::ElkBledom
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::for_protocol(ProtocolKind::ElkBledom)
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

    fn encode_power(&self, on: bool) -> Vec<Vec<u8>> {
        vec![Self::packet_power(on).to_vec()]
    }

    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>> {
        let scaled = rgb.scale(brightness);
        vec![Self::packet_rgb(scaled).to_vec()]
    }

    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>> {
        vec![Self::packet_brightness(Self::brightness_to_percent(brightness)).to_vec()]
    }

    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>> {
        // ELK-BLEDOM strips are RGB-only, so emulate CCT smoothly via RGB.
        let approx = Cct::new(kelvin, brightness).to_rgb();
        vec![Self::packet_rgb(approx).to_vec()]
    }

    fn encode_builtin_effect(&self, effect_id: u8, speed: u8, brightness: u8) -> Vec<Vec<u8>> {
        vec![
            Self::packet_effect(effect_id).to_vec(),
            Self::packet_speed(speed).to_vec(),
            Self::packet_brightness(Self::brightness_to_percent(brightness)).to_vec(),
        ]
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        // Single-zone fallback: compute smooth average color from the pixel buffer.
        let avg = PixelBuffer {
            pixels: pixels.to_vec(),
        }
        .average_color()
        .scale(brightness);
        vec![Self::packet_rgb(avg).to_vec()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elk_power_packets_have_valid_9_byte_framing() {
        let on = ElkBledomDevice::packet_power(true);
        let off = ElkBledomDevice::packet_power(false);
        assert_eq!(on.len(), 9);
        assert_eq!(off.len(), 9);
        assert_eq!(on[0], 0x7e);
        assert_eq!(on[8], 0xef);
        assert_eq!(on[3], 0xf0);
        assert_eq!(on[5], 0x01);
        assert_eq!(off[0], 0x7e);
        assert_eq!(off[8], 0xef);
        assert_eq!(off[3], 0x00);
        assert_eq!(off[5], 0x00);
    }

    #[test]
    fn elk_rgb_packet_encodes_exact_channels() {
        let pkt = ElkBledomDevice::packet_rgb(Rgb::new(0xFF, 0x5C, 0x7C));
        assert_eq!(pkt, [0x7e, 0x07, 0x05, 0x03, 0xFF, 0x5C, 0x7C, 0x10, 0xef]);
    }

    #[test]
    fn elk_brightness_and_speed_clamp_to_100() {
        assert_eq!(ElkBledomDevice::packet_brightness(150)[3], 100);
        assert_eq!(ElkBledomDevice::packet_speed(200)[3], 100);
    }

    #[test]
    fn elk_effect_clamps_to_valid_range() {
        let pkt = ElkBledomDevice::packet_effect(0x87);
        assert_eq!(pkt, [0x7e, 0x05, 0x03, 0x87, 0x03, 0xff, 0xff, 0x00, 0xef]);
        let mapped = ElkBledomDevice::packet_effect(5);
        assert_eq!(mapped[3], 0x85);
    }
}
