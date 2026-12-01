use ticker_protocol::{TickerPayload, TrainSeverity};

#[test]
fn inactive_payload_clears_train_and_weather() {
    let payload = TickerPayload::inactive();
    assert!(!payload.active);
    assert_eq!(payload.train.status, TrainSeverity::Inactive);
    assert_eq!(payload.train.line1.as_str(), "");
    assert_eq!(payload.train.line2.as_str(), "");
    assert!(!payload.weather.alert);
    assert_eq!(payload.weather.summary.as_str(), "");
}
