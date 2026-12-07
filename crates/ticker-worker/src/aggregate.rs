use ticker_protocol::{HourlyWeather, ServiceSnapshot, TickerPayload, TrainDeparture};

pub use ticker_protocol::feed_error_train;

#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "delegates train and weather feed inputs to TickerPayload::from_sources"
)]
pub fn aggregate_ticker_payload(
    active: bool,
    train_feed_ok: bool,
    services: &[ServiceSnapshot],
    departures: &[TrainDeparture],
    weather_feed_ok: bool,
    hhe_weather: &[HourlyWeather],
    lbg_weather: &[HourlyWeather],
) -> TickerPayload {
    TickerPayload::from_sources(
        active,
        train_feed_ok,
        services,
        departures,
        weather_feed_ok,
        hhe_weather,
        lbg_weather,
    )
}
