//! The cloud voices: ElevenLabs v4 Turbo over its Text to Dialogue websocket.
//!
//! One connection carries one voice. The first message names it, the next has
//! the line, and `flush` asks for the sound at once instead of after some forty
//! characters. What comes back is base64 of 16 bit mono at 24 kHz, until
//! `is_final_audio_for_turn`.
//! <https://elevenlabs.io/docs/eleven-api/guides/how-to/websockets/realtime-tdd.md>
//!
//! **The key.** It goes into one header (`websocket.rs`), and what the provider
//! says about a failure is scrubbed before anybody sees it.
//!
//! **Patience.** The game plays one line at a time, and a voice the account has
//! not used for a while takes 5–12 s to wake. A line that has not begun to sound
//! after two and a half seconds is given up as sound: it is read, and whoever is
//! next is heard. The request goes on where nobody hears it, so that the voice
//! is awake the next time that person speaks.
//!
//! **Held lines.** The connection to whoever the player is talking to is opened
//! before they answer and kept for as long as the talk goes on
//! (`held_lines.rs`). Anybody else's is opened for the one line.
//!
//! **Failures.** A line that fails before any of it was heard is tried once
//! more if the fault may pass. A voice the provider no longer has gives way to
//! the reserve. No credits, a refused key and a dead network put the cloud
//! voices to rest for a while, so that the lines of a whole street do not each
//! wait for the same answer. In every case the line stays on screen as text.

use std::{
    collections::HashSet,
    fmt,
    pin::pin,
    sync::{Arc, Mutex},
    time::Duration,
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use cathedral_sim::{SpeechError, TtsRequest, TtsSpeaker};
use futures_util::{SinkExt, StreamExt};
use reqwest::header::HeaderName;
use serde::Deserialize;
use serde_json::json;
use tokio::{
    sync::{Semaphore, mpsc},
    time::{Instant, sleep, sleep_until, timeout, timeout_at},
};
use tokio_tungstenite::tungstenite::Message;

use crate::{
    config::{NO_VOICE_KEY, Secret, SpeechSettings, timeout_duration},
    held_lines::{HOLD, HeldLines, hang_up},
    tts::{PcmChunk, StreamCompletion, validate_tts_text},
    voice_roster::{CastVoice, Casting, VoiceRoster},
    wav::MAX_PCM_CHUNK_BYTES,
    websocket::{self, NotOpened, Socket, in_full},
    worker::{log, truncate},
};

const SAMPLE_RATE: u32 = 24_000;
const MAX_CHUNK_SAMPLES: usize = MAX_PCM_CHUNK_BYTES / 2;
/// Three minutes. The longest line the city allows takes under one.
const MAX_LINE_SAMPLES: usize = SAMPLE_RATE as usize * 180;

/// How long a line may be waited for by those who would hear it.
const PATIENCE: Duration = Duration::from_millis(2_500);
/// How long the request itself may take to give a sound is
/// `SPEECH_TIMEOUT_SECONDS`, heard or not.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
/// Between two pieces of a line that has begun.
const STALL_TIMEOUT: Duration = Duration::from_secs(5);
/// The provider hangs up when it has heard nothing from us for twenty seconds,
/// also while it is the one speaking.
const KEEP_ALIVE: Duration = Duration::from_secs(8);
/// On a connection that was spoken on a moment ago, the end of that turn may
/// come after the next one has been asked for. How long a sound may follow it.
const AFTER_AN_OLD_END: Duration = Duration::from_secs(2);
const MAX_ATTEMPTS: u32 = 2;
const RETRY_PAUSE: Duration = Duration::from_millis(300);
/// A fault that took longer than this to show itself is not tried again: the
/// line would come too late to be an answer.
const RETRY_WITHIN: Duration = Duration::from_secs(2);
/// Lines made at once for somebody to hear, and lines that go on only to wake
/// their voice. The account allows 35 open connections.
const MAX_SESSIONS: usize = 8;
const MAX_WAKING: usize = 12;
/// How long the voices rest when only the account's owner can mend the fault.
const ACCOUNT_REST: Duration = Duration::from_secs(60);
/// The longest rest after a network fault; the first is two seconds.
const MAX_NETWORK_REST: Duration = Duration::from_secs(30);
/// What the player reads when `PATIENCE` has run out.
const TOO_LATE: &str = "No sound from ElevenLabs in time; the line is only read";
/// How much of what the provider said goes into the log.
const MAX_DETAIL_CHARS: usize = 200;

/// Above this share of full scale a raised sample is bent toward the ceiling
/// instead of being cut off by it.
const KNEE: f32 = 0.7;

// --------------------------------------------------------------------- faults

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FaultKind {
    OutOfCredits,
    KeyRefused,
    UnknownVoice,
    Busy,
    Unreachable,
    TimedOut,
    Dropped,
    Refused,
    BadAudio,
}

impl FaultKind {
    /// What the player reads, on the voice panel and in the toast.
    fn presentable(self) -> &'static str {
        match self {
            Self::OutOfCredits => "ElevenLabs is out of credits",
            Self::KeyRefused => "ElevenLabs refused ELEVENLABS_API_KEY",
            Self::UnknownVoice => "ElevenLabs no longer has this voice",
            Self::Busy => "ElevenLabs is busy",
            Self::Unreachable => "ElevenLabs cannot be reached",
            Self::TimedOut => "ElevenLabs sent no sound in time",
            Self::Dropped => "ElevenLabs broke off the line",
            Self::Refused => "ElevenLabs could not speak the line",
            Self::BadAudio => "ElevenLabs sent sound that cannot be played",
        }
    }

    fn may_pass(self) -> bool {
        matches!(self, Self::Busy | Self::Unreachable | Self::Dropped)
    }

    /// Reads a refusal. The words are the provider's machine-readable name for
    /// the fault and its message, which are not all documented, so several ways
    /// of saying the same thing count.
    fn of_refusal(status: Option<u16>, words: &str) -> Self {
        let words = words.to_ascii_lowercase();
        let says = |needles: &[&str]| needles.iter().any(|needle| words.contains(needle));
        if status == Some(402) || says(&["quota", "credit", "payment_required"]) {
            Self::OutOfCredits
        } else if matches!(status, Some(429 | 500..=599)) {
            // Before the voice: a service that is down says that voices are
            // unavailable, and no voice is lost by that.
            Self::Busy
        } else if words.contains("voice")
            && says(&[
                "not_found",
                "not found",
                "not_exist",
                "not exist",
                "invalid",
                "unavailable",
                "not available",
                "not allowed",
                "denied",
            ])
        {
            Self::UnknownVoice
        } else if matches!(status, Some(401 | 403))
            || says(&[
                "api_key",
                "api key",
                "authenti",
                "unauthorized",
                "permission",
            ])
        {
            Self::KeyRefused
        } else if says(&[
            "too_many",
            "concurrent",
            "rate_limit",
            "busy",
            "internal_error",
            "service_unavailable",
        ]) {
            Self::Busy
        } else {
            Self::Refused
        }
    }
}

