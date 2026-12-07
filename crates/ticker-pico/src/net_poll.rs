use core::sync::atomic::{AtomicBool, Ordering};

use cyw43::{Control, JoinOptions, PowerManagementMode};
use embassy_executor::Spawner;
use embassy_net::dns::DnsSocket;
use embassy_net::tcp::client::{TcpClient, TcpClientState};
use embassy_net::{Config, DhcpConfig, StackResources};
use embassy_rp::clocks::RoscRng;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_sync::watch::Watch;
use embassy_time::{Duration, Timer};
use reqwless::client::{HttpClient, TlsConfig, TlsVerify};
use reqwless::headers::ContentType;
use reqwless::request::{Method, RequestBuilder as _};
use static_cell::StaticCell;
use ticker_pico::{decode_edge_response, format_bearer_header, DisplayState, EdgePollError};
use ticker_protocol::TickerPayload;

const EDGE_URL: &str = "https://thameslink-ticker.mzworthington.co.uk/";
const POLL_INTERVAL_SECS: u64 = 60;

#[derive(Clone, Copy)]
pub struct WifiConfig<'a> {
    pub ssid: &'a str,
    pub password: &'a str,
    pub api_key: &'a str,
    pub clm: &'a [u8],
}

#[derive(Clone, Copy)]
pub struct DisplayHandles {
    pub watch: &'static Watch<CriticalSectionRawMutex, DisplayState, 2>,
    pub latest_polled: &'static Mutex<CriticalSectionRawMutex, DisplayState>,
    pub last_poll_ok: &'static AtomicBool,
}

#[embassy_executor::task]
async fn net_task(mut runner: embassy_net::Runner<'static, cyw43::NetDriver<'static>>) -> ! {
    runner.run().await
}

async fn connect_wifi(
    control: &mut Control<'_>,
    stack: embassy_net::Stack<'_>,
    ssid: &str,
    password: &str,
) {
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
}

pub async fn run_wifi_and_poll(
    spawner: Spawner,
    net_device: cyw43::NetDriver<'static>,
    mut control: Control<'_>,
    wifi: WifiConfig<'_>,
    display: DisplayHandles,
) -> ! {
    static RESOURCES: StaticCell<StackResources<5>> = StaticCell::new();

    control.init(wifi.clm).await;
    control
        .set_power_management(PowerManagementMode::PowerSave)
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

    connect_wifi(&mut control, stack, wifi.ssid, wifi.password).await;
    poll_loop(&mut control, stack, &mut rng, wifi.api_key, display).await
}

async fn poll_loop(
    control: &mut Control<'_>,
    stack: embassy_net::Stack<'_>,
    rng: &mut RoscRng,
    api_key: &str,
    display: DisplayHandles,
) -> ! {
    let Ok(auth_header) = format_bearer_header(api_key) else {
        log::error!("THAMESLINK_TICKER_API_KEY exceeds buffer");
        loop {
            Timer::after_secs(10).await;
        }
    };

    let tcp_state: TcpClientState<1, 4096, 4096> = TcpClientState::new();
    let tcp_client = TcpClient::new(stack, &tcp_state);
    let dns_socket = DnsSocket::new(stack);

    let mut tls_read_buf = [0_u8; 16_384];
    let mut tls_write_buf = [0_u8; 16_384];
    let mut rx_buf = [0_u8; 8192];
    let display_tx = display.watch.sender();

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
                display.last_poll_ok.store(true, Ordering::Relaxed);
                let evaluated = payload.evaluate();
                let mut display_state = DisplayState::from_evaluated(&evaluated);
                if cfg!(feature = "always-display") && display_state.is_blank() {
                    display_state = DisplayState::debug_fallback(&payload);
                }
                log::info!(
                    "edge ok: active={} departures={} train_feed_ok={} weather_feed_ok={} blank={} train={:?} line1='{}' line2='{}' weather_alert={} weather='{}'",
                    payload.active,
                    payload.trains.departures.len(),
                    payload.trains.feed_ok,
                    payload.weather.feed_ok,
                    display_state.is_blank(),
                    evaluated.train.status,
                    evaluated.train.line1.as_str(),
                    evaluated.train.line2.as_str(),
                    evaluated.weather.alert,
                    evaluated.weather.summary.as_str(),
                );
                *display.latest_polled.lock().await = display_state.clone();
                display_tx.send(display_state);
            }
            Err(err) => {
                display.last_poll_ok.store(false, Ordering::Relaxed);
                log::warn!("edge poll failed: {err:?}");
            }
        }

        control.gpio_set(0, false).await;
        Timer::after(Duration::from_secs(POLL_INTERVAL_SECS)).await;
    }
}

async fn poll_once<'a>(
    client: &mut HttpClient<'a, TcpClient<'a, 1, 4096, 4096>, DnsSocket<'a>>,
    auth_header: &str,
    rx_buf: &mut [u8],
) -> Result<TickerPayload, EdgePollError> {
    let mut req = client
        .request(Method::GET, EDGE_URL)
        .await
        .map_err(|_| EdgePollError::Transport)?;
    let headers = [
        ("Authorization", auth_header),
        ("User-Agent", "thameslink-ticker-pico/0.1"),
    ];
    req = req
        .headers(&headers)
        .content_type(ContentType::ApplicationJson);

    let resp = req
        .send(rx_buf)
        .await
        .map_err(|_| EdgePollError::Transport)?;
    let status = resp.status.0;
    let body = resp
        .body()
        .read_to_end()
        .await
        .map_err(|_| EdgePollError::Buffer)?;
    decode_edge_response(status, body)
}
