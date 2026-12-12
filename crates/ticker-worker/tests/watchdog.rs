use ticker_worker::{
    format_alert_notification, format_recovery_notification, plan_watchdog_alarm,
    plan_watchdog_reset, WatchdogTransition, WATCHDOG_TIMEOUT_MS,
};

#[test]
fn reset_schedules_alarm_ahead_by_timeout_without_recovery_when_healthy() {
    let transition = plan_watchdog_reset(1_000_000, false);
    assert_eq!(
        transition,
        WatchdogTransition::Reset {
            next_alarm_ms: 1_000_000 + WATCHDOG_TIMEOUT_MS,
            recovered: false,
        }
    );
}

#[test]
fn reset_marks_recovered_when_previously_alerted() {
    let transition = plan_watchdog_reset(2_000_000, true);
    assert_eq!(
        transition,
        WatchdogTransition::Reset {
            next_alarm_ms: 2_000_000 + WATCHDOG_TIMEOUT_MS,
            recovered: true,
        }
    );
}

#[test]
fn alarm_alerts_once_timeout_elapses_and_not_yet_alerted() {
    let last_seen = 1_000_000;
    let transition = plan_watchdog_alarm(last_seen + WATCHDOG_TIMEOUT_MS, Some(last_seen), false);
    assert_eq!(
        transition,
        WatchdogTransition::Alert {
            last_seen_ms: last_seen
        }
    );
}

#[test]
fn alarm_noops_when_already_alerted() {
    let last_seen = 1_000_000;
    let transition =
        plan_watchdog_alarm(last_seen + WATCHDOG_TIMEOUT_MS * 2, Some(last_seen), true);
    assert_eq!(transition, WatchdogTransition::Noop);
}

#[test]
fn alarm_noops_when_last_seen_is_still_within_timeout() {
    let last_seen = 1_000_000;
    let transition =
        plan_watchdog_alarm(last_seen + WATCHDOG_TIMEOUT_MS - 1, Some(last_seen), false);
    assert_eq!(transition, WatchdogTransition::Noop);
}

#[test]
fn alarm_alerts_if_last_seen_is_missing() {
    assert_eq!(
        plan_watchdog_alarm(1_000_000, None, false),
        WatchdogTransition::Alert { last_seen_ms: 0 }
    );
}

#[test]
fn notifications_carry_expected_event_and_source() {
    let down = format_alert_notification(123_456);
    assert_eq!(down.event, "down");
    assert_eq!(down.source, "thameslink-ticker");
    assert_eq!(down.last_seen_ms, 123_456);
    assert!(down.message.contains("3 consecutive polls"));

    let up = format_recovery_notification(234_567);
    assert_eq!(up.event, "recovered");
    assert_eq!(up.source, "thameslink-ticker");
    assert_eq!(up.last_seen_ms, 234_567);
}
