use super::*;
use crate::{
    smart_actors::{
        body::{self, BodyAssets, BodyRig},
        model::{MotionSample, MovementInbox},
        sound::PlaySoundEffect,
        speech::PresentSpeech,
    },
    weather::WeatherPlugin,
};
use bevy::{asset::AssetPlugin, ecs::system::SystemState, time::TimeUpdateStrategy};
use cathedral_sim::{
    AreaMap, WeatherConfig, WeatherKind, WeatherMode, WeatherTimeline, Weekday, WorldClock,
    WorldConfig,
};
use std::{path::Path, time::Duration};

fn clock(source: WorldClock, now: f64) -> WorldClockState {
    let at = source.at(now);
    WorldClockState {
        present: true,
        day: at.day,
        fraction: at.fraction,
        office: at.office,
        weekday: at.weekday,
        brightness: source.brightness(now),
        seconds_per_day: source.seconds_per_day(),
        scale: source.scale(),
    }
}

fn sky(cloud: f32) -> SmoothedWeather {
    let mut sky = SmoothedWeather::default();
    sky.cloud_cover = cloud;
    sky.wind = Vec2::new(1.2, -0.4);
    sky
}

#[test]
fn ten_game_minutes_a_strict_rise_and_one_reaction_per_front() {
    let mut glances = Glances::default();
    let day = WorldClock::new(3600., Office::Dayspring, 2, 0.05);
    let mut read = |s, cloud| glances.observe(&clock(day, s), Some(&sky(cloud)), false, s);
    assert!(read(0., 0.25).is_none());
    assert!(read(12., 0.35).is_none());
    assert!(read(26., 0.36).is_none(), "the 0.25 sample has expired");
    assert!(read(30., 0.29).is_none());
    assert!(read(30.2, 0.20).is_none());
    let up = read(55.1, 0.31).unwrap();
    assert!(up.xz().normalize().dot(-sky(0.).wind.normalize()) > 0.99999);
    assert!((up.y.asin().to_degrees() - 25.).abs() < 0.001);
    for (t, c) in [
        (56., 0.295),
        (58., 0.51),
        (65., 0.9),
        (74., 0.92),
        (90., 0.92),
    ] {
        assert!(read(t, c).is_none());
    }
    assert!(read(94., 0.4).is_none());
    assert!(read(95., 0.56).is_some());
}

#[test]
fn a_new_sky_is_a_baseline_and_trading_hours_apply_all_week() {
    for office in Office::ALL {
        for day in 0..7 {
            let time = WorldClock::new(3600., office, day, 0.05).cycle_scale(0.);
            let mut glances = Glances::default();
            assert!(glances.observe(&clock(time, 0.), None, false, 0.).is_none());
            assert!(
                glances
                    .observe(&clock(time, 1.), Some(&sky(0.7)), false, 1.)
                    .is_none()
            );
            let rising = glances.observe(&clock(time, 3.), Some(&sky(0.9)), false, 3.);
            let hour = time.at(3.).hour_minute().0;
            assert_eq!(
                rising.is_some(),
                (7..18).contains(&hour),
                "{day} {office:?}"
            );
        }
    }
    let time = WorldClock::new(3600., Office::HighWick, 2, 0.05);
    let mut glances = Glances::default();
    for (t, cloud, load) in [
        (5., 0.1, false),
        (6., 0.3, true),
        (4., 0.5, false),
        (35., 0.8, false),
    ] {
        assert!(
            glances
                .observe(&clock(time, t), Some(&sky(cloud)), load, t)
                .is_none()
        );
    }
    let mut calm = sky(1.);
    calm.wind = Vec2::ZERO;
    assert!(
        glances
            .observe(&clock(time, 36.), Some(&calm), false, 36.)
            .is_none()
    );
}

