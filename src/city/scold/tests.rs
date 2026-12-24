use super::*;
use crate::{
    city::build_city,
    controller::{CollisionWorld, EYE_OFFSET},
    materials::WindowGlassMaterial,
    smart_actors::{WorldClockState, saving::WorldLoaded},
    soundscape::{BellPattern, SoundscapeCue, SoundscapePlugin},
};
use bevy::{
    asset::AssetPlugin,
    mesh::Indices,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
    time::TimeUpdateStrategy,
    transform::TransformPlugin,
};
use cathedral_sim::{NavData, Office, WALK_Y, WorldClock};
use std::time::Duration;

const EYE: f32 = WALK_Y as f32 + EYE_OFFSET;
const SQUARE: [Vec3; 2] = [
    Vec3::new(8.125, EYE, -174.875),
    Vec3::new(8.125, EYE, -158.875),
];

/// Every corner of the casting and the ball of her clapper, all the way from one throw to the other.
pub(in crate::city) fn the_whole_swing() -> impl Iterator<Item = Vec3> {
    let shell = casting();
    let ball = Vec3::NEG_Y * (HINGE + ARM);
    let corners: Vec<_> = shell
        .positions
        .iter()
        .map(|&p| Vec3::from(p))
        .chain([ball])
        .collect();
    (-12..=12).flat_map(move |k| {
        let turn = Quat::from_rotation_z(THROW * k as f32 / 12.);
        let swung: Vec<_> = corners.iter().map(|&p| AXLE + turn * p).collect();
        swung
    })
}

/// What is heard comes from the bell that is seen.
#[test]
fn she_sounds_where_she_hangs() {
    let at = crate::soundscape::SCOLD_TOWER;
    assert_eq!(at.xz(), AXLE.xz());
    assert!((0.8..2.4).contains(&(AXLE.y - at.y)), "{at}");
}

fn muted() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SoundscapePlugin));
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(Duration::from_secs(60));
    install(&mut app);
    app
}

fn show(app: &mut App, clock: WorldClock, now: f64) {
    let dt = Duration::from_secs_f64(now) - app.world().resource::<Time>().elapsed();
    let stamp = clock.at(now);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(dt))
        .insert_resource(WorldClockState {
            present: true,
            day: stamp.day,
            weekday: stamp.weekday,
            fraction: stamp.fraction,
            office: stamp.office,
            scale: clock.scale(),
            brightness: clock.brightness(now),
            seconds_per_day: clock.seconds_per_day(),
        });
    app.update();
}

fn check_pose(app: &mut App, direction: f32) -> GlobalTransform {
    let world = app.world_mut();
    // The named tower also has a non-rendering marker with this prefix.
    // Count meshes so a leftover static crown, lip or yoke still fails.
    let mut parts = world.query_filtered::<(&Name, &GlobalTransform), With<Mesh3d>>();
    let mut bells = parts
        .iter(world)
        .filter(|(name, _)| name.starts_with("The Bellstand watch-bell"));
    let (name, bell) = bells.next().expect("missing Bellstand casting");
    assert_eq!(name.as_str(), "The Bellstand watch-bell");
    assert!(bells.next().is_none(), "a second bell on the stage");
    let (_, ball) = parts
        .iter(world)
        .find(|(name, _)| name.as_str() == "The Scold clapper ball")
        .unwrap();
    assert_eq!(bell.translation(), AXLE);
    let axis = bell.rotation() * Vec3::NEG_Y;
    assert!((axis.x + direction * THROW.sin()).abs() < 1e-5 && axis.y < 0.);
    let local = bell.rotation().inverse() * (ball.translation() - bell.translation());
    assert!((local.x - direction * (SOUND_BOW - BALL)).abs() < 1e-5);
    if direction != 0. {
        assert!(
            (2.46..2.76).contains(&-local.y),
            "missed sound bow at {local}"
        );
    }
    *bell
}

