//! Pure edge request planner (auth → window → upstream).

use core::future::Future;

use crate::auth::authorize_bearer;
use crate::commute::should_aggregate;
use crate::TickerPayload;

/// Planned HTTP outcome before Workers Response construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgePlan {
    /// Missing/invalid Bearer — no upstream I/O.
    Unauthorized { www_authenticate: bool },
    /// JSON body with cache hint.
    Ok {
        payload: TickerPayload,
        cache_max_age: u32,
    },
}

/// Plan a GET `/` response from auth, commute window, and optional force.
#[must_use]
pub fn plan_edge_get<F>(
    authorization_header: Option<&str>,
    expected_key: &str,
    in_window: bool,
    force: bool,
    upstream: F,
) -> EdgePlan
where
    F: FnOnce() -> TickerPayload,
{
    if !authorize_bearer(authorization_header, expected_key) {
        return EdgePlan::Unauthorized {
            www_authenticate: true,
        };
    }

    if !should_aggregate(in_window, force) {
        return EdgePlan::Ok {
            payload: TickerPayload::inactive(),
            cache_max_age: 60,
        };
    }

    EdgePlan::Ok {
        payload: upstream(),
        cache_max_age: 60,
    }
}

/// Async variant of [`plan_edge_get`] for driven adapters that perform network I/O.
pub async fn plan_edge_get_async<F, Fut>(
    authorization_header: Option<&str>,
    expected_key: &str,
    in_window: bool,
    force: bool,
    upstream: F,
) -> EdgePlan
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = TickerPayload>,
{
    if !authorize_bearer(authorization_header, expected_key) {
        return EdgePlan::Unauthorized {
            www_authenticate: true,
        };
    }

    if !should_aggregate(in_window, force) {
        return EdgePlan::Ok {
            payload: TickerPayload::inactive(),
            cache_max_age: 60,
        };
    }

    EdgePlan::Ok {
        payload: upstream().await,
        cache_max_age: 60,
    }
}
