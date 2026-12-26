use std::collections::HashMap;
use std::time::{Duration, Instant};

/// High-priority commands bypass throttling; continuous drags (color/pixels) coalesce cleanly
/// so the BLE GATT write queue is never flooded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandPriority {
    Immediate,
    Coalesced,
}

#[derive(Debug, Clone)]
struct PendingSlot {
    packets: Vec<Vec<u8>>,
    last_sent: Option<Instant>,
    min_interval: Duration,
}

/// Per-device BLE command throttler & coalescer with per-device settle intervals.
#[derive(Debug)]
pub struct CommandThrottler {
    default_interval: Duration,
    slots: HashMap<String, PendingSlot>,
}

impl CommandThrottler {
    pub fn new(default_interval: Duration) -> Self {
        Self {
            default_interval,
            slots: HashMap::new(),
        }
    }

    pub fn set_device_interval(&mut self, device_id: &str, interval: Duration) {
        let slot = self
            .slots
            .entry(device_id.to_string())
            .or_insert_with(|| PendingSlot {
                packets: Vec::new(),
                last_sent: None,
                min_interval: interval,
            });
        slot.min_interval = interval;
    }

    /// Submits packets for `device_id`. Returns packets ready to transmit immediately,
    /// or `None` if throttled (in which case the latest packets replace any older pending ones).
    pub fn submit(
        &mut self,
        device_id: &str,
        packets: Vec<Vec<u8>>,
        priority: CommandPriority,
        now: Instant,
    ) -> Option<Vec<Vec<u8>>> {
        let default_iv = self.default_interval;
        let slot = self
            .slots
            .entry(device_id.to_string())
            .or_insert_with(|| PendingSlot {
                packets: Vec::new(),
                last_sent: None,
                min_interval: default_iv,
            });

        if priority == CommandPriority::Immediate {
            slot.packets.clear();
            slot.last_sent = Some(now);
            return Some(packets);
        }

        let ready = match slot.last_sent {
            None => true,
            Some(prev) => now.saturating_duration_since(prev) >= slot.min_interval,
        };

        if ready {
            slot.packets.clear();
            slot.last_sent = Some(now);
            Some(packets)
        } else {
            // Coalesce: keep only the newest drag/frame packet.
            slot.packets = packets;
            None
        }
    }

    /// Flushes any coalesced packets whose throttle window has elapsed.
    pub fn flush_ready(&mut self, now: Instant) -> Vec<(String, Vec<Vec<u8>>)> {
        let mut ready_out = Vec::new();
        for (device_id, slot) in self.slots.iter_mut() {
            if slot.packets.is_empty() {
                continue;
            }
            let elapsed = slot
                .last_sent
                .map_or(true, |prev| now.saturating_duration_since(prev) >= slot.min_interval);
            if elapsed {
                slot.last_sent = Some(now);
                let pkts = std::mem::take(&mut slot.packets);
                ready_out.push((device_id.clone(), pkts));
            }
        }
        ready_out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_rapid_drag_commands_and_flushes_latest() {
        let mut q = CommandThrottler::new(Duration::from_millis(30));
        let t0 = Instant::now();

        assert_eq!(
            q.submit("dev1", vec![vec![1]], CommandPriority::Coalesced, t0),
            Some(vec![vec![1]])
        );
        assert_eq!(
            q.submit(
                "dev1",
                vec![vec![2]],
                CommandPriority::Coalesced,
                t0 + Duration::from_millis(5)
            ),
            None
        );
        assert_eq!(
            q.submit(
                "dev1",
                vec![vec![3]],
                CommandPriority::Coalesced,
                t0 + Duration::from_millis(12)
            ),
            None
        );
        let flushed = q.flush_ready(t0 + Duration::from_millis(35));
        assert_eq!(flushed, vec![("dev1".to_string(), vec![vec![3]])]);
    }
}
