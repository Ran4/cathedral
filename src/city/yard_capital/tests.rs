use super::*;
use crate::{
    city::{CobbleRoadNetwork, build_city, plan, point_in_polygon},
    controller::{CollisionWorld, EYE_OFFSET},
    materials::WindowGlassMaterial,
};
use bevy::{
    asset::AssetPlugin,
    math::vec3,
    mesh::Indices,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
};
use cathedral_sim as sim;

mod checkpoints;

fn bench() -> App {
    let mut app = App::new();
    let mut meshes = Assets::default();
    let world = app.world_mut();
    spawn(
        &mut world.commands(),
        &mut meshes,
        &default(),
        &plan::load().fixtures,
        None,
    );
    world.flush();
    app.insert_resource(meshes);
    install(&mut app);
    app
}

fn visible(app: &mut App) -> Option<(Cut, Entity)> {
    app.update();
    let world = app.world_mut();
    let mut query = world.query::<(&Cut, Entity, &Visibility)>();
    assert_eq!(query.iter(world).count(), 6);
    let mut active = query
        .iter(world)
        .filter(|(_, _, v)| **v != Visibility::Hidden);
    let result = active.next().map(|(&cut, id, _)| (cut, id));
    assert!(active.next().is_none(), "two stones on the stack");
    result
}

#[test]
fn one_cut_after_midnight_holds_through_bellday_and_resets_on_second() {
    use Cut::*;
    let mut app = bench();
    assert_eq!(visible(&mut app), None);
    app.insert_resource(WorldClockState::default());
    assert_eq!(visible(&mut app), None);
    let clock = sim::WorldClock::new(3600., sim::Office::HighWick, 1, 0.05);
    let mut show = |now, expected| {
        let t = clock.at(now);
        app.insert_resource(WorldClockState {
            present: true,
            day: t.day,
            weekday: t.weekday,
            fraction: t.fraction,
            office: t.office,
            brightness: clock.brightness(now),
            ..default()
        });
        let (cut, entity) = visible(&mut app).unwrap();
        assert_eq!(cut, expected, "{t:?}");
        entity
    };
    let week = [Block, Drum, Bell, Blanks, Lobes, Capital, Capital, Block];
    let cube = show(0., Block);
    for (i, pair) in week.windows(2).enumerate() {
        let at = 1800. + i as f64 * 3600.;
        let before = show(at - 0.01, pair[0]);
        let after = show(at, pair[1]);
        assert_eq!(after, show(at + 0.01, pair[1]));
        assert_eq!(after, show(at + 1800., pair[1]));
        assert_eq!(before == after, i == 5);
    }
    assert_eq!(show(7. * 3600., Block), cube);
    show(17. * 3600., Blanks);
    show(3600., Drum);
    app.world_mut().remove_resource::<WorldClockState>();
    assert_eq!(visible(&mut app), None);
}

// Measure the front-facing cut, not the table of radii that generated it.
fn hit(mesh: &Mesh, pose: &Transform, eye: Vec3, aim: Vec3) -> f32 {
    let Some(Indices::U32(ids)) = mesh.indices() else {
        unreachable!()
    };
    ray_mesh_intersection(
        Ray3d::new(eye, Dir3::new(aim - eye).unwrap()),
        &pose.compute_affine(),
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap(),
        None,
        Some(ids),
        None,
        Backfaces::Cull,
    )
    .unwrap_or_else(|| panic!("no face from {eye:?} to {aim:?}"))
    .distance
}

#[test]
fn the_six_profiles_read_from_the_actual_front_faces() {
    use Cut::*;
    let mut app = bench();
    let world = app.world_mut();
    let mut cuts = world.query::<(&Cut, &Mesh3d)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut radius = |cut: Cut, y: f32, angle: f32| {
        let (_, handle) = cuts.iter(world).find(|(c, _)| **c == cut).unwrap();
        let mesh = meshes.get(&handle.0).unwrap();
        let aim = Vec3::Y * y;
        let eye = aim + vec3(angle.sin(), 0., angle.cos());
        1. - hit(mesh, &Transform::IDENTITY, eye, aim)
    };
    // A diagonal clips the corner on Highmarket. The rim survives the
    // next cut, while the foot is already nearly half as wide.
    assert!(radius(Block, 0.32, 0.79) > 0.83);
    assert!((0.63..0.66).contains(&radius(Drum, 0.32, 0.79)));
    assert!(radius(Bell, 0.32, 0.79) < 0.37);
    assert!(radius(Bell, 0.98, 0.79) > 0.58);
    for i in 0..6 {
        let a = std::f32::consts::TAU * i as f32 / 6.;
        // Fifth's broad blanks have a deep gap between them. The next
        // cut takes out a notch on each side but leaves the next lobe.
        assert!(radius(Blanks, 0.68, a + 0.02) > 0.42);
        assert!(radius(Blanks, 0.68, a + 0.51) < 0.33);
        for side in [-1., 1.] {
            let notch = a + side * 0.32;
            assert!(radius(Blanks, 0.41, notch) > 0.32);
            assert!(radius(Lobes, 0.41, notch) < 0.30);
            assert!(radius(Lobes, 0.58, notch) > 0.35);
        }
        // The scroll stands proud of its cut-away centre, still within
        // Lowmarket's uncarved band. Two grooves turn the lip into rings.
        assert!(radius(Lobes, 0.91, a + 0.41) > 0.49);
        assert!(radius(Capital, 0.91, a + 0.524) < 0.42);
        assert!(radius(Capital, 0.91, a + 0.41) > 0.44);
        assert!(radius(Lobes, 1.13, a + 0.01) > 0.61);
        assert!(radius(Capital, 1.13, a + 0.01) < 0.59);
        assert!(radius(Capital, 1.17, a + 0.01) > 0.60);
    }
}