/// What went wrong, and what the provider said about it. The detail is scrubbed
/// already and is for the log alone.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fault {
    kind: FaultKind,
    detail: String,
}

impl Fault {
    fn new(kind: FaultKind, detail: &str) -> Self {
        Self {
            kind,
            detail: detail.to_string(),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} ({})", self.kind.presentable(), self.detail)
    }
}

/// The pause after a fault that the next line would only meet again.
#[derive(Debug, Default)]
struct Rest {
    after: Option<(FaultKind, Instant)>,
    /// Outages in a row, and when the last was noted. A connection that opens
    /// ends them.
    network_faults: u32,
    noted: Option<Instant>,
}

impl Rest {
    fn current(&self, now: Instant) -> Option<FaultKind> {
        self.after
            .filter(|(_, until)| now < *until)
            .map(|(kind, _)| kind)
    }

    /// `asked` is when the line that met the fault was said. One outage is met by
    /// every line on its way, and is still one.
    fn note(&mut self, kind: FaultKind, asked: Instant, now: Instant) {
        let pause = match kind {
            FaultKind::OutOfCredits | FaultKind::KeyRefused => ACCOUNT_REST,
            FaultKind::Unreachable => {
                if self.noted.is_some_and(|noted| asked < noted) {
                    return;
                }
                self.noted = Some(now);
                self.network_faults = (self.network_faults + 1).min(5);
                Duration::from_secs(1 << self.network_faults).min(MAX_NETWORK_REST)
            }
            _ => return,
        };
        self.after = Some((kind, now + pause));
    }

    fn connected(&mut self) {
        self.network_faults = 0;
        self.noted = None;
        self.after
            .take_if(|(kind, _)| *kind == FaultKind::Unreachable);
    }
}

// ---------------------------------------------------------------------- sound

/// One sample at the loudness of its voice. Lowering is exact; raising bends
/// whatever would pass the ceiling, so a loud word in a quiet voice never
/// crackles.
fn level(sample: i16, factor: f32) -> i16 {
    if factor <= 1.0 {
        return (f32::from(sample) * factor).round() as i16;
    }
    let value = f32::from(sample) / 32_768.0 * factor;
    let size = value.abs();
    let size = if size <= KNEE {
        size
    } else {
        KNEE + (1.0 - KNEE) * ((size - KNEE) / (1.0 - KNEE)).tanh()
    };
    (size.copysign(value) * 32_767.0).round() as i16
}

/// One line on its way to the player.
struct Take<F> {
    submitted: Instant,
    on_chunk: F,
    factor: f32,
    /// Half a sample, when a message ended in the middle of one.
    half: Option<u8>,
    chunks: u32,
    samples: usize,
    connecting: Duration,
    first_sound: Option<Duration>,
}

impl<F: FnMut(PcmChunk)> Take<F> {
    fn new(submitted: Instant, on_chunk: F) -> Self {
        Self {
            submitted,
            on_chunk,
            factor: 1.0,
            half: None,
            chunks: 0,
            samples: 0,
            connecting: Duration::ZERO,
            first_sound: None,
        }
    }

    fn hear(&mut self, audio: &str) -> Result<(), Fault> {
        let bytes = STANDARD
            .decode(audio)
            .map_err(|_| Fault::new(FaultKind::BadAudio, "not base64"))?;
        let bytes: Vec<u8> = self.half.take().into_iter().chain(bytes).collect();
        let pairs = bytes.chunks_exact(2);
        self.half = pairs.remainder().first().copied();
        let samples: Vec<i16> = pairs
            .map(|pair| level(i16::from_le_bytes([pair[0], pair[1]]), self.factor))
            .collect();
        self.samples += samples.len();
        if self.samples > MAX_LINE_SAMPLES {
            return Err(Fault::new(FaultKind::BadAudio, "the line never ends"));
        }
        for chunk in samples.chunks(MAX_CHUNK_SAMPLES) {
            self.first_sound
                .get_or_insert_with(|| self.submitted.elapsed());
            (self.on_chunk)(PcmChunk {
                seq: self.chunks,
                sample_rate: SAMPLE_RATE,
                samples: chunk.into(),
            });
            self.chunks += 1;
        }
        Ok(())
    }

    fn seconds(&self) -> f64 {
        self.samples as f64 / f64::from(SAMPLE_RATE)
    }
}

/// Every message the provider sends is some of these fields.
#[derive(Debug, Default, Deserialize)]
struct ServerMessage {
    audio: Option<String>,
    is_final_audio_for_turn: Option<bool>,
    is_final: Option<bool>,
    error: Option<String>,
    message: Option<String>,
}

/// What a line gives: its sound, piece by piece, and then, once, how it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spoken {
    Sound(PcmChunk),
    Over(Result<StreamCompletion, SpeechError>),
}

/// What the provider is given to say. It takes a word between brackets as a
/// direction and does not read it aloud.
fn directed(request: &TtsRequest) -> String {
    match request.how {
        Some(how) => format!("[{}] {}", how.word(), request.text),
        None => request.text.clone(),
    }
}

// --------------------------------------------------------------------- client

/// The cloud TTS client.
pub struct ElevenLabsTts {
    http: reqwest::Client,
    api_key: Option<Secret>,
    url: String,
    model: String,
    first_sound_timeout: Duration,
    roster: &'static VoiceRoster,
    sessions: Semaphore,
    waking: Semaphore,
    rest: Mutex<Rest>,
    /// Voices the provider has said it no longer has.
    gone: Mutex<HashSet<String>>,
    lines: HeldLines,
}

