use ticker_protocol::{evaluate_thameslink_services, ServiceSnapshot, TrainSeverity};

#[test]
fn ignores_delays_under_five_minutes_and_southern_trains() {
    let services = [
        ServiceSnapshot::new("SN", "0730", Some("0755"), false, false),
        ServiceSnapshot::new("TL", "0742", Some("0746"), false, false),
    ];

    let (info, delay) = evaluate_thameslink_services(&services);
    assert_eq!(info.status, TrainSeverity::Ok);
    assert_eq!(delay, 0);
}

#[test]
fn flags_minor_delay_and_surfaces_next_healthy_tl() {
    let services = [
        ServiceSnapshot::new("TL", "0742", Some("0754"), false, false),
        ServiceSnapshot::new("TL", "0757", Some("0757"), false, false),
    ];

    let (info, delay) = evaluate_thameslink_services(&services);
    assert_eq!(info.status, TrainSeverity::Minor);
    assert_eq!(info.line1.as_str(), "07:42 +12m");
    assert_eq!(info.line2.as_str(), "NEXT 07:57");
    assert_eq!(delay, 12);
}

#[test]
fn flags_cancellation_as_disrupted() {
    let services = [ServiceSnapshot::new("TL", "0742", None, true, false)];

    let (info, delay) = evaluate_thameslink_services(&services);
    assert_eq!(info.status, TrainSeverity::Disrupted);
    assert_eq!(info.line1.as_str(), "07:42 CANC");
    assert_eq!(info.line2.as_str(), "NO ALT TL");
    assert_eq!(delay, 0);
}

#[test]
fn flags_fifteen_minute_delay_as_disrupted() {
    let services = [ServiceSnapshot::new(
        "TL",
        "0742",
        Some("0757"),
        false,
        false,
    )];

    let (info, delay) = evaluate_thameslink_services(&services);
    assert_eq!(info.status, TrainSeverity::Disrupted);
    assert_eq!(delay, 15);
}

#[test]
fn flags_indefinite_delay_without_eta_as_minor() {
    let services = [
        ServiceSnapshot::new("TL", "0742", None, false, true),
        ServiceSnapshot::new("TL", "0757", Some("0757"), false, false),
    ];

    let (info, delay) = evaluate_thameslink_services(&services);
    assert_eq!(info.status, TrainSeverity::Minor);
    assert_eq!(info.line1.as_str(), "07:42 DLY");
    assert_eq!(info.line2.as_str(), "NEXT 07:57");
    assert_eq!(delay, 0);
}