#[test]
fn one_real_stack_supports_every_base_and_both_scatters_grow_in_place() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city);
    app.update();
    let world = app.world_mut();
    let mut props = world.query::<(&Name, &Transform, &MeshMaterial3d<StandardMaterial>)>();
    let mut cuts = world.query::<(&Cut, &Transform, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let collision = world.resource::<CollisionWorld>();
    let roads = world.resource::<CobbleRoadNetwork>();
    let city = plan::load();
    let yard = city.sites.iter().find(|s| s.id == "coswalds_yard").unwrap();
    let stacks: Vec<_> = props
        .iter(world)
        .filter(|(name, ..)| name.as_str().starts_with("stone_stack [coswald_"))
        .collect();
    assert_eq!(stacks.len(), 5);
    let (_, support, limestone) = stacks
        .into_iter()
        .find(|(name, ..)| name.as_str() == "stone_stack [coswald_fixture_03]")
        .unwrap();
    let (_, floor, _) = props
        .iter(world)
        .find(|(name, ..)| name.as_str() == "Tracing floor")
        .unwrap();
    assert_eq!(floor.rotation, Quat::IDENTITY);
    let tracing = Rect::from_center_size(floor.translation.xz(), floor.scale.xz());
    let top = support.transform_point(Vec3::Y * 0.5);
    assert!(top.distance(vec3(244.355, 1.30, 115.520)) < 0.001);
    let half = support.scale.xz() * 0.5;
    let mut stages: Vec<_> = cuts.iter(world).collect();
    stages.sort_by_key(|(cut, ..)| **cut as usize);
    assert_eq!(stages.len(), 6);

    let mut old = [Vec::new(), Vec::new()];
    for (&cut, pose, handle, material) in stages {
        assert_eq!(material.0, limestone.0);
        assert_eq!(pose.rotation, support.rotation);
        assert_eq!(pose.scale, Vec3::ONE);
        assert!(pose.translation.distance(top) < 0.0001);
        let mesh = meshes.get(&handle.0).unwrap();
        let mut chips = [Vec::new(), Vec::new()];
        let mut bearing = [false; 4];
        for triangle in mesh.triangles().unwrap() {
            let [a, b, c] = triangle.vertices;
            assert!(
                (b - a).cross(c - a).length_squared() > 0.,
                "{cut:?} at {a:?}"
            );
            for p in [a, b, c] {
                let at = pose.transform_point(p);
                assert!(at.is_finite());
                if p.y < 0. {
                    assert!(!half.cmpge(p.xz().abs()).all());
                    assert!(point_in_polygon(at.xz(), &yard.polygon));
                    assert!(!tracing.contains(at.xz()) && !roads.contains(at.xz()));
                    assert!((0.0119..0.058).contains(&at.y));
                    chips[0].push(p);
                } else {
                    assert!(half.cmpge(p.xz().abs()).all());
                    if cut != Cut::Block && p.xz().length() > 0.70 {
                        assert!((0.0..0.045).contains(&p.y));
                        chips[1].push(p);
                    } else if (at.y - top.y).abs() < 0.0001 {
                        for (i, extent) in [p.x, -p.x, p.z, -p.z].into_iter().enumerate() {
                            bearing[i] |= extent > 0.28;
                        }
                    }
                }
            }
        }
        assert!(
            bearing.into_iter().all(|touch| touch),
            "{cut:?} rocks on its foot"
        );
        for (now, before) in chips.iter().zip(&old) {
            assert!(now.starts_with(before));
            assert_eq!(now.len() > before.len(), cut != Cut::Block);
        }
        old = chips;

        // Standing player on either long side, clear to foot and rim.
        for side in [-1., 1.] {
            let eye = (top + pose.rotation * Vec3::Z * side * 3.2)
                .with_y(sim::WALK_Y as f32 + EYE_OFFSET);
            assert!(!collision.contains_point(eye));
            for height in [0.03, 0.61, 1.24] {
                let aim = top + vec3(0.013, height, 0.);
                let distance = hit(mesh, pose, eye, aim);
                assert!(distance < eye.distance(aim));
                assert!(
                    collision
                        .nearest_ray_hit(eye, aim - eye, distance)
                        .is_none()
                );
            }
        }
    }
}
