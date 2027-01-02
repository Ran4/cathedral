//! #99. No substitutes for the keepers, customers, vendors or player.
//! Only the weather and starting office differ from an ordinary opening.
use super::*;
use cathedral_sim::{
    WALK_Y,
    round::hungry_ox::{DOOR, OUTWARD_YAW, REGULARS},
};

const OX: &str = "The Hungry Ox";

fn bindings(city: &City) {
    let round = city.engine.round();
    assert_eq!(city.engine.world().characters.len(), 520);
    assert_eq!(round.enrolled(), 514);
    let keepers: Vec<_> = round
        .sources()
        .iter()
        .map(|s| (s.name.as_str(), s.keeper.as_ref().unwrap().as_str()))
        .collect();
    assert_eq!(
        keepers,
        [
            ("Ford Well", "p002k"),
            ("Chain Well", "p0085"),
            ("Bitter Well", "p008a"),
            ("Three-Curb", "p006n"),
            ("Lodge Well", "p002b"),
            ("Slate Cistern", "p006f"),
            ("Tenter Cistern", "p002c"),
            ("Reed Cistern", "p0035"),
            ("Step Cistern", "p0066"),
        ]
    );
    let pot = round
        .stalls()
        .iter()
        .find(|s| s.name == "The Hungry Ox pot")
        .unwrap();
    assert_eq!(pot.vendor.as_ref().unwrap().as_str(), "g5brt");
    for (who, _) in REGULARS {
        assert!(
            round
                .stalls()
                .iter()
                .all(|s| s.vendor.as_ref().is_none_or(|v| v.as_str() != who))
        );
    }
}

fn here(city: &City) -> [bool; 2] {
    city.engine.round().ox_drinkers(city.engine.world())
}

fn positions(city: &City) -> [Vec3; 2] {
    REGULARS.map(|(who, _)| city.position_of(who))
}

