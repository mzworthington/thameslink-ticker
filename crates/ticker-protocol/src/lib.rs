//! Shared doorway ticker domain types (`#![no_std]`).
#![no_std]

mod commute;
mod trains;
mod weather;

pub use commute::{is_commute_window_uk, should_poll_commute, UkCivilTime, Weekday};
pub use trains::{evaluate_thameslink_services, ServiceSnapshot};
pub use weather::{evaluate_weather_windows, HourlyWeather};

use core::fmt::{self, Write};
use heapless::String;
use serde::{Deserialize, Serialize};

/// Matrix line budget locked to the `OpenAPI` schema `DisplayLine.maxLength`.
pub const DISPLAY_LINE_MAX_LEN: usize = 10;

/// Wire spellings for `TrainSeverity`, locked to the `OpenAPI` schema enum.
pub const TRAIN_SEVERITY_WIRE: &[&str] = &["inactive", "ok", "minor", "disrupted"];

/// A validated display line that fits the 10-character matrix budget.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DisplayLine(String<DISPLAY_LINE_MAX_LEN>);

impl DisplayLine {
    /// Empty line.
    #[must_use]
    pub const fn empty() -> Self {
        Self(String::new())
    }

    /// Truncates gracefully at 10 ASCII characters without panicking.
    #[must_use]
    pub fn from_truncated(input: &str) -> Self {
        let mut buf = String::<DISPLAY_LINE_MAX_LEN>::new();
        for ch in input.chars().take(DISPLAY_LINE_MAX_LEN) {
            if buf.push(ch).is_err() {
                break;
            }
        }
        Self(buf)
    }

    /// Borrow the underlying string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Write for DisplayLine {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for ch in s.chars() {
            if self.0.push(ch).is_err() {
                break;
            }
        }
        Ok(())
    }
}

/// Train alert severity for the doorway matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrainSeverity {
    /// Outside aggregation / quiet factory.
    Inactive,
    /// Within noise threshold.
    Ok,
    /// Delay 5–14 minutes.
    Minor,
    /// Cancelled or delay ≥15 minutes.
    Disrupted,
}

/// Train lines shown on the matrix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainInfo {
    pub status: TrainSeverity,
    pub line1: DisplayLine,
    pub line2: DisplayLine,
}

impl TrainInfo {
    /// Cleared lines with the given status.
    #[must_use]
    pub const fn clear(status: TrainSeverity) -> Self {
        Self {
            status,
            line1: DisplayLine::empty(),
            line2: DisplayLine::empty(),
        }
    }
}

/// Weather cue for the matrix bottom zone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeatherInfo {
    pub alert: bool,
    pub summary: DisplayLine,
}

impl WeatherInfo {
    /// No weather alert.
    #[must_use]
    pub const fn none() -> Self {
        Self {
            alert: false,
            summary: DisplayLine::empty(),
        }
    }
}

/// Wire payload shared by Worker and Pico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TickerPayload {
    pub active: bool,
    pub train: TrainInfo,
    pub weather: WeatherInfo,
}

impl TickerPayload {
    /// Quiet payload outside the commute window.
    #[must_use]
    pub const fn inactive() -> Self {
        Self {
            active: false,
            train: TrainInfo::clear(TrainSeverity::Inactive),
            weather: WeatherInfo::none(),
        }
    }
}
