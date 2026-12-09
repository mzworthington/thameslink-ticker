use embassy_rp::gpio::{Level, Output};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::watch::Watch;
use ticker_pico::{render_frame, DisplayState, FrameBuffer, FRAME_HEIGHT, FRAME_WIDTH};

const HALF_ROWS: usize = FRAME_HEIGHT / 2;
const BCM_FIRST_BIT: u8 = 4;
const BCM_BIT_COUNT: u8 = 8;
const BASE_OE_HOLD_CYCLES: u32 = 120;
// RP2350 runs at 150 MHz (~6.67 ns/cycle); 8 cycles (~53 ns) keeps CLK/LAT
// pulses and data setup/hold within HUB75 shift-register timing over 3.3 V jumpers.
const SIGNAL_HOLD_CYCLES: u32 = 8;

pub struct Hub75Pins {
    pub r1: Output<'static>,
    pub g1: Output<'static>,
    pub b1: Output<'static>,
    pub r2: Output<'static>,
    pub g2: Output<'static>,
    pub b2: Output<'static>,
    pub a: Output<'static>,
    pub b: Output<'static>,
    pub c: Output<'static>,
    pub d: Output<'static>,
    pub clk: Output<'static>,
    pub lat: Output<'static>,
    pub oe: Output<'static>,
}

impl Hub75Pins {
    fn set_row_address(&mut self, row: usize) {
        self.a.set_level(bit_level(row & 1 != 0));
        self.b.set_level(bit_level(row & 2 != 0));
        self.c.set_level(bit_level(row & 4 != 0));
        self.d.set_level(bit_level(row & 8 != 0));
    }

    fn scan_frame(&mut self, fb: &FrameBuffer) {
        for bit in BCM_FIRST_BIT..BCM_BIT_COUNT {
            let threshold = 1_u8 << bit;
            let hold_cycles = BASE_OE_HOLD_CYCLES << (bit - BCM_FIRST_BIT);
            for row in 0..HALF_ROWS {
                self.oe.set_high();
                self.set_row_address(row);

                for col in 0..FRAME_WIDTH {
                    let top = fb
                        .get(row)
                        .and_then(|r| r.get(col))
                        .copied()
                        .unwrap_or_default();
                    let bot = fb
                        .get(row + HALF_ROWS)
                        .and_then(|r| r.get(col))
                        .copied()
                        .unwrap_or_default();
                    self.r1.set_level(bit_level(top.r >= threshold));
                    self.g1.set_level(bit_level(top.g >= threshold));
                    self.b1.set_level(bit_level(top.b >= threshold));
                    self.r2.set_level(bit_level(bot.r >= threshold));
                    self.g2.set_level(bit_level(bot.g >= threshold));
                    self.b2.set_level(bit_level(bot.b >= threshold));

                    cortex_m::asm::delay(SIGNAL_HOLD_CYCLES);
                    self.clk.set_high();
                    cortex_m::asm::delay(SIGNAL_HOLD_CYCLES);
                    self.clk.set_low();
                }

                cortex_m::asm::delay(SIGNAL_HOLD_CYCLES);
                self.lat.set_high();
                cortex_m::asm::delay(SIGNAL_HOLD_CYCLES);
                self.lat.set_low();
                cortex_m::asm::delay(SIGNAL_HOLD_CYCLES);

                self.oe.set_low();
                cortex_m::asm::delay(hold_cycles);
                self.oe.set_high();
                cortex_m::asm::delay(SIGNAL_HOLD_CYCLES);
            }
        }
    }
}

const fn bit_level(on: bool) -> Level {
    if on {
        Level::High
    } else {
        Level::Low
    }
}

pub fn core1_render_loop(
    mut pins: Hub75Pins,
    watch: &'static Watch<CriticalSectionRawMutex, DisplayState, 2>,
) -> ! {
    let mut rx = watch.receiver();
    let mut state = DisplayState::blank();
    let mut fb = render_frame(&state);

    loop {
        if let Some(ref mut receiver) = rx {
            if let Some(next) = receiver.try_changed() {
                state = next;
                fb = render_frame(&state);
            }
        }
        pins.scan_frame(&fb);
    }
}
