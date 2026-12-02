use ticker_protocol::TrainSeverity;
use ticker_worker::{
    evaluate_rdm_departure_board, parse_rdm_departure_board, rdm_departure_board_url,
    train_info_from_rdm_result, RdmError, RDM_API_KEY_HEADER, RDM_DEFAULT_NUM_ROWS,
    RDM_DESTINATION_CRS, RDM_ORIGIN_CRS,
};

#[test]
fn builds_rdm_ldbws_url_for_hhe_to_lbg() {
    let url = rdm_departure_board_url(RDM_ORIGIN_CRS, RDM_DESTINATION_CRS, RDM_DEFAULT_NUM_ROWS);
    assert_eq!(
        url,
        "https://api1.raildata.org.uk/1010-live-departure-board-dep1_2/LDBWS/api/20220120/GetDepartureBoard/HHE?numRows=10&filterCrs=LBG&filterType=to"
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

    let (info, delay) = evaluate_rdm_departure_board(body).expect("valid RDM board");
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

    let (info, delay) = evaluate_rdm_departure_board(body).expect("valid RDM board");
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
    let (info, _) = evaluate_rdm_departure_board(cancelled_at_origin).expect("valid RDM board");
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
    let (info, _) =
        evaluate_rdm_departure_board(cancelled_at_destination).expect("valid RDM board");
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

    let (info, delay) = evaluate_rdm_departure_board(body).expect("valid RDM board");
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

    let (info, delay) = evaluate_rdm_departure_board("{}").expect("empty board is valid");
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
        let info = train_info_from_rdm_result(Err(err));
        assert_eq!(info.status, TrainSeverity::Disrupted);
        assert_eq!(info.line1.as_str(), "FEED ERROR");
        assert_eq!(info.line2.as_str(), "CHECK APP");
    }

    let info = train_info_from_rdm_result(Ok("not-json"));
    assert_eq!(info.status, TrainSeverity::Disrupted);
    assert_eq!(info.line1.as_str(), "FEED ERROR");
    assert_eq!(info.line2.as_str(), "CHECK APP");
}
