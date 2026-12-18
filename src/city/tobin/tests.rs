use super::*;
use crate::{
    city::{build_city, north_tower::ROOST},
    controller::{CollisionWorld, EYE_OFFSET},
    materials::WindowGlassMaterial,
    scene::{
        CathedralPlugin,
        nave::tests::{clock, projection},
    },
};
use bevy::{
    asset::AssetPlugin,
    camera::visibility::VisibilityPlugin,
    light::atmosphere::ScatteringMedium,
    mesh::{Indices, skinning::SkinnedMeshInverseBindposes},
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
};

// From the shipped day 2 Dayspring start. The next Kindling is 3300 s
// later, with 24 game seconds per second at 1×. No actor routes to stage.
fn morning(second: f64) -> WorldClockState {
    projection(clock(), 3300. + second / 24.)
}

#[test]
fn only_the_first_twenty_five_minutes_on_six_working_mornings() {
    let climb = Climb::new();
    assert_eq!(climb.position(&WorldClockState::default()), None);
    for day in 3..=9 {
        let at = |s: f64| morning(f64::from(day - 3) * 86_400. + s);
        assert_eq!(at(0.).day, i64::from(day));
        assert_eq!(at(0.).office, Office::Kindling);
        assert!(at(0.).brightness < at(900.).brightness);
        assert!(at(900.).brightness < at(1500.).brightness);
        assert!(at(1500.).brightness < at(7200.).brightness);
        // The entire morning to the second, and every minute of the rest
        // of the day. Include exact crossings and either side of midnight.
        for s in (-18_000..68_400).step_by(60).chain(-1..=1501) {
            assert_eq!(
                climb.position(&at(f64::from(s))).is_some(),
                day != 7 && (0..1500).contains(&s),
                "day {day}, {s} s since Kindling"
            );
        }
        assert!(climb.position(&at(-0.001)).is_none());
        assert_eq!(climb.position(&at(1499.999)).is_some(), day != 7);
    }
}

#[test]
fn every_rung_in_order_and_longer_stops_the_higher_he_gets() {
    let climb = Climb::new();
    let feet: Vec<_> = (0..1500)
        .map(|s| climb.position(&morning(f64::from(s))).unwrap() - WICK)
        .collect();
    assert_eq!(feet[0].y, 18.);
    assert!(feet[0].z < ladders().next().unwrap().foot.z);
    for pair in feet.windows(2) {
        assert!(pair[1].y >= pair[0].y && pair[0].distance(pair[1]) < 0.21);
        assert!((pair[0] + WICK).distance(ROOST) > 8.);
    }
    let stops: Vec<_> = feet
        .chunk_by(|a, b| a == b)
        .filter(|run| run.len() > 1)
        .map(|run| (run[0], run.len() - 1))
        .collect();
    assert_eq!(stops.len(), 7);
    assert!(stops[..6].windows(2).all(|p| p[0].1 < p[1].1));
    assert_eq!(feet[900], stops[4].0);
    assert!(stops[4].1 >= 120 && stops[5].1 >= 180);
    assert_eq!(stops[6].0.y, 52.8);
    assert_eq!(stops[6].1, 71);

    // Locate the actual construction points in the clock samples. Between
    // two points the feet must stay on the same straight run.
    let mut last = 0;
    let mut visit = |p: Vec3| {
        let end = (last + 1..feet.len())
            .find(|&i| feet[i].distance(p) < 0.001)
            .unwrap_or_else(|| panic!("missed {p} after {last} s"));
        let direction = (p - feet[last]).normalize();
        for &q in &feet[last..=end] {
            assert!((q - feet[last]).cross(direction).length() < 0.001);
        }
        last = end;
    };
    for (i, ladder) in ladders().enumerate() {
        visit(ladder.foot);
        assert!(ladder.rungs().any(|r| r.distance(stops[i].0) < 0.001));
        for rung in ladder.rungs() {
            visit(rung);
        }
        visit(ladder.head);
        if i < 5 {
            visit(ladder.head.with_z(72.));
        }
    }
    assert_eq!(last, 1428);
}

