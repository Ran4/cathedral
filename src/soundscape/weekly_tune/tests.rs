use super::*;
use crate::smart_actors::model::{
    ActorControl, ActorSnapshot, MotionSample, WorldSnapshot, vec3_from_sim,
};
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::time::Duration;

const GREEN: Vec3 = Vec3::new(-213.375, 0.91, -255.625);

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

// Project a small piece of the actual decoded signal onto a sinusoid.
fn amplitude(samples: &[f32], hz: f32) -> f32 {
    let step = Vec2::from_angle(std::f32::consts::TAU * hz / voice::RATE as f32);
    let mut phase = Vec2::X;
    let mut sum = Vec2::ZERO;
    for &sample in samples {
        sum += phase * sample;
        phase = step.rotate(phase);
    }
    2.0 * sum.length() / samples.len() as f32
}

#[test]
fn six_decoded_hums_carry_the_notes_breath_and_two_voice_colours() {
    let count = |ms: u16| usize::from(ms) * voice::RATE as usize / 1000;
    for (melody, notes) in TUNES.iter().enumerate() {
        for (voice, root) in [(Voice::Low, 123.47), (Voice::High, 246.94)] {
            let source = AudioSource {
                bytes: voice::render(melody, voice).into(),
            };
            assert!(source.bytes.as_ref() == voice::render(melody, voice));
            let decoder = source.decoder();
            assert_eq!(decoder.channels().get(), 1);
            assert_eq!(decoder.sample_rate().get(), voice::RATE);
            let pcm: Vec<_> = decoder.collect();
            assert!((count(2500)..count(3000)).contains(&pcm.len()));
            assert!(pcm.iter().all(|s| s.abs() < 0.9));
            assert!((0.15..0.32).contains(&rms(&pcm)));
            let mut start = 0;
            for (note, &(steps, ms)) in notes.iter().enumerate() {
                if note == 3 {
                    let end = start + count(voice::BREATH_MS);
                    assert_eq!(rms(&pcm[start..end]), 0.0);
                    start = end;
                }
                let end = start + count(ms);
                let centre = (start + end) / 2;
                let held = &pcm[centre - count(60)..centre + count(60)];
                let hz = root * 2.0_f32.powf(f32::from(steps) / 12.0);
                let fundamental = amplitude(held, hz);
                assert!(
                    fundamental > 0.15,
                    "melody {melody}, note {note}, {hz} Hz: {fundamental}"
                );
                for neighbour in [hz / 1.05946, hz * 1.05946] {
                    assert!(amplitude(held, neighbour) < fundamental * 0.8);
                }
                if melody == 0 && note == 0 {
                    // A change of playback speed alone preserves this ratio.
                    let second = amplitude(held, 2.0 * hz) / fundamental;
                    match voice {
                        Voice::Low => assert!(second > 0.34, "{second}"),
                        Voice::High => assert!(second < 0.26, "{second}"),
                    }
                }
                if note % 3 == 0 {
                    assert_eq!(pcm[start], 0.0);
                    assert!(rms(&pcm[start..start + count(15)]) < 0.03);
                }
                if note % 3 == 2 {
                    assert_eq!(pcm[end - 1], 0.0);
                    assert!(rms(&pcm[end - count(30)..end]) < 0.03);
                }
                start = end;
            }
            assert_eq!(start, pcm.len());
        }
    }
}

fn clock(day: i64, office: Office) -> WorldClockState {
    WorldClockState {
        present: true,
        day,
        weekday: Weekday::of_day(day),
        office,
        fraction: office.start_fraction(),
        ..default()
    }
}

// Only the render-side body scan and mixer. No sim routes, AudioPlugin,
// output stream, window, session or save files.
fn scene(at: Vec3, listener: Vec3) -> (App, Entity, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<ScheduledSounds>()
        .init_resource::<NpcSoundState>()
        .init_resource::<MovementInbox>()
        .insert_resource(clock(0, Office::Dayspring))
        .add_systems(
            Update,
            (schedule_npc_body_sounds, update_playing_one_shots).chain_ignore_deferred(),
        );
    let player = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            Transform::from_translation(listener),
        ))
        .id();
    let singer = app
        .world_mut()
        .spawn((
            ActorId("p001v".into()),
            ActorView,
            GlobalTransform::from_translation(at),
        ))
        .id();
    (app, player, singer)
}

fn tick(app: &mut App, seconds: f64) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f64(seconds));
    app.update();
}

