//! #11. Both walks start in the shipped city. In particular, a partial
//! cast gives well and vendor duties to the very walkers being followed.
use super::*;
use cathedral_sim::{
    HEARING_RADIUS_M, WALK_Y,
    round::{home_doors::HomeRest, residents::ResidentPhase},
};

const GRIGOR: &str = "p000v";
const RENNA: &str = "gr8tp";
const REGULARS: [&str; 2] = ["g4ewt", "g8rnn"];
const START: Vec3 = Vec3::new(0., WALK_Y, 95.);
const FABRIC: Vec3 = Vec3::new(300.17, WALK_Y, 98.93);

fn opening(seed: &WorldSeed, office: Office) -> City {
    let mut config = config_with_case(office);
    config.clock = WorldClock::new(3600., office, OPENING_DAY, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, seed, START);
    city.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    city.step_seconds = WALK_STEP;
    city
}

fn bindings(city: &City) {
    let round = city.engine.round();
    let keepers: Vec<_> = round
        .sources()
        .iter()
        .map(|s| s.keeper.as_ref().unwrap().as_str())
        .collect();
    assert_eq!(
        keepers,
        [
            "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066",
        ]
    );
    let pot = round
        .stalls()
        .iter()
        .find(|s| s.name == "The Hungry Ox pot")
        .unwrap();
    assert_eq!(pot.vendor.as_ref().unwrap().as_str(), "g5brt");
}

fn rest(city: &City, who: &str) -> Option<HomeRest> {
    let world = city.engine.world();
    city.engine
        .round()
        .home_rest(world, world.characters[who].id())
}

/// Only the shared verification job opts into fixtures. Each test owns a
/// fresh directory. Never use the game's save root or overwrite a slot.
fn evidence(suffix: &str) -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("CATHEDRAL_11_EVIDENCE_DIR")?);
    assert!(
        base.starts_with("/tmp")
            && base != PathBuf::from("/tmp")
            && base.canonicalize().unwrap() == base
    );
    let dir = base.join(format!("{suffix}-11-{}", std::process::id()));
    let mut private = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    private.create(&dir).unwrap();
    println!("DOORS_11_{suffix}={}", dir.display());
    Some(dir)
}

fn export(dir: &std::path::Path, slot: &str, checkpoint: Checkpoint) {
    save::write_slot(
        dir,
        slot,
        &SaveGame {
            checkpoint,
            host: HostSave::default(),
        },
    )
    .unwrap();
}

/// Branch from the real, restored midnight. A named voice still reaches
/// a sleeper without unlocking anything or manufacturing a new place.
fn call_through_door(city: &City) {
    let mut caller = City::restored(&city.capture(), city.spatial_seq).unwrap();
    let id = ActorId::from_raw(GRIGOR);
    let at = caller.position_of(GRIGOR);
    let world = caller.engine.world();
    assert!(world.is_present(&id));
    for (distance, expected) in [(19.99, true), (20.01, false)] {
        let hearers = world.characters_within(at - Vec3::Z * distance, HEARING_RADIUS_M, None);
        assert_eq!(hearers.contains(&id), expected);
    }
    let position_m = FABRIC;
    let moved = caller.stand_at(position_m);
    let hail = EngineCommand::PlayerSay {
        request_id: "grigor".into(),
        text: "Grigor Vell, can you hear me from the street?".into(),
        position_m,
        spatial_seq: caller.spatial_seq,
    };
    caller.step(vec![moved, hail]);
    assert_eq!(caller.engine.conversation_partner(caller.now), Some(&id));
    caller.step_until(400, "Grigor's answer from home", none, |_, messages| {
        messages.iter().any(|m| {
            matches!(m, EngineMessage::PromptExchange {
            actor_id, answer: Some(_), ..
        } if *actor_id == id)
        })
    });
    assert_eq!(caller.position_of(GRIGOR), at);
    assert_eq!(rest(&caller, GRIGOR), Some(HomeRest::AtDoor));
}

