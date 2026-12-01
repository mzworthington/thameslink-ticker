use ticker_pico::{DisplayMailbox, DisplayState, Rgb8};
use ticker_protocol::DisplayLine;

fn alert_state() -> DisplayState {
    DisplayState {
        border: Some(ticker_pico::BorderStyle {
            width_px: 1,
            color: Rgb8::AMBER,
        }),
        line1: DisplayLine::from_truncated("07:42 +12m"),
        line2: DisplayLine::from_truncated("NEXT 07:58"),
        weather_summary: None,
    }
}

#[test]
fn core0_publish_is_visible_to_core1_latest_without_blocking() {
    let mut mailbox = DisplayMailbox::new(DisplayState::blank());

    // Core 0 publishes while Core 1 would be scanning; publish must not wait on a consumer.
    mailbox.publish(alert_state());

    let latest = mailbox.latest();
    assert!(!latest.is_blank());
    assert_eq!(latest.line1.as_str(), "07:42 +12m");
    assert_eq!(latest.border.map(|b| b.color), Some(Rgb8::AMBER));
}

#[test]
fn latest_keeps_prior_frame_until_core0_publishes_again() {
    let mut mailbox = DisplayMailbox::new(DisplayState::blank());
    mailbox.publish(alert_state());
    let first = mailbox.latest();
    let second = mailbox.latest();
    assert_eq!(first, second);

    mailbox.publish(DisplayState::blank());
    assert!(mailbox.latest().is_blank());
}
