//! Edge Worker delivery adapter (stubs until workers-rs fetch path lands).

mod aggregate;
mod analytics;
mod auth;
mod commute;
mod edge;

pub use aggregate::{aggregate_ticker_payload, feed_error_train};
pub use analytics::{
    analytics_sample_from_payload, analytics_sample_unauthorized, emit_analytics_sample,
    AnalyticsSample, AnalyticsSink, AnalyticsWriteError, ANALYTICS_INDEX,
};
pub use auth::{authorize_bearer, handle_authenticated_poll, AuthOutcome};
pub use commute::{is_commute_window_uk, should_aggregate, UkCivilTime, Weekday};
pub use edge::{plan_edge_get, EdgePlan};
pub use ticker_protocol::TickerPayload;

#[cfg(target_arch = "wasm32")]
mod worker_fetch;

/// Workspace membership marker for smoke tests.
pub const WORKSPACE_MEMBER: &str = "ticker-worker";
