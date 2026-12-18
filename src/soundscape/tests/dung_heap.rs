//! Run the real loop selector and the waste recording without AudioPlugin.
//! The only device here is an iterator over an in-memory stereo mixer.

use super::*;
use crate::city::dung_heap::fly_position;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::{path::Path, time::Duration};

const FLIES: SoundscapeSound = SoundscapeSound::FliesAtWaste;

fn time_of_day(day: i64, office: Office) -> WorldClockState {
    let c = cathedral_sim::WorldClock::new(3600.0, office, day, 0.05);
    WorldClockState {
        present: true,
        day,
        office,
        fraction: c.at(0.0).fraction,
        weekday: c.at(0.0).weekday,
        brightness: c.brightness(0.0),
        ..default()
    }
}

fn scene(at: Vec3) -> (App, Entity) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(FLIES.asset_path());
    assert!(file.ends_with("sounds/soundscape/snd_259_flies_at_eel_smoke_and_offal.wav"));
    let mut sources = Assets::<AudioSource>::default();
    let mut handles: HashMap<_, _> = ALL_SOUNDS
        .into_iter()
        .map(|s| (s, Handle::default()))
        .collect();
    handles.insert(
        FLIES,
        sources.add(AudioSource {
            bytes: std::fs::read(file).unwrap().into(),
        }),
    );
    let mut app = App::new();
    app.insert_resource(sources)
        .insert_resource(SoundscapeAssets(handles))
        .insert_resource(AreaBedGeometry::from_shipped_map())
        .init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<CartSoundState>()
        .init_resource::<UrbanNatureState>()
        .init_resource::<WorkSoundState>()
        .init_resource::<WellSoundState>()
        .init_resource::<WorldWeatherState>()
        .add_systems(Update, update_virtualized_loops);
    let listener = app
        .world_mut()
        .spawn((PlayerController::default(), Transform::from_translation(at)))
        .id();
    (app, listener)
}

fn tick(app: &mut App, dt_ms: u64) -> Option<Entity> {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(dt_ms));
    app.update();
    let w = app.world_mut();
    let clip = w.resource::<SoundscapeAssets>().get(FLIES);
    let mut query = w.query::<(Entity, &AudioPlayer)>();
    let mut playing = query.iter(w).filter(|(_, s)| s.0 == clip);
    let first = playing.next().map(|(e, _)| e);
    assert!(playing.next().is_none(), "duplicate waste loop");
    first
}

#[test]
fn flies_follow_the_pile_without_replacing_the_ropes_furnace_or_old_sources() {
    // The listener can hear each position from this point. Even a direct
    // daytime load to a new court must move the same live decoder.
    let (mut app, listener) = scene(Vec3::new(-95.0, 0.91, 126.0));
    app.world_mut()
        .resource_mut::<WellSoundState>()
        .three_curb_until = 20.0;
    assert!(tick(&mut app, 100).is_none());
    let mut decoder = None;
    for day in [2, 3, 4, 2] {
        let clock = time_of_day(day, Office::HighWick);
        app.insert_resource(clock);
        let id = tick(&mut app, 200).unwrap();
        assert_eq!(*decoder.get_or_insert(id), id);
        let w = app.world_mut();
        let source = w.get::<Transform>(id).unwrap().translation;
        assert_eq!(source, fly_position(Some(&clock)).unwrap());
        let settings = w.get::<PlaybackSettings>(id).unwrap();
        assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Loop));
        assert_eq!(settings.spatial_scale.unwrap().0, spatial_scale(14.0).0);
        let mix = w.get::<PlayingSoundscapeLoop>(id).unwrap();
        assert_eq!((mix.key, mix.base_gain, mix.busy_gain), (39, 0.12, 0.08));
        assert!((0.985..=1.015).contains(&mix.speed));
        let mut loops = w.query::<(&PlayingSoundscapeLoop, &Transform)>();
        for (key, at) in [(2_002, THREE_CURB), (8, CINDER_ROW)] {
            assert!(
                loops
                    .iter(w)
                    .any(|(s, t)| s.key == key && t.translation == at)
            );
        }
    }
    app.insert_resource(time_of_day(2, Office::Watch));
    assert!(tick(&mut app, 900).is_none());
    app.insert_resource(time_of_day(2, Office::HighWick));
    let at = fly_position(Some(app.world().resource::<WorldClockState>())).unwrap();
    for (distance, active) in [
        (14.1, false),
        (13.9, true),
        (15.0, true),
        (16.2, false),
        (2.0, true),
    ] {
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation = at + Vec3::X * distance;
        assert_eq!(tick(&mut app, 900).is_some(), active);
    }
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .current
        .kind = WeatherKind::Thunderstorm;
    assert!(tick(&mut app, 900).is_none());
    app.insert_resource(WorldWeatherState::default());
    for (rain, active) in [(0.61, true), (0.62, false), (0.0, true)] {
        app.world_mut()
            .resource_mut::<WorldWeatherState>()
            .current
            .precipitation = rain;
        assert_eq!(tick(&mut app, 900).is_some(), active);
    }
    for (light, active) in [(0.30, false), (0.31, true)] {
        app.world_mut().resource_mut::<WorldClockState>().brightness = light;
        assert_eq!(tick(&mut app, 900).is_some(), active);
    }
    app.insert_resource(time_of_day(2, Office::HighWick));
    for (key, old) in [
        (30, Vec3::new(-214.2, 0.7, -255.5)),
        (31, Vec3::new(-294.2, 0.7, 219.6)),
        (32, Vec3::new(-296.5, 0.7, -228.6)),
    ] {
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation = old;
        let id = tick(&mut app, 900).unwrap();
        assert_eq!(app.world().get::<Transform>(id).unwrap().translation, old);
        let mix = app.world().get::<PlayingSoundscapeLoop>(id).unwrap();
        assert_eq!((mix.key, mix.base_gain, mix.busy_gain), (key, 0.12, 0.08));
    }
}

