//! `cathedral-headless` — the terminal tick loop (`main.py`), plus `kimi.py`.
//!
//! Same contract as the Python prototype: stdout carries the transcript, the
//! final world state and the run cost; stderr carries diagnostics (and, with
//! `-v`, the full prompts and raw replies). `make sim`-style piping keeps
//! working.
//!
//! Two deliberate divergences from `main.py`, both decided in ARCHITECTURE:
//!
//! * **D5 — scheduler semantics, not the prototype's turn loop.** The turns run
//!   through the real [`Engine`]: `wait` never reaches the transcript, presented
//!   percepts are absorbed only on success, a provider failure backs off and
//!   retries instead of crashing the process, and an NPC's speech holds the
//!   conversation floor. `main.py` did none of that; it had its own, simpler
//!   loop that drifted from the sidecar's.
//! * **A virtual clock.** The engine is clock-free, so `now` is a plain `f64`
//!   this loop advances itself: the inter-turn delay and the floor's reading
//!   pauses cost sim seconds, not wall-clock seconds. A six-tick offline run is
//!   instant.
//!
//! The clock is also what separates a turn's *submission* from its
//! *application*: applying a reply sets `next_turn_at = now + turn_delay`, so
//! with a non-zero delay the same poll cannot also submit the next turn. That is
//! what lets the loop below print `== tick n: Name ==` before the lines it
//! produced, one turn at a time.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, hash_map::DefaultHasher},
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::ExitCode,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use cathedral_backends::{
    BackendEvent, BackendRuntime, BackendsConfig, BackendsHandle, BackendsOptions, Environment,
    HttpCognition, LlmClient, LlmError, UsageLedger,
    config::{DEFAULT_DOTENV_PATH, DEFAULT_WORKERS_DIR},
    save,
    world_data::load_world_seed_with_knowledge,
};
use cathedral_sim::{
    ActorId, AreaMap, Capabilities, Cognition, CognitionBusy, Completion, CuriosityConfig,
    DEFAULT_VIEW_CONE_DEGREES, Engine, EngineCommand, EngineConfig, EngineMessage, FakeCognition,
    IdleCognitionMode, MAX_MOVEMENT_CATCHUP_SLICES, MOVEMENT_TICK_SECONDS, NavData,
    NightOfficeConfig, NullSight, NullTranscription, NullTts, Office, PlayerKnowledge, PromptEnv,
    RequestId, ShelterMap, SoundCatalog, StageConfig, StatusKind, TtsBackendKind, Vec3,
    WeatherConfig, WeatherMode, World, WorldClock, WorldSeed, WorldTime,
    agreements::{Agreement, AgreementState},
    engine::{
        DEFAULT_MAXIMUM_BACKOFF_SECONDS, DEFAULT_NIGHT_BRIGHTNESS, DEFAULT_SECONDS_PER_DAY,
        DEFAULT_SOUND_COOLDOWN_SECONDS, DEFAULT_STT_STREAM_GRACE_SECONDS,
    },
    inquiry::Inquiry,
    llm_turn_order,
    orders::OrderState,
    rooms::ROOMS_JSON,
    work::Work,
};
use clap::{Parser, ValueEnum};

#[path = "cathedral_headless/carts.rs"]
mod carts;
#[path = "cathedral_headless/costs.rs"]
mod costs;

/// The player id every seed world must carry.
const PLAYER_ID: &str = "player";
/// Sim seconds one pump advances the virtual clock by. Small enough that the
/// floor's reading pause (3-10 s) resolves in a handful of polls, large enough
/// that no loop below spins.
const CLOCK_STEP_SECONDS: f64 = 0.5;
/// The loop separates submit-poll from apply-poll by the inter-turn delay, so
/// it must never be zero here (see the module docs). `NPC_TURN_DELAY_SECONDS=0`
/// is honored as "as fast as the sim allows", not as "collapse two turns into
/// one poll".
const MIN_TURN_DELAY_SECONDS: f64 = 0.001;
/// Sim-clock guard: a turn that neither submits nor applies within this many
/// virtual seconds is a bug in the pump, not a slow provider.
const MAX_SIM_SECONDS_PER_PHASE: f64 = 600.0;
/// Wall-clock guard on a real provider call (the per-attempt timeout is 45 s and
/// there is one retry, so this only fires if the backend never answers at all).
const COMPLETION_TIMEOUT: Duration = Duration::from_secs(180);

/// The two cities have the same houses and streets on the same plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum City {
    /// the city on level ground
    Level,
    /// the city that climbs from the river to the cathedral
    Terraces,
}

impl City {
    /// Where the game keeps this city's own files, below `world/` and below `saves/`.
    fn below(self, directory: &Path) -> PathBuf {
        match self {
            Self::Level => directory.to_path_buf(),
            Self::Terraces => directory.join("terraces"),
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "cathedral-headless",
    about = "Tick-loop demo: characters take turns acting on a town square."
)]
struct Args {
    /// number of turns to run (default 6)
    #[arg(short = 't', long, default_value_t = 6)]
    ticks: u32,

    /// dump prompts and raw replies to stderr
    #[arg(short = 'v', long)]
    verbose: bool,

    /// offline scripted cognition: no provider, no network, no API key
    #[arg(long)]
    fake: bool,

    /// developer mode: seed the player with all ambient names too
    #[arg(long)]
    know_everybody: bool,

    /// add N generated ambient citizens spread over the walkable city (0..=20000)
    ///
    /// The terminal twin of `config.ron: smart_actors.extra_ambient_npcs` — the
    /// way to see what a crowd costs the *simulation* (enrolment, the round,
    /// perception, the snapshot) with no renderer in the way. Needs a nav
    /// graph under `--assets`; without one there is nowhere walkable to stand
    /// anybody and the count is refused.
    #[arg(long, default_value_t = 0, value_name = "N")]
    extra_ambient: u32,

    /// gate idle turns on the player's neighborhood, as the game does
    ///
    /// Off by default: the terminal's player never moves, so an ungated
    /// rotation is what makes a six-tick run visit six different people. Turn it
    /// on when the gate itself is what you are testing.
    #[arg(long)]
    stage: bool,

    /// also require news for an idle turn, as the game does (implies --stage)
    ///
    /// This is the cost gate: with it, a tick spent on a cast with nothing to
    /// react to buys no prompt at all. A run that ends early with fewer turns
    /// than you asked for is the feature working — nobody had anything to say.
    #[arg(long)]
    news: bool,

    /// also let character decide who speaks first, as the game does (implies --news)
    ///
    /// Roughly four in five people you walk past keep their thoughts to
    /// themselves; the beggars and the hawkers do not. It gates *initiative*
    /// only — a `say` addressed to an aloof NPC is answered exactly as before.
    #[arg(long)]
    curiosity: bool,

    /// LLM provider override (moonshot | openai); beats LLM_PROVIDER
    #[arg(long)]
    provider: Option<String>,

    /// model override; beats LLM_MODEL
    #[arg(long)]
    model: Option<String>,

    /// send FILE as the whole prompt and print the reply (the old `kimi.py`)
    #[arg(long, value_name = "FILE")]
    one_shot: Option<PathBuf>,

    /// broadcast one player utterance from the spawn before the run starts
    ///
    /// The terminal has no microphone, so this is the way to poke the cast into
    /// reacting — pairs with `--fake`, whose scripted cast waves back when asked
    /// (`--say "please wave at me"`), so the gesture path prints its transcript
    /// line (`Conny waves at You`) in an offline run.
    #[arg(long, value_name = "TEXT")]
    say: Option<String>,

    /// offer the model `how`, as the game does while the cloud voices speak
    ///
    /// Nothing is heard here: `-v` shows the prompt and what the model answers
    /// (`features/implemented/roster_regi.md`).
    #[arg(long)]
    voice_directions: bool,

    /// set a body carriage status on a character after the world loads,
    /// repeatable: `--status Ilse=drunkenness:0.8` (`features/npc_bodies.md` §8)
    ///
    /// The stand-in for the ale the sim does not model yet — nothing makes
    /// anyone drunk — so a drunk or weary carriage can be poked in for a
    /// transcript or a `--trace-positions` walk. NAME resolves by display name
    /// first, then by actor id (`--status p006v=weariness:1`). Kinds:
    /// drunkenness, weariness, urgency; value is a 0..=1 float. (The sim writes
    /// `urgency` itself on the poop clock, `features/extra_pockets.md` M3 — this
    /// only forces it.) A handle matching nobody is a stderr diagnostic, not a
    /// fault. Sits beside `--say` as a pre-run poke.
    #[arg(long, value_name = "NAME=KIND:VALUE")]
    status: Vec<String>,

    /// real seconds per game day (24× default is one game day per real hour)
    #[arg(long, default_value_t = DEFAULT_SECONDS_PER_DAY, value_name = "SECONDS")]
    seconds_per_day: f64,

    /// which office the run opens on (watch|kindling|dayspring|high_wick|waning|lamplight|snuffing)
    #[arg(long, default_value = "dayspring", value_name = "OFFICE")]
    start_office: String,

    /// which day the run opens on; day 0 is a Bellday, 2 a Highmarket
    #[arg(long, default_value_t = 0, value_name = "DAY")]
    start_day: i64,

    /// force a weather kind, or use `timeline` (clear|broken|overcast|fog|drizzle|rain|downpour|storm)
    #[arg(long, default_value = "timeline", value_name = "KIND")]
    weather: String,

    /// instead of taking turns, watch the clock advance this many game days,
    /// printing each office as its bell rings
    #[arg(long, default_value_t = 0.0, value_name = "DAYS")]
    watch_clock: f64,

    /// with `--watch-clock`, press the game's T key at these seconds of the run
    /// (1x, 10x, 60x, and 1x again): `--press-time 2.1,2.6,14.9` goes through a
    /// morning as a drive script of the game does
    #[arg(long, value_delimiter = ',', value_name = "SECONDS")]
    press_time: Vec<f64>,

    /// directory holding prompts/, sounds/ and world/
    #[arg(long, default_value = "assets", value_name = "DIR")]
    assets: PathBuf,

    /// which city's streets the cast walks, as `config.ron: city` chooses in the game
    ///
    /// The default is the one that the game opens in.
    #[arg(long, value_enum, default_value_t = City::Terraces, value_name = "CITY")]
    city: City,

    /// directory holding characters/ and core_lore/; defaults beside assets/
    #[arg(long, value_name = "DIR")]
    lore: Option<PathBuf>,

    /// print each mover's position on the transcript stream as it walks
    ///
    /// One `[pos]` line per moved actor per poll, so you can watch the daily
    /// round walk the cast about their errands. Needs a nav graph under
    /// `--assets`; without one nobody moves and nothing prints.
    #[arg(long)]
    trace_positions: bool,

    /// watch the M3 water round: a `[water]` census each tick, and a `[water]`
    /// line per draw as a keeper works a curb. Pairs well with `--watch-clock`
    /// (turn-free) or a long `--fake -t` run. Needs a nav graph under `--assets`.
    #[arg(long)]
    trace_water: bool,

    /// watch the M4 daily round: a `[census]` line each time an office rings,
    /// counting who is home, at their post, walking, or left in the street, and
    /// which posts are populated. Read a full game day with
    /// `--fake --seconds-per-day 120 -t 130 --census-by-area` (or `--watch-clock 1`).
    #[arg(long)]
    census_by_area: bool,

    /// Measure actual displacement and movement causes separately for the
    /// generated crowd and authored cast. Emits `[motion]` JSON at the census
    /// cadence. Uses 0.05 s polls in watch-clock mode (normal movement/needs/
    /// clock relationship); does not shorten the game day or enable debug scale.
    #[arg(long)]
    trace_motion: bool,

    /// with `--watch-clock`, count what each poll does, in 0.05 s polls: a `[work]` line
    /// with the copies made of the world, the searches for a way, and the allocations
    ///
    /// Counts and not times, so a poll that would be a long frame in the game is found on
    /// a busy machine too. A `[work-state]` line every ten seconds shows whether two builds
    /// play the same city: `hash` is the whole city as a save keeps it, and `told` everything
    /// that the host has been told since the run began, in the order it was told.
    #[arg(long)]
    trace_work: bool,

    /// with `--watch-clock`, poll so many times a second, as the game does in every picture, and
    /// tell the time that it took: a `[cost]` line for each part of a poll, in ms
    ///
    /// Most polls of a game are between two steps of the city, so the median is what a picture costs
    /// without one, and the 95th percentile what it costs with one.
    #[arg(long, value_name = "POLLS")]
    frame_rate: Option<f64>,

