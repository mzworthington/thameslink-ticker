//! Pico firmware crate (host-compilable stub until embassy bring-up).
#![no_std]

pub use ticker_protocol::DisplayLine;

/// Workspace membership marker for smoke tests.
pub const WORKSPACE_MEMBER: &str = "ticker-pico";
