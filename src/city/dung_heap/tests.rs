use super::*;
use crate::city::{plan, segment_distance_squared};
use cathedral_backends::{save, world_data::load_world_seed};
use cathedral_sim as sim;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

fn navigation() -> Arc<sim::NavData> {
    static NAV: OnceLock<Arc<sim::NavData>> = OnceLock::new();
    NAV.get_or_init(|| {
        Arc::new(
            sim::NavData::from_parts(
                include_str!("../../../assets/world/navigation.json"),
                include_bytes!("../../../assets/world/navigation.bin"),
            )
            .unwrap()
            .with_rooms(sim::rooms::ROOMS_JSON)
            .unwrap(),
        )
    })
    .clone()
}

fn positions(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .iter()
        .copied()
        .map(Vec3::from_array)
}

#[test]
fn one_heap_and_one_drag_move_at_three_even_across_loads() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(CobbleRoadNetwork::from_roads(&plan::load().roads));
    install(&mut app);
    app.update();
    let world = app.world_mut();
    let mut pile = world.query_filtered::<(Entity, &Transform, &Visibility), With<Heap>>();
    let mut trails = world.query::<(&Smear, &Visibility)>();
    let (id, _, visibility) = pile.single(world).unwrap();
    assert_eq!(*visibility, Visibility::Hidden);
    assert!(trails.iter(world).all(|(_, v)| *v == Visibility::Hidden));
    assert_eq!(fly_position(None), None);

    // At 1x, 1,800 s after noon is midnight, 2,250 s is precisely 03:00.
    let clock = sim::WorldClock::new(3600.0, sim::Office::HighWick, 2, 0.05);
    for (now, expected) in [
        (0.0, 0),
        (1799.99, 0),
        (1800.0, 0),
        (2249.999, 0),
        (2250.0, 1),
        (2250.001, 1),
        (5849.99, 1),
        (5850.0, 2),
        (9450.0, 0),
        (16650.0, 2), // Bellday, not a reset
        (3600.0, 1),
        (-10800.0, 0), // noon on day -1
        (-7200.0, 1),
        (0.0, 0),
    ] {
        let t = clock.at(now);
        let state = WorldClockState {
            present: true,
            day: t.day,
            fraction: t.fraction,
            weekday: t.weekday,
            office: t.office,
            brightness: clock.brightness(now),
            ..default()
        };
        app.insert_resource(state).update();
        let world = app.world();
        let (entity, pose, visibility) = pile.single(world).unwrap();
        assert_eq!((entity, *visibility), (id, Visibility::Inherited));
        assert_eq!(pose.translation.xz(), COURTS[expected].at, "at {now}");
        assert_eq!(pose.translation.y, YARD);
        let flies = fly_position(Some(&state)).unwrap();
        assert_eq!(flies.xz(), pose.translation.xz());
        assert!((0.8..1.1).contains(&flies.y));
        let active: Vec<_> = trails
            .iter(world)
            .filter(|(_, v)| **v != Visibility::Hidden)
            .map(|(s, _)| s.0)
            .collect();
        assert_eq!(active, [expected]);
    }
    for unknown in [
        WorldClockState::default(),
        WorldClockState {
            present: true,
            fraction: f64::NAN,
            ..default()
        },
    ] {
        app.insert_resource(unknown).update();
        assert_eq!(*pile.single(app.world()).unwrap().2, Visibility::Hidden);
        assert!(
            trails
                .iter(app.world())
                .all(|(_, v)| *v == Visibility::Hidden)
        );
        assert_eq!(fly_position(Some(&unknown)), None);
    }
}

