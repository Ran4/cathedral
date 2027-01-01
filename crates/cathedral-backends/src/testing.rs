//! Stand-ins for the providers: a blocking, dependency-free HTTP mock, and
//! [`MockVoices`], the websocket the cloud voices speak through.
//!
//! Small on purpose: it speaks exactly the HTTP/1.1 subset reqwest emits
//! (request line, headers, `Content-Length` body) and answers a scripted list of
//! responses in order, recording what it received. That is enough to pin both
//! provider request bodies byte-for-byte and to count retries — and it costs no
//! dependency (a wiremock-class crate would pull a second async stack in).

#![cfg(test)]

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::{
    Message,
    handshake::server::{ErrorResponse, Request, Response},
};

#[derive(Debug, Clone)]
pub struct MockResponse {
    status: u16,
    body: Vec<u8>,
    retry_after: Option<String>,
    /// Accept the connection and never answer — for the in-flight/busy test.
    hang: bool,
    /// Promise the whole body but send only this many bytes of it, then hold
    /// the connection open — a provider that stalls mid-page.
    stall_after: Option<usize>,
}

impl MockResponse {
    pub fn retry_after(mut self, seconds: &str) -> Self {
        self.retry_after = Some(seconds.to_string());
        self
    }

    /// Advertise the whole body in `Content-Length`, send only its first
    /// `bytes`, and never finish: a client that insists on reading all of it
    /// waits out its timeout, one that stops early does not.
    pub fn stall_after(mut self, bytes: usize) -> Self {
        self.stall_after = Some(bytes);
        self
    }
}

#[derive(Debug, Clone)]
pub struct MockRequest {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl MockRequest {
    pub fn header(&self, name: &str) -> Option<String> {
        let name = name.to_lowercase();
        self.headers
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.clone())
    }

    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).expect("request body is JSON")
    }
}

pub struct MockServer {
    address: SocketAddr,
    requests: Arc<Mutex<Vec<MockRequest>>>,
    shutdown: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl MockServer {
    pub fn ok(body: &str) -> MockResponse {
        Self::status(200, body)
    }

    pub fn status(status: u16, body: &str) -> MockResponse {
        MockResponse {
            status,
            body: body.as_bytes().to_vec(),
            retry_after: None,
            hang: false,
            stall_after: None,
        }
    }

    pub fn hang() -> MockResponse {
        MockResponse {
            status: 200,
            body: Vec::new(),
            retry_after: None,
            hang: true,
            stall_after: None,
        }
    }

    /// Serve `responses` in order; any further request gets a 500.
    pub fn start(responses: Vec<MockResponse>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
        let address = listener.local_addr().expect("local address");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let shutdown = Arc::new(AtomicBool::new(false));

        let worker = {
            let requests = Arc::clone(&requests);
            let shutdown = Arc::clone(&shutdown);
            thread::spawn(move || {
                // Connections we deliberately never answer, kept open so the
                // client stays in flight instead of seeing an EOF.
                let mut hung = Vec::new();
                for stream in listener.incoming() {
                    if shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(mut stream) = stream else { break };
                    let Some(request) = read_request(&mut stream) else {
                        continue;
                    };
                    let index = {
                        let mut log = requests.lock().expect("request log");
                        log.push(request);
                        log.len() - 1
                    };
                    match responses.get(index) {
                        Some(response) if response.hang => hung.push(stream),
                        Some(response) => {
                            write_response(&mut stream, response);
                            if response.stall_after.is_some() {
                                hung.push(stream);
                            }
                        }
                        None => write_response(
                            &mut stream,
                            &MockServer::status(
                                500,
                                "{\"error\": \"mock server ran out of responses\"}",
                            ),
                        ),
                    }
                }
                drop(hung);
            })
        };

        Self {
            address,
            requests,
            shutdown,
            worker: Some(worker),
        }
    }

    /// `http://127.0.0.1:<port>/v1` — the `/v1` mirrors a real provider base URL,
    /// so the client's path building is exercised too.
    pub fn base_url(&self) -> String {
        format!("http://{}/v1", self.address)
    }

    pub fn request_count(&self) -> usize {
        self.requests.lock().expect("request log").len()
    }

    pub fn request(&self, index: usize) -> MockRequest {
        self.requests
            .lock()
            .expect("request log")
            .get(index)
            .cloned()
            .unwrap_or_else(|| panic!("no request #{index} was made"))
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        // Unblock `incoming()`, which is parked in accept().
        let _ = TcpStream::connect_timeout(&self.address, Duration::from_millis(200));
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn read_request(stream: &mut TcpStream) -> Option<MockRequest> {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("read timeout");

    let mut raw = Vec::new();
    let mut chunk = [0u8; 1024];
    let header_end = loop {
        if let Some(position) = find_header_end(&raw) {
            break position;
        }
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            return None;
        }
        raw.extend_from_slice(&chunk[..read]);
    };

    let head = String::from_utf8_lossy(&raw[..header_end]).to_string();
    let mut lines = head.split("\r\n");
    let mut request_line = lines.next()?.split_whitespace();
    let method = request_line.next()?.to_string();
    let path = request_line.next()?.to_string();

    let mut headers = Vec::new();
    for line in lines {
        if let Some((key, value)) = line.split_once(':') {
            headers.push((key.trim().to_lowercase(), value.trim().to_string()));
        }
    }

    let length: usize = headers
        .iter()
        .find(|(key, _)| key == "content-length")
        .and_then(|(_, value)| value.parse().ok())
        .unwrap_or(0);

    let mut body = raw[header_end + 4..].to_vec();
    while body.len() < length {
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..read]);
    }
    body.truncate(length);

