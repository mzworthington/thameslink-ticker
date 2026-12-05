//! Compose raw upstream train/weather slices into the wire payload.

use ticker_protocol::{HourlyWeather, ServiceSnapshot, TickerPayload};

pub use ticker_protocol::feed_error_train;

/// Build the doorway payload once aggregation is allowed.
#[must_use]
pub fn aggregate_ticker_payload(
    active: bool,
    train_feed_ok: bool,
    services: &[ServiceSnapshot],
    hhe_weather: &[HourlyWeather],
    lbg_weather: &[HourlyWeather],
) -> TickerPayload {
    TickerPayload::from_slices(active, train_feed_ok, services, hhe_weather, lbg_weather)
}
