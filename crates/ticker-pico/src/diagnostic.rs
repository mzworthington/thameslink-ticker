//! Button health-check flash: two-second ALL CLEAR or AUTH/NET, then prior state.
use ticker_protocol::DisplayLine;

use crate::display::{BorderStyle, DisplayState, Rgb8};
use crate::poll::EdgePollError;

/// Duration of the diagnostic flash before restoring the prior frame.
pub const DIAGNOSTIC_FLASH_MS: u32 = 2_000;

/// Build the flash `DisplayState` for the last poll outcome.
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

/// Active button diagnostic: flash then restore prior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticSession {
    prior: DisplayState,
    flash: DisplayState,
    remaining_ms: u32,
}

impl DiagnosticSession {
    /// Start a two-second flash from the last poll result.
    #[must_use]
    pub fn start(prior: DisplayState, last_poll: Result<(), EdgePollError>) -> Self {
        Self {
            prior,
            flash: diagnostic_flash_for(last_poll),
            remaining_ms: DIAGNOSTIC_FLASH_MS,
        }
    }

    /// Milliseconds left on the flash clock.
    #[must_use]
    pub const fn remaining_ms(&self) -> u32 {
        self.remaining_ms
    }
}

/// Advance the diagnostic clock; returns flash while active, then prior.
pub fn tick_diagnostic(session: &mut DiagnosticSession, elapsed_ms: u32) -> DisplayState {
    session.remaining_ms = session.remaining_ms.saturating_sub(elapsed_ms);
    if session.remaining_ms == 0 {
        session.prior.clone()
    } else {
        session.flash.clone()
    }
}
