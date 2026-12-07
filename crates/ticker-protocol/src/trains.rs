use core::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::{feed_error_train, DisplayLine, TrainInfo, TrainSeverity};

const THAMESLINK_ATOC: &str = "TL";
pub const MAX_DEPARTURES: usize = 4;
const HHMM_LEN: usize = 4;
const MINOR_DELAY_MINS: u32 = 5;
const DISRUPTED_DELAY_MINS: u32 = 15;
const MINUTES_PER_DAY: i32 = 24 * 60;
const MIDNIGHT_WRAP_THRESHOLD_MINS: i32 = -12 * 60;

type Flagged<'a> = (&'a ServiceSnapshot, TrainSeverity, Option<u32>);

pub type ShortToken = heapless::String<8>;
pub type TimeHhMm = heapless::String<5>;
pub type DestinationName = heapless::String<32>;

fn short_token(input: &str) -> ShortToken {
    let mut out = ShortToken::new();
    for ch in input.chars().take(8) {
        if out.push(ch).is_err() {
            break;
        }
    }
    out
}

#[must_use]
pub fn time_hhmm(input: &str) -> TimeHhMm {
    let mut out = TimeHhMm::new();
    for ch in input.chars().take(5) {
        if out.push(ch).is_err() {
            break;
        }
    }
    out
}

