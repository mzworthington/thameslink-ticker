//! Rail Data Marketplace (RDM) LDBWS JSON anti-corruption layer.

use serde::{Deserialize, Serialize};
use ticker_protocol::{evaluate_thameslink_services, ServiceSnapshot, TrainInfo};

use crate::feed_error_train;

/// RDM Live Departure Board v1.2 (`GetDepBoardWithDetails` JSON) base endpoint.
pub const RDM_LDBWS_BASE_URL: &str =
    "https://api1.raildata.org.uk/1010-live-departure-board-dep1_2/LDBWS/api/20220120/GetDepBoardWithDetails";

/// HTTP header carrying the RDM consumer key (`RAILDATA_CONSUMER_KEY`).
pub const RDM_API_KEY_HEADER: &str = "x-apikey";

/// Origin station CRS code (Haywards Heath).
pub const RDM_ORIGIN_CRS: &str = "HHE";

/// Destination filter CRS code (London Bridge).
pub const RDM_DESTINATION_CRS: &str = "LBG";

/// Rows requested so at least four Thameslink (`TL`) services are visible alongside Southern.
pub const RDM_DEFAULT_NUM_ROWS: u8 = 10;

/// Maximum upcoming Thameslink departures returned in the edge JSON payload.
pub const RDM_MAX_DEPARTURES: usize = 4;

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
    pub std_display: String,
    pub etd_display: String,
    pub platform: Option<String>,
    pub destination: Option<String>,
    pub arrival_lbg: Option<String>,
    pub duration_mins: Option<u16>,
}

impl RdmService {
    /// Convert to the `#![no_std]` domain [`ServiceSnapshot`].
    #[must_use]
    pub fn as_snapshot(&self) -> ServiceSnapshot {
        ServiceSnapshot::new(
            self.atoc_code.as_str(),
            self.booked_departure.as_str(),
            self.realtime_departure.as_deref(),
            self.cancelled,
            self.delayed,
        )
    }

    /// Convert to a public edge summary for JSON clients / Swagger UI.
    #[must_use]
    pub fn to_departure_summary(&self) -> DepartureSummary {
        DepartureSummary {
            std: self.std_display.clone(),
            etd: self.etd_display.clone(),
            platform: self.platform.clone(),
            destination: self.destination.clone(),
            arrival_lbg: self.arrival_lbg.clone(),
            duration_mins: self.duration_mins,
            cancelled: self.cancelled,
        }
    }
}

/// Upcoming Thameslink service summary included in the edge JSON payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DepartureSummary {
    pub std: String,
    pub etd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival_lbg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_mins: Option<u16>,
    pub cancelled: bool,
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
    #[serde(default)]
    platform: Option<String>,
    #[serde(default)]
    destination: Option<Vec<RdmLocationDto>>,
    #[serde(default, rename = "isCancelled")]
    is_cancelled: bool,
    #[serde(default, rename = "filterLocationCancelled")]
    filter_location_cancelled: bool,
    #[serde(default, rename = "subsequentCallingPoints")]
    subsequent_calling_points: Option<Vec<RdmCallingPointGroupDto>>,
}

#[derive(Debug, Deserialize)]
struct RdmLocationDto {
    #[serde(default, rename = "locationName")]
    location_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RdmCallingPointGroupDto {
    #[serde(default, rename = "callingPoint")]
    calling_point: Vec<RdmCallingPointDto>,
}

#[derive(Debug, Deserialize)]
struct RdmCallingPointDto {
    #[serde(default)]
    crs: Option<String>,
    #[serde(default)]
    st: Option<String>,
    #[serde(default)]
    et: Option<String>,
}

/// Build the RDM LDBWS `GetDepBoardWithDetails` URL filtered to `destination_crs`.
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
    let snapshots: Vec<ServiceSnapshot> = owned.iter().map(RdmService::as_snapshot).collect();
    Ok(evaluate_thameslink_services(&snapshots))
}

/// Decode an RDM response into both [`TrainInfo`] and up to `limit` Thameslink departures.
pub fn evaluate_rdm_with_departures(
    json: &str,
    limit: usize,
) -> Result<(TrainInfo, Vec<DepartureSummary>), RdmError> {
    let owned = parse_rdm_departure_board(json)?;
    let snapshots: Vec<ServiceSnapshot> = owned.iter().map(RdmService::as_snapshot).collect();
    let (info, _) = evaluate_thameslink_services(&snapshots);
    let departures = next_thameslink_departures(&owned, limit);
    Ok((info, departures))
}

/// Extract up to `limit` Thameslink (`TL`) departure summaries in board order.
#[must_use]
pub fn next_thameslink_departures(services: &[RdmService], limit: usize) -> Vec<DepartureSummary> {
    services
        .iter()
        .filter(|svc| svc.atoc_code.eq_ignore_ascii_case("TL"))
        .take(limit)
        .map(RdmService::to_departure_summary)
        .collect()
}

