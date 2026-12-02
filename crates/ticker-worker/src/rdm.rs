//! Rail Data Marketplace (RDM) LDBWS JSON anti-corruption layer.

use serde::Deserialize;
use ticker_protocol::{evaluate_thameslink_services, ServiceSnapshot, TrainInfo};

use crate::feed_error_train;

/// RDM Live Departure Board v1.2 (LDBWS JSON) base endpoint.
pub const RDM_LDBWS_BASE_URL: &str =
    "https://api1.raildata.org.uk/1010-live-departure-board-dep1_2/LDBWS/api/20220120/GetDepartureBoard";

/// HTTP header carrying the RDM consumer key (`RAILDATA_CONSUMER_KEY`).
pub const RDM_API_KEY_HEADER: &str = "x-apikey";

/// Origin station CRS code (Haywards Heath).
pub const RDM_ORIGIN_CRS: &str = "HHE";

/// Destination filter CRS code (London Bridge).
pub const RDM_DESTINATION_CRS: &str = "LBG";

/// Rows requested so at least four Thameslink (`TL`) services are visible alongside Southern.
pub const RDM_DEFAULT_NUM_ROWS: u8 = 10;

/// User-Agent sent to RDM (Apigee gateway rejects requests without one).
pub const RDM_USER_AGENT: &str = "thameslink-ticker/0.1";

/// Failure fetching or decoding the RDM departure board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RdmError {
    /// Worker secret binding `RAILDATA_CONSUMER_KEY` is absent or empty.
    MissingToken,
    /// Network or Workers `Fetch` failure.
    Transport,
    /// Non-200 HTTP status returned by RDM.
    HttpStatus(u16),
    /// Response body could not be parsed as an LDBWS departure board.
    InvalidJson,
}

/// Owned departure snapshot decoded from RDM before domain evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmService {
    pub atoc_code: String,
    pub booked_departure: String,
    pub realtime_departure: Option<String>,
    pub cancelled: bool,
    pub delayed: bool,
}

impl RdmService {
    /// Borrow as the `#![no_std]` domain [`ServiceSnapshot`].
    #[must_use]
    pub fn as_snapshot(&self) -> ServiceSnapshot<'_> {
        ServiceSnapshot {
            atoc_code: self.atoc_code.as_str(),
            booked_departure: self.booked_departure.as_str(),
            realtime_departure: self.realtime_departure.as_deref(),
            cancelled: self.cancelled,
            delayed: self.delayed,
        }
    }
}

#[derive(Debug, Deserialize)]
struct RdmDepartureBoardDto {
    #[serde(default, rename = "trainServices")]
    train_services: Option<Vec<RdmTrainServiceDto>>,
}

#[derive(Debug, Deserialize)]
struct RdmTrainServiceDto {
    #[serde(default, rename = "operatorCode")]
    operator_code: Option<String>,
    #[serde(default)]
    std: Option<String>,
    #[serde(default)]
    etd: Option<String>,
    #[serde(default, rename = "isCancelled")]
    is_cancelled: bool,
    #[serde(default, rename = "filterLocationCancelled")]
    filter_location_cancelled: bool,
}

/// Build the RDM LDBWS `GetDepartureBoard` URL filtered to `destination_crs`.
#[must_use]
pub fn rdm_departure_board_url(origin_crs: &str, destination_crs: &str, num_rows: u8) -> String {
    format!(
        "{RDM_LDBWS_BASE_URL}/{origin_crs}?numRows={num_rows}&filterCrs={destination_crs}&filterType=to"
    )
}

/// Decode an RDM LDBWS JSON response into normalized [`RdmService`] snapshots.
pub fn parse_rdm_departure_board(json: &str) -> Result<Vec<RdmService>, RdmError> {
    let dto: RdmDepartureBoardDto =
        serde_json::from_str(json).map_err(|_| RdmError::InvalidJson)?;
    let services = dto.train_services.unwrap_or_default();
    Ok(services.into_iter().filter_map(map_service_dto).collect())
}

/// Decode an RDM LDBWS JSON response and evaluate Thameslink severity + delay.
pub fn evaluate_rdm_departure_board(json: &str) -> Result<(TrainInfo, u32), RdmError> {
    let owned = parse_rdm_departure_board(json)?;
    let snapshots: Vec<ServiceSnapshot<'_>> = owned.iter().map(RdmService::as_snapshot).collect();
    Ok(evaluate_thameslink_services(&snapshots))
}

/// Turn an upstream RDM fetch result into a [`TrainInfo`], degrading to `FEED ERROR` on failure.
#[must_use]
pub fn train_info_from_rdm_result(result: Result<&str, RdmError>) -> TrainInfo {
    result
        .and_then(evaluate_rdm_departure_board)
        .map_or_else(|_| feed_error_train(), |(info, _)| info)
}

fn map_service_dto(dto: RdmTrainServiceDto) -> Option<RdmService> {
    let atoc_code = dto.operator_code?.trim().to_owned();
    if atoc_code.is_empty() {
        return None;
    }
    let booked = normalize_hhmm(dto.std.as_deref()?)?;
    let etd_trimmed = dto.etd.as_deref().map(str::trim);

    let cancelled = dto.is_cancelled
        || dto.filter_location_cancelled
        || etd_trimmed.is_some_and(|v| v.eq_ignore_ascii_case("cancelled"));

    let (realtime_departure, delayed) = if cancelled {
        (None, false)
    } else {
        interpret_etd(&booked, etd_trimmed)
    };

    Some(RdmService {
        atoc_code,
        booked_departure: booked,
        realtime_departure,
        cancelled,
        delayed,
    })
}

fn interpret_etd(booked: &str, etd: Option<&str>) -> (Option<String>, bool) {
    let Some(raw) = etd else {
        return (None, false);
    };
    if raw.eq_ignore_ascii_case("on time") {
        return (Some(booked.to_owned()), false);
    }
    if raw.eq_ignore_ascii_case("delayed") {
        return (None, true);
    }
    (normalize_hhmm(raw), false)
}

fn normalize_hhmm(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.len() == 5 && trimmed.as_bytes().get(2) == Some(&b':') {
        let hh = trimmed.get(0..2)?;
        let mm = trimmed.get(3..5)?;
        return combine_digits(hh, mm);
    }
    if trimmed.len() == 4 {
        let hh = trimmed.get(0..2)?;
        let mm = trimmed.get(2..4)?;
        return combine_digits(hh, mm);
    }
    None
}

fn combine_digits(hh: &str, mm: &str) -> Option<String> {
    let h: u8 = hh.parse().ok()?;
    let m: u8 = mm.parse().ok()?;
    if h < 24
        && m < 60
        && hh.bytes().all(|b| b.is_ascii_digit())
        && mm.bytes().all(|b| b.is_ascii_digit())
    {
        return Some(format!("{hh}{mm}"));
    }
    None
}
