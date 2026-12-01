# thameslink-ticker

A dark-by-default doorway matrix for the Haywards Heath → London Bridge Thameslink commute. The panel stays black when trains and weather are fine, and lights only for real delays, cancellations, rain, or frost.

## Docs

Start at [`docs/README.md`](./docs/README.md):

- Tutorial: verify fmt, Clippy, and tests
- How-to: hydrate secrets with `bws`
- Reference: edge API and environment names
- Explanation: C4 architecture, poll sequence, dark-means-good flow

Wire contract (source of truth): [`docs/openapi/ticker-api.yaml`](./docs/openapi/ticker-api.yaml). Product bet: [`PLAN.md`](./PLAN.md).

## Workspace

| Crate | Role |
| --- | --- |
| `ticker-protocol` | `#![no_std]` payload types and pure evaluators |
| `ticker-worker` | Cloudflare Worker (Wasm) edge aggregator |
| `ticker-pico` | Pico 2 W firmware (embassy) |

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-targets
```

## License

See [LICENSE](./LICENSE). Contributing: [CONTRIBUTING.md](./CONTRIBUTING.md). Security: [SECURITY.md](./SECURITY.md).
