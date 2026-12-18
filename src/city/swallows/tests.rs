use super::*;
use crate::{
    city::build_city, controller::CollisionWorld, materials::WindowGlassMaterial,
    mesh_batch::IDLE_BATCH_VERTICES, scene::CathedralPlugin,
};
use bevy::{asset::AssetPlugin, camera::CameraProjection, light::atmosphere::ScatteringMedium};
use cathedral_sim::{WeatherClimate, WeatherConfig, WeatherKind, WorldClock};

/// Run the same projection for the mesh and the offline spatial mixer.
/// Only the clock and sky advance. There is no substitute actor roster.
pub(crate) struct Summer {
    pub(crate) sky: WeatherTimeline,
    cache: Option<Forecast>,
}

impl Summer {
    pub(crate) fn new() -> Self {
        Self {
            sky: WeatherTimeline::new(WeatherConfig {
                seed: 7553,
                ..default()
            }),
            cache: None,
        }
    }

    pub(crate) fn at(
        &mut self,
        day: i64,
        hour: f64,
        court: usize,
    ) -> (WorldClockState, WorldWeatherState, Swallows) {
        let clock = WorldClock::new(3600., Office::Dayspring, day, 0.05);
        let now = (hour - 7.) * 150.;
        let t = clock.at(now);
        let host = WorldClockState {
            present: true,
            day: t.day,
            fraction: t.fraction,
            weekday: t.weekday,
            office: t.office,
            scale: clock.scale(),
            brightness: clock.brightness(now),
            seconds_per_day: clock.seconds_per_day(),
        };
        let mut weather = WorldWeatherState::default();
        weather.receive(self.sky.sample(clock.game_days(now)), now);
        let birds = flight(
            &mut self.cache,
            Some(&host),
            Some(&weather),
            Some(&self.sky),
            0.,
        )
        .map(|(s, low)| Flock::new(court, s, low, &[]));
        (host, weather, Swallows(birds))
    }
}

#[test]
fn dry_warning_one_hour_ahead_then_downpour_and_recovery() {
    let mut summer = Summer::new();
    let original = summer.sky.clone();
    let mut height = |hour, kind: WeatherKind| {
        let (_, sky, birds) = summer.at(2, hour, 0);
        assert_eq!(sky.current.kind, kind, "hour {hour}");
        if !kind.is_wet() {
            assert_eq!(sky.current.precipitation, 0.);
        }
        birds.0.map(|f| f.centre().y)
    };
    // Day 2, 10:43:39–13:33:56. A cloud-only rule would miss both edges.
    assert!(height(9.70, WeatherKind::Clear).unwrap() > 19.);
    let mid = height(9. + 46. / 60., WeatherKind::BrokenCloud).unwrap();
    assert!((3.0..17.0).contains(&mid), "{mid}");
    assert!(height(10., WeatherKind::BrokenCloud).unwrap() < 1.9);
    assert!(height(10.65, WeatherKind::Overcast).unwrap() < 1.9);
    assert!(height(10.75, WeatherKind::Downpour).is_none());
    assert!(height(13.55, WeatherKind::Downpour).is_none());
    assert!(height(13.60, WeatherKind::Overcast).unwrap() < 1.9);
    assert!(height(14., WeatherKind::Overcast).unwrap() > 19.);
    assert!(height(9.70, WeatherKind::Clear).unwrap() > 19.);
    assert_eq!(summer.sky, original);
}

#[test]
fn short_shower_and_live_overrides_cannot_leave_a_false_forecast() {
    let mut summer = Summer::new();
    summer.sky = summer.sky.with_climate(WeatherClimate {
        minimum_wet_hours: 1.,
        maximum_wet_hours: 1.,
        drizzle_share: 1.,
        rain_share: 0.,
        thunderstorm_share: 0.,
        downpour_share: 0.,
        ..default()
    });
    let instant = 2. + 10.74 / 24.;
    assert_eq!(summer.sky.sample(instant + 1. / 24.).precipitation, 0.);
    let (_, sky, birds) = summer.at(2, 10.74, 2);
    assert_eq!(sky.current.kind, WeatherKind::Drizzle);
    assert!(sky.current.precipitation < 0.01);
    assert!(birds.0.unwrap().centre().y < 1.9);
    for (kind, intensity, high) in [
        (WeatherKind::Clear, 0., Some(true)),
        (WeatherKind::Overcast, 1., Some(true)),
        (WeatherKind::Fog, 1., Some(true)),
        (WeatherKind::Rain, 0.61, Some(false)),
        (WeatherKind::Rain, 0.62, None),
        (WeatherKind::Downpour, 0.01, None),
        (WeatherKind::Thunderstorm, 0.01, None),
    ] {
        summer.sky.set_override(kind, Some(intensity), instant);
        assert_eq!(summer.at(2, 10.74, 2).2.0.map(|f| f.centre().y > 19.), high);
    }
    summer.sky.clear_override(instant);
    assert!(summer.at(2, 10.74, 2).2.0.unwrap().centre().y < 1.9);
    summer.sky.set_enabled(false);
    assert!(summer.at(2, 10.74, 2).2.0.unwrap().centre().y > 19.);
}