    /// with `--watch-clock`, tell whom the wagon of a road party goes through, in 0.05 s
    /// polls: a `[cart]` line for each, and a `[carts]` line at the end with how many
    ///
    /// Brede's wagon is in the city on a Highmarket (day 2) and a Fourth, the Lantern
    /// Road's on a Second, a Fifth and a Lowmarket (day 5), from Dayspring to Lamplight.
    #[arg(long)]
    trace_carts: bool,

    /// how many `--census-by-area` samples a watched game day takes (default 16).
    ///
    /// Sixteen is one sample every 1.5 game hours, which reads a *day* well and
    /// an *office crossing* not at all: a tide that sets off over 45 game
    /// minutes and walks itself off in 40 lands inside one sample. Raise it to
    /// watch a bell — `--census-per-day 96` is a sample every quarter of a game
    /// hour, which is what `give_the_crowd_somewhere_to_be.md` M5 was measured
    /// with. Costs one O(enrolled) count per sample and nothing else.
    #[arg(long, default_value_t = 16.0)]
    census_per_day: f64,

    /// watch the food & items M2 hunger census: a `[food]` line counting who is
    /// fed, hungry or famished, the mean gauge, and the coin held. Pairs with
    /// `--watch-clock 1` to see hunger climb through the morning and collapse at
    /// High Wick (the hearth). Needs a nav graph under `--assets`.
    #[arg(long)]
    trace_food: bool,

    /// run the Night Office: the second cognition lane (movement M6)
    ///
    /// Majors reflect individually at their own bedtimes, the Minors are
    /// batched one prompt per ward at the curfew, and the ambient cast's
    /// evenings are re-rolled in code for nothing. Roughly 39 provider calls a
    /// game day, so pair it with `--fake` unless you mean to spend them. The
    /// `[night]` lines ride stderr with the rest of the diagnostics; `--watch-clock 1`
    /// is the turn-free way to see a whole night pass.
    #[arg(long)]
    night_office: bool,

    /// mark somebody as owing, so the ward chalks their door, repeatable:
    /// `--owe "Ede Clove"` (`features/implemented/chalking_the_walls.md` M1)
    ///
    /// A cross is chalked off an aged, unsettled restitution notice, and
    /// raising one is an LLM's judgement — so an offline run cannot otherwise
    /// reach the door, the counter or the refusal. This raises the same notice
    /// `raise_notice` does, back-dated past the age gate; everything after it
    /// is the real code. NAME resolves by display name first, then by actor
    /// id. A handle matching nobody is a stderr diagnostic, not a fault.
    #[arg(long, value_name = "NAME")]
    owe: Vec<String>,

    /// Multiply the chalk decay (`features/implemented/chalking_the_walls.md`). A cross
    /// weathers over nine game days at `1.0`, which no `-t 12` run will ever
    /// see; `--marks-decay-scale 200` washes one off inside a short run so the
    /// re-chalk and the wash-off are both observable in one transcript.
    #[arg(long, default_value_t = 1.0)]
    marks_decay_scale: f64,

    /// load an extra authored fact pack (repeatable): --facts quest/pack.json
    ///
    /// The seam a quest uses instead of editing assets/world/facts.json. Read
    /// here and passed to the engine as text; the sim never touches the disk.
    #[arg(long, value_name = "FILE")]
    facts: Vec<PathBuf>,

    /// load a case pack (repeatable): --cases assets/world/dev_cases.json
    ///
    /// Fact rows, the retellings already abroad and the inquiries about them
    /// (`cathedral_sim::inquiry`). Unlike `--facts` this seam is strict: a pack
    /// naming somebody, somewhere or something this world lacks stops the run
    /// with the reason.
    #[arg(long, value_name = "FILE")]
    cases: Vec<PathBuf>,

    /// print one line per (holder, fact) after the world loads, each carrying
    /// the sentence that holder reads
    ///
    /// The whole of what `features/knowledge_and_rumor/` M1 built, in one
    /// command and with no provider: the own/said split, the hop rung, and the
    /// unknown-people rule where a holder has not been told the subject's name.
    #[arg(long)]
    trace_knowledge: bool,

    /// print a `[pollen]` census per topic each sample: carriers per ward, wards
    /// reached, crossings out of the mint ward, store bytes. The cadence band's
    /// instrument (`features/knowledge_and_rumor/plan/02_numbers.md`).
    #[arg(long)]
    trace_pollen: bool,

    /// how many `--trace-pollen` samples a watched game day takes (default 24)
    ///
    /// The crossing tally undercounts when somebody passes through a ward
    /// between samples, so raise it to 48 — one per stir — for a cadence
    /// measurement.
    #[arg(long, default_value_t = 24.0)]
    pollen_per_day: f64,

    /// plant one authored fact per topic at a named place, so nine bands can be
    /// measured in one run: `--pollen-seed "The Wickmarket"`
    ///
    /// The measurement pack, not shipped content. All nine share one seeded set
    /// of four mouths and one clock stamp, because the slow end is a `Craft`
    /// fact minted beside a `Bed` one at the same hour by the same mouth.
    #[arg(long, value_name = "PLACE")]
    pollen_seed: Option<String>,

    /// after `--pollen-seed`, put the pack's nine rows into EVERY ward's air at
    /// full heat, so the 20,000 cost guard measures a saturated roll load and
    /// not two authored facts (`02_numbers.md` §6). Never for a band measurement.
    #[arg(long)]
    pollen_saturate: bool,

    /// the watch-clock step, in real seconds, while `--trace-pollen` is on
    /// (default 0.4 = `MAX_MOVEMENT_CATCHUP_SLICES` × `MOVEMENT_TICK_SECONDS`,
    /// the most walking one poll can realise). The cost guard passes 3 — it does
    /// not measure crossings, and 9,000 polls at 179 ms is 27 minutes.
    #[arg(long, default_value_t = 0.4)]
    pollen_step: f64,

    /// run with every salience band and multiplier at 1.0 — the identity run
    #[arg(long)]
    pollen_flat: bool,

    /// run with the salience factor removed from the roll expression entirely —
    /// the baseline `--pollen-flat` must reproduce, field for field
    #[arg(long)]
    pollen_no_salience: bool,

    /// continue from the game's save SLOT instead of a fresh world
    ///
    /// Read from `saves/terraces/SLOT.save`, or from `saves/SLOT.save` with
    /// `--city level`.
    ///
    /// Restored as the game's own load restores it: nothing is installed, and
    /// the run goes on from the save's time and weather. Save the slot at 1×:
    /// it keeps the T key's scale, while `--watch-clock` counts days of this
    /// run's own 3600 s clock. Refused beside the flags that shape or poke a
    /// fresh world (`--cases`, `--extra-ambient`, `--know-everybody`,
    /// `--seconds-per-day`, `--start-day`, `--start-office`, `--weather`,
    /// `--say` from the spawn, `--trace-knowledge`, `--pollen-seed`), which a
    /// restore would silently ignore or overwrite. `--facts` stays: the catalog
    /// is not saved, so a slot made with a fact pack needs it again.
    #[arg(
        long,
        value_name = "SLOT",
        conflicts_with_all = [
            "trace_knowledge",
            "pollen_seed",
            "say",
            "extra_ambient",
            "know_everybody",
            "cases",
            "seconds_per_day",
            "start_day",
            "start_office",
            "weather",
        ]
    )]
    load: Option<String>,

    /// with `--watch-clock`, check after every poll that the city stays
    /// coherent, and exit non-zero if it does not
    ///
    /// No order left where it stands for over a game day, nothing in two
    /// places, no matter or decided agreement put back, no agreement decided
    /// twice. The step is capped at 0.4 s, the most walking one poll can
    /// realise, so escorts and errands are really walked. Ends with a
    /// `[coherence]` line and up to ten `[coherence] FAULT` lines.
    #[arg(long)]
    coherence: bool,
}

/// Counts what is allocated, for `--trace-work`: most of what a needless copy costs.
struct Counting;
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOCATOR: Counting = Counting;

// SAFETY: every call goes on to the system's own allocator as it came.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(at, layout, size) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        unsafe { System.dealloc(at, layout) }
    }
}

/// The whole city in one number, as a save would keep it.
fn state_hash(engine: &Engine, now: f64) -> u64 {
    let saved = serde_json::to_vec(&engine.checkpoint(now)).expect("a checkpoint encodes");
    let mut hasher = DefaultHasher::new();
    saved.hash(&mut hasher);
    hasher.finish()
}

/// Every message of a run in one number, by what `Debug` says of it: that leaves nothing out,
/// and a float to its last bit.
struct Told(DefaultHasher);

impl Told {
    fn hear(&mut self, message: &EngineMessage) {
        use std::fmt::Write;
        write!(self, "{message:?}").expect("a hasher takes everything");
    }
}

impl std::fmt::Write for Told {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.0.write(text.as_bytes());
        Ok(())
    }
}

