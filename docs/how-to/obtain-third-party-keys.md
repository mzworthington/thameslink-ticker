# Obtain third-party API credentials

The Worker talks to **Realtime Trains** for departures and **Open-Meteo** for weather. Only Realtime Trains issues a credential you must store. Everything else you either generate yourself or skip.

Never commit values. Put them in Bitwarden (`bws`) or GitHub Actions secrets—see [Hydrate secrets with Bitwarden](./hydrate-secrets.md) and [Environment variables](../reference/environment.md).

## Realtime Trains (required for live train data)

Legacy Basic-auth registrations at [api.rtt.io](https://api.rtt.io/) are **closed**. New access is the next-generation portal with a **Bearer** token.

1. Create or sign in with an **RTT unified login** at [api-portal.rtt.io](https://api-portal.rtt.io/).
2. In the portal, **request an API token**. The free tier is for personal, non-commercial use; paid plans are listed in the portal.
3. Read the current contract at [realtimetrains.github.io/api-specification](https://realtimetrains.github.io/api-specification/). Auth is `Authorization: Bearer <token>` (not HTTP Basic).
4. Store the token as secret name **`RTT_TOKEN`** (Worker binding when the live adapter lands). Do not put the token in firmware or any public client—RTT requires server-side proxying; our edge Worker is that proxy.

Support / account questions: `hello@realtimetrains.com`.

### Legacy names

Older plan drafts used `RTT_USER` / `RTT_PASS` for `api.rtt.io` Basic auth. That portal is discontinued for new users. Prefer **`RTT_TOKEN`** going forward. If you still hold legacy Basic credentials on a grandfathered endpoint, keep them only until you migrate; do not add new Basic-auth code.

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
| Live train board in the Worker | `RTT_TOKEN` from api-portal.rtt.io |
| Weather cue | No third-party key |
| Pico → edge auth | Self-generated `THAMESLINK_TICKER_API_KEY` |
| `pulumi up` / Deploy workflow | `CLOUDFLARE_API_TOKEN` + `PULUMI_ACCESS_TOKEN` + ticker key |
