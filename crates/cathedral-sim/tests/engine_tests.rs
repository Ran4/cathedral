//! The engine pump (`test_protocol_server.py` ENGINE rows 5, 9, 10, 13-15, 20
//! and `test_sounds.py::ServerSoundTests` 45-49).
//!
//! Python drove these through a whole stdio server with a monkeypatched clock;
//! here the clock is a field and the backends are probes, so every assertion is
//! about the engine itself. The rows this file does *not* carry:
//!
//! * 58-68 (floor arbitration) live in `floor_tests.rs` — the floor is pure.
//! * 69-70 (a transcribed say prioritizes the nearest LLM hearer) belong to
//!   `_resolve_transcription`, which is the speech router's, and land with P6.
//!   The *same* nudge through a sound is here (48).
//! * 71 (the scripted conversation) is `e2e_fake.rs`.

mod prompt_support;
mod streets;

use std::{cell::RefCell, rc::Rc, sync::Arc};

use cathedral_sim::{
    ActorId, Capabilities, Cognition, CognitionBusy, Completion, Engine, EngineCommand,
    EngineConfig, EngineInitError, EngineMessage, FakeCognition, HEARING_RADIUS_M, ItemId,
    Movement, NavData, NullSight, NullTranscription, Office, Patrol, PublicSnapshot, SpeechError,
    SpeechEventId, SpeechRouter, SttBackendKind, Subsystem, Tts, TtsBackendKind, TtsOutcome,
    TtsRequest, TtsSubmitError, Vec3, WALK_SPEED_MPS, WALK_Y, WeatherKind, WorldClock, WorldSeed,
    apply_action, ids::RequestId, speech_reading_seconds, things::Sighting,
};
use prompt_support::{areas, catalog, prompt_env};
use serde_json::json;
use streets::streets;

// ---------------------------------------------------------------- test doubles

/// [`FakeCognition`] behind a handle, because the engine owns its `Box<dyn
/// Cognition>` and the test still has to drain the staged completions and hand
/// them back as `EngineCommand::LlmCompletion` — exactly what the host does.
#[derive(Clone, Default)]
struct SharedCognition(Rc<RefCell<FakeCognition>>);

impl SharedCognition {
    fn drain(&self) -> Vec<Completion> {
        self.0.borrow_mut().drain_completions()
    }
}

impl Cognition for SharedCognition {
    fn request(&mut self, prompt: String) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request(prompt)
    }
}

#[derive(Default)]
struct TtsState {
    available: bool,
    refuse: Option<TtsSubmitError>,
    submitted: Vec<TtsRequest>,
    warmed: Vec<TtsBackendKind>,
}

/// A voice backend that never makes a sound, but remembers everything it was
/// asked to.
#[derive(Clone, Default)]
struct TtsProbe(Rc<RefCell<TtsState>>);

impl TtsProbe {
    fn available() -> Self {
        let probe = Self::default();
        probe.0.borrow_mut().available = true;
        probe
    }

    fn refusing(error: TtsSubmitError) -> Self {
        let probe = Self::available();
        probe.0.borrow_mut().refuse = Some(error);
        probe
    }

    fn submitted(&self) -> Vec<TtsRequest> {
        self.0.borrow().submitted.clone()
    }

    fn warmed(&self) -> Vec<TtsBackendKind> {
        self.0.borrow().warmed.clone()
    }
}

impl Tts for TtsProbe {
    fn available(&self, _kind: TtsBackendKind) -> bool {
        self.0.borrow().available
    }

    fn submit(&mut self, request: TtsRequest) -> Result<(), TtsSubmitError> {
        let mut state = self.0.borrow_mut();
        if let Some(error) = state.refuse {
            return Err(error);
        }
        state.submitted.push(request);
        Ok(())
    }

    fn warm(&mut self, kind: TtsBackendKind) {
        self.0.borrow_mut().warmed.push(kind);
    }
}

// -------------------------------------------------------------------- harness

/// The player's spawn in the Python tests' `hello()` — inside fart range of all
/// three NPCs.
const PLAYER_SPAWN: Vec3 = Vec3::new(0.0, 0.91, 111.0);

struct Harness {
    engine: Engine,
    cognition: SharedCognition,
    now: f64,
}

struct Builder {
    llm: bool,
    fake_mode: bool,
    sounds_enabled: bool,
    tts_selected: TtsBackendKind,
    tts: TtsProbe,
    turn_delay_seconds: f64,
    nav: bool,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            // The sound/command tests run with `llm_available=False` so the turn
            // stream never starts and nothing but the test moves the world.
            llm: false,
            fake_mode: false,
            sounds_enabled: true,
            tts_selected: TtsBackendKind::Off,
            tts: TtsProbe::default(),
            turn_delay_seconds: 0.0,
            nav: false,
        }
    }
}

impl Builder {
    fn llm(mut self) -> Self {
        self.llm = true;
        self
    }

    fn fake(mut self) -> Self {
        self.fake_mode = true;
        self
    }

    fn voices(mut self, selected: TtsBackendKind, tts: TtsProbe) -> Self {
        self.tts_selected = selected;
        self.tts = tts;
        self
    }

    fn silent_world(mut self) -> Self {
        self.sounds_enabled = false;
        self
    }

    /// The committed nav graph. Without one `tick_movement` returns at once, so
    /// this is also the switch that makes the escort walk run at all.
    fn walkable(mut self) -> Self {
        self.nav = true;
        self
    }

    fn build(self) -> Harness {
        let cognition = SharedCognition::default();
        let capabilities = Capabilities::new(
            self.llm,
            false,
            false,
            self.tts_selected == TtsBackendKind::Cloud,
            self.tts_selected == TtsBackendKind::Local,
            self.tts_selected,
        );
        let engine = Engine::new(
            EngineConfig {
                fake_mode: self.fake_mode,
                sounds_enabled: self.sounds_enabled,
                turn_delay_seconds: self.turn_delay_seconds,
                tts_selected: self.tts_selected,
                nav: self.nav.then(real_nav),
                ..EngineConfig::default()
            },
            &seed(),
            areas(),
            catalog(),
            prompt_env(),
            Box::new(cognition.clone()),
            Box::new(NullTranscription),
            Box::new(self.tts.clone()),
            Box::new(NullSight),
            capabilities,
            (PLAYER_SPAWN, 0.0),
            0,
            0.0,
        )
        .expect("the seeded world has a player");
        Harness {
            engine,
            cognition,
            now: 0.0,
        }
    }
}

impl Harness {
    /// One pump, with whatever the fake provider finished since the last one —
    /// the host's job, done here.
    fn poll(&mut self) -> Vec<EngineMessage> {
        self.send_all(Vec::new())
    }

    fn send(&mut self, command: EngineCommand) -> Vec<EngineMessage> {
        self.send_all(vec![command])
    }

    fn send_all(&mut self, commands: Vec<EngineCommand>) -> Vec<EngineMessage> {
        let mut queued: Vec<EngineCommand> = self
            .cognition
            .drain()
            .into_iter()
            .map(EngineCommand::LlmCompletion)
            .collect();
        queued.extend(commands);
        self.engine.poll(self.now, queued)
    }

    /// Swallow the first poll's `Ready` so the tests can talk about what follows.
    fn ready(&mut self) -> Vec<EngineMessage> {
        let messages = self.poll();
        assert!(matches!(messages[0], EngineMessage::Ready { .. }));
        messages
    }

    fn move_player(&mut self, spatial_seq: i64, facing_yaw: f64) -> Vec<EngineMessage> {
        self.send(EngineCommand::SpatialUpdate {
            spatial_seq,
            updates: vec![cathedral_sim::SpatialActorUpdate::new(
                player(),
                PLAYER_SPAWN,
                Some(facing_yaw),
            )],
        })
    }

    /// Apply an NPC action straight to the world, as the Python tests do.
    fn npc(&mut self, actor: &str, verb: &str, args: serde_json::Value) {
        apply_action(
            self.engine.world_mut(),
            &ActorId::from_raw(actor),
            verb,
            &args,
        )
        .unwrap_or_else(|error| panic!("{actor} {verb}: {error}"));
    }
}

fn seed() -> WorldSeed {
    WorldSeed::from_json_str(&prompt_support::demo_seed()).expect("the demo seed loads")
}

fn player() -> ActorId {
    ActorId::from_raw("player")
}

fn is_town_bell(message: &EngineMessage) -> bool {
    matches!(message, EngineMessage::Sound { sound_id, .. } if sound_id == "town_bell")
}

fn clock_office(messages: &[EngineMessage]) -> Option<Office> {
    messages.iter().find_map(|message| match message {
        EngineMessage::Clock { office, .. } => Some(*office),
        _ => None,
    })
}

/// The offices ring as a *sound for the player alone* — never a percept, never a
/// nudge — and every poll republishes the clock. This is the whole budget
/// argument of `features/implemented/movement/01_the_clock.md` §7 in one test: a bell that
/// costs nothing because no character ever hears it.
#[test]
fn the_offices_ring_for_the_player_only_and_publish_the_clock() {
    // One game day in 60 s, opening at Dayspring (07:00); High Wick (noon) rings
    // 12.5 s in. No cognition, so nothing but the clock moves the world.
    let clock = WorldClock::new(60.0, Office::Dayspring, 0, 0.05);
    let mut engine = Engine::new(
        EngineConfig {
            clock,
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");

    // The opening office is entered, not rung.
    let opening = engine.poll(0.0, Vec::new());
    assert_eq!(clock_office(&opening), Some(Office::Dayspring));
    assert!(!opening.iter().any(is_town_bell));

    // Past noon: High Wick rings once, and its recipient is the player alone.
    let noon = engine.poll(13.0, Vec::new());
    assert_eq!(clock_office(&noon), Some(Office::HighWick));
    let bells: Vec<&EngineMessage> = noon
        .iter()
        .filter(|message| is_town_bell(message))
        .collect();
    assert_eq!(
        bells.len(),
        1,
        "one stroke of High Wick's four is due by 13 s"
    );
    match bells[0] {
        EngineMessage::Sound {
            recipient_ids,
            witness_ids,
            actor_id,
            text_for_player,
            ..
        } => {
            assert_eq!(
                recipient_ids,
                &vec![player()],
                "no NPC is a recipient, so no inbox is touched"
            );
            assert!(witness_ids.is_empty());
            assert!(actor_id.is_none(), "a world sound is never attributed");
            assert!(
                text_for_player.is_none(),
                "the HUD readout carries the hour, not a toast"
            );
        }
        other => panic!("expected a bell, got {other:?}"),
    }

    // The T key speeds time up; the same poll's clock already carries 10×.
    let cycled = engine.poll(13.0, vec![EngineCommand::CycleTimeScale]);
    let scale = cycled.iter().find_map(|message| match message {
        EngineMessage::Clock { scale, .. } => Some(*scale),
        _ => None,
    });
    assert_eq!(scale, Some(10.0));
}

/// The `T` key landing on a poll the 20 Hz round skips
/// (`M1_live_time_and_transactions.md` §1). The round last ticked a frame
/// earlier, at the old rate; it has to resume from where it got to on the
/// calendar, or a Kindling just rung at 10× rings again at 60× (a second
/// restock) and a Watch just rung at 60× is lost at 1× (no settlement).
#[test]
fn a_time_scale_change_between_round_ticks_restocks_and_settles_exactly_once() {
    // One game day an hour, opening at the Watch: the Kindling rings 45 s in
    // at 10×.
    let base = WorldClock::new(3600.0, Office::Watch, 0, 0.05);
    let mut engine = Engine::new(
        EngineConfig {
            clock: base,
            nav: Some(real_nav()),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");
    engine.drain_food_log(); // the seed lays in the morning's stock itself

    // 1× → 10×, then up to a round tick a hair past the Kindling.
    engine.poll(0.0, vec![EngineCommand::CycleTimeScale]);
    let mut now = 0.0;
    while now < 44.0 {
        now += 0.5;
        engine.poll(now, Vec::new());
    }
    engine.poll(45.01, Vec::new());
    // 10× → 60× between round ticks (the next is due at 45.06).
    engine.poll(45.03, vec![EngineCommand::CycleTimeScale]);
    engine.poll(45.1, Vec::new());

    // On at 60× to a round tick a hair before tomorrow's Watch…
    let sixty = base.with_scale(0.0, 10.0).with_scale(45.03, 60.0);
    let watch = sixty
        .offices_crossed(45.1, 200.0)
        .into_iter()
        .find_map(|(at, office)| (office == Office::Watch).then_some(at))
        .expect("tomorrow's Watch rings inside the window");
    now = 45.1;
    while now < watch - 0.6 {
        now += 0.5;
        engine.poll(now, Vec::new());
    }
    engine.poll(watch - 0.01, Vec::new());
    // …and 60× → 1× a hair after it, between round ticks again.
    engine.poll(watch + 0.01, vec![EngineCommand::CycleTimeScale]);
    engine.poll(watch + 0.1, Vec::new());

    let log = engine.drain_food_log();
    let count = |prefix: &str| log.iter().filter(|line| line.starts_with(prefix)).count();
    assert_eq!(
        (
            count("Kindling restock, day 0"),
            count("household_settlement: day 1")
        ),
        (1, 1),
        "(restocks, settlements) across two rate changes: {log:#?}"
    );
}

#[test]
fn weather_override_uses_only_the_hot_channel_and_touches_no_inbox() {
    let mut harness = Builder::default().build();
    let opening = harness.ready();
    assert!(
        opening
            .iter()
            .any(|message| matches!(message, EngineMessage::Weather(_)))
    );
    let revision = harness.engine.world().world_revision;
    let inbox_lengths: Vec<_> = harness
        .engine
        .world()
        .characters
        .iter()
        .map(|(id, actor)| (id.clone(), actor.inbox().len()))
        .collect();

    let messages = harness.send(EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Rain,
        intensity: Some(0.56),
    });
    let rain = messages.iter().rev().find_map(|message| match message {
        EngineMessage::Weather(sample) => Some(*sample),
        _ => None,
    });
    assert_eq!(rain.map(|sample| sample.kind), Some(WeatherKind::Rain));
    assert_eq!(
        harness
            .engine
            .world()
            .current_weather
            .map(|sample| sample.kind),
        Some(WeatherKind::Rain)
    );
    assert_eq!(harness.engine.world().world_revision, revision);
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, EngineMessage::Snapshot(_)))
    );
    for (id, length) in inbox_lengths {
        assert_eq!(
            harness.engine.world().characters[&id].inbox().len(),
            length,
            "{id}"
        );
    }

    // Scalar sampling stays hot on later polls too; no semantic transition is
    // required for the renderer to keep receiving smooth values.
    let later = harness.poll();
    assert_eq!(
        later
            .iter()
            .filter(|message| matches!(message, EngineMessage::Weather(_)))
            .count(),
        1
    );
    assert_eq!(harness.engine.world().world_revision, revision);
}

