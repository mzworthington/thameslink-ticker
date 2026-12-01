use ticker_pico::DisplayState;
use ticker_protocol::{DisplayLine, TickerPayload, TrainInfo, TrainSeverity, WeatherInfo};

#[derive(Clone, Copy)]
struct PayloadSpec {
    active: bool,
    status: TrainSeverity,
    line1: &'static str,
    line2: &'static str,
    weather_alert: bool,
    summary: &'static str,
}

fn payload(spec: PayloadSpec) -> TickerPayload {
    TickerPayload {
        active: spec.active,
        train: TrainInfo {
            status: spec.status,
            line1: DisplayLine::from_truncated(spec.line1),
            line2: DisplayLine::from_truncated(spec.line2),
        },
        weather: WeatherInfo {
            alert: spec.weather_alert,
            summary: DisplayLine::from_truncated(spec.summary),
        },
    }
}

#[test]
fn inactive_or_ok_without_weather_maps_to_blank_display() {
    let inactive = TickerPayload::inactive();
    assert!(DisplayState::from_payload(&inactive).is_blank());

    let ok_quiet = payload(PayloadSpec {
        active: true,
        status: TrainSeverity::Ok,
        line1: "",
        line2: "",
        weather_alert: false,
        summary: "",
    });
    assert!(DisplayState::from_payload(&ok_quiet).is_blank());
}

#[test]
fn minor_and_disrupted_use_visual_map_borders_and_lines() {
    let minor = payload(PayloadSpec {
        active: true,
        status: TrainSeverity::Minor,
        line1: "07:42 +12m",
        line2: "NEXT 07:58",
        weather_alert: false,
        summary: "",
    });
    let state = DisplayState::from_payload(&minor);
    let border = state.border.expect("minor border");
    assert_eq!(border.width_px, 1);
    assert_eq!(border.color, ticker_pico::Rgb8::AMBER);
    assert_eq!(state.line1.as_str(), "07:42 +12m");
    assert_eq!(state.line2.as_str(), "NEXT 07:58");
    assert!(state.weather_summary.is_none());

    let disrupted = payload(PayloadSpec {
        active: true,
        status: TrainSeverity::Disrupted,
        line1: "CANCELLED",
        line2: "NEXT 08:12",
        weather_alert: true,
        summary: "RAIN 08:00",
    });
    let state = DisplayState::from_payload(&disrupted);
    let border = state.border.expect("disrupted border");
    assert_eq!(border.width_px, 2);
    assert_eq!(border.color, ticker_pico::Rgb8::CRIMSON);
    assert_eq!(state.line1.as_str(), "CANCELLED");
    assert_eq!(
        state.weather_summary.as_ref().map(DisplayLine::as_str),
        Some("RAIN 08:00")
    );
}

#[test]
fn weather_only_shows_bottom_cue_without_train_border() {
    let rain = payload(PayloadSpec {
        active: true,
        status: TrainSeverity::Ok,
        line1: "",
        line2: "",
        weather_alert: true,
        summary: "RAIN 17:00",
    });
    let state = DisplayState::from_payload(&rain);
    assert!(state.border.is_none());
    assert_eq!(state.line1.as_str(), "");
    assert_eq!(state.line2.as_str(), "");
    assert_eq!(
        state.weather_summary.as_ref().map(DisplayLine::as_str),
        Some("RAIN 17:00")
    );
}
