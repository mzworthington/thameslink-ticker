use serde::Serialize;

/// 3 missed 60s polls (180s) plus a 30s jitter buffer before alerting.
pub const WATCHDOG_TIMEOUT_MS: u64 = 210_000;
pub const WATCHDOG_OBJECT_NAME: &str = "hhe-lbg";
pub const WATCHDOG_RESET_PATH: &str = "/reset";
pub const WATCHDOG_ALERTED_KEY: &str = "alerted";
pub const WATCHDOG_LAST_SEEN_KEY: &str = "last_seen_ms";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchdogTransition {
    Reset { next_alarm_ms: u64, recovered: bool },
    Alert { last_seen_ms: u64 },
    Noop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WatchdogNotification {
    pub event: &'static str,
    pub source: &'static str,
    pub message: String,
    pub last_seen_ms: u64,
    pub timeout_ms: u64,
}

#[must_use]
pub const fn plan_watchdog_reset(now_ms: u64, already_alerted: bool) -> WatchdogTransition {
    WatchdogTransition::Reset {
        next_alarm_ms: now_ms.saturating_add(WATCHDOG_TIMEOUT_MS),
        recovered: already_alerted,
    }
}

#[must_use]
pub const fn plan_watchdog_alarm(
    now_ms: u64,
    last_seen_ms: Option<u64>,
    already_alerted: bool,
) -> WatchdogTransition {
    if already_alerted {
        return WatchdogTransition::Noop;
    }

    if let Some(last) = last_seen_ms {
        if now_ms.saturating_sub(last) < WATCHDOG_TIMEOUT_MS {
            return WatchdogTransition::Noop;
        }
    }

    WatchdogTransition::Alert {
        last_seen_ms: match last_seen_ms {
            Some(last) => last,
            None => 0,
        },
    }
}

#[must_use]
pub fn format_alert_notification(last_seen_ms: u64) -> WatchdogNotification {
    WatchdogNotification {
        event: "down",
        source: "thameslink-ticker",
        message: "Pico missed 3 consecutive polls (no hit in 210s)".to_owned(),
        last_seen_ms,
        timeout_ms: WATCHDOG_TIMEOUT_MS,
    }
}

#[must_use]
pub fn format_recovery_notification(now_ms: u64) -> WatchdogNotification {
    WatchdogNotification {
        event: "recovered",
        source: "thameslink-ticker",
        message: "Pico polling resumed".to_owned(),
        last_seen_ms: now_ms,
        timeout_ms: WATCHDOG_TIMEOUT_MS,
    }
}