/// A clock-only engine (no cognition moves the world), opened on `clock` at the
/// construction `now == 0.0`, so a later poll's span begins at 0.
fn clock_only_engine(clock: WorldClock) -> Engine {
    Engine::new(
        EngineConfig {
            clock,
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player")
}

/// When one poll span crosses two offices whose ordinals overlap in time — High
/// Wick's fourth stroke (noon + 9 s) falls after the Waning's first (three game
/// hours later, ~7.5 s away at 60 s/day) — every owed stroke must still ring in
/// due-time order, none stranded behind a later-office stroke. This is the
/// regression for the per-office FIFO that only drained its front
/// (`features/implemented/movement/code_review.md` finding 1).
#[test]
fn overlapping_office_ordinals_ring_in_due_order() {
    // 60 s/day opening at Dayspring (07:00). High Wick (noon) rings at 12.5 s
    // with four strokes 3 s apart (12.5/15.5/18.5/21.5); the Waning (15:00) at
    // 20.0 s with five (20.0/23.0/26.0/29.0/32.0). Their strokes interleave —
    // the Waning's first (20.0) lands *between* High Wick's third (18.5) and
    // fourth (21.5) — so a per-office FIFO strands 20.0 behind 21.5.
    let clock = WorldClock::new(60.0, Office::Dayspring, 0, 0.05);
    let mut engine = clock_only_engine(clock);

    let count_bells =
        |messages: &[EngineMessage]| messages.iter().filter(|m| is_town_bell(m)).count();

    // Enter Dayspring; nothing rings yet.
    assert_eq!(count_bells(&engine.poll(0.0, Vec::new())), 0);

    // One span (0, 21] crosses *both* High Wick and the Waning. Four strokes are
    // due by 21 s (12.5, 15.5, 18.5, 20.0). The old front-only FIFO stranded the
    // Waning's 20.0 behind High Wick's not-yet-due 21.5 and rang only three.
    assert_eq!(
        count_bells(&engine.poll(21.0, Vec::new())),
        4,
        "the Waning's first stroke (20.0 s) is due and must not wait behind High Wick's 21.5 s stroke"
    );

    // Drain the rest of the game day: High Wick's and the Waning's five
    // remaining strokes plus Lamplight, the Snuffing, and day 1's Watch /
    // Kindling / Dayspring. Each span crosses at most two offices — within the
    // `MAX_BELL_CATCHUP_OFFICES` catch-up cap, as any per-frame poll cadence is
    // — so every owed stroke of the day must ring, and the whole day's total is
    // the sum of the seven ordinals.
    let rest: usize = [40.0, 55.0, 70.0]
        .into_iter()
        .map(|at| count_bells(&engine.poll(at, Vec::new())))
        .sum();
    assert_eq!(
        rest + 4,
        (1 + 2 + 3 + 4 + 5 + 6 + 7),
        "one game day rings each office's full ordinal exactly once — nothing lost, nothing doubled"
    );
}

/// A huge `now` jump — a resume from suspend, minutes of wall clock in one
/// span — must not ring every office it skipped as one uncountable wall of
/// bells. Only the most recent [`MAX_BELL_CATCHUP_OFFICES`] crossings ring and
/// the stale queued backlog is dropped: the bell path's analogue of
/// `tick_movement`'s `MAX_MOVEMENT_CATCHUP_SLICES` snap-forward.
#[test]
fn a_huge_time_jump_rings_only_the_most_recent_offices() {
    // 60 s/day opening at Dayspring (07:00), as above.
    let clock = WorldClock::new(60.0, Office::Dayspring, 0, 0.05);
    let mut engine = clock_only_engine(clock);

    let count_bells =
        |messages: &[EngineMessage]| messages.iter().filter(|m| is_town_bell(m)).count();
    assert_eq!(count_bells(&engine.poll(0.0, Vec::new())), 0);

    // Three-plus game days pass in one span — 21 office crossings, 84 strokes
    // owed without the cap. Only the two most recent crossings ring: day 3's
    // Kindling (175 s, two strokes) and Dayspring (180 s, three), all past due
    // by 190 s.
    assert_eq!(
        count_bells(&engine.poll(190.0, Vec::new())),
        usize::from(Office::Kindling.ordinal() + Office::Dayspring.ordinal()),
        "a resume from a long pause rings only the most recent offices' strokes"
    );
}

/// The yaw that points the player straight at `actor` (yaw 0 faces -Z).
fn yaw_towards(harness: &Harness, actor: &str) -> f64 {
    let world = harness.engine.world();
    let from = world.characters[&player()].position_m();
    let to = world.characters[&ActorId::from_raw(actor)].position_m();
    (-(to.x - from.x)).atan2(-(to.z - from.z))
}

// ------------------------------------------------------------------- movement

/// The committed street graph — a valid `Some(nav)` so `tick_movement` runs. The
/// mover's path is injected below and long enough never to need re-routing, so
/// the map's geometry does not enter the assertions.
fn real_nav() -> std::sync::Arc<NavData> {
    std::sync::Arc::new(streets())
}

/// Clock tests need a genuinely clear straight leg. (0,0) in the city asset
/// is inside the blocked cathedral, so it is not a valid timing fixture once
/// every movement slice checks its swept segment.
fn timing_nav() -> std::sync::Arc<NavData> {
    let doc = serde_json::json!({"schema_version":1,
        "grid":{"x0":-5.0,"z0":-5.0,"cell_m":1.0,"w":1020,"h":12,
          "agent_radius_m":0.35,"bitset_file":"fixture.bin","bitset_bits":12240,"bitset_sha256":""},
        "nodes":[[0.0,0.0],[1000.0,0.0]],"edges":[[0,1,2.0]],
        "places":[],"sites":[],"doors":[],"reference":{"forecourt":0}});
    std::sync::Arc::new(NavData::from_parts(&doc.to_string(), &vec![255; 1530]).unwrap())
}

/// Movement rides the HOT channel: polling across time advances a mover's
/// `position_m` in fixed 20 Hz slices and republishes it as
/// `EngineMessage::Movement`, and — the whole point of the hot/cold split —
/// **never** bumps `world_revision` or emits a `Snapshot`.
#[test]
fn movement_advances_on_the_hot_channel_without_touching_the_revision() {
    // No cognition, so nothing but movement and the clock can move the world.
    let mut engine = Engine::new(
        EngineConfig {
            nav: Some(timing_nav()),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");

    // The demo seed has no pacing actor, so seed one by hand: a demo NPC set on a
    // straight 100 m leg due +x that it cannot exhaust within the test window.
    let mover = ActorId::from_raw("cb947");
    {
        let character = engine
            .world_mut()
            .characters
            .get_mut(&mover)
            .expect("cb947 is in the demo seed");
        character.state.position_m = Vec3::new(0.0, WALK_Y, 0.0);
        character.state.movement = Some(Movement {
            path: vec![Vec3::new(100.0, WALK_Y, 0.0)],
            speed: WALK_SPEED_MPS,
            gait_phase: 0.0,
            patrol: Some(Patrol {
                a: "here".into(),
                b: "there".into(),
                heading_to_b: true,
            }),
            exact_local: false,
            choke_wait: 0.0,
        });
    }

    // First poll drains `Ready`; the mover has not moved yet (span (0,0] is empty).
    let ready = engine.poll(0.0, Vec::new());
    assert!(matches!(ready[0], EngineMessage::Ready { .. }));
    let revision_before = engine.world().world_revision;

    // Advance a full second in 0.2 s polls — four 0.05 s slices each, well under
    // `MAX_MOVEMENT_CATCHUP_SLICES`, so nothing is dropped and the whole second's
    // ~1.8 m due +x accrues. Each poll rides the hot channel: a `Movement`
    // message, never a `Snapshot`, and never a revision bump.
    let mut last_advance = 0.0;
    let mut now = 0.0;
    for _ in 0..5 {
        now += 0.2;
        let messages = engine.poll(now, Vec::new());
        let moved = messages
            .iter()
            .find_map(|message| match message {
                EngineMessage::Movement { moved } => Some(moved),
                _ => None,
            })
            .expect("a Movement message was published");
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].actor_id, mover);
        assert_eq!(moved[0].speed, WALK_SPEED_MPS as f32);
        last_advance = moved[0].position_m.x;
        assert!(
            !messages
                .iter()
                .any(|message| matches!(message, EngineMessage::Snapshot(_))),
            "movement must not re-trigger the snapshot chain"
        );
        assert_eq!(
            engine.world().world_revision,
            revision_before,
            "a movement-only poll must not touch the public revision"
        );
    }

    // A whole second at WALK_SPEED_MPS: ~that many metres (within one slice's
    // f64 boundary), and a whole number of slices.
    assert!(
        (last_advance - WALK_SPEED_MPS).abs() <= WALK_SPEED_MPS * 0.05 + 1e-9,
        "advanced ~WALK_SPEED_MPS m/s (got {last_advance})"
    );
    let slices = last_advance / (WALK_SPEED_MPS * 0.05);
    assert!(
        (slices - slices.round()).abs() < 1e-6,
        "a whole number of slices"
    );
    assert_eq!(
        engine.world().characters[&mover].position_m().x,
        last_advance
    );
}

/// A long stall — a suspend, or a frame that took seconds — must not amplify
/// into a burst of hundreds of movement slices in one poll. Past
/// `MAX_MOVEMENT_CATCHUP_SLICES` the movement clock snaps forward to `now` and
/// the owed backlog is dropped, so the *next* ordinary poll advances only its
/// own span rather than replaying the whole stall.
#[test]
fn a_long_gap_poll_caps_the_catch_up_and_snaps_the_clock_forward() {
    use cathedral_sim::{MAX_MOVEMENT_CATCHUP_SLICES, MOVEMENT_TICK_SECONDS};

    let mut engine = Engine::new(
        EngineConfig {
            nav: Some(timing_nav()),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");

    let mover = ActorId::from_raw("cb947");
    {
        let character = engine
            .world_mut()
            .characters
            .get_mut(&mover)
            .expect("cb947 is in the demo seed");
        character.state.position_m = Vec3::new(0.0, WALK_Y, 0.0);
        character.state.movement = Some(Movement {
            path: vec![Vec3::new(1000.0, WALK_Y, 0.0)],
            speed: WALK_SPEED_MPS,
            gait_phase: 0.0,
            patrol: Some(Patrol {
                a: "here".into(),
                b: "there".into(),
                heading_to_b: true,
            }),
            exact_local: false,
            choke_wait: 0.0,
        });
    }

    engine.poll(0.0, Vec::new()); // drain Ready; movement clock at 0
    let slice = WALK_SPEED_MPS * MOVEMENT_TICK_SECONDS;

    // A hundred-second jump: 2000 slices owed, but only the cap is walked and the
    // clock snaps to `now`. The mover advances exactly the cap, not the ~180 m an
    // uncapped catch-up would have run.
    let first = engine.poll(100.0, Vec::new());
    let x1 = movement_of(&first).expect("the mover moved")[0]
        .position_m
        .x;
    let slices1 = x1 / slice;
    assert!(
        (slices1 - MAX_MOVEMENT_CATCHUP_SLICES as f64).abs() < 1e-6,
        "exactly the cap of {MAX_MOVEMENT_CATCHUP_SLICES} slices ran (got {slices1})"
    );

    // The proof of the snap: an ordinary 0.2 s poll now advances only its own
    // four slices. Had the backlog been deferred instead of dropped, the clock
    // would still trail by ~100 s and this poll would hit the cap again.
    let second = engine.poll(100.2, Vec::new());
    let x2 = movement_of(&second).expect("the mover moved")[0]
        .position_m
        .x;
    let delta_slices = (x2 - x1) / slice;
    assert!(
        (2.5..5.5).contains(&delta_slices),
        "the next poll advanced its own ~4-slice span, not another capped burst (got {delta_slices})"
    );
}

// ---------------------------------------------------- the conversation hold

/// An engine with the committed nav graph and no cognition: the daily round is
/// live (the whole demo cast enrols — lore-less, they read as Majors, so nobody
/// is drafted to keep a well) and nothing but the round and the test moves the
/// world.
fn round_engine() -> Engine {
    round_engine_on(real_nav())
}

fn round_engine_on(nav: Arc<NavData>) -> Engine {
    Engine::new(
        EngineConfig {
            nav: Some(nav),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player")
}

/// Everybody steps twenty times a second and the round runs twenty times a second, and in one
/// frame the two make a long one. This counts, for four seconds from `start`, the polls with a
/// step, those with a round, those with both, and those that kept a round waiting.
fn steps_and_rounds(start: f64, rate: u32) -> [u32; 4] {
    let clocks = |engine: &Engine, now: f64| {
        let saved = serde_json::to_value(engine.checkpoint(now)).expect("a checkpoint encodes");
        ["movement_now", "next_round_tick_at"]
            .map(|clock| saved["state"][clock].as_f64().expect("a time in seconds"))
    };
    let mut engine = round_engine_on(timing_nav());
    engine.poll(start, Vec::new());
    let mut before = clocks(&engine, start);
    let [mut steps, mut rounds, mut both, mut waits] = [0; 4];
    for poll in 1..=4 * rate {
        let now = start + f64::from(poll) / f64::from(rate);
        engine.poll(now, Vec::new());
        let after = clocks(&engine, now);
        let [step, round] = [0, 1].map(|clock| after[clock] != before[clock]);
        waits += u32::from(now >= before[1] && !round);
        before = after;
        steps += u32::from(step);
        rounds += u32::from(round);
        both += u32::from(step && round);
    }
    [steps, rounds, both, waits]
}

/// A game that draws well over forty frames a second has them in different ones, and the round
/// comes as often as it did when it never waited. A host that polls once a slice has room for
/// both nowhere else.
#[test]
fn a_host_that_polls_often_never_has_the_round_in_the_poll_of_a_step() {
    // So many rounds each had without a wait. One can still be due at the end.
    for (rate, wanted) in [(45, 60), (60, 74), (116, 77), (144, 72)] {
        let [steps, rounds, both, waits] = steps_and_rounds(0.0, rate);
        assert_eq!(both, 0, "at {rate} polls a second");
        assert!(waits > 0, "nothing was kept apart at {rate}");
        assert!((78..=80).contains(&steps), "{steps} steps at {rate}");
        assert!(
            (wanted - 1..=wanted).contains(&rounds),
            "{rounds} at {rate}"
        );
    }
    let [_, rounds, both, _] = steps_and_rounds(0.0, 20);
    assert!(rounds >= 70 && both == rounds, "{both} of {rounds} at 20");
}

/// Exactly twice a step is no reason to wait, however the clock of the host is rounded: the
/// round comes in the poll that it is due in, as it always has. The children who play with the
/// player's shadow are looked for in that very poll (`checkpoints/one_shadow.rs`).
#[test]
fn a_host_that_polls_twice_a_step_never_keeps_the_round_waiting() {
    for start in [0.0, 1000.3, 4321.7] {
        let [steps, rounds, _, waits] = steps_and_rounds(start, 40);
        assert_eq!(waits, 0, "from {start} s");
        assert!((78..=80).contains(&steps), "{steps} steps from {start} s");
        assert!(
            (60..=80).contains(&rounds),
            "{rounds} rounds from {start} s"
        );
    }
}

/// M5: a `go_to` ending — here a lapse — hands the walker the scheduler's
/// priority slot through the engine's nudge forwarding, exactly as an
/// addressed `say` would. Off stage there is no idle rotation, so without this
/// the ending's percept would sit unread and the errand chain die silently
/// (`features/implemented/movement/05_the_llm_seam.md` §3).
#[test]
fn an_intent_ending_hands_the_walker_the_priority_slot() {
    let mut engine = round_engine();
    engine.poll(0.0, Vec::new()); // drain Ready; the round seeded at construction
    let walker = ActorId::from_raw("cb947");

    let target = engine
        .world()
        .places
        .named("The Gradine")
        .expect("the registry is live")
        .id
        .clone();
    cathedral_sim::apply_action(
        engine.world_mut(),
        &walker,
        "go_to",
        &serde_json::json!({"place_id": target.as_str()}),
    )
    .expect("the coarse handles are everyone's");
    // Shrink the budget so the errand lapses within two polls.
    engine
        .world_mut()
        .characters
        .get_mut(&walker)
        .unwrap()
        .state
        .intent
        .as_mut()
        .unwrap()
        .budget_seconds = 0.5;

    engine.poll(1.0, Vec::new()); // stamps the deadline
    engine.poll(2.0, Vec::new()); // lapses it
    assert!(
        engine.world().characters[&walker].state.intent.is_none(),
        "the intent lapsed"
    );
    assert!(
        engine.world().characters[&walker]
            .inbox()
            .iter()
            .any(|line| line.contains("lapsed")),
        "the lapse is a percept: {:?}",
        engine.world().characters[&walker].inbox()
    );
    assert_eq!(
        engine.scheduler().priority_actor_id(),
        Some(&walker),
        "the nudge reached the scheduler's priority lane"
    );
}

/// NPC↔NPC lines get the player's courtesy
/// (`features/npcs_stop_walking_when_talking_to_each_other.md`): a *targeted*
/// line stops both speaker and target where they stand and holds their rounds
/// while the exchange is warm; a broadcast line interrupts nobody; and the
/// 30 s lapse hands the errand back with no "conversation over" event.
#[test]
fn an_npc_to_npc_line_stops_the_walker_and_a_broadcast_does_not() {
    let mut engine = round_engine();
    engine.poll(0.0, Vec::new()); // drain Ready
    let sven = ActorId::from_raw("sv3n1");
    let ilse = ActorId::from_raw("k0fb1");

    // The wander rung eventually sets Sven milling about his spawn.
    let mut now = 0.0;
    while !engine.world().characters[&sven].is_walking() {
        now += 1.0;
        assert!(now < 600.0, "the wander rung never moved Sven");
        engine.poll(now, Vec::new());
    }

    // A broadcast line from two strides away: Sven keeps walking.
    apply_action(
        engine.world_mut(),
        &ilse,
        "say",
        &json!({"text": "Fresh fish, straight off the boat!"}),
    )
    .expect("Ilse speaks");
    engine.poll(now, Vec::new());
    assert!(
        engine.world().characters[&sven].is_walking(),
        "a broadcast line interrupts nobody"
    );

    // A targeted line: he stops on the spot, before the next movement slice.
    apply_action(
        engine.world_mut(),
        &ilse,
        "say",
        &json!({"text": "Sven — a word.", "target": "sv3n1"}),
    )
    .expect("Ilse addresses Sven");
    engine.poll(now, Vec::new());
    assert!(
        !engine.world().characters[&sven].is_walking(),
        "a targeted line stops the walker mid-stride"
    );

    // While the exchange is warm, the round holds them both where they stand.
    let spoke_at = now;
    while now < spoke_at + 29.0 {
        now += 1.0;
        engine.poll(now, Vec::new());
        assert!(
            !engine.world().characters[&sven].is_walking(),
            "held while warm"
        );
        assert!(
            !engine.world().characters[&ilse].is_walking(),
            "the speaker too"
        );
    }

    // The lapse: silence hands the errand back on its own.
    let deadline = now + 600.0;
    while !engine.world().characters[&sven].is_walking()
        && !engine.world().characters[&ilse].is_walking()
    {
        now += 1.0;
        assert!(
            now < deadline,
            "no errand resumed after the exchange lapsed"
        );
        engine.poll(now, Vec::new());
    }
}

/// A physical handoff is as conversation-shaped as a line — the fish-and-coin
/// case the feature exists for: `offer_item` and `accept_offered_item` hold
/// giver and receiver standing until the exchange goes cold.
#[test]
fn an_item_handoff_holds_giver_and_receiver_standing() {
    let mut engine = round_engine();
    engine.poll(0.0, Vec::new()); // drain Ready
    let sven = ActorId::from_raw("sv3n1"); // holds the fish
    let ilse = ActorId::from_raw("k0fb1"); // 3.6 m away — inside offer range

    // Sven holds out the fish before anyone's first ladder cadence fires.
    apply_action(
        engine.world_mut(),
        &sven,
        "offer_item",
        &json!({"item_id": "fzbn9", "target": "k0fb1"}),
    )
    .expect("Sven offers the fish");
    let mut now = 0.5;
    engine.poll(now, Vec::new());

    // The pair is warm: through the whole window neither sets off on an errand.
    while now < 29.5 {
        now += 1.0;
        engine.poll(now, Vec::new());
        assert!(
            !engine.world().characters[&sven].is_walking(),
            "the giver stands"
        );
        assert!(
            !engine.world().characters[&ilse].is_walking(),
            "the receiver stands"
        );
    }

    // The accept re-warms the exchange; only its lapse frees them.
    apply_action(
        engine.world_mut(),
        &ilse,
        "accept_offered_item",
        &json!({"item_id": "fzbn9"}),
    )
    .expect("Ilse takes the fish");
    let accepted_at = now;
    engine.poll(now, Vec::new());
    let deadline = now + 600.0;
    while !engine.world().characters[&sven].is_walking()
        && !engine.world().characters[&ilse].is_walking()
    {
        now += 1.0;
        assert!(
            now < deadline,
            "no errand resumed after the handoff went cold"
        );
        engine.poll(now, Vec::new());
    }
    assert!(
        now >= accepted_at + 30.0,
        "the handoff held them for the full warm window (freed at {now})"
    );
}

// ------------------------------------------------------------------- matchers

fn sounds(messages: &[EngineMessage]) -> Vec<&EngineMessage> {
    messages
        .iter()
        .filter(|message| matches!(message, EngineMessage::Sound { .. }))
        .collect()
}

fn speeches(messages: &[EngineMessage]) -> Vec<&EngineMessage> {
    messages
        .iter()
        .filter(|message| matches!(message, EngineMessage::Speech { .. }))
        .collect()
}

fn command_results(messages: &[EngineMessage]) -> Vec<&EngineMessage> {
    messages
        .iter()
        .filter(|message| matches!(message, EngineMessage::CommandResult { .. }))
        .collect()
}

fn movement_of(messages: &[EngineMessage]) -> Option<&Vec<cathedral_sim::ActorMotion>> {
    messages.iter().find_map(|message| match message {
        EngineMessage::Movement { moved } => Some(moved),
        _ => None,
    })
}

fn snapshot_of(messages: &[EngineMessage]) -> Option<&PublicSnapshot> {
    messages.iter().find_map(|message| match message {
        EngineMessage::Snapshot(snapshot) => Some(snapshot),
        EngineMessage::Ready { snapshot, .. } => Some(snapshot),
        _ => None,
    })
}

fn statuses(messages: &[EngineMessage]) -> Vec<&cathedral_sim::StatusEvent> {
    messages
        .iter()
        .filter_map(|message| match message {
            EngineMessage::Status(status) => Some(status),
            _ => None,
        })
        .collect()
}

/// The one `command_result` a single-command poll produces.
fn result(messages: &[EngineMessage]) -> (bool, Option<String>, String) {
    let results = command_results(messages);
    assert_eq!(results.len(), 1, "{messages:#?}");
    match results[0] {
        EngineMessage::CommandResult {
            success,
            error_code,
            message,
            ..
        } => (*success, error_code.clone(), message.clone()),
        _ => unreachable!(),
    }
}

// ==================================================================== the tests

/// 5. `test_ready_contains_capabilities_and_full_snapshot`
#[test]
fn ready_comes_first_and_carries_the_capabilities_and_the_whole_snapshot() {
    let mut harness = Builder::default().build();
    let messages = harness.poll();

    let EngineMessage::Ready {
        capabilities,
        snapshot,
    } = &messages[0]
    else {
        panic!("ready is the first message ever emitted: {messages:#?}");
    };
    // Nothing configured: the all-false block, voices off.
    assert_eq!(*capabilities, Capabilities::default());
    assert_eq!(snapshot.player_id, player());
    assert_eq!(snapshot.actors.len(), 4);
    assert_eq!(snapshot.items.len(), 2);
    assert!(snapshot.offers.is_empty());

    // The privacy invariant, asserted the way Python did — on the encoded bytes.
    let encoded = serde_json::to_string(&snapshot).unwrap();
    for secret in [
        "back_story",
        "memories",
        "goal",
        "voice_key",
        "inbox",
        "knows",
    ] {
        assert!(
            !encoded.contains(secret),
            "{secret} leaked into the snapshot"
        );
    }

    // Without cognition the cast is *offline*, not merely quiet — said once.
    let statuses = statuses(&messages);
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].subsystem, Subsystem::Llm);
    assert_eq!(statuses[0].state, "unavailable");
    assert_eq!(
        statuses[0].message.as_deref(),
        Some("text cognition is not configured")
    );

    // Ready is emitted exactly once.
    let again = harness.poll();
    assert!(
        !again
            .iter()
            .any(|m| matches!(m, EngineMessage::Ready { .. }))
    );
    assert!(
        !again
            .iter()
            .any(|m| matches!(m, EngineMessage::Snapshot(_)))
    );
}

/// 49. `test_ready_snapshot_ships_actor_facing`
#[test]
fn the_ready_snapshot_ships_every_actors_facing() {
    let mut harness = Builder::default().build();
    let messages = harness.poll();
    let snapshot = snapshot_of(&messages).expect("ready carries a snapshot");

    for actor in &snapshot.actors {
        assert!(actor.facing_yaw.is_finite(), "{}", actor.id);
    }
    // The spawn *is* the first spatial update, and it carries the facing.
    let spawned = snapshot
        .actors
        .iter()
        .find(|actor| actor.id == player())
        .unwrap();
    assert_eq!(spawned.position_m, PLAYER_SPAWN);
    assert_eq!(spawned.facing_yaw, 0.0);
    assert_eq!(spawned.name_for_player, "You");
}

#[test]
fn a_world_without_a_player_is_not_a_world_the_engine_will_run() {
    let seed = WorldSeed::from_json_str(r#"{"items": [], "characters": []}"#).unwrap();
    let outcome = Engine::new(
        EngineConfig::default(),
        &seed,
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::default(),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    );
    let Err(error) = outcome else {
        panic!("a world with nobody in it has no player either");
    };
    assert_eq!(error, EngineInitError::MissingPlayer(player()));
}

/// Python-parity test `test_spatial_updates_are_atomic_monotonic_and_snapshotted`,
/// updated for the hot/cold split: a **player** spatial update is applied to
/// live state but deliberately stays off the cold channel — no revision bump,
/// no `Snapshot` — because the host owns the player's own transform and
/// republishing the whole world at the 10 Hz the game sends walking updates is
/// pure waste. Atomicity and monotonicity are unchanged.
#[test]
fn player_spatial_updates_are_monotonic_and_stay_off_the_cold_channel() {
    let mut harness = Builder::default().build();
    harness.ready();
    let revision = harness.engine.world().world_revision;

    let moved = Vec3::new(4.0, 0.91, 100.0);
    let messages = harness.send(EngineCommand::SpatialUpdate {
        spatial_seq: 1,
        updates: vec![cathedral_sim::SpatialActorUpdate::new(
            player(),
            moved,
            None,
        )],
    });
    assert!(
        snapshot_of(&messages).is_none(),
        "a player move must not republish the cold snapshot"
    );
    assert_eq!(
        harness.engine.world().characters[&player()].position_m(),
        moved,
        "the move is still applied to live state"
    );
    assert_eq!(
        harness.engine.world().world_revision,
        revision,
        "a player move must not bump the public revision"
    );

    // A stale (smaller) sequence is refused and moves nobody.
    let messages = harness.send(EngineCommand::SpatialUpdate {
        spatial_seq: 0,
        updates: vec![cathedral_sim::SpatialActorUpdate::new(
            player(),
            Vec3::new(99.0, 0.91, 99.0),
            None,
        )],
    });
    assert!(snapshot_of(&messages).is_none(), "nothing changed");
    assert!(
        messages.iter().any(
            |m| matches!(m, EngineMessage::Diagnostic(line) if line.contains("spatial_update"))
        )
    );
    assert_eq!(
        harness.engine.world().characters[&player()].position_m(),
        moved
    );
    assert_eq!(harness.engine.world().world_revision, revision);
}

/// 10. `test_unknown_actor_and_nonfinite_position_are_rejected`
#[test]
fn only_the_player_may_be_moved() {
    let mut harness = Builder::default().build();
    harness.ready();
    let sven = ActorId::from_raw("sv3n1");
    let before = harness.engine.world().characters[&sven].position_m();
    let sequence = harness.engine.world().spatial_sequence;

    for actor_id in [sven.clone(), ActorId::from_raw("nobody")] {
        let messages = harness.send(EngineCommand::SpatialUpdate {
            spatial_seq: 5,
            updates: vec![cathedral_sim::SpatialActorUpdate::new(
                actor_id,
                Vec3::new(1.0, 0.91, 1.0),
                None,
            )],
        });
        assert!(
            messages.iter().any(
                |m| matches!(m, EngineMessage::Diagnostic(line) if line.contains("only move the player"))
            ),
            "{messages:#?}"
        );
    }
    // A known NPC's position is world state, not something a client may rewrite.
    assert_eq!(
        harness.engine.world().characters[&sven].position_m(),
        before
    );
    assert_eq!(harness.engine.world().spatial_sequence, sequence);
}

/// 13. `test_player_accept_transfers_once_and_deduplicates_request` — the
///     transfer half. The dedup half is a deliberate behavior change (D14): the
///     second accept now errors instead of replaying a cached success.
#[test]
fn accepting_an_offer_transfers_the_item_exactly_once() {
    let mut harness = Builder::default().build();
    harness.ready();
    let coin = ItemId::from_raw("c0prs");
    let ilse = ActorId::from_raw("k0fb1");
    harness.npc(
        "k0fb1",
        "offer_item",
        json!({"item_id": "c0prs", "target": "player"}),
    );

    let messages = harness.send(EngineCommand::PlayerAccept {
        request_id: "accept-1".into(),
        item_id: coin.clone(),
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, _) = result(&messages);
    assert!(success, "{code:?}");

    let world = harness.engine.world();
    assert_eq!(
        world.characters[&player()].holds(),
        std::slice::from_ref(&coin)
    );
    assert!(world.characters[&ilse].holds().is_empty());
    assert!(world.offers.is_empty());
    world.assert_invariants();

    // D14: no idempotent replay cache survives the protocol. A genuinely
    // repeated accept is a bug in the caller and now says so.
    let messages = harness.send(EngineCommand::PlayerAccept {
        request_id: "accept-2".into(),
        item_id: coin.clone(),
        position_m: PLAYER_SPAWN,
        spatial_seq: 2,
    });
    let (success, code, _) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("no_offer"));
    assert_eq!(harness.engine.world().characters[&player()].holds(), [coin]);
}

/// Law-and-order M0: a *silent* accept must wake the offerer. The acceptance
/// percept lands in their inbox on apply, but no speech means no reaction lane
/// — and under the stage gate an offerer left off stage would never think
/// again to read it (session 472: Cobb's stolen spark only registered because
/// the player happened to say "thanks"). The accept command itself now hands
/// the offerer the ordinary priority slot, which is ungated by proximity.
#[test]
fn a_silent_player_accept_hands_the_offerer_the_priority_slot() {
    let mut harness = Builder::default().build();
    harness.ready();
    let ilse = ActorId::from_raw("k0fb1");
    harness.npc(
        "k0fb1",
        "offer_item",
        json!({"item_id": "c0prs", "target": "player"}),
    );
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);

    // No speech before, during or after: the accept is the only signal.
    let messages = harness.send(EngineCommand::PlayerAccept {
        request_id: "accept-1".into(),
        item_id: ItemId::from_raw("c0prs"),
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, _) = result(&messages);
    assert!(success, "{code:?}");
    assert_eq!(
        harness.engine.scheduler().priority_actor_id(),
        Some(&ilse),
        "the offerer is owed the turn that reads the acceptance"
    );
}

/// The decline half of the same wake-up: turning an offer down is as much an
/// answer as taking it, and the offerer reacts either way.
#[test]
fn a_silent_player_decline_hands_the_offerer_the_priority_slot() {
    let mut harness = Builder::default().build();
    harness.ready();
    let ilse = ActorId::from_raw("k0fb1");
    harness.npc(
        "k0fb1",
        "offer_item",
        json!({"item_id": "c0prs", "target": "player"}),
    );

    let messages = harness.send(EngineCommand::PlayerDecline {
        request_id: "decline-1".into(),
        item_id: ItemId::from_raw("c0prs"),
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, _) = result(&messages);
    assert!(success, "{code:?}");
    assert_eq!(harness.engine.scheduler().priority_actor_id(), Some(&ilse));
    // The giver keeps the item; only the wake-up changed.
    assert_eq!(
        harness.engine.world().characters[&ilse].holds(),
        [ItemId::from_raw("c0prs")]
    );
}

/// Law-and-order M3.5: taking something from a man the ward's word names is a
/// question, and the acceptor has already spent the turn in which they took it.
/// The sim puts the question in their inbox; the engine owes them the turn to
/// answer it — ungated by proximity, exactly like the M0 accept nudge, because
/// off stage the idle rotation would never come round to it.
#[test]
fn a_transfer_from_the_accused_hands_the_acceptor_the_priority_slot() {
    use cathedral_sim::{LoreProfile, PlanningWard, Significance};

    let mut harness = Builder::default().build();
    harness.ready();
    let sven = ActorId::from_raw("sv3n1");
    let conny = ActorId::from_raw("cb947");

    // Conny walks a bench sergeant's beat; Sven is the man the word names.
    harness
        .engine
        .world_mut()
        .characters
        .get_mut(&conny)
        .unwrap()
        .sheet
        .lore = Some(LoreProfile {
        significance: Significance::Minor,
        planning_ward: PlanningWard::Fabric,
        age: 40,
        gender: "m".into(),
        occupation_id: Some("bailiff_and_gaoler".into()),
        occupation_display: Some("Court sergeant and gaoler".into()),
        title: Some("Bench sergeant".into()),
        rank: None,
        faction_role: None,
        illegal_activity: None,
        district: "Bell-and-Sluice streets".into(),
        father: None,
        mother: None,
        children: Vec::new(),
        circumstances: Vec::new(),
        conditions: Vec::new(),
        home: None,
        home_point_m: None,
        core_character_description: String::new(),
        extended_character_description: String::new(),
        curiosity: None,
        generated: false,
        generated_routine: None,
    });
    harness.engine.world_mut().notices.raise(
        "a fisherman in a wet apron".into(),
        "took a boy's spark and gave no badge".into(),
        None,
        None,
        None,
        conny.clone(),
        Some(sven.clone()),
        None,
        None,
    );
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);

    // Sven presses his fish on the sergeant. Nobody says a word.
    harness.npc(
        "sv3n1",
        "offer_item",
        json!({"item_id": "fzbn9", "target": "cb947"}),
    );
    harness.npc("cb947", "accept_offered_item", json!({"item_id": "fzbn9"}));
    harness.poll();

    assert_eq!(
        harness.engine.scheduler().priority_actor_id(),
        Some(&conny),
        "the sergeant is owed the turn that decides whether this settles it"
    );
    assert!(
        harness.engine.world().characters[&conny]
            .inbox()
            .iter()
            .any(|line| line.starts_with("what you were just handed")),
        "with the question on the sheet in front of them"
    );
    assert_eq!(
        harness.engine.world().notices.live().len(),
        1,
        "and the word still going around until they say otherwise"
    );
}

/// The third way an offer can end, and the only one nobody chooses: the two
/// drift apart. Until this existed, walking off did not resolve the offer — it
/// made it *unresolvable*, since accept and decline both need 4 m — so Ilse
/// stood with her arm out and her coin uncommittable for the rest of the run.
#[test]
fn walking_out_of_earshot_lapses_the_offer_and_tells_the_host_why() {
    let mut harness = Builder::default().build();
    harness.ready();
    let ilse = ActorId::from_raw("k0fb1");
    let coin = ItemId::from_raw("c0prs");
    harness.npc(
        "k0fb1",
        "offer_item",
        json!({"item_id": "c0prs", "target": "player"}),
    );
    assert!(harness.engine.world().offers.contains_key(&coin));

    // 40 m up the street, on the hot channel a walking player rides.
    let messages = harness.send(EngineCommand::SpatialUpdate {
        spatial_seq: 1,
        updates: vec![cathedral_sim::SpatialActorUpdate::new(
            player(),
            Vec3::new(0.0, 0.91, 151.0),
            Some(0.0),
        )],
    });

    assert!(
        harness.engine.world().offers.is_empty(),
        "the promise ends with the distance"
    );
    // She keeps the coin, and it is hers to spend again.
    assert_eq!(harness.engine.world().characters[&ilse].holds(), [coin]);
    assert!(
        harness.engine.world().characters[&ilse]
            .inbox()
            .iter()
            .any(|line| line.contains("is too far away now")),
        "she is told why her hand is empty-handed again: {:?}",
        harness.engine.world().characters[&ilse].inbox()
    );

    let lapsed = messages
        .iter()
        .find(|message| {
            matches!(message, EngineMessage::WorldEvent { kind, .. } if kind == "lapse_offer")
        })
        .expect("the host hears it, so the HUD can say why");
    let EngineMessage::WorldEvent {
        actor_id,
        target_id,
        recipient_ids,
        ..
    } = lapsed
    else {
        unreachable!("matched above")
    };
    assert_eq!(actor_id, &ilse);
    assert_eq!(target_id.as_ref(), Some(&player()));
    assert!(
        recipient_ids.contains(&player()),
        "the player is on the recipient list the HUD keys its notice on"
    );

    // Nobody is nudged for it: the lapse fires precisely when the stage gate is
    // right to leave the giver unprompted.
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);
}

/// A *failed* accept wakes nobody: there is nothing for the offerer to read.
#[test]
fn a_failed_accept_hands_out_no_priority_slot() {
    let mut harness = Builder::default().build();
    harness.ready();

    let messages = harness.send(EngineCommand::PlayerAccept {
        request_id: "accept-1".into(),
        // Nobody has offered the player anything.
        item_id: ItemId::from_raw("c0prs"),
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, _, _) = result(&messages);
    assert!(!success);
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);
}

/// 14. `test_failed_player_action_returns_code_without_mutation`
#[test]
fn a_failed_player_action_returns_its_code_and_moves_nothing() {
    let mut harness = Builder::default().build();
    harness.ready();
    let fish = ItemId::from_raw("fzbn9");
    let sven = ActorId::from_raw("sv3n1");

    // The player does not hold Sven's fish.
    let messages = harness.send(EngineCommand::PlayerOffer {
        request_id: "offer-1".into(),
        item_id: fish.clone(),
        target_id: ActorId::from_raw("cb947"),
        quantity: None,
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, message) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("not_owner"));
    assert!(!message.is_empty());

    assert_eq!(harness.engine.world().characters[&sven].holds(), [fish]);
    assert!(harness.engine.world().offers.is_empty());
}

/// §6.2 step 4, updated for the hot/cold split: the position update that came
/// with a *failing* action still sticks (the walk is applied to live state) and
/// the failure result is still delivered — but a player-only move now rides the
/// hot channel, so it emits no cold `Snapshot` and bumps no revision. (The
/// flush-before-result ordering the original test witnessed via that snapshot is
/// unchanged in code; a player move simply no longer produces one to order.)
#[test]
fn a_failed_action_still_applies_the_position_it_moved_the_player_to() {
    let mut harness = Builder::default().build();
    harness.ready();
    let revision = harness.engine.world().world_revision;

    let walked = Vec3::new(1.0, 0.91, 110.0);
    let messages = harness.send(EngineCommand::PlayerAccept {
        request_id: "accept-1".into(),
        // Nobody has offered the player anything.
        item_id: ItemId::from_raw("fzbn9"),
        position_m: walked,
        spatial_seq: 1,
    });

    // A player-only move stays off the cold channel: no snapshot, no revision bump.
    assert!(
        snapshot_of(&messages).is_none(),
        "a player move does not republish the cold snapshot"
    );
    assert_eq!(harness.engine.world().world_revision, revision);

    let (success, code, _) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("no_offer"));
    // The walk stuck even though the accept did not.
    assert_eq!(
        harness.engine.world().characters[&player()].position_m(),
        walked
    );
}

/// 15. `test_debug_say_is_fake_only_and_uses_real_range_validation`
#[test]
fn debug_say_is_fake_only_and_gets_the_real_sim_validation() {
    let mut harness = Builder::default().build();
    harness.ready();
    let messages = harness.send(EngineCommand::DebugPlayerSay {
        request_id: "say-1".into(),
        text: "Hello?".into(),
        target_id: None,
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, message) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("forbidden"));
    assert_eq!(message, "debug_player_say is available only in fake mode");
    assert!(speeches(&messages).is_empty());

    // In fake mode it is a real `say`, with the real recipient calculation.
    let mut harness = Builder::default().fake().build();
    harness.ready();
    let messages = harness.send(EngineCommand::DebugPlayerSay {
        request_id: "say-1".into(),
        text: "What's your name?".into(),
        target_id: None,
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, _) = result(&messages);
    assert!(success, "{code:?}");

    let said = speeches(&messages);
    assert_eq!(said.len(), 1);
    let EngineMessage::Speech {
        speaker_id,
        target_id,
        recipient_ids,
        speaker_name_for_player,
        ..
    } = said[0]
    else {
        unreachable!()
    };
    assert_eq!(*speaker_id, player());
    assert_eq!(*target_id, None, "a broadcast has no target");
    assert!(recipient_ids.contains(&ActorId::from_raw("k0fb1")));
    assert_eq!(speaker_name_for_player, "You");

    // Full sim validation: the 500-character cap applies to the player too.
    let messages = harness.send(EngineCommand::DebugPlayerSay {
        request_id: "say-2".into(),
        text: "x".repeat(501),
        target_id: None,
        position_m: PLAYER_SPAWN,
        spatial_seq: 2,
    });
    let (success, code, _) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("text_too_long"));
}

/// The Enter chat box: a typed `say` is a real `say` in ANY mode — the fake
/// gate is `DebugPlayerSay`'s alone — and, like a transcribed utterance, it
/// hands the nearest LLM hearer the protected player-reaction slot.
#[test]
fn typed_player_say_works_outside_fake_mode_and_nudges_the_nearest_hearer() {
    let mut harness = Builder::default().build();
    harness.ready();
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);

    let messages = harness.send(EngineCommand::PlayerSay {
        request_id: "say-1".into(),
        text: "Good morning!".into(),
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, _) = result(&messages);
    assert!(success, "{code:?}");

    let said = speeches(&messages);
    assert_eq!(said.len(), 1);
    let EngineMessage::Speech {
        speaker_id,
        target_id,
        recipient_ids,
        ..
    } = said[0]
    else {
        unreachable!()
    };
    assert_eq!(*speaker_id, player());
    assert_eq!(*target_id, None, "typed chat is a broadcast");
    assert!(recipient_ids.contains(&ActorId::from_raw("k0fb1")));
    // The nearest LLM hearer got the protected reaction slot (it may already
    // have been submitted within the same poll).
    assert!(
        harness.engine.scheduler().priority_actor_id().is_some()
            || harness.engine.scheduler().in_flight_is_player_reaction()
    );

    // Full sim validation still applies: the 500-character `say` cap.
    let messages = harness.send(EngineCommand::PlayerSay {
        request_id: "say-2".into(),
        text: "x".repeat(501),
        position_m: PLAYER_SPAWN,
        spatial_seq: 2,
    });
    let (success, code, _) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("text_too_long"));
}

/// A line's message tells who could see it said apart from who merely heard
/// it. Ilse stands in earshot with her back to the player: she is a recipient
/// and no witness until she turns round. Conny faces him and is both.
#[test]
fn a_listener_facing_away_hears_the_line_and_is_no_witness_to_it() {
    fn say(harness: &mut Harness, seq: i64, text: &str) -> (Vec<ActorId>, Vec<ActorId>) {
        let messages = harness.send(EngineCommand::PlayerSay {
            request_id: format!("say-{seq}"),
            text: text.into(),
            position_m: PLAYER_SPAWN,
            spatial_seq: seq,
        });
        let said = speeches(&messages);
        let EngineMessage::Speech {
            recipient_ids,
            witness_ids,
            ..
        } = said[0]
        else {
            unreachable!()
        };
        (recipient_ids.clone(), witness_ids.clone())
    }
    let (ilse, conny) = (ActorId::from_raw("k0fb1"), ActorId::from_raw("cb947"));
    let mut harness = Builder::default().build();
    harness.ready();

    let (heard, saw) = say(&mut harness, 1, "Good morning!");
    assert!(heard.contains(&ilse) && heard.contains(&conny));
    assert!(saw.contains(&conny), "Conny is looking straight at him");
    assert!(!saw.contains(&ilse), "Ilse hears it over her shoulder");

    // Yaw 0 looks toward -Z, where he stands.
    harness
        .engine
        .world_mut()
        .characters
        .get_mut(&ilse)
        .expect("Ilse is in the demo cast")
        .state
        .facing_yaw = 0.0;
    let (heard, saw) = say(&mut harness, 2, "And to you, pilgrim.");
    assert!(heard.contains(&ilse) && saw.contains(&ilse));
}

/// A targeted debug say hands the addressee the next *selection* slot — not an
/// immediate turn: the inter-turn delay and the floor still govern the timing
/// (`server.py:1050-1051`).
#[test]
fn a_targeted_player_say_gives_the_addressee_the_next_slot() {
    let mut harness = Builder::default().fake().build();
    harness.ready();
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);

    harness.send(EngineCommand::DebugPlayerSay {
        request_id: "say-1".into(),
        text: "Ilse?".into(),
        target_id: Some(ActorId::from_raw("k0fb1")),
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    assert_eq!(
        harness.engine.scheduler().priority_actor_id(),
        Some(&ActorId::from_raw("k0fb1"))
    );
}

/// 62. `test_player_speech_never_holds_the_floor` — from the engine's side.
#[test]
fn the_players_own_speech_never_holds_the_npc_floor() {
    let mut harness = Builder::default().fake().build();
    harness.ready();
    harness.send(EngineCommand::DebugPlayerSay {
        request_id: "say-1".into(),
        text: "A line long enough to have a reading time.".into(),
        target_id: None,
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    assert!(!harness.engine.floor_busy(harness.now));
}

// ------------------------------------------------------------------- voices

/// 20. `test_off_mode_never_queues_synthesis`
#[test]
fn voices_off_never_queues_synthesis_but_the_text_still_ships() {
    let tts = TtsProbe::available();
    let mut harness = Builder::default()
        .voices(TtsBackendKind::Off, tts.clone())
        .build();
    harness.ready();

    harness.npc("k0fb1", "say", json!({"text": "Voices are off."}));
    let messages = harness.poll();

    assert_eq!(speeches(&messages).len(), 1, "the text still ships");
    assert!(tts.submitted().is_empty(), "no backend received work");
    assert!(
        !messages
            .iter()
            .any(|m| matches!(m, EngineMessage::TtsFailed { .. })),
        "voices being off is not a failure"
    );
    // Nothing to await, so the line paces on its reading estimate instead.
    assert!(harness.engine.floor_busy(harness.now));
    harness.now = speech_reading_seconds("Voices are off.") + 0.01;
    assert!(!harness.engine.floor_busy(harness.now));
}

#[test]
fn a_voiced_line_is_awaited_until_the_game_reports_it_presented() {
    let tts = TtsProbe::available();
    let mut harness = Builder::default()
        .voices(TtsBackendKind::Local, tts.clone())
        .build();
    harness.ready();

    let text = "You may have my copper coin.";
    harness.npc("k0fb1", "say", json!({"text": text}));
    let messages = harness.poll();

    let submitted = tts.submitted();
    assert_eq!(submitted.len(), 1);
    assert_eq!(submitted[0].text, text);
    assert_eq!(submitted[0].kind, TtsBackendKind::Local);
    assert!(!submitted[0].voice_key.is_empty());

    let synthesizing = statuses(&messages)
        .into_iter()
        .find(|status| status.state == "synthesizing")
        .expect("a submitted line reports it");
    assert_eq!(synthesizing.subsystem, Subsystem::Tts);
    assert_eq!(synthesizing.actor_id, Some(ActorId::from_raw("k0fb1")));
    assert_eq!(synthesizing.backend.as_deref(), Some("local"));

    // Awaited, not merely paced: the floor waits for the presentation, well past
    // the reading estimate.
    let event_id = speech_event_id(&messages);
    harness.now = 60.0_f64.min(speech_reading_seconds(text) + 1.0);
    assert!(harness.engine.floor_busy(harness.now));

    harness.send(EngineCommand::SpeechPresented {
        event_id: event_id.clone(),
    });
    // Only the 0.4 s beat is left.
    harness.now += 0.5;
    assert!(!harness.engine.floor_busy(harness.now));

    // Idempotent (D26): a duplicate ack must not re-arm the beat.
    harness.send(EngineCommand::SpeechPresented { event_id });
    assert!(!harness.engine.floor_busy(harness.now));
}

#[test]
fn a_refused_submission_degrades_to_text_and_never_awaits_audio() {
    for (error, reason) in [
        (TtsSubmitError::QueueFull, "speech queue is full"),
        (
            TtsSubmitError::PathInUse,
            "speech output path is already in use",
        ),
    ] {
        let tts = TtsProbe::refusing(error);
        let mut harness = Builder::default()
            .voices(TtsBackendKind::Local, tts)
            .build();
        harness.ready();

        harness.npc("k0fb1", "say", json!({"text": "Refused."}));
        let messages = harness.poll();

        let degraded = statuses(&messages)
            .into_iter()
            .find(|status| status.state == "degraded")
            .expect("a refusal is degraded, not silent");
        assert_eq!(degraded.subsystem, Subsystem::Tts);
        assert_eq!(degraded.message.as_deref(), Some(reason));
        assert!(
            messages
                .iter()
                .any(|m| matches!(m, EngineMessage::TtsFailed { reason: r, .. } if r == reason))
        );

        // R10: a refused line must not stall the cast for the failsafe window —
        // it falls back to the reading estimate.
        assert!(harness.engine.floor_busy(harness.now));
        harness.now = speech_reading_seconds("Refused.") + 0.01;
        assert!(!harness.engine.floor_busy(harness.now));
    }
}

#[test]
fn an_unavailable_voice_backend_says_so_and_the_line_stays_text() {
    // `available == false` while `tts_selected == local`: the configured backend
    // went away under us.
    let mut harness = Builder::default()
        .voices(TtsBackendKind::Local, TtsProbe::default())
        .build();
    harness.ready();

    harness.npc("k0fb1", "say", json!({"text": "No voice."}));
    let messages = harness.poll();

    let unavailable = statuses(&messages)
        .into_iter()
        .find(|status| status.state == "unavailable" && status.subsystem == Subsystem::Tts)
        .expect("the missing backend is reported");
    assert_eq!(
        unavailable.message.as_deref(),
        Some("local NPC voice backend is unavailable")
    );
    assert_eq!(unavailable.backend.as_deref(), Some("local"));
    assert_eq!(speeches(&messages).len(), 1, "the text still ships");
}

#[test]
fn a_line_the_player_cannot_hear_is_never_synthesized() {
    let tts = TtsProbe::available();
    let mut harness = Builder::default()
        .voices(TtsBackendKind::Local, tts.clone())
        .build();
    harness.ready();

    // Out of earshot: no audio for an inaudible line (`server.py:1970`).
    harness.send(EngineCommand::SpatialUpdate {
        spatial_seq: 1,
        updates: vec![cathedral_sim::SpatialActorUpdate::new(
            player(),
            Vec3::new(0.0, 0.91, 111.0 + HEARING_RADIUS_M * 5.0),
            None,
        )],
    });

    harness.npc("k0fb1", "say", json!({"text": "Nobody in earshot."}));
    let messages = harness.poll();
    assert_eq!(speeches(&messages).len(), 1, "the event still exists");
    assert!(tts.submitted().is_empty());
}

#[test]
fn synthesis_outcomes_become_messages_and_a_failure_releases_the_floor() {
    let tts = TtsProbe::available();
    let mut harness = Builder::default()
        .voices(TtsBackendKind::Local, tts)
        .build();
    harness.ready();

    harness.npc("k0fb1", "say", json!({"text": "Streamed."}));
    let messages = harness.poll();
    let event_id = speech_event_id(&messages);

    let samples: Arc<[i16]> = Arc::from(vec![0i16, 1, 2].into_boxed_slice());
    let messages = harness.send(EngineCommand::Tts(TtsOutcome::Chunk {
        event_id: event_id.clone(),
        seq: 0,
        sample_rate: 24_000,
        samples: samples.clone(),
    }));
    assert!(messages.iter().any(|m| matches!(
        m,
        EngineMessage::TtsChunk {
            chunk_seq: 0,
            sample_rate: 24_000,
            ..
        }
    )));

    let messages = harness.send(EngineCommand::Tts(TtsOutcome::StreamEnd {
        event_id: event_id.clone(),
        chunk_count: 2,
        first_chunk_ms: 173,
    }));
    assert!(messages.iter().any(|m| matches!(
        m,
        EngineMessage::TtsStreamEnd {
            chunk_count: 2,
            first_chunk_ms: 173,
            ..
        }
    )));

    // A whole-WAV success.
    let wav: Arc<[u8]> = Arc::from(vec![0u8; 8].into_boxed_slice());
    let messages = harness.send(EngineCommand::Tts(TtsOutcome::Done {
        event_id: event_id.clone(),
        result: Ok(wav),
    }));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, EngineMessage::TtsReady { .. }))
    );

    // The line is still awaited (nothing was presented), and a synthesis failure
    // is what frees it — otherwise a dead worker stalls the cast for 45 s.
    assert!(harness.engine.floor_busy(harness.now));
    let messages = harness.send(EngineCommand::Tts(TtsOutcome::Done {
        event_id: event_id.clone(),
        result: Err(SpeechError::new("the request timed out")),
    }));
    assert!(messages.iter().any(
        |m| matches!(m, EngineMessage::TtsFailed { reason, .. } if reason == "the request timed out")
    ));
    harness.now += 0.5; // past the post-utterance beat
    assert!(!harness.engine.floor_busy(harness.now));
}

/// 16/17. `test_tts_backend_selection_is_strict…` / `…unavailable_tts_does_not_change_server_state`
///
/// The `invalid_tts_backend` half dies with the wire: the backend arrives typed,
/// so an "automatic" string never reaches the engine.
#[test]
fn selecting_a_voice_backend_is_acknowledged_and_refuses_what_it_cannot_do() {
    let mut harness = Builder::default().build();
    harness.ready();
    assert_eq!(
        harness.engine.capabilities().tts_selected,
        TtsBackendKind::Off
    );

    // No backend is available: the selection fails and the state does not move.
    let messages = harness.send(EngineCommand::SetTtsBackend {
        request_id: "tts-1".into(),
        backend: TtsBackendKind::Local,
    });
    let (success, code, message) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("tts_unavailable"));
    assert_eq!(message, "local NPC voice backend is unavailable");
    assert_eq!(
        harness.engine.capabilities().tts_selected,
        TtsBackendKind::Off
    );

    // With a live backend it succeeds, acks, warms, and reports the selection.
    let tts = TtsProbe::available();
    let mut harness = Builder::default()
        .voices(TtsBackendKind::Off, tts.clone())
        .build();
    harness.ready();
    let messages = harness.send(EngineCommand::SetTtsBackend {
        request_id: "tts-2".into(),
        backend: TtsBackendKind::Local,
    });
    let (success, _, message) = result(&messages);
    assert!(success);
    assert_eq!(message, "NPC voice backend set to local");
    assert_eq!(
        harness.engine.capabilities().tts_selected,
        TtsBackendKind::Local
    );
    assert_eq!(tts.warmed(), [TtsBackendKind::Local]);

    let selected = statuses(&messages)
        .into_iter()
        .find(|status| status.state == "selected")
        .expect("the HUD is told");
    assert_eq!(selected.message.as_deref(), Some("local"));
    assert_eq!(selected.backend.as_deref(), Some("local"));

    // Turning them off never needs a backend.
    let messages = harness.send(EngineCommand::SetTtsBackend {
        request_id: "tts-3".into(),
        backend: TtsBackendKind::Off,
    });
    assert!(result(&messages).0);
    assert_eq!(
        harness.engine.capabilities().tts_selected,
        TtsBackendKind::Off
    );
}

/// `server.py:594-599`: a run that *starts* on the local voice warms it at
/// construction, not inside the cast's first line. Without this the model load
/// lands in the first `submit`, and a slow enough cold start outlives the
/// floor's failsafe deadline and drops the line's audio.
#[test]
fn a_run_that_starts_on_the_local_voice_warms_it_before_the_first_line() {
    let tts = TtsProbe::available();
    let _harness = Builder::default()
        .voices(TtsBackendKind::Local, tts.clone())
        .build();
    assert_eq!(
        tts.warmed(),
        [TtsBackendKind::Local],
        "the model loads at startup, not on the first utterance"
    );

    // Cloud needs no warmup, and neither does silence.
    for selected in [TtsBackendKind::Cloud, TtsBackendKind::Off] {
        let tts = TtsProbe::available();
        let _harness = Builder::default().voices(selected, tts.clone()).build();
        assert!(tts.warmed().is_empty(), "{selected:?}");
    }
}

/// `server.py:500-512` + `860-861`: when the host's availability fallback
/// silences a configured voice, the reason is sent as a `tts`/`unavailable`
/// status right after `ready` — otherwise the player gets a mute cast with no
/// explanation. It is said once, and never for a run that asked for silence.
#[test]
fn a_silenced_voice_explains_itself_once_after_ready() {
    let mut harness = Harness {
        engine: Engine::new(
            EngineConfig {
                tts_selected: TtsBackendKind::Off,
                tts_startup_message: Some(
                    "Configured local NPC voice backend is unavailable; voices are off".to_string(),
                ),
                ..EngineConfig::default()
            },
            &seed(),
            areas(),
            catalog(),
            prompt_env(),
            Box::new(SharedCognition::default()),
            Box::new(NullTranscription),
            Box::new(TtsProbe::default()),
            Box::new(NullSight),
            Capabilities::new(true, false, false, false, false, TtsBackendKind::Off),
            (PLAYER_SPAWN, 0.0),
            0,
            0.0,
        )
        .expect("the seeded world has a player"),
        cognition: SharedCognition::default(),
        now: 0.0,
    };

    let messages = harness.ready();
    let told = statuses(&messages)
        .into_iter()
        .find(|status| status.subsystem == Subsystem::Tts)
        .expect("the player is told why the cast is mute");
    assert_eq!(told.state, "unavailable");
    assert_eq!(
        told.message.as_deref(),
        Some("Configured local NPC voice backend is unavailable; voices are off")
    );

    // Said once: the next pump repeats nothing.
    let messages = harness.poll();
    assert!(
        statuses(&messages)
            .into_iter()
            .all(|status| status.subsystem != Subsystem::Tts)
    );

    // A run that simply has no voice configured has nothing to apologize for.
    let mut harness = Builder::default().build();
    let messages = harness.ready();
    assert!(
        statuses(&messages)
            .into_iter()
            .all(|status| status.subsystem != Subsystem::Tts)
    );
}

// ------------------------------------------------------------------- sounds

/// 46. `test_player_facing_gates_the_player_hud_percept` — S7: the player is
///     subject to the identical cone test, and fails dark.
#[test]
fn the_players_facing_gates_his_own_percept_and_the_actor_is_withheld() {
    let mut harness = Builder::default().build();
    harness.ready();
    let towards_sven = yaw_towards(&harness, "sv3n1");

    harness.move_player(1, towards_sven);
    harness.npc("sv3n1", "make_sound", json!({"sound": "fart"}));
    let messages = harness.poll();

    let seen = sounds(&messages);
    assert_eq!(seen.len(), 1);
    let EngineMessage::Sound {
        sound_id,
        sound_class,
        actor_id,
        audible_distance,
        witness_ids,
        text_for_player,
        ..
    } = seen[0]
    else {
        unreachable!()
    };
    assert_eq!(sound_id, "fart");
    assert_eq!(sound_class, "body");
    assert_eq!(*audible_distance, 20.0);
    assert_eq!(text_for_player.as_deref(), Some("Sven farted."));
    assert_eq!(*actor_id, Some(ActorId::from_raw("sv3n1")));
    assert!(witness_ids.contains(&player()));

    // Turn around: the same sound, heard but not seen.
    harness.move_player(2, towards_sven + std::f64::consts::PI);
    harness.npc("sv3n1", "make_sound", json!({"sound": "fart"}));
    let messages = harness.poll();

    let heard = sounds(&messages);
    assert_eq!(heard.len(), 1);
    let EngineMessage::Sound {
        actor_id,
        witness_ids,
        recipient_ids,
        text_for_player,
        ..
    } = heard[0]
    else {
        unreachable!()
    };
    assert_eq!(text_for_player.as_deref(), Some("[You heard a big fart!]"));
    // Fail dark: an unattributed sound must not leak its actor's id.
    assert_eq!(*actor_id, None);
    assert!(!witness_ids.contains(&player()));
    assert!(recipient_ids.contains(&player()));
}

/// 47. `test_player_sound_is_rate_limited_and_confirmed` — S9.
#[test]
fn the_players_own_sound_is_confirmed_and_rate_limited() {
    let mut harness = Builder::default().build();
    harness.ready();

    let messages = harness.send(EngineCommand::PlayerSound {
        sound_id: "fart".into(),
    });
    let own = sounds(&messages);
    assert_eq!(own.len(), 1);
    let EngineMessage::Sound {
        actor_id,
        text_for_player,
        ..
    } = own[0]
    else {
        unreachable!()
    };
    // HUD confirmation even with nobody in range, or F feels broken.
    assert_eq!(text_for_player.as_deref(), Some("You farted."));
    assert_eq!(*actor_id, Some(player()));

    // Inside the 2 s cooldown: dropped silently, not queued — percepts are
    // prompt tokens, and holding F must not become a DoS on the LLM bill.
    harness.now = 1.0;
    let messages = harness.send(EngineCommand::PlayerSound {
        sound_id: "fart".into(),
    });
    assert!(sounds(&messages).is_empty());

    harness.now = 2.5;
    let messages = harness.send(EngineCommand::PlayerSound {
        sound_id: "fart".into(),
    });
    assert_eq!(sounds(&messages).len(), 1);

    // Fire-and-forget: `player_sound` never produces a command result.
    assert!(command_results(&messages).is_empty());
}

/// 48. `test_player_sound_nudges_the_nearest_witness`
#[test]
fn a_sound_nudges_the_nearest_llm_reactor_exactly_once() {
    let mut harness = Builder::default().build();
    harness.ready();
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);

    let messages = harness.send(EngineCommand::PlayerSound {
        sound_id: "fart".into(),
    });
    let EngineMessage::Sound {
        recipient_ids,
        witness_ids,
        ..
    } = sounds(&messages)[0]
    else {
        unreachable!()
    };
    assert!(
        !recipient_ids.is_empty(),
        "the seeded NPCs are in fart range"
    );

    // A percept in an inbox does nothing until that actor's turn: the nearest
    // witness (falling back to the nearest hearer) is handed the next slot.
    let nudged = harness
        .engine
        .scheduler()
        .priority_actor_id()
        .expect("somebody reacts")
        .clone();
    assert!(recipient_ids.contains(&nudged));
    let expected = witness_ids.first().unwrap_or(&recipient_ids[0]);
    assert_eq!(&nudged, expected, "the nearest one, in distance order");
}

