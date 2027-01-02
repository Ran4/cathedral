//! The in-process actor authority: `cathedral_sim::Engine` pumped by a Bevy
//! system, wearing the bridge's clothes.
//!
//! It replaces the Python sidecar without touching a single consumer. The game
//! still sends [`BridgeCommand`]s down a bounded queue and still drains
//! [`BridgeEvent`]s from an inbox; the difference is that the other end of those
//! channels is now [`pump_local_engine`], a system running first in
//! `SmartActorSet::DrainBridge`, rather than a JSON-lines pipe to another
//! process (D8, D9).
//!
//! Per pump, in order:
//!
//! 1. drain the backends' completion channel (finished LLM turns, speech) and
//!    the fake cognition's staged replies → `EngineCommand`s;
//! 2. drain the game's command queue → `EngineCommand`s (this is the *same*
//!    ordered queue the microphone worker streams into, so `player_audio_end`
//!    still precedes `player_recording` — D27);
//! 3. `catch_unwind(Engine::poll)` — a panicked engine emits
//!    [`BridgeEvent::Disconnected`] and the game degrades exactly as it did
//!    when the sidecar died (D8, R23);
//! 4. hand each `EngineMessage` to the inbox as-is.
//!
//! Step 4 used to be an encoding step. It is not any more: with the sidecar
//! gone there is no wire, so the message the engine produced is the message the
//! ECS consumes — no envelope, no JSON, no sequence numbers to check.
//!
//! The engine is built on `Hello`, not at plugin build: `hello` *is* the first
//! spatial update (`server.py:826-828`), and the player's real spawn has to be
//! in the world before the first snapshot leaves it.
//!
//! A load during play (D06, D08 Q5) replaces the engine between two pumps: the
//! save thread reads and decodes the slot, the pump verifies it against the
//! running config, takes the old engine apart for its config, assets and
//! speech services, and restores the new one with a fresh cognition client on
//! a fresh channel. What the old engine still had out is inert: its LLM replies
//! land on a channel nobody reads, and the speech services tag everything with
//! the engine it was asked for ([`Generation`]).

use std::{
    cell::{Cell, RefCell},
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Instant,
};

use bevy::prelude::*;
use cathedral_backends::{
    BackendCapabilities, BackendEvent, BackendRuntime, BackendsConfig, BackendsHandle,
    BackendsOptions, HttpCognition, LlmConfigError, LlmSettings, NO_VOICE_KEY, PromptExchange,
    PromptLog, SessionDir, backend_channel,
    save::{self, HostSave, LoadOutcome, SaveGame, SaveWriter},
    world_data::load_world_seed,
};
use cathedral_sim::{
    ActorId as SimActorId, AreaMap, Capabilities, Cognition, CognitionBusy, Engine, EngineCommand,
    EngineConfig, EngineMessage, FakeCognition, ItemId as SimItemId, NavData, NullSight, Office,
    PollPart, PromptEnv, RequestId, ShelterMap, SoundCatalog, SpatialActorUpdate, SpeechEventId,
    SttBackendKind, SttSubmitError, Transcription, TranscriptionJobId, TranscriptionOutcome, Tts,
    TtsBackendKind, TtsOutcome, TtsRequest, TtsSpeaker, TtsSubmitError, Vec3 as SimVec3,
    WeatherConfig as SimWeatherConfig, WeatherMode, WorldClock, WorldSeed, sleep::STEP_SECONDS,
};
use crossbeam_channel::{Receiver, Sender, bounded, unbounded};

use super::{
    SmartActorsConfig,
    bridge::{
        BridgeCommand, BridgeEvent, BridgeHandle, BridgeInbox, COMMAND_QUEUE_CAPACITY,
        STREAM_SAMPLE_RATE, TranscriptionBackend, TtsBackend,
    },
    first_scene::{self, Standing},
    model::Position,
};
use crate::{
    config::WeatherSettings,
    ground::{City, Ground},
    nav_overlay::streets,
    dream::{Dream, is_on as is_dreamt},
    opening::{Opening, is_up},
    perf::{self, Probe},
    sleep::{NIGHT_BUDGET, Sleep},
};

/// The asset half of the sim's authored data. Assets and lore ship with the
/// repository, not the player's save, so both resolve against the crate root
/// rather than the working directory.
fn assets_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}

/// Save slots, beside the assets and for the same reason: resolved against the
/// crate root, not the working directory. Gitignored.
fn saves_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("saves")
}

/// Where the slots live, and the one the game starts from. Only the real
/// game's startup reads `CATHEDRAL_LOAD` (`main.rs`), so a test never boots
/// from whatever slot the developer's shell happens to name.
#[derive(Debug, Clone)]
pub struct SaveSettings {
    pub dir: PathBuf,
    pub boot_slot: Option<String>,
}

impl SaveSettings {
    /// F6 names the same slot in both cities. The one that climbs has a directory of
    /// its own, so nothing saved there is ever written over a save of the level one.
    pub fn in_city(mut self, city: City) -> Self {
        if city == City::Terraces {
            self.dir.push("terraces");
        }
        self
    }
}

impl Default for SaveSettings {
    fn default() -> Self {
        Self {
            dir: saves_dir(),
            boot_slot: None,
        }
    }
}

const SHELTERS_JSON: &str = include_str!("../../assets/world/shelters.json");

/// Owns the backends, and through them the session's private audio directory.
/// Dropping it stops the speech workers and removes the directory with
/// everything the microphone recorded into it — the sidecar's
/// `BridgeWorkerGuard` did the same, minus a child process to kill (D28).
#[derive(Resource)]
pub struct EngineGuard {
    /// `None` only when the backends could not start; the game then runs with
    /// the cast offline, which the HUD already knows how to say.
    _backends: Option<BackendsHandle>,
}

/// A [`FakeCognition`] the engine can own while the pump keeps draining it.
///
/// The fake completes synchronously into a staging buffer, so *somebody* has to
/// hand those completions back as commands. That somebody is the host — here,
/// as in `e2e_fake.rs` and the headless runner.
#[derive(Clone, Default)]
struct SharedCognition(Rc<RefCell<FakeCognition>>);

impl Cognition for SharedCognition {
    fn request(&mut self, prompt: String) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request(prompt)
    }

    fn request_with_budget(
        &mut self,
        prompt: String,
        max_output_tokens: Option<u32>,
    ) -> Result<RequestId, CognitionBusy> {
        self.0
            .borrow_mut()
            .request_with_budget(prompt, max_output_tokens)
    }

    /// Forwarded, not defaulted: the default refuses, and the fake completes
    /// synchronously, so an offline run exercises the whole night path.
    fn request_night(
        &mut self,
        prompt: String,
        max_output_tokens: Option<u32>,
    ) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request_night(prompt, max_output_tokens)
    }
}

/// How to give an engine a cognition client of its own. Every engine — the
/// first, and each one a load adopts — gets a fresh one on a fresh channel,
/// so a reply owed to a replaced engine has nowhere to land (D06). Nothing
/// restarts: the provider client shares the backends' runtime.
enum Minter {
    Fake,
    Provider {
        runtime: Arc<BackendRuntime>,
        llm: Result<LlmSettings, LlmConfigError>,
    },
}

/// Where the current engine's LLM replies arrive.
enum Replies {
    Fake(SharedCognition),
    Provider(Receiver<BackendEvent>),
}

impl Minter {
    fn mint(&self) -> (Box<dyn Cognition>, Replies) {
        match self {
            Self::Fake => {
                let fake = SharedCognition::default();
                (Box::new(fake.clone()), Replies::Fake(fake))
            }
            Self::Provider { runtime, llm } => {
                let (sender, replies) = backend_channel();
                let cognition = HttpCognition::new(Arc::clone(runtime), llm.clone(), sender);
                (Box::new(cognition), Replies::Provider(replies))
            }
        }
    }
}

/// Which engine the speech services are working for.
///
/// They outlive any one engine — they own the local speech workers, which a
/// load must not restart — and a restored engine's speech ids and
/// transcription jobs start again from the save, so a late voice or
/// transcript for the replaced world would otherwise be taken for one of its
/// successor's. Every submission is tagged with the current generation and
/// the pump hands an engine only outcomes carrying its own (D06).
#[derive(Clone, Default)]
struct Generation(Rc<Cell<u64>>);

/// Transcription job ids are small counters; the generation rides above them.
const JOB_ID_BITS: u32 = 40;

impl Generation {
    fn advance(&self) {
        self.0.set(self.0.get() + 1);
    }

    fn tag_event(&self, event_id: SpeechEventId) -> SpeechEventId {
        SpeechEventId(format!("{}#{}", event_id.0, self.0.get()))
    }

    fn untag_event(&self, event_id: SpeechEventId) -> Option<SpeechEventId> {
        let (event, generation) = event_id.0.rsplit_once('#')?;
        (generation.parse::<u64>().ok()? == self.0.get()).then(|| SpeechEventId(event.to_string()))
    }

    fn tag_job(&self, job: TranscriptionJobId) -> TranscriptionJobId {
        TranscriptionJobId((self.0.get() << JOB_ID_BITS) | (job.0 & ((1 << JOB_ID_BITS) - 1)))
    }

    fn untag_job(&self, job: TranscriptionJobId) -> Option<TranscriptionJobId> {
        (job.0 >> JOB_ID_BITS == self.0.get())
            .then_some(TranscriptionJobId(job.0 & ((1 << JOB_ID_BITS) - 1)))
    }

    /// `None`: the outcome belongs to a replaced engine. Realtime results are
    /// keyed by the microphone's recording names, which never repeat in a
    /// session, so they need no tag.
    fn untag_transcription(&self, outcome: TranscriptionOutcome) -> Option<TranscriptionOutcome> {
        match outcome {
            TranscriptionOutcome::Done { job, result } => Some(TranscriptionOutcome::Done {
                job: self.untag_job(job)?,
                result,
            }),
            realtime @ TranscriptionOutcome::Realtime(_) => Some(realtime),
        }
    }

    fn untag_tts(&self, outcome: TtsOutcome) -> Option<TtsOutcome> {
        Some(match outcome {
            TtsOutcome::Chunk {
                event_id,
                seq,
                sample_rate,
                samples,
            } => TtsOutcome::Chunk {
                event_id: self.untag_event(event_id)?,
                seq,
                sample_rate,
                samples,
            },
            TtsOutcome::StreamEnd {
                event_id,
                chunk_count,
                first_chunk_ms,
            } => TtsOutcome::StreamEnd {
                event_id: self.untag_event(event_id)?,
                chunk_count,
                first_chunk_ms,
            },
            TtsOutcome::Done { event_id, result } => TtsOutcome::Done {
                event_id: self.untag_event(event_id)?,
                result,
            },
        })
    }
}

/// The voice, tagging each line with the engine that asked for it. Every method
/// is forwarded, the defaulted one included.
struct TaggedTts {
    inner: Box<dyn Tts>,
    generation: Generation,
}

impl Tts for TaggedTts {
    fn available(&self, kind: TtsBackendKind) -> bool {
        self.inner.available(kind)
    }

    fn submit(&mut self, mut request: TtsRequest) -> Result<(), TtsSubmitError> {
        request.event_id = self.generation.tag_event(request.event_id);
        self.inner.submit(request)
    }

    fn warm(&mut self, kind: TtsBackendKind) {
        self.inner.warm(kind);
    }

    fn prepare(&mut self, voice_key: &str, speaker: &TtsSpeaker) {
        self.inner.prepare(voice_key, speaker);
    }
}

/// The ear, tagging each batch job with the engine that asked for it. Every
/// method is forwarded, the defaulted ones included.
struct TaggedTranscription {
    inner: Box<dyn Transcription>,
    generation: Generation,
}

impl Transcription for TaggedTranscription {
    fn available(&self, kind: SttBackendKind) -> bool {
        self.inner.available(kind)
    }

    fn submit_batch(
        &mut self,
        job: TranscriptionJobId,
        wav_path: PathBuf,
        kind: SttBackendKind,
    ) -> Result<(), SttSubmitError> {
        self.inner
            .submit_batch(self.generation.tag_job(job), wav_path, kind)
    }

    fn realtime_begin(&mut self, key: &str) -> bool {
        self.inner.realtime_begin(key)
    }

    fn realtime_append(&mut self, key: &str, samples: &[i16]) -> bool {
        self.inner.realtime_append(key, samples)
    }

