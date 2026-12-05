#![cfg_attr(all(target_arch = "arm", target_os = "none"), no_std)]
#![cfg_attr(all(target_arch = "arm", target_os = "none"), no_main)]

#[cfg(not(all(target_arch = "arm", target_os = "none")))]
#[allow(clippy::missing_const_for_fn)]
fn main() {}

#[cfg(all(target_arch = "arm", target_os = "none"))]
#[allow(clippy::future_not_send, clippy::large_futures)]
mod firmware {
    use core::fmt::Write as _;
    use core::sync::atomic::{AtomicBool, Ordering};

    use cyw43::JoinOptions;
    use cyw43_pio::{PioSpi, RM2_CLOCK_DIVIDER};
    use embassy_executor::Spawner;
    use embassy_net::dns::DnsSocket;
    use embassy_net::tcp::client::{TcpClient, TcpClientState};
    use embassy_net::{Config, DhcpConfig, StackResources};
    use embassy_rp::bind_interrupts;
    use embassy_rp::block::ImageDef;
    use embassy_rp::clocks::RoscRng;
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
    use embassy_time::{Duration, Timer};
    use heapless::String;
    use panic_halt as _;
    use reqwless::client::{HttpClient, TlsConfig, TlsVerify};
    use reqwless::headers::ContentType;
    use reqwless::request::{Method, RequestBuilder as _};
    use static_cell::StaticCell;
    use ticker_pico::{
        diagnostic_flash_for, render_frame, DisplayState, EdgePollError, FrameBuffer,
        DIAGNOSTIC_FLASH_MS, FRAME_HEIGHT, FRAME_WIDTH,
    };
    use ticker_protocol::TickerPayload;

    const EDGE_URL: &str = "https://thameslink-ticker.mzworthington.co.uk/";
    const WIFI_SSID: Option<&str> = option_env!("WIFI_SSID");
    const WIFI_PASSWORD: Option<&str> = option_env!("WIFI_PASSWORD");
    const API_KEY: Option<&str> = option_env!("THAMESLINK_TICKER_API_KEY");
    const POLL_INTERVAL_SECS: u64 = 60;
    const HALF_ROWS: usize = FRAME_HEIGHT / 2;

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

    struct Hub75Pins {
        r1: Output<'static>,
        g1: Output<'static>,
        b1: Output<'static>,
        r2: Output<'static>,
        g2: Output<'static>,
        b2: Output<'static>,
        a: Output<'static>,
        b: Output<'static>,
        c: Output<'static>,
        d: Output<'static>,
        clk: Output<'static>,
        lat: Output<'static>,
        oe: Output<'static>,
    }

    impl Hub75Pins {
        fn set_row_address(&mut self, row: usize) {
            self.a.set_level(bit_level(row & 1 != 0));
            self.b.set_level(bit_level(row & 2 != 0));
            self.c.set_level(bit_level(row & 4 != 0));
            self.d.set_level(bit_level(row & 8 != 0));
        }

