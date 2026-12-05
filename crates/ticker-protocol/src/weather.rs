//! Pure rain/frost threshold evaluation for the doorway matrix.

use core::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::{DisplayLine, WeatherInfo};

/// One hourly weather sample after anti-corruption mapping.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HourlyWeather {
    /// Local hour of day (`0..=23`).
    pub hour: u32,
    /// Temperature in °C.
    pub temperature_c: f32,
    /// Precipitation probability percent.
    pub precipitation_probability: u8,
    /// Precipitation amount in mm.
    pub precipitation_mm: f32,
}

/// Evaluate HHE and LBG hourly windows for rain (priority) then frost.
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
        if temp <= 2.0 {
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
        if (7..=20).contains(&sample.hour) && is_wet(sample) {
            best = Some(best.map_or(sample.hour, |h| h.min(sample.hour)));
        }
    }
    best
}

fn min_morning_temp(hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> Option<f32> {
    let mut min_temp: Option<f32> = None;
    for sample in hhe.iter().chain(lbg.iter()) {
        if (6..=10).contains(&sample.hour) {
            min_temp = Some(min_temp.map_or(sample.temperature_c, |t| t.min(sample.temperature_c)));
        }
    }
    min_temp
}

const fn is_wet(sample: &HourlyWeather) -> bool {
    sample.precipitation_probability >= 50 && sample.precipitation_mm >= 0.4
}
