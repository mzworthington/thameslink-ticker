use ticker_protocol::{is_commute_window_uk, should_poll_commute, UkCivilTime, Weekday};

#[test]
fn weekends_are_outside_commute_window() {
    let saturday = UkCivilTime {
        weekday: Weekday::Sat,
        hour: 8,
        minute: 0,
    };
    assert!(!is_commute_window_uk(saturday));
}

#[test]
fn weekday_outside_hours_is_inactive() {
    let evening = UkCivilTime {
        weekday: Weekday::Tue,
        hour: 19,
        minute: 30,
    };
    assert!(!is_commute_window_uk(evening));
}

#[test]
fn weekday_morning_inside_window_is_active() {
    let morning = UkCivilTime {
        weekday: Weekday::Thu,
        hour: 7,
        minute: 45,
    };
    assert!(is_commute_window_uk(morning));
}

#[test]
fn force_flag_bypasses_window_gate() {
    let saturday = UkCivilTime {
        weekday: Weekday::Sat,
        hour: 8,
        minute: 0,
    };
    let morning = UkCivilTime {
        weekday: Weekday::Thu,
        hour: 7,
        minute: 45,
    };
    assert!(should_poll_commute(saturday, true));
    assert!(!should_poll_commute(saturday, false));
    assert!(should_poll_commute(morning, false));
}
