use ticker_pico::{poll_edge, poll_edge_in_window, EdgeHttpClient, EdgePollError, HttpResponse};
use ticker_protocol::{ServiceSnapshot, TickerPayload, UkCivilTime, Weekday};

struct ScriptedClient {
    status: u16,
    body: &'static [u8],
    last_authorization: String,
    last_path: String,
}

impl EdgeHttpClient for ScriptedClient {
    fn get<'a>(
        &mut self,
        path: &str,
        authorization: &str,
        buf: &'a mut [u8],
    ) -> Result<HttpResponse<'a>, EdgePollError> {
        self.last_path = path.to_string();
        self.last_authorization = authorization.to_string();
        let len = self.body.len().min(buf.len());
        let Some(dst) = buf.get_mut(..len) else {
            return Err(EdgePollError::Buffer);
        };
        let Some(src) = self.body.get(..len) else {
            return Err(EdgePollError::Buffer);
        };
        dst.copy_from_slice(src);
        let Some(body) = buf.get(..len) else {
            return Err(EdgePollError::Buffer);
        };
        Ok(HttpResponse {
            status: self.status,
            body,
        })
    }
}

#[test]
fn authorized_poll_decodes_ticker_payload_without_heap() {
    let body = br#"{"active":true,"trains":{"status":"minor","feed_ok":true,"delay_mins":12,"flagged":{"scheduled":"07:42","expected":"07:54","state":"delayed","delay_mins":12},"next_healthy":null,"departures":[]},"weather":{"feed_ok":true,"alert":null,"hhe":null,"lbg":null}}"#;
    let mut client = ScriptedClient {
        status: 200,
        body,
        last_authorization: String::new(),
        last_path: String::new(),
    };
    let mut buf = [0_u8; 512];

    let payload = poll_edge(&mut client, "test-api-key", &mut buf).expect("decode");

    assert_eq!(client.last_authorization, "Bearer test-api-key");
    assert_eq!(client.last_path, "/");
    let expected_services = [ServiceSnapshot::new(
        "TL",
        "0742",
        Some("0754"),
        false,
        false,
    )];
    assert_eq!(
        payload,
        TickerPayload::from_sources(true, true, &expected_services, &[], true, &[], &[])
    );
}

#[test]
fn unauthorized_poll_returns_auth_error_without_decode() {
    let mut client = ScriptedClient {
        status: 401,
        body: br"nope",
        last_authorization: String::new(),
        last_path: String::new(),
    };
    let mut buf = [0_u8; 64];

    let err = poll_edge(&mut client, "bad-key", &mut buf).expect_err("401");
    assert_eq!(err, EdgePollError::Unauthorized);
}

#[test]
fn skips_http_outside_commute_window_and_polls_inside_or_forced() {
    let body =
        br#"{"active":true,"trains":{"status":"ok","feed_ok":true,"delay_mins":0,"departures":[]},"weather":{"feed_ok":true}}"#;
    let mut client = ScriptedClient {
        status: 200,
        body,
        last_authorization: String::new(),
        last_path: String::new(),
    };
    let mut buf = [0_u8; 256];

    let outside = UkCivilTime {
        weekday: Weekday::Sat,
        hour: 8,
        minute: 0,
    };
    let payload = poll_edge_in_window(&mut client, "test-api-key", outside, false, &mut buf)
        .expect("inactive outside window");
    assert_eq!(payload, TickerPayload::inactive());
    assert!(
        client.last_path.is_empty(),
        "must not call API outside window"
    );

    let forced = poll_edge_in_window(&mut client, "test-api-key", outside, true, &mut buf)
        .expect("forced poll");
    assert!(forced.active);
    assert_eq!(client.last_path, "/");

    client.last_path.clear();
    let inside = UkCivilTime {
        weekday: Weekday::Mon,
        hour: 7,
        minute: 30,
    };
    let active = poll_edge_in_window(&mut client, "test-api-key", inside, false, &mut buf)
        .expect("window poll");
    assert!(active.active);
    assert_eq!(client.last_path, "/");
}
