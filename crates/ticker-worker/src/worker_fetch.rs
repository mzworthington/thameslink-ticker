//! Cloudflare Workers fetch adapter (`wasm32` only).
#![allow(clippy::future_not_send)]

use std::cell::RefCell;

use chrono::{Datelike, Timelike, Weekday as ChronoWeekday};
use chrono_tz::Europe::London;
use serde::Serialize;
use worker::{
    console_error, event, AnalyticsEngineDataPointBuilder, AnalyticsEngineDataset, Context, Env,
    Fetch, Headers, Method, Request, RequestInit, Response, Result,
};

use crate::{
    aggregate_ticker_payload, analytics_sample_from_payload, analytics_sample_unauthorized,
    emit_analytics_sample, is_commute_window_uk, match_docs_route, open_meteo_forecast_url,
    plan_edge_get_async, rdm_departure_board_url, train_and_departures_from_rdm_result,
    weather_info_from_meteo_result, AnalyticsSample, AnalyticsSink, AnalyticsWriteError,
    DepartureSummary, EdgePlan, MeteoError, RdmError, UkCivilTime, Weekday, OPEN_METEO_USER_AGENT,
    RDM_API_KEY_HEADER, RDM_DEFAULT_NUM_ROWS, RDM_DESTINATION_CRS, RDM_MAX_DEPARTURES,
    RDM_ORIGIN_CRS, RDM_USER_AGENT,
};
use ticker_protocol::TickerPayload;

#[derive(Serialize)]
struct EdgeTickerResponse {
    #[serde(flatten)]
    ticker: TickerPayload,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    departures: Vec<DepartureSummary>,
}

struct WorkersAnalyticsSink {
    dataset: AnalyticsEngineDataset,
}

impl AnalyticsSink for WorkersAnalyticsSink {
    fn write_data_point(
        &mut self,
        sample: &AnalyticsSample<'_>,
    ) -> Result<(), AnalyticsWriteError> {
        AnalyticsEngineDataPointBuilder::new()
            .indexes([sample.index])
            .blobs([sample.status, sample.line1, sample.weather_summary])
            .doubles([sample.max_delay_mins])
            .write_to(&self.dataset)
            .map_err(|_| AnalyticsWriteError)
    }
}

#[event(fetch)]
pub async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    if req.method() == Method::Get {
        if let Some(docs) = match_docs_route(&req.path()) {
            let mut resp = Response::ok(docs.body)?;
            resp.headers_mut().set("Content-Type", docs.content_type)?;
            return Ok(resp);
        }
    }

    let expected_key = env.secret("THAMESLINK_TICKER_API_KEY")?.to_string();
    let authorization = req.headers().get("Authorization")?;
    let force = req
        .url()?
        .query_pairs()
        .any(|(k, v)| k == "force" && v == "1");
    let in_window = is_commute_window_uk(uk_now(chrono::Utc::now()));

    let departures_slot = RefCell::new(Vec::new());
    let plan = plan_edge_get_async(
        authorization.as_deref(),
        &expected_key,
        in_window,
        force,
        || async {
            let (ticker, departures) = fetch_live_payload(&env).await;
            *departures_slot.borrow_mut() = departures;
            ticker
        },
    )
    .await;

    match plan {
        EdgePlan::Unauthorized { www_authenticate } => {
            emit_from_env(&env, &analytics_sample_unauthorized());
            let mut resp = Response::error("Unauthorized", 401)?;
            if www_authenticate {
                resp.headers_mut().set("WWW-Authenticate", "Bearer")?;
            }
            Ok(resp)
        }
        EdgePlan::Ok {
            payload,
            cache_max_age,
        } => {
            emit_from_env(&env, &analytics_sample_from_payload(&payload));
            let body = EdgeTickerResponse {
                ticker: payload,
                departures: departures_slot.into_inner(),
            };
            json_cached(&body, cache_max_age)
        }
    }
}

fn emit_from_env(env: &Env, sample: &AnalyticsSample<'_>) {
    let Ok(dataset) = env.analytics_engine("ANALYTICS") else {
        return;
    };
    let mut sink = WorkersAnalyticsSink { dataset };
    let _ = emit_analytics_sample(&mut sink, sample);
}

async fn fetch_live_payload(env: &Env) -> (TickerPayload, Vec<DepartureSummary>) {
    let raw_rdm = fetch_rdm_departure_board(env).await;
    if let Err(err) = &raw_rdm {
        console_error!("RDM fetch failed: {err:?}");
    }
    let (train, departures) = train_and_departures_from_rdm_result(
        raw_rdm.as_deref().map_err(|err| *err),
        RDM_MAX_DEPARTURES,
    );

    let raw_meteo = fetch_open_meteo_forecast().await;
    if let Err(err) = &raw_meteo {
        console_error!("Open-Meteo fetch failed: {err:?}");
    }
    let weather = weather_info_from_meteo_result(raw_meteo.as_deref().map_err(|err| *err));

    (aggregate_ticker_payload(true, train, weather), departures)
}

async fn fetch_rdm_departure_board(env: &Env) -> std::result::Result<String, RdmError> {
    let token = env
        .secret("RAILDATA_CONSUMER_KEY")
        .map(|secret| secret.to_string())
        .map_err(|_| RdmError::MissingToken)?;
    if token.trim().is_empty() {
        return Err(RdmError::MissingToken);
    }

    let headers = Headers::new();
    headers
        .set(RDM_API_KEY_HEADER, token.trim())
        .map_err(|_| RdmError::Transport)?;
    headers
        .set("Accept", "application/json")
        .map_err(|_| RdmError::Transport)?;
    headers
        .set("User-Agent", RDM_USER_AGENT)
        .map_err(|_| RdmError::Transport)?;

    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(headers);

    let url = rdm_departure_board_url(RDM_ORIGIN_CRS, RDM_DESTINATION_CRS, RDM_DEFAULT_NUM_ROWS);
    let request = Request::new_with_init(&url, &init).map_err(|_| RdmError::Transport)?;
    let mut response = Fetch::Request(request).send().await.map_err(|err| {
        console_error!("RDM transport error: {err:?}");
        RdmError::Transport
    })?;

    let status = response.status_code();
    if status != 200 {
        let body = response.text().await.unwrap_or_default();
        console_error!("RDM HTTP {status}: {body}");
        return Err(RdmError::HttpStatus(status));
    }

    response.text().await.map_err(|_| RdmError::Transport)
}

async fn fetch_open_meteo_forecast() -> std::result::Result<String, MeteoError> {
    let headers = Headers::new();
    headers
        .set("Accept", "application/json")
        .map_err(|_| MeteoError::Transport)?;
    headers
        .set("User-Agent", OPEN_METEO_USER_AGENT)
        .map_err(|_| MeteoError::Transport)?;

    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(headers);

    let url = open_meteo_forecast_url();
    let request = Request::new_with_init(&url, &init).map_err(|_| MeteoError::Transport)?;
    let mut response = Fetch::Request(request).send().await.map_err(|err| {
        console_error!("Open-Meteo transport error: {err:?}");
        MeteoError::Transport
    })?;

    let status = response.status_code();
    if status != 200 {
        let body = response.text().await.unwrap_or_default();
        console_error!("Open-Meteo HTTP {status}: {body}");
        return Err(MeteoError::HttpStatus(status));
    }

    response.text().await.map_err(|_| MeteoError::Transport)
}

fn json_cached<T: Serialize>(payload: &T, max_age: u32) -> Result<Response> {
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