#[test]
fn three_frontages_leave_the_well_streets_and_resident_paths_clear() {
    let nav = navigation();
    let terraced = sim::NavData::terraced().unwrap();
    let city = plan::load();
    let well = city.fixtures.iter().find(|f| f.id == "three_curb").unwrap();
    let apron =
        Rect::from_center_size(Vec2::from_array(well.position), Vec2::from_array(well.size));
    let roads = CobbleRoadNetwork::from_roads(&city.roads);
    let heap = model::heap();
    let radius = positions(&heap)
        .map(|p| p.xz().length())
        .fold(0.0, f32::max);
    let tallest = positions(&heap).map(|p| p.y).fold(0.0, f32::max);
    assert!((1.0..1.3).contains(&radius) && (1.6..1.8).contains(&tallest));
    // The T grip rises well above the rough, broad mound.
    let grip: Vec<_> = positions(&heap).filter(|p| p.y > 1.59).collect();
    assert!(
        grip.iter()
            .any(|a| grip.iter().any(|b| a.distance(*b) > 0.37))
    );
    assert!(positions(&heap).any(|p| p.y > 0.66 && p.x > 0.0));
    let clearance = radius + nav.grid().agent_radius_m as f32;
    let point = |p: [f64; 2]| vec2(p[0] as f32, p[1] as f32);
    for (i, (building, usage)) in [
        ("omb_f0173", "storage"),
        ("omb_f0146", "residential"),
        ("omb_i0320", "trade"),
    ]
    .into_iter()
    .enumerate()
    {
        let Court { at, yaw, .. } = COURTS[i];
        let door = nav.door(building).unwrap();
        let front = city.buildings.iter().find(|b| b.id == building).unwrap();
        assert_eq!(front.use_name, usage);
        let a = Vec2::from_array(front.polygon[door.edge]);
        let b = Vec2::from_array(front.polygon[(door.edge + 1) % front.polygon.len()]);
        let out = -(b - a).normalize().perp() * plan::signed_area(&front.polygon).signum();
        let offset = at - (a + b) * 0.5;
        assert!(out.dot((Quat::from_rotation_y(yaw) * Vec3::Z).xz()) > 0.99);
        assert!((clearance..3.0).contains(&offset.dot(out)));
        assert!(offset.dot((b - a).normalize()).abs() + radius < a.distance(b) * 0.5);
        assert!(at.distance(point(nav.node_xz(door.node))) > clearance);
        assert!(!apron.inflate(clearance).contains(at));
        let gap = |a, b| segment_distance_squared(at, a, b).sqrt();
        for road in &city.roads {
            for edge in road.points.windows(2) {
                assert!(
                    gap(Vec2::from_array(edge[0]), Vec2::from_array(edge[1]))
                        > road.width_m * 0.5 + clearance,
                    "{building} near {}",
                    road.id
                );
            }
        }
        for nav in [nav.as_ref(), &terraced] {
            for (from, edges) in nav.adjacency().iter().enumerate() {
                for edge in edges {
                    assert!(
                        gap(point(nav.node_xz(from)), point(nav.node_xz(edge.to)))
                            > edge.half_width_m as f32 + clearance,
                        "{building} near node {from}"
                    );
                }
            }
            for patch in &nav.resident_places().patches {
                for spot in &patch.spots {
                    assert!(at.distance(point(spot.xz)) > clearance, "{}", spot.id);
                }
                for pair in patch
                    .graph_path
                    .windows(2)
                    .chain(patch.home_path.windows(2))
                {
                    assert!(
                        gap(point(pair[0]), point(pair[1])) > clearance,
                        "{}",
                        patch.id
                    );
                }
            }
        }

        let smear = model::smear(i, &roads, None);
        let near = |p: Vec2| positions(&smear).any(|v| v.xz().distance(p) < 0.08);
        assert!(near(COURTS[(i + 2) % 3].at) && near(at));
        assert!(!near(COURTS[(i + 1) % 3].at));
        assert!(positions(&smear).all(|v| v.is_finite() && !apron.contains(v.xz())));
        let mut crossing = positions(&smear)
            .filter(|v| roads.contains(v.xz()))
            .peekable();
        assert!(crossing.peek().is_some());
        assert!(crossing.all(|v| (v.y - 0.028).abs() < 0.0001));
        assert!(positions(&smear).any(|v| !roads.contains(v.xz()) && v.y < 0.0));
    }
}