fn hum(app: &mut App) -> Option<Entity> {
    let mut query = app
        .world_mut()
        .query_filtered::<Entity, With<PlayingSoundscapeOneShot>>();
    let mut emitters = query.iter(app.world());
    let first = emitters.next();
    assert!(emitters.next().is_none(), "more than one singer");
    first
}

#[test]
fn seven_shipped_stops_share_a_tune_until_bellday_and_cinder_stays_quiet() {
    let nav = cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let point = |name| vec3_from_sim(nav.node_point(nav.place(name).unwrap().node));
    let stops = [
        "Maren's Green",
        "The Tallage",
        "The Wickmarket",
        "The Draper's Reach",
        "Coswald's Yard",
        "Ford Well",
        "The Bellstand",
    ]
    .map(point);
    for (at, weekday) in stops.into_iter().zip(Weekday::ALL) {
        assert_eq!(day_at(at.xz()), Some(weekday));
    }
    for name in ["Cinder Row", "Burnt Court", "The glaziers' guildhall"] {
        assert_eq!(day_at(point(name).xz()), None, "{name}");
    }
    assert_eq!(day_at(Vec2::new(-35.0, 215.0)), Some(Weekday::Highmarket));
    assert_eq!(day_at(Vec2::splat(500.0)), None);

    let (mut app, player, singer) = scene(GREEN, GREEN);
    let mut clips = Vec::new();
    for day in -1_i64..=21 {
        let at = stops[day.rem_euclid(7) as usize];
        app.insert_resource(clock(day, Office::HighWick));
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation = at + Vec3::X;
        app.world_mut()
            .entity_mut(singer)
            .insert(GlobalTransform::from_translation(at));
        tick(&mut app, 400.0);
        assert!(hum(&mut app).is_none());
        tick(&mut app, 6.25);
        let source = hum(&mut app).expect("today's singer");
        let origin = app.world().get::<Transform>(source).unwrap().translation;
        assert_eq!(origin.xz(), at.xz());
        let clip = &app.world().get::<AudioPlayer>(source).unwrap().0;
        if matches!(day, 0 | 7 | 14) {
            // Check the tune in the actual cached asset as well as its id.
            let audio = app
                .world()
                .resource::<Assets<AudioSource>>()
                .get(clip)
                .unwrap();
            let first = audio.decoder().skip(2205).take(2646).collect::<Vec<_>>();
            let hz = [123.47, 185.0, 138.59][(day / 7) as usize];
            assert!(amplitude(&first, hz).max(amplitude(&first, 2.0 * hz)) > 0.15);
        }
        clips.push(clip.id());
    }
    // The day before the epoch is the last day of the third tune.
    assert_eq!(clips[0], clips[21]);
    assert_eq!(clips[1], clips[22]);
    for week in clips[1..22].chunks_exact(7) {
        assert!(week.iter().all(|id| id == &week[0]));
    }
    assert_eq!(clips.iter().collect::<HashSet<_>>().len(), 3);
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 3);
}

#[test]
fn only_the_singers_ward_and_the_four_daylight_offices_can_start_a_hum() {
    for office in Office::ALL {
        let (mut app, ..) = scene(GREEN, GREEN + Vec3::X);
        app.insert_resource(clock(0, office));
        tick(&mut app, 0.0);
        tick(&mut app, 6.25);
        let hour = office.start_fraction() * 24.0;
        assert_eq!(
            hum(&mut app).is_some(),
            (7.0..21.0).contains(&hour),
            "{office:?}"
        );
    }

    // Opposite sides of the Cinder/Wick overlap, still within earshot.
    let cinder = Vec3::new(-91.0, 0.91, 219.5);
    let wick = cinder + 3.0 * Vec3::Z;
    for (at, ear, audible) in [
        (cinder, wick, false),
        (wick, cinder, true),
        (GREEN, GREEN, false),
    ] {
        let (mut app, ..) = scene(at, ear);
        app.insert_resource(clock(2, Office::HighWick));
        tick(&mut app, 0.0);
        tick(&mut app, 6.25);
        assert_eq!(hum(&mut app).is_some(), audible);
    }
}