#[test]
fn the_shipped_morning_front_crosses_once_through_real_weather_smoothing() {
    // On day 2 it is already cloudy when the downpour approaches.
    // Day 5 darkens faster before a mere drizzle. Seven weeks after
    // opening the same schedule also has a sharp Highmarket front.
    let defaults: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    let c = defaults.smart_actors.clock;
    assert_eq!((c.start_day, defaults.weather.seed), (2, 7553));
    let weather = WeatherTimeline::new(WeatherConfig {
        enabled: defaults.weather.enabled,
        seed: defaults.weather.seed,
        mode: WeatherMode::from_config_name(&defaults.weather.mode).unwrap(),
        frequency: defaults.weather.frequency,
    });
    for (day, weekday, rain, lift_hour) in [
        (
            c.start_day,
            Weekday::Highmarket,
            WeatherKind::Downpour,
            None,
        ),
        (5, Weekday::Lowmarket, WeatherKind::Drizzle, Some(11)),
        (51, Weekday::Highmarket, WeatherKind::Downpour, Some(10)),
    ] {
        let opening = WorldClock::new(
            c.seconds_per_day,
            Office::from_config_name(&c.start_office).unwrap(),
            day,
            c.night_brightness,
        );
        assert_eq!(opening.at(0.).weekday, weekday);
        for time in [opening, opening.cycle_scale(0.)] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_plugins(WeatherPlugin::new(defaults.weather.clone()))
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    250,
                )));
            let ticks_per_minute =
                (time.seconds_per_day() / (1440. * time.scale() * 0.25)) as usize;
            let mut glances = Glances::default();
            let mut readings = Vec::new();
            let mut strongest = 0.0_f32;
            let mut crossings = Vec::new();
            // From 07:00 through 12:30, including the rain itself.
            for tick in 0..=330 * ticks_per_minute {
                let now = tick as f64 * 0.25;
                let sample = weather.sample(time.game_days(now));
                app.world_mut()
                    .resource_mut::<WorldWeatherState>()
                    .receive(sample, now);
                app.update();
                let visual = app.world().resource::<SmoothedWeather>();
                // Check the ten-minute rise independently against all readings.
                readings.push(visual.cloud_cover);
                let span = &readings[tick.saturating_sub(10 * ticks_per_minute)..];
                let rise = visual.cloud_cover - span.iter().copied().fold(f32::INFINITY, f32::min);
                strongest = strongest.max(rise);
                if let Some(dir) = glances.observe(&clock(time, now), Some(visual), false, now) {
                    assert!(rise > 0.10 && visual.cloud_cover < sample.cloud_cover as f32);
                    assert!(dir.xz().normalize().dot(-visual.wind.normalize()) > 0.9999);
                    crossings.push(time.at(now).hour_minute());
                }
            }
            let last = app.world().resource::<WorldWeatherState>();
            assert_eq!(last.current.kind, rain);
            assert!(glances.samples.len() <= 10 * ticks_per_minute + 1);
            let first = crossings
                .first()
                .map_or_else(|| "none".to_owned(), |(h, m)| format!("{h:02}:{m:02}"));
            println!(
                "Hammer-weather day {day} {}x  maximum 10-minute rise {strongest:.5}  first crossing {first}",
                time.scale()
            );
            if let Some(hour) = lift_hour {
                assert!(strongest > 0.10, "{strongest}");
                assert_eq!(crossings.len(), 1, "{crossings:?}");
                assert_eq!(crossings[0].0, hour);
            } else {
                assert!((0.07..0.09).contains(&strongest), "{strongest}");
                assert!(crossings.is_empty(), "{crossings:?}");
            }
        }
    }
}