    fn realtime_commit(&mut self, key: &str) -> bool {
        self.inner.realtime_commit(key)
    }

    fn realtime_clear(&mut self, key: &str) {
        self.inner.realtime_clear(key);
    }

    fn recording_seconds(&self, wav_path: &Path) -> Option<f64> {
        self.inner.recording_seconds(wav_path)
    }

    fn discard_recording(&mut self, wav_path: &Path) {
        self.inner.discard_recording(wav_path);
    }
}

/// Everything `Engine::new` needs, held until `Hello` brings the last piece:
/// where the player is standing.
struct EngineSeed {
    seed: WorldSeed,
    areas: AreaMap,
    catalog: SoundCatalog,
    prompts: PromptEnv,
    config: EngineConfig,
    capabilities: Capabilities,
    transcription: Box<dyn Transcription>,
    tts: Box<dyn Tts>,
    /// `CATHEDRAL_LOAD`'s slot, read and verified at build time — never in the
    /// pump. `Hello` then restores it instead of building a fresh world.
    loaded: Option<SaveGame>,
}

/// For measuring: with `CATHEDRAL_NO_VISITS=1` none of the extra residents goes on an errand
/// between the bells, and with `CATHEDRAL_NO_MUSIC=1` the players are silent.
fn measured(mut engine: Engine) -> Engine {
    if std::env::var_os("CATHEDRAL_NO_VISITS").is_some() {
        info!("[visits] CATHEDRAL_NO_VISITS: the extra residents stay at their places");
        engine.keep_residents_home();
    }
    if std::env::var_os("CATHEDRAL_NO_MUSIC").is_some() {
        info!("[music] CATHEDRAL_NO_MUSIC: nobody plays");
        engine.stop_the_music();
    }
    engine
}

/// The authority. A `NonSend` resource: `Engine` owns `Box<dyn Cognition>` and
/// friends, which are deliberately not `Send` (the sim is single-threaded by
/// construction — D22).
pub struct LocalEngine {
    seed: Option<EngineSeed>,
    engine: Option<Engine>,
    /// What the speech backends finish — transcripts, voices, worker status —
    /// arrives here (D7). The handle they hang off lives in the [`EngineGuard`],
    /// so a dropped guard stops them; this receiver then simply runs dry.
    completions: Option<Receiver<BackendEvent>>,
    /// The current engine's LLM replies: its own fake, or its own channel.
    replies: Option<Replies>,
    /// Makes each engine's cognition; `None` only when the backends never
    /// started.
    minter: Option<Minter>,
    /// The engine the speech services are currently working for.
    generation: Generation,
    prompt_log: PromptLog,
    commands: Receiver<BridgeCommand>,
    events: Sender<BridgeEvent>,
    /// A dead engine still drains its command queue (so producers never block)
    /// but never polls again.
    dead: bool,
    /// Added to the host clock before every poll. Zero for a fresh world; a
    /// restored one continues from the simulation time it was saved at, so
    /// `checkpoint.now - host elapsed at adoption` (D06: time with the game
    /// closed does not pass).
    time_offset: f64,
    /// The one thread saves are written and read on; `None` if it could not
    /// start.
    saves: Option<SaveWriter>,
    /// Why `CATHEDRAL_LOAD`'s slot was not loaded. The player hears it after the new
    /// city's first messages, whose own words would take its place on the screen.
    refusal: Option<String>,
    /// The ground under the drawn city. The sim is level, so every place it tells
    /// of is raised on the way out, and every place it is told lowered on the way
    /// in. Nothing else in the game does either.
    ground: Ground,
}

impl LocalEngine {
    /// Play in the city on this ground. Until somebody says so, it is the level one.
    pub(super) fn stand_on(&mut self, ground: Ground) {
        self.ground = ground;
    }

    /// Set the first scene of a new city. One from a save never reads the seed.
    pub(super) fn open_on(&mut self, scene: &[Standing]) {
        if let Some(seed) = &mut self.seed {
            first_scene::set(scene, &mut seed.seed);
        }
    }

    /// Street geometry is built before the handshake. Borrow the very
    /// same door nodes and resident paths that the round will use.
    pub(crate) fn navigation(&self) -> Option<&NavData> {
        self.world()
            .and_then(|world| world.nav.as_deref())
            .or_else(|| self.seed.as_ref()?.config.nav.as_deref())
    }

    /// The single parsed map moves from the pending seed into the live sim at
    /// handshake time. Debug rendering borrows it here instead of loading or
    /// maintaining another coordinate source.
    pub(super) fn area_map(&self) -> Option<&AreaMap> {
        self.engine
            .as_ref()
            .map(|engine| &engine.world().area_map)
            .or_else(|| self.seed.as_ref().map(|seed| &seed.areas))
    }

    /// The live simulation world, once the handshake has moved the pending seed
    /// into a running [`Engine`]. Borrowed for developer inspection (the
    /// character debug sheet) exactly as [`Self::area_map`] borrows the map: a
    /// view of the authoritative sim, never a copy. `None` until the engine is
    /// live — the seed alone has no characters — so the sheet simply shows
    /// nothing before the cast comes online.
    pub(crate) fn world(&self) -> Option<&cathedral_sim::World> {
        self.engine.as_ref().map(|engine| engine.world())
    }

    /// Who lets their work be to talk with the player, by the host clock that [`Self::pump`] gets.
    pub(crate) fn kept_from_work(&self, elapsed: f64) -> Option<&cathedral_sim::ActorId> {
        let engine = self.engine.as_ref()?;
        engine.kept_from_work(elapsed + self.time_offset)
    }

    /// What is being played in the city, and how far the clock that it goes by is ahead of that of
    /// the host.
    pub(crate) fn music(&self) -> Option<(&cathedral_sim::music::Music, f64)> {
        let world = self.world().filter(|world| !world.music.off)?;
        Some((&world.music, self.time_offset))
    }

    /// Who is at their place to play and has their hands at it.
    pub(crate) fn players_ready(&self, elapsed: f64) -> Vec<cathedral_sim::ActorId> {
        let Some((round, world)) = self.round().zip(self.world()) else {
            return Vec::new();
        };
        let ready = round.players_ready(world, self.kept_from_work(elapsed)).into_iter();
        ready.map(|(id, _)| id).collect()
    }

    /// Who in the room of the Hungry Ox can sing along, and whether with the voice of a man.
    pub(crate) fn ox_singers(&self, elapsed: f64) -> Vec<(cathedral_sim::ActorId, bool)> {
        let city = self.round().zip(self.world());
        city.map_or(Vec::new(), |(round, world)| {
            round.ox_singers(world, self.kept_from_work(elapsed))
        })
    }

    /// Let the swallows read ahead on the very sky that feeds the bridge.
    pub(crate) fn weather_timeline(&self) -> Option<&cathedral_sim::WeatherTimeline> {
        self.engine.as_ref().map(Engine::weather_timeline)
    }

    /// The daily round, borrowed exactly like [`Self::world`]. The character
    /// sheet reads errands and the bread board reads its resolved pitch and
    /// keeper. `None` until the engine is live.
    pub(crate) fn round(&self) -> Option<&cathedral_sim::Round> {
        self.engine.as_ref().map(|engine| engine.round())
    }

    /// The live world, mutably — **tests only**. The acceptance tests stage a
    /// world state (someone holding an item out to the player) that otherwise
    /// takes a scripted conversation and a scheduler turn to reach. Nothing in
    /// the game writes the world except through a command; keep it that way.
    #[cfg(test)]
    pub(super) fn world_mut(&mut self) -> Option<&mut cathedral_sim::World> {
        self.engine.as_mut().map(|engine| engine.world_mut())
    }

    /// Die exactly as a panicking poll does — **tests only**. [`Self::pump`]'s
    /// `catch_unwind` arm drops the engine and disconnects; a test that has to
    /// keep driving its own `App` afterwards cannot reach that arm (a real panic
    /// would have to come from inside the sim), and what the host does with a
    /// dead engine is precisely what wants covering.
    #[cfg(test)]
    pub(super) fn die_as_if_panicked(&mut self) {
        self.engine = None;
        self.fail("the actor engine panicked: staged by a test".to_string());
    }

    /// The current engine's fake cognition — **tests only**. A test keeps the
    /// replaced engine's to ask it for a reply after a load and prove that
    /// nothing in the new world hears it.
    #[cfg(test)]
    pub(super) fn fake_cognition(&self) -> Option<FakeHandle> {
        match &self.replies {
            Some(Replies::Fake(fake)) => Some(FakeHandle(fake.clone())),
            _ => None,
        }
    }
}

/// A fake cognition kept past its engine's replacement (tests only).
#[cfg(test)]
pub(super) struct FakeHandle(SharedCognition);

#[cfg(test)]
impl FakeHandle {
    /// Have the fake answer `prompt` as if its engine had asked: the reply is
    /// staged exactly where a real turn's would be.
    pub(super) fn reply_to(&self, prompt: &str) -> RequestId {
        self.0
            .0
            .borrow_mut()
            .request(prompt.to_string())
            .expect("the fake is never busy")
    }

    /// How many staged replies nobody has collected.
    pub(super) fn undelivered(&self) -> usize {
        self.0.0.borrow_mut().drain_completions().len()
    }
}

/// Start the engine and hand the ECS its resources.
///
/// Nothing here can fail loudly: a missing asset, an unusable temp directory or
/// a seed without a player all become a [`BridgeEvent::Disconnected`], which the
/// HUD already knows how to render as an offline cast.
pub fn spawn_in(
    city: City,
    config: &SmartActorsConfig,
    weather: &WeatherSettings,
    saves: &SaveSettings,
) -> (BridgeHandle, BridgeInbox, EngineGuard, LocalEngine) {
    let (commands_tx, commands_rx) = bounded(COMMAND_QUEUE_CAPACITY);
    // Unbounded, unlike the sidecar's 256-slot event queue: producer and
    // consumer are now the same schedule, one system apart. A bounded queue
    // could only ever deadlock the pump against itself.
    let (events_tx, events_rx) = unbounded();

    let session = SessionDir::create(&SessionDir::new_session_id()).ok();
    let runtime_dir = session
        .as_ref()
        .map_or_else(std::env::temp_dir, |session| session.path().to_path_buf());

    let mut engine = LocalEngine {
        seed: None,
        engine: None,
        completions: None,
        replies: None,
        minter: None,
        generation: Generation::default(),
        prompt_log: PromptLog::new(None, None),
        commands: commands_rx,
        events: events_tx.clone(),
        dead: false,
        time_offset: 0.0,
        saves: SaveWriter::spawn(saves.dir.clone())
            .inspect_err(|error| warn!("[save] {error}; saving is off"))
            .ok(),
        refusal: None,
        ground: Ground::default(),
    };
    let mut guard = EngineGuard { _backends: None };

    match build(city, config, weather, session) {
        Ok((mut seed, backends, minter, prompt_log)) => {
            if let Some(slot) = &saves.boot_slot {
                match load_slot(&saves.dir, slot, &seed.config, &seed.areas) {
                    Ok(game) => seed.loaded = Some(game),
                    Err(refusal) => engine.refusal = Some(refusal),
                }
            }
            engine.completions = Some(backends.events().clone());
            engine.seed = Some(seed);
            engine.minter = Some(minter);
            engine.prompt_log = prompt_log;
            guard._backends = Some(backends);
            // The handshake still opens with the same event, so mod.rs's
            // ProcessStarted arm (which answers with `Hello`) is untouched.
            let _ = events_tx.send(BridgeEvent::ProcessStarted);
        }
        Err(error) => {
            engine.dead = true;
            let _ = events_tx.send(BridgeEvent::Disconnected(error));
        }
    }

    (
        BridgeHandle::new(commands_tx, runtime_dir),
        BridgeInbox::new(events_rx),
        guard,
        engine,
    )
}

/// [`spawn_in`] the level city.
#[cfg(test)]
pub fn spawn(
    config: &SmartActorsConfig,
    weather: &WeatherSettings,
    saves: &SaveSettings,
) -> (BridgeHandle, BridgeInbox, EngineGuard, LocalEngine) {
    spawn_in(City::Level, config, weather, saves)
}

type Built = (EngineSeed, BackendsHandle, Minter, PromptLog);