#[test]
fn walking_leaving_earshot_or_changing_day_cancels_the_wait() {
    let (mut app, player, singer) = scene(GREEN, GREEN);
    app.insert_resource(WorldClockState::default());
    tick(&mut app, 0.0);
    tick(&mut app, 10.0);
    assert!(hum(&mut app).is_none());
    app.insert_resource(clock(0, Office::Waning));
    tick(&mut app, 0.25);
    let id = app.world().get::<ActorId>(singer).unwrap().clone();
    app.world_mut().resource_mut::<MovementInbox>().0.insert(
        id.clone(),
        MotionSample {
            speed: 0.35,
            ..default()
        },
    );
    tick(&mut app, 7.0);
    assert!(hum(&mut app).is_none());
    app.world_mut()
        .resource_mut::<MovementInbox>()
        .0
        .get_mut(&id)
        .unwrap()
        .speed = 0.0;
    tick(&mut app, 0.25);
    assert!(hum(&mut app).is_none());
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation = GREEN + 10.1 * Vec3::Y;
    tick(&mut app, 7.0);
    assert!(hum(&mut app).is_none());
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation = GREEN + 10.0 * Vec3::X;
    tick(&mut app, 0.25);
    assert!(hum(&mut app).is_none());
    app.insert_resource(clock(7, Office::Dayspring));
    tick(&mut app, 7.0);
    assert!(app.world().resource::<Assets<AudioSource>>().is_empty());
    tick(&mut app, 6.25);
    assert!(hum(&mut app).is_some());
}

#[test]
fn a_cough_holds_the_floor_then_two_neighbours_take_turns_on_long_cooldowns() {
    use cathedral_sim::{AppearanceSnapshot, Build, OutfitClass};
    let cloth = Vec3::new(100.125, 0.91, 214.125);
    let (mut app, player, _) = scene(cloth, cloth - Vec3::X);
    app.insert_resource(clock(3, Office::Dayspring));
    let other = cloth + Vec3::X;
    app.world_mut().spawn((
        ActorId("p000a".into()),
        ActorView,
        GlobalTransform::from_translation(other),
    ));
    let actor = |id: &str, at, control, appearance| ActorSnapshot {
        id: ActorId(id.into()),
        name_for_player: id.into(),
        position_m: Position::try_from_vec3(at).unwrap(),
        control,
        appearance,
        resident: None,
        facing_yaw: 0.0,
        active_gesture: None,
        holds: vec![],
        statuses: vec![],
        pockets: vec![],
    };
    let mut mirror = WorldMirror::default();
    mirror
        .replace_snapshot(WorldSnapshot {
            world_revision: 1,
            player_id: ActorId("player".into()),
            actors: vec![
                actor("player", cloth - Vec3::X, ActorControl::Player, default()),
                actor("p001v", cloth, ActorControl::Llm, default()),
                actor(
                    "p000a",
                    other,
                    ActorControl::Llm,
                    AppearanceSnapshot {
                        build: Build::Female,
                        outfit: OutfitClass::Merchant,
                        ..default()
                    },
                ),
            ],
            items: vec![],
            offers: vec![],
            road_carts: vec![],
            marks: vec![],
            doors: vec![],
        })
        .unwrap();
    app.insert_resource(mirror);
    tick(&mut app, 0.0);
    app.world_mut()
        .resource_mut::<NpcSoundState>()
        .actors
        .get_mut("p001v")
        .unwrap()
        .next_cough_at = 0.25;
    tick(&mut app, 0.25);
    assert_eq!(
        app.world().resource::<ScheduledSounds>().0[0].sound,
        SoundscapeSound::WorkshopCough
    );
    // Both are still near. Passing the second stall doesn't change who
    // started the wait or defeat the cough's 12-second hold.
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation = other + Vec3::X;
    tick(&mut app, 11.75);
    assert!(hum(&mut app).is_none());
    tick(&mut app, 0.25);
    let first = hum(&mut app).unwrap();
    let low = app.world().get::<AudioPlayer>(first).unwrap().0.id();
    assert_eq!(
        app.world()
            .get::<Transform>(first)
            .unwrap()
            .translation
            .xz(),
        cloth.xz()
    );
    let state = app.world().resource::<NpcSoundState>();
    assert_eq!(state.next_global_at, 24.25);
    assert!((252.25..342.25).contains(&state.actors["p001v"].next_hum_at));
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation = cloth - Vec3::X;

    // At 60×, the gaps still use elapsed seconds. The ordinary stalled-sink
    // cleanup removes old emitters in this device-free app.
    app.world_mut().resource_mut::<WorldClockState>().scale = 60.0;
    tick(&mut app, 89.75);
    assert!(hum(&mut app).is_none());
    tick(&mut app, 60.5);
    app.world_mut().resource_mut::<AudioActivity>().busy = true;
    tick(&mut app, 6.25);
    let second = hum(&mut app).unwrap();
    let high = app.world().get::<AudioPlayer>(second).unwrap().0.id();
    assert_ne!(low, high);
    assert_eq!(
        app.world()
            .get::<Transform>(second)
            .unwrap()
            .translation
            .xz(),
        other.xz()
    );
    let settings = app.world().get::<PlaybackSettings>(second).unwrap();
    assert!((0.01..0.06).contains(&settings.volume.to_linear()));

    tick(&mut app, 180.0);
    tick(&mut app, 12.25);
    let third = hum(&mut app).unwrap();
    assert_eq!(app.world().get::<AudioPlayer>(third).unwrap().0.id(), low);
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 2);
}