/// Ray-test the rendered stage, including the non-colliding arch, cage,
/// braces and parapet. Check the street in front with the city's colliders.
fn check_view(world: &mut World, bell: GlobalTransform, direction: f32) {
    let mut props = world.query::<(&Name, &Mesh3d, &GlobalTransform)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let city = world.resource::<CollisionWorld>();
    let lip = bell.transform_point(Vec3::new(-1.26, -2.75, 0.53));
    let mouth = bell.transform_point(Vec3::NEG_Y * 2.85);
    let axis = bell.rotation() * Vec3::NEG_Y;
    let mut targets = vec![
        (lip, "The Bellstand watch-bell"),
        (LANTERN - Vec3::X * 0.235, "The Scold lantern"),
    ];
    if direction >= 0. {
        // A grazing light leaves only a thread of bronze against the arch.
        let incidence = (LANTERN - mouth).normalize().dot(axis);
        assert!(incidence > 0.3, "wick too nearly edge-on at {mouth}");
    }
    if direction == 1. {
        let (_, _, ball) = props
            .iter(world)
            .find(|(name, _, _)| name.as_str() == "The Scold clapper ball")
            .unwrap();
        targets.push((ball.translation(), "The Scold clapper ball"));
    }
    for eye in SQUARE {
        let facing = (eye - mouth).normalize().dot(axis);
        if direction == 1. {
            assert!(facing > 0.7, "mouth hidden from {eye}");
        } else if direction == -1. {
            assert!(facing < 0., "mouth still faces {eye}");
        }
        for &(target, expected) in &targets {
            let ray = Ray3d::new(eye, Dir3::new(target - eye).unwrap());
            let (distance, name) = props
                .iter(world)
                .filter_map(|(name, handle, pose)| {
                    if !name.contains("Bellstand") && !name.contains("Scold") {
                        return None;
                    }
                    let mesh = meshes.get(&handle.0)?;
                    let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
                    let Indices::U32(indices) = mesh.indices()? else {
                        return None;
                    };
                    let hit = ray_mesh_intersection(
                        ray,
                        &pose.affine(),
                        points,
                        None,
                        Some(indices),
                        None,
                        Backfaces::Cull,
                    )?;
                    Some((hit.distance, name.as_str()))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            assert_eq!(name, expected, "from {eye} to {target}");
            assert!(
                city.nearest_ray_hit(eye, target - eye, distance).is_none(),
                "obstruction from {eye} to {target}"
            );
        }
    }
}

#[test]
fn hollow_casting_and_clapper_clear_the_parapet_through_the_whole_arc() {
    let shell = casting();
    for &[a, b, c] in shell.indices.as_chunks::<3>().0 {
        let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(shell.positions[i as usize]));
        let normal = Vec3::from_array(shell.normals[a as usize]);
        assert!((q - p).cross(r - p).dot(normal) > 0., "back face at {p}");
        // Even the lowest point on the full circle clears the sill.
        assert!(AXLE.y - p.xy().length() > 25.05);
    }
    const { assert!(AXLE.y - HINGE - ARM - BALL > 25.05) };
    let hit = |eye, direction| {
        ray_mesh_intersection(
            Ray3d::new(eye, direction),
            &bevy::math::Affine3A::IDENTITY,
            &shell.positions,
            None,
            Some(&shell.indices),
            None,
            Backfaces::Cull,
        )
        .unwrap()
        .distance
    };
    // See right up into the shoulder and touch both inside faces.
    assert!(hit(Vec3::new(0.35, -3., 0.1), Dir3::Y) > 2.);
    for dir in [Dir3::X, Dir3::NEG_X] {
        // Avoid the exact seam between two triangles.
        let radius = hit(Vec3::new(0., -2.7, 0.005), dir);
        assert!((radius - SOUND_BOW).abs() < 0.001);
    }
}

#[test]
fn square_sees_the_lit_bell_at_rest_and_at_all_nine_muted_contacts() {
    let mut app = muted();
    app.add_plugins(AssetPlugin::default())
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city);
    let clock = WorldClock::new(432., Office::Lamplight, 2, 0.05);
    show(&mut app, clock, 0.);
    let nav = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    for eye in SQUARE {
        assert!(nav.is_walkable(eye.x as f64, eye.z as f64));
    }
    let world = app.world_mut();
    let mut lights = world.query::<(
        &PointLight,
        &GlobalTransform,
        &MeshMaterial3d<StandardMaterial>,
    )>();
    let mut nearby = lights
        .iter(world)
        .filter(|(_, pose, _)| pose.translation().distance(AXLE) < 6.);
    let (light, pose, glass) = nearby.next().unwrap();
    assert!(nearby.next().is_none());
    assert_eq!(pose.translation(), LANTERN);
    assert!(light.intensity > 0. && light.range > 6. && !light.shadow_maps_enabled);
    let pane = world
        .resource::<Assets<StandardMaterial>>()
        .get(&glass.0)
        .unwrap();
    assert!(pane.emissive.red > pane.emissive.green && pane.emissive.green > 1.);

    show(&mut app, clock, 54.); // Snuffing at 21:00
    let at = app
        .world()
        .resource::<CivicBellState>()
        .curfew_strokes
        .clone();
    assert_eq!(at.len(), 9);
    // Both the first pull and the final brake leave and reach rest smoothly.
    let before = at[0] - (at[1] - at[0]) * 0.25;
    let after = at[8] + (at[8] - at[7]) * 0.25;
    for now in [before, after] {
        assert!((swing(&at, now) - 0.5).abs() < 1e-5);
    }
    for now in [54., 72., 81.04, at[0] - 2.] {
        show(&mut app, clock, now);
        let bell = check_pose(&mut app, 0.);
        if now == 72. {
            check_view(app.world_mut(), bell, 0.);
        }
    }
    for (i, &now) in at.iter().enumerate() {
        if i > 0 {
            show(&mut app, clock, (at[i - 1] + now) / 2.);
            check_pose(&mut app, 0.);
        }
        show(&mut app, clock, now);
        let direction = if i.is_multiple_of(2) { 1. } else { -1. };
        let bell = check_pose(&mut app, direction);
        check_view(app.world_mut(), bell, direction);
    }
    assert_eq!(clock.at(at[8]).day, 3, "the peal crossed midnight");
    for now in [at[8] + 2., at[8] + 3., at[8] + 15.] {
        show(&mut app, clock, now);
        check_pose(&mut app, 0.);
    }
}

