use std::collections::HashMap;
use std::sync::Mutex;

use crate::manager::{BleError, BleTransport, DiscoveredPeripheral, GattWrite};

/// In-memory virtual BLE transport for Demo/Mock mode and deterministic unit testing.
#[derive(Debug, Default)]
pub struct MockBleTransport {
    peripherals: Mutex<Vec<DiscoveredPeripheral>>,
    connected: Mutex<HashMap<String, bool>>,
    sent_writes: Mutex<Vec<GattWrite>>,
}

impl MockBleTransport {
    pub fn with_default_demo_devices() -> Self {
        let peripherals = vec![
            DiscoveredPeripheral {
                id: "mock:zengge:living".into(),
                name: "LEDnetWF_LivingRoom".into(),
                rssi: -46,
                service_uuids: vec!["0000ffff-0000-1000-8000-00805f9b34fb".into()],
                manufacturer_ids: vec![0x5A00],
                is_mock: true,
            },
            DiscoveredPeripheral {
                id: "mock:elk:desk".into(),
                name: "ELK-BLEDOM".into(),
                rssi: -58,
                service_uuids: vec!["0000fff0-0000-1000-8000-00805f9b34fb".into()],
                manufacturer_ids: vec![],
                is_mock: true,
            },
            DiscoveredPeripheral {
                id: "mock:zengge:bedroom".into(),
                name: "IOTBT_Bedroom".into(),
                rssi: -63,
                service_uuids: vec!["0000ffff-0000-1000-8000-00805f9b34fb".into()],
                manufacturer_ids: vec![0x5A00],
                is_mock: true,
            },
        ];
        Self {
            peripherals: Mutex::new(peripherals),
            connected: Mutex::new(HashMap::new()),
            sent_writes: Mutex::new(Vec::new()),
        }
    }

    pub fn recorded_writes(&self) -> Vec<GattWrite> {
        self.sent_writes.lock().unwrap().clone()
    }
}

impl BleTransport for MockBleTransport {
    fn scan(&self) -> Result<Vec<DiscoveredPeripheral>, BleError> {
        Ok(self.peripherals.lock().unwrap().clone())
    }

    fn connect(&self, device_id: &str) -> Result<(), BleError> {
        self.connected
            .lock()
            .unwrap()
            .insert(device_id.to_string(), true);
        Ok(())
    }

    fn disconnect(&self, device_id: &str) -> Result<(), BleError> {
        self.connected
            .lock()
            .unwrap()
            .insert(device_id.to_string(), false);
        Ok(())
    }

    fn write_characteristic(&self, write: GattWrite) -> Result<(), BleError> {
        let mut log = self.sent_writes.lock().unwrap();
        if log.len() > 512 {
            log.drain(0..256);
        }
        log.push(write);
        Ok(())
    }
}
