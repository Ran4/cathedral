//! Both Wanings start with the ordinary city, including the case, the
//! nine original well keepers and every competing need and stall.
use super::*;
use cathedral_sim::{
    GestureKind, Presence, WALK_Y,
    round::{
        self,
        procession::{BEARERS, PILGRIM, PROVOST, WAIT, WATCH, doors, square},
    },
};

const SPAWN: Vec3 = Vec3::new(0.0, WALK_Y, 95.0);

fn waning(day: i64) -> City {
    let mut config = config_with_case(Office::Waning);
    config.clock = WorldClock::new(3600.0, Office::Waning, day, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, &assets().seed, SPAWN);
    // At most eight 50 ms slices, including while crossing the city.
    city.step_seconds = WALK_STEP;
    city
}

fn check_posts(city: &City) -> BTreeSet<ActorId> {
    let round = city.engine.round();
    let keepers: BTreeSet<_> = round
        .sources()
        .iter()
        .map(|s| s.keeper.clone().unwrap())
        .collect();
    assert_eq!(round.sources().len(), 9);
    assert_eq!(keepers.len(), 9);
    for who in BEARERS.into_iter().chain([PROVOST, PILGRIM]) {
        assert!(!keepers.contains(who), "{who} is keeping a well");
        assert!(
            !round.stalls().iter().any(|stall| {
                stall
                    .vendor
                    .as_ref()
                    .is_some_and(|vendor| vendor.as_str() == who)
            }),
            "{who} has a counter"
        );
    }
    keepers
}

// A test normally writes nothing. A drive run may ask for named
// checkpoints under a new, private directory. Never use a player slot.
fn evidence_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("CATHEDRAL_67_EVIDENCE_DIR")?);
    assert!(dir.is_absolute() && dir.starts_with("/tmp"));
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    assert!(dir.starts_with("/tmp"));
    let fresh = dir.join(format!("procession-67-{}", std::process::id()));
    std::fs::create_dir(&fresh).unwrap();
    Some(fresh)
}

fn record(dir: &Option<PathBuf>, slot: &str, city: &City) {
    let t = clock(city);
    let (h, m) = t.hour_minute();
    println!(
        "\n#67 {} {h:02}:{m:02} {slot} at {:.2}s",
        t.weekday.label(),
        city.now
    );
    if let Some(dir) = dir {
        let game = SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        };
        save::write_slot(dir, slot, &game).unwrap();
    }
}

fn at(city: &City, mark: fn(usize) -> Vec3) -> bool {
    BEARERS
        .iter()
        .enumerate()
        .all(|(i, &who)| city.position_of(who).distance(mark(i)) <= 0.08)
}

/// Check every sample, including the approaches and the last retreat.
/// A snap to a mark or a missing leg cannot pass as a walk.
fn advance(city: &mut City) -> bool {
    let cast = [
        BEARERS[0], BEARERS[1], BEARERS[2], BEARERS[3], PROVOST, PILGRIM,
    ];
    let before = cast.map(|who| city.position_of(who));
    let messages = city.step(vec![]);
    let world = city.engine.world();
    for (who, old) in cast.into_iter().zip(before) {
        let p = world.characters[who].position_m();
        assert!(p.distance(old) < 1.3, "{who} jumped from {old:?} to {p:?}");
        assert!(assets().nav.is_walkable(p.x, p.z), "{who} at {p:?}");
    }
    assert_eq!(
        clock(city).office,
        Office::Waning,
        "ran out of time at {before:?}"
    );
    let mut refused = false;
    for message in messages {
        if let EngineMessage::Gesture {
            actor_id,
            kind: GestureKind::ShakeHead,
            recipient_ids,
            ..
        } = message
            && actor_id.as_str() == PROVOST
        {
            assert!(!refused);
            assert!(at(city, doors));
            let crake = &world.characters[PROVOST];
            assert!(crake.position_m().distance(WATCH) <= 0.08 && !crake.is_walking());
            for who in BEARERS.into_iter().chain([PILGRIM]) {
                let person = &world.characters[who];
                assert!(
                    recipient_ids.contains(person.id()),
                    "{who} missed the refusal"
                );
                assert!(!person.is_walking());
                assert!(
                    cathedral_sim::sees(person, crake, 30.0),
                    "{who} turned early"
                );
                assert!(cathedral_sim::sees(crake, person, 90.0));
                assert!(
                    assets()
                        .nav
                        .segment_walkable_exact(crake.position_m(), person.position_m())
                );
            }
            assert!(city.position_of(PILGRIM).distance(WAIT) <= 0.08);
            refused = true;
        }
    }
    refused
}