impl fmt::Debug for ElevenLabsTts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ElevenLabsTts")
            .field("url", &self.url)
            .field("model", &self.model)
            .field("available", &self.available())
            .finish_non_exhaustive()
    }
}

impl ElevenLabsTts {
    pub fn new(settings: &SpeechSettings) -> Self {
        let cloud = &settings.elevenlabs;
        Self {
            http: websocket::client(),
            api_key: cloud.api_key.clone(),
            url: cloud.url.clone(),
            model: cloud.model.clone(),
            first_sound_timeout: timeout_duration(settings.timeout_seconds),
            roster: VoiceRoster::shipped(),
            sessions: Semaphore::new(MAX_SESSIONS),
            waking: Semaphore::new(MAX_WAKING),
            rest: Mutex::default(),
            gone: Mutex::default(),
            lines: HeldLines::new(HOLD),
        }
    }

    /// Whether there is a key. The network is not asked.
    pub fn available(&self) -> bool {
        self.api_key.is_some()
    }

    /// Somebody the player is talking to will answer: hold a line open to their
    /// voice. Said again every few seconds for as long as the talk goes on. To be
    /// called within the runtime.
    pub fn prepare(self: &Arc<Self>, logical_voice: &str, speaker: &TtsSpeaker) {
        let resting = self.rest.lock().expect("rest").current(Instant::now());
        if !self.available() || resting.is_some() {
            return;
        }
        let voice_id = &self.casting(speaker, logical_voice).voice.voice.voice_id;
        let cloud = Arc::clone(self);
        let to = voice_id.clone();
        let asked = Instant::now();
        self.lines.hold(voice_id, async move {
            let opened = cloud.open(cloud.api_key.as_ref()?, &to).await;
            if let Err(fault) = &opened {
                // One try that failed ahead of time is no reason to silence
                // anybody. Whoever speaks tries for themselves.
                if fault.kind != FaultKind::Unreachable {
                    let mut rest = cloud.rest.lock().expect("rest");
                    rest.note(fault.kind, asked, Instant::now());
                }
                log("tts", &format!("no line held to voice {to}: {fault}"));
            }
            opened.ok()
        });
    }

