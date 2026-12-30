use super::{
    super::{
        CLOUD_SHADE, DAY_SHADE, DAY_SHADE_INDOORS, DUSK_SHADE, FAIR_HAZE, HAZE_BEFORE_THE_NIGHT,
        INDOORS, NIGHT_SHADE, VEIL_M, Veil, fair_day, in_low_sun, lit_clouds, shade_light,
        veil_mesh,
    },
    *,
};
use crate::{
    controller::PlayerCamera,
    materials::{WindowGlassExtension, WindowGlassMaterial},
    scene::Sun,
    smart_actors::saving::WorldLoaded,
    weather::{WeatherPlugin, WeatherReactiveMaterials, WeatherSettings, WorldWeatherState},
};
use bevy::{
    camera::Exposure,
    color::ColorToComponents,
    light::{SunDisk, light_consts::lux},
    mesh::VertexAttributeValues,
    time::TimeUpdateStrategy,
};
use cathedral_sim::{
    WeatherConfig, WeatherKind, WeatherMode, WeatherSample, WeatherTimeline, WorldClock,
};
use std::time::Duration;

fn clock(day: i64, hour: f64) -> WorldClockState {
    let source = WorldClock::new(86_400.0, Office::HighWick, day, 0.05);
    let now = (hour - 12.0) * 3_600.0;
    let at = source.at(now);
    WorldClockState {
        present: true,
        day: at.day,
        fraction: at.fraction,
        brightness: source.brightness(now),
        weekday: at.weekday,
        office: at.office,
        ..default()
    }
}

fn clear(day: i64, hour: f64) -> Moon {
    Moon::at(clock(day, hour), &SmoothedWeather::default()).unwrap()
}

#[test]
fn one_phase_until_dawn_and_the_same_sky_four_weeks_later() {
    for day in -26..30 {
        let before = clear(day, 24.0 - 1.0 / 3600.0);
        let midnight = clear(day + 1, 0.0);
        let next = clear(day + 29, 0.0);
        assert_eq!(before.phase, midnight.phase);
        assert_eq!(midnight.phase, next.phase);
        assert_eq!(midnight.direction, next.direction);
        assert_eq!(midnight.strength, next.strength);
        assert!(before.direction.distance(midnight.direction) < 0.0002);
        assert!((before.opacity - midnight.opacity).abs() < 0.001);
        assert_eq!(clear(day, 22.0).phase, clear(day + 1, 2.5).phase);
    }
    for hour in [22.0, 24.0, 26.5] {
        assert!(clear(2, hour).strength > 0.8);
        assert_eq!(clear(16, hour).strength, 0.0);
        assert_eq!(clear(16, hour).opacity, 0.0);
    }
}

#[test]
fn quarters_trade_the_evening_for_the_watch_and_light_opposite_limbs() {
    let last = clear(10, 3.0);
    let first = clear(23, 21.5);
    assert!(last.strength > 0.15 && first.strength > 0.15);
    assert_eq!(clear(9, 21.5).strength, 0.0);
    assert_eq!(clear(24, 3.0).strength, 0.0);
    // Count lit texels on either side of the actual rendered texture.
    let limbs = |moon: Moon| {
        let image = phase_image(moon.phase);
        let width = image.width() as usize;
        let mut sides = [0_usize; 2];
        for (i, rgba) in image.data.unwrap().chunks_exact(4).enumerate() {
            if rgba[3] > 127 && rgba[0] > 100 {
                sides[usize::from(i % width >= width / 2)] += 1;
            }
        }
        sides
    };
    let [left, right] = limbs(last);
    let [full, _] = limbs(clear(2, 22.0));
    assert!(full > 5_000 && left > full * 9 / 10 && right < full / 100);
    assert_eq!(limbs(first), [right, left]);
    assert_eq!(limbs(clear(16, 22.0)), [0, 0]);
    let [crescent, dark] = limbs(clear(13, 4.5));
    assert!(crescent > 0 && crescent < left / 2 && dark == 0);
}

#[test]
fn key_and_disc_fade_at_both_bells_and_at_moonrise() {
    let weather = SmoothedWeather::default();
    assert!(Moon::at(clock(2, 20.999), &weather).is_none());
    assert!(Moon::at(clock(3, 5.001), &weather).is_none());
    for (day, hours) in [
        (2, [21.0, 21.125, 21.25]),
        (3, [4.9999, 4.875, 4.75]),
        // Last quarter rises just after 22:00.
        (9, [22.0, 22.5, 23.5]),
    ] {
        let [off, edge, up] = hours.map(|hour| clear(day, hour));
        assert!(off.strength < 0.001 && off.opacity < 0.001);
        assert!(off.strength < edge.strength && edge.strength < up.strength);
        assert!(off.opacity < edge.opacity && edge.opacity < up.opacity);
    }
}

fn material(world: &World, entity: Entity) -> &StandardMaterial {
    let handle = world
        .get::<MeshMaterial3d<StandardMaterial>>(entity)
        .unwrap();
    world
        .resource::<Assets<StandardMaterial>>()
        .get(&handle.0)
        .unwrap()
}