/// Fill the streets: `config.ron: smart_actors.extra_ambient_npcs` generated
/// ambient citizens appended to the authored cast.
///
/// Off by default and *provably* off — a zero count returns the seed it was
/// handed, unvalidated and unallocated, so a stock run costs exactly what it
/// cost before the knob existed. Without a nav graph nobody walks anyway and
/// there is no walkable ground to stand a crowd on, so the count is refused
/// out loud rather than dropping twenty thousand people onto the origin.
fn with_extra_ambient(
    seed: WorldSeed,
    config: &SmartActorsConfig,
    nav: Option<&NavData>,
) -> Result<WorldSeed, String> {
    let (count, complaint) = config.extra_ambient_npcs();
    if let Some(complaint) = complaint {
        warn!("{complaint}");
    }
    if count == 0 {
        return Ok(seed);
    }
    let Some(nav) = nav else {
        warn!("extra_ambient_npcs is {count}, but the navigation graph did not load; no crowd");
        return Ok(seed);
    };
    let occupied: Vec<_> = seed.characters.iter().map(|c| c.position_m).collect();
    let crowd = cathedral_sim::generate_ambient(nav, count as usize, 0, &occupied, &[])?;
    info!(
        "[smart actors] crowd: requested {}, placed {}, unplaced {}; {} housed residents, {} hardship backgrounds, {} explicit workers (door cap {})",
        crowd.placement.requested,
        crowd.placement.placed,
        crowd.placement.unplaced,
        crowd.placement.housed,
        crowd.placement.hardship,
        crowd.placement.workers,
        crowd.placement.door_cap
    );
    let sheets = crowd.sheets;
    seed.with_extra_ambient(sheets)
        .map_err(|error| format!("invalid generated crowd: {error}"))
}

/// Load the assets, start the backends, and decide what this run can actually
/// do.
///
/// The capabilities are the probe's, unedited (`server.py:837-846`): a missing
/// `OPENAI_API_KEY` costs the player his microphone, a missing
/// `ELEVENLABS_API_KEY` costs the cast its cloud voices, and neither costs
/// anything else — cognition, the local Canary worker and the local Pocket
/// voice each stand or fall on their own. `fake_backend` replaces every
/// provider with an offline stand-in and therefore reports everything available.
fn build(
    city: City,
    config: &SmartActorsConfig,
    weather: &WeatherSettings,
    session: Option<SessionDir>,
) -> Result<Built, String> {
    let assets = assets_dir();
    let lore = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lore");
    let read = |relative: &str| -> Result<String, String> {
        let path = assets.join(relative);
        std::fs::read_to_string(&path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))
    };
    // The walkable graph the engine steps its movers on. A parse failure is not
    // fatal: the engine keeps `nav: None`, nobody walks, and the rest of the cast
    // is none the wiser — exactly the frozen-fixture default (engine.rs). Only
    // handing it a `Some` turns movement on (features/implemented/movement/02_navigation.md).
    //
    // Loaded before the seed because the generated crowd is placed *on* it: a
    // citizen with nowhere walkable to stand is a citizen inside a wall.
    let nav = match streets(city).and_then(|nav| nav.with_rooms(cathedral_sim::rooms::ROOMS_JSON)) {
        Ok(nav) => Some(Arc::new(nav)),
        Err(error) => {
            warn!("navigation graph did not load; NPCs will not walk: {error}");
            None
        }
    };
    let seed = load_world_seed(&assets, &lore)?;
    let seed = with_extra_ambient(seed, config, nav.as_deref())?;
    let areas = AreaMap::from_json_str(&read("world/areas.json")?)
        .map_err(|error| format!("invalid world areas: {error}"))?;
    let catalog = SoundCatalog::from_toml_str(&read("sounds/catalog.toml")?)
        .map_err(|error| format!("invalid sound catalog: {error}"))?;
    let prompts = PromptEnv::new(
        &read("prompts/turn.j2")?,
        &read("prompts/night.j2")?,
        &read("prompts/strings.toml")?,
    )
    .map_err(|error| format!("invalid prompt assets: {error}"))?;
    let case_packs = config
        .knowledge
        .case_packs
        .iter()
        .map(|path| read(path))
        .collect::<Result<Vec<_>, _>>()?;

    let options = BackendsOptions {
        uv_binary: config.uv_binary.clone(),
        fake_mode: config.fake_backend,
        ..BackendsOptions::default()
    };
    let backends_config = BackendsConfig::load(&options);
    let turn_delay_seconds = backends_config.npc_turn_delay_seconds;
    let backends = BackendsHandle::start(backends_config, session)
        .map_err(|error| format!("could not start the actor backends: {error}"))?;

    let minter = if config.fake_backend {
        Minter::Fake
    } else {
        Minter::Provider {
            runtime: Arc::clone(backends.runtime()),
            llm: backends.config().llm.clone(),
        }
    };
    // Real STT/TTS engines (or their offline stand-ins): the handle picks by
    // `fake_mode`, so this one call site is both modes.
    let transcription: Box<dyn Transcription> = backends.transcription();
    let tts: Box<dyn Tts> = backends.tts();
    let (capabilities, tts_startup_message) =
        engine_capabilities(backends.capabilities(), &config.tts_backend);

    let prompt_log = backends
        .prompt_log(crate::session_log::paths().map(|session| session.root.join("prompts")));

    let mut shelters = ShelterMap::from_json_str(SHELTERS_JSON)
        .map_err(|error| format!("invalid world shelters: {error}"))?;
    crate::city::configure_waiting_ground(&mut shelters)
        .map_err(|e| format!("invalid waiting ground: {e}"))?;
    let shelters = Arc::new(shelters);
    let weather_mode = WeatherMode::from_config_name(&weather.mode).unwrap_or_else(|| {
        warn!(
            "unknown weather.mode `{}` in config.ron; using timeline",
            weather.mode
        );
        WeatherMode::Timeline
    });
    let weather_frequency = if weather.frequency.is_finite() {
        weather.frequency.max(0.0)
    } else {
        warn!("non-finite weather.frequency in config.ron; using 1.0");
        1.0
    };

    let engine_config = EngineConfig {
        player_id: SimActorId::from_raw(PLAYER_ID),
        fake_mode: config.fake_backend,
        sounds_enabled: config.sounds.enabled,
        view_cone_degrees: f64::from(config.sounds.view_cone_degrees),
        sound_cooldown_seconds: f64::from(config.sounds.min_seconds_between_player_sounds),
        turn_delay_seconds,
        tts_selected: capabilities.tts_selected,
        voice_directions: config.voice_directions,
        tts_startup_message,
        stt_stream_grace_seconds: backends.stream_grace_seconds(),
        // The microphone worker writes its WAVs here (D28); the router names
        // them for the transcription backend, which is the only reader.
        runtime_dir: backends
            .runtime_dir()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
        // Unlike the tests and the headless runner, the game has a player who is
        // actually standing somewhere — so it is the one caller that gates idle
        // turns on where that is, and on whether anything has happened there.
        idle_mode: config.idle_cognition.mode(),
        stage: config.idle_cognition.stage(),
        idle_requires_news: config.idle_cognition.require_news,
        idle_curiosity: config.idle_cognition.curiosity(),
        // …and, for the same reason, the one caller with a night worth having:
        // the second lane spends its calls in the hours the player is somewhere
        // quiet, which only exists when there is a player (M6).
        night_office: config.night_office.config(),
        marks_enabled: config.marks.enabled,
        mark_kinds: cathedral_sim::marks::MarkKindSwitches {
            cross: config.marks.cross,
            tally: config.marks.tally,
            ward_sign: config.marks.ward_sign,
        },
        marks_decay_scale: config.marks.decay_scale,
        // What the city knows (`features/knowledge_and_rumor/`). Case packs
        // are the game host's one route for extra fact rows, because their
        // loader refuses a row this world cannot honour; the lenient
        // `fact_packs` seam stays the headless runner's.
        knowledge_enabled: config.knowledge.enabled,
        fact_packs: Vec::new(),
        case_packs,
        clock: WorldClock::new(
            config.clock.seconds_per_day,
            Office::from_config_name(&config.clock.start_office).unwrap_or_else(|| {
                warn!(
                    "unknown clock.start_office `{}` in config.ron; opening at Dayspring",
                    config.clock.start_office
                );
                Office::Dayspring
            }),
            config.clock.start_day,
            config.clock.night_brightness,
        ),
        ring_the_offices: config.clock.ring_the_offices,
        weather: SimWeatherConfig {
            enabled: weather.enabled,
            seed: weather.seed,
            mode: weather_mode,
            frequency: weather_frequency,
        },
        shelters,
        nav,
        ..EngineConfig::default()
    };

    Ok((
        EngineSeed {
            seed,
            areas,
            catalog,
            prompts,
            config: engine_config,
            capabilities,
            transcription,
            tts,
            loaded: None,
        },
        backends,
        minter,
        prompt_log,
    ))
}

/// `CATHEDRAL_LOAD=<slot>`: read, decode and verify the slot now, at engine
/// build time. A slot that cannot be read or does not fit this city is an
/// error in the log and a fresh world, never a dead cast. The error here is what
/// the player is told.
fn load_slot(
    dir: &Path,
    slot: &str,
    config: &EngineConfig,
    areas: &AreaMap,
) -> Result<SaveGame, String> {
    let started = Instant::now();
    let loaded = save::read_slot(dir, slot).and_then(|game| {
        game.checkpoint
            .verify(config, areas)
            .map(|()| game)
            .map_err(|error| error.to_string())
    });
    match loaded {
        Ok(game) => {
            let line = format!(
                "[save] loading slot {slot} ({}), read in {:.0} ms",
                game.checkpoint.label,
                started.elapsed().as_secs_f64() * 1e3
            );
            info!("{line}");
            crate::session_log::log_line("engine", "INFO", &line);
            Ok(game)
        }
        Err(error) => {
            let line = format!("[save] cannot load slot {slot}: {error}; starting a fresh world");
            error!("{line}");
            crate::session_log::log_line("engine", "ERROR", &line);
            Err(format!("Could not load slot {slot}: {error}"))
        }
    }
}

/// The handshake's honest answer, from the probe alone.
///
/// The voice is the one thing the host decides rather than reports: a configured
/// backend that cannot speak becomes `off` *with a sentence explaining itself*
/// (`server.py:493-513`), because a cast that is silently mute reads as a bug.
fn engine_capabilities(
    probed: BackendCapabilities,
    configured_tts: &str,
) -> (Capabilities, Option<String>) {
    let capabilities = Capabilities::new(
        probed.llm,
        probed.stt_cloud,
        probed.stt_local,
        probed.tts_cloud,
        probed.tts_local,
        TtsBackendKind::Off,
    );
    let (tts_selected, startup_message) = select_tts_backend(configured_tts, &capabilities);
    (
        Capabilities {
            tts_selected,
            ..capabilities
        },
        startup_message,
    )
}

const PLAYER_ID: &str = "player";

/// First in `SmartActorSet::DrainBridge`, so a command written in frame N's
/// `CollectInput` is polled — and its events drained by `drain_bridge_messages`
/// — in frame N+1, exactly the latency the sidecar had.
pub fn pump_local_engine(
    time: Res<Time>,
    opening: Option<Res<Opening>>,
    dream: Option<Res<Dream>>,
    sleep: Option<Res<Sleep>>,
    mut engine: NonSendMut<LocalEngine>,
    mut timer: Local<PumpTimer>,
) {
    let _span = perf::span(Probe::EnginePump);
    let held = sleep.is_some_and(|sleep| sleep.is_held());
    if (is_up(opening) || is_dreamt(dream) || held) && engine.engine.is_some() {
        engine.stand_still(time.delta_secs_f64());
        return;
    }
    let started = std::time::Instant::now();
    if engine.is_asleep() {
        engine.pump_the_night(time.elapsed_secs_f64(), time.delta_secs_f64());
    } else {
        engine.pump(time.elapsed_secs_f64());
    }
    // The whole sim runs inside this call on the main thread; the same rolling
    // report the pose system keeps, so a slow poll is attributable from
    // `logs.jsonl` instead of a profiler.
    let elapsed_us = started.elapsed().as_secs_f64() * 1e6;
    timer.accum_us += elapsed_us;
    timer.max_us = timer.max_us.max(elapsed_us);
    timer.frames += 1;
    let now = time.elapsed_secs_f64();
    if now - timer.window_start >= 5.0 {
        if timer.window_start > 0.0 {
            info!(
                "[engine pump] avg {:.0} us, max {:.0} us over {} frames",
                timer.accum_us / f64::from(timer.frames.max(1)),
                timer.max_us,
                timer.frames,
            );
        }
        *timer = PumpTimer {
            window_start: now,
            ..default()
        };
    }
}

