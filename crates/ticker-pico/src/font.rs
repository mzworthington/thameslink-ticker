//! Minimal 5×7 bitmap font and 8×8 weather icons (`#![no_std]`).

/// 5-column × 7-row bitmap glyph (bit 0 = top row, bit 6 = bottom row).
pub type Glyph5x7 = [u8; 5];

/// Weather icon kind inferred from `weather.summary`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherIcon {
    Sun,
    Cloud,
    Rain,
    Frost,
    Storm,
    Fog,
}

/// Infer an 8×8 icon from a weather summary string.
#[must_use]
pub fn detect_weather_icon(summary: &str) -> Option<WeatherIcon> {
    if summary.contains("RAIN") {
        Some(WeatherIcon::Rain)
    } else if summary.contains("FROST") {
        Some(WeatherIcon::Frost)
    } else if summary.contains("STORM") {
        Some(WeatherIcon::Storm)
    } else if summary.contains("FOG") {
        Some(WeatherIcon::Fog)
    } else if summary.contains("CLOUD") {
        Some(WeatherIcon::Cloud)
    } else if summary.contains("SUN") {
        Some(WeatherIcon::Sun)
    } else {
        None
    }
}

/// Strip redundant condition prefix when an 8×8 icon already communicates it.
#[must_use]
pub fn weather_label_for_icon(summary: &str) -> &str {
    for prefix in ["RAIN ", "SUN ", "CLOUD ", "STORM ", "FOG "] {
        if let Some(rest) = summary.strip_prefix(prefix) {
            return rest;
        }
    }
    summary
}

/// 8×8 pixel-art sun (`.` transparent, `y` amber/gold).
pub const SUN_ICON_8X8: [&[u8; 8]; 8] = [
    b"...y....",
    b".y.y.y..",
    b"..yyy...",
    b"yyyyyyy.",
    b"..yyy...",
    b".y.y.y..",
    b"...y....",
    b"........",
];

/// 8×8 pixel-art overcast cloud (`.` transparent, `c` cloud, `w` highlight).
pub const CLOUD_ICON_8X8: [&[u8; 8]; 8] = [
    b"........",
    b"..ccc...",
    b".cwwwc..",
    b"cccccc..",
    b"cccccccc",
    b".cccccc.",
    b"........",
    b"........",
];

/// 8×8 pixel-art rain cloud + drops (`.` transparent, `c` cloud, `b` raindrop).
pub const RAIN_ICON_8X8: [&[u8; 8]; 8] = [
    b"..cccc..",
    b".cccccc.",
    b"cccccccc",
    b"cccccccc",
    b"........",
    b".b..b..b",
    b"b..b..b.",
    b"........",
];

/// 8×8 pixel-art frost crystal (`.` transparent, `c` cyan, `w` white).
pub const FROST_ICON_8X8: [&[u8; 8]; 8] = [
    b"...w....",
    b".c.w.c..",
    b"..ccc...",
    b"wwwcwww.",
    b"..ccc...",
    b".c.w.c..",
    b"...w....",
    b"........",
];

/// 8×8 pixel-art thunderstorm cloud + bolt (`.` transparent, `c` cloud, `y` lightning).
pub const STORM_ICON_8X8: [&[u8; 8]; 8] = [
    b"..cccc..",
    b".cccccc.",
    b"cccccccc",
    b"....yy..",
    b"...yy...",
    b"....yy..",
    b"...y....",
    b"........",
];

/// 8×8 pixel-art fog/mist bars (`.` transparent, `c` cloud, `w` white).
pub const FOG_ICON_8X8: [&[u8; 8]; 8] = [
    b"........",
    b".cccccc.",
    b"........",
    b"wwwwwww.",
    b"........",
    b".cccccc.",
    b"........",
    b"........",
];

/// Look up a 5×7 glyph for an ASCII byte.
#[must_use]
pub const fn glyph_5x7(ch: u8) -> Glyph5x7 {
    match ch {
        b'0' => [0x3E, 0x51, 0x49, 0x45, 0x3E],
        b'1' => [0x00, 0x42, 0x7F, 0x40, 0x00],
        b'2' => [0x42, 0x61, 0x51, 0x49, 0x46],
        b'3' => [0x21, 0x41, 0x45, 0x4B, 0x31],
        b'4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        b'5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        b'6' => [0x3C, 0x4A, 0x49, 0x49, 0x30],
        b'7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        b'8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        b'9' => [0x06, 0x49, 0x49, 0x29, 0x1E],
        b'+' => [0x08, 0x08, 0x3E, 0x08, 0x08],
        b'-' => [0x08, 0x08, 0x08, 0x08, 0x08],
        b':' => [0x00, 0x36, 0x36, 0x00, 0x00],
        b'.' => [0x00, 0x60, 0x60, 0x00, 0x00],
        b'/' => [0x20, 0x10, 0x08, 0x04, 0x02],
        b'%' => [0x23, 0x13, 0x08, 0x64, 0x62],
        b'm' => [0x7C, 0x04, 0x18, 0x04, 0x78],
        b'A' | b'a' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        b'B' | b'b' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        b'C' | b'c' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        b'D' | b'd' => [0x7F, 0x41, 0x41, 0x22, 0x1C],
        b'E' | b'e' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        b'F' | b'f' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        b'G' | b'g' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        b'H' | b'h' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        b'I' | b'i' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        b'J' | b'j' => [0x20, 0x40, 0x41, 0x3F, 0x01],
        b'K' | b'k' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        b'L' | b'l' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        b'M' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        b'N' | b'n' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        b'O' | b'o' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        b'P' | b'p' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        b'Q' | b'q' => [0x3E, 0x41, 0x51, 0x21, 0x5E],
        b'R' | b'r' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        b'S' | b's' => [0x46, 0x49, 0x49, 0x49, 0x31],
        b'T' | b't' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        b'U' | b'u' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        b'V' | b'v' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
        b'W' | b'w' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        b'X' | b'x' => [0x63, 0x14, 0x08, 0x14, 0x63],
        b'Y' | b'y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        b'Z' | b'z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00],
    }
}
