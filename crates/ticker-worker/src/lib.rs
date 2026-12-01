//! Edge Worker delivery adapter (stubs until workers-rs fetch path lands).

mod commute;

pub use commute::{is_commute_window_uk, should_aggregate, UkCivilTime, Weekday};
pub use ticker_protocol::TickerPayload;

/// Workspace membership marker for smoke tests.
pub const WORKSPACE_MEMBER: &str = "ticker-worker";