// Fork an actual walk, with the company already on the stones.
fn check_interruption(city: &City) {
    let mut world = city.engine.world().clone();
    let mut round = city.engine.round().clone();
    let id = ActorId::from_raw(BEARERS[1]);
    let pos = world.characters[&id].position_m();
    assert!(world.characters[&id].is_walking());
    round::interrupt_for_conversation(&mut round, &mut world, &id);
    for (delay, held) in [(7.0, BTreeSet::from([id.clone()])), (7.4, BTreeSet::new())] {
        round::tick(
            &mut round,
            &mut world,
            &assets().nav,
            &city.engine.config().clock,
            city.now + delay,
            &ActorId::from_raw(PLAYER),
            &held,
        );
        assert_eq!(round.procession_pose(), None, "the file must reform");
        let walker = &world.characters[&id];
        assert_eq!(walker.position_m(), pos);
        if held.is_empty() {
            assert_eq!(
                walker.state.movement.as_ref().unwrap().path.last(),
                Some(&square(1))
            );
        } else {
            assert!(!walker.is_walking());
        }
    }
    // A changed leg must release the company and give its owner the
    // ordinary city route, even when the previous destination was local.
    let place = world.places.named("The Wickmarket").unwrap().id.clone();
    let actor = world.characters.get_mut(&id).unwrap();
    let leg = actor
        .state
        .daily_round
        .iter()
        .position(|line| line.contains("procession rehearsal"))
        .unwrap();
    actor.state.round_edit = Some(cathedral_sim::RoundEdit {
        leg,
        place_id: place,
        also: vec![],
        leash_m: None,
    });
    round::tick(
        &mut round,
        &mut world,
        &assets().nav,
        &city.engine.config().clock,
        city.now + 7.8,
        &ActorId::from_raw(PLAYER),
        &BTreeSet::new(),
    );
    assert_eq!(round.leads_of(&id, clock(city))[0].label, "The Wickmarket");
    assert_ne!(
        round.leads_of(&ActorId::from_raw(PROVOST), clock(city))[0].at,
        WATCH
    );
}

#[test]
fn procession_four_walks_and_four_refusals_on_both_wanings() {
    let dir = evidence_dir();
    assert_eq!(BEARERS, ["a5sbp", "a1clo", "a6avh", "amt4p"]);
    assert_eq!((PROVOST, PILGRIM), ("a3crk", "k0fb1"));
    for day in [3, 6] {
        let mut city = waning(day);
        let keepers = check_posts(&city);
        for who in BEARERS.into_iter().chain([PROVOST, PILGRIM]) {
            let id = ActorId::from_raw(who);
            let authored = assets().seed.character(&id).unwrap().position_m;
            let initial = city.position_of(who);
            if who == "amt4p" {
                // The normal pre-publication correction out of the nave.
                assert!(initial.z > 81.5 && initial.distance(authored) <= 40.0);
            } else if assets().nav.segment_walkable_exact(authored, authored) {
                assert_eq!(initial, authored);
            } else {
                assert!(initial.distance(authored) <= 20.0);
            }
        }
        city.step(vec![EngineCommand::SetWeatherOverride {
            kind: WeatherKind::Clear,
            intensity: None,
        }]);
        assert_eq!(clock(&city).day, day);
        for (i, who) in BEARERS.iter().enumerate() {
            let id = ActorId::from_raw(*who);
            let post = &city.engine.round().leads_of(&id, clock(&city))[0];
            assert_eq!(post.label, "The Gradine");
            assert_eq!(post.at, square(i));
        }
        while city.engine.round().procession_pose().is_none() {
            assert!(!advance(&mut city));
        }
        assert!(city.position_of(PILGRIM).z > square(3).z + 1.0);
        if day == 3 {
            record(&dir, "first", &city);
        }
        for attempt in 1..=4 {
            assert!(at(&city, square));
            let start = city.now;
            let mut departed = [None; 4];
            let mut arrived = None;
            let mut passed = false;
            let mut sent = None;
            let mut turned = false;
            let mut returning = [false; 4];
            let mut previous = BEARERS.map(|who| city.position_of(who));
            loop {
                let refusal = advance(&mut city);
                let pose = city.engine.round().procession_pose();
                let file = BEARERS.map(|who| city.position_of(who));
                if sent.is_some() && at(&city, doors) {
                    turned |= BEARERS
                        .iter()
                        .all(|&who| city.engine.world().characters[who].facing_yaw().cos() < -0.99);
                }
                assert!(
                    city.now - start < 60.0,
                    "pass {attempt} stalled at {file:?}"
                );
                for (i, &p) in file.iter().enumerate() {
                    if i > 0 {
                        assert!(p.z - file[i - 1].z > 1.1, "broke rank at {file:?}");
                    }
                    assert!((p.x - square(i).x).abs() < 1.0);
                    if sent.is_none() {
                        assert!(p.z <= previous[i].z + 0.05, "early retreat at {p:?}");
                        if departed[i].is_none() && p.z < square(i).z - 0.10 {
                            let due = start + 2.0 * (i + 1) as f64;
                            assert!(
                                (city.now - due - WALK_STEP).abs() < 0.05,
                                "{who} started at {:.1}s",
                                city.now - start,
                                who = BEARERS[i]
                            );
                            departed[i] = Some(city.now);
                        }
                    } else {
                        assert!(p.z >= previous[i].z - 0.05);
                        if p.z > previous[i].z + 0.2 {
                            assert!(turned, "walked back before turning");
                            returning[i] = true;
                        }
                    }
                }
                previous = file;
                if attempt > 1 {
                    assert!(city.position_of(PILGRIM).distance(WAIT) <= 0.08);
                }
                if !passed && departed.iter().all(Option::is_some) {
                    assert!(file.windows(2).all(|p| p[1].z - p[0].z > 3.2));
                    for who in BEARERS {
                        let actor = &city.engine.world().characters[who];
                        assert!(actor.is_walking() && (actor.speed() - 1.4).abs() < 1e-6);
                    }
                    if day == 3 && attempt == 2 {
                        check_interruption(&city);
                        // Continue the very same pass from encoded bytes.
                        city = City::restored(&city.capture(), city.spatial_seq).unwrap();
                        city.step_seconds = WALK_STEP;
                        assert_eq!(city.engine.round().procession_pose(), pose);
                        assert_eq!(BEARERS.map(|id| city.position_of(id)), file);
                    }
                    if attempt == 4 {
                        record(&dir, if day == 3 { "file" } else { "seventh" }, &city);
                    }
                    passed = true;
                }
                if arrived.is_none()
                    && at(&city, doors)
                    && BEARERS
                        .iter()
                        .all(|&who| !city.engine.world().characters[who].is_walking())
                {
                    assert!(passed && sent.is_none());
                    arrived = Some(city.now);
                    if day == 3 && attempt == 4 {
                        record(&dir, "inspect", &city);
                    }
                }
                if refusal {
                    assert!(sent.is_none(), "two refusals on pass {attempt}");
                    let pause = city.now - arrived.unwrap();
                    let expected = if attempt == 4 { 5.0 } else { 3.25 };
                    assert!((expected..=expected + WALK_STEP + 1e-6).contains(&pause));
                    assert!(pose.unwrap().dismissing);
                    sent = Some(city.now);
                    if day == 3 && attempt == 4 {
                        record(&dir, "sent", &city);
                    }
                }
                if pose.map(|p| p.attempt) != Some(attempt) {
                    assert!(sent.is_some() && returning == [true; 4] && at(&city, square));
                    assert_eq!(
                        pose.map(|p| p.attempt),
                        (attempt < 4).then_some(attempt + 1)
                    );
                    break;
                }
            }
        }
        if day == 3 {
            record(&dir, "clear", &city);
        }
        let mut through = false;
        for _ in 0..24 {
            assert!(!advance(&mut city));
            assert_eq!(city.engine.round().procession_pose(), None);
            through |= city.position_of(PILGRIM).z < 84.0;
        }
        assert!(
            through,
            "Ilse is still waiting at {:?}",
            city.position_of(PILGRIM)
        );
        assert_eq!(check_posts(&city), keepers);
    }
    if let Some(dir) = dir {
        println!("PROCESSION_67_FIXTURES={}", dir.display());
    }
}