fn main() -> ExitCode {
    let args = Args::parse();

    let mut environment = Environment::from_process(Some(Path::new(DEFAULT_DOTENV_PATH)));
    // A flag outranks the environment; absent, the environment outranks the
    // provider default (llm-headless.md §3.3).
    if let Some(provider) = &args.provider {
        environment.set("LLM_PROVIDER", provider.clone());
    }
    if let Some(model) = &args.model {
        environment.set("LLM_MODEL", model.clone());
    }
    let options = BackendsOptions {
        dotenv_path: Some(PathBuf::from(DEFAULT_DOTENV_PATH)),
        workers_dir: PathBuf::from(DEFAULT_WORKERS_DIR),
        uv_binary: "uv".to_string(),
        fake_mode: args.fake,
    };
    let config = BackendsConfig::resolve(&environment, &options);

    if let Some(path) = &args.one_shot {
        return one_shot(path, &config);
    }
    match run(&args, config) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The catalog ids the M3 water round emits, so `--trace-water` can pick a draw
/// out of the general sound stream.
fn is_water_sound(sound_id: &str) -> bool {
    matches!(
        sound_id,
        "draw_water" | "chain_windlass" | "pour_trough" | "pail_clatter"
    )
}

/// Parse one `--status NAME=KIND:VALUE` spec (`features/npc_bodies.md` §8). The
/// name may contain spaces or `:` (only the last `:` splits kind from value);
/// the kind is a `StatusKind` wire word, the value a `0..=1` float.
fn parse_status_flag(spec: &str) -> Result<(String, StatusKind, f64), String> {
    let (name, rest) = spec.split_once('=').ok_or_else(|| {
        format!("--status `{spec}` must be NAME=KIND:VALUE, e.g. Ilse=drunkenness:0.8")
    })?;
    let (kind_word, value_word) = rest.rsplit_once(':').ok_or_else(|| {
        format!("--status `{spec}` must be NAME=KIND:VALUE, e.g. Ilse=drunkenness:0.8")
    })?;
    if name.is_empty() {
        return Err(format!("--status `{spec}` names nobody"));
    }
    let kind = StatusKind::from_wire(kind_word).ok_or_else(|| {
        format!(
            "--status `{spec}`: unknown kind `{kind_word}` (try drunkenness, weariness, urgency)"
        )
    })?;
    let value = match value_word.parse::<f64>() {
        Ok(value) if value.is_finite() && (0.0..=1.0).contains(&value) => value,
        _ => {
            return Err(format!(
                "--status `{spec}`: value must be a number in 0..=1"
            ));
        }
    };
    Ok((name.to_string(), kind, value))
}

/// The text of each `--facts` or `--cases` file, in the order given.
fn read_packs(flag: &str, paths: &[PathBuf]) -> Result<Vec<String>, String> {
    paths
        .iter()
        .map(|path| {
            fs::read_to_string(path)
                .map_err(|error| format!("cannot read {flag} {}: {error}", path.display()))
        })
        .collect()
}

// --------------------------------------------------------------- one-shot mode

/// `kimi.py`: one file in, one raw reply out (llm-headless.md §4).
fn one_shot(path: &Path, config: &BackendsConfig) -> ExitCode {
    let prompt = match fs::read_to_string(path) {
        Ok(prompt) => prompt,
        Err(error) => {
            eprintln!("error: cannot read {}: {error}", path.display());
            return ExitCode::FAILURE;
        }
    };

    // Python raised the configuration error *inside* `complete()`, so a missing
    // key reports as a failed request — same wording, same exit code.
    let client = config
        .llm
        .clone()
        .map_err(LlmError::from)
        .and_then(LlmClient::new);
    let reply = client.and_then(|client| {
        let runtime = BackendRuntime::new()
            .map_err(|error| LlmError::Transport(format!("no runtime: {error}")))?;
        runtime.block_on(client.complete(prompt))
    });

    match reply {
        Ok(reply) => {
            println!("{reply}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: API request failed: {error}");
            ExitCode::FAILURE
        }
    }
}

// ------------------------------------------------------------------- tick loop

fn run(args: &Args, config: BackendsConfig) -> Result<ExitCode, String> {
    if args.coherence && args.watch_clock <= 0.0 {
        return Err("--coherence watches the clock: give it --watch-clock DAYS".to_string());
    }
    let lore = args.lore.clone().unwrap_or_else(|| {
        args.assets
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("lore")
    });
    let assets = Assets::load(
        args.city,
        &args.assets,
        &lore,
        args.know_everybody,
        args.extra_ambient,
    )?;

    // Fake cognition needs no provider and no key; a real run needs both, and a
    // scheduler with nothing to call would simply never take a turn.
    let (cognition, brain): (Box<dyn Cognition>, Brain) = if args.fake {
        let fake = Shared::new(FakeCognition::new());
        (Box::new(fake.clone()), Brain::Fake(fake))
    } else {
        if let Err(error) = &config.llm {
            return Err(error.to_string());
        }
        let handle = BackendsHandle::start(config.clone(), None)
            .map_err(|error| format!("could not start the backends: {error}"))?;
        let http = Shared::new(handle.cognition());
        (
            Box::new(http.clone()),
            Brain::Http {
                handle: Box::new(handle),
                http,
            },
        )
    };

    let turn_delay_seconds = config.npc_turn_delay_seconds.max(MIN_TURN_DELAY_SECONDS);
    let (player_spawn, player_yaw) = assets.player_spawn();
    let start_office = Office::from_config_name(&args.start_office).ok_or_else(|| {
        format!(
            "unknown --start-office `{}` (try watch, kindling, dayspring, high_wick, waning, lamplight, snuffing)",
            args.start_office
        )
    })?;
    let clock = WorldClock::new(
        args.seconds_per_day,
        start_office,
        args.start_day,
        DEFAULT_NIGHT_BRIGHTNESS,
    );
    // A quest's own fact rows (`features/knowledge_and_rumor/`) and case packs.
    // Read here because the sim never touches the filesystem — it takes the
    // JSON as text.
    let fact_packs = read_packs("--facts", &args.facts)?;
    let case_packs = read_packs("--cases", &args.cases)?;
    let engine_config = engine_config(
        args,
        &assets,
        clock,
        turn_delay_seconds,
        fact_packs,
        case_packs,
    )?;
    let capabilities = Capabilities::new(true, false, false, false, false, TtsBackendKind::Off);
    // A slot goes on from the time it was saved at; a fresh world starts at 0.
    let (mut engine, now) = match &args.load {
        Some(slot) => {
            let saves = args.city.below(Path::new("saves"));
            let game = save::read_slot(&saves, slot).map_err(|error| {
                // Here a flag chooses the city.
                save::saved_elsewhere(&saves, slot).map_or(error, |other| {
                    format!(
                        "slot {slot} was saved in {}: add `--city {}`",
                        other.told, other.name
                    )
                })
            })?;
            let (now, label) = (game.checkpoint.now, game.checkpoint.label.clone());
            let engine = Engine::restore(
                game.checkpoint,
                engine_config,
                assets.areas,
                assets.catalog,
                assets.prompts,
                cognition,
                Box::new(NullTranscription),
                Box::new(NullTts),
                Box::new(NullSight),
                capabilities,
            )
            .map_err(|error| format!("slot {slot}: {error}"))?;
            println!("[load] slot {slot}: {label}");
            (engine, now)
        }
        None => {
            let engine = Engine::new(
                engine_config,
                &assets.seed,
                assets.areas,
                assets.catalog,
                assets.prompts,
                cognition,
                Box::new(NullTranscription),
                Box::new(NullTts),
                Box::new(NullSight),
                capabilities,
                (player_spawn, player_yaw),
                0,
                0.0,
            )
            .map_err(|error| error.to_string())?;
            (engine, 0.0)
        }
    };
    if std::env::var_os("CATHEDRAL_NO_VISITS").is_some() {
        println!("[visits] CATHEDRAL_NO_VISITS: the extra residents stay at their places");
        engine.keep_residents_home();
    }
    if std::env::var_os("CATHEDRAL_NO_MUSIC").is_some() {
        println!("[music] CATHEDRAL_NO_MUSIC: nobody plays");
        engine.stop_the_music();
    }
    engine.world_mut().voice_directions = args.voice_directions;

    let mut runner = Runner {
        engine,
        brain,
        now,
        verbose: args.verbose,
        printed_lines: 0,
        provider_failed: false,
        requires_news: args.news || args.curiosity,
        last_office: None,
        trace_positions: args.trace_positions,
        trace_water: args.trace_water,
        census_by_area: args.census_by_area,
        trace_motion: args.trace_motion,
        trace_work: args.trace_work,
        frame_rate: args.frame_rate,
        trace_carts: args.trace_carts,
        press_time: args.press_time.clone(),
        coherence: args.coherence,
        census_per_day: args.census_per_day,
        trace_food: args.trace_food,
        trace_pollen: args.trace_pollen,
        pollen_per_day: args.pollen_per_day,
        pollen_step: args.pollen_step,
        tally: cathedral_sim::knowledge::pollen::CrossingTally::new(&[]),
    };
    // What the city knows, before anybody has taken a turn
    // (`features/knowledge_and_rumor/`). Deterministic and provider-free: the
    // store was seeded at construction, and every line is rendered through the
    // same `render_line` a sheet uses, so this *is* the sheet's own words.
    if args.trace_knowledge {
        // The store is seeded at construction, but `world.current_time` is
        // published by the *first poll's* `ring_offices` — so a trace taken
        // before the tick loop would render `{day}` as "a long while back" on a
        // fact dated today, which is not what any sheet in this run will say.
        // Publish exactly the value that first poll will (the same clock, at the
        // same `now`); it overwrites this unconditionally, and the bell catch-up
        // reads `last_clock_now`, not this field, so nothing is skipped.
        runner.engine.world_mut().current_time = Some(clock.at(runner.now));
        for line in runner.engine.knowledge_lines() {
            println!("{line}");
        }
    }
    // The cadence pack (`--pollen-seed`), planted before the first tick so the
    // mint is *at* the starting bell — the phase `02_numbers.md` §4 states both
    // ends of the band from.
    //
    // `current_time` is published by the first poll's `ring_offices`, and the pack
    // needs it twice: `install_fact` stamps `minted_game_days` from it, and an
    // unstamped fact never cools, which would make every warm life in the
    // derivation infinite and the slow end unmeasurable. So publish exactly the
    // value that first poll will (the same clock, at the same `now`), as
    // `--trace-knowledge` does above; the poll overwrites it unconditionally.
    if let Some(place) = args.pollen_seed.clone() {
        runner.engine.world_mut().current_time = Some(clock.at(runner.now));
        match runner.engine.seed_pollen_pack(&place, runner.now) {
            Ok((keys, line)) => {
                println!("{line}");
                // Saturation is a **cost** lever, never a band one: nine rows in
                // every ward's air is what makes the 20,000 guard measure a real
                // roll load instead of two authored facts.
                if args.pollen_saturate {
                    let game_days = Some(clock.game_days(runner.now));
                    let world = runner.engine.world_mut();
                    for key in &keys {
                        for ward in cathedral_sim::PlanningWard::ALL {
                            cathedral_sim::knowledge::pollen::debug_seed_air(
                                world, ward, *key, game_days,
                            );
                        }
                    }
                    // And `live` to its cap with standing filler rows nobody
                    // holds, so the O(live) walk in the deposit phase runs at
                    // the length it is bounded at (`02_numbers.md` §6) and not
                    // at the eleven rows a pack and two authored facts make.
                    let filled = cathedral_sim::knowledge::mint::fill_live_for_measurement(
                        world,
                        player_spawn,
                        game_days,
                    );
                    println!(
                        "[pollen] saturated: {} rows in every ward's air, {} filler facts \
                         to a live store of {}",
                        keys.len(),
                        filled,
                        world.knowledge.len()
                    );
                }
                runner.tally = cathedral_sim::knowledge::pollen::CrossingTally::new(&keys);
            }
            // A place that does not resolve is a diagnostic and not a fault,
            // exactly as `--owe` and `--status` already are.
            Err(error) => eprintln!("warning: --pollen-seed: {error}"),
        }
    }
    // One player utterance before the run, so an offline cast can be poked into
    // reacting (a wave, a reply) with no microphone in the loop.
    if let Some(text) = args.say.clone() {
        runner.pump(vec![EngineCommand::PlayerSay {
            request_id: "headless-say".to_string(),
            text,
            position_m: player_spawn,
            spatial_seq: 1,
        }]);
    }
    // Body-carriage pokes before the run (npc_bodies M5): each `--status` sets a
    // status on a named character through the same command path the drive-mode
    // `status` action uses. A missing name is a `Diagnostic` on stderr, not a
    // fault, so a typo does not abort the whole run.
    for spec in &args.status {
        let (name, kind, value) = parse_status_flag(spec)?;
        runner.pump(vec![EngineCommand::DebugSetStatus { name, kind, value }]);
    }
    // The debt stand-in, through the same command path the rest of the pokes
    // use, and before the ticks so the first beat of the run finds it.
    for who in &args.owe {
        runner.pump(vec![EngineCommand::DebugOwe { who: who.clone() }]);
    }
    if args.watch_clock > 0.0 {
        runner.watch_clock(args.watch_clock, clock.seconds_per_day())?;
    } else {
        runner.run_ticks(args.ticks)?;
    }
    runner.print_final_state();
    runner.print_cost();

    Ok(match runner.provider_failed {
        // A provider that failed at least once did not produce the run that was
        // asked for, even though the scheduler retried around it.
        true => ExitCode::FAILURE,
        false => ExitCode::SUCCESS,
    })
}

/// The engine's settings for this run, the same for a fresh world and a
/// loaded one: everything but the world comes from the flags.
fn engine_config(
    args: &Args,
    assets: &Assets,
    clock: WorldClock,
    turn_delay_seconds: f64,
    fact_packs: Vec<String>,
    case_packs: Vec<String>,
) -> Result<EngineConfig, String> {
    let weather_mode = WeatherMode::from_config_name(&args.weather).ok_or_else(|| {
        format!(
            "unknown --weather `{}` (try timeline, clear, broken, overcast, fog, drizzle, rain, downpour, storm)",
            args.weather
        )
    })?;
    Ok(EngineConfig {
        player_id: ActorId::from_raw(PLAYER_ID),
        fake_mode: args.fake,
        sounds_enabled: true,
        view_cone_degrees: DEFAULT_VIEW_CONE_DEGREES,
        sound_cooldown_seconds: DEFAULT_SOUND_COOLDOWN_SECONDS,
        turn_delay_seconds,
        maximum_backoff_seconds: DEFAULT_MAXIMUM_BACKOFF_SECONDS,
        // The terminal has no speakers: `Off` also means the floor paces the
        // cast by the reading estimate rather than by audio (floor.rs).
        tts_selected: TtsBackendKind::Off,
        // `--voice-directions` offers them without a voice, once the world is up.
        voice_directions: false,
        // Silence was the plan, so there is nothing to apologize for.
        tts_startup_message: None,
        stt_stream_grace_seconds: DEFAULT_STT_STREAM_GRACE_SECONDS,
        // The terminal has no microphone either: no recording will ever be
        // named, so there is no directory to name it in.
        runtime_dir: PathBuf::new(),
        // `--news` is meaningless ungated, so it implies `--stage` rather
        // than silently doing nothing — and `--curiosity` is meaningless
        // without news for the same reason, so it implies both.
        idle_mode: match args.stage || args.news || args.curiosity {
            true => IdleCognitionMode::Stage,
            false => IdleCognitionMode::All,
        },
        stage: StageConfig::default(),
        idle_requires_news: args.news || args.curiosity,
        idle_curiosity: CuriosityConfig {
            enabled: args.curiosity,
            ..CuriosityConfig::default()
        },
        clock,
        ring_the_offices: true,
        weather: WeatherConfig {
            mode: weather_mode,
            ..WeatherConfig::default()
        },
        shelters: assets.shelters.clone(),
        // Movement and the daily round only exist when a nav graph is present.
        nav: assets.nav.clone(),
        // The second lane, off unless asked for: 39 provider calls a game
        // day is not something a `-t 6` run should buy by accident.
        night_office: NightOfficeConfig {
            enabled: args.night_office,
            ..NightOfficeConfig::default()
        },
        // The pack is always on and costs nothing here — a transcript line
        // only when a dog drifts through somebody's you_see.
        // The chalk costs nothing either — the walls start bare, and a
        // mark reaches a sheet only when a hand has drawn one — so the
        // default stands here too. `--marks-decay-scale` weathers a wall
        // in a short run instead of over nine game days.
        marks_enabled: true,
        mark_kinds: cathedral_sim::marks::MarkKindSwitches::default(),
        marks_decay_scale: args.marks_decay_scale,
        // The knowledge layer (`features/knowledge_and_rumor/`), on by
        // default and inert until something is seeded. The same env lever
        // the game reads, so a cost guard can ablate this binary without a
        // second flag.
        knowledge_enabled: std::env::var_os("CATHEDRAL_NO_KNOWLEDGE").is_none(),
        fact_packs,
        case_packs,
        // The two cadence-measurement levers, and the only way to reach them:
        // neither is a `config.ron` key, so the game host cannot run a
        // measurement table by accident (`02_numbers.md` §5).
        pollen_flat: args.pollen_flat,
        pollen_no_salience: args.pollen_no_salience,
    })
}

/// Where the completions come from.
enum Brain {
    /// Staged synchronously at submit time; drained by the loop.
    Fake(Shared<FakeCognition>),
    /// Answered by a tokio task on the backend channel; the loop blocks on it.
    /// Boxed: the handle owns the runtime and the channel, and dwarfs the fake.
    Http {
        handle: Box<BackendsHandle>,
        http: Shared<HttpCognition>,
    },
}

struct Runner {
    engine: Engine,
    brain: Brain,
    /// The virtual clock. Only this loop moves it.
    now: f64,
    verbose: bool,
    /// How much of `engine.transcript()` has already been echoed.
    printed_lines: usize,
    provider_failed: bool,
    /// Whether a tick that buys no turn is quiescence rather than a stall
    /// (`--news`). Nothing external ever happens in a terminal run — no player
    /// walks past, no bell rings — so a cast that has run out of news has run
    /// out for good, and the run is simply over.
    requires_news: bool,
    /// The last office the clock reported, so the runner prints each bell once
    /// as it rings rather than on every poll.
    last_office: Option<Office>,
    /// `--trace-positions`: echo every mover's pose to the transcript stream.
    trace_positions: bool,
    /// `--trace-water`: echo the water round's census and every draw.
    trace_water: bool,
    /// `--census-by-area`: echo a behavioural census as each office rings.
    census_by_area: bool,
    trace_motion: bool,
    /// `--trace-work`: count what every poll of a watched clock does.
    trace_work: bool,
    /// `--frame-rate`: how often to poll in a second, and time each part.
    frame_rate: Option<f64>,
    /// `--trace-carts`: tell whom the wagons go through.
    trace_carts: bool,
    /// `--press-time`: when to press T, in seconds since the run began.
    press_time: Vec<f64>,
    /// `--coherence`: check the city after every poll of a watched clock.
    coherence: bool,
    /// `--census-per-day`: how many census samples a watched game day takes.
    census_per_day: f64,
    /// `--trace-food`: echo the M2 hunger census.
    trace_food: bool,
    /// `--trace-pollen`: echo the knowledge layer's cadence census.
    trace_pollen: bool,
    /// `--pollen-per-day`: how many pollen samples a watched game day takes.
    pollen_per_day: f64,
    /// `--pollen-step`: the watch-clock step while `--trace-pollen` is on.
    pollen_step: f64,
    /// The one accumulator no instant can answer — ward crossings, and holder
    /// exits of each planted fact's mint ward. Watches nothing until
    /// `--pollen-seed` plants a pack, so a run without one pays for one ward
    /// lookup per body per sample and nothing else.
    tally: cathedral_sim::knowledge::pollen::CrossingTally,
}

impl Runner {
    fn run_ticks(&mut self, ticks: u32) -> Result<(), String> {
        for tick in 1..=ticks {
            let Some(actor_name) = self.submit_turn()? else {
                println!(
                    "\n== nobody has anything to react to; stopped after {} of {ticks} ticks ==",
                    tick - 1
                );
                break;
            };
            println!("\n== tick {tick}: {actor_name} ==");
            self.apply_turn()?;
            self.print_new_transcript_lines();
            if self.trace_food {
                for line in self.engine.drain_food_log() {
                    println!("[food] {line}");
                }
            }
            if self.trace_water {
                println!("[water] {}", self.engine.water_summary());
            }
            if self.census_by_area {
                println!("[census] {}", self.engine.round_census(self.now).summary());
            }
            if self.trace_food {
                println!("[food] {}", self.engine.food_summary());
            }
            if self.trace_pollen {
                self.print_pollen();
            }
        }
        Ok(())
    }

    /// Sample the tally **first**, then print the census filled from that same
    /// sample's snapshot — so one line carries the instant's air and the run's own
    /// integrand, and a test can read any bell off one run.
    fn print_pollen(&mut self) {
        let game_days = self.engine.config().clock.game_days(self.now);
        self.tally.sample(self.engine.world(), game_days);
        let mut census = self.engine.pollen_census(self.now);
        census.fill(&self.tally.snapshot());
        for line in census.topic_lines() {
            println!("{line}");
        }
        println!(
            "[pollen-aux] consequence caches {} bytes",
            self.engine.knowledge_auxiliary_bytes()
        );
    }

    /// Watch the clock advance `game_days` days with no turns, so every office
    /// prints as its bell rings — the pure-clock counterpart to `run_ticks`, and
    /// the fastest way to see a whole game day pass.
    fn watch_clock(&mut self, game_days: f64, seconds_per_day: f64) -> Result<(), String> {
        let real_seconds = game_days * seconds_per_day;
        let end = self.now + real_seconds;
        // Small enough that even the closest two offices (the Kindling and
        // Dayspring, two game hours apart) never share a step, so no bell's line
        // is skipped. When tracing the water round the step must also stay under
        // the mover accumulator's catch-up budget, or a coarse step snaps walkers
        // forward and drops the walk — so cap it at a stride there.
        let mut step = (seconds_per_day / 200.0).max(0.05);
        // Tracing positions (water or the round census) needs the step under the
        // mover accumulator's catch-up budget, or a coarse step snaps walkers
        // forward and drops the walk — nobody would ever be seen to arrive. That
        // budget is `MAX_MOVEMENT_CATCHUP_SLICES` (8) × `MOVEMENT_TICK_SECONDS`
        // (0.05) = **0.4 s** of walking per poll; the 3.0 s cap below is a stride
        // and was never about completing a commute.
        if self.trace_water || self.census_by_area || self.trace_food {
            step = step.min(3.0);
        }
        // Pollen crosses wards in walking mouths, and a poll realises at most
        // 0.4 s of walking, so any coarser step starves every commute and the
        // band is unmeasurable (D22). `--pollen-step` overrides it for the cost
        // guard, which measures no crossings. It is **not** needed for the roll
        // rate: `poll_gap_game_days`' composed invariant covers that at any step
        // this loop can take.
        if self.trace_pollen {
            step = step.min(self.pollen_step);
        }
        // An escort or an errand that is not really walked is never seen to
        // arrive, and would read as an order stuck where it stood.
        if self.coherence {
            step = step.min(MAX_MOVEMENT_CATCHUP_SLICES as f64 * MOVEMENT_TICK_SECONDS);
        }
        if self.trace_motion || self.trace_work || self.trace_carts {
            step = 0.05;
        }
        let mut costs = self.frame_rate.map(|_| costs::Costs::default());
        if let Some(rate) = self.frame_rate {
            step = 1.0 / rate;
        }
        println!(
            "== watching {game_days} game day(s): {real_seconds:.0} s at {seconds_per_day:.0} s/day =="
        );
        // The census samples *within* each office, not at the bell — right when a
        // bell rings the whole cast has just re-routed and everyone is walking.
        let samples = if self.census_per_day.is_finite() && self.census_per_day >= 1.0 {
            self.census_per_day
        } else {
            16.0
        };
        let census_interval = (real_seconds / (samples * game_days).max(1.0)).max(step);
        let pollen_samples = if self.pollen_per_day.is_finite() && self.pollen_per_day >= 1.0 {
            self.pollen_per_day
        } else {
            24.0
        };
        let pollen_interval = (real_seconds / (pollen_samples * game_days).max(1.0)).max(step);
        let mut next_water = self.now;
        let mut next_census = self.now + census_interval;
        let mut next_food = self.now;
        // The mint's own instant, sampled **before** the first step: it is the
        // sample every warm life in `02_numbers.md` is measured from, and a
        // sample after the first pump has already given the pack's four mouths
        // their first stir — the cadence harness samples before stepping too, so
        // the two instruments print the same first line.
        let mut next_pollen_sample = self.now + pollen_interval;
        if self.trace_pollen {
            self.print_pollen();
        }
        let mut motion_probe = self
            .trace_motion
            .then(|| cathedral_sim::round::motion::MotionProbe::new(self.engine.world()));
        let mut next_motion = self.now;
        let mut coherence = self.coherence.then(|| Coherence::new(self.engine.world()));
        let mut carts = self.trace_carts.then(carts::Carts::default);
        let start = self.now;
        let mut presses = std::mem::take(&mut self.press_time);
        presses.sort_by(f64::total_cmp);
        let mut presses = presses.into_iter().peekable();
        let mut next_state = 10.0;
        let mut told = Told(DefaultHasher::new());
        let mut pump_seconds = 0.0;
        let mut pump_count = 0u64;
        let mut snapshot_count = 0u64;
        let mut resident_update_count = 0usize;
        if self.trace_motion {
            println!(
                "[motion-config] {{\"step_seconds\":{step},\"seconds_per_day\":{seconds_per_day},\"debug_scale\":1,\"sample_interval_seconds\":{census_interval},\"spatial_reference\":\"initial positions, 20m XZ cells, and reserved resident patches\",\"indoors\":null}}"
            );
        }
        while self.now < end {
            // Avoid a final floating-point remainder poll with no movement
            // slice, which would misreport every active walker as stationary.
            if self.trace_motion && end - self.now < 1e-6 {
                break;
            }
            self.now += step;
            // Keep this exact increment, as the movement accumulator does.
            // Clamping a 3600.000000004 endpoint back to 3600.0 suppresses its
            // last 0.05 s movement slice and produces a false stationary sample.
            // Non-blocking, and normally empty: `--watch-clock` takes no turns.
            // But the Night Office does — its lane is driven by the bell, not by
            // the tick loop — so without this a watched night submits one
            // reflection and then waits forever for an answer nobody handed
            // back (M6).
            let mut commands = self.collect_completions(false)?;
            while presses.next_if(|at| start + at <= self.now).is_some() {
                commands.push(EngineCommand::CycleTimeScale);
            }
            let before = (self.trace_motion
                && (self.now + 1e-6 >= next_motion || self.now + 1e-6 >= end))
                .then(|| self.engine.motion_positions());
            let pump_start = self.trace_motion.then(std::time::Instant::now);
            let done = (Work::done(), ALLOCATIONS.load(Ordering::Relaxed));
            let messages = match &mut costs {
                Some(costs) => costs.poll(&mut self.engine, self.now, commands),
                None => self.engine.poll(self.now, commands),
            };
            let work = Work::since(done.0);
            let allocations = ALLOCATIONS.load(Ordering::Relaxed) - done.1;
            if self.trace_work {
                for message in &messages {
                    told.hear(message);
                }
                let snapshots = messages
                    .iter()
                    .filter(|message| matches!(message, EngineMessage::Snapshot(_)))
                    .count();
                let clock = messages.iter().find_map(|message| match message {
                    EngineMessage::Clock { day_fraction, .. } => Some(day_fraction * 24.0),
                    _ => None,
                });
                println!(
                    "[work] {{\"second\":{:.2},\"clock\":{:.4},\"world_copies\":{},\"walks\":{},\"walks_lost\":{},\"cells\":{},\"routes\":{},\"nodes\":{},\"heads\":{},\"snapshots\":{snapshots},\"allocations\":{allocations}}}",
                    self.now - start,
                    clock.unwrap_or_default(),
                    work.world_copies,
                    work.walks,
                    work.walks_lost,
                    work.cells,
                    work.routes,
                    work.nodes,
                    work.heads,
                );
                if self.now - start + 1e-6 >= next_state {
                    println!(
                        "[work-state] {{\"second\":{next_state},\"hash\":\"{:016x}\",\"told\":\"{:016x}\"}}",
                        state_hash(&self.engine, self.now),
                        told.0.finish(),
                    );
                    next_state += 10.0;
                }
            }
            for message in messages {
                match &message {
                    EngineMessage::Ready { .. } | EngineMessage::Snapshot(_) => snapshot_count += 1,
                    EngineMessage::ResidentStates { residents } => {
                        resident_update_count += residents.len()
                    }
                    _ => {}
                }
                self.report(message);
            }
            if let Some(start) = pump_start {
                pump_seconds += start.elapsed().as_secs_f64();
                pump_count += 1;
            }
            if let Some(coherence) = coherence.as_mut() {
                coherence.observe(self.engine.world());
            }
            if let Some(carts) = carts.as_mut() {
                let time = self.engine.world().current_time;
                let clock = time.map_or(0.0, |time| time.fraction * 24.0);
                carts.observe(&self.engine, self.now - start, clock, step);
            }
            if let (Some(probe), Some(before)) = (motion_probe.as_mut(), before.as_ref()) {
                let census = self.engine.motion_census(probe, before, self.now);
                println!(
                    "[motion] {}",
                    serde_json::to_string(&census).expect("finite motion census")
                );
                next_motion += census_interval;
            }
            if self.trace_food {
                // Drain every step so the restock, the sales and the ledger print
                // in the order they happened, not clumped at the census interval.
                for line in self.engine.drain_food_log() {
                    println!("[food] {line}");
                }
            }
            if self.trace_water && self.now >= next_water {
                println!("[water] {}", self.engine.water_summary());
                next_water = self.now + 3.0;
            }
            if self.census_by_area && self.now >= next_census {
                println!("[census] {}", self.engine.round_census(self.now).summary());
                next_census = self.now + census_interval;
            }
            if self.trace_food && self.now >= next_food {
                println!("[food] {}", self.engine.food_summary());
                next_food = self.now + census_interval;
            }
            if self.trace_pollen && self.now >= next_pollen_sample {
                self.print_pollen();
                next_pollen_sample = self.now + pollen_interval;
            }
        }
        if self.trace_motion {
            println!(
                "[motion-cost] {{\"pump_seconds\":{pump_seconds},\"polls\":{pump_count},\"snapshots\":{snapshot_count},\"resident_status_updates\":{resident_update_count},\"mean_pump_ms\":{}}}",
                pump_seconds * 1000.0 / pump_count.max(1) as f64
            );
        }
        if let Some(costs) = costs {
            costs.report();
        }
        if let Some(mut carts) = carts {
            carts.finish();
        }
        if let Some(mut coherence) = coherence {
            let world = self.engine.world();
            coherence.finish(world);
            for line in coherence.report(world) {
                println!("{line}");
            }
            if !coherence.faults.is_empty() {
                return Err(format!(
                    "the city is not coherent: {} fault(s)",
                    coherence.faults.len()
                ));
            }
        }
        Ok(())
    }

    /// Pump until the scheduler has a turn in flight, advancing the clock past
    /// the inter-turn delay, a provider backoff, or a floor pause as needed.
    /// Returns the name of the actor whose turn it is, or `None` when the cast
    /// has nothing to react to and `--news` says that is an ending rather than a
    /// fault.
    fn submit_turn(&mut self) -> Result<Option<String>, String> {
        let deadline = self.now + MAX_SIM_SECONDS_PER_PHASE;
        while self.engine.scheduler().in_flight_actor_id().is_none() {
            let commands = self.collect_completions(false)?;
            self.pump(commands);
            if self.engine.scheduler().in_flight_actor_id().is_some() {
                break;
            }
            if self.now > deadline {
                return match self.requires_news {
                    true => Ok(None),
                    false => Err("the scheduler never started a turn".to_string()),
                };
            }
            self.now += CLOCK_STEP_SECONDS;
        }
        let actor_id = self
            .engine
            .scheduler()
            .in_flight_actor_id()
            .expect("the loop only exits with a turn in flight")
            .clone();
        Ok(Some(
            self.engine
                .world()
                .characters
                .get(&actor_id)
                .map(|actor| actor.name().to_string())
                .unwrap_or_else(|| actor_id.to_string()),
        ))
    }

    /// Feed the completion back and pump until the turn has been applied — which
    /// the conversation floor may hold off until the previous line has been
    /// "read" (server-core.md §8).
    fn apply_turn(&mut self) -> Result<(), String> {
        let deadline = self.now + MAX_SIM_SECONDS_PER_PHASE;
        loop {
            // Wait on the provider only while it still owes us an answer. Once
            // the completion has arrived and the floor has *parked* it, the turn
            // is still "in flight" but the backend channel is empty and will
            // stay empty — no speech backends are wired up here — so blocking
            // again would burn the whole `COMPLETION_TIMEOUT` and then abort a
            // perfectly healthy run with "the provider never answered". The
            // held turn is released by the clock below, not by the channel.
            let blocking = !self.engine.scheduler().has_held_result();
            let commands = self.collect_completions(blocking)?;
            self.pump(commands);
            if self.engine.scheduler().in_flight_actor_id().is_none() {
                debug_assert!(
                    !self.engine.scheduler().has_held_result(),
                    "a held result keeps the turn in flight"
                );
                return Ok(());
            }
            if self.now > deadline {
                return Err("a turn never finished".to_string());
            }
            self.now += CLOCK_STEP_SECONDS;
        }
    }

    fn pump(&mut self, commands: Vec<EngineCommand>) {
        for message in self.engine.poll(self.now, commands) {
            self.report(message);
        }
    }

    /// Everything a turn wants to say goes to stderr; only the transcript, the
    /// final state and the cost belong on stdout (llm-headless.md §3.3).
    fn report(&mut self, message: EngineMessage) {
        match message {
            EngineMessage::Diagnostic(line) => eprintln!("{line}"),
            EngineMessage::PromptExchange {
                actor_name,
                prompt,
                answer,
                error,
                ..
            } => {
                if error.is_some() {
                    self.provider_failed = true;
                }
                if self.verbose {
                    // `main.py` printed the prompt before the call and the reply
                    // after it; the engine archives both together, once the turn
                    // is over, so they print as one block.
                    eprintln!("--- prompt for {actor_name} ---\n{prompt}");
                    if let Some(answer) = answer {
                        eprintln!("--- reply from {actor_name} ---\n{answer}");
                    }
                }
            }
            // One line per bell, not per poll: the clock is republished every
            // poll, but the office only occasionally changes.
            EngineMessage::Clock {
                day,
                day_fraction,
                office,
                weekday,
                ..
            } if self.last_office != Some(office) => {
                let first = self.last_office.is_none();
                self.last_office = Some(office);
                let minutes = (day_fraction * 24.0 * 60.0).round() as i64;
                let (hour, minute) = (
                    minutes.div_euclid(60).rem_euclid(24),
                    minutes.rem_euclid(60),
                );
                let event = if first {
                    format!("clock opens at {}", office.label())
                } else {
                    format!("{} rings", office.label())
                };
                println!(
                    "== {hour:02}:{minute:02}  {event}  —  day {day}, {} ==",
                    weekday.label()
                );
            }
            // The mover trace: one line per moved actor per poll, on stdout so it
            // rides the transcript stream with `2>/dev/null` still clean.
            EngineMessage::Movement { moved } if self.trace_positions => {
                for motion in &moved {
                    println!(
                        "[pos] {} x={:.2} z={:.2} speed={:.2}",
                        motion.actor_id, motion.position_m.x, motion.position_m.z, motion.speed
                    );
                }
            }
            // The lamp set (M7): one line per change — the dark seed, the dusk's choice
            // of the ones left dark, each lighting on the dusk round, the dawn snuff.
            EngineMessage::Lamps { lamps } => {
                let lit = lamps.iter().filter(|lamp| lamp.lit).count();
                let dark = lamps.iter().filter(|lamp| lamp.belwyn).count();
                println!(
                    "[lamps] {lit}/{} lit, {dark} left dark for Belwyn",
                    lamps.len()
                );
            }
            // A keeper working a curb: one line per draw, so a queue reads as a
            // rhythm on the transcript stream.
            EngineMessage::Sound {
                sound_id,
                actor_id,
                position_m,
                recipient_ids,
                ..
            } if self.trace_water && is_water_sound(&sound_id) => {
                let keeper = actor_id
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "?".to_string());
                println!(
                    "[water] {keeper} :: {sound_id} at x={:.1} z={:.1} ({} heard)",
                    position_m.x,
                    position_m.z,
                    recipient_ids.len()
                );
            }
            _ => {}
        }
    }

    /// The host's half of the backend contract: collect what the cognition has
    /// finished and hand it back as commands.
    ///
    /// `blocking` is true only while a turn is in flight — that is the one moment
    /// a real provider call is worth waiting on.
    fn collect_completions(&self, blocking: bool) -> Result<Vec<EngineCommand>, String> {
        let completions: Vec<Completion> = match &self.brain {
            Brain::Fake(fake) => fake.0.borrow_mut().drain_completions(),
            Brain::Http { handle, .. } => {
                let mut events: Vec<BackendEvent> = handle.drain_events();
                if events.is_empty() && blocking {
                    match handle.events().recv_timeout(COMPLETION_TIMEOUT) {
                        Ok(event) => events.push(event),
                        Err(_) => return Err("the provider never answered".to_string()),
                    }
                }
                events
                    .into_iter()
                    .filter_map(|event| match event {
                        BackendEvent::LlmCompletion(completion) => Some(completion),
                        // No speech backends are wired up here, so nothing else
                        // can arrive on this channel.
                        _ => None,
                    })
                    .collect()
            }
        };
        Ok(completions
            .into_iter()
            .map(EngineCommand::LlmCompletion)
            .collect())
    }

    fn print_new_transcript_lines(&mut self) {
        for line in &self.engine.transcript()[self.printed_lines..] {
            println!("  {line}");
        }
        self.printed_lines = self.engine.transcript().len();
    }

    /// `main.py:162-176`, verbatim in shape: Python `repr` of the goal, Python
    /// list literals for `knows`/`holds`.
    fn print_final_state(&self) {
        println!("\n== final state ==");
        let world: &World = self.engine.world();
        // The night's ledger (M6). Dropped reflections are not failures: the
        // night ended before the lane reached them, which is the design.
        if self.engine.night().enabled() {
            let (reflected, dropped) = self.engine.night().totals();
            println!(
                "[night] {reflected} reflected, {dropped} dropped unspent, {} still owed",
                self.engine.night().owed()
            );
            for (ward, mood) in &world.ward_moods {
                println!("[night] {}: {mood}", ward.as_str());
            }
        }
        if let Some(weather) = world.current_weather {
            println!(
                "{} (wetness: {})",
                weather.prompt_phrase(None),
                weather.wetness_band()
            );
        }
        for actor_id in llm_turn_order(world) {
            let actor = &world.characters[&actor_id];
            // `knows` is a BTreeSet, so it is already `sorted(c.knows)`; a
            // character who has left the world is dropped, not rendered.
            let known: Vec<String> = actor
                .knows()
                .iter()
                .filter_map(|id| world.characters.get(id))
                .map(|known| known.name().to_string())
                .collect();
            let holds: Vec<String> = actor
                .holds()
                .iter()
                .map(|item_id| world.item_dump_label(&world.items[item_id]))
                .collect();
            println!(
                "{}: goal={}, knows={}, holds={}",
                actor.name(),
                py_repr(actor.goal()),
                py_list(&known),
                py_list(&holds),
            );
            for memory in actor.memories() {
                println!("  - {memory}");
            }
        }
        // The player never takes an LLM turn, but their held stacks show the
        // counted-stack rendering (`spark (spr03) ×3`) the item catalog adds.
        if let Some(player) = world.characters.get(&ActorId::from_raw(PLAYER_ID))
            && !player.holds().is_empty()
        {
            let holds: Vec<String> = player
                .holds()
                .iter()
                .map(|item_id| world.item_dump_label(&world.items[item_id]))
                .collect();
            println!("{}: holds={}", player.name(), py_list(&holds));
        }
        for (item_id, offer) in &world.offers {
            let target = offer
                .target_id
                .as_ref()
                .and_then(|id| world.characters.get(id))
                .map(|target| target.name())
                .unwrap_or("anyone");
            let offered = if offer.quantity > 1 {
                format!(
                    "{} {}",
                    offer.quantity,
                    world.item_catalog.display_plural(&world.items[item_id])
                )
            } else {
                world.item_catalog.display_name(&world.items[item_id])
            };
            println!(
                "pending offer: {} offers {offered} ({item_id}) to {target}",
                world.characters[&offer.giver_id].name(),
            );
        }
    }

    fn print_cost(&self) {
        let (cost, usage) = match &self.brain {
            // No provider, no bill — and Python's zero-call run printed exactly
            // this misleading line too (llm-headless.md risk 8).
            Brain::Fake(_) => (None, UsageLedger::new()),
            Brain::Http { http, .. } => {
                let http = http.0.borrow();
                (http.run_cost_usd(), http.usage())
            }
        };
        println!("\n{}", cost_line(cost));
        if let Some(line) = cache_line(&usage) {
            println!("{line}");
        }
    }
}

