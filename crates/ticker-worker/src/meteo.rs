//! Open-Meteo hourly forecast anti-corruption layer.

use serde::Deserialize;
use ticker_protocol::{evaluate_weather_windows, HourlyWeather, WeatherInfo};

/// Open-Meteo public Forecast API base URL (no API key required).
pub const OPEN_METEO_BASE_URL: &str = "https://api.open-meteo.com/v1/forecast";

/// Haywards Heath (HHE) coordinates `(latitude, longitude)`.
pub const HHE_COORDS: (f64, f64) = (51.0056, -0.1053);

/// London Bridge (LBG) coordinates `(latitude, longitude)`.
pub const LBG_COORDS: (f64, f64) = (51.5045, -0.0865);

/// User-Agent sent to Open-Meteo.
pub const OPEN_METEO_USER_AGENT: &str = "thameslink-ticker/0.1";

/// Failure fetching or decoding the Open-Meteo forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeteoError {
    /// Network or Workers `Fetch` failure.
    Transport,
    /// Non-200 HTTP status returned by Open-Meteo.
    HttpStatus(u16),
    /// Response body could not be parsed as an Open-Meteo multi-location forecast.
    InvalidJson,
}

#[derive(Debug, Deserialize)]
struct OpenMeteoLocationDto {
    hourly: Option<OpenMeteoHourlyDto>,
}

#[derive(Debug, Deserialize)]
struct OpenMeteoHourlyDto {
    #[serde(default)]
    time: Vec<String>,
    #[serde(default)]
    temperature_2m: Vec<Option<f32>>,
    #[serde(default)]
    precipitation_probability: Vec<Option<f32>>,
    #[serde(default)]
    precipitation: Vec<Option<f32>>,
}

/// Build the Open-Meteo multi-point forecast URL for HHE and LBG (UK local time, 1 day).
#[must_use]
pub fn open_meteo_forecast_url() -> String {
    let (hhe_lat, hhe_lon) = HHE_COORDS;
    let (lbg_lat, lbg_lon) = LBG_COORDS;
    format!(
        "{OPEN_METEO_BASE_URL}?latitude={hhe_lat:.4},{lbg_lat:.4}&longitude={hhe_lon:.4},{lbg_lon:.4}&hourly=temperature_2m,precipitation_probability,precipitation&timezone=Europe/London&forecast_days=1"
    )
}

/// Parsed hourly forecast windows for both corridor endpoints.
#[derive(Debug, Clone, PartialEq)]
pub struct CorridorWeather {
    pub hhe: Vec<HourlyWeather>,
    pub lbg: Vec<HourlyWeather>,
}

/// Decode an Open-Meteo multi-location JSON response into HHE and LBG hourly samples.
pub fn parse_open_meteo_forecast(json: &str) -> Result<CorridorWeather, MeteoError> {
    let locations: Vec<OpenMeteoLocationDto> =
        serde_json::from_str(json).map_err(|_| MeteoError::InvalidJson)?;
    if locations.len() < 2 {
        return Err(MeteoError::InvalidJson);
    }
    let mut iter = locations.into_iter();
    let hhe = map_location_hours(iter.next().ok_or(MeteoError::InvalidJson)?)?;
    let lbg = map_location_hours(iter.next().ok_or(MeteoError::InvalidJson)?)?;
    Ok(CorridorWeather { hhe, lbg })
}

/// Decode an Open-Meteo response and evaluate rain/frost alerts across HHE and LBG.
pub fn evaluate_open_meteo_forecast(json: &str) -> Result<WeatherInfo, MeteoError> {
    let corridor = parse_open_meteo_forecast(json)?;
    Ok(evaluate_weather_windows(&corridor.hhe, &corridor.lbg))
}

/// Turn an upstream Open-Meteo result into a [`WeatherInfo`], degrading quietly on failure.
#[must_use]
pub fn weather_info_from_meteo_result(result: Result<&str, MeteoError>) -> WeatherInfo {
    result
        .and_then(evaluate_open_meteo_forecast)
        .unwrap_or_else(|_| WeatherInfo::none())
}

/// Turn an upstream Open-Meteo result into raw [`CorridorWeather`], degrading to empty on failure.
#[must_use]
pub fn corridor_weather_from_meteo_result(result: Result<&str, MeteoError>) -> CorridorWeather {
    result
        .and_then(parse_open_meteo_forecast)
        .unwrap_or_else(|_| CorridorWeather {
            hhe: Vec::new(),
            lbg: Vec::new(),
        })
}

fn map_location_hours(location: OpenMeteoLocationDto) -> Result<Vec<HourlyWeather>, MeteoError> {
    let hourly = location.hourly.ok_or(MeteoError::InvalidJson)?;
    let count = hourly
        .time
        .len()
        .min(hourly.temperature_2m.len())
        .min(hourly.precipitation_probability.len())
        .min(hourly.precipitation.len());

    let mut samples = Vec::with_capacity(count);
    for (((time, temp), prob), precip) in hourly
        .time
        .iter()
        .zip(hourly.temperature_2m.iter())
        .zip(hourly.precipitation_probability.iter())
        .zip(hourly.precipitation.iter())
        .take(count)
    {
        let Some(hour) = parse_iso_hour(time) else {
            continue;
        };
        let Some(temperature_c) = *temp else {
            continue;
        };
        let prob_raw = prob.unwrap_or(0.0);
        let precipitation_mm = precip.unwrap_or(0.0).max(0.0);

        samples.push(HourlyWeather {
            hour,
            temperature_c,
            precipitation_probability: clamp_percent(prob_raw),
            precipitation_mm,
        });
    }
    Ok(samples)
}

fn parse_iso_hour(timestamp: &str) -> Option<u32> {
    let (_, time_part) = timestamp.trim().split_once('T')?;
    let hh = time_part.get(0..2)?.parse::<u32>().ok()?;
    (hh <= 23).then_some(hh)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn clamp_percent(value: f32) -> u8 {
    if !value.is_finite() {
        return 0;
    }
    value.clamp(0.0, 100.0).round() as u8
}
