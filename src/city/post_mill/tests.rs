use super::*;
use crate::{
    city::{CobbleRoadNetwork, WALL_OPENINGS, build_city, rye},
    controller::{CollisionWorld, EYE_OFFSET, WALK_BAND_HI, WALK_BAND_LO},
    materials::WindowGlassMaterial,
    weather::{WeatherPlugin, WeatherSettings, WorldWeatherState},
};
use bevy::{
    asset::AssetPlugin,
    camera::visibility::VisibilityPlugin,
    mesh::{Indices, VertexAttributeValues, skinning::SkinnedMeshInverseBindposes},
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
    time::TimeUpdateStrategy,
    transform::TransformPlugin,
};
use cathedral_sim::{Office, WeatherConfig, WeatherKind, WeatherTimeline, WorldClock};
use std::time::Duration;

#[test]
fn all_four_sails_clear_the_roof_and_a_walker_at_every_bearing() {
    let (piers, trestle) = woodwork::trestle();
    let (house, roof) = woodwork::house();
    let (stocks, cloth) = woodwork::sails();
    for data in [&piers, &trestle, &house, &roof, &stocks, &cloth] {
        assert!(!data.is_empty());
        for &[a, b, c] in data.indices.as_chunks::<3>().0 {
            let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(data.positions[i as usize]));
            let n = Vec3::from_array(data.normals[a as usize]);
            assert!((q - p).cross(r - p).dot(n) > 0., "bad face at {p}");
        }
    }

    // At some spin angle every vertex reaches both its lowest point
    // and its greatest distance from the post. Neither depends on yaw.
    let mut reach = 0_f32;
    for &p in stocks.positions.iter().chain(&cloth.positions) {
        let p = Vec3::from_array(p);
        let r = p.xy().length();
        let z = p.z + SHAFT.z;
        assert!(SHAFT.y - r > WALK_BAND_HI + 0.4);
        assert!(r.hypot(z) < 8. && z < -3.2);
        reach = reach.max(r);
    }
    assert!(reach > 6.);
    for &p in house.positions.iter().chain(&roof.positions) {
        let p = Vec3::from_array(p);
        assert!(p.xz().length() < 8.);
        // Only the shaft itself may enter the plane of the stocks.
        assert!(p.z > -3. || p.xy().distance(SHAFT.xy()) < 0.25);
    }
    for &p in &trestle.positions {
        let p = Vec3::from_array(p);
        assert!(p.y < 2. || p.xz().length() < 3.2);
    }
}

#[test]
fn a_veer_takes_the_short_way_and_speed_changes_preserve_phase() {
    let mut mill = Motion::default();
    let wind = |degrees: f32| {
        Quat::from_rotation_y(degrees.to_radians())
            .mul_vec3(Vec3::Z)
            .xz()
    };
    let work = Weekday::Highmarket;
    mill.advance(wind(170.), work, 1.);
    let slow = mill.phase;
    let first = mill.heading.unwrap();
    mill.advance(wind(-170.) * 4., work, 0.5);
    let fast = (mill.phase - slow) * 2.;
    assert!(slow > 0. && fast > slow * 3. && fast < 1.5);
    let midway = mill.heading.unwrap();
    assert!((midway.angle_between(first) - 7.5_f32.to_radians()).abs() < 0.001);
    mill.advance(wind(-170.) * 4., work, 1.);
    let facing = mill.heading.unwrap() * Vec3::NEG_Z;
    assert!(facing.xz().dot(-wind(-170.)) > 0.99999);
    let stopped = mill.phase;
    for air in [Vec2::ZERO, Vec2::X * 0.1] {
        mill.advance(air, work, 5.);
        assert_eq!(mill.phase, stopped);
        assert_eq!(mill.heading.unwrap() * Vec3::NEG_Z, facing);
    }
    // The speed limit also holds across the phase wrap.
    for _ in 0..400 {
        let before = mill.phase;
        mill.advance(Vec2::Y * 40., work, 0.1);
        assert!((0.16..0.17).contains(&(mill.phase - before).rem_euclid(TAU)));
    }
}

fn hit(mesh: &Mesh, pose: &GlobalTransform, eye: Vec3, to: Vec3) -> Option<f32> {
    let Some(Indices::U32(ids)) = mesh.indices() else {
        panic!("missing triangles")
    };
    ray_mesh_intersection(
        Ray3d::new(eye, Dir3::new(to).unwrap()),
        &pose.affine(),
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?,
        None,
        Some(ids),
        None,
        Backfaces::Include,
    )
    .map(|h| h.distance)
}

