use super::*;
use crate::{
    smart_actors::body::hammer_weather::collect_awnings,
    weather::{WeatherPlugin, WeatherSettings, WorldWeatherState},
};
use bevy::{asset::AssetPlugin, camera::Exposure, light::SunDisk};
use cathedral_sim::{WeatherSample, WorldClock};

fn evening(day: i64, hours: f64) -> WorldClockState {
    let source = WorldClock::new(3600.0, Office::HighWick, day, 0.05);
    let elapsed = (hours - 12.0) * 150.0;
    let at = source.at(elapsed);
    WorldClockState {
        present: true,
        day: at.day,
        fraction: at.fraction,
        office: at.office,
        weekday: at.weekday,
        brightness: source.brightness(elapsed),
        ..default()
    }
}

#[test]
fn actual_hood_and_compositor_project_down_the_square_then_yield_to_the_moon() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ClearColor>()
        .init_resource::<GlobalAmbientLight>()
        .add_plugins(WeatherPlugin::new(WeatherSettings {
            volumetric_fog: false,
            quality: "low".into(),
            ..default()
        }))
        .insert_resource(evening(2, 17.0 + 1.0 / 3.0))
        .add_systems(Startup, setup_body_assets)
        .add_systems(PostStartup, (spawn, isolate).chain())
        .add_systems(PostUpdate, walk.before(TransformSystems::Propagate));
    let feet = Vec3::new(-11.5, 0.902, 244.5);
    let world = app.world_mut();
    let player = world
        .spawn((
            PlayerController::default(),
            Transform::from_translation(feet)
                .with_rotation(Quat::from_rotation_y(-104_f32.to_radians())),
            Visibility::default(),
        ))
        .id();
    let sun = world
        .spawn((
            Sun,
            DirectionalLight {
                shadow_maps_enabled: true,
                ..default()
            },
        ))
        .id();
    let camera = world
        .spawn((
            PlayerCamera,
            Camera3d::default(),
            DistanceFog::default(),
            Exposure { ev100: 12.8 },
        ))
        .id();
    world
        .resource_mut::<WorldWeatherState>()
        .receive(WeatherSample::CLEAR, 0.0);
    app.update();
    let world = app.world_mut();
    let (root, caster) = world.query::<(Entity, &Caster)>().single(world).unwrap();
    let hood = caster.rig.headgear.unwrap();
    assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Inherited));
    let layers = world.get::<RenderLayers>(sun).unwrap().clone();
    let view = world
        .get::<RenderLayers>(camera)
        .cloned()
        .unwrap_or_default();
    assert!(layers.intersects(&view), "ordinary city loses its sunlight");
    let mut count = 0;
    let mut pending = vec![root];
    while let Some(part) = pending.pop() {
        if let Some(children) = world.get::<Children>(part) {
            pending.extend(children.iter());
        }
        if world.get::<Mesh3d>(part).is_some() {
            count += 1;
            let mask = world.get::<RenderLayers>(part).unwrap();
            assert!(layers.intersects(mask) && !view.intersects(mask));
            assert!(world.get::<VisibilityRange>(part).is_none());
        }
        assert!(
            world.get::<HandAnchor>(part).is_none() && world.get::<ActorOutfit>(part).is_none()
        );
    }
    // The clothed body, the head, its hood and two hands.
    assert_eq!(count, 5);
    let distance = |world: &World| {
        let hat = world.get::<GlobalTransform>(hood).unwrap().translation();
        assert!((hat.y - 1.603).abs() < 0.004);
        let ray = world.get::<GlobalTransform>(sun).unwrap().forward();
        let head = projected_head(hat, ray, &CobbleRoadNetwork::default()).unwrap();
        assert!((head.y - 0.012).abs() < 0.0001);
        assert!(hat.distance(head) > 3.0 && (head - hat).normalize().dot(*ray) > 0.99999);
        (head - feet).xz()
    };
    let delta = distance(world);
    assert!(delta.abs_diff_eq(Vec2::new(3.57, 0.91), 0.035), "{delta:?}");
    app.insert_resource(evening(2, 17.5));
    app.update();
    let later = distance(app.world());
    assert!(later.length() > delta.length() + 0.2 && later.length() < 4.25);
    for (flying, shadows) in [(true, true), (false, false)] {
        let world = app.world_mut();
        world.get_mut::<PlayerController>(player).unwrap().flying = flying;
        world
            .get_mut::<DirectionalLight>(sun)
            .unwrap()
            .shadow_maps_enabled = shadows;
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(root),
            Some(&Visibility::Hidden)
        );
    }
    app.world_mut()
        .get_mut::<DirectionalLight>(sun)
        .unwrap()
        .shadow_maps_enabled = true;
    app.insert_resource(evening(2, 22.0));
    app.update();
    assert!(
        app.world().get::<SunDisk>(sun).is_some(),
        "moon owns the key"
    );
    assert_eq!(
        app.world().get::<Visibility>(root),
        Some(&Visibility::Hidden)
    );
    app.insert_resource(evening(3, 17.5));
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(root),
        Some(&Visibility::Inherited)
    );
    assert!(app.world().get::<SunDisk>(sun).is_none());
    assert_eq!(distance(app.world()), later);
}

#[test]
fn light_path_checks_the_actual_turned_stall_cloth_as_well_as_walls() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .add_systems(PostStartup, collect_awnings);
    let cloth = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::new(2., 0.08, 3.));
    app.world_mut().spawn((
        Name::new("Stall awning"),
        Mesh3d(cloth),
        Transform::from_xyz(-4., 2., 0.).with_rotation(Quat::from_rotation_z(0.12)),
    ));
    app.update();
    let awnings = app.world().resource::<Awnings>();
    let mut solid = CollisionWorld::default();
    let sky = Dir3::new(vec3(-2., 1., 0.)).unwrap();
    let p = vec3(0., 0.012, 0.);
    assert!(!sunlit(p, sky, &solid, awnings));
    let open = p + Vec3::Z * 4.;
    assert!(sunlit(open, sky, &solid, awnings));
    solid.add_box(vec3(-10., 0., 3.), vec3(-9., 6., 5.));
    assert!(!sunlit(open, sky, &solid, awnings));
    assert!(projected_head(Vec3::Y, Dir3::X, &CobbleRoadNetwork::default()).is_none());
}
