use super::*;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::time::Duration;

#[test]
fn the_wood_rings_briefly_the_reed_rises_and_the_laugh_has_three_breaths() {
    fn decode(bytes: Vec<u8>) -> Vec<f32> {
        let clip = AudioSource {
            bytes: bytes.into(),
        };
        let decoder = clip.decoder();
        assert_eq!(decoder.channels().get(), 1);
        assert_eq!(decoder.sample_rate().get(), RATE);
        let samples: Vec<_> = decoder.collect();
        assert!(samples.iter().all(|s| s.abs() < 0.98));
        samples
    }
    fn section(samples: &[f32], start: usize, end: usize) -> &[f32] {
        &samples[start * RATE as usize / 1000..end * RATE as usize / 1000]
    }
    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt()
    }
    let wood = decode(clack());
    let attack = section(&wood, 0, 40);
    let response = |hz: f32| {
        attack
            .iter()
            .enumerate()
            .fold(Vec2::ZERO, |sum, (i, &v)| {
                sum + v * Vec2::from_angle(std::f32::consts::TAU * hz * i as f32 / RATE as f32)
            })
            .length()
            * 2.
            / attack.len() as f32
    };
    assert!(response(591.) > 0.11 && response(1380.) > 0.065);
    assert!(rms(section(&wood, 0, 5)) > 0.15);
    assert!(rms(section(&wood, 135, 180)) < 0.003);
    let reed = decode(squeak());
    let cycles = |start| {
        section(&reed, start, start + 50)
            .windows(2)
            .filter(|p| p[0] < 0. && p[1] >= 0.)
            .count()
    };
    assert!(cycles(143) > cycles(10) + 10 && cycles(143) > cycles(279) + 10);
    let voice = decode(laugh());
    for (a, b) in [(25, 180), (260, 400), (500, 725)] {
        assert!(rms(section(&voice, a, b)) > 0.03);
    }
    for (a, b) in [(210, 240), (430, 460), (790, 805)] {
        assert!(rms(section(&voice, a, b)) < 0.008);
    }
}

// Install the actual playback systems but no output device.
fn street(offset: f32) -> (App, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<Show>()
        .init_resource::<AudioActivity>()
        .insert_resource(PersistedConfig(default()))
        .insert_resource(WorldClockState {
            present: true,
            office: Office::HighWick,
            day: 2,
            weekday: Weekday::Highmarket,
            fraction: 0.5,
            ..default()
        })
        .add_message::<WorldLoaded>()
        .add_systems(Startup, prepare)
        .add_systems(
            Update,
            (conduct, play, update_playing_one_shots).chain_ignore_deferred(),
        );
    let listener = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            Transform::from_xyz(VOICE.x + offset, 0.91, VOICE.z),
        ))
        .id();
    app.update();
    (app, listener)
}

fn tick(app: &mut App, dt: f64) -> Option<Entity> {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f64(dt));
    app.update();
    let world = app.world_mut();
    let mut query = world.query_filtered::<Entity, With<BoothSound>>();
    let mut sounds = query.iter(world);
    let first = sounds.next();
    assert!(sounds.next().is_none(), "two takes started on one beat");
    first
}

#[test]
fn the_six_cues_use_the_stage_only_and_never_catch_up_after_a_miss() {
    let (mut app, listener) = street(3.);
    let mut notes = Vec::new();
    for _ in 0..83 {
        if let Some(entity) = tick(&mut app, 0.1) {
            let w = app.world();
            let cue = w.resource::<Show>().cue().unwrap();
            let takes = w.resource::<Takes>();
            let (clip, speed) = match cue {
                Cue::Clack(Hand::Boatman) => (&takes.wood, 0.94),
                Cue::Clack(Hand::Butcher) => (&takes.wood, 1.08),
                Cue::Squeak => (&takes.reed, 1.),
                Cue::Laugh => (&takes.laugh, 1.),
            };
            assert_eq!(&w.get::<AudioPlayer>(entity).unwrap().0, clip);
            assert_eq!(w.get::<Transform>(entity).unwrap().translation, VOICE);
            let settings = w.get::<PlaybackSettings>(entity).unwrap();
            assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
            assert_eq!(settings.spatial_scale.unwrap().0, spatial_scale(16.).0);
            assert_eq!(settings.speed, speed);
            notes.push(
                w.get::<PlayingSoundscapeOneShot>(entity)
                    .unwrap()
                    .spawned_at,
            );
            app.world_mut().despawn(entity);
        } else {
            assert_eq!(app.world().resource::<Show>().cue(), None);
        }
    }
    assert_eq!(notes.len(), 6);
    for (at, expected) in notes.into_iter().zip([0.55, 1.4, 3.2, 4.6, 5.55, 6.15]) {
        assert!((at - expected).abs() <= 0.101, "{at} != {expected}");
    }
    app.world_mut()
        .get_mut::<Transform>(listener)
        .unwrap()
        .translation
        .x = VOICE.x + 16.;
    for _ in 0..17 {
        assert!(tick(&mut app, 0.1).is_none());
    }
    app.world_mut()
        .get_mut::<Transform>(listener)
        .unwrap()
        .translation
        .x = VOICE.x + 3.;
    assert!(tick(&mut app, 0.1).is_none());
    app.world_mut()
        .resource_mut::<PersistedConfig>()
        .0
        .smart_actors
        .sounds
        .enabled = false;
    for _ in 0..56 {
        assert!(tick(&mut app, 0.1).is_none());
    }
}

