//! Edge Worker delivery adapter.

mod aggregate;
mod analytics;
mod auth;
mod docs_route;
mod edge;
mod meteo;
mod rdm;

pub use aggregate::{aggregate_ticker_payload, feed_error_train};
pub use analytics::{
    analytics_sample_from_payload, analytics_sample_unauthorized, emit_analytics_sample,
    AnalyticsSample, AnalyticsSink, AnalyticsWriteError, ANALYTICS_INDEX,
};
pub use auth::{authorize_bearer, handle_authenticated_poll, AuthOutcome};
pub use docs_route::{match_docs_route, DocsResponse, OPENAPI_SPEC_YAML, SWAGGER_UI_HTML};
pub use edge::{plan_edge_get, plan_edge_get_async, EdgePlan};
pub use meteo::{
    corridor_weather_from_meteo_result, open_meteo_forecast_url, parse_open_meteo_forecast,
    CorridorWeather, MeteoError, HHE_COORDS, LBG_COORDS, OPEN_METEO_BASE_URL,
    OPEN_METEO_USER_AGENT,
};
pub use rdm::{
    next_thameslink_departures, parse_rdm_departure_board,
    raw_services_and_departures_from_rdm_result, rdm_departure_board_url, DepartureSummary,
    RdmError, RdmService, RDM_API_KEY_HEADER, RDM_DEFAULT_NUM_ROWS, RDM_DESTINATION_CRS,
    RDM_LDBWS_BASE_URL, RDM_MAX_DEPARTURES, RDM_ORIGIN_CRS, RDM_USER_AGENT,
};
pub use ticker_protocol::TickerPayload;

#[cfg(target_arch = "wasm32")]
mod worker_fetch;

/// Workspace membership marker for smoke tests.
pub const WORKSPACE_MEMBER: &str = "ticker-worker";
