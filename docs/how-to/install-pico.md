# Install Thameslink Ticker on Pico 2 W

Flash the latest `ticker-pico` GitHub Release `.uf2` to a Raspberry Pi Pico 2 W (RP2350) over USB from your macOS or Linux host.

> [!NOTE]
> `crates/ticker-pico` is currently a host-compilable library stub without an `embassy-rp` `main.rs` binary yet. The one-line installer requires a published `ticker-pico-*.uf2` asset from the `release-pico` job in [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml).

## Prerequisites

- Raspberry Pi Pico 2 W (RP2350) connected over USB
- `curl` and `python3` on your host machine
- Optional: `picotool` (otherwise hold **BOOTSEL** while plugging in USB so `RP2350` mounts)
- Values for `WIFI_SSID`, `WIFI_PASSWORD`, and `THAMESLINK_TICKER_API_KEY` (via `bws`, shell env, or interactive prompt)

## One-line install

Run on your host machine:

```bash
curl -fsSL https://raw.githubusercontent.com/mzworthington/thameslink-ticker/main/bin/install-pico | bash
```

Or hydrate credentials from Bitwarden Secrets Manager (`bws`):

```bash
bws run -- bash -c 'curl -fsSL https://raw.githubusercontent.com/mzworthington/thameslink-ticker/main/bin/install-pico | bash'
```

## Optional overrides

| Variable | Purpose |
| --- | --- |
| `GITHUB_REPO` | Override `mzworthington/thameslink-ticker` |
| `GITHUB_TOKEN` | Authenticate GitHub API requests |
| `UF2_PATH` | Flash a local `.uf2` file instead of downloading a Release |
| `BOOTSEL_WAIT_SECONDS` | Seconds to wait for the `RP2350` USB volume (default `30`) |