/// `main.py:178-186`.
fn cost_line(cost: Option<f64>) -> String {
    match cost {
        None => "Run cost: unknown (no pricing entry for this model)".to_string(),
        Some(cost) if cost >= 0.005 => format!("Run cost: {cost:.2} USD"),
        Some(cost) => format!("Run cost: {cost:.4} USD"),
    }
}

/// What the provider's prompt cache actually did with `turn.j2`'s static prefix.
///
/// A run whose hit rate stays at 0% is the signal that the prefix is not being
/// reused — either the template's static block moved back behind the sheet, or
/// the provider does not do prefix caching at all (the openai endpoint does
/// not; moonshot does). The run cost above bills every input token at full
/// price, so a hit here means the true bill is lower than the line above says.
fn cache_line(usage: &UsageLedger) -> Option<String> {
    if usage.is_empty() {
        return None;
    }
    let (prompt_tokens, cached) = usage.prompt_totals();
    if prompt_tokens == 0 {
        return None;
    }
    let percent = 100.0 * cached as f64 / prompt_tokens as f64;
    Some(format!(
        "Input tokens: {prompt_tokens} ({cached} served from the provider's \
         prompt cache, {percent:.0}%)"
    ))
}

// ------------------------------------------------------------------- coherence

/// What `--coherence` found wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// An order that has not moved for over a game day while somebody should
    /// be carrying it out, or one the custody or its officer do not match.
    Stuck,
    /// The world's own invariants broken: a thing held and placed, an offer
    /// of more than is held.
    TwoPlaces,
    /// A matter or a decided agreement that is not what it was at the start.
    Reseeded,
    /// A decided agreement whose state moved again: undone, or decided a
    /// second time, which pays it twice.
    DecidedTwice,
}

