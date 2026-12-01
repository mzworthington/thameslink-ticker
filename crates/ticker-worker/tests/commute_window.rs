use ticker_worker::{is_commute_window_uk, UkCivilTime, Weekday};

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
        weekday: Weekday::Wed,
        hour: 18,
        minute: 0,
    };
    assert!(!is_commute_window_uk(evening));
}

#[test]
fn weekday_morning_inside_window_is_active() {
    let morning = UkCivilTime {
        weekday: Weekday::Tue,
        hour: 7,
        minute: 30,
    };
    assert!(is_commute_window_uk(morning));
}

#[test]
fn force_flag_bypasses_window_gate() {
    assert!(ticker_worker::should_aggregate(false, true));
    assert!(!ticker_worker::should_aggregate(false, false));
    assert!(ticker_worker::should_aggregate(true, false));
}
