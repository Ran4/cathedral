//! No output device. Exercise the live selector and mixer controls, including
//! the silent host's arrival edge and an actual decoder being retired.
use super::*;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use cathedral_sim::round::hungry_ox::REGULARS;
use std::{path::Path, time::Duration};

const MURMUR: SoundscapeSound = SoundscapeSound::HungryOxDoorway;
const COUGH: SoundscapeSound = SoundscapeSound::WorkshopCough;
const NEAR: Vec3 = Vec3::new(-238.93, 0.91, -355.12);
const LANE: Vec3 = Vec3::new(-258.70833, 0.91, -353.29166); // street node 5297
const POT: Vec3 = Vec3::new(-231.875, 0.91, -324.875);
/// Out of earshot of every door and bay of the house.
const AWAY: Vec3 = Vec3::new(-290.0, 0.91, -353.29);
/// The middle of the room.
const ROOM: Vec3 = Vec3::new(-232.53, 0.91, -330.1);

fn clock(hour: f64) -> WorldClockState {
    let time = cathedral_sim::WorldClock::new(86400.0, Office::Dayspring, 2, 0.05)
        .at((hour - 7.0) * 3600.0);
    WorldClockState {
        present: true,
        day: time.day,
        fraction: time.fraction,
        office: time.office,
        weekday: time.weekday,
        ..default()
    }
}

fn tick(app: &mut App, seconds: f64) -> Option<f64> {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f64(seconds));
    app.update();
    app.world().resource::<OxHush>().0
}

fn company(app: &mut App) {
    for (_, at) in REGULARS {
        app.world_mut()
            .spawn((ActorView, GlobalTransform::from_translation(at.as_vec3())));
    }
}

fn move_to(app: &mut App, player: Entity, at: Vec3) {
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation = at;
}

#[test]
fn the_silent_host_counts_one_occupied_approach_through_midnight() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .add_plugins(SoundscapePlugin)
        .insert_resource(clock(18.0));
    let p = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            Transform::from_translation(NEAR),
        ))
        .id();
    assert_eq!(tick(&mut app, 0.1), None); // empty
    company(&mut app);
    assert_eq!(tick(&mut app, 0.1), None); // arrival of guests is not a step
    for at in [
        POT,
        Vec3::new(-235.875, 0.91, -355.125),
        DOOR.as_vec3() + Vec3::Z,
        NEAR + Vec3::Y * 3.0,
    ] {
        assert!(!at_door(at));
        move_to(&mut app, p, at);
        assert_eq!(tick(&mut app, 0.1), None);
    }
    app.insert_resource(clock(17.99));
    move_to(&mut app, p, NEAR);
    assert_eq!(tick(&mut app, 0.05), None);
    app.insert_resource(clock(18.0));
    assert_eq!(tick(&mut app, 0.05), None);
    app.world_mut()
        .get_mut::<PlayerController>(p)
        .unwrap()
        .flying = true;
    assert_eq!(tick(&mut app, 0.05), None);
    move_to(&mut app, p, DOOR.as_vec3() - Vec3::new(4.0, 0.0, 1.0));
    app.world_mut()
        .get_mut::<PlayerController>(p)
        .unwrap()
        .flying = false;
    assert_eq!(tick(&mut app, 0.05), None);
    move_to(&mut app, p, DOOR.as_vec3() - Vec3::new(3.8, 0.0, 1.0));
    let first = tick(&mut app, 0.05).unwrap();
    for h in [20.9, 21.0, 23.99, 24.01, 25.9, 26.1, 41.9] {
        app.insert_resource(clock(h));
        move_to(&mut app, p, LANE);
        tick(&mut app, 1.0);
        move_to(&mut app, p, NEAR);
        assert_eq!(tick(&mut app, 1.0), Some(first), "repeated at {h}");
    }
    app.insert_resource(clock(45.2));
    move_to(&mut app, p, LANE);
    tick(&mut app, 0.1);
    move_to(&mut app, p, NEAR);
    assert!(tick(&mut app, 0.1).unwrap() > first);
    app.world_mut().write_message(WorldLoaded);
    assert_eq!(tick(&mut app, 0.1), None);
    assert_eq!(tick(&mut app, 0.1), None);
    assert!(!app.world().contains_resource::<Stool>());
}

