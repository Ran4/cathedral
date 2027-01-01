use super::*;
use crate::{config::AppConfig, controller::EYE_OFFSET, smart_actors::model::vec3_from_sim};
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use cathedral_sim::WorldClock;
use std::{ops::RangeInclusive, time::Duration};

const LANE: Vec3 = Vec3::new(114.125, 0.91, -9.125);

/// What one part sounds like, and its samples a second: the bow has more of
/// them than the two that answer it.
struct Clip {
    pcm: Vec<f32>,
    rate: usize,
}

// Use the shipped epoch, clock rates and player height. Only presentation
// runs here. No simulated residents, AudioPlugin, stream or save slots.
fn scene(at: Vec3) -> (App, WorldClock) {
    let config: AppConfig = ron::from_str(include_str!("../../../default_config.ron")).unwrap();
    let settings = &config.smart_actors.clock;
    let clock = WorldClock::new(
        settings.seconds_per_day,
        Office::from_config_name(&settings.start_office).unwrap(),
        settings.start_day,
        settings.night_brightness,
    );
    let mut app = App::new();
    app.insert_resource(PersistedConfig(config))
        .init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<UrbanNatureState>()
        .init_resource::<ScheduledSounds>()
        .init_resource::<CivicBellState>()
        .init_resource::<CueCooldowns>()
        .add_message::<WorldLoaded>()
        .add_systems(
            Update,
            (
                schedule_curfew_bell,
                schedule_urban_nature_sounds,
                update_playing_one_shots,
            )
                .chain_ignore_deferred(),
        );
    install(&mut app);
    app.world_mut()
        .spawn((PlayerController::default(), Transform::from_translation(at)));
    (app, clock)
}

fn time_at(clock: WorldClock, nights: i64, hour: u16, minute: u16) -> f64 {
    let fraction = f64::from(hour * 60 + minute) / 1440.0;
    (nights as f64 + fraction - clock.at(0.0).fraction) * clock.seconds_per_day() / clock.scale()
}

fn visit(app: &mut App, clock: WorldClock, now: f64) {
    let reading = clock.at(now);
    app.insert_resource(WorldClockState {
        present: true,
        day: reading.day,
        office: reading.office,
        weekday: reading.weekday,
        fraction: reading.fraction,
        brightness: clock.brightness(now),
        seconds_per_day: clock.seconds_per_day(),
        scale: clock.scale(),
    });
    app.world_mut()
        .resource_mut::<Time>()
        .advance_to(Duration::from_secs_f64(now));
    app.update();
}

fn live(app: &mut App) -> HashMap<Part, Entity> {
    let mut result = HashMap::new();
    let mut parts = app.world_mut().query::<(&Part, Entity)>();
    for (&part, entity) in parts.iter(app.world()) {
        assert!(result.insert(part, entity).is_none(), "duplicate {part:?}");
    }
    result
}

fn source(app: &App, entity: Entity) -> &AudioSource {
    let handle = &app.world().get::<AudioPlayer>(entity).unwrap().0;
    app.world()
        .resource::<Assets<AudioSource>>()
        .get(handle)
        .unwrap()
}

fn decode(app: &App, entity: Entity) -> Clip {
    let part = *app.world().get::<Part>(entity).unwrap();
    let source = source(app, entity);
    assert!(
        source.bytes.as_ref() == recording::render(part),
        "{part:?} did not reproduce"
    );
    let decoder = source.decoder();
    assert_eq!(decoder.channels().get(), 1);
    let rate = decoder.sample_rate().get() as usize;
    let bow = matches!(part, Part::Rebec(_));
    assert_eq!(rate, if bow { 32_000 } else { 22_050 });
    let pcm: Vec<_> = decoder.collect();
    assert!(pcm.iter().all(|s| s.abs() < 0.95));
    assert_eq!(pcm.first(), Some(&0.0));
    assert_eq!(pcm.last(), Some(&0.0));
    Clip { pcm, rate }
}

