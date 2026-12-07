#![no_std]

mod commute;
mod trains;
mod weather;

pub use commute::{is_commute_window_uk, should_poll_commute, UkCivilTime, Weekday};
pub use trains::{
    compute_delay_mins, destination_name, evaluate_thameslink_services, format_time_hhmm,
    time_hhmm, DepartureState, DestinationName, FlaggedDeparture, ServiceSnapshot, ShortToken,
    TimeHhMm, TrainCorridor, TrainDeparture, MAX_DEPARTURES,
};
pub use weather::{
    evaluate_weather_windows, CorridorStation, CorridorWeather, HourlyWeather, StationWeather,
    WeatherAlert, WeatherAlertKind, WeatherCondition,
};

use core::fmt::{self, Write};
use heapless::String;
use serde::{Deserialize, Serialize};

pub const DISPLAY_LINE_MAX_LEN: usize = 10;

pub const TRAIN_SEVERITY_WIRE: &[&str] = &["inactive", "ok", "minor", "disrupted"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DisplayLine(String<DISPLAY_LINE_MAX_LEN>);

impl DisplayLine {
    #[must_use]
    pub const fn empty() -> Self {
        Self(String::new())
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrainSeverity {
    Inactive,
    Ok,
    Minor,
    Disrupted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainInfo {
    pub status: TrainSeverity,
    pub line1: DisplayLine,
    pub line2: DisplayLine,
}

impl TrainInfo {
    #[must_use]
    pub const fn clear(status: TrainSeverity) -> Self {
        Self {
            status,
            line1: DisplayLine::empty(),
            line2: DisplayLine::empty(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeatherInfo {
    pub alert: bool,
    pub summary: DisplayLine,
}

impl WeatherInfo {
    #[must_use]
    pub const fn none() -> Self {
        Self {
            alert: false,
            summary: DisplayLine::empty(),
        }
    }
}

#[must_use]
pub fn feed_error_train() -> TrainInfo {
    TrainInfo {
        status: TrainSeverity::Disrupted,
        line1: DisplayLine::from_truncated("FEED ERROR"),
        line2: DisplayLine::from_truncated("CHECK APP"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatedTicker {
    pub active: bool,
    pub train: TrainInfo,
    pub weather: WeatherInfo,
    pub max_delay_mins: u32,
}

impl EvaluatedTicker {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TickerPayload {
    pub active: bool,
    pub trains: TrainCorridor,
    pub weather: CorridorWeather,
}

impl TickerPayload {
    #[must_use]
    pub const fn inactive() -> Self {
        Self {
            active: false,
            trains: TrainCorridor::inactive(),
            weather: CorridorWeather::inactive(),
        }
    }

    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        reason = "aggregates train and weather feed inputs into a single domain payload"
    )]
    pub fn from_sources(
        active: bool,
        train_feed_ok: bool,
        services: &[ServiceSnapshot],
        departures: &[TrainDeparture],
        weather_feed_ok: bool,
        hhe_weather: &[HourlyWeather],
        lbg_weather: &[HourlyWeather],
    ) -> Self {
        if !active {
            return Self::inactive();
        }
        Self {
            active: true,
            trains: TrainCorridor::from_services(train_feed_ok, services, departures),
            weather: CorridorWeather::from_hourly(weather_feed_ok, hhe_weather, lbg_weather),
        }
    }

    #[must_use]
    pub fn evaluate(&self) -> EvaluatedTicker {
        if !self.active {
            return EvaluatedTicker::inactive();
        }
        EvaluatedTicker {
            active: true,
            train: self.trains.to_train_info(),
            weather: self.weather.to_weather_info(),
            max_delay_mins: self.trains.delay_mins,
        }
    }
}
