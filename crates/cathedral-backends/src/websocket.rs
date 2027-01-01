//! The one way a websocket to a provider is opened.
//!
//! `reqwest` makes the request and tungstenite takes over once the provider has
//! agreed. tungstenite has a client of its own, but that one writes the whole
//! opening request, headers and all, to the log at `trace`, and one of the
//! headers is a key. For the same reason redirects are refused: `reqwest` would
//! carry a header it does not know along to wherever they point.

use std::fmt;

use reqwest::{
    StatusCode,
    header::{
        CONNECTION, HeaderName, HeaderValue, SEC_WEBSOCKET_ACCEPT, SEC_WEBSOCKET_KEY,
        SEC_WEBSOCKET_VERSION, UPGRADE,
    },
};
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{
        handshake::{client::generate_key, derive_accept_key},
        protocol::Role,
    },
};

pub(crate) type Socket = WebSocketStream<reqwest::Upgraded>;

/// Why there is no websocket. What the provider said is not scrubbed: that is
/// for whoever knows the key.
#[derive(Debug)]
pub(crate) enum NotOpened {
    /// The key cannot be sent in a header at all.
    BadKey,
    /// The provider answered, and it was a no.
    Refused {
        status: StatusCode,
        body: String,
    },
    Unreachable(String),
}

impl fmt::Display for NotOpened {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadKey => formatter.write_str("the API key is not a valid header value"),
            Self::Refused { status, body } => write!(formatter, "{status}: {body}"),
            Self::Unreachable(reason) => formatter.write_str(reason),
        }
    }
}

pub(crate) fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .http1_only()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("a client without files or certificates of its own")
}

/// Open a websocket at `url` (`wss://` or `ws://`) with the key in `header`.
pub(crate) async fn open(
    http: &reqwest::Client,
    url: &str,
    query: &[(&str, &str)],
    (header, key): (HeaderName, &str),
) -> Result<Socket, NotOpened> {
    // `reqwest` knows the address by its HTTP name: `wss://` is `https://`.
    let address = match url.strip_prefix("ws") {
        Some(rest) => format!("http{rest}"),
        None => url.to_string(),
    };
    let mut key = HeaderValue::from_str(key).map_err(|_| NotOpened::BadKey)?;
    key.set_sensitive(true);
    let websocket_key = generate_key();
    let response = http
        .get(address)
        .query(query)
        .header(header, key)
        .header(CONNECTION, "Upgrade")
        .header(UPGRADE, "websocket")
        .header(SEC_WEBSOCKET_VERSION, "13")
        .header(SEC_WEBSOCKET_KEY, &websocket_key)
        .send()
        .await
        .map_err(unreachable)?;
    let status = response.status();
    if status != StatusCode::SWITCHING_PROTOCOLS {
        let body = response.text().await.unwrap_or_default();
        return Err(NotOpened::Refused { status, body });
    }
    let expected = derive_accept_key(websocket_key.as_bytes());
    if response
        .headers()
        .get(SEC_WEBSOCKET_ACCEPT)
        .is_none_or(|accept| accept.as_bytes() != expected.as_bytes())
    {
        return Err(NotOpened::Unreachable("not a websocket".to_string()));
    }
    let stream = response.upgrade().await.map_err(unreachable)?;
    Ok(WebSocketStream::from_raw_socket(stream, Role::Client, None).await)
}

/// Without the address, which is long, is known, and comes before the cause.
fn unreachable(error: reqwest::Error) -> NotOpened {
    NotOpened::Unreachable(in_full(&error.without_url()))
}

/// An error with its causes. `reqwest` keeps the one that matters ("connection
/// refused") a level or two down.
pub(crate) fn in_full(error: &dyn std::error::Error) -> String {
    let mut words = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        words = format!("{words}: {error}");
        cause = error.source();
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::{BackendsConfig, BackendsOptions, Environment},
        events::backend_channel,
        runtime::BackendRuntime,
        stt_realtime::RealtimeSttHandle,
        testing::{MockVoices, VoiceScript},
        tts_elevenlabs::ElevenLabsTts,
    };
    use cathedral_sim::{ActorId, SpeechEventId, TtsBackendKind, TtsRequest, TtsSpeaker};
    use std::{collections::BTreeMap, path::PathBuf, sync::Mutex};
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;

    /// Everything any crate logs, down to `trace`: what `RUST_LOG=trace` puts
    /// into the terminal and into `logs.jsonl`.
    struct Everything(Mutex<String>);

    impl log::Log for Everything {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            let line = format!("{} {}\n", record.target(), record.args());
            self.0.lock().expect("the log").push_str(&line);
        }

        fn flush(&self) {}
    }

    static LOGGED: Everything = Everything(Mutex::new(String::new()));

    #[test]
    fn no_key_reaches_the_log_even_at_trace() {
        const VOICES: &str = "xi-secret-of-the-voices";
        const MICROPHONE: &str = "sk-secret-of-the-microphone";
        const TUNGSTENITE: &str = "sk-given-to-tungstenite";
        log::set_logger(&LOGGED).expect("no other test takes the log");
        log::set_max_level(log::LevelFilter::Trace);

        let server = MockVoices::start(vec![VoiceScript::speaking(&[1])]);
        let url = server.url();
        let vars: BTreeMap<String, String> = [
            ("ELEVENLABS_API_KEY", VOICES),
            ("ELEVENLABS_TTS_URL", url.as_str()),
            ("OPENAI_API_KEY", MICROPHONE),
            ("STT_REALTIME_URL", url.as_str()),
        ]
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
        let settings = BackendsConfig::resolve(
            &Environment::from_map(vars),
            &BackendsOptions {
                dotenv_path: None,
                workers_dir: PathBuf::from("/nonexistent"),
                uv_binary: "uv".to_string(),
                fake_mode: false,
            },
        )
        .speech;
        let runtime = BackendRuntime::new().expect("runtime");

        // The voices…
        let voices = ElevenLabsTts::new(&settings);
        let line = TtsRequest {
            event_id: SpeechEventId("speech-1".to_string()),
            text: "Who goes there?".to_string(),
            how: None,
            voice_key: "sven".to_string(),
            speaker: TtsSpeaker {
                actor_id: ActorId::from_raw("sv3n1"),
                gender: None,
                age: None,
            },
            kind: TtsBackendKind::Cloud,
        };
        runtime.block_on(voices.speak(&line, tokio::time::Instant::now(), |_| {}));
        // …the microphone…
        let (sender, _events) = backend_channel();
        let ear = RealtimeSttHandle::connect(&runtime, &settings, sender).expect("a key");
        assert!(ear.begin("one.wav"));
        server.wait_until("the microphone", |asked| {
            asked.len() > 1 && !asked[1].messages.is_empty()
        });
        // …and tungstenite's own client, to show that this test can see a leak.
        runtime.block_on(async {
            let mut request = url.as_str().into_client_request().expect("an address");
            let key = HeaderValue::from_static(TUNGSTENITE);
            request.headers_mut().insert("xi-api-key", key);
            tokio_tungstenite::connect_async(request)
                .await
                .expect("a websocket");
        });

        let asked = server.conversations();
        assert_eq!(asked[0].api_key.as_deref(), Some(VOICES));
        let bearer = format!("Bearer {MICROPHONE}");
        assert_eq!(
            asked[1].authorization,
            Some(bearer),
            "both keys were in use"
        );
        let logged = LOGGED.0.lock().expect("the log").clone();
        assert!(logged.contains(TUNGSTENITE), "the trap is there");
        assert!(!logged.contains(VOICES) && !logged.contains(MICROPHONE));
    }
}
