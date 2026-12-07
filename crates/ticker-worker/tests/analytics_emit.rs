use ticker_protocol::{DisplayLine, HourlyWeather, ServiceSnapshot, TickerPayload};
use ticker_worker::{
    analytics_sample_from_payload, analytics_sample_unauthorized, emit_analytics_sample,
    AnalyticsSample, AnalyticsSink, AnalyticsWriteError,
};

#[test]
fn successful_poll_sample_carries_status_line_and_delay() {
    let services = [
        ServiceSnapshot::new("TL", "0742", Some("0754"), false, false),
        ServiceSnapshot::new("TL", "0758", Some("0758"), false, false),
    ];
    let hhe_weather = [HourlyWeather {
        hour: 17,
        temperature_c: 12.0,
        precipitation_probability: 80,
        precipitation_mm: 1.5,
        weather_code: Some(63),
    }];

    let payload = TickerPayload::from_sources(true, true, &services, &[], true, &hhe_weather, &[]);

    assert_eq!(
        analytics_sample_from_payload(&payload),
        AnalyticsSample {
            status: "minor",
            line1: DisplayLine::from_truncated("07:42 +12m"),
            weather_summary: DisplayLine::from_truncated("RAIN 17:00"),
            max_delay_mins: 12.0,
            index: "hhe-lbg",
        }
    );
}

#[test]
fn unauthorized_poll_sample_has_no_secret_material() {
    let sample = analytics_sample_unauthorized();
    assert_eq!(sample.status, "unauthorized");
    assert_eq!(sample.line1.as_str(), "");
    assert_eq!(sample.weather_summary.as_str(), "");
    assert_eq!(sample.max_delay_mins, 0.0);
    assert_eq!(sample.index, "hhe-lbg");
    assert!(!sample.status.contains("Bearer"));
    assert!(!sample.line1.as_str().contains("secret"));
}

struct FailingSink;

impl AnalyticsSink for FailingSink {
    fn write_data_point(&mut self, _sample: &AnalyticsSample) -> Result<(), AnalyticsWriteError> {
        Err(AnalyticsWriteError)
    }
}

struct RecordingSink {
    writes: usize,
}

impl AnalyticsSink for RecordingSink {
    fn write_data_point(&mut self, _sample: &AnalyticsSample) -> Result<(), AnalyticsWriteError> {
        self.writes += 1;
        Ok(())
    }
}

#[test]
fn analytics_write_failure_is_swallowed() {
    let sample = analytics_sample_unauthorized();
    let mut sink = FailingSink;
    assert!(emit_analytics_sample(&mut sink, &sample));
}

#[test]
fn analytics_write_success_is_reported() {
    let sample = analytics_sample_unauthorized();
    let mut sink = RecordingSink { writes: 0 };
    assert!(emit_analytics_sample(&mut sink, &sample));
    assert_eq!(sink.writes, 1);
}