#[test]
fn the_painted_edge_and_two_walkable_jambs_are_across_the_house_from_the_pot() {
    let nav = &assets().nav;
    let door = nav.door("named_hungry_ox").unwrap();
    assert_eq!((door.edge, door.node), (0, 718));
    let lane = nav.node_point(door.node);
    let place = nav.place(OX).unwrap();
    assert_eq!(place.node, 530);
    assert!(nav.node_point(place.node).distance(lane) > 28.0);

    let plan: Value = serde_json::from_slice(
        &std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../lore/places/ombreval_buildings.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let house = plan["buildings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["id"] == door.building)
        .unwrap();
    let corner = |i: usize| {
        let p = &house["polygon"][i];
        Vec3::new(p[0].as_f64().unwrap(), WALK_Y, p[1].as_f64().unwrap())
    };
    let (a, b) = (corner(door.edge), corner(door.edge + 1));
    assert!(DOOR.distance((a + b) * 0.5) < 0.001);
    let outward = Vec3::new(-OUTWARD_YAW.sin(), 0.0, -OUTWARD_YAW.cos());
    assert!((b - a).normalize().dot(outward).abs() < 0.001);
    assert!((lane - DOOR).dot(outward) > 0.8);
    for (_, at) in REGULARS {
        assert!(nav.segment_walkable_exact(lane, at));
        assert!(at.distance(lane) > 1.1 && at.distance(DOOR) < 2.0);
        assert!((at - DOOR).dot(outward) > 0.4);
    }
    assert!(REGULARS[0].1.distance(REGULARS[1].1) > 2.5);
}

// Optional export for the hidden walking view. Require a pre-existing,
// private root under /tmp, make a fresh directory, never overwrite a slot.
fn evidence(city: &City) {
    let Some(base) = std::env::var_os("CATHEDRAL_99_EVIDENCE_DIR") else {
        return;
    };
    let base = PathBuf::from(base);
    assert!(base.starts_with("/tmp") && base.canonicalize().unwrap() == base);
    let dir = base.join(format!("hungry-ox-99-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    save::write_slot(
        &dir,
        "ox99",
        &SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        },
    )
    .unwrap();
    println!("OX_99_FIXTURES={}", dir.display());
}

#[test]
fn regulars_walk_to_the_sign_and_resume_their_round() {
    let mut config = config_with_case(Office::Lamplight);
    config.clock = WorldClock::new(3600.0, Office::Lamplight, OPENING_DAY, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, &assets().seed, Vec3::new(0.0, WALK_Y, 95.0));
    city.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    city.step_seconds = WALK_STEP;
    bindings(&city);
    assert_eq!(here(&city), [false; 2]);
    for (i, (who, at)) in REGULARS.into_iter().enumerate() {
        let id = ActorId::from_raw(who);
        let round = city.engine.round();
        let start = city.position_of(who);
        assert_eq!(
            city.engine.world().characters[who].name(),
            ["Ewart Alder", "Renn of the Slip"][i]
        );
        assert!(start.distance(assets().seed.character(&id).unwrap().position_m) <= 20.0);
        assert!(start.distance(at) > 55.0);
        let lead = |day, office| {
            round
                .leads_of(&id, WorldTime::at_office(day, office))
                .remove(0)
        };
        assert_eq!(lead(0, Office::Dayspring).label, "The Lanthorn");
        assert_eq!(lead(2, Office::HighWick).label, "their home");
        assert_ne!(lead(2, Office::Waning).label, OX);
        for office in [Office::Lamplight, Office::Snuffing] {
            let post = lead(2, office);
            assert_eq!(post.label, OX);
            assert_eq!(post.at, at);
        }
        assert_eq!(lead(3, Office::Watch).label, "their home");
    }
    let mut walked = [0.0; 2];
    let mut together = 0.0;
    while city.now < 390.0 && together < 8.0 {
        let before = positions(&city);
        city.step(Vec::new());
        for (i, p) in positions(&city).into_iter().enumerate() {
            let step = p.distance(before[i]);
            assert!(
                step < 1.22 && assets().nav.is_walkable(p.x, p.z),
                "{} jumped to {p:?}",
                REGULARS[i].0
            );
            walked[i] += step;
        }
        together = if here(&city) == [true; 2] {
            together + WALK_STEP
        } else {
            0.0
        };
    }
    let (hour, minute) = clock(&city).hour_minute();
    println!(
        "#99 {hour:02}:{minute:02} at {:?}, walked {walked:?} m",
        positions(&city)
    );
    assert!(
        together >= 8.0,
        "walks {:?}",
        REGULARS.map(|(id, _)| city.engine.round().errand_debug(&ActorId::from_raw(id)))
    );
    assert_eq!(clock(&city).office, Office::Lamplight);
    for (i, (who, at)) in REGULARS.into_iter().enumerate() {
        let actor = &city.engine.world().characters[who];
        assert!(walked[i] > 55.0 && !actor.is_walking());
        assert!(actor.position_m().distance(at) <= 0.12);
        assert_eq!(actor.facing_yaw(), OUTWARD_YAW);
        assert_eq!(actor.speed(), 0.0);
    }
    bindings(&city);
    evidence(&city);

    let mut loaded = City::restored(&city.capture(), city.spatial_seq).unwrap();
    loaded.step_seconds = WALK_STEP;
    for _ in 0..50 {
        loaded.step(Vec::new());
        assert_eq!(here(&loaded), [true; 2]);
    }
    // Only accelerate the wait. Cross curfew and midnight on the actual
    // clock, then follow the first steps away after the Watch bell.
    faster(&mut loaded);
    let mut after_midnight = false;
    while loaded.now < city.now + 50.0 && clock(&loaded).office != Office::Watch {
        if clock(&loaded).office == Office::Snuffing {
            after_midnight |= clock(&loaded).day == OPENING_DAY + 1;
        } else {
            assert_eq!(here(&loaded), [true; 2]);
        }
        loaded.step(Vec::new());
    }
    assert!(after_midnight);
    // Since the streets were shut they have been on their way in to a seat (`evening.rs`), but at this
    // pace there was no time to walk to it.
    let past_the_wall = |city: &City, who: &str| {
        let at = city.position_of(who);
        let [along, into] = super::ox_room::own(at.x, at.z);
        (0.0..20.0).contains(&along) && (0.0..27.55).contains(&into)
    };
    slower(&mut loaded);
    assert_eq!(clock(&loaded).office, Office::Watch);
    assert_eq!(here(&loaded), [false; 2]);
    loaded.step_until(
        160,
        "both walking home",
        |_, _| vec![],
        |city, _| {
            REGULARS.iter().all(|&(who, at)| {
                !past_the_wall(city, who) && city.position_of(who).distance(at) > 2.0
            })
        },
    );
    bindings(&loaded);
}

on_level_ground![regulars_walk_to_the_sign_and_resume_their_round];
