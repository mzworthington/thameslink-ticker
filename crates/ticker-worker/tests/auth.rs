use std::cell::Cell;

use ticker_worker::{authorize_bearer, handle_authenticated_poll, AuthOutcome};

#[test]
fn missing_authorization_is_rejected() {
    assert!(!authorize_bearer(None, "secret-key"));
}

#[test]
fn wrong_or_truncated_bearer_is_rejected() {
    assert!(!authorize_bearer(Some("Bearer wrong"), "secret-key"));
    assert!(!authorize_bearer(Some("Bearer secret-ke"), "secret-key"));
    assert!(!authorize_bearer(Some("secret-key"), "secret-key"));
}

#[test]
fn matching_bearer_is_accepted() {
    assert!(authorize_bearer(Some("Bearer secret-key"), "secret-key"));
}

#[test]
fn unauthorized_poll_never_invokes_upstream() {
    let called = Cell::new(false);
    let outcome = handle_authenticated_poll(None, "secret-key", || {
        called.set(true);
        ticker_protocol::TickerPayload::inactive()
    });
    assert_eq!(outcome, AuthOutcome::Unauthorized);
    assert!(!called.get());
}

#[test]
fn authorized_poll_invokes_upstream() {
    let called = Cell::new(false);
    let outcome = handle_authenticated_poll(Some("Bearer secret-key"), "secret-key", || {
        called.set(true);
        ticker_protocol::TickerPayload::inactive()
    });
    assert!(matches!(outcome, AuthOutcome::Ok(_)));
    assert!(called.get());
}
