use ticker_protocol::{DisplayLine, TickerPayload, TrainInfo, TrainSeverity, WeatherInfo};

#[test]
fn train_severity_round_trips_lowercase_json() {
    let payload = TickerPayload {
        active: true,
        train: TrainInfo {
            status: TrainSeverity::Minor,
            line1: DisplayLine::from_truncated("07:42 +12m"),
            line2: DisplayLine::from_truncated("NEXT 07:54"),
        },
        weather: WeatherInfo {
            alert: true,
            summary: DisplayLine::from_truncated("RAIN 17:00"),
        },
    };

    let json = serde_json::to_string(&payload).expect("serialize");
    assert!(json.contains("\"minor\""));
    assert!(!json.contains("\"Minor\""));

    let decoded: TickerPayload = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, payload);
    assert_eq!(decoded.train.line1.as_str(), "07:42 +12m");
    assert_eq!(decoded.weather.summary.as_str(), "RAIN 17:00");
}
