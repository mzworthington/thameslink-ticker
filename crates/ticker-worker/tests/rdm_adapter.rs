use ticker_protocol::{
    evaluate_thameslink_services, DepartureState, TickerPayload, TrainInfo, TrainSeverity,
};
use ticker_worker::{
    parse_rdm_departure_board, rdm_departure_board_url, services_and_departures_from_rdm_result,
    RdmError, RdmService, RDM_API_KEY_HEADER, RDM_DEFAULT_NUM_ROWS, RDM_DESTINATION_CRS,
    RDM_MAX_DEPARTURES, RDM_ORIGIN_CRS,
};

#[allow(clippy::expect_used)]
fn evaluate_board(json: &str) -> (TrainInfo, u32) {
    let owned = parse_rdm_departure_board(json).expect("valid RDM board");
    let snapshots: Vec<_> = owned.iter().map(RdmService::as_snapshot).collect();
    evaluate_thameslink_services(&snapshots)
}

#[test]
fn builds_rdm_ldbws_url_for_hhe_to_lbg() {
    let url = rdm_departure_board_url(RDM_ORIGIN_CRS, RDM_DESTINATION_CRS, RDM_DEFAULT_NUM_ROWS);
    assert_eq!(
        url,
        "https://api1.raildata.org.uk/1010-live-departure-board-dep1_2/LDBWS/api/20220120/GetDepBoardWithDetails/HHE?numRows=10&filterCrs=LBG&filterType=to"
    );
    assert_eq!(RDM_API_KEY_HEADER, "x-apikey");
}

#[test]
fn ignores_delayed_southern_when_thameslink_is_on_time() {
    let body = r#"{
        "locationName": "Haywards Heath",
        "crs": "HHE",
        "trainServices": [
            {
                "std": "07:30",
                "etd": "07:55",
                "operator": "Southern",
                "operatorCode": "SN",
                "isCancelled": false
            },
            {
                "std": "07:42",
                "etd": "On time",
                "operator": "Thameslink",
                "operatorCode": "TL",
                "isCancelled": false
            }
        ]
    }"#;

    let (info, delay) = evaluate_board(body);
    assert_eq!(info.status, TrainSeverity::Ok);
    assert_eq!(info.line1.as_str(), "");
    assert_eq!(delay, 0);
}

#[test]
fn flags_minor_thameslink_delay_and_next_healthy_tl() {
    let body = r#"{
        "trainServices": [
            {
                "std": "07:42",
                "etd": "07:54",
                "operatorCode": "TL",
                "isCancelled": false
            },
            {
                "std": "07:57",
                "etd": "On time",
                "operatorCode": "TL",
                "isCancelled": false
            }
        ]
    }"#;

    let (info, delay) = evaluate_board(body);
    assert_eq!(info.status, TrainSeverity::Minor);
    assert_eq!(info.line1.as_str(), "07:42 +12m");
    assert_eq!(info.line2.as_str(), "NEXT 07:57");
    assert_eq!(delay, 12);
}

#[test]
fn flags_cancelled_and_filter_location_cancelled_as_disrupted() {
    let cancelled_at_origin = r#"{
        "trainServices": [
            {
                "std": "07:42",
                "etd": "Cancelled",
                "operatorCode": "TL",
                "isCancelled": true
            }
        ]
    }"#;
    let (info, _) = evaluate_board(cancelled_at_origin);
    assert_eq!(info.status, TrainSeverity::Disrupted);
    assert_eq!(info.line1.as_str(), "07:42 CANC");
    assert_eq!(info.line2.as_str(), "NO ALT TL");

    let cancelled_at_destination = r#"{
        "trainServices": [
            {
                "std": "08:05",
                "etd": "On time",
                "operatorCode": "TL",
                "isCancelled": false,
                "filterLocationCancelled": true
            },
            {
                "std": "08:19",
                "etd": "On time",
                "operatorCode": "TL",
                "isCancelled": false
            }
        ]
    }"#;
    let (info, _) = evaluate_board(cancelled_at_destination);
    assert_eq!(info.status, TrainSeverity::Disrupted);
    assert_eq!(info.line1.as_str(), "08:05 CANC");
    assert_eq!(info.line2.as_str(), "NEXT 08:19");
}

#[test]
fn flags_indefinite_delayed_etd_as_minor() {
    let body = r#"{
        "trainServices": [
            {
                "std": "07:42",
                "etd": "Delayed",
                "operatorCode": "TL",
                "isCancelled": false
            },
            {
                "std": "07:57",
                "etd": "On time",
                "operatorCode": "TL",
                "isCancelled": false
            }
        ]
    }"#;

    let (info, delay) = evaluate_board(body);
    assert_eq!(info.status, TrainSeverity::Minor);
    assert_eq!(info.line1.as_str(), "07:42 DLY");
    assert_eq!(info.line2.as_str(), "NEXT 07:57");
    assert_eq!(delay, 0);
}

