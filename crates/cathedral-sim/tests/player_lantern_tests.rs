//! The player's lantern through the whole engine (`features/implemented/egen_lykta.md`): what the host does
//! with it goes in, and out comes what it shows. The scripted minds read their sheets, so these
//! fail too if the sheet stops telling of the lantern or stops listing `give_light`.

mod prompt_support;
mod streets;

use std::{cell::RefCell, rc::Rc, sync::Arc};

use cathedral_sim::{
    ActorId, Capabilities, Cognition, CognitionBusy, Engine, EngineCommand, EngineConfig,
    EngineMessage, FakeCognition, NullSight, NullTranscription, NullTts, RequestId,
    SpatialActorUpdate, TtsBackendKind, Vec3, WorldSeed,
    checkpoint::Checkpoint,
    clock::{Office, WorldClock},
    player_lantern::{LanternAct, LanternPlace, LanternView},
};
use prompt_support::{areas, catalog, demo_seed, prompt_env};
use streets::streets;

const PLAYER_SPAWN: Vec3 = Vec3::new(0.0, 0.91, 111.0);
const STEP: f64 = 0.25;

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
    lantern: LanternView,
    /// How many times the engine has sent the lantern.
    sent: usize,
}

fn config(office: Office) -> EngineConfig {
    EngineConfig {
        clock: WorldClock::new(3600.0, office, 2, 0.05),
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
    fn at_the(office: Office) -> Self {
        let cognition = SharedCognition::default();
        let engine = Engine::new(
            config(office),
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
            lantern: LanternView::default(),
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
            config(Office::Lamplight),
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
            if let EngineMessage::PlayerLantern(view) = message {
                self.lantern = view;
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
        panic!("{what}: not within {seconds} s, {:?}", self.lantern);
    }

    fn does(&mut self, act: LanternAct) {
        self.send(vec![EngineCommand::PlayerLantern(act)]);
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

    fn at(&self, actor: &str) -> Vec3 {
        self.engine.world().characters[&ActorId::from_raw(actor)].position_m()
    }

    /// The same city with the clock at the next morning, and nothing else changed.
    fn the_next_morning(&mut self) {
        let days = self.engine.world().current_time.unwrap().game_days();
        self.now += (days.ceil() + 0.5 - days) * 3600.0;
        self.send(Vec::new());
    }
}

#[test]
fn a_run_without_the_lantern_never_hears_of_it() {
    let mut harness = Harness::at_the(Office::Lamplight);
    for _ in 0..40 {
        harness.send(Vec::new());
    }
    assert_eq!(harness.sent, 0);
}

#[test]
fn it_is_taken_up_lit_set_down_and_taken_up_again() {
    let mut harness = Harness::at_the(Office::Lamplight);
    harness.send(Vec::new());
    harness.does(LanternAct::Kindle);
    assert!(
        !harness.lantern.lit,
        "nobody lights one that hangs at the belt"
    );
    harness.does(LanternAct::TakeUp);
    harness.does(LanternAct::Kindle);
    assert_eq!(harness.lantern.place, LanternPlace::Hand);
    assert!(harness.lantern.lit);
    assert_eq!(harness.lantern.acts, 3);

    let here = harness.at("player");
    let far = Vec3::new(here.x + 30.0, 0.0, here.z);
    harness.does(LanternAct::SetDown { at: far, yaw: 0.0 });
    assert_eq!(
        harness.lantern.place,
        LanternPlace::Hand,
        "an arm is not so long"
    );
    let near = Vec3::new(here.x + 0.5, 0.0, here.z - 0.5);
    harness.does(LanternAct::SetDown { at: near, yaw: 1.0 });
    let LanternPlace::Standing { at, yaw, .. } = harness.lantern.place else {
        panic!("{:?}", harness.lantern);
    };
    assert_eq!((at, yaw), (near, 1.0));
    assert!(harness.lantern.lit && !harness.lantern.by.is_empty());

    harness.does(LanternAct::TakeUp);
    assert_eq!(harness.lantern.place, LanternPlace::Hand);
    assert!(harness.lantern.lit, "it burns on");
    harness.does(LanternAct::GoOut);
    assert!(!harness.lantern.lit);
    harness.does(LanternAct::Kindle);
    harness.does(LanternAct::PutAway);
    assert_eq!(harness.lantern.place, LanternPlace::Belt);
    assert!(!harness.lantern.lit);
}

/// "Could you give me a light?" in the dark: a flame is given, and the player learns of whom.
#[test]
fn whoever_is_asked_for_a_light_in_the_dark_gives_it() {
    let mut harness = Harness::at_the(Office::Snuffing);
    harness.send(Vec::new());
    harness.does(LanternAct::TakeUp);
    harness.say("Good evening. Could you give me a light?");
    harness.until("a light", 30.0, |h| h.lantern.lit);
    let gift = harness.lantern.gift.clone().expect("somebody gave it");
    assert_eq!(gift.number, 1);
    assert!(!gift.who.is_empty());
    let near = harness
        .at(gift.actor_id.as_str())
        .distance(harness.at("player"));
    assert!(near < 5.0, "{near}");
}

/// At noon nobody carries a flame, and the scripted minds do not find the verb on their sheets.
#[test]
fn by_day_nobody_has_a_flame_to_give() {
    let mut harness = Harness::at_the(Office::HighWick);
    harness.send(Vec::new());
    harness.does(LanternAct::TakeUp);
    harness.say("Good day. Could you give me a light?");
    for _ in 0..120 {
        harness.send(Vec::new());
    }
    assert!(!harness.lantern.lit);
}

#[test]
fn a_save_knows_where_it_stands_and_that_it_burns() {
    let mut harness = Harness::at_the(Office::Lamplight);
    harness.send(Vec::new());
    harness.does(LanternAct::TakeUp);
    harness.does(LanternAct::Kindle);
    let here = harness.at("player");
    let at = Vec3::new(here.x - 0.4, 0.0, here.z + 0.6);
    harness.does(LanternAct::SetDown { at, yaw: 0.3 });

    let mut loaded = harness.saved_and_loaded();
    loaded.send(Vec::new());
    assert_eq!(loaded.lantern.place, harness.lantern.place);
    assert!(loaded.lantern.lit);
    assert_eq!(
        loaded.lantern.acts, 0,
        "the new engine has been told of nothing yet"
    );
}

/// It is not lost for good: after the next Dayspring it comes when it is asked for, burnt out.
#[test]
fn one_that_was_left_comes_back_in_the_morning() {
    let mut harness = Harness::at_the(Office::Lamplight);
    harness.send(Vec::new());
    harness.does(LanternAct::TakeUp);
    harness.does(LanternAct::Kindle);
    let here = harness.at("player");
    harness.does(LanternAct::SetDown { at: here, yaw: 0.0 });
    let away = Vec3::new(here.x, here.y, here.z + 60.0);
    harness.seq += 1;
    harness.send(vec![EngineCommand::SpatialUpdate {
        spatial_seq: harness.seq,
        updates: vec![SpatialActorUpdate::new(
            ActorId::from_raw("player"),
            away,
            None,
        )],
    }]);
    harness.does(LanternAct::TakeUp);
    assert!(matches!(
        harness.lantern.place,
        LanternPlace::Standing { .. }
    ));
    harness.the_next_morning();
    harness.does(LanternAct::TakeUp);
    assert_eq!(harness.lantern.place, LanternPlace::Hand);
    assert!(!harness.lantern.lit);
}