fn inspect_site(world: &mut World) {
    let eye = vec3(-23.7, cathedral_sim::WALK_Y as f32 + EYE_OFFSET, 349.5);
    assert_eq!(SITE, vec3(-33., 0., 432.));
    assert_eq!(SITE.z - WALL_OPENINGS[0].0.y, 75.);
    assert!(world.resource::<CobbleRoadNetwork>().contains(eye.xz()));
    let mut barriers = world.query::<(&DynamicBarrier, &Transform)>();
    let mut parts = world.query::<(
        &Name,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &GlobalTransform,
        &InheritedVisibility,
    )>();
    let solids = world.resource::<CollisionWorld>();
    let meshes = world.resource::<Assets<Mesh>>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    assert!(solids.contains_point(SITE - Vec3::Y * 0.01));
    assert!(!solids.blocks_walk_band(eye.x, eye.z, WALK_BAND_LO, WALK_BAND_HI));
    let cores: Vec<_> = barriers
        .iter(world)
        .filter(|(b, t)| b.active && t.translation.xz().distance(SITE.xz()) < 8.)
        .collect();
    assert_eq!(cores.len(), 1);
    let (core, t) = cores[0];
    assert_eq!(t.translation.xz(), SITE.xz());
    assert_eq!(t.translation.y - core.half_size.y, 0.);
    assert!(core.half_size.xz().min_element() > 2. && core.half_size.xz().length() < 4.);

    let mut lane = false;
    let mut ground = false;
    let mut piers = false;
    let mut targets = Vec::new();
    for (name, handle, material, pose, shown) in parts.iter(world) {
        let mesh = || meshes.get(&handle.0).unwrap();
        let positions = || {
            mesh()
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
        };
        if name.starts_with("Ombreval ground [") {
            if let Some(depth) = hit(mesh(), pose, SITE + Vec3::Y, Vec3::NEG_Y) {
                assert!((depth - 1.035).abs() < 0.001);
                ground = true;
            }
        } else if name.starts_with("Country wheel tracks [") {
            for &p in positions() {
                let distance = pose
                    .transform_point(Vec3::from_array(p))
                    .xz()
                    .distance(SITE.xz());
                assert!(distance > 8.);
                lane |= distance < 15.;
            }
        } else if name.as_str() == "Mill piers" {
            assert_eq!(pose.translation(), SITE);
            assert!(positions().iter().any(|p| p[1] < -0.035));
            assert!(positions().iter().any(|p| p[1] > 0.4));
            piers = true;
        } else if name.as_str() == "Patched mill sails" {
            let mat = materials.get(&material.0).unwrap();
            assert!(shown.get() && mat.double_sided && mat.cull_mode.is_none() && mat.fog_enabled);
            let Some(VertexAttributeValues::Float32x4(colors)) =
                mesh().attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no repairs")
            };
            // Aim through the centre of each actual madder-coloured panel.
            for axis in [Vec3::Y, Vec3::NEG_X, Vec3::NEG_Y, Vec3::X] {
                let patch: Vec<_> = positions()
                    .iter()
                    .zip(colors)
                    .map(|(&p, c)| (Vec3::from_array(p), c))
                    .filter(|(p, c)| p.dot(axis) > 1.5 && c[0] > 3. * c[1])
                    .map(|(p, _)| p)
                    .collect();
                assert!(patch.len() >= 4, "missing repair on {axis}");
                let centre = patch.iter().copied().sum::<Vec3>() / patch.len() as f32;
                let to = pose.transform_point(centre) - eye;
                let d = hit(mesh(), pose, eye, to).expect("missed sail through gate");
                assert!((d - to.length()).abs() < 0.05);
                targets.push(to);
            }
        }
    }
    assert!(ground && lane && piers);
    assert_eq!(targets.len(), 4);
    for to in targets {
        assert!(solids.nearest_ray_hit(eye, to, to.length()).is_none());
        for (n, mesh, _, pose, visible) in parts.iter(world) {
            if visible.get()
                && (n.starts_with("Hedgerows and outfields [")
                    || n.starts_with("Brede ")
                    || matches!(
                        n.as_str(),
                        "Wool Gate post mill" | "Mill roof" | "Mill trestle"
                    ))
            {
                assert!(
                    hit(meshes.get(&mesh.0).unwrap(), pose, eye, to)
                        .is_none_or(|d| d > to.length()),
                    "{n} blocks a sail"
                );
            }
        }
    }
}

