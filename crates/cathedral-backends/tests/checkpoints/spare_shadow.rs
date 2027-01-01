//! Exercise the full opening, not four stand-ins placed at the church.
//! In particular Ford Well must have its ordinary keeper before Renna
//! takes up her cleric's prayer leg.
use super::*;
use cathedral_sim::{
    Presence, WALK_Y,
    round::spare_shadow::{MOTHERS, mother_index},
};

const SPAWN: Vec3 = Vec3::new(0.0, WALK_Y, 95.0);
const ROSE: Vec3 = Vec3::new(0.0, 21.5, 78.83);

fn morning(day: i64) -> City {
    let mut config = config_with_case(Office::Dayspring);
    config.clock = WorldClock::new(3600.0, Office::Dayspring, day, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, &assets().seed, SPAWN);
    city.step_seconds = WALK_STEP;
    city
}

fn check_keepers(city: &City) -> Vec<ActorId> {
    let round = city.engine.round();
    let keepers: Vec<_> = round
        .sources()
        .iter()
        .map(|s| s.keeper.clone().unwrap())
        .collect();
    assert_eq!(keepers.len(), 9);
    assert_eq!(keepers.iter().collect::<BTreeSet<_>>().len(), 9);
    assert!(keepers.iter().all(|id| mother_index(id.as_str()).is_none()));
    for stall in round.stalls() {
        assert!(
            stall
                .vendor
                .as_ref()
                .is_none_or(|id| mother_index(id.as_str()).is_none())
        );
    }
    keepers
}

// Optional, private drive fixtures. No writes in an ordinary test run.
// Never open a player slot, even if the variable is set to an existing dir.
fn evidence_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("CATHEDRAL_66_EVIDENCE_DIR")?);
    assert!(dir.is_absolute() && dir.starts_with("/tmp"));
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    assert!(dir.starts_with("/tmp"));
    let fresh = dir.join(format!("nave-66-{}", std::process::id()));
    std::fs::create_dir(&fresh).unwrap();
    Some(fresh)
}

fn record(dir: &Option<PathBuf>, name: &str, city: &City) {
    let (h, m) = clock(city).hour_minute();
    // Keep the first marker clear of the test harness's name prefix.
    println!("\n#66 {name} at {:.2}s, {h:02}:{m:02}", city.now);
    if let Some(dir) = dir {
        let game = SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        };
        save::write_slot(dir, name, &game).unwrap();
    }
}

fn lifts(messages: &[EngineMessage], arms: &mut [Option<f32>; 4]) {
    for message in messages {
        if let EngineMessage::Movement { moved } = message {
            for motion in moved {
                if let Some(i) = mother_index(motion.actor_id.as_str()) {
                    arms[i] = motion.swaddle_lift;
                } else {
                    assert_eq!(motion.swaddle_lift, None);
                }
            }
        }
    }
}

fn check_interrupt(city: &City, id: &ActorId, mark: Vec3) {
    let mut world = city.engine.world().clone();
    let mut round = city.engine.round().clone();
    let before = world.characters[id].position_m();
    let clock = city.engine.config().clock;
    let player = ActorId::from_raw(PLAYER);
    cathedral_sim::round::interrupt_for_conversation(&mut round, &mut world, id);
    for (after, held) in [(7.0, BTreeSet::from([id.clone()])), (7.2, BTreeSet::new())] {
        cathedral_sim::round::tick(
            &mut round,
            &mut world,
            &assets().nav,
            &clock,
            city.now + after,
            &player,
            &held,
        );
        let actor = &world.characters[id];
        assert_eq!(actor.position_m(), before);
        if held.is_empty() {
            assert_eq!(
                actor.state.movement.as_ref().unwrap().path.last(),
                Some(&mark)
            );
        } else {
            assert!(!actor.is_walking());
        }
    }
}

