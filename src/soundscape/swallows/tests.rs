//! No AudioPlugin and no output device. Keep the production selectors,
//! transforms, playback settings, WAV decoder and spatial attenuation.

use super::*;
use crate::city::swallows::tests::Summer;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::time::Duration;

const CALL: SoundscapeSound = SoundscapeSound::SwallowsOverCourt;

fn scene(eye: Vec3) -> App {
    let mut sources = Assets::<AudioSource>::default();
    let mut handles: HashMap<_, _> = ALL_SOUNDS
        .into_iter()
        .map(|s| (s, Handle::default()))
        .collect();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(CALL.asset_path());
    handles.insert(
        CALL,
        sources.add(AudioSource {
            bytes: std::fs::read(path).unwrap().into(),
        }),
    );
    let mut app = App::new();
    app.insert_resource(sources)
        .insert_resource(SoundscapeAssets(handles))
        .init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<CartSoundState>()
        .init_resource::<WellSoundState>()
        .init_resource::<WorkSoundState>()
        .init_resource::<UrbanNatureState>()
        .add_systems(
            Update,
            (flyby, update_virtualized_loops, update_playing_one_shots).chain_ignore_deferred(),
        );
    app.world_mut()
        .spawn((PlayerCamera, GlobalTransform::from_translation(eye)));
    app.world_mut().spawn((
        PlayerController::default(),
        Transform::from_translation(eye - Vec3::Y * crate::controller::EYE_OFFSET),
    ));
    app
}

fn tick(app: &mut App, summer: &mut Summer, court: usize, hour: f64, seconds: f64) {
    let (clock, weather, swallows) = summer.at(2, hour, court);
    app.insert_resource(clock)
        .insert_resource(weather)
        .insert_resource(swallows);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f64(seconds));
    app.update();
}

fn playing(app: &mut App) -> Option<(Entity, Vec3, f32)> {
    let world = app.world_mut();
    let clip = world.resource::<SoundscapeAssets>().get(CALL);
    let mut loops = world.query::<(
        Entity,
        &AudioPlayer,
        &PlayingSoundscapeLoop,
        &PlaybackSettings,
        &Transform,
    )>();
    let mut calls = loops.iter(world).filter(|(_, source, ..)| source.0 == clip);
    let (id, _, mix, settings, origin) = calls.next()?;
    assert!(calls.next().is_none(), "more than one court decoder");
    let flock = world.resource::<Swallows>().0.as_ref().unwrap();
    assert_eq!(mix.key, 26 + flock.court as u64);
    assert_eq!(mix.speed, static_emitter_speed(super::calls(flock.court)));
    assert_eq!(origin.translation, flock.centre());
    assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Loop));
    assert_eq!(settings.spatial_scale.unwrap().0, spatial_scale(68.).0);
    Some((id, origin.translation, mix.current_gain))
}

// Use the very same second of the recording at both heights.
fn level(app: &App, source: Vec3, eye: Vec3) -> f32 {
    let handle = app.world().resource::<SoundscapeAssets>().get(CALL);
    let clip = app
        .world()
        .resource::<Assets<AudioSource>>()
        .get(&handle)
        .unwrap();
    let decoder = clip.decoder();
    assert_eq!(
        (decoder.channels().get(), decoder.sample_rate().get()),
        (2, 44_100)
    );
    let ears = SpatialListener::new(0.18);
    let scale = spatial_scale(CALL.descriptor().radius_m).0;
    let stereo = rodio::source::Spatial::new(
        decoder,
        (source * scale).to_array(),
        ((eye + ears.left_ear_offset) * scale).to_array(),
        ((eye + ears.right_ear_offset) * scale).to_array(),
    );
    (stereo.take(88_200).map(|s| s * s).sum::<f32>() / 88_200.).sqrt()
}

