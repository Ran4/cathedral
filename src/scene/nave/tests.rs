use super::*;
use crate::{
    controller::{CollisionWorld, PlayerCamera},
    scene::{CathedralPlugin, shadows_disabled},
    weather::{WeatherLightning, WeatherPlugin, WeatherRoseWindow, WeatherSettings},
};
use bevy::{
    asset::AssetPlugin, camera::visibility::VisibilityPlugin, light::atmosphere::ScatteringMedium,
    mesh::skinning::SkinnedMeshInverseBindposes, time::TimeUpdateStrategy,
};
use cathedral_sim::{LightningStrike, WorldClock};
use std::time::Duration;

// From the shipped 07:00 opening on day 2, in unscaled seconds.
pub(crate) const SNUFFING: f64 = 2100.0;
const KINDLING: f64 = 3300.0;

pub(crate) fn clock() -> WorldClock {
    WorldClock::new(3600.0, Office::Dayspring, 2, 0.05)
}

pub(crate) fn projection(clock: WorldClock, now: f64) -> WorldClockState {
    let t = clock.at(now);
    WorldClockState {
        present: true,
        day: t.day,
        fraction: t.fraction,
        office: t.office,
        weekday: t.weekday,
        brightness: clock.brightness(now),
        seconds_per_day: clock.seconds_per_day(),
        scale: clock.scale(),
    }
}

fn cathedral() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        VisibilityPlugin,
        CathedralPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<SkinnedMeshInverseBindposes>()
    .init_asset::<Image>()
    .init_asset::<ScatteringMedium>()
    .init_asset::<StandardMaterial>()
    .init_resource::<CollisionWorld>()
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        20,
    )));
    app
}

/// Check the actual fixtures by position, independently of their stroke tags.
fn check_lights(app: &mut App, dark: usize) {
    let world = app.world_mut();
    let zs = [56., 32., 8., -52., -72.];
    let mut points = world.query::<(&Transform, &PointLight, &InheritedVisibility)>();
    let mut crowns = [false; 5];
    let mut aisles = 0;
    let mut candle = None;
    for (pose, light, visibility) in points.iter(world) {
        let p = pose.translation;
        let off = !visibility.get();
        if p.x.abs() == 39.0 {
            assert_eq!(off, dark >= 6);
            assert_eq!((light.intensity, light.range), (18_000., 12.));
            assert!(!light.shadow_maps_enabled);
            aisles += 1;
        } else if p.y == 17.2 {
            let i = zs.iter().position(|&z| z == p.z).unwrap();
            assert!(!crowns[i]);
            crowns[i] = true;
            assert_eq!(off, i < dark, "crown at {p:?}");
            assert_eq!((light.intensity, light.range), (55_000., 23.));
            assert_eq!(light.shadow_maps_enabled, !shadows_disabled() && i % 2 == 0);
        } else {
            assert!(candle.replace(p).is_none());
            assert!(p.distance(Vec3::new(0., 5.355, -76.2)) < 0.001);
            assert!(!off && !light.shadow_maps_enabled);
            assert!(light.intensity > 0.0 && light.range <= 6.0);
        }
    }
    assert_eq!((crowns, aisles), ([true; 5], 10));
    let mut spots = world.query::<(&SpotLight, &InheritedVisibility)>();
    assert_eq!(spots.iter(world).count(), 2);
    for (spot, visibility) in spots.iter(world) {
        assert_eq!(!visibility.get(), dark == 7);
        assert_eq!(spot.shadow_maps_enabled, !shadows_disabled());
        assert!(spot.intensity == 1_200_000. || spot.intensity == 850_000.);
    }
    let mut meshes = world.query::<(
        &Transform,
        &MeshMaterial3d<StandardMaterial>,
        &InheritedVisibility,
    )>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    let mut flames = [false; 5];
    let mut single = 0;
    for (pose, handle, visibility) in meshes.iter(world) {
        if materials.get(&handle.0).unwrap().emissive.red < 10.0 {
            continue;
        }
        let p = pose.translation;
        if Some(p) == candle {
            assert!(visibility.get());
            single += 1;
        } else {
            let i = zs.iter().position(|&z| z == p.z).unwrap();
            assert_eq!(!visibility.get(), i < dark, "flames at {p:?}");
            assert!(!flames[i]);
            flames[i] = true;
        }
    }
    assert_eq!((flames, single), ([true; 5], 1));
}

