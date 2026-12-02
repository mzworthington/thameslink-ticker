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
    let plan = plan_edge_get(None, "secret", || {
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
fn authorized_plan_always_runs_upstream_and_caches() {
    let called = Cell::new(false);
    let plan = plan_edge_get(Some("Bearer secret"), "secret", || {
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
fn async_plan_skips_upstream_when_unauthorized() {
    let called = Cell::new(false);
    let plan = poll_ready(plan_edge_get_async(None, "secret", || async {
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
}

#[test]
fn async_plan_awaits_upstream_when_authorized() {
    let called = Cell::new(false);
    let plan = poll_ready(plan_edge_get_async(
        Some("Bearer secret"),
        "secret",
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
