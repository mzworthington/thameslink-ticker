# Thameslink Ticker — Product Bet & Implementation Plan

| Field | Value |
|-------|-------|
| **Project** | `thameslink-ticker` |
| **Repo** | `github.com/mzworthington/thameslink-ticker` |
| **Endpoint** | `https://thameslink-ticker.mzworthington.co.uk` |
| **Kind** | Bet (personal calm-tech fixture + Rust craftsmanship exercise) |
| **Status** | Ready for Design (spec → TDD → XFN) |
| **Owner** | Matthew Z Worthington |
| **Stack** | Rust workspace (`ticker-protocol`, `ticker-worker`, `ticker-pico`) · Pulumi Cloudflare (`infra/`) · Bitwarden Secrets Manager (`bws`) |
| **Waykit** | Hexagonal core · TDD short loop · XFN matrix · Mermaid docs · conventional commits |

This document is the **plan**, not the codebase. It captures the product bet, bounded contexts, contracts, behavior catalog, XFN matrix, and phased skill routing. Production code lands only via red → green under `agent-tdd` / TDD Guard. Agent handshake: [AGENTS.md](./AGENTS.md); kit index: `~/.agents/AGENTS.md`.

---

## 1. Product bet

Aligned to `~/.agents/skills/agent-prd` and hypothesis-driven development. No HTTP verbs or class names in the belief itself.

### 1.1 Problem

Checking whether the morning Thameslink from Haywards Heath (`HHE`) to London Bridge (`LBG`) is disrupted—or whether the day needs a jacket—requires unlocking a phone in the hallway. That friction answers two binary doorway questions:

1. Is Thameslink disrupted enough to leave early, take an alternate, or work from home?
2. Does weather at HHE or LBG need rain kit or frost prep?

### 1.2 Belief

We believe that a **dark-by-default 64×32 doorway matrix** (lit only for meaningful train or weather exceptions during the weekday commute window) will give peripheral awareness without phone unlocks or notification noise—extending the calm-tech pattern of `monitor.mzworthington.co.uk`.

### 1.3 Leading indicator

| Field | Value |
|-------|-------|
| **Signal** | Weekday mornings where the panel lit for a real delay/cancel/rain/frost, and stayed dark when trains were within noise threshold and weather was clear |
| **Baseline** | Unknown — instrument with Workers Analytics Engine + 5-morning field log |
| **Success** | ≥ 4 of 5 field mornings match expected lit/dark judgments; no “nuisance light” from Southern services or &lt;5m delays |
| **Window** | One commute week after hallway mount |

### 1.4 Kill criteria

Stop or redesign if, before the window ends:

- Auth or upstream polling cannot stay reliable enough for a trusted doorway cue, **or**
- Delay/weather thresholds produce nuisance lighting more than twice in the field week, **or**
- Firmware/Wi-Fi/TLS cannot sustain stable dual-core render without flicker under normal hallway power.

### 1.5 Experiment

Cheapest path that can kill the belief:

1. Authenticated edge JSON API with commute-window gating and force flag for bench tests.
2. Bench fixture on Pico 2 W + HUB75 (no enclosure) proving dark-idle, severity borders, weather line, and button diagnostic.
3. Five weekday mornings of hallway observation with Analytics Engine samples.

### 1.6 Feature flag

| Field | Value |
|-------|-------|
| **Needed?** | n/a — single-user IoT fixture; commute gate + `?force=1` (still Bearer-auth) is the experiment control |
| **Name** | n/a |
| **Default** | n/a |

### 1.7 Design philosophy (“dark means good”)

- **Unlit by default:** Outside Mon–Fri `06:45–09:15` Europe/London, or when trains and weather are nominal, every pixel is `#000000` (smoked acrylic reads as dark glass).
- **Peripheral first:** Exception → coloured perimeter; mid-stride facts via `5×8` bitmap (max 10 chars/line).
- **Noise suppression:** Ignore delays &lt; 5 minutes; ignore non-Thameslink (`atocCode != "TL"`).

### 1.8 Out of scope

- PostHog / browser RUM (headless M2M API; use Cloudflare metrics + Analytics Engine).
- Scrolling news tickers, always-on clocks, permanent weather dashboards.
- SOAP/XML rail feeds; operators other than Thameslink for this fixture.
- Editable Mermaid/canvas UIs (not this product).

