use ticker_protocol::{HourlyWeather, ServiceSnapshot, TickerPayload, TrainSeverity};

#[test]
fn domain_payload_round_trips_and_evaluates() {
    let services = [
        ServiceSnapshot::new("TL", "0742", Some("0754"), false, false),
        ServiceSnapshot::new("TL", "0754", Some("0754"), false, false),
    ];

    let hhe_weather = [HourlyWeather {
        hour: 17,
        temperature_c: 12.0,
        precipitation_probability: 80,
        precipitation_mm: 1.5,
        weather_code: Some(63),
    }];

    let payload = TickerPayload::from_sources(true, true, &services, &[], true, &hhe_weather, &[]);

    let json = serde_json::to_string(&payload).expect("serialize");
    let decoded: TickerPayload = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, payload);

    let evaluated = decoded.evaluate();
    assert_eq!(evaluated.train.status, TrainSeverity::Minor);
    assert_eq!(evaluated.train.line1.as_str(), "07:42 +12m");
    assert_eq!(evaluated.train.line2.as_str(), "NEXT 07:54");
    assert_eq!(evaluated.weather.summary.as_str(), "RAIN 17:00");
}
