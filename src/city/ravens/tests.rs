use super::*;
use crate::{
    city::{CobbleRoadNetwork, CutMarginProfile, build_city, terrain_trial::View},
    controller::CollisionWorld,
    materials::WindowGlassMaterial,
    mesh_batch::IDLE_BATCH_VERTICES,
    scene::CathedralPlugin,
    soundscape::NORTH_TOWER_NESTS,
};
use bevy::{
    asset::AssetPlugin,
    camera::CameraProjection,
    light::atmosphere::ScatteringMedium,
    mesh::VertexAttributeValues,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
};
use cathedral_sim::{AreaMap, NavData, WorldClock, dogs};

/// Who looks matters only for the gloss.
const NOBODY: model::Sight = model::Sight {
    eye: Vec3::ZERO,
    glass: false,
};

fn pose(clock: &WorldClockState, index: usize) -> Pose {
    super::pose(clock, index, None)
}

fn clock(day: i64, office: Office, elapsed: f64) -> WorldClockState {
    let sim = WorldClock::new(3600.0, office, day, 0.05);
    let t = sim.at(elapsed);
    WorldClockState {
        present: true,
        day: t.day,
        weekday: t.weekday,
        fraction: t.fraction,
        office: t.office,
        brightness: sim.brightness(elapsed),
        seconds_per_day: sim.seconds_per_day(),
        ..default()
    }
}

fn seats_filled(time: &WorldClockState) -> usize {
    SEATS
        .iter()
        .enumerate()
        .filter(|&(i, &x)| pose(time, i).feet == ROOST + Vec3::X * x)
        .count()
}

#[test]
fn all_seven_days_follow_the_shipped_butcher_template() {
    let rounds: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/world/rounds.json")).unwrap();
    let trade = rounds["occupations"]["butcher"].as_str().unwrap();
    let legs = rounds["archetypes"][trade]["legs"].as_array().unwrap();
    let areas = AreaMap::from_json_str(include_str!("../../../assets/world/areas.json")).unwrap();
    assert!(
        rounds["workplaces"]["butcher"]
            .as_array()
            .unwrap()
            .iter()
            .any(|at| at == "The Shambles")
    );
    for day in 0..7 {
        for office in [Office::Dayspring, Office::Waning] {
            let time = clock(day, office, 90.0);
            let weekday = serde_json::to_value(time.weekday).unwrap();
            let from = serde_json::to_value(office).unwrap();
            // Later eligible overrides win, as in round::active_leg.
            let leg = legs
                .iter()
                .rev()
                .find(|leg| {
                    leg["from"] == from
                        && leg["only_on"]
                            .as_array()
                            .is_none_or(|days| days.contains(&weekday))
                })
                .unwrap();
            if leg["doing"] == "pray" {
                assert_eq!(time.weekday, Weekday::Bellday);
                assert_eq!(seats_filled(&time), 10);
                continue;
            }
            assert_eq!(leg["doing"], "trade");
            let place = match leg["at"].as_str().unwrap() {
                "workplace" => "The Shambles",
                name => name,
            };
            assert_eq!(seats_filled(&time), 2);
            for i in 0..8 {
                let bird = pose(&time, i);
                let area = areas.containing_area(bird.feet.as_dvec3()).unwrap();
                assert_eq!(area.label, place);
                assert!(bird.feet.y < 0.16 && bird.spread == 0.0);
            }
        }
    }
}

