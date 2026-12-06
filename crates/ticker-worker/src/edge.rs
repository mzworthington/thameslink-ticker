use core::future::Future;

use crate::auth::authorize_bearer;
use crate::TickerPayload;

const EDGE_CACHE_MAX_AGE_SECS: u32 = 60;

#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "fixed-capacity heapless TickerPayload avoids heap allocations in shared no_std type"
)]
pub enum EdgePlan {
    Unauthorized {
        www_authenticate: bool,
    },
    Ok {
        payload: TickerPayload,
        cache_max_age: u32,
    },
}

#[must_use]
pub fn plan_edge_get<F>(
    authorization_header: Option<&str>,
    expected_key: &str,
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

    EdgePlan::Ok {
        payload: upstream(),
        cache_max_age: EDGE_CACHE_MAX_AGE_SECS,
    }
}

pub async fn plan_edge_get_async<F, Fut>(
    authorization_header: Option<&str>,
    expected_key: &str,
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

    EdgePlan::Ok {
        payload: upstream().await,
        cache_max_age: EDGE_CACHE_MAX_AGE_SECS,
    }
}
