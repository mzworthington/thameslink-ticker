use std::cell::Cell;

use ticker_worker::{plan_edge_get, EdgePlan, TickerPayload};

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