#[test]
fn launch_waits_for_the_last_stroke_then_the_same_line_comes_home() {
    let dawn = |t| clock(1, Office::Dayspring, t);
    let dusk = |t| clock(1, Office::Lamplight, t);
    let bell = office_bell_span_seconds(Office::Dayspring);
    assert_eq!(seats_filled(&WorldClockState::default()), 10);
    assert_eq!(seats_filled(&dawn(-1.0)), 10);
    assert_eq!(seats_filled(&dawn(bell - 0.01)), 10);
    assert_eq!(seats_filled(&dawn(bell + 0.40)), 9);
    assert!(pose(&dawn(bell + 1.2), 0).feet.y < ROOST.y - 2.0);
    assert_eq!(seats_filled(&dawn(bell + 4.0)), 2);
    assert_eq!(seats_filled(&dusk(-0.1)), 2);
    assert_eq!(seats_filled(&dusk(36.0)), 10);
    assert_eq!(seats_filled(&clock(1, Office::Snuffing, 0.0)), 10);
    for t in (0..=400).map(|i| f64::from(i) * 0.1) {
        let out = dawn(bell + t);
        let back = dusk(t);
        for i in 8..10 {
            let home = pose(&dawn(0.0), i).feet;
            assert_eq!(pose(&out, i).feet, home);
            assert_eq!(pose(&back, i).feet, home);
            assert!(home.distance(NORTH_TOWER_NESTS) < 11.0);
        }
        assert_eq!(seats_filled(&clock(7, Office::Dayspring, bell + t)), 10);
        assert_eq!(seats_filled(&clock(7, Office::Lamplight, t)), 10);
    }
    for i in 0..8 {
        let morning = pose(&dawn(bell + 12.0 + 0.53 * i as f64), i);
        let evening = pose(&dusk(20.0 + 0.53 * (7 - i) as f64), i);
        assert!(morning.feet.xz().distance(vec2(-91., 143.5)) < 3.0);
        assert!(morning.feet.y > 28.0 && morning.spread == 1.0);
        assert!(morning.facing.x < 0.0 && morning.facing.y > 0.0);
        assert!(morning.feet.distance(evening.feet) < 0.001);
        assert!(morning.facing.dot(evening.facing) < -0.999);
    }
}

#[test]
fn the_scaffold_supports_the_flock_and_all_three_routes_clear_the_city() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), CathedralPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<ScatteringMedium>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city);
    app.update();
    // The scaffold deliberately adds no collider. Cast down onto the
    // rendered rail, including either foot and the tips of the toes.
    let world = app.world_mut();
    let mut batches = world.query::<(&Name, &Mesh3d, &Transform)>();
    let (_, handle, transform) = batches
        .iter(world)
        .find(|(name, ..)| name.starts_with("Lanthorn scaffold ["))
        .unwrap();
    let mesh = world.resource::<Assets<Mesh>>().get(&handle.0).unwrap();
    let points = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let Some(bevy::mesh::Indices::U32(ids)) = mesh.indices() else {
        panic!("no scaffold triangles")
    };
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for &point in points {
        let p = transform.transform_point(Vec3::from_array(point));
        lo = lo.min(p);
        hi = hi.max(p);
    }
    for (i, offset) in SEATS.iter().enumerate() {
        let feet = pose(&clock(7, Office::HighWick, 0.), i).feet;
        assert_eq!(feet, ROOST + Vec3::X * *offset);
        for dz in [-0.11, 0., 0.11] {
            let eye = feet + vec3(0., 2., dz);
            let hit = ray_mesh_intersection(
                Ray3d::new(eye, Dir3::NEG_Y),
                &transform.compute_affine(),
                points,
                None,
                Some(ids),
                None,
                Backfaces::Cull,
            )
            .unwrap();
            assert!((hit.distance - 2.).abs() < 0.001, "seat {i} at {feet}");
        }
    }
    let city = app.world().resource::<CollisionWorld>();
    let roads = app.world().resource::<CobbleRoadNetwork>();
    let margin = app.world().resource::<CutMarginProfile>();
    let nav = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let gnaw = dogs::seed_pack(&nav)
        .into_iter()
        .find(|dog| dog.name == "Gnaw")
        .unwrap();
    for (day, yard) in [(1, Yard::Shambles), (2, Yard::Coswald), (5, Yard::Maren)] {
        for i in 0..8 {
            let at = |t| pose(&clock(day, Office::Dayspring, t), i);
            let mut last = at(0.0).feet;
            let mut length = 0.0;
            for sample in 0..=250 {
                let elapsed = 14.0 + f64::from(sample) * 0.2;
                let bird = at(elapsed);
                let p = bird.feet;
                let step = last.distance(p);
                assert!(
                    step < 4.0 && bird.facing.is_normalized(),
                    "{yard:?} #{i} {last} → {p}"
                );
                assert!(
                    !city.contains_point(p + Vec3::Y * 0.10),
                    "{yard:?} #{i} at {p}"
                );
                if bird.spread > 0.0 {
                    length += step;
                    // They reverse the queue at Lamplight. Trace the same
                    // instant home and allow the whole unfolded wingspan.
                    let reverse = office_bell_span_seconds(Office::Dayspring)
                        + f64::from(yard.flight_seconds())
                        + 7. * 0.53
                        - elapsed;
                    let back = pose(&clock(day, Office::Lamplight, reverse), i);
                    assert!(
                        p.distance(back.feet) < 0.001,
                        "{yard:?} #{i} {p} vs {}",
                        back.feet
                    );
                    if bird.spread == 1. {
                        assert!(p.distance(p.clamp(lo, hi)) > 1.1, "{yard:?} #{i} at {p}");
                    }
                }
                last = p;
            }
            if yard == Yard::Shambles {
                assert!((340.0..385.0).contains(&length), "{length} m");
                assert!(last.xz().distance(gnaw.base.as_vec3().xz()) < 3.0);
            }
            // Walkable contact at both ends of a hop, including Maren's
            // unraised stretch of the Cut and Coswald's lower paving.
            let mut hopped = false;
            let mut pecked = false;
            for sample in 0..=160 {
                let bird = at(64.0 + f64::from(sample) * 0.05);
                let p = bird.feet;
                assert!(nav.segment_walkable_exact(last.as_dvec3(), p.as_dvec3()));
                assert_eq!(roads.contains(p.xz()), yard == Yard::Shambles);
                assert_eq!(margin.ground_lift(p.x, p.z), 0.0);
                assert!(!city.contains_point(p + Vec3::Y * 0.07));
                let height = p.y - yard.patch().y;
                assert!((0.0..=0.131).contains(&height));
                hopped |= height > 0.11;
                pecked |= bird.peck > 0.90 && height == 0.0;
                last = p;
            }
            assert!(hopped && pecked);
        }
    }
}

