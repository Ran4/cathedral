//! Simulation checkpoints (D06, Alibi R2): a restored city carries on exactly
//! as the saved one would have.
//!
//! Every scenario builds the shipped city — the real cast, nav, areas,
//! shelters and weather, with the Night Office and the knowledge layer on — on
//! the deterministic fake provider. Engine A runs uninterrupted. At the capture
//! point A is checkpointed (a read-only borrow, so A carries on undisturbed)
//! and the checkpoint is encoded to bytes; engine C is decoded and restored
//! from those bytes with fresh services, as a newly started game would be. A
//! and C then take identical steps and must say the same things poll for poll,
//! and every few polls re-encode to the same checkpoint — request ids aside,
//! since each belongs to its own provider.
//!
//! Where an LLM call was out at the capture, the claim is conservation: asked
//! once more, answered once.
//!
//! Under the developer's 40%-of-one-core cap, two test threads is plenty:
//!
//! ```sh
//! cargo test -p cathedral-backends --test checkpoints -- --test-threads=2
//! ```

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    rc::Rc,
    sync::{Arc, OnceLock},
    time::Instant,
};

use cathedral_backends::{
    save::{self, HostSave, SaveGame},
    world_data::load_world_seed,
};
use cathedral_sim::{
    ActorId, AreaMap, BodySlot, CHECKPOINT_VERSION, Capabilities, Checkpoint, Cognition,
    CognitionBusy, Engine, EngineCommand, EngineConfig, EngineMessage, FactId, FakeCognition,
    IdleCognitionMode, ItemId, NavData, NightOfficeConfig, NullSight, NullTranscription, NullTts,
    Office, PromptEnv, RequestId, RestoreError, ShelterMap, Significance, SoundCatalog,
    SpatialActorUpdate, StageConfig, TtsBackendKind, Vec3, WeatherConfig, WeatherKind,
    WeatherMode, WorldClock, WorldSeed, WorldTime,
    agreements::AgreementState, custody::Confinement, inquiry::{Lodged, Scope, Support},
    knowledge, off_plane,
    orders::{Order, OrderState}, rooms::{DoorOp, DoorState, ROOMS_JSON},
    things::{self, End, FurnitureOp},
};
use serde_json::Value;

/// One poll: the movement tick, so every poll steps the city.
const STEP: f64 = 0.05;
/// The longest poll whose every slice the movers still step: for a long walk
/// that matters, an eighth of the polls.
const WALK_STEP: f64 =
    cathedral_sim::MOVEMENT_TICK_SECONDS * cathedral_sim::MAX_MOVEMENT_CATCHUP_SLICES as f64;
/// How often the twins' re-encoded checkpoints are compared.
const COMPARE_EVERY: usize = 50;
/// Off the edge of the cast, where nobody is on stage with the player.
const FAR_CORNER: Vec3 = Vec3::new(-360.0, cathedral_sim::WALK_Y, -470.0);
const ILSE: &str = "k0fb1";
const PLAYER: &str = "player";
/// The miller, who owes the player for a sack in the dev orders pack.
const MILLER: &str = "e7mil";

#[derive(Clone, Default)]
struct SharedCognition(Rc<RefCell<FakeCognition>>);

impl Cognition for SharedCognition {
    fn request(&mut self, prompt: String) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request(prompt)
    }

    fn request_night(
        &mut self,
        prompt: String,
        max_output_tokens: Option<u32>,
    ) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request_night(prompt, max_output_tokens)
    }
}

impl SharedCognition {
    fn prompts(&self) -> Vec<String> {
        self.0.borrow().prompts().to_vec()
    }
}

/// The shipped data, parsed once per test binary. Each engine gets its own
/// copies of the assets; the immutable nav and shelters are shared, as they
/// are behind an `Arc` in the game.
struct Assets {
    seed: WorldSeed,
    areas: AreaMap,
    catalog: SoundCatalog,
    prompts: [String; 3],
    nav: Arc<NavData>,
    shelters: Arc<ShelterMap>,
    /// The dev case pack: two small disputes among the shipped cast.
    dev_cases: String,
    /// The dev rooms pack: three posts at the dev building, three keys, and
    /// the things in its hall's furniture and whose that furniture is.
    dev_rooms: String,
    /// The dev orders pack: a finding that gives an order, a finding that
    /// recalls it, and a sergeant posted in earshot of the first reviewer.
    dev_orders: String,
    /// The dev Tallage pack: the hoist's matter, and the keeper's assistant's
    /// walk up to the comparison room and back while a load goes up.
    dev_tallage: String,
    /// The dev history pack: facts dated from the opening, accounts lodged
    /// before it, a butcher held at the River Gate on a finding until its
    /// review, a memory and a standing leave.
    dev_findings: String,
    /// The shipped case, which a fresh game world opens with.
    alibi_in_stone: String,
}

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let assets = root.join("assets");
        let read = |relative: &str| {
            std::fs::read_to_string(assets.join(relative))
                .unwrap_or_else(|error| panic!("{relative}: {error}"))
        };
        Assets {
            seed: load_world_seed(&assets, &root.join("lore")).expect("the shipped world loads"),
            areas: AreaMap::from_json_str(&read("world/areas.json")).expect("areas"),
            catalog: SoundCatalog::from_toml_str(&read("sounds/catalog.toml")).expect("sounds"),
            prompts: [
                read("prompts/turn.j2"),
                read("prompts/night.j2"),
                read("prompts/strings.toml"),
            ],
            nav: Arc::new(
                NavData::from_parts(
                    &read("world/navigation.json"),
                    &std::fs::read(assets.join("world/navigation.bin")).expect("the baked nav"),
                )
                .and_then(|nav| nav.with_rooms(ROOMS_JSON))
                .expect("the nav graph and its rooms layer load"),
            ),
            shelters: Arc::new(
                ShelterMap::from_json_str(&read("world/shelters.json")).expect("shelters"),
            ),
            dev_cases: read("world/dev_cases.json"),
            dev_rooms: read("world/dev_rooms.json"),
            dev_orders: read("world/dev_orders.json"),
            dev_tallage: read("world/dev_tallage.json"),
            dev_findings: read("world/dev_findings.json"),
            alibi_in_stone: read("world/alibi_in_stone.json"),
        }
    })
}

fn prompts() -> PromptEnv {
    let [turn, night, strings] = &assets().prompts;
    PromptEnv::new(turn, night, strings).expect("prompts")
}

fn config(start: Office) -> EngineConfig {
    let assets = assets();
    EngineConfig {
        fake_mode: true,
        tts_selected: TtsBackendKind::Off,
        // The game's own gate: idle turns go to whoever is near the player.
        idle_mode: IdleCognitionMode::Stage,
        stage: StageConfig::default(),
        clock: WorldClock::new(
            3_600.0,
            start,
            0,
            cathedral_sim::engine::DEFAULT_NIGHT_BRIGHTNESS,
        ),
        weather: WeatherConfig {
            enabled: true,
            seed: 11,
            mode: WeatherMode::Timeline,
            frequency: 1.0,
        },
        shelters: Arc::clone(&assets.shelters),
        nav: Some(Arc::clone(&assets.nav)),
        night_office: NightOfficeConfig {
            enabled: true,
            ..NightOfficeConfig::default()
        },
        ..EngineConfig::default()
    }
}

/// [`config`] for a game told to load the dev case pack.
fn config_with_dev_cases(start: Office) -> EngineConfig {
    EngineConfig {
        case_packs: vec![assets().dev_cases.clone()],
        ..config(start)
    }
}

/// [`config`] for a game told to load the dev rooms pack.
fn config_with_dev_rooms(start: Office) -> EngineConfig {
    EngineConfig {
        case_packs: vec![assets().dev_rooms.clone()],
        ..config(start)
    }
}

/// [`config`] for a game told to load the dev orders pack over the rooms
/// pack, which puts its subject behind a locked door.
fn config_with_dev_orders(start: Office) -> EngineConfig {
    EngineConfig {
        case_packs: vec![assets().dev_rooms.clone(), assets().dev_orders.clone()],
        ..config(start)
    }
}

/// [`config`] for a game told to load the dev Tallage pack.
fn config_with_dev_tallage(start: Office) -> EngineConfig {
    EngineConfig {
        case_packs: vec![assets().dev_tallage.clone()],
        ..config(start)
    }
}

/// [`config`] for a game told to load the dev history pack over the rooms
/// pack, whose chest its standing leave is for.
fn config_with_dev_findings(start: Office) -> EngineConfig {
    EngineConfig {
        case_packs: vec![assets().dev_rooms.clone(), assets().dev_findings.clone()],
        ..config(start)
    }
}

/// [`config`] for a fresh world with the shipped case, as the game opens one.
fn config_with_case(start: Office) -> EngineConfig {
    EngineConfig {
        case_packs: vec![assets().alibi_in_stone.clone()],
        ..config(start)
    }
}

/// [`config`] for a fresh world with all five dev packs and then the shipped
/// case laid over them.
fn config_with_every_pack(start: Office) -> EngineConfig {
    let assets = assets();
    EngineConfig {
        case_packs: vec![
            assets.dev_cases.clone(),
            assets.dev_rooms.clone(),
            assets.dev_orders.clone(),
            assets.dev_tallage.clone(),
            assets.dev_findings.clone(),
            assets.alibi_in_stone.clone(),
        ],
        ..config(start)
    }
}

fn capabilities() -> Capabilities {
    Capabilities::new(true, false, false, false, false, TtsBackendKind::Off)
}

/// One running engine and the fake provider whose answers the host loop feeds
/// back, exactly as the game's pump and the headless runner do.
struct City {
    engine: Engine,
    cognition: SharedCognition,
    now: f64,
    spatial_seq: i64,
    /// Engine seconds each poll advances: [`STEP`], or [`WALK_STEP`] for a
    /// long stretch.
    step_seconds: f64,
}

impl City {
    fn new(start: Office, player_at: Vec3) -> Self {
        Self::with_crowd(start, player_at, 0)
    }

    /// The city with `extra` generated residents, placed as the game places
    /// `extra_ambient_npcs`.
    fn with_crowd(start: Office, player_at: Vec3, extra: usize) -> Self {
        let assets = assets();
        let crowded;
        let seed = if extra == 0 {
            &assets.seed
        } else {
            let occupied: Vec<Vec3> =
                assets.seed.characters.iter().map(|sheet| sheet.position_m).collect();
            let crowd = cathedral_sim::generate_ambient(&assets.nav, extra, 0, &occupied, &[])
                .expect("a small crowd places");
            crowded = assets
                .seed
                .clone()
                .with_extra_ambient(crowd.sheets)
                .expect("the generated crowd is valid");
            &crowded
        };
        Self::build(config(start), seed, player_at)
    }

    /// The city with the dev case pack installed at its creation.
    fn with_dev_cases(start: Office, player_at: Vec3) -> Self {
        Self::build(config_with_dev_cases(start), &assets().seed, player_at)
    }

    /// The city with the dev rooms pack installed at its creation.
    fn with_dev_rooms(start: Office, player_at: Vec3) -> Self {
        Self::build(config_with_dev_rooms(start), &assets().seed, player_at)
    }

    /// The city with the dev rooms and orders packs installed at its creation.
    fn with_dev_orders(start: Office, player_at: Vec3) -> Self {
        Self::build(config_with_dev_orders(start), &assets().seed, player_at)
    }

    /// The city with the dev Tallage pack installed at its creation.
    fn with_dev_tallage(start: Office, player_at: Vec3) -> Self {
        Self::build(config_with_dev_tallage(start), &assets().seed, player_at)
    }

    /// The city with the dev rooms and history packs installed at its
    /// creation.
    fn with_dev_findings(start: Office, player_at: Vec3) -> Self {
        Self::build(config_with_dev_findings(start), &assets().seed, player_at)
    }

    /// The city with the shipped case installed at its creation.
    fn with_case(start: Office, player_at: Vec3) -> Self {
        Self::build(config_with_case(start), &assets().seed, player_at)
    }

    fn build(config: EngineConfig, seed: &WorldSeed, player_at: Vec3) -> Self {
        let assets = assets();
        let cognition = SharedCognition::default();
        let engine = Engine::new(
            config,
            seed,
            assets.areas.clone(),
            assets.catalog.clone(),
            prompts(),
            Box::new(cognition.clone()),
            Box::new(NullTranscription),
            Box::new(NullTts),
            Box::new(NullSight),
            capabilities(),
            (player_at, 0.0),
            0,
            0.0,
        )
        .expect("the shipped city builds");
        Self {
            engine,
            cognition,
            now: 0.0,
            spatial_seq: 0,
            step_seconds: STEP,
        }
    }

    /// Beside Ilse, where the stage is never empty.
    fn beside_ilse() -> Self {
        let ilse = assets()
            .seed
            .character(&ActorId::from_raw(ILSE))
            .expect("Ilse is in the shipped cast")
            .position_m;
        Self::new(Office::Dayspring, ilse + Vec3::new(1.2, 0.0, 0.0))
    }

    /// A new process loading a save: decode, then restore with fresh services.
    fn restored(bytes: &[u8], spatial_seq: i64) -> Result<Self, RestoreError> {
        let checkpoint: Checkpoint = serde_json::from_slice(bytes).expect("a checkpoint decodes");
        Self::from_checkpoint(checkpoint, spatial_seq)
    }

    fn from_checkpoint(checkpoint: Checkpoint, spatial_seq: i64) -> Result<Self, RestoreError> {
        Self::restore_under(checkpoint, spatial_seq, config(Office::Dayspring))
    }

    /// Restore under this run's config, which may differ from the saver's.
    fn restore_under(
        checkpoint: Checkpoint,
        spatial_seq: i64,
        config: EngineConfig,
    ) -> Result<Self, RestoreError> {
        let assets = assets();
        let now = checkpoint.now;
        let cognition = SharedCognition::default();
        let engine = Engine::restore(
            checkpoint,
            config,
            assets.areas.clone(),
            assets.catalog.clone(),
            prompts(),
            Box::new(cognition.clone()),
            Box::new(NullTranscription),
            Box::new(NullTts),
            Box::new(NullSight),
            capabilities(),
        )?;
        Ok(Self {
            engine,
            cognition,
            now,
            spatial_seq,
            step_seconds: STEP,
        })
    }

    fn step(&mut self, commands: Vec<EngineCommand>) -> Vec<EngineMessage> {
        self.now += self.step_seconds;
        let mut all: Vec<EngineCommand> = self
            .cognition
            .0
            .borrow_mut()
            .drain_completions()
            .into_iter()
            .map(EngineCommand::LlmCompletion)
            .collect();
        all.extend(commands);
        self.engine.poll(self.now, all)
    }

    fn capture(&self) -> Vec<u8> {
        serde_json::to_vec(&self.engine.checkpoint(self.now)).expect("a checkpoint encodes")
    }

    fn position_of(&self, actor: &str) -> Vec3 {
        self.engine.world().characters[&ActorId::from_raw(actor)].position_m()
    }

    /// The player keeps at Ilse's shoulder, as a player walking with her
    /// would: a fresh spatial update every poll.
    fn follow_ilse(&mut self) -> (EngineCommand, i64) {
        let command = self.stand_beside(ILSE);
        (command, self.spatial_seq)
    }

    /// The spatial update that puts the player at `actor`'s shoulder.
    fn stand_beside(&mut self, actor: &str) -> EngineCommand {
        let at = self.position_of(actor) + Vec3::new(1.2, 0.0, 0.0);
        self.stand_at(at)
    }

    /// The spatial update that puts the player at `at`.
    fn stand_at(&mut self, at: Vec3) -> EngineCommand {
        self.spatial_seq += 1;
        EngineCommand::SpatialUpdate {
            spatial_seq: self.spatial_seq,
            updates: vec![SpatialActorUpdate::new(ActorId::from_raw(PLAYER), at, None)],
        }
    }

    /// Step until `until` holds, failing after `limit` polls.
    fn step_until(
        &mut self,
        limit: usize,
        what: &str,
        mut commands: impl FnMut(&mut City, usize) -> Vec<EngineCommand>,
        mut until: impl FnMut(&City, &[EngineMessage]) -> bool,
    ) {
        let mut diagnostics: Vec<String> = Vec::new();
        for poll in 0..limit {
            let commands = commands(self, poll);
            let messages = self.step(commands);
            if until(self, &messages) {
                return;
            }
            diagnostics.extend(messages.into_iter().filter_map(|message| match message {
                EngineMessage::Diagnostic(line) => Some(line),
                _ => None,
            }));
        }
        let tail = &diagnostics[diagnostics.len().saturating_sub(12)..];
        panic!(
            "{what} did not happen within {limit} polls; the last diagnostics:\n{}",
            tail.join("\n")
        );
    }
}

/// A and C after a capture, stepped together.
struct Twins {
    a: City,
    c: City,
    polls: usize,
}

impl Twins {
    fn split(a: City) -> Self {
        let bytes = a.capture();
        let mut c = City::restored(&bytes, a.spatial_seq).expect("the capture restores");
        c.step_seconds = a.step_seconds;
        assert_same_world(&a, &c);
        Self { a, c, polls: 0 }
    }

    /// One identical step for both; asserts they said the same things and,
    /// every [`COMPARE_EVERY`] polls, that they are the same city. Returns
    /// what C said.
    fn step(&mut self, commands: Vec<EngineCommand>) -> Vec<EngineMessage> {
        let mut from_a = self.a.step(commands.clone());
        let mut from_c = self.c.step(commands);
        // C's first poll republishes `Ready` and every hot channel, as at
        // startup; the journal is a once-a-second presentation cache whose
        // phase a restore resets.
        let first = self.polls == 0;
        for messages in [&mut from_a, &mut from_c] {
            messages.retain(|message| !(first && republished(message) || is_journal(message)));
        }
        assert_same_messages(self.polls, &from_a, &from_c);
        self.polls += 1;
        if self.polls % COMPARE_EVERY == 0 {
            self.assert_same_city();
        }
        from_c
    }

    fn steps(
        &mut self,
        count: usize,
        mut commands: impl FnMut(&mut City, usize) -> Vec<EngineCommand>,
    ) -> Vec<EngineMessage> {
        let mut said = Vec::new();
        for poll in 0..count {
            let commands = commands(&mut self.a, poll);
            self.c.spatial_seq = self.a.spatial_seq;
            said.extend(self.step(commands));
        }
        self.assert_same_city();
        said
    }

    fn assert_same_city(&self) {
        let (a, c) = (masked(&self.a), masked(&self.c));
        if a != c {
            panic!(
                "poll {}: the restored city diverged at {}",
                self.polls,
                first_difference(&a, &c, String::new()).unwrap_or_default()
            );
        }
        assert_same_world(&self.a, &self.c);
    }
}

/// The two worlds as values. The encoded comparison cannot see a field the
/// checkpoint does not write; this one sees the assets, switches and place
/// indexes a restore rebinds or rebuilds. The host's spatial sequence is the
/// one thing a restore resets on purpose.
fn assert_same_world(a: &City, c: &City) {
    let saved = a.engine.world();
    let mut world = c.engine.world().clone();
    world.spatial_sequence = saved.spatial_sequence;
    if world == *saved {
        return;
    }
    macro_rules! differing {
        ($($field:ident),*) => {
            [$((stringify!($field), world.$field == saved.$field)),*]
                .into_iter()
                .filter_map(|(name, same)| (!same).then_some(name))
                .collect::<Vec<_>>()
        };
    }
    let fields = differing!(
        area_map, characters, roster, items, item_catalog, offers, world_revision,
        event_sequence, sounds_enabled, view_cone_degrees, sound_catalog, current_time,
        current_weather, shelters, nav, places, needle_claim, notices, custody, dogs, marks,
        mark_catalog, marks_enabled, mark_kinds, door_states, things, ward_moods, knowledge,
        fact_catalog, salience, knowledge_enabled, area_adjacency, household_doors, inquiries,
        agreements, pollen_no_salience
    );
    panic!("the restored world differs in {fields:?} (empty: a crate-private field)");
}

fn republished(message: &EngineMessage) -> bool {
    matches!(
        message,
        EngineMessage::Ready { .. }
            | EngineMessage::Lamps { .. }
            | EngineMessage::Dogs { .. }
            | EngineMessage::LawStanding { .. }
            | EngineMessage::ChalkStanding { .. }
            | EngineMessage::WardHeat { .. }
            | EngineMessage::ResidentStates { .. }
            | EngineMessage::Case { .. }
            | EngineMessage::Things { .. }
    )
}

fn is_journal(message: &EngineMessage) -> bool {
    matches!(message, EngineMessage::Journal { .. })
}

fn assert_same_messages(poll: usize, a: &[EngineMessage], c: &[EngineMessage]) {
    if a == c {
        return;
    }
    let index = a
        .iter()
        .zip(c)
        .position(|(x, y)| x != y)
        .unwrap_or(a.len().min(c.len()));
    let excerpt = |message: Option<&EngineMessage>| {
        format!("{message:?}").chars().take(800).collect::<String>()
    };
    panic!(
        "poll {poll}: message {index} differs (A said {}, C said {})\nA: {}\nC: {}",
        a.len(),
        c.len(),
        excerpt(a.get(index)),
        excerpt(c.get(index))
    );
}

/// The checkpoint as JSON, with the provider-assigned request ids blanked.
fn masked(city: &City) -> Value {
    let mut value =
        serde_json::to_value(city.engine.checkpoint(city.now)).expect("a checkpoint encodes");
    for pointer in [
        "/state/scheduler/in_flight/request_id",
        "/state/scheduler/held_result/request_id",
        "/state/night/in_flight/request_id",
    ] {
        if let Some(slot) = value.pointer_mut(pointer) {
            *slot = Value::Null;
        }
    }
    value
}

/// The JSON pointer of the first place two values differ, with both sides.
fn first_difference(a: &Value, b: &Value, path: String) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let keys: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
            keys.into_iter().find_map(|key| {
                let (p, q) = (
                    x.get(key).unwrap_or(&Value::Null),
                    y.get(key).unwrap_or(&Value::Null),
                );
                first_difference(p, q, format!("{path}/{key}"))
            })
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find_map(|(index, (p, q))| first_difference(p, q, format!("{path}/{index}"))),
        _ if a == b => None,
        _ => {
            let show = |value: &Value| value.to_string().chars().take(300).collect::<String>();
            Some(format!("{path}: A {} / C {}", show(a), show(b)))
        }
    }
}

/// The prompts A sent that C was answered on: exchanges archived by C whose
/// prompt is `prompt`.
fn answered(messages: &[EngineMessage], prompt: &str) -> usize {
    messages
        .iter()
        .filter(|message| {
            matches!(message, EngineMessage::PromptExchange { prompt: sent, answer: Some(_), .. } if sent == prompt)
        })
        .count()
}

fn sounded(messages: &[EngineMessage], sound: &str) -> usize {
    messages
        .iter()
        .filter(|message| matches!(message, EngineMessage::Sound { sound_id, .. } if sound_id == sound))
        .count()
}

/// The night's answers, by whom: the fake answers a reflection with a
/// memory of the day or a ward's mood, which no daytime turn does.
fn reflections(messages: &[EngineMessage]) -> Vec<ActorId> {
    messages
        .iter()
        .filter_map(|message| match message {
            EngineMessage::PromptExchange {
                actor_id,
                answer: Some(answer),
                ..
            } if answer.starts_with("remember {\"memory\": \"I, ")
                || answer.starts_with("ward_mood") =>
            {
                Some(actor_id.clone())
            }
            _ => None,
        })
        .collect()
}

/// The ladder's own state, which has no accessor, as a checkpoint writes it.
fn round_entry(city: &City, pointer: &str) -> Option<Value> {
    serde_json::to_value(city.engine.round())
        .expect("the round encodes")
        .pointer(pointer)
        .cloned()
}

fn none(_: &mut City, _: usize) -> Vec<EngineCommand> {
    Vec::new()
}

fn follow(city: &mut City, _: usize) -> Vec<EngineCommand> {
    vec![city.follow_ilse().0]
}

fn sixty_times(_: &mut City, poll: usize) -> Vec<EngineCommand> {
    if poll == 0 {
        vec![EngineCommand::CycleTimeScale, EngineCommand::CycleTimeScale]
    } else {
        Vec::new()
    }
}

fn player_say(city: &mut City, text: &str) -> Vec<EngineCommand> {
    let (follow, spatial_seq) = city.follow_ilse();
    vec![
        follow,
        EngineCommand::PlayerSay {
            request_id: format!("say-{spatial_seq}"),
            text: text.to_string(),
            position_m: city.position_of(PLAYER),
            spatial_seq,
        },
    ]
}

// ------------------------------------------------------------------ round trip

