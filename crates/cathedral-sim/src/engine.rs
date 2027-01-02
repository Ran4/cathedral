//! The engine (`server.py`'s `SmartActorServer`, minus the wire).
//!
//! One authoritative [`World`], one [`NpcScheduler`] that mutates it, one
//! [`ConversationFloor`] that paces it, and one pump — [`Engine::poll`] — that
//! the host calls every frame with the commands it collected and the clock it
//! reads. Everything the engine wants to say comes back as a `Vec` of
//! [`EngineMessage`]; everything it wants done goes out through the backend
//! traits. No channels, no threads, no clock, no IO (D22).
//!
//! The pump order is Python's (`server.py:726-739`) and it is load-bearing:
//! commands, then the scheduler (which may apply a finished turn and emit its
//! domain events), then the speech router, then the event fan-out (which
//! acquires the floor that gates the *next* poll's scheduler), then the
//! snapshot. Player commands that mutate the world flush their own events and
//! snapshot inline, *before* their `CommandResult`, so a side effect that landed
//! reaches the game even when the action it came with fails
//! (`server.py:1013-1025`). A player *position* update is the exception: it
//! rides the hot channel and no longer bumps the revision at all
//! ([`World::update_positions`]), so it neither needs nor triggers that flush.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::PathBuf,
    sync::Arc,
};

use serde_json::{Value, json};

use crate::{
    HEARING_RADIUS_M, MAX_BELL_CATCHUP_OFFICES, MAX_MOVEMENT_CATCHUP_SLICES, MOVEMENT_TICK_SECONDS,
    OFFER_LAPSE_RADIUS_M, PLACE_ARRIVE_RADIUS_M,
    actions::{self, apply_action},
    areas::AreaMap,
    attention::{
        CuriosityConfig, IdleCognitionMode, IdleGate, Novelty, StageConfig, WarmExchanges, on_stage,
    },
    character::{
        BodySlot, Character, Control, GutEntry, IntentTarget, PocketedUnit, StatusKind,
        TravelIntent,
    },
    checkpoint::{
        CHECKPOINT_VERSION, Checkpoint, CheckpointLabel, RestoreError, geometry_fingerprint,
    },
    clock::{Office, Weekday, WorldClock, WorldTime, stroke_times},
    custody,
    error::{CommandError, CommandErrorCode, EngineInitError},
    event::{DomainEvent, EventType},
    floor::ConversationFloor,
    gesture::{self, GestureKind},
    ids::{ActorId, FactId, ItemId, SpeechEventId},
    inventory::StockSpec,
    item::{CONDITION_METADATA_KEY, CONDITION_POOPSTAINED, Item, POOP_KIND},
    math::Vec3,
    nav::NavData,
    night::{NightGate, NightOffice, NightOfficeConfig, stage_occupied},
    notices,
    perception::{cap_first, emit_sound, identify, sees},
    prompt::PromptEnv,
    round::{self, Census, Round},
    scheduler::{NpcScheduler, SchedulerEvent, background_turn_order, stage_turn_order},
    seed::{WorldConfig, WorldSeed, build_world},
    snapshot::{ItemSnapshot, PublicSnapshot},
    sounds::SoundCatalog,
    speech_router::{SpeechContext, SpeechRouter},
    status::{STATE_UNAVAILABLE, StatusEvent, Subsystem},
    things::FurnitureOp,
    traits::{
        Cognition, Completion, Sight, SttBackendKind, Transcription, TranscriptionOutcome, Tts,
        TtsBackendKind, TtsOutcome,
    },
    weather::{
        LightningStrike, ShelterMap, WeatherConfig, WeatherKind, WeatherSample, WeatherTimeline,
    },
    world::{SpatialActorUpdate, World},
};

/// The borrows the speech router needs, taken from disjoint [`Engine`] fields.
///
/// A macro rather than a method: a `fn speech_context(&mut self)` would borrow
/// *all* of `self`, and the router — which is also a field of `self` — has to be
/// the receiver of the very call it is an argument to.
macro_rules! speech_context {
    ($engine:ident) => {
        SpeechContext {
            world: &mut $engine.world,
            floor: &mut $engine.floor,
            scheduler: &mut $engine.scheduler,
            conversation: &mut $engine.conversation,
            conversation_prose: &$engine.env.strings().conversation,
            transcript: &mut $engine.transcript,
            transcription: $engine.transcription.as_mut(),
            tts: $engine.tts.as_mut(),
            player_id: &$engine.config.player_id,
            runtime_dir: $engine.config.runtime_dir.as_path(),
            fake_mode: $engine.config.fake_mode,
            tts_selected: $engine.tts_selected,
        }
    };
}

/// `SMART_ACTORS_SOUND_COOLDOWN_SECONDS` (`server.py:452-454`).
pub const DEFAULT_SOUND_COOLDOWN_SECONDS: f64 = 2.0;
pub const MAX_SOUND_COOLDOWN_SECONDS: f64 = 3_600.0;
/// `NPC_TURN_DELAY_SECONDS` (`server.py:514-518`).
pub const DEFAULT_TURN_DELAY_SECONDS: f64 = 1.0;
/// The provider-backoff ceiling (`scheduler.py:128-130`).
pub const DEFAULT_MAXIMUM_BACKOFF_SECONDS: f64 = 60.0;
/// `STT_STREAM_COMPLETION_GRACE_MS` (speech spec; carried, unused until P6).
pub const DEFAULT_STT_STREAM_GRACE_SECONDS: f64 = 2.0;
pub const MIN_STT_STREAM_GRACE_SECONDS: f64 = 0.2;
/// `command_result.message` is truncated here (`server.py:980`).
pub const MAX_COMMAND_MESSAGE_CHARS: usize = 300;
/// A player action's successful reply is cut here instead: an ask or a
/// telling answered with several accounts keeps every one whole on the Case
/// tab.
pub const MAX_COMMAND_REPLY_CHARS: usize = 2000;
/// `tts_failed.reason` is truncated here (`server.py:2018`).
pub const MAX_TTS_FAILURE_REASON_CHARS: usize = 160;

/// Default real seconds per game day: one game day per real hour (24×), Skyrim's
/// number (`features/implemented/movement/01_the_clock.md` §9).
pub const DEFAULT_SECONDS_PER_DAY: f64 = 3_600.0;
/// Default night brightness floor — genuinely dark, lifted only by lamps and the
/// moon (`features/implemented/movement/01_the_clock.md` §5).
pub const DEFAULT_NIGHT_BRIGHTNESS: f64 = 0.05;
/// The world sound the offices ring. Audible at 600 m — most of the city — which
/// is exactly why it reaches the player as a bell but never as a percept: the
/// office is a clock, not an event (`assets/sounds/catalog.toml`,
/// `features/implemented/movement/01_the_clock.md` §7).
const TOWN_BELL_SOUND_ID: &str = "town_bell";

/// Status state the voice selection adds to the scheduler's `STATE_*` set.
const STATE_SELECTED: &str = "selected";

/// What this engine can actually do (`server.py:837-849`).
///
/// Three independent capabilities, computed once at construction: a missing
/// `ELEVENLABS_API_KEY` must take the cloud voices down without taking the
/// microphone or cognition with it. The
/// derived `stt`/`tts` ORs are kept so the HUD does not re-derive them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub llm: bool,
    pub stt: bool,
    pub stt_cloud: bool,
    pub stt_local: bool,
    pub tts: bool,
    pub tts_cloud: bool,
    pub tts_local: bool,
    /// The selection *after* the availability fallback (`server.py:493-513`).
    pub tts_selected: TtsBackendKind,
}

impl Default for Capabilities {
    /// Nothing is configured — the all-false block `test_ready_contains_…`
    /// (test 5) pins.
    fn default() -> Self {
        Self {
            llm: false,
            stt: false,
            stt_cloud: false,
            stt_local: false,
            tts: false,
            tts_cloud: false,
            tts_local: false,
            tts_selected: TtsBackendKind::Off,
        }
    }
}

impl Capabilities {
    /// Derive `stt`/`tts` from the four independent probes, so the ORs can never
    /// drift from the booleans they summarize.
    pub fn new(
        llm: bool,
        stt_cloud: bool,
        stt_local: bool,
        tts_cloud: bool,
        tts_local: bool,
        tts_selected: TtsBackendKind,
    ) -> Self {
        Self {
            llm,
            stt: stt_cloud || stt_local,
            stt_cloud,
            stt_local,
            tts: tts_cloud || tts_local,
            tts_cloud,
            tts_local,
            tts_selected,
        }
    }
}

/// Everything the host configures (`config.ron` → here; no env reads in the sim).
#[derive(Debug, Clone, PartialEq)]
pub struct EngineConfig {
    /// `"player"`. The engine refuses to start without this character.
    pub player_id: ActorId,
    /// Gates `DebugPlayerSay` (`server.py:1028-1031`).
    pub fake_mode: bool,
    pub sounds_enabled: bool,
    /// Clamped to `[1, 360]` by `build_world`.
    pub view_cone_degrees: f64,
    /// Clamped to `[0, 3600]` here.
    pub sound_cooldown_seconds: f64,
    pub turn_delay_seconds: f64,
    pub maximum_backoff_seconds: f64,
    /// The configured voice backend, after the host's availability fallback.
    pub tts_selected: TtsBackendKind,
    /// Whether somebody may whisper, be tired or shout ([`crate::delivery`]).
    ///
    /// Defaults to **on**, for it does nothing until the cloud speaks: with the
    /// local voices or none the prompt never names it. `config.ron:
    /// smart_actors.voice_directions` and `CATHEDRAL_NO_VOICE_DIRECTIONS` turn it
    /// off.
    pub voice_directions: bool,
    /// Why the configured voice backend is *not* the one above — set by the host
    /// when its availability fallback silenced an invalid or unavailable choice
    /// (`server.py:500-512`). Emitted once as a `tts`/`unavailable` status right
    /// after `ready` (`server.py:860-861`), so a player whose cast is mute is
    /// told why instead of being left to guess.
    pub tts_startup_message: Option<String>,
    /// Clamped to at least [`MIN_STT_STREAM_GRACE_SECONDS`].
    pub stt_stream_grace_seconds: f64,
    /// The private directory the microphone worker writes recordings into
    /// (D28 — cathedral-backends creates and owns it).
    ///
    /// The sim only *names* files in it: a basename from the game becomes the
    /// `PathBuf` a [`Transcription`] backend is handed. Nothing here opens a
    /// file (D22); an empty path simply yields the bare basename, which is what
    /// the text-only tests and the headless runner want.
    pub runtime_dir: PathBuf,
    /// Whether the round-robin lane is gated on the player's neighborhood
    /// (`features/gate_idle_cognition_on_proximity.md`).
    ///
    /// Defaults to [`IdleCognitionMode::All`] — the pre-gate behavior — so the
    /// tests and the headless runner keep exercising the whole cast without
    /// having to fake proximity. `config.ron` puts the *game* on `Stage`, and
    /// setting it back to `"all"` there is a rebuild-free A/B.
    ///
    /// It also decides the rotation's weights at construction: `All` keeps
    /// `background_turn_order`'s Major ×4 / Ambient ×0, `Stage` takes
    /// `stage_turn_order`'s flattened ones.
    pub idle_mode: IdleCognitionMode,
    /// The neighborhood itself, when `idle_mode` is [`IdleCognitionMode::Stage`].
    pub stage: StageConfig,
    /// Whether an on-stage actor also needs *news* to take an idle turn
    /// (`features/gate_idle_cognition_on_novelty.md`).
    ///
    /// Proximity decides who is worth simulating; this decides whether there is
    /// anything to simulate. Without it, standing still in a market re-asks the
    /// six people around you every three seconds whether anything has changed,
    /// and pays ~2.2k input tokens each time to be told it has not.
    ///
    /// Only consulted under [`IdleCognitionMode::Stage`]: `All` exists to
    /// reproduce the pre-gate behavior exactly, and hashing the whole city's
    /// perspective every poll would be a strange thing for the mode whose entire
    /// point is that nothing is gated.
    ///
    /// Defaults to off for the same reason `idle_mode` defaults to `All` — the
    /// tests and the headless runner keep the old behavior unless they ask for
    /// this, and `config.ron` turns it on for the game as a rebuild-free A/B.
    pub idle_requires_news: bool,
    /// Whether *unprompted* initiative is also a fact about the character
    /// (`features/gate_idle_cognition_on_novelty.md` §2).
    ///
    /// News decided whether there is anything to think about; this decides who
    /// bothers. Without it, all ~500 people you walk past think about you the
    /// moment you enter their street — one turn each rather than a rotation,
    /// which the novelty gate made affordable but no less silly.
    ///
    /// Rides on `idle_requires_news`, which is the only path that consults it,
    /// and defaults to off for the same reason: nothing but `config.ron` changes
    /// behavior that the shipped tests pin.
    pub idle_curiosity: CuriosityConfig,
    /// The world's clock — the seven offices, the week, the sun's brightness
    /// (`features/implemented/movement/01_the_clock.md`). A pure projection of the `now` the
    /// host already passes to [`Engine::poll`], so it keeps the sim clock-free.
    pub clock: WorldClock,
    /// Whether crossing an office rings the town bell for the player. On by
    /// default; the bell is a *sound*, never a percept, so it costs no tokens.
    pub ring_the_offices: bool,
    /// Pure deterministic weather authority. Presentation-only quality knobs
    /// never enter the sim config.
    pub weather: WeatherConfig,
    /// Named, navigable social shelter destinations loaded by the host.
    pub shelters: Arc<ShelterMap>,
    /// The baked walkable surface and street graph, when the host has one to
    /// give. `None` — the default — means nobody walks: every existing caller
    /// builds config as `EngineConfig { .., ..default() }`, so the whole test
    /// suite and the frozen fixtures inherit `None` and are byte-for-byte
    /// unchanged. Movement only happens once a host sets this
    /// (`features/implemented/movement/02_navigation.md`).
    pub nav: Option<Arc<NavData>>,
    /// The Night Office (movement M6): the second cognition lane, and the three
    /// tiers it serves ([`crate::night`]).
    ///
    /// Defaults to **off**, like every gate before it, so the whole test suite,
    /// the frozen fixtures and any library embedder keep their exact behaviour
    /// until they ask for a night. `config.ron` turns it on for the game and
    /// `--night-office` for the headless runner.
    pub night_office: NightOfficeConfig,
    /// Whether hands may chalk the walls ([`crate::marks`]).
    ///
    /// Defaults to **on**, like the dogs and for the same reason: marks cost
    /// no tokens, and the layer is inert until something writes one — every
    /// nav-less test and every frozen fixture keeps a bare wall either way.
    /// `config.ron: smart_actors.marks.enabled` and `CATHEDRAL_NO_MARKS` turn
    /// them off for ablation.
    pub marks_enabled: bool,
    /// The per-kind chalk switches, so one writer can be silenced without
    /// losing the medium ([`crate::marks::MarkKindSwitches`]).
    pub mark_kinds: crate::marks::MarkKindSwitches,
    /// Multiplies elapsed time in the chalk decay. `1.0` in the game; a test
    /// or a drive run raises it to weather a wall in seconds instead of days.
    pub marks_decay_scale: f64,
    /// Whether the knowledge layer is live (`features/knowledge_and_rumor/`).
    /// Defaults to **on**, like the marks and for the same reason: it is inert
    /// until something is seeded or minted. `CATHEDRAL_NO_KNOWLEDGE` turns it off.
    pub knowledge_enabled: bool,
    /// Extra authored fact packs, as JSON **text** — the sim never touches the
    /// filesystem. Merged over the embedded catalog before seeding, in order; a
    /// duplicate id is a startup diagnostic and the pack is dropped. This is the
    /// soft seam, and only the headless runner fills it: a row naming somebody
    /// this world lacks is skipped with a diagnostic. The game host plants fact
    /// rows through [`Self::case_packs`], which refuses such a row instead.
    pub fact_packs: Vec<String>,
    /// Case packs ([`crate::inquiry`]), as JSON text: fact rows, the retellings
    /// already abroad and the inquiries about them. [`Engine::new`] installs
    /// them once, after the catalog; a restore installs nothing, because the
    /// saved world carries its inquiries (D02). This is the strict seam: a pack
    /// with a dangling reference fails construction with
    /// [`EngineInitError::CasePack`].
    pub case_packs: Vec<String>,
    /// Measurement lever: every salience band and multiplier at 1.0
    /// ([`crate::knowledge::SalienceTable::flat`]). **Not a gameplay switch and
    /// not in `config.ron`** — `cathedral-headless --pollen-flat`, and the identity
    /// run the flat-table check is made of.
    pub pollen_flat: bool,
    /// Measurement lever: the salience factor deleted from the roll expression
    /// entirely, which is the baseline [`Self::pollen_flat`] must reproduce field
    /// for field (`02_numbers.md` §5). `cathedral-headless --pollen-no-salience`.
    pub pollen_no_salience: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            player_id: ActorId::from_raw("player"),
            fake_mode: false,
            sounds_enabled: true,
            view_cone_degrees: crate::DEFAULT_VIEW_CONE_DEGREES,
            sound_cooldown_seconds: DEFAULT_SOUND_COOLDOWN_SECONDS,
            turn_delay_seconds: DEFAULT_TURN_DELAY_SECONDS,
            maximum_backoff_seconds: DEFAULT_MAXIMUM_BACKOFF_SECONDS,
            tts_selected: TtsBackendKind::Off,
            voice_directions: true,
            tts_startup_message: None,
            stt_stream_grace_seconds: DEFAULT_STT_STREAM_GRACE_SECONDS,
            runtime_dir: PathBuf::new(),
            idle_mode: IdleCognitionMode::All,
            stage: StageConfig::default(),
            idle_requires_news: false,
            idle_curiosity: CuriosityConfig::default(),
            clock: WorldClock::new(
                DEFAULT_SECONDS_PER_DAY,
                Office::Dayspring,
                0,
                DEFAULT_NIGHT_BRIGHTNESS,
            ),
            ring_the_offices: true,
            // Library embedders and frozen fixtures get the documented stable
            // clear fallback. Shipped hosts pass their explicit (enabled)
            // weather settings instead of inheriting this compatibility default.
            weather: WeatherConfig {
                enabled: false,
                ..WeatherConfig::default()
            },
            shelters: Arc::new(ShelterMap::default()),
            nav: None,
            night_office: NightOfficeConfig::default(),
            marks_enabled: true,
            mark_kinds: crate::marks::MarkKindSwitches::default(),
            marks_decay_scale: 1.0,
            knowledge_enabled: true,
            fact_packs: Vec::new(),
            case_packs: Vec::new(),
            pollen_flat: false,
            pollen_no_salience: false,
        }
    }
}

