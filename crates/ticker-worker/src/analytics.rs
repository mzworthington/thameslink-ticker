//! Non-blocking Analytics Engine sample shaping for doorway polls.

use ticker_protocol::{DisplayLine, TickerPayload, TrainSeverity};

/// Dataset index for the HHE→LBG commute corridor.
pub const ANALYTICS_INDEX: &str = "hhe-lbg";

/// One Analytics Engine data point (blobs + double + index).
#[derive(Debug, Clone, PartialEq)]
pub struct AnalyticsSample {
    pub status: &'static str,
    pub line1: DisplayLine,
    pub weather_summary: DisplayLine,
    pub max_delay_mins: f64,
    pub index: &'static str,
}

/// Map a successful or inactive payload onto an AE sample.
#[must_use]
pub fn analytics_sample_from_payload(payload: &TickerPayload) -> AnalyticsSample {
    let evaluated = payload.evaluate();
    AnalyticsSample {
        status: severity_blob(evaluated.train.status),
        line1: evaluated.train.line1,
        weather_summary: evaluated.weather.summary,
        max_delay_mins: f64::from(evaluated.max_delay_mins),
        index: ANALYTICS_INDEX,
    }
}

/// Sample for a rejected poll — status only, never echoes Bearer material.
#[must_use]
pub const fn analytics_sample_unauthorized() -> AnalyticsSample {
    AnalyticsSample {
        status: "unauthorized",
        line1: DisplayLine::empty(),
        weather_summary: DisplayLine::empty(),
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
    fn write_data_point(&mut self, sample: &AnalyticsSample) -> Result<(), AnalyticsWriteError>;
}

/// Attempt an AE write; always returns `true` so the HTTP response path continues.
pub fn emit_analytics_sample(sink: &mut impl AnalyticsSink, sample: &AnalyticsSample) -> bool {
    let _ = sink.write_data_point(sample);
    true
}
