//! The voice of the cast: backend selection, the synthesis queue, and the
//! validation both providers share (`server.py:1819-1956`, `_queue_tts`).
//!
//! [`TtsEngine`] is the [`Tts`] the engine holds. Its one rule is D7: **submit
//! is synchronous and may refuse**. The conversation floor only waits for an
//! utterance whose synthesis was actually taken, so an accept/refuse that
//! arrived a frame later would either strand the floor (waiting for audio that
//! was never queued) or cut a line off mid-word. Everything after the accept is
//! asynchronous and arrives on the backend channel.
//!
//! The local voice runs on **one** worker thread, exactly like Python's
//! `_DaemonWorker`: the Pocket worker can only serve one request at a time. Each
//! cloud line is a task of its own, so the next one is made while a slow voice
//! still wakes. The game puts them in order: every piece of sound carries the id
//! of its line, and they are played one after the other, as they were said. A
//! line that is too slow is given up as sound (`tts_elevenlabs.rs`). Together they hold at most 32 lines beside
//! the one being spoken.

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    thread::JoinHandle,
};

use cathedral_sim::{
    SpeechError, SpeechEventId, StatusEvent, Subsystem, Tts, TtsBackendKind, TtsRequest,
    TtsSpeaker, TtsSubmitError,
};
use crossbeam_channel::{Sender, TrySendError, bounded};
use tokio::time::Instant;

use crate::{
    config::{LOGICAL_NPC_VOICES, SpeechSettings},
    events::{BackendEvent, BackendSender},
    runtime::BackendRuntime,
    tts_elevenlabs::{ElevenLabsTts, Spoken},
    tts_local::PocketTts,
};

/// `server.py:73` — the synthesis queue.
pub const TTS_QUEUE_CAPACITY: usize = 32;
/// `speech_client.py:95` — the cap the sim enforces on player speech too.
pub const MAX_SPEECH_TEXT_CHARS: usize = 500;

/// One decoded mono PCM chunk, ready for the game's streaming audio sink.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmChunk {
    pub seq: u32,
    pub sample_rate: u32,
    pub samples: Arc<[i16]>,
}

/// What a finished streaming synthesis produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamCompletion {
    pub chunk_count: u32,
    /// Time from request submission to the first decoded audio sample.
    pub first_chunk_ms: u32,
}

// ------------------------------------------------------------- shared checks

/// `_validate_tts_text` (`speech_client.py:92-107`).
///
/// `\n` and `\t` are allowed (they shape the reading, and the models take them);
/// `\r`, DEL and the C1 block are not — they are what a prompt-injection or a
/// broken decoder looks like. Rust has no lone surrogates, so that clause of the
/// Python predicate is structurally impossible here.
pub fn validate_tts_text(text: &str) -> Result<(), SpeechError> {
    if text.trim().is_empty() {
        return Err(SpeechError::new("speech text must not be empty"));
    }
    if text.chars().count() > MAX_SPEECH_TEXT_CHARS {
        return Err(SpeechError::new(
            "speech text exceeds the 500 character limit",
        ));
    }
    let has_control = text.chars().any(|character| {
        let code = character as u32;
        (code < 0x20 && character != '\n' && character != '\t') || (0x7F..=0x9F).contains(&code)
    });
    if has_control {
        return Err(SpeechError::new("speech text contains control characters"));
    }
    Ok(())
}

/// The logical voice key of one of the three NPCs, normalized
/// (`speech_client.py:116-120`). Pocket takes this key as-is — it resolves the
/// actual voice inside the worker.
pub fn logical_voice(voice_key: &str) -> Result<String, SpeechError> {
    let key = voice_key.trim().to_lowercase();
    if !LOGICAL_NPC_VOICES.contains(&key.as_str()) {
        return Err(SpeechError::new("unknown logical NPC voice"));
    }
    Ok(key)
}

// ------------------------------------------------------------------- the engine

enum Job {
    Synthesize(TtsRequest),
    /// Load the model before the first line, not during it.
    Warm,
}

type InFlight = Arc<Mutex<HashSet<SpeechEventId>>>;

