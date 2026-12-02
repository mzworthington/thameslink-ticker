# Dark means good

The matrix stays black unless there is an actionable Thameslink or weather exception inside the commute experiment window.

## Display mockups (64×32 HUB75)

![64x32 HUB75 display mockups showing quiet, weather-only, minor delay, and disrupted with frost states](../assets/matrix-mockups.svg)

## Commute and severity flow

```mermaid
flowchart TD
  start([Payload received]) --> active{active?}
  active -->|no| dark[All pixels black]
  active -->|yes| tl{Train status}
  tl -->|inactive or ok| weather{weather.alert?}
  tl -->|minor| amber[1px amber border + delay lines]
  tl -->|disrupted| crimson[2px crimson border + cancel or long delay]
  weather -->|no| dark
  weather -->|yes| blue[Weather line only blue text]
  amber --> weather2{weather.alert?}
  crimson --> weather2
  weather2 -->|yes| withWx[Show weather summary on bottom]
  weather2 -->|no| trainOnly[Train lines only]
```

## Domain rules (catalog)

| Topic | Rule |
| --- | --- |
| Commute window | Mon–Fri 06:45–09:15 Europe/London |
| Noise | Delays under 5 minutes stay `ok` |
| Minor | Thameslink delay 5–14 minutes |
| Disrupted | Cancelled or delay ≥ 15 minutes, or degraded feed error |
| Operator filter | Non-`TL` services do not raise severity |
| Rain | Hour 07–20, probability and mm thresholds at HHE or LBG |
| Frost | Morning temperatures at or below 2°C when rain does not already cue |

Exact thresholds and formatting live in `ticker-protocol` tests (`evaluate_trains`, `evaluate_weather`), not in this page.

## Related

- Architecture containers: [System architecture](./architecture.md)
- Auth and upstream order: [Poll path](./poll-path.md)
