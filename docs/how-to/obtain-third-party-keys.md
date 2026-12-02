# Obtain third-party API credentials

The Worker talks to **Rail Data Marketplace (RDM)** LDBWS JSON for departures and **Open-Meteo** for weather. Only RDM issues a credential you must store. Everything else you either generate yourself or skip.

Never commit values. Put them in Bitwarden (`bws`) or GitHub Actions secrets; see [Hydrate secrets with Bitwarden](./hydrate-secrets.md) and [Environment variables](../reference/environment.md).

## Rail Data Marketplace (required for live train data)

The Worker queries the National Rail **Live Departure Board** JSON endpoint (`1010-live-departure-board-dep1_2`) at `https://api1.raildata.org.uk/1010-live-departure-board-dep1_2/LDBWS/api/20220120/GetDepartureBoard/HHE?numRows=10&filterCrs=LBG&filterType=to`.

1. Sign in at [raildata.org.uk](https://raildata.org.uk/) and subscribe to **Live Departure Board** (`1010-live-departure-board-dep1_2`).
2. Copy the Consumer Key (and Consumer Secret, if storing both) from the product's **Specification** tab. The Worker sends the Consumer Key as the `x-apikey` HTTP header.
3. Store the Consumer Key as secret name **`RAILDATA_CONSUMER_KEY`** (Worker binding in Pulumi, Wrangler `.dev.vars` and GitHub Actions secrets) and optionally **`RAILDATA_CONSUMER_SECRET`** alongside it in Bitwarden. Do not put the token in firmware or any public client.

## Open-Meteo (no API key)

Hourly forecast for HHE/LBG uses the public [Open-Meteo Forecast API](https://open-meteo.com/en/docs). **No signup or API key** for the free forecast endpoints we plan to call. Stay within their fair-use guidance; commercial or higher volume needs their separate products.

## Shared doorway Bearer (you generate)

`THAMESLINK_TICKER_API_KEY` is **not** from a vendor. Generate a long random secret yourself (for example `openssl rand -hex 32`), store it in Bitwarden / GitHub secrets, and use the same value for:

- Worker secret binding (Pulumi / Wrangler `.dev.vars`)
- Pico firmware build (`bws run` so `env!` can see it)

This is what the matrix sends as `Authorization: Bearer …` when polling the edge.

## Cloudflare and Pulumi (deploy only)

| Credential | Where to get it |
| --- | --- |
| `CLOUDFLARE_API_TOKEN` | Cloudflare dashboard → My Profile → API Tokens (Worker + DNS edit for the zone) |
| `PULUMI_ACCESS_TOKEN` | [app.pulumi.com](https://app.pulumi.com/) → Access Tokens |

Account id / zone / hostname stay in `infra/Pulumi.prod.yaml`, not in the secret vault.

## Check

| Need | Have |
| --- | --- |
| Live train board in the Worker | `RAILDATA_CONSUMER_KEY` from raildata.org.uk (`x-apikey`) |
| Weather cue | No third-party key |
| Pico → edge auth | Self-generated `THAMESLINK_TICKER_API_KEY` |
| `pulumi up` / Deploy workflow | `CLOUDFLARE_API_TOKEN` + `PULUMI_ACCESS_TOKEN` + ticker key |
