const COMMUTE_WINDOW_START_MINS: u32 = minutes_since_midnight(6, 45);
const COMMUTE_WINDOW_END_MINS: u32 = minutes_since_midnight(9, 15);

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UkCivilTime {
    pub weekday: Weekday,
    pub hour: u32,
    pub minute: u32,
}

const fn minutes_since_midnight(hour: u32, minute: u32) -> u32 {
    hour * 60 + minute
}

#[must_use]
pub const fn is_commute_window_uk(now: UkCivilTime) -> bool {
    match now.weekday {
        Weekday::Sat | Weekday::Sun => return false,
        Weekday::Mon | Weekday::Tue | Weekday::Wed | Weekday::Thu | Weekday::Fri => {}
    }
    let mins = minutes_since_midnight(now.hour, now.minute);
    mins >= COMMUTE_WINDOW_START_MINS && mins <= COMMUTE_WINDOW_END_MINS
}

#[must_use]
pub const fn should_poll_commute(now: UkCivilTime, force: bool) -> bool {
    force || is_commute_window_uk(now)
}
