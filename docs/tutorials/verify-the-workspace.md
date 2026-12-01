# Verify the Rust workspace

Follow this once after cloning so you know fmt, Clippy, and the behavior catalog run on your machine.

## Prerequisites

- Rust stable with `rustfmt` and `clippy` (see root `mise.toml` when present, otherwise rustup)
- Network only if Cargo must fetch crates

## Steps

1. From the repository root, check formatting:

   ```bash
   cargo fmt --check
   ```

2. Deny Clippy warnings on host workspace targets:

   ```bash
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   ```

3. Run the catalog, including the OpenAPI contract tests:

   ```bash
   cargo test --workspace --all-targets
   ```

## Check

You should see `openapi_contract` tests pass under `ticker-protocol`. Those tests load `docs/openapi/ticker-api.yaml` and deserialize every success example into the shared payload type.