/// Turn an upstream RDM fetch result into a [`TrainInfo`], degrading to `FEED ERROR` on failure.
#[must_use]
pub fn train_info_from_rdm_result(result: Result<&str, RdmError>) -> TrainInfo {
    result
        .and_then(evaluate_rdm_departure_board)
        .map_or_else(|_| feed_error_train(), |(info, _)| info)
}

/// Turn an upstream RDM fetch result into `(train_feed_ok, Vec<ServiceSnapshot>, Vec<DepartureSummary>)`.
#[must_use]
pub fn raw_services_and_departures_from_rdm_result(
    result: Result<&str, RdmError>,
    limit: usize,
) -> (bool, Vec<ServiceSnapshot>, Vec<DepartureSummary>) {
    result.and_then(parse_rdm_departure_board).map_or_else(
        |_| (false, Vec::new(), Vec::new()),
        |owned| {
            let snapshots = owned.iter().map(RdmService::as_snapshot).collect();
            let departures = next_thameslink_departures(&owned, limit);
            (true, snapshots, departures)
        },
    )
}

/// Turn an upstream RDM fetch result into `(TrainInfo, Vec<DepartureSummary>)`.
#[must_use]
pub fn train_and_departures_from_rdm_result(
    result: Result<&str, RdmError>,
    limit: usize,
) -> (TrainInfo, Vec<DepartureSummary>) {
    result
        .and_then(|json| evaluate_rdm_with_departures(json, limit))
        .unwrap_or_else(|_| (feed_error_train(), Vec::new()))
}

fn map_service_dto(dto: RdmTrainServiceDto) -> Option<RdmService> {
    let atoc_code = dto.operator_code?.trim().to_owned();
    if atoc_code.is_empty() {
        return None;
    }
    let std_raw = dto.std.as_deref()?.trim();
    let booked = normalize_hhmm(std_raw)?;
    let etd_trimmed = dto.etd.as_deref().map(str::trim);

    let cancelled = dto.is_cancelled
        || dto.filter_location_cancelled
        || etd_trimmed.is_some_and(|v| v.eq_ignore_ascii_case("cancelled"));

    let (realtime_departure, delayed) = if cancelled {
        (None, false)
    } else {
        interpret_etd(&booked, etd_trimmed)
    };

    let (arrival_lbg, duration_mins) = extract_destination_timing(
        dto.subsequent_calling_points.as_deref(),
        RDM_DESTINATION_CRS,
        realtime_departure.as_deref().unwrap_or(&booked),
        cancelled,
    );

    let platform = dto
        .platform
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let destination = dto
        .destination
        .as_deref()
        .and_then(|list| list.first())
        .and_then(|loc| loc.location_name.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    Some(RdmService {
        atoc_code,
        booked_departure: booked,
        realtime_departure,
        cancelled,
        delayed,
        std_display: std_raw.to_owned(),
        etd_display: etd_trimmed.unwrap_or(std_raw).to_owned(),
        platform,
        destination,
        arrival_lbg,
        duration_mins,
    })
}

fn extract_destination_timing(
    groups: Option<&[RdmCallingPointGroupDto]>,
    target_crs: &str,
    dep_hhmm: &str,
    cancelled: bool,
) -> (Option<String>, Option<u16>) {
    if cancelled {
        return (None, None);
    }
    let Some(groups) = groups else {
        return (None, None);
    };
    let calling_point = groups
        .iter()
        .flat_map(|g| g.calling_point.iter())
        .find(|cp| {
            cp.crs
                .as_deref()
                .is_some_and(|c| c.eq_ignore_ascii_case(target_crs))
        });

    let Some(cp) = calling_point else {
        return (None, None);
    };

    let scheduled = cp.st.as_deref().and_then(normalize_hhmm);
    let estimated = cp.et.as_deref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("on time") {
            scheduled.clone()
        } else {
            normalize_hhmm(trimmed)
        }
    });

    let arrival_hhmm = estimated.or(scheduled);
    let Some(arr) = arrival_hhmm else {
        return (None, None);
    };

    let duration = minutes_between_hhmm(dep_hhmm, &arr);
    (Some(format_hh_colon_mm(&arr)), duration)
}

fn minutes_between_hhmm(dep: &str, arr: &str) -> Option<u16> {
    let dep_mins = hhmm_to_minutes(dep)?;
    let arr_mins = hhmm_to_minutes(arr)?;
    let diff = if arr_mins >= dep_mins {
        arr_mins - dep_mins
    } else {
        arr_mins + 1440 - dep_mins
    };
    Some(diff)
}

fn hhmm_to_minutes(hhmm: &str) -> Option<u16> {
    if hhmm.len() != 4 {
        return None;
    }
    let h: u16 = hhmm.get(0..2)?.parse().ok()?;
    let m: u16 = hhmm.get(2..4)?.parse().ok()?;
    if h < 24 && m < 60 {
        Some(h * 60 + m)
    } else {
        None
    }
}

fn format_hh_colon_mm(hhmm: &str) -> String {
    match (hhmm.get(0..2), hhmm.get(2..4)) {
        (Some(hh), Some(mm)) => format!("{hh}:{mm}"),
        _ => hhmm.to_owned(),
    }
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