/// Walls hold up the streets that the drags cross. In the level city nothing is left out.
#[test]
fn no_dirt_lies_on_the_face_of_a_wall() {
    let roads = CobbleRoadNetwork::from_roads(&plan::load().roads);
    let view = crate::city::terrain_trial::View::terraces();
    let mut left_out = 0;
    for i in 0..COURTS.len() {
        let [level, high] = [None, Some(&view)].map(|trial| model::smear(i, &roads, trial));
        let corners = |mesh: &Mesh| mesh.indices().unwrap().len();
        let fewer = corners(&level) - corners(&high);
        println!("KAJ_DIRT drag={i} squares left out={}", fewer / 6);
        // The street steps in the middle of a wall and at both edges of the hole for it,
        // so a crossing can take five rows of ten squares.
        assert!(fewer <= 80 * 6, "drag {i} lost {fewer} corners");
        left_out += fewer;
        let points: Vec<Vec3> = positions(&high).collect();
        let ground: Vec<f32> = points.iter().map(|p| view.ground(p.xz())).collect();
        let corners: Vec<usize> = high.indices().unwrap().iter().collect();
        for triangle in corners.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| ground[triangle[k]]);
            let fall = a.max(b).max(c) - a.min(b).min(c);
            assert!(
                fall <= model::EDGE_M,
                "{:?} falls {fall:.2}",
                points[triangle[0]]
            );
        }
    }
    assert!(left_out > 0);
}

