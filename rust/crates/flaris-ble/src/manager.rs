use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use flaris_core::{ConnectionState, DeviceCapabilities, DeviceInfo, ProtocolKind, Rgb};
use flaris_protocols::{
    create_driver, detect_protocol, detect_protocol_full, LedDevice, ZenggeFirmwareScene,
    ZenggeLednetWfDevice,
};
use thiserror::Error;

use crate::queue::{CommandPriority, CommandThrottler};

#[derive(Debug, Error)]
pub enum BleError {
    #[error("device not found: {0}")]
    DeviceNotFound(String),
    #[error("transport error: {0}")]
    Transport(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredPeripheral {
    pub id: String,
    pub name: String,
    pub rssi: i16,
    pub service_uuids: Vec<String>,
    pub manufacturer_ids: Vec<u16>,
    pub is_mock: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GattWrite {
    pub device_id: String,
    pub service_uuid: String,
    pub characteristic_uuid: String,
    pub payload: Vec<u8>,
}

/// Platform BLE transport interface (implemented by Android `BluetoothGatt` bridge).
pub trait BleTransport: Send + Sync {
    fn scan(&self) -> Result<Vec<DiscoveredPeripheral>, BleError>;
    fn connect(&self, device_id: &str) -> Result<(), BleError>;
    fn disconnect(&self, device_id: &str) -> Result<(), BleError>;
    fn write_characteristic(&self, write: GattWrite) -> Result<(), BleError>;
}

struct ManagedDevice {
    info: DeviceInfo,
    driver: Box<dyn LedDevice>,
}

/// High-level BLE device manager with protocol auto-detection, reconnect state, and throttled writes.
pub struct DeviceManager {
    transport: Arc<dyn BleTransport>,
    devices: HashMap<String, ManagedDevice>,
    throttler: CommandThrottler,
}

impl DeviceManager {
    pub fn new(transport: Arc<dyn BleTransport>) -> Self {
        Self {
            transport,
            devices: HashMap::new(),
            throttler: CommandThrottler::new(Duration::from_millis(28)),
        }
    }

    pub fn scan(&mut self) -> Result<Vec<DeviceInfo>, BleError> {
        let found = self.transport.scan()?;
        for p in found {
            self.ingest_discovered(p);
        }
        Ok(self.list_devices())
    }

    pub fn ingest_discovered(&mut self, p: DiscoveredPeripheral) -> DeviceInfo {
        let protocol = detect_protocol_full(&p.name, &p.service_uuids, &p.manufacturer_ids);
        let capabilities = DeviceCapabilities::for_protocol(protocol);
        let mac_suffix: String = p
            .id
            .chars()
            .filter(|c| c.is_ascii_hexdigit())
            .collect::<String>();
        let short_id = if mac_suffix.len() >= 4 {
            mac_suffix[mac_suffix.len() - 4..].to_ascii_uppercase()
        } else {
            p.id.clone()
        };
        let display_name = if p.name.is_empty() || p.name.starts_with("BLE ") {
            match protocol {
                ProtocolKind::ZenggeLednetWf => format!("Контроллер {}", short_id),
                ProtocolKind::ElkBledom => format!("LED-лента {}", short_id),
                ProtocolKind::Unknown => {
                    if p.name.is_empty() {
                        format!("BLE {}", short_id)
                    } else {
                        p.name.clone()
                    }
                }
            }
        } else {
            p.name.clone()
        };
        let entry = self.devices.entry(p.id.clone()).or_insert_with(|| ManagedDevice {
            info: DeviceInfo {
                id: p.id.clone(),
                name: display_name.clone(),
                advertised_name: p.name.clone(),
                protocol,
                capabilities,
                state: ConnectionState::Disconnected,
                rssi: p.rssi,
                is_mock: p.is_mock,
                power_on: true,
                brightness: 220,
                current_color: Rgb::from_hex(0xFF4D79),
                pixel_count: capabilities.default_pixel_count,
                group_id: None,
            },
            driver: create_driver(protocol),
        });
        entry.info.rssi = p.rssi;
        if entry.info.protocol == ProtocolKind::Unknown && protocol != ProtocolKind::Unknown {
            entry.info.protocol = protocol;
            entry.info.capabilities = capabilities;
            entry.info.pixel_count = capabilities.default_pixel_count;
            entry.driver = create_driver(protocol);
            if entry.info.name.starts_with("BLE ") {
                entry.info.name = display_name;
            }
        }
        entry.info.clone()
    }

    /// Called by platform BLE layer once GATT services are discovered on a connected device.
    pub fn on_gatt_ready(&mut self, id: &str, service_uuids: &[String]) -> Result<(), BleError> {
        let (service, write_uuid, handshakes) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            let detected = detect_protocol(&dev.info.advertised_name, service_uuids);
            if detected != ProtocolKind::Unknown && detected != dev.info.protocol {
                dev.info.protocol = detected;
                dev.info.capabilities = DeviceCapabilities::for_protocol(detected);
                dev.info.pixel_count = dev.info.capabilities.default_pixel_count;
                dev.driver = create_driver(detected);
            }
            dev.info.state = ConnectionState::Connected;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.driver.handshake_packets(),
            )
        };
        for pkt in handshakes {
            self.transport.write_characteristic(GattWrite {
                device_id: id.to_string(),
                service_uuid: service.clone(),
                characteristic_uuid: write_uuid.clone(),
                payload: pkt,
            })?;
        }
        Ok(())
    }

    pub fn set_connection_state(&mut self, id: &str, state: ConnectionState) {
        if let Some(dev) = self.devices.get_mut(id) {
            dev.info.state = state;
        }
    }

    pub fn list_devices(&self) -> Vec<DeviceInfo> {
        let mut list: Vec<_> = self.devices.values().map(|d| d.info.clone()).collect();
        // Known LED protocols first, then strongest RSSI
        list.sort_by(|a, b| {
            let a_known = a.protocol != ProtocolKind::Unknown;
            let b_known = b.protocol != ProtocolKind::Unknown;
            b_known
                .cmp(&a_known)
                .then_with(|| b.rssi.cmp(&a.rssi))
                .then_with(|| a.name.cmp(&b.name))
        });
        list
    }

    pub fn get_device(&self, id: &str) -> Option<DeviceInfo> {
        self.devices.get(id).map(|d| d.info.clone())
    }

    pub fn rename_device(&mut self, id: &str, new_name: String) -> Result<(), BleError> {
        let dev = self
            .devices
            .get_mut(id)
            .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
        dev.info.name = new_name;
        Ok(())
    }

    pub fn set_device_group(&mut self, id: &str, group_id: Option<String>) -> Result<(), BleError> {
        let dev = self
            .devices
            .get_mut(id)
            .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
        dev.info.group_id = group_id;
        Ok(())
    }

    pub fn connect(&mut self, id: &str) -> Result<(), BleError> {
        {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.state = ConnectionState::Connecting;
        }
        self.transport.connect(id)?;
        Ok(())
    }

    pub fn disconnect(&mut self, id: &str) -> Result<(), BleError> {
        self.transport.disconnect(id)?;
        if let Some(dev) = self.devices.get_mut(id) {
            dev.info.state = ConnectionState::Disconnected;
        }
        Ok(())
    }

    pub fn set_power(&mut self, id: &str, on: bool) -> Result<(), BleError> {
        let (service, write_uuid, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.power_on = on;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.driver.encode_power(on),
            )
        };
        self.dispatch(id, &service, &write_uuid, packets, CommandPriority::Immediate)
    }