/// Run the actual plugin and inspect the same ECS inputs the renderer
/// extracts, including the occlusion and exposure settings.
#[test]
fn compositor_tracks_clouds_camera_and_phase_then_restores_the_sun() {
    let mut app = under_the_sky(Duration::from_millis(250));
    let key = app
        .world_mut()
        .spawn((
            Sun,
            DirectionalLight {
                shadow_maps_enabled: true,
                ..default()
            },
        ))
        .id();
    let camera = app
        .world_mut()
        .spawn((
            PlayerCamera,
            Camera3d::default(),
            DistanceFog::default(),
            Exposure { ev100: 12.8 },
        ))
        .id();
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    app.update();
    let world = app.world_mut();
    let disc = world
        .query_filtered::<Entity, With<Disc>>()
        .single(world)
        .unwrap();
    let (cloud, _) = world
        .query::<(Entity, &Veil)>()
        .iter(world)
        .find(|(_, veil)| **veil == Veil::Clouds)
        .unwrap();
    let day_cloud = material(world, cloud).base_color.to_srgba();
    let day_sky = world.resource::<ClearColor>().0;
    let day_fog = world.get::<DistanceFog>(camera).unwrap().color;
    let day_pose = *world.get::<Transform>(key).unwrap();
    let day_light = *world.get::<DirectionalLight>(key).unwrap();
    assert_eq!(world.get::<Visibility>(disc), Some(&Visibility::Hidden));
    assert!(day_light.illuminance > 0.9 * lux::RAW_SUNLIGHT);
    assert!(day_pose.translation.x < 0.0);

    app.insert_resource(clock(2, 22.0));
    app.update();
    let world = app.world();
    let light = *world.get::<DirectionalLight>(key).unwrap();
    let pose = *world.get::<Transform>(key).unwrap();
    let to_moon = world.get::<Transform>(disc).unwrap().translation;
    assert!(light.shadow_maps_enabled && light.illuminance > 10_000.0);
    assert!(light.illuminance < day_light.illuminance / 4.0);
    assert!(light.color.to_srgba().blue > light.color.to_srgba().red);
    let incoming = pose.rotation * Vec3::Z;
    assert!(to_moon.normalize().dot(incoming) > 0.99999);
    // Outward normals on the Reach, omb_f0134 opposite named_cloth_hall_2.
    // Only the first frontage can receive direct light at this hour.
    assert!(incoming.dot(Vec3::new(0.414, 0.0, 0.910)) > 0.4);
    assert!(incoming.dot(Vec3::new(-0.616, 0.0, -0.788)) < 0.0);
    assert_eq!(world.get::<SunDisk>(key).unwrap().intensity, 0.0);
    assert_eq!(world.get::<Visibility>(disc), Some(&Visibility::Inherited));
    assert!(world.get::<NotShadowCaster>(disc).is_some());
    assert!(!material(world, disc).fog_enabled && material(world, disc).unlit);
    let texture = material(world, disc).base_color_texture.clone().unwrap();
    let full_sky = world.resource::<ClearColor>().0.to_srgba();
    let full_fog = world.get::<DistanceFog>(camera).unwrap().color.to_srgba();
    assert!(full_sky.blue < day_sky.to_srgba().blue && full_sky.blue > full_sky.red);
    assert!(full_fog.blue < day_fog.to_srgba().blue && full_fog.blue > full_fog.red);
    assert!(material(world, cloud).base_color.to_srgba().blue < day_cloud.blue);
    let full_alpha = material(world, disc).base_color.alpha();

    let eye = Vec3::new(-214.8, 1.6, -263.0);
    app.world_mut()
        .entity_mut(camera)
        .insert(GlobalTransform::from_translation(eye));
    // Let the actual smoothing system close the sky over ten seconds.
    let overcast = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(overcast, 0.25);
    for _ in 0..6 {
        app.update();
    }
    let world = app.world();
    let broken = world.get::<DirectionalLight>(key).unwrap().illuminance;
    assert!(broken < light.illuminance * 0.6 && broken > 0.0);
    assert!(material(world, disc).base_color.alpha() < full_alpha);
    assert_eq!(
        material(world, disc).base_color_texture.as_ref(),
        Some(&texture)
    );
    assert!(
        world
            .get::<Transform>(disc)
            .unwrap()
            .translation
            .distance(eye + to_moon)
            < 0.001
    );

    for _ in 6..40 {
        app.update();
    }
    assert!(
        app.world()
            .get::<DirectionalLight>(key)
            .unwrap()
            .illuminance
            < broken / 4.0
    );
    assert_eq!(
        app.world().get::<Visibility>(disc),
        Some(&Visibility::Hidden)
    );

    app.world_mut().write_message(WorldLoaded);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 10.25);
    app.insert_resource(clock(16, 22.0));
    app.update();
    assert_eq!(
        app.world().resource::<SmoothedWeather>().cloud_cover,
        WeatherSample::CLEAR.cloud_cover as f32
    );
    assert_eq!(
        app.world()
            .get::<DirectionalLight>(key)
            .unwrap()
            .illuminance,
        0.0
    );
    assert_eq!(
        app.world().get::<Visibility>(disc),
        Some(&Visibility::Hidden)
    );
    assert!(app.world().resource::<ClearColor>().0.to_srgba().blue < full_sky.blue);
    assert!(
        app.world()
            .get::<DistanceFog>(camera)
            .unwrap()
            .color
            .to_srgba()
            .blue
            < full_fog.blue
    );
    assert_eq!(app.world().get::<Exposure>(camera).unwrap().ev100, 12.8);

    app.insert_resource(clock(17, 17.0));
    app.update();
    let world = app.world();
    assert!(world.get::<SunDisk>(key).is_none());
    assert_eq!(*world.get::<Transform>(key).unwrap(), day_pose);
    assert_eq!(
        world.get::<DirectionalLight>(key).unwrap().illuminance,
        day_light.illuminance
    );
    assert_eq!(world.resource::<ClearColor>().0, day_sky);
    assert_eq!(world.get::<DistanceFog>(camera).unwrap().color, day_fog);
    assert_eq!(material(world, cloud).base_color.to_srgba(), day_cloud);

    // At local noon the sun is due south. The original lighting looks
    // at z=40, not the origin. Both position and shadow direction matter.
    app.insert_resource(clock(18, 12.0));
    app.update();
    let noon = app.world().get::<Transform>(key).unwrap();
    let (south, up) = (48.0_f32 - 23.44).to_radians().sin_cos();
    let position = Vec3::new(0.0, up, south) * 500.0;
    assert!(noon.translation.distance(position) < 0.001);
    let ray = (Vec3::Z * 40.0 - position).normalize();
    assert!(ray.distance(noon.rotation * Vec3::NEG_Z) < 0.00001);
}

/// The weather and its light alone, with so much time from one frame to the next.
fn under_the_sky(frame: Duration) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(frame))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<ClearColor>()
        .init_resource::<GlobalAmbientLight>()
        .add_plugins(WeatherPlugin::new(WeatherSettings {
            volumetric_fog: false,
            quality: "low".into(),
            ..default()
        }));
    app
}

/// What the ambient light alone gives a grey wall in full shade, in candela per square
/// metre, and its colour.
fn in_the_shade(app: &App) -> LinearRgba {
    let ambient = app.world().resource::<GlobalAmbientLight>();
    ambient.color.to_linear() * ambient.brightness
}

#[test]
fn one_sees_where_to_step_at_every_hour_and_in_any_weather() {
    let mut app = under_the_sky(Duration::from_secs(60));
    let overcast = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    for (name, weather) in [("clear", WeatherSample::CLEAR), ("overcast", overcast)] {
        app.world_mut()
            .resource_mut::<WorldWeatherState>()
            .receive(weather, 0.0);
        let mut last = f32::INFINITY;
        // Day 16 has no moon at all.
        for quarter in 0..=96 {
            let hour = f64::from(quarter) / 4.0;
            app.insert_resource(clock(16, hour));
            app.update();
            let light = in_the_shade(&app);
            let level = light.luminance();
            assert!(level > 0.99 * NIGHT_SHADE, "{name} {hour}: {level}");
            let dark = !(5.0..20.0).contains(&hour);
            assert!(
                !dark || light.blue > 2.0 * light.red,
                "{name} {hour}: {light:?}"
            );
            assert!(
                hour != 12.0 || light.blue < 1.3 * light.red,
                "{name}: {light:?}"
            );
            let sky = app.world().resource::<GlobalAmbientLight>().brightness;
            assert!(sky <= 110.0, "others read this as the sky, {hour}: {sky}");
            let day = (8.0..=17.0).contains(&hour);
            if name == "overcast" {
                // The clouds light the streets of the day, from every side: with no sun it is
                // still far from night. They add nothing to the evening.
                assert!(!day || level > 2.0 * NIGHT_SHADE, "{hour}: {level}");
                assert!(level < 1.05 * CLOUD_SHADE, "{hour}: {level}");
                let evening = !(5.0..20.0).contains(&hour);
                assert!(!evening || level < 1.02 * DUSK_SHADE, "{hour}: {level}");
            } else {
                assert!(!dark || level < 1.02 * DUSK_SHADE, "{hour}: {level}");
                assert!(level < 1.05 * DAY_SHADE, "{hour}: {level}");
                // It never comes or goes at one stroke.
                let change = level / last;
                let slow = (0.85..1.15).contains(&change);
                assert!(quarter == 0 || slow, "{hour}: {change}");
                // The sun is off the streets, and there is no moon before nine.
                if (19.0..=20.25).contains(&hour) {
                    assert!(level > 0.95 * DUSK_SHADE, "{hour}: {level}");
                }
                last = level;
            }
        }
    }
}

/// From seven in the evening the streets are never darker than under the full moon at ten:
/// the mean of what lies in its light and of what lies in the shade beside that.
#[test]
fn the_dusk_is_no_darker_than_the_night_after_it() {
    let sky = SmoothedWeather::default();
    let street = |hour: f64| {
        let clock = clock(2, hour);
        let lit = ((clock.brightness - 0.05) / 0.95) as f32;
        let shade = shade_light(clock.fraction as f32, lit, lit, 1.0, [0.0; 2]).luminance();
        let moon = Moon::at(clock, &sky).map_or(0.0, |moon| {
            FULL_MOON_LUX * moon.strength * moon.direction.y / std::f32::consts::PI
        });
        shade + 0.5 * moon
    };
    let night = street(22.0);
    assert!(night > 1.4 * NIGHT_SHADE, "{night}");
    for minute in 0..180 {
        let level = street(19.0 + f64::from(minute) / 60.0);
        assert!(level > 0.98 * night, "{minute} min after seven: {level}");
    }
}

