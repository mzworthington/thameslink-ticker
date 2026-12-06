use heapless::String;
use ticker_protocol::{should_poll_commute, TickerPayload, UkCivilTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgePollError {
    Transport,
    Unauthorized,
    Decode,
    Buffer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpResponse<'a> {
    pub status: u16,
    pub body: &'a [u8],
}

pub trait EdgeHttpClient {
    fn get<'a>(
        &mut self,
        path: &str,
        authorization: &str,
        buf: &'a mut [u8],
    ) -> Result<HttpResponse<'a>, EdgePollError>;
}

pub const EDGE_POLL_PATH: &str = "/";

const BEARER_PREFIX: &str = "Bearer ";
const AUTH_CAPACITY: usize = 128;

pub fn format_bearer_header(api_key: &str) -> Result<String<AUTH_CAPACITY>, EdgePollError> {
    let mut authorization = String::<AUTH_CAPACITY>::new();
    authorization
        .push_str(BEARER_PREFIX)
        .map_err(|()| EdgePollError::Buffer)?;
    authorization
        .push_str(api_key)
        .map_err(|()| EdgePollError::Buffer)?;
    Ok(authorization)
}

pub fn decode_edge_response(status: u16, body: &[u8]) -> Result<TickerPayload, EdgePollError> {
    match status {
        200 => {}
        401 => return Err(EdgePollError::Unauthorized),
        _ => return Err(EdgePollError::Transport),
    }

    serde_json_core::from_slice::<TickerPayload>(body)
        .map(|(payload, _)| payload)
        .map_err(|_| EdgePollError::Decode)
}

pub fn poll_edge(
    client: &mut impl EdgeHttpClient,
    api_key: &str,
    body_buf: &mut [u8],
) -> Result<TickerPayload, EdgePollError> {
    let authorization = format_bearer_header(api_key)?;
    let response = client.get(EDGE_POLL_PATH, authorization.as_str(), body_buf)?;
    decode_edge_response(response.status, response.body)
}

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