/// The [`Tts`] the engine speaks through.
pub struct TtsEngine {
    runtime: Arc<BackendRuntime>,
    cloud: Arc<ElevenLabsTts>,
    local: Arc<PocketTts>,
    events: BackendSender,
    /// Work for the local voice.
    jobs: Sender<Job>,
    /// Event ids currently queued or synthesizing. Python reserved the output
    /// *path* (`<event_id>.wav`); in-process there is no file, but the same
    /// collision is still a bug worth refusing (`PathInUse`).
    in_flight: InFlight,
    worker: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for TtsEngine {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TtsEngine")
            .field("cloud", &self.cloud.available())
            .field("local", &self.local.available())
            .finish_non_exhaustive()
    }
}

impl TtsEngine {
    pub fn new(
        runtime: Arc<BackendRuntime>,
        settings: &SpeechSettings,
        events: BackendSender,
    ) -> Self {
        let cloud = Arc::new(ElevenLabsTts::new(settings));
        let local = Arc::new(PocketTts::new(settings, events.clone()));
        let (jobs, inbox) = bounded::<Job>(TTS_QUEUE_CAPACITY);
        let in_flight = InFlight::default();

        let worker = {
            let local = Arc::clone(&local);
            let in_flight = Arc::clone(&in_flight);
            let events = events.clone();
            std::thread::Builder::new()
                .name("cathedral-tts".to_string())
                .spawn(move || {
                    // The channel closing (the engine dropped) ends the thread.
                    for job in inbox {
                        match job {
                            Job::Warm => warm(&local, &events),
                            Job::Synthesize(request) => {
                                let outcome = local.synthesize_stream(
                                    &request.text,
                                    &request.voice_key,
                                    |chunk| publish_chunk(&events, &request.event_id, chunk),
                                );
                                finish(&events, &in_flight, &request.event_id, outcome);
                            }
                        }
                    }
                })
                .expect("a synthesis thread")
        };

        Self {
            runtime,
            cloud,
            local,
            events,
            jobs,
            in_flight,
            worker: Some(worker),
        }
    }

    /// Speak one line with the cloud voice, beside whatever else is spoken.
    fn speak_in_the_cloud(&self, request: TtsRequest) {
        let cloud = Arc::clone(&self.cloud);
        let events = self.events.clone();
        let in_flight = Arc::clone(&self.in_flight);
        let submitted = Instant::now();
        // The task holds no handle to the runtime: the last one must not be
        // dropped on one of the runtime's own threads.
        self.runtime.spawn(async move {
            let event_id = &request.event_id;
            let publish = |spoken| match spoken {
                Spoken::Sound(chunk) => publish_chunk(&events, event_id, chunk),
                Spoken::Over(outcome) => finish(&events, &in_flight, event_id, outcome),
            };
            cloud.speak(&request, submitted, publish).await;
        });
    }
}

/// `_warm_local_tts` (`server.py:1796-1817`): a warmup failure is a degraded
/// pill, never a dead engine — the player can still switch to cloud or off.
fn warm(local: &PocketTts, events: &BackendSender) {
    if let Err(error) = local.warm() {
        events.send(StatusEvent {
            subsystem: Subsystem::Tts,
            state: "degraded".to_string(),
            actor_id: None,
            message: Some(if error.presentable.is_empty() {
                "local Pocket TTS warmup failed".to_string()
            } else {
                error.presentable
            }),
            backend: Some("local".to_string()),
        });
    }
}

/// Sound reaches the game the moment it exists: this is the whole point of a
/// voice that streams.
fn publish_chunk(events: &BackendSender, event_id: &SpeechEventId, chunk: PcmChunk) {
    events.send(BackendEvent::TtsChunk {
        event_id: event_id.clone(),
        seq: chunk.seq,
        sample_rate: chunk.sample_rate,
        samples: chunk.samples,
    });
}

