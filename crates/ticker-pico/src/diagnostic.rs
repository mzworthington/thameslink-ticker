use ticker_protocol::DisplayLine;

use crate::display::{BorderStyle, DisplayState, Rgb8};
use crate::poll::EdgePollError;

pub const DIAGNOSTIC_FLASH_MS: u32 = 2_000;

#[must_use]
pub fn diagnostic_flash_for(last_poll: Result<(), EdgePollError>) -> DisplayState {
    match last_poll {
        Ok(()) => DisplayState {
            border: Some(BorderStyle {
                width_px: 1,
                color: Rgb8::AMBER,
            }),
            line1: DisplayLine::from_truncated("ALL CLEAR"),
            line2: DisplayLine::empty(),
            weather_summary: None,
        },
        Err(_) => DisplayState {
            border: Some(BorderStyle {
                width_px: 2,
                color: Rgb8::CRIMSON,
            }),
            line1: DisplayLine::from_truncated("AUTH/NET"),
            line2: DisplayLine::empty(),
            weather_summary: None,
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticSession {
    prior: DisplayState,
    flash: DisplayState,
    remaining_ms: u32,
}

impl DiagnosticSession {
    #[must_use]
    pub fn start(prior: DisplayState, last_poll: Result<(), EdgePollError>) -> Self {
        Self {
            prior,
            flash: diagnostic_flash_for(last_poll),
            remaining_ms: DIAGNOSTIC_FLASH_MS,
        }
    }

    #[must_use]
    pub const fn remaining_ms(&self) -> u32 {
        self.remaining_ms
    }
}

pub fn tick_diagnostic(session: &mut DiagnosticSession, elapsed_ms: u32) -> DisplayState {
    session.remaining_ms = session.remaining_ms.saturating_sub(elapsed_ms);
    if session.remaining_ms == 0 {
        session.prior.clone()
    } else {
        session.flash.clone()
    }
}