fn scene(at: Vec3) -> (App, Entity) {
    let mut clips = Assets::<AudioSource>::default();
    let mut handles: HashMap<_, _> = ALL_SOUNDS
        .into_iter()
        .map(|s| (s, Handle::default()))
        .collect();
    for sound in [MURMUR, COUGH] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(sound.asset_path());
        assert!(path.ends_with(if sound == MURMUR {
            "snd_337_hungry_ox_doorway_spill.wav"
        } else {
            "snd_034_dusty_workshop_cough.mp3"
        }));
        handles.insert(
            sound,
            clips.add(AudioSource {
                bytes: std::fs::read(path).unwrap().into(),
            }),
        );
    }
    let mut app = App::new();
    app.insert_resource(clips)
        .insert_resource(SoundscapeAssets(handles))
        .insert_resource(clock(19.0))
        .init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<ScheduledSounds>()
        .init_resource::<CartSoundState>()
        .init_resource::<WellSoundState>()
        .init_resource::<WorkSoundState>()
        .init_resource::<UrbanNatureState>()
        .add_message::<WorldLoaded>();
    install(&mut app);
    app.add_systems(Startup, prepare_stool).add_systems(
        Update,
        (
            play,
            spawn_due_sounds,
            update_virtualized_loops,
            update_playing_one_shots,
        )
            .chain_ignore_deferred()
            .after(notice),
    );
    company(&mut app);
    let p = app
        .world_mut()
        .spawn((PlayerController::default(), Transform::from_translation(at)))
        .id();
    (app, p)
}

fn bed(app: &mut App) -> Option<Entity> {
    let w = app.world_mut();
    let clip = w.resource::<SoundscapeAssets>().get(MURMUR);
    let mut q = w.query::<(Entity, &AudioPlayer)>();
    let mut players = q.iter(w).filter(|(_, s)| s.0 == clip);
    let found = players.next().map(|(e, _)| e);
    assert!(players.next().is_none());
    found
}

#[test]
fn turning_round_leaving_earshot_and_reentering_cannot_hold_the_room_down() {
    let (mut app, p) = scene(AWAY);
    tick(&mut app, 0.1);
    assert_eq!(bed(&mut app), None);
    move_to(&mut app, p, LANE);
    tick(&mut app, 0.1);
    let a = bed(&mut app).unwrap();
    tick(&mut app, 4.0);
    let normal = MURMUR.descriptor().gain * 0.84;
    move_to(&mut app, p, NEAR);
    let start = tick(&mut app, 0.1).unwrap();
    app.world_mut()
        .get_mut::<Transform>(p)
        .unwrap()
        .rotate_y(std::f32::consts::PI);
    move_to(&mut app, p, LANE);
    tick(&mut app, 0.6);
    let level = |app: &App, e| {
        app.world()
            .get::<PlayingSoundscapeLoop>(e)
            .unwrap()
            .current_gain
    };
    assert!((level(&app, a) / normal - 0.10).abs() < 0.005);
    move_to(&mut app, p, NEAR);
    assert_eq!(tick(&mut app, 0.2), Some(start));
    assert_eq!(bed(&mut app), Some(a));
    move_to(&mut app, p, AWAY);
    tick(&mut app, 0.8);
    assert_eq!(bed(&mut app), None);
    tick(&mut app, 5.0);
    move_to(&mut app, p, NEAR);
    assert_eq!(tick(&mut app, 0.1), Some(start));
    let b = bed(&mut app).unwrap();
    assert_ne!(a, b);
    tick(&mut app, 3.0);
    assert!((level(&app, b) / normal - 1.0).abs() < 0.01);
    let w = app.world_mut();
    assert_eq!(w.query::<&PlayingSoundscapeOneShot>().iter(w).count(), 2);
    // The usual occupancy gain and Watch opening remain in force.
    w.spawn((ActorView, GlobalTransform::from_translation(POT)));
    app.insert_resource(clock(26.5));
    tick(&mut app, 3.0);
    assert!((level(&app, b) - MURMUR.descriptor().gain).abs() < 0.001);
    app.insert_resource(clock(29.5));
    tick(&mut app, 1.0);
    assert_eq!(bed(&mut app), None);
}

