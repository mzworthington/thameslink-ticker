//! Pure Thameslink departure classification for the doorway matrix.

use core::fmt::Write;

use crate::{DisplayLine, TrainInfo, TrainSeverity};

type Flagged<'a> = (&'a ServiceSnapshot<'a>, TrainSeverity, Option<u32>);

/// One departure snapshot after anti-corruption mapping from an upstream feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceSnapshot<'a> {
    /// Operator code (`TL` for Thameslink, `SN` for Southern, …).
    pub atoc_code: &'a str,
    /// Booked departure as `HHMM` (four digits).
    pub booked_departure: &'a str,
    /// Live departure as `HHMM`, when known.
    pub realtime_departure: Option<&'a str>,
    /// True when the service is cancelled.
    pub cancelled: bool,
    /// True when the feed reports an unquantified delay (e.g. LDBWS `etd: "Delayed"`).
    pub delayed: bool,
}

/// Evaluate up to the next four Thameslink services.
///
/// Returns display lines plus the flagged delay in whole minutes (0 when ok).
#[must_use]
pub fn evaluate_thameslink_services(services: &[ServiceSnapshot<'_>]) -> (TrainInfo, u32) {
    let tl: heapless::Vec<&ServiceSnapshot<'_>, 4> = services
        .iter()
        .filter(|s| s.atoc_code == "TL")
        .take(4)
        .collect();

    let mut flagged: Option<Flagged<'_>> = None;
    let mut next_healthy: Option<&str> = None;

    for svc in tl {
        let delay = compute_delay_mins(svc.booked_departure, svc.realtime_departure);
        let severity = classify_service(svc.cancelled, svc.delayed, delay);

        if severity != TrainSeverity::Ok && flagged.is_none() {
            flagged = Some((svc, severity, delay));
        } else if severity == TrainSeverity::Ok
            && next_healthy.is_none()
            && svc.booked_departure.len() == 4
        {
            next_healthy = Some(svc.booked_departure);
        }
    }

    let Some((svc, severity, delay)) = flagged else {
        return (TrainInfo::clear(TrainSeverity::Ok), 0);
    };

    let mut line1 = DisplayLine::empty();
    let hhmm = format_hhmm(svc.booked_departure);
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
