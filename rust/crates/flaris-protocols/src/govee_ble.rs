use flaris_core::{Cct, DeviceCapabilities, PixelBuffer, ProtocolKind, Rgb};

use crate::{DeviceStatusUpdate, LedDevice};

/// Govee BLE GATT UUIDs (`ihoment_*`, `Govee_*`, `GBK_*`).
pub const SERVICE_UUID: &str = "00010203-0405-0607-0809-0a0b0c0d1910";
pub const WRITE_UUID: &str = "00010203-0405-0607-0809-0a0b0c0d2b11";
pub const NOTIFY_UUID: &str = "00010203-0405-0607-0809-0a0b0c0d2b10";

#[derive(Debug, Clone, Default)]
pub struct GoveeBleDevice;

impl GoveeBleDevice {
    pub fn new() -> Self {
        Self
    }

    /// Builds a 20-byte Govee BLE command frame with XOR checksum in byte 19.
    pub fn build_frame(cmd: u8, payload: &[u8]) -> Vec<u8> {
        let mut frame = vec![0u8; 20];
        frame[0] = 0x33;
        frame[1] = cmd;
        for (i, &b) in payload.iter().take(17).enumerate() {
            frame[2 + i] = b;
        }
        let mut xor = 0u8;
        for &b in &frame[0..19] {
            xor ^= b;
        }
        frame[19] = xor;
        frame
    }
}

impl LedDevice for GoveeBleDevice {
    fn protocol(&self) -> ProtocolKind {
        ProtocolKind::GoveeBle
    }

    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities::for_protocol(ProtocolKind::GoveeBle)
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
        let mut frame = vec![0u8; 20];
        frame[0] = 0xAA;
        frame[1] = 0x01;
        frame[19] = 0xAA ^ 0x01;
        vec![frame]
    }

    fn parse_notification(&self, data: &[u8]) -> Option<DeviceStatusUpdate> {
        if data.len() >= 4 && data[0] == 0xAA && data[1] == 0x01 {
            return Some(DeviceStatusUpdate {
                power_on: Some(data[2] == 0x01),
                brightness: None,
                color: None,
            });
        }
        None
    }

    fn encode_power(&self, on: bool) -> Vec<Vec<u8>> {
        vec![Self::build_frame(0x01, &[if on { 0x01 } else { 0x00 }])]
    }

    fn encode_rgb(&self, rgb: Rgb, brightness: u8) -> Vec<Vec<u8>> {
        vec![
            Self::build_frame(0x05, &[0x02, rgb.r, rgb.g, rgb.b]),
            Self::build_frame(0x04, &[brightness]),
        ]
    }

    fn encode_brightness(&self, brightness: u8) -> Vec<Vec<u8>> {
        vec![Self::build_frame(0x04, &[brightness])]
    }

    fn encode_cct(&self, kelvin: u16, brightness: u8) -> Vec<Vec<u8>> {
        let rgb = Cct::new(kelvin, 255).to_rgb();
        self.encode_rgb(rgb, brightness)
    }

    fn encode_builtin_effect(&self, _effect_id: u8, _speed: u8, _brightness: u8) -> Vec<Vec<u8>> {
        Vec::new()
    }

    fn encode_pixels(&self, pixels: &[Rgb], brightness: u8) -> Vec<Vec<u8>> {
        let avg = PixelBuffer {
            pixels: pixels.to_vec(),
        }
        .average_color();
        self.encode_rgb(avg, brightness)
    }
}