/// Everything the host asks the engine to do, in one ordered queue (D27).
#[derive(Debug, Clone, PartialEq)]
pub enum EngineCommand {
    // -------- player / game (formerly the `BridgeCommand` wire types)
    SpatialUpdate {
        spatial_seq: i64,
        updates: Vec<SpatialActorUpdate>,
    },
    PlayerOffer {
        request_id: String,
        item_id: ItemId,
        /// Mandatory and non-null, even though the sim supports broadcast offers
        /// (D13): the game UI always has a gaze target.
        target_id: ActorId,
        /// How many units of a stack to hold out — `None` offers the whole
        /// stack. The offer UI only sets this for the coin purse, where the
        /// player picks a count (`features/food_and_items/05_the_llm_seam.md`
        /// §7); every other item stays whole-stack in v1.
        quantity: Option<u32>,
        position_m: Vec3,
        spatial_seq: i64,
    },
    PlayerAccept {
        request_id: String,
        item_id: ItemId,
        position_m: Vec3,
        spatial_seq: i64,
    },
    PlayerDecline {
        request_id: String,
        item_id: ItemId,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The one player action with no position: you can withdraw an offer from
    /// anywhere.
    PlayerRetract {
        request_id: String,
        item_id: ItemId,
    },
    /// The player's own inventory verbs (`features/extra_pockets.md` M1): the
    /// right-click menu's counterparts to the LLM's `pocket_item`/`retrieve_item`
    /// /`swallow`/`gargle`/`expel`/`eat`. All position-free — what you do with
    /// your own body needs nobody else nearby — except [`Self::PlayerSpit`].
    PlayerPocket {
        request_id: String,
        item_id: ItemId,
        slot: BodySlot,
    },
    PlayerRetrieve {
        request_id: String,
        item_id: ItemId,
    },
    PlayerSwallow {
        request_id: String,
        item_id: ItemId,
    },
    /// Spitting is aimed at somebody within 4 m, so it carries a position like
    /// an offer does.
    PlayerSpit {
        request_id: String,
        item_id: ItemId,
        target_id: ActorId,
        position_m: Vec3,
        spatial_seq: i64,
    },
    PlayerGargle {
        request_id: String,
        item_id: ItemId,
    },
    PlayerExpel {
        request_id: String,
    },
    /// Eating through the same verb the cast uses — the player's hunger is not
    /// modelled, but the item is consumed and the gut clock starts either way.
    PlayerEat {
        request_id: String,
        item_id: ItemId,
    },
    /// The three things the host's grab reflex tells the sim
    /// (`law_and_order.md` M4c/M4d). The reflex itself is host-side code
    /// watching the real distance every frame, with no provider round trip in
    /// it — that is the entire promise of the mechanic — so it is these
    /// commands, never a sim-side distance check, that earn the holder their
    /// percept and priority turn.
    ///
    /// Fire-and-forget, like [`Self::PlayerSound`]: a grab is not a request.
    PlayerGrabbed {
        holder_id: ActorId,
    },
    /// The player has begun pulling against the hands on them. Sent **once**
    /// when the pulling starts, not per frame: there is exactly one LLM turn in
    /// flight across the entire cast, so across a ~5 s struggle the holder gets
    /// one turn however often they are poked, and a per-second percept would buy
    /// five near-identical lines competing for one `since_your_last_turn`.
    PlayerStruggling,
    /// …and once if it succeeds.
    PlayerBrokeFree,
    /// Fire-and-forget: no `CommandResult` ever (`server.py:1066-1092`).
    PlayerSound {
        sound_id: String,
    },
    /// The drive-mode stand-in for world causes the sim does not model.
    DebugSound {
        sound_id: String,
        position_m: Vec3,
    },
    /// A world cause the *game* models, announcing itself: the first is a
    /// boiling rat colony (`features/rats.md` M2). Identical to
    /// [`Self::DebugSound`] in every respect but the name, which is the point —
    /// a shipped feature should not ride in on the debug verb. Unattributed
    /// (`emit_sound(world, None, …)`), so it is never anybody's act; the inbox
    /// coalescing counter bounds a cause that repeats.
    WorldSound {
        sound_id: String,
        position_m: Vec3,
    },
    /// The host's funeral rope: a new unnamed life, plus older Blood air
    /// remembered within Smallvoice's own carry. Fire-and-forget.
    Knell {
        years: u32,
        at: Vec3,
    },
    /// The host actually rang the civic bell. Reheats matching air but never
    /// mints; the radius comes from its sound descriptor.
    CivicPeal {
        rope: CivicRope,
        at: Vec3,
        radius_m: f64,
    },
    /// Debug carriage write (`features/npc_bodies.md` §8): set a body status on
    /// the named character to a clamped `0..=1` value. The `cathedral-headless
    /// --status` flag and the drive-mode `status` action both arrive as this;
    /// there is no `CommandResult` (a fire-and-forget developer poke), and a
    /// name that matches nobody is a `Diagnostic`, not a fault.
    DebugSetStatus {
        name: String,
        kind: StatusKind,
        value: f64,
    },
    /// The drive-mode stand-in for an arrest (`law_and_order.md` M4). Every
    /// judgement above `seize` is an LLM's, which is right — and which means a
    /// scripted run cannot reliably *reach* a seizure to look at the thing M4c
    /// and M4d actually build: the tether, the reflex, the strain meter. This is
    /// the same kind of poke `DebugSetStatus` is (the ale the sim does not
    /// model), and it goes through the same [`actions::take_into_charge`] a real
    /// arrest does, so what it stages is not a special case.
    ///
    /// `officer` is a name or an id; `target` defaults to the player, who is the
    /// case worth eyeballing. No `CommandResult`; a handle matching nobody is a
    /// `Diagnostic`, never a fault.
    DebugSeize {
        officer: String,
        target: Option<String>,
    },
    /// The stand-in for a debt (`features/implemented/chalking_the_walls.md` M1). A cross
    /// is chalked by the ward on an *aged, unsettled restitution notice*, and
    /// raising one of those is an LLM's judgement — so a scripted or offline
    /// run cannot otherwise reach the thing M1 builds: the door, the counter,
    /// the refusal.
    ///
    /// This raises exactly the notice `raise_notice` raises, back-dated past
    /// [`crate::notices::CROSS_AFTER_GAME_DAYS`] so the next beat chalks it.
    /// Everything downstream — the beat, the gate, the stamp — is the real
    /// code. Same poke as `DebugSetStatus`; a handle matching nobody is a
    /// `Diagnostic`, never a fault.
    DebugOwe {
        who: String,
    },
    /// CATHEDRAL_DRIVE `chalk` (`features/implemented/chalking_the_walls.md` M2). Puts a
    /// mark on an anchor by a named hand, so a scripted run can look at a
    /// forged cross — the case §2.3 is about, and the one no scripted run can
    /// otherwise reach, because drawing is an LLM's judgement.
    ///
    /// Both handles resolve by display name first, then by id, exactly as
    /// `status` and `seize` do. A handle matching nobody is a `Diagnostic`.
    DebugChalk {
        kind: String,
        anchor: String,
    },
    /// Hand the player an authored telling, or put it in a ward's air.
    DebugSeedFact {
        fact: String,
        ward: Option<String>,
    },
    /// A drive poke through the same claim constructor as the actor's verb.
    /// Bypasses its occasion and cap, while keeping all claim guardrails.
    DebugRaiseWord {
        who: String,
        topic: String,
        said: String,
    },
    /// CATHEDRAL_DRIVE `scrub`: wipe the nearest live mark off a named anchor.
    DebugScrub {
        anchor: String,
    },
    /// The player's press-and-hold over a mark
    /// (`features/implemented/chalking_the_walls.md` M3).
    ///
    /// Goes through the same [`crate::actions::apply_action`] `scrub_mark` an
    /// LLM's turn does, so the reach check, the witness percept and the nudge
    /// are the verb's and not a second implementation of them. The player has
    /// no sheet and takes no turns, which is exactly why this is a command
    /// rather than a verb call from a reply.
    PlayerScrubMark {
        mark_id: u64,
    },
    /// The player finished a press-and-hold with the pen against an anchor
    /// (`features/implemented/chalking_the_walls.md` M3), the writing half of
    /// [`Self::PlayerScrubMark`] and gated exactly as it is.
    ///
    /// `anchor` is a handle out of [`crate::actions::chalkable_anchors`] — the
    /// same string an LLM's `draw_mark` spells — because the host has no places
    /// registry and cannot invent one. It goes through `draw_mark` itself, so
    /// the pen, the reach, the anchor's slot, the already-there refusal, the
    /// witness percept and the nudge are the verb's and not a second
    /// implementation of them. Nothing here is a developer poke: unlike
    /// [`Self::DebugChalk`], every precondition holds.
    PlayerDrawMark {
        kind: crate::marks::MarkKind,
        anchor: String,
    },
    /// The player's hand on the game scratched in the stone by the Cut, through
    /// [`crate::merels::play`]. In [`Self::PlayerDoor`]'s shape and for its
    /// reasons: nobody else answers by this way in, and reach is the first
    /// thing it checks.
    PlayerMerels {
        request_id: String,
        hand: crate::merels::Hand,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The player's ask control (`M4_accounts_inquiries_findings.md`): have
    /// somebody give their account of a matter under inquiry without a word
    /// being spoken. It ends in the same [`crate::knowledge::recount`] as the
    /// `recount` verb an asked person answers with, so asking by the control
    /// and asking in speech record the same account.
    ///
    /// It carries no position: the hearing check reads where the last spatial
    /// update put the player.
    PlayerAsk {
        request_id: String,
        target_id: ActorId,
        inquiry_id: String,
    },
    /// The player's lodge control (`M4_accounts_inquiries_findings.md`): hand
    /// accounts out of their notes to an inquiry's reviewer, who reads the
    /// bundle at the next ringing of their office. Each of `accounts` is the
    /// fact and the speaker of one [`CaseAccount`], handed back as they came.
    /// Like [`Self::PlayerAsk`] it carries no position.
    PlayerLodge {
        request_id: String,
        inquiry_id: String,
        accounts: Vec<(FactId, ActorId)>,
    },
    /// The player's tell control (M6): hand accounts out of their notes to
    /// the person faced, who holds each fact from then on as the player told
    /// it, through [`crate::inquiry::tell`]. `accounts` are handed back as
    /// [`Self::PlayerLodge`]'s are. Like [`Self::PlayerAsk`] it carries no
    /// position.
    PlayerTell {
        request_id: String,
        target_id: ActorId,
        accounts: Vec<(FactId, ActorId)>,
    },
    /// The player's examine control (M6): ask `examiner`, within arm's reach
    /// and standing, to compare two things the player carries or to walk the
    /// way they know while the hoist lifts (M8), through
    /// [`crate::things::examine`]. Like [`Self::PlayerAsk`] it carries no
    /// position.
    PlayerExamine {
        request_id: String,
        examiner: ActorId,
    },
    /// The player's agree control (M7): take up the agreement with id
    /// `agreement` with its other party, who must be in earshot, through
    /// [`crate::agreements::accept`]. Like [`Self::PlayerAsk`] it carries no
    /// position.
    PlayerAgree {
        request_id: String,
        agreement: String,
    },
    /// The player's hand on a door of the rooms layer (M5): open, close, lock
    /// or unlock the threshold with id `door`, through
    /// [`crate::rooms::operate_door`]. Not a verb: nobody else has the hand.
    /// It carries a position, because reach is the first thing it checks.
    PlayerDoor {
        request_id: String,
        door: String,
        op: crate::rooms::DoorOp,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The player's hand at a piece of furniture (M6): take a thing out of
    /// the piece with id `furniture`, put one in, or ask its owner's leave to
    /// search it, or, with a door's id, to pass the door (M10), through
    /// [`crate::things`]. In [`Self::PlayerDoor`]'s shape,
    /// and for its reasons: nobody else has the hand, and reach is the first
    /// thing each checks.
    PlayerFurniture {
        request_id: String,
        furniture: String,
        op: crate::things::FurnitureOp,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The one press of a key that the last [`EngineMessage::Lodging`] said
    /// it does about the room above the Ox, through
    /// [`crate::tenancy::act`]. It carries a position, because the keeper has
    /// to be at hand.
    PlayerLodging {
        request_id: String,
        act: crate::tenancy::LodgingAct,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The press of a key that the last [`EngineMessage::Evening`] named, for the evening at the
    /// Ox, through [`crate::evening::act`]. In [`Self::PlayerDoor`]'s shape and for its reasons.
    PlayerEvening {
        request_id: String,
        act: crate::evening::EveningAct,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The short way to something of the evening for a scripted run
    /// ([`crate::evening::stage`]), such as `ale 0.5`.
    DebugEvening(String),
    /// The player lies down and sleeps until `until` next rings
    /// ([`crate::sleep`]). It ends in an [`EngineMessage::Asleep`], and from
    /// there on the host polls as fast as it can, [`crate::sleep::STEP_SECONDS`]
    /// at a time, until [`EngineMessage::Woke`].
    PlayerSleep {
        request_id: String,
        until: Office,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The player wakes by themselves, before the bell. Nothing, if they are
    /// awake.
    PlayerWake,
    /// What the player's eyes make of `actor_id`, the one the last
    /// [`EngineMessage::Things`] named to watch, by the host's ray from the
    /// camera (M10). Sent when that changes, and first of all when the target
    /// does; kept at command time by [`crate::things::sighted`], where a watch
    /// under way that loses sight is broken off. Fire-and-forget: no
    /// `CommandResult`.
    PlayerSight {
        actor_id: ActorId,
        sighting: crate::things::Sighting,
    },
    /// Direct sunlight on the player's projected head, observed by the renderer.
    PlayerShadow(Option<round::one_shadow::Shadow>),
    /// The player takes their map up before them, or puts it away
    /// ([`crate::city_map`]). Fire-and-forget, like the finger on it.
    PlayerMap {
        held: bool,
    },
    /// The player lays a finger on the map at this place of the plan, or lifts it.
    PlayerMapFinger(Option<(f64, f64)>),
    /// The finger passes over this place without being laid down. The name of the
    /// place comes back in [`EngineMessage::CityMap`], and nobody in the city sees it.
    PlayerMapOver(Option<(f64, f64)>),
    /// The player takes up their lantern, sets it down, lights it or puts it out
    /// ([`crate::player_lantern`]). Fire-and-forget.
    PlayerLantern(crate::player_lantern::LanternAct),
    /// CATHEDRAL_DRIVE `commit` (`law_and_order.md` M5): finish the escort at
    /// the Stone House, so a scripted run can look at the inside of the gaol —
    /// the booking, the posted fee, the bell, and what walking out costs.
    /// `target` defaults to the player.
    DebugCommit {
        target: Option<String>,
    },
    /// CATHEDRAL_DRIVE `room`: what would take the player of the room above the
    /// Ox days ([`crate::tenancy::stage`]).
    DebugRoom(crate::tenancy::Staged),
    /// Advance the debug time scale to the next of 1× / 10× / 60× (the `T` key).
    /// Fire-and-forget: the host learns the new scale from the next
    /// [`EngineMessage::Clock`], so there is no `CommandResult`.
    CycleTimeScale,
    /// Developer forcing through the authoritative sim path.
    SetWeatherOverride {
        kind: WeatherKind,
        intensity: Option<f64>,
    },
    ClearWeatherOverride,
    DebugPlayerSay {
        request_id: String,
        text: String,
        target_id: Option<ActorId>,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// The typed-chat box (the Enter key). Unlike [`Self::DebugPlayerSay`] it
    /// is available in every mode: typing is a first-class way to speak, not a
    /// test hook. No target — like a transcribed utterance, whoever is in
    /// hearing range hears it.
    PlayerSay {
        request_id: String,
        text: String,
        position_m: Vec3,
        spatial_seq: i64,
    },
    /// Current unobstructed gaze, sampled by the host; dwell is measured here.
    PlayerAttention {
        actor_id: Option<ActorId>,
    },
    /// Freeze attention when local or streamed microphone capture starts.
    PlayerUtteranceStarted {
        wav_basename: String,
    },
    SpeechPresented {
        event_id: SpeechEventId,
    },
    SetTtsBackend {
        request_id: String,
        backend: TtsBackendKind,
    },
    PlayerRecording {
        request_id: String,
        wav_basename: String,
        stt_backend: SttBackendKind,
        position_m: Vec3,
        spatial_seq: i64,
    },
    PlayerAudioBegin {
        wav_basename: String,
        sample_rate: u32,
    },
    PlayerAudioChunk {
        wav_basename: String,
        seq: u32,
        samples: Arc<[i16]>,
    },
    PlayerAudioEnd {
        wav_basename: String,
        chunk_count: u32,
        silent: bool,
    },
    PlayerAudioAbort {
        wav_basename: String,
    },
    // -------- backend completions (the host drains its channels into these)
    LlmCompletion(Completion),
    Transcription(TranscriptionOutcome),
    Tts(TtsOutcome),
    /// Worker/warmup statuses the backends raise on their own.
    BackendStatus(StatusEvent),
}

/// One mover's pose on the hot channel: where it is, which way it faces, and
/// the gait state. `f32` for the render-only scalars — the host wants them that
/// way and no sim boundary is tested against them. (`speed`/`gait_phase` are
/// carried but not yet animated: M7 shipped the crowd, not the visual gait.)
#[derive(Debug, Clone, PartialEq)]
pub struct ActorMotion {
    pub actor_id: ActorId,
    pub position_m: Vec3,
    pub facing_yaw: f64,
    pub speed: f32,
    pub gait_phase: f32,
    /// None for empty arms, zero for a cradle, one at full extension.
    pub swaddle_lift: Option<f32>,
}

/// One street lamp, as the host sees it (M7): where the post stands and whether
/// it burns. The full set rides `EngineMessage::Lamps` whenever anything about
/// it changes — twenty-odd entries, so republishing whole is cheaper than a
/// delta protocol.
#[derive(Debug, Clone, PartialEq)]
pub struct LampView {
    pub position_m: Vec3,
    pub lit: bool,
    /// The one of its square that is left dark tonight, for Saint Belwyn the Unlit. It is
    /// so from the Lamplight bell to the Kindling, before anybody has come with the taper.
    pub belwyn: bool,
    /// The square the post stands in, e.g. `"The Wickmarket"`.
    pub square: String,
}

/// The parts of a poll, as [`Engine::poll_in_parts`] tells of them. One can come twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollPart {
    /// The bells, the weather, and everybody's next step.
    Movement,
    /// Notices, orders, errands, agreements, custody and the chalk.
    Law,
    /// What the city knows and is saying.
    Rumours,
    /// The daily round, with its queues and its trade.
    Round,
    /// What the host has asked for, who is near the player, and whose turn it is to think.
    Turns,
    /// The messages to the host, with the snapshot of the city if it has changed.
    Publishing,
}

/// Everything the engine tells the host.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineMessage {
    /// Once, first, on the first poll — the handshake's `ready`.
    Ready {
        capabilities: Capabilities,
        snapshot: PublicSnapshot,
    },
    /// On every public-revision increase (`server.py:2223-2229`).
    Snapshot(PublicSnapshot),
    /// The world clock, republished every poll so the host can drive the sun and
    /// the HUD smoothly. Cheap by design — a handful of scalars, no allocation,
    /// no world-revision bump — because the clock changes every frame and must
    /// never re-trigger the snapshot chain. The office reaches the LLM through
    /// the sheet, never here (`features/implemented/movement/01_the_clock.md` §7).
    Clock {
        /// Whole days since the epoch; day 0 is a Bellday.
        day: i64,
        /// `[0, 1)` through the day; 0.0 is midnight, 0.5 is noon.
        day_fraction: f64,
        /// The last office whose bell has rung.
        office: Office,
        /// Which of the seven weekdays.
        weekday: Weekday,
        /// 0.0 (the night floor) to 1.0 (full day) — the sun and the ladder read
        /// the same number.
        brightness: f64,
        /// The live debug time multiplier (1.0 in a normal game).
        scale: f64,
        /// Real seconds per game day, before `scale`.
        seconds_per_day: f64,
    },
    /// The current authoritative weather sample. This is a hot scalar message:
    /// it is deliberately independent of the public actor snapshot revision.
    Weather(WeatherSample),
    /// A deterministic transient crossed on the game-time weather timeline.
    Lightning(LightningStrike),
    /// The NPCs that moved this poll, on the HOT channel — republished only when
    /// at least one mover actually changed pose. Like [`EngineMessage::Clock`] it
    /// is cheap by design and must **never** bump `world_revision` or re-trigger
    /// the snapshot chain: positions change every tick, and routing them through
    /// the cold public snapshot would republish the whole world 20 times a second
    /// (`features/implemented/movement/06_engineering.md`, the hot/cold split). The host
    /// interpolates between successive samples to render smoothly.
    Movement {
        moved: Vec<ActorMotion>,
    },
    /// Local routine changes on the hot channel. Countdown alone is not a
    /// publication; initial state and actor lifetime still use full snapshots.
    ResidentStates {
        residents: Vec<(ActorId, crate::round::residents::ResidentStatus)>,
    },
    /// The squares' street lamps (M7) — the whole set, republished only when a
    /// lamp changes (the seed counts, so the host learns the positions before
    /// dusk). Like the clock, it never bumps `world_revision`: the host mirrors
    /// it into lantern props and point lights and nothing else reads it.
    Lamps {
        lamps: Vec<LampView>,
    },
    /// The street dogs ([`crate::dogs`]) — the whole pack, republished on the
    /// movement tick whenever any dog changed pose (and once at the start so
    /// the host can spawn resting bodies). The `Lamps` shape: ten entries,
    /// cheaper republished whole than deltaed, and it never bumps
    /// `world_revision` — the host mirrors it into quadruped puppets and
    /// nothing else reads it. The prompt reads `World::dogs` directly.
    Dogs {
        dogs: Vec<crate::dogs::DogView>,
    },
    Speech {
        event_id: SpeechEventId,
        speaker_id: ActorId,
        target_id: Option<ActorId>,
        text: String,
        speaker_position_m: Vec3,
        recipient_ids: Vec<ActorId>,
        /// The recipients who could also see the speaker as the line was said:
        /// the people a speaker can tell were listening.
        witness_ids: Vec<ActorId>,
        /// `"You"`, the name, or `"a stranger (id …)"` — resolved here so the
        /// game never decides what the player knows.
        speaker_name_for_player: String,
    },
    Sound {
        event_id: String,
        sound_id: String,
        sound_class: String,
        /// **Fail dark**: withheld unless the player made the sound or witnessed
        /// it (`server.py:2197`). An unattributed sound must not leak its actor.
        actor_id: Option<ActorId>,
        position_m: Vec3,
        audible_distance: f64,
        recipient_ids: Vec<ActorId>,
        witness_ids: Vec<ActorId>,
        text_for_player: Option<String>,
    },
    WorldEvent {
        event_id: String,
        kind: String,
        actor_id: ActorId,
        target_id: Option<ActorId>,
        item_id: Option<ItemId>,
        /// Units moved (offer/accept/eat); 1 for single-item traffic, so the HUD
        /// toast can pluralize.
        quantity: u32,
        recipient_ids: Vec<ActorId>,
        /// What a hand moved in or out of furniture on a `take_thing` or
        /// `put_thing` ("the deed from the chest"); `None` on every other kind.
        text: Option<String>,
    },
    /// A deliberate body-language act (`features/npc_bodies.md` §7), the
    /// transient trigger the host plays the pose from. Presented like
    /// [`Self::Speech`]: `recipient_ids` are the witnesses within the social
    /// radius, the player among them only when in range. `target_id` is `Some`
    /// only for a person target (a place-pointed gesture carries none). A
    /// looping `dance` also rides `ActorSnapshot::active_gesture`, so a player
    /// who arrives mid-loop still sees it.
    Gesture {
        event_id: String,
        actor_id: ActorId,
        kind: GestureKind,
        target_id: Option<ActorId>,
        recipient_ids: Vec<ActorId>,
    },
    CommandResult {
        request_id: String,
        success: bool,
        error_code: Option<String>,
        message: String,
    },
    TranscriptionResult {
        request_id: String,
        text: Option<String>,
        error: Option<String>,
    },
    Status(StatusEvent),
    TtsReady {
        event_id: SpeechEventId,
        wav_bytes: Arc<[u8]>,
    },
    TtsChunk {
        event_id: SpeechEventId,
        chunk_seq: u32,
        sample_rate: u32,
        samples: Arc<[i16]>,
        /// Captured when the utterance was queued; runtime selection may have
        /// changed while synthesis was in flight.
        backend: Option<TtsBackendKind>,
    },
    TtsStreamEnd {
        event_id: SpeechEventId,
        chunk_count: u32,
        first_chunk_ms: u32,
    },
    TtsFailed {
        event_id: SpeechEventId,
        reason: String,
    },
    /// One archived LLM exchange; the host writes the files (D24).
    PromptExchange {
        actor_id: ActorId,
        actor_name: String,
        prompt: String,
        answer: Option<String>,
        duration_seconds: f64,
        error: Option<String>,
    },
    /// Where the player stands with the law (`law_and_order.md` M4), on the
    /// **hot** channel — like [`Self::Clock`] and [`Self::Movement`], and never
    /// a `world_revision` bump: a wanted list is not carriage state, and
    /// republishing every actor and item because a notice aged would be pure
    /// waste. Republished only when its content changes.
    ///
    /// Two things ride it and both have to be exact at frame rate. The HUD's
    /// standing line, which must **always** name what would clear a brand — a
    /// brand with a visible door is a story, a brand with no door is a bug. And
    /// the tether: the host clamps the player's *desired* position against
    /// [`PlayerCustody::anchor_m`] before its swept solve, and decides the grab
    /// reflex against these radii. That reflex cannot live in the sim, because
    /// the sim reads the player at `POSITION_UPDATE_HZ = 10` — 1.2 m of travel
    /// per sample at run speed, before the return trip — and a 3 m radius
    /// decided sim-side would be wrong by most of its own radius.
    LawStanding {
        /// The live words naming the player, worst rung first.
        notices: Vec<PlayerNotice>,
        /// The law's hands, while they are on you.
        custody: Option<PlayerCustody>,
    },
    /// The player's remembered tellings and live standing lines, deduplicated
    /// on their own hot channel. No heat or private provenance crosses it.
    Journal {
        entries: Vec<JournalEntry>,
        standing: Vec<String>,
    },
    /// All eight wards, whole-percent heat only. Dedupe-published on a hot
    /// channel: the city's talk never enters PublicSnapshot.
    WardHeat {
        wards: Vec<WardHeatRow>,
    },
    /// What the player's own hand could chalk where they are standing
    /// (`features/implemented/chalking_the_walls.md` M3), on the **hot**
    /// channel and for the same reasons [`Self::LawStanding`] is: it is a fact
    /// about the player, not carriage state, and bumping `world_revision`
    /// because somebody walked past a door would rebuild the mark batch for
    /// nothing. Republished only when it changes — for a player standing in the
    /// middle of a square, never.
    ///
    /// The host cannot work this out for itself: a [`crate::places::PlaceEntry`]
    /// never crosses the seam, so which door is within arm's reach is knowledge
    /// only the sim has. It is the mirror image of a mark's *orientation*, which
    /// only the host has.
    ChalkStanding {
        /// Whether the player is holding anything to write with. The anchors are
        /// listed either way, because "a door you could chalk, if you had chalk"
        /// is worth saying and costs nothing.
        pen: bool,
        /// Everything within [`crate::actions::CHALK_REACH_M`], nearest first.
        anchors: Vec<ChalkableHere>,
    },
    /// How the men lie on the stone by the Cut ([`crate::merels`]). Hot and
    /// deduplicated like [`Self::ChalkStanding`]: sent when one is moved, and
    /// when the street's own game has gone on at a bell.
    Merels(crate::merels::MerelsView),
    /// The matters under inquiry as the player's record has them
    /// (`M4_accounts_inquiries_findings.md`): each one's reviewer, the review
    /// it awaits or the finding it was given, and every account in the
    /// player's notes that bears on it. Hot and deduplicated like
    /// [`Self::Journal`], and never sent by a world with no inquiries and no
    /// agreements. None of it enters the public snapshot or the journal.
    Case {
        inquiries: Vec<CaseInquiry>,
        /// The comparisons (M6) and walks (M8) the player has asked for,
        /// each one under way or as it last ended: one an examiner, kept in
        /// the place their first took. An examination's result is a fact an
        /// inquiry lists, so a world with none has none of these either.
        examinations: Vec<CaseExamination>,
        /// The orders the matters' findings gave (M7), each with every step
        /// of its log.
        orders: Vec<CaseOrder>,
        /// The agreements the player is a party to (M7), or can bring two of
        /// the cast to (M10), offered or made.
        agreements: Vec<CaseAgreement>,
        /// The player's own watch of an errand's carrier (M10), the one under
        /// way or the last one ended, as an examination whose examiner is
        /// "You".
        watch: Option<CaseExamination>,
    },
    /// What the player can read and what lies within their reach (M6), on
    /// the hot channel for [`Self::ChalkStanding`]'s reasons: it is a fact
    /// about the player that changes with a step, and nothing lying in
    /// furniture is ever on the public snapshot. Rebuilt every poll, sent only
    /// when it changes, and never sent while it would say nothing.
    Things {
        /// The words of each document the player holds, in hand order.
        papers: Vec<Paper>,
        /// The nearest piece of furniture the player's hand reaches.
        here: Option<FurnitureHere>,
        /// Whom the host is to sample the player's sight of
        /// ([`EngineCommand::PlayerSight`]), while anybody is to be watched
        /// ([`crate::things::watch_target`]).
        watch: Option<ActorId>,
        /// The owned door in the player's reach whose owner does not let them
        /// pass it now, gives leave at all and has not withdrawn theirs for
        /// good, which H asks leave of (M10).
        door_leave: Option<String>,
    },
    /// How it stands with the room above the Ox ([`crate::tenancy`]), on the
    /// hot channel for [`Self::ChalkStanding`]'s reasons. Rebuilt every poll,
    /// sent only when it changes, and never sent while it would say nothing.
    Lodging(Lodging),
    /// How it is with the evening at the Ox ([`crate::evening`]): what each key does, and what
    /// there is to be drawn of it. Like [`Self::Lodging`] it is sent when it changes, and never
    /// while there is nothing to say.
    Evening(Box<crate::evening::EveningView>),
    /// What the player has set down in their room, and what burns there
    /// ([`crate::keepsakes`]). Sent when it changes, and not before there is
    /// anything to say.
    Room(Box<crate::keepsakes::Room>),
    /// The player has gone to sleep. Until [`Self::Woke`] the engine says
    /// nothing but the clock and what it logs.
    Asleep(crate::sleep::Sleep),
    /// The player is awake again. The next poll opens with a [`Self::Ready`]
    /// and tells everything anew, as the first one after a load does: for the
    /// host, this is another hour of the same city.
    Woke {
        by: crate::sleep::Waking,
        /// How long they slept, in game days.
        slept: f64,
    },
    /// The map in the player's hand ([`crate::city_map`]): what their finger
    /// means, who sees it, where somebody else has laid theirs, and the
    /// meetings agreed. On the hot channel, and never sent while it is empty.
    CityMap(crate::city_map::CityMapView),
    /// The player's lantern ([`crate::player_lantern`]), when anything about it
    /// has changed.
    PlayerLantern(crate::player_lantern::LanternView),
    /// A former `[smart actors] …` stderr line; the host logs it.
    Diagnostic(String),
}

/// What the player is shown of the room above the Ox.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lodging {
    /// What one press of its key does where the player stands.
    pub chance: Option<crate::tenancy::Chance>,
    /// Whether the player stands by a bed that they may sleep in.
    pub bed: bool,
    /// Whether the room is let, so that no board hangs on its door.
    pub is_let: bool,
    /// Whether it is the player's to live in: no longer once the lock has
    /// been turned on them.
    pub is_home: bool,
    /// Whether they may fetch their things from it all the same.
    pub is_fetching: bool,
    /// What stands in chalk on the door, line by line.
    pub chalked: Option<String>,
    /// Whether the ward's licence hangs by the door, and whether clean linen
    /// lies on the stool.
    pub is_licensed: bool,
    pub is_washed: bool,
    /// What the journal says of it; empty while there is nothing to say.
    pub account: Vec<String>,
    /// The last thing the player was told that answered no press, and how
    /// many there have been: one is news once.
    pub notice: Option<(u32, String)>,
}

/// A document the player holds, and its words.
#[derive(Debug, Clone, PartialEq)]
pub struct Paper {
    pub item: ItemId,
    pub title: String,
    pub body: String,
}

/// The piece of furniture the player's hand reaches, and what they find in
/// it: the things lying there when they may open it now, and otherwise the
/// reason they may not, in [`crate::things::may_open`]'s words.
#[derive(Debug, Clone, PartialEq)]
pub struct FurnitureHere {
    /// The handle [`EngineCommand::PlayerFurniture`] names it by.
    pub id: String,
    /// "the shelf".
    pub name: String,
    pub contents: Result<Vec<ItemSnapshot>, String>,
    /// Whether H could get leave to search it: its owner does not let the
    /// player now, gives leave at all, and has not withdrawn it for good
    /// ([`crate::things::leave_to_ask`]).
    pub ask_leave: bool,
}

/// One matter under inquiry, as the player's record shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseInquiry {
    /// The handle [`EngineCommand::PlayerAsk`] and
    /// [`EngineCommand::PlayerLodge`] name it by.
    pub id: String,
    pub title: String,
    /// Who takes the accounts, as the player knows them.
    pub reviewer: String,
    /// When the lodged bundle will be read, while one awaits its review.
    pub review_at: Option<String>,
    /// What the last review found. It stands beside a new `review_at` when
    /// more has been lodged since.
    pub finding: Option<CaseFinding>,
    /// The leave this matter's full finding gives the player to search, live
    /// or run out ([`crate::things::leave_on_finding`]).
    pub warrant: Option<CaseWarrant>,
    /// Every account in the player's notes of a fact this matter is about,
    /// lodged or not, in the order they were given.
    pub accounts: Vec<CaseAccount>,
}

/// The leave a finding gives the player to search, in words.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseWarrant {
    /// The piece or the thing it covers: "the desk", "the candle book".
    pub what: String,
    /// When it runs out, as the clock on the player's screen reads it.
    pub until: String,
    pub live: bool,
}

/// A review's finding, in words.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseFinding {
    /// The bundle lacked nothing, and `text` is the inquiry's own finding.
    /// Otherwise `text` says what was read and what kind of support is wanting.
    pub full: bool,
    pub text: String,
    pub held: String,
}

/// One account somebody gave the player of a fact under inquiry.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseAccount {
    /// With `speaker`, the handle [`EngineCommand::PlayerLodge`] takes. Both
    /// are opaque to the host, which only ever hands them back.
    pub fact: FactId,
    pub speaker: ActorId,
    pub speaker_name: String,
    /// The speaker's version, which is what differs when two accounts disagree.
    pub word: String,
    pub when: String,
    pub place: Option<String>,
    /// What the account rests on, which is what a review counts: the speaker's
    /// own eyes, the one person they had it from, or nobody they could name.
    pub register: String,
    /// Already with the reviewer.
    pub lodged: bool,
}

/// One examination the player asked for, a comparison or a walk, as their
/// record shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseExamination {
    /// Who is examining, as the player knows them.
    pub examiner: String,
    /// What they are at: "comparing the letter to the hall and the deed of
    /// the yard" ("something" once a thing is gone), or "walking the upper
    /// way to the comparison room and back".
    pub doing: String,
    /// What they did, once done: "compared …", "walked …".
    pub did: String,
    pub state: CaseExaminationState,
}

/// Where an examination stands, with its times as the clock on the player's
/// screen reads them: "15:04 on day 1".
#[derive(Debug, Clone, PartialEq)]
pub enum CaseExaminationState {
    /// Taken up and not begun: a walk waiting at its start for the hoist,
    /// "they start when the hoist next lifts".
    Waiting { when: String },
    /// When it will be done: "done at about 15:04 on day 1", or a walk's
    /// "the load is going up".
    UnderWay { when: String },
    /// Done: the examiner's account is among the matter's accounts.
    Held { at: String },
    /// Interrupted, giving nothing; `why` names nobody.
    BrokenOff { at: String, why: String },
}

/// The order a matter's finding gave, as the player's record shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseOrder {
    /// The [`CaseInquiry::id`] of the matter whose finding gave it.
    pub inquiry: String,
    pub title: String,
    /// Who is to be found, as the player knows them.
    pub subject: String,
    /// Who is carrying it out, as the player knows them.
    pub officer: Option<String>,
    pub state: crate::orders::OrderState,
    /// Its log, oldest first, each step "08:00 on day 3 — not at the Tallage".
    pub steps: Vec<(crate::orders::OrderState, String)>,
}

/// An agreement the player is a party to, or can bring two of the cast to,
/// as their record shows it, once it has been offered.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseAgreement {
    /// The handle [`EngineCommand::PlayerAgree`] names it by.
    pub id: String,
    /// Who pays whom, and the bargain in words.
    pub line: String,
    /// The party the player made or would make it with, as the player knows
    /// them: the payee when the player pays, the payer when the player is
    /// paid. `None` between two of the cast.
    pub other_party: Option<String>,
    pub state: crate::agreements::AgreementState,
    /// When it falls due, until it is decided: "falls due at High Wick, day
    /// 2 if agreed now", "due at High Wick, day 2; payment outstanding", or a
    /// favour's "carried by the end of the Waning, day 1".
    pub due: Option<String>,
    /// It is a favour, called in rather than agreed to.
    pub favour: bool,
    /// The [`CaseInquiry::id`]s of the matters it withholds from the player,
    /// which lodging breaks it.
    pub withhold: Vec<String>,
    /// The facts whose telling to anybody but its payer would breach it now:
    /// every fact of a matter it withholds, while it stands unbreached.
    pub breaking_facts: Vec<FactId>,
    /// The player has breached it, and it breaks when it falls due.
    pub breached: bool,
    /// How it ended, once it has.
    pub ended: Option<String>,
}

/// One thing the player is standing close enough to chalk.
#[derive(Debug, Clone, PartialEq)]
pub struct ChalkableHere {
    /// The handle [`EngineCommand::PlayerDrawMark`] names it by — an owner's
    /// actor id for a door, the registry name for a place. Opaque to the host,
    /// which only ever hands it back.
    pub handle: String,
    /// How the HUD says it, with the unknown-people rule already applied — the
    /// same reason [`PlayerCustody::officer_name`] is prose and not an id. A
    /// door whose owner the player has never met is a stranger's door.
    pub label: String,
    /// The signs a hand could still draw here: drawable by hand, accepted by
    /// this anchor, and not already up. Never empty — an anchor with nothing
    /// left to draw is dropped from the list instead, so the HUD never offers a
    /// hold that can only come back refused.
    pub kinds: Vec<crate::marks::MarkKind>,
}

/// Which civic rope rang. The sim owns what its sound means to the city.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivicRope {
    Curfew,
    Summons,
}

/// The map's whole reading of a ward. No fact, id, or private source crosses.
#[derive(Debug, Clone, PartialEq)]
pub struct WardHeatRow {
    pub ward: crate::lore::PlanningWard,
    pub label: String,
    pub at: Vec3,
    pub heat_pct: u8,
    pub words: u8,
}

/// One telling as the player heard it, with observer-resolved attribution.
#[derive(Debug, Clone, PartialEq)]
pub struct JournalEntry {
    pub word: String,
    pub from: Option<String>,
    pub place: Option<String>,
    pub when: String,
    pub hops: u8,
    pub tellings: u16,
    pub wards: u8,
}

/// One live word against the player, as the HUD reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerNotice {
    pub notice_id: u64,
    /// The wrong as the ward says it, rung included.
    pub line: String,
    pub rung: notices::Rung,
    /// What would end it, named plainly. Never a mystery box.
    pub clears_when: String,
}

/// The law's hands on the player, as the host needs them: who, where the grip
/// point is, and how far it reaches.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerCustody {
    /// Everyone with a hand on the player's arm — empty while merely in charge.
    /// Two holders is much worse to pull against, which is why it is a list.
    pub holder_ids: Vec<ActorId>,
    pub officer_id: Option<ActorId>,
    /// "Havise Ashe", or the stranger phrasing — resolved here, because the
    /// game never decides what the player knows.
    pub officer_name: String,
    pub station_name: String,
    /// The grip point the tether clamps against: the nearest holder, or the
    /// escorting officer while nobody has hold.
    pub anchor_m: Vec3,
    /// How far the player may drift while merely in charge before the officer
    /// closes ([`crate::custody::CUSTODY_LEASH_M`]).
    pub leash_m: f64,
    /// How far a *held* player may move around the grip point.
    pub tether_m: f64,
    /// Arm's reach: the radius the host's grab reflex fires at.
    pub reach_m: f64,
    /// The leash has been broken and the officer is coming to take hold
    /// ([`crate::custody::CustodyRecord::closing`]). The host's reflex fires at
    /// [`Self::reach_m`] when this is set *or* when the player is actively
    /// moving away — the latch is what makes "walk off, then stand still" a
    /// losing move rather than a free one.
    pub closing: bool,
    /// How long the player must pull without stopping to tear free of this
    /// grip ([`crate::custody::strain_seconds`]). The meter itself is host-side
    /// — it is a 20 Hz input affair and the sim has no clock — but every
    /// modifier in this number is the sim's, so a drunk player and a drunk NPC
    /// are hard to hold for exactly the same reasons.
    pub strain_seconds: f64,
    pub held: bool,
    pub committed: bool,
    /// The posted gaol fee ([`crate::custody::GAOL_FEE_SPARKS`]), so the HUD
    /// line can always name a door instead of a mystery box. A brand with a
    /// visible door is a story; a brand with no door is a bug.
    pub fee_sparks: u32,
    /// The bell they were told they go at, as the city says it — `"Lamplight"`
    /// — or `None` at a station, where the honest answer is "when the keeper
    /// says". Constant for the life of the record, like every other field here:
    /// this rides a hot channel that republishes on change, so a live countdown
    /// would make the message new on every single poll.
    pub release_office: Option<String>,
    /// What the keeper's book says, which is never a name — nobody in this city
    /// knows the player. `None` when no word named them.
    pub booked_as: Option<String>,
    /// "held on a finding until Dayspring; only … may let you go sooner" when
    /// the hold answers to a finding (M7, [`crate::orders::grounds`]): then no
    /// fee, surety or talking round opens it, and the HUD says so instead.
    pub held_on_a_finding: Option<String>,
}

pub struct Engine {
    world: World,
    /// The omniscient run transcript. It lives here, not in [`World`]: it is a
    /// presentation artifact of *this session*, not world state (sim.md risk 10).
    transcript: Vec<String>,
    scheduler: NpcScheduler,
    floor: ConversationFloor,
    speech_router: SpeechRouter,
    env: PromptEnv,
    cognition: Box<dyn Cognition>,
    transcription: Box<dyn Transcription>,
    tts: Box<dyn Tts>,
    sight: Box<dyn Sight>,
    config: EngineConfig,
    /// [`geometry_fingerprint`] of the map this run walks on, for its saves. The map
    /// never changes under a running engine, so it is hashed once and not at every save.
    geometry: u64,
    capabilities: Capabilities,
    /// Mutable at runtime (the X key / the Esc menu), unlike the rest of config.
    tts_selected: TtsBackendKind,
    last_snapshot_revision: i64,
    /// −∞ so the very first `player_sound` is never inside the cooldown
    /// (`server.py:455`).
    last_player_sound_at: f64,
    /// Player engagement and invitations are separate: an unsolicited speaker
    /// cannot replace the player's established exchange.
    conversation: crate::conversation::Conversation,
    /// The warm NPC↔NPC exchanges, pair-keyed — the same courtesy the slot
    /// above extends to the player, generalized to the rest of the cast: while
    /// a pair is warm the round holds both of them where they stand
    /// (`features/npcs_stop_walking_when_talking_to_each_other.md`). Kept
    /// separate from `conversation` so the player pair's behaviour —
    /// the stage's reserved seat, the hot-channel snapshot — stays exactly as
    /// it was.
    npc_exchanges: WarmExchanges,
    /// What each on-stage actor had already been told when they last thought.
    ///
    /// The stage's third question, after "who is near?" and "who is talking to
    /// me?": *has anything happened to them since?* Empty and inert unless
    /// `config.idle_requires_news`.
    novelty: Novelty,
    /// The live world clock. Initialized from `config.clock`; the debug time
    /// scale (the `T` key) mutates this copy, never the config's.
    clock: WorldClock,
    weather: WeatherTimeline,
    last_weather_days: f64,
    last_weather_sample: WeatherSample,
    /// The `now` at which the offices were last checked for a bell, so a span —
    /// never an instant — is tested and no office can be missed or double-rung.
    last_clock_now: f64,
    /// Future bell strokes owed to the player, in real `now`-seconds. An office
    /// enqueues its ordinal here (the Watch one, the Snuffing seven) and each
    /// poll drains the ones now due.
    bell_strokes: VecDeque<f64>,
    /// Monotonic id for the bell sound events, so each stroke is distinct.
    bell_seq: u64,
    /// The `now` up to which movement has been stepped, so a fixed 20 Hz slice —
    /// never a variable frame — decides how far anyone walks. Starts at the
    /// construction `now`, like `last_clock_now`.
    movement_now: f64,
    /// The M3 water round: thirst, the behaviour ladder, the queues at the wells.
    /// Empty and inert unless the host supplied a nav graph
    /// (`features/implemented/movement/03_the_ladder.md`).
    round: Round,
    /// The second cognition lane (movement M6): the Night Office. Inert unless
    /// `config.night_office.enabled`; when it is, it is polled *before* the
    /// scheduler so it can take its own completion out of the queue before the
    /// turn stream discards it as stale ([`crate::night`]).
    night: NightOffice,
    /// The `now` at or after which the deterministic round may tick again. The
    /// ladder and its services are a 20 Hz behaviour, not a per-frame one
    /// ([`MOVEMENT_TICK_SECONDS`]): running its ~13 whole-cast passes on every
    /// render frame is pure waste at 60 Hz. The dt/office math inside
    /// [`round::tick`] spans the elapsed game time (`round.last_game_days`,
    /// `round.last_office_days`), so a coarser cadence changes when it runs, never
    /// how much time it accounts for.
    next_round_tick_at: f64,
    /// The `now` at or after which Layer 2 may scan again
    /// (`features/knowledge_and_rumor/`, M3). Real seconds and not game time on
    /// purpose: it is a legibility cadence for what the player can watch, and the
    /// scan it gates is O(N). What the roll *inside* it can change is game-timed
    /// ([`crate::knowledge::pollen`]'s stir), so the number of chances a mouth
    /// gets is the same at 1× and at the `T` key's 60×.
    next_stage_hop_at: f64,
    /// The game-day at or after which the player takes their own turn at the
    /// ward's air (`features/knowledge_and_rumor/`, M2). Theirs is here and not in
    /// the round because `Round::seed` enrols only LLM-controlled bodies, and
    /// **game-days** for the reason every other knowledge deadline is: the `T`
    /// key's 60× must not change anybody's roll count.
    /// `f64::NEG_INFINITY` at construction, so the first poll is a poll.
    next_player_pollen_game_days: f64,
    /// The round's lamp revision as of the last `Lamps` publish, so the set is
    /// resent exactly when something changed. 0 = never sent; the seed puts the
    /// round at 1, so the first poll always announces the posts.
    lamp_revision_sent: u64,
    /// Whether the dog pack has been published at least once — the first
    /// `Dogs` message goes out even if every dog is still resting, so the host
    /// can spawn the bodies.
    dogs_published: bool,
    /// Diagnostics raised at construction (the M2 mover seeding), emitted with
    /// the first poll's `Ready` because `Engine::new` has no `out` to push to.
    startup_diagnostics: Vec<String>,
    ready_emitted: bool,
    /// The last [`EngineMessage::LawStanding`] published, so the hot channel
    /// resends exactly when the player's standing changes — which, for a player
    /// who has not annoyed anybody, is never.
    last_law_standing: Option<EngineMessage>,
    /// The last [`EngineMessage::ChalkStanding`] published, on the same terms:
    /// walking a whole street sends nothing until a door comes within reach.
    last_chalk_standing: Option<EngineMessage>,
    /// The last [`EngineMessage::Merels`] published, on the same terms.
    last_merels: Option<crate::merels::MerelsView>,
    last_ward_heat: Option<EngineMessage>,
    /// At most one diagnostic per resident/caller pair per game hour.
    door_shut_until: BTreeMap<(ActorId, ActorId), f64>,
    last_journal: Option<EngineMessage>,
    last_journal_receipts: u64,
    last_journal_at: f64,
    /// The last [`EngineMessage::Case`] published, so it is resent exactly
    /// when the player's record of an inquiry changes.
    last_case: Option<EngineMessage>,
    /// The last [`EngineMessage::Things`] built, so it is resent exactly when
    /// what the player reads or reaches changes.
    last_things: Option<EngineMessage>,
    /// The same for [`EngineMessage::Lodging`].
    last_lodging: Option<Lodging>,
    /// The same for [`EngineMessage::Evening`].
    last_evening: crate::evening::EveningView,
    /// The same for [`EngineMessage::Room`], which nobody has until it says
    /// something.
    last_room: crate::keepsakes::Room,
    /// The player, asleep: never in a checkpoint.
    asleep: Option<crate::sleep::Sleep>,
    /// The last [`EngineMessage::CityMap`] sent.
    last_city_map: crate::city_map::CityMapView,
    /// The last [`EngineMessage::PlayerLantern`] sent.
    last_lantern: crate::player_lantern::LanternView,
}

