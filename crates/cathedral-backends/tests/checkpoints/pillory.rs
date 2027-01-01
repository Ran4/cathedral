//! #71. Never seed the two actors in isolation. Keep all nine keepers,
//! customers, the shipped case and Gile's real door by the River Gate.
use super::*;
use cathedral_sim::{
    HUNGER_HUNGRY, WALK_Y,
    custody::{
        self, COMMITTED_ROAM_M,
        pillory::{self as stocks, ATTENDANT, AUBIN, FEET},
    },
    round::hangman::GILE,
};

const SPAWN: Vec3 = Vec3::new(0.0, WALK_Y, 95.0);
const INMATES: [&str; 7] = [
    "p0055", "p0056", "p0057", "p0059", "p005a", "p005c", "p005f",
];

fn city_at(day: i64, office: Office) -> City {
    let mut config = config_with_case(office);
    config.clock = WorldClock::new(3600.0, office, day, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, &assets().seed, SPAWN);
    city.step_seconds = WALK_STEP;
    city
}

fn keepers(city: &City) {
    let round = city.engine.round();
    let bound: Vec<_> = round
        .sources()
        .iter()
        .map(|s| (s.name.as_str(), s.keeper.as_ref().unwrap().as_str()))
        .collect();
    assert_eq!(
        bound,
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
    for who in [GILE, AUBIN] {
        assert!(
            round
                .stalls()
                .iter()
                .all(|s| s.vendor.as_ref().is_none_or(|v| v.as_str() != who))
        );
    }
    let pot = round
        .stalls()
        .iter()
        .find(|s| s.name == "The Bell and Ladle pot")
        .unwrap();
    assert_eq!(pot.vendor.as_ref().unwrap().as_str(), "gr8tp");
}

#[test]
fn pillory_calendar_keeps_the_five_dinners_the_ladle_and_bellfoot() {
    let city = city_at(4, Office::HighWick);
    keepers(&city);
    let id = ActorId::from_raw(GILE);
    assert_eq!(city.engine.world().characters[AUBIN].name(), "Aubin Clove");
    let round = city.engine.round();
    let noon = WorldTime::at_office(2, Office::HighWick);
    let square = &round.leads_of(&id, noon)[0];
    assert!(square.at.distance(ATTENDANT) < 9.0 - stocks::AT_POST);
    for day in 0..7 {
        let market = matches!(day, 2 | 5);
        let at = |office| {
            round.leads_of(&id, WorldTime::at_office(day, office))[0]
                .label
                .clone()
        };
        assert_eq!(
            at(Office::HighWick),
            if market {
                "The Bellstand"
            } else {
                "their home"
            }
        );
        assert_eq!(
            at(Office::Waning),
            if day == 0 {
                "The Lanthorn"
            } else {
                "The Bellstand"
            }
        );
        assert_eq!(at(Office::Lamplight), "The Bellstand");
        assert_eq!(at(Office::Snuffing), "Bellfoot Passage");
        assert_eq!(at(Office::Watch), "Bellfoot Passage");
        let clock = WorldClock::new(3600.0, Office::Dayspring, day, 0.05);
        for (now, active) in [
            (749.999, false),
            (750.0, market),
            (1199.999, market),
            (1200.0, false),
        ] {
            assert_eq!(stocks::scheduled(clock.at(now)), active, "day {day}, {now}");
        }
    }
}

#[test]
fn pillory_rejects_a_new_sentence_a_release_and_a_new_arrest() {
    let city = city_at(2, Office::HighWick);
    keepers(&city);
    let id = ActorId::from_raw(AUBIN);
    let original = city.position_of(AUBIN);
    for case in 0..3 {
        let mut world = city.engine.world().clone();
        let cell = custody::stone_house(&world.places).unwrap();
        world.custody.release(&id).unwrap();
        match case {
            0 => {}
            1 => world
                .custody
                .seed_held(id.clone(), cell, 45, Office::Lamplight, 2.75),
            _ => {
                world
                    .custody
                    .seize(id.clone(), ActorId::from_raw("p009w"), None, cell, 0.0);
                world.custody.commit(&id, 0.0).unwrap();
            }
        }
        let before = world.custody.clone();
        custody::follow_escorts(&mut world, STEP);
        assert_eq!(world.custody, before);
        assert_eq!(world.characters[&id].position_m(), original);
        assert!(!stocks::occupied(&world));
    }
}

#[test]
fn pillory_a_hand_can_halt_the_walk_and_a_release_ends_it() {
    let city = city_at(2, Office::HighWick);
    keepers(&city);
    let mut world = city.engine.world().clone();
    let id = ActorId::from_raw(AUBIN);
    let keeper = ActorId::from_raw("hrnsk");
    let start = city.position_of(AUBIN);
    let observer = start + Vec3::Z;
    world
        .update_positions(
            1,
            &[SpatialActorUpdate::new(
                ActorId::from_raw(PLAYER),
                observer,
                None,
            )],
        )
        .unwrap();
    custody::follow_escorts(&mut world, 0.0);
    assert!(world.characters[&id].is_walking());
    assert_eq!(world.characters[&id].position_m(), start);
    for step in 1..=35 {
        world.step_movement(STEP, &assets().nav, Some(observer));
        custody::follow_escorts(&mut world, step as f64 * STEP);
    }
    let at = world.characters[&id].position_m();
    assert!(at.distance(start) > 2.0 && !stocks::occupied(&world));
    assert!(world.custody.grab(&id, keeper.clone()));
    custody::follow_escorts(&mut world, 1.8);
    assert!(!world.characters[&id].is_walking());
    world.custody.let_go(&id, &keeper);
    custody::follow_escorts(&mut world, 1.85);
    assert!(world.characters[&id].is_walking());
    assert_eq!(world.characters[&id].position_m(), at);

    // At a high clock scale the bell can also catch him between the
    // two stations. Turn around, without completing the outward leg.
    let mut late = world.clone();
    late.current_time = Some(WorldTime::at_office(2, Office::Waning));
    custody::follow_escorts(&mut late, 1.9);
    assert_eq!(late.characters[&id].position_m(), at);
    assert_eq!(
        late.characters[&id]
            .state
            .movement
            .as_ref()
            .unwrap()
            .path
            .last(),
        Some(&start)
    );
    assert!(!stocks::occupied(&late));

    world.custody.release(&id).unwrap();
    custody::follow_escorts(&mut world, 1.9);
    assert!(!world.characters[&id].is_walking() && !world.custody.holds(&id));
    assert_eq!(world.characters[&id].position_m(), at);
    assert!(!stocks::occupied(&world));
}

#[test]
fn pillory_return_respects_a_new_arrival_in_the_cell() {
    let city = city_at(5, Office::HighWick);
    keepers(&city);
    let id = ActorId::from_raw(AUBIN);
    let visitor = ActorId::from_raw("hj6br");
    let player = ActorId::from_raw(PLAYER);
    let start = city.position_of(AUBIN);
    let mut world = city.engine.world().clone();
    let cell = custody::stone_house(&world.places).unwrap();
    let count = world.custody.arrest_count();
    custody::follow_escorts(&mut world, STEP);
    assert!(stocks::occupied(&world));
    assert_eq!(world.custody.arrest_count(), count);

    // Exercise an actual escort arrival. Let the ordinary standing
    // allocator fill the gap while Aubin is at the Bellstand.
    world
        .update_positions(
            1,
            &[SpatialActorUpdate::new(player.clone(), cell.point, None)],
        )
        .unwrap();
    world
        .custody
        .seize(visitor.clone(), player.clone(), None, cell.clone(), 0.1);
    custody::follow_escorts(&mut world, 0.1);
    assert_eq!(world.characters[&visitor].position_m(), start);
    assert!(world.custody.is_confined(&visitor));
    world
        .update_positions(2, &[SpatialActorUpdate::new(player, SPAWN, None)])
        .unwrap();
    world.current_time = Some(WorldTime::at_office(5, Office::Waning));
    custody::follow_escorts(&mut world, 450.0);
    assert_eq!(world.custody.arrest_count(), count + 1);
    assert_eq!(world.custody.get(&id).unwrap().station, cell);
    assert_eq!(world.characters[&visitor].position_m(), start);
    let new_place = world.characters[&id].position_m();
    assert!(new_place.distance(start) > 0.72);
    assert!(new_place.distance(cell.point) < COMMITTED_ROAM_M);
}

// These are observations of the journey, never overrides of the cast.
fn evidence() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("CATHEDRAL_71_EVIDENCE_DIR")?);
    assert!(root.is_absolute() && root.starts_with("/tmp"));
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    assert!(root.starts_with("/tmp"));
    let dir = root.join(format!("pillory-71-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    Some(dir)
}

fn record(dir: &Option<PathBuf>, city: &City, slot: &str) {
    let t = clock(city);
    let (h, m) = t.hour_minute();
    println!(
        "#71 {} {h:02}:{m:02} {slot} {:.2}s  Aubin {:?}, Gile {:?}, hunger {:.1}",
        t.weekday.label(),
        city.now,
        city.position_of(AUBIN),
        city.position_of(GILE),
        city.engine.world().characters[GILE].needs().hunger
    );
    if let Some(dir) = dir {
        let game = SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        };
        save::write_slot(dir, slot, &game).unwrap();
    }
}

