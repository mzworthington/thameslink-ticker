# Agent Handshake

Standards and lifecycle agents live in `~/.agents` ([Waykit](https://github.com/mzworthington/waykit)).

Start from `~/.agents/AGENTS.md` (thin index). **Do not** bulk-read philosophy, SOPs, or skills up front.

Classify the job first: `wk job suggest "<symptom>"` (or `docs/today-jobs.md`). Default to debug.

| Situation | Load |
|-----------|------|
| Any task | `~/.agents/AGENTS.md` invariants + phase table |
| Job vs feature / debug | `wk job suggest` · `docs/today-jobs.md` |
| Architecture / new structure | `CODING_PHILOSOPHY.md` (or kit-knowledge `get_philosophy_section`) |
| Feature lifecycle | `skills/agent-orchestrator` |
| Bug / CI / live symptom | `skills/agent-debug` (+ hypothesis-driven-debug SOP) |
| Product bet / PRD / flags | `skills/agent-prd` (+ hypothesis-driven-development SOP) |
| Cloudflare Web Analytics / RUM / beacon | `skills/agent-cloudflare-ops` (`wk mcp cloudflare-ops --project`) |
| Warp / PostHog / agent tokens | `wk mcp warp`; `skills/agent-posthog` (`wk mcp posthog`); `SOPs/coding-agent-observability` |
| Signals → Linear | `SOPs/quality-loops.md`; PostHog / Sonar intake SOPs |
| Crime-scene report | `SOPs/complexity-hotspots.md` §8 |
| Prompt / MCP tool / routing change | `docs/edd.md` + EDD SOP (`wk eval run\|ci`) |
| Which model / host slug | `SOPs/model-routing.md` (`wk model resolve`) |
| Subagent vs skill | `get_sop` `subagent-launch` (`wk agents status`) |
| Landing copy / docs narrative | `skills/agent-copy` (+ `agent-ui` / `agent-docs` as needed) |
| Commit / Linear ticket | `SOPs/conventional-commits.md` + `SOPs/linear-ticket-workflow.md` |
| SOP / handover lookup | kit-knowledge MCP when installed |
| Durable project facts | memory MCP (glossary, SLOs, prefs - never secrets) |
| Linear backlog / user stories | `skills/agent-user-stories` |

For **bugs / failed jobs / live symptoms**, use `agent-debug`. Do not open the full feature lifecycle unless RCA needs a new capability.

For non-trivial **feature** work: inventory tests (functional + XFN), complete an XFN apply/skip matrix, then orchestrator routing (grill if unsettled → spec → TDD → XFN → audit → release). Host TDD hooks: `wk tdd-guard install`. On COMPLETE restore MCP: `wk mcp restore --project`.

Phase handovers: `.waykit/handover/` (or `~/.agents/handover/thameslink-ticker/`).

## thameslink-ticker notes

- Stack is **Rust** / Cargo. Load `skills/lang-rust` for idioms and hexagonal layout; `lang-rust-review` for crate/diff reviews; `lang-rust-port` when rewriting other languages into Rust.
- Prefer vertical slices and ports-and-adapters; composition root wires adapters.
- Handshake / kit bootstrap: `wk align .`. Community files: `wk doctor .`.

## Toolchain

Pinned in `mise.toml` (`mise install`): rustc/cargo with clippy + rustfmt + `wasm32-unknown-unknown`, Node/pnpm, Pulumi, `bws`, and `worker-build`. Pico target: `mise run install-pico-target`.

MCP: kit `default` in `.cursor/mcp.json`. Do not stack vendor profiles onto that file; use `wk mcp <profile> --project`, then `wk mcp restore --project`.

Before handover: `mise run verify` (or `cargo fmt --check && cargo clippy --workspace --all-targets --all-features -- -D warnings && cargo test --workspace --all-targets && cargo clippy -p ticker-worker --target wasm32-unknown-unknown -- -D warnings && cargo check -p ticker-pico --target thumbv8m.main-none-eabihf`).
