use ticker_protocol::{TickerPayload, TrainSeverity};

#[test]
fn inactive_payload_clears_train_and_weather() {
    let payload = TickerPayload::inactive();
    assert!(!payload.active);
    let evaluated = payload.evaluate();
    assert!(!evaluated.active);
    assert_eq!(evaluated.train.status, TrainSeverity::Inactive);
    assert_eq!(evaluated.train.line1.as_str(), "");
    assert_eq!(evaluated.train.line2.as_str(), "");
    assert!(!evaluated.weather.alert);
    assert_eq!(evaluated.weather.summary.as_str(), "");
}
