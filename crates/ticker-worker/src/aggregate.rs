//! Compose domain train/weather results into the wire payload.

use core::fmt::Write;

use ticker_protocol::{DisplayLine, TickerPayload, TrainInfo, TrainSeverity, WeatherInfo};

/// Build the doorway payload once aggregation is allowed.
#[must_use]
pub fn aggregate_ticker_payload(
    active: bool,
    train: TrainInfo,
    weather: WeatherInfo,
) -> TickerPayload {
    if !active {
        return TickerPayload::inactive();
    }
    TickerPayload {
        active: true,
        train,
        weather,
    }
}

/// Degraded train cue when the upstream feed fails.
#[must_use]
pub fn feed_error_train() -> TrainInfo {
    let mut line1 = DisplayLine::empty();
    let mut line2 = DisplayLine::empty();
    let _ = write!(line1, "FEED ERROR");
    let _ = write!(line2, "CHECK APP");
    TrainInfo {
        status: TrainSeverity::Disrupted,
        line1,
        line2,
    }
}
