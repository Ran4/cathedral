//! The map in the player's hand through the whole engine (`features/implemented/fysisk_karta.md`): the
//! host's commands go in, and out comes what it shows. The scripted minds read their sheets, so
//! these fail too if the sheet stops telling of the map or stops listing the two verbs.

mod prompt_support;
mod streets;

use std::{cell::RefCell, rc::Rc, sync::Arc};

use cathedral_sim::{
    ActorId, Capabilities, Cognition, CognitionBusy, Engine, EngineCommand, EngineConfig,
    EngineMessage, FakeCognition, NullSight, NullTranscription, NullTts, RequestId, TtsBackendKind,
    Vec3, WorldSeed,
    checkpoint::Checkpoint,
    city_map::{CityMapView, MeetingStage},
};
use prompt_support::{areas, catalog, demo_seed, prompt_env};
use streets::streets;

const PLAYER_SPAWN: Vec3 = Vec3::new(0.0, 0.91, 111.0);
const ILSE: &str = "k0fb1";
const STEP: f64 = 0.25;
const SEEN_AFTER_SECONDS: f64 = cathedral_sim::city_map::SEEN_AFTER_SECONDS;

#[derive(Clone, Default)]
struct SharedCognition(Rc<RefCell<FakeCognition>>);

impl Cognition for SharedCognition {
    fn request(&mut self, prompt: String) -> Result<RequestId, CognitionBusy> {
        self.0.borrow_mut().request(prompt)
    }
}

struct Harness {
    engine: Engine,
    cognition: SharedCognition,
    now: f64,
    seq: i64,
    map: CityMapView,
    /// How many times the engine has sent the map.
    sent: usize,
}

fn config() -> EngineConfig {
    EngineConfig {
        fake_mode: true,
        turn_delay_seconds: 0.0,
        nav: Some(Arc::new(streets())),
        tts_selected: TtsBackendKind::Off,
        ..EngineConfig::default()
    }
}

fn capabilities() -> Capabilities {
    Capabilities::new(true, false, false, false, false, TtsBackendKind::Off)
}

impl Harness {
    fn new() -> Self {
        let cognition = SharedCognition::default();
        let engine = Engine::new(
            config(),
            &WorldSeed::from_json_str(&demo_seed()).expect("the demo seed"),
            areas(),
            catalog(),
            prompt_env(),
            Box::new(cognition.clone()),
            Box::new(NullTranscription),
            Box::new(NullTts),
            Box::new(NullSight),
            capabilities(),
            (PLAYER_SPAWN, 0.0),
            0,
            0.0,
        )
        .expect("the seeded world has a player");
        Self::around(engine, cognition, 0.0)
    }

    fn around(engine: Engine, cognition: SharedCognition, now: f64) -> Self {
        Self {
            engine,
            cognition,
            now,
            seq: 0,
            map: CityMapView::default(),
            sent: 0,
        }
    }

    /// The same city read from a save, as a new run reads it.
    fn saved_and_loaded(&self) -> Self {
        let bytes = serde_json::to_vec(&self.engine.checkpoint(self.now)).expect("a save");
        let checkpoint: Checkpoint = serde_json::from_slice(&bytes).expect("a save reads back");
        let cognition = SharedCognition::default();
        let engine = Engine::restore(
            checkpoint,
            config(),
            areas(),
            catalog(),
            prompt_env(),
            Box::new(cognition.clone()),
            Box::new(NullTranscription),
            Box::new(NullTts),
            Box::new(NullSight),
            capabilities(),
        )
        .expect("the save is of this city");
        Self::around(engine, cognition, self.now)
    }

    fn send(&mut self, commands: Vec<EngineCommand>) {
        let done = self.cognition.0.borrow_mut().drain_completions();
        let commands = done
            .into_iter()
            .map(EngineCommand::LlmCompletion)
            .chain(commands)
            .collect();
        for message in self.engine.poll(self.now, commands) {
            if let EngineMessage::CityMap(view) = message {
                self.map = view;
                self.sent += 1;
            }
        }
        self.now += STEP;
    }

    fn until(&mut self, what: &str, seconds: f64, done: impl Fn(&Self) -> bool) {
        let end = self.now + seconds;
        while self.now < end {
            if done(self) {
                return;
            }
            self.send(Vec::new());
        }
        panic!("{what}: not within {seconds} s, {:?}", self.map);
    }

    fn say(&mut self, text: &str) {
        self.seq += 1;
        let position_m = self.at("player");
        self.send(vec![EngineCommand::PlayerSay {
            request_id: format!("say-{}", self.seq),
            text: text.into(),
            position_m,
            spatial_seq: self.seq,
        }]);
    }

    /// The finger on a place by its name.
    fn point_at(&mut self, name: &str) {
        let at = self.place(name);
        self.send(vec![EngineCommand::PlayerMapFinger(Some((at.x, at.z)))]);
    }

    fn place(&self, name: &str) -> Vec3 {
        let places = &self.engine.world().places;
        places.named(name).expect("a place of that name").point
    }

    fn at(&self, actor: &str) -> Vec3 {
        self.engine.world().characters[&ActorId::from_raw(actor)].position_m()
    }

