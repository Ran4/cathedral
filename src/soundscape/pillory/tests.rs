use super::*;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::time::Duration;

#[test]
fn pillory_decoded_knock_has_a_wet_burst_and_separate_last_drop() {
    let source = AudioSource {
        bytes: splat().into(),
    };
    assert!(source.bytes.as_ref() == splat());
    let decoder = source.decoder();
    assert_eq!(decoder.channels().get(), 1);
    assert_eq!(decoder.sample_rate().get(), 22_050);
    let pcm: Vec<_> = decoder.collect();
    assert_eq!(pcm.len(), 11_025);
    assert!(pcm.iter().all(|s| s.abs() < 0.97));
    let window = |a: usize, b: usize| &pcm[a * 22_050 / 1000..b * 22_050 / 1000];
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    let knock = window(0, 40);
    let mode = |hz: f32| {
        knock
            .iter()
            .enumerate()
            .fold(Vec2::ZERO, |sum, (i, &v)| {
                sum + v * Vec2::from_angle(std::f32::consts::TAU * hz * i as f32 / 22_050.0)
            })
            .length()
            * 2.0
            / knock.len() as f32
    };
    assert!(mode(191.0) > 0.12 && mode(473.0) > 0.045);
    assert!(rms(knock) > 0.115);
    let spray = window(35, 100);
    let roughness: Vec<_> = spray.windows(2).map(|p| p[1] - p[0]).collect();
    assert!(rms(&roughness) > 0.035);
    assert!(rms(window(338, 360)) > 4.0 * rms(window(305, 330)));
    assert!(rms(window(470, 500)) < 0.0002);
}

fn scene(at: Vec3) -> (App, Entity) {
    // Use the real schedule and player components, with no AudioPlugin
    // and no route to a sound device.
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<WetStrike>()
        .init_resource::<AudioActivity>()
        .init_resource::<Assets<AudioSource>>()
        .insert_resource(Duty {
            day: Some(2),
            serving: true,
            sounds: true,
        })
        .add_message::<WorldLoaded>()
        .add_systems(
            Update,
            (strike, play, update_playing_one_shots).chain_ignore_deferred(),
        );
    let player = app
        .world_mut()
        .spawn((PlayerController::default(), Transform::from_translation(at)))
        .id();
    (app, player)
}

fn tick(app: &mut App, t: f64) -> Option<f64> {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_to(Duration::from_secs_f64(t));
    app.update();
    app.world().resource::<WetStrike>().0
}

#[test]
fn pillory_strike_waits_for_a_witness_resets_on_load_and_works_muted() {
    let at = impact_point();
    let (mut app, listener) = scene(at + Vec3::Y * 15.0);
    let mut players = app
        .world_mut()
        .query_filtered::<Entity, With<PlayingSoundscapeOneShot>>();
    assert_eq!(tick(&mut app, 0.0), None);
    assert_eq!(tick(&mut app, 75.0), None);
    app.world_mut()
        .get_mut::<Transform>(listener)
        .unwrap()
        .translation = at + Vec3::X * 3.0;
    assert_eq!(tick(&mut app, 76.0), None);
    assert_eq!(tick(&mut app, 78.999), None);
    assert_eq!(tick(&mut app, 79.0), Some(79.0));
    let first = players.single(app.world()).unwrap();
    let clip = app.world().get::<AudioPlayer>(first).unwrap().0.id();
    app.world_mut().despawn(first);
    assert_eq!(tick(&mut app, 81.0), Some(79.0));
    assert_eq!(tick(&mut app, 109.9), None);
    assert!(players.iter(app.world()).next().is_none());
    assert_eq!(tick(&mut app, 136.0), Some(136.0));
    let second = players.single(app.world()).unwrap();
    assert_eq!(app.world().get::<AudioPlayer>(second).unwrap().0.id(), clip);
    app.world_mut().despawn(second);
    app.world_mut().write_message(WorldLoaded);
    app.world_mut().resource_mut::<Duty>().sounds = false;
    assert_eq!(tick(&mut app, 137.0), None);
    assert_eq!(tick(&mut app, 140.0), Some(140.0));
    assert!(players.iter(app.world()).next().is_none());
    app.insert_resource(Duty::default());
    assert_eq!(tick(&mut app, 140.1), None);
    assert_eq!(tick(&mut app, 220.0), None);
}