/// The part of an [`Engine`] a checkpoint carries: its fields minus the
/// services, the session's transcript and speech router, and the publication
/// caches a restored engine rebuilds by republishing (see
/// [`Engine::checkpoint`]).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct EngineState {
    world: World,
    scheduler: NpcScheduler,
    floor: ConversationFloor,
    #[serde(with = "crate::checkpoint::never")]
    last_player_sound_at: f64,
    conversation: crate::conversation::Conversation,
    npc_exchanges: WarmExchanges,
    novelty: Novelty,
    clock: WorldClock,
    weather: WeatherTimeline,
    last_weather_days: f64,
    last_weather_sample: WeatherSample,
    last_clock_now: f64,
    bell_strokes: VecDeque<f64>,
    bell_seq: u64,
    movement_now: f64,
    round: Round,
    night: NightOffice,
    next_round_tick_at: f64,
    next_stage_hop_at: f64,
    #[serde(with = "crate::checkpoint::never")]
    next_player_pollen_game_days: f64,
    #[serde(with = "crate::checkpoint::pairs")]
    door_shut_until: BTreeMap<(ActorId, ActorId), f64>,
}

impl Engine {
    /// Capture the whole simulation as it stands (D06), between two polls.
    /// Read-only: two captures with no poll between them are the same value.
    ///
    /// The destructure names every field on purpose — a new one does not
    /// compile until somebody decides whether a save carries it.
    pub fn checkpoint(&self, now: f64) -> Checkpoint {
        let Engine {
            world,
            // The session's, not the world's: the run transcript, the speech
            // router's half-heard audio, the services and what they can do, and
            // the runtime voice choice, which the host persists itself.
            transcript: _,
            speech_router: _,
            env: _,
            cognition: _,
            transcription: _,
            tts: _,
            sight: _,
            capabilities: _,
            tts_selected: _,
            config,
            geometry,
            scheduler,
            floor,
            last_player_sound_at,
            conversation,
            npc_exchanges,
            novelty,
            clock,
            weather,
            last_weather_days,
            last_weather_sample,
            last_clock_now,
            bell_strokes,
            bell_seq,
            movement_now,
            round,
            night,
            next_round_tick_at,
            next_stage_hop_at,
            next_player_pollen_game_days,
            door_shut_until,
            // Publication caches: a restored engine starts them empty, so its
            // first poll republishes `Ready` and every hot channel.
            last_snapshot_revision: _,
            lamp_revision_sent: _,
            dogs_published: _,
            startup_diagnostics: _,
            ready_emitted: _,
            last_law_standing: _,
            last_chalk_standing: _,
            last_merels: _,
            last_ward_heat: _,
            last_journal: _,
            last_journal_receipts: _,
            last_journal_at: _,
            last_case: _,
            last_things: _,
            last_lodging: _,
            last_evening: _,
            last_room: _,
            asleep: _,
            last_city_map: _,
            last_lantern: _,
        } = self;
        let time = clock.at(now);
        let area = world
            .characters
            .get(&config.player_id)
            .and_then(|player| world.area_map.containing_area(player.position_m()))
            .map(|area| area.label.clone());
        Checkpoint {
            version: CHECKPOINT_VERSION,
            geometry: *geometry,
            terraced: config.nav.as_deref().is_some_and(NavData::is_terraced),
            now,
            label: CheckpointLabel {
                day: time.day,
                office: time.office,
                area,
            },
            state: EngineState {
                world: world.clone(),
                scheduler: scheduler.clone(),
                floor: floor.clone(),
                last_player_sound_at: *last_player_sound_at,
                conversation: conversation.clone(),
                npc_exchanges: npc_exchanges.clone(),
                novelty: novelty.clone(),
                clock: *clock,
                weather: weather.clone(),
                last_weather_days: *last_weather_days,
                last_weather_sample: *last_weather_sample,
                last_clock_now: *last_clock_now,
                bell_strokes: bell_strokes.clone(),
                bell_seq: *bell_seq,
                movement_now: *movement_now,
                round: round.clone(),
                night: night.clone(),
                next_round_tick_at: *next_round_tick_at,
                next_stage_hop_at: *next_stage_hop_at,
                next_player_pollen_game_days: *next_player_pollen_game_days,
                door_shut_until: door_shut_until.clone(),
            },
        }
    }

    /// Continue a captured simulation (D06) under this run's config, assets
    /// and services. The arguments are [`Self::new`]'s minus the seed and the
    /// spawn: the world is the checkpoint's, and nothing is seeded (D02).
    ///
    /// The next poll's `now` should continue from [`Checkpoint::now`]; the
    /// host adds one offset to its own clock rather than rebasing anything
    /// here. The first poll republishes `Ready` and every hot channel, exactly
    /// as at startup. On `Err` nothing has been built and the caller keeps the
    /// engine it had.
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        checkpoint: Checkpoint,
        config: EngineConfig,
        area_map: AreaMap,
        catalog: SoundCatalog,
        env: PromptEnv,
        cognition: Box<dyn Cognition>,
        transcription: Box<dyn Transcription>,
        tts: Box<dyn Tts>,
        sight: Box<dyn Sight>,
        capabilities: Capabilities,
    ) -> Result<Self, RestoreError> {
        checkpoint.verify(&config, &area_map)?;
        Ok(Self::restore_verified(
            checkpoint,
            config,
            area_map,
            catalog,
            env,
            cognition,
            transcription,
            tts,
            sight,
            capabilities,
        ))
    }

    /// [`Self::restore`] after the caller has run [`Checkpoint::verify`] under
    /// the same `config` and `area_map`: everything past the check, which
    /// cannot fail. A host that must not lose its services to a refused save
    /// (a load during play, the boot fallback to a fresh world) verifies
    /// first and then calls this.
    #[allow(clippy::too_many_arguments)]
    pub fn restore_verified(
        checkpoint: Checkpoint,
        config: EngineConfig,
        area_map: AreaMap,
        catalog: SoundCatalog,
        env: PromptEnv,
        cognition: Box<dyn Cognition>,
        transcription: Box<dyn Transcription>,
        tts: Box<dyn Tts>,
        sight: Box<dyn Sight>,
        capabilities: Capabilities,
    ) -> Self {
        // The caller has seen that it is also that of this run's map.
        let geometry = checkpoint.geometry;
        debug_assert_eq!(
            geometry,
            geometry_fingerprint(config.nav.as_deref(), &area_map, &config.shelters),
            "a checkpoint is verified before it is restored"
        );
        let EngineState {
            mut world,
            mut scheduler,
            mut floor,
            last_player_sound_at,
            conversation,
            npc_exchanges,
            novelty,
            clock,
            mut weather,
            last_weather_days,
            last_weather_sample,
            last_clock_now,
            bell_strokes,
            bell_seq,
            movement_now,
            mut round,
            mut night,
            next_round_tick_at,
            next_stage_hop_at,
            next_player_pollen_game_days,
            door_shut_until,
        } = checkpoint.state;

        // Rebind what the checkpoint skipped: the assets, then the switches.
        world.area_map = area_map;
        world.sound_catalog = catalog;
        world.sounds_enabled = config.sounds_enabled;
        world.view_cone_degrees = crate::seed::view_cone_degrees(config.view_cone_degrees);
        world.nav = config.nav.clone();
        if let Some(nav) = &world.nav {
            round.lay_bread_line(nav);
            crate::dogs::rehome(&mut world.dogs, nav);
        }
        world.shelters = config.shelters.clone();
        if let Some(nav) = &world.nav {
            round.share_out_if_new(&world, nav);
            round.acquaint_residents(nav);
        }
        world.places.reindex();
        // Earlier saves can lack the derived stature, portrait group or
        // gait. Recover them from the saved sheet before the first snapshot.
        for actor in world.characters.values_mut() {
            if let Some(lore) = &actor.sheet.lore {
                actor.sheet.appearance.set_age(lore.age);
                actor.sheet.appearance.limp =
                    crate::gait::Limp::from_sheet(&actor.sheet.id, &lore.conditions);
            }
        }
        let mut startup_diagnostics = Vec::new();
        bind_world(&mut world, &config, &mut startup_diagnostics);
        // The saved schedule continues, but whether there is weather at all is
        // this run's ablation switch; the first poll publishes the result.
        weather.set_enabled(config.weather.enabled);
        // Pacing and turn order are this run's cost knobs, not the saver's.
        scheduler.retune(config.turn_delay_seconds, config.maximum_backoff_seconds);
        scheduler.reorder(match config.idle_mode {
            IdleCognitionMode::All => background_turn_order(&world),
            IdleCognitionMode::Stage => stage_turn_order(&world),
        });

        let config = settle(config);
        let tts_selected = config.tts_selected;
        let mut capabilities = capabilities;
        capabilities.tts_selected = tts_selected;
        let mut cognition = cognition;
        scheduler.resume(&mut world, cognition.as_mut(), capabilities.llm);
        night.resume(config.night_office);
        floor.forget_presentations();

        Self {
            world,
            transcript: Vec::new(),
            scheduler,
            floor,
            speech_router: SpeechRouter::new(config.stt_stream_grace_seconds),
            env,
            cognition,
            transcription,
            tts: warm(tts, tts_selected),
            sight,
            config,
            geometry,
            capabilities,
            tts_selected,
            last_snapshot_revision: 0,
            last_player_sound_at,
            conversation,
            npc_exchanges,
            novelty,
            clock,
            weather,
            last_weather_days,
            last_weather_sample,
            last_clock_now,
            bell_strokes,
            bell_seq,
            movement_now,
            round,
            night,
            next_round_tick_at,
            next_stage_hop_at,
            next_player_pollen_game_days,
            lamp_revision_sent: 0,
            dogs_published: false,
            startup_diagnostics,
            ready_emitted: false,
            last_law_standing: None,
            last_chalk_standing: None,
            last_merels: None,
            last_ward_heat: None,
            door_shut_until,
            last_journal: None,
            last_journal_receipts: 0,
            last_journal_at: f64::NEG_INFINITY,
            last_case: None,
            last_things: None,
            last_lodging: None,
            last_evening: Default::default(),
            last_room: Default::default(),
            asleep: None,
            last_city_map: crate::city_map::CityMapView::default(),
            last_lantern: crate::player_lantern::LanternView::default(),
        }
    }

    /// Take a running engine apart for the one that replaces it (a load
    /// during play, D06): the config and assets this run started with, and
    /// the speech services, which own the local workers and must not restart.
    /// Everything else — the world, the cognition, the caches — is dropped
    /// here. The runtime voice choice (the X key) travels in the config, and
    /// the startup notice about the voice, already said, does not.
    pub fn into_parts(self) -> EngineParts {
        let Engine {
            world,
            env,
            transcription,
            tts,
            mut config,
            mut capabilities,
            tts_selected,
            ..
        } = self;
        config.tts_selected = tts_selected;
        config.tts_startup_message = None;
        capabilities.tts_selected = tts_selected;
        EngineParts {
            config,
            area_map: world.area_map,
            catalog: world.sound_catalog,
            env,
            transcription,
            tts,
            capabilities,
        }
    }
}

/// What [`Engine::into_parts`] hands to [`Engine::restore_verified`].
pub struct EngineParts {
    pub config: EngineConfig,
    pub area_map: AreaMap,
    pub catalog: SoundCatalog,
    pub env: PromptEnv,
    pub transcription: Box<dyn Transcription>,
    pub tts: Box<dyn Tts>,
    pub capabilities: Capabilities,
}

impl Checkpoint {
    /// Whether this checkpoint can be installed under `config` on `area_map`:
    /// the version, the geometry, and a world that is whole — the player
    /// present, every position finite, every item and custody reference
    /// resolving, and [`World::check_invariants`] holding. [`Engine::restore`]
    /// asks first; a host may ask earlier, before it gives up its services.
    pub fn verify(&self, config: &EngineConfig, area_map: &AreaMap) -> Result<(), RestoreError> {
        if self.version != CHECKPOINT_VERSION {
            return Err(RestoreError::Version {
                found: self.version,
            });
        }
        if self.terraced != config.nav.as_deref().is_some_and(NavData::is_terraced) {
            return Err(RestoreError::City {
                terraced: self.terraced,
            });
        }
        let current = geometry_fingerprint(config.nav.as_deref(), area_map, &config.shelters);
        if self.geometry != current {
            return Err(RestoreError::Geometry);
        }
        self.whole(&config.player_id).map_err(RestoreError::Invalid)
    }

    fn whole(&self, player_id: &ActorId) -> Result<(), String> {
        let world = &self.state.world;
        if !self.now.is_finite() {
            return Err("the saved time is not finite".to_string());
        }
        if !world.characters.contains_key(player_id) {
            return Err(format!("the player '{player_id}' is missing"));
        }
        if world.roster.len() != world.characters.len()
            || world.roster.iter().any(|id| !world.characters.contains_key(id))
        {
            return Err("the roster does not match the characters".to_string());
        }
        for (id, character) in &world.characters {
            let mut walking = character.state.movement.iter().flat_map(|walk| &walk.path);
            if character.id() != id
                || !character.position_m().is_finite()
                || !character.facing_yaw().is_finite()
                || walking.any(|point| !point.is_finite())
            {
                return Err(format!("{id} is not where a body can be"));
            }
        }
        for dog in &world.dogs {
            if !dog.position_m.is_finite() || !dog.base.is_finite() || !dog.facing_yaw.is_finite() {
                return Err(format!("the dog {} is not where a body can be", dog.id));
            }
        }
        for (prisoner, record) in world.custody.iter() {
            let known = |id: &ActorId| world.characters.contains_key(id);
            if !known(prisoner)
                || record.officer.as_ref().is_some_and(|id| !known(id))
                || record.holders.iter().any(|id| !known(id))
            {
                return Err(format!("the custody of {prisoner} names somebody missing"));
            }
        }
        world.check_invariants()
    }
}

