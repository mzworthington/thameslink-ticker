# Environment variables

Names only. Values come from Bitwarden Secrets Manager (`bws`), never from committed `.env` files.

| Name | Used by | Purpose |
| --- | --- | --- |
| `TICKER_API_KEY` | Worker, Pico | Shared Bearer secret |
| `RTT_USER` | Worker | Realtime Trains basic auth user |
| `RTT_PASS` | Worker | Realtime Trains basic auth password |
| `WIFI_SSID` | Pico | Local Wi-Fi SSID at firmware build |
| `WIFI_PASSWORD` | Pico | Local Wi-Fi password at firmware build |
| `CLOUDFLARE_API_TOKEN` | Pulumi / CI | Cloudflare provider |
| `CLOUDFLARE_ACCOUNT_ID` | Pulumi / CI | Cloudflare account |
| `PULUMI_ACCESS_TOKEN` | Pulumi / CI | Pulumi state backend |
| `BWS_ACCESS_TOKEN` | CI | Bitwarden Secrets Manager for hydrated jobs |

See [Hydrate secrets with Bitwarden](../how-to/hydrate-secrets.md).
