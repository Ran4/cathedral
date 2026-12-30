use super::*;
use crate::{
    city::{build_city, door_edges, gates::GateRuntime, plan, terrain_trial::View},
    controller::CollisionWorld,
    ground::City,
    scene::Sun,
    weather::{PrecipitationOcclusionMap, WeatherPlugin, WeatherSettings},
};
use bevy::{
    asset::AssetPlugin,
    camera::{CameraProjection, CameraProjectionPlugin, primitives::MeshAabb},
    light::NotShadowCaster,
    math::vec3,
    mesh::Indices,
    picking::mesh_picking::ray_cast::{Backfaces, ray_aabb_intersection_3d, ray_mesh_intersection},
};
use cathedral_sim::{WeatherKind, WeatherSample, WorldClock};

fn clock(hour: f64) -> WorldClockState {
    let day = WorldClock::new(86400., Office::Watch, 2, 0.05);
    let now = (hour - 2.).rem_euclid(24.) * 3600.;
    let t = day.at(now);
    WorldClockState {
        present: true,
        day: t.day,
        fraction: t.fraction,
        office: t.office,
        brightness: day.brightness(now),
        seconds_per_day: day.seconds_per_day(),
        ..default()
    }
}

fn weather(kind: WeatherKind) -> WorldWeatherState {
    let mut state = WorldWeatherState::default();
    state.receive(
        WeatherSample {
            kind,
            ..WeatherSample::CLEAR
        },
        0.,
    );
    state
}

#[test]
fn bells_and_wet_weather_choose_the_place_even_across_midnight() {
    use Place::*;
    assert_eq!(Place::due(None, None), Some(Evening));
    assert_eq!(Place::due(Some(&WorldClockState::default()), None), None);
    for (hour, dry) in [
        (0., Roof),
        (2., Roof),
        (4.99, Roof),
        (5., Morning),
        (7., Morning),
        (11.99, Morning),
        (12., Noon),
        (14.99, Noon),
        (15., Evening),
        (17.99, Evening),
        (18., Roof),
        (21., Roof),
        (23.99, Roof),
    ] {
        for kind in WeatherKind::ALL {
            let expected = match kind {
                WeatherKind::Clear
                | WeatherKind::BrokenCloud
                | WeatherKind::Overcast
                | WeatherKind::Fog => dry,
                _ if dry == Roof => Roof,
                _ => Shelter,
            };
            assert_eq!(
                Place::due(Some(&clock(hour)), Some(&weather(kind))),
                Some(expected),
                "{hour} {kind:?}"
            );
        }
    }
}

fn projection() -> PerspectiveProjection {
    PerspectiveProjection {
        fov: 70_f32.to_radians(),
        aspect_ratio: 16. / 9.,
        near: 0.05,
        far: 2500.,
        ..default()
    }
}

struct Scene {
    app: App,
    eye: Entity,
    bodies: [Entity; 5],
}

impl Scene {
    fn new() -> Self {
        let sites = build_perches(
            &plan::load(),
            &door_edges(),
            &mut MeshData::default(),
            &mut MeshData::default(),
            None,
        );
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, CameraProjectionPlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<WorldClockState>()
            .insert_resource(sites);
        install(&mut app);
        let eye = app
            .world_mut()
            .spawn((
                PlayerCamera,
                Transform::IDENTITY,
                Projection::Perspective(projection()),
                Frustum::default(),
            ))
            .id();
        app.update();
        let world = app.world_mut();
        let mut bodies = [Entity::PLACEHOLDER; 5];
        for (entity, cat, visible) in world.query::<(Entity, &Cat, &Visibility)>().iter(world) {
            assert_eq!(*visible, Visibility::Hidden);
            assert_eq!(bodies[cat.round], Entity::PLACEHOLDER);
            bodies[cat.round] = entity;
        }
        assert!(!bodies.contains(&Entity::PLACEHOLDER));
        Self { app, eye, bodies }
    }

    fn view(&mut self, camera: Transform, hour: f64, kind: WeatherKind) {
        self.app.world_mut().entity_mut(self.eye).insert(camera);
        self.app
            .insert_resource(clock(hour))
            .insert_resource(weather(kind));
        self.app.update();
    }

