use flaris_core::{ScheduleAction, ScheduleRule, SleepTimer};

/// Evaluates schedule rules for a given local wall-clock time (`weekday_zero_mon`: 0=Mon..6=Sun).
pub fn matching_rules(
    rules: &[ScheduleRule],
    weekday_zero_mon: u8,
    hour: u8,
    minute: u8,
) -> Vec<&ScheduleRule> {
    rules
        .iter()
        .filter(|r| {
            r.enabled
                && r.hour == hour
                && r.minute == minute
                && r.weekdays.includes(weekday_zero_mon)
        })
        .collect()
}

/// Computes brightness multiplier (`0.0..=1.0`) for sunrise fade-in or sunset fade-out.
pub fn fade_progress(action: &ScheduleAction, elapsed_seconds: u32) -> Option<f32> {
    match action {
        ScheduleAction::SunriseFade {
            duration_minutes, ..
        } => {
            let total = (*duration_minutes as f32 * 60.0).max(1.0);
            Some((elapsed_seconds as f32 / total).clamp(0.0, 1.0))
        }
        ScheduleAction::SunsetFade { duration_minutes } => {
            let total = (*duration_minutes as f32 * 60.0).max(1.0);
            Some((1.0 - elapsed_seconds as f32 / total).clamp(0.0, 1.0))
        }
        _ => None,
    }
}

/// Advances a sleep timer by `delta_seconds`. Returns `(brightness_scale, finished)`.
pub fn tick_sleep_timer(timer: &mut SleepTimer, delta_seconds: u32) -> (f32, bool) {
    timer.remaining_seconds = timer.remaining_seconds.saturating_sub(delta_seconds);
    if timer.remaining_seconds == 0 {
        return (0.0, true);
    }
    if timer.fade_out_seconds > 0 && timer.remaining_seconds <= timer.fade_out_seconds {
        let ratio = timer.remaining_seconds as f32 / timer.fade_out_seconds as f32;
        return (ratio.clamp(0.0, 1.0), false);
    }
    (1.0, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flaris_core::{Rgb, WeekdayMask};

    #[test]
    fn matches_enabled_weekday_rules_and_computes_sunrise() {
        let rule = ScheduleRule {
            id: "r1".into(),
            name: "Рассвет".into(),
            enabled: true,
            target_device_or_group_id: "mock:zengge:living".into(),
            hour: 7,
            minute: 30,
            weekdays: WeekdayMask::WEEKDAYS,
            action: ScheduleAction::SunriseFade {
                target_color: Rgb::from_hex(0xFFB84D),
                duration_minutes: 20,
            },
        };
        assert_eq!(matching_rules(&[rule.clone()], 0, 7, 30).len(), 1);
        assert_eq!(matching_rules(&[rule.clone()], 6, 7, 30).len(), 0);
        assert!((fade_progress(&rule.action, 600).unwrap() - 0.5).abs() < 1e-4);
    }

    #[test]
    fn sleep_timer_fades_out_smoothly() {
        let mut timer = SleepTimer {
            target_device_or_group_id: "dev".into(),
            remaining_seconds: 120,
            fade_out_seconds: 60,
            hardware_off_clock: None,
        };
        let (scale1, done1) = tick_sleep_timer(&mut timer, 90);
        assert!(!done1);
        assert!((scale1 - 0.5).abs() < 1e-4);

        let (scale2, done2) = tick_sleep_timer(&mut timer, 30);
        assert!(done2);
        assert_eq!(scale2, 0.0);
    }
}