impl Engine {
    /// Build the world from `seed`, put the player at `player_spawn`, and start
    /// the turn stream if there is any cognition to run it with.
    ///
    /// This *is* the handshake (`server.py:802-861`): construction and start
    /// coincide, so the pre-handshake event-suppression guard has nothing to
    /// suppress and does not exist.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        config: EngineConfig,
        seed: &WorldSeed,
        area_map: AreaMap,
        catalog: SoundCatalog,
        env: PromptEnv,
        cognition: Box<dyn Cognition>,
        transcription: Box<dyn Transcription>,
        tts: Box<dyn Tts>,
        sight: Box<dyn Sight>,
        capabilities: Capabilities,
        player_spawn: (Vec3, f64),
        spatial_seq: i64,
        now: f64,
    ) -> Result<Self, EngineInitError> {
        let mut world = build_world(
            seed,
            WorldConfig {
                area_map,
                sounds_enabled: config.sounds_enabled,
                view_cone_degrees: config.view_cone_degrees,
                sound_catalog: catalog,
            },
        );
        if !world.characters.contains_key(&config.player_id) {
            return Err(EngineInitError::MissingPlayer(config.player_id.clone()));
        }

        // `hello` *is* the first spatial update (`server.py:826-828`) — and it
        // carries the spawn facing too, so the very first snapshot ships the
        // real cone the witness test will use.
        let (position_m, facing_yaw) = player_spawn;
        world
            .update_positions(
                spatial_seq,
                &[SpatialActorUpdate::new(
                    config.player_id.clone(),
                    position_m,
                    Some(facing_yaw),
                )],
            )
            .map_err(EngineInitError::PlayerSpawn)?;

        // The street graph is world context (like the area map): `go_to` prices
        // and validates its route against it at intent time (M5).
        world.nav = config.nav.clone();
        world.shelters = config.shelters.clone();
        let weather = WeatherTimeline::new(config.weather);
        let last_weather_days = config.clock.game_days(now);
        let last_weather_sample = weather.sample(last_weather_days);
        world.current_weather = Some(last_weather_sample);

        // The daily round (M4, subsuming M3's water and M2's hard-coded pacer):
        // homes, workplaces, the ladder, the queues — and, since M5, the
        // wayfinding registry and each townsperson's `places_you_know`. It only
        // runs if the host gave us a nav graph — the frozen fixtures pass `None`
        // and nobody moves — and reports rather than panics on anything that
        // does not resolve; the notices ride out with the first poll's `Ready`.
        let mut startup_diagnostics: Vec<String> = Vec::new();
        let mut round = Round::new();
        if let Some(nav) = config.nav.as_deref() {
            startup_diagnostics.extend(round.seed(&mut world, nav, now, &config.clock));
        }

        // The street dogs (`features/implemented/dogs.md`): the authored pack,
        // always on — they cost no tokens and no snapshot traffic, so there is
        // nothing a switch would protect — and seeded only into a walkable
        // world, which is why the frozen fixtures and every nav-less test keep
        // an empty kennel and identical bytes.
        if let Some(nav) = config.nav.as_deref() {
            world.dogs = crate::dogs::seed_pack(nav);
            // The doors hang as `rooms.json` authors them. A fresh world's only;
            // a restore keeps the saved states and never comes through here.
            world.door_states = nav.rooms().initial_states();
        }

        // Publish the clock before anything reads it. `ring_offices` does this on
        // every poll, but the first poll comes after seeding, and a decaying fact
        // seeded into a clock-less world is news that never cools. A plain field
        // write: it must **not** bump `world_revision`.
        world.current_time = Some(config.clock.at(now));
        bind_world(&mut world, &config, &mut startup_diagnostics);
        // The knowledge layer's one seeding pass. Facts whose cast this world
        // does not have are skipped with a diagnostic, which is what keeps the
        // demo seed, every hermetic test and the 22 frozen fixtures
        // byte-identical.
        if config.knowledge_enabled {
            // `seed` borrows the catalog while it mutates the world, so the
            // `Arc` is cloned first — a refcount bump, not a copy.
            let catalog = Arc::clone(&world.fact_catalog);
            startup_diagnostics.extend(catalog.seed(&mut world));
            let purses: BTreeMap<ActorId, u32> = world
                .characters
                .keys()
                .map(|id| (id.clone(), world.spendable_sparks(id)))
                .collect();
            // Case packs are fresh-world content, so they are installed here
            // and not in `bind_world`, which a restore runs too (D02).
            for pack in &config.case_packs {
                crate::inquiry::install(&mut world, pack).map_err(EngineInitError::CasePack)?;
            }
            if !config.case_packs.is_empty() {
                // What a pack put in a resident's purse is theirs to keep, as
                // the rest of what they opened with is.
                round.protect_pack_sparks(&world, &purses);
                startup_diagnostics.push(format!(
                    "[inquiry] case packs installed: {} inquiries in this world",
                    world.inquiries.len()
                ));
            }
            // The salience ears name occupation ids, and this is the one place
            // the lore is in the room to check them (`03_assets.md` §2).
            startup_diagnostics.extend(unknown_salience_occupations(&world));
        } else if !config.case_packs.is_empty() {
            startup_diagnostics.push(
                "[inquiry] the knowledge layer is off, so no case pack was installed".to_string(),
            );
        }
        // The room above the Ox is to let in every city that has it.
        crate::tenancy::install(&mut world);

        // The Night Office reads its bedtimes off the seeded round, so it is
        // built here and not a line earlier (M6). Off by default, and then this
        // is two map lookups and a `None`.
        let mut night = NightOffice::new(config.night_office, &config.clock, now);
        startup_diagnostics.extend(night.seed(&world, &round));

        let mut capabilities = capabilities;
        // One source of truth for the selection: the config's, which the host
        // has already run through the availability fallback.
        capabilities.tts_selected = config.tts_selected;

        // The rotation is frozen at construction, so the weights are chosen here
        // — and the gate changes which weights are *right*. Ungated, the
        // rotation rations scarce global compute across 500 people and ambient
        // NPCs get none of it. Gated, it hands out turns among the six people in
        // front of the player, where the ambient market crowd is most of the
        // scene (attention.rs, `stage_turn_order`).
        let order = match config.idle_mode {
            IdleCognitionMode::All => background_turn_order(&world),
            IdleCognitionMode::Stage => stage_turn_order(&world),
        };
        let mut scheduler = NpcScheduler::new(
            order,
            config.turn_delay_seconds,
            config.maximum_backoff_seconds,
            now,
        );
        if capabilities.llm {
            scheduler.start(now);
        }

        let config = settle(config);
        let geometry =
            geometry_fingerprint(config.nav.as_deref(), &world.area_map, &config.shelters);
        let tts_selected = config.tts_selected;
        // Captured before `config` is moved into the struct below (`WorldClock`
        // is `Copy`); the live clock starts as the configured one.
        let clock = config.clock;
        let tts = warm(tts, tts_selected);

        Ok(Self {
            world,
            transcript: Vec::new(),
            scheduler,
            floor: ConversationFloor::new(),
            speech_router: SpeechRouter::new(config.stt_stream_grace_seconds),
            env,
            cognition,
            transcription,
            tts,
            sight,
            config,
            geometry,
            capabilities,
            tts_selected,
            last_snapshot_revision: 0,
            last_player_sound_at: f64::NEG_INFINITY,
            conversation: crate::conversation::Conversation::default(),
            npc_exchanges: WarmExchanges::default(),
            novelty: Novelty::default(),
            clock,
            weather,
            last_weather_days,
            last_weather_sample,
            // The construction `now`: the first poll's span opens here, so the
            // office the run *starts* in is never rung, only entered.
            last_clock_now: now,
            bell_strokes: VecDeque::new(),
            bell_seq: 0,
            // The first movement span opens at construction, mirroring the clock.
            movement_now: now,
            round,
            night,
            // The first poll's `now` is >= this, so the round ticks on the first
            // poll exactly as it did every poll before the gate.
            next_round_tick_at: now,
            next_stage_hop_at: now,
            next_player_pollen_game_days: f64::NEG_INFINITY,
            lamp_revision_sent: 0,
            dogs_published: false,
            startup_diagnostics,
            ready_emitted: false,
            last_law_standing: None,
            last_chalk_standing: None,
            last_merels: None,
            last_ward_heat: None,
            door_shut_until: BTreeMap::new(),
            last_journal: None,
            last_journal_receipts: 0,
            last_journal_at: f64::NEG_INFINITY,
            last_case: None,
            last_things: None,
            last_lodging: None,
            last_evening: Default::default(),
            last_room: Default::default(),
            asleep: None,
            last_city_map: crate::city_map::CityMapView::default(),
            last_lantern: crate::player_lantern::LanternView::default(),
        })
    }

    /// The single pump (`server.py:726-739`).
    pub fn poll(&mut self, now: f64, commands: Vec<EngineCommand>) -> Vec<EngineMessage> {
        self.poll_in_parts(now, commands, &mut |_| {})
    }

    /// [`Self::poll`], which says `done` as each part of it ends, for a host that wants to
    /// know where the time goes. The sim has no clock to tell it with.
    pub fn poll_in_parts(
        &mut self,
        now: f64,
        commands: Vec<EngineCommand>,
        done: &mut dyn FnMut(PollPart),
    ) -> Vec<EngineMessage> {
        let mut out: Vec<EngineMessage> = Vec::new();

        if !self.ready_emitted {
            self.ready_emitted = true;
            out.push(EngineMessage::Ready {
                capabilities: self.capabilities,
                snapshot: self.snapshot(),
            });
            self.last_snapshot_revision = self.world.world_revision;
            self.round.drain_resident_updates(&self.world);
            if !self.capabilities.llm {
                // Said once, after ready, exactly as Python did
                // (`server.py:856-859`) — the HUD shows the cast as offline
                // rather than merely quiet.
                out.push(EngineMessage::Status(StatusEvent::llm(
                    STATE_UNAVAILABLE,
                    None,
                    Some("text cognition is not configured".to_string()),
                )));
            }
            // …and then, in the same order Python sent them
            // (`server.py:860-861`), why the configured voice is silent.
            if let Some(message) = self.config.tts_startup_message.clone() {
                out.push(EngineMessage::Status(StatusEvent {
                    subsystem: Subsystem::Tts,
                    state: STATE_UNAVAILABLE.to_string(),
                    actor_id: None,
                    message: Some(message),
                    backend: None,
                }));
            }
            // Any construction-time notice (the M2 mover seeding) rides out here,
            // since `Engine::new` had no `out` to push it to.
            for line in std::mem::take(&mut self.startup_diagnostics) {
                out.push(EngineMessage::Diagnostic(line));
            }
        }

        // Whether this host polls so often that no other step is due in the next poll. A
        // little under half a step: a host that polls twice a step would be on either side
        // of the half by how its clock is rounded, and it has the round where it had it.
        let last_poll = self.last_clock_now;
        let polls_often = now - last_poll < MOVEMENT_TICK_SECONDS * 0.46;

        // Ring the offices before commands, so a `CycleTimeScale` this same poll
        // cannot retroactively move the bell span already tested here. The clock
        // itself is published at the end of the poll, where it reflects that
        // command.
        self.ring_offices(now, &mut out);
        self.update_weather(now, true, &mut out);

        // Step the movers on the fixed slice before this poll's stage is
        // computed, so `context_hash` and `characters_within` see where everyone
        // stands right now. Positions ride the hot channel below, never the cold
        // snapshot the scheduler block emits.
        let stepped = self.tick_movement(now, &mut out);
        done(PollPart::Movement);

        // The ward's word (law_and_order.md M3): drop notices whose life has
        // run out, then serve the face-to-face percept to any law-cast carrier
        // now within hearing of an accused. Both are no-ops while no notice is
        // live, which is almost always; the decay clock lives here because the
        // sim itself is clock-free.
        self.world.notices.expire(self.clock.game_days(now));
        // …and, on the same clock, the one rung that nobody chooses (M4a): a
        // summons still live when its named bell rings becomes a warrant. That
        // is the whole of the deadline — settlement is what discharges it, and
        // nothing else was ever tracked.
        self.issue_warrants(now);
        notices::confront(&mut self.world);
        // A bell also dates a review (`M4_accounts_inquiries_findings.md`): a
        // lodged bundle is read at its reviewer's office, whoever is or is not
        // there to see it. A single `is_empty` check in a world with no
        // inquiries.
        for line in crate::inquiry::hold_reviews(&mut self.world) {
            out.push(EngineMessage::Diagnostic(line));
        }
        // …and ends an errand left undone when its office does (M6), however
        // far its actor is from finishing it; an owner who has just learned
        // what withdraws their leave withdraws it, and a door they own left
        // open is shut (M10).
        for line in crate::things::tick(&mut self.world) {
            out.push(EngineMessage::Diagnostic(line));
        }
        // …and offers each agreement whose payer has come to know what it
        // waits on, and decides each whose office has rung (M7): kept and
        // paid, or broken. Nothing while none waits or is accepted.
        for line in crate::agreements::tick(&mut self.world) {
            out.push(EngineMessage::Diagnostic(line));
        }
        // …and lets the rent for the room above the Ox fall due on its day,
        // and its keeper take what the player holds out to him for it.
        for line in crate::tenancy::tick(&mut self.world) {
            out.push(EngineMessage::Diagnostic(line));
        }
        crate::keepsakes::tick(&mut self.world);
        // …and those who live up there beside the lodger hear who comes up
        // the stair, and greet them.
        crate::neighbours::tick(&mut self.world);
        // …and passes a finding's order, and its recall, from one officer of
        // the law to the next by word of mouth, and sends the law after every
        // order's subject (M7). A scan of the live notices while no order
        // stands. An officer who has just found the subject, or let them go
        // on a recall, gets the turn to answer it wherever they are.
        let (lines, told) = crate::orders::tick(&mut self.world, &self.round, now);
        for line in lines {
            out.push(EngineMessage::Diagnostic(line));
        }
        for officer in told {
            self.scheduler.prioritize(&self.world, &officer, false, now);
        }
        // …and has somebody come and answer the player on the scratched board
        // by the Cut, while the player is somewhere else
        // (`features/implemented/kvarnspelet.md`).
        if let Some(line) = crate::merels::tick(
            &mut self.world,
            &mut self.round,
            &self.config.player_id,
            now,
        ) {
            out.push(EngineMessage::Diagnostic(line));
        }
        // …and lets the evening at the Ox go on: who comes, who sits down with the player, and
        // everything that is done there.
        if let Some(moment) = self.evening_moment(now) {
            for line in crate::evening::tick(&mut self.world, &mut self.round, &moment) {
                out.push(EngineMessage::Diagnostic(line));
            }
        }
        // …and those who play begin on a tune, or end one.
        let talks = self.kept_from_work(now).cloned();
        let floor = self.floor.busy_for_player_reaction(now);
        for line in
            crate::music::tick(&mut self.world, &self.round, now, talks.as_ref(), floor)
        {
            out.push(EngineMessage::Diagnostic(line));
        }
        // …and the ward's other hand (`features/implemented/chalking_the_walls.md` M1):
        // a cross on the door of anyone who owes and has not paid. Gated to
        // one beat a game day inside, so all but one of the ~60 polls a second
        // costs a single `is_empty` check.
        for line in notices::chalk_the_debtors(&mut self.world, self.clock.game_days(now)) {
            out.push(EngineMessage::Diagnostic(line));
        }
        // Weather the chalk on the same clock, and on the same principle: the
        // sim itself has none. Gated inside to once a game-minute — strength
        // moves in days and this runs at ~60 Hz — and it bumps the revision
        // only when something actually moved, so a bare wall never churns the
        // snapshot chain.
        if crate::marks::sweep(&mut self.world, self.clock.game_days(now)) {
            self.world.touch_public_state();
        }
        done(PollPart::Law);
        // The ward's air, on the same clock and for the same reason: the sim
        // itself has none (`features/knowledge_and_rumor/`, M2). Cooling is
        // self-gated to the stir grid inside, so all but one of the ~60 polls a
        // second costs a single `is_empty` check. It deliberately does **not**
        // touch the public state — facts are prompt state, like notices.
        let (_, invalidated) = crate::knowledge::pollen::sweep_with_invalidations(
            &mut self.world,
            self.clock.game_days(now),
        );
        for id in invalidated {
            out.push(EngineMessage::Diagnostic(format!(
                "[knowledge] '{id}' is no longer so; dropped from every mouth"
            )));
        }
        // Invalidation precedes the reading: released custody must not generate
        // a wrongful new notice from a fact removed on this same stir beat.
        for line in
            crate::knowledge::raise_hearsay_words(&mut self.world, self.clock.game_days(now))
        {
            out.push(EngineMessage::Diagnostic(line));
        }
        // The player is not in the round, so their seat at the air is here. Its
        // deadline is game-days like everybody's, and their roll is
        // `PLAYER_CURIOSITY` — never `curiosity_of`, which reads a body with no
        // lore sheet as certain.
        let player_pollen_game_days = self.clock.game_days(now);
        // Nobody hears what is said in the street in their sleep.
        if player_pollen_game_days >= self.next_player_pollen_game_days && self.asleep.is_none() {
            self.next_player_pollen_game_days =
                player_pollen_game_days + crate::knowledge::PLAYER_POLL_GAME_MINUTES / 1440.0;
            crate::knowledge::pollen::poll_player(
                &mut self.world,
                &self.config.player_id,
                player_pollen_game_days,
            );
        }
        self.world
            .knowledge
            .expire_occasions(self.clock.game_days(now));
        // Layer 2 (`features/knowledge_and_rumor/02_rumor_pollen.md`): the wave
        // made granular where somebody can see it. Its own scan, deliberately —
        // see `pollen::hop_on_stage`, and do not "optimise" it onto the `stage`
        // local computed below: that is `None` under `IdleCognitionMode::All`
        // and, under `Stage`, already decimated by `max_actors` and
        // `Novelty::admits_idle` down to whoever is owed a prompt.
        if now >= self.next_stage_hop_at && self.asleep.is_none() {
            self.next_stage_hop_at = now + crate::knowledge::STAGE_HOP_SECONDS;
            crate::knowledge::pollen::hop_on_stage(
                &mut self.world,
                &self.config.player_id,
                now,
                self.clock.game_days(now),
            );
        }
        done(PollPart::Rumours);
        // …and the law's hands, whose every clock is a way custody ends: the
        // dead-man timer, the station's four minutes, walking off, and the
        // officer closing on a broken leash (M4).
        self.tick_custody(now, &mut out);
        done(PollPart::Law);

        // Drive the water round on the same beat: decay thirst, run the ladder,
        // work the queues at the wells. It sets the routes the *next*
        // `tick_movement` walks and buffers any well sounds into `world.events`,
        // which `flush` fans out below — so, like the mover pipeline, it needs a
        // nav graph and is otherwise inert.
        //
        // Gated to at most one tick per movement slice (20 Hz): a 60 Hz host
        // would otherwise pay the round's ~13 whole-cast passes three times per
        // slice for nothing. The real elapsed span is preserved — `round::tick`
        // reads game-days and office crossings off its own stored anchors — so a
        // skipped poll costs no simulated time, only a re-evaluation.
        //
        // The movement has the same rate on a clock of its own, and in one poll the two
        // make a long frame. After a step the round waits for the next poll, and the one
        // after it comes when it would have come without the wait. A host that polls once
        // a slice or less, as the headless runner does, has both in a poll as before.
        if now >= self.next_round_tick_at
            && !(stepped && polls_often)
            && let Some(nav) = self.config.nav.clone()
        {
            let waited = polls_often && self.next_round_tick_at <= last_poll;
            let was_due = if waited { last_poll } else { now };
            self.next_round_tick_at = if self.asleep.is_some() {
                now + crate::sleep::ROUND_SECONDS
            } else {
                was_due + MOVEMENT_TICK_SECONDS
            };
            // Everyone in a warm exchange (each pair warm for the same 30 s the
            // stage reserves the player's partner a seat) keeps their round on
            // hold: no new errand walks them away mid-exchange.
            let mut in_conversation = self.npc_exchanges.warm_actors(now);
            if let Some(partner) = self.conversation_partner(now) {
                in_conversation.insert(partner.clone());
            }
            let nudges = round::tick(
                &mut self.round,
                &mut self.world,
                &nav,
                &self.clock,
                now,
                &self.config.player_id,
                &in_conversation,
            );
            // A `go_to` arrival or lapse grants the same priority handoff an
            // addressed `say` does — off stage there is no idle rotation to
            // render the percept, and without the nudge the errand chain dies
            // silently (05_the_llm_seam.md §3). Not immediate: the inter-turn
            // delay and the floor still govern when, only selection changes.
            for actor_id in nudges {
                self.scheduler
                    .prioritize(&self.world, &actor_id, false, now);
            }
            let departed = self.round.drain_departed();
            if !departed.is_empty() {
                self.scheduler.actors_departed(&departed);
                self.novelty.forget(&departed);
                self.npc_exchanges.forget(&departed);
                // An escort who has left the city cannot walk anybody anywhere,
                // so their prisoners are simply free — the same answer the
                // dead-man timer gives, for the same reason (M4) — and they are
                // *told* so, with the reason, like every other release: a hold
                // that ends in silence looks exactly like one that did not.
                for gone in &departed {
                    custody::forget_departed(&mut self.world, gone);
                }
                self.conversation.forget(&departed);
            }
            // The lamp channel (M7): republish the set exactly when a lamp
            // changed — the seed, the dusk's choice of the dark ones, a lighting,
            // the dawn snuff.
            if self.round.lamp_revision() != self.lamp_revision_sent {
                self.lamp_revision_sent = self.round.lamp_revision();
                out.push(EngineMessage::Lamps {
                    lamps: self
                        .round
                        .lamps()
                        .iter()
                        .enumerate()
                        .map(|(index, lamp)| LampView {
                            position_m: lamp.position,
                            lit: lamp.lit,
                            belwyn: self.round.is_belwyns_lamp(index),
                            square: lamp.square.clone(),
                        })
                        .collect(),
                });
            }
        }

        done(PollPart::Round);

        let mut completions: Vec<Completion> = Vec::new();
        for command in commands {
            self.apply_command(now, command, &mut completions, &mut out);
        }

        // The map, after the commands that lay a finger on it: who sees it, and
        // the meetings agreed over it. Nothing at all before the first map.
        let speaks = self.speech_router.player_composing();
        let turned_to = self.conversation.turned_to(now, &self.world).cloned();
        let told = crate::city_map::tick(
            &mut self.world,
            &self.clock,
            now,
            turned_to.as_ref(),
            speaks,
        );
        for line in told.lines {
            out.push(EngineMessage::Diagnostic(line));
        }
        for actor in told.turns {
            self.scheduler
                .prioritize_player_reaction(&self.world, &actor, now);
        }
        // Whoever has something to say of the evening at the Ox does not wait for ten others.
        for actor in std::mem::take(&mut self.world.evening.turns) {
            self.scheduler.prioritize(&self.world, &actor, false, now);
        }

        // A promise nobody can answer is not a promise: a targeted offer whose
        // two parties have drifted past `OFFER_LAPSE_RADIUS_M` ends here. After
        // the commands, so the player's own position update this poll counts;
        // before the scheduler, so a percept it produces is on the sheet of
        // anyone prompted in the same poll. Its events ride the flush below.
        //
        // Deliberately no priority nudge, unlike an answered offer
        // (`player_offer_reply`): a lapse fires exactly when the two are far
        // apart, which is when the stage gate is right to leave the giver
        // unprompted. The percept keeps in their inbox until they next think.
        actions::lapse_distant_offers(&mut self.world);

        // Computed once per poll (D20): the floor's expiry purge is a side
        // effect, and the scheduler must not be able to change how often it runs.
        let floor_busy = if self.scheduler.in_flight_is_player_reaction() {
            self.floor.busy_for_player_reaction(now)
        } else {
            self.floor.busy(now)
        };
        // The stage is computed here for the same reason, and it answers three
        // questions in order. Who is close enough to be worth a thought? Nobody
        // in the empty field behind you is. Then: has anything happened to them
        // since they last thought? A man standing beside you with nothing to
        // react to costs a full prompt to say `wait {}`, and saying it changes
        // nothing — so the next poll would ask him again. Silence is the one
        // thing that must be free. And last: is this a person who would say
        // something about it unbidden? Most are not, and a street where they all
        // are is not a street. The third question is never asked of somebody who
        // was *spoken to* (`Novelty::admits_idle`) — an aloof NPC never opens,
        // but always answers.
        let stage = match self.config.idle_mode {
            IdleCognitionMode::All => None,
            IdleCognitionMode::Stage if self.asleep.is_some() => None,
            IdleCognitionMode::Stage => {
                let mut stage = on_stage(
                    &self.world,
                    &self.config.player_id,
                    self.conversation_partner(now),
                    &self.config.stage,
                );
                if self.config.idle_requires_news {
                    self.novelty.observe(now, &stage);
                    stage.retain(|actor_id| {
                        self.novelty
                            .admits_idle(&self.world, actor_id, &self.config.idle_curiosity)
                    });
                }
                // The door is its own idle gate, outside the novelty cost knob.
                // `door_is_shut` lets every inbox/knock through; reaction and
                // priority lanes remain independent of this stage filter.
                let caller = self.config.player_id.clone();
                let game_days = self.clock.game_days(now);
                self.door_shut_until.retain(|(resident, caller), until| {
                    game_days < *until
                        && self.world.is_present(resident)
                        && self.world.is_present(caller)
                });
                stage.retain(|actor| {
                    if !crate::knowledge::door_is_shut(&self.world, actor, &caller) {
                        return true;
                    }
                    let pair = (actor.clone(), caller.clone());
                    if let std::collections::btree_map::Entry::Vacant(entry) =
                        self.door_shut_until.entry(pair)
                    {
                        entry.insert(game_days + 1.0 / 24.0);
                        out.push(EngineMessage::Diagnostic(format!(
                            "[knowledge] {} is at their own door and does not open to {}",
                            self.world.characters[actor].name(),
                            self.world.characters[&caller].name()
                        )));
                    }
                    false
                });
                Some(stage)
            }
        };
        let idle = if self.speech_router.player_composing() || self.asleep.is_some() {
            IdleGate::Suppressed
        } else {
            match &stage {
                None => IdleGate::All,
                Some(stage) => IdleGate::Stage(stage),
            }
        };

        // The second lane, before the first (M6). Two reasons for the order,
        // and both are load-bearing: the scheduler drains `completions` and
        // discards anything it is not waiting on, so a night reply left behind
        // it would be logged as a stale result and lost — and a `set_round` the
        // night applies is part of the world any turn submitted this same poll
        // is prompted from.
        let mut night_events: Vec<SchedulerEvent> = Vec::new();
        self.night.ring(
            now,
            &mut self.world,
            &mut self.round,
            &self.clock,
            &mut night_events,
        );
        // `could_submit` first, so the stage question — a `characters_within`
        // scan — is asked on the handful of polls a night owes a reflection,
        // not on every frame of every run. It has to be that form and not
        // `wants_slot`: on the poll where a reflection's reply is in
        // `completions` the flight is still out *here*, `wants_slot` says no,
        // and the submit that follows the harvest inside `poll` would read a
        // stage stamped empty that nobody scanned.
        //
        // And only under `Stage`: choosing `All` is the host declaring that it
        // has no player neighborhood worth reasoning about (the headless
        // runner's "player" is a fixture standing in the middle of the cast and
        // would block every night forever), which is the same declaration that
        // turns the idle gate off. A host with a real player uses `Stage`, and
        // gets the real gate.
        let gate = NightGate {
            floor_busy,
            player_composing: self.speech_router.player_composing(),
            stage_occupied: self.config.idle_mode == IdleCognitionMode::Stage
                && self.asleep.is_none()
                && self.night.could_submit(now, &completions)
                && stage_occupied(
                    &self.world,
                    &self.config.player_id,
                    self.conversation_partner(now),
                    &self.config.stage,
                ),
            player_reaction: self.scheduler.player_reaction_pending(),
        };
        night_events.extend(self.night.poll(
            now,
            &mut self.world,
            &self.clock,
            &mut completions,
            gate,
            self.cognition.as_mut(),
            &self.env,
        ));
        for event in night_events {
            out.push(scheduler_message(event));
        }

        let events = self.scheduler.poll(
            now,
            &mut self.world,
            &mut self.transcript,
            &mut completions,
            floor_busy,
            idle,
            self.cognition.as_mut(),
            &self.env,
        );
        // A prompt has just gone out showing somebody the world as it stands, so
        // nothing in it is news to them any more. Taken unconditionally to keep
        // the slot drained; recorded only when the gate is on.
        //
        // Every lane counts, not just the idle one: an NPC who has just answered
        // the player has seen exactly what an idle turn would have shown him,
        // and must not then be handed one for the privilege.
        if let Some(actor_id) = self.scheduler.take_submitted() {
            if self.config.idle_requires_news {
                self.novelty.told(now, &self.world, &actor_id);
            }
            // The other half of the dead-man timer (M4c): a holder who is
            // thinking is not a starved one. Stamped on submission, because
            // that is the moment the lane actually reached them.
            for prisoner in self.world.custody.prisoners_of(&actor_id) {
                if let Some(record) = self.world.custody.get_mut(&prisoner) {
                    record.officer_last_turn = Some(now);
                }
            }
        }
        for event in events {
            out.push(scheduler_message(event));
        }

        // Grace windows and held transcripts: the two deadlines nobody else
        // watches. A resolution here can apply a player `say`, whose events the
        // flush below fans out.
        self.speech_router
            .poll(now, &mut speech_context!(self), &mut out);

        // Stamp and expire looping gestures before the flush, so a loop that
        // ran out this poll bumps the revision the flush then publishes.
        self.expire_gestures(now);

        // The gut, on the same terms: the action layer has no clock, so the
        // poop clock lapses here (`extra_pockets.md` M3) and the urgency it
        // ramps rides the very next snapshot.
        self.digest(now);
        done(PollPart::Turns);

        // The scheduler's turn produced domain events in this same poll; the
        // floor they acquire here gates the *next* one.
        self.flush(now, &mut out);

        // Last: the clock, reflecting any `CycleTimeScale` applied above, and
        // the player's standing with the law — hot like the clock, and resent
        // only when it changes.
        self.publish_clock(now, &mut out);
        if let Some(sleep) = self.asleep {
            self.sleep_on(now, sleep, &mut out);
            out.retain(crate::sleep::is_heard);
            done(PollPart::Publishing);
            return out;
        }
        self.world.rouse = None;
        self.publish_law_standing(&mut out);
        self.publish_chalk_standing(&mut out);
        self.publish_merels(&mut out);
        self.publish_journal(now, &mut out);
        self.publish_case(&mut out);
        self.publish_things(&mut out);
        self.publish_lodging(&mut out);
        self.publish_evening(&mut out);
        self.publish_room(&mut out);
        self.publish_city_map(&mut out);
        self.publish_lantern(&mut out);
        self.publish_ward_heat(&mut out);
        done(PollPart::Publishing);
        out
    }

    pub fn snapshot(&self) -> PublicSnapshot {
        let mut snapshot = self.world.public_snapshot(&self.config.player_id);
        snapshot.road_carts = self.round.road_carts(&self.world);
        snapshot
    }

    pub fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    /// Read the running schedule, including restored weather and overrides.
    /// Sampling another instant never advances the sky or publishes a strike.
    pub fn weather_timeline(&self) -> &WeatherTimeline {
        &self.weather
    }

    /// The omniscient transcript: every applied action's terminal line, `wait`
    /// excepted.
    pub fn transcript(&self) -> &[String] {
        &self.transcript
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// For tests and the headless runner, which drive NPC actions directly.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Nobody plays any music, for a run without it.
    pub fn stop_the_music(&mut self) {
        self.world.music.off = true;
    }

    /// For measuring: no resident goes on an errand between the bells.
    pub fn keep_residents_home(&mut self) {
        self.round.keep_residents_home();
    }

    /// For the tests alone: [`Round::stand_in_each_other`].
    #[doc(hidden)]
    pub fn stand_in_each_other(&mut self) {
        self.round.stand_in_each_other();
    }

    pub fn scheduler(&self) -> &NpcScheduler {
        &self.scheduler
    }

    /// The player's sleep, while they sleep: the host polls as fast as it can.
    pub fn asleep(&self) -> Option<crate::sleep::Sleep> {
        self.asleep
    }

    /// The daily round (M4, subsuming M3's water), for tests and tracing.
    pub fn round(&self) -> &Round {
        &self.round
    }

    /// The second cognition lane (M6), for tests and the headless tracer.
    pub fn night(&self) -> &NightOffice {
        &self.night
    }

    /// A one-line census of the water round for `--trace-water`.
    pub fn water_summary(&self) -> String {
        self.round.water_summary(&self.world)
    }

    /// A one-line census of the cast's hunger for `--trace-food` (food & items M2).
    pub fn food_summary(&self) -> String {
        self.round.food_summary(&self.world)
    }

    /// M5 consequence caches outside Knowledge, reported separately so the
    /// established pollen store measurement retains its original meaning.
    pub fn knowledge_auxiliary_bytes(&self) -> usize {
        round::knowledge_auxiliary_bytes(&self.round)
            + std::mem::size_of_val(&self.door_shut_until)
            + self
                .door_shut_until
                .keys()
                .map(|(resident, caller)| {
                    std::mem::size_of::<((ActorId, ActorId), f64)>()
                        + resident.as_str().len()
                        + caller.as_str().len()
                        + 48
                })
                .sum::<usize>()
            + std::mem::size_of_val(&self.last_ward_heat)
            + match &self.last_ward_heat {
                Some(EngineMessage::WardHeat { wards }) => {
                    wards.capacity() * std::mem::size_of::<WardHeatRow>()
                        + wards.iter().map(|row| row.label.capacity()).sum::<usize>()
                }
                _ => 0,
            }
    }

    /// One line per (holder, fact) for `--trace-knowledge`, in roster order then
    /// `FactKey` order, each carrying the sentence **that holder** reads — so
    /// one command shows the `own`/`said` split and the unknown-people rule
    /// without a provider, a turn or a token.
    ///
    /// Reads the store and nothing else: no cooling, no pickup, no percept. The
    /// tracer to extend rather than replace — M2's `--trace-pollen` sits beside
    /// it, on `water_summary`'s idiom.
    pub fn knowledge_lines(&self) -> Vec<String> {
        let now = self.world.current_time.map(|time| time.game_days());
        let mut lines = Vec::new();
        let mut total = 0usize;
        let mut holders = Vec::new();
        for id in &self.world.roster {
            let holdings = crate::knowledge::holdings_of(&self.world, id);
            if holdings.is_empty() {
                continue;
            }
            total += holdings.len();
            let name = self
                .world
                .characters
                .get(id)
                .map_or("(unknown)", Character::name);
            for (key, held) in holdings {
                let Some(fact) = self.world.knowledge.fact(key) else {
                    continue;
                };
                let fact_id = &fact.id;
                // A subject with no `own` line holds the fact and is never told
                // it: the line says so rather than printing an empty sentence.
                let rendered = crate::knowledge::render_line(
                    &self.world,
                    id,
                    key,
                    &held,
                    self.env.strings(),
                    now,
                )
                .unwrap_or_else(|| "(nothing they would say of it)".to_string());
                holders.push(format!(
                    "[knowledge] {id} {name}  {fact_id} hops {}  \"{rendered}\"",
                    held.hops
                ));
            }
        }
        lines.push(format!(
            "[knowledge] {} facts live, {total} holdings",
            self.world.knowledge.len()
        ));
        lines.extend(holders);
        lines
    }

    /// Drain the economy's `[food]` trace: legacy restock, sales, road traffic,
    /// transforms, and household settlement. Buffered by the round each
    /// poll and drained here by the host; the game host never calls it, so the
    /// buffer stays capped.
    pub fn drain_food_log(&mut self) -> Vec<String> {
        self.round.drain_food_log()
    }

    /// A behavioural census of the enrolled cast for `--census-by-area`.
    pub fn round_census(&self, now: f64) -> Census {
        self.round.census(&self.world, &self.clock, now)
    }

    /// Opt-in actual-motion evidence, sampled across one normal movement poll.
    pub fn motion_positions(&self) -> round::motion::MotionPositions {
        round::motion::positions(&self.world, &self.round)
    }

    /// Count a measured poll against its original positions and controllers.
    pub fn motion_census(
        &self,
        probe: &mut round::motion::MotionProbe,
        before: &round::motion::MotionPositions,
        now: f64,
    ) -> round::motion::MotionCensus {
        probe.sample(&self.world, &self.round, &self.clock, now, before)
    }

    /// The pollen census for `--trace-pollen` — `round_census`'s idiom exactly: a
    /// tracer computed where both the world and the clock are in hand, because
    /// there is no public clock accessor.
    pub fn pollen_census(&self, now: f64) -> crate::knowledge::pollen::PollenCensus {
        crate::knowledge::pollen::census(&self.world, &self.clock, now)
    }

    /// Plant the measurement pack: one fact per topic at a named place, minted
    /// **now**, all nine with one seeded set — because the spec's slow end is a
    /// `Craft` fact "minted beside it, at the same hour, by the same mouth", and
    /// nine facts with nine different mouths measure nine different cities.
    ///
    /// Not shipped content and not reachable from a verb: `--pollen-seed`, and the
    /// cadence tests. Returns the planted keys and a human line naming the mouths,
    /// or an error naming the place that did not resolve.
    ///
    /// The rule, stated once and fully determined (`02_numbers.md` §7, M2 step 18):
    ///
    /// 1. the first `nav` place whose name contains `place` case-insensitively, in
    ///    graph order; `at` is that place's node point;
    /// 2. `mouths` = every LLM body, ordered by distance from `at` then by id —
    ///    `characters_within`'s own order. The radius is finite on purpose
    ///    (`neighbours_by_distance` asserts it) and 1,200 m is past the
    ///    727 × 828 m city's diagonal, so it is "everybody" without being infinity;
    /// 3. `seeded` = the first [`PACK_MOUTHS`](crate::knowledge::mint::PACK_MOUTHS)
    ///    of them. Fewer than that is an `Err`: a pack with two mouths measures a
    ///    different city;
    /// 4. `subject` = the first body **after** those whose trade none of the four
    ///    holds (failing that, the first with no trade at all), which is what makes
    ///    the `Craft` fact off-affinity for every seeded mouth and therefore what
    ///    makes `s = 0.20 × 0.60 = 0.12` and the slow end's 0.057 reproduce.
    ///
    /// The subject stands in the mint ward and holds nothing: `may_carry` keeps them
    /// from ever rolling on their own fact, under both measurement levers, which is
    /// what makes the flat-table identity exact (D51).
    pub fn seed_pollen_pack(
        &mut self,
        place: &str,
        now: f64,
    ) -> Result<(Vec<crate::ids::FactKey>, String), String> {
        use crate::knowledge::mint::PACK_MOUTHS;

        let nav = self
            .world
            .nav
            .clone()
            .ok_or_else(|| "--pollen-seed needs a navigation graph".to_string())?;
        let needle = place.to_lowercase();
        let found = nav
            .places()
            .iter()
            .find(|candidate| candidate.name.to_lowercase().contains(&needle))
            .ok_or_else(|| {
                let mut names: Vec<&str> = nav
                    .places()
                    .iter()
                    .map(|candidate| candidate.name.as_str())
                    .collect();
                names.sort_by_key(|name| name.len().abs_diff(place.len()));
                names.truncate(3);
                format!(
                    "no nav place matches `{place}`; nearest names: {}",
                    names.join(", ")
                )
            })?;
        let at = nav.node_point(found.node);
        let name = found.name.clone();

        let mouths: Vec<ActorId> = self
            .world
            .characters_within(at, 1_200.0, None)
            .into_iter()
            .filter(|id| {
                self.world
                    .characters
                    .get(id)
                    .is_some_and(|body| body.control().is_llm())
            })
            .collect();
        if mouths.len() < PACK_MOUTHS + 1 {
            return Err(format!(
                "`{name}` has {} LLM bodies within 1200 m; the pack needs {PACK_MOUTHS} mouths \
                 and one off-trade subject",
                mouths.len()
            ));
        }
        let seeded: BTreeSet<ActorId> = mouths.iter().take(PACK_MOUTHS).cloned().collect();
        let trades: BTreeSet<String> = seeded
            .iter()
            .filter_map(|id| self.world.characters.get(id))
            .filter_map(|body| body.lore().and_then(|lore| lore.occupation_id.clone()))
            .collect();
        let trade_of = |id: &ActorId| -> Option<String> {
            self.world
                .characters
                .get(id)
                .and_then(Character::lore)
                .and_then(|lore| lore.occupation_id.clone())
        };
        let rest = &mouths[PACK_MOUTHS..];
        let subject = rest
            .iter()
            .find(|id| trade_of(id).is_some_and(|trade| !trades.contains(&trade)))
            .or_else(|| rest.iter().find(|id| trade_of(id).is_none()))
            .cloned()
            .ok_or_else(|| {
                format!("`{name}` has nobody past the {PACK_MOUTHS} mouths of an unheld trade")
            })?;

        let game_days = self.world.current_time.map(|time| time.game_days());
        let mut planted = Vec::with_capacity(crate::knowledge::Topic::ALL.len());
        for topic in crate::knowledge::Topic::ALL {
            let said = format!(
                "{{subject}} — a {} matter at {{place}} {{day}}",
                topic.as_str()
            );
            let key = crate::knowledge::mint::plant_for_measurement(
                &mut self.world,
                crate::ids::FactId::from_raw(format!("pollen.{}", topic.as_str())),
                topic,
                said,
                vec![subject.clone()],
                seeded.clone(),
                at,
                crate::knowledge::GarbleMask::default_for(topic),
                game_days,
            );
            match key {
                Some(key) => planted.push(key),
                None => return Err(format!("pollen.{} would not install", topic.as_str())),
            }
        }
        let _ = now;
        let named = |id: &ActorId| -> String {
            let body = self.world.characters.get(id);
            format!(
                "{id} {}{}",
                body.map_or("(unknown)", Character::name),
                body.and_then(Character::lore)
                    .and_then(|lore| lore.occupation_id.clone())
                    .map_or_else(String::new, |trade| format!(" ({trade})")),
            )
        };
        let line = format!(
            "[pollen] planted {} facts at {name} ({:.3}, {:.3}), ward {}; mouths {}; subject {}",
            planted.len(),
            at.x,
            at.z,
            self.world
                .ward_at(at)
                .map_or("-", crate::lore::PlanningWard::as_str),
            seeded.iter().map(named).collect::<Vec<_>>().join(", "),
            named(&subject),
        );
        Ok((planted, line))
    }

    /// The microphone/voice state machines, for tests and diagnostics.
    pub fn speech_router(&self) -> &SpeechRouter {
        &self.speech_router
    }

    /// The NPC the player is currently in an exchange with, while it is still
    /// warm — the stage's reserved seat. Invitations cannot steal this seat.
    pub fn conversation_partner(&self, now: f64) -> Option<&ActorId> {
        self.conversation.partner(now, &self.world)
    }

    /// Whoever lets their work be because the player talks with them, for
    /// [`Round::busy`]. Somebody who plays goes back to it sooner than others do, and at once when
    /// they have said that they will play something. A word of theirs to the player, who has not
    /// answered, stops no tune.
    pub fn kept_from_work(&self, now: f64) -> Option<&ActorId> {
        let who = self.conversation_partner(now)?;
        if crate::music::Company::of(who).is_none() {
            return Some(who);
        }
        let (partner, spoke, last) = self.conversation.exchange()?;
        let talks = partner == who
            && now - last < crate::music::BACK_TO_IT_SECONDS
            && !self.world.music.plays_on(who, spoke);
        talks.then_some(who)
    }

    /// Purges overdue awaited utterances, then answers.
    pub fn floor_busy(&mut self, now: f64) -> bool {
        self.floor.busy(now)
    }

    /// The renderer hook (occlusion, NPC-eye frames). Plumbed, unconsumed.
    pub fn sight_mut(&mut self) -> &mut dyn Sight {
        self.sight.as_mut()
    }

    /// Stop submitting new turns. An in-flight result is still applied.
    pub fn close(&mut self) {
        self.scheduler.close();
    }

    // ------------------------------------------------------------- commands

    fn apply_command(
        &mut self,
        now: f64,
        command: EngineCommand,
        completions: &mut Vec<Completion>,
        out: &mut Vec<EngineMessage>,
    ) {
        match command {
            EngineCommand::SpatialUpdate {
                spatial_seq,
                updates,
            } => self.spatial_update(spatial_seq, &updates, out),

            EngineCommand::PlayerOffer {
                request_id,
                item_id,
                target_id,
                quantity,
                position_m,
                spatial_seq,
            } => {
                // A `None` quantity offers the whole stack — the arg is simply
                // omitted, exactly as an LLM `offer_item` without `quantity`.
                let mut args = json!({"item_id": item_id.as_str(), "target": target_id.as_str()});
                if let Some(quantity) = quantity {
                    args["quantity"] = json!(quantity);
                }
                self.player_action(
                    now,
                    &request_id,
                    "offer_item",
                    args,
                    Some((spatial_seq, position_m)),
                    out,
                )
            }

            EngineCommand::PlayerAccept {
                request_id,
                item_id,
                position_m,
                spatial_seq,
            } => self.player_offer_reply(
                now,
                &request_id,
                "accept_offered_item",
                &item_id,
                position_m,
                spatial_seq,
                out,
            ),

            EngineCommand::PlayerDecline {
                request_id,
                item_id,
                position_m,
                spatial_seq,
            } => self.player_offer_reply(
                now,
                &request_id,
                "decline_offer",
                &item_id,
                position_m,
                spatial_seq,
                out,
            ),

            EngineCommand::PlayerRetract {
                request_id,
                item_id,
            } => self.player_action(
                now,
                &request_id,
                "retract_offer",
                json!({"item_id": item_id.as_str()}),
                None,
                out,
            ),

            EngineCommand::PlayerPocket {
                request_id,
                item_id,
                slot,
            } => self.player_action(
                now,
                &request_id,
                "pocket_item",
                json!({"item_id": item_id.as_str(), "slot": slot.as_str()}),
                None,
                out,
            ),

            EngineCommand::PlayerRetrieve {
                request_id,
                item_id,
            } => self.player_action(
                now,
                &request_id,
                "retrieve_item",
                json!({"item_id": item_id.as_str()}),
                None,
                out,
            ),

            EngineCommand::PlayerSwallow {
                request_id,
                item_id,
            } => self.player_action(
                now,
                &request_id,
                "swallow",
                json!({"item_id": item_id.as_str()}),
                None,
                out,
            ),

            EngineCommand::PlayerSpit {
                request_id,
                item_id,
                target_id,
                position_m,
                spatial_seq,
            } => self.player_action(
                now,
                &request_id,
                "spit",
                json!({"item_id": item_id.as_str(), "target": target_id.as_str()}),
                Some((spatial_seq, position_m)),
                out,
            ),

            EngineCommand::PlayerGargle {
                request_id,
                item_id,
            } => self.player_action(
                now,
                &request_id,
                "gargle",
                json!({"item_id": item_id.as_str()}),
                None,
                out,
            ),

            EngineCommand::PlayerExpel { request_id } => {
                self.player_action(now, &request_id, "expel", json!({}), None, out)
            }

            EngineCommand::PlayerEat {
                request_id,
                item_id,
            } => self.player_action(
                now,
                &request_id,
                "eat",
                json!({"item_id": item_id.as_str()}),
                None,
                out,
            ),

            EngineCommand::DebugPlayerSay {
                request_id,
                text,
                target_id,
                position_m,
                spatial_seq,
            } => self.debug_player_say(
                now,
                &request_id,
                &text,
                target_id,
                position_m,
                spatial_seq,
                out,
            ),

            EngineCommand::PlayerSay {
                request_id,
                text,
                position_m,
                spatial_seq,
            } => self.player_say(now, &request_id, &text, position_m, spatial_seq, out),

            EngineCommand::PlayerAttention { actor_id } => {
                self.conversation.observe_focus(now, actor_id)
            }
            EngineCommand::PlayerUtteranceStarted { wav_basename } => {
                self.speech_router.capture_utterance(
                    now,
                    &wav_basename,
                    &mut speech_context!(self),
                );
            }

            EngineCommand::PlayerGrabbed { holder_id } => self.player_grabbed(now, &holder_id),
            EngineCommand::PlayerStruggling => self.player_struggling(now),
            EngineCommand::PlayerBrokeFree => self.player_broke_free(now),

            EngineCommand::PlayerSound { sound_id } => self.player_sound(now, &sound_id, out),

            EngineCommand::DebugSound {
                sound_id,
                position_m,
            } => self.world_sound(now, "debug_sound", &sound_id, position_m, out),

            EngineCommand::WorldSound {
                sound_id,
                position_m,
            } => self.world_sound(now, "world_sound", &sound_id, position_m, out),
            EngineCommand::Knell { years, at } => self.ring_knell(now, years, at, out),
            EngineCommand::CivicPeal { rope, at, radius_m } => {
                self.ring_civic_peal(now, rope, at, radius_m)
            }

            EngineCommand::DebugSetStatus { name, kind, value } => {
                self.debug_set_status(now, &name, kind, value, out)
            }

            EngineCommand::DebugOwe { who } => self.debug_owe(now, &who, out),

            EngineCommand::DebugSeedFact { fact, ward } => {
                self.debug_seed_fact(now, &fact, ward.as_deref(), out)
            }
            EngineCommand::DebugRaiseWord { who, topic, said } => {
                self.debug_raise_word(now, &who, &topic, &said, out)
            }
            EngineCommand::DebugChalk { kind, anchor } => {
                self.debug_chalk(now, &kind, &anchor, out)
            }

            EngineCommand::DebugScrub { anchor } => self.debug_scrub(now, &anchor, out),

            EngineCommand::PlayerScrubMark { mark_id } => {
                let player = self.config.player_id.clone();
                match crate::actions::apply_action(
                    &mut self.world,
                    &player,
                    "scrub_mark",
                    &serde_json::json!({ "mark_id": mark_id }),
                ) {
                    Ok(line) => {
                        out.push(EngineMessage::Diagnostic(format!("[marks] {line}")));
                        self.flush(now, out);
                    }
                    // Out of reach, or somebody else scrubbed it first: the
                    // hold simply produced nothing, which is what releasing
                    // early does too.
                    Err(error) => out.push(EngineMessage::Diagnostic(format!(
                        "[marks] scrub refused: {}",
                        error.message
                    ))),
                }
            }

            EngineCommand::PlayerDrawMark { kind, anchor } => {
                let player = self.config.player_id.clone();
                match crate::actions::apply_action(
                    &mut self.world,
                    &player,
                    "draw_mark",
                    &serde_json::json!({ "kind": kind.as_str(), "anchor": anchor }),
                ) {
                    Ok(line) => {
                        out.push(EngineMessage::Diagnostic(format!("[marks] {line}")));
                        self.flush(now, out);
                    }
                    // The pen pocketed, a step taken, or somebody chalked the
                    // same sign a moment ago: the hold produced nothing, which
                    // is what releasing early does too. The next
                    // `ChalkStanding` tells the HUD why.
                    Err(error) => out.push(EngineMessage::Diagnostic(format!(
                        "[marks] chalk refused: {}",
                        error.message
                    ))),
                }
            }

            EngineCommand::PlayerMerels {
                request_id,
                hand,
                position_m,
                spatial_seq,
            } => {
                let player = self.config.player_id.clone();
                let mut onlooker = None;
                let result = self
                    .world
                    .update_positions(
                        spatial_seq,
                        &[SpatialActorUpdate::new(player.clone(), position_m, None)],
                    )
                    .map_err(CommandError::from)
                    .and_then(|_| {
                        let came = crate::merels::play(&mut self.world, &player, hand, now);
                        onlooker = came.onlooker;
                        came.said.map_err(CommandError::from)
                    });
                // Whoever saw a move that is none gets the turn to say so.
                if let Some(onlooker) = onlooker {
                    self.scheduler
                        .prioritize(&self.world, &onlooker, false, now);
                }
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerAsk {
                request_id,
                target_id,
                inquiry_id,
            } => {
                let result = crate::inquiry::ask(&mut self.world, &target_id, &inquiry_id)
                    .map_err(CommandError::from);
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerLodge {
                request_id,
                inquiry_id,
                accounts,
            } => {
                let result = crate::inquiry::lodge(&mut self.world, &inquiry_id, &accounts)
                    .map_err(CommandError::from);
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerTell {
                request_id,
                target_id,
                accounts,
            } => {
                let result = crate::inquiry::tell(&mut self.world, &target_id, &accounts)
                    .map_err(CommandError::from);
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerExamine {
                request_id,
                examiner,
            } => {
                let result = crate::things::examine(&mut self.world, &examiner)
                    .map_err(CommandError::from);
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerAgree {
                request_id,
                agreement,
            } => {
                let result = crate::agreements::accept(&mut self.world, &agreement)
                    .map_err(CommandError::from);
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerDoor {
                request_id,
                door,
                op,
                position_m,
                spatial_seq,
            } => {
                let player = self.config.player_id.clone();
                let result = self
                    .world
                    .update_positions(
                        spatial_seq,
                        &[SpatialActorUpdate::new(player.clone(), position_m, None)],
                    )
                    .map_err(CommandError::from)
                    .and_then(|_| {
                        crate::rooms::operate_door(&mut self.world, &player, &door, op)
                            .map_err(CommandError::from)
                    });
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerFurniture {
                request_id,
                furniture,
                op,
                position_m,
                spatial_seq,
            } => {
                let player = self.config.player_id.clone();
                let result = self
                    .world
                    .update_positions(
                        spatial_seq,
                        &[SpatialActorUpdate::new(player.clone(), position_m, None)],
                    )
                    .map_err(CommandError::from)
                    .and_then(|_| {
                        let world = &mut self.world;
                        let done = match &op {
                            FurnitureOp::Take(item) => {
                                crate::things::take(world, &player, &furniture, item)
                            }
                            FurnitureOp::Put(item) => {
                                crate::things::put(world, &player, item, &furniture)
                            }
                            FurnitureOp::AskLeave => {
                                crate::things::ask_leave(world, &player, &furniture)
                            }
                            FurnitureOp::SetDown {
                                item,
                                at,
                                yaw,
                                breadth,
                            } => crate::keepsakes::set_down(
                                world,
                                &player,
                                item,
                                &furniture,
                                (*at, *yaw, *breadth),
                            ),
                            FurnitureOp::TakeUp(item) => {
                                crate::keepsakes::take_up(world, &player, item)
                            }
                            FurnitureOp::Light(what) => {
                                crate::keepsakes::light(world, &player, what.as_ref())
                            }
                        };
                        done.map_err(CommandError::from)
                    });
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerLodging {
                request_id,
                act,
                position_m,
                spatial_seq,
            } => {
                let player = self.config.player_id.clone();
                let result = self
                    .world
                    .update_positions(
                        spatial_seq,
                        &[SpatialActorUpdate::new(player, position_m, None)],
                    )
                    .map_err(CommandError::from)
                    .and_then(|_| {
                        crate::tenancy::act(&mut self.world, act).map_err(CommandError::from)
                    });
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::PlayerEvening {
                request_id,
                act,
                position_m,
                spatial_seq,
            } => {
                let player = self.config.player_id.clone();
                let result = self
                    .world
                    .update_positions(
                        spatial_seq,
                        &[SpatialActorUpdate::new(player, position_m, None)],
                    )
                    .map_err(CommandError::from)
                    .and_then(|_| {
                        let moment = self.evening_moment(now);
                        let moment = moment
                            .ok_or_else(|| crate::evening::refusal("there is no clock here"))
                            .map_err(CommandError::from)?;
                        crate::evening::act(&mut self.world, &moment, act)
                            .map_err(CommandError::from)
                    });
                self.finish_player_action(now, &request_id, result, out);
            }

            EngineCommand::DebugEvening(words) => {
                let said = match self.evening_moment(now) {
                    Some(moment) => {
                        crate::evening::stage(&mut self.world, &mut self.round, &moment, &words)
                    }
                    None => Err("there is no clock here".into()),
                };
                let line = match said {
                    Ok(line) => format!("[evening] staged: {line}"),
                    Err(why) => format!("[evening] not staged: {why}"),
                };
                out.push(EngineMessage::Diagnostic(line));
            }

            EngineCommand::PlayerSleep {
                request_id,
                until,
                position_m,
                spatial_seq,
            } => {
                let player = self.config.player_id.clone();
                let result = self
                    .world
                    .update_positions(
                        spatial_seq,
                        &[SpatialActorUpdate::new(player.clone(), position_m, None)],
                    )
                    .map_err(CommandError::from)
                    .and_then(|_| {
                        crate::sleep::may_sleep(&self.world, &player).map_err(CommandError::from)
                    })
                    .map(|()| format!("asleep until {}", until.label()));
                let sleeps = result.is_ok();
                self.finish_player_action(now, &request_id, result, out);
                if sleeps {
                    self.fall_asleep(now, until, out);
                }
            }
            EngineCommand::PlayerWake => {
                if self.asleep.is_some() {
                    self.world.rouse = Some(crate::sleep::Waking::Themselves);
                }
            }

            EngineCommand::DebugSeize { officer, target } => {
                self.debug_seize(now, &officer, target.as_deref(), out)
            }

            EngineCommand::PlayerShadow(shadow) => self.round.observe_shadow(now, shadow),

            EngineCommand::PlayerMap { held } => {
                crate::city_map::hold(&mut self.world, now, held);
            }

            EngineCommand::PlayerMapFinger(Some((x, z))) => {
                crate::city_map::lay_finger(&mut self.world, now, x, z);
            }

            EngineCommand::PlayerMapFinger(None) => {
                crate::city_map::lift_finger(&mut self.world, now);
            }

            EngineCommand::PlayerMapOver(at) => crate::city_map::finger_over(&mut self.world, at),

            EngineCommand::PlayerLantern(act) => crate::player_lantern::act(&mut self.world, act),

            EngineCommand::PlayerSight { actor_id, sighting } => {
                if let Some(line) = crate::things::sighted(&mut self.world, &actor_id, sighting) {
                    out.push(EngineMessage::Diagnostic(line));
                }
            }

            EngineCommand::DebugCommit { target } => self.debug_commit(now, target.as_deref(), out),

            EngineCommand::DebugRoom(what) => {
                let line = match crate::tenancy::stage(&mut self.world, what) {
                    Ok(line) => format!("[lodging] staged: {line}"),
                    Err(error) => format!("[lodging] not staged: {}", error.message),
                };
                out.push(EngineMessage::Diagnostic(line));
            }

            // Continuity-preserving (see `WorldClock::with_scale`): time speeds
            // up without jumping. The next poll's `Clock` message carries the new
            // scale to the HUD.
            EngineCommand::CycleTimeScale => {
                self.clock = self.clock.cycle_scale(now);
                out.push(EngineMessage::Diagnostic(format!(
                    "[clock] debug time scale ×{}",
                    self.clock.scale()
                )));
            }

            EngineCommand::SetWeatherOverride { kind, intensity } => {
                let game_days = self.clock.game_days(now);
                self.weather.set_override(kind, intensity, game_days);
                self.update_weather(now, false, out);
            }

            EngineCommand::ClearWeatherOverride => {
                let game_days = self.clock.game_days(now);
                self.weather.clear_override(game_days);
                self.update_weather(now, false, out);
            }

            // Fire-and-forget, and idempotent by contract (D26): duplicates and
            // ids whose failsafe already expired are legitimately unknown.
            EngineCommand::SpeechPresented { event_id } => self.floor.release(now, &event_id),

            EngineCommand::SetTtsBackend {
                request_id,
                backend,
            } => self.set_tts_backend(&request_id, backend, out),

            EngineCommand::LlmCompletion(completion) => completions.push(completion),

            EngineCommand::BackendStatus(status) => out.push(EngineMessage::Status(status)),

            EngineCommand::Tts(outcome) => {
                self.speech_router
                    .on_tts(now, outcome, &mut speech_context!(self), out)
            }

            EngineCommand::Transcription(outcome) => {
                self.speech_router
                    .on_transcription(now, outcome, &mut speech_context!(self), out)
            }

            EngineCommand::PlayerRecording {
                request_id,
                wav_basename,
                stt_backend,
                position_m,
                spatial_seq,
            } => self.speech_router.on_recording(
                now,
                &request_id,
                &wav_basename,
                stt_backend,
                position_m,
                spatial_seq,
                &mut speech_context!(self),
                out,
            ),

            EngineCommand::PlayerAudioBegin {
                wav_basename,
                sample_rate,
            } => self.speech_router.on_audio_begin(
                now,
                &wav_basename,
                sample_rate,
                &mut speech_context!(self),
                out,
            ),

            EngineCommand::PlayerAudioChunk {
                wav_basename,
                seq,
                samples,
            } => self.speech_router.on_audio_chunk(
                now,
                &wav_basename,
                seq,
                &samples,
                &mut speech_context!(self),
                out,
            ),

            EngineCommand::PlayerAudioEnd {
                wav_basename,
                chunk_count,
                silent,
            } => self.speech_router.on_audio_end(
                now,
                &wav_basename,
                chunk_count,
                silent,
                &mut speech_context!(self),
                out,
            ),

            EngineCommand::PlayerAudioAbort { wav_basename } => self
                .speech_router
                .on_audio_abort(&wav_basename, &mut speech_context!(self)),
        }
    }

    /// `_handle_spatial_update` (`server.py:907-946`). Fire-and-forget: a bad
    /// update is a bug in the sender, not something the player can act on.
    fn spatial_update(
        &mut self,
        spatial_seq: i64,
        updates: &[SpatialActorUpdate],
        out: &mut Vec<EngineMessage>,
    ) {
        if updates.is_empty() {
            out.push(EngineMessage::Diagnostic(
                "[smart actors] invalid spatial_update: updates must be non-empty".to_string(),
            ));
            return;
        }
        // Only the player moves. NPC positions are static world state; a client
        // that tries to move one is confused, and letting it would silently
        // rewrite the cast's geometry (`server.py:924-929`).
        if let Some(other) = updates
            .iter()
            .find(|update| update.actor_id != self.config.player_id)
        {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid spatial_update: spatial updates may only move the player, not '{}'",
                other.actor_id
            )));
            return;
        }
        if let Err(error) = self.world.update_positions(spatial_seq, updates) {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid spatial_update: {error}"
            )));
        }
    }

    /// `_handle_player_action` (`server.py:987-1025`), including the ordering
    /// that matters: on failure the events and the snapshot go out **first**,
    /// because the position update that came with the command may well have
    /// succeeded.
    fn player_action(
        &mut self,
        now: f64,
        request_id: &str,
        verb: &str,
        args: Value,
        position: Option<(i64, Vec3)>,
        out: &mut Vec<EngineMessage>,
    ) {
        let result = self.apply_player_action(verb, &args, position);
        self.finish_player_action(now, request_id, result, out);
    }

    fn apply_player_action(
        &mut self,
        verb: &str,
        args: &Value,
        position: Option<(i64, Vec3)>,
    ) -> Result<String, CommandError> {
        if let Some((spatial_seq, position_m)) = position {
            self.world.update_positions(
                spatial_seq,
                &[SpatialActorUpdate::new(
                    self.config.player_id.clone(),
                    position_m,
                    None,
                )],
            )?;
        }
        let player_id = self.config.player_id.clone();
        Ok(apply_action(&mut self.world, &player_id, verb, args)?)
    }

    fn finish_player_action(
        &mut self,
        now: f64,
        request_id: &str,
        result: Result<String, CommandError>,
        out: &mut Vec<EngineMessage>,
    ) {
        match result {
            Ok(line) => {
                self.transcript.push(line.clone());
                self.flush(now, out);
                out.push(EngineMessage::CommandResult {
                    request_id: request_id.to_string(),
                    success: true,
                    error_code: None,
                    message: truncate_chars(&line, MAX_COMMAND_REPLY_CHARS),
                });
            }
            Err(error) => {
                self.flush(now, out);
                out.push(command_failure(request_id, error.code, &error.message));
            }
        }
    }

    /// The player answering an offer (`accept_offered_item` / `decline_offer`),
    /// plus the offerer's wake-up. The apply puts the percept in the offerer's
    /// inbox, but the plain `player_action` path schedules nobody: a silent
    /// accept-and-walk under the stage gate leaves the offerer off stage
    /// carrying an unread acceptance, and they never think again until the
    /// player wanders back (law_and_order.md, problem 3). So the offerer gets
    /// the same priority handoff an addressed `say` and a `go_to` arrival grant
    /// — the lane is deliberately ungated by proximity. Not immediate: the
    /// inter-turn delay and the floor still govern when, only selection changes.
    #[allow(clippy::too_many_arguments)]
    fn player_offer_reply(
        &mut self,
        now: f64,
        request_id: &str,
        verb: &str,
        item_id: &ItemId,
        position_m: Vec3,
        spatial_seq: i64,
        out: &mut Vec<EngineMessage>,
    ) {
        // Resolved before the apply: a successful accept removes the offer.
        let offerer_id = self
            .world
            .offers
            .get(item_id)
            .map(|offer| offer.giver_id.clone());
        let result = self.apply_player_action(
            verb,
            &json!({"item_id": item_id.as_str()}),
            Some((spatial_seq, position_m)),
        );
        if result.is_ok()
            && let Some(offerer_id) = &offerer_id
        {
            self.scheduler
                .prioritize(&self.world, offerer_id, false, now);
        }
        self.finish_player_action(now, request_id, result, out);
    }

    /// `_handle_debug_player_say` (`server.py:1027-1064`) — fake mode only, full
    /// sim validation, and the addressee gets the next *selection* slot (not an
    /// immediate turn: the inter-turn delay and the floor still govern when).
    #[allow(clippy::too_many_arguments)]
    fn debug_player_say(
        &mut self,
        now: f64,
        request_id: &str,
        text: &str,
        target_id: Option<ActorId>,
        position_m: Vec3,
        spatial_seq: i64,
        out: &mut Vec<EngineMessage>,
    ) {
        if !self.config.fake_mode {
            out.push(command_failure(
                request_id,
                CommandErrorCode::Forbidden,
                "debug_player_say is available only in fake mode",
            ));
            return;
        }
        let args = json!({
            "text": text,
            "target": target_id.as_ref().map(ActorId::as_str),
        });
        let result = self.apply_player_action("say", &args, Some((spatial_seq, position_m)));
        if result.is_ok()
            && let Some(target_id) = &target_id
        {
            self.scheduler
                .prioritize(&self.world, target_id, false, now);
        }
        self.finish_player_action(now, request_id, result, out);
    }

    /// The typed-chat `say` (the Enter box), available in every mode. From the
    /// applied `say` onward this is the transcription path
    /// (`speech_router::resolve_transcription`): full sim validation, and being
    /// heard is followed by the earliest possible reaction, chosen using the
    /// same captured attention policy as the microphone path.
    fn player_say(
        &mut self,
        now: f64,
        request_id: &str,
        text: &str,
        position_m: Vec3,
        spatial_seq: i64,
        out: &mut Vec<EngineMessage>,
    ) {
        let result = (|| -> Result<String, CommandError> {
            let player_id = self.config.player_id.clone();
            self.world.update_positions(
                spatial_seq,
                &[SpatialActorUpdate::new(player_id.clone(), position_m, None)],
            )?;
            let at = self.world.characters[&player_id].position_m();
            let captured = self.conversation.capture(now, &self.world);
            let (line, selection) = crate::conversation::speak(
                now,
                &mut self.world,
                &mut self.scheduler,
                &mut self.conversation,
                &player_id,
                &captured,
                at,
                text,
                &self.env.strings().conversation,
            )?;
            out.push(EngineMessage::Diagnostic(format!(
                "[conversation] request={request_id} addressee={} evidence={} captured_at={:.3}",
                selection.addressee.as_ref().map_or("none", ActorId::as_str),
                selection.evidence.as_str(),
                captured.captured_at
            )));
            Ok(line)
        })();
        self.finish_player_action(now, request_id, result, out);
    }

    /// `_handle_player_sound` (`server.py:1066-1092`) — the F key.
    fn player_sound(&mut self, now: f64, sound_id: &str, out: &mut Vec<EngineMessage>) {
        let sound = self
            .world
            .sound_catalog
            .get(sound_id)
            .filter(|sound| sound.actor_emittable)
            .cloned();
        let Some(sound) = sound else {
            // No request_id, so nothing to fail: Python raised a ProtocolError
            // that surfaced only as a stderr line plus a `protocol degraded`
            // status. The status subsystem dies with the wire; the line stays.
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid player_sound: there is no player-emittable sound '{sound_id}'"
            )));
            return;
        };
        if !self.world.sounds_enabled {
            return;
        }
        // Dropped silently, not queued: percepts are prompt tokens, and holding
        // F must not become a denial-of-service on the LLM bill.
        if now - self.last_player_sound_at < self.config.sound_cooldown_seconds {
            return;
        }
        self.last_player_sound_at = now;
        let player_id = self.config.player_id.clone();
        let line = emit_sound(&mut self.world, Some(&player_id), &sound, None);
        self.transcript.push(line);
        self.flush(now, out);
    }

    /// `_handle_debug_sound` (`server.py:1094-1112`) — the drive-mode town bell,
    /// and since `features/rats.md` M2 the boil as well: one funnel for both
    /// [`EngineCommand::DebugSound`] and [`EngineCommand::WorldSound`], which
    /// differ only in the name the caller uses and the one a bad id is
    /// diagnosed under. Any catalog row, no cooldown, no actor: world sounds
    /// are never attributed.
    fn world_sound(
        &mut self,
        now: f64,
        verb: &str,
        sound_id: &str,
        position_m: Vec3,
        out: &mut Vec<EngineMessage>,
    ) {
        let Some(sound) = self.world.sound_catalog.get(sound_id).cloned() else {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid {verb}: there is no sound '{sound_id}'"
            )));
            return;
        };
        if !self.world.sounds_enabled {
            return;
        }
        let line = emit_sound(&mut self.world, None, &sound, Some(position_m));
        self.transcript.push(line);
        self.flush(now, out);
    }

    /// Debug carriage write (`features/npc_bodies.md` §8): set a body status on
    /// the named character. The single sim entry point the `cathedral-headless
    /// --status` flag and the drive-mode `status` action share. It bumps the
    /// world revision (via [`World::debug_set_status`]) so the flushed snapshot
    /// carries the new value; a name that matches nobody is a diagnostic.
    fn debug_set_status(
        &mut self,
        now: f64,
        who: &str,
        kind: StatusKind,
        value: f64,
        out: &mut Vec<EngineMessage>,
    ) {
        if self.world.debug_set_status(who, kind, value) {
            self.flush(now, out);
        } else {
            // A poke at nobody is a logged Diagnostic (host: `logs.jsonl` source
            // `engine` + stderr; headless: stderr), never a fault — a typo must
            // not abort a drive script or a headless run.
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid debug_status: no character with the name or id '{who}'"
            )));
        }
    }

    /// Back-date a restitution notice against somebody so the ward's chalking
    /// beat has something to find (`features/implemented/chalking_the_walls.md` M1).
    fn debug_owe(&mut self, now: f64, who: &str, out: &mut Vec<EngineMessage>) {
        let Some(id) = self.world.resolve_debug_handle(who) else {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid debug_owe: no character with the name or id '{who}'"
            )));
            return;
        };
        let name = self
            .world
            .characters
            .get(&id)
            .map_or_else(|| id.to_string(), |character| character.name().to_string());
        // Back-dated past the age gate, so the very next beat chalks the door
        // rather than making a scripted run wait out two game days.
        let raised = self.clock.game_days(now) - crate::notices::CROSS_AFTER_GAME_DAYS - 0.5;
        self.world.notices.raise(
            format!("{name}"),
            "owes for goods taken and has not paid".into(),
            None,
            None,
            Some(raised),
            id.clone(),
            Some(id.clone()),
            None,
            None,
        );
        out.push(EngineMessage::Diagnostic(format!(
            "[smart actors] {name} owes and has not paid; the ward will chalk their door"
        )));
    }

    /// Resolve a drive-mode anchor handle: a person's name or id names their
    /// household door, anything else names a registered place.
    fn resolve_mark_anchor(&self, handle: &str) -> Option<crate::marks::MarkAnchor> {
        if let Some(id) = self.world.resolve_debug_handle(handle)
            && self.world.places.home_of(&id).is_some()
        {
            return Some(crate::marks::MarkAnchor::Household(id));
        }
        self.world
            .places
            .named(handle)
            .map(|entry| crate::marks::MarkAnchor::Place(entry.name.clone()))
    }

    /// CATHEDRAL_DRIVE `chalk <kind> -> <anchor>`.
    fn debug_chalk(&mut self, now: f64, kind: &str, handle: &str, out: &mut Vec<EngineMessage>) {
        let Some(kind) = crate::marks::MarkKind::parse(kind) else {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid chalk: there is no mark kind '{kind}'"
            )));
            return;
        };
        let Some(anchor) = self.resolve_mark_anchor(handle) else {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid chalk: nothing called '{handle}' has a door or is a \
                 registered place"
            )));
            return;
        };
        // Authored as the *player's* hand, because the forged cross is the case
        // worth eyeballing — and because no reader may branch on it anyway.
        let author = Some(self.config.player_id.clone());
        let game_days = self.clock.game_days(now);
        match crate::marks::draw_or_refresh(&mut self.world, kind, anchor, author, game_days) {
            Some(drawn) => {
                let label = self
                    .world
                    .marks
                    .get(drawn.id)
                    .map(|mark| self.world.mark_catalog.label_for(mark))
                    .unwrap_or_else(|| kind.to_string());
                out.push(EngineMessage::Diagnostic(format!(
                    "[smart actors] the player chalks {label} on {handle} (mark {})",
                    drawn.id
                )));
                self.flush(now, out);
            }
            None => out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid chalk: a {kind} does not belong on '{handle}'"
            ))),
        }
    }

    /// CATHEDRAL_DRIVE `scrub <anchor>` — the nearest live mark there.
    fn debug_scrub(&mut self, now: f64, handle: &str, out: &mut Vec<EngineMessage>) {
        let Some(anchor) = self.resolve_mark_anchor(handle) else {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid scrub: nothing called '{handle}' has a door or is a \
                 registered place"
            )));
            return;
        };
        let found = self
            .world
            .marks
            .iter()
            .find(|(_, mark)| mark.anchor == anchor)
            .map(|(id, mark)| (id, self.world.mark_catalog.label_for(mark)));
        match found {
            Some((id, label)) => {
                crate::marks::scrub(&mut self.world, id);
                out.push(EngineMessage::Diagnostic(format!(
                    "[smart actors] the player scrubs {label} off {handle} (mark {id})"
                )));
                self.flush(now, out);
            }
            None => out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid scrub: there is no chalk on '{handle}'"
            ))),
        }
    }

    /// The drive-mode arrest (`law_and_order.md` M4). Resolves both handles the
    /// way `debug_set_status` does — name first, then id — and then does exactly
    /// what the verb does, minus the four preconditions the verb exists to
    /// enforce. A poke at nobody is a logged `Diagnostic`, never a fault: a typo
    /// must not abort a drive script.
    fn debug_seize(
        &mut self,
        now: f64,
        officer: &str,
        target: Option<&str>,
        out: &mut Vec<EngineMessage>,
    ) {
        let Some(officer_id) = self.world.resolve_debug_handle(officer) else {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid debug_seize: no character with the name or id '{officer}'"
            )));
            return;
        };
        let target_id = match target {
            Some(target) => match self.world.resolve_debug_handle(target) {
                Some(id) => id,
                None => {
                    out.push(EngineMessage::Diagnostic(format!(
                        "[smart actors] invalid debug_seize: no character with the name or id '{target}'"
                    )));
                    return;
                }
            },
            None => self.config.player_id.clone(),
        };
        // Put the officer at arm's reach first. Not a convenience: the verb
        // requires four metres precisely *because* an officer has to close on
        // foot, and `tick_custody` frees anyone whose escort is more than
        // `OFFER_LAPSE_RADIUS_M` away — so a poke that seized from across the
        // city would create a custody the very next poll dissolved, and show
        // nothing. Staging the approach is exactly what the stand-in is for.
        if let Some(at) = self
            .world
            .characters
            .get(&target_id)
            .map(|target| target.position_m())
        {
            let mut beside = Vec3::new(at.x + custody::CUSTODY_ESCORT_CONTACT_M, at.y, at.z);
            // Upstairs, beside them on the floor they stand on, not in the air
            // or through a wall; at worst on the node they stand at.
            if let Some(nav) = self.world.nav.as_deref()
                && let Some(node) = nav.on_layer(at)
            {
                beside = nav
                    .nearest_layer_point(
                        beside,
                        at,
                        custody::CUSTODY_LAYER_REACH_M,
                        nav.rooms().space_of(at),
                    )
                    .unwrap_or_else(|| nav.node_point(node));
            }
            if let Some(officer) = self.world.characters.get_mut(&officer_id) {
                officer.state.position_m = beside;
                officer.state.movement = None;
            }
        }
        match actions::take_into_charge(
            &mut self.world,
            &officer_id,
            &target_id,
            None,
            "a wrong nobody wrote down (drive-mode stand-in)",
        ) {
            Ok(line) => {
                // The verb path gets this from the ladder's own escort sweep a
                // tick later; the stand-in has the `Round` in hand, so the
                // officer's committed errands — a well queue place, a stall
                // visit, a claimed shelter — are dropped before the very next
                // pump can walk the delivery off the leash.
                self.round
                    .abandon_bodily_errands(&mut self.world, &officer_id);
                out.push(EngineMessage::Diagnostic(format!("[smart actors] {line}")));
                self.scheduler
                    .prioritize(&self.world, &officer_id, false, now);
                self.flush(now, out);
            }
            Err(error) => out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] debug_seize refused: {error}"
            ))),
        }
    }

    /// CATHEDRAL_DRIVE `commit` (`law_and_order.md` M5). The stand-in for an
    /// *arrival*, and it exists for the same reason `debug_seize` does: every
    /// judgement above `seize` is deliberately an LLM's, and the escort only
    /// commits on reaching a station, so a scripted run can otherwise never see
    /// the inside of the Stone House at all — not the booking, not the posted
    /// fee, not the bell, and not what walking out costs.
    ///
    /// It forces the gaol rather than whatever posting the seizure picked,
    /// because the gaol is the thing being looked at; everything after that is
    /// the same `Custody::commit` + [`Self::announce_commitment`] a real arrival
    /// runs, so what it stages is not a special case.
    fn debug_commit(&mut self, now: f64, target: Option<&str>, out: &mut Vec<EngineMessage>) {
        let target_id = match target {
            Some(target) => match self.world.resolve_debug_handle(target) {
                Some(id) => id,
                None => {
                    out.push(EngineMessage::Diagnostic(format!(
                        "[smart actors] invalid debug_commit: no character with the name or id '{target}'"
                    )));
                    return;
                }
            },
            None => self.config.player_id.clone(),
        };
        if self.world.custody.get(&target_id).is_none() {
            out.push(EngineMessage::Diagnostic(
                "[smart actors] debug_commit refused: nobody has them in charge - `seize` first"
                    .to_string(),
            ));
            return;
        }
        if self.world.custody.is_confined(&target_id) {
            // Refuse *before* rewriting the station and walking people around:
            // `Custody::commit` returns false for an already-committed record,
            // so without this a second `commit` would teleport the keeper, move
            // the station under them and then say nothing at all.
            out.push(EngineMessage::Diagnostic(
                "[smart actors] debug_commit refused: they are already committed".to_string(),
            ));
            return;
        }
        let Some(gaol) = custody::stone_house(&self.world.places) else {
            out.push(EngineMessage::Diagnostic(
                "[smart actors] debug_commit refused: there is no Stone House in the registry"
                    .to_string(),
            ));
            return;
        };
        // The keeper stands at the threshold — confinement here is a person, and
        // a station whose keeper is twenty metres off keeps nobody. A prisoner
        // who is not the player is walked in too, exactly as the escort would
        // have; the player's feet are never the sim's, so a drive script has to
        // `tp` them here itself, and one committed elsewhere is judged to have
        // walked out on the next poll — which is the mechanic working.
        let officer = self
            .world
            .custody
            .get(&target_id)
            .and_then(|record| record.officer.clone());
        for who in officer
            .iter()
            .chain((target_id != self.config.player_id).then_some(&target_id))
        {
            if let Some(character) = self.world.characters.get_mut(who) {
                character.state.position_m = gaol.point;
                character.state.movement = None;
                // The errand too, not just the path: `take_into_charge` lays the
                // officer their own walk to the station the seizure picked, and
                // `apply_intents` would re-lay it and march the keeper straight
                // back out of the room the poke just put them in.
                character.state.intent = None;
            }
        }
        if let Some(record) = self.world.custody.get_mut(&target_id) {
            record.station = gaol.clone();
        }
        if let Some(released) = self.world.custody.commit(&target_id, now) {
            self.announce_commitment(now, &target_id, &released);
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] {target_id} is committed to {}",
                gaol.name
            )));
            self.flush(now, out);
        }
    }

    /// Ring the offices whose bells fell in the span since the last check, and
    /// sound any strokes now due. Called once per poll, before commands, so the
    /// span tested here is stable no matter what the commands do to the scale.
    fn ring_offices(&mut self, now: f64, out: &mut Vec<EngineMessage>) {
        // Publish the resolved time onto the world before this poll's turns are
        // rendered, so `you_are.the_hour` reads the current office. A plain field
        // write: it must not bump `world_revision`. Cycling the scale preserves
        // `at(now)`, so a `CycleTimeScale` later this poll cannot change it.
        self.world.current_time = Some(self.clock.at(now));

        if self.config.ring_the_offices && self.world.sounds_enabled {
            let mut crossed = self.clock.offices_crossed(self.last_clock_now, now);
            // Bound the catch-up like `tick_movement` does: a huge `now` jump —
            // a resume from a long pause, or a hitch at a high debug scale —
            // crosses many offices at once, and ringing every skipped stroke in
            // one poll is a wall of bells nobody can count. Keep only the most
            // recent [`MAX_BELL_CATCHUP_OFFICES`] crossings, and drop the queued
            // backlog with the rest — those strokes belong to offices older
            // still than the ones being skipped.
            if crossed.len() > MAX_BELL_CATCHUP_OFFICES {
                crossed.drain(..crossed.len() - MAX_BELL_CATCHUP_OFFICES);
                self.bell_strokes.clear();
            }
            let mut queued_any = false;
            for (instant, office) in crossed {
                for stroke_at in stroke_times(office, instant) {
                    self.bell_strokes.push_back(stroke_at);
                    queued_any = true;
                }
            }
            // Adjacent offices' strokes interleave in time — High Wick's fourth
            // stroke (noon + 9 s) falls *after* the Waning's first (three game
            // hours later, only ~7.5 s away at 60 s/day) — and a single poll span
            // can cross more than one office at a high debug scale or a slow
            // frame. A plain per-office FIFO then strands one office's late
            // strokes ahead of another's already-due ones, so the front-only
            // drain below rings them delayed and clumped instead of on the
            // three-second beat. Keep the queue ordered by due time so the
            // earliest owed stroke is always at the front.
            if queued_any {
                self.bell_strokes
                    .make_contiguous()
                    .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            }
        }
        self.last_clock_now = now;

        // Sound every stroke now due. `offices_crossed` never returns a future
        // instant, so an office's first stroke rings the poll it is scheduled and
        // the rest ring their own later polls, three seconds apart. The queue is
        // due-time ordered, so the front is always the earliest owed stroke.
        while self.bell_strokes.front().is_some_and(|&due| due <= now) {
            self.bell_strokes.pop_front();
            // Who sleeps hears them as the host would have them: a stroke in
            // three seconds is no more than a hum in a night of ten.
            if self.asleep.is_none() {
                self.emit_bell(out);
            }
        }
    }

    /// Sample one weather answer before deterministic behaviour runs. The
    /// scalar is hot; only semantic transitions are logged, and neither path
    /// touches `world_revision` or actor inboxes.
    fn update_weather(
        &mut self,
        now: f64,
        include_crossed_lightning: bool,
        out: &mut Vec<EngineMessage>,
    ) {
        let game_days = self.clock.game_days(now);
        if include_crossed_lightning {
            let strikes = self
                .weather
                .lightning_crossed(self.last_weather_days, game_days);
            for strike in &strikes {
                self.round.note_lightning(&self.world, strike, now);
            }
            out.extend(strikes.into_iter().map(EngineMessage::Lightning));
        }
        let sample = self.weather.sample(game_days);
        if sample.semantic_revision != self.last_weather_sample.semantic_revision {
            let time = self.clock.at(now);
            let (hour, minute) = time.hour_minute();
            out.push(EngineMessage::Diagnostic(format!(
                "[weather] day {} {hour:02}:{minute:02} {} -> {}, wind {:.1} m/s {}, visibility {:.0} m",
                time.day,
                self.last_weather_sample.kind,
                sample.kind,
                sample.wind_speed_mps(),
                sample.wind_from_label(),
                sample.visibility_m,
            )));
        }
        self.world.current_weather = Some(sample);
        self.last_weather_sample = sample;
        self.last_weather_days = game_days;
        out.push(EngineMessage::Weather(sample));
    }

    /// Advance every mover by whole [`MOVEMENT_TICK_SECONDS`] slices up to `now`,
    /// then publish the ones that moved on the hot channel. A no-op with no nav.
    ///
    /// Fixed slices, not the poll's variable span, so a slow frame or a fast one
    /// never changes how far anyone walks; [`MAX_MOVEMENT_CATCHUP_SLICES`] bounds
    /// a resume-from-pause so a huge `now` jump snaps forward instead of spinning.
    /// Returns whether a slice was due.
    fn tick_movement(&mut self, now: f64, out: &mut Vec<EngineMessage>) -> bool {
        let Some(nav) = self.config.nav.clone() else {
            return false;
        };

        // Where the player stands, for the on-stage separation steering — the
        // same "near the player" the attention gate uses, so there is one
        // answer, not three (`features/implemented/movement/06_engineering.md` §4).
        let stage = self
            .world
            .characters
            .get(&self.config.player_id)
            .map(|player| player.position_m());

        let mut moved_ids: BTreeSet<ActorId> = BTreeSet::new();
        let carrier = crate::dogs::food_carrier(&self.world, &self.config.player_id);
        let mut dogs_moved = false;
        let mut slices = 0usize;
        while self.movement_now + MOVEMENT_TICK_SECONDS <= now
            && slices < MAX_MOVEMENT_CATCHUP_SLICES
        {
            for id in self.world.step_movement_with_round(
                MOVEMENT_TICK_SECONDS,
                &nav,
                stage,
                Some(&self.round),
            ) {
                moved_ids.insert(id);
            }
            self.round
                .pull_wagons(&self.world, stage, MOVEMENT_TICK_SECONDS);
            crate::evening::step(
                &mut self.world,
                &self.round,
                MOVEMENT_TICK_SECONDS,
                &mut moved_ids,
            );
            dogs_moved |= crate::dogs::step_with_carrier(
                &mut self.world.dogs,
                MOVEMENT_TICK_SECONDS,
                &nav,
                carrier,
            );
            self.movement_now += MOVEMENT_TICK_SECONDS;
            slices += 1;
        }
        // Overflowed the catch-up budget: drop the backlog and snap forward.
        if self.movement_now + MOVEMENT_TICK_SECONDS <= now {
            self.movement_now = now;
        }

        // The escorted walk after the movers, not with them: a led body has no
        // path of its own, it stands where the officer's shoulder is
        // (`law_and_order.md` M4b′). This is the whole of NPC custody's motion,
        // and it is why the cast arresting each other costs almost nothing.
        let escort = custody::follow_escorts(&mut self.world, now);
        for id in escort.moved {
            moved_ids.insert(id);
        }
        for (prisoner, released) in escort.committed {
            self.announce_commitment(now, &prisoner, &released);
        }

        // A final turn at the bread board must replace the last walking
        // bearing in the same hot sample, even if nobody takes another step.
        self.round
            .face_bread_line(&mut self.world, self.clock.at(now), &mut moved_ids);
        self.round.face_pillory(&mut self.world, &mut moved_ids);
        self.round.face_ox_lane(&mut self.world, &mut moved_ids);
        if slices > 0 {
            self.round.face_pies(
                &mut self.world,
                MOVEMENT_TICK_SECONDS * slices as f64,
                &mut moved_ids,
            );
            self.round.face_seated_work(
                &mut self.world,
                MOVEMENT_TICK_SECONDS * slices as f64,
                &mut moved_ids,
            );
            self.round.face_ox_room(
                &mut self.world,
                MOVEMENT_TICK_SECONDS * slices as f64,
                &mut moved_ids,
            );
            self.round.bear_loads(&self.world);
            let talks = self.conversation_partner(now).cloned();
            self.round.face_the_works(
                &mut self.world,
                talks.as_ref(),
                MOVEMENT_TICK_SECONDS * slices as f64,
                &mut moved_ids,
            );
            self.round.face_residents(
                &mut self.world,
                talks.as_ref(),
                MOVEMENT_TICK_SECONDS * slices as f64,
                &mut moved_ids,
            );
            let talk = self.kept_from_work(now).cloned().zip(stage);
            self.round.face_work(
                &mut self.world,
                talk,
                MOVEMENT_TICK_SECONDS * slices as f64,
                &mut moved_ids,
            );
        }
        self.round.face_shadow(&mut self.world, &mut moved_ids);
        let swaddles = if slices > 0 {
            self.round.face_procession(
                &mut self.world,
                self.clock.at(now),
                MOVEMENT_TICK_SECONDS * slices as f64,
                &mut moved_ids,
            );
            self.round
                .spare_shadow_motion(&mut self.world, self.clock.at(now), now, &mut moved_ids)
        } else {
            [None; 4]
        };

        // The dogs' own hot channel, before the human movers' early-out: a
        // city where only the dogs are abroad still animates.
        if !self.world.dogs.is_empty()
            && (dogs_moved || !self.dogs_published)
            && self.asleep.is_none()
        {
            self.dogs_published = true;
            out.push(EngineMessage::Dogs {
                dogs: self.world.dogs.iter().map(crate::dogs::Dog::view).collect(),
            });
        }

        // Nobody sees them walk while the player sleeps: where they have got
        // to is told once, when the player wakes.
        if moved_ids.is_empty() || self.asleep.is_some() {
            return slices > 0;
        }
        let moved = moved_ids
            .into_iter()
            .map(|actor_id| {
                let character = &self.world.characters[&actor_id];
                ActorMotion {
                    position_m: character.position_m(),
                    swaddle_lift: round::spare_shadow::mother_index(actor_id.as_str())
                        .and_then(|i| swaddles[i]),
                    facing_yaw: character.facing_yaw(),
                    speed: character.speed() as f32,
                    gait_phase: character
                        .state
                        .movement
                        .as_ref()
                        .map_or(0.0, |movement| movement.gait_phase)
                        as f32,
                    actor_id,
                }
            })
            .collect();
        out.push(EngineMessage::Movement { moved });
        slices > 0
    }

    /// The player has lain down and shuts their eyes: the clock goes at its
    /// own pace, whatever the T key had it at, and the Night Office may go on
    /// into the morning, for a night that takes seconds is too short for it.
    fn fall_asleep(&mut self, now: f64, office: Office, out: &mut Vec<EngineMessage>) {
        self.clock = self.clock.with_scale(now, 1.0);
        let time = self.clock.at(now);
        let sleep = crate::sleep::Sleep {
            since: time.game_days(),
            until: time.next_ringing(office),
            office,
        };
        self.world.rouse = None;
        crate::keepsakes::go_dark(&mut self.world);
        self.scheduler.rest(true);
        self.night
            .lie_in(WorldTime::at_office(sleep.until.floor() as i64, Office::HighWick).game_days());
        self.bell_strokes.clear();
        self.asleep = Some(sleep);
        out.push(EngineMessage::Asleep(sleep));
        out.push(EngineMessage::Diagnostic(format!(
            "[sleep] the player sleeps until {}, for {} at the most",
            office.label(),
            crate::sleep::slept_for(sleep.until - sleep.since)
        )));
    }

    /// Wake the player, if it is time, or if something in this poll roused
    /// them. The next poll tells the host everything anew.
    fn sleep_on(&mut self, now: f64, sleep: crate::sleep::Sleep, out: &mut Vec<EngineMessage>) {
        let time = self.clock.at(now).game_days();
        let roused = self.world.rouse.take();
        let by = if self.world.custody.holds(&self.config.player_id) {
            crate::sleep::Waking::Roused("the law is at your bed".into())
        } else if let Some(roused) = roused {
            roused
        } else if time >= sleep.until {
            crate::sleep::Waking::Bell(sleep.office)
        } else {
            return;
        };
        self.asleep = None;
        self.scheduler.rest(false);
        let slept = time - sleep.since;
        out.push(EngineMessage::Diagnostic(format!(
            "[sleep] the player wakes after {}: {by:?}",
            crate::sleep::slept_for(slept)
        )));
        out.push(EngineMessage::Woke { by, slept });
        self.next_round_tick_at = now;
        self.say_it_all_again();
    }

    /// Let the next poll tell the host everything, as the first one of a
    /// restored engine does.
    fn say_it_all_again(&mut self) {
        self.ready_emitted = false;
        self.last_snapshot_revision = 0;
        self.lamp_revision_sent = 0;
        self.dogs_published = false;
        self.last_law_standing = None;
        self.last_chalk_standing = None;
        self.last_ward_heat = None;
        self.last_journal = None;
        self.last_journal_receipts = 0;
        self.last_journal_at = f64::NEG_INFINITY;
        self.last_case = None;
        self.last_things = None;
        self.last_lodging = None;
        self.last_evening = Default::default();
        self.last_merels = None;
        self.last_city_map = Default::default();
        self.last_lantern = Default::default();
        self.world.player_lantern.tell_anew();
        self.last_room = Default::default();
    }

    /// Republish the clock for the host's sun and HUD — a handful of scalars,
    /// every poll, so the day reads smoothly and no world-revision is bumped.
    /// Emitted at the end of the poll so it reflects a `CycleTimeScale` applied
    /// this frame.
    fn publish_clock(&self, now: f64, out: &mut Vec<EngineMessage>) {
        let time = self.clock.at(now);
        out.push(EngineMessage::Clock {
            day: time.day,
            day_fraction: time.fraction,
            office: time.office,
            weekday: time.weekday,
            brightness: self.clock.brightness(now),
            scale: self.clock.scale(),
            seconds_per_day: self.clock.seconds_per_day(),
        });
    }

    /// Ring one stroke of the town bell — a sound *for the player only*, from the
    /// Lanthorn. It reaches the player's ears (its lone recipient) but no LLM
    /// inbox and nudges nobody: the office is a clock, not an event, so it queues
    /// nothing and costs no tokens (`features/implemented/movement/01_the_clock.md` §7).
    /// Deviations — the Ruin, the name-knell — stay real percepts, emitted the
    /// ordinary way.
    fn emit_bell(&mut self, out: &mut Vec<EngineMessage>) {
        let Some(sound) = self.world.sound_catalog.get(TOWN_BELL_SOUND_ID).cloned() else {
            return;
        };
        self.bell_seq += 1;
        out.push(EngineMessage::Sound {
            event_id: format!("bell-{}", self.bell_seq),
            sound_id: sound.sound_id.clone(),
            sound_class: sound.sound_class.clone(),
            // A world sound is never attributed to anyone.
            actor_id: None,
            // The Lanthorn, near the heart of the city.
            position_m: Vec3::new(0.0, 20.0, -10.0),
            audible_distance: sound.audible_distance,
            // The player alone: the host plays the sound for him, and no
            // character is given a percept or handed a turn.
            recipient_ids: vec![self.config.player_id.clone()],
            witness_ids: Vec::new(),
            // No toast; the persistent HUD readout already shows the office.
            text_for_player: None,
        });
    }

    /// `_handle_set_tts_backend` (`server.py:874-905`).
    ///
    /// The `invalid_tts_backend` branch is unreachable here: the backend arrives
    /// as a [`TtsBackendKind`], so a bogus string is rejected by the host that
    /// decodes it. The strictness survives; only its home moved.
    fn set_tts_backend(
        &mut self,
        request_id: &str,
        backend: TtsBackendKind,
        out: &mut Vec<EngineMessage>,
    ) {
        if backend != TtsBackendKind::Off && !self.tts.available(backend) {
            // State unchanged — a failed selection must not silence the cast.
            out.push(command_failure(
                request_id,
                CommandErrorCode::TtsUnavailable,
                &format!("{} NPC voice backend is unavailable", backend.as_str()),
            ));
            return;
        }
        self.tts_selected = backend;
        self.capabilities.tts_selected = backend;
        self.world.voice_directions = takes_directions(&self.config, backend);
        if backend == TtsBackendKind::Local {
            // Pay the model-load cost now, not inside the first line.
            self.tts.warm(TtsBackendKind::Local);
        }
        out.push(EngineMessage::CommandResult {
            request_id: request_id.to_string(),
            success: true,
            error_code: None,
            message: format!("NPC voice backend set to {}", backend.as_str()),
        });
        out.push(EngineMessage::Status(StatusEvent {
            subsystem: Subsystem::Tts,
            state: STATE_SELECTED.to_string(),
            actor_id: None,
            message: Some(backend.as_str().to_string()),
            backend: Some(backend.as_str().to_string()),
        }));
    }

    // ------------------------------------------------------------- fan-out

    /// `_flush_domain_events` (`server.py:2114-2164`) + `_send_snapshot_if_changed`.
    /// Stamp a looping gesture's 60 s deadline on its first sighting — the
    /// action layer has no clock, exactly like a `TravelIntent`'s deadline
    /// (`character.rs`) — and clear any that has run out. The other end of the
    /// rule ("until the actor's next non-`wait` action") is enforced in
    /// `actions.rs`; a loop cleared here bumps the public revision so the next
    /// snapshot drops it and the host stops the dance.
    fn expire_gestures(&mut self, now: f64) {
        let mut cleared = false;
        for character in self.world.characters.values_mut() {
            let Some(active) = character.state.active_gesture.as_mut() else {
                continue;
            };
            match active.deadline {
                None => active.deadline = Some(now + gesture::DANCE_MAX_SECONDS),
                Some(deadline) if now >= deadline => {
                    character.state.active_gesture = None;
                    cleared = true;
                }
                Some(_) => {}
            }
        }
        if cleared {
            self.world.touch_public_state();
        }
    }

    /// The poop clock (`features/extra_pockets.md` M3), ticked beside the
    /// gesture deadlines and for the same reason: `actions.rs` has no clock, so
    /// a queued meal can only *land* here. Two passes, for everyone — the round
    /// enrols a fraction of the cast, and the player is not enrolled at all:
    ///
    /// 1. **Formation.** Every gut entry whose game-day stamp has lapsed
    ///    becomes one held stack-unit riding the butt slot. A full slot
    ///    displaces one of its occupants (deterministically chosen — no RNG);
    ///    what forms beside a stool stains, and so does whatever was already
    ///    there.
    /// 2. **Urgency.** While a stool rides a pocket the `urgency` carriage
    ///    status ramps over [`crate::URGENCY_RAMP_GAME_DAYS`], quantized to
    ///    sixteenths so a smooth ramp does not republish the snapshot every
    ///    poll. `expel` clears both the stool and the status. A debug-forced
    ///    `urgency` ([`crate::character::CharacterState::debug_urgency`])
    ///    outranks the ramp until it is given back with a `0`.
    fn digest(&mut self, now: f64) {
        let game_days = self.clock.game_days(now);
        // Only the handful of people either pass could possibly touch, not the
        // whole cast. This runs on *every* poll, and an `ActorId` is a `String`,
        // so collecting all 519 keys cost 519 allocations a frame for a pass
        // whose clock moves in game days. The predicate is the exact union of
        // the two passes' own early-outs: an empty gut and no pocket is
        // `form_gut_contents`' first `return false`, and `ramp_urgency` on
        // somebody with nothing in a pocket, no debug override, no ramp anchor
        // and no `urgency` key already set writes nothing and returns false.
        // Skipping those is therefore indistinguishable from running them, and
        // the survivors keep `characters`' id order, which fixes who acts first.
        let actor_ids: Vec<ActorId> = self
            .world
            .characters
            .iter()
            .filter(|(_, character)| {
                !character.state.gut.is_empty()
                    || !character.state.pockets.is_empty()
                    || character.state.debug_urgency.is_some()
                    || character.state.urgency_since_game_days.is_some()
                    || character.state.statuses.contains_key(&StatusKind::Urgency)
            })
            .map(|(actor_id, _)| actor_id.clone())
            .collect();
        let mut changed = false;
        for actor_id in &actor_ids {
            changed |= self.form_gut_contents(actor_id, game_days);
            changed |= self.ramp_urgency(actor_id, game_days);
        }
        if changed {
            self.world.touch_public_state();
        }
    }

    /// Pass one: land everything the gut has finished with. Returns whether the
    /// public snapshot changed.
    fn form_gut_contents(&mut self, actor_id: &ActorId, game_days: f64) -> bool {
        let Some(actor) = self.world.characters.get_mut(actor_id) else {
            return false;
        };
        if actor.state.gut.is_empty() {
            return false;
        }
        let (due, pending): (Vec<GutEntry>, Vec<GutEntry>) = std::mem::take(&mut actor.state.gut)
            .into_iter()
            .partition(|entry| entry.due_game_days <= game_days);
        actor.state.gut = pending;
        if due.is_empty() {
            return false;
        }

        for entry in due {
            // A full slot loses one of its occupants — it simply stops being
            // hidden, the item itself is untouched (the resolved open question:
            // "one of those two will be dropped").
            let occupied = self.world.characters[actor_id].pocketed_in_slot(BodySlot::Butt);
            if occupied >= crate::POCKET_SLOT_CAPACITY {
                let roll = crate::world::hash01(
                    "gut_displace",
                    actor_id,
                    self.world.event_sequence.unsigned_abs(),
                );
                let nth = ((roll * occupied as f64) as usize).min(occupied.saturating_sub(1));
                let pockets = &mut self
                    .world
                    .characters
                    .get_mut(actor_id)
                    .expect("checked above")
                    .state
                    .pockets;
                let displaced = pockets
                    .iter()
                    .enumerate()
                    .filter(|(_, unit)| unit.slot == BodySlot::Butt)
                    .map(|(index, _)| index)
                    .nth(nth)
                    .map(|index| pockets.remove(index));
                // A displaced *stool* is not carried in the hands afterwards —
                // it falls where the owner stands, exactly as `expel` leaves it
                // (the world has no ground items). Anything else was in `holds`
                // all along and simply stops being hidden.
                if let Some(unit) = displaced
                    && self
                        .world
                        .items
                        .get(&unit.item_id)
                        .is_some_and(|item| item.kind.as_str() == POOP_KIND)
                {
                    let _ = self.world.consume_item_quantity(actor_id, &unit.item_id, 1);
                }
            }

            // A stool is never stamped; anything else comes back the way the
            // journey left it.
            let mut metadata = entry.metadata.clone();
            if entry.kind.as_str() != POOP_KIND {
                metadata.insert(
                    CONDITION_METADATA_KEY.to_string(),
                    CONDITION_POOPSTAINED.to_string(),
                );
            }
            let item_id = match entry.item_id {
                // A unit that does not stack comes back as itself, so the
                // same key opens the same lock — unless its id has been given
                // to something else meanwhile, when it is fresh stock.
                Some(item_id) if !self.world.items.contains_key(&item_id) => {
                    self.world.items.insert(
                        item_id.clone(),
                        Item {
                            id: item_id.clone(),
                            kind: entry.kind.clone(),
                            quantity: 1,
                            metadata,
                        },
                    );
                    self.world
                        .characters
                        .get_mut(actor_id)
                        .expect("checked above")
                        .state
                        .holds
                        .push(item_id.clone());
                    item_id
                }
                _ => {
                    let stock = StockSpec {
                        kind: entry.kind.clone(),
                        metadata,
                        quantity: 1,
                    };
                    let key = format!("digest:{actor_id}:{}", self.world.event_sequence);
                    let Ok(item_id) = self.world.add_stock(actor_id, &stock, &key) else {
                        continue;
                    };
                    item_id
                }
            };
            self.world
                .characters
                .get_mut(actor_id)
                .expect("checked above")
                .state
                .pockets
                .push(PocketedUnit {
                    slot: BodySlot::Butt,
                    item_id: item_id.clone(),
                });
            self.stain_lower_slot(actor_id);

            let formed = self.world.items[&item_id].clone();
            let line = if entry.kind.as_str() == POOP_KIND {
                "system: your gut has done its work - something rides in your breeches; expel it in a fitting place.".to_string()
            } else {
                format!(
                    "system: the {} you swallowed has come through - it rides in your breeches.",
                    self.world.item_catalog.display_name(&formed)
                )
            };
            let position = self.world.characters[actor_id].position_m();
            if let Some(actor) = self.world.characters.get_mut(actor_id) {
                actor.notify_percept(line);
            }
            self.world.emit(DomainEvent::world_event(
                "digest",
                actor_id.clone(),
                None,
                Some(item_id),
                1,
                position,
                Vec::new(),
            ));
        }
        self.world.assert_carried(&[actor_id]);
        true
    }

    /// Everything sharing a lower slot with a stool is stained (M2's metadata
    /// economy). A pocketed unit is committed, so each one leaves its slot for
    /// exactly as long as the restamp takes.
    fn stain_lower_slot(&mut self, actor_id: &ActorId) {
        let carries_a_stool = self.world.characters[actor_id]
            .pockets()
            .iter()
            .any(|unit| {
                unit.slot == BodySlot::Butt
                    && self
                        .world
                        .items
                        .get(&unit.item_id)
                        .is_some_and(|item| item.kind.as_str() == POOP_KIND)
            });
        if !carries_a_stool {
            return;
        }
        for _ in 0..crate::POCKET_SLOT_CAPACITY {
            let target = self.world.characters[actor_id]
                .pockets()
                .iter()
                .position(|unit| {
                    unit.slot == BodySlot::Butt
                        && self.world.items.get(&unit.item_id).is_some_and(|item| {
                            item.kind.as_str() != POOP_KIND
                                && item
                                    .metadata
                                    .get(CONDITION_METADATA_KEY)
                                    .map(String::as_str)
                                    != Some(CONDITION_POOPSTAINED)
                        })
                });
            let Some(index) = target else {
                return;
            };
            let unit = self
                .world
                .characters
                .get_mut(actor_id)
                .expect("the actor is in the world")
                .state
                .pockets
                .remove(index);
            let key = format!("digest_stain:{actor_id}:{}", self.world.event_sequence);
            let stained = self.world.restamp_metadata(
                actor_id,
                &unit.item_id,
                1,
                CONDITION_METADATA_KEY,
                CONDITION_POOPSTAINED,
                &key,
            );
            // A restamp that cannot happen puts the unit back untouched, and
            // stops — retrying it on the next poll would only spin.
            let failed = stained.is_err();
            let item_id = stained.unwrap_or_else(|_| unit.item_id.clone());
            self.world
                .characters
                .get_mut(actor_id)
                .expect("the actor is in the world")
                .state
                .pockets
                .push(PocketedUnit {
                    slot: unit.slot,
                    item_id,
                });
            if failed {
                return;
            }
        }
    }

    /// Pass two: the pressure. Returns whether the public snapshot changed.
    fn ramp_urgency(&mut self, actor_id: &ActorId, game_days: f64) -> bool {
        let carries_a_stool = self.world.characters[actor_id]
            .pockets()
            .iter()
            .any(|unit| {
                self.world
                    .items
                    .get(&unit.item_id)
                    .is_some_and(|item| item.kind.as_str() == POOP_KIND)
            });
        let Some(actor) = self.world.characters.get_mut(actor_id) else {
            return false;
        };
        if !carries_a_stool {
            actor.state.urgency_since_game_days = None;
        }
        // The clock's own reading first, whether or not it is what gets
        // published: the ramp's anchor keeps being stamped (and cleared) under
        // a debug override, so lifting one hands the key back mid-ramp instead
        // of restarting the two hours.
        let ramped = carries_a_stool.then(|| {
            let since = *actor.state.urgency_since_game_days.get_or_insert(game_days);
            let urgency = ((game_days - since) / crate::URGENCY_RAMP_GAME_DAYS).clamp(0.0, 1.0);
            // Sixteenths: the carriage cannot show more, and every change here
            // republishes the whole snapshot.
            (urgency * 16.0).round() / 16.0
        });
        // A forced `urgency` outranks it (`npc_bodies.md` §8). This pass owns
        // the whole key — it rewrites it for a stool-carrier and removes it
        // from everyone else — so without this the debug poke was deleted in
        // the very poll that wrote it, and the clenched walk a developer asked
        // to eyeball never rendered.
        match actor.state.debug_urgency.or(ramped) {
            Some(urgency) => {
                if actor.state.statuses.get(&StatusKind::Urgency).copied() == Some(urgency) {
                    return false;
                }
                actor.state.statuses.insert(StatusKind::Urgency, urgency);
                true
            }
            None => actor.state.statuses.remove(&StatusKind::Urgency).is_some(),
        }
    }

    fn flush(&mut self, now: f64, out: &mut Vec<EngineMessage>) {
        if self.asleep.is_some() {
            return self.flush_unheard(now);
        }
        for event in self.world.drain_events() {
            match event.event_type {
                EventType::Speech => {
                    crate::evening::heard(&mut self.world, &self.config.player_id, &event);
                    self.flush_speech(now, &event, out);
                }
                EventType::Sound => self.flush_sound(now, &event, out),
                EventType::WorldEvent => {
                    self.hold_for_handoff(now, &event);
                    self.nudge_pocket_witness(now, &event);
                    self.nudge_restitution_acceptor(now, &event);
                    self.nudge_custody(now, &event);
                    crate::knowledge::mint::mint_stranger_deed(
                        &mut self.world,
                        &event,
                        &self.config.player_id,
                        self.clock.game_days(now),
                    );
                    crate::knowledge::mint::note_unminted_event(
                        &mut self.world,
                        &event,
                        self.clock.game_days(now),
                    );
                    flush_world_event(&event, out);
                }
                EventType::Gesture => flush_gesture(&event, out),
            }
        }
        let residents = self.round.drain_resident_updates(&self.world);
        if self.world.world_revision > self.last_snapshot_revision {
            out.push(EngineMessage::Snapshot(self.snapshot()));
            self.last_snapshot_revision = self.world.world_revision;
        } else if !residents.is_empty() {
            out.push(EngineMessage::ResidentStates { residents });
        }
    }

    /// [`Self::flush`] while the player sleeps: what the others make of it goes
    /// on, and the host is told nothing. Somebody who speaks to the player
    /// wakes them.
    fn flush_unheard(&mut self, now: f64) {
        for event in self.world.drain_events() {
            let player = &self.config.player_id;
            match event.event_type {
                EventType::Speech
                    if event.target_id.as_ref() == Some(player)
                        && event.recipient_ids.contains(player) =>
                {
                    let who = event
                        .actor_id
                        .as_ref()
                        .filter(|id| self.world.characters.contains_key(*id))
                        .map_or_else(
                            || "somebody".to_string(),
                            |id| crate::perception::identify_ids(&self.world, player, id),
                        );
                    let said = event.text.clone().unwrap_or_default();
                    self.world.rouse = Some(crate::sleep::Waking::Roused(format!(
                        "{who} says: {said}"
                    )));
                }
                EventType::WorldEvent => {
                    self.hold_for_handoff(now, &event);
                    self.nudge_restitution_acceptor(now, &event);
                    self.nudge_custody(now, &event);
                    let days = self.clock.game_days(now);
                    crate::knowledge::mint::mint_stranger_deed(
                        &mut self.world,
                        &event,
                        &self.config.player_id,
                        days,
                    );
                    crate::knowledge::mint::note_unminted_event(&mut self.world, &event, days);
                }
                _ => {}
            }
        }
        // The whole snapshot on waking says where they all are.
        self.round.drain_resident_updates(&self.world);
    }

    fn flush_speech(&mut self, now: f64, event: &DomainEvent, out: &mut Vec<EngineMessage>) {
        let (Some(actor_id), Some(text), Some(position_m)) =
            (event.actor_id.clone(), event.text.clone(), event.position_m)
        else {
            return;
        };
        let Some(speaker) = self
            .world
            .characters
            .get(&actor_id)
            .filter(|_| self.world.is_present(&actor_id))
        else {
            return;
        };
        let speaker_is_player = speaker.control() == Control::Player;
        let player_can_hear = event.recipient_ids.contains(&self.config.player_id);
        let speaker_name_for_player = if actor_id == self.config.player_id {
            "You".to_string()
        } else {
            identify(&self.world.characters[&self.config.player_id], speaker)
        };
        let witness_ids: Vec<ActorId> = event
            .recipient_ids
            .iter()
            .filter(|id| {
                self.world
                    .characters
                    .get(*id)
                    .is_some_and(|listener| sees(listener, speaker, self.world.view_cone_degrees))
            })
            .cloned()
            .collect();

        // Player engagement owns continuity. NPC lines can confirm it or make
        // an invitation; a bystander's interjection never transfers ownership.
        if speaker_is_player {
            if let Some(target_id) = &event.target_id {
                self.conversation
                    .player_addressed(now, target_id, &event.recipient_ids);
                round::interrupt_for_conversation(&mut self.round, &mut self.world, target_id);
            } else if let Some(target_id) = event
                .conversation
                .as_ref()
                .and_then(|c| c.addressee.as_ref())
            {
                round::interrupt_for_conversation(&mut self.round, &mut self.world, target_id);
            }
        } else if event.target_id.as_ref() == Some(&self.config.player_id) && player_can_hear {
            self.conversation
                .npc_addressed_player(now, &actor_id, &event.recipient_ids);
            round::interrupt_for_conversation(&mut self.round, &mut self.world, &actor_id);
        } else if let Some(target_id) = &event.target_id {
            // An NPC→NPC targeted line gets the same courtesy, pair-keyed:
            // both stop walking — the speaker may themselves be mid-errand —
            // and the round holds both while the exchange stays warm.
            // Broadcast lines fall through all three branches and hold nobody.
            self.npc_exchanges.note(&actor_id, target_id, now);
            round::interrupt_for_conversation(&mut self.round, &mut self.world, &actor_id);
            round::interrupt_for_conversation(&mut self.round, &mut self.world, target_id);
        }

        let event_id = event.speech_event_id();
        out.push(EngineMessage::Speech {
            event_id: event_id.clone(),
            speaker_id: actor_id,
            target_id: event.target_id.clone(),
            text: text.clone(),
            speaker_position_m: position_m,
            recipient_ids: event.recipient_ids.clone(),
            witness_ids,
            speaker_name_for_player,
        });

        // Text first, then audio: the game's speech.rs needs the envelope before
        // the WAV it belongs to (R11). The gating predicate — voice key,
        // audibility, selection — is the router's (`_queue_tts`); what it
        // answers decides how the floor paces this line.
        let queued = self
            .speech_router
            .queue_tts(now, event, &mut speech_context!(self), out);
        if !speaker_is_player {
            // The player's own line is not something the NPCs must wait through;
            // his microphone hold is an entirely different mechanism.
            self.floor
                .acquire_scoped(now, &event_id, &text, queued, player_can_hear);
        }
    }

    /// A targeted item handoff is at least as conversation-shaped as a line —
    /// it is the fish-and-coin-at-full-stride case this exists for — so
    /// `offer_item` / `accept_offered_item` stop giver and receiver exactly as
    /// a targeted line does (`require_interaction_range` already forces
    /// proximity; this adds *standing*). An untargeted "to anyone" offer, like
    /// a broadcast line, holds nobody.
    ///
    /// A handoff with the player warms no pair: the player slot's machinery is
    /// speech-only and stays byte-identical — but the NPC party still stops on
    /// the spot for the exchange itself.
    fn hold_for_handoff(&mut self, now: f64, event: &DomainEvent) {
        if !is_handoff_kind(&event.kind) {
            return;
        }
        let (Some(actor_id), Some(target_id)) = (&event.actor_id, &event.target_id) else {
            return;
        };
        let player_id = &self.config.player_id;
        if actor_id != player_id && target_id != player_id {
            self.npc_exchanges.note(actor_id, target_id, now);
        }
        round::interrupt_for_conversation(&mut self.round, &mut self.world, actor_id);
        round::interrupt_for_conversation(&mut self.round, &mut self.world, target_id);
    }

    /// Somebody hoisting their clothes an arm's length away is not something
    /// you finish selling your fish through: the plain-sight witnesses of a
    /// lower-slot `pocket_item` / `retrieve_item` (`extra_pockets.md` M2 — the
    /// verb decides who those are, and lists nobody for a mouth) get the next
    /// turn, exactly as the nearest witness of a sound does. Percepts alone
    /// wait for the idle rotation, which is a long time to hold a straight face.
    ///
    /// One nudge per act — the turn stream is global and single — and the
    /// player is never a candidate: he is not prompted, he reacts himself.
    fn nudge_pocket_witness(&mut self, now: f64, event: &DomainEvent) {
        if !matches!(event.kind.as_str(), "pocket_item" | "retrieve_item") {
            return;
        }
        for candidate in &event.witness_ids {
            let is_llm = self
                .world
                .characters
                .get(candidate)
                .is_some_and(|character| character.control() == Control::Llm);
            if is_llm {
                self.scheduler.prioritize(&self.world, candidate, true, now);
                return;
            }
        }
    }

    /// The wake-up behind `settle_notice` (`law_and_order.md` M3.5). Taking a
    /// purse from someone the ward's word names is a question — is this the
    /// restitution? — and the acceptor has already spent the turn in which they
    /// took it. `actions::offer_restitution` put the question in their inbox;
    /// without the turn to answer it, a paid-up player would look no different
    /// from an unpaid one until the idle rotation happened to come round, which
    /// off stage is never (the M0 accept-nudge argument, from the other side of
    /// the exchange). Ungated by proximity like every priority handoff, and not
    /// immediate: the inter-turn delay and the floor still govern when.
    fn nudge_restitution_acceptor(&mut self, now: f64, event: &DomainEvent) {
        if event.kind != "accept_offered_item" {
            return;
        }
        let (Some(acceptor_id), Some(giver_id)) = (&event.actor_id, &event.target_id) else {
            return;
        };
        if notices::restitution_candidates(&self.world, giver_id, acceptor_id).is_empty() {
            return;
        }
        let acceptor_id = acceptor_id.clone();
        self.scheduler
            .prioritize(&self.world, &acceptor_id, false, now);
    }

    /// The one rung nobody chooses (`law_and_order.md` M4a): a summons still
    /// live when its named bell rings becomes a warrant, on the clock edge. The
    /// ward is told, the accused is told, and — because the word has changed
    /// rung — every law carrier's `served` flag has just been cleared, so the
    /// next `confront` pass tells them to their faces too.
    ///
    /// A no-op on every poll of every run that has no summons outstanding,
    /// which is almost all of them.
    fn issue_warrants(&mut self, now: f64) {
        let issued = self.world.notices.issue_warrants(self.clock.game_days(now));
        for notice_id in issued {
            let Some(notice) = self.world.notices.get(notice_id) else {
                continue;
            };
            let (line, accused) = (notice.line(), notice.accused.clone());
            let raiser = notice.raised_by.clone();
            let mut lines: Vec<(ActorId, String)> =
                notices::carrier_ids(&self.world, notice_id, &raiser)
                    .into_iter()
                    .filter(|carrier| Some(carrier) != accused.as_ref())
                    .map(|carrier| {
                        (
                            carrier,
                            format!("the bell has rung and the word is now a warrant: {line}"),
                        )
                    })
                    .collect();
            // The raiser is a carrier of their own word only by way of `except`;
            // tell them too, since it is their summons that just hardened.
            if self.world.characters.contains_key(&raiser)
                && self.world.characters[&raiser].control().is_llm()
                && Some(&raiser) != accused.as_ref()
            {
                lines.push((
                    raiser,
                    format!("the bell has rung and the word is now a warrant: {line}"),
                ));
            }
            if let Some(accused) = &accused
                && self
                    .world
                    .characters
                    .get(accused)
                    .is_some_and(|character| character.control().is_llm())
            {
                lines.push((
                    accused.clone(),
                    format!(
                        "the bell you were called to answer by has rung and you did not answer; a warrant now stands against you: {line}"
                    ),
                ));
            }
            for (recipient, text) in lines {
                if let Some(character) = self.world.characters.get_mut(&recipient) {
                    character.notify_percept(text);
                }
            }
            // The accused gets the turn to react to being wanted, wherever they
            // are: the priority lane is ungated by proximity for exactly this.
            if let Some(accused) = accused.filter(|id| {
                self.world
                    .characters
                    .get(id)
                    .is_some_and(|character| character.control().is_llm())
            }) {
                self.scheduler.prioritize(&self.world, &accused, false, now);
            }
        }
    }

    // ------------------------------------------------------------- custody

    /// Everything about the law's hands that needs a clock (`law_and_order.md`
    /// M4). The sim itself is clock-free by design, so — exactly as the notice
    /// decay does — the timers live here and the state lives in
    /// [`crate::custody`].
    ///
    /// Four things, in the order they matter, and every one of them is a way
    /// custody *ends* rather than a way it continues. Custody must always be
    /// draining: nothing else in the sim removes a person from the world, and
    /// the economy is made of named individuals.
    fn tick_custody(&mut self, now: f64, out: &mut Vec<EngineMessage>) {
        if self.world.custody.is_empty() {
            return;
        }
        // Start the dead-man clock of anything the action layer has just made or
        // just touched — a seizure, and a hand landing on an arm, are both its
        // work and it has no clock to stamp them with. Exactly what
        // `round::tick_intents` does for a fresh `go_to`'s expiry, and it has to
        // happen here, above the timer that reads it: judged against a stamp
        // nobody had set, every grip that landed more than
        // `CUSTODY_DEAD_MAN_SECONDS` into the session was let go on the very
        // next poll, and the tether never engaged at all.
        for record in self.world.custody.records_mut() {
            record.officer_last_turn.get_or_insert(now);
        }
        let mut freed: Vec<(ActorId, &'static str)> = Vec::new();
        let mut ungripped: Vec<ActorId> = Vec::new();
        let mut walled_off: Vec<(ActorId, ActorId)> = Vec::new();
        let mut closing: Vec<(ActorId, ActorId, Vec3)> = Vec::new();
        let mut walked_out: Vec<ActorId> = Vec::new();
        let mut relay: Vec<(ActorId, custody::Station)> = Vec::new();

        for (prisoner, record) in self.world.custody.iter() {
            let Some(prisoner_character) = self.world.characters.get(prisoner) else {
                continue;
            };
            // 1. The dead-man timer, non-negotiable: a player must never be
            //    pinned by a provider outage, a killed process, or plain lane
            //    starvation. With one turn in flight across the whole cast a
            //    busy scene can starve a holder past a minute with nothing
            //    broken at all — releasing then is correct, not a false
            //    positive, and the officer can always take hold again.
            if record.is_held()
                && record
                    .officer_last_turn
                    .is_some_and(|last_turn| now - last_turn > custody::CUSTODY_DEAD_MAN_SECONDS)
            {
                ungripped.push(prisoner.clone());
            }
            // 1b. The wall of a terrace has come between the arm and a hand. A
            //     tether held over it would haul the prisoner up the stone. A
            //     hand on the arm's own side keeps its hold.
            let arm = prisoner_character.position_m();
            let over_a_wall = |holder: &&ActorId| {
                let holder = self.world.characters.get(*holder);
                holder.is_some_and(|holder| self.world.wall_between(holder.position_m(), arm))
            };
            let holders = record.holders.iter().filter(over_a_wall);
            walled_off.extend(holders.map(|holder| (prisoner.clone(), holder.clone())));
            // 2. The station cap: four real minutes at a gate arch, six in the
            //    Stone House, regardless of what the models do. A gate has
            //    nobody to talk to but the keeper; a cell has eight people.
            //
            //    It is a ceiling on *this session's* custody, not a sentence, so
            //    the authored inmates (M5b) are exempt: the city was already
            //    holding them when the run began, they are not waiting on
            //    anything the player can watch, and freeing eight lore prisoners
            //    six minutes into every session — with the percept "the keeper
            //    wants the room" — would empty the one room the Stone House
            //    exists to fill. `settle_notice` and `release` still free them,
            //    which is the point: their door is a person, like everyone's.
            //
            //    A hold on a finding (M7) is no session's custody either: it
            //    lasts until the review's office, and only that ends it.
            let grounded = crate::orders::grounds(&self.world, record).is_some();
            if let Some(committed_at) = record.committed_at
                && !record.authored
                && !grounded
                && now - committed_at > record.station.hold_seconds()
            {
                freed.push((prisoner.clone(), "the keeper wants the room"));
                continue;
            }
            // 2b. The sentence, in the city's own clock (M5c). *"You go at
            //     Lamplight"* is what the keeper said, so it has to be what
            //     happens — and it is only the Stone House that says it, which
            //     is also why this sits *below* the ceiling: the six minutes are
            //     the backstop for a bell that is 8.5 real minutes off, and
            //     whichever comes first wins.
            //
            //     Above the officer bind, because a committed prisoner usually
            //     has nobody walking them anywhere any more. A held matter's
            //     subject (M9) came with the world, and goes at the date its
            //     grounds set, whatever review falls then.
            if let Some(due) = record.sentence_due_game_days
                && self
                    .world
                    .current_time
                    .is_some_and(|time| time.day as f64 + time.fraction >= due)
            {
                freed.push((
                    prisoner.clone(),
                    match (grounded, record.authored) {
                        (true, true) => "the term you were held for has run",
                        (true, false) => "the review you were held for has come",
                        (false, _) => "your time is served",
                    },
                ));
                continue;
            }
            // 2c. Walking out (M5d). Confinement here is a keeper at a
            //     threshold, not a lock — most stations are not lockable rooms
            //     and the Stone House's own lock is broken, which is Ede Clove's
            //     authored goal and why the doorway has no leaf. So leaving is
            //     possible, and it *costs*: the fifth door out compounds into
            //     the same unanswerable word the struggle raises, no `wronged`
            //     and no `taken`, which only a law officer's `settle_notice` can
            //     ever end. Escape closes the "you could have just paid the fee"
            //     door, and that is what makes the choice a choice.
            //
            //     Planar, to agree with `follow_escorts`'s arrival test — a
            //     threshold must not behave oddly because of a step.
            //
            //     Unreachable for the cast: rung 0 of `round::decide` and the
            //     `go_to` refusal mean an NPC never takes a step of their own
            //     while held, the round's `set_route` refuses a prisoner so no
            //     mechanical mover re-lays one either, and `follow_escorts`
            //     clears whatever walk the seizure interrupted. This is the
            //     player's door.
            if record.state == custody::Confinement::Committed {
                let at = prisoner_character.position_m();
                let strayed =
                    f64::hypot(at.x - record.station.point.x, at.z - record.station.point.z);
                if strayed > custody::COMMITTED_ROAM_M {
                    walked_out.push(prisoner.clone());
                    continue;
                }
            }
            let Some(officer) = record
                .officer
                .as_ref()
                .and_then(|officer| self.world.characters.get(officer))
            else {
                continue;
            };
            if record.state != custody::Confinement::InCharge {
                continue;
            }
            // 2d. The officer has been taken in charge. Their feet are
            //     another's now, so the walk to the station never ends, and no
            //     ceiling runs on a walk.
            if self.world.custody.holds(officer.id()) {
                freed.push((prisoner.clone(), "an officer taken in charge leads nobody"));
                continue;
            }
            let separation = officer
                .position_m()
                .distance(prisoner_character.position_m());
            // 3. Gone. A gap this wide is almost always the player's doing —
            //    8 m/s against 1.8 needs no cleverness at all, and the word
            //    against you does not go anywhere — but the sim does not
            //    adjudicate whose feet opened it: the officer's side has its
            //    own movers, gated but not provably immovable, and a release
            //    that names a culprit it never established would lie to one
            //    party or the other. The arrangement is simply over; say that.
            if separation > OFFER_LAPSE_RADIUS_M {
                freed.push((
                    prisoner.clone(),
                    "you were parted and the arrangement lapsed",
                ));
                continue;
            }
            // 4. Cross the leash and the officer closes, on their own two feet.
            //    That walk is the whole warning system: nobody is ever grabbed
            //    out of nowhere.
            if separation > custody::CUSTODY_LEASH_M {
                closing.push((
                    officer.id().clone(),
                    prisoner.clone(),
                    prisoner_character.position_m(),
                ));
            }
            // 5. The station walk itself must always be live. The intent the
            //    seizure laid can die with the delivery half-done — the budget
            //    burns down through conversation holds, and the closing chase
            //    above *replaces* it with a Person-follow that ends at the grab
            //    — and the ladder deliberately stands an escort with no intent
            //    (`round::decide`, rung 0's other side) rather than letting the
            //    lower rungs walk him away. So whenever the record is still in
            //    charge and the officer's feet are owed to nobody, re-aim them
            //    at the station exactly as the seize verb did. Never while the
            //    chase is on — latched, or breaking this very poll: that walk
            //    aims at the prisoner on purpose, and the grab that ends it
            //    clears the latch, which is what lets this rung take over on
            //    the very next poll. And never within the arrival radius:
            //    `tick_intents` ends a Place intent standing inside it, so a
            //    re-lay there would say "You have arrived" (and burn a priority
            //    nudge) every poll an uncommitted prisoner — the player, walked
            //    by nobody but themself — kept the officer waiting at the door.
            else if !record.closing
                && self.world.is_present(officer.id())
                && officer.state.intent.is_none()
                && officer.position_m().distance(record.station.point) > PLACE_ARRIVE_RADIUS_M
            {
                relay.push((officer.id().clone(), record.station.clone()));
            }
        }

        // Out through the broken lock (M5d). The release is not the story — the
        // word is. Escape buys a brand no payment can answer, and the gates are
        // deliberately *not* shut to you afterwards (only two have leaves and
        // they answer to the clock, not the law), so what you bought is a
        // permanent warrant rather than a locked city.
        for prisoner in walked_out {
            let Some(record) = self.world.custody.release(&prisoner) else {
                continue;
            };
            let keeper = record
                .officer
                .clone()
                .or_else(|| self.nearest_law_to(record.station.point));
            if let Some(prisoner_character) = self.world.characters.get_mut(&prisoner)
                && prisoner_character.control().is_llm()
            {
                prisoner_character.notify_percept(format!(
                    "you are out of {} and nobody's hand is on you; the ward will hear of it",
                    record.station.name
                ));
            }
            let raised =
                actions::raise_escape_notice(&mut self.world, &prisoner, keeper.as_slice());
            if let Some(keeper) = keeper.clone() {
                if let Some(keeper_character) = self.world.characters.get_mut(&keeper) {
                    keeper_character.notify_percept(format!(
                        "they are gone from {} — the door stood open and they took it",
                        record.station.name
                    ));
                }
                self.scheduler.prioritize(&self.world, &keeper, false, now);
            }
            // A ward already carrying eight warrants refuses the raise
            // (`Notices::raise`), and escape must not be silently free because
            // the board is full: say so rather than let it pass unremarked.
            if raised.is_none() {
                out.push(EngineMessage::Diagnostic(format!(
                    "[smart actors] {prisoner} walked out of {} and no word was raised - nobody of the law was within earshot, or the ward's board is full of warrants",
                    record.station.name
                )));
            }
            self.world.touch_public_state();
        }

        // The grip lapses visibly, never silently: a hand that came off because
        // the lane starved must read to everyone present exactly as a hand that
        // came off because its owner chose to let go.
        for prisoner in ungripped {
            let holders = self
                .world
                .custody
                .get(&prisoner)
                .map(|record| record.holders.clone())
                .unwrap_or_default();
            self.world.custody.release_grip(&prisoner);
            for holder in holders {
                actions::announce_grip(&mut self.world, &holder, &prisoner, false);
            }
        }
        for (prisoner, holder) in walled_off {
            let record = self.world.custody.get(&prisoner);
            if record.is_some_and(|record| record.holders.contains(&holder)) {
                self.world.custody.let_go(&prisoner, &holder);
                actions::announce_grip(&mut self.world, &holder, &prisoner, false);
            }
        }
        // Re-lay the station walk (clause 5). Before the closing loop, so an
        // officer with two prisoners — one beside him earning a re-lay, one
        // strayed and owed a chase — ends the poll aimed at the runaway: the
        // chase below overwrites whatever this lays, which is the precedence
        // the two walks have always had.
        for (officer_id, station) in relay {
            let budget = actions::route_budget_for(&self.world, &officer_id, station.point);
            if let Some(officer) = self.world.characters.get_mut(&officer_id) {
                officer.state.places_known.insert(station.place_id.clone());
                officer.state.intent = Some(TravelIntent {
                    target: IntentTarget::Place {
                        place_id: station.place_id,
                        name: station.name,
                        point: station.point,
                    },
                    budget_seconds: budget,
                    deadline: None,
                });
            }
        }
        for (officer_id, prisoner_id, last_seen) in closing {
            // Latch it: from here the reflex may fire at arm's reach even
            // against somebody standing perfectly still, because they broke the
            // arrangement and this walk is the consequence. A plain distance
            // test cannot express that — 3 m is *inside* the 8 m leash, so
            // "at reach while outside the leash" is nowhere at all.
            if let Some(record) = self.world.custody.get_mut(&prisoner_id) {
                record.closing = true;
            }
            let follows_already = self
                .world
                .characters
                .get(&officer_id)
                .and_then(|officer| officer.state.intent.as_ref())
                .is_some_and(|intent| {
                    matches!(&intent.target, IntentTarget::Person { actor_id, .. } if *actor_id == prisoner_id)
                });
            if follows_already {
                continue;
            }
            let budget = actions::route_budget_for(&self.world, &officer_id, last_seen);
            if let Some(officer) = self.world.characters.get_mut(&officer_id) {
                officer.state.intent = Some(TravelIntent {
                    target: IntentTarget::Person {
                        actor_id: prisoner_id,
                        last_seen,
                        visible: true,
                    },
                    budget_seconds: budget,
                    deadline: None,
                });
            }
        }
        for (prisoner_id, why) in freed {
            let Some(record) = self.world.custody.release(&prisoner_id) else {
                continue;
            };
            // Every hand comes off audibly, whichever clock ended the custody.
            for holder in &record.holders {
                actions::announce_grip(&mut self.world, holder, &prisoner_id, false);
            }
            if let Some(officer_id) = &record.officer
                && let Some(officer) = self.world.characters.get_mut(officer_id)
            {
                officer.notify_percept(format!(
                    "the one you had in charge for {}: {why}",
                    record.station.name
                ));
                let officer_id = officer_id.clone();
                self.scheduler
                    .prioritize(&self.world, &officer_id, false, now);
            }
            if let Some(prisoner) = self.world.characters.get_mut(&prisoner_id)
                && prisoner.control().is_llm()
            {
                // With the reason, not without it. A hold that ends in silence
                // reads exactly like one that did not, and the difference
                // between *your time is served* and *the keeper wants the room*
                // is the whole of what the sentence promised (M5c).
                prisoner.notify_percept(format!("you are out of the law's hands: {why}"));
            }
            self.world.touch_public_state();
        }
    }

    /// The end of the escort (`law_and_order.md` M4b): the walk is over and the
    /// keeper's threshold begins.
    ///
    /// Arriving is the one moment in custody that nobody chose — the officer
    /// walked, the destination came — so it is the moment most likely to pass in
    /// silence if nothing says otherwise. The prisoner is told what would free
    /// them, because that promise is owed on every rung, and the officer gets
    /// the turn in which to hand them over or think better of it.
    ///
    /// `released` is what [`custody::Custody::commit`] handed back: the hands
    /// arriving took off the arm. It is an argument rather than something read
    /// off the record here because the commit already dropped them — read after
    /// the fact, the list is always empty and the loop below never ran at all.
    fn announce_commitment(&mut self, now: f64, prisoner_id: &ActorId, released: &[ActorId]) {
        let Some(record) = self.world.custody.get(prisoner_id) else {
            return;
        };
        let (station, officer) = (record.station.name.clone(), record.officer.clone());
        let gaol = record.station.stone_house;
        let notice_id = record.notice_id;
        let grounds = crate::orders::grounds(&self.world, record);
        // Every hand comes off — arriving ends the walk. Say so, or the
        // presented arm stays reaching at somebody nobody is holding any more:
        // a hold that ends in silence looks exactly like one that did not.
        for holder in released {
            actions::announce_grip(&mut self.world, holder, prisoner_id, false);
        }

        // The sentence, said in the city's own clock (M5c). Only in the gaol:
        // at a gate arch the honest answer is "when the keeper says", and it is
        // the Stone House where the waiting is the content rather than the price
        // of it. Stamped once, so the keeper cannot be asked twice and answer
        // differently — and so nothing time-varying joins the hot channel. A
        // hold on a finding (M7) goes at its review's office, wherever it is.
        let sentence = match &grounds {
            Some((_, office)) => self
                .world
                .current_time
                .map(|time| (*office, time.next_ringing(*office))),
            None => gaol
                .then(|| self.world.current_time.map(|time| time.next_bell()))
                .flatten(),
        };
        if let Some((office, due)) = sentence
            && let Some(record) = self.world.custody.get_mut(prisoner_id)
        {
            record.sentence_office = Some(office);
            record.sentence_due_game_days = Some(due);
        }

        // Booked as a *description*, never a name: nobody in this city knows the
        // player, and the keeper's book is the "unknown people" rule paying for
        // itself one more time. The word already carries the description a
        // stranger could act on, so when there is one it is what goes in the
        // book — the same words the ward has been repeating.
        let booked_as = notice_id
            .and_then(|notice_id| self.world.notices.get(notice_id))
            .map(|notice| notice.about.clone());

        let today = self.world.current_time;
        let held_on_a_finding = grounds.as_ref().map(|(issuer, office)| {
            let due = sentence.map(|(_, due)| due);
            crate::orders::held_on_a_finding(&self.world, prisoner_id, issuer, *office, due)
        });
        if let Some(prisoner) = self.world.characters.get_mut(prisoner_id)
            && prisoner.control().is_llm()
        {
            let line = match held_on_a_finding {
                Some(held) => format!("you have been brought to {station}, and here you are {held}"),
                None => {
                    let mut line = format!(
                        "you have been brought to {station}, and here you are kept until the word against you is settled or the law lets you go"
                    );
                    if let Some((office, due)) = sentence {
                        line.push_str(&format!(
                            "; you were told you go at {}, and the bell rings over this very roof",
                            crate::inquiry::ringing(office, due, today)
                        ));
                    }
                    line
                }
            };
            prisoner.notify_percept(line);
        }
        if let Some(officer_id) = officer.clone() {
            if let Some(officer) = self.world.characters.get_mut(&officer_id) {
                let mut line = format!("you have brought them to {station}");
                if let Some(booked_as) = &booked_as {
                    line.push_str(&format!("; you enter them in the book as {booked_as}"));
                }
                if let Some((office, due)) = sentence {
                    let when = crate::inquiry::ringing(office, due, today);
                    line.push_str(&format!(", to go at {when}"));
                }
                officer.notify_percept(line);
            }
            self.scheduler
                .prioritize(&self.world, &officer_id, false, now);
        }

        // The city talks about an arrest (`features/knowledge_and_rumor/`, M2).
        // Here and not off the `"commit"` event below, which is `if gaol`-gated
        // with empty `recipient_ids` and therefore misses every gate-arch
        // commitment — the common case. The clock goes into a local first: an
        // explicit `&mut self.world` argument followed by `self.world.current_time`
        // in a later one is E0502.
        let minted_game_days = self.world.current_time.map(|time| time.game_days());
        if let Some(taken_at) = self
            .world
            .characters
            .get(prisoner_id)
            .map(|prisoner| prisoner.position_m())
        {
            crate::knowledge::mint::mint_commitment(
                &mut self.world,
                prisoner_id,
                officer.as_ref(),
                &station,
                taken_at,
                minted_game_days,
            );
        }

        self.confiscate_the_taking(prisoner_id, notice_id, officer.as_ref());
        if gaol
            && let Some(at) = self
                .world
                .characters
                .get(prisoner_id)
                .map(|prisoner| prisoner.position_m())
        {
            // The one door in the city that is a door (M5c). The host cues the
            // gaol door on this, and only here — a gate arch has no leaf to shut.
            self.world.emit(crate::event::DomainEvent::world_event(
                "commit",
                prisoner_id.clone(),
                officer,
                None,
                0,
                at,
                Vec::new(),
            ));
        }
        self.world.touch_public_state();
    }

    /// Confiscation, and it is **narrow on purpose**: exactly the thing the word
    /// says was taken, and nothing else in the pockets.
    ///
    /// M3.5 already models the specific stolen item (`WardNotice::taken`), and
    /// returning it settles the word by itself (`notices::settle_on_return`), so
    /// the gaol taking it back is the same fact arriving by the other road. A
    /// general inventory sweep would be a rage mechanic and it would fight the
    /// offer machinery the fee is paid through — the design says so in as many
    /// words, and this is the whole of the enforcement.
    ///
    /// With no keeper to hand it to, nothing is taken. An item that vanished
    /// into the fabric of the building could never be given back.
    fn confiscate_the_taking(
        &mut self,
        prisoner_id: &ActorId,
        notice_id: Option<u64>,
        officer: Option<&ActorId>,
    ) {
        let Some(taken) = notice_id
            .and_then(|notice_id| self.world.notices.get(notice_id))
            .and_then(|notice| notice.taken.clone())
        else {
            return;
        };
        let Some(prisoner) = self.world.characters.get(prisoner_id) else {
            return;
        };
        if !prisoner.holds().contains(&taken) {
            return;
        }
        let Some(keeper) = officer.cloned().or_else(|| {
            self.world
                .custody
                .get(prisoner_id)
                .map(|record| record.station.point)
                .and_then(|point| self.nearest_law_to(point))
        }) else {
            return;
        };
        let sequence = self.world.event_sequence + 1;
        // A plain transfer, not the offer path: nobody offered anything, and a
        // thing the prisoner has already promised to somebody else stays
        // promised — `transfer_item_quantity` respects every live commitment,
        // which is what keeps confiscation from quietly voiding a trade.
        if self
            .world
            .transfer_item_quantity(
                prisoner_id,
                &keeper,
                &taken,
                1,
                &format!("gaol_confiscation:{sequence}:{taken}"),
            )
            .is_err()
        {
            return;
        }
        if let Some(prisoner) = self.world.characters.get_mut(prisoner_id) {
            prisoner.notify_percept(format!(
                "the thing the word says you took (id {taken}) is lifted off you and set on the keeper's counter"
            ));
        }
        if let Some(keeper) = self.world.characters.get_mut(&keeper) {
            keeper.notify_percept(format!(
                "you take the thing the word names (id {taken}) off them and enter it in the book; it is not yours, it is held"
            ));
        }
    }

    /// The nearest law-cast character to a point, within earshot of it — the
    /// keeper standing at a threshold nobody was named the officer of.
    fn nearest_law_to(&self, point: Vec3) -> Option<ActorId> {
        self.world
            .characters
            .iter()
            .filter(|(_, character)| crate::notices::is_law(character))
            .map(|(id, character)| (id, character.position_m().distance(point)))
            .filter(|(_, distance)| *distance <= HEARING_RADIUS_M)
            .min_by(|(left_id, left), (right_id, right)| {
                left.total_cmp(right).then_with(|| left_id.cmp(right_id))
            })
            .map(|(id, _)| id.clone())
    }

    /// The host's grab reflex fired (M4c). It is this command — never a sim-side
    /// distance check — that earns the holder their percept and priority turn,
    /// because the host is the only place a 3 m radius can be decided exactly.
    fn player_grabbed(&mut self, now: f64, holder_id: &ActorId) {
        let player_id = self.config.player_id.clone();
        let Some(record) = self.world.custody.get(&player_id) else {
            return;
        };
        if record.officer.as_ref() != Some(holder_id) && !record.holders.contains(holder_id) {
            return;
        }
        if record.holders.contains(holder_id) {
            return;
        }
        // The host measures three metres, and over a terrace wall they are fewer.
        let at = |id: &ActorId| self.world.characters.get(id).map(|who| who.position_m());
        if at(holder_id)
            .zip(at(&player_id))
            .is_some_and(|(hand, arm)| self.world.wall_between(hand, arm))
        {
            return;
        }
        self.world.custody.grab(&player_id, holder_id.clone());
        // The holder needs the turn here, not the prisoner: against the player
        // the grab is a *reflex* the officer never decided on, so this is their
        // first chance to say anything about the hand they just put out.
        actions::announce_grip(&mut self.world, holder_id, &player_id, true);
        self.scheduler
            .prioritize(&self.world, holder_id, false, now);
        self.world.touch_public_state();
    }

    /// The player has begun to pull — the first of the struggle's two moments.
    ///
    /// The strain meter is host-side (a 20 Hz input meter, and the sim has no
    /// clock by design), so all the sim ever hears is *started* and, maybe,
    /// *succeeded*. Both go through [`actions::announce_struggle`], the same
    /// call the NPC `struggle` verb makes: one prose implementation, one wake-up
    /// rule, and the cast and the player heard the same way.
    fn player_struggling(&mut self, _now: f64) {
        let player_id = self.config.player_id.clone();
        let Some(record) = self.world.custody.get(&player_id) else {
            return;
        };
        if !record.is_held() {
            return;
        }
        let holders = record.holders.clone();
        actions::announce_struggle(
            &mut self.world,
            &player_id,
            &holders,
            actions::StruggleMoment::Started,
        );
    }

    /// …and once if it succeeds. The escape notice both paths raise is
    /// [`actions::raise_escape_notice`]'s, unanswerable by restitution — escape
    /// closes the "you could have just paid the fee" door, and that is the cost
    /// that makes the choice a choice.
    fn player_broke_free(&mut self, _now: f64) {
        let player_id = self.config.player_id.clone();
        let Some(record) = self.world.custody.get(&player_id) else {
            return;
        };
        if !record.is_held() {
            return;
        }
        let holders = record.holders.clone();
        self.world.custody.release(&player_id);
        actions::raise_escape_notice(&mut self.world, &player_id, &holders);
        actions::announce_struggle(
            &mut self.world,
            &player_id,
            &holders,
            actions::StruggleMoment::BrokeFree,
        );
        self.world.touch_public_state();
    }

    /// The wake-up every rung of custody owes somebody (`law_and_order.md`
    /// M4b–M4d), and the reason both the cast's path and the player's converge
    /// on one place: whichever of them produced the event, the *other* party has
    /// just had something done to them and has not spent a turn on it.
    ///
    /// Ungated by proximity, like every priority handoff — an officer walking
    /// somebody across the city is normally nowhere near the stage — and not
    /// immediate: the inter-turn delay and the floor still govern when.
    fn nudge_custody(&mut self, now: f64, event: &DomainEvent) {
        // `target_id` is the counterpart in every one of these: the prisoner
        // for the officer's acts, the holder for the prisoner's.
        if !matches!(
            event.kind.as_str(),
            "seize" | "grab" | "let_go" | "release" | "struggle" | "broke_free"
        ) {
            return;
        }
        let Some(target_id) = event.target_id.clone() else {
            return;
        };
        if self
            .world
            .characters
            .get(&target_id)
            .is_some_and(|character| character.control().is_llm())
        {
            self.scheduler
                .prioritize(&self.world, &target_id, false, now);
        }
    }

    /// The player's standing with the law, on the hot channel — republished
    /// only when it changes, which is almost never.
    fn publish_law_standing(&mut self, out: &mut Vec<EngineMessage>) {
        let player_id = &self.config.player_id;
        let notices: Vec<PlayerNotice> = self
            .world
            .notices
            .against(player_id)
            .into_iter()
            .map(|notice| PlayerNotice {
                notice_id: notice.id,
                line: notice.line(),
                rung: notice.rung(),
                // A brand with a visible door is a story; a brand with no door
                // is a bug. Say the door out loud, every time.
                clears_when: if notice.hearsay {
                    "nobody saw this one — answer it, or find who did and say so".to_string()
                } else {
                    match (&notice.taken, &notice.wronged) {
                        (Some(_), Some(_)) => {
                            "give back what was taken, or satisfy the law".to_string()
                        }
                        (_, Some(_)) => {
                            "make it right with the one you wronged, or satisfy the law".to_string()
                        }
                        _ => "only the law can end this one — go and answer for it".to_string(),
                    }
                },
            })
            .collect();
        let custody = self.world.custody.get(player_id).map(|record| {
            let anchor_of = |id: &ActorId| {
                self.world
                    .characters
                    .get(id)
                    .map(|character| character.position_m())
            };
            let officer_name = record
                .officer
                .as_ref()
                .and_then(|officer| self.world.characters.get(officer))
                .map_or_else(
                    || "the keeper".to_string(),
                    |officer| {
                        self.world.characters[player_id]
                            .knows()
                            .contains(officer.id())
                            .then(|| officer.name().to_string())
                            .unwrap_or_else(|| "a stranger who serves the law".to_string())
                    },
                );
            PlayerCustody {
                // The grip point: whoever actually has hold, else the escort.
                anchor_m: record
                    .holders
                    .first()
                    .and_then(&anchor_of)
                    .or_else(|| record.officer.as_ref().and_then(&anchor_of))
                    .unwrap_or(record.station.point),
                holder_ids: record.holders.clone(),
                officer_id: record.officer.clone(),
                officer_name,
                station_name: record.station.name.clone(),
                leash_m: custody::CUSTODY_LEASH_M,
                tether_m: custody::CUSTODY_TETHER_M,
                reach_m: custody::CUSTODY_REACH_M,
                closing: record.closing,
                strain_seconds: custody::strain_seconds(&self.world, player_id, &record.holders),
                held: record.is_held(),
                committed: record.state == custody::Confinement::Committed,
                fee_sparks: custody::GAOL_FEE_SPARKS,
                release_office: record
                    .sentence_office
                    .map(|office| office.label().to_string()),
                booked_as: record
                    .notice_id
                    .and_then(|notice_id| self.world.notices.get(notice_id))
                    .map(|notice| notice.about.clone()),
                held_on_a_finding: crate::orders::grounds(&self.world, record).map(
                    |(issuer, office)| {
                        crate::orders::held_on_a_finding(
                            &self.world,
                            player_id,
                            &issuer,
                            office,
                            record.sentence_due_game_days,
                        )
                    },
                ),
            }
        });
        let message = EngineMessage::LawStanding { notices, custody };
        if self.last_law_standing.as_ref() != Some(&message) {
            self.last_law_standing = Some(message.clone());
            out.push(message);
        }
    }

    fn debug_raise_word(
        &mut self,
        now: f64,
        who: &str,
        topic: &str,
        said: &str,
        out: &mut Vec<EngineMessage>,
    ) {
        let Some(speaker) = self.world.resolve_debug_handle(who) else {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid raise_word: no character with the name or id '{who}'"
            )));
            return;
        };
        let topic = crate::knowledge::Topic::parse_or_talk(topic);
        let game_days = Some(self.clock.game_days(now));
        let subject = crate::actions::subjects_named(&self.world, &speaker, None, said);
        let from = Some(self.config.player_id.clone());
        match crate::knowledge::mint::mint_claim(
            &mut self.world,
            &speaker,
            topic,
            said.to_string(),
            subject,
            from,
            game_days,
        ) {
            Some(_) => {
                let name = self.world.characters[&speaker].name().to_string();
                out.push(EngineMessage::Diagnostic(format!(
                    "[smart actors] {name} starts a word going ({}): \"{said}\"",
                    topic.as_str()
                )));
                self.flush(now, out);
            }
            None => out.push(EngineMessage::Diagnostic(
                "[smart actors] invalid raise_word: the store is full".into(),
            )),
        }
    }
    fn debug_seed_fact(
        &mut self,
        now: f64,
        id: &str,
        ward: Option<&str>,
        out: &mut Vec<EngineMessage>,
    ) {
        if !self.world.knowledge_enabled {
            return;
        }
        if ward.is_some_and(|w| crate::lore::PlanningWard::parse(w).is_none()) {
            out.push(EngineMessage::Diagnostic(format!(
                "[smart actors] invalid seed-fact: unknown ward '{}'",
                ward.unwrap_or_default()
            )));
            return;
        }
        let game_days = self.clock.game_days(now);
        // Install the authored row if the world does not already carry it. The
        // catalog is the source, so a typo names nothing and is diagnosed, not
        // invented — `no-procedural-characters`, for facts. `FactId::new`
        // returns `Result` (`ids.rs:51`); `from_raw` (`ids.rs:61`) is the
        // seed-data constructor (D5).
        let fact_id = crate::ids::FactId::from_raw(id.to_string());
        let key = match self.world.knowledge.key_of(&fact_id) {
            Some(key) => key,
            None => match self
                .world
                .fact_catalog
                .clone()
                .seed_one(&mut self.world, &fact_id)
            {
                Some(key) => key,
                None => {
                    out.push(EngineMessage::Diagnostic(format!(
                        "[smart actors] invalid seed-fact: no row '{id}' in facts.json"
                    )));
                    return;
                }
            },
        };
        match ward.and_then(crate::lore::PlanningWard::parse) {
            // Into the air, so a pickup can be watched from the outside.
            Some(ward) => {
                crate::knowledge::pollen::debug_seed_air(
                    &mut self.world,
                    ward,
                    key,
                    Some(game_days),
                );
                out.push(EngineMessage::Diagnostic(format!(
                    "[smart actors] '{id}' is in the air in the {} ward",
                    ward.as_str()
                )));
            }
            // Straight to the player at one hop from the nearest LLM mouth, so
            // the journal has an attributed entry to render.
            None => {
                let player = self.config.player_id.clone();
                let at = self.world.characters[&player].position_m();
                let from = self
                    .world
                    .characters_within(at, crate::HEARING_RADIUS_M, Some(&player))
                    .into_iter()
                    .find(|id| self.world.characters[id].control().is_llm());
                crate::knowledge::learn(
                    &mut self.world,
                    &player,
                    key,
                    crate::knowledge::Telling {
                        hops: 1,
                        from,
                        heat: 1.0,
                        view: Default::default(),
                    },
                    Some(game_days),
                );
                out.push(EngineMessage::Diagnostic(format!(
                    "[smart actors] the player is told '{id}'"
                )));
            }
        }
        self.flush(now, out);
    }
    /// Rebuild on a real-second cadence; receipt writes may publish immediately.
    /// Compare complete content so cooling alone never flags the host resource.
    fn ring_knell(&mut self, now: f64, years: u32, at: Vec3, out: &mut Vec<EngineMessage>) {
        if !at.is_finite() {
            return;
        }
        let day = self.clock.game_days(now);
        if let Some(key) = crate::knowledge::mint::mint_knell(&mut self.world, at, years, day) {
            out.push(EngineMessage::Diagnostic(format!(
                "[knowledge] Maren Smallvoice counts {years}: fact {key:?} minted at the tower"
            )));
        }
        crate::knowledge::pollen::amplify(
            &mut self.world,
            at,
            crate::knowledge::KNELL_CARRY_M,
            Some(crate::knowledge::Topic::Blood),
            day,
        );
    }

    fn ring_civic_peal(&mut self, now: f64, rope: CivicRope, at: Vec3, radius_m: f64) {
        crate::knowledge::pollen::amplify(
            &mut self.world,
            at,
            radius_m,
            crate::knowledge::mint::peal_topic(rope),
            self.clock.game_days(now),
        );
    }

    fn publish_ward_heat(&mut self, out: &mut Vec<EngineMessage>) {
        let wards = crate::lore::PlanningWard::ALL
            .into_iter()
            .map(|ward| {
                let (heat_pct, words) = if self.world.knowledge_enabled {
                    self.world
                        .knowledge
                        .ward_air(ward)
                        .fold((0, 0u8), |(heat, words), (_, air)| {
                            (
                                heat.max(crate::knowledge::heat_pct(air.heat)),
                                words.saturating_add(1),
                            )
                        })
                } else {
                    (0, 0)
                };
                WardHeatRow {
                    ward,
                    label: crate::prompt::ward_label(ward),
                    at: crate::knowledge::pollen::ward_centroids()
                        .get(&ward)
                        .copied()
                        .unwrap_or(Vec3::ZERO),
                    heat_pct,
                    words,
                }
            })
            .collect();
        let message = EngineMessage::WardHeat { wards };
        if self.last_ward_heat.as_ref() != Some(&message) {
            self.last_ward_heat = Some(message.clone());
            out.push(message);
        }
    }

    fn publish_journal(&mut self, now: f64, out: &mut Vec<EngineMessage>) {
        let revision = self.world.knowledge.receipts_revision();
        if revision == self.last_journal_receipts
            && now - self.last_journal_at < crate::knowledge::JOURNAL_PUBLISH_SECONDS
        {
            return;
        }
        self.last_journal_receipts = revision;
        self.last_journal_at = now;
        let player = &self.config.player_id;
        let (entries, standing) = if self.world.knowledge_enabled {
            let mut receipts: Vec<_> = self.world.knowledge.player_learned.iter().collect();
            receipts.sort_by(|(li, l), (ri, r)| {
                r.at.unwrap_or(f64::NEG_INFINITY)
                    .total_cmp(&l.at.unwrap_or(f64::NEG_INFINITY))
                    .then_with(|| li.cmp(ri))
            });
            let entries = receipts
                .into_iter()
                .take(crate::knowledge::JOURNAL_ENTRIES_MAX)
                .map(|(_, receipt)| JournalEntry {
                    word: receipt.word.clone(),
                    from: receipt.from.as_ref().map(|id| {
                        if self.world.characters.contains_key(player)
                            && self.world.characters.contains_key(id)
                        {
                            crate::perception::identify_ids(&self.world, player, id)
                        } else {
                            "a stranger".to_string()
                        }
                    }),
                    place: receipt
                        .place
                        .and_then(|p| self.world.area_map.label_of_key(p))
                        .map(str::to_string),
                    when: crate::knowledge::when_phrase(
                        receipt.at,
                        Some(self.clock.game_days(now)),
                    ),
                    hops: receipt.hops,
                    tellings: receipt.tellings,
                    wards: receipt.wards,
                })
                .collect();
            (
                entries,
                crate::knowledge::standing_lines(&self.world, player),
            )
        } else {
            (Vec::new(), Vec::new())
        };
        let empty = entries.is_empty() && standing.is_empty();
        let message = EngineMessage::Journal { entries, standing };
        if self.last_journal.as_ref() != Some(&message) {
            // A player nobody has told anything sends no initial empty message.
            if self.last_journal.is_some() || !empty {
                out.push(message.clone());
            }
            self.last_journal = Some(message);
        }
    }

    /// The player's record of each matter under inquiry, of each comparison
    /// they asked for, of the orders the findings gave, of the agreements
    /// offered and of their watch ([`EngineMessage::Case`]): rebuilt every poll and
    /// sent only when it differs from the last one sent, the
    /// [`Self::publish_law_standing`] shape. A world with no inquiries and no
    /// agreements builds and sends nothing.
    fn publish_case(&mut self, out: &mut Vec<EngineMessage>) {
        let world = &self.world;
        if world.inquiries.is_empty() && world.agreements.is_empty() {
            return;
        }
        let player = &self.config.player_id;
        // The unknown-people rule, guarded as the journal guards it.
        let name = |id: &ActorId| {
            if world.characters.contains_key(player) && world.characters.contains_key(id) {
                crate::perception::identify_ids(world, player, id)
            } else {
                "a stranger".to_string()
            }
        };
        let told = |account: &crate::knowledge::Account| {
            account
                .told
                .map_or(f64::NEG_INFINITY, |time| time.game_days())
        };
        let inquiries = world
            .inquiries
            .iter()
            .map(|inquiry| {
                let mut accounts: Vec<(&FactId, &crate::knowledge::Account)> = inquiry
                    .facts
                    .iter()
                    .filter_map(|fact| Some((fact, world.knowledge.player_learned.get(fact)?)))
                    .flat_map(|(fact, receipt)| receipt.accounts.iter().map(move |a| (fact, a)))
                    .collect();
                accounts.sort_by(|l, r| {
                    told(l.1)
                        .total_cmp(&told(r.1))
                        .then_with(|| l.1.speaker.cmp(&r.1.speaker))
                });
                CaseInquiry {
                    id: inquiry.id.clone(),
                    title: inquiry.title.clone(),
                    reviewer: name(&inquiry.reviewer),
                    review_at: inquiry.review_due.map(|due| {
                        crate::inquiry::stamp(inquiry.review_office, due.floor() as i64)
                    }),
                    finding: inquiry.finding.as_ref().map(|finding| CaseFinding {
                        full: finding.missing.is_empty(),
                        text: crate::inquiry::finding_text(inquiry, finding),
                        held: crate::inquiry::stamp(finding.held.office, finding.held.day),
                    }),
                    warrant: inquiry.search.as_ref().zip(crate::things::leave_of(inquiry)).map(
                        |(search, until)| CaseWarrant {
                            what: match &search.scope {
                                crate::inquiry::Scope::Piece(id) => {
                                    crate::things::piece_name(world, id)
                                }
                                crate::inquiry::Scope::Thing(item) => {
                                    format!("the {}", crate::things::object_name(world, item))
                                }
                            },
                            until: crate::things::clock_stamp(until),
                            live: crate::things::live(world, until),
                        },
                    ),
                    accounts: accounts
                        .into_iter()
                        .map(|(fact, account)| CaseAccount {
                            fact: fact.clone(),
                            speaker: account.speaker.clone(),
                            // What a watch held gave the player is their own.
                            speaker_name: if account.speaker == *player {
                                "You".to_string()
                            } else {
                                name(&account.speaker)
                            },
                            word: account.word.clone(),
                            when: account.told.map_or_else(
                                || crate::knowledge::when_phrase(None, None),
                                |time| crate::inquiry::stamp(time.office, time.day),
                            ),
                            place: account
                                .place
                                .and_then(|key| world.area_map.label_of_key(key))
                                .map(str::to_string),
                            register: match &account.origin {
                                Some(origin) if *origin == account.speaker => {
                                    let who = if origin == player {
                                        "yourself"
                                    } else {
                                        "themselves"
                                    };
                                    format!("saw it {who}")
                                }
                                Some(origin) => format!("had it from {}", name(origin)),
                                None => "at second hand or worse".to_string(),
                            },
                            lodged: inquiry.lodged.iter().any(|lodged| {
                                lodged.fact == *fact && lodged.speaker == account.speaker
                            }),
                        })
                        .collect(),
                }
            })
            .collect();
        let stamp = |time: &crate::clock::WorldTime| crate::things::clock_stamp(time.game_days());
        let examinations = world
            .things
            .examinations
            .iter()
            .map(|examination| {
                let (doing, did) = crate::things::doing(world, examination);
                CaseExamination {
                    examiner: name(&examination.examiner),
                    doing,
                    did,
                    state: match &examination.end {
                        None if matches!(
                            examination.run,
                            crate::things::Run::Walk { passed: None }
                        ) =>
                        {
                            CaseExaminationState::Waiting {
                                when: crate::things::until(examination),
                            }
                        }
                        None => CaseExaminationState::UnderWay {
                            when: crate::things::until(examination),
                        },
                        Some(crate::things::End::Held(at)) => {
                            CaseExaminationState::Held { at: stamp(at) }
                        }
                        Some(crate::things::End::BrokenOff { at, why }) => {
                            CaseExaminationState::BrokenOff {
                                at: stamp(at),
                                why: why.clone(),
                            }
                        }
                    },
                }
            })
            .collect();
        let orders = world
            .notices
            .live()
            .iter()
            .filter_map(|notice| {
                let order = notice.order.as_ref()?;
                let inquiry_id = order.inquiry.as_ref()?;
                let inquiry = world
                    .inquiries
                    .iter()
                    .find(|inquiry| inquiry.id == *inquiry_id)?;
                Some(CaseOrder {
                    inquiry: inquiry_id.clone(),
                    title: inquiry.title.clone(),
                    subject: name(notice.accused.as_ref()?),
                    officer: order.officer.as_ref().map(name),
                    state: order.state(),
                    steps: order
                        .log
                        .iter()
                        .map(|(state, game_days, note)| {
                            let at = crate::things::clock_stamp(*game_days);
                            (*state, format!("{at} — {note}"))
                        })
                        .collect(),
                })
            })
            .collect();
        // Every agreement is the player's or one they can bring two of the
        // cast to, so each is listed once it is offered.
        let agreements = world
            .agreements
            .iter()
            .filter(|agreement| agreement.state != crate::agreements::AgreementState::Unoffered)
            .map(|agreement| CaseAgreement {
                id: agreement.id.clone(),
                line: if agreement.payer == *player {
                    format!("You pay {} — {}", name(&agreement.payee), agreement.terms)
                } else if agreement.payee == *player {
                    let payer = cap_first(&name(&agreement.payer));
                    format!("{payer} pays you — {}", agreement.terms)
                } else {
                    let payer = cap_first(&name(&agreement.payer));
                    format!("{payer} pays {} — {}", name(&agreement.payee), agreement.terms)
                },
                other_party: if agreement.payer == *player {
                    Some(name(&agreement.payee))
                } else if agreement.payee == *player {
                    Some(name(&agreement.payer))
                } else {
                    None
                },
                state: agreement.state,
                due: crate::agreements::due_line(world, agreement),
                favour: agreement.carry.is_some(),
                withhold: agreement.withhold.clone(),
                breaking_facts: crate::agreements::breaking_facts(world, agreement),
                breached: agreement.breached.is_some(),
                ended: agreement.ended.clone(),
            })
            .collect();
        let watch = world.things.watch.as_ref().map(|watch| {
            let who = name(&watch.actor);
            let thing = crate::things::object_name(world, &watch.item);
            let from = crate::things::piece_name(world, &watch.from);
            let to = watch.to.as_ref().map_or_else(String::new, |to| {
                format!(" to {}", crate::things::piece_name(world, to))
            });
            CaseExamination {
                examiner: "You".to_string(),
                doing: format!("watching {who} carry the {thing}"),
                did: format!("watched {who} carry the {thing} from {from}{to}"),
                state: match &watch.end {
                    None => CaseExaminationState::UnderWay {
                        when: format!("carried from {from}, watched since {}", stamp(&watch.began)),
                    },
                    Some(crate::things::End::Held(at)) => {
                        CaseExaminationState::Held { at: stamp(at) }
                    }
                    Some(crate::things::End::BrokenOff { at, why }) => {
                        CaseExaminationState::BrokenOff {
                            at: stamp(at),
                            why: why.clone(),
                        }
                    }
                },
            }
        });
        let message = EngineMessage::Case {
            inquiries,
            examinations,
            orders,
            agreements,
            watch,
        };
        if self.last_case.as_ref() != Some(&message) {
            self.last_case = Some(message.clone());
            out.push(message);
        }
    }

    /// What the player can read, what their hand reaches, whom they are to
    /// watch and which door in reach they may not pass without asking
    /// ([`EngineMessage::Things`]): rebuilt every poll and sent only
    /// when it differs from the last one built. Nothing is kept about looking,
    /// so leave that runs out or a step away changes `here` on the next poll.
    fn publish_things(&mut self, out: &mut Vec<EngineMessage>) {
        let world = &self.world;
        let player_id = &self.config.player_id;
        let Some(player) = world.characters.get(player_id) else {
            return;
        };
        let papers: Vec<Paper> = player
            .holds()
            .iter()
            .filter_map(|item| {
                let text = world.things.texts.get(item)?;
                Some(Paper {
                    item: item.clone(),
                    title: text.title.clone(),
                    body: text.body.clone(),
                })
            })
            .collect();
        let here = world
            .nav
            .as_deref()
            .and_then(|nav| nav.rooms().furniture_in_reach(player.position_m()))
            .map(|piece| FurnitureHere {
                id: piece.id.clone(),
                name: piece.name.clone(),
                contents: crate::things::may_open(world, player_id, &piece.id)
                    .map(|_| {
                        world
                            .things
                            .placed
                            .iter()
                            .filter(|(_, within)| **within == piece.id)
                            .filter_map(|(item, _)| world.items.get(item))
                            .map(|item| world.item_snapshot(item))
                            .collect()
                    })
                    .map_err(|refusal| refusal.message),
                ask_leave: crate::things::leave_to_ask(
                    world,
                    player_id,
                    &piece.id,
                    &piece.name,
                    "search",
                ),
            });
        let watch = crate::things::watch_target(world);
        // The nearest door in reach, as the host's O and H pick it.
        let door_leave = world.nav.as_deref().and_then(|nav| {
            let door = nav.rooms().door_in_reach(player.position_m());
            door.filter(|door| {
                    crate::things::leave_to_ask(world, player_id, &door.id, &door.name, "pass")
                })
            .map(|door| door.id.clone())
        });
        let empty =
            papers.is_empty() && here.is_none() && watch.is_none() && door_leave.is_none();
        let message = EngineMessage::Things {
            papers,
            here,
            watch,
            door_leave,
        };
        if self.last_things.as_ref() != Some(&message) {
            // A player with nothing to read, no furniture in reach and nobody
            // to watch sends no initial empty message.
            if self.last_things.is_some() || !empty {
                out.push(message.clone());
            }
            self.last_things = Some(message);
        }
    }

    /// How it stands with the room above the Ox, whenever that changes.
    fn publish_lodging(&mut self, out: &mut Vec<EngineMessage>) {
        let world = &self.world;
        let Some(tenancy) = &world.tenancy else {
            return;
        };
        let lodging = Lodging {
            chance: crate::tenancy::chance(world),
            bed: crate::sleep::may_sleep(world, &self.config.player_id).is_ok(),
            is_let: crate::tenancy::is_let(world),
            is_home: crate::tenancy::is_home(world),
            is_fetching: crate::arrears::is_fetching(world),
            chalked: crate::arrears::chalked(world),
            is_licensed: crate::callers::is_licensed(world),
            is_washed: crate::callers::is_washed(world),
            account: crate::tenancy::account(world),
            notice: tenancy.notice.clone(),
        };
        if self.last_lodging.as_ref() != Some(&lodging) {
            if self.last_lodging.is_some() || lodging != Lodging::default() {
                out.push(EngineMessage::Lodging(lodging.clone()));
            }
            self.last_lodging = Some(lodging);
        }
    }

    /// When it is for the evening at the Ox, and who is who.
    fn evening_moment(&self, now: f64) -> Option<crate::evening::Moment> {
        Some(crate::evening::Moment {
            player: self.config.player_id.clone(),
            time: self.world.current_time?,
            now,
            talks: self.kept_from_work(now).cloned(),
        })
    }

    fn publish_evening(&mut self, out: &mut Vec<EngineMessage>) {
        let view = crate::evening::view(&self.world, &self.config.player_id);
        if self.last_evening != view {
            self.last_evening = view.clone();
            out.push(EngineMessage::Evening(Box::new(view)));
        }
    }

    fn publish_room(&mut self, out: &mut Vec<EngineMessage>) {
        let room = crate::keepsakes::view(&self.world);
        if self.last_room != room {
            self.last_room = room.clone();
            out.push(EngineMessage::Room(Box::new(room)));
        }
    }

    /// The map, when anything on it has changed.
    fn publish_city_map(&mut self, out: &mut Vec<EngineMessage>) {
        let view = crate::city_map::view(&self.world, &self.config.player_id);
        if view != self.last_city_map {
            self.last_city_map = view.clone();
            out.push(EngineMessage::CityMap(view));
        }
    }

    /// The lantern, when anything about it has changed.
    fn publish_lantern(&mut self, out: &mut Vec<EngineMessage>) {
        let view = crate::player_lantern::view(&self.world, &self.config.player_id);
        if view != self.last_lantern {
            self.last_lantern = view.clone();
            out.push(EngineMessage::PlayerLantern(view));
        }
    }

    /// What the player's hand could chalk from where it is standing, on the hot
    /// channel — republished only when it changes, which for a player crossing
    /// open ground is never.
    ///
    /// This exists because the seam runs the other way from the renderer's: the
    /// host owns the geometry and works out which *wall* a mark lies on, and the
    /// sim owns the places registry and is the only half that can answer which
    /// *door* is within arm's reach. Neither can do the other's half.
    /// Sent when a man was moved on the stone, and not otherwise.
    fn publish_merels(&mut self, out: &mut Vec<EngineMessage>) {
        let view = self.world.merels.view();
        if view.is_some() && self.last_merels != view {
            out.extend(view.clone().map(EngineMessage::Merels));
            self.last_merels = view;
        }
    }

    fn publish_chalk_standing(&mut self, out: &mut Vec<EngineMessage>) {
        let player_id = &self.config.player_id;
        let known = |owner: &ActorId| {
            self.world
                .characters
                .get(player_id)
                .is_some_and(|player| player.knows().contains(owner))
        };
        let anchors: Vec<ChalkableHere> = crate::actions::chalkable_anchors(&self.world, player_id)
            .into_iter()
            .filter_map(|(handle, anchor)| {
                let kinds = crate::actions::drawable_kinds_at(&self.world, &anchor);
                if kinds.is_empty() {
                    return None;
                }
                let label = match &anchor {
                    crate::marks::MarkAnchor::Place(name) => name.clone(),
                    crate::marks::MarkAnchor::Household(owner) if owner == player_id => {
                        "your own door".to_string()
                    }
                    // The unknown-people rule, spelled here for the same reason
                    // `officer_name` spells it: the HUD must never leak a name
                    // the player has not been told.
                    crate::marks::MarkAnchor::Household(owner) => self
                        .world
                        .characters
                        .get(owner)
                        .filter(|_| known(owner))
                        .map_or_else(
                            || format!("a stranger's door (id {owner})"),
                            |neighbour| format!("{}'s door", neighbour.name()),
                        ),
                };
                Some(ChalkableHere {
                    handle,
                    label,
                    kinds,
                })
            })
            .collect();
        let message = EngineMessage::ChalkStanding {
            pen: crate::actions::holds_a_chalk_pen(&self.world, player_id),
            anchors,
        };
        if self.last_chalk_standing.as_ref() != Some(&message) {
            self.last_chalk_standing = Some(message.clone());
            out.push(message);
        }
    }

    /// `_send_sound_event` (`server.py:2166-2221`): the player's percept, the
    /// fail-dark redaction, and the one reaction nudge.
    fn flush_sound(&mut self, now: f64, event: &DomainEvent, out: &mut Vec<EngineMessage>) {
        let (Some(sound_id), Some(position_m)) = (event.sound_id.as_deref(), event.position_m)
        else {
            return;
        };
        let Some(sound) = self.world.sound_catalog.get(sound_id).cloned() else {
            return;
        };
        let player_id = &self.config.player_id;
        // A sound whose actor has left the world is an unattributed sound.
        let actor_id = event
            .actor_id
            .as_ref()
            .filter(|id| self.world.is_present(id));

        let player_is_actor = actor_id == Some(player_id);
        let player_is_witness = event.witness_ids.contains(player_id);
        let player_is_recipient = event.recipient_ids.contains(player_id);

        let text_for_player = if player_is_actor {
            // HUD confirmation even with nobody in range, or F feels broken —
            // the player need not be a recipient of his own sound.
            Some(match &sound.seen {
                Some(seen) => seen.replace("{actor}", "You"),
                None => sound.heard.clone(),
            })
        } else {
            match (player_is_witness, actor_id, &sound.seen) {
                (true, Some(actor_id), Some(seen)) => {
                    let name = identify(
                        &self.world.characters[player_id],
                        &self.world.characters[actor_id],
                    );
                    // The stranger label may start the sentence.
                    Some(cap_first(&seen.replace("{actor}", &name)))
                }
                _ if player_is_recipient => Some(sound.heard.clone()),
                _ => None,
            }
        };

        out.push(EngineMessage::Sound {
            event_id: event.event_id(),
            sound_id: sound.sound_id.clone(),
            sound_class: sound.sound_class.clone(),
            // Fail dark.
            actor_id: match player_is_actor || player_is_witness {
                true => actor_id.cloned(),
                false => None,
            },
            position_m,
            // From the catalog, not the event.
            audible_distance: sound.audible_distance,
            recipient_ids: event.recipient_ids.clone(),
            witness_ids: event.witness_ids.clone(),
            text_for_player,
        });

        // A percept sitting in an inbox does nothing until that actor's next
        // turn. Hand the next slot to the nearest witness (falling back to the
        // nearest mere hearer) so the reaction lands promptly. Exactly one nudge
        // per sound: the turn stream is global and single.
        for group in [&event.witness_ids, &event.recipient_ids] {
            for candidate in group {
                let is_llm = self
                    .world
                    .characters
                    .get(candidate)
                    .is_some_and(|character| character.control() == Control::Llm);
                if is_llm {
                    self.scheduler.prioritize(&self.world, candidate, true, now);
                    return;
                }
            }
        }
    }
}

