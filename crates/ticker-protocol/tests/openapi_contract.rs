use serde_json::Value;
use ticker_protocol::{
    DisplayLine, TickerPayload, TrainSeverity, DISPLAY_LINE_MAX_LEN, TRAIN_SEVERITY_WIRE,
};

const OPENAPI_YAML: &str = include_str!("../../../docs/openapi/ticker-api.yaml");

#[test]
fn openapi_train_severity_enum_matches_wire_constants() {
    let root: Value = serde_yaml::from_str(OPENAPI_YAML).unwrap();
    let values = root
        .pointer("/components/schemas/TrainSeverity/enum")
        .and_then(Value::as_array)
        .unwrap();

    let openapi: Vec<&str> = values.iter().filter_map(Value::as_str).collect();
    assert_eq!(openapi, TRAIN_SEVERITY_WIRE.to_vec());
}

#[test]
fn openapi_display_line_max_length_matches_wire_constant() {
    let root: Value = serde_yaml::from_str(OPENAPI_YAML).unwrap();
    let max_length = root
        .pointer("/components/schemas/DisplayLine/maxLength")
        .and_then(Value::as_u64)
        .unwrap();

    assert_eq!(usize::try_from(max_length), Ok(DISPLAY_LINE_MAX_LEN));
    assert_eq!(
        DisplayLine::from_truncated("abcdefghijkl").as_str().len(),
        DISPLAY_LINE_MAX_LEN
    );
}

#[test]
fn openapi_ticker_payload_required_fields_match_rust_shape() {
    let root: Value = serde_yaml::from_str(OPENAPI_YAML).unwrap();
    let required = root
        .pointer("/components/schemas/TickerPayload/required")
        .and_then(Value::as_array)
        .unwrap();

    let names: Vec<&str> = required.iter().filter_map(Value::as_str).collect();
    assert_eq!(names, vec!["active", "trains", "weather"]);

    let train_required: Vec<&str> = root
        .pointer("/components/schemas/TrainCorridor/required")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        train_required,
        vec!["status", "feed_ok", "delay_mins", "departures"]
    );

    let weather_required: Vec<&str> = root
        .pointer("/components/schemas/CorridorWeather/required")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(weather_required, vec!["feed_ok"]);
}

#[test]
fn every_openapi_success_example_deserializes_as_ticker_payload() {
    let root: Value = serde_yaml::from_str(OPENAPI_YAML).unwrap();
    let examples = root
        .pointer("/paths/~1/get/responses/200/content/application~1json/examples")
        .and_then(Value::as_object)
        .unwrap();

    assert!(
        examples.len() >= 5,
        "expected published success examples, got {}",
        examples.len()
    );

    for (name, example) in examples {
        let value = example.get("value").unwrap();
        let payload: TickerPayload = serde_json::from_value(value.clone()).unwrap();
        let evaluated = payload.evaluate();
        assert!(
            evaluated.train.line1.as_str().len() <= DISPLAY_LINE_MAX_LEN,
            "example `{name}` line1 exceeds matrix budget"
        );
        assert!(
            evaluated.train.line2.as_str().len() <= DISPLAY_LINE_MAX_LEN,
            "example `{name}` line2 exceeds matrix budget"
        );
        assert!(
            evaluated.weather.summary.as_str().len() <= DISPLAY_LINE_MAX_LEN,
            "example `{name}` weather summary exceeds matrix budget"
        );
    }
}

#[test]
fn inactive_factory_matches_openapi_inactive_example() {
    let root: Value = serde_yaml::from_str(OPENAPI_YAML).unwrap();
    let example = root
        .pointer("/paths/~1/get/responses/200/content/application~1json/examples/inactive/value")
        .unwrap();

    let from_openapi: TickerPayload = serde_json::from_value(example.clone()).unwrap();
    assert_eq!(from_openapi, TickerPayload::inactive());
    assert_eq!(
        from_openapi.evaluate().train.status,
        TrainSeverity::Inactive
    );
}
