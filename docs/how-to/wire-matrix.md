# Wire the 64×32 HUB75 matrix to the Pico 2 W

Connect an Adafruit 64×32 RGB LED matrix (ADA2278, 1/16 scan) and diagnostic button to a Raspberry Pi Pico 2 W (RP2350) using the pin assignments compiled into [`crates/ticker-pico/src/main.rs`](../../crates/ticker-pico/src/main.rs).

## What you need

- Raspberry Pi Pico 2 W (RP2350) with headers soldered
- 64×32 RGB LED matrix (1/16 scan, e.g., Adafruit ADA2278) with its IDC ribbon cable and spade power harness
- 5 V DC power supply (e.g., 5.1 V 3 A USB-C PSU + USB-C-to-barrel adapter + 2.1 mm screw terminal)
- Female-to-female (or male-to-female for the IDC socket) jumper wires
- 6 mm tactile push button (optional, for the `GP15` diagnostic flash)

## Wiring diagram

![Pico 2 W to 64x32 HUB75 matrix wiring diagram](../assets/pico-hub75-wiring.svg)

## Power distribution

Share one 5 V rail between the matrix and the Pico 2 W. Power the Pico through **VSYS** (physical pin 39), never through `3V3`.

```mermaid
flowchart LR
  PSU["5 V PSU (5.1 V 3 A)"] --> TERM["2.1 mm DC Screw Terminal"]
  TERM -->|"+5 V"| MAT_PWR["Matrix Spade (+5 V)"]
  TERM -->|"GND"| MAT_GND["Matrix Spade (GND)"]
  TERM -->|"+5 V"| VSYS["Pico Pin 39 (VSYS)"]
  TERM -->|"GND"| PICO_GND["Pico Pin 38 (GND)"]
```

> [!CAUTION]
> Never connect 5 V to `3V3` (Pin 36). Only `VSYS` (Pin 39) feeds the Pico's onboard buck-boost regulator. If you also plug USB into the Pico while 5 V is connected to `VSYS`, unplug the external 5 V supply first or use a Schottky diode on `VSYS` to avoid back-feeding.

## HUB75 data and control pins

Look directly into the 16-pin shrouded `INPUT` socket on the back of the matrix with the keying notch on the **left** (Pin 1 is top-left, Pin 2 is top-right; odd pins run down the left column, even pins down the right).

```mermaid
flowchart LR
  subgraph PICO ["Pico 2 W GPIOs"]
    RGB1["GP2, GP3, GP4"]
    RGB2["GP5, GP8, GP9"]
    ADDR["GP10, GP16, GP18, GP20"]
    CTRL["GP11, GP12, GP13"]
    GND_P["GND (Pins 3, 8)"]
  end

  subgraph HUB75 ["HUB75 16-Pin Input"]
    H_RGB1["1: R1 · 2: G1 · 3: B1"]
    H_RGB2["5: R2 · 6: G2 · 7: B2"]
    H_ADDR["9: A · 10: B · 11: C · 12: D"]
    H_CTRL["13: CLK · 14: LAT · 15: OE"]
    H_GND["4: GND · 16: GND"]
    H_NC["8: E (leave N/C)"]
  end

  RGB1 --> H_RGB1
  RGB2 --> H_RGB2
  ADDR --> H_ADDR
  CTRL --> H_CTRL
  GND_P --> H_GND
```

Wire each HUB75 pin to the matching Pico 2 W GPIO:

| HUB75 Pin | Signal | Pico GPIO | Pico Physical Pin | Function |
| --- | --- | --- | --- | --- |
| 1 | `R1` | `GP2` | Pin 4 | Upper half red |
| 2 | `G1` | `GP3` | Pin 5 | Upper half green |
| 3 | `B1` | `GP4` | Pin 6 | Upper half blue |
| 4 | `GND` | `GND` | Pin 3 | Ground reference |
| 5 | `R2` | `GP5` | Pin 7 | Lower half red |
| 6 | `G2` | `GP8` | Pin 11 | Lower half green |
| 7 | `B2` | `GP9` | Pin 12 | Lower half blue |
| 8 | `E` | — | — | Leave disconnected (unused on 1/16 scan 64×32) |
| 9 | `A` | `GP10` | Pin 14 | Row address bit 0 |
| 10 | `B` | `GP16` | Pin 21 | Row address bit 1 |
| 11 | `C` | `GP18` | Pin 24 | Row address bit 2 |
| 12 | `D` | `GP20` | Pin 26 | Row address bit 3 |
| 13 | `CLK` | `GP11` | Pin 15 | Pixel shift clock |
| 14 | `LAT` | `GP12` | Pin 16 | Row latch |
| 15 | `OE` | `GP13` | Pin 17 | Output enable (active low) |
| 16 | `GND` | `GND` | Pin 8 | Ground reference |

## Diagnostic button (optional)

`ticker-pico` configures `GP15` with an internal pull-up resistor (`Pull::Up`) and triggers a diagnostic flash on a falling edge.

| Component | Pico GPIO | Pico Physical Pin | Notes |
| --- | --- | --- | --- |
| Tactile button leg 1 | `GP15` | Pin 20 | Pulled low when pressed |
| Tactile button leg 2 | `GND` | Pin 18 | Adjacent ground pin |

## Sanity checks before powering on

1. Confirm you plugged the IDC ribbon into the matrix socket labelled **`INPUT`** (or `IN`), not `OUTPUT`.
2. Verify `VSYS` (Pin 39) receives `+5 V` and `3V3` (Pin 36) is unconnected.
3. Check that `GND` is shared between the screw terminal, the matrix power harness, and the Pico.
4. Flash the firmware by following [Install Thameslink Ticker on Pico 2 W](./install-pico.md), then press the `GP15` button to confirm the matrix lights with the diagnostic flash.