#[test]
fn the_shipped_city_round_trips_through_a_save_slot_unchanged() {
    let mut a = City::beside_ilse();
    a.step_until(400, "a busy afternoon", sixty_times, |city, _| {
        city.now > 15.0
    });

    let started = Instant::now();
    let checkpoint = a.engine.checkpoint(a.now);
    let captured = started.elapsed();
    let dir = std::env::temp_dir().join(format!("cathedral-saves-{}", std::process::id()));
    let game = SaveGame {
        checkpoint,
        host: HostSave {
            pitch: 0.25,
            flying: true,
        },
    };
    save::write_slot(&dir, "roundtrip", &game).expect("writes");
    // Again, so the first is kept as the backup.
    let written = save::write_slot(&dir, "roundtrip", &game).expect("writes again");
    assert!(dir.join("roundtrip.bak").exists() && !dir.join("roundtrip.tmp").exists());
    let listed = save::list_slots(&dir);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].1.label, game.checkpoint.label);

    let started = Instant::now();
    let read = save::read_slot(&dir, "roundtrip").expect("reads");
    let decoded = started.elapsed();
    assert_eq!(read.host, game.host);
    let started = Instant::now();
    let c = City::from_checkpoint(read.checkpoint, a.spatial_seq).expect("restores");
    let restored = started.elapsed();
    let _ = std::fs::remove_dir_all(&dir);
    eprintln!(
        "[checkpoint] authored city ({}): capture {:.1} ms, encode+check+gzip {:.1} ms, \
         write {:.1} ms, read+decode {:.1} ms, restore {:.1} ms, {} bytes JSON, {} bytes on disk",
        game.checkpoint.label,
        captured.as_secs_f64() * 1e3,
        written.encode_ms,
        written.write_ms,
        decoded.as_secs_f64() * 1e3,
        restored.as_secs_f64() * 1e3,
        written.json_bytes,
        written.file_bytes
    );

    // Restored and re-encoded with no poll between: the same city.
    let (first, again) = (masked(&a), masked(&c));
    assert!(
        first == again,
        "{}",
        first_difference(&first, &again, String::new()).unwrap_or_default()
    );
    assert_same_world(&a, &c);
    assert_eq!(c.engine.world().spatial_sequence, -1, "the host counts its own updates");
}

#[test]
fn a_run_without_weather_loads_a_rainy_save_dry() {
    let mut a = City::new(Office::Dayspring, FAR_CORNER);
    let said = a.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Rain,
        intensity: Some(0.8),
    }]);
    assert!(said.iter().any(
        |message| matches!(message, EngineMessage::Weather(sample) if sample.kind == WeatherKind::Rain)
    ));
    let checkpoint: Checkpoint = serde_json::from_slice(&a.capture()).expect("decodes");
    let mut dry = config(Office::Dayspring);
    dry.weather.enabled = false;
    let mut c = City::restore_under(checkpoint, a.spatial_seq, dry).expect("restores");
    let skies: Vec<WeatherKind> = c
        .step(Vec::new())
        .into_iter()
        .filter_map(|message| match message {
            EngineMessage::Weather(sample) => Some(sample.kind),
            _ => None,
        })
        .collect();
    assert_eq!(skies, vec![WeatherKind::Clear], "this run's switch, not the save's");
}

/// Who thinks next is the developer's cost knob (`idle_cognition.mode` in
/// `config.ron`), so a save made under the stage gate and loaded by a run set
/// to `"all"` takes turns in the city-wide order, as a fresh `"all"` run would.
#[test]
fn a_restored_city_takes_turns_in_this_runs_order() {
    let a = City::beside_ilse();
    let saved: Vec<ActorId> = a.engine.scheduler().turn_order().to_vec();
    assert_eq!(saved, cathedral_sim::stage_turn_order(a.engine.world()));
    let checkpoint: Checkpoint = serde_json::from_slice(&a.capture()).expect("decodes");
    let mut everyone = config(Office::Dayspring);
    everyone.idle_mode = IdleCognitionMode::All;
    let c = City::restore_under(checkpoint, a.spatial_seq, everyone).expect("restores");
    let order = c.engine.scheduler().turn_order();
    assert_eq!(order, cathedral_sim::background_turn_order(c.engine.world()));
    assert_ne!(order, saved, "the two modes weight the cast differently");
}

#[test]
fn two_captures_with_no_poll_between_them_are_the_same_bytes() {
    let mut a = City::beside_ilse();
    for _ in 0..20 {
        let commands = follow(&mut a, 0);
        a.step(commands);
    }
    assert_eq!(a.capture(), a.capture());
}

// ------------------------------------------------------------------ lockstep

#[test]
fn an_idle_city_at_sixty_times_rings_in_the_night_identically() {
    // From Waning to past the Snuffing: the Lamplight and Snuffing bells, the
    // lamps, the ward's curfew and the first of the night's reflections — with
    // a small generated crowd going home to rest, and chalk, a notice and a
    // raised word already abroad at the save.
    let mut a = City::with_crowd(Office::Waning, FAR_CORNER, 60);
    a.step_until(
        200,
        "five o'clock",
        |city, poll| {
            let mut commands = sixty_times(city, poll);
            if poll == 1 {
                commands.extend([
                    EngineCommand::DebugChalk {
                        kind: "ward_sign".to_string(),
                        anchor: "The Wickmarket".to_string(),
                    },
                    EngineCommand::DebugOwe {
                        who: ILSE.to_string(),
                    },
                    EngineCommand::DebugRaiseWord {
                        who: ILSE.to_string(),
                        topic: "bed".to_string(),
                        said: "the reeve's wife was at the Bellstand after curfew".to_string(),
                    },
                ]);
            }
            commands
        },
        |city, _| city.now >= 5.0,
    );
    let world = a.engine.world();
    assert!(
        !world.marks.is_empty() && !world.notices.live().is_empty(),
        "the chalk and the notice are up"
    );
    let mut twins = Twins::split(a);
    let said = twins.steps(260, none);
    assert!(sounded(&said, "town_bell") > 0, "no office rang");
    assert!(!reflections(&said).is_empty(), "nobody reflected");
}

#[test]
fn an_npc_turn_in_flight_is_asked_once_more_and_answered_once() {
    let mut a = City::beside_ilse();
    a.step_until(600, "an idle turn", follow, |city, _| {
        let scheduler = city.engine.scheduler();
        scheduler.in_flight_actor_id().is_some()
            && !scheduler.has_held_result()
            && !scheduler.in_flight_is_player_reaction()
    });
    let prompt = a.cognition.prompts().last().cloned().expect("a prompt went out");
    let mut twins = Twins::split(a);
    assert_eq!(
        twins.c.cognition.prompts(),
        vec![prompt.clone()],
        "the restored engine re-asks exactly the saved prompt"
    );
    let said = twins.steps(120, follow);
    assert_eq!(answered(&said, &prompt), 1, "answered exactly once");
}

#[test]
fn a_reply_held_for_the_floor_is_applied_once_and_never_re_asked() {
    let mut a = City::beside_ilse();
    a.step_until(
        800,
        "a reply held behind a line",
        |city, poll| {
            if poll == 10 {
                player_say(city, "Please wave at me")
            } else {
                follow(city, poll)
            }
        },
        |city, _| city.engine.scheduler().has_held_result(),
    );
    let prompt = a.cognition.prompts().last().cloned().expect("a prompt went out");
    let mut twins = Twins::split(a);
    assert!(twins.c.engine.scheduler().has_held_result());
    assert!(twins.c.cognition.prompts().is_empty(), "a received reply is not re-asked");
    let said = twins.steps(200, follow);
    assert_eq!(answered(&said, &prompt), 1, "applied exactly once");
}

#[test]
fn a_reaction_to_the_player_in_flight_survives_the_restore() {
    let mut a = City::beside_ilse();
    a.step_until(
        400,
        "a reaction to the player",
        |city, poll| {
            if poll == 10 {
                player_say(city, "What's your name?")
            } else {
                follow(city, poll)
            }
        },
        |city, _| city.engine.scheduler().in_flight_is_player_reaction(),
    );
    let prompt = a.cognition.prompts().last().cloned().expect("a prompt went out");
    let mut twins = Twins::split(a);
    assert!(
        twins.c.engine.scheduler().in_flight_is_player_reaction(),
        "still the player's lane"
    );
    let said = twins.steps(120, follow);
    assert_eq!(answered(&said, &prompt), 1, "answered exactly once");
}

#[test]
fn an_offer_made_before_the_save_is_accepted_after_it() {
    let coin = ItemId::from_raw("c0prs");
    let mut a = City::beside_ilse();
    a.step_until(
        800,
        "Ilse holding out her coin",
        |city, poll| {
            if poll == 10 {
                let (follow, spatial_seq) = city.follow_ilse();
                vec![
                    follow,
                    EngineCommand::DebugPlayerSay {
                        request_id: "ask".to_string(),
                        text: "Please offer me your coin".to_string(),
                        target_id: Some(ActorId::from_raw(ILSE)),
                        position_m: city.position_of(PLAYER),
                        spatial_seq,
                    },
                ]
            } else {
                follow(city, poll)
            }
        },
        |city, _| city.engine.world().offers.contains_key(&coin),
    );
    let mut twins = Twins::split(a);
    let said = twins.steps(80, |city, poll| {
        let (follow, spatial_seq) = city.follow_ilse();
        if poll == 5 {
            vec![
                follow,
                EngineCommand::PlayerAccept {
                    request_id: "accept".to_string(),
                    item_id: coin.clone(),
                    position_m: city.position_of(ILSE) + Vec3::new(1.2, 0.0, 0.0),
                    spatial_seq,
                },
            ]
        } else {
            vec![follow]
        }
    });
    assert!(said.iter().any(|message| matches!(
        message,
        EngineMessage::CommandResult { request_id, success: true, .. } if request_id == "accept"
    )));
    let player = &twins.c.engine.world().characters[&ActorId::from_raw(PLAYER)];
    assert!(player.holds().contains(&coin), "the coin changed hands");
}

#[test]
fn a_seizure_mid_escort_still_commits_after_the_restore() {
    let ilse = ActorId::from_raw(ILSE);
    let mut a = City::beside_ilse();
    a.step_until(
        200,
        "Ilse led away",
        |_, poll| {
            if poll == 2 {
                vec![EngineCommand::DebugSeize {
                    officer: "Ede Clove".to_string(),
                    target: Some(ILSE.to_string()),
                }]
            } else {
                Vec::new()
            }
        },
        |city, _| {
            city.now >= 2.0
                && city
                    .engine
                    .world()
                    .custody
                    .get(&ilse)
                    .is_some_and(|record| record.state == Confinement::InCharge)
        },
    );
    let mut twins = Twins::split(a);
    assert_eq!(
        twins.c.engine.world().custody.get(&ilse).map(|record| record.state),
        Some(Confinement::InCharge)
    );
    twins.steps(80, |_, poll| {
        if poll == 10 {
            vec![EngineCommand::DebugCommit {
                target: Some(ILSE.to_string()),
            }]
        } else {
            Vec::new()
        }
    });
    assert_eq!(
        twins.c.engine.world().custody.get(&ilse).map(|record| record.state),
        Some(Confinement::Committed)
    );
}

#[test]
fn a_fact_seeded_into_the_air_spreads_identically_after_the_restore() {
    let mut a = City::new(Office::Dayspring, FAR_CORNER);
    a.step_until(
        40,
        "a word in the Wick's air",
        |city, poll| {
            let mut commands = sixty_times(city, poll);
            if poll == 1 {
                commands.push(EngineCommand::DebugSeedFact {
                    fact: "ashe.salt.short".to_string(),
                    ward: Some("wick".to_string()),
                });
            }
            commands
        },
        |city, _| city.engine.world().knowledge.air_entries() > 0,
    );
    let held = |city: &City| {
        let world = city.engine.world();
        world
            .characters
            .keys()
            .map(|actor| world.knowledge.holdings_len(actor))
            .sum::<usize>()
    };
    let before = held(&a);
    let mut twins = Twins::split(a);
    twins.steps(300, none);
    assert!(held(&twins.c) > before, "nobody picked the word up");
}

#[test]
fn the_weather_turns_while_bell_strokes_are_still_owed() {
    let mut a = City::new(Office::Waning, FAR_CORNER);
    // The Lamplight bell: six strokes three seconds apart, the first on the
    // crossing and the rest owed. It is also some people's bedtime, so wait
    // out any reflection already in the air — that one is the night test's.
    a.step_until(300, "the Lamplight bell", sixty_times, |_, said| {
        sounded(said, "town_bell") > 0
    });
    a.step_until(40, "a quiet moment in the night lane", none, |city, _| {
        city.engine.night().in_flight_subject().is_none()
    });
    let mut twins = Twins::split(a);
    let said = twins.steps(360, |_, poll| match poll {
        3 => vec![EngineCommand::SetWeatherOverride {
            kind: WeatherKind::Rain,
            intensity: Some(0.8),
        }],
        200 => vec![EngineCommand::ClearWeatherOverride],
        _ => Vec::new(),
    });
    assert!(sounded(&said, "town_bell") >= 4, "the owed strokes rang");
    assert!(said.iter().any(
        |message| matches!(message, EngineMessage::Weather(sample) if sample.kind == WeatherKind::Rain)
    ));
}

/// A mason is kept talking from Dayspring. The High Wick bell gives him his
/// one turn to excuse himself, and the save falls there, between the excuse
/// and the walk. The loaded city still knows the walk he owed before the bell,
/// so he sets off home on the same poll as in the city that never stopped. A
/// restore that forgot it would take the walk home for the one owed when the
/// talk began and keep him standing; a save before the bell could not tell the
/// two apart.
#[test]
fn a_duty_that_comes_due_mid_talk_walks_once_after_the_restore() {
    const MASON: &str = "b5ewk";
    let mason = ActorId::from_raw(MASON);

    let mut a = City::new(Office::Dayspring, FAR_CORNER);
    // Fed, and under a clear sky: hunger and rain have rungs of their own, and
    // either would move him before the bell could.
    a.engine
        .world_mut()
        .characters
        .get_mut(&mason)
        .expect("the mason is in the shipped cast")
        .state
        .needs
        .hunger = cathedral_sim::HUNGER_MAX;
    let mut settings = sixty_times(&mut a, 0);
    settings.push(EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    });
    a.step(settings);

    let stood = a.position_of(MASON);
    let beside = a.stand_beside(MASON);
    let hail = EngineCommand::PlayerSay {
        request_id: "hail".to_string(),
        text: format!(
            "{}, stay and talk with me.",
            a.engine.world().characters[&mason].name()
        ),
        position_m: stood + Vec3::new(1.2, 0.0, 0.0),
        spatial_seq: a.spatial_seq,
    };
    a.step(vec![beside, hail]);
    assert_eq!(a.engine.conversation_partner(a.now), Some(&mason));

    let excused = format!("/people/{MASON}/excused");
    a.step_until(
        320,
        "the High Wick bell calling the mason away",
        none,
        |city, _| {
            let time = city.engine.world().current_time;
            time.is_some_and(|time| time.office == Office::HighWick)
                && round_entry(city, &excused) == Some(Value::Bool(true))
        },
    );
    assert_eq!(a.position_of(MASON), stood, "excused, and not yet walking");

    let mut twins = Twins::split(a);
    let owed = round_entry(&twins.c, &format!("/owed_at_hold/{MASON}/leg"))
        .filter(|leg| !leg.is_null())
        .expect("the save carries the walk he owed when the talk began");
    // The ladder comes round again within six seconds of the excuse.
    twins.steps(140, none);
    let walk = format!("/people/{MASON}/travel_target");
    for city in [&twins.a, &twins.c] {
        assert_eq!(
            city.engine.conversation_partner(city.now),
            Some(&mason),
            "the talk is still warm"
        );
        assert_ne!(
            city.position_of(MASON),
            stood,
            "and the bell took him all the same"
        );
        assert_ne!(
            round_entry(city, &walk),
            Some(owed.clone()),
            "on the walk the bell made due, not the one owed before it"
        );
    }
}

// ------------------------------------------------------------------ case packs

#[test]
fn the_dev_case_pack_installs_on_the_shipped_cast_and_a_restore_seeds_nothing() {
    let mut a = City::with_dev_cases(Office::Dayspring, FAR_CORNER);
    // One poll, so the save is of a city that has run and not of its seed.
    a.step(Vec::new());
    let world = a.engine.world();
    let ids: Vec<&str> = world.inquiries.iter().map(|inquiry| inquiry.id.as_str()).collect();
    assert_eq!(ids, ["dev_scaffold", "dev_barrow"]);
    // The trap is laid: two people repeat one witness, and one has the day wrong.
    let barrow = FactId::from_raw("dev.barrow");
    let told = |who: &str| {
        let held = knowledge::holds(world, &ActorId::from_raw(who), &barrow)
            .unwrap_or_else(|| panic!("{who} holds the barrow"));
        (held.hops, held.from.map(ActorId::into_string), held.view.day_offset)
    };
    assert_eq!(told("b0nll"), (0, None, 0));
    assert_eq!(told("b6clm"), (1, Some("b0nll".to_string()), -1));
    assert_eq!(told("b5ewk"), (1, Some("b0nll".to_string()), 0));

    // A restore reads the save and never a pack: the inquiries are there in a
    // run that configures none, and are not installed a second time in a run
    // that configures the same pack, as the game that saved does.
    let bytes = a.capture();
    for restoring in [config(Office::Dayspring), config_with_dev_cases(Office::Dayspring)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, a.spatial_seq, restoring).expect("restores");
        assert_eq!(c.engine.world().inquiries, world.inquiries);
        assert_same_world(&a, &c);
    }
}

/// The orders pack installs over the rooms pack on the shipped cast: the
/// handcart's finding orders Gude taken, the yard's finding recalls that
/// order, and the sergeant's Dayspring leg goes to the bench in earshot of the
/// reviewer. A restore reads none of it from either pack.
#[test]
fn the_dev_orders_pack_installs_over_the_rooms_pack_and_a_restore_seeds_nothing() {
    let mut a = City::with_dev_orders(Office::Dayspring, FAR_CORNER);
    a.step(Vec::new());
    let world = a.engine.world();
    let ids: Vec<&str> = world.inquiries.iter().map(|inquiry| inquiry.id.as_str()).collect();
    assert_eq!(ids, ["dev_hall_papers", "dev_handcart", "dev_handcart_found"]);
    let wanted = world.inquiries[1].order.as_ref().expect("the handcart's finding orders");
    assert_eq!(wanted.subject.as_str(), "p009h");
    assert_eq!(world.inquiries[2].recalls.as_deref(), Some("dev_handcart"));
    assert!(
        world.notices.live().iter().all(|notice| notice.order.is_none()),
        "no order before a finding"
    );

    let pack: Value = serde_json::from_str(&assets().dev_orders).expect("the pack is JSON");
    let post = &pack["posts"][0];
    let at: [f64; 3] = serde_json::from_value(post["at"].clone()).expect("a point");
    let sergeant = post["actor"].as_str().expect("an actor");
    assert_eq!(
        round_entry(&a, &format!("/people/{sergeant}/legs/1/at")),
        Some(serde_json::to_value(Vec3::from_array(at)).expect("a point encodes")),
        "the sergeant's Dayspring leg goes to the bench"
    );

    let bytes = a.capture();
    for restoring in [config(Office::Dayspring), config_with_dev_orders(Office::Dayspring)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, a.spatial_seq, restoring).expect("restores");
        assert_eq!(c.engine.world().inquiries, world.inquiries);
        assert_same_world(&a, &c);
    }
}

/// The history pack installs over the rooms pack on the shipped cast and nav.
/// Its facts are dated from the opening; the butcher stands committed at the
/// River Gate, out of the count of the law's arrests, on a finding read from
/// the guard's own account before the world began; the matter of the
/// sill-stones has the crier's account and a review after the coming
/// Lamplight; the matter of the candles wants an account of each of its
/// points, and its finding lets the player search the keeper's desk; the
/// keeper holds the hall's candle book, which the book's finding lets the
/// player take, and compares it with the chandler's docket, which the
/// lamplighter who brought the candles holds and keeps; the butcher remembers
/// the night, and the player has the keeper's leave for her chest for a week.
/// A restore reads none of it from either pack.
#[test]
fn the_dev_findings_pack_installs_over_the_rooms_pack_and_a_restore_seeds_nothing() {
    let [butcher, guard, crier, player, keeper, lamplighter] =
        ["dbskl", "p00ad", "hansl", PLAYER, "p00ao", "p004l"].map(ActorId::from_raw);
    let mut a = City::with_dev_findings(Office::Dayspring, FAR_CORNER);
    a.step(Vec::new());
    let world = a.engine.world();
    let ids: Vec<&str> = world.inquiries.iter().map(|inquiry| inquiry.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "dev_hall_papers",
            "dev_findings_drover",
            "dev_findings_sill",
            "dev_findings_candles",
            "dev_findings_book"
        ]
    );
    for fact in ["dev.findings.over_the_drover", "dev.findings.sill"] {
        let installed = world.knowledge.fact_by_id(&FactId::from_raw(fact)).expect(fact);
        assert_eq!(installed.day, Some(-1), "{fact}: the day before the opening");
    }

    let record = world.custody.get(&butcher).expect("held from the opening");
    let gate = world.places.named("The River Gate").expect("a station").point;
    let at = world.characters[&butcher].position_m();
    assert_eq!(
        (record.state, record.station.name.as_str(), record.authored),
        (Confinement::Committed, "The River Gate", true)
    );
    assert!(f64::hypot(at.x - gate.x, at.z - gate.z) < 0.5, "at the gate: {at:?}");
    assert_eq!(world.custody.arrest_count(), 0);
    assert_eq!(
        cathedral_sim::orders::grounds(world, record),
        Some((guard.clone(), Office::Waning))
    );
    assert_eq!(
        record.sentence_due_game_days,
        Some(1.0 + Office::Waning.start_fraction())
    );
    let drover = &world.inquiries[1];
    assert_eq!(drover.review_due, None);
    assert!(drover.finding.as_ref().is_some_and(|finding| finding.missing.is_empty()));
    let sill = &world.inquiries[2];
    assert_eq!(
        sill.lodged
            .iter()
            .map(|lodged| (&lodged.speaker, lodged.origin.as_ref()))
            .collect::<Vec<_>>(),
        [(&crier, Some(&crier))]
    );
    assert_eq!(sill.review_due, Some(1.5), "High Wick after the coming Lamplight");
    let candles = &world.inquiries[3];
    assert!(candles.every_fact && !sill.every_fact);
    assert_eq!((candles.facts.len(), candles.lodged.len()), (2, 0));
    assert_eq!(
        candles.search.as_ref().map(|search| (&search.scope, search.hours)),
        Some((&Scope::Piece("dev_desk".into()), 72.0))
    );
    let (book, docket) = dev_book_and_docket(world);
    assert!(world.characters[&keeper].holds().contains(&book));
    assert!(world.characters[&lamplighter].holds().contains(&docket));
    assert!(world.things.texts.contains_key(&book) && world.things.texts.contains_key(&docket));
    assert_eq!(world.things.keepers.get(&docket), Some(&lamplighter));
    assert_eq!(
        world.inquiries[4].search.as_ref().map(|search| (&search.scope, search.hours)),
        Some((&Scope::Thing(book), 72.0))
    );
    assert!(
        world.characters[&butcher]
            .memories()
            .iter()
            .any(|memory| memory.contains("River Gate arch")),
        "the butcher remembers the night"
    );
    let week = Office::Dayspring.start_fraction() + 7.0;
    assert!(
        world.things.grants.iter().any(|grant| {
            grant.to == player && grant.scope == "dev_chest" && grant.until == week
        }),
        "{:?}",
        world.things.grants
    );

    let bytes = a.capture();
    for restoring in [config(Office::Dayspring), config_with_dev_findings(Office::Dayspring)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, a.spatial_seq, restoring).expect("restores");
        let restored = c.engine.world();
        assert_eq!(restored.inquiries, world.inquiries);
        assert_eq!(restored.custody, world.custody);
        assert_eq!(restored.notices, world.notices);
        assert_same_world(&a, &c);
    }
}

/// The history pack's hold ends once, at its own date. A city opened at the
/// Snuffing runs at sixty times to a little before the next day's Waning and
/// is saved with the butcher still held at the River Gate; the restore
/// installs nothing of either pack a second time, and the loaded city and the
/// one that never stopped let him go on the same poll and discharge the order
/// once.
#[test]
fn a_dev_held_matter_restores_and_ends_once() {
    let butcher = ActorId::from_raw("dbskl");
    let until = 1.0 + Office::Waning.start_fraction();
    let today = |city: &City| {
        city.engine
            .world()
            .current_time
            .expect("a clock")
            .game_days()
    };
    let order = |city: &City| {
        city.engine
            .world()
            .notices
            .live()
            .iter()
            .filter_map(|notice| notice.order.clone())
            .find(|order| order.inquiry.as_deref() == Some("dev_findings_drover"))
            .expect("the held matter's order")
    };
    let mut a = City::with_dev_findings(Office::Snuffing, FAR_CORNER);
    a.step_until(1_200, "a little before the Waning", sixty_times, |city, _| {
        today(city) >= until - 0.02
    });
    assert!(a.engine.world().custody.is_confined(&butcher), "still held at the save");
    assert_eq!(order(&a).state(), OrderState::Committed);

    let bytes = a.capture();
    for restoring in [config(Office::Snuffing), config_with_dev_findings(Office::Snuffing)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, a.spatial_seq, restoring).expect("restores");
        let (saved, restored) = (a.engine.world(), c.engine.world());
        assert_eq!(restored.inquiries, saved.inquiries);
        assert_eq!(restored.custody, saved.custody);
        assert_same_world(&a, &c);
    }

    let mut twins = Twins::split(a);
    let discharged = |said: &[EngineMessage]| {
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::Diagnostic(line)
                    if line.starts_with("[orders] ")
                        && line.ends_with(" DISCHARGED — the hold ran out"))
            })
            .count()
    };
    let mut said = Vec::new();
    for _ in 0..200 {
        said.extend(twins.step(Vec::new()));
        if discharged(&said) > 0 {
            break;
        }
    }
    assert_eq!(discharged(&said), 1, "discharged once in each");
    let more = twins.steps(100, none);
    assert_eq!(discharged(&more), 0, "and never again");
    for city in [&twins.a, &twins.c] {
        assert!(!city.engine.world().custody.holds(&butcher));
        assert!(today(city) >= until);
        assert_eq!(order(city).state(), OrderState::Discharged);
    }
}