/// The murmur is heard in the room itself, at the bays and at the door to the Cut, and each time from
/// there. It is the same recording that goes on, so that nothing starts again on the way in.
#[test]
fn the_room_hears_itself_and_so_do_the_lane_and_the_cut() {
    let (mut app, p) = scene(LANE);
    tick(&mut app, 0.1);
    let playing = bed(&mut app).unwrap();
    for (at, from) in [
        (ROOM, ROOM),
        (POT, Vec3::new(-232.18, 0.91, -325.01)),
        (
            Vec3::new(-224.0, 0.91, -331.4),
            Vec3::new(-226.82, 0.91, -331.25),
        ),
    ] {
        move_to(&mut app, p, at);
        tick(&mut app, 3.0);
        assert_eq!(bed(&mut app), Some(playing));
        let w = app.world();
        let source = w.get::<Transform>(playing).unwrap().translation;
        assert!(source.xz().distance(from.xz()) < 0.1, "{source} at {at}");
        assert!((source.y - 1.35).abs() < 0.001);
        let gain = w
            .get::<PlayingSoundscapeLoop>(playing)
            .unwrap()
            .current_gain;
        assert!((gain / (MURMUR.descriptor().gain * 0.84) - 1.0).abs() < 0.01);
    }
}

#[derive(Default)]
struct Level {
    room: f32,
    shots: f32,
}

/// Compare identical passages of the *same* 13 s recording with and
/// without an arrival. Split the two stereo buses only at the meter: the
/// scrape and cough would otherwise conceal the depth of the dip.
fn record(at: Vec3, enter: bool, speech: bool, count: usize) -> Vec<Level> {
    let (mut app, listener) = scene(at);
    app.world_mut()
        .get_mut::<PlayerController>(listener)
        .unwrap()
        .flying = true;
    tick(&mut app, 0.0);
    let mixer = || {
        rodio::mixer::mixer(
            rodio::ChannelCount::new(2).unwrap(),
            rodio::SampleRate::new(44_100).unwrap(),
        )
    };
    let (room, mut bed_out) = mixer();
    let (shots, mut shots_out) = mixer();
    let w = app.world();
    let handles = w.resource::<SoundscapeAssets>();
    let sources = [
        handles.get(MURMUR),
        w.resource::<Stool>().0.clone(),
        handles.get(COUGH),
    ];
    let mut starts = Vec::new();
    let mut levels = Vec::new();
    let mut live = app.world_mut().query_filtered::<
        (Entity, &AudioPlayer, &PlaybackSettings, &Transform), Without<SpatialAudioSink>
    >();
    // Connect the selected, initially silent room, then let its fade-in
    // finish before the first block. Never play into a device.
    for block in 0..=count {
        if block == 1 {
            tick(&mut app, 4.0);
            app.world_mut()
                .get_mut::<PlayerController>(listener)
                .unwrap()
                .flying = !enter;
        }
        if block > 0 {
            app.world_mut().resource_mut::<AudioActivity>().busy = speech && block <= 60;
            tick(&mut app, 0.05);
        }
        let w = app.world_mut();
        let mut sinks = Vec::new();
        for (entity, player, settings, origin) in live.iter(w) {
            let Some(part) = sources.iter().position(|h| *h == player.0) else {
                continue;
            };
            starts.push((part, block));
            assert!(origin.translation.distance(source()) < 0.001);
            assert!(settings.spatial && !settings.muted && !settings.paused);
            assert_eq!(settings.speed, 1.0);
            let scale = settings.spatial_scale.unwrap().0;
            let head = at + Vec3::Y * crate::controller::EYE_OFFSET;
            let ears = SpatialListener::new(0.18);
            let spatial = rodio::SpatialPlayer::connect_new(
                if part == 0 { &room } else { &shots },
                (origin.translation * scale).to_array(),
                ((head + ears.left_ear_offset) * scale).to_array(),
                ((head + ears.right_ear_offset) * scale).to_array(),
            );
            let clip = w
                .resource::<Assets<AudioSource>>()
                .get(&player.0)
                .unwrap()
                .decoder();
            if part == 0 {
                assert!(matches!(settings.mode, PlaybackMode::Loop));
                spatial.append(clip.repeat_infinite());
            } else {
                assert!(matches!(settings.mode, PlaybackMode::Despawn));
                spatial.append(clip);
            }
            let mut sink = SpatialAudioSink::new(spatial);
            sink.set_speed(settings.speed);
            sink.set_volume(settings.volume);
            sinks.push((entity, sink));
        }
        for (e, sink) in sinks {
            w.entity_mut(e).insert(sink);
        }
        if block == 0 {
            continue;
        }
        let mut power = Level::default();
        for _ in 0..4410 {
            // 50 ms, both ears
            let bed = bed_out.next().unwrap();
            let shot = shots_out.next().unwrap_or_default();
            assert!((bed + shot).abs() < 1.0);
            power.room += bed * bed;
            power.shots += shot * shot;
        }
        levels.push(Level {
            room: (power.room / 4410.0).sqrt(),
            shots: (power.shots / 4410.0).sqrt(),
        });
    }
    let mut expected = vec![(0, 0)];
    if enter {
        expected.extend([(1, 1), (2, 26)]);
    }
    assert_eq!(
        starts, expected,
        "exactly one continuous room and one of each interruption"
    );
    levels
}

