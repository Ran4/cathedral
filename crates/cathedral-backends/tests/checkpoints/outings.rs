//! The streets between the bells, when thirty of those who stood at their posts are out.
use super::ox_room::{cities, weather};
use super::*;
use cathedral_sim::{HUNGER_MAX, THIRST_MAX, engine::DEFAULT_NIGHT_BRIGHTNESS};

/// The bend of Fabric Way, and the street before the Ilvane anchorhold. On level ground nobody
/// comes through to the second.
const BEND: [f64; 2] = [80.6, 66.6];
const ANCHORHOLD: [f64; 2] = [146.4, -64.1];
/// Before the first of them reaches a street, and shortly before noon.
const HOURS: [f64; 2] = [8.4, 11.5];

fn hour(city: &City) -> f64 {
    city.engine.world().current_time.unwrap().fraction * 24.0
}

#[test]
fn there_are_people_in_the_streets_between_the_bells() {
    for nav in cities() {
        a_forenoon_in_the_streets(&nav);
    }
}

fn a_forenoon_in_the_streets(nav: &Arc<NavData>) {
    let setup = EngineConfig {
        nav: Some(Arc::clone(nav)),
        // An ordinary day, and not a Bellday.
        clock: WorldClock::new(3_600.0, Office::Dayspring, 1, DEFAULT_NIGHT_BRIGHTNESS),
        ..config(Office::Dayspring)
    };
    let mut city = City::build(setup, &assets().seed, FAR_CORNER);
    city.step_seconds = WALK_STEP;
    city.step(vec![weather(WeatherKind::Clear)]);
    city.step_until(400, "half past eight", sixty_times, |city, _| {
        hour(city) >= HOURS[0]
    });
    city.step(vec![EngineCommand::CycleTimeScale]);
    // They have had their breakfast.
    for actor in city.engine.world_mut().characters.values_mut() {
        actor.state.needs.hunger = HUNGER_MAX;
        actor.state.needs.thirst = THIRST_MAX;
    }

    let mut there: [BTreeSet<ActorId>; 2] = Default::default();
    let mut came = [0; 2];
    city.step_until(1500, "nearly noon", none, |city, _| {
        for (k, [x, z]) in [BEND, ANCHORHOLD].into_iter().enumerate() {
            let middle = Vec3::new(x, cathedral_sim::WALK_Y, z);
            let near =
                city.engine.world().characters.iter().filter(|(_, who)| {
                    who.is_walking() && who.position_m().distance(middle) < 12.0
                });
            let near: BTreeSet<ActorId> = near.map(|(id, _)| id.clone()).collect();
            came[k] += near.difference(&there[k]).count();
            there[k] = near;
        }
        hour(city) >= HOURS[1]
    });
    let out = city.engine.round().out(city.engine.world());
    println!(
        "OUTINGS terraced={} bend={} anchorhold={} out={}",
        nav.is_terraced(),
        came[0],
        came[1],
        out.len()
    );
    assert_eq!(out.len(), 30);
    assert!(came[0] >= 12, "{came:?}");
    assert!(!nav.is_terraced() || came[1] >= 8, "{came:?}");

    // At noon the bell calls them home.
    city.step_until(100, "noon", sixty_times, |city, _| hour(city) >= 12.1);
    assert!(city.engine.round().out(city.engine.world()).is_empty());
}
