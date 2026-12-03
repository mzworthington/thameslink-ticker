# Deploy the edge Worker

Publish the Wasm Worker and custom hostname with Pulumi.

## Prerequisites

- Wasm build outputs under `crates/ticker-worker/build/` (`worker-build --release`)
- Env (or GitHub Actions secrets): `CLOUDFLARE_API_TOKEN`, `PULUMI_ACCESS_TOKEN`, `THAMESLINK_TICKER_API_KEY`, `RAILDATA_CONSUMER_KEY`
- Account/zone/hostname live in `infra/Pulumi.prod.yaml` (not secrets)
- Analytics Engine enabled once in the Cloudflare Dashboard for the account (`ANALYTICS` → `thameslink_ticker_events` Pulumi Worker binding)

## Steps

1. Build the Worker:

   ```bash
   cd crates/ticker-worker && worker-build --release
   ```

2. Preview from `infra/` (with the three env vars set, or via `bws run --` locally):

   ```bash
   pulumi preview --stack prod
   ```

3. Apply:

   ```bash
   pulumi up --stack prod
   ```

## Check

```bash
curl -sS -o /dev/null -w '%{http_code}\n' https://thameslink-ticker.mzworthington.co.uk/
# expect 401

curl -sS -A pico-ticker/0.1 -H "Authorization: Bearer ${THAMESLINK_TICKER_API_KEY}" \
  "https://thameslink-ticker.mzworthington.co.uk/"
# expect JSON TickerPayload with Cache-Control max-age=60
```

CI: `.github/workflows/ci.yml` (`deploy-edge` job) on `main` (Environment `pulumi-prod`; repository secrets `CLOUDFLARE_API_TOKEN`, `PULUMI_ACCESS_TOKEN`, `THAMESLINK_TICKER_API_KEY`, `RAILDATA_CONSUMER_KEY`).
