use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use flaris_core::{
    ConnectionState, DeviceCapabilities, DeviceInfo, FirmwareSceneMeta, LocalClock, ProtocolKind,
    Rgb, ScheduleRule,
};
use flaris_protocols::{
    create_driver, detect_protocol, detect_protocol_full, DeviceStatusUpdate, LedDevice,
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
    /// Required settle delay after this write completes (e.g. 300ms for ELK-BLEDDM).
    pub delay_after_ms: u32,
    /// Optional deduplication key (e.g. `"color"`, `"speed"`, `"brightness"`, `"scene"`).
    /// Non-empty keys replace older unsent packets with the same key in the BLE outbox.
    pub coalesce_key: String,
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

/// High-level BLE device manager with protocol auto-detection, per-device pacing, and hardware timers.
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
            throttler: CommandThrottler::new(Duration::from_millis(30)),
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
                ProtocolKind::Unknown => {
                    if p.name.is_empty() {
                        format!("BLE {}", short_id)
                    } else {
                        p.name.clone()
                    }
                }
                _ => format!("{} {}", protocol.display_label(), short_id),
            }
        } else {
            p.name.clone()
        };

        let is_new = !self.devices.contains_key(&p.id);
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
                brightness: 255,
                current_color: Rgb::WHITE,
                pixel_count: capabilities.default_pixel_count,
                group_id: None,
            },
            driver: create_driver(protocol),
        });
        entry.info.rssi = p.rssi;
        if !p.name.is_empty() && entry.info.advertised_name.is_empty() {
            entry.info.advertised_name = p.name.clone();
        }
        if entry.info.protocol == ProtocolKind::Unknown && protocol != ProtocolKind::Unknown {
            entry.info.protocol = protocol;
            entry.info.capabilities = capabilities;
            entry.info.pixel_count = capabilities.default_pixel_count;
            entry.driver = create_driver(protocol);
            if entry.info.name.starts_with("BLE ") {
                entry.info.name = display_name;
            }
        }
        let settle_ms = entry.info.capabilities.command_settle_ms as u64;
        let info_out = entry.info.clone();
        if is_new || protocol != ProtocolKind::Unknown {
            self.throttler
                .set_device_interval(&p.id, Duration::from_millis(settle_ms.max(25)));
        }
        info_out
    }

    /// Called by platform BLE layer once GATT services are discovered on a connected device.
    /// Sends protocol handshake + optional immediate RTC clock synchronization.
    pub fn on_gatt_ready(
        &mut self,
        id: &str,
        service_uuids: &[String],
        clock: Option<LocalClock>,
    ) -> Result<(), BleError> {
        let (service, write_uuid, settle_ms, mut init_packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            let detected = detect_protocol(&dev.info.advertised_name, service_uuids);
            // Upgrade Unknown or refine protocol without ever downgrading a specific model like ELK-BLEDDM
            if detected != ProtocolKind::Unknown
                && (dev.info.protocol == ProtocolKind::Unknown || detected != dev.info.protocol)
            {
                let is_downgrade = matches!(
                    (dev.info.protocol, detected),
                    (ProtocolKind::ElkBleddm | ProtocolKind::ElkBledob | ProtocolKind::MelkStrip, ProtocolKind::ElkBledom)
                );
                if !is_downgrade {
                    dev.info.protocol = detected;
                    dev.info.capabilities = DeviceCapabilities::for_protocol(detected);
                    dev.info.pixel_count = dev.info.capabilities.default_pixel_count;
                    dev.driver = create_driver(detected);
                }
            }
            dev.info.state = ConnectionState::Connected;
            let mut pkts = dev.driver.handshake_packets();
            if let Some(c) = clock {
                if let Some(rtc_pkt) = dev.driver.encode_time_sync(c) {
                    pkts.push(rtc_pkt);
                }
            }
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                pkts,
            )
        };
        self.throttler
            .set_device_interval(id, Duration::from_millis(settle_ms.max(25) as u64));
        for pkt in init_packets.drain(..) {
            self.transport.write_characteristic(GattWrite {
                device_id: id.to_string(),
                service_uuid: service.clone(),
                characteristic_uuid: write_uuid.clone(),
                payload: pkt,
                delay_after_ms: settle_ms,
                coalesce_key: String::new(),
            })?;
        }
        Ok(())
    }

    /// Parses an incoming BLE notification and synchronizes physical power/color/brightness state.
    pub fn on_notification(&mut self, id: &str, data: &[u8]) -> Option<DeviceStatusUpdate> {
        let dev = self.devices.get_mut(id)?;
        let update = dev.driver.parse_notification(data)?;
        if let Some(p) = update.power_on {
            dev.info.power_on = p;
        }
        if let Some(b) = update.brightness {
            dev.info.brightness = b;
        }
        if let Some(c) = update.color {
            dev.info.current_color = c;
        }
        Some(update)
    }

    pub fn set_connection_state(&mut self, id: &str, state: ConnectionState) {
        if let Some(dev) = self.devices.get_mut(id) {
            dev.info.state = state;
        }
    }

    pub fn list_devices(&self) -> Vec<DeviceInfo> {
        let mut list: Vec<_> = self.devices.values().map(|d| d.info.clone()).collect();
        list.sort_by(|a, b| {
            let a_conn = a.state == ConnectionState::Connected;
            let b_conn = b.state == ConnectionState::Connected;
            let a_known = a.protocol != ProtocolKind::Unknown;
            let b_known = b.protocol != ProtocolKind::Unknown;
            b_conn
                .cmp(&a_conn)
                .then_with(|| b_known.cmp(&a_known))
                .then_with(|| b.rssi.cmp(&a.rssi))
                .then_with(|| a.name.cmp(&b.name))
        });
        list
    }

    pub fn get_device(&self, id: &str) -> Option<DeviceInfo> {
        self.devices.get(id).map(|d| d.info.clone())
    }

    pub fn firmware_scenes(&self, id: &str) -> Vec<FirmwareSceneMeta> {
        self.devices
            .get(id)
            .map(|d| d.driver.firmware_scenes())
            .unwrap_or_default()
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
        let (service, write_uuid, settle_ms, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.power_on = on;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_power(on),
            )
        };
        self.dispatch(id, &service, &write_uuid, settle_ms, "", packets, CommandPriority::Immediate)
    }

    pub fn set_color(&mut self, id: &str, rgb: Rgb, brightness: u8) -> Result<(), BleError> {
        let (service, write_uuid, settle_ms, packets) = {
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
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_rgb(rgb, brightness),
            )
        };
        self.dispatch(id, &service, &write_uuid, settle_ms, "color", packets, CommandPriority::Coalesced)
    }

    pub fn set_brightness(&mut self, id: &str, brightness: u8) -> Result<(), BleError> {
        let (service, write_uuid, settle_ms, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.brightness = brightness;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_brightness(brightness),
            )
        };
        self.dispatch(id, &service, &write_uuid, settle_ms, "brightness", packets, CommandPriority::Coalesced)
    }

    /// Sends a speed-only command (without restarting the running effect) if the driver supports it.
    /// Returns `Ok(true)` if handled by a dedicated speed packet, `Ok(false)` if caller should resend scene.
    pub fn set_effect_speed(&mut self, id: &str, speed_pct: u8) -> Result<bool, BleError> {
        let (service, write_uuid, settle_ms, packets_opt) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_effect_speed(speed_pct),
            )
        };
        if let Some(packets) = packets_opt {
            self.dispatch(id, &service, &write_uuid, settle_ms, "speed", packets, CommandPriority::Coalesced)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn set_cct(&mut self, id: &str, kelvin: u16, brightness: u8) -> Result<(), BleError> {
        let (service, write_uuid, settle_ms, packets) = {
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
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_cct(kelvin, brightness),
            )
        };
        self.dispatch(id, &service, &write_uuid, settle_ms, "color", packets, CommandPriority::Coalesced)
    }

    pub fn set_hardware_effect(
        &mut self,
        id: &str,
        effect_id: u8,
        speed: u8,
        brightness: u8,
    ) -> Result<(), BleError> {
        let (service, write_uuid, settle_ms, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.power_on = true;
            dev.info.brightness = brightness;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_builtin_effect(effect_id, speed, brightness),
            )
        };
        self.dispatch(id, &service, &write_uuid, settle_ms, "scene", packets, CommandPriority::Immediate)
    }

    /// Plays a firmware scene strictly belonging to `id`'s detected protocol.
    pub fn play_firmware_scene(
        &mut self,
        id: &str,
        scene_key: &str,
        speed_pct: u8,
        brightness: u8,
        direction_override: Option<u8>,
        custom_palette: &[Rgb],
        coalesced: bool,
    ) -> Result<Option<FirmwareSceneMeta>, BleError> {
        let (service, write_uuid, settle_ms, packets, meta) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            let meta = dev
                .driver
                .firmware_scenes()
                .into_iter()
                .find(|s| s.key == scene_key);
            if meta.is_none() {
                return Ok(None);
            }
            dev.info.power_on = true;
            dev.info.brightness = brightness;
            let pkts = dev.driver.encode_firmware_scene(
                scene_key,
                speed_pct,
                brightness,
                direction_override,
                custom_palette,
            );
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                pkts,
                meta,
            )
        };
        if !packets.is_empty() {
            let prio = if coalesced {
                CommandPriority::Coalesced
            } else {
                CommandPriority::Immediate
            };
            // Multi-packet scene setup (e.g. ELK effect + speed) uses distinct keys so speed doesn't drop effect
            if packets.len() == 1 {
                self.dispatch(id, &service, &write_uuid, settle_ms, "scene", packets, prio)?;
            } else {
                self.dispatch(id, &service, &write_uuid, settle_ms, "", packets, prio)?;
            }
        }
        Ok(meta)
    }

    /// Programs a custom multi-color scene onto a Zengge RGBIC controller.
    pub fn play_zengge_custom_palette(
        &mut self,
        id: &str,
        speed_pct: u8,
        brightness: u8,
        direction: Option<u8>,
        palette: &[Rgb],
    ) -> Result<(), BleError> {
        let (service, write_uuid, settle_ms, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            if dev.info.protocol != ProtocolKind::ZenggeLednetWf {
                return Ok(());
            }
            dev.info.power_on = true;
            dev.info.brightness = brightness;
            let pkts = dev.driver.encode_firmware_scene(
                "zg_party",
                speed_pct,
                brightness,
                direction,
                palette,
            );
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                pkts,
            )
        };
        if !packets.is_empty() {
            self.dispatch(id, &service, &write_uuid, settle_ms, "scene", packets, CommandPriority::Immediate)?;
        }
        Ok(())
    }

    pub fn sync_time(&mut self, id: &str, clock: LocalClock) -> Result<bool, BleError> {
        let (service, write_uuid, settle_ms, pkt_opt) = {
            let dev = self
                .devices
                .get(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_time_sync(clock),
            )
        };
        if let Some(pkt) = pkt_opt {
            self.dispatch(id, &service, &write_uuid, settle_ms, "", vec![pkt], CommandPriority::Immediate)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn sync_hardware_schedules(
        &mut self,
        id: &str,
        clock: LocalClock,
        rules: &[ScheduleRule],
        sleep_off: Option<LocalClock>,
    ) -> Result<bool, BleError> {
        let (service, write_uuid, settle_ms, packets) = {
            let dev = self
                .devices
                .get(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            if !dev.info.capabilities.supports_hardware_schedule {
                return Ok(false);
            }
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
                dev.driver.encode_hardware_schedules(clock, rules, sleep_off),
            )
        };
        if packets.is_empty() {
            return Ok(false);
        }
        self.dispatch(id, &service, &write_uuid, settle_ms, "", packets, CommandPriority::Immediate)?;
        Ok(true)
    }

    pub fn set_ic_config(
        &mut self,
        id: &str,
        leds_per_segment: u16,
        segment_count: u8,
        ic_type: u8,
        color_order_code: u8,
    ) -> Result<(), BleError> {
        let (service, write_uuid, settle_ms, packets) = {
            let dev = self
                .devices
                .get_mut(id)
                .ok_or_else(|| BleError::DeviceNotFound(id.to_string()))?;
            dev.info.pixel_count = leds_per_segment.saturating_mul(segment_count as u16).max(1);
            (
                dev.driver.service_uuid().to_string(),
                dev.driver.write_uuid().to_string(),
                dev.info.capabilities.command_settle_ms as u32,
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
        self.dispatch(id, &service, &write_uuid, settle_ms, "", packets, CommandPriority::Immediate)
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
        let (service, write_uuid, settle_ms, packets) = {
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
                dev.info.capabilities.command_settle_ms as u32,
                pkts,
            )
        };
        self.dispatch(id, &service, &write_uuid, settle_ms, "", packets, CommandPriority::Coalesced)
    }

    pub fn flush_throttled(&mut self) -> Result<(), BleError> {
        let ready = self.throttler.flush_ready(Instant::now());
        for (device_id, packets) in ready {
            if let Some(dev) = self.devices.get(&device_id) {
                let service = dev.driver.service_uuid().to_string();
                let write_uuid = dev.driver.write_uuid().to_string();
                let settle_ms = dev.info.capabilities.command_settle_ms as u32;
                let ckey = if packets.len() == 1 { "coalesced" } else { "" };
                for payload in packets {
                    self.transport.write_characteristic(GattWrite {
                        device_id: device_id.clone(),
                        service_uuid: service.clone(),
                        characteristic_uuid: write_uuid.clone(),
                        payload,
                        delay_after_ms: settle_ms,
                        coalesce_key: ckey.to_string(),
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
        delay_after_ms: u32,
        coalesce_key: &str,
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
                    delay_after_ms,
                    coalesce_key: coalesce_key.to_string(),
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
        mgr.on_gatt_ready(
            "mock:elk:desk",
            &["0000fff0-0000-1000-8000-00805f9b34fb".into()],
            None,
        )
        .unwrap();
        mgr.set_power("mock:elk:desk", true).unwrap();
        mgr.set_color("mock:elk:desk", Rgb::new(0xFF, 0x4D, 0x79), 255)
            .unwrap();

        let writes = transport.recorded_writes();
        assert!(writes.len() >= 1);
        assert_eq!(writes[0].payload[0], 0x7e);
        assert_eq!(writes[0].payload[8], 0xef);
    }

    #[test]
    fn elk_bleddm_keeps_protocol_and_300ms_pacing_on_gatt_ready() {
        let transport = Arc::new(MockBleTransport::default());
        let mut mgr = DeviceManager::new(transport.clone());
        mgr.ingest_discovered(DiscoveredPeripheral {
            id: "BE:60:11:22:33:44".into(),
            name: "ELK-BLEDDM 68".into(),
            rssi: -52,
            service_uuids: vec![],
            manufacturer_ids: vec![],
            is_mock: false,
        });
        let clock = LocalClock {
            year: 2026,
            month: 12,
            day: 26,
            hour: 17,
            minute: 0,
            second: 0,
            weekday_1_mon: 6,
        };
        mgr.on_gatt_ready(
            "BE:60:11:22:33:44",
            &["0000fff0-0000-1000-8000-00805f9b34fb".into()],
            Some(clock),
        )
        .unwrap();
        let dev = mgr.get_device("BE:60:11:22:33:44").unwrap();
        assert_eq!(dev.protocol, ProtocolKind::ElkBleddm);
        assert_eq!(dev.capabilities.command_settle_ms, 300);
        assert!(!dev.capabilities.supports_addressable);
        assert!(dev.capabilities.supports_hardware_schedule);
        // Handshake query (0xFA) + RTC sync (0x83) should both be sent immediately on connect!
        let writes = transport.recorded_writes();
        assert_eq!(writes.len(), 2);
        assert_eq!(writes[0].delay_after_ms, 300);
        assert_eq!(writes[0].payload[3], 0xfa);
        assert_eq!(writes[1].payload[2], 0x83);
    }
}