fn stereo(distance: f32, blocks: usize, changing: bool) -> Vec<Vec2> {
    let noon = time_of_day(2, Office::HighWick);
    let at = fly_position(Some(&noon)).unwrap();
    let listener = (at + Vec3::X * distance).with_y(0.91);
    let (mut app, _) = scene(listener);
    app.insert_resource(noon);
    let id = tick(&mut app, 0).unwrap();
    let w = app.world();
    let settings = w.get::<PlaybackSettings>(id).unwrap();
    let scale = settings.spatial_scale.unwrap().0;
    let head = listener + Vec3::Y * crate::controller::EYE_OFFSET;
    let ears = SpatialListener::new(0.18);
    let (mixer, mut output) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let player = rodio::SpatialPlayer::connect_new(
        &mixer,
        (w.get::<Transform>(id).unwrap().translation * scale).to_array(),
        ((head + ears.left_ear_offset) * scale).to_array(),
        ((head + ears.right_ear_offset) * scale).to_array(),
    );
    let clip = &w.get::<AudioPlayer>(id).unwrap().0;
    let decoder = w
        .resource::<Assets<AudioSource>>()
        .get(clip)
        .unwrap()
        .decoder();
    assert_eq!(
        (decoder.channels().get(), decoder.sample_rate().get()),
        (2, 44_100)
    );
    player.append(decoder.repeat_infinite());
    let mut sink = SpatialAudioSink::new(player);
    sink.set_speed(settings.speed);
    sink.set_volume(settings.volume);
    app.world_mut().entity_mut(id).insert(sink);
    let mut rms = Vec::new();
    for i in 0..blocks {
        app.world_mut().resource_mut::<AudioActivity>().busy = changing && (10..20).contains(&i);
        if changing && i == 50 {
            app.insert_resource(time_of_day(3, Office::Watch));
        }
        tick(&mut app, 100);
        let mut power = Vec2::ZERO;
        for _ in 0..4410 {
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
fn recorded_buzz_is_local_ducks_recovers_loops_and_falls_quiet_at_night() {
    let full = stereo(2.0, 76, false);
    let far = stereo(10.0, 10, false);
    let mixed = stereo(2.0, 63, true);
    let ratio = |i: usize| mixed[i].length() / full[i].length();
    println!(
        "Three-Curb fly RMS at 2 m {:?}, at 10 m {:?}, speech {:.3}, recovery {:.3}",
        full[9],
        far[9],
        ratio(19),
        ratio(49)
    );
    assert!(full[9].min_element() > 0.00001);
    assert!(full[9].max_element() > 1.25 * full[9].min_element());
    assert!((0.025..0.08).contains(&(far[9].length() / full[9].length())));
    assert!((0.99..1.01).contains(&ratio(9)));
    assert!((0.20..0.95).contains(&ratio(10)));
    assert!((0.07..0.10).contains(&ratio(19)));
    assert!((0.10..0.45).contains(&ratio(20)));
    assert!((0.97..1.01).contains(&ratio(49)));
    assert_eq!(mixed[62], Vec2::ZERO);
    // The seven-second recording has wrapped even at the slowest fly pitch.
    assert!(full[73..].iter().all(|block| block.length() > 0.00001));
}