/// The **only** thing a finished synthesis publishes is its outcome.
///
/// Not a status: the terminal `tts` rows (`idle`, `degraded`, and the
/// "First cloud/local PCM in N ms" one) are the speech router's to emit, exactly as
/// they were `_poll_tts`'s in Python (`server.py:1854-1956`) and never the
/// driver's. Emitting them here as well doubled every row in `logs.jsonl` and
/// every HUD pill update. The driver still publishes its *own* lifecycle —
/// `loading` / `ready` / `synthesizing` from `worker.rs`, and the warmup
/// degrade above — which is what Python's driver queue published.
///
/// `TtsDone(Err)` is what releases the conversation floor (the engine turns it
/// into `TtsFailed`): a failed utterance must never hold the cast silent. A
/// stream that died halfway is a failure too: the game has played some of it.
fn finish(
    events: &BackendSender,
    in_flight: &InFlight,
    event_id: &SpeechEventId,
    outcome: Result<StreamCompletion, SpeechError>,
) {
    in_flight.lock().expect("tts in flight").remove(event_id);
    let event_id = event_id.clone();
    events.send(match outcome {
        Ok(completion) => BackendEvent::TtsStreamEnd {
            event_id,
            chunk_count: completion.chunk_count,
            first_chunk_ms: completion.first_chunk_ms,
        },
        Err(error) => BackendEvent::TtsDone {
            event_id,
            result: Err(error),
        },
    });
}

impl Tts for TtsEngine {
    fn available(&self, kind: TtsBackendKind) -> bool {
        match kind {
            TtsBackendKind::Cloud => self.cloud.available(),
            TtsBackendKind::Local => self.local.available(),
            TtsBackendKind::Off => false,
        }
    }

    /// Synchronous accept/refuse (D7). Every refusal is a `tts_failed` upstream,
    /// which releases the floor — the cast reads the line instead of speaking it.
    fn submit(&mut self, request: TtsRequest) -> Result<(), TtsSubmitError> {
        if !self.available(request.kind) {
            return Err(TtsSubmitError::Unavailable);
        }
        let event_id = request.event_id.clone();
        {
            let mut in_flight = self.in_flight.lock().expect("tts in flight");
            if in_flight.contains(&event_id) {
                return Err(TtsSubmitError::PathInUse);
            }
            // One is being spoken, and the rest wait for it.
            if in_flight.len() > TTS_QUEUE_CAPACITY {
                return Err(TtsSubmitError::QueueFull);
            }
            in_flight.insert(event_id.clone());
        }
        if request.kind == TtsBackendKind::Cloud {
            self.speak_in_the_cloud(request);
            return Ok(());
        }
        let refusal = match self.jobs.try_send(Job::Synthesize(request)) {
            Ok(()) => return Ok(()),
            Err(TrySendError::Full(_)) => TtsSubmitError::QueueFull,
            Err(TrySendError::Disconnected(_)) => TtsSubmitError::Unavailable,
        };
        self.in_flight
            .lock()
            .expect("tts in flight")
            .remove(&event_id);
        Err(refusal)
    }

    fn warm(&mut self, kind: TtsBackendKind) {
        if kind == TtsBackendKind::Local && self.available(kind) {
            // Queued rather than threaded: the warmup and the first utterance
            // share the one worker, so there is nothing to race.
            let _ = self.jobs.try_send(Job::Warm);
        }
    }

    fn prepare(&mut self, voice_key: &str, speaker: &TtsSpeaker) {
        let _within = self.runtime.handle().enter();
        self.cloud.prepare(voice_key, speaker);
    }
}

impl Drop for TtsEngine {
    fn drop(&mut self) {
        // Kill the child first: the worker thread may be blocked reading its
        // stdout, and closing that pipe is what unblocks it.
        self.local.close();
        // Closing the queue ends the thread once it has drained. Deliberately
        // **not** joined: a line that is still being made must not hold the
        // game's exit open (Python joined for 0.1 s and moved on for the same
        // reason). Cloud lines end with the runtime.
        let (dead, _) = bounded(0);
        drop(std::mem::replace(&mut self.jobs, dead));
        self.worker.take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::{BackendsConfig, BackendsOptions, Environment},
        events::backend_channel,
        testing::{MockVoices, VoiceScript},
        worker::tests::StubWorker,
    };
    use cathedral_sim::ActorId;
    use crossbeam_channel::Receiver;
    use std::{collections::BTreeMap, path::PathBuf, time::Duration};

    fn settings(pairs: &[(&str, &str)], workers_dir: PathBuf, uv: &str) -> SpeechSettings {
        let vars: BTreeMap<String, String> = pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect();
        BackendsConfig::resolve(
            &Environment::from_map(vars),
            &BackendsOptions {
                dotenv_path: None,
                workers_dir,
                uv_binary: uv.to_string(),
                fake_mode: false,
            },
        )
        .speech
    }