/// Every occupation id a `salience.json` ear names that nobody in this world
/// holds (`features/knowledge_and_rumor/`, `03_assets.md` §2).
///
/// `SalienceTable::from_json` cannot do this: the table must load in a world with
/// no lore at all, and `Engine::new` is the one place the lore is in the room. So
/// it is a startup diagnostic and never an error — a hermetic world legitimately
/// has no occupations, and its whole ear list would then be "unknown".
pub(crate) fn unknown_salience_occupations(world: &World) -> Vec<String> {
    let held: BTreeSet<&str> = world
        .characters
        .values()
        .filter_map(Character::lore)
        .filter_map(|profile| profile.occupation_id.as_deref())
        .collect();
    if held.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    for topic in crate::knowledge::Topic::ALL {
        let (occupations, _) = world.salience.ear_of(topic);
        for occupation in occupations {
            if !held.contains(occupation.as_str()) {
                lines.push(format!(
                    "salience.json: the {} ear names unknown occupation '{occupation}'; \
                     the ear will match nobody",
                    topic.as_str()
                ));
            }
        }
    }
    lines
}

/// The world-event kinds that stop both parties like a targeted line. The
/// round's presentation-only events (`sale`) are deliberately not here:
/// the silent stall purchase already parks the buyer itself, and priming the
/// scheduler off it would spend LLM turns on a zero-token act (npc_bodies M2).
fn is_handoff_kind(kind: &str) -> bool {
    matches!(kind, "offer_item" | "accept_offered_item")
}

