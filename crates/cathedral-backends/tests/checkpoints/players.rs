//! Those who play at the Hungry Ox, on the Wickmarket and at the Bell and Ladle
//! (`features/implemented/spelman.md`).
use super::ox_room::{cities, weather};
use super::*;
use cathedral_sim::{
    HUNGER_MAX, THIRST_MAX,
    music::{Company, Playing, Tune, heard_at},
    round::{
        ox_room::{SEATS, SITTING},
        players::{DANCER, FIDDLER, GITTERN, PLACES, SINGER, WHEEL},
    },
};

fn setup(nav: &Arc<NavData>, office: Office) -> EngineConfig {
    EngineConfig {
        nav: Some(Arc::clone(nav)),
        ..config(office)
    }
}

/// The city as `office` begins, with those who play then in the street before their places, and
/// nobody hungry or thirsty.
fn city_at(nav: &Arc<NavData>, office: Office) -> City {
    let mut city = City::build(setup(nav, office), &assets().seed, FAR_CORNER);
    city.step_seconds = WALK_STEP;
    for actor in city.engine.world_mut().characters.values_mut() {
        actor.state.needs.hunger = HUNGER_MAX;
        actor.state.needs.thirst = THIRST_MAX;
    }
    for place in PLACES.iter().filter(|place| place.hours().contains(&office)) {
        let post = nav.node_point(nav.place(place.post()).unwrap().node);
        let world = city.engine.world_mut();
        world.characters.get_mut(place.who).unwrap().state.position_m = post;
    }
    city.step(vec![weather(WeatherKind::Clear)]);
    city
}

fn playing(city: &City, company: Company) -> Option<&Playing> {
    city.engine.world().music.stage(company).playing()
}

fn until_they_play(city: &mut City, company: Company) {
    let whole = company.members().len();
    city.step_until(800, "music", none, |city, _| {
        let there = city.engine.world().music.stage(company).there().len();
        there == whole && playing(city, company).is_some_and(|playing| playing.cut.is_none())
    });
}

/// Somebody else in the room who hears them, and what.
fn guest_of(city: &City) -> Option<(String, Tune)> {
    let world = city.engine.world();
    world.characters.iter().find_map(|(id, guest)| {
        let (company, tune) = heard_at(world, guest.state.position_m)?;
        let sits = company == Company::Ox && Company::of(id).is_none() && id.as_str() != "player";
        sits.then(|| (id.to_string(), tune))
    })
}

/// The player, at a step from `who`, says `text` to them.
fn say_to(city: &mut City, who: &str, text: &str) -> Vec<EngineCommand> {
    let here = city.position_of(who);
    let yaw = city.engine.world().characters[&ActorId::from_raw(who)].facing_yaw();
    let at = here + Vec3::new(-yaw.sin(), 0.0, -yaw.cos()) * 1.2;
    let stand = city.stand_at(at);
    vec![
        stand,
        EngineCommand::PlayerSay {
            request_id: format!("say-{}", city.spatial_seq),
            text: text.into(),
            position_m: at,
            spatial_seq: city.spatial_seq,
        },
    ]
}

fn name(who: &str) -> String {
    assets().seed.character(&ActorId::from_raw(who)).unwrap().name.clone()
}

/// An evening at the Ox: all four play, a tune that they are asked for comes at once, also after
/// a save, and whoever talks with the player is the only one to fall silent.
#[test]
fn the_players_of_the_ox_play_what_they_are_asked_for() {
    for nav in cities() {
        let mut city = city_at(&nav, Office::Lamplight);
        until_they_play(&mut city, Company::Ox);
        let first = playing(&city, Company::Ox).unwrap().clone();
        println!("the Ox plays {:?} after {:.0} s", first.tune, first.began);

        // The fiddler has something else to say, and the other three play on without her.
        city.step_seconds = STEP;
        let hello = say_to(&mut city, FIDDLER, &format!("Good evening, {}.", name(FIDDLER)));
        city.step(hello);
        assert!((0..60).all(|_| {
            city.step(Vec::new());
            playing(&city, Company::Ox) == Some(&first)
        }));
        let fiddler = ActorId::from_raw(FIDDLER);
        assert_eq!(city.engine.kept_from_work(city.now), Some(&fiddler));

        let wanted = [Tune::TheDryRace, Tune::OneMoreTurn];
        let wanted = wanted.into_iter().find(|tune| *tune != first.tune).unwrap();
        let please = format!("{}, will you play {}?", name(FIDDLER), wanted.title());
        let asked = city.now;
        let please = say_to(&mut city, FIDDLER, &please);
        city.step(please);
        city.step_until(200, "a yes", none, |city, _| {
            city.engine.world().music.stage(Company::Ox).promised() == Some(wanted)
        });
        let mut twins = Twins::split_under(city, setup(&nav, Office::Lamplight));
        twins.steps(100, none);
        let mut city = twins.c;
        let now = playing(&city, Company::Ox).expect("a tune").clone();
        assert_eq!(now.tune, wanted);
        assert!(now.began - asked < 10.0, "{:.1} s", now.began - asked);
        // She plays as well, though it is she who talked.
        assert_eq!(city.engine.kept_from_work(city.now), None);

        // Whoever is in the room knows the tune, and nobody in the lane does.
        city.step_seconds = WALK_STEP;
        city.step_until(800, "a guest", none, |city, _| guest_of(city).is_some());
        city.step_seconds = STEP;
        let (guest, heard) = guest_of(&city).unwrap();
        let asks = say_to(&mut city, &guest, "What are they playing?");
        city.step(asks);
        for _ in 0..40 {
            city.step(Vec::new());
        }
        let prompts = city.cognition.prompts();
        let hears = format!("There is music: the players of the house play {}", heard.title());
        assert!(prompts.iter().any(|prompt| prompt.contains(&hears)));
        let hers = prompts.iter().find(|prompt| prompt.contains("You play the fiddle"));
        let hers = hers.expect("the fiddler's prompt");
        assert!(hers.contains("play_tune {\"tune\""), "{hers}");
        for other in [GITTERN, SINGER] {
            assert!(hers.contains(&name(other)), "{other}");
        }
    }
}