#[test]
fn procession_obeys_the_calendar_and_never_recruits_a_substitute() {
    for day in [2, 3] {
        let mut city = waning(day);
        let keepers = check_posts(&city);
        let round = city.engine.round();
        let old = serde_json::to_value(round).unwrap();
        assert!(old.get("procession").is_none());
        let loaded: cathedral_sim::Round = serde_json::from_value(old).unwrap();
        assert!(loaded.procession_pose().is_none());
        let verger = ActorId::from_raw("amt4p");
        let sweeper = ActorId::from_raw("a1clo");
        for d in 0..7 {
            let at = |office| {
                loaded.leads_of(&verger, WorldTime::at_office(d, office))[0]
                    .label
                    .clone()
            };
            assert_eq!(at(Office::HighWick), "The Lanthorn");
            assert_eq!(
                at(Office::Waning),
                if matches!(d, 3 | 6) {
                    "The Gradine"
                } else {
                    "The Lanthorn"
                }
            );
            assert_eq!(at(Office::Lamplight), "The Bellstand");
            let dusk = WorldTime::at_office(d, Office::Lamplight);
            assert_eq!(loaded.leads_of(&sweeper, dusk)[0].label, "The Lanthorn");
        }
        if day == 3 {
            city.engine
                .world_mut()
                .transition_presence(
                    &[ActorId::from_raw(BEARERS[2])],
                    Presence::BeyondTheWalls,
                    &BTreeMap::new(),
                )
                .unwrap();
        }
        for _ in 0..16 {
            city.step(vec![]);
            assert_eq!(city.engine.round().procession_pose(), None);
        }
        let post = &city.engine.round().leads_of(&verger, clock(&city))[0];
        assert_ne!(post.at, square(3));
        assert!(
            serde_json::to_value(city.engine.round())
                .unwrap()
                .get("procession")
                .is_none()
        );
        assert_eq!(check_posts(&city), keepers);
    }
}
