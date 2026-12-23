use serde::{Deserialize, Serialize};

use crate::Rgb;

/// Bitmask for weekdays: bit 0 = Mon, ..., bit 6 = Sun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeekdayMask(pub u8);

impl WeekdayMask {
    pub const EVERY_DAY: Self = Self(0b0111_1111);
    pub const WEEKDAYS: Self = Self(0b0001_1111);
    pub const WEEKENDS: Self = Self(0b0110_0000);

    pub fn includes(self, weekday_zero_mon: u8) -> bool {
        if weekday_zero_mon >= 7 {
            return false;
        }
        (self.0 & (1 << weekday_zero_mon)) != 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleAction {
    PowerOn,
    PowerOff,
    SetColor { color: Rgb, brightness: u8 },
    RunEffect { effect_id: String, brightness: u8 },
    RunScene { scene_id: String },
    SunriseFade { target_color: Rgb, duration_minutes: u16 },
    SunsetFade { duration_minutes: u16 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub target_device_or_group_id: String,
    pub hour: u8,
    pub minute: u8,
    pub weekdays: WeekdayMask,
    pub action: ScheduleAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SleepTimer {
    pub target_device_or_group_id: String,
    pub remaining_seconds: u32,
    pub fade_out_seconds: u32,
}