#[derive(Default)]
pub struct PumpTimer {
    window_start: f64,
    accum_us: f64,
    max_us: f64,
    frames: u32,
}

impl LocalEngine {
    /// Let so much of the host's time pass by without the city: nobody moves in it behind
    /// the opening picture, and no office comes. What is asked of it waits in the queue.
    fn stand_still(&mut self, seconds: f64) {
        self.time_offset -= seconds;
    }

    /// Whether the player sleeps, and the night is to be lived as fast as can be.
    fn is_asleep(&self) -> bool {
        let asleep = self.engine.as_ref().and_then(Engine::asleep);
        asleep.is_some()
    }

    /// One frame of a night: as much of it as there is time for. The host's own time does not
    /// count in it, so that a night is the same on a slow computer.
    fn pump_the_night(&mut self, elapsed: f64, frame: f64) {
        let started = Instant::now();
        self.stand_still(frame);
        while self.is_asleep() {
            self.time_offset += STEP_SECONDS;
            self.pump(elapsed);
            if !self.is_asleep() {
                // Who wakes is told of everything in this same frame, before the eyes open.
                self.pump(elapsed);
                return;
            }
            if started.elapsed() >= NIGHT_BUDGET {
                return;
            }
        }
    }

    /// One pump. `now` is monotonic seconds since app start; the sim reads no
    /// clock of its own.
    pub(super) fn pump(&mut self, elapsed: f64) {
        if self.dead {
            // Keep the queue moving so `try_send` never wrongly reports a full
            // bridge to a player whose engine simply died.
            while self.commands.try_recv().is_ok() {}
            return;
        }

        self.report_saves();
        // Between the last poll and this one: a slot the save thread has
        // decoded replaces the engine before anything is collected for it, so
        // the game hears the swap and the new world's first messages in one
        // drain.
        let replaced = self.adopt_loads(elapsed);

        let mut commands: Vec<EngineCommand> = Vec::new();
        self.collect_completions(&mut commands);

        let mut saves = Vec::new();
        while let Ok(command) = self.commands.try_recv() {
            match command {
                // The one command the engine cannot take: it *is* the engine's
                // construction.
                BridgeCommand::Hello {
                    position_m,
                    spatial_seq,
                } => self.start(position_m, spatial_seq, elapsed),
                // A save asked for the city the player was looking at, which a
                // load has just replaced: never the loaded one under its name.
                BridgeCommand::Save { slot, .. } if replaced => {
                    self.send(BridgeEvent::Saved(Err(format!(
                        "Not saved to slot {slot}: a load replaced the city"
                    ))));
                }
                // Taken after this pump's poll, never in the middle of one.
                BridgeCommand::Save { slot, host } => saves.push((slot, host)),
                BridgeCommand::Load { slot } => self.request_load(slot),
                // The voice choice is the session's, not the world's.
                command @ BridgeCommand::SetTtsBackend { .. } => {
                    commands.extend(translate(command, &self.ground));
                }
                // Everything else in the queue was written against the world
                // just replaced — above all the player's last position there,
                // which would stand the restored player where they had walked
                // to. The game learns of the swap in this pump's drain and
                // speaks to the new world from then on.
                _ if replaced => {}
                command => {
                    if let Some(command) = translate(command, &self.ground) {
                        commands.push(command);
                    }
                }
            }
        }
        let now = elapsed + self.time_offset;

        let Some(engine) = self.engine.as_mut() else {
            // Pre-handshake, or a start that failed: a command with nowhere to
            // go is dropped, exactly as the sidecar dropped anything sent before
            // its `ready`.
            for (slot, _) in saves {
                self.send(BridgeEvent::Saved(Err(format!(
                    "Nothing to save to slot {slot}: the city has not started yet"
                ))));
            }
            return;
        };

        let mut laps = perf::laps();
        let mut done = |part| laps.done(probe_of(part));
        let poll = || engine.poll_in_parts(now, commands, &mut done);
        match panic::catch_unwind(AssertUnwindSafe(poll)) {
            Ok(messages) => {
                for message in messages {
                    self.emit(message);
                }
                laps.done(Probe::PumpHandOver);
                if let Some(refusal) = self.refusal.take() {
                    self.send(BridgeEvent::Loaded(Err(refusal)));
                }
                for (slot, host) in saves {
                    self.capture(slot, host, now);
                    laps.done(Probe::PumpSaving);
                }
            }
            Err(payload) => {
                // The engine may be half-way through a mutation. Drop it, and
                // let the game do what it already does when its authority dies.
                self.engine = None;
                let reason = panic_reason(payload.as_ref());
                self.fail(format!("the actor engine panicked: {reason}"));
            }
        }
    }

    /// Checkpoint the engine as this poll left it and hand it to the writer.
    /// The clone is the only part that happens here; encoding and the disk
    /// are the writer thread's (D05).
    fn capture(&mut self, slot: String, host: HostSave, now: f64) {
        let Some(engine) = self.engine.as_ref() else {
            return;
        };
        let started = Instant::now();
        let checkpoint = engine.checkpoint(now);
        let line = format!(
            "[save] slot {slot}: captured {} in {:.1} ms",
            checkpoint.label,
            started.elapsed().as_secs_f64() * 1e3
        );
        info!("{line}");
        crate::session_log::log_line("engine", "INFO", &line);
        let queued = match &self.saves {
            Some(saves) => saves.save(slot.clone(), SaveGame { checkpoint, host }),
            None => Err("saving is off: the save writer did not start".to_string()),
        };
        if let Err(error) = queued {
            self.send(BridgeEvent::Saved(Err(format!(
                "Save to slot {slot} failed: {error}"
            ))));
        }
    }

    /// Log the writes the writer finished since the last pump, and tell the
    /// HUD.
    fn report_saves(&mut self) {
        let Some(saves) = &self.saves else {
            return;
        };
        for outcome in saves.finished() {
            let result = match outcome.result {
                Ok(written) => {
                    let line = format!(
                        "[save] slot {}: encoded in {:.0} ms, written in {:.0} ms, {} bytes \
                         ({} bytes JSON) to {}",
                        outcome.slot,
                        written.encode_ms,
                        written.write_ms,
                        written.file_bytes,
                        written.json_bytes,
                        written.path.display()
                    );
                    info!("{line}");
                    crate::session_log::log_line("engine", "INFO", &line);
                    Ok(format!("Saved to slot {}", outcome.slot))
                }
                Err(error) => {
                    let line = format!("[save] slot {} failed: {error}", outcome.slot);
                    error!("{line}");
                    crate::session_log::log_line("engine", "ERROR", &line);
                    Err(format!("Save to slot {} failed: {error}", outcome.slot))
                }
            };
            self.send(BridgeEvent::Saved(result));
        }
    }

    /// Hand the slot to the save thread to read and decode (D05: no disk work
    /// in the pump); [`Self::adopt_loads`] takes it from there.
    fn request_load(&mut self, slot: String) {
        let queued = if self.engine.is_none() {
            Err("the city has not started yet".to_string())
        } else {
            match &self.saves {
                Some(saves) => saves.load(slot.clone()),
                None => Err("the save thread did not start".to_string()),
            }
        };
        if let Err(error) = queued {
            self.refuse_load(&slot, &error);
        }
    }

    /// Adopt every slot the save thread finished decoding since the last pump;
    /// whether any replaced the engine.
    fn adopt_loads(&mut self, elapsed: f64) -> bool {
        let Some(saves) = &self.saves else {
            return false;
        };
        let mut replaced = false;
        for LoadOutcome {
            slot,
            read_ms,
            result,
        } in saves.loaded()
        {
            match result.and_then(|game| self.adopt(&slot, read_ms, game, elapsed)) {
                Ok(()) => replaced = true,
                Err(error) => self.refuse_load(&slot, &error),
            }
        }
        replaced
    }

    /// Replace the running engine with a decoded slot. A slot that does not
    /// verify against this run's config and map is refused before the old
    /// engine is touched, so the city carries on.
    fn adopt(
        &mut self,
        slot: &str,
        read_ms: f64,
        game: SaveGame,
        elapsed: f64,
    ) -> Result<(), String> {
        let SaveGame { checkpoint, host } = game;
        let (Some(engine), Some(minter)) = (self.engine.as_ref(), self.minter.as_ref()) else {
            return Err("the city has not started yet".to_string());
        };
        let started = Instant::now();
        checkpoint
            .verify(engine.config(), &engine.world().area_map)
            .map_err(|error| error.to_string())?;
        let verify_ms = started.elapsed().as_secs_f64() * 1e3;

        // The new engine's cognition is fresh; its speech services are the
        // old one's, now working for the next generation.
        let (cognition, replies) = minter.mint();
        self.generation.advance();
        let started = Instant::now();
        let parts = self.engine.take().expect("checked above").into_parts();
        let drop_ms = started.elapsed().as_secs_f64() * 1e3;
        let started = Instant::now();
        let saved_now = checkpoint.now;
        let label = checkpoint.label.clone();
        let engine = Engine::restore_verified(
            checkpoint,
            parts.config,
            parts.area_map,
            parts.catalog,
            parts.env,
            cognition,
            parts.transcription,
            parts.tts,
            Box::new(NullSight),
            parts.capabilities,
        );
        let restore_ms = started.elapsed().as_secs_f64() * 1e3;
        self.replies = Some(replies);
        self.time_offset = saved_now - elapsed;

        let line = format!(
            "[save] slot {slot}: loaded {label}; read+decode {read_ms:.0} ms on the save \
             thread, verify {verify_ms:.1} ms + old world dropped {drop_ms:.1} ms + restore \
             {restore_ms:.1} ms on the main thread"
        );
        info!("{line}");
        crate::session_log::log_line("engine", "INFO", &line);
        self.send(BridgeEvent::Loaded(Ok(format!("Loaded slot {slot}: {label}"))));
        self.send_restored(&engine, host);
        self.engine = Some(measured(engine));
        Ok(())
    }

    fn refuse_load(&self, slot: &str, error: &str) {
        let line = format!("[save] cannot load slot {slot}: {error}; this city carries on");
        error!("{line}");
        crate::session_log::log_line("engine", "ERROR", &line);
        self.send(BridgeEvent::Loaded(Err(format!(
            "Could not load slot {slot}: {error}"
        ))));
    }

    /// Put the player where a restored world left them, before its first
    /// message: `Hello`'s spawn, or wherever the player has walked to since,
    /// loses to the save.
    fn send_restored(&self, engine: &Engine, host: HostSave) {
        let player = &engine.world().characters[&engine.config().player_id];
        let at = self.ground.raise_player(player.position_m());
        match Position::new(at.x as f32, at.y as f32, at.z as f32) {
            Ok(position_m) => self.send(BridgeEvent::Restored {
                position_m,
                facing_yaw: player.facing_yaw() as f32,
                pitch: host.pitch,
                flying: host.flying,
                dreams: host.dreams,
            }),
            Err(_) => warn!("[save] the saved player position does not fit the game"),
        }
    }

    /// The host's half of the backend contract (D7): everything the outside
    /// world finished since the last pump, handed back as commands.
    fn collect_completions(&mut self, commands: &mut Vec<EngineCommand>) {
        match &self.replies {
            Some(Replies::Fake(fake)) => {
                for completion in fake.0.borrow_mut().drain_completions() {
                    commands.push(EngineCommand::LlmCompletion(completion));
                }
            }
            Some(Replies::Provider(replies)) => {
                for event in replies.try_iter() {
                    if let BackendEvent::LlmCompletion(completion) = event {
                        commands.push(EngineCommand::LlmCompletion(completion));
                    }
                }
            }
            None => {}
        }
        let Some(completions) = &self.completions else {
            return;
        };
        for event in completions.try_iter() {
            let command = match event {
                // Each engine's cognition answers on its own channel, above.
                BackendEvent::LlmCompletion(_) => continue,
                BackendEvent::Status(status) => EngineCommand::BackendStatus(status),
                event => match (
                    event.clone().into_transcription_outcome(),
                    event.into_tts_outcome(),
                ) {
                    (Some(outcome), _) => match self.generation.untag_transcription(outcome) {
                        Some(outcome) => EngineCommand::Transcription(outcome),
                        None => continue,
                    },
                    (_, Some(outcome)) => match self.generation.untag_tts(outcome) {
                        Some(outcome) => EngineCommand::Tts(outcome),
                        None => continue,
                    },
                    _ => continue,
                },
            };
            commands.push(command);
        }
    }

