//! Core 0 edge poll: Bearer GET + `serde_json_core` decode (no heap).
use heapless::String;
use ticker_protocol::{should_poll_commute, TickerPayload, UkCivilTime};

/// Errors from an edge poll attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgePollError {
    /// Transport / non-401 HTTP failure.
    Transport,
    /// HTTP 401 — wrong or missing Bearer.
    Unauthorized,
    /// Body did not deserialize as `TickerPayload`.
    Decode,
    /// Stack buffer too small for auth header or body.
    Buffer,
}

/// Borrowed HTTP response into a caller-owned buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpResponse<'a> {
    pub status: u16,
    pub body: &'a [u8],
}

/// Driven port: HTTPS GET used by Core 0 (mocked on host).
pub trait EdgeHttpClient {
    /// Fill `buf` with the response body; return status + body slice into `buf`.
    ///
    /// # Errors
    ///
    /// Returns [`EdgePollError::Transport`] or [`EdgePollError::Buffer`] from the adapter.
    fn get<'a>(
        &mut self,
        path: &str,
        authorization: &str,
        buf: &'a mut [u8],
    ) -> Result<HttpResponse<'a>, EdgePollError>;
}

/// Always-live edge root path.
pub const EDGE_POLL_PATH: &str = "/";

const BEARER_PREFIX: &str = "Bearer ";
const AUTH_CAPACITY: usize = 96;

/// Poll the edge with a Bearer token and decode a `TickerPayload` without heap allocation.
///
/// # Errors
///
/// Propagates transport failures, maps HTTP 401 to [`EdgePollError::Unauthorized`],
/// and maps serde failures to [`EdgePollError::Decode`].
pub fn poll_edge(
    client: &mut impl EdgeHttpClient,
    api_key: &str,
    body_buf: &mut [u8],
) -> Result<TickerPayload, EdgePollError> {
    let mut authorization = String::<AUTH_CAPACITY>::new();
    authorization
        .push_str(BEARER_PREFIX)
        .map_err(|()| EdgePollError::Buffer)?;
    authorization
        .push_str(api_key)
        .map_err(|()| EdgePollError::Buffer)?;

    let response = client.get(EDGE_POLL_PATH, authorization.as_str(), body_buf)?;
    match response.status {
        200 => {}
        401 => return Err(EdgePollError::Unauthorized),
        _ => return Err(EdgePollError::Transport),
    }

    serde_json_core::from_slice::<TickerPayload>(response.body)
        .map(|(payload, _)| payload)
        .map_err(|_| EdgePollError::Decode)
}

/// Poll the edge only during the UK commute window (or when `force` is set).
///
/// Outside the window without `force`, returns [`TickerPayload::inactive`]
/// without performing any HTTP request.
///
/// # Errors
///
/// Propagates errors from [`poll_edge`] when a poll is executed.
pub fn poll_edge_in_window(
    client: &mut impl EdgeHttpClient,
    api_key: &str,
    now_uk: UkCivilTime,
    force: bool,
    body_buf: &mut [u8],
) -> Result<TickerPayload, EdgePollError> {
    if !should_poll_commute(now_uk, force) {
        return Ok(TickerPayload::inactive());
    }
    poll_edge(client, api_key, body_buf)
}