#[test]
fn each_existing_loop_descends_with_its_flock_ducks_and_fades_in_heavy_rain() {
    let mut summer = Summer::new();
    for (court, eye) in [
        Vec3::new(-125.4, 1.6, 166.4),
        Vec3::new(124.5, 1.6, 196.),
        Vec3::new(31.7, 1.6, -208.3),
    ]
    .into_iter()
    .enumerate()
    {
        let mut app = scene(eye);
        tick(&mut app, &mut summer, court, 9.5, 0.1);
        let (id, high, _) = playing(&mut app).unwrap();
        assert!(high.y > 19.);
        tick(&mut app, &mut summer, court, 10., 1.);
        let (same, low, gain) = playing(&mut app).unwrap();
        assert_eq!(id, same);
        assert!(low.distance(eye) < 1.);
        let (above, beside) = (level(&app, high, eye), level(&app, low, eye));
        assert!(
            above > 0.00001 && beside > 3. * above,
            "{court}: {above} → {beside}"
        );
        assert!((0.14..0.18).contains(&gain));
        for (busy, dt, range) in [(true, 0.3, 0.03..0.05), (false, 1.1, 0.15..0.18)] {
            app.world_mut().resource_mut::<AudioActivity>().busy = busy;
            tick(&mut app, &mut summer, court, 10.1, dt);
            let (live, _, gain) = playing(&mut app).unwrap();
            assert_eq!(live, id);
            assert!(range.contains(&gain), "{gain}");
        }
        // Rain still below the wildlife threshold keeps the *same*
        // voice down on the lane. A downpour then retires it.
        summer
            .sky
            .set_override(WeatherKind::Rain, Some(0.4), 2. + 10.2 / 24.);
        tick(&mut app, &mut summer, court, 10.3, 0.2);
        let (live, wet, _) = playing(&mut app).unwrap();
        assert_eq!(live, id);
        assert!(wet.y < 1.9);
        summer.sky.clear_override(2. + 10.4 / 24.);
        tick(&mut app, &mut summer, court, 11., 0.8);
        assert!(playing(&mut app).is_none());
        tick(&mut app, &mut summer, court, 14., 0.2);
        assert!(playing(&mut app).unwrap().1.y > 19.);
        tick(&mut app, &mut summer, court, 18.1, 0.8);
        assert!(playing(&mut app).is_none());
    }
}

#[test]
fn one_click_and_two_wing_pulses_follow_the_passing_bird_only() {
    let mut summer = Summer::new();
    let first = summer.at(2, 10., 0).2.0.unwrap().birds[0];
    let eye = first.at + first.rotation * Vec3::X * 1.25;
    let mut app = scene(eye);
    let mut passes = app.world_mut().query::<(
        &Pass,
        &AudioPlayer,
        &PlayingSoundscapeOneShot,
        &PlaybackSettings,
        &Transform,
    )>();
    tick(&mut app, &mut summer, 0, 9.5, 0.05);
    assert!(passes.iter(app.world()).next().is_none());
    app.world_mut().resource_mut::<AudioActivity>().busy = true;
    tick(&mut app, &mut summer, 0, 10., 0.05);
    let (pass, player, mix, settings, at) = passes.single(app.world()).unwrap();
    assert_eq!((pass.court, pass.bird, at.translation), (0, 0, first.at));
    assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
    assert_eq!(settings.spatial_scale.unwrap().0, spatial_scale(CARRY).0);
    assert_eq!(settings.volume.to_linear(), mix.current_gain);
    assert!((mix.current_gain - 0.44 * 0.18).abs() < 0.0001);
    let clip = app
        .world()
        .resource::<Assets<AudioSource>>()
        .get(&player.0)
        .unwrap();
    let pcm = clip.decoder();
    assert_eq!((pcm.channels().get(), pcm.sample_rate().get()), (1, RATE));
    let samples: Vec<_> = pcm.collect();
    assert_eq!(samples.len(), RATE as usize * 3 / 10);
    assert!(samples.iter().all(|s| s.abs() < 0.95));
    let rms = |a: f32, b: f32| {
        let slice = &samples[(a * RATE as f32) as usize..(b * RATE as f32) as usize];
        (slice.iter().map(|s| s * s).sum::<f32>() / slice.len() as f32).sqrt()
    };
    assert_eq!(rms(0., 0.003), 0.);
    assert!(rms(0.006, 0.014) > 0.15);
    let first_beat = rms(0.05, 0.13);
    let next_beat = rms(0.19, 0.26);
    assert!(first_beat > next_beat && next_beat > 0.04);
    assert_eq!(rms(0.295, 0.299), 0.);

    // Let the first drops arrive mid-pass. Both sources must keep
    // moving, with just the one snap on this approach.
    summer
        .sky
        .set_override(WeatherKind::Rain, Some(0.4), 2. + 10. / 24.);
    tick(&mut app, &mut summer, 0, 10. + 0.08 / 150., 0.08);
    let (pass, _, _, _, at) = passes.single(app.world()).unwrap();
    let bird = app.world().resource::<Swallows>().0.as_ref().unwrap().birds[pass.bird];
    assert_eq!(at.translation, bird.at);
    assert!(at.translation.distance(first.at) > 0.1);
    assert!(playing(&mut app).unwrap().1.y < 1.9);
    summer.sky.clear_override(2. + 10.5 / 24.);
    tick(&mut app, &mut summer, 0, 11., 0.1);
    assert!(passes.iter(app.world()).next().is_none());
}
