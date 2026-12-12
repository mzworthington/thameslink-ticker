#![allow(clippy::future_not_send)]

use worker::{
    console_error, durable_object, Date, DurableObject, EmailMessage, Env, Request, Response,
    Result, State,
};

use crate::{
    format_alert_notification, format_recovery_notification, plan_watchdog_alarm,
    plan_watchdog_reset, WatchdogNotification, WatchdogTransition, WATCHDOG_ALERTED_KEY,
    WATCHDOG_LAST_SEEN_KEY, WATCHDOG_OBJECT_NAME, WATCHDOG_RESET_PATH, WATCHDOG_TIMEOUT_MS,
};

const ALERT_FROM: &str = "thameslink-ticker@mzworthington.co.uk";
const ALERT_TO: &str = "matt@siliconpanda.com";

#[allow(missing_debug_implementations)]
#[durable_object]
pub struct PicoWatchdog {
    state: State,
    env: Env,
}

impl DurableObject for PicoWatchdog {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    async fn fetch(&self, _req: Request) -> Result<Response> {
        let now_ms = Date::now().as_millis();
        let storage = self.state.storage();
        let already_alerted = storage
            .get::<bool>(WATCHDOG_ALERTED_KEY)
            .await?
            .unwrap_or(false);

        if let WatchdogTransition::Reset {
            next_alarm_ms,
            recovered,
        } = plan_watchdog_reset(now_ms, already_alerted)
        {
            storage.put(WATCHDOG_LAST_SEEN_KEY, now_ms).await?;
            storage.put(WATCHDOG_ALERTED_KEY, false).await?;
            storage
                .set_alarm(std::time::Duration::from_millis(
                    next_alarm_ms.saturating_sub(now_ms).max(1),
                ))
                .await?;

            if recovered {
                let notification = format_recovery_notification(now_ms);
                send_alert_email(&self.env, &notification).await;
            }
        }

        Response::ok("ok")
    }

    async fn alarm(&self) -> Result<Response> {
        let now_ms = Date::now().as_millis();
        let storage = self.state.storage();
        let already_alerted = storage
            .get::<bool>(WATCHDOG_ALERTED_KEY)
            .await?
            .unwrap_or(false);
        let last_seen_ms = storage.get::<u64>(WATCHDOG_LAST_SEEN_KEY).await?;

        if let WatchdogTransition::Alert { last_seen_ms } =
            plan_watchdog_alarm(now_ms, last_seen_ms, already_alerted)
        {
            storage.put(WATCHDOG_ALERTED_KEY, true).await?;
            let notification = format_alert_notification(last_seen_ms);
            send_alert_email(&self.env, &notification).await;
        }

        Response::ok("alarm handled")
    }
}

pub async fn reset_watchdog_from_env(env: &Env) {
    let Ok(namespace) = env.durable_object("WATCHDOG") else {
        return;
    };
    let Ok(stub) = namespace.get_by_name(WATCHDOG_OBJECT_NAME) else {
        console_error!("watchdog DO lookup failed for {WATCHDOG_OBJECT_NAME}");
        return;
    };
    let url = format!("https://watchdog.internal{WATCHDOG_RESET_PATH}");
    if let Err(err) = stub.fetch_with_str(&url).await {
        console_error!("watchdog reset failed: {err:?}");
    }
}

async fn send_alert_email(env: &Env, notification: &WatchdogNotification) {
    let Ok(email) = env.send_email("ALERT_EMAIL") else {
        console_error!(
            "ALERT_EMAIL binding not configured; watchdog event={}",
            notification.event
        );
        return;
    };

    let subject = format!("[thameslink-ticker] Pico {}", notification.event);
    let body = format!(
        "{}\n\nEvent: {}\nSource: {}\nLast seen (epoch ms): {}\nTimeout (ms): {}\n",
        notification.message,
        notification.event,
        notification.source,
        notification.last_seen_ms,
        WATCHDOG_TIMEOUT_MS
    );
    let raw = format!(
        "From: {ALERT_FROM}\r\nTo: {ALERT_TO}\r\nSubject: {subject}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{body}"
    );

    let Ok(message) = EmailMessage::new(ALERT_FROM, ALERT_TO, &raw) else {
        console_error!("failed to construct watchdog EmailMessage");
        return;
    };
    if let Err(err) = email.send(&message).await {
        console_error!(
            "watchdog email send failed (event={}): {err:?}",
            notification.event
        );
    }
}
