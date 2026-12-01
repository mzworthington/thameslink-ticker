//! Edge Worker delivery adapter (stubs until workers-rs fetch path lands).

mod aggregate;
mod auth;
mod commute;

pub use aggregate::{aggregate_ticker_payload, feed_error_train};
pub use auth::{authorize_bearer, handle_authenticated_poll, AuthOutcome};
pub use commute::{is_commute_window_uk, should_aggregate, UkCivilTime, Weekday};
pub use ticker_protocol::TickerPayload;

/// Workspace membership marker for smoke tests.
pub const WORKSPACE_MEMBER: &str = "ticker-worker";