#[must_use]
pub fn destination_name(input: &str) -> DestinationName {
    let mut out = DestinationName::new();
    for ch in input.chars().take(32) {
        if out.push(ch).is_err() {
            break;
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepartureState {
    OnTime,
    Delayed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlaggedDeparture {
    pub scheduled: TimeHhMm,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<TimeHhMm>,
    pub state: DepartureState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay_mins: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainDeparture {
    pub scheduled: TimeHhMm,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<TimeHhMm>,
    pub state: DepartureState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay_mins: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<ShortToken>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<DestinationName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrival: Option<TimeHhMm>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_mins: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainCorridor {
    pub status: TrainSeverity,
    pub feed_ok: bool,
    pub delay_mins: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flagged: Option<FlaggedDeparture>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_healthy: Option<TimeHhMm>,
    pub departures: heapless::Vec<TrainDeparture, MAX_DEPARTURES>,
}

impl TrainCorridor {
    #[must_use]
    pub const fn inactive() -> Self {
        Self {
            status: TrainSeverity::Inactive,
            feed_ok: true,
            delay_mins: 0,
            flagged: None,
            next_healthy: None,
            departures: heapless::Vec::new(),
        }
    }

    #[must_use]
    pub const fn feed_error() -> Self {
        Self {
            status: TrainSeverity::Disrupted,
            feed_ok: false,
            delay_mins: 0,
            flagged: None,
            next_healthy: None,
            departures: heapless::Vec::new(),
        }
    }

    #[must_use]
    pub fn from_services(
        feed_ok: bool,
        services: &[ServiceSnapshot],
        departures: &[TrainDeparture],
    ) -> Self {
        if !feed_ok {
            return Self::feed_error();
        }

        let tl: heapless::Vec<&ServiceSnapshot, MAX_DEPARTURES> = services
            .iter()
            .filter(|s| s.atoc_code.as_str() == THAMESLINK_ATOC)
            .take(MAX_DEPARTURES)
            .collect();

        let mut flagged_raw: Option<Flagged<'_>> = None;
        let mut next_healthy: Option<TimeHhMm> = None;

        for svc in tl {
            let delay = compute_delay_mins(
                svc.booked_departure.as_str(),
                svc.realtime_departure.as_deref(),
            );
            let severity = classify_service(svc.cancelled, svc.delayed, delay);

            if severity != TrainSeverity::Ok && flagged_raw.is_none() {
                flagged_raw = Some((svc, severity, delay));
            } else if severity == TrainSeverity::Ok
                && next_healthy.is_none()
                && svc.booked_departure.len() == HHMM_LEN
            {
                next_healthy = Some(format_time_hhmm(svc.booked_departure.as_str()));
            }
        }

        let mut bounded_departures = heapless::Vec::new();
        for dep in departures.iter().take(MAX_DEPARTURES) {
            let _ = bounded_departures.push(dep.clone());
        }

        let Some((svc, severity, delay)) = flagged_raw else {
            return Self {
                status: TrainSeverity::Ok,
                feed_ok: true,
                delay_mins: 0,
                flagged: None,
                next_healthy,
                departures: bounded_departures,
            };
        };

        Self {
            status: severity,
            feed_ok: true,
            delay_mins: delay.unwrap_or(0),
            flagged: Some(build_flagged_departure(svc, delay)),
            next_healthy,
            departures: bounded_departures,
        }
    }

    #[must_use]
    pub fn to_train_info(&self) -> TrainInfo {
        if !self.feed_ok {
            return feed_error_train();
        }
        match self.status {
            TrainSeverity::Inactive | TrainSeverity::Ok => TrainInfo::clear(self.status),
            TrainSeverity::Minor | TrainSeverity::Disrupted => {
                let Some(flagged) = &self.flagged else {
                    return feed_error_train();
                };
                TrainInfo {
                    status: self.status,
                    line1: format_flagged_line1(flagged),
                    line2: format_next_line2(self.next_healthy.as_ref()),
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceSnapshot {
    pub atoc_code: ShortToken,
    pub booked_departure: ShortToken,
    pub realtime_departure: Option<ShortToken>,
    pub cancelled: bool,
    pub delayed: bool,
}

impl ServiceSnapshot {
    #[must_use]
    pub fn new(
        atoc_code: &str,
        booked_departure: &str,
        realtime_departure: Option<&str>,
        cancelled: bool,
        delayed: bool,
    ) -> Self {
        Self {
            atoc_code: short_token(atoc_code),
            booked_departure: short_token(booked_departure),
            realtime_departure: realtime_departure.map(short_token),
            cancelled,
            delayed,
        }
    }
}

fn build_flagged_departure(svc: &ServiceSnapshot, delay: Option<u32>) -> FlaggedDeparture {
    let state = if svc.cancelled {
        DepartureState::Cancelled
    } else {
        DepartureState::Delayed
    };
    let expected = if svc.cancelled {
        None
    } else {
        svc.realtime_departure
            .as_deref()
            .filter(|rt| rt.len() == HHMM_LEN)
            .map(format_time_hhmm)
    };
    FlaggedDeparture {
        scheduled: format_time_hhmm(svc.booked_departure.as_str()),
        expected,
        state,
        delay_mins: delay,
    }
}

#[must_use]
pub fn evaluate_thameslink_services(services: &[ServiceSnapshot]) -> (TrainInfo, u32) {
    let corridor = TrainCorridor::from_services(true, services, &[]);
    let info = corridor.to_train_info();
    (info, corridor.delay_mins)
}

fn format_flagged_line1(flagged: &FlaggedDeparture) -> DisplayLine {
    let mut line1 = DisplayLine::empty();
    let hhmm = flagged.scheduled.as_str();
    match flagged.state {
        DepartureState::Cancelled => {
            let _ = write!(line1, "{hhmm} CANC");
        }
        DepartureState::Delayed | DepartureState::OnTime => {
            if let Some(d) = flagged.delay_mins {
                let _ = write!(line1, "{hhmm} +{d}m");
            } else {
                let _ = write!(line1, "{hhmm} DLY");
            }
        }
    }
    line1
}

fn format_next_line2(next_healthy: Option<&TimeHhMm>) -> DisplayLine {
    let mut line2 = DisplayLine::empty();
    if let Some(next) = next_healthy {
        let _ = write!(line2, "NEXT {}", next.as_str());
    } else {
        let _ = write!(line2, "NO ALT TL");
    }
    line2
}

const fn classify_service(
    cancelled: bool,
    delayed: bool,
    delay_mins: Option<u32>,
) -> TrainSeverity {
    if cancelled {
        return TrainSeverity::Disrupted;
    }
    match delay_mins {
        Some(d) if d >= DISRUPTED_DELAY_MINS => TrainSeverity::Disrupted,
        Some(d) if d >= MINOR_DELAY_MINS => TrainSeverity::Minor,
        None if delayed => TrainSeverity::Minor,
        _ => TrainSeverity::Ok,
    }
}

#[must_use]
pub fn format_time_hhmm(raw: &str) -> TimeHhMm {
    let mut out = TimeHhMm::new();
    if raw.len() == HHMM_LEN {
        if let (Some(hh), Some(mm)) = (raw.get(0..2), raw.get(2..4)) {
            let _ = write!(out, "{hh}:{mm}");
            return out;
        }
    }
    if raw.len() == 5 && raw.as_bytes().get(2) == Some(&b':') {
        let _ = out.push_str(raw);
        return out;
    }
    let _ = write!(out, "--:--");
    out
}

#[must_use]
pub fn compute_delay_mins(booked: &str, realtime: Option<&str>) -> Option<u32> {
    let rt = realtime?;
    if booked.len() != HHMM_LEN || rt.len() != HHMM_LEN {
        return None;
    }
    let bh: i32 = booked.get(0..2)?.parse().ok()?;
    let bm: i32 = booked.get(2..4)?.parse().ok()?;
    let rh: i32 = rt.get(0..2)?.parse().ok()?;
    let rm: i32 = rt.get(2..4)?.parse().ok()?;
    let mut diff = (rh * 60 + rm) - (bh * 60 + bm);
    if diff < MIDNIGHT_WRAP_THRESHOLD_MINS {
        diff += MINUTES_PER_DAY;
    }
    u32::try_from(diff.max(0)).ok()
}