#[test]
fn handles_null_or_missing_train_services_as_ok() {
    let null_services = r#"{"locationName":"Haywards Heath","trainServices":null}"#;
    assert_eq!(
        parse_rdm_departure_board(null_services).expect("null trainServices is valid"),
        Vec::new()
    );

    let (info, delay) = evaluate_board("{}");
    assert_eq!(info.status, TrainSeverity::Ok);
    assert_eq!(delay, 0);
}

#[test]
fn upstream_or_json_errors_degrade_to_feed_error() {
    for err in [
        RdmError::MissingToken,
        RdmError::Transport,
        RdmError::HttpStatus(403),
        RdmError::InvalidJson,
    ] {
        let (feed_ok, services, departures) =
            services_and_departures_from_rdm_result(Err(err), RDM_MAX_DEPARTURES);
        assert!(!feed_ok);
        assert_eq!(services, Vec::new());
        assert_eq!(departures, Vec::new());
        let evaluated =
            TickerPayload::from_sources(true, feed_ok, &services, &departures, true, &[], &[])
                .evaluate();
        assert_eq!(evaluated.train.status, TrainSeverity::Disrupted);
        assert_eq!(evaluated.train.line1.as_str(), "FEED ERROR");
        assert_eq!(evaluated.train.line2.as_str(), "CHECK APP");
    }

    let (feed_ok, services, departures) =
        services_and_departures_from_rdm_result(Ok("not-json"), RDM_MAX_DEPARTURES);
    assert!(!feed_ok);
    let evaluated =
        TickerPayload::from_sources(true, feed_ok, &services, &departures, true, &[], &[])
            .evaluate();
    assert_eq!(evaluated.train.status, TrainSeverity::Disrupted);
    assert_eq!(evaluated.train.line1.as_str(), "FEED ERROR");
    assert_eq!(evaluated.train.line2.as_str(), "CHECK APP");
}

const DETAILED_BOARD_FIXTURE: &str = r#"{
    "trainServices": [
        {
            "std": "10:40", "etd": "On time", "platform": "1", "operatorCode": "SN",
            "destination": [{"locationName": "London Victoria"}],
            "subsequentCallingPoints": [{"callingPoint": [{"crs": "LBG", "st": "11:30", "et": "On time"}]}]
        },
        {
            "std": "10:49", "etd": "On time", "platform": "3", "operatorCode": "TL",
            "destination": [{"locationName": "Bedford"}],
            "subsequentCallingPoints": [{"callingPoint": [
                {"crs": "GTW", "st": "11:02", "et": "On time"},
                {"crs": "LBG", "st": "11:36", "et": "On time"}
            ]}]
        },
        {
            "std": "11:01", "etd": "11:05", "platform": "3", "operatorCode": "TL",
            "destination": [{"locationName": "Cambridge"}],
            "subsequentCallingPoints": [{"callingPoint": [{"crs": "LBG", "st": "11:48", "et": "11:51"}]}]
        },
        { "std": "11:19", "etd": "On time", "operatorCode": "TL" },
        { "std": "11:31", "etd": "Cancelled", "operatorCode": "TL", "isCancelled": true },
        { "std": "11:49", "etd": "On time", "operatorCode": "TL" }
    ]
}"#;

#[test]
fn extracts_up_to_four_thameslink_departures_with_duration() {
    let (feed_ok, services, departures) =
        services_and_departures_from_rdm_result(Ok(DETAILED_BOARD_FIXTURE), RDM_MAX_DEPARTURES);
    assert!(feed_ok);
    let info = TickerPayload::from_sources(true, feed_ok, &services, &departures, true, &[], &[])
        .evaluate()
        .train;
    assert_eq!(info.status, TrainSeverity::Disrupted);
    assert_eq!(departures.len(), 4);
    let [first, second, third, fourth]: &[_; 4] = departures
        .as_slice()
        .try_into()
        .expect("expected 4 Thameslink departures");

    assert_eq!(first.scheduled.as_str(), "10:49");
    assert_eq!(first.expected.as_deref(), Some("10:49"));
    assert_eq!(first.state, DepartureState::OnTime);
    assert_eq!(first.delay_mins, Some(0));
    assert_eq!(first.platform.as_deref(), Some("3"));
    assert_eq!(first.destination.as_deref(), Some("Bedford"));
    assert_eq!(first.arrival.as_deref(), Some("11:36"));
    assert_eq!(first.duration_mins, Some(47));

    assert_eq!(second.scheduled.as_str(), "11:01");
    assert_eq!(second.expected.as_deref(), Some("11:05"));
    assert_eq!(second.state, DepartureState::Delayed);
    assert_eq!(second.delay_mins, Some(4));
    assert_eq!(second.arrival.as_deref(), Some("11:51"));
    assert_eq!(second.duration_mins, Some(46));

    assert_eq!(third.scheduled.as_str(), "11:19");
    assert_eq!(third.arrival, None);
    assert_eq!(third.duration_mins, None);

    assert_eq!(fourth.scheduled.as_str(), "11:31");
    assert_eq!(fourth.state, DepartureState::Cancelled);
    assert_eq!(fourth.duration_mins, None);
}