/// 49. `test_debug_sound_rings_the_bell_without_an_actor`
#[test]
fn the_drive_mode_bell_rings_without_an_actor() {
    let mut harness = Builder::default().build();
    harness.ready();

    let messages = harness.send(EngineCommand::DebugSound {
        sound_id: "town_bell".into(),
        position_m: Vec3::new(0.0, 40.0, 140.0),
    });
    let EngineMessage::Sound {
        sound_id,
        actor_id,
        witness_ids,
        text_for_player,
        ..
    } = sounds(&messages)[0]
    else {
        unreachable!()
    };
    assert_eq!(sound_id, "town_bell");
    // World sounds are never attributed, and nothing witnesses them.
    assert_eq!(*actor_id, None);
    assert!(witness_ids.is_empty());
    assert_eq!(
        text_for_player.as_deref(),
        Some("[The town bell is ringing.]")
    );
}

#[test]
fn the_player_cannot_ring_the_bell_and_an_unknown_sound_is_only_diagnosed() {
    let mut harness = Builder::default().build();
    harness.ready();

    // `town_bell` is in the catalog but not `actor_emittable`; an unknown id is
    // indistinguishable from it, so no information leaks either way.
    for sound_id in ["town_bell", "no_such_sound"] {
        let messages = harness.send(EngineCommand::PlayerSound {
            sound_id: sound_id.into(),
        });
        assert!(sounds(&messages).is_empty());
        assert!(command_results(&messages).is_empty());
        assert!(
            messages.iter().any(
                |m| matches!(m, EngineMessage::Diagnostic(line) if line.contains("player-emittable"))
            ),
            "{messages:#?}"
        );
    }
}

