//! No AudioPlugin or output device. Feed the actual one-shot to a memory
//! mixer and let the usual speech duck drive the sink between sample blocks.

use super::*;
use crate::scene::nave::{
    follow_clock,
    tests::{SNUFFING, clock, projection},
};
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::time::Duration;

fn nave(ear: Vec3) -> (App, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<NaveRite>()
        .add_message::<WorldLoaded>()
        .add_systems(
            Update,
            (follow_clock, play, update_playing_one_shots).chain_ignore_deferred(),
        );
    let player = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            Transform::from_translation(ear),
        ))
        .id();
    (app, player)
}

fn tick(app: &mut App, seconds: f64) -> Option<Entity> {
    let now = SNUFFING + seconds;
    app.insert_resource(projection(clock(), now));
    app.world_mut()
        .resource_mut::<Time>()
        .advance_to(Duration::from_secs_f64(now));
    app.update();
    let world = app.world_mut();
    let mut shots = world.query_filtered::<Entity, With<Snuffer>>();
    let mut shots = shots.iter(world);
    let first = shots.next();
    assert!(shots.next().is_none(), "multiple contacts");
    first
}

fn source(world: &World, id: Entity) -> &AudioSource {
    let clip = &world.get::<AudioPlayer>(id).unwrap().0;
    world.resource::<Assets<AudioSource>>().get(clip).unwrap()
}

#[test]
fn seven_spatial_contacts_move_from_the_doors_to_the_choir_and_only_at_snuffing() {
    let (mut app, _) = nave(Vec3::new(0., 0.91, 8.));
    let positions = [
        (0., 17.5, 56.),
        (0., 17.5, 32.),
        (0., 17.5, 8.),
        (0., 17.5, -52.),
        (0., 17.5, -72.),
        (39., 7., -50.),
        (0., 18., -70.),
    ];
    for (i, (x, y, z)) in positions.into_iter().enumerate() {
        let t = i as f64 * 3.0;
        assert!(tick(&mut app, t - 0.01).is_none());
        let id = tick(&mut app, t).unwrap();
        let world = app.world();
        assert_eq!(
            world.get::<Transform>(id).unwrap().translation,
            Vec3::new(x, y, z)
        );
        let settings = world.get::<PlaybackSettings>(id).unwrap();
        assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
        assert!(!settings.paused && !settings.muted);
        assert_eq!((settings.speed, settings.volume.to_linear()), (1., 0.56));
        assert_eq!(
            world
                .get::<PlayingSoundscapeOneShot>(id)
                .unwrap()
                .spawned_at,
            SNUFFING + t
        );
        assert_eq!(source(world, id).bytes.as_ref(), bronze_wav());
        app.world_mut().despawn(id);
        assert!(tick(&mut app, t).is_none(), "held clock");
    }
    for t in [
        450., 750., 1199.99, 1200., 1203., 1206., 1209., 1212., 1215., 1218.,
    ] {
        assert!(tick(&mut app, t).is_none());
    }
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 1);
}

#[test]
fn outside_entry_load_and_skipped_strokes_never_replay_bronze() {
    let (mut app, listener) = nave(Vec3::new(0., 0.91, 82.));
    assert!(tick(&mut app, -0.1).is_none());
    assert!(tick(&mut app, 0.1).is_none());
    app.world_mut()
        .get_mut::<Transform>(listener)
        .unwrap()
        .translation
        .z = 78.;
    assert!(tick(&mut app, 0.2).is_none());
    assert!(app.world().resource::<Assets<AudioSource>>().is_empty());
    let old = tick(&mut app, 3.1).unwrap();
    app.world_mut().write_message(WorldLoaded);
    assert!(tick(&mut app, 6.).is_none());
    assert!(app.world().get::<AudioPlayer>(old).is_none());
    assert!(tick(&mut app, 15.).is_none());
    assert!(tick(&mut app, 18.).is_some());
}

