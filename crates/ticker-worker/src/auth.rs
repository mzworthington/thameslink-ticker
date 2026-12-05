//! Bearer token gate for the public doorway endpoint.

use subtle::ConstantTimeEq;
use ticker_protocol::TickerPayload;

/// Result of the auth gate before any upstream I/O.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "fixed-capacity heapless TickerPayload avoids heap allocations in shared no_std type"
)]
pub enum AuthOutcome {
    /// Caller may proceed; payload already produced by the upstream closure.
    Ok(TickerPayload),
    /// Missing or invalid Bearer token — do not call upstream.
    Unauthorized,
}

/// Constant-time Bearer check against the shared edge secret.
#[must_use]
pub fn authorize_bearer(authorization_header: Option<&str>, expected_key: &str) -> bool {
    let Some(header) = authorization_header else {
        return false;
    };
    let Some(token) = header.strip_prefix("Bearer ") else {
        return false;
    };
    if token.len() != expected_key.len() {
        return false;
    }
    token.as_bytes().ct_eq(expected_key.as_bytes()).into()
}

/// Run `upstream` only when the Bearer token matches.
#[must_use]
pub fn handle_authenticated_poll<F>(
    authorization_header: Option<&str>,
    expected_key: &str,
    upstream: F,
) -> AuthOutcome
where
    F: FnOnce() -> TickerPayload,
{
    if !authorize_bearer(authorization_header, expected_key) {
        return AuthOutcome::Unauthorized;
    }
    AuthOutcome::Ok(upstream())
}