        fn scan_frame(&mut self, fb: &FrameBuffer) {
            // 4-bit BCM over top 4 bits of each 8-bit channel keeps refresh crisp.
            for bit in 4..8_u8 {
                let threshold = 1_u8 << bit;
                let hold_cycles = 40_u32 << (bit - 4);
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

                        self.clk.set_high();
                        self.clk.set_low();
                    }

                    self.lat.set_high();
                    self.lat.set_low();
                    self.oe.set_low();
                    cortex_m::asm::delay(hold_cycles);
                    self.oe.set_high();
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

    fn core1_render_loop(mut pins: Hub75Pins) -> ! {
        let mut rx = DISPLAY_WATCH.receiver();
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

    #[embassy_executor::task]
    async fn logger_task(driver: Driver<'static, USB>) {
        embassy_usb_logger::run!(1024, log::LevelFilter::Info, driver);
    }

    #[embassy_executor::task]
    async fn net_task(mut runner: embassy_net::Runner<'static, cyw43::NetDriver<'static>>) -> ! {
        runner.run().await
    }

    #[embassy_executor::task]
    async fn button_task(pin: Peri<'static, AnyPin>) {
        let mut btn = Input::new(pin, Pull::Up);
        let tx = DISPLAY_WATCH.sender();

        loop {
            btn.wait_for_falling_edge().await;
            // Simple debounce before triggering diagnostic flash.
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
            core1_render_loop(hub75);
        });

        if let Ok(token) = button_task(p.PIN_15.into()) {
            spawner.spawn(token);
        }

        // Allow USB CDC-ACM to enumerate before initial log messages.
        Timer::after_secs(2).await;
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
        let (net_device, mut control, runner) = cyw43::new(state, pwr, spi, fw, nvram).await;

        let wifi_and_poll = async {
            static RESOURCES: StaticCell<StackResources<5>> = StaticCell::new();
            control.init(clm).await;
            control
                .set_power_management(cyw43::PowerManagementMode::PowerSave)
                .await;

            let mut rng = RoscRng;
            let seed = rng.next_u64();

            let (stack, net_runner) = embassy_net::new(
                net_device,
                Config::dhcpv4(DhcpConfig::default()),
                RESOURCES.init(StackResources::new()),
                seed,
            );
            if let Ok(token) = net_task(net_runner) {
                spawner.spawn(token);
            }

            log::info!("joining Wi-Fi SSID '{ssid}'");
            loop {
                match control
                    .join(ssid, JoinOptions::new(password.as_bytes()))
                    .await
                {
                    Ok(()) => break,
                    Err(err) => {
                        log::warn!("Wi-Fi join failed ({err:?}); retrying in 5s");
                        Timer::after_secs(5).await;
                    }
                }
            }

            log::info!("waiting for DHCP lease");
            stack.wait_config_up().await;
            if let Some(cfg) = stack.config_v4() {
                log::info!("DHCP IP: {}", cfg.address);
            }

            let mut auth_header = String::<128>::new();
            if write!(auth_header, "Bearer {api_key}").is_err() {
                log::error!("THAMESLINK_TICKER_API_KEY exceeds buffer");
                loop {
                    Timer::after_secs(10).await;
                }
            }

            let tcp_state: TcpClientState<1, 4096, 4096> = TcpClientState::new();
            let tcp_client = TcpClient::new(stack, &tcp_state);
            let dns_socket = DnsSocket::new(stack);

            let mut tls_read_buf = [0_u8; 16_384];
            let mut tls_write_buf = [0_u8; 16_384];
            let mut rx_buf = [0_u8; 8192];
            let display_tx = DISPLAY_WATCH.sender();

            loop {
                control.gpio_set(0, true).await;
                let tls_cfg = TlsConfig::new(
                    rng.next_u64(),
                    &mut tls_read_buf,
                    &mut tls_write_buf,
                    TlsVerify::None,
                );
                let mut client = HttpClient::new_with_tls(&tcp_client, &dns_socket, tls_cfg);

                match poll_once(&mut client, auth_header.as_str(), &mut rx_buf).await {
                    Ok(payload) => {
                        LAST_POLL_OK.store(true, Ordering::Relaxed);
                        let evaluated = payload.evaluate();
                        let display_state = DisplayState::from_payload(&payload);
                        log::info!(
                            "edge ok: active={} services={} hhe={} lbg={} blank={} train={:?} line1='{}' line2='{}' weather_alert={} weather='{}'",
                            payload.active,
                            payload.services.len(),
                            payload.hhe_weather.len(),
                            payload.lbg_weather.len(),
                            display_state.is_blank(),
                            evaluated.train.status,
                            evaluated.train.line1.as_str(),
                            evaluated.train.line2.as_str(),
                            evaluated.weather.alert,
                            evaluated.weather.summary.as_str(),
                        );
                        *LATEST_POLLED_STATE.lock().await = display_state.clone();
                        display_tx.send(display_state);
                    }
                    Err(msg) => {
                        LAST_POLL_OK.store(false, Ordering::Relaxed);
                        log::warn!("edge poll failed: {msg}");
                    }
                }

                control.gpio_set(0, false).await;
                Timer::after(Duration::from_secs(POLL_INTERVAL_SECS)).await;
            }
        };

        embassy_futures::join::join(runner.run(), wifi_and_poll).await;
    }

    async fn poll_once<'a>(
        client: &mut HttpClient<'a, TcpClient<'a, 1, 4096, 4096>, DnsSocket<'a>>,
        auth_header: &str,
        rx_buf: &mut [u8],
    ) -> Result<TickerPayload, &'static str> {
        let mut req = client
            .request(Method::GET, EDGE_URL)
            .await
            .map_err(|_| "connect/TLS error")?;
        let headers = [
            ("Authorization", auth_header),
            ("User-Agent", "thameslink-ticker-pico/0.1"),
        ];
        req = req
            .headers(&headers)
            .content_type(ContentType::ApplicationJson);

        let resp = req.send(rx_buf).await.map_err(|_| "HTTP send error")?;
        if resp.status.0 == 401 {
            return Err("401 Unauthorized (check THAMESLINK_TICKER_API_KEY)");
        }
        if resp.status.0 != 200 {
            return Err("non-200 HTTP status");
        }

        let body = resp
            .body()
            .read_to_end()
            .await
            .map_err(|_| "body read error")?;
        let (payload, _) =
            serde_json_core::from_slice::<TickerPayload>(body).map_err(|_| "JSON decode error")?;
        Ok(payload)
    }
}