/// Behind the atmosphere it is never darker than under the full moon at ten, from the sunset
/// until then. Nor is it much darker on a night with no moon.
#[test]
fn the_sky_does_not_go_black_before_the_moon_is_up() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let sky = |app: &mut App, day: i64, hour: f64| {
        app.insert_resource(clock(day, hour));
        app.update();
        app.world()
            .resource::<ClearColor>()
            .0
            .to_linear()
            .luminance()
    };
    let night = sky(&mut app, 2, 22.0);
    for quarter in 0..12 {
        let hour = 19.0 + f64::from(quarter) / 4.0;
        let level = sky(&mut app, 2, hour);
        assert!(level > night, "{hour}: {level}");
    }
    let moonless = sky(&mut app, 16, 22.0);
    assert!(moonless > night * 0.75, "{moonless} and {night}");
}

/// Beside the lamps of a room, whoever stands there would shine blue. The light goes slowly
/// for who walks in through the west door, and at once for who is set down inside.
#[test]
fn the_light_of_the_night_stays_in_the_street() {
    let mut app = under_the_sky(Duration::from_millis(250));
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()))
        .id();
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let stand = |app: &mut App, eye: Vec3| {
        let eye = GlobalTransform::from_translation(eye);
        app.world_mut().entity_mut(camera).insert(eye);
        app.update();
        in_the_shade(app).luminance()
    };
    let at = |app: &mut App, z: f32| stand(app, Vec3::new(0.0, 1.6, z));
    let gaunt_hall = Vec3::new(-158.4, 1.6, 5.0);
    let alike = |a: f32, b: f32| (a / b - 1.0).abs() < 0.02;

    app.insert_resource(clock(16, 23.0));
    let street = at(&mut app, 90.0);
    assert!(alike(street, NIGHT_SHADE), "{street}");
    let mut room = street;
    for step in 1..=15 {
        let level = at(&mut app, 90.0 - 2.0 * step as f32);
        assert!(level < room + 1.0 && level > 0.6 * room, "{step}: {level}");
        room = level;
    }
    assert!(alike(room, INDOORS * street), "{room}");
    let out = at(&mut app, 200.0);
    assert!(alike(out, street), "{out}");
    let back = at(&mut app, 60.0);
    assert!(alike(back, room), "{back}");
    // From Gaunt Passage one sees the street, which does not grow dark for that.
    let hall = stand(&mut app, gaunt_hall);
    assert!(alike(hall, street), "{hall}");

    // By day the shade of the street is the lighter one, and a room keeps its own.
    app.insert_resource(clock(17, 12.0));
    let [inside, outside] = [60.0, 200.0].map(|z| at(&mut app, z));
    assert!(alike(inside, DAY_SHADE_INDOORS), "{inside}");
    assert!((1.4..1.55).contains(&(outside / inside)), "{outside}");
    let hall = stand(&mut app, gaunt_hall);
    assert!(alike(hall, inside), "{hall}");
    // But the clouds do not shine through its roof.
    let [inside, outside] = [1.0, 0.0].map(|indoors| {
        let sun = 0.19;
        shade_light(0.5, 1.0, sun, 1.0, [indoors; 2]).luminance()
    });
    assert!(
        inside > NIGHT_SHADE && inside < 0.6 * outside,
        "{inside} {outside}"
    );
}

/// Behind the holes in the clouds there is no blue sky when it rains, but the haze in which
/// the far houses stand. Before the moon is up, and all night when there is none, there is a
/// little of the dusk low over the roofs. By day in fair weather there is neither.
#[test]
fn a_closed_sky_is_grey_and_a_dark_one_not_black() {
    let mut app = under_the_sky(Duration::from_millis(250));
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()))
        .id();
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let shown = |app: &mut App, day: i64, hour: f64| {
        app.insert_resource(clock(day, hour));
        app.update();
        let world = app.world_mut();
        let mut veils = world.query::<(Entity, &Veil, &Visibility)>();
        [Veil::Closed, Veil::Dark].map(|kind| {
            let (entity, _, visibility) = veils
                .iter(world)
                .find(|(_, veil, _)| **veil == kind)
                .unwrap();
            let look = material(world, entity);
            assert!(look.unlit && !look.fog_enabled);
            // It is drawn before the sheets, whichever way one looks, but after the moon.
            assert!((-1_500.0..-1_000.0).contains(&look.depth_bias));
            (*visibility == Visibility::Inherited).then_some(look.base_color)
        })
    };
    // Bevy sorts by the middle of a mesh, and that is to be in the eye.
    for kind in ALL_VEILS.into_iter().chain([Veil::Aureole]) {
        let mesh = veil_mesh(kind);
        // No time goes to what is not there.
        let colors = corner_colors(&mesh);
        let corners: Vec<_> = mesh.indices().unwrap().iter().collect();
        assert!(!corners.is_empty());
        for face in corners.chunks(3) {
            assert!(face.iter().any(|&corner| colors[corner][3] > 0.0));
        }
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        for axis in 0..3 {
            let along = places.as_float3().unwrap().iter().map(|place| place[axis]);
            let (low, high) = along.fold((0.0_f32, 0.0_f32), |(low, high), at| {
                (low.min(at), high.max(at))
            });
            assert!((low + high).abs() < 1.0, "{low} {high}");
        }
    }
    // And the blue is not laid over the land.
    let dark = veil_mesh(Veil::Dark);
    let places = dark.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let colors = corner_colors(&dark);
    for (place, color) in places.as_float3().unwrap().iter().zip(colors) {
        let there = place[1] > -0.1 && place[1] < 1_300.0;
        assert_eq!(color[3] > 0.0, there, "{place:?} {color:?}");
    }
    assert_eq!(shown(&mut app, 2, 12.0), [None, None]);
    assert_eq!(shown(&mut app, 2, 19.0), [None, None]);
    // Full moon on the second, and none on the sixteenth.
    let [closed, dusk] = shown(&mut app, 2, 20.9);
    assert!(closed.is_none() && dusk.unwrap().alpha() > 0.9);
    let moonlit = shown(&mut app, 2, 22.0)[1];
    assert!(moonlit.is_none_or(|sky| sky.alpha() < 0.2));
    let moonless = shown(&mut app, 16, 22.0)[1].unwrap();
    assert!(moonless.alpha() > 0.9);
    assert!(moonless.to_linear().luminance() < 0.5 * dusk.unwrap().to_linear().luminance());

    let overcast = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(overcast, 0.25);
    for _ in 0..80 {
        app.update();
    }
    let [grey, dark] = shown(&mut app, 16, 12.0);
    assert!(grey.unwrap().alpha() > 0.95 && dark.is_none());
    let haze = app.world().get::<DistanceFog>(camera).unwrap().color;
    assert_eq!(grey.unwrap().with_alpha(1.0), haze.with_alpha(1.0));
}

