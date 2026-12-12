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
    collections::BTreeSet,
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
    Office, PromptEnv, RequestId, RestoreError, ShelterMap, SoundCatalog, SpatialActorUpdate,
    StageConfig, TtsBackendKind, Vec3, WeatherConfig, WeatherKind, WeatherMode, WorldClock,
    WorldSeed,
    agreements::AgreementState, custody::Confinement, inquiry::Lodged, knowledge, off_plane,
    orders::{Order, OrderState}, rooms::{DoorOp, DoorState, ROOMS_JSON},
    things::{self, End, FurnitureOp},
};
use serde_json::Value;

/// One poll: the movement tick, so every poll steps the city.
const STEP: f64 = 0.05;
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
        })
    }

    fn step(&mut self, commands: Vec<EngineCommand>) -> Vec<EngineMessage> {
        self.now += STEP;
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
        self.spatial_seq += 1;
        EngineCommand::SpatialUpdate {
            spatial_seq: self.spatial_seq,
            updates: vec![SpatialActorUpdate::new(
                ActorId::from_raw(PLAYER),
                self.position_of(actor) + Vec3::new(1.2, 0.0, 0.0),
                None,
            )],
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
        let c = City::restored(&bytes, a.spatial_seq).expect("the capture restores");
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

/// The dev rooms city in the Waning at sixty times under a clear sky, the
/// hall's keeper fed at every poll so that no need of hers outranks her
/// errand, and stood back on her post ten game minutes before Lamplight with
/// the errand still pending. Returns the city, the keeper and the packet.
fn the_keeper_before_lamplight() -> (City, ActorId, ItemId) {
    let (keeper, post) = hall_post();
    let mut a = City::with_dev_rooms(Office::Waning, FAR_CORNER);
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
/// Lamplight bell unless it already was. Returns what they said.
fn run_the_errand(twins: &mut Twins, mut slowed: bool) -> Vec<EngineMessage> {
    let mut said = Vec::new();
    for _ in 0..2_000 {
        let commands = slow_at_lamplight(&twins.a, &mut slowed);
        said.extend(twins.step(commands));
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
/// the desk and nowhere else, and no second packet exists. The host was told
/// of `takes` takes and of one put.
fn assert_moved_once(twins: &Twins, packet: &ItemId, said: &[EngineMessage], takes: usize) {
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
        assert_eq!(
            world.things.placed.get(packet).map(String::as_str),
            Some("dev_desk")
        );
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
    let (a, _, packet) = the_keeper_before_lamplight();
    let mut twins = Twins::split(a);
    let said = run_the_errand(&mut twins, false);
    assert_moved_once(&twins, &packet, &said, 1);
}

/// The save falls while the keeper carries the packet, taken and not yet put
/// away. Both cities put it in the desk once, and neither takes it again.
#[test]
fn a_restore_mid_carry_finishes_once() {
    let (mut a, keeper, packet) = the_keeper_before_lamplight();
    let mut slowed = false;
    a.step_until(
        1_000,
        "the keeper carrying the packet",
        |city, _| slow_at_lamplight(city, &mut slowed),
        |city, _| city.engine.world().characters[&keeper].holds().contains(&packet),
    );
    let mut twins = Twins::split(a);
    let said = run_the_errand(&mut twins, true);
    assert_moved_once(&twins, &packet, &said, 0);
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