// A rendering fixture only. Take the real appearances, occupations and area
// from the full seed. No reduced population runs the round or assigns jobs.
fn scene<const N: usize>(
    poses: [(&'static str, Transform); N],
) -> (App, cathedral_sim::World, [Entity; N]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let town = cathedral_sim::build_world(
        &seed,
        WorldConfig {
            area_map: AreaMap::from_json_str(include_str!("../../../../assets/world/areas.json"))
                .unwrap(),
            ..default()
        },
    );
    let cast = poses.map(|(id, pose)| {
        let actor = &town.characters[&cathedral_sim::ActorId::from_raw(id)];
        (ActorId(id.into()), pose, actor.appearance().clone())
    });
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .init_resource::<MovementInbox>()
        .init_resource::<CollisionWorld>()
        .init_resource::<ReflexState>()
        .add_message::<PresentSpeech>()
        .add_message::<PlaySoundEffect>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .add_systems(
            Startup,
            (
                body::setup_body_assets,
                move |mut commands: Commands, assets: Res<BodyAssets>| {
                    for (id, pose, look) in &cast {
                        let root = commands.spawn((ActorView, id.clone(), *pose)).id();
                        let rig = body::spawn_body(
                            &mut commands,
                            root,
                            &assets,
                            id,
                            look,
                            &body::crowd_fade(),
                        );
                        commands.entity(root).insert(rig);
                    }
                },
            )
                .chain(),
        )
        .add_systems(PostStartup, collect_awnings)
        .add_systems(
            PostUpdate,
            (body::track_reflex_signals, body::animate_body_pose)
                .chain()
                .after(TransformSystems::Propagate),
        );
    let world = app.world_mut();
    world.spawn((PlayerCamera, Transform::from_xyz(-13.125, 1.56, 253.4)));
    // A cloth proxy at Wick 01's real angle and extents. No solid beneath
    // it, so a failed sight line here can only be caused by the awning.
    let mesh = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::new(4.96, 0.55, 2.74));
    world.spawn((
        Name::new("Stall awning"),
        Mesh3d(mesh),
        Transform::from_xyz(-12.93, 2.42, 259.36)
            .with_rotation(Quat::from_rotation_y(-2.27_f32.to_radians())),
    ));
    app.update();
    let world = app.world_mut();
    let mut query = world.query_filtered::<(Entity, &ActorId), With<ActorView>>();
    let roots = poses.map(|(name, _)| query.iter(world).find(|(_, id)| id.0 == name).unwrap().0);
    (app, town, roots)
}

fn stand(x: f32, z: f32, yaw: f32) -> Transform {
    Transform::from_xyz(x, 0.91, z).with_rotation(Quat::from_rotation_y(yaw.to_radians()))
}

fn observers(app: &mut App, town: &cathedral_sim::World, dir: Dir3) -> Vec<Observer> {
    let mut state = SystemState::<Market>::new(app.world_mut());
    state.get(app.world()).unwrap().observers(town, dir, 0.)
}

fn face(world: &World, root: Entity) -> Vec3 {
    let rig = world.get::<BodyRig>(root).unwrap();
    let joint = |entity| world.get::<Transform>(entity).unwrap().rotation;
    joint(root) * joint(rig.head) * Vec3::NEG_Z
}

#[test]
fn one_observer_then_a_chandler_then_the_square_and_back_to_work() {
    let poses = [
        ("p009e", stand(-13.125, 249.875, 90.)),
        ("p002t", stand(-12.225, 249.875, 70.)),
        ("dewvl", stand(-11.325, 249.495, 60.)),
        ("p005r", stand(-10.425, 249.495, 140.)),
    ];
    let (mut app, town, roots) = scene(poses);
    let time = WorldClock::new(3600., Office::Dayspring, 2, 0.05).cycle_scale(0.);
    let mut wave = Glances::default();
    assert!(
        wave.observe(&clock(time, 0.), Some(&sky(0.06)), false, 0.)
            .is_none()
    );
    let dir = wave
        .observe(&clock(time, 0.5), Some(&sky(0.18)), false, 0.)
        .unwrap();
    let mut people = observers(&mut app, &town, dir);
    assert_eq!(people.len(), 4);
    for observer in &people {
        assert_eq!(observer.chandler, roots[1..3].contains(&observer.entity));
    }
    people.reverse();
    wave.start(people, 0.);
    let windows = roots.map(|e| (wave.looks[&e].start, wave.looks[&e].end));
    assert!(windows[0].0 <= 0.25);
    assert!((0.9..=1.25).contains(&windows[1].0));
    assert!(windows[2].0.min(windows[3].0) >= 1.65);
    assert_ne!(windows[2], windows[3]);
    assert!(
        windows
            .iter()
            .all(|&(s, e)| (0.0..=15.0).contains(&s) && (2.0..=4.0).contains(&(e - s)))
    );
    app.world_mut().resource_mut::<ReflexState>().sky = wave;
    let mut peak = 0;
    for _ in 0..170 {
        let now = app.world().resource::<Time>().elapsed_secs_f64() + 0.05;
        // A veer after the crossing must not steer the late observers away.
        let mut veered = sky(0.9);
        veered.wind = -veered.wind;
        let mut reflex = app.world_mut().resource_mut::<ReflexState>();
        assert!(
            reflex
                .sky
                .observe(&clock(time, now + 0.5), Some(&veered), false, now)
                .is_none()
        );
        app.update();
        let world = app.world();
        let mut up = 0;
        for (i, &root) in roots.iter().enumerate() {
            let (start, end) = windows[i];
            let state = world.get::<BodyPoseState>(root).unwrap();
            let rig = world.get::<BodyRig>(root).unwrap();
            let transform = |e| *world.get::<Transform>(e).unwrap();
            let mut idle = body::PoseDeltas::default();
            body::apply_idle(&mut idle, 1., state.last_eval, state.seed, state.carriage);
            state.footing.lay(&mut idle, &state.rest);
            assert_eq!(transform(root), poses[i].1);
            assert_eq!(
                transform(rig.torso).rotation,
                state.rest.torso.rotation * idle.torso.rotation
            );
            let ease = state.resting_pose();
            assert_eq!(
                transform(rig.left_upper_arm),
                ease.left_upper_arm.over(&state.rest.left_upper_arm)
            );
            assert_eq!(
                transform(rig.right_thigh),
                idle.right_thigh.over(&state.rest.right_thigh)
            );
            if now < start || now > end + 0.3 {
                assert!(state.gaze_blend < 0.001);
                assert_eq!(
                    transform(rig.head).rotation,
                    state.rest.head.rotation * idle.head.rotation
                );
            }
            if now > start + 0.6 && now < end {
                assert!(face(world, root).dot(*dir) > 0.999, "{i} at {now}");
            }
            up += usize::from(face(world, root).y > 0.35);
        }
        peak = peak.max(up);
    }
    assert!(peak >= 3, "the wave never overlapped");
    assert!(app.world().resource::<ReflexState>().sky.looks.is_empty());
}

#[test]
fn the_actor_needs_a_free_stance_and_a_real_view_past_the_stalls() {
    let (
        mut app,
        town,
        [
            open,
            cloth,
            wall,
            back,
            outside,
            walking,
            dancing,
            bowing,
            far,
        ],
    ) = scene([
        ("davqn", stand(-16., 262.2, 0.)),
        ("dv8ll", stand(-12.93, 262.2, 0.)),
        ("dewvl", stand(-20., 262.2, 0.)),
        ("p002t", stand(-22., 262.2, 180.)),
        ("p009e", stand(10., 254., 0.)),
        ("p0029", stand(-23., 262., 0.)),
        ("e2rhs", stand(-25., 262., 0.)),
        ("dpcrk", stand(-27., 262., 0.)),
        ("p005r", stand(-43., 225., 0.)),
    ]);
    let world = app.world_mut();
    world
        .resource_mut::<CollisionWorld>()
        .add_box(Vec3::new(-21., 0., 256.), Vec3::new(-19., 8., 257.));
    world
        .entity_mut(dancing)
        .get_mut::<BodyPoseState>()
        .unwrap()
        .set_dance(true);
    world
        .entity_mut(bowing)
        .get_mut::<BodyPoseState>()
        .unwrap()
        .start_gesture(body::OneShotGesture::Bow, None, 0.);
    world.resource_mut::<MovementInbox>().0.insert(
        ActorId("p0029".into()),
        MotionSample {
            speed: 1.4,
            ..default()
        },
    );
    app.update();
    let dir = Dir3::new(Vec3::new(0., 25_f32.to_radians().tan(), -1.)).unwrap();
    let candidates = observers(&mut app, &town, dir);
    assert_eq!(
        candidates.iter().map(|o| o.entity).collect::<Vec<_>>(),
        [open]
    );
    for e in [cloth, wall, back, outside, walking, dancing, bowing] {
        assert_eq!(
            app.world().get::<BodyPoseState>(e).unwrap().tier,
            PoseTier::A
        );
    }
    assert_ne!(
        app.world().get::<BodyPoseState>(far).unwrap().tier,
        PoseTier::A
    );
}

#[test]
fn speech_offers_and_sounds_interrupt_a_live_glance_even_behind_the_listener() {
    let (mut app, _, roots) = scene([
        ("p009e", stand(-36., 248., 0.)),
        ("dewvl", stand(-36., 250., 0.)),
        ("p0029", stand(-6., 248., 0.)),
        ("dpcrk", stand(-4., 248., 0.)),
        ("p002t", stand(-4., 240., 0.)),
    ]);
    let [speaker, listener, seller, hearing, behind] = roots;
    for root in roots {
        let eye = app.world().get::<Transform>(root).unwrap().translation;
        app.world_mut()
            .resource_mut::<ReflexState>()
            .sky
            .looks
            .insert(
                root,
                Glance {
                    at: eye + Vec3::new(0., 10., -20.),
                    start: 0.,
                    end: 4.,
                },
            );
    }
    for _ in 0..12 {
        app.update();
    }
    assert!(roots.iter().all(|&e| face(app.world(), e).y > 0.4));
    let world = app.world_mut();
    world.write_message(PresentSpeech {
        event_seq: 1,
        event_id: "speech-1".into(),
        speaker_id: ActorId("p009e".into()),
        speaker_label: "Noll".into(),
        target_id: None,
        text: "Good morning.".into(),
        speaker_position: Vec3::new(-36., 0.91, 248.),
        recipient_count: 1,
        expect_audio: false,
    });
    world
        .entity_mut(seller)
        .get_mut::<BodyPoseState>()
        .unwrap()
        .pulse_offer(Vec3::new(-9., 1.2, 245.), 0.6);
    world.write_message(PlaySoundEffect {
        sound_id: "coin_clink".into(),
        position: Vec3::new(-2., 1.51, 244.),
        audible_distance: 9.,
    });
    for _ in 0..10 {
        app.update();
    }
    let world = app.world();
    let talking = world.get::<BodyPoseState>(speaker).unwrap();
    assert!(talking.talk_blend > 0.99 && talking.gaze_blend < 0.001);
    assert!(face(world, listener).dot(Vec3::NEG_Z) > 0.999);
    assert!(face(world, seller).x < -0.6, "offer before sound");
    assert!(face(world, hearing).x > 0.4);
    assert!(world.get::<BodyPoseState>(behind).unwrap().gaze_blend < 0.001);
    assert!(world.resource::<ReflexState>().sky.looks.is_empty());
}