/// Same save and same Night Office in both branches. A player on Fabric
/// Way keeps Grigor on stage, even indoors. With the stage clear the fake
/// gets to rewrite Renna's first leg at the Watch.
fn at_watch(midnight: &City, player: Vec3) -> City {
    let mut city = City::restored(&midnight.capture(), midnight.spatial_seq).unwrap();
    city.step_seconds = WALK_STEP;
    let moved = city.stand_at(player);
    city.step(vec![moved]);
    assert_eq!(city.position_of(PLAYER), player);
    assert_eq!(rest(&city, GRIGOR), Some(HomeRest::AtDoor));
    faster(&mut city);
    city.step_until(50, "the Watch", none, |c, _| {
        clock(c).office == Office::Watch
    });
    slower(&mut city);
    assert_eq!(
        city.engine.round().ox_drinkers(city.engine.world()),
        [false; 2]
    );
    city
}

fn changed_lodging(midnight: &City) {
    let id = ActorId::from_raw(RENNA);
    let home = assets().nav.node_point(3181);
    let watch = WorldTime::at_office(OPENING_DAY + 1, Office::Watch);
    assert_eq!(midnight.engine.round().leads_of(&id, watch)[0].at, home);
    let mut away = at_watch(midnight, FAR_CORNER);
    away.step_until(100, "Renna's revised sleep leg", none, |c, _| {
        let destination = c.engine.round().leads_of(&id, clock(c))[0].at;
        if destination == home {
            return false;
        }
        assert_eq!(rest(c, RENNA), None);
        assert_eq!(c.engine.world().places.home_of(&id).unwrap().point, home);
        if c.engine.round().errand_debug(&id).unwrap().walk_target != Some(destination) {
            return false;
        }
        println!("#11 Renna follows the revised leg to {destination:?}, home stays {home:?}");
        true
    });
}

#[test]
fn looking_up_households_confers_no_keys_and_creates_no_door_or_notice() {
    let mut city = opening(&assets().seed, Office::Snuffing);
    let keeper = ActorId::from_raw("fl5cp");
    let clerk = ActorId::from_raw("fc9rn");
    let world = city.engine.world();
    let lock = assets()
        .nav
        .rooms()
        .furniture("tallage_desk")
        .unwrap()
        .lock
        .as_deref()
        .unwrap();
    let key = world.usable_key(&clerk, lock).unwrap();
    assert_eq!(world.things.owners["tallage_service_door"].owner, keeper);
    let before = city.capture();
    for id in world.characters.keys() {
        let _ = city.engine.round().home_rest(world, id);
    }
    assert!(
        city.capture() == before,
        "including notices, chalk, roles, locks and held items"
    );
    let world = city.engine.world_mut();
    let states = world.door_states.clone();
    for id in [&keeper, &clerk, &ActorId::from_raw(PLAYER)] {
        assert!(
            cathedral_sim::rooms::operate_door(world, id, "omb_f0063", DoorOp::Unlock).is_err()
        );
    }
    assert_eq!(world.door_states, states);
    assert_eq!(world.usable_key(&clerk, lock), Some(key));
}