    Some(MockRequest {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&body).to_string(),
    })
}

fn find_header_end(raw: &[u8]) -> Option<usize> {
    raw.windows(4).position(|window| window == b"\r\n\r\n")
}

fn write_response(stream: &mut TcpStream, response: &MockResponse) {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        response.status,
        reason(response.status),
        response.body.len(),
    );
    if let Some(retry_after) = &response.retry_after {
        head.push_str(&format!("Retry-After: {retry_after}\r\n"));
    }
    head.push_str("\r\n");
    let sent = response
        .stall_after
        .map_or(response.body.len(), |bytes| bytes.min(response.body.len()));
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&response.body[..sent]);
    let _ = stream.flush();
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Status",
    }
}

// ---------------------------------------------------------------- cloud voices

/// What the mock provider does with one connection.
#[derive(Debug, Clone)]
pub enum VoiceScript {
    /// Send these for every line, and stay for the next one.
    Answer(Vec<Value>),
    /// Send these for the first line, then drop the connection without a word.
    AnswerAndDrop(Vec<Value>),
    /// Turn the connection down before it is a websocket.
    Refuse(u16, &'static str),
    /// Take the line and never answer.
    Silent,
    /// Close as soon as the voice is named.
    HangUp,
    /// Send these for every line, but only after so long: a voice that sleeps.
    Asleep(Duration, Vec<Value>),
}

impl VoiceScript {
    /// One piece of sound and the end of the turn.
    pub fn speaking(samples: &[i16]) -> Self {
        Self::Answer(vec![
            audio(samples),
            json!({"is_final_audio_for_turn": true}),
        ])
    }

