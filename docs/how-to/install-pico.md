# Install Thameslink Ticker on Pico 2 W

Flash the latest `ticker-pico` GitHub Release `.uf2` to a Raspberry Pi Pico 2 W (RP2350) over USB from your macOS or Linux host.

> [!NOTE]
> [`crates/ticker-pico/src/main.rs`](../../crates/ticker-pico/src/main.rs) currently reads `WIFI_SSID`, `WIFI_PASSWORD`, and `THAMESLINK_TICKER_API_KEY` at **compile time** via `option_env!`. The prebuilt `ticker-pico-*.uf2` asset from the `release-pico` job in [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) is built without those secrets, so until runtime provisioning is added, build a local `.uf2` with your credentials and pass `UF2_PATH` to `bin/install-pico`.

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

## Build and flash from source

To bake `WIFI_SSID`, `WIFI_PASSWORD`, and `THAMESLINK_TICKER_API_KEY` into the firmware today:

```bash
bws run -- cargo build -p ticker-pico --release --target thumbv8m.main-none-eabihf
picotool uf2 convert --family rp2350-arm-s target/thumbv8m.main-none-eabihf/release/ticker-pico -t elf /tmp/ticker-pico.uf2
UF2_PATH=/tmp/ticker-pico.uf2 bws run -- ./bin/install-pico
```

Or flash directly via Cargo (`picotool load -u -v -x -t elf` in `.cargo/config.toml`):

```bash
bws run -- cargo run -p ticker-pico --bin ticker-pico --release --target thumbv8m.main-none-eabihf
```

## Debug logs over USB

`ticker-pico` streams `embassy-usb-logger` logs over USB CDC-ACM after a 2-second boot delay:

```bash
ls /dev/cu.usbmodem*
screen /dev/cu.usbmodem* 115200
```

*(Exit `screen` with `Ctrl-A`, then `K`, then `Y`.)*

## Bench debugging: always-on display

By default, the matrix stays black when trains and weather are normal. To keep the panel lit on the bench when no alerts are active (showing `HH:MM OK`, `BENCH DBG`, and the live weather icon + temperature with a 1px amber border, while still showing real alerts when active), build with `--features always-display`:

```bash
bws run -- cargo run -p ticker-pico --bin ticker-pico --release --features always-display --target thumbv8m.main-none-eabihf
```

You can also press the `GP15` diagnostic button at any time (in either mode) to flash `ALL CLEAR` or `AUTH/NET` for 2 seconds.
