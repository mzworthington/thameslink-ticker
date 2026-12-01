//! Cloudflare Workers fetch adapter (`wasm32` only).

use chrono::{Datelike, Timelike, Weekday as ChronoWeekday};
use chrono_tz::Europe::London;
use worker::*;

use crate::{
    aggregate_ticker_payload, is_commute_window_uk, plan_edge_get, EdgePlan, UkCivilTime, Weekday,
};
use ticker_protocol::{TickerPayload, TrainInfo, TrainSeverity, WeatherInfo};

#[event(fetch)]
pub async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let expected_key = env.secret("TICKER_API_KEY")?.to_string();
    let authorization = req.headers().get("Authorization")?;
    let force = req
        .url()?
        .query_pairs()
        .any(|(k, v)| k == "force" && v == "1");
    let in_window = is_commute_window_uk(uk_now(chrono::Utc::now()));

    let plan = plan_edge_get(
        authorization.as_deref(),
        &expected_key,
        in_window,
        force,
        || live_or_placeholder_payload(),
    );

    match plan {
        EdgePlan::Unauthorized { www_authenticate } => {
            let mut resp = Response::error("Unauthorized", 401)?;
            if www_authenticate {
                resp.headers_mut().set("WWW-Authenticate", "Bearer")?;
            }
            Ok(resp)
        }
        EdgePlan::Ok {
            payload,
            cache_max_age,
        } => json_cached(&payload, cache_max_age),
    }
}

fn live_or_placeholder_payload() -> TickerPayload {
    // RTT / Open-Meteo adapters land next; dark-when-ok placeholder keeps the matrix quiet.
    aggregate_ticker_payload(
        true,
        TrainInfo::clear(TrainSeverity::Ok),
        WeatherInfo::none(),
    )
}

fn json_cached(payload: &TickerPayload, max_age: u32) -> Result<Response> {
    let mut resp = Response::from_json(payload)?;
    resp.headers_mut()
        .set("Cache-Control", &format!("public, max-age={max_age}"))?;
    Ok(resp)
}

fn uk_now(now_utc: chrono::DateTime<chrono::Utc>) -> UkCivilTime {
    let now_uk = now_utc.with_timezone(&London);
    UkCivilTime {
        weekday: map_weekday(now_uk.weekday()),
        hour: now_uk.hour(),
        minute: now_uk.minute(),
    }
}

const fn map_weekday(day: ChronoWeekday) -> Weekday {
    match day {
        ChronoWeekday::Mon => Weekday::Mon,
        ChronoWeekday::Tue => Weekday::Tue,
        ChronoWeekday::Wed => Weekday::Wed,
        ChronoWeekday::Thu => Weekday::Thu,
        ChronoWeekday::Fri => Weekday::Fri,
        ChronoWeekday::Sat => Weekday::Sat,
        ChronoWeekday::Sun => Weekday::Sun,
    }
}