fn section(clip: &Clip, from_ms: usize, to_ms: usize) -> &[f32] {
    &clip.pcm[from_ms * clip.rate / 1000..to_ms * clip.rate / 1000]
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

// Find the strongest frequency in a 100 ms slice of decoded sound, together
// with its next four overtones: a real violin has little of the lowest one.
// Check its strength as well, so silence can't count as a note.
fn pitch(clip: &Clip, ms: usize, band: RangeInclusive<i32>) -> i32 {
    let samples = section(clip, ms, ms + 100);
    let strength = |hz: i32| {
        let step = Vec2::from_angle(std::f32::consts::TAU * hz as f32 / clip.rate as f32);
        let mut phase = Vec2::X;
        let mut sum = Vec2::ZERO;
        for &s in samples {
            sum += s * phase;
            phase = step.rotate(phase);
        }
        2.0 * sum.length() / samples.len() as f32
    };
    let (hz, energy) = band
        .map(|hz| (hz, (1..=5).map(|n| strength(n * hz)).sum::<f32>()))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    assert!(energy > 0.11, "weak tone at {ms} ms: {hz} Hz, {energy}");
    hz
}

#[test]
fn five_takes_clear_high_d_then_tune_the_cadence() {
    use Take::*;
    let (mut app, clock) = scene(LANE);
    for (night, take, duration_ms, leap) in [
        (0, Sharp, 4200, 628..=691),
        (2, Flat, 4200, 537..=570),
        (4, SixBars, 7200, 576..=599),
        (6, SourEnding, 9600, 579..=596),
        (8, Clean, 9600, 583..=591),
    ] {
        let now = time_at(clock, night, 18, 35);
        visit(&mut app, clock, now);
        let entity = live(&mut app)[&Part::Rebec(take)];
        let clip = decode(&app, entity);
        // The notes, the room that they die away in, and the walls of the lane.
        assert_eq!(clip.pcm.len() / 320, (duration_ms + 750 + 47) / 10);
        assert!((0.10..0.35).contains(&rms(&clip.pcm)));
        assert!(rms(section(&clip, duration_ms + 300, duration_ms + 700)) < 0.02);
        assert!((282..=306).contains(&pitch(&clip, 90, 260..=330)));
        assert!((421..=459).contains(&pitch(&clip, 3460, 395..=485)));
        let high_d = pitch(&clip, 3700, 510..=710);
        assert!(leap.contains(&high_d), "{take:?} reached {high_d} Hz");
        if duration_ms == 4200 {
            assert!(rms(section(&clip, 4050, 4130)) > 0.09);
        } else {
            assert!(rms(section(&clip, 4250, 4410)) > 0.09);
        }
        if duration_ms == 9600 {
            let last = pitch(&clip, 9200, 250..=325);
            assert!((last - if take == Clean { 294 } else { 277 }).abs() < 4);
        }
        if take == Clean {
            // The eight downbeats, including the return of the first bar.
            for (bar, note) in [294, 349, 392, 587, 294, 349, 440, 220]
                .into_iter()
                .enumerate()
            {
                let hz = pitch(&clip, bar * 1200 + 90, note - 35..=note + 35);
                assert!((hz - note).abs() <= 4, "bar {}: {hz} Hz", bar + 1);
            }
        }
        // Without an output device, let the ordinary stalled-sink cleanup run.
        visit(&mut app, clock, now + 21.0);
        assert!(live(&mut app).is_empty());
    }
}

#[test]
fn cat_over_the_scrape_and_four_claps_after_the_release() {
    let (mut app, clock) = scene(LANE);
    let start = time_at(clock, 0, 18, 35);
    visit(&mut app, clock, start);
    let cat = live(&mut app)[&Part::Cat];
    let call = decode(&app, cat);
    assert_eq!(rms(section(&call, 0, 4000)), 0.0);
    assert!(rms(section(&call, 4050, 4180)) > 0.13);
    assert!(pitch(&call, 4240, 560..=760) > 655);
    assert!(pitch(&call, 4880, 310..=540) < 465);
    assert!(rms(section(&call, 5150, 5200)) < 0.03);
    visit(&mut app, clock, start + 21.0);
    visit(&mut app, clock, time_at(clock, 8, 18, 35));
    let claps = live(&mut app)[&Part::Claps];
    let reply = decode(&app, claps);
    assert_eq!(rms(section(&reply, 0, 10_000)), 0.0);
    for ms in [10_000, 10_279, 10_511, 10_798] {
        let contact = rms(section(&reply, ms, ms + 20));
        assert!(contact > 0.075, "weak handclap at {ms} ms: {contact}");
        assert!(rms(section(&reply, ms + 65, ms + 155)) < 0.2 * contact);
        assert_eq!(rms(section(&reply, ms + 214, ms + 230)), 0.0);
    }
}

#[test]
fn three_starts_per_lamplight_and_two_days_per_take() {
    use Take::*;
    let (mut app, clock) = scene(LANE);
    assert_eq!(
        (clock.at(0.0).day, clock.at(0.0).office),
        (2, Office::Dayspring)
    );
    let mut cached = HashMap::new();
    for (night, take) in [
        (0, Sharp),
        (1, Sharp),
        (2, Flat),
        (3, Flat),
        (4, SixBars),
        (5, SixBars),
        (6, SourEnding),
        (7, SourEnding),
        (8, Clean),
        (9, Clean),
        (14, Clean),
    ] {
        for (hour, minute) in [(18, 35), (19, 25), (20, 15)] {
            let now = time_at(clock, night, hour, minute);
            visit(&mut app, clock, now - 0.05);
            assert!(live(&mut app).is_empty());
            // The ordinary roof timer would also have called this frame.
            app.world_mut()
                .resource_mut::<UrbanNatureState>()
                .next_cat_at = Some(now);
            app.world_mut().resource_mut::<ScheduledSounds>().0.clear();
            visit(&mut app, clock, now);
            let parts = live(&mut app);
            assert!(parts.contains_key(&Part::Rebec(take)));
            assert_eq!(parts.contains_key(&Part::Cat), night < 4);
            assert_eq!(parts.contains_key(&Part::Claps), night >= 8);
            assert_eq!(parts.len(), if (4..8).contains(&night) { 1 } else { 2 });
            for (&part, &entity) in &parts {
                let clip = app.world().get::<AudioPlayer>(entity).unwrap().0.id();
                if let Some(previous) = cached.insert(part, clip) {
                    assert_eq!(previous, clip);
                }
            }
            visit(&mut app, clock, now + 0.25);
            assert_eq!(live(&mut app), parts);
            assert!(app.world().resource::<ScheduledSounds>().0.is_empty());
            visit(&mut app, clock, now + 21.0);
            assert!(live(&mut app).is_empty());
        }
        visit(&mut app, clock, time_at(clock, night, 20, 31));
        assert!(live(&mut app).is_empty());
    }
    assert_eq!(cached.values().collect::<HashSet<_>>().len(), 7);
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 7);
}