/// A save from before there was music, which has the same version, is still read, and the players
/// begin as in a new city.
#[test]
fn a_save_from_before_there_was_music_still_loads() {
    for nav in cities() {
        let city = city_at(&nav, Office::Lamplight);
        let mut saved = serde_json::to_value(city.engine.checkpoint(city.now)).unwrap();
        let world = saved["state"]["world"].as_object_mut().unwrap();
        assert!(world.remove("music").is_some());
        let read: Checkpoint = serde_json::from_value(saved).unwrap();
        let again = serde_json::to_value(&read).unwrap();
        let new = serde_json::to_value(cathedral_sim::music::Music::default()).unwrap();
        assert_eq!(again["state"]["world"]["music"], new);
    }
}

/// Whoever is in their place in the room has a voice in the song, a man's or another, but not while
/// they talk with the player. The four have voices of their own.
#[test]
fn whoever_is_in_the_room_sings_along() {
    for nav in cities() {
        let mut city = city_at(&nav, Office::Lamplight);
        // Corin Quern and Renna Stott are on their way to the room.
        for who in ["p00ap", "p00ao"] {
            let (_, seat) = SITTING.iter().find(|(id, _)| *id == who).unwrap();
            let world = city.engine.world_mut();
            world.characters.get_mut(who).unwrap().state.position_m = SEATS[*seat].at;
        }
        until_they_play(&mut city, Company::Ox);
        let (round, world) = (city.engine.round(), city.engine.world());
        let corin = ActorId::from_raw("p00ap");
        let all = round.ox_singers(world, None);
        assert!(all.contains(&(corin.clone(), true)), "{all:?}");
        assert!(all.contains(&(ActorId::from_raw("p00ao"), false)), "{all:?}");
        assert!(all.iter().all(|(id, _)| Company::of(id).is_none()), "{all:?}");
        let others = round.ox_singers(world, Some(&corin));
        assert!(others.len() == all.len() - 1 && !others.contains(&(corin, true)));
    }
}

/// Colm Sedge plays on the market by day, where the boy dances, and at the Bell and Ladle when
/// it is dark, and the boy is at home.
#[test]
fn the_hurdy_gurdy_is_on_the_market_by_day_and_at_the_bellstand_at_night() {
    for nav in cities() {
        for (office, dancers) in [(Office::HighWick, 1), (Office::Lamplight, 0)] {
            let mut city = city_at(&nav, office);
            until_they_play(&mut city, Company::Wheel);
            let at_work = city.engine.round().at_work(city.engine.world());
            let boys = at_work.iter().filter(|(id, _)| id.as_str() == DANCER).count();
            assert_eq!(boys, dancers, "{office:?}");

            // He stops when somebody talks to him, and goes on when they have gone.
            city.step_seconds = STEP;
            let hello = say_to(&mut city, WHEEL, &format!("Good day, {}.", name(WHEEL)));
            city.step(hello);
            city.step_until(100, "silence", none, |city, _| {
                playing(city, Company::Wheel).is_none()
            });
            let quiet = city.now;
            city.step_until(900, "music again", none, |city, _| {
                playing(city, Company::Wheel).is_some()
            });
            assert!((8.0..40.0).contains(&(city.now - quiet)), "{}", city.now - quiet);
        }
    }
}