impl Fault {
    fn label(self) -> &'static str {
        match self {
            Self::Stuck => "stuck",
            Self::TwoPlaces => "in two places",
            Self::Reseeded => "reseeded",
            Self::DecidedTwice => "decided twice",
        }
    }
}

/// `--coherence`: what must never happen to a city however long it runs,
/// checked after every poll of a watched clock. It knows no case: it reads
/// the world, and its time only from `world.current_time`, so a loaded slot
/// is judged by the save's own clock.
struct Coherence {
    /// The matters and agreements as the run found them.
    inquiries: Vec<Inquiry>,
    agreements: Vec<Agreement>,
    /// Each agreement decided so far, and how. Only `agreements::tick`
    /// decides one, and only once, so a decision never changes.
    decided: BTreeMap<String, AgreementState>,
    start: Option<WorldTime>,
    polls: u64,
    /// What did not match on the last poll. The orders are ticked before the
    /// custody in a poll, so an escort coming apart shows one poll of
    /// mismatch; only two in a row are a fault.
    mismatched: BTreeSet<String>,
    /// Each fault once, in the order found.
    faults: Vec<(Fault, String)>,
}

impl Coherence {
    fn new(world: &World) -> Self {
        Self {
            inquiries: world.inquiries.clone(),
            agreements: world.agreements.clone(),
            decided: world
                .agreements
                .iter()
                .filter(|agreement| {
                    matches!(agreement.state, AgreementState::Kept | AgreementState::Broken)
                })
                .map(|agreement| (agreement.id.clone(), agreement.state))
                .collect(),
            start: world.current_time,
            polls: 0,
            mismatched: BTreeSet::new(),
            faults: Vec::new(),
        }
    }

