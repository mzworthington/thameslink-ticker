use subtle::ConstantTimeEq;
use ticker_protocol::TickerPayload;

const BEARER_PREFIX: &str = "Bearer ";

#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "fixed-capacity heapless TickerPayload avoids heap allocations in shared no_std type"
)]
pub enum AuthOutcome {
    Ok(TickerPayload),
    Unauthorized,
}

#[must_use]
pub fn authorize_bearer(authorization_header: Option<&str>, expected_key: &str) -> bool {
    let Some(header) = authorization_header else {
        return false;
    };
    let Some(token) = header.strip_prefix(BEARER_PREFIX) else {
        return false;
    };
    if token.len() != expected_key.len() {
        return false;
    }
    token.as_bytes().ct_eq(expected_key.as_bytes()).into()
}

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
