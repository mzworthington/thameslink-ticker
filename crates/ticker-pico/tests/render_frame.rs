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
fn minor_border_paints_outer_amber_ring() {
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
    // Interior just inside 1px border stays black until glyph painting lands.
    assert_eq!(frame[1][1], Rgb8::BLACK);
}

#[test]
fn weather_only_paints_bottom_strip_without_train_border() {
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
    assert_eq!(frame[21][2], Rgb8::DODGER_BLUE);
}
