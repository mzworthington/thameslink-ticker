# Edge API

Machine-to-machine JSON for the Pico doorway matrix. Full schema and examples live in the OpenAPI document.

**Source of truth:** [`../openapi/ticker-api.yaml`](../openapi/ticker-api.yaml)

## Summary

| Item | Value |
| --- | --- |
| Base URL | `https://thameslink-ticker.mzworthington.co.uk` |
| Operation | `GET /` (`getTickerPayload`) |
| Auth | `Authorization: Bearer <THAMESLINK_TICKER_API_KEY>` |
| Force bench poll | `?force=1` (still requires Bearer) |
| Success | `200` + `Cache-Control: public, max-age=60` + `TickerPayload` JSON |
| Auth failure | `401` + `WWW-Authenticate: Bearer` (no upstream I/O) |

## Payload fields

| Field | Rules |
| --- | --- |
| `active` | `false` outside the commute window unless `force=1` |
| `train.status` | `inactive` \| `ok` \| `minor` \| `disrupted` |
| `train.line1` / `line2` | ≤ 10 characters (`DisplayLine`) |
| `weather.alert` | `true` when rain or frost thresholds fire |
| `weather.summary` | ≤ 10 characters |

Shared Rust constants `TRAIN_SEVERITY_WIRE` and `DISPLAY_LINE_MAX_LEN` in `ticker-protocol` are locked to this document by contract tests.
