//! Shared doorway ticker domain types (`#![no_std]`).
#![no_std]

mod commute;
mod trains;
mod weather;

pub use commute::{is_commute_window_uk, should_poll_commute, UkCivilTime, Weekday};
pub use trains::{evaluate_thameslink_services, ServiceSnapshot, ShortToken};
pub use weather::{evaluate_weather_windows, HourlyWeather, WeatherCondition};

use core::fmt::{self, Write};
use heapless::String;
use serde::{Deserialize, Serialize};

/// Matrix line budget locked to the `OpenAPI` schema `DisplayLine.maxLength`.
pub const DISPLAY_LINE_MAX_LEN: usize = 10;

/// Maximum raw departure snapshots carried in [`TickerPayload`].
pub const MAX_SERVICES: usize = 16;

/// Maximum hourly weather samples per station carried in [`TickerPayload`].
pub const MAX_WEATHER_HOURS: usize = 24;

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

/// Degraded train cue when the upstream train feed fails.
#[must_use]
pub fn feed_error_train() -> TrainInfo {
    TrainInfo {
        status: TrainSeverity::Disrupted,
        line1: DisplayLine::from_truncated("FEED ERROR"),
        line2: DisplayLine::from_truncated("CHECK APP"),
    }
}

/// On-device evaluation result derived from a raw [`TickerPayload`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatedTicker {
    pub active: bool,
    pub train: TrainInfo,
    pub weather: WeatherInfo,
    pub max_delay_mins: u32,
}

impl EvaluatedTicker {
    /// Quiet evaluated state outside the commute window.
    #[must_use]
    pub const fn inactive() -> Self {
        Self {
            active: false,
            train: TrainInfo::clear(TrainSeverity::Inactive),
            weather: WeatherInfo::none(),
            max_delay_mins: 0,
        }
    }
}

/// Raw wire payload shared by Worker and Pico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TickerPayload {
    pub active: bool,
    pub train_feed_ok: bool,
    pub services: heapless::Vec<ServiceSnapshot, MAX_SERVICES>,
    pub hhe_weather: heapless::Vec<HourlyWeather, MAX_WEATHER_HOURS>,
    pub lbg_weather: heapless::Vec<HourlyWeather, MAX_WEATHER_HOURS>,
}

impl TickerPayload {
    /// Quiet payload outside the commute window.
    #[must_use]
    pub const fn inactive() -> Self {
        Self {
            active: false,
            train_feed_ok: true,
            services: heapless::Vec::new(),
            hhe_weather: heapless::Vec::new(),
            lbg_weather: heapless::Vec::new(),
        }
    }

    /// Build a bounded raw payload from slices, truncating at wire limits.
    #[must_use]
    pub fn from_slices(
        active: bool,
        train_feed_ok: bool,
        services: &[ServiceSnapshot],
        hhe_weather: &[HourlyWeather],
        lbg_weather: &[HourlyWeather],
    ) -> Self {
        if !active {
            return Self::inactive();
        }
        let mut raw_services = heapless::Vec::new();
        for svc in services.iter().take(MAX_SERVICES) {
            let _ = raw_services.push(svc.clone());
        }
        let mut hhe = heapless::Vec::new();
        for sample in hhe_weather.iter().take(MAX_WEATHER_HOURS) {
            let _ = hhe.push(*sample);
        }
        let mut lbg = heapless::Vec::new();
        for sample in lbg_weather.iter().take(MAX_WEATHER_HOURS) {
            let _ = lbg.push(*sample);
        }
        Self {
            active: true,
            train_feed_ok,
            services: raw_services,
            hhe_weather: hhe,
            lbg_weather: lbg,
        }
    }

    /// Evaluate train and weather thresholds from the raw payload.
    #[must_use]
    pub fn evaluate(&self) -> EvaluatedTicker {
        if !self.active {
            return EvaluatedTicker::inactive();
        }
        let (train, max_delay_mins) = if self.train_feed_ok {
            evaluate_thameslink_services(&self.services)
        } else {
            (feed_error_train(), 0)
        };
        let weather = evaluate_weather_windows(&self.hhe_weather, &self.lbg_weather);
        EvaluatedTicker {
            active: true,
            train,
            weather,
            max_delay_mins,
        }
    }
}