// Private, opt-in evidence for one short drive. A normal test never writes
// anything. A pre-existing output folder or a symlink out of /tmp is an error.
fn fixtures() -> Option<PathBuf> {
    let parent = PathBuf::from(std::env::var_os("CATHEDRAL_72_EVIDENCE_DIR")?);
    assert!(parent.is_absolute() && parent.starts_with("/tmp"));
    let parent = parent.canonicalize().unwrap();
    assert!(parent.starts_with("/tmp") && parent != Path::new("/tmp"));
    let fresh = parent.join(format!("dung-72-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&fresh).unwrap();
    Some(fresh)
}

#[test]
fn three_high_wicks_in_the_full_town_keep_the_bencher_and_all_nine_keepers() {
    let output = fixtures();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let assets = root.join("assets");
    let read = |file: &str| std::fs::read_to_string(assets.join(file)).unwrap();
    let seed = load_world_seed(&assets, &root.join("lore")).unwrap();
    let nav = navigation();
    let areas = sim::AreaMap::from_json_str(&read("world/areas.json")).unwrap();
    let shelters = Arc::new(sim::ShelterMap::from_json_str(&read("world/shelters.json")).unwrap());
    let defaults: crate::config::AppConfig =
        ron::from_str(include_str!("../../../default_config.ron")).unwrap();
    let actors = defaults.smart_actors;
    let day_length = actors.clock.seconds_per_day;
    assert_eq!((actors.clock.start_day, day_length), (2, 3600.0));

    let mut opening_keepers = None;
    for (i, slot) in ["storehouse", "bencher", "trade"].into_iter().enumerate() {
        let day = actors.clock.start_day + i as i64;
        let config = sim::EngineConfig {
            fake_mode: true,
            sounds_enabled: actors.sounds.enabled,
            view_cone_degrees: f64::from(actors.sounds.view_cone_degrees),
            sound_cooldown_seconds: f64::from(actors.sounds.min_seconds_between_player_sounds),
            idle_mode: actors.idle_cognition.mode(),
            stage: actors.idle_cognition.stage(),
            idle_requires_news: actors.idle_cognition.require_news,
            idle_curiosity: actors.idle_cognition.curiosity(),
            night_office: actors.night_office.config(),
            nav: Some(nav.clone()),
            shelters: shelters.clone(),
            knowledge_enabled: actors.knowledge.enabled,
            case_packs: actors
                .knowledge
                .case_packs
                .iter()
                .map(|p| read(p))
                .collect(),
            clock: sim::WorldClock::new(
                day_length,
                sim::Office::HighWick,
                day,
                actors.clock.night_brightness,
            ),
            ring_the_offices: actors.clock.ring_the_offices,
            weather: sim::WeatherConfig {
                enabled: defaults.weather.enabled,
                seed: defaults.weather.seed,
                frequency: defaults.weather.frequency,
                mode: sim::WeatherMode::Forced(sim::WeatherKind::Clear),
            },
            ..default()
        };
        let mut engine = sim::Engine::new(
            config,
            &seed,
            areas.clone(),
            sim::SoundCatalog::from_toml_str(&read("sounds/catalog.toml")).unwrap(),
            sim::PromptEnv::new(
                &read("prompts/turn.j2"),
                &read("prompts/night.j2"),
                &read("prompts/strings.toml"),
            )
            .unwrap(),
            Box::new(sim::FakeCognition::new()),
            Box::new(sim::NullTranscription),
            Box::new(sim::NullTts),
            Box::new(sim::NullSight),
            sim::Capabilities::new(true, false, false, false, false, sim::TtsBackendKind::Off),
            (sim::Vec3::new(0.0, sim::WALK_Y, 95.0), std::f64::consts::PI),
            0,
            0.0,
        )
        .unwrap();
        let state = engine
            .poll(0.0, vec![])
            .into_iter()
            .find_map(|msg| match msg {
                sim::EngineMessage::Clock {
                    day,
                    day_fraction,
                    office,
                    weekday,
                    brightness,
                    scale,
                    seconds_per_day,
                } => Some(WorldClockState {
                    present: true,
                    day,
                    fraction: day_fraction,
                    office,
                    weekday,
                    brightness,
                    scale,
                    seconds_per_day,
                }),
                _ => None,
            })
            .unwrap();
        assert_eq!((state.day, state.fraction, state.scale), (day, 0.5, 1.0));
        assert_eq!(court(Some(&state)), Some(i));
        let sources = engine.round().sources();
        assert_eq!(sources.len(), 9);
        let keepers: Vec<_> = sources.iter().map(|s| s.keeper.clone().unwrap()).collect();
        assert_eq!(keepers.iter().collect::<BTreeSet<_>>().len(), 9);
        assert_eq!(
            *opening_keepers.get_or_insert_with(|| keepers.clone()),
            keepers
        );
        let well = sources.iter().find(|s| s.name == "Three-Curb").unwrap();
        // The unmodified opening puts Havise Rasp at this curb.
        assert_eq!(well.keeper.as_ref().unwrap().as_str(), "p006n");
        assert_eq!(
            well.draw_point,
            nav.node_point(nav.place("Three-Curb").unwrap().node)
        );
        let bencher = sim::ActorId::from_raw("bnpro");
        assert!(!keepers.contains(&bencher));
        let home = engine.world().places.home_of(&bencher).unwrap();
        assert_eq!(
            home.point,
            nav.node_point(nav.door("omb_f0146").unwrap().node)
        );
        let checkpoint = engine.checkpoint(0.0);
        checkpoint.verify(engine.config(), &areas).unwrap();
        assert_eq!(checkpoint.now, 0.0);
        assert_eq!(
            (checkpoint.label.day, checkpoint.label.office),
            (day, sim::Office::HighWick)
        );
        println!(
            "\nDUNG_72_SLOT={slot} day={day} time=12:00:00 office=high_wick now={:.3}",
            checkpoint.now
        );
        if let Some(dir) = &output {
            save::write_slot(
                dir,
                slot,
                &save::SaveGame {
                    checkpoint,
                    host: default(),
                },
            )
            .unwrap();
        }
    }
    if let Some(dir) = output {
        println!("DUNG_72_FIXTURES={}", dir.display());
    }
}
