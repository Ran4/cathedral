//! The Bellstand, the little space and the road home. The walk below
//! uses every sheet, all nine wells, the real case and the ordinary clock.
use super::*;
use cathedral_sim::{
    HUNGER_HUNGRY, WALK_Y,
    round::{
        self,
        hangman::{BED, GILE},
        motion::MotionCause,
    },
};

const DAY: i64 = 4; // Fifth. No market duty at noon.
const SQUARE: &str = "The Bellstand";
const PASSAGE: &str = "Bellfoot Passage";
const JOS: &str = "hj6br";
const VERGER: &str = "amt4p";
const RENNA: &str = "gr8tp";
const TAVERN: &str = "The Bell and Ladle pot";

fn town(start: Office) -> City {
    let mut config = config_with_case(start);
    config.clock = WorldClock::new(3600.0, start, DAY, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, &assets().seed, Vec3::new(0.0, WALK_Y, 95.0));
    city.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    city.step_seconds = WALK_STEP;
    city
}

fn bindings(city: &City) -> Vec<ActorId> {
    let round = city.engine.round();
    let keepers: Vec<_> = round
        .sources()
        .iter()
        .map(|s| s.keeper.clone().unwrap())
        .collect();
    assert_eq!(keepers.len(), 9);
    assert_eq!(keepers.iter().collect::<BTreeSet<_>>().len(), 9);
    for who in [GILE, JOS, VERGER, RENNA] {
        assert!(
            keepers.iter().all(|id| id.as_str() != who),
            "{who} at a well"
        );
    }
    let pot = round.stalls().iter().find(|s| s.name == TAVERN).unwrap();
    assert_eq!(pot.vendor.as_ref().unwrap().as_str(), RENNA);
    assert!(
        round
            .stalls()
            .iter()
            .all(|s| s.vendor.as_ref().is_none_or(|id| id.as_str() != GILE))
    );
    keepers
}

#[test]
fn hangman_only_changes_harnes_evening_and_sleep() {
    let city = town(Office::HighWick);
    bindings(&city);
    let world = city.engine.world();
    let round = city.engine.round();
    let id = ActorId::from_raw(GILE);
    assert_eq!(world.characters[&id].name(), "Gile of Harne");
    assert_eq!(world.characters["a2gpk"].name(), "Gile Pike");
    assert_eq!(round.bedtime(&id), Some(Office::Snuffing));
    for day in 0..7 {
        let at = |office| {
            round.leads_of(&id, WorldTime::at_office(day, office))[0]
                .label
                .clone()
        };
        assert_eq!(
            at(Office::Kindling),
            if day == 0 { "their home" } else { SQUARE }
        );
        for office in [Office::Dayspring, Office::Waning] {
            assert_eq!(at(office), if day == 0 { "The Lanthorn" } else { SQUARE });
        }
        if !matches!(day, 2 | 5) {
            assert_eq!(at(Office::HighWick), "their home");
        }
        assert_eq!(at(Office::Lamplight), SQUARE);
        assert_eq!(at(Office::Snuffing), PASSAGE);
        assert_eq!(at(Office::Watch), PASSAGE);
    }
    assert!(
        !world.characters["a2gpk"]
            .state
            .daily_round
            .iter()
            .any(|s| s.contains(PASSAGE))
    );
}

/// Isolate one decision in copies of the fully bound town. The three
/// positions are inputs to this boundary check only. No such setup or
/// replacement of a need, post or NPC is used for the full walk below.
#[test]
fn hangman_rejects_a_social_target_and_reopens_a_committed_walk_before_its_cadence() {
    let city = town(Office::Lamplight);
    bindings(&city);
    let clock = city.engine.config().clock;
    let near = Vec3::new(26.375, WALK_Y, -179.875);
    let far = near + Vec3::Z * 2.5;
    let friend = near - Vec3::Z * 2.0;
    let start = friend + Vec3::X * 4.0;
    let drift = friend + Vec3::X;
    let jos = ActorId::from_raw(JOS);
    let held = BTreeSet::from([ActorId::from_raw(GILE), ActorId::from_raw(VERGER)]);
    let step = |round: &mut cathedral_sim::Round, world: &mut cathedral_sim::World, now| {
        round::tick(
            round,
            world,
            &assets().nav,
            &clock,
            now,
            &ActorId::from_raw(PLAYER),
            &held,
        );
    };
    let at = |centre, visitor| {
        let mut world = city.engine.world().clone();
        for (who, p) in [(GILE, centre), (JOS, visitor), (VERGER, friend)] {
            world.characters.get_mut(who).unwrap().state.position_m = p;
        }
        assert!(world.characters[JOS].knows().contains(VERGER));
        (city.engine.round().clone(), world)
    };
    let (mut round, mut world) = at(far, start);
    step(&mut round, &mut world, 6.1);
    assert_eq!(round.motion_cause(&world, &jos), MotionCause::Wander);
    assert_eq!(round.errand_debug(&jos).unwrap().walk_target, Some(drift));
    assert_eq!(
        world.characters[JOS]
            .state
            .movement
            .as_ref()
            .unwrap()
            .path
            .last(),
        Some(&drift)
    );
    // Same friend and same roll, but Gile has taken two steps.
    let (mut fresh, mut other) = at(near, start);
    step(&mut fresh, &mut other, 6.1);
    assert!(
        fresh
            .errand_debug(&jos)
            .unwrap()
            .walk_target
            .is_none_or(|p| p.distance(near) >= 3.0)
    );
    // Less than the minimum one-second cadence. The old walk must go.
    world.characters.get_mut(GILE).unwrap().state.position_m = near;
    step(&mut round, &mut world, 6.15);
    let target = round.errand_debug(&jos).unwrap().walk_target.unwrap();
    assert!(target.distance(near) >= 3.0);
    assert_eq!(
        world.characters[JOS]
            .state
            .movement
            .as_ref()
            .unwrap()
            .path
            .last(),
        Some(&target)
    );
    assert_eq!(world.characters[JOS].position_m(), start);

    // Someone already standing in the gap must also walk out. Even a
    // newly born town would not normally have made *any* decision yet.
    let (mut round, mut world) = at(near, drift);
    step(&mut round, &mut world, city.now + STEP);
    let to = round.errand_debug(&jos).unwrap().walk_target.unwrap();
    assert!(to.distance(near) > 3.0);
    assert_eq!(world.characters[JOS].position_m(), drift);
    for i in 2..=18 {
        let before = world.characters[JOS].position_m();
        world.step_movement(STEP, &assets().nav, None);
        step(&mut round, &mut world, city.now + STEP * i as f64);
        let p = world.characters[JOS].position_m();
        assert!(p.distance(before) <= 2.1 * STEP + 1e-6);
        assert!(p.distance(near) >= before.distance(near) - 1e-6);
    }
    assert_eq!(world.characters[JOS].position_m(), to);
    assert!(!world.characters[JOS].is_walking());
}

