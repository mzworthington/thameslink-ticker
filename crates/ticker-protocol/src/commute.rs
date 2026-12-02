//! Weekday London commute-window gate (`#![no_std]`).

/// Days of the week in civil London time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// Civil clock reading in Europe/London.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UkCivilTime {
    pub weekday: Weekday,
    pub hour: u32,
    pub minute: u32,
}

/// True for Mon–Fri between 06:45 and 09:15 inclusive (London civil time).
#[must_use]
pub const fn is_commute_window_uk(now: UkCivilTime) -> bool {
    match now.weekday {
        Weekday::Sat | Weekday::Sun => return false,
        Weekday::Mon | Weekday::Tue | Weekday::Wed | Weekday::Thu | Weekday::Fri => {}
    }
    let mins = now.hour * 60 + now.minute;
    mins >= (6 * 60 + 45) && mins <= (9 * 60 + 15)
}

/// Decide whether the Pico should poll the edge API.
///
/// `force` bypasses the window for bench testing.
#[must_use]
pub const fn should_poll_commute(now: UkCivilTime, force: bool) -> bool {
    force || is_commute_window_uk(now)
}