    /// `Hello` carries the player's real spawn, which the world needs before it
    /// renders its first snapshot. The facing comes from the seed: the game only
    /// starts reporting a bearing with its first `spatial_update`.
    fn start(&mut self, position_m: Position, spatial_seq: u64, now: f64) {
        let (Some(seed), Some(minter)) = (self.seed.take(), self.minter.as_ref()) else {
            // A second hello (there is no in-place restart) or a dead engine.
            return;
        };
        let EngineSeed {
            seed: world,
            areas,
            catalog,
            prompts,
            config,
            capabilities,
            transcription,
            tts,
            loaded,
        } = seed;
        let (cognition, replies) = minter.mint();
        self.replies = Some(replies);
        let transcription = Box::new(TaggedTranscription {
            inner: transcription,
            generation: self.generation.clone(),
        });
        let tts = Box::new(TaggedTts {
            inner: tts,
            generation: self.generation.clone(),
        });
        if let Some(SaveGame { checkpoint, host }) = loaded {
            // The saved city, not a new one: no seeding, and the clock carries
            // on from where it stopped. `load_slot` verified it under this very
            // config and map, so nothing past here can refuse it.
            let saved_now = checkpoint.now;
            let engine = Engine::restore_verified(
                checkpoint,
                config,
                areas,
                catalog,
                prompts,
                cognition,
                transcription,
                tts,
                Box::new(NullSight),
                capabilities,
            );
            self.time_offset = saved_now - now;
            self.send_restored(&engine, host);
            self.engine = Some(measured(engine));
            return;
        }
        let facing_yaw = world
            .character(&config.player_id)
            .map_or(0.0, |sheet| sheet.facing_yaw);
        let spawn = self.ground.lower(to_sim(position_m));

        match Engine::new(
            config,
            &world,
            areas,
            catalog,
            prompts,
            cognition,
            transcription,
            tts,
            Box::new(NullSight),
            capabilities,
            (spawn, facing_yaw),
            spatial_seq.min(i64::MAX as u64) as i64,
            now,
        ) {
            Ok(engine) => self.engine = Some(measured(engine)),
            Err(error) => self.fail(format!("the actor engine could not start: {error}")),
        }
    }

    // ------------------------------------------------------------- outbound

    /// The engine's own message, verbatim.
    ///
    /// The sidecar had to serialize here and the game had to parse there, and
    /// both halves had to agree on a shape that serde could not check. Nothing
    /// of that survives: the one exception the encoder used to make — the
    /// prompt archive, which is a filesystem contract rather than something the
    /// ECS consumes (D24) — is still handled here, and everything else simply
    /// travels.
    fn emit(&mut self, mut message: EngineMessage) {
        self.ground.raise_all(&mut message);
        match message {
            EngineMessage::PromptExchange {
                actor_id,
                actor_name,
                prompt,
                answer,
                duration_seconds,
                error,
            } => self.prompt_log.record(PromptExchange {
                actor_id: actor_id.as_str().to_string(),
                actor_name,
                prompt,
                answer,
                duration_seconds,
                error,
            }),
            EngineMessage::Diagnostic(line) => {
                // The sim already bakes `[smart actors] ` into the payload, so
                // stderr prints the line as-is — prefixing again would both
                // double it and make stderr disagree with `logs.jsonl`.
                //
                // The `logs.jsonl` record is written here (it only touches a
                // buffer) and the stderr print is handed off: this runs inside
                // the engine pump, on the main thread, and `std::io::Stderr` is
                // unbuffered, so a terminal that is slow to drain would block
                // the middle of a frame. A poll that emits seven diagnostics
                // pays that seven times over.
                crate::session_log::log_line("engine", "INFO", &line);
                crate::session_log::print_line(line);
            }
            message => self.send(BridgeEvent::Message(Box::new(message))),
        }
    }

    fn send(&self, event: BridgeEvent) {
        // A closed inbox means the app is shutting down; there is nothing useful
        // to do about it here.
        let _ = self.events.send(event);
    }

    fn fail(&mut self, reason: String) {
        self.dead = true;
        crate::session_log::log_line("engine", "ERROR", &reason);
        self.send(BridgeEvent::Disconnected(reason));
    }
}

fn probe_of(part: PollPart) -> Probe {
    match part {
        PollPart::Movement => Probe::PumpMovement,
        PollPart::Law => Probe::PumpLaw,
        PollPart::Rumours => Probe::PumpRumours,
        PollPart::Round => Probe::PumpRound,
        PollPart::Turns => Probe::PumpTurns,
        PollPart::Publishing => Probe::PumpPublishing,
    }
}

// --------------------------------------------------------------- translation