#[test]
fn toes_touch_the_perch_and_fingers_unfold_on_both_sides() {
    let shape = |pose| {
        let mut batch = BatchScratch::default();
        model::draw(&mut batch, pose, Detail::Near, NOBODY);
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for (&p, &n) in batch.positions.iter().zip(&batch.normals) {
            let p = Vec3::from_array(p);
            assert!(p.is_finite() && Vec3::from_array(n).is_normalized());
            lo = lo.min(p);
            hi = hi.max(p);
        }
        assert!(
            batch
                .indices
                .iter()
                .all(|&i| (i as usize) < batch.positions.len())
        );
        (lo, hi)
    };
    let perched = Pose {
        facing: Vec2::X,
        ..default()
    };
    for peck in [0.0, 0.5, 1.0] {
        let (lo, hi) = shape(Pose { peck, ..perched });
        assert!(lo.y >= -0.001 && lo.y < 0.004 && hi.z - lo.z < 0.3);
    }
    let flying = Pose {
        spread: 1.0,
        ..perched
    };
    let (lo, hi) = shape(flying);
    // A raven is a good four feet across.
    assert!(lo.z < -0.62 && hi.z > 0.62, "{lo} {hi}");
    let (_, high) = shape(Pose {
        beat: 1.0,
        ..flying
    });
    let (low, _) = shape(Pose {
        beat: -0.76,
        ..flying
    });
    assert!(high.y - low.y > 0.9, "{high} {low}");
}