#[test]
fn west_to_choir_then_aisles_then_spots_and_exactly_the_reverse_at_dawn() {
    let mut app = cathedral();
    app.update();
    check_lights(&mut app, 0);
    let mut show = |now, dark| {
        app.insert_resource(projection(clock(), now));
        app.update();
        check_lights(&mut app, dark);
    };
    for (i, t) in stroke_times(Office::Snuffing, SNUFFING).enumerate() {
        show(t - 0.001, i);
        show(t, i + 1);
    }
    for t in [2549.99, 2550., 2550.01, 2850.] {
        show(t, 7); // midnight and the Watch
    }
    for (i, t) in [0., 3., 6., 9., 12., 15., 18.].into_iter().enumerate() {
        show(KINDLING + t - 0.001, 7 - i);
        show(KINDLING + t, 6 - i);
    }
    show(3600., 0);
}

#[test]
fn starting_loading_and_rewinding_mid_rite_project_the_lights_without_an_attack() {
    let mut app = cathedral();
    for (now, dark, load) in [
        (SNUFFING + 7., 3, false),
        (SNUFFING + 9., 4, true),
        (SNUFFING + 18., 7, false),
        (KINDLING + 10., 3, true),
        (SNUFFING + 1., 1, false),
    ] {
        if load {
            app.world_mut().write_message(WorldLoaded);
        }
        app.insert_resource(projection(clock(), now));
        app.update();
        check_lights(&mut app, dark);
        assert!(app.world().resource::<NaveRite>().knock.is_none());
    }
    app.insert_resource(WorldClockState::default());
    app.update();
    check_lights(&mut app, 0);
}

#[test]
fn the_bell_keeps_its_three_seconds_through_a_rate_change_and_midnight() {
    let mut rite = NaveRite::default();
    let mut source = clock();
    rite.observe(&projection(source, SNUFFING - 0.25));
    for (index, t) in stroke_times(Office::Snuffing, SNUFFING).enumerate() {
        if index == 1 {
            source = source.with_scale(t, 60.0);
        }
        let sample = projection(source, t);
        assert_eq!(rite.observe(&sample), index + 1);
        assert!(rite.knock.is_some());
        assert_eq!(rite.observe(&sample), index + 1);
        assert!(rite.knock.is_none());
        assert_eq!(rite.observe(&projection(source, t + 2.99)), index + 1);
    }
    assert_eq!(source.at(SNUFFING + 18.).office, Office::Watch);
}

#[test]
fn darkness_leaves_the_shadow_distance_gates_and_other_lights_alone() {
    let mut app = cathedral();
    let world = app.world_mut();
    let camera = world.spawn((PlayerCamera, GlobalTransform::IDENTITY)).id();
    let unrelated = world
        .spawn((PointLight::default(), Visibility::Visible))
        .id();
    for (seconds, distance, expected) in
        [(0., 0., 5), (1., 160., 3), (2200., 600., 0), (3400., 0., 5)]
    {
        app.world_mut()
            .entity_mut(camera)
            .insert(GlobalTransform::from_translation(Vec3::Z * distance));
        app.insert_resource(projection(clock(), seconds));
        app.update();
        let world = app.world_mut();
        assert_eq!(
            world.get::<Visibility>(unrelated),
            Some(&Visibility::Visible)
        );
        let mut points = world.query::<&PointLight>();
        let mut spots = world.query::<&SpotLight>();
        let casters = points.iter(world).filter(|p| p.shadow_maps_enabled).count()
            + spots.iter(world).filter(|s| s.shadow_maps_enabled).count();
        assert_eq!(casters, if shadows_disabled() { 0 } else { expected });
    }
}

#[test]
fn the_same_rose_takes_twilight_and_a_full_flash_then_recovers_its_night_baseline() {
    let mut app = cathedral();
    app.add_plugins(WeatherPlugin::new(WeatherSettings {
        quality: "low".into(),
        volumetric_fog: false,
        ..default()
    }));
    app.update();
    let rose = app.world().resource::<WeatherRoseWindow>().clone();
    let day = LinearRgba::rgb(2.8, 2.4, 2.0);
    let read = |app: &App| {
        assert_eq!(
            app.world()
                .resource::<WeatherRoseWindow>()
                .baseline_emissive,
            day
        );
        app.world()
            .resource::<Assets<StandardMaterial>>()
            .get(rose.handle.as_ref().unwrap())
            .unwrap()
            .emissive
    };
    assert_eq!(read(&app), day);
    for t in [1800., 2200., 2550.] {
        let projected = projection(clock(), t);
        app.insert_resource(projected);
        app.update();
        assert_eq!(read(&app), day * projected.brightness as f32);
    }
    app.world_mut()
        .write_message(WeatherLightning(LightningStrike {
            id: 61,
            game_instant_days: 3.0,
            origin_m: [0., 400., 0.],
            strength: 1.0,
        }));
    app.update();
    app.update();
    assert!((read(&app).red - day.red * (0.05 + 0.42 * 9.0)).abs() < 1e-5);
    for _ in 0..14 {
        app.update();
    }
    assert_eq!(read(&app), day * 0.05);
    app.insert_resource(projection(clock(), 3600.));
    app.update();
    assert_eq!(read(&app), day);
}
