use super::*;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::time::Duration;

#[test]
fn the_wood_stops_before_the_pin_falls_and_the_tail_dies_away() {
    let clip = AudioSource {
        bytes: latch_wav().into(),
    };
    let stream = clip.decoder();
    assert_eq!(
        (stream.channels().get(), stream.sample_rate().get()),
        (1, 22_050)
    );
    let samples: Vec<_> = stream.collect();
    assert_eq!(samples.len(), 11_025);
    assert!(samples.iter().all(|s| s.abs() < 0.99));
    let rms = |start: usize, end: usize| {
        let block = &samples[start * 22050 / 1000..end * 22050 / 1000];
        (block.iter().map(|x| x * x).sum::<f32>() / block.len() as f32).sqrt()
    };
    assert!(rms(2, 22) > 0.13);
    assert!(rms(90, 106) < 0.03);
    assert!(rms(108, 120) > 0.12);
    assert!(rms(156, 166) > 0.015);
    assert!(rms(350, 500) < 0.0001);
}

// Use the same producer and spatial mixer as live play. No AudioPlugin,
// output stream or device. Measure half a second of stereo RMS.
fn mix(contact: Contact, busy: bool) -> Vec2 {
    let mut app = App::new();
    let mut assets = Assets::default();
    let shoe = assets.add(AudioSource {
        bytes: Arc::from(
            &include_bytes!(
                "../../../assets/sounds/soundscape/snd_001_soft_shoes_on_dry_cobbles.mp3"
            )[..],
        ),
    });
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_secs(3));
    app.insert_resource(time)
        .insert_resource(AudioActivity { busy })
        .insert_resource(assets)
        .insert_resource(SoundscapeAssets(HashMap::from([(
            SoundscapeSound::CobbleFootstep,
            shoe.clone(),
        )])))
        .add_message::<Contact>()
        .add_systems(Startup, prepare)
        .add_systems(Update, play);
    let listener = Vec3::new(0., 0.91, 0.);
    app.world_mut().spawn((
        PlayerController::default(),
        Transform::from_translation(listener),
    ));
    app.world_mut().write_message(contact);
    app.update();
    app.update();
    let (at, range, speed, gain, quiet, source) = match contact {
        Contact::Latch { at } => (
            at,
            12.,
            1.,
            0.85,
            0.38,
            app.world().resource::<Latch>().0.clone(),
        ),
        Contact::Step { at, left } => (at, 6., if left { 0.96 } else { 1.04 }, 0.62, 0.65, shoe),
    };
    let mut sounds = app.world_mut().query::<(
        &PlayingSoundscapeOneShot,
        &PlaybackSettings,
        &Transform,
        &AudioPlayer,
    )>();
    let world = app.world();
    if at.distance(listener) > range {
        assert_eq!(sounds.iter(world).count(), 0);
        return Vec2::ZERO;
    }
    let (sound, settings, transform, player) = sounds.single(world).unwrap();
    assert_eq!(player.0, source);
    assert_eq!(transform.translation, at);
    assert_eq!(sound.spawned_at, 3.);
    assert_eq!((sound.base_gain, sound.busy_gain), (gain, quiet));
    assert_eq!(
        settings.volume.to_linear(),
        if busy { gain * quiet } else { gain }
    );
    assert!(matches!(settings.mode, PlaybackMode::Despawn));
    assert!(settings.spatial);
    assert_eq!(settings.speed, speed);
    let scale = settings.spatial_scale.unwrap().0;
    assert_eq!(scale, spatial_scale(range).0);
    let head = listener + Vec3::Y * crate::controller::EYE_OFFSET;
    let ears = SpatialListener::new(0.18);
    let (mixer, mut out) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let spatial = rodio::SpatialPlayer::connect_new(
        &mixer,
        (transform.translation * scale).to_array(),
        ((head + ears.left_ear_offset) * scale).to_array(),
        ((head + ears.right_ear_offset) * scale).to_array(),
    );
    spatial.append(
        world
            .resource::<Assets<AudioSource>>()
            .get(&source)
            .unwrap()
            .decoder(),
    );
    let mut sink = SpatialAudioSink::new(spatial);
    sink.set_speed(settings.speed);
    sink.set_volume(settings.volume);
    let mut energy = Vec2::ZERO;
    for _ in 0..22_050 {
        let pair = Vec2::new(
            out.next().unwrap_or_default(),
            out.next().unwrap_or_default(),
        );
        energy += pair * pair;
    }
    Vec2::new(energy.x.sqrt(), energy.y.sqrt()) / 22_050_f32.sqrt()
}

#[test]
fn shoe_and_catch_are_spatial_range_limited_and_ducked_under_speech() {
    fn check(source: impl Fn(f32) -> Contact, range: f32, speech_gain: f32) {
        // Rodio 0.22.2's difference term boosts channel zero for +X at
        // these positions. Measure the actual pan in both directions.
        let stereo = |x: f32| {
            let a = mix(source(x), false);
            let b = mix(source(-x), false);
            println!("#11 {:?} stereo RMS {a:?}, mirrored {b:?}", source(x));
            assert!(a.min_element() > 0. && a.max_element() > 1.2 * a.min_element());
            assert!(a.distance(b.yx()) < 0.001 * a.length());
            a
        };
        let near = stereo(1.);
        let far = stereo(range - 0.1);
        assert!(far.length() < 0.2 * near.length());
        assert_eq!(mix(source(range + 0.1), false), Vec2::ZERO);
        assert_eq!(mix(source(-range - 0.1), false), Vec2::ZERO);

        let ratio = mix(source(1.), true) / near;
        println!("#11 {:?} speech gain {ratio:?}", source(1.));
        assert!((ratio - Vec2::splat(speech_gain)).abs().max_element() < 0.02);
    }

    let latch = |x| Contact::Latch {
        at: Vec3::new(x, 1.16, 0.),
    };
    let step = |x, left| Contact::Step {
        at: Vec3::new(x, 0.08, 0.),
        left,
    };
    check(latch, 12., 0.38);
    check(|x| step(x, true), 6., 0.65);
    check(|x| step(x, false), 6., 0.65);
}
