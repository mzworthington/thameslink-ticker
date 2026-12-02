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
| `departures` | Up to 4 upcoming Thameslink services (`std`, `etd`, `platform`, `destination`, `arrival_lbg`, `duration_mins`, `cancelled`) |
| `train.status` | `inactive` \| `ok` \| `minor` \| `disrupted` |
| `train.line1` / `line2` | ≤ 10 characters (`DisplayLine`) |
| `weather.alert` | `true` when rain or frost thresholds fire |
| `weather.summary` | ≤ 10 characters |

Shared Rust constants `TRAIN_SEVERITY_WIRE` and `DISPLAY_LINE_MAX_LEN` in `ticker-protocol` are locked to this document by contract tests.
