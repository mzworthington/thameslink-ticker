<p align="left">
  <img src="./docs/assets/logo.svg" alt="thameslink-ticker logo" width="64" height="64" />
</p>

# thameslink-ticker

[![CI](https://img.shields.io/github/actions/workflow/status/mzworthington/thameslink-ticker/ci.yml?branch=main&style=for-the-badge&logo=github-actions&label=CI)](https://github.com/mzworthington/thameslink-ticker/actions/workflows/ci.yml)
[![CodeQL](https://img.shields.io/github/actions/workflow/status/mzworthington/thameslink-ticker/codeql.yml?branch=main&style=for-the-badge&logo=github&label=CodeQL)](https://github.com/mzworthington/thameslink-ticker/actions/workflows/codeql.yml)

A dark-by-default doorway matrix for the Haywards Heath → London Bridge Thameslink commute. The panel stays black when trains and weather are fine, and lights only for real delays, cancellations, rain, or frost.

## Docs

Start at [`docs/README.md`](./docs/README.md):

- Tutorial: verify fmt, Clippy, and tests
- How-to: [local setup](./docs/how-to/local-setup.md), hydrate secrets with `bws`, deploy the edge Worker
- Reference: edge API and environment names
- Explanation: C4 architecture, poll sequence, dark-means-good flow

Wire contract (source of truth): [`docs/openapi/ticker-api.yaml`](./docs/openapi/ticker-api.yaml). Product bet: [`PLAN.md`](./PLAN.md).

## Workspace

| Crate | Role |
| --- | --- |
| `ticker-protocol` | `#![no_std]` payload types and pure evaluators |
| `ticker-worker` | Cloudflare Worker (Wasm) edge aggregator |
| `ticker-pico` | Pico 2 W firmware (embassy) |

Toolchain: `mise install` (see [`docs/how-to/local-setup.md`](./docs/how-to/local-setup.md)).

```bash
mise run verify
```

## License

See [LICENSE](./LICENSE). Contributing: [CONTRIBUTING.md](./CONTRIBUTING.md). Security: [SECURITY.md](./SECURITY.md).