#[test]
fn late_arrival_fast_forward_and_world_replacement() {
    let (mut app, clock) = scene(LANE);
    app.update();
    app.insert_resource(WorldClockState {
        office: Office::Lamplight,
        fraction: (18.0 * 60.0 + 35.0) / 1440.0,
        ..default()
    });
    app.update();
    assert!(live(&mut app).is_empty());
    let mut player = app
        .world_mut()
        .query_filtered::<&mut Transform, With<PlayerController>>();
    player.single_mut(app.world_mut()).unwrap().translation = WINDOW + 37.0 * Vec3::Y;
    let first = time_at(clock, 0, 18, 35);
    visit(&mut app, clock, first);
    assert!(app.world().resource::<Assets<AudioSource>>().is_empty());
    player.single_mut(app.world_mut()).unwrap().translation = LANE;
    visit(&mut app, clock, first + 0.10);
    assert!(live(&mut app).is_empty());
    // Skip the second attempt altogether, then catch a slightly late tick.
    visit(&mut app, clock, time_at(clock, 0, 19, 32));
    assert!(live(&mut app).is_empty());
    let third = time_at(clock, 0, 20, 16);
    app.world_mut().resource_mut::<AudioActivity>().busy = true;
    visit(&mut app, clock, third);
    let parts = live(&mut app);
    assert_eq!(parts.len(), 2);
    for entity in parts.values() {
        let settings = app.world().get::<PlaybackSettings>(*entity).unwrap();
        assert!((0.03..0.065).contains(&settings.volume.to_linear()));
    }
    app.world_mut().write_message(WorldLoaded);
    visit(&mut app, clock, third + 0.1);
    visit(&mut app, clock, third + 0.2);
    assert!(live(&mut app).is_empty());

    let (mut app, clock) = scene(LANE);
    let fast = clock.with_scale(0.0, 60.0);
    let start = time_at(fast, 8, 18, 35);
    visit(&mut app, fast, start);
    let clean = live(&mut app);
    assert!(clean.contains_key(&Part::Claps));
    for (hour, minute) in [(19, 25), (20, 15)] {
        visit(&mut app, fast, time_at(fast, 8, hour, minute));
        assert_eq!(live(&mut app), clean);
    }
}