#[test]
fn starting_summoning_changing_speed_and_loading_do_not_forge_contacts() {
    let mut app = muted();
    let stock = app
        .world_mut()
        .spawn((Swing::Headstock, Transform::from_translation(AXLE)))
        .id();
    let still = |app: &App| {
        assert!(
            app.world()
                .resource::<CivicBellState>()
                .curfew_strokes
                .is_empty()
        );
        assert_eq!(
            app.world().get::<Transform>(stock).unwrap().rotation,
            Quat::IDENTITY
        );
    };
    show(
        &mut app,
        WorldClock::new(432., Office::Snuffing, 2, 0.05),
        0.,
    );
    still(&app);
    app.world_mut().write_message(WorldLoaded);
    let clock = WorldClock::new(432., Office::Lamplight, 2, 0.05);
    show(&mut app, clock, 0.);
    app.world_mut()
        .write_message(SoundscapeCue::CivicBell(BellPattern::ScoldSummons));
    show(&mut app, clock, 1.);
    still(&app);
    show(&mut app, clock, 54.);
    let at = app
        .world()
        .resource::<CivicBellState>()
        .curfew_strokes
        .clone();
    let fast = clock.with_scale(at[0], 10.);
    show(&mut app, fast, at[1]);
    assert_eq!(fast.at(at[1]).day, 3);
    let axis = app.world().get::<Transform>(stock).unwrap().rotation * Vec3::NEG_Y;
    assert!((axis.x - THROW.sin()).abs() < 1e-5);
    app.world_mut().write_message(WorldLoaded);
    show(&mut app, fast, at[1] + 0.01);
    still(&app);
    show(&mut app, fast, at[2]);
    still(&app);
}
