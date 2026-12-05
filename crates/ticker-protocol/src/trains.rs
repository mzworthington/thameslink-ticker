//! Pure Thameslink departure classification for the doorway matrix.

use core::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::{DisplayLine, TrainInfo, TrainSeverity};

type Flagged<'a> = (&'a ServiceSnapshot, TrainSeverity, Option<u32>);

/// Fixed-capacity short wire token for operator codes and `HHMM` times.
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

/// One departure snapshot after anti-corruption mapping from an upstream feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceSnapshot {
    /// Operator code (`TL` for Thameslink, `SN` for Southern, …).
    pub atoc_code: ShortToken,
    /// Booked departure as `HHMM` (four digits).
    pub booked_departure: ShortToken,
    /// Live departure as `HHMM`, when known.
    pub realtime_departure: Option<ShortToken>,
    /// True when the service is cancelled.
    pub cancelled: bool,
    /// True when the feed reports an unquantified delay (e.g. LDBWS `etd: "Delayed"`).
    pub delayed: bool,
}

impl ServiceSnapshot {
    /// Construct a snapshot from string slices, truncating tokens cleanly.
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

/// Evaluate up to the next four Thameslink services.
///
/// Returns display lines plus the flagged delay in whole minutes (0 when ok).
#[must_use]
pub fn evaluate_thameslink_services(services: &[ServiceSnapshot]) -> (TrainInfo, u32) {
    let tl: heapless::Vec<&ServiceSnapshot, 4> = services
        .iter()
        .filter(|s| s.atoc_code.as_str() == "TL")
        .take(4)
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
            && svc.booked_departure.len() == 4
        {
            next_healthy = Some(svc.booked_departure.as_str());
        }
    }

    let Some((svc, severity, delay)) = flagged else {
        return (TrainInfo::clear(TrainSeverity::Ok), 0);
    };

    let mut line1 = DisplayLine::empty();
    let hhmm = format_hhmm(svc.booked_departure.as_str());
    if svc.cancelled {
        let _ = write!(line1, "{} CANC", hhmm.as_str());
    } else if let Some(d) = delay {
        let _ = write!(line1, "{} +{}m", hhmm.as_str(), d);
    } else {
        let _ = write!(line1, "{} DLY", hhmm.as_str());
    }

    let mut line2 = DisplayLine::empty();
    if let Some(next) = next_healthy {
        let _ = write!(line2, "NEXT {}", format_hhmm(next).as_str());
    } else {
        let _ = write!(line2, "NO ALT TL");
    }

    (
        TrainInfo {
            status: severity,
            line1,
            line2,
        },
        delay.unwrap_or(0),
    )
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
        Some(d) if d >= 15 => TrainSeverity::Disrupted,
        Some(d) if d >= 5 => TrainSeverity::Minor,
        None if delayed => TrainSeverity::Minor,
        _ => TrainSeverity::Ok,
    }
}

fn format_hhmm(raw: &str) -> DisplayLine {
    let mut out = DisplayLine::empty();
    if raw.len() == 4 {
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
    if booked.len() != 4 || rt.len() != 4 {
        return None;
    }
    let bh: i32 = booked.get(0..2)?.parse().ok()?;
    let bm: i32 = booked.get(2..4)?.parse().ok()?;
    let rh: i32 = rt.get(0..2)?.parse().ok()?;
    let rm: i32 = rt.get(2..4)?.parse().ok()?;
    let mut diff = (rh * 60 + rm) - (bh * 60 + bm);
    if diff < -720 {
        diff += 1440;
    }
    u32::try_from(diff.max(0)).ok()
}
