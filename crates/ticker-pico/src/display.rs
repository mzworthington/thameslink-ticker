//! Map wire payloads onto doorway display intent (blank vs alert).
use ticker_protocol::{DisplayLine, TickerPayload, TrainSeverity};

/// RGB888 pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb8 {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const AMBER: Self = Self {
        r: 255,
        g: 140,
        b: 0,
    };
    pub const CRIMSON: Self = Self {
        r: 220,
        g: 20,
        b: 60,
    };
    pub const DODGER_BLUE: Self = Self {
        r: 30,
        g: 144,
        b: 255,
    };
}

/// Border width and colour for train exceptions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BorderStyle {
    pub width_px: u8,
    pub color: Rgb8,
}

/// What Core 1 should paint for the current payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayState {
    pub border: Option<BorderStyle>,
    pub line1: DisplayLine,
    pub line2: DisplayLine,
    pub weather_summary: Option<DisplayLine>,
}

impl DisplayState {
    /// Fully dark glass — no border, no text.
    #[must_use]
    pub const fn blank() -> Self {
        Self {
            border: None,
            line1: DisplayLine::empty(),
            line2: DisplayLine::empty(),
            weather_summary: None,
        }
    }

    /// True when nothing should light the matrix.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        self.border.is_none()
            && self.line1.as_str().is_empty()
            && self.line2.as_str().is_empty()
            && self.weather_summary.is_none()
    }

    /// Map a wire payload onto display intent per the visual map.
    #[must_use]
    pub fn from_payload(payload: &TickerPayload) -> Self {
        let weather_summary = if payload.weather.alert {
            Some(payload.weather.summary.clone())
        } else {
            None
        };

        let border = match payload.train.status {
            TrainSeverity::Minor => Some(BorderStyle {
                width_px: 1,
                color: Rgb8::AMBER,
            }),
            TrainSeverity::Disrupted => Some(BorderStyle {
                width_px: 2,
                color: Rgb8::CRIMSON,
            }),
            TrainSeverity::Inactive | TrainSeverity::Ok => None,
        };

        let show_train_lines = matches!(
            payload.train.status,
            TrainSeverity::Minor | TrainSeverity::Disrupted
        );

        if border.is_none() && weather_summary.is_none() {
            return Self::blank();
        }

        Self {
            border,
            line1: if show_train_lines {
                payload.train.line1.clone()
            } else {
                DisplayLine::empty()
            },
            line2: if show_train_lines {
                payload.train.line2.clone()
            } else {
                DisplayLine::empty()
            },
            weather_summary,
        }
    }
}

/// Physical matrix width in pixels.
pub const FRAME_WIDTH: usize = 64;
/// Physical matrix height in pixels.
pub const FRAME_HEIGHT: usize = 32;
/// Weather cue band top (inclusive), matching PLAN visual map `y≈21..29`.
const WEATHER_BAND_TOP: usize = 21;
/// Weather cue band bottom (exclusive).
const WEATHER_BAND_BOTTOM: usize = 30;

/// Host-testable framebuffer for the 64×32 doorway panel.
pub type FrameBuffer = [[Rgb8; FRAME_WIDTH]; FRAME_HEIGHT];

/// Paint border and weather band (glyph text lands with HUB75 PIO bring-up).
#[must_use]
pub fn render_frame(state: &DisplayState) -> FrameBuffer {
    let mut frame = [[Rgb8::BLACK; FRAME_WIDTH]; FRAME_HEIGHT];

    if let Some(border) = state.border {
        let width = usize::from(border.width_px);
        for y in 0..FRAME_HEIGHT {
            for x in 0..FRAME_WIDTH {
                let on_edge = x < width
                    || y < width
                    || x >= FRAME_WIDTH.saturating_sub(width)
                    || y >= FRAME_HEIGHT.saturating_sub(width);
                if on_edge {
                    if let Some(pixel) = frame.get_mut(y).and_then(|row| row.get_mut(x)) {
                        *pixel = border.color;
                    }
                }
            }
        }
    }

    if state.weather_summary.is_some() {
        for y in WEATHER_BAND_TOP..WEATHER_BAND_BOTTOM {
            for x in 2..FRAME_WIDTH.saturating_sub(2) {
                if let Some(pixel) = frame.get_mut(y).and_then(|row| row.get_mut(x)) {
                    *pixel = Rgb8::DODGER_BLUE;
                }
            }
        }
    }

    frame
}
