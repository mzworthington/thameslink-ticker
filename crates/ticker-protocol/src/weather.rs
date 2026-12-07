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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherAlertKind {
    Rain,
    Frost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorridorStation {
    Hhe,
    Lbg,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeatherAlert {
    pub kind: WeatherAlertKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hour: Option<u32>,
    pub station: CorridorStation,
    pub temp_c: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StationWeather {
    pub condition: WeatherCondition,
    pub temp_c: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_morning_temp_c: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_rain_hour: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorridorWeather {
    pub feed_ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alert: Option<WeatherAlert>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hhe: Option<StationWeather>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lbg: Option<StationWeather>,
}

impl CorridorWeather {
    #[must_use]
    pub const fn inactive() -> Self {
        Self {
            feed_ok: true,
            alert: None,
            hhe: None,
            lbg: None,
        }
    }

    #[must_use]
    pub const fn feed_error() -> Self {
        Self {
            feed_ok: false,
            alert: None,
            hhe: None,
            lbg: None,
        }
    }

    #[must_use]
    pub fn from_hourly(feed_ok: bool, hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> Self {
        if !feed_ok {
            return Self::feed_error();
        }

        let alert = evaluate_corridor_alert(hhe, lbg);
        Self {
            feed_ok: true,
            alert,
            hhe: summarize_station(hhe),
            lbg: summarize_station(lbg),
        }
    }

    #[must_use]
    pub fn to_weather_info(&self) -> WeatherInfo {
        let Some(alert) = &self.alert else {
            return WeatherInfo::none();
        };

        let mut summary = DisplayLine::empty();
        match alert.kind {
            WeatherAlertKind::Rain => {
                if let Some(hour) = alert.hour {
                    let _ = write!(summary, "RAIN {hour:02}:00");
                } else {
                    let _ = write!(summary, "RAIN");
                }
            }
            WeatherAlertKind::Frost => {
                let _ = write!(summary, "{:.0}C FROST", alert.temp_c);
            }
        }

        WeatherInfo {
            alert: true,
            summary,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HourlyWeather {
    pub hour: u32,
    pub temperature_c: f32,
    pub precipitation_probability: u8,
    pub precipitation_mm: f32,
    pub weather_code: Option<u8>,
}

#[must_use]
pub fn evaluate_weather_windows(hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> WeatherInfo {
    CorridorWeather::from_hourly(true, hhe, lbg).to_weather_info()
}

fn summarize_station(samples: &[HourlyWeather]) -> Option<StationWeather> {
    let first = samples.first()?;
    let condition = first
        .weather_code
        .map_or(WeatherCondition::Clear, WeatherCondition::from_wmo);
    Some(StationWeather {
        condition,
        temp_c: first.temperature_c,
        min_morning_temp_c: min_morning_temp_single(samples),
        first_rain_hour: first_rain_sample_single(samples).map(|s| s.hour),
    })
}

fn evaluate_corridor_alert(hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> Option<WeatherAlert> {
    if let Some((station, sample)) = earliest_rain(hhe, lbg) {
        return Some(WeatherAlert {
            kind: WeatherAlertKind::Rain,
            hour: Some(sample.hour),
            station,
            temp_c: sample.temperature_c,
        });
    }

    if let Some((station, temp_c)) = coldest_morning(hhe, lbg) {
        if temp_c <= FROST_THRESHOLD_C {
            return Some(WeatherAlert {
                kind: WeatherAlertKind::Frost,
                hour: None,
                station,
                temp_c,
            });
        }
    }

    None
}

fn earliest_rain<'a>(
    hhe: &'a [HourlyWeather],
    lbg: &'a [HourlyWeather],
) -> Option<(CorridorStation, &'a HourlyWeather)> {
    let mut best: Option<(CorridorStation, &'a HourlyWeather)> = None;
    for (station, samples) in [(CorridorStation::Hhe, hhe), (CorridorStation::Lbg, lbg)] {
        if let Some(sample) = first_rain_sample_single(samples) {
            let replace = match best {
                None => true,
                Some((_, prev)) => sample.hour < prev.hour,
            };
            if replace {
                best = Some((station, sample));
            }
        }
    }
    best
}

fn first_rain_sample_single(samples: &[HourlyWeather]) -> Option<&HourlyWeather> {
    let mut best: Option<&HourlyWeather> = None;
    for sample in samples {
        if (RAIN_WINDOW_START_HOUR..=RAIN_WINDOW_END_HOUR).contains(&sample.hour)
            && is_wet(sample)
            && best.map_or(true, |prev| sample.hour < prev.hour)
        {
            best = Some(sample);
        }
    }
    best
}

fn coldest_morning(hhe: &[HourlyWeather], lbg: &[HourlyWeather]) -> Option<(CorridorStation, f32)> {
    let mut best: Option<(CorridorStation, f32)> = None;
    for (station, samples) in [(CorridorStation::Hhe, hhe), (CorridorStation::Lbg, lbg)] {
        if let Some(temp) = min_morning_temp_single(samples) {
            let replace = match best {
                None => true,
                Some((_, prev)) => temp < prev,
            };
            if replace {
                best = Some((station, temp));
            }
        }
    }
    best
}

fn min_morning_temp_single(samples: &[HourlyWeather]) -> Option<f32> {
    let mut min_temp: Option<f32> = None;
    for sample in samples {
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
