# Hydrate secrets with Bitwarden

Use Bitwarden Secrets Manager so credentials never land in git.

## Prerequisites

- `bws` CLI authenticated to the project vault
- Names below created as secrets (values never committed)

## Steps

1. Confirm the consumer for each name:

   | Name | Consumer |
   | --- | --- |
   | `THAMESLINK_TICKER_API_KEY` or `THAMESLINK_THAMESLINK_TICKER_API_KEY` | Worker secret and Pico build |
   | `RTT_USER` / `RTT_PASS` | Worker → Realtime Trains (when live adapters land) |
   | `WIFI_SSID` / `WIFI_PASSWORD` | Pico build |
   | `CLOUDFLARE_API_TOKEN` | Pulumi local / CI (CI uses GitHub secret) |
   | `PULUMI_ACCESS_TOKEN` | Pulumi local / CI (CI uses GitHub secret) |

2. Prefix the command you need:

   ```bash
   bws run -- cargo test -p ticker-protocol
   ```

   For infra (when the stack is ready):

   ```bash
   bws run -- pnpm --dir infra exec pulumi preview
   ```

## Check

The child process sees the env vars. The repository still contains no secret values—only these names in docs and bindings.