/// `BridgeCommand` → `EngineCommand`. `Hello` is the pump's own business (it
/// builds the engine) and is the only command that translates to nothing. The game
/// sends every place as it is drawn, and here it is lowered to the sim's.
fn translate(command: BridgeCommand, ground: &Ground) -> Option<EngineCommand> {
    let to_sim = |place| ground.lower(to_sim(place));
    Some(match command {
        BridgeCommand::SpatialUpdate {
            position_m,
            spatial_seq,
            facing_yaw,
        } => EngineCommand::SpatialUpdate {
            spatial_seq: to_seq(spatial_seq),
            updates: vec![SpatialActorUpdate::new(
                SimActorId::from_raw(PLAYER_ID),
                to_sim(position_m),
                Some(f64::from(facing_yaw)),
            )],
        },
        BridgeCommand::PlayerRecording {
            request_id,
            wav_basename,
            stt_backend,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerRecording {
            request_id,
            wav_basename,
            stt_backend: match stt_backend {
                TranscriptionBackend::Cloud => SttBackendKind::Cloud,
                TranscriptionBackend::Local => SttBackendKind::Local,
            },
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerAudioBegin { wav_basename } => EngineCommand::PlayerAudioBegin {
            wav_basename,
            // The mic worker resamples every device to this before chunking.
            sample_rate: STREAM_SAMPLE_RATE,
        },
        BridgeCommand::PlayerAttention { actor_id } => EngineCommand::PlayerAttention {
            actor_id: actor_id.map(|id| SimActorId::from_raw(id.0)),
        },
        BridgeCommand::PlayerUtteranceStarted { wav_basename } => {
            EngineCommand::PlayerUtteranceStarted { wav_basename }
        }
        BridgeCommand::PlayerAudioChunk {
            wav_basename,
            seq,
            samples,
        } => EngineCommand::PlayerAudioChunk {
            wav_basename,
            seq,
            samples,
        },
        BridgeCommand::PlayerAudioEnd {
            wav_basename,
            chunk_count,
            silent,
        } => EngineCommand::PlayerAudioEnd {
            wav_basename,
            chunk_count,
            silent,
        },
        BridgeCommand::PlayerAudioAbort { wav_basename } => {
            EngineCommand::PlayerAudioAbort { wav_basename }
        }
        BridgeCommand::DebugPlayerSay {
            request_id,
            text,
            target_id,
            position_m,
            spatial_seq,
        } => EngineCommand::DebugPlayerSay {
            request_id,
            text,
            target_id: target_id.map(|id| SimActorId::from_raw(id.0)),
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerSay {
            request_id,
            text,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerSay {
            request_id,
            text,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerOffer {
            request_id,
            target_id,
            item_id,
            quantity,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerOffer {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
            target_id: SimActorId::from_raw(target_id.0),
            quantity,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerAccept {
            request_id,
            item_id,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerAccept {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerDecline {
            request_id,
            item_id,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerDecline {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerRetract {
            request_id,
            item_id,
        } => EngineCommand::PlayerRetract {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
        },
        BridgeCommand::PlayerPocket {
            request_id,
            item_id,
            slot,
        } => EngineCommand::PlayerPocket {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
            slot,
        },
        BridgeCommand::PlayerRetrieve {
            request_id,
            item_id,
        } => EngineCommand::PlayerRetrieve {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
        },
        BridgeCommand::PlayerSwallow {
            request_id,
            item_id,
        } => EngineCommand::PlayerSwallow {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
        },
        BridgeCommand::PlayerSpit {
            request_id,
            item_id,
            target_id,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerSpit {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
            target_id: SimActorId::from_raw(target_id.0),
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerGargle {
            request_id,
            item_id,
        } => EngineCommand::PlayerGargle {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
        },
        BridgeCommand::PlayerExpel { request_id } => EngineCommand::PlayerExpel { request_id },
        BridgeCommand::PlayerEat {
            request_id,
            item_id,
        } => EngineCommand::PlayerEat {
            request_id,
            item_id: SimItemId::from_raw(item_id.0),
        },
        BridgeCommand::PlayerAsk {
            request_id,
            target_id,
            inquiry_id,
        } => EngineCommand::PlayerAsk {
            request_id,
            target_id: SimActorId::from_raw(target_id.0),
            inquiry_id,
        },
        BridgeCommand::PlayerLodge {
            request_id,
            inquiry_id,
            accounts,
        } => EngineCommand::PlayerLodge {
            request_id,
            inquiry_id,
            accounts,
        },
        BridgeCommand::PlayerTell {
            request_id,
            target_id,
            accounts,
        } => EngineCommand::PlayerTell {
            request_id,
            target_id: SimActorId::from_raw(target_id.0),
            accounts,
        },
        BridgeCommand::PlayerExamine {
            request_id,
            examiner,
        } => EngineCommand::PlayerExamine {
            request_id,
            examiner: SimActorId::from_raw(examiner.0),
        },
        BridgeCommand::PlayerAgree {
            request_id,
            agreement,
        } => EngineCommand::PlayerAgree {
            request_id,
            agreement,
        },
        BridgeCommand::PlayerDoor {
            request_id,
            door,
            op,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerDoor {
            request_id,
            door,
            op,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerFurniture {
            request_id,
            furniture,
            op,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerFurniture {
            request_id,
            furniture,
            op,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerLodging {
            request_id,
            act,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerLodging {
            request_id,
            act,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerEvening {
            request_id,
            act,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerEvening {
            request_id,
            act,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerSleep {
            request_id,
            until,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerSleep {
            request_id,
            until,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerWake => EngineCommand::PlayerWake,
        BridgeCommand::PlayerMerels {
            request_id,
            hand,
            position_m,
            spatial_seq,
        } => EngineCommand::PlayerMerels {
            request_id,
            hand,
            position_m: to_sim(position_m),
            spatial_seq: to_seq(spatial_seq),
        },
        BridgeCommand::PlayerSight { actor_id, sighting } => EngineCommand::PlayerSight {
            actor_id: SimActorId::from_raw(actor_id.0),
            sighting,
        },
        BridgeCommand::PlayerMap { held } => EngineCommand::PlayerMap { held },
        BridgeCommand::PlayerMapFinger(at) => EngineCommand::PlayerMapFinger(at),
        BridgeCommand::PlayerMapOver(at) => EngineCommand::PlayerMapOver(at),
        BridgeCommand::PlayerLantern(act) => EngineCommand::PlayerLantern(act),
        BridgeCommand::PlayerShadow(shadow) => EngineCommand::PlayerShadow(shadow),
        BridgeCommand::PlayerSound { sound_id } => EngineCommand::PlayerSound { sound_id },
        BridgeCommand::PlayerGrabbed { holder_id } => EngineCommand::PlayerGrabbed {
            holder_id: SimActorId::from_raw(holder_id.0),
        },
        BridgeCommand::PlayerStruggling => EngineCommand::PlayerStruggling,
        BridgeCommand::PlayerBrokeFree => EngineCommand::PlayerBrokeFree,
        BridgeCommand::DebugChalk { kind, anchor } => EngineCommand::DebugChalk { kind, anchor },
        BridgeCommand::DebugSeedFact { fact, ward } => EngineCommand::DebugSeedFact { fact, ward },
        BridgeCommand::DebugRaiseWord { who, topic, said } => {
            EngineCommand::DebugRaiseWord { who, topic, said }
        }
        BridgeCommand::Knell { years, at } => EngineCommand::Knell {
            years,
            at: to_sim(at),
        },
        BridgeCommand::CivicPeal { rope, at, radius_m } => EngineCommand::CivicPeal {
            rope,
            at: to_sim(at),
            radius_m,
        },
        BridgeCommand::PlayerScrubMark { mark_id } => EngineCommand::PlayerScrubMark { mark_id },
        BridgeCommand::PlayerDrawMark { kind, anchor } => {
            EngineCommand::PlayerDrawMark { kind, anchor }
        }
        BridgeCommand::DebugScrub { anchor } => EngineCommand::DebugScrub { anchor },
        BridgeCommand::DebugSeize { officer, target } => {
            EngineCommand::DebugSeize { officer, target }
        }
        BridgeCommand::DebugCommit { target } => EngineCommand::DebugCommit { target },
        BridgeCommand::DebugRoom(what) => EngineCommand::DebugRoom(what),
        BridgeCommand::DebugEvening(words) => EngineCommand::DebugEvening(words),
        BridgeCommand::DebugSound {
            sound_id,
            position_m,
        } => EngineCommand::DebugSound {
            sound_id,
            position_m: to_sim(position_m),
        },
        BridgeCommand::WorldSound {
            sound_id,
            position_m,
        } => EngineCommand::WorldSound {
            sound_id,
            position_m: to_sim(position_m),
        },
        BridgeCommand::DebugStatus { name, kind, value } => {
            EngineCommand::DebugSetStatus { name, kind, value }
        }
        BridgeCommand::CycleTimeScale => EngineCommand::CycleTimeScale,
        BridgeCommand::SetWeatherOverride { kind, intensity } => {
            EngineCommand::SetWeatherOverride { kind, intensity }
        }
        BridgeCommand::ClearWeatherOverride => EngineCommand::ClearWeatherOverride,
        BridgeCommand::SpeechPresented { speech_event_id } => EngineCommand::SpeechPresented {
            event_id: SpeechEventId(speech_event_id),
        },
        BridgeCommand::SetTtsBackend {
            request_id,
            backend,
        } => EngineCommand::SetTtsBackend {
            request_id,
            backend: match backend {
                TtsBackend::Cloud => TtsBackendKind::Cloud,
                TtsBackend::Local => TtsBackendKind::Local,
                TtsBackend::Off => TtsBackendKind::Off,
            },
        },
        BridgeCommand::Hello { .. } | BridgeCommand::Save { .. } | BridgeCommand::Load { .. } => {
            return None;
        }
    })
}

/// The one f32 → f64 boundary (D1).
fn to_sim(position: Position) -> SimVec3 {
    SimVec3::new(
        f64::from(position.x),
        f64::from(position.y),
        f64::from(position.z),
    )
}

fn to_seq(spatial_seq: u64) -> i64 {
    spatial_seq.min(i64::MAX as u64) as i64
}

/// `server.py:493-513`: resolve the configured voice against what this run can
/// actually speak, and say why when the answer is "nothing".
///
/// The HUD shows the message, so a mute cast is explained rather than merely
/// mute. The cloud voices lack one thing only, their key, and it is named.
fn select_tts_backend(
    configured: &str,
    capabilities: &Capabilities,
) -> (TtsBackendKind, Option<String>) {
    let configured = configured.trim().to_lowercase();
    let wanted = match configured.as_str() {
        "cloud" => TtsBackendKind::Cloud,
        "local" => TtsBackendKind::Local,
        "off" => return (TtsBackendKind::Off, None),
        _ => {
            return (
                TtsBackendKind::Off,
                Some("Configured NPC voice mode is invalid; voices are off".to_string()),
            );
        }
    };
    let available = match wanted {
        TtsBackendKind::Cloud => capabilities.tts_cloud,
        TtsBackendKind::Local => capabilities.tts_local,
        TtsBackendKind::Off => true,
    };
    if available {
        (wanted, None)
    } else if wanted == TtsBackendKind::Cloud {
        (TtsBackendKind::Off, Some(NO_VOICE_KEY.to_string()))
    } else {
        (
            TtsBackendKind::Off,
            Some(format!(
                "Configured {configured} NPC voice backend is unavailable; voices are off"
            )),
        )
    }
}

fn panic_reason(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown cause".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cathedral_sim::{
        DEFAULT_STAGE_MAX_ACTORS, DEFAULT_STAGE_RADIUS_M, IdleCognitionMode, PublicSnapshot,
    };

    use crate::smart_actors::{
        IdleCognitionSettings, KnowledgeSettings, SmartActorsConfig,
        model::{ActorId, ItemId, WorldSnapshot},
    };

    /// The player's spawn in the preserved demo exchange: within 20 m of the
    /// original trio and within 4 m of Ilse.
    fn player_position() -> Position {
        Position::new(0.0, 0.91, 111.0).unwrap()
    }

    /// The shipped city without the shipped case, whose history these tests
    /// are not about.
    fn fake_config() -> SmartActorsConfig {
        SmartActorsConfig {
            fake_backend: true,
            tts_backend: "local".into(),
            knowledge: KnowledgeSettings {
                case_packs: Vec::new(),
                ..KnowledgeSettings::default()
            },
            ..SmartActorsConfig::default()
        }
    }

    /// Drives the engine without Bevy: the pump is a plain method taking `now`.
    struct Harness {
        handle: BridgeHandle,
        inbox: BridgeInbox,
        engine: LocalEngine,
        guard: EngineGuard,
        now: f64,
    }

    impl Harness {
        fn new() -> Self {
            Self::saving_to(SaveSettings::default().dir)
        }

        fn saving_to(dir: PathBuf) -> Self {
            Self::in_city(City::Level, dir)
        }

        fn in_city(city: City, dir: PathBuf) -> Self {
            Self::with_saves(
                city,
                &SaveSettings {
                    dir,
                    boot_slot: None,
                },
            )
        }

        fn with_saves(city: City, saves: &SaveSettings) -> Self {
            let (handle, inbox, guard, engine) =
                spawn_in(city, &fake_config(), &WeatherSettings::default(), saves);
            Self {
                handle,
                inbox,
                engine,
                guard,
                now: 0.0,
            }
        }

        /// The handshake, through to `Ready`.
        fn start(&mut self) {
            assert!(matches!(
                self.inbox.try_recv(),
                Some(BridgeEvent::ProcessStarted)
            ));
            self.send(BridgeCommand::Hello {
                position_m: player_position(),
                spatial_seq: 0,
            });
            self.run_until("ready", |message| {
                matches!(message, EngineMessage::Ready { .. })
            });
        }

        /// Pump, in real time, until the pump itself says `found` — the save
        /// thread's work arrives on its own clock.
        fn wait_for(&mut self, what: &str, mut found: impl FnMut(&BridgeEvent) -> bool) {
            for _ in 0..2_000 {
                if self.step().iter().any(&mut found) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            panic!("timed out waiting for {what}");
        }

        /// The voices the engine reported lost over a few pumps.
        fn tts_failures(&mut self) -> Vec<String> {
            let mut failed = Vec::new();
            for _ in 0..4 {
                for event in self.step() {
                    if let BridgeEvent::Message(message) = event
                        && let EngineMessage::TtsFailed { event_id, .. } = *message
                    {
                        failed.push(event_id.0);
                    }
                }
            }
            failed
        }

        /// One frame: pump, then hand back everything the drain would have seen.
        fn step(&mut self) -> Vec<BridgeEvent> {
            self.engine.pump(self.now);
            self.now += 0.5;
            let mut events = Vec::new();
            while let Some(event) = self.inbox.try_recv() {
                events.push(event);
            }
            events
        }

        /// Pump until `found` says yes, answering speech events as the
        /// presentation layer would (otherwise the conversation floor holds the
        /// cast for the full reading estimate).
        fn run_until(&mut self, what: &str, mut found: impl FnMut(&EngineMessage) -> bool) {
            for _ in 0..400 {
                let mut hit = false;
                for event in self.step() {
                    let message = match event {
                        BridgeEvent::Message(message) => *message,
                        BridgeEvent::Disconnected(reason) => {
                            panic!("the engine disconnected while waiting for {what}: {reason}")
                        }
                        _ => continue,
                    };
                    if let EngineMessage::Speech { event_id, .. } = &message {
                        self.handle
                            .try_send(BridgeCommand::SpeechPresented {
                                speech_event_id: event_id.0.clone(),
                            })
                            .expect("the command queue is drained every pump");
                    }
                    hit |= found(&message);
                }
                if hit {
                    return;
                }
            }
            panic!("timed out waiting for {what}");
        }

        fn send(&self, command: BridgeCommand) {
            self.handle.try_send(command).expect("queue has room");
        }

        /// Approach the actual body before a transfer. Lane geometry may move
        /// a speaker within hearing range but outside the stricter 4 m reach.
        fn beside(&self, actor: &str) -> Position {
            let p =
                self.engine.world().unwrap().characters[&SimActorId::from_raw(actor)].position_m();
            Position::new(p.x as f32, p.y as f32, (p.z - 2.0) as f32).unwrap()
        }
    }

    fn snapshot_of(message: &EngineMessage) -> Option<WorldSnapshot> {
        match message {
            EngineMessage::Snapshot(snapshot) => Some(snapshot.into()),
            _ => None,
        }
    }

    /// The flagship: the whole scripted conversation, offline, through the same
    /// channels the game uses — no sidecar, no uv, no network.
    #[test]
    fn fake_local_engine_runs_scripted_exchange_offline_and_cleans_up() {
        let mut harness = Harness::new();
        let runtime_dir = harness.handle.runtime_dir().to_path_buf();
        assert!(runtime_dir.is_dir(), "the session audio directory exists");

        // The handshake: ProcessStarted, then hello, then ready.
        assert!(matches!(
            harness.inbox.try_recv(),
            Some(BridgeEvent::ProcessStarted)
        ));
        harness.send(BridgeCommand::Hello {
            position_m: player_position(),
            spatial_seq: 0,
        });
        harness.run_until("ready", |message| {
            let EngineMessage::Ready {
                capabilities,
                snapshot,
            } = message
            else {
                return false;
            };
            assert_eq!(snapshot.player_id.as_str(), "player");
            assert!(capabilities.llm);
            assert_eq!(capabilities.tts_selected, TtsBackendKind::Local);
            true
        });

        // Ilse (k0fb1) answers, and the say is acknowledged.
        harness.send(BridgeCommand::DebugPlayerSay {
            request_id: "ask-name".into(),
            text: "What's your name?".into(),
            target_id: None,
            position_m: player_position(),
            spatial_seq: 1,
        });
        let mut replied = false;
        let mut acknowledged = false;
        harness.run_until("Ilse's answer", |message| {
            match message {
                EngineMessage::Speech { speaker_id, .. } if speaker_id.as_str() == "k0fb1" => {
                    replied = true;
                }
                EngineMessage::CommandResult {
                    request_id,
                    success: true,
                    ..
                } if request_id == "ask-name" => acknowledged = true,
                _ => {}
            }
            replied && acknowledged
        });

        // …and offers the coin when asked, without giving it away.
        let coin_position = harness.beside("k0fb1");
        harness.send(BridgeCommand::DebugPlayerSay {
            request_id: "ask-coin".into(),
            text: "Please offer me your coin".into(),
            target_id: None,
            position_m: coin_position,
            spatial_seq: 2,
        });
        harness.run_until("Ilse's coin offer", |message| {
            snapshot_of(message).is_some_and(|snapshot| {
                snapshot.offers.iter().any(|offer| {
                    offer.item_id.0 == "c0prs"
                        && offer.giver_id.0 == "k0fb1"
                        && offer.target_id.as_ref().is_some_and(|id| id.0 == "player")
                })
            })
        });

        // The player accepts: authoritative transfer, offer cleared.
        harness.send(BridgeCommand::PlayerAccept {
            request_id: "accept-coin".into(),
            item_id: ItemId("c0prs".into()),
            position_m: coin_position,
            spatial_seq: 2,
        });
        harness.run_until("the coin transfer", |message| {
            snapshot_of(message).is_some_and(|snapshot| {
                let holds = snapshot
                    .actors
                    .iter()
                    .find(|actor| actor.id.0 == "player")
                    .is_some_and(|player| player.holds.iter().any(|item| item.0 == "c0prs"));
                holds
                    && snapshot
                        .offers
                        .iter()
                        .all(|offer| offer.item_id.0 != "c0prs")
            })
        });

        // Re-offering it to Conny creates a pending offer — an offer is not a
        // transfer.
        let conny_position = harness.beside("cb947");
        harness.send(BridgeCommand::PlayerOffer {
            request_id: "offer-conny".into(),
            target_id: ActorId("cb947".into()),
            item_id: ItemId("c0prs".into()),
            quantity: None,
            position_m: conny_position,
            spatial_seq: 3,
        });
        harness.run_until("the pending re-offer", |message| {
            snapshot_of(message).is_some_and(|snapshot| {
                let still_holds = snapshot
                    .actors
                    .iter()
                    .find(|actor| actor.id.0 == "player")
                    .is_some_and(|player| player.holds.iter().any(|item| item.0 == "c0prs"));
                let pending = snapshot.offers.iter().any(|offer| {
                    offer.item_id.0 == "c0prs"
                        && offer.giver_id.0 == "player"
                        && offer.target_id.as_ref().is_some_and(|id| id.0 == "cb947")
                });
                still_holds && pending
            })
        });

        // The guard owns the audio directory; dropping it takes the recordings
        // with it.
        drop(harness.guard);
        assert!(
            !runtime_dir.exists(),
            "the engine did not remove its session directory"
        );
    }

    /// F6 in one city leaves the slots of the other alone. F9 for a slot that only the
    /// other one has says how to play there. A slot that is carried over by hand is
    /// refused by the name of its city, and the city that is played goes on.
    #[test]
    fn neither_city_writes_over_or_loads_the_saves_of_the_other() {
        let dir =
            std::env::temp_dir().join(format!("cathedral-test-cities-{}", std::process::id()));
        let settings = SaveSettings {
            dir: dir.clone(),
            boot_slot: None,
        };
        let quicksave = |harness: &mut Harness| {
            harness.send(BridgeCommand::Save {
                slot: "quick".into(),
                host: HostSave::default(),
            });
            harness.wait_for("the save", |event| {
                matches!(event, BridgeEvent::Saved(Ok(_)))
            });
        };
        let mut played = [City::Level, City::Terraces].map(|city| {
            let dir = settings.clone().in_city(city).dir;
            let mut harness = Harness::in_city(city, dir.clone());
            harness.start();
            quicksave(&mut harness);
            (harness, dir)
        });
        assert_eq!(played[0].1, dir);
        let slot = |dir: &Path, name: &str| std::fs::read(dir.join(name)).unwrap();
        let saved = [0, 1].map(|i| slot(&played[i].1, "quick.save"));
        quicksave(&mut played[1].0);
        assert_eq!(slot(&dir, "quick.save"), saved[0]);
        assert!(!dir.join("quick.bak").exists());

        let refusal = |harness: &mut Harness, slot: &str| {
            harness.send(BridgeCommand::Load { slot: slot.into() });
            let mut reason = None;
            harness.wait_for("the refusal", |event| {
                if let BridgeEvent::Loaded(result) = event {
                    reason = Some(result.clone().expect_err("another city"));
                }
                reason.is_some()
            });
            reason.unwrap()
        };
        let dirs = [0, 1].map(|i| played[i].1.clone());
        for (i, (harness, dir)) in played.iter_mut().enumerate() {
            assert_eq!(save::list_slots(dir).len(), 1);
            let theirs = ["in the city that climbs", "in the level city"][i];

            let there = dirs[1 - i].join("there.save");
            std::fs::write(&there, &saved[1 - i]).unwrap();
            let name = ["terraces", "level"][i];
            assert_eq!(
                refusal(harness, "there"),
                format!(
                    "Could not load slot there: it was saved {theirs}, so start the game with \
                     CATHEDRAL_CITY={name} to play it"
                )
            );
            std::fs::remove_file(there).unwrap();
            // What neither city has is just not there.
            let reason = refusal(harness, "nowhere");
            assert!(!reason.contains("CATHEDRAL_CITY"), "{reason}");

            std::fs::write(dir.join("carried.save"), &saved[1 - i]).unwrap();
            let reason = refusal(harness, "carried");
            assert!(reason.contains(&format!("saved {theirs}")), "{reason}");
            assert_eq!(slot(dir, "carried.save"), saved[1 - i]);
            assert!(harness.engine.world().is_some());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The host's time runs on behind the opening picture, and the city's does not.
    #[test]
    fn the_clock_stands_still_until_the_city_is_seen() {
        let mut harness = Harness::new();
        harness.start();
        let day = |harness: &mut Harness| {
            let events = harness.step();
            let clock = events.iter().rev().find_map(|event| match event {
                BridgeEvent::Message(message) => match **message {
                    EngineMessage::Clock {
                        day, day_fraction, ..
                    } => Some(day as f64 + day_fraction),
                    _ => None,
                },
                _ => None,
            });
            clock.expect("a clock with every pump")
        };
        let [first, second] = [0; 2].map(|_| day(&mut harness));
        for _ in 0..40 {
            harness.now += 0.5;
            harness.engine.stand_still(0.5);
        }
        let third = day(&mut harness);
        assert!(second > first);
        let [before, after] = [second - first, third - second];
        assert!((after - before).abs() < 1e-9, "{before} {after}");
    }

    /// Whoever starts the game meets the three of the first scene on the flags of the
    /// Gradine, in both cities, and is heard by them.
    #[test]
    fn a_new_city_opens_on_the_first_scene() {
        use crate::controller::PLAYER_SPAWN;
        use first_scene::FIRST_SCENE;

        let dir = std::env::temp_dir().join(format!("cathedral-test-scene-{}", std::process::id()));
        for city in [City::Level, City::Terraces] {
            let mut harness = Harness::in_city(city, dir.clone());
            harness.engine.open_on(&FIRST_SCENE);
            harness.send(BridgeCommand::Hello {
                position_m: Position::try_from(PLAYER_SPAWN).unwrap(),
                spatial_seq: 0,
            });
            harness.step();
            let world = harness.engine.world().expect("the city is live");
            let nav = world.nav.as_deref().expect("its streets");
            let player = world.characters[&SimActorId::from_raw("player")].position_m();
            for who in &FIRST_SCENE {
                let at = world.characters[&SimActorId::from_raw(who.id)].position_m();
                let [x, z] = who.at;
                assert!((at.x - x).hypot(at.z - z) < 0.01, "{} at {at:?}", who.id);
                assert!(nav.is_walkable(x, z), "{} in {city:?}", who.id);
                let area = world.area_map.containing_area(at).expect("a named place");
                assert_eq!(area.id, "gradine", "{}", who.id);
                assert!(at.distance(player) <= cathedral_sim::HEARING_RADIUS_M);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `CATHEDRAL_LOAD` with a slot of the other city opens a new world, and the player
    /// is told why.
    #[test]
    fn a_run_from_a_slot_of_the_other_city_starts_anew_and_says_so() {
        let dir = std::env::temp_dir().join(format!("cathedral-test-boot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // It is not read, only found.
        std::fs::write(dir.join("old.save"), "").unwrap();
        let settings = SaveSettings {
            dir: dir.clone(),
            boot_slot: Some("old".into()),
        };
        let mut harness = Harness::with_saves(City::Terraces, &settings.in_city(City::Terraces));
        harness.send(BridgeCommand::Hello {
            position_m: player_position(),
            spatial_seq: 0,
        });
        // Last of all that the first pump says, so that nothing takes its place.
        let told = harness.step().pop();
        let Some(BridgeEvent::Loaded(Err(reason))) = told else {
            panic!("no refusal, but {told:?}");
        };
        assert_eq!(
            reason,
            "Could not load slot old: it was saved in the level city, so start the game with \
             CATHEDRAL_CITY=level to play it"
        );
        // It is said once.
        let said = |event: &BridgeEvent| matches!(event, BridgeEvent::Loaded(_));
        assert!(!harness.step().iter().any(said));
        assert!(harness.engine.world().is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The saves that a player of the level city has are made with this number, and
    /// they say nothing about a city. A change of its streets, rooms, areas or shelters
    /// costs those saves, so it has to be meant.
    #[test]
    fn a_save_of_the_level_city_has_the_number_of_its_streets_and_names_no_city() {
        let mut harness = Harness::new();
        harness.start();
        let engine = harness.engine.engine.as_ref().unwrap();
        let checkpoint = engine.checkpoint(harness.now);
        println!("LIV_LEVEL_GEOMETRY {:#018x}", checkpoint.geometry);
        assert_eq!(checkpoint.geometry, 0xa581_0c0b_007b_e240);
        let written = serde_json::to_value(&checkpoint).unwrap();
        assert!(written.get("terraced").is_none());
        assert_eq!(written["version"], 9);
    }

    /// The sim stays level under the city that climbs: the player comes in from the
    /// height of the street, everybody goes out at the height of theirs, and a load
    /// puts the player back up where they stood.
    #[test]
    fn the_sim_is_level_under_the_city_that_climbs() {
        let dir = std::env::temp_dir().join(format!("cathedral-test-hill-{}", std::process::id()));
        let ground = Ground::of(City::Terraces);
        let mut harness = Harness::in_city(City::Terraces, dir.clone());
        harness.engine.stand_on(ground.clone());
        let drawn = Vec3::from(player_position()) + Vec3::Y * 30.0;
        harness.send(BridgeCommand::Hello {
            position_m: Position::try_from(drawn).unwrap(),
            spatial_seq: 0,
        });
        let check = |engine: &LocalEngine, city: &PublicSnapshot, when: &str| {
            let world = engine.world().expect("the city is live");
            let (mut asked, mut highest, mut faults) = (0, 0.0_f64, Vec::new());
            for actor in &city.actors {
                let level = world.characters[&actor.id].position_m();
                // Who has taken a step since is somewhere else by now.
                if (level.x, level.z) != (actor.position_m.x, actor.position_m.z) {
                    continue;
                }
                asked += 1;
                highest = highest.max(actor.position_m.y);
                let wanted = ground.raise(level).y;
                if actor.position_m.y != wanted {
                    faults.push(format!("{}: {}, not {wanted}", actor.id, actor.position_m));
                }
            }
            println!(
                "LIV_CAST {when} asked={asked} highest={highest:.2} faults={}",
                faults.len()
            );
            assert!(faults.is_empty(), "{when}: {faults:#?}");
            assert!(asked > 100, "{when}: only {asked}");
            assert!(highest > 30.0, "{when}: nobody above {highest}");
        };
        // The first word of the city, and the next time that anything changes in it.
        let mut city = None;
        harness.run_until("the city", |message| {
            if let EngineMessage::Ready { snapshot, .. } = message {
                city = Some(snapshot.clone());
            }
            city.is_some()
        });
        check(&harness.engine, &city.unwrap(), "at the start");
        let mut city = None;
        harness.run_until("a change", |message| {
            if let EngineMessage::Snapshot(snapshot) = message {
                city = Some(snapshot.clone());
            }
            city.is_some()
        });
        check(&harness.engine, &city.unwrap(), "after a change");
        let world = harness.engine.world().expect("the city is live");
        let player = world.characters[&SimActorId::from_raw(PLAYER_ID)].position_m();
        assert!((player.y - 0.91).abs() < 0.05, "the player is at {player}");

        harness.send(BridgeCommand::Save {
            slot: "hill".into(),
            host: HostSave::default(),
        });
        harness.wait_for("the save", |event| {
            matches!(event, BridgeEvent::Saved(Ok(_)))
        });
        harness.send(BridgeCommand::Load {
            slot: "hill".into(),
        });
        let (mut back, mut city) = (None, None);
        harness.wait_for("the saved city", |event| {
            match event {
                BridgeEvent::Restored { position_m, .. } => {
                    back = Some(Vec3::from(*position_m));
                }
                BridgeEvent::Message(message) => {
                    if let EngineMessage::Ready { snapshot, .. } = &**message
                        && back.is_some()
                    {
                        city = Some(snapshot.clone());
                    }
                }
                _ => {}
            }
            city.is_some()
        });
        check(&harness.engine, &city.unwrap(), "after a load");
        let back = back.unwrap();
        assert!(back.distance(drawn) < 0.001, "{back}, not {drawn}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A voice still being made for the replaced world never speaks in the
    /// loaded one — not even under the speech id the loaded world goes on to
    /// use, since its ids carry on from the save (D06, Alibi R3). The speech
    /// workers are the same processes either side of the load; only what they
    /// finish for the old engine is left unheard.
    #[test]
    fn a_voice_owed_to_the_replaced_world_is_not_heard_in_the_loaded_one() {
        let dir = std::env::temp_dir().join(format!(
            "cathedral-test-voice-saves-{}",
            std::process::id()
        ));
        let mut harness = Harness::saving_to(dir.clone());
        harness.start();
        harness.send(BridgeCommand::Save {
            slot: "voice".into(),
            host: HostSave::default(),
        });
        harness.wait_for("the save", |event| {
            matches!(event, BridgeEvent::Saved(Ok(_)))
        });
        harness.send(BridgeCommand::Load {
            slot: "voice".into(),
        });
        harness.wait_for("the load", |event| {
            matches!(event, BridgeEvent::Loaded(Ok(_)))
        });

        let backends = harness
            .guard
            ._backends
            .as_ref()
            .expect("the backends started")
            .sender();
        let lost = |event_id: &str| BackendEvent::TtsDone {
            event_id: SpeechEventId(event_id.into()),
            result: Err(cathedral_sim::SpeechError::new("the line was lost")),
        };
        // The first engine's speech-1, finishing late…
        backends.send(lost("speech-1#0"));
        assert_eq!(harness.tts_failures(), Vec::<String>::new());
        // …and this engine's own.
        backends.send(lost("speech-1#1"));
        assert_eq!(harness.tts_failures(), vec!["speech-1".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A dead engine must look exactly like a dead sidecar: the game keeps
    /// running, offline.
    #[test]
    fn a_failed_start_disconnects_instead_of_crashing_the_game() {
        let (handle, inbox, _guard, mut engine) = spawn(
            &fake_config(),
            &WeatherSettings::default(),
            &SaveSettings::default(),
        );
        assert!(matches!(
            inbox.try_recv(),
            Some(BridgeEvent::ProcessStarted)
        ));

        // No hello: nothing can be polled, and nothing is emitted.
        engine.pump(0.0);
        assert!(inbox.try_recv().is_none());

        engine.fail("the actor engine panicked: boom".to_string());
        assert!(matches!(
            inbox.try_recv(),
            Some(BridgeEvent::Disconnected(reason)) if reason.contains("panicked")
        ));

        // A dead engine still drains its queue, so producers never see a full
        // bridge and block.
        handle
            .try_send(BridgeCommand::PlayerSound {
                sound_id: "fart".into(),
            })
            .expect("room in the queue");
        engine.pump(1.0);
        assert!(inbox.try_recv().is_none());
    }

    #[test]
    fn every_player_command_translates_into_the_engine_vocabulary() {
        // `Hello` is the pump's own business: it builds the engine rather than
        // being fed to it.
        assert!(
            translate(
                BridgeCommand::Hello {
                    position_m: player_position(),
                    spatial_seq: 0,
                },
                &Ground::default(),
            )
            .is_none()
        );

        let translated = translate(
            BridgeCommand::SpatialUpdate {
                position_m: Position::new(1.0, 2.0, 3.0).unwrap(),
                spatial_seq: 7,
                facing_yaw: 0.5,
            },
            &Ground::default(),
        )
        .expect("a spatial update");
        let EngineCommand::SpatialUpdate {
            spatial_seq,
            updates,
        } = translated
        else {
            panic!("expected a spatial update");
        };
        assert_eq!(spatial_seq, 7);
        assert_eq!(updates.len(), 1, "only the player ever moves");
        assert_eq!(updates[0].actor_id.as_str(), "player");
        assert_eq!(updates[0].position_m, SimVec3::new(1.0, 2.0, 3.0));
        assert_eq!(updates[0].facing_yaw, Some(0.5));

        let translated = translate(
            BridgeCommand::PlayerAudioBegin {
                wav_basename: "player-recording-1.wav".into(),
            },
            &Ground::default(),
        )
        .expect("an audio begin");
        assert!(matches!(
            translated,
            EngineCommand::PlayerAudioBegin { sample_rate, .. } if sample_rate == STREAM_SAMPLE_RATE
        ));
    }

    /// The microphone worker writes into the directory the handle names, and
    /// the guard owns it: dropping the guard must take the recordings with it.
    #[test]
    fn the_handle_names_a_private_directory_the_guard_owns() {
        let (handle, _inbox, guard, _engine) = spawn(
            &fake_config(),
            &WeatherSettings::default(),
            &SaveSettings::default(),
        );
        let directory = handle.runtime_dir().to_path_buf();
        assert!(directory.is_dir());
        assert!(
            directory
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("cathedral-smart-actors-")),
            "{} is not a session audio directory",
            directory.display()
        );

        drop(guard);
        assert!(!directory.exists());
    }

    fn speaks(cloud: bool, local: bool) -> Capabilities {
        Capabilities::new(true, false, false, cloud, local, TtsBackendKind::Off)
    }

    /// The two wordings are Python's (`server.py:500-512`), and both have to
    /// reach the player: a silent cast with no explanation is the bug.
    #[test]
    fn an_unavailable_or_invalid_voice_falls_back_to_off_and_says_why() {
        // Available: selected, nothing to report.
        assert_eq!(
            select_tts_backend("Local", &speaks(false, true)),
            (TtsBackendKind::Local, None)
        );
        assert_eq!(
            select_tts_backend(" cloud ", &speaks(true, false)),
            (TtsBackendKind::Cloud, None)
        );
        // Explicitly off: silent by request, so no complaint.
        assert_eq!(
            select_tts_backend("off", &speaks(true, true)),
            (TtsBackendKind::Off, None)
        );
        // Configured but unavailable.
        assert_eq!(
            select_tts_backend("local", &speaks(true, false)),
            (
                TtsBackendKind::Off,
                Some("Configured local NPC voice backend is unavailable; voices are off".into())
            )
        );
        assert_eq!(
            select_tts_backend("cloud", &speaks(false, true)),
            (
                TtsBackendKind::Off,
                Some(NO_VOICE_KEY.into())
            )
        );
        // A typo is not a backend.
        assert_eq!(
            select_tts_backend("automatic", &speaks(true, true)),
            (
                TtsBackendKind::Off,
                Some("Configured NPC voice mode is invalid; voices are off".into())
            )
        );
    }

    /// The handshake reports the probe, not a wish: each subsystem degrades on
    /// its own, and a voice the run cannot produce is `off` *with a reason*.
    ///
    /// Driven from the probe rather than from `build`, because a real-mode build
    /// on a developer machine would report whatever keys happen to be in the
    /// environment — and open a websocket to say so.
    #[test]
    fn the_handshake_reports_exactly_what_the_probe_found() {
        // Nothing configured: no key, no worker scripts.
        let (capabilities, message) = engine_capabilities(BackendCapabilities::default(), "local");
        assert!(!capabilities.llm && !capabilities.stt && !capabilities.tts);
        assert_eq!(capabilities.tts_selected, TtsBackendKind::Off);
        assert_eq!(
            message.as_deref(),
            Some("Configured local NPC voice backend is unavailable; voices are off")
        );

        // A cloud key alone: the microphone works, the cloud voice works, and
        // cognition (a *different* provider's key) is untouched by its absence.
        let cloud_only = BackendCapabilities {
            stt_cloud: true,
            tts_cloud: true,
            ..BackendCapabilities::default()
        };
        let (capabilities, message) = engine_capabilities(cloud_only, "cloud");
        assert!(!capabilities.llm, "speech never speaks for cognition");
        assert!(capabilities.stt && capabilities.stt_cloud && !capabilities.stt_local);
        assert!(capabilities.tts && capabilities.tts_cloud && !capabilities.tts_local);
        assert_eq!(capabilities.tts_selected, TtsBackendKind::Cloud);
        assert!(message.is_none(), "the configured voice works");

        // A local worker but no key: the local voice is selectable, the cloud
        // one is not.
        let local_only = BackendCapabilities {
            llm: true,
            stt_local: true,
            tts_local: true,
            ..BackendCapabilities::default()
        };
        let (capabilities, _) = engine_capabilities(local_only, "local");
        assert!(capabilities.llm && capabilities.stt_local && capabilities.tts_local);
        assert_eq!(capabilities.tts_selected, TtsBackendKind::Local);
    }

    fn shipped(city: City, config: &SmartActorsConfig) -> Built {
        build(city, config, &WeatherSettings::default(), None).expect("the shipped assets")
    }

    #[test]
    fn the_cast_walks_the_streets_of_the_city_that_is_played_in() {
        for city in [City::Level, City::Terraces] {
            let (seed, ..) = shipped(city, &fake_config());
            let nav = seed.config.nav.as_ref();
            let nav = nav.expect("a street graph with its rooms");
            assert_eq!(nav.is_terraced(), city == City::Terraces);
        }
    }

    /// Fake mode listens and speaks: the Rust fakes stand in for every provider,
    /// so the microphone worker is spawned and the cast has a (silent) voice.
    #[test]
    fn fake_mode_reports_every_capability_and_selects_the_configured_voice() {
        let (seed, _backends, minter, _log) = shipped(City::Level, &fake_config());
        assert!(matches!(minter, Minter::Fake));
        assert!(seed.capabilities.llm);
        assert!(
            seed.capabilities.stt && seed.capabilities.stt_cloud && seed.capabilities.stt_local
        );
        assert!(
            seed.capabilities.tts && seed.capabilities.tts_cloud && seed.capabilities.tts_local
        );
        assert_eq!(seed.capabilities.tts_selected, TtsBackendKind::Local);
        assert!(seed.config.tts_startup_message.is_none(), "the voice works");
        assert_eq!(
            seed.config.stt_stream_grace_seconds, 2.0,
            "the grace window the router parks a committed recording for"
        );
    }

    /// The game is the one caller whose player is actually standing somewhere,
    /// so it is the one caller that gates idle turns
    /// (features/gate_idle_cognition_on_proximity.md, then
    /// features/gate_idle_cognition_on_novelty.md). The sim defaults to ungated
    /// for the tests and the headless runner, so a broken mapping here would
    /// silently restore the ~1,100 calls/hour these features remove — nothing
    /// else would fail.
    #[test]
    fn the_game_gates_idle_cognition_on_the_players_neighborhood_and_on_news() {
        let (seed, _backends, _fake, _log) = shipped(City::Level, &fake_config());
        assert_eq!(seed.config.idle_mode, IdleCognitionMode::Stage);
        assert_eq!(seed.config.stage.radius_m, DEFAULT_STAGE_RADIUS_M);
        assert_eq!(seed.config.stage.max_actors, DEFAULT_STAGE_MAX_ACTORS);
        assert!(seed.config.idle_requires_news);

        // `mode: "all"` is the documented rebuild-free way back to the old
        // city-wide clock, and `require_news: false` the way back to paying for
        // silence. Both have to actually reach the engine.
        let ungated = SmartActorsConfig {
            idle_cognition: IdleCognitionSettings {
                mode: "all".into(),
                require_news: false,
                ..IdleCognitionSettings::default()
            },
            ..fake_config()
        };
        let (seed, _backends, _fake, _log) = shipped(City::Level, &ungated);
        assert_eq!(seed.config.idle_mode, IdleCognitionMode::All);
        assert!(!seed.config.idle_requires_news);
    }

    /// The transcription backend is handed a path, and the microphone worker
    /// writes to one: they must be the same directory (D28), or the first
    /// utterance resolves as a missing file.
    #[test]
    fn the_engine_transcribes_from_the_directory_the_microphone_records_into() {
        let session_id = SessionDir::new_session_id();
        let session = SessionDir::create(&session_id).expect("a private audio directory");
        let path = session.path().to_path_buf();

        let (seed, backends, _fake, _log) = build(
            City::Level,
            &fake_config(),
            &WeatherSettings::default(),
            Some(session),
        )
        .expect("the shipped assets");
        assert_eq!(seed.config.runtime_dir, path);
        assert_eq!(backends.runtime_dir(), Some(path.as_path()));

        drop(backends);
        assert!(!path.exists(), "the backends own the directory");
    }
}