fn flush_gesture(event: &DomainEvent, out: &mut Vec<EngineMessage>) {
    // `kind` is the gesture verb string the action wrote; an unknown one is
    // impossible (the action validated it), so a miss is silently dropped.
    let (Some(actor_id), Some(kind)) =
        (event.actor_id.clone(), GestureKind::from_verb(&event.kind))
    else {
        return;
    };
    out.push(EngineMessage::Gesture {
        event_id: event.event_id(),
        actor_id,
        kind,
        target_id: event.target_id.clone(),
        recipient_ids: event.recipient_ids.clone(),
    });
}

fn flush_world_event(event: &DomainEvent, out: &mut Vec<EngineMessage>) {
    let Some(actor_id) = event.actor_id.clone() else {
        return;
    };
    out.push(EngineMessage::WorldEvent {
        event_id: event.event_id(),
        kind: event.kind.clone(),
        actor_id,
        target_id: event.target_id.clone(),
        item_id: event.item_id.clone(),
        quantity: event.quantity,
        recipient_ids: event.recipient_ids.clone(),
        text: event.text.clone(),
    });
}

/// Only the cloud voice can whisper.
fn takes_directions(config: &EngineConfig, voice: TtsBackendKind) -> bool {
    config.voice_directions && voice == TtsBackendKind::Cloud
}

