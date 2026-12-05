//! Pico 2 W doorway matrix firmware library.
#![no_std]

mod diagnostic;
mod display;
mod font;
mod mailbox;
mod poll;

pub use diagnostic::{
    diagnostic_flash_for, tick_diagnostic, DiagnosticSession, DIAGNOSTIC_FLASH_MS,
};
pub use display::{
    render_frame, BorderStyle, DisplayState, FrameBuffer, Rgb8, FRAME_HEIGHT, FRAME_WIDTH,
};
pub use mailbox::DisplayMailbox;
pub use poll::{
    decode_edge_response, format_bearer_header, poll_edge, poll_edge_in_window, EdgeHttpClient,
    EdgePollError, HttpResponse, EDGE_POLL_PATH,
};
pub use ticker_protocol::DisplayLine;

/// Workspace membership marker for smoke tests.
pub const WORKSPACE_MEMBER: &str = "ticker-pico";