    fn event(sequence: i64) -> SpeechEventId {
        SpeechEventId(format!("speech-{sequence}"))
    }

    fn request(sequence: i64, kind: TtsBackendKind) -> TtsRequest {
        TtsRequest {
            event_id: event(sequence),
            text: "Two coppers, and not one less.".to_string(),
            how: None,
            voice_key: "sven".to_string(),
            speaker: TtsSpeaker {
                actor_id: ActorId::from_raw("sv3n1"),
                gender: Some("m".to_string()),
                age: Some(40),
            },
            kind,
        }
    }

    /// An engine with the mock for a cloud and no local worker.
    fn cloud_engine(server: &MockVoices) -> (TtsEngine, Receiver<BackendEvent>) {
        let (sender, events) = backend_channel();
        let speech = settings(
            &[
                ("ELEVENLABS_API_KEY", "xi-test"),
                ("ELEVENLABS_TTS_URL", &server.url()),
            ],
            PathBuf::from("/nonexistent"),
            "uv",
        );
        let runtime = BackendRuntime::new().expect("runtime");
        (TtsEngine::new(runtime, &speech, sender), events)
    }

    fn next(events: &Receiver<BackendEvent>) -> BackendEvent {
        events
            .recv_timeout(Duration::from_secs(10))
            .expect("a backend event")
    }

    /// The whole cloud path: submit accepts synchronously, PCM arrives first,
    /// and the keyed stream end arrives last. The terminal `tts` status still
    /// belongs to the speech router; a driver that also publishes one writes
    /// every row twice.
    #[test]
    fn a_cloud_utterance_streams_pcm_chunks_on_the_channel() {
        let server = MockVoices::start(vec![VoiceScript::speaking(&[100, -200])]);
        let (mut tts, events) = cloud_engine(&server);

        assert!(tts.available(TtsBackendKind::Cloud));
        assert!(!tts.available(TtsBackendKind::Local), "no worker script");
        assert!(!tts.available(TtsBackendKind::Off));

        tts.submit(request(1, TtsBackendKind::Cloud))
            .expect("accepted");

        let BackendEvent::TtsChunk {
            event_id,
            seq,
            sample_rate,
            samples,
        } = next(&events)
        else {
            panic!("expected the first cloud PCM");
        };
        assert_eq!(event_id, event(1));
        assert_eq!(seq, 0);
        assert_eq!(sample_rate, 24_000);
        assert_eq!(samples.as_ref(), &[100, -200]);
        assert!(matches!(
            next(&events),
            BackendEvent::TtsStreamEnd {
                event_id,
                chunk_count: 1,
                ..
            } if event_id == event(1)
        ));
        assert_eq!(
            events.recv_timeout(Duration::from_millis(200)),
            Err(crossbeam_channel::RecvTimeoutError::Timeout),
            "no second `idle` row behind the router's own",
        );
    }

    /// A provider failure must still release the floor: `TtsDone(Err)` is how —
    /// and it is the only thing published. The `degraded` pill is the router's.
    #[test]
    fn a_failed_utterance_reports_a_failure_the_floor_can_release() {
        let server = MockVoices::start(vec![VoiceScript::Refuse(503, "down")]);
        let (mut tts, events) = cloud_engine(&server);
        tts.submit(request(2, TtsBackendKind::Cloud))
            .expect("accepted");

        assert!(matches!(
            next(&events),
            BackendEvent::TtsDone { event_id, result } if event_id == event(2) && result.is_err()
        ));
        assert_eq!(
            events.recv_timeout(Duration::from_millis(200)),
            Err(crossbeam_channel::RecvTimeoutError::Timeout),
            "no second `degraded` row behind the router's own",
        );
    }