/// `features/rats.md` M2: the boil's single crossing into the sim. Identical to
/// the drive-mode bell above in everything but the name — which is the point,
/// since a shipped feature should not ride in on the debug verb. Nobody poured
/// the rats, so the percept is unattributed however the hearers are facing, and
/// it reaches the inboxes of exactly those inside the row's 12 m.
#[test]
fn a_boil_pours_rats_into_the_inboxes_in_range() {
    let mut harness = Builder::default().build();
    harness.ready();

    let messages = harness.send(EngineCommand::WorldSound {
        sound_id: "rat_swarm".into(),
        position_m: PLAYER_SPAWN,
    });
    let EngineMessage::Sound {
        sound_id,
        actor_id,
        witness_ids,
        recipient_ids,
        text_for_player,
        ..
    } = sounds(&messages)[0]
    else {
        unreachable!()
    };
    let heard = "[Rats — far too many of them — are pouring through the street here.]";
    assert_eq!(sound_id, "rat_swarm");
    assert_eq!(*actor_id, None, "a swarm has no author");
    assert!(witness_ids.is_empty(), "and so nothing witnesses it");
    assert_eq!(text_for_player.as_deref(), Some(heard));

    // The seeded NPCs stand a few metres off the player's spawn, well inside
    // the row's 12 m — each one is holding the line for their next turn.
    let npcs: Vec<ActorId> = recipient_ids
        .iter()
        .filter(|id| **id != player())
        .cloned()
        .collect();
    assert!(!npcs.is_empty(), "somebody is standing in the boil");
    let world = harness.engine.world_mut();
    for id in &npcs {
        assert_eq!(world.characters[id].inbox(), [heard.to_string()]);
    }

    // No new lane, no new verb: an audible sound already takes the priority
    // one, so whoever is standing in it reacts on their next turn.
    let nudged = harness
        .engine
        .scheduler()
        .priority_actor_id()
        .expect("somebody reacts to a boil");
    assert!(npcs.contains(nudged));
}