    fn at(&self, index: usize, place: Place) -> Transform {
        self.app.world().resource::<Perches>().0[index][place as usize]
    }

    fn check(&self, index: usize, place: Place, pose: model::Pose) {
        let body = self.app.world().entity(self.bodies[index]);
        let cat = body.get::<Cat>().unwrap();
        assert_eq!(cat.current, Some(place), "round {index}");
        let frame = self.at(index, place);
        assert_eq!(body.get::<Transform>(), Some(&frame));
        assert_eq!(
            body.get::<GlobalTransform>(),
            Some(&GlobalTransform::from(frame))
        );
        assert_eq!(body.get::<Mesh3d>().unwrap().0, cat.poses[pose as usize]);
        assert_eq!(body.get::<Visibility>(), Some(&Visibility::Inherited));
    }
}

#[test]
fn five_bodies_keep_their_coats_and_reuse_the_same_fifteen_meshes() {
    use model::Pose::*;
    let mut scene = Scene::new();
    for (hour, kind, place, pose) in [
        (9., WeatherKind::Clear, Place::Morning, Loaf),
        (13., WeatherKind::Clear, Place::Noon, Curl),
        (16., WeatherKind::Clear, Place::Evening, Loaf),
        (17., WeatherKind::Rain, Place::Shelter, Sit),
        (22., WeatherKind::Rain, Place::Roof, Sit),
        (8., WeatherKind::Clear, Place::Morning, Loaf),
    ] {
        scene.view(Transform::IDENTITY, hour, kind);
        for index in 0..5 {
            scene.check(index, place, pose);
        }
        assert_eq!(scene.app.world().resource::<Assets<Mesh>>().len(), 15);
    }
}

#[test]
fn looking_at_either_end_prevents_a_move_then_only_the_latest_place_wins() {
    use WeatherKind::*;
    use model::Pose::*;
    let mut scene = Scene::new();
    for i in 0..5 {
        scene.view(Transform::IDENTITY, 10., Clear);
        let step = scene.at(i, Place::Morning).translation + CENTRE;
        let ledge = scene.at(i, Place::Noon).translation + CENTRE;
        let eye = Transform::from_translation(step.midpoint(ledge));
        // The camera turns and the bell rings on the *same* frame.
        scene.view(eye.looking_at(step, Vec3::Y), 12., Clear);
        scene.check(i, Place::Morning, Loaf);
        scene.check((i + 1) % 5, Place::Noon, Curl);
        scene.view(eye.looking_at(ledge, Vec3::Y), 13., Clear);
        scene.check(i, Place::Morning, Loaf);
        scene.view(eye.looking_at(step, Vec3::Y), 13., Rain);
        scene.check(i, Place::Morning, Loaf);
        scene.view(eye.looking_at(step, Vec3::Y), 16., Clear);
        scene.check(i, Place::Morning, Loaf);
        scene.view(Transform::IDENTITY, 16., Clear);
        scene.check(i, Place::Evening, Loaf);
        let lid = scene.at(i, Place::Evening).translation;
        let close = Transform::from_translation(lid + Vec3::Z).looking_at(lid, Vec3::Y);
        scene.view(close, 21., Clear);
        scene.check(i, Place::Evening, Loaf);
        scene.view(Transform::IDENTITY, 21., Clear);
        scene.check(i, Place::Roof, Sit);
        let roof = scene.at(i, Place::Roof).translation;
        let sky = Transform::from_translation(roof + Vec3::Z).looking_at(roof, Vec3::Y);
        scene.view(sky, 5., Rain);
        scene.check(i, Place::Roof, Sit);
        // A replaced world gets its own initial view without the old wait.
        scene.app.world_mut().write_message(WorldLoaded);
        scene.view(sky, 5., Rain);
        scene.check(i, Place::Shelter, Sit);
    }
}