    /// What somebody speaks with now that some voices may be gone.
    fn casting(&self, speaker: &TtsSpeaker, logical_voice: &str) -> Casting<'static> {
        let mut casting = self.roster.casting(speaker, logical_voice);
        let gone = self.gone.lock().expect("gone voices");
        if gone.contains(&casting.voice.voice.voice_id) {
            casting.voice = casting.reserve;
        }
        casting
    }

    /// One line. `submitted` is when the city said it, which is what every wait
    /// is counted from. The end may come before this returns: then the line was
    /// given up, and what goes on is the waking of its voice.
    pub async fn speak(
        &self,
        request: &TtsRequest,
        submitted: Instant,
        mut tell: impl FnMut(Spoken) + Send,
    ) {
        let too_late = submitted + PATIENCE;
        let who = format!("{} {}", request.event_id.0, request.speaker.actor_id);
        let given_up = || {
            // In an outage that is known the wait has a better reason, and the
            // player is not told two in turn.
            let outage = self.rest.lock().expect("rest").network_faults > 0;
            let reason = if outage {
                FaultKind::Unreachable.presentable()
            } else {
                TOO_LATE
            };
            Spoken::Over(Err(SpeechError::new(reason)))
        };
        let Ok(session) = timeout_at(too_late, self.sessions.acquire()).await else {
            log(
                "tts",
                &format!("{who}: only read, for {MAX_SESSIONS} others were being made"),
            );
            return tell(given_up());
        };
        let (sounds, mut heard) = mpsc::unbounded_channel();
        let mut making = pin!(self.make(request, submitted, sounds));
        let mut patience = pin!(sleep_until(too_late));
        let mut begun = false;
        let outcome = loop {
            tokio::select! {
                biased;
                Some(chunk) = heard.recv() => {
                    begun = true;
                    tell(Spoken::Sound(chunk));
                }
                outcome = &mut making => break outcome,
                () = &mut patience, if !begun => {
                    tell(given_up());
                    log(
                        "tts",
                        &format!(
                            "{who}: only read, for there was no sound after {} ms; the voice is \
                             left to wake",
                            PATIENCE.as_millis(),
                        ),
                    );
                    // It no longer takes a place from those who can be heard.
                    drop(session);
                    heard.close();
                    if let Ok(_waking) = self.waking.try_acquire() {
                        let _ = making.await;
                    }
                    return;
                }
            }
        };
        while let Ok(chunk) = heard.try_recv() {
            tell(Spoken::Sound(chunk));
        }
        tell(Spoken::Over(outcome));
    }

    /// Have one line made, handing on each piece of sound as it arrives, whether
    /// or not anybody still waits for it.
    async fn make(
        &self,
        request: &TtsRequest,
        submitted: Instant,
        sounds: mpsc::UnboundedSender<PcmChunk>,
    ) -> Result<StreamCompletion, SpeechError> {
        validate_tts_text(&request.text)?;
        let words = directed(request);
        let Some(key) = &self.api_key else {
            return Err(SpeechError::new(NO_VOICE_KEY));
        };
        let who = format!("{} {}", request.event_id.0, request.speaker.actor_id);
        let resting = self.rest.lock().expect("rest").current(Instant::now());
        if let Some(kind) = resting {
            let reason = kind.presentable();
            log(
                "tts",
                &format!("{who}: not spoken, the cloud voices rest: {reason}"),
            );
            return Err(SpeechError::new(reason));
        }

        let Casting { mut voice, reserve } = self.casting(&request.speaker, &request.voice_key);
        let mut take = Take::new(submitted, |chunk| {
            let _ = sounds.send(chunk);
        });
        let mut attempts = 0;
        let outcome = loop {
            attempts += 1;
            let began = Instant::now();
            match self.perform(key, voice, &words, &mut take).await {
                Ok(()) => break Ok(()),
                // What was heard once is not said again.
                Err(fault) if take.first_sound.is_some() => break Err(fault),
                Err(fault) if fault.kind == FaultKind::UnknownVoice && voice.key != reserve.key => {
                    log(
                        "tts",
                        &format!(
                            "{who}: voice {} ({}) is gone, {} speaks instead: {}",
                            voice.key, voice.voice.voice_id, reserve.key, fault.detail
                        ),
                    );
                    let mut gone = self.gone.lock().expect("gone voices");
                    gone.insert(voice.voice.voice_id.clone());
                    voice = reserve;
                    attempts = 0;
                }
                Err(fault)
                    if fault.kind.may_pass()
                        && attempts < MAX_ATTEMPTS
                        && began.elapsed() < RETRY_WITHIN =>
                {
                    sleep(RETRY_PAUSE).await;
                }
                Err(fault) => break Err(fault),
            }
        };

        let spoken = format!("{who}: voice {} ({})", voice.key, voice.voice.voice_id);
        match (outcome, take.first_sound) {
            (Ok(()), Some(first_sound)) => {
                *self.rest.lock().expect("rest") = Rest::default();
                log(
                    "tts",
                    &format!(
                        "{spoken}, first sound after {} ms, {} ms of them to connect; {:.1} s of \
                         speech, {} characters{}",
                        first_sound.as_millis(),
                        take.connecting.as_millis(),
                        take.seconds(),
                        words.chars().count(),
                        request
                            .how
                            .map_or(String::new(), |how| format!(", {}", how.word())),
                    ),
                );
                Ok(StreamCompletion {
                    chunk_count: take.chunks,
                    first_chunk_ms: first_sound.as_millis().min(u128::from(u32::MAX)) as u32,
                })
            }
            (outcome, _) => {
                let fault = outcome
                    .err()
                    .unwrap_or_else(|| Fault::new(FaultKind::Refused, "no sound"));
                self.rest
                    .lock()
                    .expect("rest")
                    .note(fault.kind, submitted, Instant::now());
                log(
                    "tts",
                    &format!(
                        "{spoken} failed after {} ms and {:.1} s of speech: {fault}",
                        submitted.elapsed().as_millis(),
                        take.seconds(),
                    ),
                );
                Err(SpeechError::new(fault.kind.presentable()))
            }
        }
    }

    async fn perform<F: FnMut(PcmChunk)>(
        &self,
        key: &Secret,
        voice: CastVoice<'_>,
        text: &str,
        take: &mut Take<F>,
    ) -> Result<(), Fault> {
        let began = Instant::now();
        let voice_id = &voice.voice.voice_id;
        take.factor = 10f32.powf(voice.voice.gain_db / 20.0);
        let mut taken = self.lines.take(voice_id).await;
        if let Some(mut socket) = taken.socket.take() {
            take.half = None;
            take.connecting = began.elapsed();
            let said = self
                .say(&mut socket, voice_id, text, take, taken.old_end)
                .await;
            match said {
                Ok(()) => {
                    self.lines.give_back(voice_id, taken, socket);
                    return Ok(());
                }
                // The provider had hung up on a line that was only waiting. This
                // one has not been tried yet.
                Err(fault) if fault.kind == FaultKind::Dropped && take.first_sound.is_none() => {
                    hang_up(socket);
                }
                Err(fault) => {
                    hang_up(socket);
                    return Err(fault);
                }
            }
        }
        // Nothing is left over from an attempt that broke off.
        take.half = None;
        let mut socket = self.open(key, voice_id).await?;
        take.connecting = began.elapsed();
        let said = self.say(&mut socket, voice_id, text, take, false).await;
        if said.is_ok() {
            self.lines.give_back(voice_id, taken, socket);
        } else {
            hang_up(socket);
        }
        said
    }

    /// Open a connection that speaks with one voice.
    async fn open(&self, key: &Secret, voice_id: &str) -> Result<Socket, Fault> {
        let query = [
            ("model_id", self.model.as_str()),
            ("output_format", "pcm_24000"),
        ];
        let header = (HeaderName::from_static("xi-api-key"), key.expose());
        let opening = async {
            let mut socket = websocket::open(&self.http, &self.url, &query, header)
                .await
                .map_err(|error| Fault {
                    kind: match &error {
                        NotOpened::BadKey => FaultKind::KeyRefused,
                        NotOpened::Refused { status, body } => {
                            FaultKind::of_refusal(Some(status.as_u16()), body)
                        }
                        NotOpened::Unreachable(_) => FaultKind::Unreachable,
                    },
                    detail: self.scrub(&error.to_string()),
                })?;
            socket
                .send(Message::text(json!({"voices": [voice_id]}).to_string()))
                .await
                .map_err(|error| self.dropped(&error))?;
            Ok(socket)
        };
        let socket = timeout(CONNECT_TIMEOUT, opening)
            .await
            .unwrap_or_else(|_| Err(Fault::new(FaultKind::Unreachable, "no answer in time")))?;
        self.rest.lock().expect("rest").connected();
        Ok(socket)
    }

    /// Say one line on an open connection and hear it to its end. `old_end` says
    /// that the end of the line before it may still come.
    async fn say<F: FnMut(PcmChunk)>(
        &self,
        socket: &mut Socket,
        voice_id: &str,
        text: &str,
        take: &mut Take<F>,
        mut old_end: bool,
    ) -> Result<(), Fault> {
        let line = json!({
            "inputs": [{"text": format!("{text} "), "voice_id": voice_id, "new_turn": true}],
        });
        let mut deadline = Instant::now() + self.first_sound_timeout;
        for message in [line, json!({"flush": true})] {
            let sending = socket.send(Message::text(message.to_string()));
            match timeout_at(deadline, sending).await {
                Ok(Ok(())) => {}
                // The provider has hung up. Its reason is still to be read.
                Ok(Err(_)) => break,
                Err(_) => return Err(Fault::new(FaultKind::TimedOut, "the line was not taken")),
            }
        }

        let mut keep_alive = Instant::now() + KEEP_ALIVE;
        loop {
            let Ok(frame) = timeout_at(deadline.min(keep_alive), socket.next()).await else {
                if Instant::now() < deadline {
                    let message = json!({"keep_alive": true}).to_string();
                    // If this fails the next read says why.
                    let _ = timeout_at(deadline, socket.send(Message::text(message))).await;
                    keep_alive = Instant::now() + KEEP_ALIVE;
                    continue;
                }
                return Err(match take.first_sound {
                    None => Fault::new(FaultKind::TimedOut, "silence"),
                    Some(_) => Fault::new(FaultKind::Dropped, "it fell silent"),
                });
            };
            let raw = match frame {
                Some(Ok(Message::Text(raw))) => raw,
                Some(Ok(Message::Close(Some(close)))) if !close.reason.is_empty() => {
                    let fault = self.refusal(close.reason.as_str());
                    return Err(match fault.kind {
                        FaultKind::Refused => Fault {
                            kind: FaultKind::Dropped,
                            ..fault
                        },
                        _ => fault,
                    });
                }
                Some(Ok(Message::Close(_))) | None => {
                    return Err(Fault::new(FaultKind::Dropped, "the connection closed"));
                }
                Some(Ok(_)) => continue,
                Some(Err(error)) => return Err(self.dropped(&error)),
            };
            let message: ServerMessage = serde_json::from_str(raw.as_str())
                .map_err(|_| Fault::new(FaultKind::Refused, "an answer that cannot be read"))?;
            if let Some(error) = message.error {
                let words = format!("{error}: {}", message.message.unwrap_or_default());
                return Err(self.refusal(&words));
            }
            if let Some(audio) = message.audio.filter(|audio| !audio.is_empty()) {
                take.hear(&audio)?;
                deadline = Instant::now() + STALL_TIMEOUT.min(self.first_sound_timeout);
            }
            if message.is_final_audio_for_turn == Some(true) || message.is_final == Some(true) {
                if take.first_sound.is_some() {
                    return Ok(());
                }
                if !old_end {
                    return Err(Fault::new(FaultKind::Refused, "it ended without a sound"));
                }
                old_end = false;
                deadline = deadline.min(Instant::now() + AFTER_AN_OLD_END);
            }
        }
    }

    fn refusal(&self, words: &str) -> Fault {
        Fault {
            kind: FaultKind::of_refusal(None, words),
            detail: self.scrub(words),
        }
    }

    fn dropped(&self, error: &dyn std::error::Error) -> Fault {
        Fault {
            kind: FaultKind::Dropped,
            detail: self.scrub(&in_full(error)),
        }
    }

    /// The provider's words, fit for a log: without the key, on one line, short.
    fn scrub(&self, words: &str) -> String {
        let words = match &self.api_key {
            Some(key) => words.replace(key.expose(), "***"),
            None => words.to_string(),
        };
        let words: Vec<&str> = words.split_whitespace().collect();
        truncate(&words.join(" "), MAX_DETAIL_CHARS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::{BackendsConfig, BackendsOptions, Environment},
        runtime::BackendRuntime,
        testing::{MockVoices, VoiceScript, audio},
    };
    use cathedral_sim::{ActorId, Delivery, SpeechEventId, TtsBackendKind, TtsSpeaker};
    use serde_json::Value;
    use std::{collections::BTreeMap, path::PathBuf};

    const KEY: &str = "xi-never-in-a-log";

    fn client(url: &str, more: &[(&str, &str)]) -> ElevenLabsTts {
        let vars: BTreeMap<String, String> =
            [("ELEVENLABS_API_KEY", KEY), ("ELEVENLABS_TTS_URL", url)]
                .iter()
                .chain(more)
                .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
                .collect();
        let config = BackendsConfig::resolve(
            &Environment::from_map(vars),
            &BackendsOptions {
                dotenv_path: None,
                workers_dir: PathBuf::from("/nonexistent"),
                uv_binary: "uv".to_string(),
                fake_mode: false,
            },
        );
        ElevenLabsTts::new(&config.speech)
    }

    /// Renna Tapster, whose voice is `poppy` with `talia` in reserve.
    fn line(text: &str) -> TtsRequest {
        TtsRequest {
            event_id: SpeechEventId("speech-1".to_string()),
            text: text.to_string(),
            how: None,
            voice_key: "ilse".to_string(),
            speaker: TtsSpeaker {
                actor_id: ActorId::from_raw("gr8tp"),
                gender: Some("f".to_string()),
                age: Some(40),
            },
            kind: TtsBackendKind::Cloud,
        }
    }

    fn renna() -> (&'static str, &'static str) {
        let casting = VoiceRoster::shipped().casting(&line("").speaker, "ilse");
        (
            &casting.voice.voice.voice_id,
            &casting.reserve.voice.voice_id,
        )
    }

    type Heard = (Result<StreamCompletion, SpeechError>, Vec<PcmChunk>);

    fn speak(runtime: &Arc<BackendRuntime>, client: &ElevenLabsTts, text: &str) -> Heard {
        let mut chunks = Vec::new();
        let mut outcome = None;
        let line = line(text);
        let spoken = client.speak(&line, Instant::now(), |spoken| match spoken {
            Spoken::Sound(chunk) => chunks.push(chunk),
            Spoken::Over(end) => assert!(outcome.replace(end).is_none(), "it ends once"),
        });
        runtime.block_on(spoken);
        (outcome.expect("it ends"), chunks)
    }

    fn refused(outcome: Result<StreamCompletion, SpeechError>) -> String {
        outcome.expect_err("no voice").presentable
    }

    #[test]
    fn a_line_is_spoken_in_the_voice_of_whoever_says_it() {
        let server = MockVoices::start(vec![VoiceScript::Answer(vec![
            audio(&[1_000, -1_000]),
            audio(&[500]),
            json!({"is_final_audio_for_turn": true}),
        ])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = client(&server.url(), &[]);
        assert!(client.available());

        let (outcome, chunks) = speak(&runtime, &client, "Sit down, then.");
        let completion = outcome.expect("spoken");
        assert_eq!(completion.chunk_count, 2);
        assert_eq!(
            chunks.iter().map(|chunk| chunk.seq).collect::<Vec<_>>(),
            [0, 1]
        );
        assert!(chunks.iter().all(|chunk| chunk.sample_rate == 24_000));

        let asked = &server.conversations()[0];
        assert_eq!(
            asked.address,
            "/v1/text-to-dialogue/stream-input?model_id=eleven_v4_turbo&output_format=pcm_24000"
        );
        assert_eq!(asked.api_key.as_deref(), Some(KEY));
        let (voice, _) = renna();
        assert_eq!(
            asked.messages,
            [
                json!({"voices": [voice]}),
                json!({"inputs": [
                    {"text": "Sit down, then. ", "voice_id": voice, "new_turn": true}
                ]}),
                json!({"flush": true}),
            ],
            "the voice first, one line, and the sound at once"
        );
    }

    /// The direction goes first, between brackets, and costs no second message.
    #[test]
    fn a_direction_stands_before_the_words() {
        for how in Delivery::ALL {
            let server = MockVoices::start(vec![VoiceScript::speaking(&[1_000])]);
            let runtime = BackendRuntime::new().expect("runtime");
            let client = client(&server.url(), &[]);
            let line = TtsRequest {
                how: Some(how),
                ..line("Not here.")
            };
            runtime.block_on(client.speak(&line, Instant::now(), |_| {}));
            assert_eq!(
                server.conversations()[0].messages[1]["inputs"][0]["text"],
                format!("[{}] Not here. ", how.word())
            );
        }
    }

    /// Poppy is recorded 2 dB too loud, by the roster.
    #[test]
    fn every_voice_is_played_at_its_own_correction() {
        let server = MockVoices::start(vec![VoiceScript::speaking(&[10_000, -10_000])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let (_, chunks) = speak(&runtime, &client(&server.url(), &[]), "Two sparks.");
        assert_eq!(chunks[0].samples.as_ref(), &[7_943, -7_943]);
    }

    #[test]
    fn a_raised_voice_is_bent_and_never_cut() {
        assert_eq!(level(i16::MIN, 1.0), i16::MIN, "untouched at 0 dB");
        assert_eq!(level(12_345, 1.0), 12_345);
        assert_eq!(level(-20_000, 0.5), -10_000);
        // 8 dB, the largest in the roster.
        let factor = 10f32.powf(8.0 / 20.0);
        assert_eq!(
            level(4_000, factor),
            10_047,
            "below the knee it is a plain gain"
        );
        let raised: Vec<i16> = (0..=i16::MAX)
            .step_by(97)
            .map(|s| level(s, factor))
            .collect();
        assert!(
            raised.is_sorted(),
            "a louder sample never comes out quieter"
        );
        assert!(level(i16::MIN, factor) < -32_000);
        assert_eq!(level(20_000, factor), -level(-20_000, factor));
    }

    /// Nothing promises that a message ends on a whole sample.
    #[test]
    fn a_sample_split_between_two_messages_is_put_together() {
        let mut heard: Vec<i16> = Vec::new();
        let mut take = Take::new(Instant::now(), |chunk: PcmChunk| {
            heard.extend_from_slice(&chunk.samples);
        });
        for bytes in [&[0x01u8][..], &[0x02, 0x03], &[0x04]] {
            take.hear(&STANDARD.encode(bytes)).expect("sound");
        }
        assert!(take.hear("not base64!").is_err());
        assert_eq!(take.chunks, 2);
        assert_eq!(heard, [0x0201, 0x0403]);
    }

    /// A sigh that comes out as nothing must not hold up whoever speaks next.
    #[test]
    fn a_line_that_ends_without_a_sound_is_over_at_once() {
        let server = MockVoices::start(vec![VoiceScript::Answer(vec![
            json!({"is_final_audio_for_turn": true}),
        ])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let began = Instant::now();
        let (outcome, chunks) = speak(&runtime, &client(&server.url(), &[]), "Hm.");
        assert_eq!(refused(outcome), "ElevenLabs could not speak the line");
        assert!(chunks.is_empty() && began.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_voice_that_is_gone_gives_way_to_the_reserve() {
        let server = MockVoices::start(vec![
            VoiceScript::error("voice_not_found", "A voice with that ID was not found."),
            VoiceScript::speaking(&[1]),
        ]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = client(&server.url(), &[]);
        assert!(speak(&runtime, &client, "Who goes?").0.is_ok());
        assert!(speak(&runtime, &client, "Who goes?").0.is_ok());

        let (voice, reserve) = renna();
        let asked: Vec<Value> = server
            .conversations()
            .iter()
            .map(|conversation| conversation.messages[0]["voices"][0].clone())
            .collect();
        assert_eq!(
            asked,
            [voice, reserve, reserve],
            "asked for once, not every time"
        );
    }

    #[test]
    fn when_the_reserve_is_gone_too_the_line_stays_text() {
        let server = MockVoices::start(vec![VoiceScript::error("voice_not_found", "Gone.")]);
        let runtime = BackendRuntime::new().expect("runtime");
        let (outcome, _) = speak(&runtime, &client(&server.url(), &[]), "Who goes?");
        assert_eq!(refused(outcome), "ElevenLabs no longer has this voice");
        assert_eq!(server.conversations().len(), 2);
    }

    /// Runs `prepare` the way the engine's thread does.
    fn prepare(runtime: &Arc<BackendRuntime>, client: &Arc<ElevenLabsTts>, speaker: &TtsSpeaker) {
        let _within = runtime.handle().enter();
        client.prepare("ilse", speaker);
    }

    fn somebody(id: &str) -> TtsSpeaker {
        TtsSpeaker {
            actor_id: ActorId::from_raw(id),
            gender: Some("f".to_string()),
            age: Some(40),
        }
    }

    /// The whole of M1: opened before the answer, and one connection for the
    /// whole talk. The provider ends each turn twice here, which is the worst it
    /// could do to a line that is spoken on again.
    #[test]
    fn a_talk_is_held_on_one_line_opened_ahead() {
        let end = json!({"is_final_audio_for_turn": true});
        let turn = vec![audio(&[1]), end.clone(), end];
        let server = MockVoices::start(vec![VoiceScript::Answer(turn)]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = Arc::new(client(&server.url(), &[]));
        let renna = line("").speaker;
        prepare(&runtime, &client, &renna);
        server.wait_until("the open line", |asked| {
            asked.first().is_some_and(|line| !line.messages.is_empty())
        });
        for said in ["Good day.", "And to you.", "Well then."] {
            prepare(&runtime, &client, &renna);
            let (outcome, chunks) = speak(&runtime, &client, said);
            assert_eq!((outcome.expect("spoken").chunk_count, chunks.len()), (1, 1));
        }
        let asked = server.conversations();
        assert_eq!(asked.len(), 1, "one connection for the talk");
        let lines = asked[0].messages.iter().filter(|m| m["inputs"].is_array());
        assert_eq!(lines.count(), 3);
        let named = asked[0].messages.iter().filter(|m| m["voices"].is_array());
        assert_eq!(named.count(), 1, "the voice is named once");
    }

    #[test]
    fn a_line_nobody_asks_for_any_more_is_hung_up() {
        let server = MockVoices::start(vec![VoiceScript::speaking(&[1])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let mut client = client(&server.url(), &[]);
        client.lines = HeldLines::new(Duration::from_millis(100));
        let client = Arc::new(client);
        prepare(&runtime, &client, &line("").speaker);
        server.wait_until("the end of the talk", |asked| {
            asked.first().is_some_and(|line| line.over)
        });
        // A new line is opened for whoever speaks after all.
        assert!(speak(&runtime, &client, "One more thing.").0.is_ok());
        assert_eq!(server.conversations().len(), 2);
    }

    #[test]
    fn a_held_line_the_provider_hung_up_on_is_opened_again() {
        let server = MockVoices::start(vec![VoiceScript::HangUp, VoiceScript::speaking(&[1])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = Arc::new(client(&server.url(), &[]));
        prepare(&runtime, &client, &line("").speaker);
        server.wait_until("the hang-up", |asked| {
            asked.first().is_some_and(|line| line.over)
        });
        assert!(speak(&runtime, &client, "Are you there?").0.is_ok());
        assert_eq!(server.conversations().len(), 2);
    }

    /// M0's rule holds on a line that was opened ahead as well.
    #[test]
    fn a_line_without_a_sound_is_over_at_once_on_a_held_line_too() {
        let end = json!({"is_final_audio_for_turn": true});
        let server = MockVoices::start(vec![VoiceScript::Answer(vec![end])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = Arc::new(client(&server.url(), &[]));
        prepare(&runtime, &client, &line("").speaker);
        let began = Instant::now();
        let (outcome, _) = speak(&runtime, &client, "Hm.");
        assert_eq!(refused(outcome), "ElevenLabs could not speak the line");
        assert!(began.elapsed() < AFTER_AN_OLD_END, "nobody waited for more");
        assert_eq!(server.conversations().len(), 1, "it was the held line");
    }

    /// A line that failed leaves nothing behind that stops the next one from
    /// being opened ahead.
    #[test]
    fn a_line_is_held_again_after_one_that_failed() {
        let server = MockVoices::start(vec![
            VoiceScript::Refuse(400, "no"),
            VoiceScript::Refuse(400, "no"),
            VoiceScript::speaking(&[1]),
        ]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = Arc::new(client(&server.url(), &[]));
        let renna = line("").speaker;
        prepare(&runtime, &client, &renna);
        server.wait_until("the first no", |asked| {
            asked.first().is_some_and(|line| line.over)
        });
        assert!(speak(&runtime, &client, "Hello?").0.is_err());
        assert_eq!(server.conversations().len(), 2);

        prepare(&runtime, &client, &renna);
        server.wait_until("a line opened ahead", |asked| {
            asked.len() == 3 && !asked[2].messages.is_empty()
        });
        assert!(speak(&runtime, &client, "Hello?").0.is_ok());
        assert_eq!(server.conversations().len(), 3, "and spoken on");
    }

    /// Two people can share a voice, and one line cannot carry both.
    #[test]
    fn two_people_with_one_voice_do_not_share_a_line() {
        let server = MockVoices::start(vec![VoiceScript::speaking(&[1])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = Arc::new(client(&server.url(), &[]));
        prepare(&runtime, &client, &line("").speaker);
        let (one, two) = (line("Two sparks."), line("Three."));
        let ends = Mutex::new(0);
        let count = |spoken| {
            if let Spoken::Over(end) = spoken {
                end.expect("spoken");
                *ends.lock().expect("ends") += 1;
            }
        };
        runtime.block_on(async {
            tokio::join!(
                client.speak(&one, Instant::now(), count),
                client.speak(&two, Instant::now(), count),
            )
        });
        assert_eq!(*ends.lock().expect("ends"), 2);
        assert_eq!(server.conversations().len(), 2);
    }

    #[test]
    fn a_player_who_greets_everybody_holds_three_lines_and_no_more() {
        let server = MockVoices::start(vec![VoiceScript::speaking(&[1])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let client = Arc::new(client(&server.url(), &[]));
        let mut voices = HashSet::new();
        for index in 0.. {
            let speaker = somebody(&format!("x{index:05}"));
            if !voices.insert(client.casting(&speaker, "ilse").voice.key) {
                continue;
            }
            prepare(&runtime, &client, &speaker);
            server.wait_until("the line", |asked| {
                asked.len() == voices.len() && !asked[voices.len() - 1].messages.is_empty()
            });
            if voices.len() == 5 {
                break;
            }
        }
        server.wait_until("two hang-ups", |asked| {
            asked.iter().filter(|line| line.over).count() == 2
        });
        let asked = server.conversations();
        assert!(asked[0].over && asked[1].over, "the oldest go first");
    }

    /// The provider may say it before the websocket or on it.
    #[test]
    fn running_out_of_credits_is_said_in_plain_words_and_not_asked_again_at_once() {
        for script in [
            VoiceScript::Refuse(
                401,
                r#"{"detail":{"status":"quota_exceeded","message":"You have 0 credits left"}}"#,
            ),
            VoiceScript::Refuse(402, "{}"),
            VoiceScript::error("quota_exceeded", "This request exceeds your quota."),
        ] {
            let server = MockVoices::start(vec![script]);
            let runtime = BackendRuntime::new().expect("runtime");
            let client = client(&server.url(), &[]);
            for _ in 0..3 {
                let (outcome, _) = speak(&runtime, &client, "Two sparks.");
                assert_eq!(refused(outcome), "ElevenLabs is out of credits");
            }
            assert_eq!(server.conversations().len(), 1, "the voices rest");
        }
    }

    #[test]
    fn the_voices_come_back_after_their_rest() {
        let now = Instant::now();
        let mut rest = Rest::default();
        assert_eq!(rest.current(now), None);
        rest.note(FaultKind::TimedOut, now, now);
        assert_eq!(
            rest.current(now),
            None,
            "one slow voice silences nobody else"
        );

        rest.note(FaultKind::OutOfCredits, now, now);
        assert_eq!(rest.current(now), Some(FaultKind::OutOfCredits));
        assert_eq!(rest.current(now + ACCOUNT_REST), None);

        let mut rest = Rest::default();
        let mut pauses = Vec::new();
        for minute in 0..6 {
            let at = now + Duration::from_secs(60 * minute);
            rest.note(FaultKind::Unreachable, at, at);
            // Another line, said before that was known, fails a little later.
            let late = at + Duration::from_secs(1);
            rest.note(FaultKind::Unreachable, at - Duration::from_millis(1), late);
            pauses.push((rest.after.expect("a rest").1 - at).as_secs());
        }
        assert_eq!(pauses, [2, 4, 8, 16, 30, 30]);
    }

    /// The words that were heard are kept, and are not said a second time.
    #[test]
    fn a_line_cut_off_in_the_middle_is_not_begun_again() {
        let server = MockVoices::start(vec![VoiceScript::AnswerAndDrop(vec![audio(&[1, 2])])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let (outcome, chunks) = speak(&runtime, &client(&server.url(), &[]), "I was about to—");
        assert_eq!(refused(outcome), "ElevenLabs broke off the line");
        assert_eq!(chunks.len(), 1);
        assert_eq!(server.conversations().len(), 1);
    }

    #[test]
    fn a_connection_lost_before_any_sound_is_tried_once_more() {
        let server = MockVoices::start(vec![
            VoiceScript::AnswerAndDrop(Vec::new()),
            VoiceScript::speaking(&[1]),
        ]);
        let runtime = BackendRuntime::new().expect("runtime");
        assert!(
            speak(&runtime, &client(&server.url(), &[]), "Well?")
                .0
                .is_ok()
        );
        assert_eq!(server.conversations().len(), 2);

        let server = MockVoices::start(vec![VoiceScript::AnswerAndDrop(Vec::new())]);
        let (outcome, _) = speak(&runtime, &client(&server.url(), &[]), "Well?");
        assert_eq!(refused(outcome), "ElevenLabs broke off the line");
        assert_eq!(server.conversations().len(), 2, "and only once");
    }

    #[test]
    fn a_voice_that_never_answers_is_given_up() {
        for (script, reason) in [
            (VoiceScript::Silent, "ElevenLabs sent no sound in time"),
            (
                VoiceScript::Answer(vec![audio(&[1, 2])]),
                "ElevenLabs broke off the line",
            ),
        ] {
            let server = MockVoices::start(vec![script]);
            let runtime = BackendRuntime::new().expect("runtime");
            let client = client(&server.url(), &[("SPEECH_TIMEOUT_SECONDS", "0.2")]);
            assert_eq!(refused(speak(&runtime, &client, "Hello?").0), reason);
        }
    }

    #[test]
    fn a_dead_network_costs_one_line_and_not_the_whole_street() {
        // Port 1, which no test and no ordinary program can listen to.
        let runtime = BackendRuntime::new().expect("runtime");
        let client = client("ws://127.0.0.1:1/voices", &[]);
        let (outcome, _) = speak(&runtime, &client, "Hello?");
        assert_eq!(refused(outcome), "ElevenLabs cannot be reached");
        let began = Instant::now();
        let (outcome, _) = speak(&runtime, &client, "Hello?");
        assert_eq!(refused(outcome), "ElevenLabs cannot be reached");
        assert!(began.elapsed() < RETRY_PAUSE, "it did not try");
    }

    #[test]
    fn nothing_unspeakable_becomes_a_paid_call() {
        let server = MockVoices::start(vec![VoiceScript::speaking(&[1])]);
        let runtime = BackendRuntime::new().expect("runtime");
        let without_a_key = client(&server.url(), &[("ELEVENLABS_API_KEY", " ")]);
        assert!(!without_a_key.available());
        let (outcome, _) = speak(&runtime, &without_a_key, "Hello?");
        assert_eq!(refused(outcome), NO_VOICE_KEY);

        let client = client(&server.url(), &[]);
        assert!(speak(&runtime, &client, "   ").0.is_err());
        assert!(speak(&runtime, &client, "bad\0nul").0.is_err());
        assert!(speak(&runtime, &client, &"x".repeat(501)).0.is_err());
        assert!(server.conversations().is_empty());
    }

    /// A provider that repeats the request back must not get the key printed.
    #[test]
    fn the_key_reaches_neither_the_player_nor_the_log() {
        let runtime = BackendRuntime::new().expect("runtime");
        let server = MockVoices::start(vec![VoiceScript::Refuse(
            400,
            r#"{"detail":"cannot use xi-never-in-a-log"}"#,
        )]);
        let client = client(&server.url(), &[]);
        let fault = runtime
            .block_on(client.open(&Secret::new(KEY), "abc"))
            .err()
            .expect("refused");
        assert!(fault.to_string().contains("cannot use ***"), "{fault}");
        assert!(!format!("{fault:?} {client:?}").contains(KEY));
        let (outcome, _) = speak(&runtime, &client, "Hello?");
        assert_eq!(refused(outcome), "ElevenLabs could not speak the line");

        // Not even when the cut falls in the middle of it.
        let long = format!("{}{KEY}", "x".repeat(MAX_DETAIL_CHARS - 5));
        assert!(!client.scrub(&long).contains("xi-"));
    }

    #[test]
    fn a_refusal_is_read_by_what_it_says() {
        use FaultKind::*;
        for (status, words, kind) in [
            (Some(401), "quota_exceeded", OutOfCredits),
            (None, "payment_required: Add credits", OutOfCredits),
            (Some(401), "invalid_api_key", KeyRefused),
            (
                Some(403),
                "missing_permissions: lacks voices_read",
                KeyRefused,
            ),
            (None, "authentication_required: Send a key", KeyRefused),
            (Some(404), "voice_not_found", UnknownVoice),
            (
                None,
                "invalid_request: The voice does not exist.",
                UnknownVoice,
            ),
            (Some(429), "", Busy),
            (None, "too_many_concurrent_requests", Busy),
            (Some(503), "the voice service is unavailable", Busy),
            (None, "invalid_request: malformed", Refused),
        ] {
            assert_eq!(
                FaultKind::of_refusal(status, words),
                kind,
                "{status:?} {words}"
            );
        }
    }
}