#[test]
fn one_batch_follows_the_camera_and_clock_without_replaying_a_missed_flight() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>();
    install(&mut app);
    let camera = app.world_mut().spawn(PlayerCamera).id();
    let mut frame = |time: WorldClockState, eye: Vec3, target: Vec3| {
        let view =
            GlobalTransform::from(Transform::from_translation(eye).looking_at(target, Vec3::Y));
        let frustum = PerspectiveProjection {
            fov: 70.0_f32.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            ..default()
        }
        .compute_frustum(&view);
        app.world_mut().entity_mut(camera).insert((view, frustum));
        app.insert_resource(time);
        app.update();
        let world = app.world_mut();
        let handle = world
            .query_filtered::<&Mesh3d, With<Ravens>>()
            .single(world)
            .unwrap();
        let mesh = world.resource::<Assets<Mesh>>().get(&handle.0).unwrap();
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no raven vertices")
        };
        points.clone()
    };
    let noon = clock(1, Office::HighWick, 0.0);
    let eye = ROOST + vec3(0., 0.8, 9.);
    let home = frame(noon, eye, ROOST);
    let mut model = BatchScratch::default();
    model::draw(&mut model, pose(&noon, 8), Detail::at(9.0), NOBODY);
    let count = model.positions.len();
    assert_eq!(home.len(), 2 * count);
    let patch = Yard::Shambles.patch();
    let here = patch + vec3(0., 1.6, 9.);
    let ground = frame(noon, here, patch);
    assert_eq!(ground.len(), 8 * count);
    assert_eq!(frame(noon, here, patch), ground);
    assert_ne!(frame(clock(1, Office::HighWick, 0.4), here, patch), ground);
    assert_eq!(frame(noon, here, here + Vec3::Z).len(), IDLE_BATCH_VERTICES);
    assert_eq!(
        frame(noon, ROOST + Vec3::X * 300., ROOST).len(),
        IDLE_BATCH_VERTICES
    );
    let closed = clock(7, Office::HighWick, 0.0);
    assert_eq!(frame(closed, eye, ROOST).len(), 10 * count);
    assert_eq!(frame(closed, here, patch).len(), IDLE_BATCH_VERTICES);
    assert_eq!(
        frame(WorldClockState { scale: 60., ..noon }, eye, ROOST),
        home
    );
}

/// The roofs stand on the ground, and so does what the birds are to clear. They come
/// down to a yard as steeply as in the level city and not from the height of the church.
#[test]
fn over_the_terraced_city_the_flight_follows_the_ground() {
    let plan = crate::city::plan::load();
    let view = View::terraces();
    let roofs: Vec<_> = plan
        .buildings
        .iter()
        .filter(|house| !house.id.starts_with("named_lanthorn"))
        .map(|house| {
            let (_, eave) = crate::city::building_verticals(house);
            // No ridge is higher over its eave than this.
            (&house.polygon, view.town_lift(&house.id) + eave + 4.2)
        })
        .collect();
    let bell = office_bell_span_seconds(Office::Dayspring);
    for (day, yard) in [(1, Yard::Shambles), (2, Yard::Coswald), (5, Yard::Maren)] {
        let mut clear = f32::INFINITY;
        for i in 0..8 {
            let rank = if yard == Yard::Coswald { 7 - i } else { i };
            let at = |seconds: f32| {
                let elapsed = bell + f64::from(seconds + 0.53 * rank as f32);
                super::pose(&clock(day, Office::Dayspring, elapsed), i, Some(&view))
            };
            for sample in 0..=250 {
                let feet = at(yard.flight_seconds() * sample as f32 / 250.).feet;
                for (polygon, top) in &roofs {
                    if crate::city::point_in_polygon(feet.xz(), polygon) {
                        clear = clear.min(feet.y - top);
                    }
                }
            }
            let late = at(yard.flight_seconds() - 2.).feet;
            let over = late.y - view.ground(late.xz());
            assert!(
                (6. ..12.).contains(&over),
                "{yard:?} #{i} comes in at {over:.1} m"
            );
            let down = at(yard.flight_seconds() + 0.05).feet;
            let over = down.y - view.ground(down.xz());
            assert!(
                (0. ..0.2).contains(&over),
                "{yard:?} #{i} stands at {over:.2} m"
            );
        }
        println!("KAJ_RAVENS {yard:?} clear={clear:.1}");
        assert!(clear > 5., "{yard:?} passes a roof at {clear:.1} m");
    }
}