/// The config- and asset-derived half of a world: the ablation switches, the
/// measurement levers, the area adjacency and any host-supplied fact packs.
/// Applied once by [`Engine::new`] and again by [`Engine::restore`], since a
/// checkpoint carries none of it.
fn bind_world(world: &mut World, config: &EngineConfig, diagnostics: &mut Vec<String>) {
    // The chalk (`features/implemented/chalking_the_walls.md`). Nothing to seed — the
    // walls start bare and stay bare until a hand writes — so this is only
    // the ablation switch and the decay dial reaching the world.
    world.marks_enabled = config.marks_enabled;
    world.mark_kinds = config.mark_kinds;
    world.marks.decay_scale = config.marks_decay_scale;
    world.voice_directions = takes_directions(config, config.tts_selected);
    // The knowledge layer (`features/knowledge_and_rumor/`). The catalog is
    // embedded, so this is the switch and any host-supplied quest packs.
    world.knowledge_enabled = config.knowledge_enabled;
    // Which named areas a garbled place may become, off the **live** map — the
    // catalog is an `include_str!` asset with one lifecycle and must not
    // acquire a world-dependent one. Empty in every world with an empty
    // `AreaMap`, so a place garble is a no-op in the frozen fixtures.
    world.area_adjacency = Arc::new(crate::knowledge::AreaAdjacency::build(&world.area_map));
    // The two measurement levers, and the only place either is read into the
    // world. `pollen_flat` replaces the table; `pollen_no_salience` deletes the
    // factor from the roll expression — and the second is the baseline the
    // first must reproduce, so they are deliberately not one flag.
    world.pollen_no_salience = config.pollen_no_salience;
    if config.pollen_flat {
        world.salience = Arc::new(crate::knowledge::SalienceTable::flat());
    }
    if config.knowledge_enabled {
        let mut catalog = (*world.fact_catalog).clone();
        for pack in &config.fact_packs {
            match catalog.extend_from_json(pack) {
                Ok(added) => {
                    diagnostics.push(format!("[knowledge] a fact pack added {added} rows"))
                }
                Err(error) => {
                    diagnostics.push(format!("[knowledge] a fact pack was refused: {error}"))
                }
            }
        }
        world.fact_catalog = Arc::new(catalog);
    }
}