/// The history pack's named comparison: the keeper's candle book and the
/// chandler's docket, as the method it teaches names them.
fn dev_book_and_docket(world: &cathedral_sim::World) -> (ItemId, ItemId) {
    let method = world
        .things
        .methods
        .iter()
        .find(|method| method.fact == FactId::from_raw("dev.findings.book_and_docket"))
        .expect("the history pack teaches it");
    match &method.how {
        things::How::CompareThese {
            items: [book, docket],
            ..
        } => (book.clone(), docket.clone()),
        other => panic!("a comparison of two named things, not {other:?}"),
    }
}

/// Whether the engine answered `request` with a success among `said`.
fn succeeded(said: &[EngineMessage], request: &str) -> bool {
    said.iter().any(|message| {
        matches!(message, EngineMessage::CommandResult { request_id, success: true, .. }
            if request_id == request)
    })
}

/// The history pack's named comparison across a save. Asked about the book's
/// matter, the lamplighter who brought the candles up lends the player the
/// chandler's docket; the keeper of the upper hall, at her post, sets the
/// candle book she holds beside it; and the save falls while she compares.
/// The loaded city and the one that never stopped hold the comparison on the
/// same poll, once, and when the player offers the docket back, its keeper
/// takes it on the same poll in both, once, with no turn spent.
#[test]
fn a_dev_comparison_with_a_lent_paper_restores_and_ends_once() {
    const LAMPLIGHTER: &str = "p004l";
    let player = ActorId::from_raw(PLAYER);
    let lamplighter = ActorId::from_raw(LAMPLIGHTER);
    let found = FactId::from_raw("dev.findings.book_and_docket");
    let (examiner, post) = hall_post();
    let mut a = City::with_dev_findings(Office::Dayspring, FAR_CORNER);
    let mut settings = sixty_times(&mut a, 0);
    settings.push(EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    });
    a.step(settings);
    let (book, docket) = dev_book_and_docket(a.engine.world());
    assert!(a.engine.world().characters[&examiner].holds().contains(&book));

    a.step_until(
        20,
        "the docket lent",
        |city, _| {
            vec![
                city.stand_beside(LAMPLIGHTER),
                EngineCommand::PlayerAsk {
                    request_id: "lend".to_string(),
                    target_id: ActorId::from_raw(LAMPLIGHTER),
                    inquiry_id: "dev_findings_book".to_string(),
                },
            ]
        },
        |_, said| succeeded(said, "lend"),
    );
    assert!(a.engine.world().characters[&player].holds().contains(&docket));

    // The round ticks before the commands of a poll, so a walk begun on that
    // tick refuses the ask; stand the keeper back at her post and ask again.
    a.step_until(
        20,
        "the comparison begun",
        |city, _| {
            fed(city, &examiner);
            let body = city
                .engine
                .world_mut()
                .characters
                .get_mut(&examiner)
                .expect("in the shipped cast");
            body.state.position_m = post;
            body.state.movement = None;
            city.spatial_seq += 1;
            vec![
                EngineCommand::SpatialUpdate {
                    spatial_seq: city.spatial_seq,
                    updates: vec![SpatialActorUpdate::new(
                        player.clone(),
                        post + Vec3::new(1.2, 0.0, 0.0),
                        None,
                    )],
                },
                EngineCommand::PlayerExamine {
                    request_id: "examine".to_string(),
                    examiner: examiner.clone(),
                },
            ]
        },
        |_, said| succeeded(said, "examine"),
    );
    a.step(Vec::new());
    a.step(Vec::new());
    assert_eq!(
        a.engine.world().things.examinations[0].end,
        None,
        "under way at the save"
    );

    let held = format!("[things] {examiner}'s comparison was held at ");
    let held_lines = |said: &[EngineMessage]| {
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::Diagnostic(line) if line.starts_with(&held))
            })
            .count()
    };
    let mut twins = Twins::split(a);
    // Twenty game minutes are seventeen polls at sixty times.
    let said = twins.steps(60, none);
    assert_eq!(held_lines(&said), 1, "held once");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert!(matches!(
            world.things.examinations[0].end,
            Some(End::Held(_))
        ));
        let fact = world
            .knowledge
            .fact_by_id(&found)
            .expect("the finding is installed");
        assert_eq!(fact.seeded, BTreeSet::from([examiner.clone()]));
        let accounts = &world.knowledge.player_learned[&found].accounts;
        assert_eq!((accounts.len(), &accounts[0].speaker), (1, &examiner));
        assert!(world.characters[&examiner].holds().contains(&book), "her book stayed with her");
    }

    let took_back = format!("[things] {LAMPLIGHTER} took back {docket}");
    let returned = |said: &[EngineMessage]| {
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::Diagnostic(line) if *line == took_back)
            })
            .count()
    };
    let said = twins.steps(40, |city, poll| {
        let mut commands = vec![city.stand_beside(LAMPLIGHTER)];
        if poll == 5 {
            commands.push(EngineCommand::PlayerOffer {
                request_id: "back".to_string(),
                item_id: docket.clone(),
                target_id: ActorId::from_raw(LAMPLIGHTER),
                quantity: None,
                position_m: city.position_of(LAMPLIGHTER) + Vec3::new(1.2, 0.0, 0.0),
                spatial_seq: city.spatial_seq,
            });
        }
        commands
    });
    assert!(succeeded(&said, "back"), "the docket held out to its keeper");
    assert_eq!(returned(&said), 1, "taken back once");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert!(world.characters[&lamplighter].holds().contains(&docket));
        assert!(!world.offers.contains_key(&docket));
    }
    assert_eq!(returned(&twins.steps(40, none)), 0, "and never again");
}

/// The shipped case's four named things, as its two comparisons name them:
/// the packet and the counterfoil, then the catch and the wallet.
fn the_case_things(world: &cathedral_sim::World) -> [ItemId; 4] {
    let named = |fact: &str| {
        let method = world
            .things
            .methods
            .iter()
            .find(|method| method.fact == FactId::from_raw(fact))
            .unwrap_or_else(|| panic!("the case teaches {fact}"));
        match &method.how {
            things::How::CompareThese { items, .. } => items.clone(),
            other => panic!("a comparison of two named things, not {other:?}"),
        }
    };
    let [packet, counterfoil] = named("alibi.packet_genuine");
    let [catch, wallet] = named("alibi.catch_match");
    [packet, counterfoil, catch, wallet]
}

/// The shipped case installs on the shipped cast and nav, by itself and over
/// all five dev packs, within the facts a world may keep under inquiry. Its
/// history is in place as the world opens: the carter committed at the
/// toll-house on the hold's finding, off the count of the law's arrests; the
/// packet and the five tools in the pledge rack with their keepers; the
/// wallet and the desk key in the scrivener's hands, the catch in the
/// sergeant's and the counterfoil in the writer's; three matters lodged with
/// before the opening and dated for the High Wick after the coming Lamplight;
/// the sergeant's docket copies; the scrivener's errand, due at that
/// Lamplight; and the day remembered, the words at the table by the notary
/// and the scrivener alone. A restore reads none of it from the pack.
#[test]
fn the_shipped_case_installs_alone_and_over_the_dev_packs() {
    let [carter, sergeant, scrivener, keeper, notary, writer, clerk] =
        ["fw7ub", "p00a3", "fc9rn", "fl5cp", "fo6gl", "fg4br", "fa8tn"].map(ActorId::from_raw);
    let case_ids = [
        "alibi.hold",
        "alibi.cleared",
        "alibi.assault",
        "alibi.theft",
        "alibi.recovered",
        "alibi.wallet",
        "alibi.desk",
    ];
    let under_inquiry = |world: &cathedral_sim::World| {
        world
            .inquiries
            .iter()
            .flat_map(|inquiry| inquiry.facts.iter())
            .collect::<BTreeSet<_>>()
            .len()
    };

    {
        let every = City::build(
            config_with_every_pack(Office::Dayspring),
            &assets().seed,
            FAR_CORNER,
        );
        let world = every.engine.world();
        let ids: Vec<&str> = world.inquiries.iter().map(|inquiry| inquiry.id.as_str()).collect();
        assert_eq!(ids[ids.len() - case_ids.len()..], case_ids);
        let facts = under_inquiry(world);
        eprintln!(
            "every dev pack and the case: {facts} facts under inquiry of {}",
            cathedral_sim::inquiry::INQUIRY_FACTS_MAX
        );
        assert!(facts <= cathedral_sim::inquiry::INQUIRY_FACTS_MAX);
        assert!(world.custody.holds(&carter));
    }

    let mut a = City::with_case(Office::Dayspring, FAR_CORNER);
    a.step(Vec::new());
    let world = a.engine.world();
    let ids: Vec<&str> = world.inquiries.iter().map(|inquiry| inquiry.id.as_str()).collect();
    assert_eq!(ids, case_ids);
    assert_eq!(under_inquiry(world), 9);
    for fact in [
        "alibi.found",
        "alibi.encounter",
        "alibi.cry_beam",
        "alibi.cry_board",
        "alibi.counterfoil",
        "alibi.catch_logged",
        "alibi.deposition",
    ] {
        let installed = world.knowledge.fact_by_id(&FactId::from_raw(fact)).expect(fact);
        assert_eq!(installed.day, Some(-1), "{fact}: the day before the opening");
    }
    assert_eq!(world.characters[&sergeant].significance(), Significance::Major);

    let record = world.custody.get(&carter).expect("held from the opening");
    let station = world.places.named("Tallage toll-house").expect("a station").point;
    let at = world.characters[&carter].position_m();
    assert_eq!(
        (record.state, record.station.name.as_str(), record.authored),
        (Confinement::Committed, "Tallage toll-house", true)
    );
    assert!(f64::hypot(at.x - station.x, at.z - station.z) < 0.5, "at the toll-house: {at:?}");
    assert_eq!(world.custody.arrest_count(), 0);
    assert_eq!(
        cathedral_sim::orders::grounds(world, record),
        Some((sergeant.clone(), Office::Waning))
    );
    assert_eq!(
        record.sentence_due_game_days,
        Some(1.0 + Office::Waning.start_fraction())
    );

    let inquiry = |id: &str| {
        world
            .inquiries
            .iter()
            .find(|inquiry| inquiry.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let hold = inquiry("alibi.hold");
    assert_eq!(hold.review_due, None);
    assert!(hold.finding.as_ref().is_some_and(|finding| finding.missing.is_empty()));
    assert!(!hold.every_fact);
    for &id in &case_ids[1..] {
        assert!(inquiry(id).every_fact, "{id} turns on every point");
        assert_eq!(inquiry(id).reviewer, sergeant, "{id}");
    }
    for (id, speakers) in [
        ("alibi.cleared", vec![&notary]),
        ("alibi.assault", vec![&notary, &keeper]),
        ("alibi.theft", vec![&notary, &keeper]),
    ] {
        let matter = inquiry(id);
        let lodged: Vec<(&ActorId, Option<&ActorId>)> = matter
            .lodged
            .iter()
            .map(|lodged| (&lodged.speaker, lodged.origin.as_ref()))
            .collect();
        let expected: Vec<(&ActorId, Option<&ActorId>)> =
            speakers.into_iter().map(|speaker| (speaker, Some(speaker))).collect();
        assert_eq!(lodged, expected, "{id}");
        assert_eq!(
            matter.review_due,
            Some(1.0 + Office::HighWick.start_fraction()),
            "{id}: the High Wick after the coming Lamplight"
        );
    }
    assert_eq!(
        inquiry("alibi.assault").order.as_ref().map(|order| &order.subject),
        Some(&scrivener)
    );
    for id in ["alibi.cleared", "alibi.assault"] {
        assert_eq!(inquiry(id).recalls.as_deref(), Some("alibi.hold"), "{id}");
    }
    let [packet, counterfoil, catch, wallet] = the_case_things(world);
    assert_eq!(
        inquiry("alibi.wallet").search.as_ref().map(|search| (&search.scope, search.hours)),
        Some((&Scope::Thing(wallet.clone()), 72.0))
    );
    assert_eq!(
        inquiry("alibi.desk").search.as_ref().map(|search| (&search.scope, search.hours)),
        Some((&Scope::Piece("tallage_desk".into()), 72.0))
    );

    let in_rack: Vec<&ItemId> = world
        .things
        .placed
        .iter()
        .filter(|(_, piece)| piece.as_str() == "tallage_rack")
        .map(|(item, _)| item)
        .collect();
    assert_eq!(in_rack.len(), 6, "the packet and the five tools");
    assert!(in_rack.contains(&&packet));
    for item in in_rack {
        if *item == packet {
            assert_eq!(world.things.keepers.get(item), Some(&notary));
        } else {
            assert_eq!(world.items[item].kind.as_str(), "tool");
            assert_eq!(world.things.keepers.get(item), Some(&keeper), "a tool in pledge");
        }
    }
    assert!(world.characters[&scrivener].holds().contains(&wallet));
    assert!(world.characters[&sergeant].holds().contains(&catch));
    assert!(world.characters[&writer].holds().contains(&counterfoil));
    assert_eq!(world.things.keepers.get(&counterfoil), Some(&writer));
    assert_eq!(world.things.keepers.get(&wallet), None);
    for paper in [&packet, &counterfoil] {
        assert!(world.things.texts.contains_key(paper), "its words are readable");
    }
    let lock = assets()
        .nav
        .rooms()
        .furniture("tallage_desk")
        .and_then(|desk| desk.lock.clone())
        .expect("the private desk locks");
    assert!(world.usable_key(&scrivener, &lock).is_some(), "the scrivener holds its key");
    let owned = |piece: &str| {
        world
            .things
            .owners
            .get(piece)
            .map(|owned| (&owned.owner, owned.leave_hours))
    };
    assert_eq!(owned("tallage_rack"), Some((&keeper, Some(1.0))));
    assert_eq!(owned("tallage_desk"), Some((&scrivener, None)));
    let week = Office::Dayspring.start_fraction() + 7.0;
    assert!(
        world.things.grants.iter().any(|grant| {
            grant.to == scrivener && grant.scope == "tallage_rack" && grant.until == week
        }),
        "{:?}",
        world.things.grants
    );
    let errand = world
        .things
        .errands
        .iter()
        .find(|errand| errand.actor == scrivener)
        .expect("the scrivener's errand");
    assert_eq!(
        (&errand.item, errand.from.as_str(), errand.to.as_str()),
        (&packet, "tallage_rack", "tallage_desk")
    );
    assert_eq!(
        errand.warned.as_ref().map(|warned| (warned.fact.as_str(), warned.put_in.as_str())),
        Some(("alibi.counterfoil", "tallage_rack"))
    );
    assert_eq!(errand.due, Office::Lamplight.start_fraction());
    for (fact, witness) in [("alibi.encounter", &notary), ("alibi.deposition", &keeper)] {
        let held = knowledge::holds(world, &sergeant, &FactId::from_raw(fact))
            .unwrap_or_else(|| panic!("the docket holds {fact}"));
        assert_eq!((held.hops, held.from.as_ref()), (1, Some(witness)), "{fact}");
    }
    for who in [&carter, &sergeant, &scrivener, &keeper, &notary, &writer, &clerk] {
        let memories = world.characters[who].memories();
        assert!(!memories.is_empty(), "{who} remembers the day");
        assert_eq!(
            memories.iter().any(|memory| memory.contains("Then neither")),
            *who == notary || *who == scrivener,
            "{who}: the words at the table"
        );
    }

    let bytes = a.capture();
    for restoring in [config(Office::Dayspring), config_with_case(Office::Dayspring)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, a.spatial_seq, restoring).expect("restores");
        let restored = c.engine.world();
        assert_eq!(restored.inquiries, world.inquiries);
        assert_eq!(restored.custody, world.custody);
        assert_eq!(restored.notices, world.notices);
        assert_same_world(&a, &c);
    }
}

/// What a fact or a comparison's result says goes about as hearsay among
/// people who may not know who is meant, so the shipped case names its
/// people only through `{subject}`: no word of the name of anybody it binds
/// is baked into the said text of a fact or of a comparison.
#[test]
fn the_shipped_case_bakes_no_cast_name_into_a_said() {
    fn strings<'v>(value: &'v Value, out: &mut Vec<&'v str>) {
        match value {
            Value::String(text) => out.push(text),
            Value::Array(items) => items.iter().for_each(|item| strings(item, out)),
            Value::Object(fields) => fields.values().for_each(|field| strings(field, out)),
            _ => {}
        }
    }
    let pack: Value = serde_json::from_str(&assets().alibi_in_stone).expect("the pack is JSON");
    let mut all = Vec::new();
    strings(&pack, &mut all);
    let names: BTreeSet<&str> = all
        .iter()
        .filter_map(|text| assets().seed.character(&ActorId::from_raw(*text)))
        .flat_map(|sheet| sheet.name.split_whitespace())
        .filter(|word| word.chars().next().is_some_and(char::is_uppercase))
        .collect();
    assert!(names.contains("Corin") && names.contains("Mott"), "{names:?}");
    let saids = pack["facts"]
        .as_array()
        .expect("facts")
        .iter()
        .chain(pack["examinations"].as_array().expect("comparisons"))
        .map(|row| row["said"].as_str().expect("a said text"));
    for said in saids {
        let baked: Vec<&&str> = names
            .iter()
            .filter(|name| said.split(|c: char| !c.is_alphanumeric()).any(|word| word == **name))
            .collect();
        assert!(baked.is_empty(), "{said:?} names {baked:?}");
    }
}

/// Where the shipped case posts its people. Everyone it posts is somebody the
/// player must face, and two bodies on one spot are one target to the
/// crosshair, so every post pins its person to a spot of their own: a zero
/// leash, and the spot a metre and a half or more from the street node
/// nearest it, where every walk there ends, and from every other post. The
/// sergeant's bench is a few metres off the toll-house where the carter is
/// held: in the Tally Bridge, in earshot of the station, and where he starts
/// the day. The notary's counter is a couple of metres along the toll-house's
/// face, on the legs of his own round that work there. The toll clerk and the
/// writer stand at the beam and the writer's station on exactly the legs of
/// their own day from the Kindling to the Waning, so High Wick finds them
/// there. The pawnbroker at her counter hears somebody at the pledge rack, so
/// her leave to search it can be asked there. Every posted leg has moved by
/// the round's first tick.
#[test]
fn the_case_posts_stand_where_they_must() {
    let pack: Value = serde_json::from_str(&assets().alibi_in_stone).expect("the pack is JSON");
    let rounds: Value = serde_json::from_str(include_str!("../../../assets/world/rounds.json"))
        .expect("the rounds are JSON");
    let posted = |actor: &str| -> (Vec<usize>, Vec3) {
        let rows: Vec<&Value> = pack["posts"]
            .as_array()
            .expect("the case posts people")
            .iter()
            .filter(|post| post["actor"] == actor)
            .collect();
        let at: [f64; 3] = serde_json::from_value(rows[0]["at"].clone()).expect("a point");
        let legs = rows
            .iter()
            .map(|post| post["leg"].as_u64().expect("a leg") as usize)
            .collect();
        (legs, Vec3::from_array(at))
    };
    let node = |id: &str| {
        assets()
            .nav
            .rooms()
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("rooms.json has {id}"))
            .at
    };
    let mut a = City::with_case(Office::Dayspring, FAR_CORNER);
    a.step(Vec::new());
    let world = a.engine.world();

    let (legs, bench) = posted("p00a3");
    assert_eq!(legs, [2, 3, 4], "Dayspring, High Wick and the Waning");
    let station = world.places.named("Tallage toll-house").expect("the station").point;
    let off = f64::hypot(bench.x - station.x, bench.z - station.z);
    assert!((4.5..=8.0).contains(&off), "the bench is {off:.2} m off the station");
    assert!(
        assets()
            .areas
            .containing_area(bench)
            .is_some_and(|area| area.id == "tally_bridge")
    );
    assert!(world.hears_between(bench, station));
    // The case's posts pin him there, over his beat's own leash.
    let leash = round_entry(&a, "/people/p00a3/leash_m")
        .and_then(|leash| leash.as_f64())
        .expect("a leash");
    assert_eq!(leash, 0.0);
    assert!(
        off + leash < cathedral_sim::HEARING_RADIUS_M,
        "{off:.2} m off and a {leash} m leash"
    );
    let sergeant = assets()
        .seed
        .character(&ActorId::from_raw("p00a3"))
        .expect("in the shipped cast");
    assert_eq!(sergeant.position_m, bench, "he starts the day at his bench");

    // The notary works at his counter on every leg of his own round that
    // works at the toll-house, pinned there as the sergeant is to his bench.
    let (legs, counter) = posted("fo6gl");
    let toll_house: Vec<usize> = rounds["routes"]["fo6gl"]["legs"]
        .as_array()
        .expect("his legs")
        .iter()
        .enumerate()
        .filter(|(_, leg)| leg["at"] == "Tallage toll-house")
        .map(|(index, _)| index + 1)
        .collect();
    assert_eq!(toll_house, [1, 3, 6], "the Kindling, Dayspring and the Waning");
    assert_eq!(legs, toll_house, "the notary's working legs");
    assert!(world.hears_between(counter, station));

    // Every post pins its person to a spot of their own: the bench, the
    // counter, the beam and the writer's station.
    let nav = &assets().nav;
    let mut spots: Vec<(&str, Vec3)> = Vec::new();
    for post in pack["posts"].as_array().expect("the case posts people") {
        let actor = post["actor"].as_str().expect("an actor");
        assert_eq!(post["leash_m"].as_f64(), Some(0.0), "{actor}'s leg {} pins them", post["leg"]);
        if spots.iter().any(|(earlier, _)| *earlier == actor) {
            continue;
        }
        let leash = round_entry(&a, &format!("/people/{actor}/leash_m"));
        assert_eq!(leash.and_then(|leash| leash.as_f64()), Some(0.0), "{actor}'s leash");
        let (_, at) = posted(actor);
        let nearest = nav.nearest_node(at.x, at.z).expect("a street node");
        let off = planar(at, nav.node_point(nearest));
        assert!(off >= 1.5, "{actor}'s post is {off:.2} m off node {nearest}, where walks end");
        for (other, there) in &spots {
            let apart = planar(at, *there);
            assert!(apart >= 1.5, "the posts of {actor} and {other} are {apart:.2} m apart");
        }
        spots.push((actor, at));
    }
    let posted_people: Vec<&str> = spots.iter().map(|(actor, _)| *actor).collect();
    assert_eq!(posted_people, ["p00a3", "fo6gl", "fa8tn", "fg4br"]);

    // Every leg of their own round from the Kindling to the Waning, on every
    // day of the week: the writer has no bed, so no leg home at High Wick,
    // and his Dayspring leg runs through it.
    let work = ["kindling", "dayspring", "high_wick", "waning"];
    for (actor, at, expected) in [
        ("fa8tn", "the lower beam", [1_usize, 3, 5, 6].as_slice()),
        ("fg4br", "the writer's station", [1_usize, 2, 4].as_slice()),
    ] {
        let sheet = assets()
            .seed
            .character(&ActorId::from_raw(actor))
            .expect("in the shipped cast");
        let occupation = sheet
            .lore
            .as_ref()
            .and_then(|lore| lore.occupation_id.as_deref())
            .expect("a trade");
        assert_eq!(rounds["occupations"][occupation], "day_worker", "{actor}");
        assert!(rounds["routes"].get(actor).is_none(), "{actor} keeps the archetype's round");
        let own = round_entry(&a, &format!("/people/{actor}/legs")).expect("on the round");
        let working: Vec<usize> = own
            .as_array()
            .expect("their legs")
            .iter()
            .enumerate()
            .filter(|(_, leg)| {
                leg["only_on"].is_null() && work.contains(&leg["from"].as_str().expect("an office"))
            })
            .map(|(index, _)| index + 1)
            .collect();
        assert_eq!(working, expected, "{actor}'s working legs");
        let (legs, point) = posted(actor);
        assert_eq!(legs, working, "{actor}");
        // At the spot M8 named, or across the beam from it, off the street
        // node beside it.
        let off = planar(point, node(at));
        assert!(off < 2.5, "{actor} stands {off:.2} m from {at}");
    }

    let counter = node("the pawn counter");
    let rack = assets()
        .nav
        .rooms()
        .furniture("tallage_rack")
        .expect("the pledge rack")
        .at;
    let keeper = rounds["routes"]["fl5cp"]["legs"].as_array().expect("her legs");
    for office in ["dayspring", "waning"] {
        assert!(
            keeper
                .iter()
                .any(|leg| leg["from"] == office && leg["at"] == "the pawn counter"),
            "at the counter from {office}"
        );
    }
    assert!(counter.distance(rack) <= cathedral_sim::HEARING_RADIUS_M);
    assert!(world.hears_between(counter, rack));

    for actor in ["p00a3", "fo6gl", "fa8tn", "fg4br"] {
        let (legs, at) = posted(actor);
        for leg in legs {
            assert_eq!(
                round_entry(&a, &format!("/people/{actor}/legs/{}/at", leg - 1)),
                Some(serde_json::to_value(at).expect("a point encodes")),
                "{actor}'s leg {leg}"
            );
        }
    }
}

/// The shipped case's share of the public snapshot, measured as the game
/// builds its world: the same fresh city with and without the case.
#[test]
fn the_public_snapshot_fits_with_the_case_installed() {
    let player = ActorId::from_raw(PLAYER);
    let size = |city: &City| {
        serde_json::to_vec(&city.engine.world().public_snapshot(&player))
            .expect("a snapshot encodes")
            .len()
    };
    let without = size(&City::new(Office::Dayspring, FAR_CORNER));
    let with = size(&City::with_case(Office::Dayspring, FAR_CORNER));
    eprintln!(
        "public snapshot of a fresh city: {without} bytes without the case, {with} with it \
         ({} added); the bound is {} bytes",
        with as i64 - without as i64,
        160 * 1024
    );
    assert!(with <= without + 2 * 1024, "the case adds {} bytes", with - without);
}