// As in the weekly tune tests, attach real spatial sinks to Bevy's
// one-shots. All tracks play into the same stereo iterator. Read 50 ms
// blocks while the production mixer follows the conversation flag.
fn mix(night: i64, at: Vec3, dialogue: bool) -> Vec<Vec2> {
    let (mut app, clock) = scene(at);
    let start = time_at(clock, night, 18, 35);
    visit(&mut app, clock, start);
    let parts = live(&mut app);
    assert_eq!(parts.len(), 2);
    let (mixer, mut output) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let head = at + EYE_OFFSET * Vec3::Y;
    let ears = SpatialListener::new(0.18);
    for (&part, &entity) in &parts {
        let settings = *app.world().get::<PlaybackSettings>(entity).unwrap();
        assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
        assert!(!settings.muted && !settings.paused);
        assert_eq!(settings.speed, 1.0);
        let origin = app.world().get::<Transform>(entity).unwrap().translation;
        match part {
            Part::Rebec(_) => assert_eq!(origin, Vec3::new(115.0, 6.0, -10.0)),
            Part::Cat => assert_eq!(origin, Vec3::new(107.1, 11.0, -9.1)),
            Part::Claps => assert_eq!(origin, OPPOSITE),
        }
        let scale = settings.spatial_scale.unwrap().0;
        let spatial = rodio::SpatialPlayer::connect_new(
            &mixer,
            (origin * scale).to_array(),
            ((head + ears.left_ear_offset) * scale).to_array(),
            ((head + ears.right_ear_offset) * scale).to_array(),
        );
        spatial.append(source(&app, entity).decoder());
        let mut sink = SpatialAudioSink::new(spatial);
        sink.set_speed(settings.speed);
        sink.set_volume(settings.volume);
        app.world_mut().entity_mut(entity).insert(sink);
    }

    let mut levels = Vec::new();
    for block in 0..224 {
        app.world_mut().resource_mut::<AudioActivity>().busy = dialogue && (6..22).contains(&block);
        visit(&mut app, clock, start + (block + 1) as f64 * 0.05);
        let mut power = Vec2::ZERO;
        for _ in 0..2205 {
            let frame = Vec2::new(output.next().unwrap(), output.next().unwrap());
            assert!(frame.abs().max_element() < 0.65);
            power += frame * frame;
        }
        levels.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 2205.0_f32.sqrt());
    }
    for entity in parts.values() {
        assert!(
            app.world()
                .get::<SpatialAudioSink>(*entity)
                .unwrap()
                .empty()
        );
    }
    levels
}

#[test]
fn stereo_positions_and_falloff_on_crookneck_lane() {
    let nav = cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let point = nav.node_point(nav.place("Crookneck Lane").unwrap().node);
    assert_eq!(vec3_from_sim(point), LANE);
    let map = cathedral_sim::AreaMap::from_json_str(AREA_MAP_SOURCE).unwrap();
    let lane = map
        .areas
        .iter()
        .find(|area| area.id == "crookneck_lane")
        .unwrap();
    assert!(
        lane.boxes
            .iter()
            .any(|b| b.contains(point) && b.contains(WINDOW.as_dvec3()))
    );
    // Both upper storeys face the first stretch of the actual road.
    let side = |p: Vec3| Vec2::new(88.5, 56.0).perp_dot(p.xz() - Vec2::new(100.0, -14.0));
    assert!(side(WINDOW) < 0.0 && side(OPPOSITE) > 0.0 && OPPOSITE.y > 4.0);
    let far = Vec3::new(133.0, LANE.y, 7.0);
    assert!(nav.is_walkable(f64::from(far.x), f64::from(far.z)));

    let early = mix(0, LANE, false);
    let clean = mix(8, LANE, false);
    let distant = mix(8, far, false);
    let bow = clean[4];
    let cat = early[90]; // 4.50 s, only the roof call remains
    let clap = clean[200]; // 10.00 s, first pair of palms
    assert!((0.035..0.22).contains(&bow.length()));
    assert!(cat.length() > 0.014 && clap.length() > 0.009);
    let balance = |v: Vec2| (v.x - v.y) / (v.x + v.y);
    assert!(balance(bow).abs() > 0.025);
    for reply in [cat, clap] {
        assert!(balance(reply).abs() > 0.06);
        assert_ne!(balance(bow).signum(), balance(reply).signum());
    }
    assert!((0.015..0.06).contains(&(distant[4].length() / bow.length())));
    assert!(distant[200].length() < 0.22 * clap.length());
    assert!(early[106..].iter().all(|v| *v == Vec2::ZERO));
    // The last note has died away before the hands begin.
    assert!(clean[194..199].iter().all(|v| v.length() < 0.15 * bow.length()));
    assert!(clean[222..].iter().all(|v| *v == Vec2::ZERO));
}

#[test]
fn stereo_dialogue_duck_and_recovery() {
    let normal = mix(8, LANE, false);
    let busy = mix(8, LANE, true);
    let ratio = |block: usize| busy[block].length() / normal[block].length();
    assert!((0.99..1.01).contains(&ratio(4)));
    assert!((0.5..0.9).contains(&ratio(6)));
    assert!((0.09..0.14).contains(&ratio(16)));
    assert!((0.12..0.29).contains(&ratio(22)));
    assert!((0.55..0.85).contains(&ratio(32)));
    assert!((0.85..1.0).contains(&ratio(46)));
    assert!((0.99..1.01).contains(&ratio(200)));
}
