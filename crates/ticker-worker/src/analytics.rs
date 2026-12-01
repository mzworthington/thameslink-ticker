//! Non-blocking Analytics Engine sample shaping for doorway polls.

use ticker_protocol::{TickerPayload, TrainSeverity};

/// Dataset index for the HHE→LBG commute corridor.
pub const ANALYTICS_INDEX: &str = "hhe-lbg";

/// One Analytics Engine data point (blobs + double + index).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnalyticsSample<'a> {
    pub status: &'static str,
    pub line1: &'a str,
    pub weather_summary: &'a str,
    pub max_delay_mins: f64,
    pub index: &'static str,
}

/// Map a successful or inactive payload onto an AE sample.
#[must_use]
pub fn analytics_sample_from_payload(payload: &TickerPayload) -> AnalyticsSample<'_> {
    AnalyticsSample {
        status: severity_blob(payload.train.status),
        line1: payload.train.line1.as_str(),
        weather_summary: payload.weather.summary.as_str(),
        max_delay_mins: parse_delay_mins(payload.train.line1.as_str()),
        index: ANALYTICS_INDEX,
    }
}

/// Sample for a rejected poll — status only, never echoes Bearer material.
#[must_use]
pub const fn analytics_sample_unauthorized() -> AnalyticsSample<'static> {
    AnalyticsSample {
        status: "unauthorized",
        line1: "",
        weather_summary: "",
        max_delay_mins: 0.0,
        index: ANALYTICS_INDEX,
    }
}

const fn severity_blob(status: TrainSeverity) -> &'static str {
    match status {
        TrainSeverity::Inactive => "inactive",
        TrainSeverity::Ok => "ok",
        TrainSeverity::Minor => "minor",
        TrainSeverity::Disrupted => "disrupted",
    }
}

/// Failure writing to Analytics Engine (binding missing or platform error).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalyticsWriteError;

/// Driven port for Workers Analytics Engine `writeDataPoint`.
pub trait AnalyticsSink {
    /// Persist one sample.
    ///
    /// # Errors
    ///
    /// Returns [`AnalyticsWriteError`] when the binding or platform write fails.
    fn write_data_point(&mut self, sample: &AnalyticsSample<'_>)
        -> Result<(), AnalyticsWriteError>;
}

/// Attempt an AE write; always returns `true` so the HTTP response path continues.
pub fn emit_analytics_sample(sink: &mut impl AnalyticsSink, sample: &AnalyticsSample<'_>) -> bool {
    let _ = sink.write_data_point(sample);
    true
}

fn parse_delay_mins(line1: &str) -> f64 {
    let Some(plus) = line1.find('+') else {
        return 0.0;
    };
    let rest = line1.get(plus.saturating_add(1)..).unwrap_or("");
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse::<f64>().unwrap_or(0.0)
}