    fn fault(&mut self, kind: Fault, line: String) {
        if !self.faults.iter().any(|(_, seen)| *seen == line) {
            self.faults.push((kind, line));
        }
    }

    fn observe(&mut self, world: &World) {
        self.polls += 1;
        if let Err(error) = world.check_invariants() {
            self.fault(Fault::TwoPlaces, error);
        }
        for agreement in &world.agreements {
            let state = agreement.state;
            match self.decided.get(&agreement.id).copied() {
                Some(was) if was != state => self.fault(
                    Fault::DecidedTwice,
                    format!("{} was decided {was:?} and is now {state:?}", agreement.id),
                ),
                None if matches!(state, AgreementState::Kept | AgreementState::Broken) => {
                    self.decided.insert(agreement.id.clone(), state);
                }
                _ => {}
            }
        }
        let Some(now) = world.current_time.map(|time| time.game_days()) else {
            return;
        };
        let mut mismatched = BTreeSet::new();
        let mut officers: BTreeMap<&ActorId, usize> = BTreeMap::new();
        for notice in world.notices.live() {
            let Some(order) = &notice.order else {
                continue;
            };
            let state = order.state();
            // Suspended is the law's own stated wait (no lead, no room,
            // everyone busy), and the log does not repeat it, so its stamp
            // ages without anything being wrong.
            if matches!(
                state,
                OrderState::Committed | OrderState::Suspended | OrderState::Discharged
            ) {
                continue;
            }
            let since = order
                .log
                .last()
                .map(|(_, at, _)| *at)
                .into_iter()
                .chain(order.retry_at)
                .fold(f64::NEG_INFINITY, f64::max);
            if now - since > 1.0 {
                self.fault(
                    Fault::Stuck,
                    format!(
                        "notice {} has been {} since game day {since:.2}",
                        notice.id,
                        state.label()
                    ),
                );
            }
            if matches!(state, OrderState::Seized | OrderState::Escorting)
                && !world
                    .custody
                    .iter()
                    .any(|(_, record)| record.notice_id == Some(notice.id))
            {
                mismatched.insert(format!(
                    "notice {} is taken in, but nobody is in custody for it",
                    notice.id
                ));
            }
            if let Some(officer) = &order.officer
                && !matches!(state, OrderState::Issued | OrderState::Received)
            {
                *officers.entry(officer).or_default() += 1;
            }
        }
        for (officer, orders) in officers {
            if orders > 1 {
                mismatched.insert(format!("{officer} is the officer of {orders} orders at once"));
            }
        }
        let twice: Vec<String> = mismatched.intersection(&self.mismatched).cloned().collect();
        for line in twice {
            self.fault(Fault::Stuck, line);
        }
        self.mismatched = mismatched;
    }

    /// The matters and the decided agreements, against the start.
    fn finish(&mut self, world: &World) {
        let ids = |inquiries: &[Inquiry]| -> Vec<String> {
            inquiries.iter().map(|inquiry| inquiry.id.clone()).collect()
        };
        let (before, after) = (ids(&self.inquiries), ids(&world.inquiries));
        let mut lines = Vec::new();
        if before != after {
            lines.push(format!("the matters were {before:?} and are {after:?}"));
        }
        for inquiry in &self.inquiries {
            let Some(now) = world.inquiries.iter().find(|now| now.id == inquiry.id) else {
                continue;
            };
            if now.lodged.len() < inquiry.lodged.len() {
                lines.push(format!(
                    "{} had {} accounts lodged and has {}",
                    inquiry.id,
                    inquiry.lodged.len(),
                    now.lodged.len()
                ));
            }
            if inquiry.finding.is_some() && now.finding.is_none() {
                lines.push(format!("{} lost its finding", inquiry.id));
            }
        }
        for agreement in &self.agreements {
            let decided = matches!(agreement.state, AgreementState::Kept | AgreementState::Broken);
            if decided && !world.agreements.contains(agreement) {
                lines.push(format!("{} was decided and is no longer as it was", agreement.id));
            }
        }
        for line in lines {
            self.fault(Fault::Reseeded, line);
        }
    }

    /// The `[coherence]` line, then up to ten of the faults.
    fn report(&self, world: &World) -> Vec<String> {
        let at = |time: Option<WorldTime>| {
            time.map_or("no clock".to_string(), |time| {
                format!("day {} {}", time.day, time.office.label())
            })
        };
        let days = match (self.start, world.current_time) {
            (Some(start), Some(end)) => end.game_days() - start.game_days(),
            _ => 0.0,
        };
        // Found is established: a review that came up short keeps a finding
        // too, with what it lacked.
        let found = world
            .inquiries
            .iter()
            .filter(|inquiry| {
                inquiry.finding.as_ref().is_some_and(|finding| finding.missing.is_empty())
            })
            .count();
        let decided = |state: AgreementState| {
            world
                .agreements
                .iter()
                .filter(|agreement| agreement.state == state)
                .count()
        };
        let mut orders: BTreeMap<&str, usize> = BTreeMap::new();
        for notice in world.notices.live() {
            if let Some(order) = &notice.order {
                *orders.entry(order.state().label()).or_default() += 1;
            }
        }
        let by_state: Vec<String> = orders
            .iter()
            .map(|(state, count)| format!("{state} {count}"))
            .collect();
        let by_state = match by_state.is_empty() {
            true => String::new(),
            false => format!(" ({})", by_state.join(", ")),
        };
        let count = |kind: Fault| self.faults.iter().filter(|(seen, _)| *seen == kind).count();
        let mut lines = vec![format!(
            "[coherence] {} polls, {} to {} ({days:.2} game days); matters {} ({found} found); \
             agreements {} ({} kept, {} broken); orders {}{by_state}; held {}; items {}; \
             stuck {}, in two places {}, reseeded {}, decided twice {}",
            self.polls,
            at(self.start),
            at(world.current_time),
            world.inquiries.len(),
            world.agreements.len(),
            decided(AgreementState::Kept),
            decided(AgreementState::Broken),
            orders.values().sum::<usize>(),
            world.custody.iter().count(),
            world.items.len(),
            count(Fault::Stuck),
            count(Fault::TwoPlaces),
            count(Fault::Reseeded),
            count(Fault::DecidedTwice),
        )];
        lines.extend(
            self.faults
                .iter()
                .take(10)
                .map(|(kind, line)| format!("[coherence] FAULT {}: {line}", kind.label())),
        );
        lines
    }
}

// ------------------------------------------------------------------ the assets

/// Everything the engine is seeded from — the data files of ARCHITECTURE
/// §1.4. The sim reads no files itself (D22), so the host reads them for it.
struct Assets {
    seed: WorldSeed,
    areas: AreaMap,
    catalog: SoundCatalog,
    prompts: PromptEnv,
    /// The street graph, when both baked files are present under `--assets`.
    /// Missing files are a warning, not an error: the run simply has no movers.
    nav: Option<Arc<NavData>>,
    shelters: Arc<ShelterMap>,
}

