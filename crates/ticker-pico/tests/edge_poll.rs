use ticker_pico::{poll_edge, EdgeHttpClient, EdgePollError, HttpResponse};
use ticker_protocol::{DisplayLine, TickerPayload, TrainInfo, TrainSeverity, WeatherInfo};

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
    let body = br#"{"active":true,"train":{"status":"minor","line1":"07:42 +12m","line2":"NEXT 07:58"},"weather":{"alert":false,"summary":""}}"#;
    let mut client = ScriptedClient {
        status: 200,
        body,
        last_authorization: String::new(),
        last_path: String::new(),
    };
    let mut buf = [0_u8; 512];

    let payload = poll_edge(&mut client, "test-api-key", &mut buf).expect("decode");

    assert_eq!(client.last_authorization, "Bearer test-api-key");
    assert_eq!(client.last_path, "/?force=1");
    assert_eq!(
        payload,
        TickerPayload {
            active: true,
            train: TrainInfo {
                status: TrainSeverity::Minor,
                line1: DisplayLine::from_truncated("07:42 +12m"),
                line2: DisplayLine::from_truncated("NEXT 07:58"),
            },
            weather: WeatherInfo::none(),
        }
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
