use ticker_pico::DisplayState;
use ticker_protocol::{DisplayLine, HourlyWeather, ServiceSnapshot, TickerPayload};

#[test]
fn inactive_or_ok_without_weather_maps_to_blank_display() {
    let inactive = TickerPayload::inactive();
    assert!(DisplayState::from_payload(&inactive).is_blank());

    let services = [ServiceSnapshot::new(
        "TL",
        "0742",
        Some("0743"),
        false,
        false,
    )];
    let ok_quiet = TickerPayload::from_sources(true, true, &services, &[], true, &[], &[]);
    assert!(DisplayState::from_payload(&ok_quiet).is_blank());
}

#[test]
fn minor_and_disrupted_use_visual_map_borders_and_lines() {
    let minor_services = [
        ServiceSnapshot::new("TL", "0742", Some("0754"), false, false),
        ServiceSnapshot::new("TL", "0758", Some("0758"), false, false),
    ];
    let minor = TickerPayload::from_sources(true, true, &minor_services, &[], true, &[], &[]);
    let state = DisplayState::from_payload(&minor);
    let border = state.border.expect("minor border");
    assert_eq!(border.width_px, 1);
    assert_eq!(border.color, ticker_pico::Rgb8::AMBER);
    assert_eq!(state.line1.as_str(), "07:42 +12m");
    assert_eq!(state.line2.as_str(), "NEXT 07:58");
    assert!(state.weather_summary.is_none());

    let disrupted_services = [
        ServiceSnapshot::new("TL", "0742", None, true, false),
        ServiceSnapshot::new("TL", "0812", Some("0812"), false, false),
    ];
    let rain = [HourlyWeather {
        hour: 8,
        temperature_c: 10.0,
        precipitation_probability: 80,
        precipitation_mm: 1.2,
        weather_code: Some(63),
    }];
    let disrupted =
        TickerPayload::from_sources(true, true, &disrupted_services, &[], true, &rain, &[]);
    let state = DisplayState::from_payload(&disrupted);
    let border = state.border.expect("disrupted border");
    assert_eq!(border.width_px, 2);
    assert_eq!(border.color, ticker_pico::Rgb8::CRIMSON);
    assert_eq!(state.line1.as_str(), "07:42 CANC");
    assert_eq!(
        state.weather_summary.as_ref().map(DisplayLine::as_str),
        Some("RAIN 08:00")
    );
}

#[test]
fn weather_only_shows_bottom_cue_without_train_border() {
    let services = [ServiceSnapshot::new(
        "TL",
        "0742",
        Some("0742"),
        false,
        false,
    )];
    let rain = [HourlyWeather {
        hour: 17,
        temperature_c: 12.0,
        precipitation_probability: 75,
        precipitation_mm: 0.8,
        weather_code: Some(61),
    }];
    let payload = TickerPayload::from_sources(true, true, &services, &[], true, &rain, &[]);
    let state = DisplayState::from_payload(&payload);
    assert!(state.border.is_none());
    assert_eq!(state.line1.as_str(), "");
    assert_eq!(state.line2.as_str(), "");
    assert_eq!(
        state.weather_summary.as_ref().map(DisplayLine::as_str),
        Some("RAIN 17:00")
    );
}

#[test]
fn debug_fallback_lights_ok_state_without_overriding_alerts() {
    let services = [ServiceSnapshot::new(
        "TL",
        "0742",
        Some("0742"),
        false,
        false,
    )];
    let weather = [HourlyWeather {
        hour: 12,
        temperature_c: 10.0,
        precipitation_probability: 0,
        precipitation_mm: 0.0,
        weather_code: Some(0),
    }];
    let ok = TickerPayload::from_sources(true, true, &services, &[], true, &weather, &[]);
    let fallback = DisplayState::debug_fallback(&ok);
    assert!(!fallback.is_blank());
    assert_eq!(fallback.line1.as_str(), "07:42 OK");
    assert_eq!(fallback.line2.as_str(), "BENCH DBG");
    assert_eq!(
        fallback.weather_summary.as_ref().map(DisplayLine::as_str),
        Some("SUN 10C")
    );

    let minor_services = [
        ServiceSnapshot::new("TL", "0742", Some("0754"), false, false),
        ServiceSnapshot::new("TL", "0758", Some("0758"), false, false),
    ];
    let minor_with_clear_weather =
        TickerPayload::from_sources(true, true, &minor_services, &[], true, &weather, &[]);
    let minor_all = DisplayState::debug_fallback(&minor_with_clear_weather);
    assert_eq!(minor_all.line1.as_str(), "07:42 +12m");
    assert_eq!(minor_all.line2.as_str(), "NEXT 07:58");
    assert_eq!(
        minor_all.weather_summary.as_ref().map(DisplayLine::as_str),
        Some("SUN 10C")
    );

    let rain = [HourlyWeather {
        hour: 17,
        temperature_c: 12.0,
        precipitation_probability: 75,
        precipitation_mm: 0.8,
        weather_code: Some(61),
    }];
    let weather_alert_only =
        TickerPayload::from_sources(true, true, &services, &[], true, &rain, &[]);
    let weather_all = DisplayState::debug_fallback(&weather_alert_only);
    assert_eq!(weather_all.line1.as_str(), "07:42 OK");
    assert_eq!(weather_all.line2.as_str(), "BENCH DBG");
    assert_eq!(
        weather_all
            .weather_summary
            .as_ref()
            .map(DisplayLine::as_str),
        Some("RAIN 17:00")
    );
}