impl Assets {
    fn load(
        city: City,
        directory: &Path,
        lore_directory: &Path,
        know_everybody: bool,
        extra_ambient: u32,
    ) -> Result<Self, String> {
        let read = |relative: &str| -> Result<String, String> {
            let path = directory.join(relative);
            fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))
        };
        let knowledge = if know_everybody {
            PlayerKnowledge::Everyone
        } else {
            PlayerKnowledge::PublicFigures
        };
        let seed = load_world_seed_with_knowledge(directory, lore_directory, knowledge)?;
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
        let nav = load_nav(&city.below(&directory.join("world")));
        // The generated crowd (`--extra-ambient`), placed on the same walkable
        // ground the game places it on. No graph, nowhere to stand: refused
        // out loud rather than heaped on the origin.
        let seed = match (extra_ambient, nav.as_deref()) {
            (0, _) => seed,
            (count, Some(nav)) => {
                let count = count.min(cathedral_sim::MAX_EXTRA_AMBIENT_NPCS);
                let occupied: Vec<_> = seed.characters.iter().map(|c| c.position_m).collect();
                let crowd =
                    cathedral_sim::generate_ambient(nav, count as usize, 0, &occupied, &[])?;
                eprintln!(
                    "[crowd] requested {}, placed {}, unplaced {}; {} housed, {} hardship, {} workers; door cap {}",
                    crowd.placement.requested,
                    crowd.placement.placed,
                    crowd.placement.unplaced,
                    crowd.placement.housed,
                    crowd.placement.hardship,
                    crowd.placement.workers,
                    crowd.placement.door_cap
                );
                let sheets = crowd.sheets;
                // Every default resident has no trade and a circumstance that
                // explains household or local support. Keep the unsupported
                // count explicit as a generation diagnostic.
                let no_trade: Vec<&cathedral_sim::CharacterSheet> = sheets
                    .iter()
                    .filter(|sheet| {
                        sheet
                            .lore
                            .as_ref()
                            .is_some_and(|lore| lore.occupation_id.is_none())
                    })
                    .collect();
                let unsupported = no_trade
                    .iter()
                    .filter(|sheet| {
                        !sheet.lore.as_ref().is_some_and(|lore| {
                            lore.circumstances.iter().any(|circumstance| {
                                cathedral_sim::SUPPORT_CIRCUMSTANCES
                                    .contains(&circumstance.as_str())
                            })
                        })
                    })
                    .count();
                eprintln!(
                    "[crowd] {} generated ambient citizens; {} with no trade at all ({:.1}%), \
                     {unsupported} of those with no support circumstance",
                    sheets.len(),
                    no_trade.len(),
                    100.0 * no_trade.len() as f64 / sheets.len().max(1) as f64,
                );
                seed.with_extra_ambient(sheets)
                    .map_err(|error| format!("invalid generated crowd: {error}"))?
            }
            (count, None) => {
                eprintln!("warning: --extra-ambient {count} needs a navigation graph; no crowd");
                seed
            }
        };
        let shelters = Arc::new(
            ShelterMap::from_json_str(&read("world/shelters.json")?)
                .map_err(|error| format!("invalid world shelters: {error}"))?,
        );
        Ok(Self {
            seed,
            areas,
            catalog,
            prompts,
            nav,
            shelters,
        })
    }

    /// The seeded player stays where the seed put him: the headless runner has
    /// no camera to spawn him from.
    fn player_spawn(&self) -> (Vec3, f64) {
        self.seed
            .characters
            .iter()
            .find(|character| character.id.as_str() == PLAYER_ID)
            .map(|player| (player.position_m, player.facing_yaw))
            .unwrap_or((Vec3::ZERO, 0.0))
    }
}

/// Load the baked street graph the same way the host does — `navigation.json`
/// plus its `navigation.bin` companion, from the city's own directory. Missing files
/// warn and disable movement rather than failing the run.
fn load_nav(directory: &Path) -> Option<Arc<NavData>> {
    let json_path = directory.join("navigation.json");
    let bin_path = directory.join("navigation.bin");
    let (json, bin) = match (fs::read_to_string(&json_path), fs::read(&bin_path)) {
        (Ok(json), Ok(bin)) => (json, bin),
        _ => {
            eprintln!(
                "warning: no navigation graph under {}; movement is off",
                directory.display()
            );
            return None;
        }
    };
    match NavData::from_parts(&json, &bin).and_then(|nav| nav.with_rooms(ROOMS_JSON)) {
        Ok(nav) => Some(Arc::new(nav)),
        Err(error) => {
            eprintln!("warning: navigation graph did not load: {error}; movement is off");
            None
        }
    }
}

// ------------------------------------------------------------------- utilities

/// A [`Cognition`] the loop and the engine both hold.
///
/// The engine owns its `Box<dyn Cognition>`, but the loop still has to drain the
/// fake's staged completions and read the real client's usage ledger — the same
/// shared handle the game's `LocalEngine` will need.
struct Shared<T>(Rc<RefCell<T>>);

impl<T> Shared<T> {
    fn new(inner: T) -> Self {
        Self(Rc::new(RefCell::new(inner)))
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T: Cognition> Cognition for Shared<T> {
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

    /// Forwarded, not defaulted: the default would have `--say` answered at the
    /// pace of any other turn.
    fn request_answer(
        &mut self,
        prompt: String,
        max_output_tokens: Option<u32>,
    ) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request_answer(prompt, max_output_tokens)
    }

    /// Forwarded, not defaulted: the default refuses, and a wrapper that
    /// silently swallowed the second lane would make `--night-office` a no-op.
    fn request_night(
        &mut self,
        prompt: String,
        max_output_tokens: Option<u32>,
    ) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request_night(prompt, max_output_tokens)
    }
}

