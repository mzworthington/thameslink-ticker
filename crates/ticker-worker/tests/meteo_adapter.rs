use ticker_protocol::{evaluate_weather_windows, WeatherInfo};
use ticker_worker::{
    corridor_weather_from_meteo_result, open_meteo_forecast_url, parse_open_meteo_forecast,
    CorridorWeather, MeteoError, OPEN_METEO_BASE_URL,
};

#[allow(clippy::expect_used)]
fn evaluate_meteo(json: &str) -> WeatherInfo {
    let corridor = parse_open_meteo_forecast(json).expect("valid Open-Meteo JSON");
    evaluate_weather_windows(&corridor.hhe, &corridor.lbg)
}

#[test]
fn builds_open_meteo_forecast_url_for_hhe_and_lbg() {
    let url = open_meteo_forecast_url();
    assert!(url.starts_with(OPEN_METEO_BASE_URL));
    assert!(url.contains("latitude=51.0056,51.5045"));
    assert!(url.contains("longitude=-0.1053,-0.0865"));
    assert!(url.contains("hourly=temperature_2m,precipitation_probability,precipitation"));
    assert!(url.contains("timezone=Europe/London"));
    assert!(url.contains("forecast_days=1"));
}

#[test]
fn flags_rain_from_open_meteo_multi_location_json() {
    let body = r#"[
      {
        "hourly": {
          "time": ["2026-12-02T07:00", "2026-12-02T17:00"],
          "temperature_2m": [6.5, 9.2],
          "precipitation_probability": [10, 20],
          "precipitation": [0.0, 0.0]
        }
      },
      {
        "hourly": {
          "time": ["2026-12-02T07:00", "2026-12-02T17:00"],
          "temperature_2m": [7.0, 8.5],
          "precipitation_probability": [15, 70],
          "precipitation": [0.0, 0.8]
        }
      }
    ]"#;

    let info = evaluate_meteo(body);
    assert!(info.alert);
    assert_eq!(info.summary.as_str(), "RAIN 17:00");
}

#[test]
fn flags_frost_when_dry_and_morning_temp_at_or_below_two() {
    let body = r#"[
      {
        "hourly": {
          "time": ["2026-12-02T07:00", "2026-12-02T12:00"],
          "temperature_2m": [1.0, 6.0],
          "precipitation_probability": [0, 10],
          "precipitation": [0.0, 0.0]
        }
      },
      {
        "hourly": {
          "time": ["2026-12-02T07:00", "2026-12-02T12:00"],
          "temperature_2m": [3.0, 7.0],
          "precipitation_probability": [0, 10],
          "precipitation": [0.0, 0.0]
        }
      }
    ]"#;

    let info = evaluate_meteo(body);
    assert!(info.alert);
    assert_eq!(info.summary.as_str(), "1C FROST");
}

#[test]
fn stays_quiet_when_dry_and_mild() {
    let body = r#"[
      {
        "hourly": {
          "time": ["2026-12-02T08:00", "2026-12-02T17:00"],
          "temperature_2m": [8.0, 11.0],
          "precipitation_probability": [20, 30],
          "precipitation": [0.0, 0.1]
        }
      },
      {
        "hourly": {
          "time": ["2026-12-02T08:00", "2026-12-02T17:00"],
          "temperature_2m": [9.0, 12.0],
          "precipitation_probability": [10, 20],
          "precipitation": [0.0, 0.0]
        }
      }
    ]"#;

    let info = evaluate_meteo(body);
    assert_eq!(info, WeatherInfo::none());
}

#[test]
fn skips_null_hours_safely() {
    let body = r#"[
      {
        "hourly": {
          "time": ["2026-12-02T07:00", "2026-12-02T18:00"],
          "temperature_2m": [null, 9.0],
          "precipitation_probability": [null, 65],
          "precipitation": [null, 0.6]
        }
      },
      {
        "hourly": {
          "time": ["2026-12-02T07:00", "2026-12-02T18:00"],
          "temperature_2m": [7.5, 9.5],
          "precipitation_probability": [0, 10],
          "precipitation": [0.0, 0.0]
        }
      }
    ]"#;

    let info = evaluate_meteo(body);
    assert!(info.alert);
    assert_eq!(info.summary.as_str(), "RAIN 18:00");
}

#[test]
fn upstream_or_json_errors_degrade_quietly_to_none() {
    assert_eq!(
        corridor_weather_from_meteo_result(Err(MeteoError::Transport)),
        CorridorWeather {
            hhe: Vec::new(),
            lbg: Vec::new()
        }
    );
    assert_eq!(
        corridor_weather_from_meteo_result(Err(MeteoError::HttpStatus(503))),
        CorridorWeather {
            hhe: Vec::new(),
            lbg: Vec::new()
        }
    );
    assert_eq!(
        corridor_weather_from_meteo_result(Ok("not-json")),
        CorridorWeather {
            hhe: Vec::new(),
            lbg: Vec::new()
        }
    );
    assert_eq!(
        corridor_weather_from_meteo_result(Ok("[{\"hourly\":{}}]")),
        CorridorWeather {
            hhe: Vec::new(),
            lbg: Vec::new()
        }
    );
}
