#![cfg_attr(all(target_arch = "arm", target_os = "none"), no_std)]
#![cfg_attr(all(target_arch = "arm", target_os = "none"), no_main)]

#[cfg(not(all(target_arch = "arm", target_os = "none")))]
#[allow(clippy::missing_const_for_fn)]
fn main() {}

#[cfg(all(target_arch = "arm", target_os = "none"))]
#[path = "hub75.rs"]
mod hub75;

#[cfg(all(target_arch = "arm", target_os = "none"))]
#[path = "net_poll.rs"]
#[expect(
    clippy::future_not_send,
    reason = "single-core RP2350 executor; futures are never sent across threads"
)]
#[expect(
    clippy::large_futures,
    reason = "no_std firmware without heap; TaskPool holds the async state statically"
)]
mod net_poll;

#[cfg(all(target_arch = "arm", target_os = "none"))]
#[expect(
    clippy::future_not_send,
    reason = "single-core RP2350 executor; futures are never sent across threads"
)]
#[expect(
    clippy::large_futures,
    reason = "no_std firmware without heap; TaskPool holds main statically"
)]
mod firmware {
    use core::sync::atomic::{AtomicBool, Ordering};

    use cyw43_pio::{PioSpi, RM2_CLOCK_DIVIDER};
    use embassy_executor::Spawner;
    use embassy_rp::bind_interrupts;
    use embassy_rp::block::ImageDef;
    use embassy_rp::config::Config as RpConfig;
    use embassy_rp::dma::{Channel, InterruptHandler as DmaInterruptHandler};
    use embassy_rp::gpio::{AnyPin, Input, Level, Output, Pull};
    use embassy_rp::multicore::{spawn_core1, Stack};
    use embassy_rp::peripherals::{DMA_CH0, PIO0, USB};
    use embassy_rp::pio::{InterruptHandler as PioInterruptHandler, Pio};
    use embassy_rp::usb::{Driver, InterruptHandler as UsbInterruptHandler};
    use embassy_rp::Peri;
    use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
    use embassy_sync::mutex::Mutex;
    use embassy_sync::watch::Watch;
    use embassy_time::Timer;
    use panic_halt as _;
    use static_cell::StaticCell;
    use ticker_pico::{diagnostic_flash_for, DisplayState, EdgePollError, DIAGNOSTIC_FLASH_MS};

    use crate::hub75::{core1_render_loop, Hub75Pins};
    use crate::net_poll::{run_wifi_and_poll, DisplayHandles, WifiConfig};

    const WIFI_SSID: Option<&str> = option_env!("WIFI_SSID");
    const WIFI_PASSWORD: Option<&str> = option_env!("WIFI_PASSWORD");
    const API_KEY: Option<&str> = option_env!("THAMESLINK_TICKER_API_KEY");

    #[allow(unsafe_code)]
    #[link_section = ".start_block"]
    #[used]
    pub static IMAGE_DEF: ImageDef = ImageDef::secure_exe();

    static DISPLAY_WATCH: Watch<CriticalSectionRawMutex, DisplayState, 2> = Watch::new();
    static LATEST_POLLED_STATE: Mutex<CriticalSectionRawMutex, DisplayState> =
        Mutex::new(DisplayState::blank());
    static LAST_POLL_OK: AtomicBool = AtomicBool::new(false);
    static CORE1_STACK: StaticCell<Stack<16_384>> = StaticCell::new();

    bind_interrupts!(struct Irqs {
        PIO0_IRQ_0 => PioInterruptHandler<PIO0>;
        USBCTRL_IRQ => UsbInterruptHandler<USB>;
        DMA_IRQ_0 => DmaInterruptHandler<DMA_CH0>;
    });

    #[embassy_executor::task]
    async fn logger_task(driver: Driver<'static, USB>) {
        embassy_usb_logger::run!(1024, log::LevelFilter::Info, driver);
    }

