# Environment variables

Names only. Never commit values. Local: hydrate with Bitwarden (`bws run`) or export. CI: GitHub Actions repository secrets.

| Name | Used by | Purpose |
| --- | --- | --- |
| `THAMESLINK_TICKER_API_KEY` | Worker, Pico, Pulumi / CI | Shared Bearer secret (Worker binding name); you generate it |
| `THAMESLINK_THAMESLINK_TICKER_API_KEY` | Pulumi local alias | Accepted when `THAMESLINK_TICKER_API_KEY` is unset |
| `RTT_TOKEN` | Worker (when live adapters land) | Realtime Trains NG Bearer token from [api-portal.rtt.io](https://api-portal.rtt.io/) |
| `WIFI_SSID` | Pico | Local Wi-Fi SSID at firmware build |
| `WIFI_PASSWORD` | Pico | Local Wi-Fi password at firmware build |
| `CLOUDFLARE_API_TOKEN` | Pulumi / CI | Cloudflare provider |
| `PULUMI_ACCESS_TOKEN` | Pulumi / CI | Pulumi state backend |

Open-Meteo forecast calls do **not** use an API key. Cloudflare `accountId`, zone, and hostname are Pulumi stack config in `infra/Pulumi.prod.yaml`, not secrets.

How to mint or request each value: [Obtain third-party API credentials](../how-to/obtain-third-party-keys.md). Local injection: [Hydrate secrets with Bitwarden](../how-to/hydrate-secrets.md).