#[test]
fn watching_an_empty_awning_keeps_it_empty_through_a_shower() {
    use WeatherKind::*;
    use model::Pose::*;
    let mut scene = Scene::new();
    for i in 0..5 {
        scene.view(Transform::IDENTITY, 10., Clear);
        let frame = scene.at(i, Place::Shelter);
        let doorway = Transform::from_translation(frame * vec3(0.0, 1.4, 2.8))
            .looking_at(frame.translation + CENTRE, Vec3::Y);
        scene.view(doorway, 10., Drizzle);
        scene.check(i, Place::Morning, Loaf);
        scene.view(doorway, 11., Downpour);
        scene.check(i, Place::Morning, Loaf);
        scene.view(Transform::IDENTITY, 11., Rain);
        scene.check(i, Place::Shelter, Sit);
        scene.view(doorway, 13., Clear);
        scene.check(i, Place::Shelter, Sit);
        scene.view(Transform::IDENTITY, 13., Clear);
        scene.check(i, Place::Noon, Curl);
    }
}

#[test]
fn a_tail_at_the_edge_counts_until_the_whole_cat_is_out_of_frame() {
    let projection = projection();
    let view = projection.compute_frustum(&GlobalTransform::IDENTITY);
    let edge = (projection.fov * 0.5).tan() * projection.aspect_ratio * 3.;
    let feet = vec3(edge + 0.12, -CENTRE.y, -3.);
    assert!(watched(Vec3::ZERO, &view, feet));
    assert!(!watched(Vec3::ZERO, &view, feet + Vec3::X));
    assert!(watched(Vec3::ZERO, &view, Vec3::NEG_Z * (DRAW_M - 0.1)));
    assert!(!watched(Vec3::ZERO, &view, Vec3::NEG_Z * (DRAW_M + 0.1)));
}

