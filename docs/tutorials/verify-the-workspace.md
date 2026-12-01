# Verify the Rust workspace

Follow this once after cloning so you know fmt, Clippy, and the behavior catalog run on your machine.

## Prerequisites

- Local toolchain from [Set up a local development environment](../how-to/local-setup.md) (`mise install`)
- Network only if Cargo must fetch crates

## Steps

1. From the repository root, run the verify task (fmt, Clippy, tests):

   ```bash
   mise run verify
   ```

   Or the same commands CI uses:

   ```bash
   cargo fmt --check
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   cargo test --workspace --all-targets
   ```

## Check

You should see `openapi_contract` tests pass under `ticker-protocol`. Those tests load `docs/openapi/ticker-api.yaml` and deserialize every success example into the shared payload type.