    #[embassy_executor::task]
    async fn button_task(pin: Peri<'static, AnyPin>) {
        let mut btn = Input::new(pin, Pull::Up);
        let tx = DISPLAY_WATCH.sender();

        loop {
            btn.wait_for_falling_edge().await;
            Timer::after_millis(40).await;
            if btn.is_low() {
                let outcome = if LAST_POLL_OK.load(Ordering::Relaxed) {
                    Ok(())
                } else {
                    Err(EdgePollError::Transport)
                };
                log::info!(
                    "button diagnostic triggered (last_poll_ok={})",
                    outcome.is_ok()
                );
                tx.send(diagnostic_flash_for(outcome));
                Timer::after_millis(u64::from(DIAGNOSTIC_FLASH_MS)).await;

                let restored = LATEST_POLLED_STATE.lock().await.clone();
                tx.send(restored);
                btn.wait_for_rising_edge().await;
            }
        }
    }

    #[embassy_executor::main]
    async fn main(spawner: Spawner) {
        let p = embassy_rp::init(RpConfig::default());

        let usb_driver = Driver::new(p.USB, Irqs);
        if let Ok(token) = logger_task(usb_driver) {
            spawner.spawn(token);
        }

        let hub75 = Hub75Pins {
            r1: Output::new(p.PIN_2, Level::Low),
            g1: Output::new(p.PIN_3, Level::Low),
            b1: Output::new(p.PIN_4, Level::Low),
            r2: Output::new(p.PIN_5, Level::Low),
            g2: Output::new(p.PIN_8, Level::Low),
            b2: Output::new(p.PIN_9, Level::Low),
            a: Output::new(p.PIN_10, Level::Low),
            b: Output::new(p.PIN_16, Level::Low),
            c: Output::new(p.PIN_18, Level::Low),
            d: Output::new(p.PIN_20, Level::Low),
            clk: Output::new(p.PIN_11, Level::Low),
            lat: Output::new(p.PIN_12, Level::Low),
            oe: Output::new(p.PIN_13, Level::High),
        };
        spawn_core1(p.CORE1, CORE1_STACK.init(Stack::new()), move || {
            core1_render_loop(hub75, &DISPLAY_WATCH);
        });

        if let Ok(token) = button_task(p.PIN_15.into()) {
            spawner.spawn(token);
        }

        const USB_CDC_ENUMERATION_DELAY_SECS: u64 = 2;
        Timer::after_secs(USB_CDC_ENUMERATION_DELAY_SECS).await;
        log::info!("ticker-pico booting (core0 + core1 HUB75)");

        let (Some(ssid), Some(password), Some(api_key)) = (WIFI_SSID, WIFI_PASSWORD, API_KEY)
        else {
            log::error!(
                "missing build-time secrets: set WIFI_SSID, WIFI_PASSWORD, and THAMESLINK_TICKER_API_KEY (via `bws run`)"
            );
            loop {
                Timer::after_secs(10).await;
            }
        };

        let fw = cyw43::aligned_bytes!("../firmware/43439A0.bin");
        let clm = cyw43::aligned_bytes!("../firmware/43439A0_clm.bin");
        let nvram = cyw43::aligned_bytes!("../firmware/nvram_rp2040.bin");

        let pwr = Output::new(p.PIN_23, Level::Low);
        let cs = Output::new(p.PIN_25, Level::High);
        let mut pio = Pio::new(p.PIO0, Irqs);
        let spi = PioSpi::new(
            &mut pio.common,
            pio.sm0,
            RM2_CLOCK_DIVIDER,
            pio.irq0,
            cs,
            p.PIN_24,
            p.PIN_29,
            Channel::new(p.DMA_CH0, Irqs),
        );

        static STATE: StaticCell<cyw43::State> = StaticCell::new();
        let state = STATE.init(cyw43::State::new());
        let (net_device, control, runner) = cyw43::new(state, pwr, spi, fw, nvram).await;

        embassy_futures::join::join(
            runner.run(),
            run_wifi_and_poll(
                spawner,
                net_device,
                control,
                WifiConfig {
                    ssid,
                    password,
                    api_key,
                    clm,
                },
                DisplayHandles {
                    watch: &DISPLAY_WATCH,
                    latest_polled: &LATEST_POLLED_STATE,
                    last_poll_ok: &LAST_POLL_OK,
                },
            ),
        )
        .await;
    }
}