    /// Ilse beside the player, with the map up between them.
    fn with_the_map_up() -> Self {
        let mut harness = Self::new();
        harness.send(Vec::new());
        harness.send(vec![EngineCommand::PlayerMap { held: true }]);
        harness.until("Ilse sees the map", 2.0, |h| {
            h.map.readers.contains(&ActorId::from_raw(ILSE))
        });
        harness
    }
}

#[test]
fn a_run_without_a_map_never_hears_of_it() {
    let mut harness = Harness::new();
    for _ in 0..40 {
        harness.send(Vec::new());
    }
    assert_eq!(harness.sent, 0);
    assert!(!harness.engine.world().city_map.is_held());
}

#[test]
fn the_finger_is_named_and_lifted_and_the_map_is_put_away() {
    let mut harness = Harness::with_the_map_up();
    harness.point_at("The Tallage");
    assert_eq!(harness.map.finger.as_ref().unwrap().words, "The Tallage");
    let sent = harness.sent;
    for _ in 0..4 {
        harness.point_at("The Tallage");
    }
    assert!(harness.sent <= sent + 1, "the same finger is not news");

    harness.send(vec![EngineCommand::PlayerMapFinger(None)]);
    assert_eq!(harness.map.finger, None);
    harness.point_at("The Tallage");
    harness.send(vec![EngineCommand::PlayerMap { held: false }]);
    assert_eq!(harness.map, CityMapView::default());
}

/// The name of what the finger is over is for the player alone, and a place that it lay on for a
/// moment is known to whoever saw it, also when the player's words come after.
#[test]
fn a_finger_that_is_lifted_has_been_seen() {
    let mut harness = Harness::with_the_map_up();
    let bellstand = harness.place("The Bellstand");
    let heard = |h: &Harness| {
        let ilse = &h.engine.world().characters[&ActorId::from_raw(ILSE)];
        let lines = ilse.state.inbox.iter();
        lines.filter(|line| line.contains("lays a finger")).count()
    };
    let over = Some((bellstand.x, bellstand.z));
    harness.send(vec![EngineCommand::PlayerMapOver(over)]);
    assert_eq!(harness.map.over, "The Bellstand");
    let past = Some((bellstand.x + 40.0, bellstand.z + 4_000.0));
    harness.send(vec![EngineCommand::PlayerMapOver(past)]);
    assert_eq!(harness.map.over, "");
    assert_eq!(heard(&harness), 0);

    harness.point_at("The Bellstand");
    harness.send(vec![EngineCommand::PlayerMapFinger(None)]);
    assert_eq!(heard(&harness), 0, "it only passed by");
    harness.point_at("The Bellstand");
    let seen = harness.now + SEEN_AFTER_SECONDS;
    harness.until("a moment", 2.0, |h| h.now > seen);
    harness.send(vec![EngineCommand::PlayerMapFinger(None)]);
    assert_eq!(heard(&harness), 1);
}

/// "Where is the Bellstand?" and a finger comes down on it.
#[test]
fn whoever_is_asked_where_a_place_is_points_at_it() {
    let mut harness = Harness::with_the_map_up();
    harness.say("Good day, where is the Bellstand?");
    harness.until("a finger on the map", 30.0, |h| h.map.answer.is_some());
    let answer = harness.map.answer.clone().unwrap();
    assert_eq!(answer.place, "The Bellstand");
    assert_eq!(answer.point, harness.place("The Bellstand"));
}

/// "Will you meet me here?" with the finger on the Tallage: they agree, go there while the
/// player takes another way, and the promise is in the save.
#[test]
fn whoever_is_asked_to_meet_at_the_finger_goes_there() {
    let mut harness = Harness::with_the_map_up();
    harness.point_at("The Wickmarket");
    harness.say("Will you meet me here now?");
    harness.until("a promise", 30.0, |h| !h.map.meetings.is_empty());
    let meeting = harness.map.meetings[0].clone();
    assert_eq!(meeting.place, "The Wickmarket");
    assert_eq!(meeting.when, "now");

    harness.send(vec![EngineCommand::PlayerMap { held: false }]);
    assert_eq!(harness.map.meetings.len(), 1, "a promise outlasts the map");
    // Everybody who was asked may have promised, and not all of them take the same way.
    let goal = harness.place("The Wickmarket");
    let nearest = move |h: &Harness| {
        let who = h.map.meetings.iter();
        who.map(|m| h.at(m.actor_id.as_str()).distance(goal))
            .fold(f64::MAX, f64::min)
    };
    let far = nearest(&harness);
    harness.until("they are on their way", 60.0, |h| nearest(h) < far - 10.0);

    let mut loaded = harness.saved_and_loaded();
    loaded.send(Vec::new());
    assert_eq!(loaded.map.meetings, harness.map.meetings);
    assert!(
        !loaded.engine.world().city_map.is_held(),
        "the map is put away in a city that is loaded"
    );
    loaded.until("the first of them has come", 400.0, |h| {
        let meetings = h.engine.world().city_map.meetings();
        meetings
            .values()
            .any(|m| matches!(m.stage, MeetingStage::Waiting(_)))
    });
}