#[test]
fn all_three_silhouettes_stand_on_their_feet_and_fit_the_view_guard() {
    let mut coats = Vec::new();
    for round in &perches::ROUNDS {
        let mut heights = Vec::new();
        for pose in model::Pose::ALL {
            let mesh = model::cat(round.coat, pose);
            let mut bottom = f32::INFINITY;
            let mut top = 0.0_f32;
            for &v in &mesh.positions {
                let p = Vec3::from_array(v);
                assert!(p.distance(CENTRE) < RADIUS, "{} {pose:?} {p:?}", round.name);
                bottom = bottom.min(p.y);
                top = top.max(p.y);
            }
            assert!(bottom.abs() < 0.001, "{pose:?} at {bottom}");
            heights.push(top);
            assert_eq!(mesh.colors.len(), mesh.positions.len());
            if pose == model::Pose::Loaf {
                assert!(!coats.contains(&mesh.colors));
                coats.push(mesh.colors);
            }
            // The fur material culls back faces.
            for tri in mesh.indices.chunks_exact(3) {
                let [a, b, c] =
                    [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
                let n: Vec3 = tri
                    .iter()
                    .map(|&i| Vec3::from_array(mesh.normals[i as usize]))
                    .sum();
                assert!((b - a).cross(c - a).dot(n) > 0., "{pose:?} at {a:?}");
            }
        }
        assert!(heights[1] < heights[0] && heights[0] < heights[2]);
    }
}

/// A cat lies on what stands beside these doors, so there has to be room for it in the streets.
#[test]
fn the_things_that_the_cats_lie_on_are_put_out() {
    let lids = perches::lids();
    assert_eq!(lids.len(), 3);
    for city in [City::Level, City::Terraces] {
        let nav = crate::nav_overlay::streets(city).unwrap();
        for name in nav.cleared_props() {
            let house = name.split('.').next().unwrap();
            assert!(!lids.contains(&house), "{name}");
        }
    }
}

#[test]
fn all_twenty_five_perches_have_support_and_the_expected_sun_or_shelter() {
    visit_every_perch(City::Level);
}

/// The church stands higher over the lanes there. The perches are the same.
#[test]
fn the_sun_finds_every_cat_in_the_terraced_city_too() {
    visit_every_perch(City::Terraces);
}

fn visit_every_perch(city: City) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<crate::materials::WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_plugins(WeatherPlugin::new(WeatherSettings {
            quality: "low".into(),
            ..default()
        }))
        .add_systems(Startup, build_city);
    if city == City::Terraces {
        app.init_resource::<GateRuntime>();
        View::terraces().stand(&mut app);
    }
    // Sample the actual environment compositor, including the offset of
    // the point the light aims at. No second solar model in the test.
    let sun = app
        .world_mut()
        .spawn((Sun, DirectionalLight::default(), Transform::IDENTITY))
        .id();
    let sunlight = [9.75, 13.25, 16.5].map(|hour| {
        app.insert_resource(clock(hour));
        app.update();
        app.world().get::<Transform>(sun).unwrap().back()
    });
    assert!(sunlight[0].x > 0.4 && sunlight[1].z > 0.2 && sunlight[2].x < -0.7);

    // Per-mesh broad phase once for the city. Both faces matter for the
    // canvas and slates. The coarse collision prisms omit all these details.
    let world = app.world_mut();
    let mut query =
        world.query_filtered::<(&Name, &Mesh3d, &GlobalTransform), Without<NotShadowCaster>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let geometry: Vec<_> = query
        .iter(world)
        .filter_map(|(name, handle, transform)| {
            let mesh = meshes.get(&handle.0)?;
            let bounds = bevy::math::bounding::Aabb3d::from(mesh.compute_aabb()?);
            Some((name.as_str(), mesh, transform.affine(), bounds))
        })
        .collect();
    let hit = |origin, direction| {
        let ray = Ray3d::new(origin, direction);
        geometry
            .iter()
            .filter_map(|&(name, mesh, ref transform, ref bounds)| {
                ray_aabb_intersection_3d(ray, bounds, transform)?;
                let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
                let cast = match mesh.indices()? {
                    Indices::U32(ids) => ray_mesh_intersection(
                        ray,
                        transform,
                        positions,
                        None,
                        Some(ids),
                        None,
                        Backfaces::Include,
                    ),
                    Indices::U16(ids) => ray_mesh_intersection(
                        ray,
                        transform,
                        positions,
                        None,
                        Some(ids),
                        None,
                        Backfaces::Include,
                    ),
                }?;
                Some((name, cast.distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    };
    let cover = world.resource::<PrecipitationOcclusionMap>();
    let collision = world.resource::<CollisionWorld>();
    let (mut lit, mut shaded) = (0, Vec::new());
    for (i, round) in world.resource::<Perches>().0.iter().enumerate() {
        let voice = CAT_ROOF_ANCHORS[i];
        for (j, &frame) in round.iter().enumerate() {
            let feet = frame.translation;
            let name = perches::ROUNDS[i].name;
            if let Some(&direction) = sunlight.get(j) {
                match hit(feet + CENTRE, direction) {
                    Some(shade) => shaded.push(format!("{name} at {feet:?} by {shade:?}")),
                    None => lit += 1,
                }
            }
            // Only the light is asked for there. The rest is that of the level city.
            if city == City::Terraces {
                continue;
            }
            let roof = j == Place::Roof as usize;
            assert!(
                feet.distance(voice) < if roof { 15. } else { 35. },
                "{name} {feet:?}"
            );
            assert!(
                round[..j]
                    .iter()
                    .all(|other| other.translation.distance(feet) > 1.)
            );
            assert!(
                !collision.contains_point(feet + CENTRE),
                "{name} inside a wall at {feet:?}"
            );
            for side in [-1., 1.] {
                let paw = frame * vec3(0.0775, 0.1, side * 0.036);
                let (support, distance) = hit(paw, Dir3::NEG_Y)
                    .unwrap_or_else(|| panic!("{name} has no support at {feet:?}"));
                assert!(
                    (distance - 0.10).abs() < 0.006,
                    "{name} at {feet:?} over {support} by {distance}"
                );
                if roof {
                    assert!(support.contains("roofs"), "{name} on {support}");
                }
                if j == Place::Evening as usize {
                    let wanted = if name == "Crookneck Lane cat" {
                        // The stone on the tip of the chapel's gable.
                        "Ilvane ashlar"
                    } else {
                        "Street props: cooperage"
                    };
                    assert!(support.starts_with(wanted), "{name} on {support}");
                }
            }
            if j == Place::Shelter as usize {
                let sample = cover.sample(feet.x, feet.z);
                assert!(sample.impact_y > 2., "{name} exposed at {feet:?}");
                let canvas = hit(feet + CENTRE, Dir3::Y);
                assert!(
                    canvas.is_some_and(|(batch, _)| batch.starts_with("Shopfront awnings")),
                    "{name} under {canvas:?}"
                );
            }
        }
    }
    println!("LIV_CATS {city:?} lit={lit} shaded={shaded:?}");
    assert!(shaded.is_empty() && lit == 15, "{lit}: {shaded:#?}");
}
