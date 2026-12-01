# Deploy the edge Worker

Publish the Wasm Worker and custom hostname with Pulumi, using Bitwarden for secrets.

## Prerequisites

- Wasm build outputs under `crates/ticker-worker/build/` (`worker-build --release`)
- `bws` authenticated; keys include `CLOUDFLARE_*`, `PULUMI_ACCESS_TOKEN`, and `THAMESLINK_TICKER_API_KEY` (or `TICKER_API_KEY`)
- Analytics Engine binding is **not** required for the initial host (enable AE before MZW-219)

## Steps

1. Build the Worker:

   ```bash
   cd crates/ticker-worker && worker-build --release
   ```

2. Preview from `infra/`:

   ```bash
   bws run -- pulumi preview --stack prod
   ```

3. Apply:

   ```bash
   bws run -- pulumi up --stack prod
   ```

## Check

```bash
curl -sS -o /dev/null -w '%{http_code}\n' https://thameslink-ticker.mzworthington.co.uk/
# expect 401

bws run -- sh -c 'curl -sS -A pico-ticker/0.1 -H "Authorization: Bearer ${THAMESLINK_TICKER_API_KEY:-$TICKER_API_KEY}" "https://thameslink-ticker.mzworthington.co.uk/?force=1"'
# expect JSON TickerPayload with Cache-Control max-age=60
```

CI: `.github/workflows/deploy.yml` on `main` (needs repository secret `BWS_ACCESS_TOKEN` and Environment `pulumi-prod`).
