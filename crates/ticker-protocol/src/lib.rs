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

pub const DISPLAY_LINE_MAX_LEN: usize = 10;

pub const MAX_SERVICES: usize = 16;

pub const MAX_WEATHER_HOURS: usize = 24;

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
    pub train_feed_ok: bool,
    pub services: heapless::Vec<ServiceSnapshot, MAX_SERVICES>,
    pub hhe_weather: heapless::Vec<HourlyWeather, MAX_WEATHER_HOURS>,
    pub lbg_weather: heapless::Vec<HourlyWeather, MAX_WEATHER_HOURS>,
}

impl TickerPayload {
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
