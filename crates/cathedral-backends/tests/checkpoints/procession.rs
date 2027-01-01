//! Both Wanings start with the ordinary city, including the case, the
//! nine original well keepers and every competing need and stall.
use super::*;
use cathedral_sim::{
    GestureKind, Presence, WALK_Y,
    round::{
        self,
        procession::{BEARERS, PILGRIM, PROVOST, QUEUE, WAIT, WATCH, doors, square},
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

fn clear_weather(city: &mut City) {
    city.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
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
    println!(
        "  Ilse {:?}, Dunstan to Gile {:.2} m",
        city.position_of(PILGRIM),
        pike_gap(city)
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

fn pike_gap(city: &City) -> f64 {
    city.position_of("amt4p")
        .distance(city.position_of("a2gpk"))
}

fn describe(city: &City, who: &str) -> String {
    let actor = &city.engine.world().characters[who];
    let errand = city.engine.round().errand_debug(actor.id());
    format!(
        "{who} at {:.2}s {:?}, hunger {:.1}, walking {}, {errand:?}",
        city.now,
        actor.position_m(),
        actor.needs().hunger,
        actor.is_walking(),
    )
}

// The pilgrim can miss an early pass. Follow the real meal and walk
// instead of assuming she has waited on the square since the bell.
#[derive(Debug, Default)]
struct Pilgrim {
    ate: bool,
    queued: bool,
    followed: bool,
    waiting_since: Option<f64>,
}

impl Pilgrim {
    fn observe(&mut self, city: &City) {
        let world = city.engine.world();
        let ilse = &world.characters[PILGRIM];
        let p = ilse.position_m();
        if !self.ate && ilse.needs().hunger >= cathedral_sim::HUNGER_HUNGRY {
            // She can also buy food when the street passes the Wickmarket.
            // Prove the gauge rose, and report where it happened.
            let home = world.places.home_of(ilse.id()).unwrap().point;
            self.ate = true;
            println!(
                "  supper {:.2} m from home: {}",
                p.distance(home),
                describe(city, PILGRIM)
            );
        }
        // Arrival and the fifth cue can share one poll. In that case the
        // new walk is already queued but the feet have not moved yet.
        if self.ate && !self.queued && p.distance(QUEUE) <= 0.08 {
            self.queued = true;
            println!("  queue {}", describe(city, PILGRIM));
        }
        if city.engine.round().procession_pose().is_none() {
            return;
        }
        let last = &world.characters[BEARERS[3]];
        if self.queued && !self.followed && p.z < QUEUE.z - 0.1 {
            assert!(
                last.is_walking() && p.z > last.position_m().z + 1.0,
                "Ilse overtook the file: {:?}, Dunstan {:?}",
                p,
                last.position_m()
            );
            assert!(ilse.is_walking() && (ilse.speed() - 1.4).abs() < 1e-6);
            self.followed = true;
            println!("  following {}", describe(city, PILGRIM));
        }
        let waiting = !ilse.is_walking() && p.distance(WAIT) <= 0.08;
        if self.waiting_since.is_some() {
            assert!(
                waiting,
                "left before the last return: {}",
                describe(city, PILGRIM)
            );
        } else if self.followed && waiting {
            self.waiting_since = Some(city.now);
            println!("  waiting {}", describe(city, PILGRIM));
        }
    }
}

/// Check every sample, including the approaches and the last retreat.
/// A snap to a mark or a missing leg cannot pass as a walk.
fn advance(city: &mut City, pilgrim: &mut Pilgrim) -> bool {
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
        "ran out of time: {:?}",
        cast.map(|who| describe(city, who))
    );
    pilgrim.observe(city);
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
            let attempt = city.engine.round().procession_pose().unwrap().attempt;
            let gap = pike_gap(city);
            println!(
                "  refusal {attempt} at {:.2}s, Pikes {gap:.2} m apart, Ilse {:?}",
                city.now,
                city.position_of(PILGRIM)
            );
            assert!(gap >= 6.0, "Dunstan is within averted-gaze range of Gile");
            if attempt == 4 {
                assert!(
                    pilgrim.waiting_since.is_some(),
                    "missed the fourth pass: {pilgrim:?}, {}",
                    describe(city, PILGRIM)
                );
                assert!(city.position_of(PILGRIM).z > city.position_of(BEARERS[3]).z + 1.0);
            }
            let witness = pilgrim.waiting_since.map(|_| PILGRIM);
            for who in BEARERS.into_iter().chain(witness) {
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
        let mut pilgrim = Pilgrim::default();
        let ilse = &city.engine.world().characters[PILGRIM];
        assert!(ilse.needs().hunger < cathedral_sim::HUNGER_HUNGRY);
        println!("\nDay {day} at the bell: {}", describe(&city, PILGRIM));
        clear_weather(&mut city);
        assert_eq!(clock(&city).day, day);
        while city.engine.round().procession_pose().is_none() {
            assert!(!advance(&mut city, &mut pilgrim));
        }
        // The duty has now become the actual assembly post. At the bell
        // a hungry bearer's first destination can still be their own hearth.
        for (i, who) in BEARERS.iter().enumerate() {
            let id = ActorId::from_raw(*who);
            let post = &city.engine.round().leads_of(&id, clock(&city))[0];
            assert_eq!(post.label, "The Gradine");
            assert_eq!(post.at, square(i));
        }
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
                let refusal = advance(&mut city, &mut pilgrim);
                let pose = city.engine.round().procession_pose();
                let file = BEARERS.map(|who| city.position_of(who));
                if sent.is_some() && at(&city, doors) {
                    turned |= BEARERS
                        .iter()
                        .all(|&who| city.engine.world().characters[who].facing_yaw().cos() < -0.99);
                }
                assert!(
                    city.now - start < 60.0,
                    "pass {attempt} stalled: {:?}, pose {pose:?}",
                    BEARERS.map(|who| describe(&city, who))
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
                    assert!(
                        (expected..=expected + WALK_STEP + 1e-6).contains(&pause),
                        "attempt {attempt}: arrived {arrived:?}, refused at {:.2}s, pause {pause:.2}s",
                        city.now
                    );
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
        assert!(pilgrim.ate && pilgrim.queued && pilgrim.followed);
        let waited = city.now - pilgrim.waiting_since.unwrap();
        assert!(waited > 10.0, "Ilse waited only {waited:.2}s");
        assert!(city.position_of(PILGRIM).distance(WAIT) <= 0.08);
        println!(
            "  released after {waited:.2}s: {}",
            describe(&city, PILGRIM)
        );
        if day == 3 {
            record(&dir, "clear", &city);
        }
        let mut through = false;
        for _ in 0..24 {
            assert!(!advance(&mut city, &mut pilgrim));
            assert_eq!(city.engine.round().procession_pose(), None);
            if !through && city.position_of(PILGRIM).z < 84.0 {
                println!("  through {}", describe(&city, PILGRIM));
                through = true;
            }
        }
        assert!(
            through,
            "Ilse is still waiting: {}",
            describe(&city, PILGRIM)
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
        let pilgrim = ActorId::from_raw(PILGRIM);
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
            let waning = WorldTime::at_office(d, Office::Waning);
            assert_eq!(
                loaded.leads_of(&pilgrim, waning)[0].label,
                match d {
                    0 => "The Lanthorn",
                    3 | 6 => "The Great Rose and eye",
                    _ => "The Gradine",
                }
            );
            assert_eq!(loaded.leads_of(&pilgrim, dusk)[0].label, "their home");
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
        let start = city.position_of(PILGRIM);
        clear_weather(&mut city);
        for _ in 0..16 {
            city.step(vec![]);
            assert_eq!(city.engine.round().procession_pose(), None);
        }
        if day == 2 {
            let duty = &city.engine.round().leads_of(&pilgrim, clock(&city))[0];
            assert_eq!(duty.label, "The Gradine");
            assert!(
                city.position_of(PILGRIM).distance(duty.at) < start.distance(duty.at),
                "no ordinary walk: {}",
                describe(&city, PILGRIM)
            );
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

on_level_ground![procession_four_walks_and_four_refusals_on_both_wanings];
