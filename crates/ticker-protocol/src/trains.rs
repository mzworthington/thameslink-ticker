use core::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::{DisplayLine, TrainInfo, TrainSeverity};

const THAMESLINK_ATOC: &str = "TL";
const MAX_THAMESLINK_SERVICES: usize = 4;
const HHMM_LEN: usize = 4;
const MINOR_DELAY_MINS: u32 = 5;
const DISRUPTED_DELAY_MINS: u32 = 15;
const MINUTES_PER_DAY: i32 = 24 * 60;
const MIDNIGHT_WRAP_THRESHOLD_MINS: i32 = -12 * 60;

type Flagged<'a> = (&'a ServiceSnapshot, TrainSeverity, Option<u32>);

pub type ShortToken = heapless::String<8>;

fn short_token(input: &str) -> ShortToken {
    let mut out = ShortToken::new();
    for ch in input.chars().take(8) {
        if out.push(ch).is_err() {
            break;
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

#[must_use]
pub fn evaluate_thameslink_services(services: &[ServiceSnapshot]) -> (TrainInfo, u32) {
    let tl: heapless::Vec<&ServiceSnapshot, MAX_THAMESLINK_SERVICES> = services
        .iter()
        .filter(|s| s.atoc_code.as_str() == THAMESLINK_ATOC)
        .take(MAX_THAMESLINK_SERVICES)
        .collect();

    let mut flagged: Option<Flagged<'_>> = None;
    let mut next_healthy: Option<&str> = None;

    for svc in tl {
        let delay = compute_delay_mins(
            svc.booked_departure.as_str(),
            svc.realtime_departure.as_deref(),
        );
        let severity = classify_service(svc.cancelled, svc.delayed, delay);

        if severity != TrainSeverity::Ok && flagged.is_none() {
            flagged = Some((svc, severity, delay));
        } else if severity == TrainSeverity::Ok
            && next_healthy.is_none()
            && svc.booked_departure.len() == HHMM_LEN
        {
            next_healthy = Some(svc.booked_departure.as_str());
        }
    }

    let Some((svc, severity, delay)) = flagged else {
        return (TrainInfo::clear(TrainSeverity::Ok), 0);
    };

    (
        TrainInfo {
            status: severity,
            line1: format_flagged_line1(svc, delay),
            line2: format_next_line2(next_healthy),
        },
        delay.unwrap_or(0),
    )
}

fn format_flagged_line1(svc: &ServiceSnapshot, delay: Option<u32>) -> DisplayLine {
    let mut line1 = DisplayLine::empty();
    let hhmm = format_hhmm(svc.booked_departure.as_str());
    if svc.cancelled {
        let _ = write!(line1, "{} CANC", hhmm.as_str());
    } else if let Some(d) = delay {
        let _ = write!(line1, "{} +{}m", hhmm.as_str(), d);
    } else {
        let _ = write!(line1, "{} DLY", hhmm.as_str());
    }
    line1
}

fn format_next_line2(next_healthy: Option<&str>) -> DisplayLine {
    let mut line2 = DisplayLine::empty();
    if let Some(next) = next_healthy {
        let _ = write!(line2, "NEXT {}", format_hhmm(next).as_str());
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

fn format_hhmm(raw: &str) -> DisplayLine {
    let mut out = DisplayLine::empty();
    if raw.len() == HHMM_LEN {
        if let (Some(hh), Some(mm)) = (raw.get(0..2), raw.get(2..4)) {
            let _ = write!(out, "{hh}:{mm}");
            return out;
        }
    }
    let _ = write!(out, "--:--");
    out
}

fn compute_delay_mins(booked: &str, realtime: Option<&str>) -> Option<u32> {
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