#[test]
fn the_porter_returns_the_regulars_finish_their_pots_and_the_same_man_leaves_at_kindling() {
    let mut city = opening(&assets().seed, Office::Lamplight);
    let dir = evidence("porter");
    let world = city.engine.world();
    assert_eq!(world.characters.len(), 520);
    assert_eq!(city.engine.round().enrolled(), 514);
    bindings(&city);
    for (who, node) in [
        (GRIGOR, 939),
        ("a4anh", 3818),
        (RENNA, 3181),
        ("danqn", 3497),
        (REGULARS[0], 3167),
        (REGULARS[1], 3027),
    ] {
        let id = ActorId::from_raw(who);
        assert_eq!(
            world.places.home_of(&id).unwrap().point,
            assets().nav.node_point(node)
        );
    }
    let home = assets().nav.node_point(939);
    let mut last = city.position_of(GRIGOR);
    assert!(last.distance(home) > 25.);
    assert_ne!(rest(&city, GRIGOR), Some(HomeRest::AtDoor));
    let mut walked = 0.;
    let mut arrived = None;
    let mut approach = None;
    let mut pair = false;
    let mut bell_ringer = false;
    let oven = assets().nav.node_point(3497);
    let mut quern_last = city.position_of("danqn");
    let mut quern_walked = 0.;
    let mut at_oven = false;
    let mut last_hour = None;
    let mut follow_quern = |c: &City| {
        let position = c.position_of("danqn");
        quern_walked += position.distance(quern_last);
        quern_last = position;
        let gap = position.distance(oven);
        let seconds = (clock(c).fraction * 86400.).floor() as u32;
        let hour = seconds / 3600;
        let inside = gap <= 1.;
        if last_hour != Some(hour) || inside != at_oven {
            let event = match (at_oven, inside) {
                (false, true) => "arrived",
                (true, false) => "left",
                _ => "position",
            };
            println!(
                "#11 Ansel Quern {event} {hour:02}:{:02}:{:02} {position:?}, walked {quern_walked:.1} m, oven {gap:.2} m",
                seconds / 60 % 60,
                seconds % 60
            );
            last_hour = Some(hour);
            at_oven = inside;
        }
        inside
    };
    follow_quern(&city);
    // Leave the actual route, the water round and the evening roll alone.
    while city.now < 700. {
        city.step(Vec::new());
        follow_quern(&city);
        let position = city.position_of(GRIGOR);
        let step = position.distance(last);
        assert!(step < 1.22, "a jump of {step} m at {}", city.now);
        last = position;
        walked += step;
        let porter = &city.engine.world().characters[GRIGOR];
        if arrived.is_none()
            && dir.is_some()
            && porter.is_walking()
            && (16.0..18.0).contains(&position.distance(home))
            && porter
                .state
                .movement
                .as_ref()
                .and_then(|m| m.path.last())
                .is_some_and(|p| p.distance(home) < 3.)
        {
            approach = Some(city.engine.checkpoint(city.now));
        }
        if arrived.is_none() && rest(&city, GRIGOR) == Some(HomeRest::AtDoor) {
            assert!(walked > 25. && !porter.is_walking() && position.distance(home) <= 3.);
            let (h, m) = clock(&city).hour_minute();
            println!("#11 Grigor walked {walked:.1} m to {position:?} at {h:02}:{m:02}");
            arrived = Some(city.now);
        }
        assert_eq!(rest(&city, "danqn"), None, "the oven keeper works at home");
        assert_eq!(rest(&city, RENNA), None, "Renna is still working");
        bell_ringer |= rest(&city, "a4anh") == Some(HomeRest::AtDoor);
        if city.engine.round().ox_drinkers(city.engine.world()) == [true; 2] {
            pair = true;
            assert_eq!(REGULARS.map(|id| rest(&city, id)), [None; 2]);
        }
        if arrived.is_some() && pair && bell_ringer {
            break;
        }
    }
    assert!(
        pair && bell_ringer,
        "the regulars at the Ox and Ansel Hobbe at Three-Curb"
    );
    let arrival = arrived.expect("Grigor walked home");
    if let Some(dir) = &dir {
        let before = approach.expect("a normal approach to Fabric Way");
        let lead = arrival - before.now;
        std::fs::write(dir.join("lead"), format!("{lead:.3}\n")).unwrap();
        export(dir, "step11", before);
    }

    // Let Quern walk all the way to midnight. Speeding up the clock
    // advances the bells without giving him the corresponding steps.
    let evening =
        (3600. * (1. - Office::Lamplight.start_fraction()) / WALK_STEP).ceil() as usize + 1;
    city.step_until(evening, "midnight at normal speed", none, |c, _| {
        follow_quern(c);
        clock(c).day == OPENING_DAY + 1
    });
    // Keep the half-door occupied through the drive's three camera stops.
    let mut night = None;
    city.step_until(520, "Quern at his working half-door", none, |c, _| {
        assert_eq!(clock(c).office, Office::Snuffing);
        assert_eq!(rest(c, "danqn"), None);
        if !follow_quern(c) || rest(c, GRIGOR) != Some(HomeRest::AtDoor) {
            night = None;
            return false;
        }
        let first = night.get_or_insert_with(|| c.engine.checkpoint(c.now));
        let stay = c.now - first.now;
        if stay >= 9. {
            println!(
                "#11 Ansel Quern stayed {stay:.2} s within 1 m of {oven:?} with Grigor home, now {:?}",
                c.position_of("danqn")
            );
        }
        stay >= 9.
    });
    let night = night.expect("Quern at the oven, Grigor at home");
    let city = City::from_checkpoint(night.clone(), city.spatial_seq).unwrap();
    // The two from the lane went in to the others at the Snuffing, and sit there (`evening.rs`).
    let sits =
        |id: &str| cathedral_sim::evening::is_there(city.engine.world(), &ActorId::from_raw(id));
    assert_eq!(REGULARS.map(sits), [true; 2]);
    assert_eq!(REGULARS.map(|id| rest(&city, id)), [None; 2]);
    assert_eq!(rest(&city, RENNA), None);
    if let Some(dir) = &dir {
        export(dir, "night11", night);
    }
    call_through_door(&city);
    changed_lodging(&city);
    let mut city = at_watch(&city, FABRIC);
    assert!(city.engine.night().owed() > 0, "Grigor is still on stage");
    let sleepers = [REGULARS[0], REGULARS[1], RENNA];
    let mut reached = [false; 3];
    for _ in 0..900 {
        city.step(Vec::new());
        assert_eq!(rest(&city, GRIGOR), Some(HomeRest::AtDoor));
        for (i, who) in sleepers.iter().enumerate() {
            if !reached[i] && rest(&city, who) == Some(HomeRest::AtDoor) {
                let (h, m) = clock(&city).hour_minute();
                println!("#11 {who} home at {h:02}:{m:02}");
                reached[i] = true;
            }
        }
        if reached == [true; 3] {
            break;
        }
    }
    for (who, home) in sleepers.into_iter().zip(reached) {
        let id = ActorId::from_raw(who);
        assert!(
            home,
            "{who} still at {:?}, errand {:?}",
            city.position_of(who),
            city.engine.round().errand_debug(&id)
        );
    }

    let until_dawn =
        |c: &City| (ringing(OPENING_DAY + 1, Office::Kindling) - clock(c).game_days()) * 3600.;
    if until_dawn(&city) > 85. {
        faster(&mut city);
        city.step_until(80, "before dawn", none, |c, _| until_dawn(c) < 65.);
        slower(&mut city);
    }
    city.step_until(220, "approach to Kindling", none, |c, _| {
        until_dawn(c) <= 10.
    });
    assert!(until_dawn(&city) > 9.);
    if let Some(dir) = &dir {
        export(dir, "dawn11", city.engine.checkpoint(city.now));
    }
    city.step_seconds = STEP;
    let start = city.position_of(GRIGOR);
    city.step_until(220, "the Kindling bell", none, |c, _| {
        if clock(c).office == Office::Kindling {
            return true;
        }
        assert_eq!(rest(c, GRIGOR), Some(HomeRest::AtDoor));
        false
    });
    assert_eq!(rest(&city, GRIGOR), None);
    city.step_until(400, "the first steps away", none, |c, _| {
        c.position_of(GRIGOR).distance(start) > 1.5
    });
    assert!(rest(&city, RENNA).is_some(), "Renna sleeps until Dayspring");
    bindings(&city);
}