// ------------------------------------------------- the case at its boundaries

/// The shipped case's people these scenarios follow: the carter held at the
/// toll-house, the bench sergeant who holds him and reviews every matter, the
/// scrivener, the toll clerk at the lower beam and the hired writer.
const CARTER: &str = "fw7ub";
const SERGEANT: &str = "p00a3";
const SCRIVENER: &str = "fc9rn";
const CLERK: &str = "fa8tn";
const WRITER: &str = "fg4br";

/// The distance between two points on the ground, heights aside.
fn planar(a: Vec3, b: Vec3) -> f64 {
    f64::hypot(a.x - b.x, a.z - b.z)
}

/// How many diagnostic lines among `said` begin with `prefix`.
fn logged(said: &[EngineMessage], prefix: &str) -> usize {
    said.iter()
        .filter(|message| {
            matches!(message, EngineMessage::Diagnostic(line) if line.starts_with(prefix))
        })
        .count()
}

/// The engine's answer to `request` among `said`: whether it was taken, and
/// what it said.
fn reply(said: &[EngineMessage], request: &str) -> Option<(bool, String)> {
    said.iter().find_map(|message| match message {
        EngineMessage::CommandResult {
            request_id,
            success,
            message,
            ..
        } if request_id == request => Some((*success, message.clone())),
        _ => None,
    })
}

/// At `who`'s shoulder the player presses a Case tab control that goes to
/// whoever they face, and the engine takes it. Returns what that poll said.
fn press_facing(
    city: &mut City,
    who: &str,
    request: &str,
    command: EngineCommand,
) -> Vec<EngineMessage> {
    let beside = city.stand_beside(who);
    press(city, beside, request, command)
}

/// Where the spatial update `stand` puts them, the player presses `command`,
/// and the engine takes it. Returns what that poll said.
fn press(
    city: &mut City,
    stand: EngineCommand,
    request: &str,
    command: EngineCommand,
) -> Vec<EngineMessage> {
    let said = city.step(vec![stand, command]);
    let answer = reply(&said, request);
    assert!(matches!(answer, Some((true, _))), "{request}: {answer:?}");
    said
}

/// The Case tab's ask of `who` about `matter`.
fn ask_command(who: &str, matter: &str) -> (String, EngineCommand) {
    let request = format!("ask {who} about {matter}");
    let command = EngineCommand::PlayerAsk {
        request_id: request.clone(),
        target_id: ActorId::from_raw(who),
        inquiry_id: matter.to_string(),
    };
    (request, command)
}

/// The Case tab's ask, pressed facing `who`: their account of `matter`, and
/// whatever they hand over with it. Returns what that poll said.
fn ask(city: &mut City, who: &str, matter: &str) -> Vec<EngineMessage> {
    let (request, command) = ask_command(who, matter);
    press_facing(city, who, &request, command)
}

/// The live notice whose order a finding on `inquiry` gave, by its id, and
/// that order.
fn order_of(world: &cathedral_sim::World, inquiry: &str) -> Option<(u64, Order)> {
    world.notices.live().iter().find_map(|notice| {
        let order = notice.order.as_ref()?;
        (order.inquiry.as_deref() == Some(inquiry)).then(|| (notice.id, order.clone()))
    })
}

/// A restore reads the save and never a pack: a run that configures none and
/// a run that configures the shipped case both load `city` exactly as it was
/// saved, with no second packet, notice or hold.
fn assert_a_restore_installs_nothing(city: &City, start: Office) {
    let bytes = city.capture();
    for restoring in [config(start), config_with_case(start)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, city.spatial_seq, restoring).expect("restores");
        let (saved, restored) = (city.engine.world(), c.engine.world());
        assert_eq!(restored.items, saved.items, "no second packet");
        assert_eq!(restored.notices, saved.notices, "no second notice");
        assert_eq!(restored.custody, saved.custody, "no second hold");
        assert_same_world(city, &c);
    }
}

/// The scrivener's Lamplight errand in a city opened with the case in the
/// Waning, staged as [`the_keeper_before_lamplight`] stages the dev keeper's:
/// at sixty times under a clear sky, the scrivener fed so that no need of his
/// outranks it, and stood in the pledge loft ten game minutes before Lamplight
/// with the errand pending and the packet in the pledge rack. A `warned`
/// scrivener has first been told the writer's account of the counterfoil,
/// which the writer gave when asked about the desk. Returns the city and the
/// packet.
fn the_scrivener_before_lamplight(warned: bool) -> (City, ItemId) {
    let scrivener = ActorId::from_raw(SCRIVENER);
    let counterfoil = FactId::from_raw("alibi.counterfoil");
    let mut a = City::with_case(Office::Waning, FAR_CORNER);
    let packet = a
        .engine
        .world()
        .things
        .errands
        .iter()
        .find(|errand| errand.actor == scrivener)
        .expect("the case sets the scrivener an errand")
        .item
        .clone();
    fed(&mut a, &scrivener);
    let mut settings = sixty_times(&mut a, 0);
    settings.push(EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    });
    a.step(settings);
    if warned {
        ask(&mut a, WRITER, "alibi.desk");
        let tell = EngineCommand::PlayerTell {
            request_id: "tell".to_string(),
            target_id: scrivener.clone(),
            accounts: vec![(counterfoil.clone(), ActorId::from_raw(WRITER))],
        };
        press_facing(&mut a, SCRIVENER, "tell", tell);
        let corner = a.stand_at(FAR_CORNER);
        a.step(vec![corner]);
    }
    assert_eq!(
        knowledge::holds(a.engine.world(), &scrivener, &counterfoil).is_some(),
        warned,
        "the scrivener holds the counterfoil only once told it"
    );
    let near = Office::Lamplight.start_fraction() - 10.0 / 1440.0;
    a.step_until(
        400,
        "ten game minutes before Lamplight",
        |city, _| {
            fed(city, &scrivener);
            Vec::new()
        },
        |city, _| city.engine.world().current_time.expect("a clock").fraction >= near,
    );
    fed(&mut a, &scrivener);
    let loft = assets()
        .nav
        .rooms()
        .nodes
        .iter()
        .find(|node| node.id == "the pledge loft")
        .expect("rooms.json has the pledge loft")
        .at;
    let body = &mut a
        .engine
        .world_mut()
        .characters
        .get_mut(&scrivener)
        .expect("in the shipped cast")
        .state;
    body.position_m = loft;
    body.movement = None;
    let world = a.engine.world();
    let time = world.current_time.expect("a clock");
    assert_eq!(time.office, Office::Waning);
    assert!(
        world.things.errands[0].due > time.game_days(),
        "the errand is pending"
    );
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("tallage_rack")
    );
    (a, packet)
}

/// Whether the scrivener holds the counterfoil in `city`.
fn the_scrivener_is_warned(city: &City) -> bool {
    let (scrivener, counterfoil) = (
        ActorId::from_raw(SCRIVENER),
        FactId::from_raw("alibi.counterfoil"),
    );
    knowledge::holds(city.engine.world(), &scrivener, &counterfoil).is_some()
}

/// Acceptance 5, before retrieval. The save falls in the Waning with the
/// scrivener's errand pending and nobody having warned him. At the Lamplight
/// bell the loaded city and the one that never stopped carry the packet out of
/// the pledge rack and into his private desk on the same polls, once, under the
/// one id the case laid it with; and as the errand fell due he held nothing of
/// the counterfoil in either.
#[test]
fn corins_retrieval_moves_the_packet_once_across_a_restore() {
    let (a, packet) = the_scrivener_before_lamplight(false);
    assert_a_restore_installs_nothing(&a, Office::Waning);
    let mut twins = Twins::split(a);
    let said = run_the_errand(&mut twins, false, |city| {
        assert!(!the_scrivener_is_warned(city), "unwarned as the errand falls due");
    });
    assert_moved_once(&twins, &packet, &said, 1, "tallage_desk");
}

/// The same errand, warned: told the writer's account of the counterfoil
/// before the save, the scrivener still holds it as the errand falls due in
/// both cities, and takes the packet out of the rack only to put it back.
#[test]
fn a_warned_scrivener_leaves_the_packet_in_the_rack_across_a_restore() {
    let (a, packet) = the_scrivener_before_lamplight(true);
    assert_a_restore_installs_nothing(&a, Office::Waning);
    let mut twins = Twins::split(a);
    let said = run_the_errand(&mut twins, false, |city| {
        assert!(the_scrivener_is_warned(city), "warned as the errand falls due");
    });
    assert_moved_once(&twins, &packet, &said, 1, "tallage_rack");
}

/// Acceptance 5, between lodging and review. A city opened with the case in
/// the Waning runs at sixty times through the night, where no walk matters, to
/// the next Dayspring, and at one time the sergeant walks back to the
/// toll-house from wherever the night left him: at sixty times that walk would
/// take him past High Wick. The toll clerk and the writer are asked where the
/// carter stood when the cry came and their accounts lodged with the sergeant,
/// with his own account of the catch for the matter of the assault and his
/// account of the catch matching the scrivener's wallet, lodged as that
/// comparison would leave it; the save falls there. At the High Wick review
/// the sergeant stands in earshot of the carter in both cities; each lodged
/// matter is reviewed once, the carter is let go on the recall once, and the
/// finding on the assault gives one order against the scrivener. None of it
/// happens again.
#[test]
fn warins_clearing_between_lodging_and_review_is_heard_once() {
    let [carter, sergeant, scrivener] = [CARTER, SERGEANT, SCRIVENER].map(ActorId::from_raw);
    let mut a = City::with_case(Office::Waning, FAR_CORNER);
    let mut settings = sixty_times(&mut a, 0);
    settings.push(EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    });
    a.step(settings);
    a.step_seconds = WALK_STEP;
    a.step_until(200, "the next Dayspring", none, |city, _| {
        let time = city.engine.world().current_time.expect("a clock");
        time.day == 1 && time.office == Office::Dayspring
    });
    // Sixty times to one, for the sergeant's walk back.
    a.step(vec![EngineCommand::CycleTimeScale]);
    let station = a
        .engine
        .world()
        .places
        .named("Tallage toll-house")
        .expect("the station")
        .point;
    a.step_until(
        600,
        "the sergeant back at the toll-house",
        |city, _| {
            fed(city, &sergeant);
            Vec::new()
        },
        |city, _| planar(city.position_of(SERGEANT), station) <= 6.0,
    );

    a.step_seconds = STEP;
    ask(&mut a, CLERK, "alibi.cleared");
    ask(&mut a, WRITER, "alibi.cleared");
    ask(&mut a, SERGEANT, "alibi.assault");
    for (matter, accounts) in [
        (
            "alibi.cleared",
            vec![("alibi.cry_beam", CLERK), ("alibi.cry_board", WRITER)],
        ),
        ("alibi.assault", vec![("alibi.catch_logged", SERGEANT)]),
    ] {
        let lodge = EngineCommand::PlayerLodge {
            request_id: matter.to_string(),
            inquiry_id: matter.to_string(),
            accounts: accounts
                .into_iter()
                .map(|(fact, speaker)| (FactId::from_raw(fact), ActorId::from_raw(speaker)))
                .collect(),
        };
        press_facing(&mut a, SERGEANT, matter, lodge);
    }
    let corner = a.stand_at(FAR_CORNER);
    a.step(vec![corner]);
    // The comparison of the catch with the wallet is the routes' to make.
    let world = a.engine.world_mut();
    world
        .inquiries
        .iter_mut()
        .find(|inquiry| inquiry.id == "alibi.assault")
        .expect("the case")
        .lodged
        .push(Lodged {
            fact: FactId::from_raw("alibi.catch_match"),
            speaker: sergeant.clone(),
            origin: Some(sergeant.clone()),
            view: knowledge::FactView::default(),
        });
    let world = a.engine.world();
    let review = Some(1.0 + Office::HighWick.start_fraction());
    for id in ["alibi.cleared", "alibi.assault", "alibi.theft"] {
        let matter = world.inquiries.iter().find(|inquiry| inquiry.id == id).expect(id);
        assert_eq!(
            (matter.review_due, matter.finding.as_ref()),
            (review, None),
            "{id}: lodged, and not yet reviewed"
        );
    }
    assert!(world.custody.is_confined(&carter));
    let (hold, _) = order_of(world, "alibi.hold").expect("the carter is held on the hold's order");
    assert_a_restore_installs_nothing(&a, Office::Waning);

    let reviewed = |said: &[EngineMessage], id: &str| {
        logged(said, &format!("[inquiry] review of '{id}' held at "))
    };
    let let_go = format!("[orders] notice {hold} DISCHARGED — recalled");
    let ordered = |city: &City| {
        city.engine
            .world()
            .notices
            .live()
            .iter()
            .filter(|notice| notice.order.is_some() && notice.accused.as_ref() == Some(&scrivener))
            .count()
    };
    let mut twins = Twins::split(a);
    // To High Wick at sixty times: under five game hours, some 240 polls.
    let mut said = Vec::new();
    for poll in 0..400 {
        let commands = sixty_times(&mut twins.a, poll);
        let now = twins.step(commands);
        let review_poll = reviewed(&now, "alibi.cleared") > 0;
        said.extend(now);
        if review_poll {
            for city in [&twins.a, &twins.c] {
                let (from, to) = (city.position_of(SERGEANT), city.position_of(CARTER));
                assert!(
                    planar(from, to) < cathedral_sim::HEARING_RADIUS_M
                        && city.engine.world().hears_between(from, to),
                    "the sergeant at {from:?} is out of earshot of the carter at {to:?}"
                );
            }
            break;
        }
    }
    let matters = [
        ("alibi.hold", 0),
        ("alibi.cleared", 1),
        ("alibi.assault", 1),
        ("alibi.theft", 1),
        ("alibi.recovered", 0),
        ("alibi.wallet", 0),
        ("alibi.desk", 0),
    ];
    for (id, reviews) in matters {
        assert_eq!(reviewed(&said, id), reviews, "{id} reviewed");
    }
    assert_eq!(logged(&said, &let_go), 1, "let go on the recall once");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert!(!world.custody.holds(&carter), "the carter is free");
        assert_eq!(ordered(city), 1, "one order against the scrivener");
        let full = |id: &str| {
            world
                .inquiries
                .iter()
                .find(|inquiry| inquiry.id == id)
                .and_then(|inquiry| inquiry.finding.as_ref())
                .is_some_and(|finding| finding.missing.is_empty())
        };
        assert!(full("alibi.cleared") && full("alibi.assault") && !full("alibi.theft"));
    }

    let more = twins.steps(200, none);
    for (id, _) in matters {
        assert_eq!(reviewed(&more, id), 0, "{id} reviewed again");
    }
    assert_eq!(logged(&more, &let_go), 0, "and never let go again");
    for city in [&twins.a, &twins.c] {
        assert!(!city.engine.world().custody.holds(&carter));
        assert_eq!(ordered(city), 1, "and no second order");
    }
}

/// Acceptance 5, with the scrivener's arrest in progress. In a city opened
/// with the case at Dayspring, the assault's two missing points, the
/// sergeant's own, are lodged with him and read at the next poll: the recall
/// frees the carter beside him, and the order sends him after the scrivener,
/// whom he comes upon, takes in charge and walks toward the Stone House. The
/// save falls thirty metres on. The loaded city and the one that never stopped
/// commit the scrivener there on the same poll, once, and neither does it
/// again.
#[test]
fn corins_arrest_mid_escort_commits_once() {
    let [carter, sergeant, scrivener] = [CARTER, SERGEANT, SCRIVENER].map(ActorId::from_raw);
    let mut a = City::with_case(Office::Dayspring, FAR_CORNER);
    fed(&mut a, &sergeant);
    a.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    a.step_seconds = WALK_STEP;
    for _ in 0..25 {
        a.step(Vec::new());
    }
    let world = a.engine.world_mut();
    let now = world.current_time.expect("a clock").game_days();
    let assault = world
        .inquiries
        .iter_mut()
        .find(|inquiry| inquiry.id == "alibi.assault")
        .expect("the case");
    for fact in ["alibi.catch_logged", "alibi.catch_match"] {
        assault.lodged.push(Lodged {
            fact: FactId::from_raw(fact),
            speaker: sergeant.clone(),
            origin: Some(sergeant.clone()),
            view: knowledge::FactView::default(),
        });
    }
    assault.review_due = Some(now);
    a.step_until(600, "the scrivener taken in charge", none, |city, _| {
        city.engine
            .world()
            .custody
            .get(&scrivener)
            .is_some_and(|record| record.state == Confinement::InCharge)
    });
    let world = a.engine.world();
    assert!(!world.custody.holds(&carter), "the recall freed the carter");
    let (notice, order) =
        order_of(world, "alibi.assault").expect("the finding orders the scrivener taken");
    let record = world.custody.get(&scrivener).expect("in charge");
    assert_eq!(
        (record.officer.as_ref(), record.station.name.as_str()),
        (Some(&sergeant), "The Stone House")
    );
    let states: Vec<OrderState> = order.log.iter().map(|(state, ..)| *state).collect();
    let encountered = states.iter().position(|state| *state == OrderState::Encountered);
    let seized = states.iter().position(|state| *state == OrderState::Seized);
    assert!(
        encountered.zip(seized).is_some_and(|(met, taken)| met < taken),
        "{states:?}"
    );
    let taken_at = a.position_of(SCRIVENER);
    a.step_until(300, "the escort thirty metres on", none, |city, _| {
        planar(city.position_of(SCRIVENER), taken_at) >= 30.0
    });
    assert_eq!(
        order_of(a.engine.world(), "alibi.assault").map(|(_, order)| order.state()),
        Some(OrderState::Escorting)
    );
    assert_a_restore_installs_nothing(&a, Office::Dayspring);

    let committed = format!("[orders] notice {notice} COMMITTED — held at The Stone House");
    let mut twins = Twins::split(a);
    // The rest of the way across the city, at a walk.
    let mut commits = 0;
    for _ in 0..1_500 {
        commits += logged(&twins.step(Vec::new()), &committed);
        if commits > 0 {
            break;
        }
    }
    assert_eq!(commits, 1, "committed once in each");
    let more = twins.steps(200, none);
    assert_eq!(logged(&more, &committed), 0, "and never again");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        let record = world.custody.get(&scrivener).expect("held");
        assert_eq!(
            (record.state, record.station.name.as_str()),
            (Confinement::Committed, "The Stone House")
        );
        assert_eq!(world.custody.arrest_count(), 1, "one arrest");
        assert_eq!(
            order_of(world, "alibi.assault").map(|(_, order)| order.state()),
            Some(OrderState::Committed)
        );
    }
}

