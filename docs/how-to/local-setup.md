# Set up a local development environment

Install the host toolchain so you can format, lint, and test the Rust workspace. Add the optional tools only for the slice you are working on (Worker Wasm, Pulumi, Pico firmware, or secrets).

## Prerequisites

- Git
- [mise](https://mise.jdx.dev/) (pins live in root `mise.toml`)
- Network once, so mise and Cargo can fetch

Optional after the core install:

| Task | Command |
| --- | --- |
| Flash Pico 2 W over USB | `picotool` or `probe-rs` (or copy `.uf2` to `RP2350` in BOOTSEL mode) |
| Re-add RP2350 target manually | `mise run install-pico-target` |

## Steps

1. Clone and enter the repository:

   ```bash
   git clone https://github.com/mzworthington/thameslink-ticker.git
   cd thameslink-ticker
   ```

2. Trust and install the pinned toolchain (Rust 1.100.1 with clippy/rustfmt + `wasm32-unknown-unknown` + `thumbv8m.main-none-eabihf`, Node, pnpm, Pulumi, `bws`, `worker-build`):

   ```bash
   mise trust
   mise install
   ```

3. Fetch crates and confirm the host workspace builds:

   ```bash
   cargo fetch
   cargo check --workspace --all-targets
   ```

4. (Optional) Build or run the Worker locally. Wrangler reads secrets from `.dev.vars`, not from shell env alone. See [Run the Worker locally](./run-worker-locally.md) for `.dev.vars` mapping and `curl` checks:

   ```bash
   mise run worker-build
   mise run worker-dev   # writes crates/ticker-worker/.dev.vars from THAMESLINK_TICKER_API_KEY and RAILDATA_CONSUMER_KEY
   ```

5. (Optional) Install and check infra when you touch Pulumi:

   ```bash
   mise run install
   mise run infra-test
   mise run infra-typecheck
   ```

6. (Optional) Install Waykit git hooks on a checkout you administer:

   ```bash
   wk init --hook
   ```

## Check

```bash
mise run verify
```

Full walkthrough: [Verify the Rust workspace](../tutorials/verify-the-workspace.md).

Deploy path after a local Wasm build: [Deploy the edge Worker](./deploy-edge.md). Env names only: [Environment variables](../reference/environment.md).