    pub fn set_color(&mut self, id: &str, rgb: Rgb, brightness: u8) -> Result<(), BleError> {
        let (service, write_uuid, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.power_on = true;
            dev.info.current_color = rgb;
            dev.info.brightness = brightness;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.driver.encode_rgb(rgb, brightness),
            )
        };
        self.dispatch(id, &service, &write_uuid, packets, CommandPriority::Coalesced)
    }

    pub fn set_cct(&mut self, id: &str, kelvin: u16, brightness: u8) -> Result<(), BleError> {
        let (service, write_uuid, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.power_on = true;
            dev.info.brightness = brightness;
            dev.info.current_color = flaris_core::Cct::new(kelvin, brightness).to_rgb();
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.driver.encode_cct(kelvin, brightness),
            )
        };
        self.dispatch(id, &service, &write_uuid, packets, CommandPriority::Coalesced)
    }

    pub fn set_hardware_effect(
        &mut self,
        id: &str,
        effect_id: u8,
        speed: u8,
        brightness: u8,
    ) -> Result<(), BleError> {
        let (service, write_uuid, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.power_on = true;
            dev.info.brightness = brightness;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.driver.encode_builtin_effect(effect_id, speed, brightness),
            )
        };
        self.dispatch(id, &service, &write_uuid, packets, CommandPriority::Immediate)
    }

    pub fn set_ic_config(
        &mut self,
        id: &str,
        leds_per_segment: u16,
        segment_count: u8,
        ic_type: u8,
        color_order_code: u8,
    ) -> Result<(), BleError> {
        let (service, write_uuid, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.pixel_count = leds_per_segment.saturating_mul(segment_count as u16).max(1);
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.driver.encode_ic_config(
                    leds_per_segment,
                    segment_count,
                    ic_type,
                    color_order_code,
                ),
            )
        };
        if packets.is_empty() {
            return Ok(());
        }
        self.dispatch(id, &service, &write_uuid, packets, CommandPriority::Immediate)
    }

    pub fn send_pixels(
        &mut self,
        id: &str,
        pixels: &[Rgb],
        brightness: u8,
        total_leds: u16,
        paint_motion: u8,
        paint_speed: u8,
    ) -> Result<(), BleError> {
        let (service, write_uuid, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            let has_lit_pixel = pixels.iter().any(|c| c.r > 0 || c.g > 0 || c.b > 0);
            if has_lit_pixel {
                dev.info.power_on = true;
            }
            dev.info.brightness = brightness;
            if !pixels.is_empty() {
                dev.info.current_color = flaris_core::PixelBuffer {
                    pixels: pixels.to_vec(),
                }
                .average_color();
            }
            let pkts = if dev.info.protocol == ProtocolKind::ZenggeLednetWf {
                ZenggeLednetWfDevice::new().packets_segment_paint(
                    pixels,
                    total_leds,
                    brightness,
                    paint_motion,
                    1,
                    paint_speed,
                )
            } else {
                dev.driver.encode_pixels(pixels, brightness)
            };
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                pkts,
            )
        };
        self.dispatch(id, &service, &write_uuid, packets, CommandPriority::Coalesced)
    }

    pub fn play_zengge_firmware_scene(
        &mut self,
        id: &str,
        scene: &ZenggeFirmwareScene,
        speed_pct: u8,
        brightness: u8,
        direction_override: Option<u8>,
        custom_palette: &[Rgb],
    ) -> Result<(), BleError> {
        let (service, write_uuid, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.power_on = true;
            dev.info.brightness = brightness;
            let pkts = if dev.info.protocol == ProtocolKind::ZenggeLednetWf {
                vec![ZenggeLednetWfDevice::new().packet_segment_scene(
                    scene,
                    speed_pct,
                    brightness,
                    direction_override,
                    custom_palette,
                )]
            } else {
                dev.driver
                    .encode_builtin_effect(scene.id, speed_pct, brightness)
            };
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                pkts,
            )
        };
        self.dispatch(id, &service, &write_uuid, packets, CommandPriority::Immediate)
    }

    pub fn flush_throttled(&mut self) -> Result<(), BleError> {
        let ready = self.throttler.flush_ready(Instant::now());
        for (device_id, packets) in ready {
            if let Some(dev) = self.devices.get(&device_id) {
                let service = dev.driver.service_uuid().to_string();
                let write_uuid = dev.driver.write_uuid().to_string();
                for payload in packets {
                    self.transport.write_characteristic(GattWrite {
                        device_id: device_id.clone(),
                        service_uuid: service.clone(),
                        characteristic_uuid: write_uuid.clone(),
                        payload,
                    })?;
                }
            }
        }
        Ok(())
    }

    fn dispatch(
        &mut self,
        device_id: &str,
        service_uuid: &str,
        write_uuid: &str,
        packets: Vec<Vec<u8>>,
        priority: CommandPriority,
    ) -> Result<(), BleError> {
        if let Some(to_send) = self
            .throttler
            .submit(device_id, packets, priority, Instant::now())
        {
            for payload in to_send {
                self.transport.write_characteristic(GattWrite {
                    device_id: device_id.to_string(),
                    service_uuid: service_uuid.to_string(),
                    characteristic_uuid: write_uuid.to_string(),
                    payload,
                })?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockBleTransport;

    #[test]
    fn scans_connects_and_routes_protocol_packets() {
        let transport = Arc::new(MockBleTransport::with_default_demo_devices());
        let mut mgr = DeviceManager::new(transport.clone());

        let devices = mgr.scan().unwrap();
        assert_eq!(devices.len(), 3);

        mgr.connect("mock:elk:desk").unwrap();
        mgr.on_gatt_ready("mock:elk:desk", &["0000fff0-0000-1000-8000-00805f9b34fb".into()])
            .unwrap();
        mgr.set_power("mock:elk:desk", true).unwrap();
        mgr.set_color("mock:elk:desk", Rgb::new(0xFF, 0x4D, 0x79), 255)
            .unwrap();

        let writes = transport.recorded_writes();
        assert!(writes.len() >= 2);
        assert_eq!(writes[0].payload[0], 0x7e);
        assert_eq!(writes[0].payload[8], 0xef);
    }
}