/// The low sun is no small white disc like a moon. Its glow is broad and golden, goes down with
/// it and lingers a little, and is gone before the moon comes. By noon it is pale, and a closed
/// sky hides it. Where the land ends there is haze, by day and in the light of the moon.
#[test]
fn the_sun_goes_down_in_gold() {
    let mut app = under_the_sky(Duration::from_millis(250));
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()))
        .id();
    let key = app
        .world_mut()
        .spawn((Sun, DirectionalLight::default()))
        .id();
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    // Bevy draws the disc where the light comes from.
    let disc = |app: &App| app.world().get::<Transform>(key).unwrap().back().as_vec3();
    let shown = |app: &mut App, kind: Veil, hour: f64| {
        app.insert_resource(clock(2, hour));
        app.update();
        let world = app.world_mut();
        let mut veils = world.query::<(Entity, &Veil, &Transform, &Visibility)>();
        let (entity, _, pose, visibility) = veils
            .iter(world)
            .find(|(_, veil, ..)| **veil == kind)
            .unwrap();
        let overhead = pose.rotation * Vec3::Y;
        let there = *visibility == Visibility::Inherited;
        let color = material(world, entity).base_color;
        there.then_some((overhead, color))
    };
    let (toward, noon) = shown(&mut app, Veil::Glow, 12.0).unwrap();
    assert!(toward.distance(disc(&app)) < 0.001, "{toward}");
    let (toward, evening) = shown(&mut app, Veil::Glow, 18.5).unwrap();
    assert!(toward.distance(disc(&app)) < 0.001, "{toward}");
    assert!(toward.distance(solar_direction(18.5 / 24.0)) < 0.09);
    let [noon, evening] = [noon, evening].map(|color| color.to_linear());
    assert!(noon.blue > 0.7 * noon.red, "{noon:?}");
    assert!(evening.blue < 0.4 * evening.red, "{evening:?}");
    assert!(evening.red > 2.0 * noon.red, "{evening:?}");

    let mut last = 1.0;
    for quarter in 0..=6 {
        let hour = 19.0 + f64::from(quarter) / 4.0;
        let (toward, color) = shown(&mut app, Veil::Glow, hour).unwrap();
        assert!(color.alpha() <= last && color.alpha() > 0.0, "{hour}");
        assert!(toward.y < 0.0 || hour < 20.0, "{hour}: {toward}");
        last = color.alpha();
    }
    assert!(last < 0.5, "{last}");
    assert!(shown(&mut app, Veil::Glow, 21.25).is_none());

    for hour in [2.0, 12.0, 18.5] {
        let (_, low) = shown(&mut app, Veil::Low, hour).unwrap();
        let haze = app.world().get::<DistanceFog>(camera).unwrap().color;
        assert_eq!(low.with_alpha(1.0), haze.with_alpha(1.0), "{hour}");
        assert!(low.alpha() > 0.8, "{hour}: {low:?}");
    }
    // Before the moon it would lie as a dark band before the last blue.
    let dusk = shown(&mut app, Veil::Low, 20.9);
    assert!(dusk.is_none_or(|(_, low)| low.alpha() < 0.1));

    let overcast = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(overcast, 0.25);
    for _ in 0..80 {
        app.update();
    }
    assert!(shown(&mut app, Veil::Glow, 18.5).is_none());
}

/// Those that are air and light all round the sky. The clouds are a picture, which ends above the
/// horizon, and the sun in the haze is to be seen before the land far off.
const ALL_VEILS: [Veil; 7] = [
    Veil::Closed,
    Veil::Dark,
    Veil::Low,
    Veil::Air,
    Veil::Glow,
    Veil::Edge,
    Veil::Land,
];

fn corner_colors(mesh: &Mesh) -> &[[f32; 4]] {
    match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(colors)) => colors,
        other => panic!("{other:?}"),
    }
}

/// What is seen of these veils where the land goes on behind them, in linear light: one before
/// the other, and before each the haze if it stands in it, as Bevy's shaders reckon. The sun is
/// behind the eye.
fn before_the_land(app: &mut App, kinds: &[Veil], land: Vec3) -> Vec3 {
    let world = app.world_mut();
    let haze = world.query::<&DistanceFog>().single(world).unwrap().clone();
    let FogFalloff::ExponentialSquared { density } = haze.falloff else {
        panic!("{:?}", haze.falloff);
    };
    let through = (-(VEIL_M * density).powi(2)).exp();
    let mut veils = world.query::<(Entity, &Veil, &Visibility)>();
    let mut there: Vec<_> = veils
        .iter(world)
        .filter(|(_, veil, visibility)| kinds.contains(veil) && **visibility != Visibility::Hidden)
        .map(|(entity, veil, _)| (material(world, entity), veil_mesh(*veil)))
        .collect();
    there.sort_by(|(a, _), (b, _)| a.depth_bias.total_cmp(&b.depth_bias));
    there.iter().fold(land, |behind, (look, mesh)| {
        // The first corner is at the foot of a dome, and in the glow farthest from the sun.
        let corner = Vec4::from(corner_colors(mesh)[0]);
        let color = look.base_color.to_linear().to_vec4() * corner;
        let own = color.truncate();
        let shown = if look.fog_enabled {
            haze.color.to_linear().to_vec3().lerp(own, through)
        } else {
            own
        };
        match look.alpha_mode {
            AlphaMode::Blend => behind.lerp(shown, color.w),
            AlphaMode::Add => behind + shown * color.w,
            other => panic!("{other:?}"),
        }
    })
}

/// The land goes on behind the veils, and they are to look as it does before them. The haze alone
/// was darker and greener by day, darker under the moon too, and lighter in the evening.
#[test]
fn no_band_lies_between_the_land_and_the_sky() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut().spawn((Sun, DirectionalLight::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let band = |app: &mut App, kinds: &[Veil], land: Vec3| {
        (before_the_land(app, kinds, land) / land - 1.0)
            .abs()
            .max_element()
    };
    let without = [Veil::Closed, Veil::Dark, Veil::Low, Veil::Glow];
    // The land as far off as the veils, in linear light: Bevy's atmosphere and the haze, reckoned
    // apart from the game on the average of all directions. In pictures of the game at 12:05, and
    // at 18:30 while the haze kept the colours of the day until later, it was about two steps of
    // 255 from this at most. By day the haze has grown lighter since, and what the air lets through
    // of that is added.
    for (day, hour, land) in [
        (2, 7.0, [0.4874, 0.6343, 0.7187]),
        (2, 12.0, [0.5833, 0.7677, 0.9038]),
        (2, 17.0, [0.4874, 0.6343, 0.7187]),
        (2, 19.0, [0.2296, 0.2626, 0.2754]),
        (2, 19.5, [0.1524, 0.1747, 0.1884]),
        (2, 22.0, [0.0371, 0.0613, 0.1126]),
        (3, 4.0, [0.0371, 0.0609, 0.1095]),
    ] {
        let land = Vec3::from_array(land);
        app.insert_resource(clock(day, hour));
        app.update();
        // One step of 255 is about two hundredths of the light.
        let left = band(&mut app, &ALL_VEILS, land);
        assert!(left < 0.02, "{hour}: {left}");
        // Control: without the air, the edge and the land the band shows. In the morning the haze is
        // nearest to the land: four hundredths from it, and six before it was made lighter by day.
        let before = band(&mut app, &without, land);
        println!("KAJ_BAND {hour}: {left:.4}, without {before:.4}");
        assert!(before > 0.03, "{hour}: {before}");
    }

    // Nor is it enough to give the haze the colour of the land, for the haze before it hides that.
    app.insert_resource(clock(2, 12.0));
    app.update();
    let land = Vec3::new(0.5833, 0.7677, 0.9038);
    let world = app.world_mut();
    let mut veils = world.query::<(&Veil, &MeshMaterial3d<StandardMaterial>)>();
    let (_, low) = veils
        .iter(world)
        .find(|(veil, _)| **veil == Veil::Low)
        .unwrap();
    let low = low.0.clone();
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    materials.get_mut(&low).unwrap().base_color = LinearRgba::from_vec3(land).into();
    let painted = band(&mut app, &without, land);
    assert!(painted > 0.08, "{painted}");
}

/// In the evening the far houses stand dark before the sky, as by day, and do not shine.
#[test]
fn the_haze_grows_dark_with_the_sky() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let haze = |app: &mut App, hour: f64| {
        app.insert_resource(clock(2, hour));
        app.update();
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        fog.single(world).unwrap().color.to_linear().luminance()
    };
    let noon = haze(&mut app, 12.0);
    // The sky low over the roofs, in linear light, from pictures of the game.
    for (hour, sky) in [(19.5, 0.2415), (19.85, 0.1923), (19.92, 0.1600)] {
        let share = haze(&mut app, hour) / sky;
        assert!((0.5..0.9).contains(&share), "{hour}: {share}");
        // Control: that of the day shines.
        assert!(noon / sky > 1.9, "{hour}: {}", noon / sky);
    }
    // In the middle of the day it does not change, and it never grows lighter as the night comes.
    for hour in [9.0, 15.0] {
        assert!((haze(&mut app, hour) / noon - 1.0).abs() < 0.001, "{hour}");
    }
    let mut last = noon;
    for minute in (0..360).step_by(5) {
        let hour = 15.0 + f64::from(minute) / 60.0;
        let level = haze(&mut app, hour);
        // From ten past eight it has the light of the blue behind it, which stays.
        assert!(level < last * 1.01, "{hour}: {level} after {last}");
        last = level;
    }

    // Nor do the clouds shine before a sky that is closed.
    let overcast = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(overcast, 0.25);
    for _ in 0..80 {
        app.update();
    }
    let mut before = |hour: f64| {
        let behind = haze(&mut app, hour);
        let world = app.world_mut();
        let mut sheets = world.query_filtered::<Entity, With<CloudLayer>>();
        let sheet = sheets.iter(world).next().unwrap();
        let cloud = material(world, sheet).base_color.to_linear().luminance();
        cloud / behind
    };
    let noon = before(12.0);
    for hour in [18.5, 19.25, 20.0, 20.5] {
        let share = before(hour) / noon;
        assert!((0.8..1.25).contains(&share), "{hour}: {share}");
    }
}

