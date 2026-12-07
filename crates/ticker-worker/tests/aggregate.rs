use ticker_protocol::{HourlyWeather, ServiceSnapshot, TrainSeverity};
use ticker_worker::aggregate_ticker_payload;

#[test]
fn aggregates_sources_into_domain_payload() {
    let services = [
        ServiceSnapshot::new("TL", "0742", Some("0754"), false, false),
        ServiceSnapshot::new("TL", "0757", Some("0757"), false, false),
    ];

    let hours = [HourlyWeather {
        hour: 17,
        temperature_c: 12.0,
        precipitation_probability: 60,
        precipitation_mm: 0.5,
        weather_code: Some(61),
    }];

    let payload = aggregate_ticker_payload(true, true, &services, &[], true, &hours, &hours);
    assert!(payload.active);
    assert!(payload.trains.feed_ok);
    assert_eq!(payload.trains.status, TrainSeverity::Minor);
    assert_eq!(payload.trains.delay_mins, 12);
    assert!(payload.weather.feed_ok);
    assert!(payload.weather.hhe.is_some());
    assert!(payload.weather.lbg.is_some());

    let evaluated = payload.evaluate();
    assert_eq!(evaluated.train.status, TrainSeverity::Minor);
    assert_eq!(evaluated.train.line1.as_str(), "07:42 +12m");
    assert!(evaluated.weather.alert);
    assert_eq!(evaluated.weather.summary.as_str(), "RAIN 17:00");
}

#[test]
fn inactive_gate_returns_quiet_payload() {
    let payload = aggregate_ticker_payload(false, true, &[], &[], true, &[], &[]);
    assert!(!payload.active);
    assert_eq!(payload.evaluate().train.status, TrainSeverity::Inactive);
}

#[test]
fn feed_error_returns_degraded_train_cue() {
    let train = ticker_worker::feed_error_train();
    assert_eq!(train.status, TrainSeverity::Disrupted);
    assert_eq!(train.line1.as_str(), "FEED ERROR");
    assert_eq!(train.line2.as_str(), "CHECK APP");
}
