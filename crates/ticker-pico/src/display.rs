//! Map wire payloads onto doorway display intent (blank vs alert).
use crate::font::{
    detect_weather_icon, glyph_5x7, weather_label_for_icon, WeatherIcon, CLOUD_ICON_8X8,
    FOG_ICON_8X8, FROST_ICON_8X8, RAIN_ICON_8X8, STORM_ICON_8X8, SUN_ICON_8X8,
};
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
    pub const CLOUD: Self = Self {
        r: 195,
        g: 210,
        b: 230,
    };
    pub const CYAN: Self = Self {
        r: 120,
        g: 220,
        b: 255,
    };
    pub const WHITE: Self = Self {
        r: 242,
        g: 244,
        b: 248,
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

    /// Evaluate raw wire data and map onto display intent per the visual map.
    #[must_use]
    pub fn from_payload(payload: &TickerPayload) -> Self {
        Self::from_evaluated(&payload.evaluate())
    }

    /// Map an already-evaluated [`EvaluatedTicker`] onto display intent.
    #[must_use]
    pub fn from_evaluated(evaluated: &ticker_protocol::EvaluatedTicker) -> Self {
        let weather_summary = if evaluated.weather.alert {
            Some(evaluated.weather.summary.clone())
        } else {
            None
        };

        let border = match evaluated.train.status {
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
            evaluated.train.status,
            TrainSeverity::Minor | TrainSeverity::Disrupted
        );

        if border.is_none() && weather_summary.is_none() {
            return Self::blank();
        }

        Self {
            border,
            line1: if show_train_lines {
                evaluated.train.line1.clone()
            } else {
                DisplayLine::empty()
            },
            line2: if show_train_lines {
                evaluated.train.line2.clone()
            } else {
                DisplayLine::empty()
            },
            weather_summary,
        }
    }

    /// Non-blank bench-debugging frame used when `--features always-display` is enabled.
    #[must_use]
    pub fn debug_fallback(payload: &TickerPayload) -> Self {
        let normal = Self::from_payload(payload);
        if !normal.is_blank() {
            return normal;
        }
        let next_tl = payload
            .services
            .iter()
            .find(|s| s.atoc_code.as_str() == "TL")
            .and_then(|s| {
                let raw = s.booked_departure.as_str();
                match (raw.get(0..2), raw.get(2..4)) {
                    (Some(hh), Some(mm)) if raw.len() == 4 => {
                        let mut line = DisplayLine::empty();
                        let _ =
                            core::fmt::Write::write_fmt(&mut line, format_args!("{hh}:{mm} OK"));
                        Some(line)
                    }
                    _ => None,
                }
            })
            .unwrap_or_else(|| DisplayLine::from_truncated("TICKER OK"));

        let weather_summary = payload.hhe_weather.first().map(|sample| {
            let cond = sample.weather_code.map_or(
                ticker_protocol::WeatherCondition::Clear,
                ticker_protocol::WeatherCondition::from_wmo,
            );
            let mut line = DisplayLine::empty();
            let prefix = match cond {
                ticker_protocol::WeatherCondition::Clear => "SUN",
                ticker_protocol::WeatherCondition::Cloud => "CLOUD",
                ticker_protocol::WeatherCondition::Fog => "FOG",
                ticker_protocol::WeatherCondition::Rain => "RAIN",
                ticker_protocol::WeatherCondition::Frost => "FROST",
                ticker_protocol::WeatherCondition::Storm => "STORM",
            };
            let _ = core::fmt::Write::write_fmt(
                &mut line,
                format_args!("{prefix} {:.0}C", sample.temperature_c),
            );
            line
        });

        Self {
            border: Some(BorderStyle {
                width_px: 1,
                color: Rgb8::AMBER,
            }),
            line1: next_tl,
            line2: DisplayLine::from_truncated("BENCH DBG"),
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

/// Host-testable framebuffer for the 64×32 doorway panel.
pub type FrameBuffer = [[Rgb8; FRAME_WIDTH]; FRAME_HEIGHT];

/// Paint border, train lines, and weather icon/text onto the 64×32 framebuffer.
#[must_use]
pub fn render_frame(state: &DisplayState) -> FrameBuffer {
    let mut frame = [[Rgb8::BLACK; FRAME_WIDTH]; FRAME_HEIGHT];

    if let Some(border) = state.border {
        let width = usize::from(border.width_px);
        for (y, row) in frame.iter_mut().enumerate() {
            for (x, pixel) in row.iter_mut().enumerate() {
                let on_edge = x < width
                    || y < width
                    || x >= FRAME_WIDTH.saturating_sub(width)
                    || y >= FRAME_HEIGHT.saturating_sub(width);
                if on_edge {
                    *pixel = border.color;
                }
            }
        }
    }

    let line1_color = state.border.map_or(Rgb8::WHITE, |b| b.color);
    draw_text(&mut frame, state.line1.as_str(), 3, 4, line1_color);
    draw_text(&mut frame, state.line2.as_str(), 3, 12, Rgb8::WHITE);

    if let Some(summary) = &state.weather_summary {
        let raw = summary.as_str();
        if let Some(icon) = detect_weather_icon(raw) {
            draw_weather_icon(&mut frame, icon, 4, WEATHER_BAND_TOP);
            draw_text(
                &mut frame,
                weather_label_for_icon(raw),
                14,
                WEATHER_BAND_TOP + 1,
                Rgb8::DODGER_BLUE,
            );
        } else {
            draw_text(&mut frame, raw, 3, WEATHER_BAND_TOP + 1, Rgb8::DODGER_BLUE);
        }
    }

    frame
}

fn draw_text(frame: &mut FrameBuffer, text: &str, start_x: usize, start_y: usize, color: Rgb8) {
    let mut cursor_x = start_x;
    for byte in text.bytes().take(10) {
        let glyph = glyph_5x7(byte);
        for (col, bits) in glyph.iter().enumerate() {
            for row in 0..7 {
                if (bits >> row) & 1 == 1 {
                    set_pixel(frame, cursor_x + col, start_y + row, color);
                }
            }
        }
        cursor_x = cursor_x.saturating_add(6);
    }
}

fn draw_weather_icon(frame: &mut FrameBuffer, icon: WeatherIcon, start_x: usize, start_y: usize) {
    let sprite = match icon {
        WeatherIcon::Sun => SUN_ICON_8X8,
        WeatherIcon::Cloud => CLOUD_ICON_8X8,
        WeatherIcon::Rain => RAIN_ICON_8X8,
        WeatherIcon::Frost => FROST_ICON_8X8,
        WeatherIcon::Storm => STORM_ICON_8X8,
        WeatherIcon::Fog => FOG_ICON_8X8,
    };
    for (dy, row) in sprite.iter().enumerate() {
        for (dx, &pixel_code) in row.iter().enumerate() {
            let color = match pixel_code {
                b'c' => match icon {
                    WeatherIcon::Frost => Rgb8::CYAN,
                    _ => Rgb8::CLOUD,
                },
                b'b' => Rgb8::DODGER_BLUE,
                b'w' => Rgb8::WHITE,
                b'y' => Rgb8::AMBER,
                _ => continue,
            };
            set_pixel(frame, start_x + dx, start_y + dy, color);
        }
    }
}

fn set_pixel(frame: &mut FrameBuffer, x: usize, y: usize, color: Rgb8) {
    if let Some(pixel) = frame.get_mut(y).and_then(|row| row.get_mut(x)) {
        *pixel = color;
    }
}