#[test]
fn spare_shadow_whole_town_walks_in_lifts_once_and_walks_out() {
    let mut city = morning(0);
    let nav = &assets().nav;
    let keepers = check_keepers(&city);
    let ids = MOTHERS.map(|who| ActorId::from_raw(who));
    let mut previous = MOTHERS.map(|who| city.position_of(who));
    for (i, id) in ids.iter().enumerate() {
        let original = assets().seed.character(id).unwrap().position_m;
        // Only the ordinary pre-publication correction is allowed.
        if nav.segment_walkable_exact(original, original) {
            assert_eq!(previous[i], original);
        } else {
            assert!(previous[i].distance(original) <= 20.0);
        }
        assert!(previous[i].distance(SPAWN) > 100.0);
    }
    let dir = evidence_dir();
    let mut arms = [None; 4];
    let mut entered = [false; 4];
    let mut left = [false; 4];
    let mut turned = Vec::new();
    let mut strides = [0.0; 4];
    let mut high = [0.0; 4];
    let mut cradled_again = [false; 4];
    let mut gathered = false;
    let mut last_approach = false;
    let mut checked_interrupt = false;
    let mut restored_lift = false;
    let mut departing = false;
    city.step(vec![]);
    let marks = ids
        .clone()
        .map(|id| city.engine.round().leads_of(&id, clock(&city))[0].at);
    for (i, mark) in marks.iter().enumerate() {
        assert!(
            (mark.z - 32.0).abs() < 1.0 && mark.x.abs() < 3.0,
            "{} missed her leg: {mark:?}",
            ids[i]
        );
        for other in &marks[..i] {
            assert!(other.distance(*mark) > 1.35);
        }
    }

    // The runner, and the floor from pier to pier where the congregation stands. After the
    // lifts the first three pray there with the others, until the bell at noon. The priest
    // goes back to the Chapter house.
    let inside = |p: Vec3| {
        p.x.abs() < 3.75 && (29.0..81.5).contains(&p.z)
            || p.x.abs() < 11.5 && (34.0..71.5).contains(&p.z)
    };

    // Poll at the catch-up bound while crossing the city. The engine
    // still walks each 50 ms slice. Sample faster once the group settles.
    while city.now < 840.0 && !left.iter().all(|&b| b) {
        let messages = city.step(vec![]);
        lifts(&messages, &mut arms);
        let mut here = [false; 4];
        for (i, id) in ids.iter().enumerate() {
            let actor = &city.engine.world().characters[id];
            let p = actor.position_m();
            let step = previous[i].distance(p);
            assert!(step < 1.3, "{id} skipped from {:?} to {p:?}", previous[i]);
            strides[i] += step;
            assert!(nav.is_walkable(p.x, p.z), "{id} at {p:?}");
            if inside(p) {
                if !entered[i] {
                    assert!(
                        p.z >= 80.0 && previous[i].z >= 81.5,
                        "{id} entered sideways"
                    );
                    assert!(strides[i] > 100.0);
                    assert_eq!(arms[i], Some(0.0));
                    if !entered.contains(&true) {
                        record(&dir, "entrance", &city);
                    }
                    entered[i] = true;
                }
                if !checked_interrupt && (43.0..46.0).contains(&p.z) {
                    check_interrupt(&city, id, marks[i]);
                    let mut restored = City::restored(&city.capture(), city.spatial_seq).unwrap();
                    assert_eq!(restored.position_of(id.as_str()), p);
                    assert_eq!(
                        restored
                            .engine
                            .round()
                            .errand_debug(id)
                            .unwrap()
                            .walk_target,
                        Some(marks[i])
                    );
                    restored.step_seconds = WALK_STEP;
                    let mut carrying = [None; 4];
                    for _ in 0..4 {
                        lifts(&restored.step(vec![]), &mut carrying);
                        assert_eq!(carrying[i], Some(0.0));
                    }
                    let advanced = restored.position_of(id.as_str());
                    assert!(advanced.distance(marks[i]) < p.distance(marks[i]) - 2.0);
                    assert!(nav.segment_walkable_exact(p, advanced));
                    checked_interrupt = true;
                }
                if turned.len() == 4 && !departing && p.z > 40.0 {
                    record(&dir, "departure", &city);
                    departing = true;
                }
            } else if entered[i] && !left[i] {
                assert!(previous[i].z > 80.0 && p.z >= 81.5 && p.x.abs() < 3.75);
                assert_eq!(arms[i], Some(0.0), "child missing at exit for {id}");
                assert!(cradled_again[i]);
                let bell = [Office::HighWick, Office::Dayspring][usize::from(i == 3)];
                assert_eq!(clock(&city).office, bell, "{id}");
                left[i] = true;
            }
            here[i] = p.distance(marks[i]) <= 0.08 && !actor.is_walking();
            previous[i] = p;
        }
        if !last_approach && entered.iter().all(|&b| b) && previous.iter().all(|p| p.z <= 39.5) {
            record(&dir, "approach", &city);
            last_approach = true;
        }
        if !gathered && here.iter().all(|&b| b) {
            assert_eq!(arms, [Some(0.0); 4]);
            city.step_seconds = 0.1;
            record(&dir, "gather", &city);
            gathered = true;
        }
        let mut raised = 0;
        for (i, amount) in arms.iter().enumerate() {
            let Some(u) = *amount else { continue };
            assert!((0.0..=1.0).contains(&u));
            if u <= 0.0 {
                if high[i] > 0.0 {
                    cradled_again[i] = true;
                }
                continue;
            }
            raised += 1;
            assert!(gathered && here.iter().all(|&b| b));
            assert_eq!(clock(&city).day, 0);
            assert_eq!(clock(&city).office, Office::Dayspring);
            for id in &ids {
                let actor = &city.engine.world().characters[id];
                let aim = ROSE - actor.position_m();
                let wanted = (-aim.x).atan2(-aim.z);
                assert!((actor.facing_yaw() - wanted).abs() < 1e-6);
            }
            if turned.last() != Some(&i) {
                assert!(i == 0 || cradled_again[i - 1]);
                turned.push(i);
                record(&dir, ["first", "next", "third", "priest"][i], &city);
            }
            if u == 1.0 {
                high[i] += city.step_seconds;
                if !restored_lift {
                    let mut loaded = City::restored(&city.capture(), city.spatial_seq).unwrap();
                    let mut after_load = [None; 4];
                    lifts(&loaded.step(vec![]), &mut after_load);
                    assert_eq!(
                        after_load, arms,
                        "a save must resume the same child in the air"
                    );
                    restored_lift = true;
                }
            }
        }
        assert!(raised <= 1);
        if cradled_again == [true; 4] {
            city.step_seconds = WALK_STEP;
        }
    }
    assert_eq!(entered, [true; 4], "last positions {previous:?}");
    assert!(
        checked_interrupt && last_approach && gathered,
        "assembly at {previous:?}"
    );
    assert!(
        restored_lift && departing,
        "turns {turned:?}, positions {previous:?}"
    );
    assert_eq!(left, [true; 4], "last positions {previous:?}");
    assert_eq!(turned, [0, 1, 2, 3]);
    assert!(high.iter().all(|&t| (2.5..3.1).contains(&t)), "{high:?}");
    assert_eq!(check_keepers(&city), keepers);
    for (id, mark) in ids.iter().zip(marks) {
        assert_ne!(city.engine.round().leads_of(id, clock(&city))[0].at, mark);
    }
    if let Some(dir) = dir {
        println!("NAVE_66_FIXTURES={}", dir.display());
    }
}