fn evidence_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("CATHEDRAL_70_EVIDENCE_DIR")?);
    assert!(dir.is_absolute() && dir.starts_with("/tmp"));
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    assert!(dir.starts_with("/tmp"));
    let fresh = dir.join(format!("hangman-70-{}", std::process::id()));
    std::fs::create_dir(&fresh).unwrap();
    Some(fresh)
}

fn record(city: &City, dir: &Option<PathBuf>, slot: &str) {
    let (h, m) = clock(city).hour_minute();
    println!(
        "#70 {h:02}:{m:02} {slot}  {:.2}s  {:?}",
        city.now,
        city.position_of(GILE)
    );
    if let Some(dir) = dir {
        let game = SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        };
        save::write_slot(dir, slot, &game).unwrap();
    }
}

fn visit(city: &City) -> Option<Vec3> {
    city.engine
        .round()
        .hangman_at_ladle(city.engine.world(), clock(city))
}

fn neighbours(city: &City, at: Vec3) -> Vec<(f64, &ActorId, bool)> {
    let world = city.engine.world();
    let mut people: Vec<_> = world
        .characters
        .iter()
        .filter_map(|(id, actor)| {
            let d = actor.position_m().distance(at);
            (d <= 11.0 && world.is_present(id) && !matches!(id.as_str(), GILE | PLAYER))
                .then_some((d, id, actor.is_walking()))
        })
        .collect();
    people.sort_by(|a, b| a.0.total_cmp(&b.0));
    people
}