/// The dev packs still decide with the shipped case laid over all five of
/// them, on the shipped cast and nav. Each one's decisive step runs once, in a
/// city of its own and with no restore: the kiln witnesses' reviews, the hall
/// keeper's errand, the hall's doors and the leave to search its furniture,
/// the yard's comparison, the handcart's order carried out to the Stone House
/// by whichever pursuer has it, the hoist's stand-in walk, and the butcher's
/// hold ending at its own date.
#[test]
fn the_dev_packs_still_decide_with_the_case_loaded() {
    let every_pack =
        |start: Office| City::build(config_with_every_pack(start), &assets().seed, FAR_CORNER);
    let clear = || EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    };
    let player = ActorId::from_raw(PLAYER);

    // The dev case pack: both kiln witnesses' accounts of the scaffold and of
    // the barrow, lodged with the bencher, who at High Wick finds the first
    // and not the second, two retellings of one witness that disagree.
    {
        let mut a = every_pack(Office::Dayspring);
        let witnesses = ["b6clm", "b5ewk"];
        for (matter, fact) in [("dev_scaffold", "dev.scaffold"), ("dev_barrow", "dev.barrow")] {
            for witness in witnesses {
                ask(&mut a, witness, matter);
            }
            let lodge = EngineCommand::PlayerLodge {
                request_id: matter.to_string(),
                inquiry_id: matter.to_string(),
                accounts: witnesses
                    .map(|witness| (FactId::from_raw(fact), ActorId::from_raw(witness)))
                    .to_vec(),
            };
            press_facing(&mut a, "bn9et", matter, lodge);
        }
        let corner = a.stand_at(FAR_CORNER);
        a.step(vec![corner]);
        a.step_seconds = WALK_STEP;
        let found = |city: &City, id: &str| {
            city.engine
                .world()
                .inquiries
                .iter()
                .find(|inquiry| inquiry.id == id)
                .and_then(|inquiry| inquiry.finding.clone())
        };
        a.step_until(100, "the High Wick reviews", sixty_times, |city, _| {
            found(city, "dev_scaffold").is_some() && found(city, "dev_barrow").is_some()
        });
        let scaffold = found(&a, "dev_scaffold").expect("reviewed");
        assert_eq!(
            (scaffold.held.office, scaffold.accounts, scaffold.sources),
            (Office::HighWick, 2, 2)
        );
        assert!(scaffold.missing.is_empty(), "{scaffold:?}");
        let barrow = found(&a, "dev_barrow").expect("reviewed");
        assert_eq!((barrow.accounts, barrow.sources), (2, 1));
        assert_eq!(barrow.missing, [Support::IndependentSource, Support::SettlingWord]);
    }

    // The dev rooms pack's errand: at the Lamplight bell the hall's keeper
    // takes the packet off her shelf and puts it in her desk.
    {
        let (mut a, keeper, packet) =
            the_keeper_before_lamplight(config_with_every_pack(Office::Waning));
        let mut slowed = false;
        let mut moves: Vec<String> = Vec::new();
        a.step_until(
            2_000,
            "the keeper's errand done",
            |city, _| slow_at_lamplight(city, &mut slowed),
            |city, said| {
                moves.extend(said.iter().filter_map(|message| match message {
                    EngineMessage::WorldEvent {
                        kind,
                        item_id: Some(item),
                        ..
                    } if *item == packet => Some(kind.clone()),
                    _ => None,
                }));
                !city.engine.world().things.errands.iter().any(|errand| errand.actor == keeper)
            },
        );
        assert_eq!(moves, ["take_thing", "put_thing"]);
        assert_eq!(
            a.engine.world().things.placed.get(&packet).map(String::as_str),
            Some("dev_desk")
        );
    }

    // The dev rooms pack's doors and the hall's furniture. The player's hall
    // key locks the gallery door and fits no other lock, and the hall's
    // keeper, who holds no key to it, walks up to her post round it and in at
    // the north door; the key then lets it open again. In the hall the shelf,
    // which is nobody's, shows its letter and gives it up to be read; the
    // history pack's standing leave opens the keeper's chest and no other
    // piece of hers; she will not have her desk searched; and the hour's leave
    // she gives on the chest when asked replaces the standing week and runs
    // out.
    {
        let (keeper, post) = hall_post();
        let (door_a, door_b) = (rooms_node("door_a"), rooms_node("door_b"));
        let (gallery_a, gallery_b) = (rooms_node("gallery_a"), rooms_node("gallery_b"));
        let mut a = every_pack(Office::Dayspring);
        fed(&mut a, &keeper);
        a.step(vec![clear()]);
        let at_door = |city: &mut City, door: &str, op: DoorOp, at: Vec3| {
            city.spatial_seq += 1;
            let command = EngineCommand::PlayerDoor {
                request_id: "door".to_string(),
                door: door.to_string(),
                op,
                position_m: at,
                spatial_seq: city.spatial_seq,
            };
            reply(&city.step(vec![command]), "door").expect("the hand is answered")
        };
        let done = |(taken, said): &(bool, String), ending: &str| *taken && said.ends_with(ending);
        let locked = at_door(&mut a, "dev_door_a", DoorOp::Lock, gallery_a);
        assert!(done(&locked, " locks the gallery door"), "{locked:?}");
        let opened = at_door(&mut a, "dev_door_b", DoorOp::Open, gallery_b);
        assert!(done(&opened, " opens the north gallery door"), "{opened:?}");
        let inner = at_door(&mut a, "dev_door_c", DoorOp::Unlock, post - Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(inner, (false, "no key you hold fits the inner door".to_string()));

        let corner = a.stand_at(FAR_CORNER);
        a.step(vec![corner]);
        let mut through_b = false;
        let mut watch = |city: &City| {
            let p = city.position_of(keeper.as_str());
            assert!(p.distance(door_a) > 0.3, "{p:?} is at the locked gallery door");
            through_b |= p.distance(door_b) <= 0.01;
            p
        };
        a.step_seconds = WALK_STEP;
        a.step_until(1_000, "the hall's keeper on the stair", none, |city, _| {
            let p = watch(city);
            off_plane(p) && p.y < post.y - 1.0
        });
        a.step_seconds = STEP;
        a.step_until(600, "the hall's keeper on her post", none, |city, _| {
            watch(city).distance(post) <= 0.05
        });
        assert!(through_b, "in at the north gallery door");
        let unlocked = at_door(&mut a, "dev_door_a", DoorOp::Unlock, gallery_a);
        assert!(done(&unlocked, " unlocks the gallery door"), "{unlocked:?}");
        let opened = at_door(&mut a, "dev_door_a", DoorOp::Open, gallery_a);
        assert!(done(&opened, " opens the gallery door"), "{opened:?}");

        let world = a.engine.world();
        let lying = |kind: &str, within: &str| {
            world
                .things
                .placed
                .iter()
                .find(|(id, at)| at.as_str() == within && world.items[*id].kind.as_str() == kind)
                .map(|(id, _)| id.clone())
                .unwrap_or_else(|| panic!("the rooms pack lays a {kind} in {within}"))
        };
        let (letter, deed) = (lying("letter", "dev_shelf"), lying("deed", "dev_chest"));
        let shelf = a.stand_at(standing_at("dev_shelf"));
        let said = a.step(vec![shelf]);
        let looked = said.iter().find_map(|message| match message {
            EngineMessage::Things { here: Some(here), .. } if here.id == "dev_shelf" => {
                Some(here.contents.clone())
            }
            _ => None,
        });
        let on_it: Vec<ItemId> = looked
            .expect("the shelf is in reach")
            .expect("the shelf is nobody's")
            .into_iter()
            .map(|item| item.id)
            .collect();
        assert!(on_it.contains(&letter), "{on_it:?}");
        let take = hand_at(&mut a, "dev_shelf", FurnitureOp::Take(letter.clone()), "take");
        let said = a.step(vec![take]);
        assert!(succeeded(&said, "take"), "{:?}", reply(&said, "take"));
        let mut papers = BTreeMap::new();
        shown(&said, &mut papers);
        let body = papers.get(&letter).map(String::as_str).unwrap_or_default();
        assert!(body.starts_with("Keeper,\n\nThe roof over the north gallery"), "{body:?}");

        let (taken, why) = take_from(&mut a, "dev_chest", &deed);
        assert!(taken, "the standing leave opens the chest: {why}");
        assert_eq!(
            take_from(&mut a, "dev_desk", &deed),
            (false, "your leave covers the chest, not the desk".to_string())
        );
        let ask_leave = |city: &mut City, furniture: &str| {
            let command = hand_at(city, furniture, FurnitureOp::AskLeave, "leave");
            reply(&city.step(vec![command]), "leave").expect("the hand is answered")
        };
        let desk = ask_leave(&mut a, "dev_desk");
        assert!(
            !desk.0 && desk.1.ends_with(" will not have the desk searched"),
            "{desk:?}"
        );
        let (given, leave) = ask_leave(&mut a, "dev_chest");
        assert!(given && leave.contains(" gives you leave to search the chest until "), "{leave}");
        let stamp = leave.rsplit(" until ").next().expect("a stamp");
        let ran_out = format!("your leave to search the chest ran out at {stamp}");
        let mut refused = None;
        a.step_until(120, "the chest's hour run out", sixty_times, |city, _| {
            refused = things::may_open(city.engine.world(), &player, "dev_chest")
                .err()
                .map(|refusal| refusal.message);
            refused.is_some()
        });
        assert_eq!(refused, Some(ran_out));
        let grants = &a.engine.world().things.grants;
        assert_eq!(
            grants.iter().filter(|grant| grant.to == player).count(),
            1,
            "the hour replaced the week"
        );
    }

    // The dev rooms pack's comparison: the yard's examiner compares the
    // hall's letter and deed in the player's hands, in twenty game minutes.
    {
        let (examiner, post, found) = dev_comparison();
        let mut a = every_pack(Office::Dayspring);
        let mut settings = sixty_times(&mut a, 0);
        settings.push(clear());
        a.step(settings);
        let world = a.engine.world_mut();
        let papers: Vec<ItemId> = world
            .things
            .placed
            .keys()
            .filter(|id| matches!(world.items[*id].kind.as_str(), "letter" | "deed"))
            .cloned()
            .collect();
        assert_eq!(papers.len(), 2, "the hall's letter and deed");
        for paper in &papers {
            world.take_out(&player, paper).expect("into the player's hands");
        }
        world.touch_public_state();
        a.step_until(
            20,
            "the comparison begun",
            |city, _| {
                fed(city, &examiner);
                let body = &mut city
                    .engine
                    .world_mut()
                    .characters
                    .get_mut(&examiner)
                    .expect("in the shipped cast")
                    .state;
                body.position_m = post;
                body.movement = None;
                vec![
                    city.stand_at(post + Vec3::new(1.2, 0.0, 0.0)),
                    EngineCommand::PlayerExamine {
                        request_id: "examine".to_string(),
                        examiner: examiner.clone(),
                    },
                ]
            },
            |_, said| succeeded(said, "examine"),
        );
        let held = format!("[things] {examiner}'s comparison was held at ");
        let mut lines = 0;
        a.step_until(60, "the comparison held", none, |_, said| {
            lines += logged(said, &held);
            lines > 0
        });
        for _ in 0..40 {
            lines += logged(&a.step(Vec::new()), &held);
        }
        assert_eq!(lines, 1, "held once");
        let world = a.engine.world();
        let fact = world.knowledge.fact_by_id(&found).expect("the finding is installed");
        assert_eq!(fact.seeded, BTreeSet::from([examiner.clone()]));
        let accounts = &world.knowledge.player_learned[&found].accounts;
        let speakers: Vec<&ActorId> = accounts.iter().map(|account| &account.speaker).collect();
        assert_eq!(speakers, [&examiner]);
    }

    // The dev orders pack: the handcart's finding orders the singer taken, and
    // whichever pursuer has the order walks her into the Stone House.
    {
        let [reviewer, sergeant, subject, witness] =
            ["bn9et", "p009z", "p009h", "p004x"].map(ActorId::from_raw);
        let mut a = every_pack(Office::Dayspring);
        a.step(vec![clear()]);
        // Some thirty metres of street from the Stone House's door, as the
        // orders pack's own lockstep stands them.
        let street = Vec3::new(38.5, cathedral_sim::WALK_Y, -233.6875);
        for (who, at) in [
            (&reviewer, street - Vec3::new(2.5, 0.0, 0.0)),
            (&sergeant, street),
            (&subject, street + Vec3::new(1.5, 0.0, 0.0)),
        ] {
            fed(&mut a, who);
            let state = &mut a
                .engine
                .world_mut()
                .characters
                .get_mut(who)
                .expect("in the shipped cast")
                .state;
            state.position_m = at;
            state.movement = None;
            state.intent = None;
        }
        let world = a.engine.world_mut();
        let due = world.current_time.expect("a clock").game_days();
        let handcart = world
            .inquiries
            .iter_mut()
            .find(|inquiry| inquiry.id == "dev_handcart")
            .expect("the orders pack");
        handcart.lodged.push(Lodged {
            fact: FactId::from_raw("dev.handcart"),
            speaker: witness.clone(),
            origin: Some(witness),
            view: knowledge::FactView::default(),
        });
        handcart.review_due = Some(due);
        a.step_seconds = WALK_STEP;
        let mut officer = None;
        a.step_until(300, "the singer committed", none, |city, _| {
            let world = city.engine.world();
            if let Some(record) = world
                .custody
                .get(&subject)
                .filter(|record| record.state == Confinement::InCharge)
            {
                officer = record.officer.clone();
            }
            order_of(world, "dev_handcart")
                .is_some_and(|(_, order)| order.state() == OrderState::Committed)
        });
        let world = a.engine.world();
        let officer = officer.expect("somebody walked her there");
        assert!(
            cathedral_sim::orders::is_pursuer(&world.characters[&officer]),
            "{officer} carried out the order"
        );
        let record = world.custody.get(&subject).expect("held");
        assert_eq!(
            (record.state, record.station.name.as_str()),
            (Confinement::Committed, "The Stone House")
        );

        // Its agreement pays once: the player takes up the miller's debt
        // beside him, and it is paid when it falls due, brought to a few
        // seconds off.
        let beside = a.stand_beside(MILLER);
        let agree = EngineCommand::PlayerAgree {
            request_id: "agree".to_string(),
            agreement: "dev_debt".to_string(),
        };
        let said = a.step(vec![beside, agree]);
        assert!(succeeded(&said, "agree"), "{:?}", reply(&said, "agree"));
        let corner = a.stand_at(FAR_CORNER);
        a.step(vec![corner]);
        let world = a.engine.world_mut();
        let soon = world.current_time.expect("a clock").game_days() + 0.0005;
        world
            .agreements
            .iter_mut()
            .find(|agreement| agreement.id == "dev_debt")
            .expect("the orders pack offers it")
            .due = Some(soon);
        let purse = a.engine.world().wallet_sparks(&player);
        let kept = "[agreement] dev_debt kept";
        let mut paid = 0;
        a.step_until(200, "the miller's debt paid", none, |_, said| {
            paid += logged(said, kept);
            paid > 0
        });
        for _ in 0..20 {
            paid += logged(&a.step(Vec::new()), kept);
        }
        assert_eq!(paid, 1, "paid once");
        assert_eq!(a.engine.world().wallet_sparks(&player), purse + 3);

        // And its recall lets her go, once: the finding on the handcart in the
        // Bellstand yard, reviewed with its reviewer standing by her in the
        // Stone House, recalls the order.
        let [recaller, finder] = ["p009w", "p008d"].map(ActorId::from_raw);
        let (notice, _) = order_of(a.engine.world(), "dev_handcart").expect("the order");
        let cell = a.engine.world().characters[&subject].position_m();
        fed(&mut a, &recaller);
        let state = &mut a
            .engine
            .world_mut()
            .characters
            .get_mut(&recaller)
            .expect("in the shipped cast")
            .state;
        state.position_m = cell;
        state.movement = None;
        state.intent = None;
        let world = a.engine.world_mut();
        let due = world.current_time.expect("a clock").game_days();
        let found = world
            .inquiries
            .iter_mut()
            .find(|inquiry| inquiry.id == "dev_handcart_found")
            .expect("the orders pack");
        found.lodged.push(Lodged {
            fact: FactId::from_raw("dev.handcart_found"),
            speaker: finder.clone(),
            origin: Some(finder),
            view: knowledge::FactView::default(),
        });
        found.review_due = Some(due);
        a.step_seconds = STEP;
        let discharged = format!("[orders] notice {notice} DISCHARGED — recalled");
        let mut lines = 0;
        a.step_until(100, "the singer let go on the recall", none, |_, said| {
            lines += logged(said, &discharged);
            lines > 0
        });
        for _ in 0..20 {
            lines += logged(&a.step(Vec::new()), &discharged);
        }
        assert_eq!(lines, 1, "discharged once");
        let world = a.engine.world();
        assert!(!world.custody.holds(&subject), "let go");
        assert_eq!(
            order_of(world, "dev_handcart").map(|(_, order)| order.state()),
            Some(OrderState::Discharged)
        );
    }

    // The dev Tallage pack: asked at the counter's end, the keeper's
    // assistant walks the upper way to the comparison room and back while a
    // load goes up, and her walk is held.
    {
        let counter = assets()
            .nav
            .rooms()
            .nodes
            .iter()
            .find(|node| node.id == "the counter's end")
            .expect("rooms.json has the counter's end")
            .at;
        let assistant = ActorId::from_raw(ASSISTANT);
        let found = FactId::from_raw("dev.hoist.walked");
        let mut a = every_pack(Office::Dayspring);
        a.step(vec![clear()]);
        // The round ticks before the commands of a poll, so a walk begun on
        // that tick refuses the ask; stand her back at the counter and ask
        // again.
        a.step_until(
            20,
            "the walk asked for",
            |city, _| {
                fed(city, &assistant);
                let body = &mut city
                    .engine
                    .world_mut()
                    .characters
                    .get_mut(&assistant)
                    .expect("in the shipped cast")
                    .state;
                body.position_m = counter;
                body.movement = None;
                vec![
                    city.stand_at(counter + Vec3::new(-1.2, 0.0, 0.0)),
                    EngineCommand::PlayerExamine {
                        request_id: "walk".to_string(),
                        examiner: assistant.clone(),
                    },
                ]
            },
            |_, said| succeeded(said, "walk"),
        );
        let held = format!("[things] {assistant}'s walk was held at ");
        let mut lines = 0;
        a.step_until(1_000, "the walk held", none, |_, said| {
            lines += logged(said, &held);
            lines > 0
        });
        let world = a.engine.world();
        let fact = world.knowledge.fact_by_id(&found).expect("the finding is installed");
        assert_eq!(fact.seeded, BTreeSet::from([assistant.clone()]));
        let accounts = &world.knowledge.player_learned[&found].accounts;
        let speakers: Vec<(&ActorId, Option<&ActorId>)> = accounts
            .iter()
            .map(|account| (&account.speaker, account.origin.as_ref()))
            .collect();
        assert_eq!(speakers, [(&assistant, Some(&assistant))]);
    }

    // The dev history pack: the butcher held at the River Gate on a finding
    // goes at its own date, the Waning after the opening, and its order is
    // discharged once.
    {
        let butcher = ActorId::from_raw("dbskl");
        let mut a = every_pack(Office::Snuffing);
        let (notice, _) =
            order_of(a.engine.world(), "dev_findings_drover").expect("held from the opening");
        let discharged = format!("[orders] notice {notice} DISCHARGED — the hold ran out");
        a.step_seconds = WALK_STEP;
        let mut lines = 0;
        a.step_until(400, "the butcher let go at the Waning", sixty_times, |_, said| {
            lines += logged(said, &discharged);
            lines > 0
        });
        for _ in 0..20 {
            lines += logged(&a.step(Vec::new()), &discharged);
        }
        assert_eq!(lines, 1, "discharged once");
        assert!(!a.engine.world().custody.holds(&butcher));
    }
}

// ------------------------------------------------------------ the case's routes

/// The notary, who authenticates his own packet and whose account of the
/// encounter the case lodges before the opening, and the pawnbroker, whose
/// deposition it lodges and whose leave opens the pledge rack.
const NOTARY: &str = "fo6gl";
const PAWNBROKER: &str = "fl5cp";
/// The day the shipped game opens on: default_config.ron's `clock.start_day`.
const OPENING_DAY: i64 = 2;

/// The shipped game's own opening: a fresh world with the case at Dayspring
/// of day 2, as default_config.ron opens it, polled [`WALK_STEP`] at a time
/// and under a clear sky, so that the court's people work at their posts
/// rather than under its roofs.
fn the_opening() -> City {
    let mut config = config_with_case(Office::Dayspring);
    config.clock = WorldClock::new(
        3_600.0,
        Office::Dayspring,
        OPENING_DAY,
        cathedral_sim::engine::DEFAULT_NIGHT_BRIGHTNESS,
    );
    let mut city = City::build(config, &assets().seed, FAR_CORNER);
    city.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    city.step_seconds = WALK_STEP;
    city
}

/// The clock in `city`.
fn clock(city: &City) -> WorldTime {
    city.engine.world().current_time.expect("a clock")
}

/// The game days at which `office` rings on `day`.
fn ringing(day: i64, office: Office) -> f64 {
    WorldTime::at_office(day, office).game_days()
}

/// The developer's T, pressed twice from one time: sixty times.
fn faster(city: &mut City) {
    let commands = sixty_times(city, 0);
    city.step(commands);
}

/// T once more from sixty times: one time again. The poll that takes it
/// still runs at sixty times.
fn slower(city: &mut City) {
    city.step(vec![EngineCommand::CycleTimeScale]);
}

/// A node of the rooms layer, by its id.
fn rooms_node(id: &str) -> Vec3 {
    assets()
        .nav
        .rooms()
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("rooms.json has {id}"))
        .at
}

/// Where somebody stands to use the piece `furniture`.
fn standing_at(furniture: &str) -> Vec3 {
    assets()
        .nav
        .rooms()
        .furniture(furniture)
        .unwrap_or_else(|| panic!("rooms.json has {furniture}"))
        .at
}

/// Where the case's people work: the notary and the sergeant at the
/// toll-house, the pawnbroker at her counter, the toll clerk at the lower
/// beam and the writer at his station.
fn post_of(city: &City, who: &str) -> Vec3 {
    match who {
        NOTARY | SERGEANT => {
            let station = city.engine.world().places.named("Tallage toll-house");
            station.expect("the station").point
        }
        PAWNBROKER => rooms_node("the pawn counter"),
        CLERK => rooms_node("the lower beam"),
        WRITER => rooms_node("the writer's station"),
        other => panic!("{other} has no post in the case"),
    }
}

/// On from the opening until each of `who` has walked in from wherever they
/// slept and stands within the leash of their post.
fn at_work(city: &mut City, who: &[&str]) {
    let posts: Vec<(&str, Vec3)> = who.iter().map(|who| (*who, post_of(city, who))).collect();
    let away = |city: &City| -> Vec<String> {
        posts
            .iter()
            .map(|(who, at)| (who, planar(city.position_of(who), *at)))
            .filter(|(_, off)| *off > 10.0)
            .map(|(who, off)| format!("{who} {off:.1} m off"))
            .collect()
    };
    for _ in 0..1_500 {
        if away(city).is_empty() {
            return;
        }
        city.step(Vec::new());
    }
    panic!("not at work by {:?}: {:?}", clock(city), away(city));
}

/// The player's hand at the piece `furniture`, from where somebody stands to
/// use it.
fn hand_at(city: &mut City, furniture: &str, op: FurnitureOp, request: &str) -> EngineCommand {
    city.spatial_seq += 1;
    EngineCommand::PlayerFurniture {
        request_id: request.to_string(),
        furniture: furniture.to_string(),
        op,
        position_m: standing_at(furniture),
        spatial_seq: city.spatial_seq,
    }
}

/// Takes `item` out of the piece `furniture`, or is refused: whether it was
/// taken, and what the player was told.
fn take_from(city: &mut City, furniture: &str, item: &ItemId) -> (bool, String) {
    let take = hand_at(city, furniture, FurnitureOp::Take(item.clone()), "take");
    reply(&city.step(vec![take]), "take").expect("the hand is answered")
}

/// What the player was shown of each paper in their hands among `said`, as
/// the I-screen's Read shows it, into `papers`.
fn shown(said: &[EngineMessage], papers: &mut BTreeMap<ItemId, String>) {
    for message in said {
        if let EngineMessage::Things { papers: held, .. } = message {
            for paper in held {
                papers.insert(paper.item.clone(), paper.body.clone());
            }
        }
    }
}

/// From the pledge rack's side in the loft, the pawnbroker's leave asked of
/// her at the counter below, then the packet taken out of the rack. Returns
/// what the poll that took it said.
fn take_the_packet(city: &mut City, packet: &ItemId) -> Vec<EngineMessage> {
    city.step_until(
        400,
        "the pawnbroker's leave",
        |city, _| vec![hand_at(city, "tallage_rack", FurnitureOp::AskLeave, "leave")],
        |_, said| succeeded(said, "leave"),
    );
    let take = hand_at(city, "tallage_rack", FurnitureOp::Take(packet.clone()), "take");
    let said = city.step(vec![take]);
    let taken = reply(&said, "take");
    assert!(matches!(taken, Some((true, _))), "{taken:?}");
    said
}

/// Whether `who` holds `item` in `city`.
fn holding(city: &City, who: &str, item: &ItemId) -> bool {
    city.engine.world().characters[&ActorId::from_raw(who)].holds().contains(item)
}

/// The Case tab's examine, pressed at `examiner`'s shoulder until they stand
/// to it, fed and watered so that no need of theirs breaks it off; then the
/// comparison, with the player still at hand, until it is held at its time.
/// The player comes away with the examiner's own account of `fact`.
fn compare(city: &mut City, examiner: &str, fact: &str) {
    let id = ActorId::from_raw(examiner);
    city.step_until(
        200,
        &format!("{examiner}'s comparison begun"),
        |city, _| {
            fed(city, &id);
            vec![
                city.stand_beside(examiner),
                EngineCommand::PlayerExamine {
                    request_id: "examine".to_string(),
                    examiner: id.clone(),
                },
            ]
        },
        |_, said| succeeded(said, "examine"),
    );
    let held = format!("[things] {examiner}'s comparison was held at ");
    let mut lines = 0;
    city.step_until(400, &format!("{examiner}'s comparison held"), none, |_, said| {
        lines += logged(said, &held);
        lines > 0
    });
    let learned = &city.engine.world().knowledge.player_learned;
    let accounts = &learned[&FactId::from_raw(fact)].accounts;
    let own = |account: &knowledge::Account| {
        account.speaker == id && account.origin.as_ref() == Some(&id)
    };
    assert!(accounts.iter().any(own), "{fact}: {accounts:?}");
}

/// The player, at `keeper`'s shoulder, holds `item` out to them, and they
/// take it back in code, with no turn spent.
fn give_back(city: &mut City, item: &ItemId, keeper: &str) {
    let request = format!("back {item}");
    let beside = city.stand_beside(keeper);
    let offer = EngineCommand::PlayerOffer {
        request_id: request.clone(),
        item_id: item.clone(),
        target_id: ActorId::from_raw(keeper),
        quantity: None,
        position_m: city.position_of(keeper) + Vec3::new(1.2, 0.0, 0.0),
        spatial_seq: city.spatial_seq,
    };
    let said = city.step(vec![beside, offer]);
    assert!(succeeded(&said, &request), "{request}: {:?}", reply(&said, &request));
    let took_back = format!("[things] {keeper} took back {item}");
    let mut lines = logged(&said, &took_back);
    if lines == 0 {
        city.step_until(20, &format!("{keeper} taking back {item}"), none, |_, said| {
            lines += logged(said, &took_back);
            lines > 0
        });
    }
    assert!(holding(city, keeper, item), "{keeper} holds {item}");
    assert!(!holding(city, PLAYER, item));
}

/// The Case tab's lodge, pressed facing the sergeant, who reviews every matter
/// of the case: each account of `accounts`, by its fact and its speaker, from
/// the player's notes into `matter`'s bundle.
fn lodge(city: &mut City, matter: &str, accounts: &[(&str, &str)]) {
    let request = format!("lodge {matter}");
    let command = EngineCommand::PlayerLodge {
        request_id: request.clone(),
        inquiry_id: matter.to_string(),
        accounts: accounts
            .iter()
            .map(|(fact, speaker)| (FactId::from_raw(*fact), ActorId::from_raw(*speaker)))
            .collect(),
    };
    press_facing(city, SERGEANT, &request, command);
}

/// The matter `id` of the case, as `city` has it now.
fn matter<'c>(city: &'c City, id: &str) -> &'c cathedral_sim::inquiry::Inquiry {
    city.engine
        .world()
        .inquiries
        .iter()
        .find(|inquiry| inquiry.id == id)
        .unwrap_or_else(|| panic!("the case has {id}"))
}

/// Whether the last review of `id` found it in full.
fn found(city: &City, id: &str) -> bool {
    matter(city, id).finding.as_ref().is_some_and(|finding| finding.missing.is_empty())
}

/// The last review of `id` in words, as the player's record and the
/// reviewer's memory say it.
fn finding_words(city: &City, id: &str) -> String {
    let inquiry = matter(city, id);
    let finding = inquiry.finding.as_ref().unwrap_or_else(|| panic!("{id} was reviewed"));
    cathedral_sim::inquiry::finding_text(inquiry, finding)
}

/// Whether a live order names `who` as the one to be taken.
fn ordered_taken(city: &City, who: &str) -> bool {
    city.engine.world().notices.live().iter().any(|notice| {
        notice.order.is_some() && notice.accused.as_ref() == Some(&ActorId::from_raw(who))
    })
}

/// From the corner at sixty times until the review of `matter` is held, and
/// one time again from there.
fn until_reviewed(city: &mut City, matter: &str) {
    let corner = city.stand_at(FAR_CORNER);
    city.step(vec![corner]);
    faster(city);
    let held = format!("[inquiry] review of '{matter}' held at ");
    let mut lines = 0;
    city.step_until(200, &format!("the review of {matter}"), none, |_, said| {
        lines += logged(said, &held);
        lines > 0
    });
    slower(city);
}

/// From an afternoon to the High Wick after the coming night. At sixty times
/// from the corner over the night, where no walk matters, to the next
/// Dayspring; at one time while the sergeant walks back to the toll-house
/// from wherever the night left him, since at sixty times that walk would
/// take him past High Wick; at sixty times again to the half hour before it,
/// where he is watered so that no need of his takes him off at the review;
/// and at one time from there, for whatever the reviews set walking.
fn to_the_next_high_wick(city: &mut City) {
    let sergeant = ActorId::from_raw(SERGEANT);
    let day = clock(city).day + 1;
    let corner = city.stand_at(FAR_CORNER);
    city.step(vec![corner]);
    faster(city);
    city.step_until(300, "the next Dayspring", none, |city, _| {
        clock(city).game_days() >= ringing(day, Office::Dayspring)
    });
    slower(city);
    let station = post_of(city, SERGEANT);
    city.step_until(1_500, "the sergeant back at the toll-house", none, |city, _| {
        planar(city.position_of(SERGEANT), station) <= 6.0
    });
    let before = ringing(day, Office::HighWick) - 0.5 / 24.0;
    assert!(clock(city).game_days() < before, "back only at {:?}", clock(city));
    faster(city);
    city.step_until(100, "the half hour before High Wick", none, |city, _| {
        clock(city).game_days() >= before
    });
    fed(city, &sergeant);
    slower(city);
    assert!(clock(city).game_days() < ringing(day, Office::HighWick));
}

/// The diagnostic lines among `said` that begin with any of `prefixes`.
fn lines_of(said: &[EngineMessage], prefixes: &[&str], into: &mut Vec<String>) {
    into.extend(said.iter().filter_map(|message| match message {
        EngineMessage::Diagnostic(line) if prefixes.iter().any(|p| line.starts_with(p)) => {
            Some(line.clone())
        }
        _ => None,
    }));
}