/// A world sound nobody can name is a diagnostic, not a fault — a typo in a
/// caller must not abort the engine — and the diagnostic says which path asked.
#[test]
fn an_unknown_world_sound_is_only_diagnosed() {
    let mut harness = Builder::default().build();
    harness.ready();

    let messages = harness.send(EngineCommand::WorldSound {
        sound_id: "no_such_sound".into(),
        position_m: PLAYER_SPAWN,
    });
    assert!(sounds(&messages).is_empty());
    assert!(command_results(&messages).is_empty());
    assert!(
        messages.iter().any(|message| matches!(
            message,
            EngineMessage::Diagnostic(line)
                if line.contains("world_sound") && line.contains("no_such_sound")
        )),
        "{messages:#?}"
    );
}

#[test]
fn a_silent_world_emits_no_sounds_at_all() {
    let mut harness = Builder::default().silent_world().build();
    harness.ready();

    let messages = harness.send(EngineCommand::PlayerSound {
        sound_id: "fart".into(),
    });
    assert!(sounds(&messages).is_empty());

    let messages = harness.send(EngineCommand::DebugSound {
        sound_id: "town_bell".into(),
        position_m: Vec3::new(0.0, 40.0, 140.0),
    });
    assert!(sounds(&messages).is_empty());

    // …and a boiling colony is as silent as the bell.
    let messages = harness.send(EngineCommand::WorldSound {
        sound_id: "rat_swarm".into(),
        position_m: PLAYER_SPAWN,
    });
    assert!(sounds(&messages).is_empty());
}

// ------------------------------------------------------- scheduler plumbing

#[test]
fn the_turn_stream_only_runs_when_there_is_cognition_to_run_it() {
    // No LLM: the scheduler never starts, and nothing is ever asked.
    let mut harness = Builder::default().fake().build();
    for _ in 0..3 {
        harness.poll();
    }
    assert_eq!(harness.engine.scheduler().in_flight_actor_id(), None);

    // With cognition, the first poll submits Sven's turn (roster order) and the
    // second applies it — one request in flight, ever.
    let mut harness = Builder::default().fake().llm().build();
    let messages = harness.poll();
    assert_eq!(
        harness.engine.scheduler().in_flight_actor_id(),
        Some(&ActorId::from_raw("sv3n1"))
    );
    assert!(
        statuses(&messages)
            .into_iter()
            .any(|status| status.state == "thinking")
    );

    let messages = harness.poll();
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, EngineMessage::PromptExchange { .. })),
        "every exchange is archived, successes and failures alike"
    );
    assert!(
        statuses(&messages)
            .into_iter()
            .any(|status| status.state == "idle")
    );
}

/// A run with no transcription backend at all (the headless default) still
/// answers the microphone rather than stranding the game's pending request —
/// and, crucially, it never leaves a player hold behind that would stall the
/// cast forever. The router's own behavior lives in `speech_router_tests.rs`.
#[test]
fn a_deaf_engine_refuses_recordings_and_frees_the_floor() {
    let mut harness = Builder::default().build();
    harness.ready();

    harness.send_all(vec![
        EngineCommand::PlayerAudioBegin {
            wav_basename: "utterance.wav".into(),
            sample_rate: 24_000,
        },
        EngineCommand::PlayerAudioChunk {
            wav_basename: "utterance.wav".into(),
            seq: 0,
            samples: Arc::from(vec![0i16; 8].into_boxed_slice()),
        },
    ]);
    // The microphone *does* hold the floor while it streams (that is the point),
    // but the hold is rolling and self-expiring.
    assert!(harness.engine.floor_busy(harness.now));
    harness.now = cathedral_sim::FLOOR_PLAYER_CHUNK_HOLD_SECONDS + 0.01;
    assert!(!harness.engine.floor_busy(harness.now));

    let messages = harness.send(EngineCommand::PlayerRecording {
        request_id: "rec-1".into(),
        wav_basename: "utterance.wav".into(),
        stt_backend: SttBackendKind::Cloud,
        position_m: PLAYER_SPAWN,
        spatial_seq: 1,
    });
    let (success, code, _) = result(&messages);
    assert!(!success);
    assert_eq!(code.as_deref(), Some("stt_unavailable"));
    assert!(speeches(&messages).is_empty(), "nothing was ever said");
    assert!(!harness.engine.floor_busy(harness.now));
}

#[test]
fn the_speech_router_carries_the_configured_grace_window() {
    // Clamped by the engine, carried by the router: the parked-recording window.
    let router = SpeechRouter::new(0.05);
    assert_eq!(router.stt_stream_grace_seconds(), 0.05);
    assert_eq!(router.active_stream_count(), 0);
    assert_eq!(router.parked_count(), 0);
}

/// The event id of the one speech message in `messages`.
fn speech_event_id(messages: &[EngineMessage]) -> SpeechEventId {
    match speeches(messages).first().expect("a speech was emitted") {
        EngineMessage::Speech { event_id, .. } => event_id.clone(),
        _ => unreachable!(),
    }
}

// ------------------------------------------------------------- the watch (M10)

/// The host is told whom to sample the player's sight of while somebody in
/// the city is on a live errand, and told again, with nobody, once it is
/// over. A sample is kept at command time, with nothing to answer and no
/// watch under way to break, and is forgotten with the one it was of.
#[test]
fn the_things_channel_names_whom_to_watch_while_an_errand_is_live() {
    let mut harness = Builder::default().build();
    harness.ready();
    let sven = ActorId::from_raw("sv3n1");
    let world = harness.engine.world_mut();
    let now = world.current_time.expect("a clock").game_days();
    let item = world.characters[&sven].holds()[0].clone();
    world.things.errands.push(cathedral_sim::things::Errand {
        actor: sven.clone(),
        item,
        from: "dev_shelf".into(),
        to: "dev_desk".into(),
        warned: None,
        watched: None,
        due: now + 1.0,
        ends: now + 1.5,
    });
    let watch = |messages: &[EngineMessage]| {
        messages.iter().find_map(|message| match message {
            EngineMessage::Things { watch, .. } => Some(watch.clone()),
            _ => None,
        })
    };
    assert_eq!(
        watch(&harness.poll()),
        None,
        "not due: nothing to say, nothing sent"
    );

    harness.engine.world_mut().things.errands[0].due = now;
    assert_eq!(watch(&harness.poll()), Some(Some(sven.clone())));
    let sighted = harness.send(EngineCommand::PlayerSight {
        actor_id: sven.clone(),
        sighting: Sighting::Seen,
    });
    assert!(command_results(&sighted).is_empty(), "fire-and-forget");
    assert_eq!(watch(&sighted), None, "unchanged, so not sent again");
    assert_eq!(
        harness.engine.world().things.sight,
        Some((sven.clone(), Sighting::Seen))
    );

    harness.engine.world_mut().things.errands[0].ends = now;
    let over = harness.poll();
    assert_eq!(
        watch(&over),
        Some(None),
        "the errand lapsed, and nobody is to be watched"
    );
    assert_eq!(harness.engine.world().things.sight, None);
    assert_eq!(watch(&harness.poll()), None, "and that is said once");
}

// ---------------------------------------------- body pockets (extra_pockets.md)

/// Put one apple and one spark in the player's hands, both palmable.
fn give_the_player_something_palmable(engine: &mut Engine) {
    let world = engine.world_mut();
    world.add_item(cathedral_sim::Item::new(ItemId::from_raw("appl1"), "apple"));
    world.add_item(cathedral_sim::Item::new(ItemId::from_raw("sprk1"), "spark"));
    let player = world
        .characters
        .get_mut(&player())
        .expect("the seeded world has a player");
    player.state.holds.push(ItemId::from_raw("appl1"));
    player.state.holds.push(ItemId::from_raw("sprk1"));
}

/// The player's own inventory verbs go through the same `apply_action` the cast
/// uses, and the pockets they fill cross on the public snapshot.
#[test]
fn the_players_pocket_commands_apply_and_reach_the_snapshot() {
    let mut harness = Builder::default().build();
    harness.ready();
    give_the_player_something_palmable(&mut harness.engine);

    let messages = harness.send(EngineCommand::PlayerPocket {
        request_id: "r1".into(),
        item_id: ItemId::from_raw("sprk1"),
        slot: cathedral_sim::BodySlot::Mouth,
    });
    let (success, error, line) = result(&messages);
    assert!(success, "{error:?} {line}");
    assert_eq!(line, "Player pockets the wet spark (mouth)");

    // The snapshot carries the slot and the (restamped) stack it rides.
    let snapshot = snapshot_of(&messages).expect("pocketing republishes the world");
    let pockets = snapshot
        .actors
        .iter()
        .find(|actor| actor.id == player())
        .map(|actor| actor.pockets.clone())
        .unwrap_or_default();
    assert_eq!(pockets.len(), 1);
    assert_eq!(pockets[0].0, cathedral_sim::BodySlot::Mouth);
    let wet = pockets[0].1.clone();

    // Swallowing it queues the gut and leaves the mouth empty.
    let messages = harness.send(EngineCommand::PlayerSwallow {
        request_id: "r2".into(),
        item_id: wet,
    });
    let (success, error, line) = result(&messages);
    assert!(success, "{error:?} {line}");
    assert_eq!(line, "Player swallows the wet spark");
    assert!(
        harness.engine.world().characters[&player()]
            .pockets()
            .is_empty()
    );

    // Nothing rides below, so `expel` refuses — with the model-visible code.
    let messages = harness.send(EngineCommand::PlayerExpel {
        request_id: "r3".into(),
    });
    let (success, error, message) = result(&messages);
    assert!(!success);
    assert_eq!(error.as_deref(), Some("nothing_to_expel"));
    assert_eq!(message, "nothing rides in your lower slots");
}

/// What the player does with his own body is the cast's business too: the
/// neighbour standing in front of him is told what went where, and the woman
/// across the square gets only the motion (`extra_pockets.md` M2).
#[test]
fn the_players_pocketing_below_is_witnessed_at_arms_length() {
    let mut harness = Builder::default().build();
    harness.ready();
    give_the_player_something_palmable(&mut harness.engine);

    // Sven stands at arm's length; Ilse watches from the far side of the square.
    let sven = ActorId::from_raw("sv3n1");
    let ilse = ActorId::from_raw("k0fb1");
    for (actor_id, x) in [(&sven, 0.5), (&ilse, 12.0)] {
        harness
            .engine
            .world_mut()
            .characters
            .get_mut(actor_id)
            .expect("the demo seed has this character")
            .state
            .position_m = PLAYER_SPAWN + Vec3::new(x, 0.0, 0.0);
    }

    let messages = harness.send(EngineCommand::PlayerPocket {
        request_id: "r1".into(),
        item_id: ItemId::from_raw("appl1"),
        slot: cathedral_sim::BodySlot::Butt,
    });
    let (success, error, line) = result(&messages);
    assert!(success, "{error:?} {line}");
    assert_eq!(line, "Player pockets the apple (butt)");

    fn heard(engine: &Engine, actor_id: &ActorId) -> String {
        engine.world().characters[actor_id]
            .inbox()
            .last()
            .cloned()
            .unwrap_or_default()
    }
    assert!(
        heard(&harness.engine, &sven)
            .ends_with("hitched up their clothes and pushed an apple up their arse"),
        "the man in front of him saw it plainly: {}",
        heard(&harness.engine, &sven)
    );
    assert!(
        heard(&harness.engine, &ilse)
            .ends_with("slipped something out of sight beneath their clothes"),
        "twelve metres away it is only a motion: {}",
        heard(&harness.engine, &ilse)
    );

    // Being seen is the only thing that happened to it: an empty cavity leaves
    // no mark, so the apple rides below exactly as it was carried in.
    let pocketed = harness.engine.world().characters[&player()]
        .pocket_snapshot()
        .first()
        .cloned()
        .expect("it rides below")
        .1;
    let item = &harness.engine.world().items[&pocketed];
    assert_eq!(item.metadata.get("condition"), None);

    // And the man who watched it gets the next turn, rather than finishing his
    // sentence about fish: a percept alone would wait for the idle rotation.
    assert_eq!(
        harness.engine.scheduler().priority_actor_id(),
        Some(&sven),
        "the witness at arm's length was handed the priority slot"
    );

    // Taking it out again is the same act in reverse, and reads as bluntly.
    let messages = harness.send(EngineCommand::PlayerRetrieve {
        request_id: "r2".into(),
        item_id: ItemId::from_raw("appl1"),
    });
    let (success, error, line) = result(&messages);
    assert!(success, "{error:?} {line}");
    assert!(
        heard(&harness.engine, &sven).ends_with("pulled an apple out of their arse"),
        "{}",
        heard(&harness.engine, &sven)
    );
    assert_eq!(harness.engine.scheduler().priority_actor_id(), Some(&sven));
}