fn reload(city: &City) -> City {
    let mut saved = City::restored(&city.capture(), city.spatial_seq).unwrap();
    saved.step_seconds = WALK_STEP;
    saved
}

#[test]
fn pillory_two_full_market_walks_and_an_ordinary_dinner() {
    let dir = evidence();
    for day in [2, 5] {
        let mut city = city_at(day, Office::Dayspring);
        keepers(&city);
        let id = ActorId::from_raw(AUBIN);
        let hangman = ActorId::from_raw(GILE);
        let authored = assets().seed.character(&hangman).unwrap().position_m;
        let home = city.engine.world().places.home_of(&hangman).unwrap().point;
        let cell = custody::stone_house(&city.engine.world().places).unwrap();
        let start = city.position_of(AUBIN);
        let others = INMATES.map(|who| (ActorId::from_raw(who), city.position_of(who)));
        assert!(city.position_of(GILE).distance(authored) <= 20.0);
        assert!(home.distance(ATTENDANT) > 300.0);
        assert!(city.engine.world().characters[GILE].needs().hunger < HUNGER_HUNGRY);
        let mut commands = Vec::new();
        // Keep the shipped weather timeline for Highmarket. Contrast
        // a clear Lowmarket, with the player away for both changes.
        let watched = day == 2;
        if !watched {
            commands.push(EngineCommand::SetWeatherOverride {
                kind: WeatherKind::Clear,
                intensity: None,
            });
        }
        // From his bed to the stocks he goes through half the town.
        let across = assets()
            .nav
            .connected_route(city.position_of(GILE), ATTENDANT, 0.0);
        let across = across.unwrap().length_m;
        assert!(across > 400.0, "{across}");
        let mut gile_walked = 0.0;
        let mut prisoner_walked = 0.0;
        let mut at_work = 0.0;
        let mut trip_saved = false;
        let mut shots = BTreeSet::new();
        while city.now < 1240.0 {
            let prev = clock(&city).office;
            let (g, a) = (city.position_of(GILE), city.position_of(AUBIN));
            let out = city.step(std::mem::take(&mut commands));
            let t = clock(&city);
            let world = city.engine.world();
            let round = city.engine.round();
            let gile = &world.characters[GILE];
            let aubin = &world.characters[AUBIN];
            let record_of = world.custody.get(&id).expect("no accidental walkout");
            assert!(record_of.authored && record_of.state == Confinement::Committed);
            assert!(record_of.notice_id.is_none() && aubin.state.intent.is_none());
            assert!(aubin.position_m().distance(record_of.station.point) <= COMMITTED_ROAM_M);
            for (who, at) in &others {
                assert_eq!(world.characters[who].position_m(), *at, "{who}");
                assert_eq!(world.custody.get(who).unwrap().station, cell);
            }
            let dg = gile.position_m().distance(g);
            let da = aubin.position_m().distance(a);
            assert!(
                dg <= 1.21
                    && assets()
                        .nav
                        .is_walkable(gile.position_m().x, gile.position_m().z),
                "day {day}, Gile jumped from {g:?} to {:?}",
                gile.position_m()
            );
            gile_walked += dg;
            assert!(
                assets()
                    .nav
                    .is_walkable(aubin.position_m().x, aubin.position_m().z)
            );
            if watched {
                assert!(da <= 1.21, "visible jump {a:?} to {:?}", aubin.position_m());
                prisoner_walked += da;
            } else if t.office != prev {
                assert!(da > 35.0 && !aubin.is_walking());
                assert!(
                    !out.iter()
                        .any(|e| matches!(e, EngineMessage::Movement { moved }
                    if moved.iter().any(|m| m.actor_id == id))),
                    "no interpolation across town"
                );
            } else {
                assert_eq!(da, 0.0);
            }
            let occupied = stocks::occupied(world);
            let serving = round.hangman_at_pillory(world);
            assert!(round.hangman_at_ladle(world, t).is_none());
            if t.office != Office::HighWick {
                assert!(!occupied && serving.is_none());
            }
            match t.office {
                Office::Dayspring => {
                    assert_eq!(aubin.position_m(), start);
                    assert_eq!(record_of.station, cell);
                    if watched && city.now >= 730.0 && shots.insert("before") {
                        record(&dir, &city, "before");
                        commands.push(city.stand_at(FEET + Vec3::X * 3.8));
                    }
                }
                Office::HighWick => {
                    if !watched || city.now > 790.0 {
                        assert!(
                            occupied,
                            "day {day} at {:.2}s, {:?}",
                            city.now,
                            aubin.position_m()
                        );
                    }
                    if occupied {
                        assert_eq!(record_of.station.point, FEET);
                        assert_eq!(
                            record_of.station.place_id,
                            world.places.named("The Bellstand").unwrap().id
                        );
                        assert!(!record_of.station.stone_house && !aubin.is_walking());
                        assert_eq!(aubin.facing_yaw(), stocks::FACING);
                    }
                    if let Some(at) = serving {
                        assert!(occupied && at == gile.position_m() && !gile.is_walking());
                        let to = FEET + Vec3::X * 0.45 - at;
                        assert!((gile.facing_yaw() - (-to.x).atan2(-to.z)).abs() < 1e-6);
                        at_work += WALK_STEP;
                        if city.now >= 900.0
                            && gile.needs().hunger > 150.0
                            && shots.insert("served")
                        {
                            record(&dir, &city, if watched { "market" } else { "lowmarket" });
                            city = reload(&city);
                            assert!(stocks::occupied(city.engine.world()));
                            assert_eq!(
                                city.engine.round().hangman_at_pillory(city.engine.world()),
                                Some(at)
                            );
                        }
                    } else if watched && !trip_saved && prisoner_walked > 6.0 && aubin.is_walking()
                    {
                        city = reload(&city);
                        trip_saved = true;
                        assert!(city.engine.world().characters[AUBIN].is_walking());
                    }
                }
                Office::Waning => {
                    if prev == Office::HighWick && watched {
                        assert!(aubin.is_walking());
                        record(&dir, &city, "returning");
                    }
                    if !watched || city.now > 1235.0 {
                        assert_eq!(record_of.station, cell);
                        assert!(
                            !aubin.is_walking()
                                && aubin.position_m().distance(start) <= stocks::AT_POST
                        );
                        if watched && shots.insert("cell") {
                            record(&dir, &city, "cell");
                        }
                    }
                }
                _ => panic!("unexpected office {:?}", t.office),
            }
        }
        println!(
            "#71 day {day}, Gile walked {gile_walked:.1} m, served {at_work:.1} s, Aubin walked {prisoner_walked:.1} m"
        );
        assert!(gile_walked > 0.95 * across && at_work > 300.0 && shots.contains("served"));
        if watched {
            assert!(trip_saved && prisoner_walked > 80.0 && shots.contains("cell"));
        }
        keepers(&city);
    }
    let mut city = city_at(4, Office::HighWick);
    keepers(&city);
    let at = city.position_of(AUBIN);
    let home = city
        .engine
        .world()
        .places
        .home_of(&ActorId::from_raw(GILE))
        .unwrap()
        .point;
    let mut dinner = false;
    while city.now < 438.0 {
        city.step(Vec::new());
        assert_eq!(city.position_of(AUBIN), at);
        assert!(!stocks::occupied(city.engine.world()));
        assert!(
            city.engine
                .round()
                .hangman_at_pillory(city.engine.world())
                .is_none()
        );
        let gile = &city.engine.world().characters[GILE];
        if gile.position_m().distance(home) <= 5.0 && gile.needs().hunger > 150.0 {
            dinner = true;
            record(&dir, &city, "ordinary");
            break;
        }
    }
    assert!(dinner, "Gile must still eat at the River Gate on Fifth");
    if let Some(dir) = dir {
        println!("PILLORY_71_FIXTURES={}", dir.display());
    }
}

on_level_ground![pillory_two_full_market_walks_and_an_ordinary_dinner];