/// Acceptance 1, the main path, from the shipped opening on the fake
/// provider. The morning of day 2: with the pawnbroker's leave the player
/// takes the packet out of the pledge rack and reads it; the writer, asked
/// what bears on its recovery, gives his account of the counterfoil and lends
/// it; the notary compares the two and finds the packet his own and its
/// release false; the packet goes back to him and the counterfoil to the
/// writer as each is held out. The toll clerk and the writer say where the
/// carter stood when the cry came; the sergeant gives his account of the
/// catch and his docket copy of the deposition. The wallet's grounds and the
/// recovery are lodged and found at that Waning, which gives the player leave
/// to take the scrivener's wallet: asked, he hands it over, and the sergeant
/// matches it to the catch he logged. Every account the clearing, the assault
/// and the theft turn on is lodged. At the next High Wick each is found in
/// full; the sergeant, in earshot, lets the carter go on the recall, then
/// goes after the scrivener under the order the assault gave, comes upon him,
/// takes him and walks him to the Stone House, where he is committed.
#[test]
fn the_main_path_ends_in_release_and_an_arrest_by_a_guard_who_reached_him() {
    let [carter, sergeant, scrivener] = [CARTER, SERGEANT, SCRIVENER].map(ActorId::from_raw);
    let mut city = the_opening();
    let [packet, counterfoil, _, wallet] = the_case_things(city.engine.world());
    let (hold, _) = order_of(city.engine.world(), "alibi.hold").expect("the carter is held");
    at_work(&mut city, &[PAWNBROKER, NOTARY, CLERK, WRITER, SERGEANT]);

    let mut papers = BTreeMap::new();
    shown(&take_the_packet(&mut city, &packet), &mut papers);
    shown(&ask(&mut city, WRITER, "alibi.recovered"), &mut papers);
    assert!(holding(&city, PLAYER, &counterfoil), "the writer lent the counterfoil");
    compare(&mut city, NOTARY, "alibi.packet_genuine");
    give_back(&mut city, &packet, NOTARY);
    give_back(&mut city, &counterfoil, WRITER);
    for paper in [&packet, &counterfoil] {
        let written = &city.engine.world().things.texts[paper].body;
        assert_eq!(papers.get(paper), Some(written), "the player read {paper}");
    }
    ask(&mut city, WRITER, "alibi.cleared");
    ask(&mut city, CLERK, "alibi.cleared");
    ask(&mut city, SERGEANT, "alibi.wallet");
    lodge(
        &mut city,
        "alibi.wallet",
        &[("alibi.catch_logged", SERGEANT), ("alibi.deposition", SERGEANT)],
    );
    lodge(
        &mut city,
        "alibi.recovered",
        &[("alibi.counterfoil", WRITER), ("alibi.packet_genuine", NOTARY)],
    );
    lodge(
        &mut city,
        "alibi.cleared",
        &[("alibi.cry_beam", CLERK), ("alibi.cry_board", WRITER)],
    );
    let waning = ringing(OPENING_DAY, Office::Waning);
    assert!(clock(&city).game_days() < ringing(OPENING_DAY, Office::HighWick));
    for id in ["alibi.wallet", "alibi.recovered"] {
        assert_eq!(matter(&city, id).review_due, Some(waning), "{id}");
    }

    until_reviewed(&mut city, "alibi.wallet");
    assert!(found(&city, "alibi.wallet") && found(&city, "alibi.recovered"));
    let leave = things::leave_on_finding(city.engine.world(), &Scope::Thing(wallet.clone()));
    assert!(leave.is_some_and(|(_, live)| live), "{leave:?}");
    ask(&mut city, SCRIVENER, "alibi.wallet");
    assert!(holding(&city, PLAYER, &wallet), "the scrivener handed over his wallet");
    compare(&mut city, SERGEANT, "alibi.catch_match");
    lodge(
        &mut city,
        "alibi.assault",
        &[("alibi.catch_logged", SERGEANT), ("alibi.catch_match", SERGEANT)],
    );
    lodge(
        &mut city,
        "alibi.theft",
        &[
            ("alibi.counterfoil", WRITER),
            ("alibi.packet_genuine", NOTARY),
            ("alibi.catch_logged", SERGEANT),
            ("alibi.catch_match", SERGEANT),
        ],
    );
    assert_eq!(clock(&city).day, OPENING_DAY);
    let review = ringing(OPENING_DAY + 1, Office::HighWick);
    for id in ["alibi.cleared", "alibi.assault", "alibi.theft"] {
        assert_eq!(matter(&city, id).review_due, Some(review), "{id}");
    }

    to_the_next_high_wick(&mut city);
    let mut said = Vec::new();
    let mut freed = None;
    city.step_until(4_000, "the scrivener committed", none, |city, now| {
        lines_of(now, &["[inquiry] ", "[orders] "], &mut said);
        let world = city.engine.world();
        if freed.is_none() && !world.custody.holds(&carter) {
            let (from, to) = (city.position_of(SERGEANT), city.position_of(CARTER));
            freed = Some((clock(city), planar(from, to), world.hears_between(from, to)));
        }
        world
            .custody
            .get(&scrivener)
            .is_some_and(|record| record.state == Confinement::Committed)
    });

    let reviewed = |id: &str| {
        let held = format!("[inquiry] review of '{id}' held at High Wick, day 3: ");
        said.iter().filter(|line| line.starts_with(&held)).count()
    };
    for id in ["alibi.cleared", "alibi.assault", "alibi.theft"] {
        assert_eq!(reviewed(id), 1, "{id} reviewed once");
        assert!(found(&city, id), "{id}: {}", finding_words(&city, id));
    }
    let recalled = format!("[orders] notice {hold} DISCHARGED — recalled");
    assert_eq!(said.iter().filter(|line| line.starts_with(&recalled)).count(), 1);
    let (at, off, hears) = freed.expect("the carter was let go");
    assert!(
        at.game_days() >= review && at.game_days() < ringing(OPENING_DAY + 1, Office::Waning),
        "let go at {at:?}, on the recall and not at the hold's own date"
    );
    assert!(off < cathedral_sim::HEARING_RADIUS_M && hears, "{off:.1} m off, heard: {hears}");

    let world = city.engine.world();
    let (notice, order) = order_of(world, "alibi.assault").expect("the assault's order");
    let prefix = format!("[orders] notice {notice} ");
    let states: Vec<&str> = said
        .iter()
        .filter_map(|line| line.strip_prefix(&prefix)?.split(' ').next())
        .collect();
    eprintln!("the order against the scrivener: {states:?}");
    let mut from = 0;
    let steps = [
        "ISSUED",
        "ASSIGNED|SEARCHING",
        "ENCOUNTERED",
        "SEIZED",
        "ESCORTING",
        "COMMITTED",
    ];
    for step in steps {
        let at = states[from..]
            .iter()
            .position(|state| step.split('|').any(|one| one == *state))
            .unwrap_or_else(|| panic!("no {step} after {:?} in {states:?}", &states[..from]));
        from += at + 1;
    }
    assert_eq!(order.state(), OrderState::Committed);
    let record = world.custody.get(&scrivener).expect("committed");
    assert_eq!(
        (record.officer.as_ref(), record.station.name.as_str()),
        (Some(&sergeant), "The Stone House"),
        "the sergeant, who reached him, took him there"
    );
    assert_eq!(world.custody.arrest_count(), 1, "one arrest");
    assert!(!world.custody.holds(&carter));
    assert!(holding(&city, NOTARY, &packet), "the notary keeps his packet");
    assert!(holding(&city, WRITER, &counterfoil), "the writer keeps his counterfoil");
}

/// Acceptance 1, the packet's custody. From the shipped opening the player
/// takes the packet out of the pledge rack with the pawnbroker's leave and is
/// lent the counterfoil by the writer, and reads both; the notary compares
/// them and gives his account of the packet's being genuine whether he was
/// handed his packet back before the comparison, and compared it out of his
/// own hands, or after it, from the player's. Either way it ends in his.
#[test]
fn the_packet_is_authenticated_whether_odo_has_it_back_or_not() {
    let notary = ActorId::from_raw(NOTARY);
    let genuine = FactId::from_raw("alibi.packet_genuine");
    for back_first in [true, false] {
        let mut city = the_opening();
        let [packet, counterfoil, ..] = the_case_things(city.engine.world());
        at_work(&mut city, &[PAWNBROKER, NOTARY, WRITER]);
        let mut papers = BTreeMap::new();
        shown(&take_the_packet(&mut city, &packet), &mut papers);
        if back_first {
            give_back(&mut city, &packet, NOTARY);
        }
        shown(&ask(&mut city, WRITER, "alibi.recovered"), &mut papers);
        assert!(holding(&city, PLAYER, &counterfoil), "the writer lent the counterfoil");
        compare(&mut city, NOTARY, "alibi.packet_genuine");
        if !back_first {
            give_back(&mut city, &packet, NOTARY);
        }

        let world = city.engine.world();
        let examination = world
            .things
            .examinations
            .iter()
            .find(|examination| examination.examiner == notary)
            .expect("the notary compared them");
        assert!(matches!(examination.end, Some(End::Held(_))), "back first: {back_first}");
        let fact = world.knowledge.fact_by_id(&genuine).expect("the case installs the result");
        assert_eq!(fact.seeded, BTreeSet::from([notary.clone()]));
        assert!(holding(&city, NOTARY, &packet), "back first: {back_first}");
        assert!(holding(&city, PLAYER, &counterfoil));
        let texts = &world.things.texts;
        for paper in [&packet, &counterfoil] {
            assert_eq!(papers.get(paper), Some(&texts[paper].body), "the player read {paper}");
        }
        let (packet, counterfoil) = (&papers[&packet], &papers[&counterfoil]);
        for part in ["THE WRAPPER", "THE PLEDGE", "THE RELEASE"] {
            assert!(packet.contains(part), "the packet holds {part}");
        }
        assert!(counterfoil.contains("What does not agree"));
    }
}

/// Acceptance 2. From the shipped opening the player asks only the toll clerk
/// and the writer where the carter stood when the cry came and lodges their
/// two accounts with the sergeant, which with the notary's own lodged before
/// the opening is everything the clearing turns on. At the next High Wick it
/// is found in full in its own words, and the sergeant, in earshot, lets the
/// carter go on its recall before the hold's own date; the assault is not
/// established, and no order names the scrivener then or after.
#[test]
fn two_cry_witnesses_clear_warin_with_no_corin_case() {
    let carter = ActorId::from_raw(CARTER);
    let mut city = the_opening();
    let (hold, _) = order_of(city.engine.world(), "alibi.hold").expect("the carter is held");
    at_work(&mut city, &[CLERK, WRITER, SERGEANT]);
    ask(&mut city, CLERK, "alibi.cleared");
    ask(&mut city, WRITER, "alibi.cleared");
    lodge(
        &mut city,
        "alibi.cleared",
        &[("alibi.cry_beam", CLERK), ("alibi.cry_board", WRITER)],
    );
    let [_, counterfoil, ..] = the_case_things(city.engine.world());
    assert!(!holding(&city, PLAYER, &counterfoil), "the clearing asks for no paper");

    to_the_next_high_wick(&mut city);
    let review = ringing(OPENING_DAY + 1, Office::HighWick);
    let recalled = format!("[orders] notice {hold} DISCHARGED — recalled");
    let mut lines = 0;
    let mut freed = None;
    city.step_until(1_500, "the carter let go on the recall", none, |city, said| {
        lines += logged(said, &recalled);
        let world = city.engine.world();
        if freed.is_none() && !world.custody.holds(&carter) {
            let (from, to) = (city.position_of(SERGEANT), city.position_of(CARTER));
            freed = Some((clock(city), planar(from, to), world.hears_between(from, to)));
        }
        lines > 0 && freed.is_some()
    });
    let (at, off, hears) = freed.expect("let go");
    assert!(
        at.game_days() >= review && at.game_days() < ringing(OPENING_DAY + 1, Office::Waning),
        "let go at {at:?}"
    );
    assert!(off < cathedral_sim::HEARING_RADIUS_M && hears, "{off:.1} m off, heard: {hears}");
    assert!(found(&city, "alibi.cleared"));
    assert_eq!(
        finding_words(&city, "alibi.cleared"),
        matter(&city, "alibi.cleared").full_finding
    );
    for id in ["alibi.assault", "alibi.theft"] {
        let words = finding_words(&city, id);
        assert!(words.starts_with("Not established."), "{id}: {words}");
    }
    assert!(!ordered_taken(&city, SCRIVENER));

    for _ in 0..200 {
        lines += logged(&city.step(Vec::new()), &recalled);
    }
    assert_eq!(lines, 1, "let go once");
    assert!(!city.engine.world().custody.holds(&carter));
    assert!(!ordered_taken(&city, SCRIVENER), "and no order since");
}

/// Acceptance 3, a late player. From the shipped opening the developer's T
/// carries the day to the Lamplight bell, from where, at one time, the
/// scrivener, whom nobody has warned, carries the packet out of the pledge
/// rack and into his private desk. The next High Wick's reviews are held on
/// what was lodged before the opening and find nothing. Then the player
/// lodges the wallet's grounds, which are found at that Waning; the
/// scrivener, asked, hands over his wallet; the sergeant matches it to the
/// catch; and the desk's grounds are lodged and found at Lamplight. The desk
/// is refused the player before that finding, as its owner's, and after it,
/// for its lock, until the scrivener, asked where he works at Lamplight, hands
/// over the key to it. Then the packet comes out of it.
#[test]
fn a_late_player_reaches_a_lawful_desk_search() {
    let scrivener = ActorId::from_raw(SCRIVENER);
    let mut city = the_opening();
    let [packet, _, _, wallet] = the_case_things(city.engine.world());
    let due = city
        .engine
        .world()
        .things
        .errands
        .iter()
        .find(|errand| errand.actor == scrivener)
        .expect("the scrivener's errand")
        .due;
    assert_eq!(due, ringing(OPENING_DAY, Office::Lamplight));
    let placed = |city: &City| city.engine.world().things.placed.get(&packet).cloned();

    faster(&mut city);
    city.step_until(200, "the Lamplight bell", none, |city, _| {
        clock(city).game_days() >= due
    });
    assert!(!the_scrivener_is_warned(&city), "unwarned as the errand falls due");
    slower(&mut city);
    city.step_until(
        3_000,
        "the scrivener's errand done",
        |city, _| {
            fed(city, &scrivener);
            Vec::new()
        },
        |city, _| city.engine.world().things.errands.is_empty(),
    );
    assert_eq!(
        placed(&city).as_deref(),
        Some("tallage_desk"),
        "the scrivener at {:?}",
        city.position_of(SCRIVENER)
    );

    to_the_next_high_wick(&mut city);
    let mut reviews = Vec::new();
    city.step_until(200, "the High Wick reviews", none, |_, said| {
        lines_of(said, &["[inquiry] review of "], &mut reviews);
        reviews.len() >= 3
    });
    for id in ["alibi.cleared", "alibi.assault", "alibi.theft"] {
        assert!(!found(&city, id), "{id}: {}", finding_words(&city, id));
    }
    assert!(!ordered_taken(&city, SCRIVENER));

    ask(&mut city, SERGEANT, "alibi.wallet");
    lodge(
        &mut city,
        "alibi.wallet",
        &[("alibi.catch_logged", SERGEANT), ("alibi.deposition", SERGEANT)],
    );
    until_reviewed(&mut city, "alibi.wallet");
    assert_eq!(clock(&city).day, OPENING_DAY + 1);
    assert!(found(&city, "alibi.wallet"), "{}", finding_words(&city, "alibi.wallet"));
    ask(&mut city, SCRIVENER, "alibi.wallet");
    assert!(holding(&city, PLAYER, &wallet), "the scrivener handed over his wallet");
    compare(&mut city, SERGEANT, "alibi.catch_match");
    ask(&mut city, WRITER, "alibi.desk");
    ask(&mut city, SERGEANT, "alibi.desk");
    lodge(
        &mut city,
        "alibi.desk",
        &[
            ("alibi.encounter", SERGEANT),
            ("alibi.counterfoil", WRITER),
            ("alibi.catch_logged", SERGEANT),
            ("alibi.deposition", SERGEANT),
            ("alibi.catch_match", SERGEANT),
        ],
    );
    let (taken, why) = take_from(&mut city, "tallage_desk", &packet);
    assert!(!taken && why.ends_with("; ask leave"), "before the finding: {why}");

    until_reviewed(&mut city, "alibi.desk");
    assert!(found(&city, "alibi.desk"), "{}", finding_words(&city, "alibi.desk"));
    let desk = Scope::Piece("tallage_desk".to_string());
    let leave = things::leave_on_finding(city.engine.world(), &desk);
    assert!(leave.is_some_and(|(_, live)| live), "{leave:?}");
    let (taken, why) = take_from(&mut city, "tallage_desk", &packet);
    assert!(!taken && why.starts_with("no key you hold fits"), "before the key: {why}");

    let rack = standing_at("tallage_rack");
    city.step_until(
        600,
        "the scrivener at work in the pledge loft",
        |city, _| {
            fed(city, &scrivener);
            Vec::new()
        },
        |city, _| {
            let at = city.position_of(SCRIVENER);
            planar(at, rack) <= 3.0 && (at.y - rack.y).abs() < 1.0
        },
    );
    let lock = assets()
        .nav
        .rooms()
        .furniture("tallage_desk")
        .and_then(|piece| piece.lock.clone())
        .expect("the private desk locks");
    let key = city
        .engine
        .world()
        .usable_key(&scrivener, &lock)
        .expect("the scrivener holds its key");
    let (request, command) = ask_command(SCRIVENER, "alibi.desk");
    let stand = city.stand_at(rack);
    press(&mut city, stand, &request, command);
    assert!(holding(&city, PLAYER, &key), "the scrivener handed over his key");
    let (taken, why) = take_from(&mut city, "tallage_desk", &packet);
    assert!(taken, "{why}");
    assert!(holding(&city, PLAYER, &packet));
    assert_eq!(placed(&city), None);
}

/// Acceptance 4. From the shipped opening nobody lodges anything, and the
/// developer's T carries the city through the next High Wick and Waning. The
/// reviews of the clearing, the assault and the theft are held once, at that
/// High Wick, on what the notary and the pawnbroker lodged before the
/// opening: two accounts from two sources for the assault and the theft, one
/// from one for the clearing. None is established, and no order is given.
/// The carter is held until the hold's own date, the Waning after the
/// opening, and let go at it, once, as a hold that ran out: nothing reviews
/// it then, and the finding the player reads names that term, not a review.
#[test]
fn a_missed_review_decides_on_what_was_lodged() {
    let carter = ActorId::from_raw(CARTER);
    let mut city = the_opening();
    let (hold, _) = order_of(city.engine.world(), "alibi.hold").expect("the carter is held");
    let term = finding_words(&city, "alibi.hold");
    assert!(
        term.contains("for two days from the Waning") && !term.contains("looked at again"),
        "{term}"
    );
    let until = ringing(OPENING_DAY + 1, Office::Waning);
    let expired = format!("[orders] notice {hold} DISCHARGED — the hold ran out");
    let mut said = Vec::new();
    let mut held_to_the_date = true;
    faster(&mut city);
    city.step_until(400, "the carter let go at the hold's date", none, |city, now| {
        lines_of(now, &["[inquiry] ", expired.as_str()], &mut said);
        if clock(city).game_days() < until {
            held_to_the_date &= city.engine.world().custody.holds(&carter);
        }
        said.contains(&expired)
    });
    assert!(held_to_the_date, "held until the Waning after the opening");
    assert!(clock(&city).game_days() >= until);
    assert!(!city.engine.world().custody.holds(&carter));
    for (id, words) in [
        ("alibi.cleared", "Not established. 1 account read, from 1 source."),
        ("alibi.assault", "Not established. 2 accounts read, from 2 sources."),
        ("alibi.theft", "Not established. 2 accounts read, from 2 sources."),
    ] {
        let held = format!("[inquiry] review of '{id}' held at High Wick, day 3: {words}");
        let reviews = said.iter().filter(|line| line.starts_with(&held)).count();
        assert_eq!(reviews, 1, "{id}: {said:?}");
        assert!(finding_words(&city, id).starts_with(words));
    }
    let reviews = said.iter().filter(|line| line.starts_with("[inquiry] review of ")).count();
    assert_eq!(reviews, 3, "nothing else was lodged, so nothing else was reviewed");
    assert!(!ordered_taken(&city, SCRIVENER));
    assert!(city.engine.world().custody.get(&ActorId::from_raw(SCRIVENER)).is_none());

    let mut again = 0;
    for _ in 0..50 {
        again += logged(&city.step(Vec::new()), &expired);
    }
    assert_eq!(again, 0, "let go once");
}

/// The bench sergeant stands at his bench, a few metres off the toll-house
/// where the carter is held and the notary works, and not on the street node
/// they both stand on, so a player who faces him faces him and not them:
/// through the opening morning, and again once he has walked home for the
/// night and back.
#[test]
fn the_sergeant_stands_at_his_bench_apart_from_the_toll_house() {
    let sergeant = ActorId::from_raw(SERGEANT);
    let bench = assets().seed.character(&sergeant).expect("in the shipped cast").position_m;
    let mut city = the_opening();
    let station = post_of(&city, SERGEANT);
    let at_his_bench = |city: &mut City, when: &str| {
        city.step_until(
            200,
            &format!("the sergeant standing {when}"),
            none,
            |city, _| !city.engine.world().characters[&sergeant].is_walking(),
        );
        let at = city.position_of(SERGEANT);
        let (off_bench, off_station) = (planar(at, bench), planar(at, station));
        assert!(
            off_bench < 0.5 && off_station > 4.0,
            "{when}: {off_bench:.2} m from his bench, {off_station:.2} m from the toll-house"
        );
    };
    for _ in 0..300 {
        city.step(Vec::new());
    }
    at_his_bench(&mut city, "on the opening morning");
    // The pin is the case's posts': a city without the case leaves him the
    // leash of his beat.
    let leash = |city: &City| round_entry(city, &format!("/people/{SERGEANT}/leash_m"));
    assert_eq!(leash(&city), Some(Value::from(0.0)));
    let mut bare = City::new(Office::Dayspring, FAR_CORNER);
    bare.step(Vec::new());
    assert_eq!(leash(&bare), Some(Value::from(16.0)));
    to_the_next_high_wick(&mut city);
    at_his_bench(&mut city, "the next morning");
}

/// Everyone the case posts works from a spot of their own, as
/// [`the_case_posts_stand_where_they_must`] lays the spots out: the sergeant
/// at his bench and the notary at his counter, off the street node where the
/// carter is held, every walk to the toll-house ends and the toll clerks
/// stand; the toll clerk at the lower beam and the writer at his station, four
/// metres apart across the court, where either on a leash would wander onto
/// the other. Two bodies on one spot are one target to the crosshair, which
/// picks between them by entity order, so a player who faces one of them to
/// ask, to borrow the counterfoil, to have the packet compared or to lodge
/// must find them alone: through the opening morning each of the four stands
/// at their post, and nobody else stands within a stride of them.
#[test]
fn everyone_the_case_posts_works_from_a_spot_of_their_own() {
    let mut city = the_opening();
    let posts: Vec<(&str, Vec3)> = [
        (SERGEANT, "the toll-house bench"),
        (NOTARY, "the toll-house counter"),
        (CLERK, "the lower beam"),
        (WRITER, "the writer's station"),
    ]
    .into_iter()
    .map(|(who, name)| {
        let posted = city.engine.world().places.named(name);
        (who, posted.unwrap_or_else(|| panic!("the case posts somebody to {name}")).point)
    })
    .collect();
    let people: Vec<&str> = posts.iter().map(|(who, _)| *who).collect();
    for who in &people {
        fed(&mut city, &ActorId::from_raw(*who));
    }
    at_work(&mut city, &people);
    city.step_until(400, "everyone posted standing at their post", none, |city, _| {
        posts.iter().all(|(who, post)| {
            !city.engine.world().characters[&ActorId::from_raw(*who)].is_walking()
                && planar(city.position_of(who), *post) < 0.5
        })
    });
    for who in &people {
        fed(&mut city, &ActorId::from_raw(*who));
    }
    for poll in 0..300 {
        city.step(Vec::new());
        for (who, post) in &posts {
            let at = city.position_of(who);
            let off = planar(at, *post);
            assert!(off < 0.5, "poll {poll}: {who} is {off:.2} m off their post");
            let crowding: Vec<&str> = city
                .engine
                .world()
                .characters
                .iter()
                .filter(|(id, character)| {
                    id.as_str() != *who
                        && !character.is_walking()
                        && planar(character.position_m(), at) < 1.0
                })
                .map(|(id, _)| id.as_str())
                .collect();
            assert!(crowding.is_empty(), "poll {poll}: {crowding:?} stand on {who}");
        }
    }
}

/// An account is a row on the receipt it was given on, so it is saved with it.
/// The restored city has the witness's account, and asking her again replaces
/// it there exactly as it does in the city that never stopped.
#[test]
fn an_account_given_before_the_save_is_in_the_restored_notes() {
    let witness = ActorId::from_raw("b0nll");
    let beside = assets()
        .seed
        .character(&witness)
        .expect("Noll is in the shipped cast")
        .position_m
        + Vec3::new(1.2, 0.0, 0.0);
    let ask = |request_id: &str| EngineCommand::PlayerAsk {
        request_id: request_id.to_string(),
        target_id: witness.clone(),
        inquiry_id: "dev_barrow".to_string(),
    };
    let accounts = |city: &City| {
        let notes = &city.engine.world().knowledge.player_learned;
        notes[&FactId::from_raw("dev.barrow")].accounts.clone()
    };

    let mut a = City::with_dev_cases(Office::Dayspring, beside);
    let said = a.step(vec![ask("before")]);
    assert!(said.iter().any(|message| matches!(
        message,
        EngineMessage::CommandResult { request_id, success: true, .. } if request_id == "before"
    )));
    let given = accounts(&a);
    assert_eq!(given.len(), 1);
    assert_eq!(given[0].origin.as_ref(), Some(&witness), "she was there");

    let mut twins = Twins::split(a);
    assert_eq!(accounts(&twins.c), given);
    twins.steps(40, |_, poll| {
        if poll == 20 {
            vec![ask("after")]
        } else {
            Vec::new()
        }
    });
    let again = accounts(&twins.c);
    assert_eq!(again.len(), 1);
    assert_ne!(again[0].told, given[0].told, "asked again, her row was replaced");
}