/// CPython's `repr()` of a `str`: single quotes unless the text contains one and
/// no double quote. The goal is a plain sentence in practice, but it is model
/// output, so the escaping is real.
fn py_repr(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for character in text.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// CPython's `repr()` of a `list[str]`.
fn py_list(items: &[String]) -> String {
    let rendered: Vec<String> = items.iter().map(|item| py_repr(item)).collect();
    format!("[{}]", rendered.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cost_footer_switches_precision_at_half_a_cent() {
        assert_eq!(
            cost_line(None),
            "Run cost: unknown (no pricing entry for this model)"
        );
        assert_eq!(cost_line(Some(0.0)), "Run cost: 0.0000 USD");
        assert_eq!(cost_line(Some(0.0018)), "Run cost: 0.0018 USD");
        assert_eq!(cost_line(Some(0.005)), "Run cost: 0.01 USD");
        assert_eq!(cost_line(Some(1.239)), "Run cost: 1.24 USD");
    }

    /// `--status NAME=KIND:VALUE` (npc_bodies M5): a multi-word name, an
    /// out-of-range value and an unknown kind are all handled at parse time.
    #[test]
    fn status_flag_parses_name_kind_and_bounded_value() {
        assert_eq!(
            parse_status_flag("Ilse=drunkenness:0.8"),
            Ok(("Ilse".to_string(), StatusKind::Drunkenness, 0.8))
        );
        // A name may carry spaces; only the last `:` splits kind from value.
        assert_eq!(
            parse_status_flag("Old Nan=weariness:1"),
            Ok(("Old Nan".to_string(), StatusKind::Weariness, 1.0))
        );
        assert!(
            parse_status_flag("Ilse=sobriety:0.5").is_err(),
            "unknown kind"
        );
        assert!(
            parse_status_flag("Ilse=drunkenness:2").is_err(),
            "out of range"
        );
        assert!(
            parse_status_flag("Ilse=drunkenness:-0.1").is_err(),
            "out of range"
        );
        assert!(parse_status_flag("Ilse=drunkenness").is_err(), "no value");
        assert!(
            parse_status_flag("drunkenness:0.5").is_err(),
            "no name split"
        );
        assert!(parse_status_flag("=drunkenness:0.5").is_err(), "empty name");
    }

    #[test]
    fn the_final_state_block_prints_python_literals() {
        // `goal='None'` — the sentinel string, quoted, not a null (D15).
        assert_eq!(py_repr("None"), "'None'");
        assert_eq!(py_list(&[]), "[]");
        assert_eq!(
            py_list(&["Conny".to_string(), "Ilse".to_string()]),
            "['Conny', 'Ilse']"
        );
        assert_eq!(
            py_list(&["copper coin (c0prs)".to_string()]),
            "['copper coin (c0prs)']"
        );
    }

    #[test]
    fn repr_escapes_the_way_cpython_does() {
        assert_eq!(py_repr("it's"), "\"it's\"");
        assert_eq!(py_repr("it's \"quoted\""), "'it\\'s \"quoted\"'");
        assert_eq!(py_repr("a\nb\\c"), "'a\\nb\\\\c'");
    }

    #[test]
    fn the_shipped_assets_load() {
        let assets = Assets::load(
            City::Level,
            Path::new("../../assets"),
            Path::new("../../lore"),
            false,
            0,
        )
        .expect("the shipped assets load");
        assert_eq!(assets.player_spawn().0, Vec3::new(0.0, 0.91, 95.0));

        // The cast is seed.json's own characters plus every file below
        // lore/characters. Deriving that total rather than copying it keeps the
        // test from going stale each time the city gains a citizen — and, unlike
        // a hardcoded number, it fails when a character file silently does not
        // compose into the seed, which is the thing actually worth catching.
        let base: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string("../../assets/world/seed.json").expect("the seed is readable"),
        )
        .expect("the seed parses");
        let in_seed = base["characters"]
            .as_array()
            .expect("the seed lists characters")
            .len();
        let in_lore = cathedral_backends::world_data::character_sources(Path::new("../../lore"))
            .expect("the lore cast is readable")
            .len();

        assert!(
            in_lore > 100,
            "the lore cast lost its characters: {in_lore}"
        );
        assert_eq!(assets.seed.characters.len(), in_seed + in_lore);
    }

    /// A run that names no city has the streets of the one that climbs, as the game has.
    /// There is room on them for a thousand generated citizens, and open ground near
    /// everybody's start.
    #[test]
    fn the_city_that_climbs_is_the_default_and_the_level_one_loads_by_its_name() {
        let load = |city: &[&str]| {
            let shared = ["cathedral-headless", "--extra-ambient", "1000"];
            let args = Args::parse_from(shared.iter().chain(city));
            let [assets, lore] = ["assets", "lore"].map(|name| Path::new("../..").join(name));
            Assets::load(args.city, &assets, &lore, false, args.extra_ambient)
                .expect("the shipped assets load")
        };
        let [level, city] = [load(&["--city", "level"]), load(&[])];
        let streets = |assets: &Assets| assets.nav.clone().expect("the city has streets");
        assert!(!streets(&level).is_terraced() && streets(&city).is_terraced());

        let crowd = |assets: &Assets| {
            let cast = assets.seed.characters.iter();
            cast.filter(|c| c.lore.as_ref().is_some_and(|lore| lore.generated))
                .count()
        };
        assert_eq!([crowd(&level), crowd(&city)], [1000; 2]);

        let mut world = cathedral_sim::build_world(
            &city.seed,
            cathedral_sim::WorldConfig {
                area_map: city.areas.clone(),
                ..Default::default()
            },
        );
        world.shelters = city.shelters.clone();
        let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.0);
        let said =
            cathedral_sim::round::Round::new().seed(&mut world, &streets(&city), 0.0, &clock);
        let moved = |line: &&String| line.starts_with("[initial-surface]");
        let moved: Vec<_> = said.iter().filter(moved).collect();
        assert!(!moved.is_empty());
        assert!(
            !moved.iter().any(|line| line.contains("unresolved")),
            "{moved:?}"
        );
    }

    #[test]
    fn corrected_authored_starts_are_clear_of_residents_and_keep_outward_lanthorn_work() {
        let assets = Assets::load(
            City::Level,
            Path::new("../../assets"),
            Path::new("../../lore"),
            false,
            2000,
        )
        .unwrap();
        let nav = assets.nav.as_ref().unwrap();
        let mut world = cathedral_sim::build_world(
            &assets.seed,
            cathedral_sim::WorldConfig {
                area_map: assets.areas.clone(),
                ..Default::default()
            },
        );
        world.shelters = assets.shelters;
        let before: std::collections::BTreeMap<_, _> = world
            .characters
            .iter()
            .map(|(id, c)| (id.clone(), c.position_m()))
            .collect();
        let mut round = cathedral_sim::round::Round::new();
        let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.0);
        let diagnostics = round.seed(&mut world, nav, 0.0, &clock);
        let resident = ActorId::from_raw("x00000");
        let prompt =
            cathedral_sim::prompt::render_prompt(&world, &resident, None, &assets.prompts).unwrap();
        assert!(prompt.contains("**local_routine**") && prompt.contains("**your_routine**"));
        assert!(!prompt.contains("**your_round**") && !prompt.contains("rp_"));
        let corrections: Vec<_> = diagnostics
            .iter()
            .filter(|line| line.starts_with("[initial-surface]"))
            .collect();
        assert!(!corrections.is_empty());
        assert!(
            !corrections.iter().any(|line| line.contains("unresolved")),
            "{corrections:?}"
        );
        for line in &corrections {
            println!("{line}");
        }
        for (id, c) in &world.characters {
            if !corrections
                .iter()
                .any(|line| line.starts_with(&format!("[initial-surface] {id}:")))
            {
                continue;
            }
            assert!(nav.segment_walkable_exact(c.position_m(), c.position_m()));
            assert!(world.characters.iter().all(|(other, body)| other == id
                || !world.is_present(other)
                || c.position_m().distance(body.position_m()) >= 1.2));
        }
        let target = nav.node_point(nav.place("The Lanthorn").unwrap().node);
        for raw in ["amt4p", "em3rl"] {
            let id = ActorId::from_raw(raw);
            let start = world.characters[&id].position_m();
            assert!(start.distance(before[&id]) > 20.0 && start.distance(before[&id]) <= 40.0);
            let route = nav
                .connected_route(start, target, 0.3)
                .expect("the existing outward work leg routes safely");
            world.characters.get_mut(&id).unwrap().state.movement = Some(route.into_movement(0.0));
            for _ in 0..10 {
                let previous = world.characters[&id].position_m();
                world.step_movement(0.05, nav, None);
                assert!(nav.segment_walkable_exact(previous, world.characters[&id].position_m()));
            }
            assert!(world.characters[&id].position_m().distance(start) > 0.1);
        }
    }

    /// A canned chat-completions endpoint: enough HTTP to answer reqwest, and
    /// nothing more. The lib's `MockServer` is `#[cfg(test)]`-private to the
    /// library, and a bin is its own crate.
    fn stub_provider(replies: Vec<&'static str>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port is free");
        let base_url = format!("http://{}/v1", listener.local_addr().expect("bound"));
        std::thread::spawn(move || {
            for (stream, reply) in listener.incoming().zip(replies) {
                let Ok(mut stream) = stream else { return };
                // Read whatever the client sends; we answer the same way
                // regardless. One read is enough for a Content-Length body.
                let mut scratch = [0_u8; 8192];
                let _ = std::io::Read::read(&mut stream, &mut scratch);
                let body = format!(
                    r#"{{"choices": [{{"message": {{"content": "say {{\"text\": \"{reply}\"}}"}}}}]}}"#
                );
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = std::io::Write::write_all(&mut stream, response.as_bytes());
            }
        });
        base_url
    }

    /// The regression: with a real provider, the *second* speaking turn is
    /// harvested while the conversation floor is still presenting the first, so
    /// the scheduler parks it and leaves the turn in flight. The loop must not
    /// then block on a backend channel that has nothing left to send — nothing
    /// else can arrive on it, so it would wait out the whole `COMPLETION_TIMEOUT`
    /// and abort a healthy run with "the provider never answered". Only the clock
    /// releases a held turn.
    #[test]
    fn a_turn_parked_by_the_floor_does_not_wait_on_the_provider() {
        use cathedral_backends::config::{LlmSettings, Provider};

        let base_url = stub_provider(vec![
            "Good evening to you, traveller.",
            "And a good evening to you.",
        ]);
        let mut config = BackendsConfig::load(&BackendsOptions::default());
        config.llm = Ok(LlmSettings {
            provider: Provider::Moonshot,
            model: "kimi-k3".to_string(),
            base_url,
            api_key: "sk-test".to_string(),
            timeout_seconds: 5.0,
            content_parts: true,
            answer_effort: None,
        });

        let assets = Assets::load(
            City::Level,
            Path::new("../../assets"),
            Path::new("../../lore"),
            false,
            0,
        )
        .expect("the shipped assets");
        let (player_spawn, player_yaw) = assets.player_spawn();
        let handle = BackendsHandle::start(config, None).expect("the backends start");
        let http = Shared::new(handle.cognition());
        let engine = Engine::new(
            EngineConfig {
                player_id: ActorId::from_raw(PLAYER_ID),
                turn_delay_seconds: 1.0,
                // No speakers: the floor paces the cast by the reading estimate,
                // which is exactly the window that parks the second turn.
                tts_selected: TtsBackendKind::Off,
                ..EngineConfig::default()
            },
            &assets.seed,
            assets.areas,
            assets.catalog,
            assets.prompts,
            Box::new(http.clone()),
            Box::new(NullTranscription),
            Box::new(NullTts),
            Box::new(NullSight),
            Capabilities::new(true, false, false, false, false, TtsBackendKind::Off),
            (player_spawn, player_yaw),
            0,
            0.0,
        )
        .expect("the seed carries a player");

        let mut runner = Runner {
            engine,
            brain: Brain::Http {
                handle: Box::new(handle),
                http,
            },
            now: 0.0,
            verbose: false,
            printed_lines: 0,
            provider_failed: false,
            requires_news: false,
            last_office: None,
            trace_positions: false,
            trace_water: false,
            census_by_area: false,
            trace_motion: false,
            trace_work: false,
            frame_rate: None,
            trace_carts: false,
            press_time: Vec::new(),
            coherence: false,
            census_per_day: 16.0,
            trace_food: false,
            trace_pollen: false,
            pollen_per_day: 24.0,
            pollen_step: 0.4,
            tally: cathedral_sim::knowledge::pollen::CrossingTally::new(&[]),
        };

        let started = std::time::Instant::now();
        runner.run_ticks(2).expect("both turns finish");
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the loop blocked on an empty channel instead of on the clock"
        );
        assert!(!runner.provider_failed, "the stub answered both turns");
        // The floor really was held: both lines made the transcript.
        assert_eq!(runner.engine.transcript().len(), 2);
    }

    /// `--coherence` over the shipped case: the fresh world is coherent, and
    /// each fault staged into it is found as that fault and nothing else; the
    /// line counts as found only a matter whose last review established it.
    #[test]
    fn coherence_finds_each_staged_fault_and_nothing_else() {
        fn order(world: &mut World, notice: u64) -> &mut cathedral_sim::orders::Order {
            world
                .notices
                .get_mut(notice)
                .and_then(|notice| notice.order.as_mut())
                .expect("the hold's order")
        }
        let kinds = |coherence: &Coherence| -> Vec<Fault> {
            coherence.faults.iter().map(|(kind, _)| *kind).collect()
        };

        let args = Args::parse_from([
            "cathedral-headless",
            "--fake",
            "--city",
            "level",
            "--assets",
            "../../assets",
            "--cases",
            "../../assets/world/alibi_in_stone.json",
            "--start-day",
            "2",
        ]);
        let assets = Assets::load(args.city, &args.assets, Path::new("../../lore"), false, 0)
            .expect("the shipped assets");
        let (player_spawn, player_yaw) = assets.player_spawn();
        let clock = WorldClock::new(
            args.seconds_per_day,
            Office::Dayspring,
            args.start_day,
            DEFAULT_NIGHT_BRIGHTNESS,
        );
        let case_packs = read_packs("--cases", &args.cases).expect("the shipped case reads");
        let config = engine_config(
            &args,
            &assets,
            clock,
            MIN_TURN_DELAY_SECONDS,
            Vec::new(),
            case_packs,
        )
        .expect("the flags are valid");
        let mut engine = Engine::new(
            config,
            &assets.seed,
            assets.areas,
            assets.catalog,
            assets.prompts,
            Box::new(FakeCognition::new()),
            Box::new(NullTranscription),
            Box::new(NullTts),
            Box::new(NullSight),
            Capabilities::new(true, false, false, false, false, TtsBackendKind::Off),
            (player_spawn, player_yaw),
            0,
            0.0,
        )
        .expect("the shipped case installs");

        let mut clean = Coherence::new(engine.world());
        clean.observe(engine.world());
        clean.finish(engine.world());
        assert!(clean.faults.is_empty(), "{:?}", clean.faults);

        // The order the case began holding somebody on, searching again and
        // logged two game days ago.
        let now = engine.world().current_time.expect("a clock").game_days();
        let hold = engine
            .world()
            .notices
            .live()
            .iter()
            .find(|notice| {
                notice.order.as_ref().is_some_and(|order| {
                    order.inquiry.is_some() && order.state() == OrderState::Committed
                })
            })
            .expect("the case holds somebody")
            .id;
        order(engine.world_mut(), hold).push(OrderState::Searching, now - 2.0, "staged".into());
        let mut stuck = Coherence::new(engine.world());
        stuck.observe(engine.world());
        assert_eq!(kinds(&stuck), [Fault::Stuck], "{:?}", stuck.faults);
        order(engine.world_mut(), hold).log.pop();

        // A thing somebody holds, lying in a piece of furniture as well.
        let held = engine
            .world()
            .characters
            .values()
            .find_map(|character| character.holds().first().cloned())
            .expect("somebody holds something");
        engine.world_mut().things.placed.insert(held.clone(), "staged".into());
        let mut twice = Coherence::new(engine.world());
        twice.observe(engine.world());
        assert_eq!(kinds(&twice), [Fault::TwoPlaces], "{:?}", twice.faults);
        engine.world_mut().things.placed.remove(&held);

        // An agreement decided in the run, then decided again the other way.
        let was = engine.world().agreements[0].state;
        let mut redecided = Coherence::new(engine.world());
        engine.world_mut().agreements[0].state = AgreementState::Kept;
        redecided.observe(engine.world());
        assert!(redecided.faults.is_empty(), "{:?}", redecided.faults);
        engine.world_mut().agreements[0].state = AgreementState::Broken;
        redecided.observe(engine.world());
        assert_eq!(kinds(&redecided), [Fault::DecidedTwice], "{:?}", redecided.faults);
        engine.world_mut().agreements[0].state = was;

        // A review that came up short is not a matter found; a full one is.
        let found = |coherence: &Coherence, world: &World| -> usize {
            let line = coherence.report(world).remove(0);
            let (head, _) = line.split_once(" found)").expect("the found count");
            head.rsplit('(').next().and_then(|count| count.parse().ok()).expect("a count")
        };
        let before = found(&clean, engine.world());
        let open = engine
            .world()
            .inquiries
            .iter()
            .position(|inquiry| inquiry.finding.is_none())
            .expect("a matter not yet reviewed");
        let held = engine.world().current_time.expect("a clock");
        engine.world_mut().inquiries[open].finding = Some(cathedral_sim::inquiry::Finding {
            held,
            accounts: 1,
            sources: 0,
            missing: vec![cathedral_sim::inquiry::Support::IndependentSource],
        });
        assert_eq!(found(&clean, engine.world()), before, "a short review");
        if let Some(finding) = engine.world_mut().inquiries[open].finding.as_mut() {
            finding.missing.clear();
        }
        assert_eq!(found(&clean, engine.world()), before + 1, "a full review");
        engine.world_mut().inquiries[open].finding = None;

        // A matter gone by the end of the run.
        let mut reseeded = Coherence::new(engine.world());
        engine.world_mut().inquiries.remove(0);
        reseeded.observe(engine.world());
        reseeded.finish(engine.world());
        assert_eq!(kinds(&reseeded), [Fault::Reseeded], "{:?}", reseeded.faults);
    }

    /// `--load` goes on from a save, so a flag that shapes or pokes a fresh
    /// world beside it is refused rather than ignored or, for `--say` from the
    /// spawn, written over the restored player. Defaults are no conflict.
    #[test]
    fn load_refuses_the_fresh_world_flags() {
        let parse = |extra: &[&str]| {
            let base = ["cathedral-headless", "--fake", "--load", "slot"];
            Args::try_parse_from(base.iter().chain(extra))
        };
        assert!(parse(&["--watch-clock", "1", "--coherence"]).is_ok());
        assert!(parse(&["--night-office", "--facts", "pack.json"]).is_ok());
        for flag in [
            &["--say", "hello"][..],
            &["--extra-ambient", "2000"],
            &["--know-everybody"],
            &["--trace-knowledge"],
            &["--pollen-seed", "Wick"],
            &["--cases", "pack.json"],
            &["--seconds-per-day", "300"],
            &["--start-day", "2"],
            &["--start-office", "waning"],
            &["--weather", "clear"],
        ] {
            let refused = parse(flag).expect_err("refused beside --load");
            assert_eq!(
                refused.kind(),
                clap::error::ErrorKind::ArgumentConflict,
                "{flag:?}"
            );
        }
    }
}
