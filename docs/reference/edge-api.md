# Edge API

Machine-to-machine JSON for the Pico doorway matrix. Full schema and examples live in the OpenAPI document.

**Source of truth:** [`../openapi/ticker-api.yaml`](../openapi/ticker-api.yaml)

## Summary

| Item | Value |
| --- | --- |
| Base URL | `https://thameslink-ticker.mzworthington.co.uk` |
| Operation | `GET /` (`getTickerPayload`) |
| Auth | `Authorization: Bearer <THAMESLINK_TICKER_API_KEY>` |
| Success | `200` + `Cache-Control: public, max-age=60` + `TickerPayload` JSON |
| Auth failure | `401` + `WWW-Authenticate: Bearer` (no upstream I/O) |

## Payload fields

| Field | Rules |
| --- | --- |
| `active` | `true` on live API responses (`false` in Pico quiet state outside commute window) |
| `train_feed_ok` | `false` when upstream Rail Data Marketplace fetch or parse failed (`FEED ERROR` on Pico) |
| `services` | Up to 16 raw `ServiceSnapshot` records (`atoc_code`, `booked_departure`, `realtime_departure`, `cancelled`, `delayed`) evaluated on the Pico |
| `hhe_weather` | Up to 24 hourly `HourlyWeather` records for Haywards Heath (`hour`, `temperature_c`, `precipitation_probability`, `precipitation_mm`, `weather_code`) |
| `lbg_weather` | Up to 24 hourly `HourlyWeather` records for London Bridge |
| `departures` | Up to 4 upcoming Thameslink services (`std`, `etd`, `platform`, `destination`, `arrival_lbg`, `duration_mins`, `cancelled`) |

Shared Rust constants `MAX_SERVICES`, `MAX_WEATHER_HOURS`, `TRAIN_SEVERITY_WIRE`, and `DISPLAY_LINE_MAX_LEN` in `ticker-protocol` are locked to the OpenAPI contract by tests.