    pub fn error(error: &str, message: &str) -> Self {
        Self::Answer(vec![
            json!({"error": error, "message": message, "code": 1008}),
        ])
    }
}

/// A message with these samples in it.
pub fn audio(samples: &[i16]) -> Value {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    json!({"audio": STANDARD.encode(bytes), "alignment": null})
}

/// What one connection asked for.
#[derive(Debug, Clone, Default)]
pub struct MockConversation {
    /// Path and query.
    pub address: String,
    pub api_key: Option<String>,
    pub authorization: Option<String>,
    pub messages: Vec<Value>,
    /// The connection is closed, by whichever side.
    pub over: bool,
}

/// The Text to Dialogue websocket, on loopback. Connection N follows script N,
/// and those after the last script follow the last one.
pub struct MockVoices {
    address: SocketAddr,
    conversations: Arc<Mutex<Vec<MockConversation>>>,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl MockVoices {
    pub fn start(scripts: Vec<VoiceScript>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
        listener.set_nonblocking(true).expect("nonblocking");
        let address = listener.local_addr().expect("an address");
        let conversations: Arc<Mutex<Vec<MockConversation>>> = Arc::default();
        let (stop, stopped) = tokio::sync::oneshot::channel();
        let log = Arc::clone(&conversations);
        let worker = thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("the mock's runtime");
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener).expect("listener");
                let serve = async {
                    while let Ok((stream, _)) = listener.accept().await {
                        let index = {
                            let mut log = log.lock().expect("conversations");
                            log.push(MockConversation::default());
                            log.len() - 1
                        };
                        let script = scripts[index.min(scripts.len() - 1)].clone();
                        tokio::spawn(converse(stream, script, Arc::clone(&log), index));
                    }
                };
                tokio::select! {
                    () = serve => {}
                    _ = stopped => {}
                }
            });
        });
        Self {
            address,
            conversations,
            stop: Some(stop),
            worker: Some(worker),
        }
    }

    pub fn url(&self) -> String {
        format!("ws://{}/v1/text-to-dialogue/stream-input", self.address)
    }

    pub fn conversations(&self) -> Vec<MockConversation> {
        self.conversations.lock().expect("conversations").clone()
    }

    /// Block until what the provider has seen is so.
    pub fn wait_until(&self, what: &str, seen: impl Fn(&[MockConversation]) -> bool) {
        for _ in 0..2_000 {
            if seen(&self.conversations()) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("the provider never saw {what}");
    }
}

impl Drop for MockVoices {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

async fn converse(
    stream: tokio::net::TcpStream,
    script: VoiceScript,
    log: Arc<Mutex<Vec<MockConversation>>>,
    index: usize,
) {
    // The error type is tungstenite's, and as large as it is.
    #[allow(clippy::result_large_err)]
    let opening = |request: &Request, response: Response| {
        {
            let mut log = log.lock().expect("conversations");
            let header = |name: &str| {
                let value = request.headers().get(name)?;
                value.to_str().ok().map(str::to_string)
            };
            log[index].address = request.uri().to_string();
            log[index].api_key = header("xi-api-key");
            log[index].authorization = header("authorization");
        }
        let VoiceScript::Refuse(status, body) = &script else {
            return Ok(response);
        };
        let mut refusal = ErrorResponse::new(Some((*body).to_string()));
        *refusal.status_mut() = (*status).try_into().expect("an HTTP status");
        Err(refusal)
    };
    if let Ok(socket) = tokio_tungstenite::accept_hdr_async(stream, opening).await {
        answer(socket, &script, &log, index).await;
    }
    log.lock().expect("conversations")[index].over = true;
}

async fn answer(
    mut socket: tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>,
    script: &VoiceScript,
    log: &Mutex<Vec<MockConversation>>,
    index: usize,
) {
    while let Some(Ok(message)) = socket.next().await {
        let Message::Text(text) = message else {
            continue;
        };
        let message: Value = serde_json::from_str(text.as_str()).expect("we only send JSON");
        let asked_for_sound = message["flush"] == true;
        log.lock().expect("conversations")[index]
            .messages
            .push(message);
        if matches!(script, VoiceScript::HangUp) {
            return;
        }
        if !asked_for_sound {
            continue;
        }
        let answers = match script {
            VoiceScript::Answer(answers) | VoiceScript::AnswerAndDrop(answers) => answers,
            VoiceScript::Asleep(wakes_after, answers) => {
                tokio::time::sleep(*wakes_after).await;
                answers
            }
            VoiceScript::Refuse(..) | VoiceScript::Silent | VoiceScript::HangUp => continue,
        };
        for answer in answers {
            if socket
                .send(Message::text(answer.to_string()))
                .await
                .is_err()
            {
                return;
            }
        }
        if matches!(script, VoiceScript::AnswerAndDrop(_)) {
            return;
        }
    }
}