// Run Bevy's spawned source, scale and ducking through Rodio in memory.
// Each output vector is 50 ms of stereo RMS at 44.1 kHz.
fn mix(offset: f32, speech: std::ops::Range<usize>) -> Vec<Vec2> {
    let listener = impact_point() + Vec3::X * offset;
    let (mut app, _) = scene(listener);
    assert_eq!(tick(&mut app, 0.0), None);
    let (mixer, mut out) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let ears = SpatialListener::new(0.18);
    let mut levels = Vec::new();
    for block in 0..12 {
        app.world_mut().resource_mut::<AudioActivity>().busy = speech.contains(&block);
        assert_eq!(tick(&mut app, FIRST_S + block as f64 * 0.05), Some(FIRST_S));
        let id = app
            .world_mut()
            .query_filtered::<Entity, With<PlayingSoundscapeOneShot>>()
            .single(app.world())
            .unwrap();
        if block == 0 {
            let world = app.world();
            let at = world.get::<Transform>(id).unwrap().translation;
            assert_eq!(at, impact_point());
            assert_eq!(
                world
                    .get::<PlayingSoundscapeOneShot>(id)
                    .unwrap()
                    .spawned_at,
                FIRST_S
            );
            let source = &world.get::<AudioPlayer>(id).unwrap().0;
            let clip = world.resource::<Assets<AudioSource>>().get(source).unwrap();
            assert!(clip.bytes.as_ref() == splat());
            let settings = world.get::<PlaybackSettings>(id).unwrap();
            assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
            let scale = settings.spatial_scale.unwrap().0;
            assert_eq!(scale, spatial_scale(REACH_M).0);
            let player = rodio::SpatialPlayer::connect_new(
                &mixer,
                (at * scale).to_array(),
                ((listener + ears.left_ear_offset) * scale).to_array(),
                ((listener + ears.right_ear_offset) * scale).to_array(),
            );
            player.append(clip.decoder());
            let mut sink = SpatialAudioSink::new(player);
            sink.set_speed(settings.speed);
            sink.set_volume(settings.volume);
            app.world_mut().entity_mut(id).insert(sink);
        }
        let mut power = Vec2::ZERO;
        for _ in 0..2205 {
            let frame = Vec2::new(out.next().unwrap(), out.next().unwrap());
            assert!(frame.abs().max_element() < 0.94);
            power += frame * frame;
        }
        levels.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 2205.0_f32.sqrt());
    }
    levels
}

#[test]
fn pillory_spatial_mix_locates_the_plank_and_ducks_under_speech() {
    let normal = mix(1.5, 0..0);
    let opposite = mix(-1.5, 0..0);
    let across = mix(12.0, 0..0);
    let busy = mix(1.5, 0..12);
    let interrupted = mix(1.5, 1..5);
    assert!(normal[0].length() > 0.06 && normal[11].length() < 1e-6);
    assert!((normal[0].x - normal[0].y).abs() > 0.025);
    assert!(normal[0].distance(opposite[0].yx()) < 0.001);
    assert!(across[0].length() < normal[0].length() * 0.12);
    assert!((busy[0].length() / normal[0].length() - 0.32).abs() < 0.005);
    let ratio = |block: usize| interrupted[block].length() / normal[block].length();
    assert!((0.99..1.01).contains(&ratio(0)));
    assert!((0.65..0.90).contains(&ratio(1)));
    assert!((0.34..0.55).contains(&ratio(4)));
    assert!(ratio(6) > ratio(4) && ratio(6) < 0.68);
}