/// By day the haze lay as a dark band between the city and the sky, seen from a tower. It is lighter
/// while the sun is high and the clouds are few, and else as it was.
#[test]
fn the_haze_of_a_fair_day_is_no_dark_band() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    let key = app
        .world_mut()
        .spawn((Sun, DirectionalLight::default()))
        .id();
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    // The haze, the clouds, how high the sun is, and its light.
    let at = |app: &mut App, hour: f64| {
        app.insert_resource(clock(2, hour));
        app.update();
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let haze = fog.single(world).unwrap().color.to_linear();
        let mut veils = world.query::<(Entity, &Veil)>();
        let mut veils = veils.iter(world);
        let (clouds, _) = veils.find(|(_, veil)| **veil == Veil::Clouds).unwrap();
        let clouds = material(world, clouds).base_color.to_linear();
        let light = world.get::<DirectionalLight>(key).unwrap();
        let light = light.color.to_linear() * (light.illuminance / lux::RAW_SUNLIGHT);
        let high = world.get::<Transform>(key).unwrap().back().y;
        (haze, clouds, high, light)
    };
    // The sky over the band in pictures of the game at noon, 193, 209, 221 of 255, in linear light.
    let sky = LinearRgba::rgb(0.717, 1.061, 1.459).luminance();
    let shown = |app: &mut App, hour: f64| at(app, hour).0.luminance() / sky;
    for hour in [9.0, 12.0, 15.0] {
        let share = shown(&mut app, hour);
        println!(
            "KAJ_HAZE {hour}: {share:.3} of the sky, {:?}",
            at(&mut app, hour).0
        );
        assert!((0.62..0.9).contains(&share), "{hour}: {share}");
        // Control: as it was.
        assert!(share / FAIR_HAZE < 0.5, "{hour}: {share}");
    }

    // From six in the evening until six in the morning nothing is added, nor under broken clouds,
    // and all of it is there for most of the day.
    let step = |share: f32| (share * 32.0).round() / 32.0;
    let share =
        |hour: f64, cloud: f32| step(fair_day(solar_direction(hour as f32 / 24.0).y, cloud));
    for hour in [0.0, 5.1, 5.67, 6.0, 18.0, 18.5, 19.5, 19.85, 20.1, 22.0] {
        assert_eq!(share(hour, 0.06), 0.0, "{hour}");
    }
    for hour in [8.0, 9.0, 12.0, 15.0, 16.0] {
        assert!(share(hour, 0.06) > 0.95, "{hour}");
        assert!((0.3..0.6).contains(&share(hour, 0.34)), "{hour}");
        // The cover of broken clouds, and that of a closed sky.
        assert_eq!(share(hour, 0.48), 0.0, "{hour}");
        assert_eq!(share(hour, 0.92), 0.0, "{hour}");
    }

    // It comes and goes too slowly to be seen: a step of 255 is about two hundredths of the light.
    let mut last = at(&mut app, 6.0).0.luminance();
    for minute in 1..12 * 60 {
        let hour = 6.0 + f64::from(minute) / 60.0;
        let level = at(&mut app, hour).0.luminance();
        // The dawn is in the first minutes.
        let slow = (level / last - 1.0).abs() < 0.02 || hour < 6.5;
        assert!(slow, "{hour}: {level} after {last}");
        last = level;
    }

    // The clouds are lit as they were, by the sun and by what the haze was.
    for hour in [7.0, 12.0, 17.0, 18.5] {
        let (haze, clouds, high, light) = at(&mut app, hour);
        let share = step(fair_day(high, WeatherSample::CLEAR.cloud_cover as f32));
        let lighter = 1.0 + (FAIR_HAZE - 1.0) * share;
        let before = Color::from(haze * (1.0 / lighter));
        let as_they_were = lit_clouds(before, light, step(high), false).to_linear();
        let apart = clouds.to_vec3() / as_they_were.to_vec3() - 1.0;
        assert!(apart.abs().max_element() < 0.002, "{hour}: {apart}");
    }
}

/// When the sun has set, the haze beside it is dark and the gold in it still light, and the one
/// went over into the other in a narrow, upright zone. The gold spreads then, and nothing of the
/// haze grows lighter by it.
#[test]
fn the_gold_spreads_in_the_haze_when_the_sun_has_set() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    let key = app
        .world_mut()
        .spawn((Sun, DirectionalLight::default()))
        .id();
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    // The light of the haze so many degrees beside the sun, as Bevy's shader reckons it.
    let at = |app: &mut App, hour: f64| {
        app.insert_resource(clock(2, hour));
        app.update();
        let world = app.world_mut();
        let light = world.get::<DirectionalLight>(key).unwrap();
        let light =
            light.color.to_linear() * light.illuminance * Exposure { ev100: 12.8 }.exposure();
        let mut fog = world.query::<&DistanceFog>();
        let fog = fog.single(world).unwrap();
        let gold = fog.directional_light_color.to_linear();
        let gold = LinearRgba::from_vec3(light.to_vec3() * gold.to_vec3() * gold.alpha).luminance();
        let haze = fog.color.to_linear().luminance();
        let exponent = fog.directional_light_exponent;
        let light: [f32; 91] = std::array::from_fn(|beside| {
            haze + gold * (beside as f32).to_radians().cos().max(0.0).powf(exponent)
        });
        (light, exponent)
    };
    // How many degrees it takes from a tenth of the gold to nine tenths of it, and the most that is
    // lost in ten.
    let zone = |light: [f32; 91]| {
        let (most, least) = (light[0], light[90]);
        let there = |share: f32| {
            light
                .iter()
                .filter(|&&at| at > least + share * (most - least))
                .count()
        };
        let lost = (0..80).map(|from| light[from] - light[from + 10]);
        (
            there(0.1) - there(0.9),
            lost.fold(0.0_f32, f32::max) / (most - least),
        )
    };
    let (before, narrow) = at(&mut app, 19.85);
    let (after, broad) = at(&mut app, 20.08);
    let ((wide, steep), (wider, less)) = (zone(before), zone(after));
    println!("KAJ_GOLD {narrow} {wide} {steep}, {broad} {wider} {less}");
    assert!((narrow - 9.0).abs() < 0.01 && (broad - 5.0).abs() < 0.5);
    assert!(wider >= wide + 6, "{wide}, {wider}");
    assert!(steep > 0.31 && less < 0.26, "{steep}, {less}");

    // Nowhere does the haze grow lighter as the night comes.
    let mut last = before;
    for minute in 0..50 {
        let hour = 19.85 + f64::from(minute) / 60.0;
        let (now, _) = at(&mut app, hour);
        for beside in 0..91 {
            let grown = now[beside] / last[beside];
            assert!(grown < 1.01, "{hour}, {beside}: {grown}");
        }
        last = now;
    }

    // The light of the moon in the haze is as it was.
    let (_, moonlit) = at(&mut app, 22.0);
    assert!((moonlit - 9.0).abs() < 0.01, "{moonlit}");
}