/// Acceptance 7. Two witnesses are asked and their accounts lodged in the
/// morning, and the save falls before the review at High Wick. The loaded
/// city holds that review on the same poll as the city that never stopped,
/// finds the same thing, and neither holds it a second time.
#[test]
fn a_lodged_bundle_is_reviewed_once_after_the_restore() {
    let (witnesses, reviewer) = (["b6clm", "b5ewk"], "bn9et");
    let scaffold = FactId::from_raw("dev.scaffold");
    let succeeded = |said: &[EngineMessage], id: &str| {
        said.iter().any(|message| {
            matches!(
                message,
                EngineMessage::CommandResult { request_id, success: true, .. } if request_id == id
            )
        })
    };

    let mut a = City::with_dev_cases(Office::Dayspring, FAR_CORNER);
    for witness in witnesses {
        let beside = a.stand_beside(witness);
        let ask = EngineCommand::PlayerAsk {
            request_id: witness.to_string(),
            target_id: ActorId::from_raw(witness),
            inquiry_id: "dev_scaffold".to_string(),
        };
        let said = a.step(vec![beside, ask]);
        assert!(succeeded(&said, witness), "{witness} gives an account");
    }
    let beside = a.stand_beside(reviewer);
    let lodge = EngineCommand::PlayerLodge {
        request_id: "lodge".to_string(),
        inquiry_id: "dev_scaffold".to_string(),
        accounts: witnesses
            .map(|witness| (scaffold.clone(), ActorId::from_raw(witness)))
            .to_vec(),
    };
    let said = a.step(vec![beside, lodge]);
    assert!(succeeded(&said, "lodge"), "the reviewer takes both");
    let inquiry = &a.engine.world().inquiries[0];
    assert_eq!(inquiry.id, "dev_scaffold");
    assert!(
        inquiry.review_due.is_some() && inquiry.finding.is_none(),
        "lodged, and not yet reviewed"
    );

    let reviews = |said: &[EngineMessage]| {
        let held = "[inquiry] review of 'dev_scaffold' held at High Wick, day 0: ";
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::Diagnostic(line) if line.starts_with(held))
            })
            .count()
    };
    let findings = |said: &[EngineMessage]| {
        said.iter()
            .filter(|message| {
                matches!(
                    message,
                    EngineMessage::Case { inquiries, .. }
                        if inquiries[0].finding.as_ref().is_some_and(|finding| finding.full)
                )
            })
            .count()
    };
    let found = |city: &City| city.engine.world().inquiries[0].finding.clone();

    let mut twins = Twins::split(a);
    // Dayspring to High Wick is five game hours: 250 polls at sixty times.
    let mut said = twins.steps(270, sixty_times);
    assert_eq!((reviews(&said), findings(&said)), (1, 1));
    let finding = found(&twins.c).expect("the restored city held the review");
    assert_eq!(Some(&finding), found(&twins.a).as_ref());
    assert_eq!((finding.accounts, finding.sources), (2, 2));
    assert!(finding.missing.is_empty(), "two people who were there");

    said.extend(twins.steps(200, none));
    assert_eq!((reviews(&said), findings(&said)), (1, 1), "held once, told once");
    assert_eq!(found(&twins.c), Some(finding));
}

// ----------------------------------------------------------------- orders

/// Acceptance 5 and 6 (M7): saved while a sergeant walks the subject of a
/// finding's order to the Stone House, with the miller's debt to the player
/// taken up and his sparks put by, the restored city commits her and pays the
/// debt at the same polls as the city that never stopped, each once, and
/// neither happens again. Restored under either config, neither pack's rows
/// are installed a second time.
#[test]
fn an_order_escort_and_an_accepted_agreement_restore_and_finish_once() {
    let [reviewer, sergeant, subject, witness, player] =
        ["bn9et", "p009z", "p009h", "p004x", PLAYER].map(ActorId::from_raw);
    let mut a = City::with_dev_orders(Office::Dayspring, FAR_CORNER);
    a.step(Vec::new());
    // Some thirty metres of street from the Stone House's door: the bencher,
    // the sergeant beside him, and the singer at arm's length from the
    // sergeant.
    let street = Vec3::new(38.5, cathedral_sim::WALK_Y, -233.6875);
    for (who, at) in [
        (&reviewer, street - Vec3::new(2.5, 0.0, 0.0)),
        (&sergeant, street),
        (&subject, street + Vec3::new(1.5, 0.0, 0.0)),
    ] {
        fed(&mut a, who);
        let state = &mut a
            .engine
            .world_mut()
            .characters
            .get_mut(who)
            .expect("in the shipped cast")
            .state;
        state.position_m = at;
        state.movement = None;
        state.intent = None;
    }
    // The broker's account, lodged with the bencher and read at the next poll.
    let world = a.engine.world_mut();
    let due = world.current_time.expect("a clock").game_days();
    let inquiry = world
        .inquiries
        .iter_mut()
        .find(|inquiry| inquiry.id == "dev_handcart")
        .expect("the orders pack");
    inquiry.lodged.push(Lodged {
        fact: FactId::from_raw("dev.handcart"),
        speaker: witness.clone(),
        origin: Some(witness),
        view: knowledge::FactView::default(),
    });
    inquiry.review_due = Some(due);
    let state = |city: &City| {
        city.engine
            .world()
            .notices
            .live()
            .iter()
            .filter_map(|notice| notice.order.as_ref())
            .find(|order| order.inquiry.as_deref() == Some("dev_handcart"))
            .map(Order::state)
    };
    a.step_until(10, "the singer taken for the Stone House", none, |city, _| {
        state(city) == Some(OrderState::Escorting)
    });

    // The player steps up to the miller and takes up his debt, then goes back
    // to the corner.
    let beside = a.stand_beside(MILLER);
    let said = a.step(vec![
        beside,
        EngineCommand::PlayerAgree {
            request_id: "agree".to_string(),
            agreement: "dev_debt".to_string(),
        },
    ]);
    let agreed = said.iter().find_map(|message| match message {
        EngineMessage::CommandResult {
            request_id,
            success,
            message,
            ..
        } if request_id == "agree" => Some((*success, message.clone())),
        _ => None,
    });
    assert!(agreed.as_ref().is_some_and(|(success, _)| *success), "{agreed:?}");
    a.spatial_seq += 1;
    a.step(vec![EngineCommand::SpatialUpdate {
        spatial_seq: a.spatial_seq,
        updates: vec![SpatialActorUpdate::new(player.clone(), FAR_CORNER, None)],
    }]);
    assert_eq!(state(&a), Some(OrderState::Escorting), "still on the way");
    // The Waning it falls due at, brought to a few seconds off.
    let world = a.engine.world_mut();
    let soon = world.current_time.expect("a clock").game_days() + 0.0005;
    let debt = world
        .agreements
        .iter_mut()
        .find(|agreement| agreement.id == "dev_debt")
        .expect("the orders pack offers it");
    assert_eq!(debt.state, AgreementState::Accepted);
    debt.due = Some(soon);
    let purse = a.engine.world().wallet_sparks(&player);

    let mut twins = Twins::split(a);
    // How many times the singer was committed and the debt was paid.
    let finished = |said: &[EngineMessage]| {
        let lines = said.iter().filter_map(|message| match message {
            EngineMessage::Diagnostic(line) => Some(line.as_str()),
            _ => None,
        });
        let commit = |line: &str| line.starts_with("[orders] ") && line.contains(" COMMITTED — ");
        lines.fold((0, 0), |(commits, kept), line| {
            (
                commits + usize::from(commit(line)),
                kept + usize::from(line == "[agreement] dev_debt kept"),
            )
        })
    };
    // Each poll asserts the two said the same, so C's counts are A's too.
    let mut said = Vec::new();
    for _ in 0..1_200 {
        said.extend(twins.step(Vec::new()));
        let (commits, kept) = finished(&said);
        if commits > 0 && kept > 0 {
            break;
        }
    }
    assert_eq!(finished(&said), (1, 1), "committed once and paid once in each");
    let more = twins.steps(200, none);
    assert_eq!(finished(&more), (0, 0), "and neither again");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert_eq!(state(city), Some(OrderState::Committed));
        assert!(world.custody.is_confined(&subject));
        let debt = world.agreements.iter().find(|agreement| agreement.id == "dev_debt");
        assert_eq!(debt.map(|debt| debt.state), Some(AgreementState::Kept));
        assert_eq!(world.wallet_sparks(&player), purse + 3, "the player was paid three");
    }

    let bytes = twins.a.capture();
    for restoring in [config(Office::Dayspring), config_with_dev_orders(Office::Dayspring)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, twins.a.spatial_seq, restoring).expect("restores");
        assert_eq!(
            c.engine.world().agreements,
            twins.a.engine.world().agreements,
            "the saved agreements, and no row of the pack again"
        );
        assert_same_world(&twins.a, &c);
    }
}

// ------------------------------------------------------------------ rooms

/// One post of the dev rooms pack: whose leg (counted from 0) goes to which
/// place.
struct Post {
    who: ActorId,
    leg: usize,
    name: String,
    at: Vec3,
}

fn dev_posts() -> Vec<Post> {
    let pack: Value = serde_json::from_str(&assets().dev_rooms).expect("the pack is JSON");
    pack["posts"]
        .as_array()
        .expect("the pack posts people")
        .iter()
        .map(|post| {
            let at: [f64; 3] = serde_json::from_value(post["at"].clone()).expect("a point");
            Post {
                who: ActorId::from_raw(post["actor"].as_str().expect("an actor")),
                leg: post["leg"].as_u64().expect("a leg") as usize - 1,
                name: post["name"].as_str().expect("a name").to_string(),
                at: Vec3::from_array(at),
            }
        })
        .collect()
}

/// Who the dev rooms pack posts to `rooms.json`'s hall post, and its point.
fn hall_post() -> (ActorId, Vec3) {
    let at = assets()
        .nav
        .rooms()
        .nodes
        .iter()
        .find(|node| node.id == "hall_post")
        .expect("rooms.json has a hall post")
        .at;
    let post = dev_posts()
        .into_iter()
        .find(|post| post.at == at)
        .expect("somebody is posted to the hall");
    (post.who, at)
}

/// Fed and watered: hunger and thirst have rungs of their own, and either
/// would send a posted person somewhere before their round could.
fn fed(city: &mut City, who: &ActorId) {
    let needs = &mut city
        .engine
        .world_mut()
        .characters
        .get_mut(who)
        .expect("in the shipped cast")
        .state
        .needs;
    needs.hunger = cathedral_sim::HUNGER_MAX;
    needs.thirst = cathedral_sim::THIRST_MAX;
}

/// Whether `p` stands on the walk plane or on an edge of the rooms layer, at
/// that edge's height.
fn on_a_surface(p: Vec3) -> bool {
    let nav = &assets().nav;
    let near_edge = |a: Vec3, b: Vec3| {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        p.distance(a + ab * t) <= 0.05
    };
    !off_plane(p)
        || (nav.baked_node_count()..nav.node_count()).any(|node| {
            nav.adjacency()[node]
                .iter()
                .any(|edge| near_edge(nav.node_point(node), nav.node_point(edge.to)))
        })
}

/// Acceptance 1, the NPC's half. The dev rooms pack moves each posted
/// person's leg at the round's first tick, and the person posted to the hall
/// walks there up the stair, on the plane or on the layer's own surface at
/// every poll. Rain then leaves them where they are: a room is shelter.
#[test]
fn the_dev_pack_posts_npcs_and_they_climb_the_stair() {
    let posts = dev_posts();
    let (hall, post) = hall_post();
    let rooms = assets().nav.rooms();
    let mut a = City::with_dev_rooms(Office::Dayspring, FAR_CORNER);
    for posted in &posts {
        fed(&mut a, &posted.who);
    }
    a.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    for Post { who, leg, name, at } in &posts {
        assert_eq!(
            round_entry(&a, &format!("/people/{who}/legs/{leg}/at")),
            Some(serde_json::to_value(at).expect("a point encodes")),
            "{who}'s leg {} goes to {name}",
            leg + 1
        );
        let line = &a.engine.world().characters[who].state.daily_round[*leg];
        assert!(line.ends_with(name.as_str()), "{who}'s sheet says {line:?}");
    }

    let mut climbed = false;
    a.step_until(3_000, "the hall post reached up the stair", none, |city, _| {
        let p = city.position_of(hall.as_str());
        assert!(on_a_surface(p), "{p:?} is neither on the plane nor on the layer");
        climbed |= off_plane(p) && p.y < post.y - 1.0;
        p.distance(post) <= 0.05
    });
    assert!(climbed, "up the stair");

    a.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Rain,
        intensity: Some(0.8),
    }]);
    let in_the_hall = rooms.space_of(post);
    assert!(in_the_hall.is_some());
    for _ in 0..60 {
        a.step(Vec::new());
        let p = a.position_of(hall.as_str());
        assert!(
            p.distance(post) <= 0.05 && rooms.space_of(p) == in_the_hall,
            "the hall post is held in the rain, not left for {p:?}"
        );
    }
}

/// Acceptance 6's lockstep. The save falls with the three doors in three
/// states, the player's hall key in their mouth and the hall's NPC on the
/// stair. The loaded city walks them on exactly as the saved one does: the
/// NPC has no key to the locked gallery door, so in both runs they go round
/// it and in at the open north door. Neither run touches a door.
#[test]
fn doors_in_mixed_states_route_the_same_after_a_restore() {
    let (hall, post) = hall_post();
    let rooms = assets().nav.rooms();
    let layer_point = |id: &str| {
        rooms
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("rooms.json has no node {id}"))
            .at
    };
    let (door_a, door_b) = (layer_point("door_a"), layer_point("door_b"));
    let player = ActorId::from_raw(PLAYER);
    let mut mixed = rooms.initial_states();
    for (door, state) in [
        ("dev_door_a", DoorState::Locked),
        ("dev_door_b", DoorState::Open),
        ("dev_door_c", DoorState::Closed),
    ] {
        *mixed.get_mut(door).expect("rooms.json hangs this door") = state;
    }

    let mut a = City::with_dev_rooms(Office::Dayspring, FAR_CORNER);
    fed(&mut a, &hall);
    let world = a.engine.world_mut();
    assert!(
        world.door_states.keys().eq(mixed.keys()),
        "every door of rooms.json hangs"
    );
    world.door_states = mixed.clone();
    world.touch_public_state();
    let world = a.engine.world();
    let key = world.characters[&player]
        .holds()
        .iter()
        .find(|id| {
            let item = &world.items[*id];
            item.kind.as_str() == "key"
                && item.metadata.get("pattern").map(String::as_str) == Some("hall")
        })
        .cloned()
        .expect("the pack gives the player the hall key");
    let said = a.step(vec![
        EngineCommand::SetWeatherOverride {
            kind: WeatherKind::Clear,
            intensity: None,
        },
        EngineCommand::PlayerPocket {
            request_id: "pocket".to_string(),
            item_id: key.clone(),
            slot: BodySlot::Mouth,
        },
    ]);
    assert!(said.iter().any(|message| matches!(
        message,
        EngineMessage::CommandResult { request_id, success: true, .. } if request_id == "pocket"
    )));
    a.step_until(3_000, "the hall's NPC on the stair", none, |city, _| {
        let p = city.position_of(hall.as_str());
        off_plane(p) && p.y < post.y - 1.0
    });

    let mut twins = Twins::split(a);
    let mut through_b = [false; 2];
    for _ in 0..400 {
        twins.step(Vec::new());
        for (run, city) in [&twins.a, &twins.c].into_iter().enumerate() {
            let p = city.position_of(hall.as_str());
            assert!(
                p.distance(door_a) > 0.3,
                "{p:?} is at the locked gallery door"
            );
            through_b[run] |= p.distance(door_b) <= 0.01;
        }
    }
    twins.assert_same_city();
    assert_eq!(through_b, [true; 2], "in at the north gallery door");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert!(
            city.position_of(hall.as_str()).distance(post) <= 0.05,
            "on the hall post"
        );
        assert_eq!(world.door_states, mixed, "every door as it was saved");
        assert!(
            world.characters[&player]
                .state
                .pockets
                .iter()
                .any(|unit| unit.slot == BodySlot::Mouth && unit.item_id == key),
            "the key is still in the player's mouth"
        );
        assert_eq!(
            rooms.space_of(city.position_of(hall.as_str())),
            rooms.space_of(post),
            "up in the hall"
        );
    }
}

// ------------------------------------------------------------------ the Tallage

/// The pawnshop keeper's assistant: her own round has her in the pledge loft
/// at High Wick and in the comparison room from the Waning.
const ASSISTANT: &str = "p004s";

/// Lockstep for the Tallage district (M8). The save falls with the keeper's
/// assistant in the service doorway, on her way from the pledge loft to the
/// comparison room as the Waning rings, and with the pawnshop's street door,
/// which hangs shut, opened by the player's hand. The loaded city and the one
/// that never stopped walk her on into the room on the same polls, and leave
/// the door open.
#[test]
fn a_save_in_the_service_doorway_walks_on_identically() {
    let rooms = assets().nav.rooms();
    let point = |id: &str| {
        rooms
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("rooms.json has no node {id}"))
            .at
    };
    let service = rooms
        .thresholds
        .iter()
        .find(|threshold| threshold.id == "tallage_service_door")
        .expect("rooms.json hangs the service door");
    let assistant = ActorId::from_raw(ASSISTANT);
    let mut a = City::new(Office::HighWick, FAR_CORNER);
    let round = &a.engine.world().characters[&assistant].state.daily_round;
    assert!(
        round.iter().any(|line| line.ends_with("the comparison room")),
        "she is on her own route: {round:?}"
    );

    a.spatial_seq += 1;
    let said = a.step(vec![
        EngineCommand::SetWeatherOverride {
            kind: WeatherKind::Clear,
            intensity: None,
        },
        EngineCommand::PlayerDoor {
            request_id: "door".to_string(),
            door: "tallage_shop_door".to_string(),
            op: DoorOp::Open,
            position_m: point("shop_in"),
            spatial_seq: a.spatial_seq,
        },
    ]);
    let opened = said.iter().find_map(|message| match message {
        EngineMessage::CommandResult {
            request_id,
            success,
            message,
            ..
        } if request_id == "door" => Some((*success, message.clone())),
        _ => None,
    });
    assert!(matches!(opened, Some((true, _))), "{opened:?}");

    // Back off the stage, and on at sixty times to a game minute before the
    // Waning bell, when she is stood in the loft.
    a.spatial_seq += 1;
    let mut settings = sixty_times(&mut a, 0);
    settings.push(EngineCommand::SpatialUpdate {
        spatial_seq: a.spatial_seq,
        updates: vec![SpatialActorUpdate::new(
            ActorId::from_raw(PLAYER),
            FAR_CORNER,
            None,
        )],
    });
    a.step(settings);
    let near = Office::Waning.start_fraction() - 1.0 / 1440.0;
    a.step_until(
        400,
        "a game minute before the Waning",
        |city, _| {
            fed(city, &assistant);
            Vec::new()
        },
        |city, _| city.engine.world().current_time.expect("a clock").fraction >= near,
    );
    fed(&mut a, &assistant);
    let body = &mut a
        .engine
        .world_mut()
        .characters
        .get_mut(&assistant)
        .expect("in the shipped cast")
        .state;
    body.position_m = point("the pledge loft");
    body.movement = None;
    a.step(vec![EngineCommand::CycleTimeScale]);
    a.step_until(600, "the assistant in the service doorway", none, |city, _| {
        service.in_doorway(city.position_of(ASSISTANT))
    });

    let mut twins = Twins::split(a);
    twins.steps(400, none);
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert_eq!(world.current_time.expect("a clock").office, Office::Waning);
        assert!(
            city.position_of(ASSISTANT).distance(point("the comparison room")) <= 0.05,
            "she walks on into the comparison room"
        );
        assert_eq!(
            world.door_states.get("tallage_shop_door"),
            Some(&DoorState::Open),
            "the street door is as the player left it"
        );
    }
}

/// Lockstep for the stand-in demonstration (M8). Asked at the counter's end
/// as the day's first load leaves the ground, the keeper's assistant sets off
/// up the upper way, and the save falls with her on the shop stair. The
/// loaded city and the one that never stopped hold her walk on the same
/// poll, once: its finding is installed once, seeded to her alone, and the
/// player, who stayed behind the counter, has her one account of it under
/// the hoist's matter.
#[test]
fn a_walk_saved_on_the_shop_stair_is_held_once_after_the_restore() {
    let rooms = assets().nav.rooms();
    let point = |id: &str| {
        rooms
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("rooms.json has no node {id}"))
            .at
    };
    let pack: Value = serde_json::from_str(&assets().dev_tallage).expect("the pack is JSON");
    let row = &pack["examinations"][0];
    let assistant = ActorId::from_raw(row["examiner"].as_str().expect("an examiner"));
    assert_eq!(assistant.as_str(), ASSISTANT);
    let found = FactId::from_raw(row["fact"].as_str().expect("a fact"));
    let player = ActorId::from_raw(PLAYER);
    let counter = point("the counter's end");
    let mut a = City::with_dev_tallage(Office::Dayspring, FAR_CORNER);
    a.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    // The round ticks before the commands of a poll, so a walk begun on that
    // tick refuses the ask; stand her back at the counter and ask again.
    let mut listed = None;
    a.step_until(
        20,
        "the walk asked for",
        |city, _| {
            fed(city, &assistant);
            let body = city
                .engine
                .world_mut()
                .characters
                .get_mut(&assistant)
                .expect("in the shipped cast");
            body.state.position_m = counter;
            body.state.movement = None;
            city.spatial_seq += 1;
            vec![
                EngineCommand::SpatialUpdate {
                    spatial_seq: city.spatial_seq,
                    updates: vec![SpatialActorUpdate::new(
                        player.clone(),
                        counter + Vec3::new(-1.2, 0.0, 0.0),
                        None,
                    )],
                },
                EngineCommand::PlayerExamine {
                    request_id: "walk".to_string(),
                    examiner: assistant.clone(),
                },
            ]
        },
        |_, said| {
            let asked = said.iter().any(|message| {
                matches!(
                    message,
                    EngineMessage::CommandResult { request_id, success: true, .. }
                        if request_id == "walk"
                )
            });
            if asked {
                listed = said.iter().find_map(|message| match message {
                    EngineMessage::Case { examinations, .. } => examinations.first().cloned(),
                    _ => None,
                });
            }
            asked
        },
    );
    // Taken up, and waiting for the load to leave the ground: not under way.
    let listed = listed.expect("the record was sent with the answer");
    assert_eq!(
        listed.doing,
        "waiting to walk the upper way to the comparison room and back"
    );
    assert!(
        matches!(listed.state, cathedral_sim::CaseExaminationState::Waiting { .. }),
        "{listed:?}"
    );
    let set_off = format!("[things] {assistant}'s walk set off at ");
    a.step_until(
        30,
        "the walk set off",
        none,
        |_, said| {
            said.iter().any(|message| {
                matches!(message, EngineMessage::Diagnostic(line) if line.starts_with(&set_off))
            })
        },
    );
    a.step_until(400, "the assistant on the shop stair", none, |city, _| {
        let p = city.position_of(ASSISTANT);
        (p.x - point("shop_stair_mid").x).abs() < 0.3 && (1.5..4.0).contains(&p.y)
    });
    assert!(matches!(
        a.engine.world().things.examinations[0].run,
        things::Run::Walk { passed: Some(0) }
    ));

    let held = format!("[things] {assistant}'s walk was held at ");
    let held_lines = |said: &[EngineMessage]| {
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::Diagnostic(line) if line.starts_with(&held))
            })
            .count()
    };
    let mut twins = Twins::split(a);
    // Her walk is some 36 m at 2.1 m/s: about 340 polls.
    let mut said = twins.steps(500, none);
    assert_eq!(held_lines(&said), 1, "held once");
    let ended = |city: &City| city.engine.world().things.examinations[0].end.clone();
    assert!(matches!(ended(&twins.a), Some(End::Held(_))), "{:?}", ended(&twins.a));
    assert_eq!(ended(&twins.a), ended(&twins.c), "at the same time");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert!(city.position_of(ASSISTANT).distance(counter) <= 1.0, "back at the counter");
        let fact = world
            .knowledge
            .fact_by_id(&found)
            .expect("the finding is installed");
        assert_eq!(fact.seeded, BTreeSet::from([assistant.clone()]));
        let accounts = &world.knowledge.player_learned[&found].accounts;
        assert_eq!(accounts.len(), 1);
        assert_eq!(
            (&accounts[0].speaker, accounts[0].origin.as_ref()),
            (&assistant, Some(&assistant))
        );
    }
    let examinations = said
        .iter()
        .rev()
        .find_map(|message| match message {
            EngineMessage::Case { examinations, .. } => Some(examinations),
            _ => None,
        })
        .expect("the record was sent");
    assert_eq!(
        examinations[0].doing,
        "walking the upper way to the comparison room and back"
    );
    assert!(matches!(
        examinations[0].state,
        cathedral_sim::CaseExaminationState::Held { .. }
    ));

    said.extend(twins.steps(200, none));
    assert_eq!(held_lines(&said), 1, "and never again");
    for city in [&twins.a, &twins.c] {
        let accounts = &city.engine.world().knowledge.player_learned[&found].accounts;
        assert_eq!(accounts.len(), 1);
    }
}

// ------------------------------------------------------------------ things

/// Before the hall's chest, nearer to it than to the desk.
const AT_THE_CHEST: Vec3 = Vec3::new(176.6, 4.06, -456.3);