// Use the weather front and calendar chosen for the camera run. No actors
// or routes are simulated here. The city builds the stand and the fields.
fn show(app: &mut App, seconds: f64) -> WeatherKind {
    let c = WorldClock::new(1800., Office::Dayspring, 6, 0.05);
    let now = c.at(seconds);
    let sample = WeatherTimeline::new(WeatherConfig {
        seed: 66338,
        ..default()
    })
    .sample(now.game_days());
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(sample, seconds);
    app.insert_resource(WorldClockState {
        present: true,
        day: now.day,
        weekday: now.weekday,
        office: now.office,
        fraction: now.fraction,
        brightness: c.brightness(seconds),
        seconds_per_day: c.seconds_per_day(),
        scale: c.scale(),
    });
    app.update();
    sample.kind
}

fn pose(app: &mut App, name: &str) -> GlobalTransform {
    let world = app.world_mut();
    *world
        .query::<(&Name, &GlobalTransform)>()
        .iter(world)
        .find(|(n, _)| n.as_str() == name)
        .unwrap()
        .1
}

fn check_bearing(app: &mut App) -> GlobalTransform {
    let buck = pose(app, "Wool Gate post mill");
    let cloth = pose(app, "Patched mill sails");
    let wind = app.world().resource::<SmoothedWeather>().wind;
    assert!(buck.forward().xz().dot(-wind.normalize()) > 0.9999);
    assert_eq!(buck.translation(), SITE);
    assert_eq!(pose(app, "Mill roof"), buck);
    assert_eq!(pose(app, "Mill stocks"), cloth);
    assert!(cloth.translation().distance(buck.transform_point(SHAFT)) < 0.0001);
    assert!(cloth.forward().dot(*buck.forward()) > 0.99999);
    cloth
}

#[test]
fn west_approach_sees_the_working_mill_then_the_shower_and_bellday_cross() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // Exercise the real weather smoother without its GPU systems.
        .add_plugins(WeatherPlugin::new(WeatherSettings::default()))
        .add_plugins((AssetPlugin::default(), TransformPlugin, VisibilityPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<SkinnedMeshInverseBindposes>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            200,
        )))
        .add_systems(Startup, build_city);
    rye::install(&mut app);
    install(&mut app);
    assert_eq!(show(&mut app, 75.), WeatherKind::Clear); // Seventh, 08:00
    inspect_site(app.world_mut());
    let initial = check_bearing(&mut app);
    let stand = pose(&mut app, "Mill trestle");
    app.world_mut().resource_mut::<WorldClockState>().scale = 60.;
    app.update();
    let morning = check_bearing(&mut app);
    let slow = morning.rotation().angle_between(initial.rotation());
    assert!((0.06..0.12).contains(&slow));

    assert_eq!(show(&mut app, 675.), WeatherKind::Rain); // 16:00
    let first = pose(&mut app, "Mill stocks");
    let step = first.forward().angle_between(*morning.forward());
    assert!((0.04..0.054).contains(&step), "first yaw step {step}");
    for _ in 0..50 {
        app.update();
    }
    let rain = check_bearing(&mut app);
    inspect_site(app.world_mut());
    assert!(app.world().resource::<SmoothedWeather>().precipitation > 0.25);
    assert!(rain.forward().angle_between(*morning.forward()) > 0.5);
    app.update();
    let later = check_bearing(&mut app);
    assert!(later.rotation().angle_between(rain.rotation()) > 3. * slow);
    assert_eq!(pose(&mut app, "Mill trestle"), stand);

    // Cross both midnights. The brake belongs to the weekday, not
    // the office, last gust or previous world.
    let midnight = 17. * 75.;
    show(&mut app, midnight - 0.01);
    show(&mut app, midnight);
    assert_eq!(
        app.world().resource::<WorldClockState>().weekday,
        Weekday::Bellday
    );
    let cross = pose(&mut app, "Patched mill sails");
    assert!(cross.up().y.abs().max(cross.right().y.abs()) > 0.99999);
    assert_eq!(show(&mut app, 1875.), WeatherKind::Clear);
    assert!(app.world().resource::<SmoothedWeather>().wind.length() > 1.);
    assert_eq!(pose(&mut app, "Patched mill sails"), cross);
    app.insert_resource(WorldClockState::default());
    app.update();
    assert_eq!(pose(&mut app, "Patched mill sails"), cross);
    show(&mut app, midnight + 1800.);
    assert_eq!(
        app.world().resource::<WorldClockState>().weekday,
        Weekday::Second
    );
    assert!(
        pose(&mut app, "Mill stocks")
            .up()
            .angle_between(*cross.up())
            > 0.1
    );
    app.world_mut().write_message(WorldLoaded);
    show(&mut app, 1875.);
    assert!(check_bearing(&mut app).up().y > 0.99999);
}