#[test]
fn hangman_walks_from_dinner_to_the_lamplight_crowd_then_to_bellfoot() {
    let dir = evidence_dir();
    let mut city = town(Office::HighWick);
    let keepers = bindings(&city);
    let id = ActorId::from_raw(GILE);
    let start = city.position_of(GILE);
    let authored = assets().seed.character(&id).unwrap().position_m;
    let nav = &assets().nav;
    let pitch = nav.node_point(nav.place(SQUARE).unwrap().node);
    // Beside the passage and not in its middle, which is the way to the square.
    let bed = BED;
    let home = city.engine.world().places.home_of(&id).unwrap().point;
    assert!(start.distance(authored) <= 20.0 && start.distance(pitch) > 300.0);
    assert!(city.engine.world().characters[GILE].needs().hunger < HUNGER_HUNGRY);
    // From his hearth to the crowd he goes through half the town.
    let across = nav.connected_route(home, pitch, 0.0).unwrap().length_m;
    assert!(across > 400.0, "{across}");
    let mut commands = Vec::new();
    let mut dinner = false;
    let mut walked = 0.0;
    let mut views = Vec::<Vec3>::new();
    let mut inside = None::<Vec3>;
    let mut shifted = false;
    let mut returning = false;
    let mut asleep = None;
    let mut last_office = None;
    let mut busiest = 0;
    let mut wandering = BTreeSet::new();
    // 12:00 to 21:00, plus a minute of real time for the short walk home.
    while city.now < 1410.0 {
        let before = city.position_of(GILE);
        city.step(std::mem::take(&mut commands));
        let pos = city.position_of(GILE);
        let t = clock(&city);
        let actor = &city.engine.world().characters[GILE];
        let walking = actor.is_walking();
        let hunger = actor.needs().hunger;
        let errand = city.engine.round().errand_debug(&id).unwrap();
        let d = pos.distance(before);
        assert!(
            d <= 1.21 && nav.is_walkable(pos.x, pos.z),
            "jump {before:?} -> {pos:?}"
        );
        walked += d;
        if last_office != Some(t.office) {
            println!(
                "#70 {:?} at {pos:?}, hunger {hunger:.1}, {errand:?}",
                t.office
            );
            last_office = Some(t.office);
        }
        if t.office != Office::Lamplight {
            assert_eq!(visit(&city), None);
        }
        if t.office == Office::HighWick {
            dinner |= pos.distance(home) <= 5.0 && hunger > 150.0;
        }
        if t.office == Office::Lamplight
            && before.distance(pitch) > 50.0
            && city.position_of(PLAYER).distance(pitch) > 50.0
        {
            // Watch the approach with real on-stage separation enabled.
            commands.push(city.stand_at(Vec3::new(20.0, WALK_Y, -181.0)));
        }
        if let Some(at) = visit(&city) {
            assert_eq!(pos, at);
            assert!(
                dinner && walked > 0.95 * across,
                "walked {walked:.1} m, dinner {dinner}"
            );
            assert!(pos.distance(pitch) < 6.1);
            if let Some(spot) = inside {
                assert_eq!(city.position_of(PLAYER), spot);
                assert!(pos.distance(spot) < 3.0);
                assert!(!city.engine.world().characters[PLAYER].is_walking());
                inside = None;
                commands.push(city.stand_at(Vec3::new(20.0, WALK_Y, -181.0)));
            }
            if !views.is_empty() && walking && d > 0.0 {
                shifted = true;
            }
            let people = neighbours(&city, pos);
            busiest = busiest.max(people.len());
            // Check committed destinations on every poll, including the
            // short walk between the two spots, not just at picture time.
            let round = city.engine.round();
            let world = city.engine.world();
            for &(_, who, moving) in &people {
                if moving
                    && round.motion_cause(world, who) == MotionCause::Wander
                    && let Some(target) = round.errand_debug(who).unwrap().walk_target
                {
                    let walk = world.characters[who].state.movement.as_ref().unwrap();
                    let end = walk.path.last().unwrap();
                    assert!(
                        target.distance(pos) >= 3.0 && end.distance(pos) >= 3.0,
                        "{who} aims for {target:?} via {end:?}, Gile at {pos:?}"
                    );
                    wandering.insert(who.clone());
                }
            }
            let phase = (t.fraction * 96.0).fract();
            if !walking
                && views.len() < 2
                && (0.25..0.63).contains(&phase)
                && views.iter().all(|p| pos.distance(*p) > 2.0)
                && people.len() >= 6
                && people[0].0 >= 3.0
                && people.iter().filter(|(_, _, moving)| !moving).count() >= 2
            {
                let regulars = people
                    .iter()
                    .filter(|(_, who, _)| {
                        city.engine
                            .round()
                            .leads_of(who, t)
                            .first()
                            .is_some_and(|lead| lead.label == SQUARE)
                    })
                    .count();
                if regulars < 4 {
                    continue;
                }
                println!(
                    "  {} neighbours, {regulars} posted here, closest {:?}",
                    people.len(),
                    people[0]
                );
                views.push(pos);
                if views.len() == 1 {
                    record(&city, &dir, "first");
                    city = City::restored(&city.capture(), city.spatial_seq).unwrap();
                    city.step_seconds = WALK_STEP;
                    assert_eq!(visit(&city), Some(pos));
                    let spot = pos + Vec3::X * 1.2;
                    inside = Some(spot);
                    commands.push(city.stand_at(spot));
                } else {
                    assert!(shifted);
                    record(&city, &dir, "shifted");
                }
            }
        }
        if t.office == Office::Snuffing {
            assert_eq!(
                views.len(),
                2,
                "positions {views:?}, busiest {busiest}, {pos:?}, {errand:?}"
            );
            if !returning && walking && errand.walk_target == Some(bed) {
                returning = true;
                record(&city, &dir, "returning");
            }
            if !walking && pos.distance(bed) < 0.1 && asleep.is_none() {
                assert!(returning);
                asleep = Some(city.now);
                record(&city, &dir, "home");
            }
            if let Some(since) = asleep {
                assert!(!walking && pos.distance(bed) < 0.1);
                if city.now - since > 10.0 {
                    break;
                }
            }
        }
    }
    assert!(
        inside.is_none(),
        "player never witnessed the gap from inside"
    );
    assert!(asleep.is_some(), "still at {:?}", city.position_of(GILE));
    assert!(!wandering.is_empty(), "no actual customer took a walk");
    assert_eq!(bindings(&city), keepers);
    assert_eq!(city.engine.world().places.home_of(&id).unwrap().point, home);
    println!(
        "#70 walked {walked:.1} m, up to {busiest} neighbours, {} wanderers",
        wandering.len()
    );
    if let Some(dir) = dir {
        println!("HANGMAN_70_FIXTURES={}", dir.display());
    }
}

on_level_ground![hangman_walks_from_dinner_to_the_lamplight_crowd_then_to_bellfoot];
