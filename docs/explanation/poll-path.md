# Poll path

One authenticated GET from the Pico (or a bench curl) through the Worker to a cached JSON snapshot.

## Sequence

```mermaid
sequenceDiagram
  autonumber
  participant Pico as Doorway Pico
  participant Edge as ticker-worker
  participant Auth as Bearer gate
  participant Window as Commute window
  participant RTT as Realtime Trains
  participant OM as Open-Meteo
  participant Proto as ticker-protocol

  Pico->>Edge: GET / Authorization Bearer
  Edge->>Auth: Compare token constant-time
  alt missing or wrong token
    Auth-->>Pico: 401 WWW-Authenticate Bearer
    Note over Edge,RTT: No upstream calls
  else authorized
    Auth->>Window: in_window or force=1?
    alt outside window and no force
      Window-->>Pico: 200 inactive TickerPayload Cache-Control max-age=60
    else aggregate
      Window->>RTT: Departures HHE
      Window->>OM: Hourly HHE and LBG
      RTT-->>Proto: Service snapshots
      OM-->>Proto: Hourly weather
      Proto-->>Edge: TrainInfo + WeatherInfo
      Edge-->>Pico: 200 TickerPayload Cache-Control max-age=60
    end
  end
```

## Edge plan (host-tested)

`plan_edge_get` encodes the same order without building a Workers `Response`: unauthorized → inactive when quiet → otherwise call the upstream closure once.

## Related

- OpenAPI operation `getTickerPayload`: [`../openapi/ticker-api.yaml`](../openapi/ticker-api.yaml)
- Decision flow after a live payload exists: [Dark means good](./dark-means-good.md)