/// A cheeked coin is the sly act the cutpurse defence is built on, so it buys
/// no turn of anybody's attention — only the lower slots do
/// (`extra_pockets.md` M2, the reaction nudge).
#[test]
fn cheeking_something_nudges_nobody() {
    let mut harness = Builder::default().build();
    harness.ready();
    give_the_player_something_palmable(&mut harness.engine);
    harness
        .engine
        .world_mut()
        .characters
        .get_mut(&ActorId::from_raw("sv3n1"))
        .expect("the demo seed has Sven")
        .state
        .position_m = PLAYER_SPAWN + Vec3::new(1.0, 0.0, 0.0);

    let messages = harness.send(EngineCommand::PlayerPocket {
        request_id: "r1".into(),
        item_id: ItemId::from_raw("sprk1"),
        slot: cathedral_sim::BodySlot::Mouth,
    });
    let (success, error, line) = result(&messages);
    assert!(success, "{error:?} {line}");
    // Seen, and said so — but not worth dropping what you were doing for.
    assert!(
        harness.engine.world().characters[&ActorId::from_raw("sv3n1")]
            .inbox()
            .iter()
            .any(|line| line.contains("slipped a spark into their mouth"))
    );
    assert_eq!(harness.engine.scheduler().priority_actor_id(), None);
}