/// From a tower one sees the haze over the land and the sky over it beside each other. In the dark
/// they are of one tone, and the haze is a little darker, so that the houses in it are not lost.
#[test]
fn the_haze_has_the_tone_of_the_sky_where_they_meet() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    // The haze, and the blue behind it.
    let meet = |app: &mut App, day: i64, hour: f64| {
        app.insert_resource(clock(day, hour));
        app.update();
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let haze = fog.single(world).unwrap().color.to_linear();
        let mut veils = world.query::<(Entity, &Veil)>();
        let (blue, _) = veils
            .iter(world)
            .find(|(_, veil)| **veil == Veil::Dark)
            .unwrap();
        [haze, material(world, blue).base_color.to_linear()]
    };
    let tone = |color: LinearRgba| color.blue / color.green;
    let grey = tone(meet(&mut app, 2, 19.0)[0]);
    // Full moon on the second, which is not up yet, and none on the sixteenth.
    for (day, hour) in [(2, 20.5), (2, 20.9), (16, 20.5), (16, 22.0), (17, 2.0)] {
        let [haze, sky] = meet(&mut app, day, hour);
        let share = tone(haze) / tone(sky);
        assert!((share - 1.0).abs() < 0.05, "{day}, {hour}: {share}");
        let light = haze.luminance() / sky.luminance();
        assert!((0.7..0.9).contains(&light), "{day}, {hour}: {light}");
        // Control: in the grey of the hour before, it lies as another field.
        assert!(grey / tone(sky) < 0.7, "{day}, {hour}: {grey}");
    }
}

