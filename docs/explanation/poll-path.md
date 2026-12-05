# Poll path

One authenticated GET from the Pico (or a bench curl) through the Worker to a cached JSON snapshot.

## Sequence

```mermaid
sequenceDiagram
  autonumber
  participant Pico as Doorway Pico
  participant Edge as ticker-worker
  participant Auth as Bearer gate
  participant RDM as Rail Data Marketplace
  participant OM as Open-Meteo
  participant Proto as ticker-protocol

  Note over Pico: Inside UK commute window (Mon-Fri 06:45-09:15)
  Pico->>Edge: GET / Authorization Bearer
  Edge->>Auth: Compare token constant-time
  alt missing or wrong token
    Auth-->>Pico: 401 WWW-Authenticate Bearer
    Note over Edge,RDM: No upstream calls
  else authorized
    Auth->>RDM: Departures HHE→LBG (x-apikey)
    Auth->>OM: Hourly HHE and LBG
    RDM-->>Proto: Service snapshots + calling points
    OM-->>Proto: Hourly weather
    Proto-->>Edge: TrainInfo + WeatherInfo + departures
    Edge-->>Pico: 200 TickerPayload Cache-Control max-age=60
  end
```

## Edge plan (host-tested)

`plan_edge_get` encodes the edge gate without building a Workers `Response`: unauthorized → otherwise call the upstream closure once. `poll_edge_in_window` and `is_commute_window_uk` in `ticker-pico` encode the commute-window gate (host-tested; `main.rs` currently polls every 60 s unconditionally until RTC/SNTP time sync is wired in).

## Related

- OpenAPI operation `getTickerPayload`: [`../openapi/ticker-api.yaml`](../openapi/ticker-api.yaml)
- Decision flow after a live payload exists: [Dark means good](./dark-means-good.md)
