use ticker_pico::{
    diagnostic_flash_for, tick_diagnostic, DiagnosticSession, DisplayState, EdgePollError, Rgb8,
};

#[test]
fn successful_poll_flashes_all_clear_then_restores_prior() {
    let mut session = DiagnosticSession::start(DisplayState::blank(), Ok(()));

    assert_eq!(diagnostic_flash_for(Ok(())).line1.as_str(), "ALL CLEAR");
    assert_eq!(session.remaining_ms(), 2_000);

    let during = tick_diagnostic(&mut session, 500);
    assert_eq!(during.line1.as_str(), "ALL CLEAR");
    assert_eq!(during.border.map(|b| b.color), Some(Rgb8::AMBER));

    let after = tick_diagnostic(&mut session, 1_500);
    assert!(after.is_blank());
    assert_eq!(session.remaining_ms(), 0);
}

#[test]
fn auth_or_net_failure_flashes_auth_net_then_restores_prior() {
    let prior = DisplayState::blank();
    let mut session = DiagnosticSession::start(prior, Err(EdgePollError::Unauthorized));

    assert_eq!(
        diagnostic_flash_for(Err(EdgePollError::Transport))
            .line1
            .as_str(),
        "AUTH/NET"
    );

    let during = tick_diagnostic(&mut session, 0);
    assert_eq!(during.line1.as_str(), "AUTH/NET");
    assert_eq!(during.border.map(|b| b.color), Some(Rgb8::CRIMSON));

    let after = tick_diagnostic(&mut session, 2_000);
    assert!(after.is_blank());
}
