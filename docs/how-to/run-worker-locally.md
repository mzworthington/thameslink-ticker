# Run the Worker locally

Serve the edge Worker on `http://localhost:8787` with Wrangler. Shell env alone is **not** a Worker binding—Wrangler injects local secrets from `.dev.vars`.

## Prerequisites

- `mise install` (see [local setup](./local-setup.md))
- `THAMESLINK_TICKER_API_KEY` and `RAILDATA_CONSUMER_KEY` in the shell (`set-secrets`, `bws run -- …`, or export)
- `wrangler` on `PATH`

## Steps

1. From the repository root, map the env vars into the gitignored binding file and start Wrangler:

   ```bash
   mise run worker-dev
   ```

   Equivalent by hand:

   ```bash
   printf 'THAMESLINK_TICKER_API_KEY=%s\nRAILDATA_CONSUMER_KEY=%s\n' \
     "$THAMESLINK_TICKER_API_KEY" "$RAILDATA_CONSUMER_KEY" > crates/ticker-worker/.dev.vars
   cd crates/ticker-worker && wrangler dev
   ```

2. Confirm the bindings list includes `env.THAMESLINK_TICKER_API_KEY`, `env.RAILDATA_CONSUMER_KEY` and `ANALYTICS`.

## Check

```bash
# 1. Unauthenticated request is rejected before any upstream call (expect 401)
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8787/

# 2. Authenticated poll (active during Mon–Fri 06:45–09:15 UK, otherwise inactive)
curl -sS -A pico-ticker/0.1 \
  -H "Authorization: Bearer ${THAMESLINK_TICKER_API_KEY}" \
  http://127.0.0.1:8787/

# 3. Force-poll outside the commute window (fetches live RDM departures)
curl -sS -A pico-ticker/0.1 \
  -H "Authorization: Bearer ${THAMESLINK_TICKER_API_KEY}" \
  'http://127.0.0.1:8787/?force=1'

# 4. Verify the upstream RDM LDBWS departure board directly
curl -sS -A thameslink-ticker/0.1 \
  -H "x-apikey: ${RAILDATA_CONSUMER_KEY}" \
  'https://api1.raildata.org.uk/1010-live-departure-board-dep1_2/LDBWS/api/20220120/GetDepartureBoard/HHE?numRows=10&filterCrs=LBG&filterType=to'
```

Production deploy still sets the same binding name via Pulumi (`infra/index.ts`). Do not commit `.dev.vars`.