#[test]
fn decoded_bronze_has_a_short_attack_two_inharmonic_overtones_and_a_quiet_tail() {
    let (mut app, _) = nave(Vec3::new(0., 0.91, 56.));
    assert!(tick(&mut app, -0.1).is_none());
    let id = tick(&mut app, 0.).unwrap();
    let decoder = source(app.world(), id).decoder();
    assert_eq!(
        (decoder.channels().get(), decoder.sample_rate().get()),
        (1, RATE)
    );
    let pcm: Vec<_> = decoder.collect();
    assert_eq!(pcm.len(), RATE as usize * 6 / 5);
    assert!(pcm.iter().all(|s| s.abs() < 0.99));
    let window = |a: usize, b: usize| &pcm[a * RATE as usize / 1000..b * RATE as usize / 1000];
    let rms = |v: &[f32]| (v.iter().map(|s| s * s).sum::<f32>() / v.len() as f32).sqrt();
    assert_eq!(rms(window(0, 90)), 0.0);
    let attack = window(90, 130);
    let amplitude = |hz: f32| {
        let step = std::f32::consts::TAU * hz / RATE as f32;
        let sum: Vec2 = attack
            .iter()
            .enumerate()
            .map(|(i, s)| Vec2::from_angle(i as f32 * step) * *s)
            .sum();
        2.0 * sum.length() / attack.len() as f32
    };
    assert!(amplitude(473.) > 0.25 && amplitude(1257.) > 0.13 && amplitude(2611.) > 0.05);
    assert!(rms(attack) > 0.20);
    assert!(rms(window(400, 450)) > 0.01);
    assert!(rms(window(900, 950)) < 0.01);
    assert_eq!(rms(window(1190, 1200)), 0.0);
}

fn stereo(at: Vec3, speech: std::ops::Range<usize>) -> Vec<Vec2> {
    let (mut app, _) = nave(at);
    assert!(tick(&mut app, -0.1).is_none());
    app.world_mut().resource_mut::<AudioActivity>().busy = speech.contains(&0);
    let id = tick(&mut app, 0.).unwrap();
    let world = app.world();
    let settings = world.get::<PlaybackSettings>(id).unwrap();
    let origin = world.get::<Transform>(id).unwrap().translation;
    let scale = settings.spatial_scale.unwrap().0;
    let head = at + Vec3::Y * crate::controller::EYE_OFFSET;
    let ears = SpatialListener::new(0.18);
    let (mixer, mut output) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let player = rodio::SpatialPlayer::connect_new(
        &mixer,
        (origin * scale).to_array(),
        ((head + ears.left_ear_offset) * scale).to_array(),
        ((head + ears.right_ear_offset) * scale).to_array(),
    );
    player.append(source(world, id).decoder());
    let mut sink = SpatialAudioSink::new(player);
    sink.set_speed(settings.speed);
    sink.set_volume(settings.volume);
    app.world_mut().entity_mut(id).insert(sink);
    let mut levels = Vec::new();
    for block in 0..27 {
        app.world_mut().resource_mut::<AudioActivity>().busy = speech.contains(&block);
        assert_eq!(tick(&mut app, block as f64 * 0.05), Some(id));
        let mut power = Vec2::ZERO;
        for _ in 0..2205 {
            let frame = Vec2::new(
                output.next().unwrap_or_default(),
                output.next().unwrap_or_default(),
            );
            assert!(frame.abs().max_element() < 0.6);
            power += frame * frame;
        }
        levels.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 2205.0_f32.sqrt());
    }
    assert!(app.world().get::<SpatialAudioSink>(id).unwrap().empty());
    levels
}

#[test]
fn on_the_nave_floor_the_tap_pans_falls_away_ducks_and_recovers_before_silence() {
    let right = Vec3::new(10., 0.91, 56.);
    let near = stereo(right, 0..0);
    let opposite = stereo(Vec3::new(-10., 0.91, 56.), 0..0);
    let far = stereo(Vec3::new(10., 0.91, -44.), 0..0);
    let busy = stereo(right, 0..27);
    let speech = stereo(right, 4..9);
    let level = near[2];
    assert!(level.length() > 0.08 && (level.x - level.y).abs() > 0.01);
    assert!(level.distance(opposite[2].yx()) < 0.001);
    assert!((0.05..0.07).contains(&(far[2].length() / level.length())));
    assert!((0.23..0.25).contains(&(busy[2].length() / level.length())));
    let ratio = |i: usize| speech[i].length() / near[i].length();
    assert!((0.99..1.01).contains(&ratio(2)));
    assert!((0.60..0.85).contains(&ratio(4)));
    assert!((0.25..0.36).contains(&ratio(8)));
    assert!((0.55..0.78).contains(&ratio(16)));
    assert!(near[25..].iter().all(|s| *s == Vec2::ZERO));
}