#[test]
fn three_offices_only_and_the_same_instant_gives_the_same_wingbeat() {
    let mut summer = Summer::new();
    for hour in [5., 6.99, 18.01, 21., 23.] {
        assert!(summer.at(1, hour, 0).2.0.is_none());
    }
    for hour in [7., 12., 15., 17.99] {
        assert!(summer.at(1, hour, 0).2.0.is_some());
    }
    let (mut clock, weather, birds) = summer.at(5, 12.5, 1);
    assert_eq!(weather.current.kind, WeatherKind::Drizzle);
    let birds = birds.0.unwrap();
    assert!(birds.centre().y < 1.9);
    clock.scale = 60.;
    let (s, low) = flight(
        &mut None,
        Some(&clock),
        Some(&weather),
        Some(&summer.sky),
        100.,
    )
    .unwrap();
    let again = Flock::new(1, s, low, &[]);
    let after = Flock::new(1, s + 0.08, low, &[]);
    for (i, bird) in birds.birds.iter().enumerate() {
        assert_eq!(bird.at, again.birds[i].at);
        assert_eq!(bird.beat, again.birds[i].beat);
        let step = after.birds[i].at - bird.at;
        assert!((0.09..1.3).contains(&step.length()), "bird {i} {step:?}");
        assert!(step.dot(bird.rotation * Vec3::X) > 0.);
    }
    assert!(
        birds
            .birds
            .iter()
            .zip(after.birds)
            .any(|(a, b)| (a.beat - b.beat).abs() > 0.7)
    );
}

#[test]
fn all_three_low_runs_clear_the_city_and_rise_over_a_passer_by() {
    let nav = cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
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
    let city = app.world().resource::<CollisionWorld>();
    for (index, court) in COURTS.iter().enumerate() {
        for i in 0..COUNT {
            let mut last = court.pose(i, 0., 1., &[]).at;
            let mut travel = 0.;
            for tick in 1..=200 {
                let time = tick as f32 * 0.05;
                let bird = court.pose(i, time, 1., &[]);
                let p = bird.at;
                assert!(
                    nav.segment_walkable_exact(last.as_dvec3(), p.as_dvec3()),
                    "court {index} #{i} {last} → {p}"
                );
                assert!((1.29..2.2).contains(&p.y));
                travel += last.distance(p);
                last = p;
                if tick % 10 == 0 {
                    // Above the walk band check real solids through the
                    // descent, particularly both cistern roofs and the gaol.
                    for low in [0., 0.25, 0.40, 0.55, 0.7, 0.85, 1.] {
                        let at = court.pose(i, time, low, &[]).at;
                        assert!(!city.contains_point(at), "court {index} #{i} {low}: {at}");
                    }
                }
            }
            assert!((38.0..105.).contains(&travel), "{index} #{i} {travel} m");
            let head = last.with_y(1.95);
            let vault = court.pose(i, 10., 1., &[head]);
            assert!(vault.at.y > 2.35);
            assert_eq!(vault.at.xz(), head.xz());
            assert_eq!(court.pose(i, 10., 1., &[head + Vec3::X * 3.]).at, last);
        }
    }
}

#[test]
fn forked_tail_and_wings_beat_in_one_culled_mesh() {
    let shape = |beat| {
        let mut mesh = BatchScratch::default();
        model::draw(
            &mut mesh,
            Bird {
                at: Vec3::ZERO,
                rotation: Quat::IDENTITY,
                beat,
            },
            true,
        );
        assert!(
            mesh.indices
                .iter()
                .all(|i| (*i as usize) < mesh.positions.len())
        );
        assert!(
            mesh.normals
                .iter()
                .all(|&n| Vec3::from_array(n).is_normalized())
        );
        let points: Vec<_> = mesh.positions.into_iter().map(Vec3::from_array).collect();
        assert!(points.iter().all(|p| p.is_finite() && p.length() < 0.34));
        for side in [-1., 1.] {
            assert!(points.iter().any(|p| p.x < -0.17 && p.z * side > 0.05));
        }
        assert!(!points.iter().any(|p| p.x < -0.15 && p.z.abs() < 0.025));
        let tip = points.iter().max_by(|a, b| a.z.total_cmp(&b.z)).unwrap();
        (points.len(), *tip)
    };
    let (vertices, tip) = shape(0.12);
    assert!(tip.z > 0.22);
    assert!(shape(1.).1.y - shape(-0.75).1.y > 0.27);

    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
    install(&mut app);
    let eye = app.world_mut().spawn(PlayerCamera).id();
    let mut frame = |at: Vec3, aim: Vec3| {
        let view = GlobalTransform::from(Transform::from_translation(at).looking_at(aim, Vec3::Y));
        let frustum = PerspectiveProjection {
            fov: 70.0_f32.to_radians(),
            aspect_ratio: 16. / 9.,
            ..default()
        }
        .compute_frustum(&view);
        app.world_mut().entity_mut(eye).insert((view, frustum));
        app.update();
        let world = app.world_mut();
        let handle = world
            .query_filtered::<&Mesh3d, With<SwallowBatch>>()
            .single(world)
            .unwrap();
        let meshes = world.resource::<Assets<Mesh>>();
        assert_eq!(meshes.len(), 1);
        meshes.get(&handle.0).unwrap().count_vertices()
    };
    for site in &COURTS {
        let near = site.sky + Vec3::Z * 22.;
        assert_eq!(frame(near, site.sky), COUNT * vertices);
        let far = frame(site.sky + Vec3::Z * 60., site.sky);
        assert!(far > COUNT * 6 && far < COUNT * vertices / 2);
        assert_eq!(frame(near, near + Vec3::Z), IDLE_BATCH_VERTICES);
        assert_eq!(
            frame(site.sky + Vec3::Z * 140., site.sky),
            IDLE_BATCH_VERTICES
        );
    }
}
