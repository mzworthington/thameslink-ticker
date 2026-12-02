# Set up a local development environment

Install the host toolchain so you can format, lint, and test the Rust workspace. Add the optional tools only for the slice you are working on (Worker Wasm, Pulumi, Pico firmware, or secrets).

## Prerequisites

- Git
- [mise](https://mise.jdx.dev/) (pins live in root `mise.toml`)
- Network once, so mise and Cargo can fetch

Optional after the core install:

| Task | Command |
| --- | --- |
| Pico firmware target | `mise run install-pico-target` (`probe-rs` when flashing) |
| Hydrated secrets | `bws` (installed by `mise install`); see [Hydrate secrets with Bitwarden](./hydrate-secrets.md) |

## Steps

1. Clone and enter the repository:

   ```bash
   git clone https://github.com/mzworthington/thameslink-ticker.git
   cd thameslink-ticker
   ```

2. Trust and install the pinned toolchain (Rust 1.100.1 with clippy/rustfmt + `wasm32-unknown-unknown`, Node, pnpm, Pulumi, `bws`, `worker-build`):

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

7. (Optional) Request or generate credentials before live adapters or deploy—see [Obtain third-party API credentials](./obtain-third-party-keys.md). Hydrate with Bitwarden only when a command needs them—never write values into the tree ([Hydrate secrets with Bitwarden](./hydrate-secrets.md)).

## Check

```bash
mise run verify
```

Full walkthrough: [Verify the Rust workspace](../tutorials/verify-the-workspace.md).

Deploy path after a local Wasm build: [Deploy the edge Worker](./deploy-edge.md). Env names only: [Environment variables](../reference/environment.md).
