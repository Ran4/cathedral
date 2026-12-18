//! The production loop selector and gain envelope, with a stereo iterator
//! in place of the output device. No AudioPlugin, scheduled sounds or sim.

use super::*;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::{path::Path, time::Duration};

const SOUND: SoundscapeSound = SoundscapeSound::Fireplace;

fn scene(listener: Vec3) -> (App, Entity, Handle<AudioSource>) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(SOUND.asset_path());
    assert!(path.ends_with("sounds/fireplace.wav"));
    let mut sources = Assets::<AudioSource>::default();
    let handle = sources.add(AudioSource {
        bytes: std::fs::read(path).unwrap().into(),
    });
    // Other nearby emitters can still compete for decoder slots.
    let mut handles: HashMap<_, _> = ALL_SOUNDS
        .into_iter()
        .map(|s| (s, Handle::default()))
        .collect();
    handles.insert(SOUND, handle.clone());
    let mut app = App::new();
    app.insert_resource(sources)
        .insert_resource(SoundscapeAssets(handles))
        .init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<CartSoundState>()
        .init_resource::<WellSoundState>()
        .init_resource::<WorkSoundState>()
        .init_resource::<UrbanNatureState>()
        .add_systems(Update, update_virtualized_loops);
    let player = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            Transform::from_translation(listener),
        ))
        .id();
    (app, player, handle)
}

fn tick(app: &mut App, hour: f64, dt: f64) {
    let clock = cathedral_sim::WorldClock::new(86_400.0, Office::Lamplight, 2, 0.05);
    let now = (hour - 18.0) * 3600.0;
    let t = clock.at(now);
    app.insert_resource(WorldClockState {
        present: true,
        office: t.office,
        fraction: t.fraction,
        day: t.day,
        weekday: t.weekday,
        brightness: clock.brightness(now),
        ..default()
    });
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f64(dt));
    app.update();
}

fn playing(app: &mut App, clip: &Handle<AudioSource>) -> Option<Entity> {
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &AudioPlayer)>();
    let mut players = query.iter(world).filter(|(_, source)| source.0 == *clip);
    let first = players.next().map(|(entity, _)| entity);
    assert!(players.next().is_none(), "duplicate fireplace decoder");
    first
}

#[test]
fn each_gate_owns_one_local_loop_until_the_watch() {
    let (mut app, listener, clip) = scene(gate_fires::BASKETS[0].1);
    app.update();
    assert_eq!(playing(&mut app, &clip), None);
    let mut keys = HashSet::new();
    for (gate, at) in gate_fires::BASKETS {
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation = at;
        tick(&mut app, 17.99, 0.1);
        assert_eq!(playing(&mut app, &clip), None);
        tick(&mut app, 18.0, 0.1);
        let entity = playing(&mut app, &clip).unwrap();
        let world = app.world();
        assert_eq!(world.get::<Transform>(entity).unwrap().translation, at);
        let settings = world.get::<PlaybackSettings>(entity).unwrap();
        assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Loop));
        assert_eq!(settings.spatial_scale.unwrap().0, spatial_scale(40.0).0);
        assert_eq!((settings.volume.to_linear(), settings.speed), (0.0, 1.0));
        assert!(keys.insert(world.get::<PlayingSoundscapeLoop>(entity).unwrap().key));
        for (hour, heat) in [(21.0, 1.0), (23.5, 0.5), (24.0, 0.4), (25.5, 0.1)] {
            tick(&mut app, hour, 1.0);
            assert_eq!(playing(&mut app, &clip), Some(entity));
            let mix = app.world().get::<PlayingSoundscapeLoop>(entity).unwrap();
            assert!(
                (mix.base_gain - heat * 0.48).abs() < 1e-5,
                "{gate} at {hour}"
            );
            assert!(mix.current_gain > 0.0);
        }
        tick(&mut app, 26.0, 0.9);
        assert_eq!(playing(&mut app, &clip), None);
        tick(&mut app, 34.0, 0.9);
        assert_eq!(playing(&mut app, &clip), None);
    }
    assert_eq!(keys.len(), 5);
    // Even straight overhead the radius is finite. A listener crossing
    // back and forth at its edge should keep the same running decoder.
    let at = gate_fires::BASKETS[2].1;
    for (distance, active) in [(41., false), (39., true), (41., true), (47., false)] {
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation = at + Vec3::Y * distance;
        tick(&mut app, 20.0, 1.0);
        assert_eq!(playing(&mut app, &clip).is_some(), active);
    }
}