/// The config as the engine keeps it, with its two clamps applied.
fn settle(config: EngineConfig) -> EngineConfig {
    EngineConfig {
        sound_cooldown_seconds: config
            .sound_cooldown_seconds
            .clamp(0.0, MAX_SOUND_COOLDOWN_SECONDS),
        stt_stream_grace_seconds: config
            .stt_stream_grace_seconds
            .max(MIN_STT_STREAM_GRACE_SECONDS),
        ..config
    }
}

/// A run that *starts* on the local voice warms it now, not inside the cast's
/// first line (`server.py:594-599`). Without this the Pocket model load lands
/// in the first `submit`, and a slow enough cold start can outlast the floor's
/// failsafe deadline and drop the line's audio.
fn warm(mut tts: Box<dyn Tts>, selected: TtsBackendKind) -> Box<dyn Tts> {
    if selected == TtsBackendKind::Local {
        tts.warm(TtsBackendKind::Local);
    }
    tts
}

fn scheduler_message(event: SchedulerEvent) -> EngineMessage {
    match event {
        SchedulerEvent::Status(status) => EngineMessage::Status(status),
        SchedulerEvent::Diagnostic(line) => EngineMessage::Diagnostic(line),
        SchedulerEvent::PromptExchange {
            actor_id,
            actor_name,
            prompt,
            answer,
            duration_seconds,
            error,
        } => EngineMessage::PromptExchange {
            actor_id,
            actor_name,
            prompt,
            answer,
            duration_seconds,
            error,
        },
    }
}

fn command_failure(request_id: &str, code: CommandErrorCode, message: &str) -> EngineMessage {
    EngineMessage::CommandResult {
        request_id: request_id.to_string(),
        success: false,
        error_code: Some(code.as_str().to_string()),
        message: truncate_chars(message, MAX_COMMAND_MESSAGE_CHARS),
    }
}

/// Python's `message[:300]` — Unicode scalar values, not bytes (D11).
fn truncate_chars(value: &str, limit: usize) -> String {
    match value.char_indices().nth(limit) {
        Some((index, _)) => value[..index].to_string(),
        None => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_truncation_counts_characters_not_bytes() {
        // 300 two-byte characters are 600 bytes; slicing by bytes would cut the
        // message in half (and could split a code point).
        let long = "é".repeat(400);
        assert_eq!(
            truncate_chars(&long, MAX_COMMAND_MESSAGE_CHARS)
                .chars()
                .count(),
            MAX_COMMAND_MESSAGE_CHARS
        );
        assert_eq!(truncate_chars("short", MAX_COMMAND_MESSAGE_CHARS), "short");
    }

    #[test]
    fn capabilities_derive_the_summary_flags() {
        let capabilities = Capabilities::new(true, false, true, false, false, TtsBackendKind::Off);
        assert!(capabilities.stt, "local STT alone makes STT available");
        assert!(!capabilities.tts);
        assert_eq!(Capabilities::default().tts_selected, TtsBackendKind::Off);
    }

    /// npc_bodies M2 purity contract: the deliberate offer verbs hold both
    /// parties for the exchange, but the round's presentation-only `sale`
    /// must never trip the handoff (no interrupt, no NPC-exchange warmth, and —
    /// because `flush` only nudges the scheduler for sounds — no turn either).
    #[test]
    fn sale_is_not_a_handoff_kind() {
        assert!(is_handoff_kind("offer_item"));
        assert!(is_handoff_kind("accept_offered_item"));
        assert!(!is_handoff_kind("sale"));
        assert!(!is_handoff_kind("decline_offer"));
        assert!(!is_handoff_kind("retract_offer"));
        assert!(!is_handoff_kind("eat"));
    }
}