#[test]
fn stereo_murmur_at_twenty_metres_three_second_hush_scrape_cough_and_recovery() {
    assert!((LANE.distance(DOOR.as_vec3()) - 20.0).abs() < 0.02);
    let control = record(NEAR, false, false, 142);
    let far = record(LANE, false, false, 20);
    let mix = record(NEAR, true, false, 142);
    let speech = record(NEAR, true, true, 142);
    let ratio = |i: usize| mix[i].room / control[i].room;
    let peak = |take: &[Level]| take.iter().map(|b| b.shots).fold(0.0, f32::max);
    let scrape = peak(&mix[6..20]);
    let cough = peak(&mix[25..55]);
    let spill = far[15].room / control[15].room;
    println!(
        "#99 RMS near {:.6}, 20 m {:.6}, scrape {scrape:.6}, cough {cough:.6}",
        control[15].room, far[15].room
    );
    for i in [0, 2, 10, 20, 59, 61, 72, 99, 140] {
        println!(
            "#99 {:.2}s murmur {:.4} under speech {:.4}",
            i as f32 * 0.05,
            ratio(i),
            speech[i].room / control[i].room
        );
    }
    assert!(far[15].room > 0.00001 && (0.12..0.21).contains(&spill));
    assert!(control.iter().all(|b| b.shots == 0.0));
    assert!(ratio(0) > ratio(2) && ratio(2) > ratio(10));
    assert!((10..60).all(|i| (0.098..0.111).contains(&ratio(i))));
    assert!((0.18..0.40).contains(&ratio(61)));
    assert!((0.64..0.82).contains(&ratio(72)));
    assert!((1.05..1.11).contains(&ratio(99)));
    assert!((0.996..1.005).contains(&ratio(140)));
    assert_eq!(peak(&mix[..6]), 0.0);
    assert!(scrape > 0.005 && cough > 0.001);
    assert!(peak(&mix[21..25]) < 0.00001 && peak(&mix[56..]) == 0.0);
    assert!((0.14..0.16).contains(&(peak(&speech[6..20]) / scrape)));
    assert!((0.07..0.09).contains(&(peak(&speech[25..55]) / cough)));
    assert!((0.055..0.065).contains(&(speech[40].room / mix[40].room)));
    assert!((speech[140].room / control[140].room - 1.0).abs() < 0.01);
}
