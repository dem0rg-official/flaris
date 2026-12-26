use serde::{Deserialize, Serialize};

use crate::Rgb;

/// Bitmask for weekdays: bit 0 = Mon (0x01), ..., bit 6 = Sun (0x40).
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

    pub fn single_day(weekday_zero_mon: u8) -> Self {
        if weekday_zero_mon < 7 {
            Self(1 << weekday_zero_mon)
        } else {
            Self::EVERY_DAY
        }
    }
}

/// Phone's exact local wall-clock timestamp passed to Rust for RTC sync and hardware schedules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalClock {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    /// ISO weekday: `1` = Monday .. `7` = Sunday.
    pub weekday_1_mon: u8,
}

impl LocalClock {
    pub fn weekday_zero_mon(self) -> u8 {
        self.weekday_1_mon.clamp(1, 7) - 1
    }

    /// Computes wall-clock time `add_minutes` in the future (handles midnight & calendar rollover).
    pub fn plus_minutes(self, add_minutes: u32) -> Self {
        let total_secs = self.hour as u32 * 3600 + self.minute as u32 * 60 + self.second as u32 + add_minutes * 60;
        let extra_days = total_secs / 86_400;
        let rem = total_secs % 86_400;
        let hour = (rem / 3600) as u8;
        let minute = ((rem % 3600) / 60) as u8;
        let second = (rem % 60) as u8;

        let mut year = self.year;
        let mut month = self.month.clamp(1, 12);
        let mut day = self.day.clamp(1, 31);
        let mut wd = self.weekday_1_mon.clamp(1, 7);

        for _ in 0..extra_days {
            wd = if wd >= 7 { 1 } else { wd + 1 };
            let dim = days_in_month(year, month);
            if day >= dim {
                day = 1;
                if month >= 12 {
                    month = 1;
                    year = year.saturating_add(1);
                } else {
                    month += 1;
                }
            } else {
                day += 1;
            }
        }

        Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            weekday_1_mon: wd,
        }
    }

    /// Converts date+time to monotonic epoch seconds (accurate across day/month/year boundaries).
    pub fn to_epoch_seconds(self) -> i64 {
        // Howard Hinnant's civil-to-days algorithm
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146_097 + doe - 719_468;
        days * 86_400 + self.hour as i64 * 3_600 + self.minute as i64 * 60 + self.second as i64
    }

    /// Exact remaining seconds from `self` until `target` (clamped at 0 if already passed).
    pub fn seconds_until(self, target: Self) -> u32 {
        (target.to_epoch_seconds() - self.to_epoch_seconds()).max(0) as u32
    }

    /// Computes a hardware-aligned sleep target (`HH:MM:00`) and exact remaining seconds so
    /// the on-screen countdown matches the chip's `:00`-aligned trigger to the exact second.
    /// If `self.second >= 30`, rounds up by +1 minute so e.g. "1 min" never cuts short to 20s.
    pub fn hardware_sleep_target(self, minutes: u32) -> (Self, u32) {
        let mins = minutes.max(1);
        let add_mins = if self.second >= 30 { mins + 1 } else { mins };
        let base_zero = Self { second: 0, ..self };
        let target = base_zero.plus_minutes(add_mins);
        let remaining = self.seconds_until(target);
        (target, remaining)
    }
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
            if leap { 29 } else { 28 }
        }
        _ => 30,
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
    /// Target local wall-clock time programmed into the strip's hardware chip (if supported).
    #[serde(default)]
    pub hardware_off_clock: Option<LocalClock>,
}
