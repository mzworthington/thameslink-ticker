use ticker_pico::{render_frame, DisplayState, Rgb8, FRAME_HEIGHT, FRAME_WIDTH};
use ticker_protocol::{DisplayLine, TickerPayload, TrainInfo, TrainSeverity, WeatherInfo};

#[test]
fn blank_state_keeps_every_pixel_black() {
    let frame = render_frame(&DisplayState::blank());
    for row in &frame {
        for pixel in row {
            assert_eq!(*pixel, Rgb8::BLACK);
        }
    }
}

#[test]
fn minor_border_paints_outer_amber_ring_and_train_glyphs() {
    let state = DisplayState::from_payload(&TickerPayload {
        active: true,
        train: TrainInfo {
            status: TrainSeverity::Minor,
            line1: DisplayLine::from_truncated("07:42 +12m"),
            line2: DisplayLine::from_truncated("NEXT 07:58"),
        },
        weather: WeatherInfo::none(),
    });
    let frame = render_frame(&state);
    assert_eq!(frame[0][0], Rgb8::AMBER);
    assert_eq!(frame[0][FRAME_WIDTH - 1], Rgb8::AMBER);
    assert_eq!(frame[FRAME_HEIGHT - 1][0], Rgb8::AMBER);
    assert_eq!(frame[1][1], Rgb8::BLACK);

    let line1_lit = frame[4..11]
        .iter()
        .flat_map(|row| row[3..63].iter())
        .any(|&px| px == Rgb8::AMBER);
    let line2_lit = frame[12..19]
        .iter()
        .flat_map(|row| row[3..63].iter())
        .any(|&px| px == Rgb8::WHITE);
    assert!(line1_lit, "expected amber glyphs on line1");
    assert!(line2_lit, "expected white glyphs on line2");
}

#[test]
fn weather_only_paints_rain_icon_and_time_without_train_border() {
    let state = DisplayState::from_payload(&TickerPayload {
        active: true,
        train: TrainInfo::clear(TrainSeverity::Ok),
        weather: WeatherInfo {
            alert: true,
            summary: DisplayLine::from_truncated("RAIN 17:00"),
        },
    });
    let frame = render_frame(&state);
    assert_eq!(frame[0][0], Rgb8::BLACK);
    // Rain cloud (x=6, y=21) and raindrop (x=5, y=26) in 8x8 icon at (4, 21).
    assert_eq!(frame[21][6], Rgb8::CLOUD);
    assert_eq!(frame[26][5], Rgb8::DODGER_BLUE);

    let text_lit = frame[22..29]
        .iter()
        .flat_map(|row| row[14..44].iter())
        .any(|&px| px == Rgb8::DODGER_BLUE);
    assert!(text_lit, "expected DodgerBlue weather label beside icon");
}

#[test]
fn disrupted_with_frost_paints_crimson_border_and_frost_icon() {
    let state = DisplayState::from_payload(&TickerPayload {
        active: true,
        train: TrainInfo {
            status: TrainSeverity::Disrupted,
            line1: DisplayLine::from_truncated("07:42 CANC"),
            line2: DisplayLine::from_truncated("NEXT 07:58"),
        },
        weather: WeatherInfo {
            alert: true,
            summary: DisplayLine::from_truncated("1C FROST"),
        },
    });
    let frame = render_frame(&state);
    assert_eq!(frame[0][0], Rgb8::CRIMSON);
    assert_eq!(frame[1][1], Rgb8::CRIMSON);
    assert_eq!(frame[21][7], Rgb8::WHITE);
    assert_eq!(frame[22][5], Rgb8::CYAN);
}
