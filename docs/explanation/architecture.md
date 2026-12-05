# System architecture

Hexagonal Rust workspace: pure protocol types, a Cloudflare Worker edge, and a Pico 2 W doorway fixture. Secrets stay in Bitwarden; the published language at the edge is OpenAPI.

## C4 context

Who talks to the system, and which external systems it depends on.

```mermaid
C4Context
  title Thameslink Ticker — system context
  Person(commuter, "Hallway commuter", "Glances at the doorway matrix before leaving")
  Person(operator, "Fixture operator", "Deploys Worker, hydrates secrets, mounts hardware")
  System(ticker, "Thameslink Ticker", "Dark-by-default doorway cue for HHE→LBG Thameslink and weather")
  System_Ext(rdm, "Rail Data Marketplace", "LDBWS departure board JSON for HHE→LBG")
  System_Ext(meteo, "Open-Meteo", "Hourly forecast near HHE and LBG")
  System_Ext(bws, "Bitwarden Secrets Manager", "Hydrates API keys and Wi-Fi credentials")
  System_Ext(cf, "Cloudflare", "Workers, custom hostname, optional Analytics Engine")

  Rel(commuter, ticker, "Sees lit or dark matrix")
  Rel(operator, ticker, "Deploys and diagnoses")
  Rel(operator, bws, "Stores and injects secrets")
  Rel(ticker, rdm, "Reads TL departures", "HTTPS")
  Rel(ticker, meteo, "Reads rain and frost cues", "HTTPS")
  Rel(ticker, cf, "Runs on Workers + DNS")
  Rel(ticker, bws, "Consumes hydrated env at build/deploy")
```

## C4 container

Major deployable pieces inside the system boundary.

```mermaid
C4Container
  title Thameslink Ticker — containers
  Person(commuter, "Hallway commuter")
  Container(pico, "ticker-pico", "Rust / embassy-rp", "Wi-Fi poller, button diagnostic, HUB75 render")
  Container(worker, "ticker-worker", "Rust / workers-rs Wasm", "Bearer auth, aggregate live payload, /api docs")
  Container(protocol, "ticker-protocol", "Rust #![no_std]", "DisplayLine, severity, pure train/weather rules")
  Container(infra, "infra", "Pulumi TypeScript", "Worker script, hostname, secret bindings")
  Container_Ext(rdm, "Rail Data Marketplace")
  Container_Ext(meteo, "Open-Meteo")
  Container_Ext(bws, "Bitwarden SM")

  Rel(commuter, pico, "Looks at 64×32 matrix")
  Rel(pico, worker, "GET / with Bearer", "HTTPS JSON")
  Rel(worker, protocol, "Uses shared types and evaluators")
  Rel(pico, protocol, "Decodes TickerPayload")
  Rel(worker, rdm, "Departures", "HTTPS")
  Rel(worker, meteo, "Forecast", "HTTPS")
  Rel(infra, worker, "Deploys Wasm + bindings")
  Rel(bws, worker, "THAMESLINK_TICKER_API_KEY, RAILDATA_CONSUMER_KEY")
  Rel(bws, pico, "THAMESLINK_TICKER_API_KEY, WIFI_* at build")
```

## Hexagonal shape

Driving adapters enter through Bearer auth at the edge, while the Pico exposes a host-tested commute-window gate (`poll_edge_in_window`; `main.rs` currently polls every 60 s until RTC/SNTP sync is wired in). Domain rules stay free of HTTP, Wi-Fi, and GPIO/PIO.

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
    MAP["Map payload to DisplayState"]
  end

  subgraph domain [Domain — ticker-protocol]
    NT["DisplayLine / TrainSeverity / TickerPayload"]
    CLS["Classify delay · format lines · weather thresholds"]
  end

  subgraph driven [Driven adapters]
    RDM["Rail Data Marketplace LDBWS JSON"]
    OM["Open-Meteo forecast"]
    AE["Analytics Engine"]
    HUB75["Core 1 GPIO HUB75"]
  end

  HTTP --> AUTH --> WINDOW --> AGG
  AGG --> CLS
  AGG --> RDM
  AGG --> OM
  AGG --> AE
  AGG --> NT
  CORE0 --> MAP
  BTN --> MAP
  MAP --> NT
  MAP --> HUB75
```

## Related

- Sequence for one poll: [Poll path](./poll-path.md)
- Severity and weather decisions: [Dark means good](./dark-means-good.md)
