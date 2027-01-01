//! The board scratched by the Cut (`features/implemented/kvarnspelet.md`), in the shipped
//! city with its whole cast: the player lays a pebble and goes off, and
//! somebody who works near walks up and answers.
use super::*;
use cathedral_sim::{
    WALK_Y,
    merels::{Hand, Now, Place, Point, REGULARS, STAND_XZ, STONE_XZ, WATCHED_M},
};

fn from_stone(at: Vec3) -> f64 {
    (at.x - STONE_XZ[0]).hypot(at.z - STONE_XZ[1])
}

fn off(x: f64) -> Vec3 {
    Vec3::new(STONE_XZ[0] + x, WALK_Y, STONE_XZ[1])
}

fn now(city: &City) -> Now {
    city.engine.world().merels.view().expect("the clock runs").now
}

fn hand(city: &mut City, hand: Hand) -> Vec<EngineMessage> {
    city.spatial_seq += 1;
    let command = EngineCommand::PlayerMerels {
        request_id: "hand".into(),
        hand,
        position_m: off(1.0),
        spatial_seq: city.spatial_seq,
    };
    city.step(vec![command])
}

fn go(city: &mut City, x: f64) {
    let there = city.stand_at(off(x));
    city.step(vec![there]);
}

/// Who is at the stone for the street, if anybody has come to it.
fn at_the_stone(city: &City) -> Option<&'static str> {
    REGULARS.into_iter().map(|(id, _)| id).find(|id| {
        let at = city.position_of(id);
        (at.x - STAND_XZ[0]).hypot(at.z - STAND_XZ[1]) < 0.7
    })
}

/// Until the street has answered, no longer than `most` seconds. What is said
/// of the men comes back, and who bent over them.
fn answered(city: &mut City, most: f64) -> (Vec<EngineMessage>, Option<&'static str>) {
    let end = city.now + most;
    let (mut out, mut who) = (Vec::new(), None);
    while city.now < end && matches!(now(city), Now::Tiles | Now::Over(_)) {
        out.extend(city.step(Vec::new()));
        who = at_the_stone(city).or(who);
    }
    (out, who)
}

/// An ordinary day at noon, when the trades are at work and it does not rain.
fn noon() -> EngineConfig {
    let mut config = config_with_case(Office::HighWick);
    config.clock = WorldClock::new(3600., Office::HighWick, 2, 0.05);
    config.weather.mode = WeatherMode::Forced(WeatherKind::Clear);
    config
}

/// The city at noon, a minute on, so that the cast is where it works.
fn opening() -> City {
    let mut city = City::build(noon(), &assets().seed, off(40.0));
    for _ in 0..1200 {
        city.step(Vec::new());
    }
    city
}

#[test]
fn somebody_walks_up_and_answers_once_the_player_has_gone() {
    let mut city = opening();
    hand(&mut city, Hand::Sweep);
    hand(&mut city, Hand::Lay(Point::D6));
    assert_eq!(now(&city), Now::Tiles);

    // Nobody comes while the player stands there.
    go(&mut city, WATCHED_M - 0.1);
    let (_, who) = answered(&mut city, 45.0);
    assert_eq!((now(&city), who), (Now::Tiles, None));

    go(&mut city, WATCHED_M + 1.0);
    let (said, who) = answered(&mut city, 150.0);
    assert_eq!(now(&city), Now::Pebbles, "nobody answered");
    let who = who.expect("the answer came by nobody's hand");
    let bent = said.iter().any(|message| {
        matches!(message, EngineMessage::Gesture { actor_id, .. } if actor_id.as_str() == who)
    });
    assert!(bent, "{who} did not bend down");
    let view = city.engine.world().merels.view().unwrap();
    let tiles = |place: &&Place| matches!(place, Place::On(_));
    assert_eq!(view.men.iter().skip(1).step_by(2).filter(tiles).count(), 1);
    assert!(view.fresh.is_some());
    assert_eq!(
        said.iter().filter(|message| matches!(message, EngineMessage::Merels(_))).count(),
        1
    );

    // They remember it, and say so when they are asked.
    let world = city.engine.world();
    let did = &world.characters[&ActorId::from_raw(who)];
    assert!(
        did.recent_history().iter().any(|line| line.contains("move with the red tiles")),
        "{who}: {:?}",
        did.recent_history()
    );

    // And they go back to their own.
    for _ in 0..900 {
        city.step(Vec::new());
    }
    assert_eq!(at_the_stone(&city), None, "{who} is still there");
}

/// Come back before they are there, and they turn round. The men lie as they
/// did, and the next time they come after all. A save in between carries on.
#[test]
fn whoever_was_coming_turns_round_when_the_player_is_back() {
    let mut city = opening();
    hand(&mut city, Hand::Sweep);
    hand(&mut city, Hand::Lay(Point::D6));
    go(&mut city, WATCHED_M + 1.0);
    let stand = Vec3::new(STAND_XZ[0], WALK_Y, STAND_XZ[1]);
    let coming = |city: &City| {
        REGULARS.into_iter().map(|(id, _)| ActorId::from_raw(id)).find(|id| {
            let movement = &city.engine.world().characters[id].state.movement;
            movement.as_ref().is_some_and(|walk| {
                walk.path.last().is_some_and(|end| {
                    (end.x - stand.x).hypot(end.z - stand.z) < 0.1
                })
            })
        })
    };
    let mut who = None;
    for _ in 0..1200 {
        city.step(Vec::new());
        who = coming(&city);
        if who.is_some() {
            break;
        }
    }
    let who = who.expect("nobody set out");
    let before = city.engine.world().merels.view();
    let saved = serde_json::from_slice(&city.capture()).unwrap();
    let restored = City::restore_under(saved, city.spatial_seq, noon()).unwrap();
    let mut twins = Twins {
        a: city,
        c: restored,
        polls: 0,
    };
    twins.assert_same_city();
    twins.steps(1, |city, _| vec![city.stand_at(off(1.0))]);
    twins.steps(200, |_, _| Vec::new());
    let mut city = twins.a;
    assert_eq!(coming(&city), None);
    assert!(from_stone(city.position_of(who.as_str())) > 1.5);
    assert_eq!(city.engine.world().merels.view(), before);
    go(&mut city, WATCHED_M + 1.0);
    answered(&mut city, 300.0);
    assert_eq!(now(&city), Now::Pebbles);
}

/// The one who stands at the stone and the one who is asked on the other side
/// of the city have the same rules from the same sheet.
#[test]
fn whoever_is_asked_how_the_game_goes_answers_out_of_the_rules() {
    let mut city = opening();
    let beside = city.stand_beside(ILSE);
    city.step(vec![beside]);
    city.spatial_seq += 1;
    let at = city.position_of(PLAYER);
    city.step(vec![EngineCommand::PlayerSay {
        request_id: "ask".into(),
        text: "How does that game with the pebbles go?".into(),
        position_m: at,
        spatial_seq: city.spatial_seq,
    }]);
    let mut heard = None;
    for _ in 0..600 {
        for message in city.step(Vec::new()) {
            if let EngineMessage::Speech { text, .. } = message
                && text.starts_with("Board: three squares")
            {
                heard = Some(text);
            }
        }
    }
    // The fake reads out the first of them. A real model explains them in its
    // own words (`examples/merels_told.rs`).
    let strings = prompts();
    assert_eq!(heard.as_deref(), Some(strings.strings().merels.board.as_str()));
}

on_level_ground![
    somebody_walks_up_and_answers_once_the_player_has_gone,
    whoever_was_coming_turns_round_when_the_player_is_back,
];