/// Reproduce Bevy's spatial sink hookup, replacing only the output device
/// with a stereo iterator. Read 50 ms blocks while the real one-shot system
/// changes the volume on that sink.
fn stereo_levels(offset: f32, conversation: bool) -> Vec<Vec2> {
    let ear = GREEN + Vec3::X * offset;
    let (mut app, ..) = scene(GREEN, ear);
    tick(&mut app, 0.0);
    tick(&mut app, 6.25);
    let entity = hum(&mut app).unwrap();
    let world = app.world();
    let handle = &world.get::<AudioPlayer>(entity).unwrap().0;
    let clip = world.resource::<Assets<AudioSource>>().get(handle).unwrap();
    let settings = world.get::<PlaybackSettings>(entity).unwrap();
    assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
    assert!(!settings.paused && !settings.muted);
    let scale = settings.spatial_scale.unwrap().0;
    let mouth = world.get::<Transform>(entity).unwrap().translation;
    assert!(mouth.distance(GREEN + 0.64 * Vec3::Y) < 0.001);
    let head = ear + crate::controller::EYE_OFFSET * Vec3::Y;
    let ears = SpatialListener::new(0.18);
    let (mixer, mut output) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let player = rodio::SpatialPlayer::connect_new(
        &mixer,
        (mouth * scale).to_array(),
        ((head + ears.left_ear_offset) * scale).to_array(),
        ((head + ears.right_ear_offset) * scale).to_array(),
    );
    player.append(clip.decoder());
    let mut sink = SpatialAudioSink::new(player);
    sink.set_speed(settings.speed);
    sink.set_volume(settings.volume);
    app.world_mut().entity_mut(entity).insert(sink);
    let mut levels = Vec::new();
    for block in 0..60 {
        app.world_mut().resource_mut::<AudioActivity>().busy =
            conversation && (6..22).contains(&block);
        tick(&mut app, 0.05);
        let mut power = Vec2::ZERO;
        for _ in 0..2205 {
            let frame = Vec2::new(output.next().unwrap(), output.next().unwrap());
            assert!(frame.abs().max_element() < 0.5);
            power += frame * frame;
        }
        levels.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 2205.0_f32.sqrt());
    }
    assert!(app.world().get::<SpatialAudioSink>(entity).unwrap().empty());
    levels
}

#[test]
fn offline_stereo_mix_pans_falls_with_distance_and_ducks_then_recovers() {
    let near = stereo_levels(1.0, false);
    let other_side = stereo_levels(-1.0, false);
    let far = stereo_levels(9.0, false);
    let busy = stereo_levels(1.0, true);
    assert!((0.05..0.2).contains(&near[4].length()));
    assert!((near[4].x - near[4].y).abs() > 0.02);
    assert!(near[4].distance(other_side[4].yx()) < 0.001);
    assert!((0.045..0.085).contains(&(far[4].length() / near[4].length())));
    let ratio = |block: usize| busy[block].length() / near[block].length();
    assert!((0.99..1.01).contains(&ratio(4)));
    assert!((0.5..0.9).contains(&ratio(6)), "attack {}", ratio(6));
    assert!((0.06..0.12).contains(&ratio(16)), "duck {}", ratio(16));
    assert!((0.1..0.3).contains(&ratio(22)), "release {}", ratio(22));
    assert!((0.55..0.85).contains(&ratio(32)));
    assert!((0.85..1.0).contains(&ratio(46)));
    assert_eq!(near[59], Vec2::ZERO);
}
