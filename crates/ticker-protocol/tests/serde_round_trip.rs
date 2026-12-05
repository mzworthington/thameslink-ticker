use ticker_protocol::{HourlyWeather, ServiceSnapshot, TickerPayload, TrainSeverity};

#[test]
fn raw_payload_round_trips_and_evaluates() {
    let mut services = heapless::Vec::new();
    services
        .push(ServiceSnapshot::new(
            "TL",
            "0742",
            Some("0754"),
            false,
            false,
        ))
        .unwrap();
    services
        .push(ServiceSnapshot::new(
            "TL",
            "0754",
            Some("0754"),
            false,
            false,
        ))
        .unwrap();

    let mut hhe_weather = heapless::Vec::new();
    hhe_weather
        .push(HourlyWeather {
            hour: 17,
            temperature_c: 12.0,
            precipitation_probability: 80,
            precipitation_mm: 1.5,
            weather_code: Some(63),
        })
        .unwrap();

    let payload = TickerPayload {
        active: true,
        train_feed_ok: true,
        services,
        hhe_weather,
        lbg_weather: heapless::Vec::new(),
    };

    let json = serde_json::to_string(&payload).expect("serialize");
    let decoded: TickerPayload = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, payload);

    let evaluated = decoded.evaluate();
    assert_eq!(evaluated.train.status, TrainSeverity::Minor);
    assert_eq!(evaluated.train.line1.as_str(), "07:42 +12m");
    assert_eq!(evaluated.train.line2.as_str(), "NEXT 07:54");
    assert_eq!(evaluated.weather.summary.as_str(), "RAIN 17:00");
}