#[test]
fn one_yellow_wick_and_its_spill_seek_rewind_and_go_dark_together() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        VisibilityPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<SkinnedMeshInverseBindposes>()
    .init_asset::<StandardMaterial>();
    install(&mut app);
    let mut frame = |reading: Option<WorldClockState>| {
        if let Some(c) = reading {
            app.insert_resource(c);
        } else {
            app.world_mut().remove_resource::<WorldClockState>();
        }
        app.update();
        let world = app.world_mut();
        let mut lights = world.query::<(&PointLight, &GlobalTransform, &InheritedVisibility)>();
        let mut meshes = world.query_filtered::<(
            &MeshMaterial3d<StandardMaterial>,
            &GlobalTransform,
            &InheritedVisibility,
        ), With<Mesh3d>>();
        let (light, centre, lit) = lights.single(world).unwrap();
        assert!(light.intensity > 0. && (1.0..3.0).contains(&light.range));
        assert!(!light.shadow_maps_enabled && !light.contact_shadows_enabled);
        let palette = world.resource::<Assets<StandardMaterial>>();
        let mut panes = 0;
        assert_eq!(meshes.iter(world).count(), 2);
        for (material, part, visible) in meshes.iter(world) {
            assert_eq!(lit.get(), visible.get());
            assert_eq!(centre.translation(), part.translation());
            let glow = palette.get(&material.0).unwrap().emissive;
            if glow.red > 0. {
                assert!(glow.red > glow.green && glow.green > 1. && glow.green > 5. * glow.blue);
                panes += 1;
            }
        }
        assert_eq!(panes, 1);
        lit.get().then_some(centre.translation())
    };
    assert_eq!(frame(None), None);
    let high = frame(Some(morning(900.))).unwrap();
    assert!(high.y > 42.8 && high.y < 48.4);
    let fast = clock().with_scale(3337.5, 60.);
    assert_eq!(frame(Some(projection(fast, 3337.5))), Some(high));
    assert_eq!(frame(Some(projection(fast, 3338.))), None);
    assert_eq!(frame(Some(morning(1440.))).unwrap().y, 53.8);
    assert_eq!(frame(Some(morning(1500.))), None);
    assert_eq!(frame(Some(morning(0.))).unwrap().y, 19.);
    assert_eq!(frame(Some(morning(4. * 86_400. + 900.))), None);
    assert_eq!(frame(Some(morning(900.))), Some(high));
    assert_eq!(
        frame(Some(WorldClockState {
            present: false,
            ..morning(900.)
        })),
        None
    );
    assert_eq!(frame(Some(morning(900.))), Some(high));
    assert_eq!(frame(None), None);
}

#[test]
fn both_streets_see_the_stops_and_the_boards_support_the_turns() {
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
    let world = app.world_mut();
    let mut batches = world.query::<(&Name, &Mesh3d, &Transform)>();
    let (_, wood, pose) = batches
        .iter(world)
        .find(|(name, ..)| name.starts_with("Lanthorn scaffold ["))
        .unwrap();
    let mesh = world.resource::<Assets<Mesh>>().get(&wood.0).unwrap();
    let points = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let Some(Indices::U32(ids)) = mesh.indices() else {
        panic!("no scaffold indices")
    };
    let hit = |p, dir| {
        ray_mesh_intersection(
            Ray3d::new(p, dir),
            &pose.compute_affine(),
            points,
            None,
            Some(ids),
            None,
            Backfaces::Cull,
        )
        .map_or(f32::INFINITY, |h| h.distance)
    };
    let climb = Climb::new();
    let lamp = |s: i32| climb.position(&morning(f64::from(s))).unwrap();
    let city = world.resource::<CollisionWorld>();
    let y = cathedral_sim::WALK_Y as f32 + EYE_OFFSET;
    for eye in [vec3(110., y, 68.4), vec3(77.4, y, 78.)] {
        for s in [78, 260, 460, 680, 900, 1260, 1440] {
            let ray = lamp(s) - eye;
            assert!(
                city.nearest_ray_hit(eye, ray, ray.length()).is_none(),
                "{eye} at {s}"
            );
            assert!(
                hit(eye, Dir3::new(ray).unwrap()) > ray.length(),
                "{eye} at {s}"
            );
        }
    }
    // Either side of the boot can span the narrow gaps between boards.
    for arrival in [144, 342, 546, 780, 1074] {
        for s in (arrival..=arrival + 42).step_by(3) {
            let p = lamp(s) - WICK;
            assert!(
                [-0.06, 0., 0.06]
                    .into_iter()
                    .any(|dx| { (hit(p + vec3(dx, 0.12, 0.), Dir3::NEG_Y) - 0.12).abs() < 0.001 }),
                "no plank at {p} at {s}"
            );
        }
    }
}
