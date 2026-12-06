use core::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::{DisplayLine, WeatherInfo};

const RAIN_WINDOW_START_HOUR: u32 = 7;
const RAIN_WINDOW_END_HOUR: u32 = 20;
const FROST_WINDOW_START_HOUR: u32 = 6;
const FROST_WINDOW_END_HOUR: u32 = 10;
const MIN_RAIN_PROBABILITY_PCT: u8 = 50;
const MIN_RAIN_MM: f32 = 0.4;
const FROST_THRESHOLD_C: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherCondition {
    Clear,
    Cloud,
    Fog,
    Rain,
    Frost,
    Storm,
}

impl WeatherCondition {
    #[must_use]
    pub const fn from_wmo(code: u8) -> Self {
        match code {
            0..=1 => Self::Clear,
            2..=3 => Self::Cloud,
            45 | 48 => Self::Fog,
            71..=77 | 85..=86 => Self::Frost,
            95..=99 => Self::Storm,
            _ => Self::Rain,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HourlyWeather {
    pub hour: u32,
    pub temperature_c: f32,
    pub precipitation_probability: u8,
    pub precipitation_mm: f32,
    #[serde(default)]
    pub weather_code: Option<u8>,
}

#[must_use]
pub fn evaluate_weather_windows(hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> WeatherInfo {
    if let Some(hour) = first_rain_hour(hhe, lbg) {
        let mut summary = DisplayLine::empty();
        let _ = write!(summary, "RAIN {hour:02}:00");
        return WeatherInfo {
            alert: true,
            summary,
        };
    }

    if let Some(temp) = min_morning_temp(hhe, lbg) {
        if temp <= FROST_THRESHOLD_C {
            let mut summary = DisplayLine::empty();
            let _ = write!(summary, "{temp:.0}C FROST");
            return WeatherInfo {
                alert: true,
                summary,
            };
        }
    }

    WeatherInfo::none()
}

fn first_rain_hour(hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> Option<u32> {
    let mut best: Option<u32> = None;
    for sample in hhe.iter().chain(lbg.iter()) {
        if (RAIN_WINDOW_START_HOUR..=RAIN_WINDOW_END_HOUR).contains(&sample.hour) && is_wet(sample)
        {
            best = Some(best.map_or(sample.hour, |h| h.min(sample.hour)));
        }
    }
    best
}

fn min_morning_temp(hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> Option<f32> {
    let mut min_temp: Option<f32> = None;
    for sample in hhe.iter().chain(lbg.iter()) {
        if (FROST_WINDOW_START_HOUR..=FROST_WINDOW_END_HOUR).contains(&sample.hour) {
            min_temp = Some(min_temp.map_or(sample.temperature_c, |t| t.min(sample.temperature_c)));
        }
    }
    min_temp
}

const fn is_wet(sample: &HourlyWeather) -> bool {
    sample.precipitation_probability >= MIN_RAIN_PROBABILITY_PCT
        && sample.precipitation_mm >= MIN_RAIN_MM
}