### 1.9 Deliverables (outcomes)

| # | Deliverable | Notes |
|---|-------------|-------|
| 1 | Rust workspace + Clippy/rustfmt gate | Shared `#![no_std]` protocol; Wasm worker; `embassy-rp` firmware |
| 2 | Pulumi + `bws` secrets | Custom hostname, Worker, Analytics Engine, encrypted secrets |
| 3 | Edge API | Bearer auth, RTT + Open-Meteo, typed payload |
| 4 | Pico firmware | Dual-core Wi-Fi/TLS + PIO HUB75; compile-time secrets via `bws run` |
| 5 | Hardware fixture | 64×32 matrix + smoked acrylic doorway mount |
| 6 | Blog article | *A Doorway Light That Only Turns On When Thameslink Is Broken* (~1.2–1.4k words) |

---

## 2. Architecture

Skills: `CODING_PHILOSOPHY` §1–3 · `lang-rust` · `profile-iac` · `framework-pulumi` · `profile-api`.

### 2.1 Bounded contexts

| Context | Owns | Does not own |
|---------|------|--------------|
| **Ticker domain** (`ticker-protocol`) | Display lines, severity, payload newtypes, pure classify/format rules | HTTP, Wi-Fi, PIO, secrets I/O |
| **Edge aggregation** (`ticker-worker`) | Auth gate, commute window, RTT/Open-Meteo adapters, Analytics Engine emit | Matrix rendering, Wi-Fi credentials |
| **Doorway device** (`ticker-pico`) | cyw43 + TLS poll, button wake, HUB75 scan, `DisplayState` | Upstream train/weather policy |
| **Platform** (`infra/`) | Worker script, domain route, secret bindings, Analytics dataset | Domain thresholds |

### 2.2 Hexagonal shape

```mermaid
flowchart TB
  subgraph driving [Driving adapters]
    HTTP["Worker fetch handler"]
    BTN["GP15 tactile button"]
    CORE0["Core 0 Wi-Fi / TLS poller"]
  end

  subgraph app [Application]
    AUTH["Authorize bearer"]
    WINDOW["Commute window gate"]
    AGG["Aggregate train + weather"]
    MAP["Map payload → DisplayState"]
  end

  subgraph domain [Domain — ticker-protocol]
    NT["DisplayLine / TrainSeverity / TickerPayload"]
    CLS["classify delay · format HH:MM · weather thresholds"]
  end

  subgraph driven [Driven adapters]
    RTT["Realtime Trains JSON"]
    OM["Open-Meteo forecast"]
    AE["Analytics Engine"]
    HUB75["PIO HUB75 + embedded-graphics"]
  end

  HTTP --> AUTH --> WINDOW --> AGG
  AGG --> CLS
  AGG --> RTT
  AGG --> OM
  AGG --> AE
  AGG --> NT
  CORE0 --> AUTH
  CORE0 --> MAP
  BTN --> MAP
  MAP --> NT
  MAP --> HUB75
```

**Rules (Rust profile):**

- Domain stays pure: no `worker::Fetch`, no `embassy-rp`, no `unsafe`.
- Invalid states unrepresentable: newtypes / smart constructors (`DisplayLine` ≤ 10 chars).
- Composition roots wire adapters (`ticker-worker` lib entry; `ticker-pico` `main`).
- Prefer `?` / `Result` / `.get()` over `.unwrap()` / indexing; workspace Clippy denies panic paths.
- Train/weather evaluation is unit-tested in the domain (or pure modules with faked ports)—not only behind live HTTP.

### 2.3 Proposed crate layout

```text
thameslink-ticker/
├── Cargo.toml                 # workspace + [workspace.lints]
├── .clippy.toml
├── rustfmt.toml
├── mise.toml                  # rustc / cargo / clippy / rustfmt once toolchain lands
├── crates/
│   ├── ticker-protocol/       # #![no_std] published language + pure evaluators
│   ├── ticker-worker/         # workers-rs → wasm32 cdylib
│   └── ticker-pico/           # embassy-rp → thumbv8m.main-none-eabihf
├── infra/                     # Pulumi TypeScript (@pulumi/cloudflare)
├── docs/                      # PRD extract, BOM, wiring, Gherkin, blog outline (as authored)
└── .github/workflows/         # fmt/clippy/test + deploy via bws
```