    /// The local voice streams: chunks first, stream end last, and the pill
    /// reports the number the local backend lives by.
    #[test]
    fn a_local_utterance_streams_pcm_chunks_and_a_stream_end() {
        let stub = StubWorker::new(
            "tts-engine",
            &[
                r#"{"type":"ready","sample_rate":24000}"#,
                r#"{"type":"chunk","request_id":1,"chunk_seq":0,"sample_rate":24000,"pcm_s16le_base64":"AAAAAA=="}
{"type":"chunk","request_id":1,"chunk_seq":1,"sample_rate":24000,"pcm_s16le_base64":"AQACAA=="}
{"type":"result","request_id":1,"chunk_count":2,"first_chunk_ms":187}"#,
            ],
        );
        let speech = settings(
            &[],
            stub.directory.clone(),
            &stub.program.display().to_string(),
        );
        std::fs::rename(&stub.script, speech.pocket_script()).expect("worker script");

        let runtime = BackendRuntime::new().expect("runtime");
        let (sender, events) = backend_channel();
        let mut tts = TtsEngine::new(runtime, &speech, sender);
        assert!(tts.available(TtsBackendKind::Local));

        tts.submit(request(3, TtsBackendKind::Local))
            .expect("accepted");

        let mut chunks = Vec::new();
        let mut stream_end = None;
        while stream_end.is_none() {
            match next(&events) {
                BackendEvent::TtsChunk {
                    event_id,
                    seq,
                    sample_rate,
                    samples,
                } => {
                    assert_eq!(event_id, event(3));
                    assert_eq!(sample_rate, 24_000);
                    chunks.push((seq, samples));
                }
                BackendEvent::TtsStreamEnd {
                    event_id,
                    chunk_count,
                    first_chunk_ms,
                } => {
                    assert_eq!(event_id, event(3));
                    stream_end = Some((chunk_count, first_chunk_ms));
                }
                BackendEvent::Status(_) => {}
                other => panic!("unexpected {other:?}"),
            }
        }
        assert_eq!(stream_end, Some((2, 187)));
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].0, 0);
        assert_eq!(chunks[1].1.as_ref(), &[1i16, 2], "decoded, not base64");
    }

    /// D7 in one test: the queue's capacity is enforced *at submit time*, because
    /// the floor decides whether to wait on that answer alone.
    #[test]
    fn submit_refuses_synchronously_when_the_queue_is_full() {
        // A provider that takes the connection and never says a word.
        let server = MockVoices::start(vec![VoiceScript::Silent]);
        let (mut tts, _events) = cloud_engine(&server);

        // No line is ever finished: thirty-two beside the one being spoken, and
        // no more.
        let mut accepted = 0;
        let mut refusals = Vec::new();
        for sequence in 0..(TTS_QUEUE_CAPACITY as i64 + 4) {
            match tts.submit(request(sequence, TtsBackendKind::Cloud)) {
                Ok(()) => accepted += 1,
                Err(error) => refusals.push(error),
            }
        }
        assert_eq!(accepted, TTS_QUEUE_CAPACITY + 1);
        assert!(!refusals.is_empty(), "the queue has a bottom");
        assert!(
            refusals
                .iter()
                .all(|error| *error == TtsSubmitError::QueueFull),
            "{refusals:?}"
        );
    }

    /// The same utterance twice is a bug in the caller, and a refusal here.
    #[test]
    fn the_same_event_cannot_be_synthesized_twice_at_once() {
        let server = MockVoices::start(vec![VoiceScript::Silent]);
        let (mut tts, _events) = cloud_engine(&server);

        tts.submit(request(7, TtsBackendKind::Cloud))
            .expect("accepted");
        assert_eq!(
            tts.submit(request(7, TtsBackendKind::Cloud)),
            Err(TtsSubmitError::PathInUse),
        );
    }

    /// The second line is ready while the first voice still wakes.
    #[test]
    fn two_lines_are_made_at_once() {
        let server = MockVoices::start(vec![
            VoiceScript::Silent,
            VoiceScript::speaking(&[7, 8, 9]),
        ]);
        let (mut tts, events) = cloud_engine(&server);
        tts.submit(request(1, TtsBackendKind::Cloud))
            .expect("accepted");
        server.wait_until("the first line", |asked| !asked.is_empty());
        tts.submit(request(2, TtsBackendKind::Cloud))
            .expect("accepted");

        assert!(matches!(
            next(&events),
            BackendEvent::TtsChunk { event_id, seq: 0, .. } if event_id == event(2)
        ));
        assert!(matches!(
            next(&events),
            BackendEvent::TtsStreamEnd { event_id, .. } if event_id == event(2)
        ));
    }

    /// A voice that sleeps for eight seconds is only read, whoever speaks after
    /// it is heard, and the next time it is awake.
    #[test]
    fn a_sleeping_voice_silences_nobody_and_wakes_where_nobody_hears_it() {
        let sound = |samples: &[i16]| {
            vec![
                crate::testing::audio(samples),
                serde_json::json!({"is_final_audio_for_turn": true}),
            ]
        };
        let sleeps = Duration::from_secs(8);
        let server = MockVoices::start(vec![
            VoiceScript::Asleep(sleeps, sound(&[1])),
            VoiceScript::Answer(sound(&[2])),
        ]);
        let (mut tts, events) = cloud_engine(&server);
        let began = Instant::now();
        let heard = |wanted: i64| {
            assert!(matches!(
                next(&events),
                BackendEvent::TtsChunk { event_id, .. } if event_id == event(wanted)
            ));
            assert!(matches!(
                next(&events),
                BackendEvent::TtsStreamEnd { event_id, .. } if event_id == event(wanted)
            ));
        };
        tts.submit(request(1, TtsBackendKind::Cloud))
            .expect("accepted");
        server.wait_until("the sleeper's line", |asked| !asked.is_empty());
        tts.submit(request(2, TtsBackendKind::Cloud))
            .expect("accepted");
        heard(2);

        // The sleeper is given up in good time, and the queue is told.
        let BackendEvent::TtsDone { event_id, result } = next(&events) else {
            panic!("the sleeping voice was heard");
        };
        assert_eq!(event_id, event(1));
        assert!(result.is_err());
        let waited = began.elapsed();
        assert!(waited >= Duration::from_millis(2_500) && waited < Duration::from_secs(5));

        // The connection stays until the voice has spoken, for nobody.
        server.wait_until("the end of the sleeper's line", |asked| asked[0].over);
        assert!(began.elapsed() >= sleeps, "it was let finish");
        assert!(events.try_recv().is_err(), "and nobody heard it");
        tts.submit(request(3, TtsBackendKind::Cloud))
            .expect("accepted");
        heard(3);
    }

    #[test]
    fn an_unavailable_backend_refuses_before_it_queues_anything() {
        let runtime = BackendRuntime::new().expect("runtime");
        let (sender, events) = backend_channel();
        // No key, no worker script: neither backend exists.
        let speech = settings(&[], PathBuf::from("/nonexistent"), "uv");
        let mut tts = TtsEngine::new(runtime, &speech, sender);

        assert_eq!(
            tts.submit(request(1, TtsBackendKind::Cloud)),
            Err(TtsSubmitError::Unavailable)
        );
        assert_eq!(
            tts.submit(request(1, TtsBackendKind::Local)),
            Err(TtsSubmitError::Unavailable)
        );
        assert_eq!(
            tts.submit(request(1, TtsBackendKind::Off)),
            Err(TtsSubmitError::Unavailable)
        );
        assert!(events.try_recv().is_err(), "a refusal emits nothing itself");
    }

    #[test]
    fn text_validation_is_the_python_predicate() {
        assert!(validate_tts_text("Hello").is_ok());
        assert!(
            validate_tts_text("two\nlines\tindented").is_ok(),
            "newline and tab pass"
        );
        assert!(validate_tts_text("").is_err());
        assert!(validate_tts_text("   ").is_err());
        assert!(
            validate_tts_text("bad\rreturn").is_err(),
            "carriage return does not"
        );
        assert!(validate_tts_text("bad\0nul").is_err());
        assert!(validate_tts_text("bad\u{7f}delete").is_err());
        assert!(validate_tts_text("bad\u{9f}c1").is_err());
        assert!(validate_tts_text(&"x".repeat(500)).is_ok());
        assert!(validate_tts_text(&"x".repeat(501)).is_err());
        // Unicode scalar values, not bytes: 500 é are 500 characters.
        assert!(validate_tts_text(&"é".repeat(500)).is_ok());
    }

    #[test]
    fn the_local_backend_knows_three_voices_by_name() {
        assert_eq!(logical_voice(" SVEN ").expect("a voice"), "sven");
        assert_eq!(logical_voice("ilse").expect("a voice"), "ilse");
        assert!(logical_voice("gandalf").is_err());
        assert!(logical_voice("").is_err());
    }
}
