//! Dual-core handoff: Core 0 publishes `DisplayState`; Core 1 reads latest.
//!
//! Host stub for the eventual `embassy_sync::watch::Watch` adapter so TLS on
//! Core 0 never needs to wait on the HUB75 scan loop.
use crate::display::DisplayState;

/// Single-slot mailbox: publish overwrites; latest never blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayMailbox {
    latest: DisplayState,
}

impl DisplayMailbox {
    /// Seed with the idle frame Core 1 should scan until the first poll.
    #[must_use]
    pub const fn new(initial: DisplayState) -> Self {
        Self { latest: initial }
    }

    /// Core 0 write path — overwrite without waiting for a consumer.
    pub fn publish(&mut self, state: DisplayState) {
        self.latest = state;
    }

    /// Core 1 read path — copy the newest published frame.
    #[must_use]
    pub fn latest(&self) -> DisplayState {
        self.latest.clone()
    }
}