/// Read 100 ms of the actual spatial sink per update. At Harne the point
/// on the cross street is still behind tower 1 from the guard's position.
fn levels(listener: Vec3, blocks: usize, changing: bool) -> Vec<Vec2> {
    let (mut app, _, clip) = scene(listener);
    tick(&mut app, 20.0, 0.0);
    let entity = playing(&mut app, &clip).unwrap();
    let world = app.world();
    let settings = world.get::<PlaybackSettings>(entity).unwrap();
    let scale = settings.spatial_scale.unwrap().0;
    let source = world.get::<Transform>(entity).unwrap().translation;
    assert_eq!(source, gate_fires::BASKETS[2].1);
    let head = listener + Vec3::Y * crate::controller::EYE_OFFSET;
    let ears = SpatialListener::new(0.18);
    let (mixer, mut output) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let player = rodio::SpatialPlayer::connect_new(
        &mixer,
        (source * scale).to_array(),
        ((head + ears.left_ear_offset) * scale).to_array(),
        ((head + ears.right_ear_offset) * scale).to_array(),
    );
    let recording = world.resource::<Assets<AudioSource>>().get(&clip).unwrap();
    let decoder = recording.decoder();
    assert_eq!(decoder.channels().get(), 2);
    assert_eq!(decoder.sample_rate().get(), 44_100);
    player.append(decoder.repeat_infinite());
    let mut sink = SpatialAudioSink::new(player);
    sink.set_volume(settings.volume);
    sink.set_speed(settings.speed);
    app.world_mut().entity_mut(entity).insert(sink);
    let mut rms = Vec::new();
    for i in 0..blocks {
        app.world_mut().resource_mut::<AudioActivity>().busy = changing && (10..20).contains(&i);
        let hour = match i {
            50..60 if changing => 24.0,
            60.. if changing => 26.0,
            _ => 20.0,
        };
        tick(&mut app, hour, 0.1);
        let mut power = Vec2::ZERO;
        for _ in 0..4410 {
            // Once the last sink retires, the in-memory mixer returns None.
            let frame = Vec2::new(
                output.next().unwrap_or_default(),
                output.next().unwrap_or_default(),
            );
            assert!(frame.abs().max_element() < 1.0);
            power += frame * frame;
        }
        rms.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 4410.0_f32.sqrt());
    }
    rms
}

#[test]
fn harne_crackles_round_the_corner_ducks_recovers_and_burns_out_in_stereo() {
    let at = gate_fires::BASKETS[2].1;
    let near = Vec3::new(at.x - 2.0, 0.91, at.z);
    let full = levels(near, 125, false);
    let far = levels(Vec3::new(27.5, 0.91, -447.625), 10, false);
    let changing = levels(near, 72, true);
    let ratio = |i: usize| changing[i].length() / full[i].length();
    println!(
        "Harne RMS behind tower {:?}, near {:?}, speech {:.3}, midnight {:.3}, Watch {:.3}",
        far[9],
        full[9],
        ratio(19),
        ratio(59),
        ratio(71)
    );
    assert!(far[9].length() > 0.00001);
    assert!((0.025..0.10).contains(&(far[9].length() / full[9].length())));
    assert!(full[9].max_element() > full[9].min_element() * 1.5);
    assert!((0.99..1.01).contains(&ratio(9)));
    assert!((0.25..0.99).contains(&ratio(10)));
    assert!((0.20..0.24).contains(&ratio(19)));
    assert!((0.23..0.50).contains(&ratio(20)));
    assert!((0.97..1.01).contains(&ratio(49)));
    assert!((0.39..0.41).contains(&ratio(59)));
    assert_eq!(changing[71], Vec2::ZERO);
    // Cross the twelve-second seam on a single live player.
    assert!(full[119..].iter().all(|block| block.length() > 0.0001));
}