#[test]
fn spare_shadow_never_borrows_a_missing_cleric_or_a_weekday() {
    for day in [0, 2] {
        let mut city = morning(day);
        let keepers = check_keepers(&city);
        // Existing saves have the ordinary round, with no visit field.
        // Seeding the real cast must still produce and accept that shape.
        let before = city.engine.round();
        let old = serde_json::to_value(before).unwrap();
        assert!(old.as_object().unwrap().get("spare_shadow").is_none());
        let loaded: cathedral_sim::Round = serde_json::from_value(old).unwrap();
        assert_eq!(loaded.sources(), before.sources());
        for who in MOTHERS {
            let id = ActorId::from_raw(who);
            assert_eq!(
                loaded.leads_of(&id, clock(&city)),
                before.leads_of(&id, clock(&city))
            );
        }
        if day == 0 {
            city.engine
                .world_mut()
                .transition_presence(
                    &[ActorId::from_raw("p004e")],
                    Presence::BeyondTheWalls,
                    &BTreeMap::new(),
                )
                .unwrap();
        }
        let mut arms = [None; 4];
        for _ in 0..20 {
            lifts(&city.step(vec![]), &mut arms);
            assert_eq!(arms, [None; 4]);
        }
        assert_eq!(check_keepers(&city), keepers);
        let lead = &city
            .engine
            .round()
            .leads_of(&ActorId::from_raw("p0037"), clock(&city))[0];
        assert_eq!(
            lead.label,
            if day == 0 {
                "The Lanthorn"
            } else {
                "The Cut ropewalk"
            }
        );
        assert!(lead.at.x.abs() > 3.75);
    }
}

on_level_ground![spare_shadow_whole_town_walks_in_lifts_once_and_walks_out];