Do not treat the old full-source dump as canonical—implement under TDD.

### 2.4 Secrets model (`bws`, matching archlens)

Never commit secrets or `.env` with credentials. Hydrate via Bitwarden Secrets Manager.

| Secret | Consumer | Purpose |
|--------|----------|---------|
| `CLOUDFLARE_API_TOKEN` | Pulumi / CI | Provider auth |
| `PULUMI_ACCESS_TOKEN` | Pulumi / CI | State backend |
| `RTT_TOKEN` | Worker secrets | Realtime Trains NG Bearer token ([api-portal.rtt.io](https://api-portal.rtt.io/); legacy Basic `api.rtt.io` closed) |
| `THAMESLINK_TICKER_API_KEY` | Worker secret **and** pico `env!` at build | Bearer shared secret |
| `WIFI_SSID` / `WIFI_PASSWORD` | pico build env | Local Wi-Fi |

Account/zone/hostname: `infra/Pulumi.prod.yaml`. Local: `bws run -- <command>` or exported env. CI: repository secrets `CLOUDFLARE_API_TOKEN`, `PULUMI_ACCESS_TOKEN`, `THAMESLINK_TICKER_API_KEY`.

### 2.5 Observability

- Zone/Workers metrics: status codes (esp. `401`), CPU time, request volume.
- Analytics Engine binding `ANALYTICS` / dataset `thameslink_ticker_events`: blobs `[status, line1, weather_summary]`, doubles `[max_delay_mins]`, index e.g. `hhe-lbg`.
- **Skip PostHog** for this M2M surface (explicit product choice).
- Live CF diagnosis: `wk mcp cloudflare-ops --project` then restore `wk mcp default --project` (`agent-cloudflare-ops`).

Ensure AI Crawl Control / robots rules on the zone do not block the Pico’s minimal User-Agent on this hostname.

---

## 3. Wire contract

Skills: `agent-api-contract` · `profile-api`. Canonical contract: [`docs/openapi/ticker-api.yaml`](./docs/openapi/ticker-api.yaml) (**contract-first**). Host tests in `ticker-protocol` (`openapi_contract`) deserialize every success example and lock `TrainSeverity` / `DisplayLine` constraints to shared wire constants. Operator docs: [`docs/README.md`](./docs/README.md).

### 3.1 Endpoint

- `GET https://thameslink-ticker.mzworthington.co.uk/`
- Header: `Authorization: Bearer <THAMESLINK_TICKER_API_KEY>` (constant-time compare; reject before upstream I/O).
- Query: `?force=1` bypasses commute window for bench; still requires valid Bearer.
- Success: `200` + `Cache-Control: public, max-age=60` + JSON body.
- Auth failure: `401` + `WWW-Authenticate: Bearer`.

### 3.2 Payload shape

```json
{
  "active": true,
  "train": {
    "status": "minor",
    "line1": "07:42 +12m",
    "line2": "NEXT 07:54"
  },
  "weather": {
    "alert": true,
    "summary": "RAIN 17:00"
  }
}
```

| Field | Rules |
|-------|-------|
| `train.status` | `inactive` \| `ok` \| `minor` \| `disrupted` (serde lowercase) |
| `line1` / `line2` / `summary` | ≤ 10 ASCII chars (matrix `FONT_5X8` inside 2px border) |
| Severity | cancel or delay ≥15m → `disrupted`; 5–14m → `minor`; else `ok` among next 4 `TL` services |
| Weather | rain if hour in 07–20 and prob ≥50% and precip ≥0.4mm at HHE or LBG; frost if morning (06–10) temp ≤2°C |
| Upstream failure | Prefer degraded payload (`FEED ERROR` / clear weather) over panicking |

### 3.3 Visual mapping (64×32)

| Condition | Border | Top (`y≈2..17`) | Bottom (`y≈21..29`) |
|-----------|--------|-----------------|---------------------|
| inactive / ok & no weather | none | blank | blank |
| ok & weather | none | blank | weather summary (blue `#1E90FF`) |
| minor | 1px amber `#FF8C00` | delay + next | weather if any |
| disrupted | 2px crimson `#DC143C` | cancel/delay + next | weather if any |
| button diagnostic (2s) | 1px green or blue | `ALL CLEAR` / auth-net error | `HHE->LBG` |

Physical: 64×32 @ 4mm pitch ≈ 255×127mm; diffuser 2.6mm smoked acrylic flush (zero air gap).

---

## 4. Behavior catalog & XFN

SOP: `~/.agents/SOPs/behavior-catalog-and-xfn.md`. Tests are the source of truth; this section is the Design inventory before coding.

### 4.1 Domain glossary

| Term | Meaning |
|------|---------|
| Commute window | Mon–Fri 06:45–09:15 Europe/London |
| Noise delay | Delay &lt; 5 minutes — not an alert |
| Minor | Thameslink delay 5–14 minutes |
| Disrupted | Cancelled or delay ≥ 15 minutes |
| Dark means good | Blank matrix when no actionable exception |

### 4.2 Acceptance scenarios (Gherkin sketches → `agent-spec`)

```gherkin
Feature: Dark means good
  Scenario: Nominal commute stays dark
    Given it is a weekday inside the commute window
    And the next Thameslink services are within 4 minutes of schedule
    And weather has no rain or frost alert
    When the doorway renders the payload
    Then all pixels remain black

Feature: Train exceptions
  Scenario: Minor delay shows amber and next healthy TL
    Given a TL service delayed by 12 minutes
    And a later TL service on time
    When the edge aggregates departures
    Then status is minor and lines show booked+delay and NEXT hh:mm

  Scenario: Southern disruption is ignored
    Given only a Southern service is heavily delayed
    When the edge aggregates departures
    Then train status remains ok

Feature: Auth boundary
  Scenario: Missing bearer never touches upstream
    Given no Authorization header
    When GET /
    Then the response is 401
    And Realtime Trains is not called

Feature: Device diagnostic
  Scenario: Button proves path health
    Given the fixture is powered
    When the tactile button is pressed
    Then a 2-second diagnostic flash shows ALL CLEAR or AUTH/NET
    And the display returns to the prior dark/alert state
```

### 4.3 Functional catalog impact (greenfield)

| Case | Action | Owner crate |
|------|--------|-------------|
| `DisplayLine` truncates at 10 without panic | **add** | `ticker-protocol` |
| Classify cancel / ≥15 / 5–14 / &lt;5 | **add** | `ticker-protocol` (or pure worker module until moved) |
| Filter non-`TL` and take next 4 | **add** | domain |
| Format `HHMM` → `HH:MM` | **add** | domain |
| Weather rain/frost windows | **add** | domain |
| Commute window UK | **add** | worker pure fn |
| Bearer reject / accept | **add** | worker + security XFN |
| `?force=1` vs window | **add** | worker |
| `DisplayState::from_payload` blank vs alert | **add** | pico render (std test or protocol helper) |
| Inactive payload outside window | **add** | worker |

### 4.4 XFN matrix

| Quality | Apply / skip | Rationale | Threshold / suite idea |
|---------|--------------|-----------|------------------------|
| Browser E2E | **skip** | No browser UI | n/a |
| Accessibility | **skip** | No interactive web UI; matrix is glanceable hardware | n/a |
| Security | **apply** | Public hostname + shared Bearer; must deny before upstream | Missing/wrong/truncated token → 401; no RTT call on deny; constant-time compare covered by review + tests |
| Load / performance | **apply (light)** | Protect RTT quota and Worker CPU | Auth fail cheap; success path caches 60s; document p95 CPU budget (&lt;~2ms target) via CF metrics, not k6 against production RTT |
| Hardware / field | **apply** | Product bet window | 5 weekday mornings log + Analytics samples |
| Firmware integration | **apply** | Dual-core + TLS | Bench: blank idle, alert frames, button diagnostic with `probe-rs` / defmt |

Security apply is the light-XFN floor for this trust boundary.

---

## 5. Hardware appendix

Pimoroni Interstate 75 W (PIM727) is out of stock; use existing Pico 2 W + matrix IDC ribbon.

### 5.1 BOM (indicative)

| Component | Product / SKU | Qty | Notes |
|-----------|---------------|-----|-------|
| LED matrix | Adafruit 64×32 RGB, 4mm (ADA2278) | 1 | Includes IDC + spade harness |
| MCU | Raspberry Pi Pico 2 W (RP2350) | 1 | Owned |
| PSU | Official Pi 15W USB-C UK (5.1V 3A) | 1 | Sparse pixels ≪ max white draw |
| USB-C → barrel | Adafruit ADA6030 (5V) | 1 | |
| DC screw terminal | 2.1mm jack → screw | 1 | Matrix + Pico VSYS |
| Diffuser | Adafruit black acrylic 2.6mm | 1 | Flush mount |
| Wiring / button | F–F jumpers + 6mm tactile | 1 | Button → GP15 |
| Debug (optional) | Pi Debug Probe / debugprobe | 1 | SWD + defmt |

Power: single 5V rail to matrix harness and Pico **VSYS** (not 3V3).

### 5.2 HUB75 pinout (Pico 2 W)

Looking into the 16-pin IDC (key left, pin 1 top-left):

| HUB75 | Signal | GPIO | Function |
|-------|--------|------|----------|
| 1 | R1 | GP2 | Upper red |
| 2 | G1 | GP3 | Upper green |
| 3 | B1 | GP4 | Upper blue |
| 4 | GND | GND | |
| 5 | R2 | GP5 | Lower red |
| 6 | G2 | GP8 | Lower green |
| 7 | B2 | GP9 | Lower blue |
| 8 | E | N/C | Unused on 1/16 scan 64×32 |
| 9 | A | GP10 | Row addr 0 |
| 10 | B | GP16 | Row addr 1 |
| 11 | C | GP18 | Row addr 2 |
| 12 | D | GP20 | Row addr 3 |
| 13 | CLK | GP11 | Shift clock |
| 14 | LAT | GP12 | Latch |
| 15 | OE | GP13 | Output enable (active low) |
| 16 | GND | GND | |
| — | BTN | GP15 | Tactile to GND |

### 5.3 Firmware responsibilities

| Core | Role |
|------|------|
| **0** | cyw43 Wi-Fi, DHCP, HTTPS (`reqwless` + `embedded-tls`), Bearer header from `env!("THAMESLINK_TICKER_API_KEY")`, `serde_json_core` decode, button interrupt → publish `DisplayState` on `embassy_sync::watch::Watch` |
| **1** | PIO HUB75 BCM scan + `render_state` so TLS never starves the matrix |

Flash/build only under `bws run` so Wi-Fi and API key are compile-time env, never committed.

---

## 6. Lifecycle routing

Skill: `agent-orchestrator`. Handovers: `.waykit/handover/` (gitignored). Do not bulk-load SOPs; use kit-knowledge / load one skill per phase.

```mermaid
flowchart LR
  grill["Grill if unsettled"] --> prd["PRD / this bet"]
  prd --> stories["user-stories"]
  stories --> spec["spec Gherkin"]
  spec --> tdd["tdd gear 1+2"]
  tdd --> xfn["xfn green"]
  xfn --> audit["security + arch-drift"]
  audit --> release["release + docs/blog"]
```

| Phase | Skill(s) | Definition of done |
|-------|----------|--------------------|
| Settling trade-offs | `agent-grilling` | Open decisions closed by human |
| Bet card | `agent-prd` (this doc §1) | Belief, indicator, kill, experiment agreed |
| Backlog | `agent-user-stories` | INVEST stories in Linear (optional for solo; still useful slices) |
| Spec | `agent-spec` | Gherkin + glossary in `docs/spec/` |
| Domain / worker TDD | `agent-tdd` + `lang-rust` | One failing test → smallest green; protocol then worker; Clippy clean |
| IaC | `profile-iac` + `framework-pulumi` | Hostname live; secrets from `bws`; Analytics bound |
| Device adapters | `agent-tdd` / `agent-adapter` if large | Dual-core poll + render; secrets via `bws run` |
| XFN | `agent-xfn` | Security suites green; load/skip recorded; field plan ready |
| Audit | `agent-security` + `agent-arch-drift` | Auth boundary + inward deps |
| Docs / blog | `agent-docs` + `agent-copy` | README, wiring, blog draft |
| Ship | `agent-release` + `agent-pre-commit` | CI green; conventional commits |
| Live CF issues | `agent-cloudflare-ops` / `agent-debug` | Not the feature lifecycle |

**Verification gate** (also in [AGENTS.md](./AGENTS.md)):

```bash
cargo fmt --check
cargo clippy -p ticker-protocol -p ticker-worker --all-targets -- -D warnings
cargo clippy -p ticker-pico --target thumbv8m.main-none-eabihf -- -D warnings
cargo test -p ticker-protocol -p ticker-worker
```

Suggested CI path filter: protocol + worker + infra → fmt/clippy/test → `worker-build --release` → `pulumi up` with secrets from `bws`. Pico target may be a separate job or local-only until CI runners gain the embedded toolchain.

---

## 7. Implementation slices (order)

Execute as **vertical slices** with TDD Guard on—never paste a full crate from a plan.

| Order | Slice | First failing tests (examples) | Production touch |
|------:|-------|--------------------------------|------------------|
| 1 | Workspace lints + empty crates | `cargo clippy` workspace compiles with `[lints]` | Root `Cargo.toml`, `.clippy.toml`, `rustfmt.toml` |
| 2 | `DisplayLine` + payload types | Truncation / serde round-trip | `ticker-protocol` |
| 3 | Severity + delay + TL filter | Southern ignored; +12m minor + NEXT | pure evaluators |
| 4 | Weather windows | Rain hour / frost / dry | pure evaluators |
| 5 | Commute window + force | Weekend/outside → inactive | worker pure + handler |
| 6 | Bearer auth | 401 without upstream | worker adapter |
| 7 | RTT + Open-Meteo adapters | Fixture JSON → expected payload | thin fetch adapters |
| 8 | Analytics emit | Non-blocking write on poll paths | AE binding |
| 9 | Pulumi domain + secrets | Preview/up with `bws run` | `infra/` |
| 10 | HUB75 blank + border render | `DisplayState` → expected pixels (mock `DrawTarget`) | pico render |
| 11 | Wi-Fi TLS poll + button | Bench against `?force=1` | pico core 0 |
| 12 | Enclosure + field week + blog | Field log vs kill criteria | hardware / `agent-copy` |

Estimates from the prior draft (~75–90 min for early slices, field week for validation) are **indicative only**; catalog completeness beats calendar guesses.

---

## 8. Open decisions (grill if needed)

| Topic | Tentative | Needs human if… |
|-------|-----------|------------------|
| Move all evaluators into `ticker-protocol` vs worker-local pure mods | Prefer protocol for shared severity/format; keep RTT DTO mapping in worker ACL | Firmware needs same classify without `std` |
| CI builds `ticker-pico` | Local/`probe-rs` first | You want gated embedded CI |
| Token rotation | Single shared Bearer; rotate via `bws` + redeploy/reflash | Multi-device fleet appears |
| Blog timing | After field week confirms or kills bet | You want draft earlier |

---

## 9. Next actions

1. Confirm §1 bet (indicator + kill) — or run `agent-grilling` on §8.
2. `agent-spec`: promote §4.2 into `docs/spec/` Gherkin.
3. Optional: `agent-user-stories` → Linear slices matching §7.
4. `agent-tdd` + `lang-rust`: start at slice 1–2 (failing `DisplayLine` test first).
5. Persist durable facts (glossary, hostname, “no PostHog”) via memory MCP — never secrets.

---

## References

- Handshake: [AGENTS.md](./AGENTS.md)
- Kit: `~/.agents/AGENTS.md`, `CODING_PHILOSOPHY.md`
- Profiles: `lang-rust`, `lang-rust-review`, `profile-iac`, `framework-pulumi`, `profile-api`, `profile-pipeline`
- Roles: `agent-orchestrator`, `agent-prd`, `agent-spec`, `agent-tdd`, `agent-xfn`, `agent-security`, `agent-arch-drift`, `agent-cloudflare-ops`, `agent-docs`, `agent-copy`, `agent-release`
- Calm-tech sibling: GPIO build monitor (`monitor.mzworthington.co.uk`)