/// The poop clock end to end (`extra_pockets.md` M3): a meal, then a gut that
/// lands on the game clock, an urgency that ramps while it rides, and an
/// `expel` that clears both.
#[test]
fn the_gut_forms_a_stool_on_the_clock_and_expel_clears_the_urgency() {
    // One game day per 60 real seconds: the gut's three-game-hour floor is 7.5 s
    // away, its spread another 7.5, and the urgency ramp is 5.
    let clock = WorldClock::new(60.0, Office::Dayspring, 0, 0.05);
    let mut engine = Engine::new(
        EngineConfig {
            clock,
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");
    engine.poll(0.0, Vec::new());
    give_the_player_something_palmable(&mut engine);

    let messages = engine.poll(
        1.0,
        vec![EngineCommand::PlayerEat {
            request_id: "eat".into(),
            item_id: ItemId::from_raw("appl1"),
        }],
    );
    let (success, error, line) = result(&messages);
    assert!(success, "{error:?} {line}");
    assert_eq!(line, "Player eats the apple");
    assert_eq!(engine.world().characters[&player()].state.gut.len(), 1);

    // Nothing has landed yet at two game hours.
    engine.poll(6.0, Vec::new());
    assert!(
        engine.world().characters[&player()].pockets().is_empty(),
        "the gut has a floor of three game hours"
    );

    // Past the floor and the whole spread: it lands, and the host is told.
    let messages = engine.poll(17.0, Vec::new());
    let digested: Vec<&EngineMessage> = messages
        .iter()
        .filter(
            |message| matches!(message, EngineMessage::WorldEvent { kind, .. } if kind == "digest"),
        )
        .collect();
    assert_eq!(digested.len(), 1, "{messages:#?}");
    let player_character = &engine.world().characters[&player()];
    assert!(player_character.state.gut.is_empty());
    let (slot, stool) = player_character
        .pocket_snapshot()
        .first()
        .cloned()
        .expect("the gut has done its work");
    assert_eq!(slot, cathedral_sim::BodySlot::Butt);
    assert_eq!(engine.world().items[&stool].kind.as_str(), "poop");
    // The player is never prompted, so the news is the world event above, not an
    // inbox line — `notify_percept` drops everything a scheduler never drains.
    assert!(player_character.inbox().is_empty());
    let urgency = |engine: &Engine| {
        engine.world().characters[&player()]
            .state
            .statuses
            .get(&cathedral_sim::StatusKind::Urgency)
            .copied()
    };
    assert_eq!(urgency(&engine), Some(0.0), "the ramp starts at nothing");

    // Half the ramp later the pressure shows, quantized to sixteenths.
    engine.poll(20.0, Vec::new());
    let ramped = urgency(&engine).expect("urgency rides while a stool does");
    assert!(ramped > 0.0 && ramped <= 1.0, "urgency is {ramped}");
    assert_eq!(ramped * 16.0, (ramped * 16.0).round(), "quantized");

    // A forced value outranks the ramp for as long as it stands…
    engine.poll(
        20.1,
        vec![EngineCommand::DebugSetStatus {
            name: "Player".into(),
            kind: cathedral_sim::StatusKind::Urgency,
            value: 1.0,
        }],
    );
    assert_eq!(urgency(&engine), Some(1.0), "the poke outranks the clock");
    // …and giving it back picks the ramp up where it was: the anchor keeps
    // being stamped underneath, so the two hours do not start over.
    engine.poll(
        20.2,
        vec![EngineCommand::DebugSetStatus {
            name: "Player".into(),
            kind: cathedral_sim::StatusKind::Urgency,
            value: 0.0,
        }],
    );
    let resumed = urgency(&engine).expect("the clock owns the key again");
    assert!(
        (ramped..1.0).contains(&resumed),
        "the ramp resumed at {resumed}, not at {ramped}"
    );

    let messages = engine.poll(
        21.0,
        vec![EngineCommand::PlayerExpel {
            request_id: "void".into(),
        }],
    );
    let (success, error, line) = result(&messages);
    assert!(success, "{error:?} {line}");
    assert_eq!(line, "Player relieves themself where they stand");
    assert!(!engine.world().items.contains_key(&stool));
    assert!(engine.world().characters[&player()].pockets().is_empty());

    // The status clears on the next digest, with the stool gone.
    engine.poll(22.0, Vec::new());
    assert_eq!(urgency(&engine), None);
}

/// `npc_bodies.md` §8 meets the poop clock: a forced `urgency` has to outlive
/// the poll that wrote it.
///
/// `digest` runs at the end of every single poll, and its second pass owns the
/// whole `urgency` key — it removes it from everyone not carrying a stool. So a
/// value written by `DebugSetStatus` was deleted a millisecond later, in that
/// same poll, and the drive-mode `status` action and `cathedral-headless
/// --status` silently did nothing for the one kind whose documentation
/// (`CATHEDRAL_DRIVE.md`, and the flag's own help: "this only forces it") says
/// they do. Forcing `0` is the way back: the clock owns the key again.
#[test]
fn a_forced_urgency_outlives_the_poop_clock_and_is_given_back_at_zero() {
    let mut harness = Builder::default().build();
    harness.ready();
    let ilse = ActorId::from_raw("k0fb1");
    let urgency = |engine: &Engine| {
        engine.world().characters[&ilse]
            .state
            .statuses
            .get(&cathedral_sim::StatusKind::Urgency)
            .copied()
    };
    // The *last* snapshot of a poll is what the host ends up rendering: the
    // poke flushes one of its own, and the digest below may publish another.
    let published = |messages: &[EngineMessage]| {
        messages
            .iter()
            .rev()
            .find_map(|message| match message {
                EngineMessage::Snapshot(snapshot) => Some(snapshot),
                _ => None,
            })
            .expect("the poke bumps the world revision")
            .actors
            .iter()
            .find(|actor| actor.id == ilse)
            .expect("Ilse is in the snapshot")
            .statuses
            .iter()
            .find(|(kind, _)| *kind == cathedral_sim::StatusKind::Urgency)
            .map(|(_, value)| *value)
    };

    let messages = harness.send(EngineCommand::DebugSetStatus {
        name: "Ilse".into(),
        kind: cathedral_sim::StatusKind::Urgency,
        value: 1.0,
    });
    assert_eq!(urgency(&harness.engine), Some(1.0));
    assert_eq!(published(&messages), Some(1.0), "{messages:#?}");

    // Ilse carries no stool, so every later poll is exactly the one that used
    // to wipe the poke.
    harness.poll();
    harness.poll();
    assert_eq!(urgency(&harness.engine), Some(1.0), "a forced status holds");

    // …and forcing zero hands the key straight back to the clock, which removes
    // it again from a woman with clean breeches.
    harness.send(EngineCommand::DebugSetStatus {
        name: "Ilse".into(),
        kind: cathedral_sim::StatusKind::Urgency,
        value: 0.0,
    });
    assert_eq!(urgency(&harness.engine), None);
    harness.poll();
    assert_eq!(urgency(&harness.engine), None);
}

/// `law_and_order.md` M5b: the hold ceiling is a **soft-lock guard**, not a
/// sentence, so it must never empty the room the Stone House exists to fill.
///
/// `Custody::seed_inmate` stamps `committed_at: Some(0.0)`, so without the
/// `!record.authored` term in `Engine::tick_custody` every one of the eight the
/// city was already holding is freed with *"the keeper wants the room"* six real
/// minutes into every single run — the whole milestone looking like it works and
/// then silently deleting itself, which is exactly the failure the M4 drive run
/// caught once already. The cap still fires for somebody the law actually put
/// there, which is the case it was written for.
#[test]
fn the_hold_ceiling_frees_an_arrest_and_never_the_authored_cell() {
    let mut harness = Builder::default().build();
    harness.ready();

    let gaol = cathedral_sim::custody::Station {
        place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
        name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
        point: Vec3::new(0.0, WALK_Y, 111.0),
        stone_house: true,
    };
    let inmate = ActorId::from_raw("cb947");
    let arrested = ActorId::from_raw("sv3n1");
    {
        let world = harness.engine.world_mut();
        world.custody.seed_inmate(inmate.clone(), gaol.clone());
        world.custody.seize(
            arrested.clone(),
            ActorId::from_raw("k0fb1"),
            None,
            gaol.clone(),
            0.0,
        );
        world.custody.commit(&arrested, 0.0);
    }

    // Well inside the ceiling: both still held.
    harness.now = cathedral_sim::custody::STONE_HOUSE_HOLD_SECONDS - 1.0;
    harness.poll();
    assert!(harness.engine.world().custody.holds(&inmate));
    assert!(harness.engine.world().custody.holds(&arrested));

    // Past it: the arrest drains, the standing population does not.
    harness.now = cathedral_sim::custody::STONE_HOUSE_HOLD_SECONDS + 1.0;
    harness.poll();
    assert!(
        !harness.engine.world().custody.holds(&arrested),
        "the ceiling is a real backstop for somebody the law put here"
    );
    assert!(
        harness.engine.world().custody.holds(&inmate),
        "the eight are the standing population, not an arrest waiting out a clock"
    );

    // And far past it, still: this is not a slow leak either.
    harness.now = cathedral_sim::custody::STONE_HOUSE_HOLD_SECONDS * 5.0;
    harness.poll();
    assert!(harness.engine.world().custody.holds(&inmate));
    assert!(harness.engine.world().custody.is_confined(&inmate));
}

/// `law_and_order.md` M5c: **confiscation is narrow — only `WardNotice.taken`.**
/// M3.5 already models the specific stolen thing and returning it settles the
/// word by itself, so the gaol taking it back is the same fact arriving by the
/// other road. A general inventory sweep is a rage mechanic and it would fight
/// the offer machinery the fee is paid through, so the bread and the coins stay
/// exactly where they were — which is also what keeps *paying* possible.
#[test]
fn commitment_takes_the_named_thing_and_nothing_else() {
    // A real nav, because arriving is `custody::follow_escorts` inside
    // `tick_movement` — the same path a compliant walk to a station ends in.
    let mut engine = Engine::new(
        EngineConfig {
            nav: Some(real_nav()),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");

    let thief = ActorId::from_raw("cb947");
    let officer = ActorId::from_raw("k0fb1");
    let knife = ItemId::from_raw("knife");
    let bread = ItemId::from_raw("loaf");
    {
        let world = engine.world_mut();
        world.add_item(cathedral_sim::Item::new(knife.clone(), "knife"));
        world.add_item(cathedral_sim::Item::new(bread.clone(), "bread"));
        world.characters.get_mut(&thief).unwrap().state.holds = vec![knife.clone(), bread.clone()];
        let notice = world
            .notices
            .raise(
                "a stranger in a grey hood".into(),
                "took a knife off the board".into(),
                None,
                None,
                None,
                officer.clone(),
                Some(thief.clone()),
                None,
                Some(knife.clone()),
            )
            .expect("the ward has room for one word");
        let gaol = cathedral_sim::custody::Station {
            place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
            name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
            // The keeper is standing in it, which is what a station is: the
            // escort walks the prisoner to their shoulder and that is arrival.
            point: world.characters[&officer].position_m(),
            stone_house: true,
        };
        world
            .custody
            .seize(thief.clone(), officer.clone(), Some(notice), gaol, 0.0);
    }
    // The escort walks them to the officer's shoulder and commits on the very
    // first pump — the station point *is* where the keeper stands — so the
    // arrival is announced in poll zero, not the one after it.
    let mut arrival = engine.poll(0.0, Vec::new());
    arrival.extend(engine.poll(1.0, Vec::new()));

    let world = engine.world();
    assert!(
        world.custody.is_confined(&thief),
        "they walked in and the escort ended"
    );
    assert_eq!(
        world.characters[&thief].holds(),
        std::slice::from_ref(&bread),
        "exactly the named thing is lifted; the bread is theirs and stays theirs"
    );
    assert!(
        world.characters[&officer].holds().contains(&knife),
        "and it is held by the keeper, not voided into the building"
    );

    // Booked as a description and never a name — nobody in this city knows them.
    let inbox = world.characters[&officer].inbox().to_vec();
    assert!(
        inbox
            .iter()
            .any(|line| line.contains("book as a stranger in a grey hood")),
        "the keeper's book reads the ward's own words: {inbox:?}"
    );
    assert!(
        !inbox.iter().any(|line| line.contains("Conny")),
        "and never their name: {inbox:?}"
    );
    // The gaol door, the one door in the city that is a door (M5c). The sim
    // emits `commit` only for the Stone House — a gate arch has no leaf to shut
    // — so the host needs no station test of its own to cue it.
    assert!(
        arrival.iter().any(
            |message| matches!(message, EngineMessage::WorldEvent { kind, .. } if kind == "commit")
        ),
        "arriving is a world event the host can put a sound on: {:?}",
        arrival
            .iter()
            .filter_map(|message| match message {
                EngineMessage::WorldEvent { kind, .. } => Some(kind.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
    );

    // And the sentence is stated in the city's own clock, not in seconds.
    let record = world.custody.get(&thief).unwrap();
    assert!(
        record.sentence_office.is_some(),
        "the Stone House says a bell out loud"
    );
    assert!(
        world.characters[&thief]
            .inbox()
            .iter()
            .any(|line| line.contains("you go at")),
        "and the prisoner was told it: {:?}",
        world.characters[&thief].inbox()
    );
}

/// `law_and_order.md` M4: the station walk is always live. The intent the
/// seizure lays can die with the delivery half-done — its budget burns down
/// through conversation holds, and the closing chase overwrites it with a
/// Person-follow that ends at the grab — and the ladder deliberately stands an
/// escort with no intent rather than let the lower rungs walk him away. So the
/// custody poll re-aims an intent-less escort at the station, stands down
/// while the chase latch holds (that walk aims at the prisoner on purpose),
/// and takes over again the poll after a hand lands.
#[test]
fn the_custody_poll_relays_a_dead_station_intent_and_never_fights_the_chase() {
    let mut engine = Engine::new(
        EngineConfig {
            nav: Some(real_nav()),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");

    let prisoner = ActorId::from_raw("cb947");
    let officer = ActorId::from_raw("k0fb1");
    // Far enough that the escort cannot arrive during this test, so the record
    // stays in charge throughout.
    let station_point = Vec3::new(0.0, WALK_Y, 300.0);
    {
        let world = engine.world_mut();
        let gaol = cathedral_sim::custody::Station {
            place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
            name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
            point: station_point,
            stone_house: true,
        };
        world
            .custody
            .seize(prisoner.clone(), officer.clone(), None, gaol, 0.0);
        // No intent laid — exactly the post-expiry / post-grab state.
        assert!(world.characters[&officer].state.intent.is_none());
    }

    engine.poll(0.0, Vec::new());
    match &engine.world().characters[&officer].state.intent {
        Some(intent) => match &intent.target {
            cathedral_sim::IntentTarget::Place { point, .. } => assert!(
                point.distance(station_point) < 1.0,
                "the re-laid walk aims at the station, not {point:?}"
            ),
            other => panic!("expected a Place intent at the station, got {other:?}"),
        },
        None => panic!("the custody poll re-aims an intent-less escort at the station"),
    }

    // While the chase latch is set the re-lay stands down: that walk aims at
    // the prisoner on purpose, and a station intent would overwrite it.
    {
        let world = engine.world_mut();
        world.characters.get_mut(&officer).unwrap().state.intent = None;
        world.custody.get_mut(&prisoner).unwrap().closing = true;
    }
    engine.poll(1.0, Vec::new());
    assert!(
        engine.world().characters[&officer].state.intent.is_none(),
        "no station walk is laid over a live chase"
    );

    // The grab ends the chase and clears the latch; the next poll re-aims.
    engine.world_mut().custody.grab(&prisoner, officer.clone());
    engine.poll(2.0, Vec::new());
    match &engine.world().characters[&officer].state.intent {
        Some(intent) => match &intent.target {
            cathedral_sim::IntentTarget::Place { point, .. } => assert!(
                point.distance(station_point) < 1.0,
                "after the hand lands the escort re-aims at the station, not {point:?}"
            ),
            other => panic!("expected a Place intent at the station, got {other:?}"),
        },
        None => panic!("the grab cleared the latch, so the next poll re-aims"),
    }
}

/// M5d: the fifth door, and the one that costs. Confinement here is a keeper at
/// a threshold — the Stone House's own lock is broken, which is Ede Clove's
/// authored goal — so walking out is possible, and it compounds into the same
/// unanswerable word the struggle raises: no `wronged`, no `taken`, so no
/// restitution can reach it and only a law officer's `settle_notice` ever ends
/// it. That is what closes the "you could have just paid the fee" door.
#[test]
fn walking_out_of_the_cell_buys_a_word_no_payment_answers() {
    let mut harness = Builder::default().build();
    harness.ready();

    let prisoner = ActorId::from_raw("cb947");
    let officer = ActorId::from_raw("k0fb1");
    let cell = {
        let world = harness.engine.world_mut();
        let cell = world.characters[&prisoner].position_m();
        let gaol = cathedral_sim::custody::Station {
            place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
            name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
            point: cell,
            stone_house: true,
        };
        world
            .custody
            .seize(prisoner.clone(), officer.clone(), None, gaol, 0.0);
        world.custody.commit(&prisoner, 0.0);
        cell
    };
    let live_before = harness.engine.world().notices.live().len();

    // Standing at the back wall is not leaving — this is why the roam is the
    // leash and not the four-metre arrival radius.
    harness
        .engine
        .world_mut()
        .characters
        .get_mut(&prisoner)
        .unwrap()
        .state
        .position_m = Vec3::new(cell.x + 5.0, cell.y, cell.z);
    harness.now = 1.0;
    harness.poll();
    assert!(
        harness.engine.world().custody.holds(&prisoner),
        "still inside"
    );

    // Out through the doorway, and the ward hears of it.
    harness
        .engine
        .world_mut()
        .characters
        .get_mut(&prisoner)
        .unwrap()
        .state
        .position_m = Vec3::new(cell.x + 12.0, cell.y, cell.z);
    harness.now = 2.0;
    harness.poll();

    let word = {
        let world = harness.engine.world();
        assert!(!world.custody.holds(&prisoner), "nobody's hand is on them");
        assert_eq!(world.notices.live().len(), live_before + 1);
        world.notices.live().last().unwrap().clone()
    };
    assert_eq!(word.accused.as_ref(), Some(&prisoner));
    assert!(
        word.wronged.is_none() && word.taken.is_none(),
        "structurally unanswerable by restitution: {word:?}"
    );
    // The proof of that, rather than the assertion of it: the two settlements
    // no verb can reach both come up empty.
    assert!(
        cathedral_sim::notices::settle_on_return(
            harness.engine.world_mut(),
            &prisoner,
            &officer,
            &ItemId::from_raw("anything"),
        )
        .is_empty(),
        "no returned thing answers a word that names none"
    );
    // …and the one door that does is a person choosing it.
    assert!(
        harness.engine.world_mut().notices.settle(word.id).is_some(),
        "only the law can end this one"
    );
}

/// M5c: *"the sentence is stated in the game's own clock — 'you go at
/// Lamplight' — because everything else in the sim is."* So it has to be true:
/// the bell that was named is the bell that frees you, and the six-minute
/// ceiling is only the backstop for a bell that is 8.5 real minutes off.
///
/// Both doors are here because whichever comes first must win — a diegetic
/// promise the ceiling silently pre-empted would be a lie, and a ceiling the
/// bell could outlast would be a soft-lock.
#[test]
fn the_sentence_is_the_next_bell_and_the_ceiling_catches_the_far_ones() {
    // A near bell: 60 real seconds per game day makes every office a few real
    // seconds away, so the promise comes due long before the ceiling.
    let mut engine = Engine::new(
        EngineConfig {
            clock: WorldClock::new(60.0, Office::Watch, 0, 0.05),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");
    engine.poll(0.0, Vec::new());

    let prisoner = ActorId::from_raw("cb947");
    let officer = ActorId::from_raw("k0fb1");
    let gaol = |point: Vec3| cathedral_sim::custody::Station {
        place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
        name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
        point,
        stone_house: true,
    };
    let cell = engine.world().characters[&prisoner].position_m();
    {
        let world = engine.world_mut();
        world
            .custody
            .seize(prisoner.clone(), officer.clone(), None, gaol(cell), 0.0);
    }
    // Commit through the engine's own path, so the bell is stamped the way a
    // real arrival stamps it.
    engine
        .world_mut()
        .characters
        .get_mut(&prisoner)
        .unwrap()
        .state
        .position_m = cell;
    engine.poll(0.5, Vec::new());
    engine.world_mut().custody.commit(&prisoner, 0.5);
    // The stamp happens in `announce_commitment`; do it the same way the escort
    // does, by asking the engine to say the arrival out loud.
    let office = engine
        .world()
        .current_time
        .expect("the clock is running")
        .next_bell()
        .0;
    {
        let world = engine.world_mut();
        let record = world.custody.get_mut(&prisoner).unwrap();
        record.sentence_office = Some(office);
        record.sentence_due_game_days = Some(
            world
                .current_time
                .expect("the clock is running")
                .next_bell()
                .1,
        );
    }

    // Well before the bell — and well before the ceiling — they are still kept.
    engine.poll(1.0, Vec::new());
    assert!(engine.world().custody.holds(&prisoner));

    // The bell rings, far inside the six minutes, and the promise is kept.
    engine.poll(60.0, Vec::new());
    assert!(
        !engine.world().custody.holds(&prisoner),
        "the sentence was stated in the city's clock, so the city's clock ends it"
    );
    assert!(
        engine.world().characters[&prisoner]
            .inbox()
            .iter()
            .any(|line| line.contains("your time is served")),
        "and they are told why: {:?}",
        engine.world().characters[&prisoner].inbox()
    );

    // The other half: with no bell stamped at all — a gate arch, where the
    // honest answer is "when the keeper says" — the real-time ceiling is the
    // only door, and it still closes.
    let mut harness = Builder::default().build();
    harness.ready();
    harness.engine.world_mut().custody.seize(
        prisoner.clone(),
        officer.clone(),
        None,
        gaol(cell),
        0.0,
    );
    harness.engine.world_mut().custody.commit(&prisoner, 0.0);
    harness.now = cathedral_sim::custody::STONE_HOUSE_HOLD_SECONDS + 1.0;
    harness.poll();
    assert!(
        !harness.engine.world().custody.holds(&prisoner),
        "no promise was made, so the ceiling is the whole of it"
    );
}

/// M4c's dead-man timer is a **floor** under a provider outage, not a fuse on a
/// fresh arrest — and for a long time it was the second, because nothing ever
/// started its clock.
///
/// `officer_last_turn` had three writers and not one of them was the moment a
/// hand lands: `take_into_charge` runs in the action layer, which has no clock
/// and so could only ever name zero, and the engine's own refresh is stamped at
/// *submission*, before the reply that seizes has been applied. So the timer
/// measured "real seconds since the process started" and applied it the instant
/// anybody took hold: seize the player five minutes into a session, close on
/// them, put a hand out, and the grip was announced and then let go about
/// sixteen milliseconds later. The tether, the strain meter and the struggle
/// were all unreachable, and the player simply walked away.
///
/// Through the real path on purpose — `DebugSeize` is the same
/// `actions::take_into_charge` a verb reaches, and `PlayerGrabbed` is the
/// host's reflex — because both halves of the defect are in that path and
/// neither is visible from a record built by hand.
#[test]
fn a_hand_that_has_just_landed_survives_the_dead_man_timer() {
    let mut engine = Engine::new(
        EngineConfig {
            nav: Some(real_nav()),
            ..EngineConfig::default()
        },
        &seed(),
        areas(),
        catalog(),
        prompt_env(),
        Box::new(SharedCognition::default()),
        Box::new(NullTranscription),
        Box::new(TtsProbe::default()),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (PLAYER_SPAWN, 0.0),
        0,
        0.0,
    )
    .expect("the seeded world has a player");
    engine.poll(0.0, Vec::new());

    // Five minutes in — long past `CUSTODY_DEAD_MAN_SECONDS`, which is the
    // whole point: any session older than a minute used to be one where no
    // grip could land at all.
    let officer = ActorId::from_raw("k0fb1");
    let seized_at = 300.0;
    engine.poll(
        seized_at,
        vec![EngineCommand::DebugSeize {
            officer: officer.to_string(),
            target: None,
        }],
    );
    assert!(
        engine.world().custody.holds(&player()),
        "the stand-in takes the player in charge exactly as the verb does"
    );

    // The host's reflex fires: they strayed, the officer closed, a hand landed.
    engine.poll(
        seized_at + 0.1,
        vec![EngineCommand::PlayerGrabbed {
            holder_id: officer.clone(),
        }],
    );
    assert!(
        engine.world().custody.is_held(&player()),
        "the hand is on the arm"
    );

    // …and it is still there on the next poll. Nobody has been handed a turn in
    // between — with no cognition nobody can be — which is exactly the starved
    // lane the timer exists for, and exactly the case where a grip one poll old
    // must not be judged by it.
    engine.poll(seized_at + 0.2, Vec::new());
    assert!(
        engine.world().custody.is_held(&player()),
        "a grip that landed a tenth of a second ago has not been abandoned"
    );
    assert!(
        !engine.world().characters[&player()]
            .inbox()
            .iter()
            .any(|line| line.contains("lets go of your arm")),
        "and nobody announced letting go: {:?}",
        engine.world().characters[&player()].inbox()
    );
}

/// The other end of the same repair, and the guard against over-correcting it:
/// a landing hand restarts the clock, and a clock that has run is still allowed
/// to run out.
///
/// The record here is stamped honestly at seizure, so only the grab is under
/// test: an officer who took somebody at t=300 and was starved of turns until
/// t=400 has a stale stamp by any reading — and it must not be the stamp the
/// hand they then put out is judged by. `Custody::grab` unstarts the clock and
/// the next poll starts it again, so the grip is measured from itself.
///
/// No nav graph, so nothing in this world moves on its own: the escort walk,
/// the arrival and the leash are somebody else's tests, and here they would
/// only be noise.
#[test]
fn a_landing_hand_restarts_the_dead_man_clock_which_still_runs_out() {
    let mut harness = Builder::default().build();
    harness.ready();

    let prisoner = ActorId::from_raw("cb947");
    let officer = ActorId::from_raw("k0fb1");
    {
        let world = harness.engine.world_mut();
        // Far enough that nobody arrives anywhere: this is about the grip.
        let station = cathedral_sim::custody::Station {
            place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
            name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
            point: Vec3::new(0.0, WALK_Y, 300.0),
            stone_house: true,
        };
        world
            .custody
            .seize(prisoner.clone(), officer.clone(), None, station, 300.0);
        // A pace apart, so neither the leash nor the lapse has anything to say.
        let beside = world.characters[&officer].position_m();
        world
            .characters
            .get_mut(&prisoner)
            .unwrap()
            .state
            .position_m = Vec3::new(beside.x + 1.0, beside.y, beside.z);
    }

    // A hundred seconds of nothing. Merely in charge is not held, so the timer
    // has no grip to judge and the custody stands.
    harness.now = 400.0;
    harness.poll();
    assert!(
        harness.engine.world().custody.holds(&prisoner),
        "still in charge"
    );

    // Now the hand lands — the `grab` verb's own call, with the officer's last
    // turn a hundred seconds behind it.
    harness
        .engine
        .world_mut()
        .custody
        .grab(&prisoner, officer.clone());
    harness.now = 400.1;
    harness.poll();
    assert!(
        harness.engine.world().custody.is_held(&prisoner),
        "the grip is a tenth of a second old, whatever the lane did before it"
    );

    // And then it really is abandoned: a full minute with nobody thinking, and
    // the hand comes off — while the custody itself stands, because the
    // dead-man timer ends a grip and never a custody.
    harness.now = 400.1 + cathedral_sim::custody::CUSTODY_DEAD_MAN_SECONDS + 1.0;
    harness.poll();
    assert!(
        !harness.engine.world().custody.is_held(&prisoner),
        "a grip nobody has thought about for a minute is a starved one"
    );
    assert!(
        harness.engine.world().custody.holds(&prisoner),
        "but they are still in the law's hands"
    );
}

/// Two hold somebody by the wall of a terrace, one of them from its other side. Only that
/// hand comes off, and it is said once.
#[test]
fn a_wall_takes_off_the_hand_beyond_it_and_no_other() {
    let mut harness = Builder::default().build();
    harness.ready();
    let [prisoner, beside, beyond] = ["cb947", "k0fb1", "sv3n1"].map(ActorId::from_raw);
    let at = |x, z| Vec3::new(x, WALK_Y, z);
    let world = harness.engine.world_mut();
    world.nav = Some(Arc::new(
        NavData::terraced().expect("the terraces' streets load"),
    ));
    for (who, place) in [
        (&prisoner, at(-12.27, -120.14)),
        (&beside, at(-11.3, -119.9)),
        (&beyond, at(-12.74, -121.87)),
    ] {
        world.characters.get_mut(who).unwrap().state.position_m = place;
    }
    let station = cathedral_sim::custody::Station {
        place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
        name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
        point: at(0.0, 300.0),
        stone_house: true,
    };
    let custody = &mut world.custody;
    custody.seize(prisoner.clone(), beside.clone(), None, station, 1.0);
    for holder in [&beside, &beyond] {
        custody.grab(&prisoner, holder.clone());
    }

    for now in [1.1, 1.2] {
        harness.now = now;
        harness.poll();
    }
    let world = harness.engine.world();
    assert_eq!(world.custody.get(&prisoner).unwrap().holders, [beside]);
    let inbox = world.characters[&prisoner].inbox().iter();
    let told = inbox.filter(|line| line.contains("lets go of your arm"));
    assert_eq!(told.count(), 1);
}

/// Arriving is where the *most* hands come off — `Custody::commit` drops every
/// one of them at once — and it was the one ending nobody was ever told about:
/// the commit cleared `holders` and `announce_commitment` then read them, so the
/// loop written to say so ran over an empty list every single time.
///
/// Three things go silent with it, which is why it is worth a test of its own:
/// the prisoner is never told the hand left their arm, the street never hears
/// it, and no `let_go` reaches the host — which draws the officer's arm on the
/// prisoner from the `grab` event and keeps it there until something says
/// otherwise (`src/smart_actors/hands.rs`). Two hands, because "help me hold
/// this one" is the escort's best move (M4d) and *every* one of them comes off.
///
/// Through `follow_escorts` on purpose: that is the arrival the cast actually
/// walks to, and the whole defect was in the order its two steps happen in.
#[test]
fn arriving_at_a_station_says_every_hand_came_off() {
    let mut harness = Builder::default().walkable().build();
    harness.ready();

    let prisoner = ActorId::from_raw("cb947");
    let officer = ActorId::from_raw("k0fb1");
    let second_hand = ActorId::from_raw("sv3n1");
    {
        let world = harness.engine.world_mut();
        // The station is where the officer already stands, so this poll's escort
        // tick *is* the arrival — the walk to it is somebody else's test.
        let at = world.characters[&officer].position_m();
        let station = cathedral_sim::custody::Station {
            place_id: cathedral_sim::PlaceId::from_raw("pl_ston"),
            name: cathedral_sim::custody::STONE_HOUSE_PLACE_NAME.into(),
            point: at,
            stone_house: true,
        };
        world
            .custody
            .seize(prisoner.clone(), officer.clone(), None, station, 0.0);
        world.custody.grab(&prisoner, officer.clone());
        world.custody.grab(&prisoner, second_hand.clone());
        world
            .characters
            .get_mut(&second_hand)
            .unwrap()
            .state
            .position_m = at;
    }

    harness.now = 1.0;
    let messages = harness.poll();

    assert!(
        harness.engine.world().custody.is_confined(&prisoner),
        "the escort ended at the threshold"
    );
    assert!(
        !harness.engine.world().custody.is_held(&prisoner),
        "committed is held by a person at a threshold, not by a grip"
    );

    // Said to the one it happened to, in the second person, once per hand.
    let inbox = harness.engine.world().characters[&prisoner]
        .inbox()
        .to_vec();
    assert_eq!(
        inbox
            .iter()
            .filter(|line| line.contains("lets go of your arm"))
            .count(),
        2,
        "both hands came off audibly, and they were told: {inbox:?}"
    );
    // …and to the street, in the third person, because it did not happen to
    // them: each holder hears the other's hand leave.
    let overheard = harness.engine.world().characters[&second_hand]
        .inbox()
        .to_vec();
    assert!(
        overheard
            .iter()
            .any(|line| line.contains("lets go of") && !line.contains("your arm")),
        "whoever is standing there sees it too: {overheard:?}"
    );

    // And the host is told, once per hand: `let_go` is the only thing that ever
    // takes the drawn arm off an NPC's prisoner, since an NPC's custody is in no
    // snapshot the mirror sees.
    let let_go: Vec<(ActorId, Option<ActorId>)> = messages
        .iter()
        .filter_map(|message| match message {
            EngineMessage::WorldEvent {
                kind,
                actor_id,
                target_id,
                ..
            } if kind == "let_go" => Some((actor_id.clone(), target_id.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        let_go,
        vec![
            (officer, Some(prisoner.clone())),
            (second_hand, Some(prisoner)),
        ],
        "one event per hand, naming whose it was"
    );
}

// --------------------------------------------------------------------------- //
// The player's own chalk (`features/implemented/chalking_the_walls.md` M3)
// --------------------------------------------------------------------------- //

use cathedral_sim::{Item, marks::MarkKind};

fn chalk_standing(
    messages: &[EngineMessage],
) -> Option<(bool, Vec<cathedral_sim::engine::ChalkableHere>)> {
    messages.iter().find_map(|message| match message {
        EngineMessage::ChalkStanding { pen, anchors } => Some((*pen, anchors.clone())),
        _ => None,
    })
}

/// Put a door at the player's feet and chalk in their hand.
fn stand_the_player_at_a_door(harness: &mut Harness) {
    let world = harness.engine.world_mut();
    // Ilse the player knows; Conny they are made not to, one metre further off.
    world
        .places
        .add_home(&ActorId::from_raw("k0fb1"), "Ilse", PLAYER_SPAWN);
    world.places.add_home(
        &ActorId::from_raw("cb947"),
        "Conny",
        Vec3::new(PLAYER_SPAWN.x + 1.0, PLAYER_SPAWN.y, PLAYER_SPAWN.z),
    );
    world
        .characters
        .get_mut(&player())
        .expect("the seeded player")
        .state
        .knows
        .remove(&ActorId::from_raw("cb947"));
    world.add_item(Item::new(ItemId::from_raw("pen1"), "chalk_pen"));
    world
        .characters
        .get_mut(&player())
        .expect("the seeded player")
        .state
        .holds
        .push(ItemId::from_raw("pen1"));
}

/// The channel the player's HUD reads: what is within arm's reach, what could
/// still go on it, and what it is called — the last of those under the
/// unknown-people rule, because a HUD that names a neighbour the player has
/// never met leaks what the sheet is careful never to say.
#[test]
fn the_chalk_standing_names_what_is_within_reach_and_who_it_belongs_to() {
    let mut harness = Builder::default().build();
    harness.ready();
    stand_the_player_at_a_door(&mut harness);

    let (pen, anchors) = chalk_standing(&harness.poll()).expect("a door came within reach");
    assert!(pen, "the pen is in hand");
    assert_eq!(anchors.len(), 2, "both doors are in reach: {anchors:?}");

    assert_eq!(anchors[0].handle, "k0fb1", "nearest door first");
    assert_eq!(anchors[0].label, "Ilse's door");
    assert_eq!(
        anchors[0].kinds,
        vec![MarkKind::ChalkCross],
        "a door takes a cross and nothing else"
    );
    assert_eq!(
        anchors[1].label, "a stranger's door (id cb947)",
        "and a door whose owner the player has never met stays anonymous"
    );
}

/// The ablation switches reach the hot channel: a kind `config.ron` has turned
/// off is written by nobody, so it must never surface as a Hold-C choice — and
/// with the whole layer off the standing empties outright, pen or no pen.
#[test]
fn a_switched_off_kind_never_reaches_the_chalk_standing() {
    let mut harness = Builder::default().build();
    harness.ready();
    stand_the_player_at_a_door(&mut harness);
    let (_, anchors) = chalk_standing(&harness.poll()).expect("a door came within reach");
    assert_eq!(anchors.len(), 2, "sanity: both doors offer the cross");

    // A door takes a cross and nothing else, so switching the cross off must
    // empty the offer entirely rather than list an anchor with no kinds.
    harness.engine.world_mut().mark_kinds.cross = false;
    let (pen, anchors) = chalk_standing(&harness.poll()).expect("the switch is a change");
    assert!(pen, "the pen is still in hand");
    assert!(
        anchors.is_empty(),
        "no enabled kind hangs on a door, so no anchor is offered: {anchors:?}"
    );

    // Back on, the offer returns — the channel reads the live switch.
    harness.engine.world_mut().mark_kinds.cross = true;
    let (_, anchors) = chalk_standing(&harness.poll()).expect("and back is a change too");
    assert_eq!(anchors.len(), 2, "the doors come back with the switch");

    // The whole-layer switch empties it the same way.
    harness.engine.world_mut().marks_enabled = false;
    let (_, anchors) = chalk_standing(&harness.poll()).expect("the layer going dark is a change");
    assert!(
        anchors.is_empty(),
        "the whole-layer switch offers nothing: {anchors:?}"
    );
}

/// The hold itself: it goes through `draw_mark`, so the mark is real, it is
/// authored to the player, and the anchor drops out of the very poll that drew
/// it — the HUD can never offer a second cross on the same door.
#[test]
fn the_players_hold_chalks_the_door_and_the_offer_goes_with_it() {
    let mut harness = Builder::default().build();
    harness.ready();
    stand_the_player_at_a_door(&mut harness);
    harness.poll();

    let messages = harness.send(EngineCommand::PlayerDrawMark {
        kind: MarkKind::ChalkCross,
        anchor: "k0fb1".into(),
    });

    let marks: Vec<_> = harness.engine.world().marks.iter().collect();
    assert_eq!(marks.len(), 1, "one cross went up");
    assert_eq!(
        marks[0].1.author,
        Some(player()),
        "authored to the hand that drew it, like any other"
    );
    assert!(
        messages.iter().any(|message| matches!(
            message,
            EngineMessage::Diagnostic(line) if line.contains("[marks]") && line.contains("chalks")
        )),
        "the act is logged: {messages:?}"
    );

    let (_, anchors) = chalk_standing(&messages).expect("the offer changed in the same poll");
    assert_eq!(
        anchors.len(),
        1,
        "the chalked door has nothing left to draw and drops off: {anchors:?}"
    );
    assert_eq!(anchors[0].handle, "cb947");

    // …and standing still says nothing more at all.
    assert!(
        chalk_standing(&harness.poll()).is_none(),
        "a quiet poll republishes nothing"
    );
}

/// The pen gates the player's hand exactly as it gates an LLM's: the door is
/// still announced (so the HUD can say why nothing happens), and the hold is
/// refused rather than silently dropped.
#[test]
fn chalking_with_no_pen_is_announced_and_refused() {
    let mut harness = Builder::default().build();
    harness.ready();
    stand_the_player_at_a_door(&mut harness);
    harness.poll();

    let world = harness.engine.world_mut();
    world
        .characters
        .get_mut(&player())
        .expect("the seeded player")
        .state
        .holds
        .clear();

    let (pen, anchors) = chalk_standing(&harness.poll()).expect("losing the pen is a change");
    assert!(!pen, "nothing to write with");
    assert_eq!(
        anchors.len(),
        2,
        "the doors are still there to be told about"
    );

    let messages = harness.send(EngineCommand::PlayerDrawMark {
        kind: MarkKind::ChalkCross,
        anchor: "k0fb1".into(),
    });
    assert!(harness.engine.world().marks.is_empty(), "no pen, no mark");
    assert!(
        messages.iter().any(|message| matches!(
            message,
            EngineMessage::Diagnostic(line) if line.contains("chalk refused")
        )),
        "and the refusal is logged rather than swallowed: {messages:?}"
    );
}

#[test]
fn the_players_real_draw_and_scrub_commands_mint_fixed_stranger_deeds() {
    let mut harness = Builder::default().build();
    harness.ready();
    stand_the_player_at_a_door(&mut harness);
    let before = harness.engine.world().knowledge.len();
    let drawn = harness.send(EngineCommand::PlayerDrawMark {
        kind: MarkKind::ChalkCross,
        anchor: "k0fb1".into(),
    });
    assert_eq!(harness.engine.world().knowledge.len(), before + 1);
    let mark_id = harness.engine.world().marks.iter().next().unwrap().0;
    let scrubbed = harness.send(EngineCommand::PlayerScrubMark { mark_id: mark_id.0 });
    assert_eq!(harness.engine.world().knowledge.len(), before + 2);
    for (kind, messages) in [("draw_mark", drawn), ("scrub_mark", scrubbed)] {
        let row = cathedral_sim::knowledge::mint::MINT_KINDS
            .iter()
            .find(|row| row.kind == kind)
            .unwrap();
        let fact = harness
            .engine
            .world()
            .knowledge
            .facts()
            .find(|(_, fact)| fact.said == row.said)
            .unwrap()
            .1;
        assert_eq!(fact.topic, cathedral_sim::knowledge::Topic::Stranger);
        assert_eq!(fact.subject, vec![player()]);
        assert!(!fact.is_claimed());
        assert!(messages.iter().any(|m| matches!(m, EngineMessage::Journal { entries, .. } if entries.iter().any(|e| e.word.contains(if kind == "draw_mark" { "chalked" } else { "scrubbed" }) && e.hops == 0 && e.from.is_none() && e.word.starts_with("You ")))), "{messages:?}");
    }
}

// --------------------------------------------------------------------------- //
// Holds on a finding, and the escort's arrival (M7)
// --------------------------------------------------------------------------- //

/// Put a demo character in the law's service: the demo seed has no lore, and
/// an occupation is all `notices::is_law` reads.
fn serve_the_law(engine: &mut Engine, id: &str, occupation: &str) {
    engine
        .world_mut()
        .characters
        .get_mut(&ActorId::from_raw(id))
        .expect("in the demo seed")
        .sheet
        .lore = Some(cathedral_sim::LoreProfile {
        significance: cathedral_sim::Significance::Minor,
        planning_ward: cathedral_sim::PlanningWard::Fabric,
        age: 40,
        gender: "f".into(),
        occupation_id: Some(occupation.into()),
        occupation_display: None,
        title: None,
        rank: None,
        faction_role: None,
        illegal_activity: None,
        district: "Bell-and-Sluice streets".into(),
        father: None,
        mother: None,
        children: Vec::new(),
        circumstances: Vec::new(),
        conditions: Vec::new(),
        home: None,
        home_point_m: None,
        core_character_description: String::new(),
        extended_character_description: String::new(),
        curiosity: None,
        generated: false,
        generated_routine: None,
    });
}

/// Stand somebody at `at`, with no walk or errand of their own.
fn stand_at(engine: &mut Engine, id: &str, at: Vec3) {
    let character = engine
        .world_mut()
        .characters
        .get_mut(&ActorId::from_raw(id))
        .expect("in the demo seed");
    character.state.position_m = at;
    character.state.movement = None;
    character.state.intent = None;
}

fn act(engine: &mut Engine, actor: &str, verb: &str, args: serde_json::Value) {
    apply_action(engine.world_mut(), &ActorId::from_raw(actor), verb, &args)
        .unwrap_or_else(|error| panic!("{actor} {verb}: {error}"));
}

fn planar(a: Vec3, b: Vec3) -> f64 {
    f64::hypot(a.x - b.x, a.z - b.z)
}

fn told(engine: &Engine, id: &str, words: &str) -> bool {
    engine.world().characters[&ActorId::from_raw(id)]
        .inbox()
        .iter()
        .any(|line| line.contains(words))
}

/// M7 (Q8): a hold on a finding is no session's custody. The Stone House's six
/// real minutes pass it by; it lasts until the review's office rings — the
/// Kindling here, most of a day off — and ends then, with that reason.
#[test]
fn a_grounded_hold_ignores_the_ceiling_and_ends_at_its_office() {
    let mut engine = round_engine();
    engine.poll(0.0, Vec::new());
    serve_the_law(&mut engine, "sv3n1", "civic_officer");
    serve_the_law(&mut engine, "k0fb1", "bailiff_and_gaoler");
    let (subject, officer) = (ActorId::from_raw("cb947"), ActorId::from_raw("k0fb1"));
    let fact = cathedral_sim::FactId::from_raw("test.cart");
    engine
        .world_mut()
        .inquiries
        .push(cathedral_sim::inquiry::Inquiry {
            id: "test_cart".into(),
            title: "The handcart".into(),
            reviewer: ActorId::from_raw("sv3n1"),
            review_office: Office::Kindling,
            facts: vec![fact.clone()],
            sources_needed: 1,
            every_fact: false,
            full_finding: "The cart was taken.".into(),
            order: Some(cathedral_sim::inquiry::Wanted {
                subject: subject.clone(),
                about: "a carter in a red hood".into(),
                deed: "took a cart from the ford".into(),
            }),
            recalls: None,
            search: None,
            word: None,
            lodged: vec![cathedral_sim::inquiry::Lodged {
                fact,
                speaker: officer.clone(),
                origin: Some(officer.clone()),
                view: Default::default(),
            }],
            review_due: Some(0.0),
            finding: None,
        });
    engine.poll(0.5, Vec::new());
    let notice_id = engine
        .world()
        .notices
        .live()
        .iter()
        .find(|notice| notice.from_finding())
        .expect("the finding gave its order")
        .id;
    let gaol = cathedral_sim::custody::stone_house(&engine.world().places)
        .expect("the baked city has its gaol");
    engine
        .world_mut()
        .custody
        .seize(subject.clone(), officer.clone(), Some(notice_id), gaol, 0.5);
    engine.poll(
        1.0,
        vec![EngineCommand::DebugCommit {
            target: Some("cb947".into()),
        }],
    );
    let due = {
        let record = engine.world().custody.get(&subject).expect("committed");
        assert_eq!(
            record.sentence_office,
            Some(Office::Kindling),
            "the review's office, not the next bell"
        );
        record
            .sentence_due_game_days
            .expect("stamped at commitment")
    };
    let committed_at = engine.world().current_time.expect("a clock");
    assert_eq!(
        due,
        committed_at.next_ringing(Office::Kindling),
        "it ends when the Kindling next rings"
    );
    assert!(
        due > committed_at.next_bell().1,
        "and not at the next bell, which is not the Kindling's"
    );
    // Conny knows Sven, so the one who may end it sooner has a name, and the
    // Kindling that ends it is tomorrow's, so it has its day.
    assert!(
        told(
            &engine,
            "cb947",
            "here you are held on a finding until the Kindling, day 1; only Sven may let you go \
             sooner"
        ),
        "{:?}",
        engine.world().characters[&subject].inbox()
    );

    let mut now = 1.0 + cathedral_sim::custody::STONE_HOUSE_HOLD_SECONDS + 1.0;
    engine.poll(now, Vec::new());
    assert!(
        engine.world().custody.is_confined(&subject),
        "the ceiling is for a session's custody, not a finding's"
    );
    while engine.world().custody.holds(&subject) {
        assert!(
            engine.world().current_time.expect("a clock").game_days() < due,
            "kept past the Kindling"
        );
        now += 60.0;
        assert!(now < 4000.0, "the Kindling never rang");
        engine.poll(now, Vec::new());
    }
    assert!(engine.world().current_time.expect("a clock").game_days() >= due);
    assert!(told(
        &engine,
        "cb947",
        "you are out of the law's hands: the review you were held for has come"
    ));
}

/// No NPC escort used to commit at all: the officer's walk ends at the place
/// radius, the prisoner a pace behind, and the station took only somebody
/// standing within four metres of it. Now an NPC arrives with their officer —
/// nobody pokes the commitment.
#[test]
fn an_npc_escort_walked_by_its_officer_commits_on_arrival() {
    let mut engine = round_engine();
    engine.poll(0.0, Vec::new());
    let (officer, prisoner) = (ActorId::from_raw("k0fb1"), ActorId::from_raw("cb947"));
    // Some twenty metres up the street from the Tallage toll-house.
    stand_at(
        &mut engine,
        "cb947",
        Vec3::new(-215.375, WALK_Y, 67.791_666_67),
    );
    let mut now = 0.25;
    engine.poll(
        now,
        vec![EngineCommand::DebugSeize {
            officer: "k0fb1".into(),
            target: Some("cb947".into()),
        }],
    );
    let station = {
        let record = engine
            .world()
            .custody
            .get(&prisoner)
            .expect("taken in charge");
        assert_eq!(record.station.name, "Tallage toll-house");
        record.station.point
    };
    while !engine.world().custody.is_confined(&prisoner) {
        assert!(
            engine.world().custody.holds(&prisoner),
            "the escort came apart on the way"
        );
        now += 0.25;
        assert!(now < 120.0, "two minutes and the escort never arrived");
        engine.poll(now, Vec::new());
    }
    let (officer_at, prisoner_at) = (
        engine.world().characters[&officer].position_m(),
        engine.world().characters[&prisoner].position_m(),
    );
    assert!(planar(officer_at, station) <= cathedral_sim::PLACE_ARRIVE_RADIUS_M);
    assert!(
        planar(prisoner_at, station)
            <= cathedral_sim::PLACE_ARRIVE_RADIUS_M
                + cathedral_sim::custody::CUSTODY_ESCORT_CONTACT_M
    );
    assert!(told(
        &engine,
        "k0fb1",
        "you have brought them to Tallage toll-house"
    ));

    // Kept where the walk ended: a pace behind the officer is not walking out.
    for _ in 0..8 {
        now += 0.25;
        engine.poll(now, Vec::new());
    }
    assert!(engine.world().custody.is_confined(&prisoner));
}

/// The Stone House's walk ends outside its wall, so the prisoner is stood
/// inside, on the next free place beside those already kept there.
#[test]
fn a_stone_house_escort_commits_its_prisoner_inside() {
    let mut engine = round_engine();
    engine.poll(0.0, Vec::new());
    let (officer, prisoner) = (ActorId::from_raw("k0fb1"), ActorId::from_raw("cb947"));
    let gaol = cathedral_sim::custody::stone_house(&engine.world().places)
        .expect("the baked city has its gaol");
    // Some thirty metres of street from its door. With no walk laid, the
    // custody poll aims the officer at the gaol.
    stand_at(&mut engine, "k0fb1", Vec3::new(38.5, WALK_Y, -233.6875));
    stand_at(&mut engine, "cb947", Vec3::new(40.0, WALK_Y, -233.6875));
    engine
        .world_mut()
        .custody
        .seize(prisoner.clone(), officer, None, gaol.clone(), 0.0);
    let mut now = 0.0;
    while !engine.world().custody.is_confined(&prisoner) {
        assert!(
            engine.world().custody.holds(&prisoner),
            "the escort came apart on the way"
        );
        now += 0.25;
        assert!(now < 120.0, "two minutes and the escort never arrived");
        engine.poll(now, Vec::new());
    }
    let inside = engine.world().characters[&prisoner].position_m();
    assert!(
        planar(inside, gaol.point) <= cathedral_sim::custody::STATION_ARRIVE_RADIUS_M,
        "stood inside, not at {inside:?}"
    );
    for _ in 0..8 {
        now += 0.25;
        engine.poll(now, Vec::new());
    }
    assert!(engine.world().custody.is_confined(&prisoner));
    assert!(
        planar(
            engine.world().characters[&prisoner].position_m(),
            gaol.point
        ) <= cathedral_sim::custody::STATION_ARRIVE_RADIUS_M
    );
}

/// A keeper who lets go somebody held on a cried order ends it: the order is
/// discharged "let go", so nothing goes after them again — not even a
/// watchman beside them, who would otherwise — and its warrant goes with it,
/// so no officer's own hand takes them on it either (as M4 shipped it, the
/// warrant stood for good). Until the watchman, nobody here goes out after
/// anybody (`orders::PURSUING_OCCUPATIONS`), so the verb is the only hand.
#[test]
fn a_keeper_releasing_a_cried_prisoner_ends_its_pursuit() {
    use cathedral_sim::{notices::Rung, orders::OrderState};

    let mut engine = round_engine();
    engine.poll(0.0, Vec::new());
    serve_the_law(&mut engine, "k0fb1", "civic_officer");
    serve_the_law(&mut engine, "sv3n1", "civic_officer");
    let accused = ActorId::from_raw("cb947");
    act(
        &mut engine,
        "k0fb1",
        "raise_notice",
        json!({"about": "a stranger in a grey hood", "deed": "took a boy's spark", "accused": "cb947"}),
    );
    let id = engine.world().notices.live().last().expect("raised").id;
    act(&mut engine, "k0fb1", "summon", json!({"notice_id": id}));
    // High Wick, five game hours on, rings on a word still standing.
    engine.poll(751.0, Vec::new());
    let order = |engine: &Engine| {
        engine
            .world()
            .notices
            .get(id)
            .expect("live")
            .order
            .clone()
            .expect("an order")
    };
    assert_eq!(order(&engine).inquiry, None, "a cried order");
    assert_eq!(order(&engine).state(), OrderState::Received);

    let at = engine.world().characters[&accused].position_m();
    stand_at(&mut engine, "k0fb1", Vec3::new(at.x + 1.0, at.y, at.z));
    act(
        &mut engine,
        "k0fb1",
        "say",
        json!({"text": "Stand still. You are coming with me."}),
    );
    act(&mut engine, "k0fb1", "seize", json!({"person": "cb947"}));
    engine.poll(
        751.5,
        vec![EngineCommand::DebugCommit {
            target: Some("cb947".into()),
        }],
    );
    assert!(engine.world().custody.is_confined(&accused));

    let cell = engine.world().characters[&accused].position_m();
    stand_at(
        &mut engine,
        "sv3n1",
        Vec3::new(cell.x + 1.0, cell.y, cell.z),
    );
    act(&mut engine, "sv3n1", "release", json!({"person": "cb947"}));
    let discharged = order(&engine);
    assert_eq!(discharged.state(), OrderState::Discharged);
    assert_eq!(discharged.log.last().expect("logged").2, "let go");

    serve_the_law(&mut engine, "sv3n1", "watchman_and_keeper");
    for step in 1..=4 {
        engine.poll(751.5 + f64::from(step) * 0.25, Vec::new());
    }
    assert!(!engine.world().custody.holds(&accused));
    assert_eq!(order(&engine), discharged, "and nothing takes it up again");
    assert_eq!(
        engine.world().notices.get(id).expect("live").rung(),
        Rung::Summoned,
        "the warrant is discharged with its order"
    );
    assert!(
        cathedral_sim::notices::warrant_against(
            engine.world(),
            &accused,
            &ActorId::from_raw("k0fb1")
        )
        .is_none()
    );
}