/// A clear view from the actual lane. Some opposite walls are closer
/// than an eye-level camera, even in flight.
fn camera(plan: &Value, door: &cathedral_sim::Door) -> Option<(Vec3, f64)> {
    let house = plan["buildings"]
        .as_array()?
        .iter()
        .find(|b| b["id"] == door.building)?;
    let poly = house["polygon"].as_array()?;
    let corner = |i: usize| {
        let p = &poly[i % poly.len()];
        Vec3::new(p[0].as_f64().unwrap(), WALK_Y, p[1].as_f64().unwrap())
    };
    let a = corner(door.edge);
    let b = corner(door.edge + 1);
    let wall = (a + b) / 2.;
    let nav = &assets().nav;
    let stop = nav.node_point(door.node);
    let along = (b - a).normalize();
    let normal = Vec3::Y.cross(along);
    let out = normal * (stop - wall).dot(normal).signum();
    let eye = wall + out * 3.9 + along * 0.8;
    let aim = eye - wall;
    nav.segment_walkable_exact(eye, stop)
        .then_some((eye, aim.x.atan2(aim.z).to_degrees()))
}

#[test]
fn shared_frontages_wake_separately_and_keep_their_reserved_spots() {
    let data = assets();
    let occupied: Vec<_> = data.seed.characters.iter().map(|s| s.position_m).collect();
    // Two places per door after the first pass, real hardship placements too.
    let generated = cathedral_sim::generate_ambient(&data.nav, 1600, 0, &occupied, &[]).unwrap();
    let seed = data
        .seed
        .clone()
        .with_extra_ambient(generated.sheets)
        .unwrap();
    let mut city = opening(&seed, Office::Kindling);
    bindings(&city);
    let world = city.engine.world();
    let round = city.engine.round();
    let mut households = BTreeMap::<usize, Vec<ActorId>>::new();
    let mut bedless = 0;
    let mut corners = 0;
    for (id, person) in &world.characters {
        let Some(status) = &person.state.resident else {
            continue;
        };
        if status.resting_without_home {
            assert!(world.places.home_of(id).is_none());
            assert_eq!(round.home_rest(world, id), None);
            bedless += 1;
        }
        if !status.resting_at_household_frontage {
            continue;
        }
        let Some(HomeRest::Frontage { patch }) = round.home_rest(world, id) else {
            panic!("missing settled resident {id}");
        };
        let p = &data.nav.resident_places().patches[patch];
        let door = data.nav.door(p.home_building.as_deref().unwrap()).unwrap();
        let entry = world.places.home_of(id).unwrap();
        assert_eq!(entry.point, data.nav.node_point(door.node));
        assert_eq!(world.places.owner_of_home(&entry.id), Some(id));
        let spot = status.spot.as_deref().unwrap();
        assert_eq!(round.resident_reservations().owner(spot), Some(id));
        corners += usize::from(
            !data
                .nav
                .segment_walkable_exact(person.position_m(), entry.point),
        );
        if !matches!(door.node, 3497 | 721 | 642 | 639 | 635 | 636) {
            households.entry(door.node).or_default().push(id.clone());
        }
    }
    assert!(bedless > 100 && corners > 0);
    households.retain(|_, ids| ids.len() == 2);
    assert!(!households.is_empty());
    for ids in households.values() {
        let [a, b] = [0, 1].map(|i| world.places.home_of(&ids[i]).unwrap());
        assert_eq!(a.point, b.point);
        assert_ne!(a.id, b.id);
    }
    let dir = evidence("frontage");
    let start = city.now;
    let saved = dir.as_ref().map(|_| city.engine.checkpoint(start));
    // A real morning bell and the residents' own 05:00–07:00 spread.
    // Catch one pair parting early enough to replay in a short drive.
    let mut seen = BTreeSet::new();
    let mut selected = None;
    let plan: Value = serde_json::from_str(include_str!(
        "../../../../lore/places/ombreval_buildings.json"
    ))
    .unwrap();
    let mut candidates = Vec::new();
    for _ in 0..135 {
        city.step(Vec::new());
        for (&node, ids) in &households {
            let world = city.engine.world();
            for (who, other) in [(&ids[0], &ids[1]), (&ids[1], &ids[0])] {
                let person = &world.characters[who];
                let status = person.state.resident.as_ref().unwrap();
                if status.phase != ResidentPhase::Lingering
                    || !seen.insert(who.clone())
                    || city.now - start < 8.
                    || rest(&city, other.as_str()).is_none()
                {
                    continue;
                }
                assert_eq!(rest(&city, who.as_str()), None);
                assert_eq!(
                    city.engine
                        .round()
                        .resident_reservations()
                        .owner(status.spot.as_deref().unwrap()),
                    Some(who),
                );
                let point = data.nav.node_point(node);
                let door = data.nav.doors().iter().find(|d| d.node == node).unwrap();
                if door.building.starts_with("omb_")
                    && person.position_m().distance(point) < 9.
                    && let Some(view) = camera(&plan, door)
                {
                    candidates.push((node, who.clone(), other.clone(), city.now - start, view));
                }
            }
        }
        selected = candidates
            .iter()
            .find(|(_, _, other, lead, _)| {
                city.now - start >= *lead + 12.
                    && matches!(rest(&city, other.as_str()), Some(HomeRest::Frontage { .. }))
            })
            .cloned();
        if selected.is_some() {
            break;
        }
    }
    let (node, who, other, lead, (eye, yaw)) =
        selected.expect("one housemate wakes before the other");
    println!("#11 node {node} {who} rises at +{lead:.2}s while {other} rests");
    if let (Some(dir), Some(checkpoint)) = (dir, saved) {
        let door = data.nav.doors().iter().find(|d| d.node == node).unwrap();
        let view = format!(
            "{} {} {node} {who} {other} {lead:.3} {:.3} {:.3} {yaw:.3}\n",
            door.building, door.edge, eye.x, eye.z
        );
        std::fs::write(dir.join("view"), view).unwrap();
        export(&dir, "shared11", checkpoint);
    }
}

on_level_ground![
    the_porter_returns_the_regulars_finish_their_pots_and_the_same_man_leaves_at_kindling,
    shared_frontages_wake_separately_and_keep_their_reserved_spots,
];
