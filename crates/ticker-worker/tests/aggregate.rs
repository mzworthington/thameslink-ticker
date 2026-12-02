use ticker_protocol::{
    evaluate_thameslink_services, evaluate_weather_windows, HourlyWeather, ServiceSnapshot,
    TrainSeverity,
};
use ticker_worker::aggregate_ticker_payload;

#[test]
fn aggregates_minor_delay_and_rain_into_active_payload() {
    let services = [
        ServiceSnapshot {
            atoc_code: "TL",
            booked_departure: "0742",
            realtime_departure: Some("0754"),
            cancelled: false,
            delayed: false,
        },
        ServiceSnapshot {
            atoc_code: "TL",
            booked_departure: "0757",
            realtime_departure: Some("0757"),
            cancelled: false,
            delayed: false,
        },
    ];
    let (train, _) = evaluate_thameslink_services(&services);
    assert_eq!(train.status, TrainSeverity::Minor);

    let hours = [HourlyWeather {
        hour: 17,
        temperature_c: 12.0,
        precipitation_probability: 60,
        precipitation_mm: 0.5,
    }];
    let weather = evaluate_weather_windows(&hours, &hours);

    let payload = aggregate_ticker_payload(true, train, weather);
    assert!(payload.active);
    assert_eq!(payload.train.status, TrainSeverity::Minor);
    assert_eq!(payload.train.line1.as_str(), "07:42 +12m");
    assert!(payload.weather.alert);
    assert_eq!(payload.weather.summary.as_str(), "RAIN 17:00");
}

#[test]
fn inactive_gate_returns_quiet_payload() {
    let payload = aggregate_ticker_payload(
        false,
        ticker_protocol::TrainInfo::clear(TrainSeverity::Ok),
        ticker_protocol::WeatherInfo::none(),
    );
    assert!(!payload.active);
    assert_eq!(payload.train.status, TrainSeverity::Inactive);
}

#[test]
fn feed_error_returns_degraded_train_cue() {
    let train = ticker_worker::feed_error_train();
    assert_eq!(train.status, TrainSeverity::Disrupted);
    assert_eq!(train.line1.as_str(), "FEED ERROR");
    assert_eq!(train.line2.as_str(), "CHECK APP");
}