/// The sky over the land is brown and golden all round when the sun is low. The haze under it
/// stayed as blue as at noon, and where the gold round the sun ended in it there stood an edge.
#[test]
fn the_haze_is_not_blue_under_a_golden_sky() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut().spawn((Sun, DirectionalLight::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let at = |app: &mut App, hour: f64| {
        app.insert_resource(clock(2, hour));
        app.update();
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let fog = fog.single(world).unwrap();
        (fog.color.to_linear(), fog.directional_light_exponent)
    };
    let red = |haze: LinearRgba| haze.red / haze.blue;
    let (noon, narrow) = at(&mut app, 12.0);
    // How much of the gold is lost in ten degrees, where it is most.
    let steepest = |exponent: f32| {
        let gold = |degrees: f32| degrees.to_radians().cos().powf(exponent);
        let lost = (0..60).map(|from| gold(from as f32) - gold(from as f32 + 10.0));
        lost.fold(0.0_f32, f32::max)
    };
    for hour in [19.0, 19.25, 19.5, 19.75] {
        let (haze, exponent) = at(&mut app, hour);
        let share = red(haze) / red(noon);
        assert!((1.0..1.25).contains(&share), "{hour}: {share}");
        // But it is blue beside the gold still.
        assert!(red(haze) < 0.85, "{hour}: {haze:?}");
        assert!(steepest(exponent) < 0.33, "{hour}: {exponent}");
    }
    // Control: that of the day, which is narrow.
    assert!(steepest(narrow) > 0.4, "{narrow}");

    // The haze is as light as before, and by day and in the night it has its own colour.
    let color = Color::srgb(0.4, 0.5, 0.6);
    let warm = in_low_sun(color, 1.0).to_linear();
    let light = warm.luminance() / color.to_linear().luminance();
    assert!((light - 1.0).abs() < 0.001, "{light}");
    let plain = in_low_sun(color, 0.0).to_linear().to_vec3();
    assert!(plain.distance(color.to_linear().to_vec3()) < 0.001);
    let (day, _) = at(&mut app, 15.0);
    assert!((red(day) / red(noon) - 1.0).abs() < 0.02, "{day:?}");
    let (night, _) = at(&mut app, 23.0);
    assert!(red(night) < red(noon), "{night:?}");

    // Control: under a closed sky there is no gold.
    let overcast = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(overcast, 0.25);
    for _ in 0..80 {
        app.update();
    }
    let (closed, _) = at(&mut app, 19.5);
    assert!(red(closed) < red(noon), "{closed:?}");
}

/// The sun is well up when its light begins, and the sky is lighter at once. The haze kept the blue
/// of the night for some minutes, and lay as a dark field under that sky.
#[test]
fn the_haze_grows_light_as_soon_as_the_sky() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut().spawn((Sun, DirectionalLight::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let at = |app: &mut App, hour: f64| {
        app.insert_resource(clock(2, hour));
        app.update();
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let haze = fog.single(world).unwrap().color.to_linear();
        let mut veils = world.query::<(Entity, &Veil)>();
        let (blue, _) = veils
            .iter(world)
            .find(|(_, veil)| **veil == Veil::Dark)
            .unwrap();
        (haze, material(world, blue).base_color.to_linear())
    };
    // The sky low over the roofs at five past five, away from the sun, in linear light, from
    // pictures of the game.
    let sky = LinearRgba::rgb(0.100, 0.133, 0.250);
    let (haze, blue) = at(&mut app, 5.083);
    for (of, haze, sky) in [
        ("red", haze.red, sky.red),
        ("green", haze.green, sky.green),
        ("blue", haze.blue, sky.blue),
    ] {
        let share = haze / sky;
        assert!((0.65..0.95).contains(&share), "{of}: {share}");
    }
    // Control: with the blue behind the night alone it is half as light.
    let share = blue.luminance() * HAZE_BEFORE_THE_NIGHT / sky.luminance();
    assert!(share < 0.6, "{share}");
    // It does not grow much darker again before the day comes.
    let mut last = 0.0;
    for minute in (0..120).step_by(3) {
        let hour = 5.0 + f64::from(minute) / 60.0;
        let level = at(&mut app, hour).0.luminance();
        assert!(level > last * 0.95, "{hour}: {level} after {last}");
        last = level;
    }
}

/// The colour of a dome so many degrees over the horizon, or in the glow so many from the sun.
fn at_height(kind: Veil, height: f32, beside: f32) -> Vec4 {
    let mesh = veil_mesh(kind);
    let height = match kind {
        Veil::Glow => 90.0 - beside,
        _ => height,
    };
    let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let corners = places.as_float3().unwrap().iter().zip(corner_colors(&mesh));
    // A row goes all the way round, and ends where it began.
    let rows: Vec<_> = corners
        .step_by(33)
        .take(12)
        .map(|(place, color)| {
            let up = (place[1] / VEIL_M).clamp(-1.0, 1.0).asin().to_degrees();
            (up, Vec4::from(*color))
        })
        .collect();
    let pairs = rows.windows(2).map(|pair| (pair[0], pair[1]));
    let mut around = pairs.filter(|(low, high)| (low.0..=high.0).contains(&height));
    around.next().map_or(Vec4::ZERO, |(low, high)| {
        low.1.lerp(high.1, (height - low.0) / (high.0 - low.0))
    })
}

/// The glow of the sun is over the sky. It shone on the land behind the domes too, but not on the
/// land before them, and where the two met there was a line under the sun.
#[test]
fn the_glow_does_not_shine_on_the_land() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut().spawn((Sun, DirectionalLight::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    // How much lighter than the haze it is there, looking towards the sun, red, green and blue.
    let seen = |app: &mut App, kinds: &[Veil], height: f32| {
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let haze = fog.single(world).unwrap().color.to_linear().to_vec3();
        let mut veils = world.query::<(Entity, &Veil, &Transform, &Visibility)>();
        let there: Vec<_> = veils
            .iter(world)
            .filter(|(_, veil, ..)| kinds.contains(veil))
            .map(|(entity, veil, pose, visibility)| (entity, *veil, *pose, *visibility))
            .collect();
        let (.., pose, _) = there
            .iter()
            .find(|(_, veil, ..)| *veil == Veil::Glow)
            .unwrap();
        let sun = (pose.rotation * Vec3::Y).y.asin().to_degrees();
        let mut there: Vec<_> = there
            .iter()
            .filter(|(.., visibility)| *visibility != Visibility::Hidden)
            .map(|(entity, veil, ..)| (material(world, *entity), *veil))
            .collect();
        there.sort_by(|(a, _), (b, _)| a.depth_bias.total_cmp(&b.depth_bias));
        let light = there.iter().fold(haze, |behind, (look, veil)| {
            let corner = at_height(*veil, height, (height - sun).abs());
            let color = look.base_color.to_linear().to_vec4() * corner;
            // The haze before them hides all of their own colour, so far off.
            let shown = if look.fog_enabled {
                haze
            } else {
                color.truncate()
            };
            match look.alpha_mode {
                AlphaMode::Blend => behind.lerp(shown, color.w),
                AlphaMode::Add => behind + shown * color.w,
                other => panic!("{other:?}"),
            }
        });
        light / haze
    };
    // As the sun rises and long after it has set there is little of the glow.
    for hour in [5.06, 5.5, 18.5, 19.0, 19.5, 19.9, 20.08, 20.65] {
        app.insert_resource(clock(2, hour));
        app.update();
        let strong = (5.5..20.1).contains(&hour);
        // The land before the domes has the air before it as well, which is not much.
        for height in [-2.0, -1.0, -0.2] {
            let land = seen(&mut app, &ALL_VEILS, height);
            let alike = land.min_element() > 0.8 && land.max_element() < 1.2;
            assert!(alike, "{hour}, {height}: {land}");
            // Control: without the haze over it the glow is on it.
            let lit = seen(&mut app, &ALL_VEILS[..6], height);
            assert!(
                !strong || lit.max_element() > 1.5,
                "{hour}, {height}: {lit}"
            );
        }
        // It comes up over the horizon with no edge.
        let rows = (0..=12).map(|quarter| quarter as f32 / 4.0);
        let red: Vec<_> = rows.map(|up| seen(&mut app, &ALL_VEILS, up).x).collect();
        let most = red.iter().fold(0.0_f32, |most, &red| most.max(red));
        for (up, pair) in red.windows(2).enumerate() {
            let step = (pair[1] - pair[0]) / (most - 1.0);
            assert!(step < 0.35, "{hour}, {up} quarters of a degree: {step}");
        }
    }

    // Broken clouds leave half of the glow, and none of that on the land either.
    let broken = WeatherSample {
        cloud_cover: 0.55,
        ..WeatherSample::CLEAR
    };
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(broken, 0.25);
    for _ in 0..80 {
        app.update();
    }
    for hour in [19.5, 19.75, 20.25] {
        app.insert_resource(clock(2, hour));
        app.update();
        let land = seen(&mut app, &ALL_VEILS, -1.0);
        let alike = land.min_element() > 0.8 && land.max_element() < 1.2;
        assert!(alike, "{hour}, broken clouds: {land}");
        let lit = seen(&mut app, &ALL_VEILS[..6], -1.0);
        assert!(lit.max_element() > 1.3, "{hour}, broken clouds: {lit}");
    }
}

/// From a tower the land ends lower than where the blue of the night begins. Between them is the
/// haze in which the land lies, in the evening and on a night with no moon as by day, and nowhere
/// the black of the atmosphere.
#[test]
fn from_a_tower_there_is_no_black_line_at_the_end_of_the_land() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut().spawn((Sun, DirectionalLight::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    // How much of the haze is seen where nothing but black is behind the veils.
    let seen = |app: &mut App, kinds: &[Veil], day: i64, hour: f64| {
        app.insert_resource(clock(day, hour));
        app.update();
        let shown = before_the_land(app, kinds, Vec3::ZERO);
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let haze = fog.single(world).unwrap().color;
        shown / haze.to_linear().to_vec3()
    };
    // Full moon on the second, and none on the sixteenth.
    for day in [2, 16] {
        for quarter in 0..72 {
            let hour = 6.0 + f64::from(quarter) / 4.0;
            let share = seen(&mut app, &ALL_VEILS, day, hour);
            let whole = share.min_element() > 0.8 && share.max_element() < 1.2;
            assert!(whole, "{day}, {hour}: {share}");
        }
        // Control: the first five leave it black before the moon is up.
        let share = seen(&mut app, &ALL_VEILS[..5], day, 20.9);
        assert!(share.max_element() < 0.2, "{day}: {share}");
    }
    // The haze thins out slowly from the horizon. One degree up nearly all of that of the day is
    // left, and most of the other.
    for (kind, least) in [(Veil::Low, 0.9), (Veil::Edge, 0.7)] {
        let mesh = veil_mesh(kind);
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let corners = places.as_float3().unwrap().iter().zip(corner_colors(&mesh));
        let low = corners.filter(|(place, _)| place[1].abs() < VEIL_M * 1.01_f32.to_radians());
        let mut rows = 0;
        for (place, color) in low {
            assert!(color[3] > least, "{place:?}: {color:?}");
            rows += 1;
        }
        assert!(rows > 60, "{rows}");
    }
}

/// From a tower the land far off is all haze, and so is the sky just over it. Where that haze came
/// to an end two or three degrees up, the sky began at a level line across the whole view.
#[test]
fn the_haze_ends_in_no_line() {
    // How much of it is lost in a degree, where that is most.
    let steepest = |left: &dyn Fn(f32) -> f32| {
        let steps = (0..32).map(|half| half as f32 / 2.0);
        let lost = steps.map(|up| left(up) - left(up + 1.0));
        lost.fold(0.0_f32, f32::max)
    };
    for kind in [Veil::Low, Veil::Air, Veil::Edge, Veil::Land] {
        let left = |up: f32| at_height(kind, up, 0.0).w;
        assert!(left(-1.0) > 0.999 && left(0.0) > 0.999);
        let lost = steepest(&left);
        assert!(lost < 0.23, "{lost}");
        // High over the roofs of a street there is nothing of it.
        assert!(left(14.5) < 0.001, "{}", left(14.5));
    }
    // Control: as that over the glow and that of the night were.
    for end in [2.0, 3.0] {
        let lost = steepest(&|up| 1.0 - smoothstep(up / end));
        assert!(lost > 0.45, "{end}: {lost}");
    }
}

/// The sun goes down in the haze over the land, and is seen in it until it is gone. The haze over
/// the glow left a red dot of it.
#[test]
fn the_sun_is_seen_as_it_goes_down() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut().spawn((Sun, DirectionalLight::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    let shown = |app: &mut App, hour: f64| {
        app.insert_resource(clock(2, hour));
        app.update();
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let haze = fog.single(world).unwrap().color.to_linear().luminance();
        let mut veils = world.query::<(Entity, &Veil, &Transform, &Visibility)>();
        let (sun, _, pose, there) = veils
            .iter(world)
            .find(|(_, veil, ..)| **veil == Veil::Aureole)
            .unwrap();
        let (there, high) = (*there != Visibility::Hidden, (pose.rotation * Vec3::Y).y);
        there.then(|| (material(world, sun).base_color.to_linear(), high, haze))
    };
    // High in the sky the glow is enough, and when it has set there is no disc before the land.
    for hour in [12.0, 17.0, 20.1, 22.0] {
        assert!(shown(&mut app, hour).is_none(), "{hour}");
    }
    let (early, ..) = shown(&mut app, 19.25).unwrap();
    assert!((0.05..0.3).contains(&early.alpha), "{early:?}");
    let (late, high, haze) = shown(&mut app, 19.85).unwrap();
    assert!(
        late.alpha > 0.9 && (0.0..0.02).contains(&high),
        "{late:?}, {high}"
    );

    // From its rim inwards it grows lighter, and the disc is much lighter than all of that.
    let mesh = veil_mesh(Veil::Aureole);
    let rows: Vec<f32> = corner_colors(&mesh)
        .chunks_exact(33)
        .map(|row| row[0][0])
        .collect();
    assert!(rows.len() == 12 && rows[0] == 0.0, "{rows:?}");
    assert!(rows.windows(2).all(|pair| pair[0] <= pair[1]), "{rows:?}");
    let [shine, disc] = [rows[9], rows[11]].map(|share| share * late.luminance() / haze);
    assert!(shine > 3.0 && disc > 5.0 * shine, "{shine}, {disc}");
}

/// A clear sky was an empty one. It has heaps of cloud, in the light of the hour, and they give
/// way to the two grey sheets when it closes.
#[test]
fn a_clear_sky_has_clouds() {
    let mut app = under_the_sky(Duration::from_millis(250));
    app.world_mut()
        .spawn((PlayerCamera, Camera3d::default(), DistanceFog::default()));
    app.world_mut().spawn((Sun, DirectionalLight::default()));
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    // The clouds and the haze, and whether the clouds and the first sheet are there.
    let shown = |app: &mut App, day: i64, hour: f64| {
        app.insert_resource(clock(day, hour));
        app.update();
        let world = app.world_mut();
        let mut fog = world.query::<&DistanceFog>();
        let haze = fog.single(world).unwrap().color.to_linear();
        let mut veils = world.query::<(Entity, &Veil, &Visibility)>();
        let (clouds, _, there) = veils
            .iter(world)
            .find(|(_, veil, _)| **veil == Veil::Clouds)
            .unwrap();
        let there = *there != Visibility::Hidden;
        let mut sheets = world.query_filtered::<&Visibility, With<CloudLayer>>();
        let sheet = *sheets.iter(world).next().unwrap() != Visibility::Hidden;
        let color = material(world, clouds).base_color.to_linear();
        (color, haze, there, sheet)
    };
    let (noon, haze, there, sheet) = shown(&mut app, 2, 12.0);
    assert!(there && !sheet && noon.alpha > 0.85, "{noon:?}");
    assert!(noon.luminance() > 2.0 * haze.luminance(), "{noon:?}");
    // They are redder when the sun is low.
    let warm = |color: LinearRgba| color.red / color.blue;
    let (evening, ..) = shown(&mut app, 2, 19.25);
    assert!(warm(evening) > 1.2 * warm(noon), "{evening:?}");
    // The moon lights them, and with no moon they do not shine.
    let (moonlit, haze, ..) = shown(&mut app, 2, 22.0);
    let light = moonlit.luminance();
    assert!(light > 1.2 * haze.luminance() && light < 0.25 * noon.luminance());
    let (dark, haze, ..) = shown(&mut app, 16, 22.0);
    assert!(dark.luminance() < 1.05 * haze.luminance(), "{dark:?}");

    for (cover, clouds, sheets) in [(0.5, true, true), (0.95, false, true)] {
        let sample = WeatherSample {
            cloud_cover: cover,
            ..WeatherSample::CLEAR
        };
        app.world_mut()
            .resource_mut::<WorldWeatherState>()
            .receive(sample, 0.25);
        for _ in 0..80 {
            app.update();
        }
        let (.., there, sheet) = shown(&mut app, 2, 12.0);
        assert_eq!((there, sheet), (clouds, sheets), "{cover}");
    }
}

/// What water and windows show is the light in the shade. Even seen along the street they are
/// not to be lighter than the sky over it, or a puddle looks like snow and the river is white.
#[test]
fn water_is_no_lighter_than_the_sky() {
    let overcast = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    // A puddle, and the river.
    for (name, weather, most) in [
        ("clear", WeatherSample::CLEAR, [1.6, 0.8]),
        ("overcast", overcast, [1.0, 1.0]),
    ] {
        let mut app = under_the_sky(Duration::from_millis(250));
        app.init_resource::<Assets<WindowGlassMaterial>>();
        let camera = app
            .world_mut()
            .spawn((
                PlayerCamera,
                Camera3d::default(),
                DistanceFog::default(),
                // In the street. The clouds do not shine into the cathedral.
                GlobalTransform::from_xyz(0.0, 1.6, 200.0),
            ))
            .id();
        let waters = [0.5, 0.25].map(|reflectance| {
            app.world_mut()
                .resource_scope(|world, mut reactive: Mut<WeatherReactiveMaterials>| {
                    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
                    let water = materials.add(StandardMaterial {
                        reflectance,
                        ..default()
                    });
                    reactive.mirror_by_day(&materials, &water);
                    water
                })
        });
        let window = WindowGlassMaterial {
            base: StandardMaterial {
                reflectance: 0.5,
                ..default()
            },
            extension: WindowGlassExtension {
                fade: Vec4::ONE,
                candles: default(),
            },
        };
        let window = app
            .world_mut()
            .resource_mut::<Assets<WindowGlassMaterial>>()
            .add(window);
        app.world_mut()
            .resource_mut::<WeatherReactiveMaterials>()
            .mirror_in_windows(&window);
        app.world_mut()
            .resource_mut::<WorldWeatherState>()
            .receive(weather, 0.0);
        app.insert_resource(clock(2, 12.0));
        for _ in 0..3 {
            app.update();
        }
        let haze = app.world().get::<DistanceFog>(camera).unwrap().color;
        // How light they may be was chosen beside the haze as it was before it was made lighter.
        let cover = weather.cloud_cover as f32;
        let lighter = 1.0 + (FAIR_HAZE - 1.0) * fair_day(solar_direction(0.5).y, cover);
        let sky = haze.to_linear().luminance() / lighter;
        let light = in_the_shade(&app).luminance() * Exposure { ev100: 12.8 }.exposure();
        // The most of it that comes back, as Bevy reckons it.
        let shown =
            |reflectance: f32| light * (3.0 * 50.0 * 0.33 * 0.16 * reflectance.powi(2)).min(1.0);
        assert!(
            shown(0.25) > sky,
            "{name}, as they are chosen: {light} and {sky}"
        );
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        for (water, most) in waters.iter().zip(most) {
            let seen = shown(materials.get(water).unwrap().reflectance) / sky;
            assert!((0.6..most).contains(&seen), "{name}: {seen}");
        }
        // A window as smooth as the puddle shows as much of that light.
        let puddle = materials.get(&waters[0]).unwrap().reflectance;
        let glass = app.world().resource::<Assets<WindowGlassMaterial>>();
        let window = glass.get(&window).unwrap();
        let seen = shown(window.base.reflectance) * window.extension.fade.w;
        assert!(
            (seen / shown(puddle) - 1.0).abs() < 0.01,
            "{name}: a window {seen}, a puddle {}",
            shown(puddle)
        );
    }
}

#[test]
fn the_sun_is_not_seen_through_a_closed_sky() {
    let mut app = under_the_sky(Duration::from_millis(250));
    let key = app
        .world_mut()
        .spawn((Sun, DirectionalLight::default()))
        .id();
    let rain = WeatherTimeline::new(WeatherConfig {
        mode: WeatherMode::Forced(WeatherKind::Overcast),
        ..default()
    })
    .sample(2.9);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    app.insert_resource(clock(2, 18.5));
    app.update();
    assert!(app.world().get::<SunDisk>(key).is_none());

    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(rain, 0.25);
    // The sky closes over ten seconds, and the disc fades with it.
    let mut last = 1.0;
    for _ in 0..60 {
        app.update();
        let disc = app.world().get::<SunDisk>(key).map_or(1.0, |d| d.intensity);
        assert!(disc <= last);
        last = disc;
    }
    assert_eq!(last, 0.0);
    let light = app.world().get::<DirectionalLight>(key).unwrap();
    assert!(light.illuminance > 0.0, "the day itself goes on");

    // Half of it shines through broken clouds in the evening. None of it is left in the moon.
    let broken = WeatherSample {
        cloud_cover: 0.48,
        ..WeatherSample::CLEAR
    };
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(broken, 15.25);
    app.insert_resource(clock(2, 20.9));
    for _ in 0..200 {
        app.update();
    }
    let disc = |app: &App| app.world().get::<SunDisk>(key).map(|disk| disk.intensity);
    let evening = disc(&app).expect("clouds before the sun");
    assert!((0.2..0.8).contains(&evening), "{evening}");
    app.insert_resource(clock(2, 22.0));
    app.update();
    assert_eq!(disc(&app), Some(0.0));
}
