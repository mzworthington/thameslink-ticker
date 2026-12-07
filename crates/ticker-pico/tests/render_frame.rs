use ticker_pico::{render_frame, DisplayState, Rgb8, FRAME_HEIGHT, FRAME_WIDTH};
use ticker_protocol::{HourlyWeather, ServiceSnapshot, TickerPayload};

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
    let services = [
        ServiceSnapshot::new("TL", "0742", Some("0754"), false, false),
        ServiceSnapshot::new("TL", "0758", Some("0758"), false, false),
    ];
    let state = DisplayState::from_payload(&TickerPayload::from_sources(
        true,
        true,
        &services,
        &[],
        true,
        &[],
        &[],
    ));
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
    let rain = [HourlyWeather {
        hour: 17,
        temperature_c: 12.0,
        precipitation_probability: 80,
        precipitation_mm: 1.5,
        weather_code: Some(63),
    }];
    let state = DisplayState::from_payload(&TickerPayload::from_sources(
        true,
        true,
        &[],
        &[],
        true,
        &rain,
        &[],
    ));
    let frame = render_frame(&state);
    assert_eq!(frame[0][0], Rgb8::BLACK);
    let rain_cloud_pixel = frame[21][6];
    let raindrop_pixel = frame[26][5];
    assert_eq!(rain_cloud_pixel, Rgb8::CLOUD);
    assert_eq!(raindrop_pixel, Rgb8::DODGER_BLUE);

    let text_lit = frame[22..29]
        .iter()
        .flat_map(|row| row[14..44].iter())
        .any(|&px| px == Rgb8::DODGER_BLUE);
    assert!(text_lit, "expected DodgerBlue weather label beside icon");
}

#[test]
fn disrupted_with_frost_paints_crimson_border_and_frost_icon() {
    let services = [
        ServiceSnapshot::new("TL", "0742", None, true, false),
        ServiceSnapshot::new("TL", "0758", Some("0758"), false, false),
    ];
    let frost = [HourlyWeather {
        hour: 7,
        temperature_c: 1.0,
        precipitation_probability: 10,
        precipitation_mm: 0.0,
        weather_code: Some(71),
    }];
    let state = DisplayState::from_payload(&TickerPayload::from_sources(
        true,
        true,
        &services,
        &[],
        true,
        &frost,
        &[],
    ));
    let frame = render_frame(&state);
    assert_eq!(frame[0][0], Rgb8::CRIMSON);
    assert_eq!(frame[1][1], Rgb8::CRIMSON);
    assert_eq!(frame[21][7], Rgb8::WHITE);
    assert_eq!(frame[22][5], Rgb8::CYAN);
}

#[test]
fn debug_fallback_renders_sun_cloud_storm_and_fog_icons() {
    for (code, expected_px) in [
        (0, (7, 21, Rgb8::AMBER)),
        (3, (6, 22, Rgb8::CLOUD)),
        (45, (6, 22, Rgb8::CLOUD)),
        (95, (8, 24, Rgb8::AMBER)),
    ] {
        let weather = [HourlyWeather {
            hour: 12,
            temperature_c: 11.0,
            precipitation_probability: 0,
            precipitation_mm: 0.0,
            weather_code: Some(code),
        }];
        let state = DisplayState::debug_fallback(&TickerPayload::from_sources(
            true,
            true,
            &[],
            &[],
            true,
            &weather,
            &[],
        ));
        let frame = render_frame(&state);
        assert_eq!(
            frame
                .get(expected_px.1)
                .and_then(|r| r.get(expected_px.0))
                .copied(),
            Some(expected_px.2)
        );
    }
}