fn laughter(offset: f32) -> (App, Entity, Entity) {
    let (mut app, listener) = street(offset);
    for _ in 0..64 {
        if let Some(entity) = tick(&mut app, 0.1) {
            if app.world().resource::<Show>().cue() == Some(Cue::Laugh) {
                return (app, entity, listener);
            }
            app.world_mut().despawn(entity);
        }
    }
    panic!("no laugh at the end of the exchange");
}

#[test]
fn packing_up_or_loading_stops_only_this_booth() {
    for loaded in [false, true] {
        let (mut app, laughing, _) = laughter(2.);
        let other = app
            .world_mut()
            .spawn(PlayingSoundscapeOneShot {
                spawned_at: 6.1,
                base_gain: 0.7,
                current_gain: 0.7,
                busy_gain: 0.32,
            })
            .id();
        if loaded {
            app.world_mut().write_message(WorldLoaded);
        } else {
            app.world_mut().resource_mut::<WorldClockState>().office = Office::Lamplight;
        }
        assert_eq!(tick(&mut app, 0.01), None);
        assert!(app.world().get_entity(laughing).is_err());
        assert_eq!(
            app.world()
                .get::<PlayingSoundscapeOneShot>(other)
                .unwrap()
                .current_gain,
            0.7
        );
    }
}

// Bevy's own spatial sink, attached only to an in-memory stereo mixer.
// Each block reads 50 ms, including the tail after the actor passes.
fn mix(offset: f32, speech: bool, interrupt: bool) -> Vec<Vec2> {
    let (mut app, id, listener) = laughter(offset);
    let w = app.world();
    let head =
        w.get::<Transform>(listener).unwrap().translation + Vec3::Y * crate::controller::EYE_OFFSET;
    let source = w.get::<Transform>(id).unwrap().translation;
    let settings = w.get::<PlaybackSettings>(id).unwrap();
    let scale = settings.spatial_scale.unwrap().0;
    let ears = SpatialListener::new(0.18);
    let (mixer, mut out) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let player = rodio::SpatialPlayer::connect_new(
        &mixer,
        (source * scale).to_array(),
        ((head + ears.left_ear_offset) * scale).to_array(),
        ((head + ears.right_ear_offset) * scale).to_array(),
    );
    let clip = w
        .resource::<Assets<AudioSource>>()
        .get(&w.get::<AudioPlayer>(id).unwrap().0)
        .unwrap();
    player.append(clip.decoder());
    let mut sink = SpatialAudioSink::new(player);
    sink.set_volume(settings.volume);
    app.world_mut().entity_mut(id).insert(sink);
    let mut levels = Vec::new();
    for i in 0..16 {
        if i == 4 && interrupt {
            app.world_mut().spawn((
                ActorId("ar5tl".into()),
                ActorView,
                Transform::from_xyz(-17., 0.91, VOICE.z),
            ));
        }
        app.world_mut().resource_mut::<AudioActivity>().busy = speech && (2..8).contains(&i);
        let still_playing = tick(&mut app, 0.05).is_some();
        assert_eq!(still_playing, !interrupt || i < 4);
        let mut power = Vec2::ZERO;
        for _ in 0..2205 {
            let pair = Vec2::new(
                out.next().unwrap_or_default(),
                out.next().unwrap_or_default(),
            );
            power += pair * pair;
        }
        levels.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 2205.0_f32.sqrt());
    }
    levels
}

#[test]
fn stereo_falls_off_ducks_under_speech_then_recovers_but_a_coat_cuts_it_dead() {
    let normal = mix(1.5, false, false);
    let distant = mix(12., false, false);
    let speech = mix(1.5, true, false);
    let caught = mix(1.5, false, true);
    assert!(normal[1].length() > 0.02);
    assert!(normal[1].max_element() > normal[1].min_element() * 1.5);
    assert!(distant[1].length() > 0.0001 && distant[1].length() < normal[1].length() * 0.06);
    let ratio = |i: usize| speech[i].length() / normal[i].length();
    assert!((0.99..1.01).contains(&ratio(1)));
    assert!((0.27..0.45).contains(&ratio(7)));
    assert!(ratio(13) > ratio(7) + 0.12 && ratio(13) < 0.8);
    assert_eq!(caught[..4], normal[..4]);
    assert!(caught[5..].iter().all(|v| *v == Vec2::ZERO));
}