/// The dev rooms pack lays its things in the hall's furniture once, at the
/// city's creation, with the keeper's chest and desk hers and her desk key in
/// her hand. A restore reads them from the save: they are there in a run that
/// configures no pack, and not laid a second time in a run that configures
/// the same one.
#[test]
fn a_dev_rooms_restore_installs_nothing_a_second_time() {
    let (keeper, _) = hall_post();
    let mut a = City::with_dev_rooms(Office::Dayspring, FAR_CORNER);
    a.step(Vec::new());
    let world = a.engine.world();
    let mut lying: Vec<(&str, &str)> = world
        .things
        .placed
        .iter()
        .map(|(id, within)| (world.items[id].kind.as_str(), within.as_str()))
        .collect();
    lying.sort();
    assert_eq!(
        lying,
        [
            ("deed", "dev_chest"),
            ("letter", "dev_shelf"),
            ("sealed_packet", "dev_shelf")
        ]
    );
    let read: Vec<&str> = world
        .things
        .texts
        .keys()
        .map(|id| world.items[id].kind.as_str())
        .collect();
    assert_eq!(read, ["letter"]);
    let owned: Vec<(&str, &ActorId)> = world
        .things
        .owners
        .iter()
        .map(|(piece, owned)| (piece.as_str(), &owned.owner))
        .collect();
    assert_eq!(owned, [("dev_chest", &keeper), ("dev_desk", &keeper)]);
    assert!(
        world.characters[&keeper].holds().iter().any(|id| {
            world.items[id].metadata.get("pattern").map(String::as_str) == Some("desk")
        }),
        "the keeper carries the desk key"
    );

    let bytes = a.capture();
    for restoring in [config(Office::Dayspring), config_with_dev_rooms(Office::Dayspring)] {
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::restore_under(checkpoint, a.spatial_seq, restoring).expect("restores");
        let (saved, restored) = (a.engine.world(), c.engine.world());
        assert_eq!(restored.things, saved.things);
        assert_eq!(restored.items, saved.items);
        assert_same_world(&a, &c);
    }
}

/// Acceptance 3's lockstep. The keeper is at her post in the hall; the player
/// asks her leave to search her chest and takes the deed out of it, and the
/// save falls inside the hour her leave lasts. The loaded city and the one
/// that never stopped agree at every poll, and both refuse the chest, saying
/// the leave has run out, on the same poll.
#[test]
fn a_shelved_item_and_a_grant_restore_exactly() {
    let (keeper, post) = hall_post();
    let player = ActorId::from_raw(PLAYER);
    let mut a = City::with_dev_rooms(Office::Dayspring, FAR_CORNER);
    fed(&mut a, &keeper);
    let body = a
        .engine
        .world_mut()
        .characters
        .get_mut(&keeper)
        .expect("in the shipped cast");
    body.state.position_m = post;
    body.state.movement = None;
    let hand = |city: &mut City, request_id: &str, op: FurnitureOp| {
        city.spatial_seq += 1;
        let command = EngineCommand::PlayerFurniture {
            request_id: request_id.to_string(),
            furniture: "dev_chest".to_string(),
            op,
            position_m: AT_THE_CHEST,
            spatial_seq: city.spatial_seq,
        };
        let said = city.step(vec![command]);
        assert!(
            said.iter().any(|message| matches!(
                message,
                EngineMessage::CommandResult { request_id: id, success: true, .. }
                    if id == request_id
            )),
            "{request_id} was refused: {said:?}"
        );
    };
    hand(&mut a, "leave", FurnitureOp::AskLeave);
    let deed = a
        .engine
        .world()
        .things
        .placed
        .iter()
        .find(|(_, within)| *within == "dev_chest")
        .map(|(id, _)| id.clone())
        .expect("the pack lays the deed in the chest");
    hand(&mut a, "take", FurnitureOp::Take(deed.clone()));

    let mut twins = Twins::split(a);
    let ran_out = "your leave to search the chest ran out at 08:00 on day 0";
    let mut refused_at: Option<usize> = None;
    let mut told_at: Option<usize> = None;
    // An hour at sixty times is 50 polls.
    for poll in 0..120 {
        let commands = sixty_times(&mut twins.a, poll);
        let said = twins.step(commands);
        let refused = [&twins.a, &twins.c].map(|city| {
            things::may_open(city.engine.world(), &player, "dev_chest")
                .err()
                .map(|refusal| refusal.message)
        });
        assert_eq!(refused[0], refused[1], "poll {poll}: the twins disagree");
        if refused[0].is_some() && refused_at.is_none() {
            assert_eq!(refused[0].as_deref(), Some(ran_out));
            refused_at = Some(poll);
        }
        let told = said.iter().any(|message| {
            matches!(
                message,
                EngineMessage::Things { here: Some(here), .. }
                    if here.id == "dev_chest" && here.contents == Err(ran_out.to_string())
            )
        });
        if told {
            assert_eq!(told_at, None, "told once");
            told_at = Some(poll);
        }
    }
    assert!(refused_at.is_some(), "the leave ran out within the hour");
    assert_eq!(told_at, refused_at, "the host is told on the poll it runs out");
    twins.assert_same_city();
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert!(world.characters[&player].holds().contains(&deed));
        assert!(!world.things.placed.contains_key(&deed));
        assert_eq!(world.things.grants.len(), 1, "the leave is kept, run out");
    }
}

/// A city with the dev rooms pack, opened by `config` in the Waning, at sixty
/// times under a clear sky, the hall's keeper fed at every poll so that no
/// need of hers outranks her errand, and stood back on her post ten game
/// minutes before Lamplight with the errand still pending. Returns the city,
/// the keeper and the packet.
fn the_keeper_before_lamplight(config: EngineConfig) -> (City, ActorId, ItemId) {
    let (keeper, post) = hall_post();
    let mut a = City::build(config, &assets().seed, FAR_CORNER);
    let packet = a
        .engine
        .world()
        .things
        .errands
        .iter()
        .find(|errand| errand.actor == keeper)
        .expect("the pack sets the keeper an errand")
        .item
        .clone();
    fed(&mut a, &keeper);
    let mut settings = sixty_times(&mut a, 0);
    settings.push(EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    });
    a.step(settings);
    let near = Office::Lamplight.start_fraction() - 10.0 / 1440.0;
    a.step_until(
        400,
        "ten game minutes before Lamplight",
        |city, _| {
            fed(city, &keeper);
            Vec::new()
        },
        |city, _| {
            let time = city.engine.world().current_time.expect("a clock");
            time.fraction >= near
        },
    );
    fed(&mut a, &keeper);
    let body = a
        .engine
        .world_mut()
        .characters
        .get_mut(&keeper)
        .expect("in the shipped cast");
    body.state.position_m = post;
    body.state.movement = None;
    let world = a.engine.world();
    let time = world.current_time.expect("a clock");
    assert_eq!(time.office, Office::Waning);
    assert!(
        world.things.errands[0].due > time.game_days(),
        "the errand is pending"
    );
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("dev_shelf")
    );
    (a, keeper, packet)
}

/// The command that takes the clock from sixty times back to one at the
/// Lamplight bell, sent once: `slowed` is whether it has been.
fn slow_at_lamplight(city: &City, slowed: &mut bool) -> Vec<EngineCommand> {
    let time = city.engine.world().current_time.expect("a clock");
    if time.office == Office::Lamplight && !*slowed {
        *slowed = true;
        vec![EngineCommand::CycleTimeScale]
    } else {
        Vec::new()
    }
}

/// Step the twins until neither has an errand left, slowing the clock at the
/// Lamplight bell unless it already was, and handing each to `at_due` on the
/// poll the first errand falls due. Returns what they said.
fn run_the_errand(
    twins: &mut Twins,
    mut slowed: bool,
    at_due: impl Fn(&City),
) -> Vec<EngineMessage> {
    let due = twins.a.engine.world().things.errands[0].due;
    let mut fell_due = false;
    let mut said = Vec::new();
    for _ in 0..2_000 {
        let commands = slow_at_lamplight(&twins.a, &mut slowed);
        said.extend(twins.step(commands));
        let now = twins.a.engine.world().current_time.expect("a clock").game_days();
        if !fell_due && now >= due {
            fell_due = true;
            at_due(&twins.a);
            at_due(&twins.c);
        }
        if [&twins.a, &twins.c]
            .iter()
            .all(|city| city.engine.world().things.errands.is_empty())
        {
            twins.assert_same_city();
            return said;
        }
    }
    panic!("the errand was not done within 2000 polls");
}

/// In both twins the packet, under the one id the pack laid it with, lies in
/// the piece `into` and nowhere else, and no second packet exists. The host
/// was told of `takes` takes and of one put.
fn assert_moved_once(
    twins: &Twins,
    packet: &ItemId,
    said: &[EngineMessage],
    takes: usize,
    into: &str,
) {
    let told = |kind: &str| {
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::WorldEvent { kind: event, .. } if event == kind)
            })
            .count()
    };
    assert_eq!((told("take_thing"), told("put_thing")), (takes, 1));
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert_eq!(world.things.placed.get(packet).map(String::as_str), Some(into));
        let packets: Vec<&ItemId> = world
            .items
            .iter()
            .filter(|(_, item)| item.kind.as_str() == "sealed_packet")
            .map(|(id, _)| id)
            .collect();
        assert_eq!(packets, [packet], "the packet is never duplicated");
    }
}

/// Acceptance 6. The save falls in the Waning with the keeper's errand
/// pending. At the Lamplight bell the loaded city and the one that never
/// stopped carry the packet from the shelf to the desk on the same polls,
/// once.
#[test]
fn the_lamplight_errand_moves_the_packet_once_across_a_restore() {
    let (a, _, packet) = the_keeper_before_lamplight(config_with_dev_rooms(Office::Waning));
    let mut twins = Twins::split(a);
    let said = run_the_errand(&mut twins, false, |_| {});
    assert_moved_once(&twins, &packet, &said, 1, "dev_desk");
}

/// The save falls while the keeper carries the packet, taken and not yet put
/// away. Both cities put it in the desk once, and neither takes it again.
#[test]
fn a_restore_mid_carry_finishes_once() {
    let (mut a, keeper, packet) =
        the_keeper_before_lamplight(config_with_dev_rooms(Office::Waning));
    let mut slowed = false;
    a.step_until(
        1_000,
        "the keeper carrying the packet",
        |city, _| slow_at_lamplight(city, &mut slowed),
        |city, _| city.engine.world().characters[&keeper].holds().contains(&packet),
    );
    let mut twins = Twins::split(a);
    let said = run_the_errand(&mut twins, true, |_| {});
    assert_moved_once(&twins, &packet, &said, 0, "dev_desk");
}

/// Acceptance 4 from where the keeper's own round leaves her, with nobody
/// stood anywhere: the dev rooms city from Dayspring, the keeper walked up to
/// the hall by her posted legs, and the day run on at sixty times to the
/// Lamplight bell. She is fed until then only because at sixty times a walk
/// to a stall costs game hours where at one it costs minutes. The pack posts
/// her Waning leg to the hall too, so the bell finds her there, and at one
/// time, unfed, the packet is in the desk within minutes of it: nearly the
/// whole office is left for a need or a talk to take.
#[test]
fn the_keepers_own_round_has_her_at_the_shelf_when_lamplight_rings() {
    let (keeper, post) = hall_post();
    let rooms = assets().nav.rooms();
    let mut a = City::with_dev_rooms(Office::Dayspring, FAR_CORNER);
    let (packet, rung) = a
        .engine
        .world()
        .things
        .errands
        .iter()
        .find(|errand| errand.actor == keeper)
        .map(|errand| (errand.item.clone(), errand.due))
        .expect("the pack sets the keeper an errand");
    fed(&mut a, &keeper);
    a.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    a.step_until(3_000, "the keeper at her post", none, |city, _| {
        city.position_of(keeper.as_str()).distance(post) <= 0.05
    });
    a.step_until(
        1_000,
        "the Lamplight bell",
        |city, poll| {
            fed(city, &keeper);
            sixty_times(city, poll)
        },
        |city, _| {
            let time = city.engine.world().current_time.expect("a clock");
            time.office == Office::Lamplight
        },
    );
    let at_the_bell = a.position_of(keeper.as_str());
    assert_eq!(
        rooms.space_of(at_the_bell),
        rooms.space_of(post),
        "the bell finds her in the hall, not at {at_the_bell:?}"
    );

    a.step(vec![EngineCommand::CycleTimeScale]);
    a.step_until(400, "the errand done", none, |city, _| {
        city.engine.world().things.errands.is_empty()
    });
    let world = a.engine.world();
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("dev_desk")
    );
    let done = world.current_time.expect("a clock").game_days();
    assert!(
        done - rung < Office::Lamplight.span_days() / 10.0,
        "done {} game minutes into Lamplight",
        (done - rung) * 1440.0
    );
}

/// The dev rooms pack's one comparison: who makes it, where they are posted,
/// and the fact it finds.
fn dev_comparison() -> (ActorId, Vec3, FactId) {
    let pack: Value = serde_json::from_str(&assets().dev_rooms).expect("the pack is JSON");
    let row = &pack["examinations"][0];
    let examiner = ActorId::from_raw(row["examiner"].as_str().expect("an examiner"));
    let post = dev_posts()
        .into_iter()
        .find(|post| post.who == examiner)
        .expect("the examiner is posted")
        .at;
    (examiner, post, FactId::from_raw(row["fact"].as_str().expect("a fact")))
}

/// Acceptance 5's lockstep. The examiner stands at their post in the yard,
/// the player at their shoulder holding the letter off the hall's shelf and
/// the deed out of its chest, and the save falls while the comparison is under
/// way. The loaded city and the one that never stopped hold it on the same
/// poll, once: its finding is installed once, seeded to the examiner alone,
/// and the player's notes carry the examiner's one account of it, under the
/// hall's papers, as somebody who saw it.
#[test]
fn an_examination_under_way_completes_once_after_the_restore() {
    let (examiner, post, found) = dev_comparison();
    let player = ActorId::from_raw(PLAYER);
    let mut a = City::with_dev_rooms(Office::Dayspring, FAR_CORNER);
    let mut settings = sixty_times(&mut a, 0);
    settings.push(EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    });
    a.step(settings);
    let world = a.engine.world_mut();
    let papers: Vec<ItemId> = world
        .things
        .placed
        .keys()
        .filter(|id| matches!(world.items[*id].kind.as_str(), "letter" | "deed"))
        .cloned()
        .collect();
    assert_eq!(papers.len(), 2, "the pack lays a letter and a deed");
    for paper in &papers {
        world.take_out(&player, paper).expect("into the player's hands");
    }
    world.touch_public_state();
    // The round ticks before the commands of a poll, so a walk begun on that
    // tick refuses the ask; stand the examiner back and ask again.
    a.step_until(
        20,
        "the comparison begun",
        |city, _| {
            fed(city, &examiner);
            let body = city
                .engine
                .world_mut()
                .characters
                .get_mut(&examiner)
                .expect("in the shipped cast");
            body.state.position_m = post;
            body.state.movement = None;
            city.spatial_seq += 1;
            vec![
                EngineCommand::SpatialUpdate {
                    spatial_seq: city.spatial_seq,
                    updates: vec![SpatialActorUpdate::new(
                        player.clone(),
                        post + Vec3::new(1.2, 0.0, 0.0),
                        None,
                    )],
                },
                EngineCommand::PlayerExamine {
                    request_id: "examine".to_string(),
                    examiner: examiner.clone(),
                },
            ]
        },
        |_, said| {
            said.iter().any(|message| {
                matches!(
                    message,
                    EngineMessage::CommandResult { request_id, success: true, .. }
                        if request_id == "examine"
                )
            })
        },
    );
    a.step(Vec::new());
    a.step(Vec::new());
    assert_eq!(
        a.engine.world().things.examinations[0].end,
        None,
        "under way at the save"
    );

    let held = format!("[things] {examiner}'s comparison was held at ");
    let held_lines = |said: &[EngineMessage]| {
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::Diagnostic(line) if line.starts_with(&held))
            })
            .count()
    };
    let mut twins = Twins::split(a);
    // Twenty game minutes are seventeen polls at sixty times.
    let mut said = twins.steps(60, none);
    assert_eq!(held_lines(&said), 1, "held once");
    for city in [&twins.a, &twins.c] {
        let world = city.engine.world();
        assert!(matches!(
            world.things.examinations[0].end,
            Some(End::Held(_))
        ));
        let fact = world
            .knowledge
            .fact_by_id(&found)
            .expect("the finding is installed");
        assert_eq!(fact.seeded, BTreeSet::from([examiner.clone()]));
        let accounts = &world.knowledge.player_learned[&found].accounts;
        assert_eq!(accounts.len(), 1);
        assert_eq!(
            (&accounts[0].speaker, accounts[0].origin.as_ref()),
            (&examiner, Some(&examiner))
        );
    }
    let (inquiries, examinations) = said
        .iter()
        .rev()
        .find_map(|message| match message {
            EngineMessage::Case {
                inquiries,
                examinations,
                ..
            } => Some((inquiries, examinations)),
            _ => None,
        })
        .expect("the record was sent");
    assert!(matches!(
        examinations[0].state,
        cathedral_sim::CaseExaminationState::Held { .. }
    ));
    let papers = inquiries
        .iter()
        .find(|inquiry| inquiry.id == "dev_hall_papers")
        .expect("the hall's papers are on the record");
    let account = papers
        .accounts
        .iter()
        .find(|account| account.fact == found)
        .expect("the finding is an account of the hall's papers");
    assert_eq!(
        (&account.speaker, account.register.as_str(), account.lodged),
        (&examiner, "saw it themselves", false),
        "the examiner's own, ready to lodge"
    );

    said.extend(twins.steps(200, none));
    assert_eq!(held_lines(&said), 1, "and never again");
    for city in [&twins.a, &twins.c] {
        let accounts = &city.engine.world().knowledge.player_learned[&found].accounts;
        assert_eq!(accounts.len(), 1);
    }
}

// ------------------------------------------------------------ conservation

#[test]
fn a_reflection_out_at_the_save_happens_once_and_nobody_reflects_twice() {
    let mut a = City::new(Office::Lamplight, FAR_CORNER);
    a.step_until(400, "a reflection out", sixty_times, |city, _| {
        city.engine.night().in_flight_subject().is_some()
    });
    let subject = a.engine.night().in_flight_subject().expect("checked");
    let bytes = a.capture();
    let mut c = City::restored(&bytes, a.spatial_seq).expect("restores");
    assert_eq!(c.engine.night().in_flight_subject(), None);
    assert!(c.engine.night().owed() > 0, "back in the queue");

    // The reflection that was out lands later in C than in A — it waits its
    // turn again — so this compares who reflected, not when.
    let (mut from_a, mut from_c) = (Vec::new(), Vec::new());
    for _ in 0..240 {
        from_a.extend(reflections(&a.step(Vec::new())));
        from_c.extend(reflections(&c.step(Vec::new())));
    }
    let once = |reflected: &[ActorId]| {
        let unique: BTreeSet<&ActorId> = reflected.iter().collect();
        assert_eq!(unique.len(), reflected.len(), "somebody reflected twice: {reflected:?}");
        unique.into_iter().cloned().collect::<BTreeSet<ActorId>>()
    };
    let (in_a, in_c) = (once(&from_a), once(&from_c));
    assert_eq!(in_a, in_c, "the same people reflected");
    assert!(
        in_c.iter().any(|actor| actor.as_str() == subject || actor.as_str() == format!("ward:{subject}")),
        "{subject}'s reflection happened in the restored city"
    );
    assert_eq!(a.engine.night().totals().0, c.engine.night().totals().0);
}

// ------------------------------------------------------------------ refusals

#[test]
fn a_save_of_another_version_or_city_or_with_a_body_nowhere_is_refused() {
    let mut a = City::beside_ilse();
    for _ in 0..10 {
        let commands = follow(&mut a, 0);
        a.step(commands);
    }
    let before = a.capture();
    let encoded: Value = serde_json::from_slice(&before).expect("json");

    let mut version = encoded.clone();
    version["version"] = Value::from(999);
    let refused = City::from_checkpoint(serde_json::from_value(version).expect("decodes"), 0);
    assert!(matches!(refused, Err(RestoreError::Version { found: 999 })));

    let mut geometry = encoded.clone();
    let saved = geometry["geometry"].as_u64().expect("a fingerprint");
    geometry["geometry"] = Value::from(saved ^ 1);
    let refused = City::from_checkpoint(serde_json::from_value(geometry).expect("decodes"), 0);
    assert_eq!(
        refused.err().expect("refused").to_string(),
        "the city has been rebuilt since this save was made"
    );

    // A slot of another format is refused on its header alone.
    let dir = std::env::temp_dir().join(format!("cathedral-old-save-{}", std::process::id()));
    let mut checkpoint = a.engine.checkpoint(a.now);
    checkpoint.version = 1;
    let host = HostSave::default();
    save::write_slot(&dir, "old", &SaveGame { checkpoint, host }).expect("writes");
    let refused = save::read_slot(&dir, "old").err();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        refused,
        Some(format!(
            "slot old is from another build of the game (save format 1; this one reads \
             {CHECKPOINT_VERSION})"
        ))
    );

    // A NaN cannot even be written as JSON (it becomes `null`, which no
    // position decodes from), and a checkpoint that carries one in memory is
    // refused by the restore itself.
    let player = ActorId::from_raw(PLAYER);
    let standing = a.position_of(PLAYER);
    a.engine
        .world_mut()
        .characters
        .get_mut(&player)
        .expect("the player")
        .state
        .position_m = Vec3::new(f64::NAN, standing.y, standing.z);
    let nowhere = a.engine.checkpoint(a.now);
    a.engine
        .world_mut()
        .characters
        .get_mut(&player)
        .expect("the player")
        .state
        .position_m = standing;
    let bytes = serde_json::to_vec(&nowhere).expect("encodes, as null");
    assert!(serde_json::from_slice::<Checkpoint>(&bytes).is_err());
    assert!(matches!(
        City::from_checkpoint(nowhere, 0),
        Err(RestoreError::Invalid(_))
    ));

    // A walk that does not fit its method, one taught a single stop, one past
    // its last stop or one run by a comparing method, is refused by the
    // restore rather than walked, each for its own reason.
    let walk = |stops: usize| things::How::Walk {
        what: "the way and back".into(),
        stops: vec![standing; stops],
    };
    let compare = things::How::Compare {
        kinds: ["letter", "deed"].map(|kind| cathedral_sim::ItemKind::new(kind).expect("a kind")),
        minutes: 20.0,
    };
    for (how, passed, why) in [
        (walk(1), None, "a walk taught to player has fewer than two stops"),
        (walk(2), Some(2), "a walk by player has passed more stops than it has"),
        (compare, None, "an examination by player runs by another kind of method"),
    ] {
        let world = a.engine.world_mut();
        world.things.methods.push(things::Method {
            examiner: player.clone(),
            how,
            fact: FactId::from_raw("test.walked"),
            said: "walked".into(),
        });
        world.things.examinations.push(things::Examination {
            examiner: player.clone(),
            method: world.things.methods.len() - 1,
            run: things::Run::Walk { passed },
            end: None,
        });
        let damaged = a.engine.checkpoint(a.now);
        let world = a.engine.world_mut();
        world.things.methods.pop();
        world.things.examinations.pop();
        assert_eq!(
            City::from_checkpoint(damaged, 0).err(),
            Some(RestoreError::Invalid(why.to_string()))
        );
    }

    // The running engine never noticed.
    assert_eq!(a.capture(), before);
    let commands = follow(&mut a, 0);
    a.step(commands);
}

// ------------------------------------------------------------------ cost

/// `cargo test -p cathedral-backends --test checkpoints -- --ignored --nocapture`
#[test]
#[ignore = "measurement: a 2,000-resident city"]
fn a_crowded_city_checkpoint_costs() {
    let assets = assets();
    let points = cathedral_sim::spread_over_walkable(&assets.nav, 2_000);
    let sheets = cathedral_sim::extra_ambient_sheets(&assets.nav, &points, 0);
    let seed = assets
        .seed
        .clone()
        .with_extra_ambient(sheets)
        .expect("the generated crowd is valid");
    let cognition = SharedCognition::default();
    let engine = Engine::new(
        config(Office::Dayspring),
        &seed,
        assets.areas.clone(),
        assets.catalog.clone(),
        prompts(),
        Box::new(cognition.clone()),
        Box::new(NullTranscription),
        Box::new(NullTts),
        Box::new(NullSight),
        capabilities(),
        (FAR_CORNER, 0.0),
        0,
        0.0,
    )
    .expect("the crowded seed has a player");
    let mut a = City {
        engine,
        cognition,
        now: 0.0,
        spatial_seq: 0,
        step_seconds: STEP,
    };
    a.step_until(200, "a minute of the crowd", sixty_times, |city, _| {
        city.now >= 5.0
    });
    for round in 0..3 {
        let started = Instant::now();
        let checkpoint = a.engine.checkpoint(a.now);
        let captured = started.elapsed();
        let started = Instant::now();
        let bytes = serde_json::to_vec(&checkpoint).expect("encodes");
        let encoded = started.elapsed();
        let started = Instant::now();
        let decoded: Checkpoint = serde_json::from_slice(&bytes).expect("decodes");
        let c = City::from_checkpoint(decoded, 0).expect("restores");
        let restored = started.elapsed();
        if round == 0 {
            assert!(masked(&a) == masked(&c), "the crowded city round-trips");
            assert_same_world(&a, &c);
        }
        eprintln!(
            "[checkpoint] +2,000 residents, run {round}: {} characters, capture {:.1} ms, \
             encode {:.1} ms, decode+restore {:.1} ms, {} bytes",
            c.engine.world().characters.len(),
            captured.as_secs_f64() * 1e3,
            encoded.as_secs_f64() * 1e3,
            restored.as_secs_f64() * 1e3,
            bytes.len()
        );
    }
}
