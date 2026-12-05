use ticker_protocol::{evaluate_weather_windows, HourlyWeather, WeatherInfo};

const fn sample_hour(hour: u32, temp: f32, rain_prob: u8, precip_mm: f32) -> HourlyWeather {
    HourlyWeather {
        hour,
        temperature_c: temp,
        precipitation_probability: rain_prob,
        precipitation_mm: precip_mm,
        weather_code: None,
    }
}

#[test]
fn flags_rain_when_probability_and_mm_thresholds_met() {
    let hhe = [sample_hour(6, 8.0, 10, 0.0), sample_hour(17, 12.0, 60, 0.5)];
    let lbg = [sample_hour(17, 11.0, 20, 0.0)];

    let weather = evaluate_weather_windows(&hhe, &lbg);
    assert!(weather.alert);
    assert_eq!(weather.summary.as_str(), "RAIN 17:00");
}

#[test]
fn flags_frost_when_morning_temp_at_or_below_two() {
    let hhe = [sample_hour(7, 1.0, 0, 0.0), sample_hour(12, 5.0, 0, 0.0)];
    let lbg = [sample_hour(7, 3.0, 0, 0.0)];

    let weather = evaluate_weather_windows(&hhe, &lbg);
    assert!(weather.alert);
    assert_eq!(weather.summary.as_str(), "1C FROST");
}

#[test]
fn stays_quiet_when_dry_and_mild() {
    let hours = [sample_hour(8, 9.0, 20, 0.1), sample_hour(15, 14.0, 40, 0.2)];
    let weather = evaluate_weather_windows(&hours, &hours);
    assert_eq!(weather, WeatherInfo::none());
}
