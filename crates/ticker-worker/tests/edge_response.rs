use std::cell::Cell;
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use ticker_worker::{plan_edge_get, plan_edge_get_async, EdgePlan, TickerPayload};

struct NoopWake;

impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn poll_ready<F: Future>(future: F) -> Option<F::Output> {
    let waker = Waker::from(Arc::new(NoopWake));
    let mut cx = Context::from_waker(&waker);
    let mut pinned = pin!(future);
    match pinned.as_mut().poll(&mut cx) {
        Poll::Ready(out) => Some(out),
        Poll::Pending => None,
    }
}

#[test]
fn unauthorized_plan_is_401_without_body_payload() {
    let called = Cell::new(false);
    let plan = plan_edge_get(None, "secret", false, false, || {
        called.set(true);
        TickerPayload::inactive()
    });
    assert_eq!(
        plan,
        EdgePlan::Unauthorized {
            www_authenticate: true
        }
    );
    assert!(!called.get());
}

#[test]
fn outside_window_without_force_returns_inactive_cached() {
    let called = Cell::new(false);
    let plan = plan_edge_get(Some("Bearer secret"), "secret", false, false, || {
        called.set(true);
        TickerPayload::inactive()
    });
    assert!(matches!(
        &plan,
        EdgePlan::Ok {
            payload,
            cache_max_age: 60
        } if !payload.active && *payload == TickerPayload::inactive()
    ));
    assert!(!called.get());
}

#[test]
fn force_runs_upstream_and_caches() {
    let called = Cell::new(false);
    let plan = plan_edge_get(Some("Bearer secret"), "secret", false, true, || {
        called.set(true);
        let mut payload = TickerPayload::inactive();
        payload.active = true;
        payload
    });
    assert!(matches!(
        &plan,
        EdgePlan::Ok {
            payload,
            cache_max_age: 60
        } if payload.active
    ));
    assert!(called.get());
}

#[test]
fn async_plan_skips_upstream_when_unauthorized_or_inactive() {
    let called = Cell::new(false);
    let plan = poll_ready(plan_edge_get_async(None, "secret", true, true, || async {
        called.set(true);
        TickerPayload::inactive()
    }));
    assert_eq!(
        plan,
        Some(EdgePlan::Unauthorized {
            www_authenticate: true
        })
    );
    assert!(!called.get());

    let inactive_plan = poll_ready(plan_edge_get_async(
        Some("Bearer secret"),
        "secret",
        false,
        false,
        || async {
            called.set(true);
            TickerPayload::inactive()
        },
    ));
    assert!(matches!(
        &inactive_plan,
        Some(EdgePlan::Ok {
            payload,
            cache_max_age: 60
        }) if !payload.active
    ));
    assert!(!called.get());
}

#[test]
fn async_plan_awaits_upstream_when_authorized_and_forced() {
    let called = Cell::new(false);
    let plan = poll_ready(plan_edge_get_async(
        Some("Bearer secret"),
        "secret",
        false,
        true,
        || async {
            called.set(true);
            let mut payload = TickerPayload::inactive();
            payload.active = true;
            payload
        },
    ));
    assert!(matches!(
        &plan,
        Some(EdgePlan::Ok {
            payload,
            cache_max_age: 60
        }) if payload.active
    ));
    assert!(called.get());
}
