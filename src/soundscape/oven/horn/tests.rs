//! Use the shipped day 2 Dayspring clock and the real oven shift. Attach
//! audio systems explicitly so the tests never install an output device.

use super::*;
use crate::{
    controller::EYE_OFFSET,
    scene::nave::tests::{clock, projection},
    smart_actors::model::vec3_from_sim,
};
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use std::time::Duration;

// Day 3 at 04:30 and 06:30, in elapsed seconds from day 2 at 07:00.
const HOT: f64 = 3225.0;
const OUT: f64 = 3525.0;

fn scene(at: Vec3) -> (App, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<Assets<AudioSource>>()
        .add_plugins(SoundscapePlugin)
        .add_systems(Update, update_playing_one_shots);
    super::install(&mut app);
    let player = app
        .world_mut()
        .spawn((PlayerController::default(), Transform::from_translation(at)))
        .id();
    (app, player)
}

fn frame(app: &mut App, elapsed: f64, reading: WorldClockState) -> Option<Entity> {
    app.insert_resource(reading);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_to(Duration::from_secs_f64(elapsed));
    app.update();
    let world = app.world_mut();
    let mut horns = world.query_filtered::<Entity, With<Call>>();
    let mut live = horns.iter(world);
    let first = live.next();
    assert!(live.next().is_none(), "multiple horns at {reading:?}");
    first
}

fn tick(app: &mut App, elapsed: f64) -> Option<Entity> {
    frame(app, elapsed, projection(clock(), elapsed))
}

fn source(world: &World, id: Entity) -> &AudioSource {
    let handle = &world.get::<AudioPlayer>(id).unwrap().0;
    world.resource::<Assets<AudioSource>>().get(handle).unwrap()
}

fn navigation() -> cathedral_sim::NavData {
    cathedral_sim::NavData::from_parts(
        include_str!("../../../../assets/world/navigation.json"),
        include_bytes!("../../../../assets/world/navigation.bin"),
    )
    .unwrap()
}

#[test]
fn both_calls_at_ansels_door_on_all_six_baking_days() {
    let nav = navigation();
    let door = nav.door("omb_i0363").unwrap();
    assert_eq!((door.edge, door.node), (3, 3497));
    let at = vec3_from_sim(nav.node_point(door.node));
    let (mut app, _) = scene(at);
    assert!(tick(&mut app, 0.0).is_none());
    for day in 3..=9 {
        let day_offset = (day - 3) as f64 * clock().seconds_per_day();
        for (start, hour, call) in [(HOT, 4, Call::BringDough), (OUT, 6, Call::LoavesOut)] {
            let now = start + day_offset;
            let t = clock().at(now);
            assert_eq!((t.day, t.hour_minute()), (day, (hour, 30)));
            assert!(tick(&mut app, now - 0.001).is_none(), "early on day {day}");
            let id = tick(&mut app, now);
            if t.weekday == Weekday::Bellday {
                assert_eq!(day, 7);
                assert!(id.is_none());
            } else {
                let id = id.unwrap();
                let world = app.world();
                assert_eq!(world.get::<Call>(id), Some(&call));
                let origin = world.get::<Transform>(id).unwrap().translation;
                assert_eq!(origin.xz(), at.xz());
                assert_eq!(origin.y, 1.2);
                assert_eq!(
                    world
                        .get::<PlayingSoundscapeOneShot>(id)
                        .unwrap()
                        .spawned_at,
                    now
                );
                app.world_mut().despawn(id);
            }
            assert!(tick(&mut app, now).is_none(), "paused");
            assert!(tick(&mut app, now + 0.05).is_none(), "repeated");
        }
    }
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 2);
}

#[test]
fn one_fast_poll_can_cross_each_whole_minute_even_on_a_rate_change() {
    let (mut app, _) = scene(COMMON_OVEN);
    let start = HOT - 0.10;
    let fast = clock().with_scale(start, 60.0);
    for (before, hour, call) in [
        (start, 4, Call::BringDough),
        (start + 5.0, 6, Call::LoavesOut),
    ] {
        // 04:29:57.6 to 04:31:09.6, then the equivalent crossing at 06:30.
        let now = before + 0.05;
        assert!(frame(&mut app, before, projection(fast, before)).is_none());
        let changed = if hour == 6 {
            fast.with_scale(now, 1.0)
        } else {
            fast
        };
        assert_eq!(changed.at(now).hour_minute(), (hour, 31));
        let id = frame(&mut app, now, projection(changed, now)).unwrap();
        assert_eq!(app.world().get::<Call>(id), Some(&call));
        assert_eq!(app.world().get::<PlaybackSettings>(id).unwrap().speed, 1.0);
        app.world_mut().despawn(id);
    }
}

#[test]
fn first_reading_skips_rewinds_and_loads_never_replay_the_horn() {
    let (mut app, _) = scene(COMMON_OVEN);
    app.update(); // no clock resource
    app.insert_resource(WorldClockState::default());
    app.update(); // no projection yet
    assert!(tick(&mut app, HOT).is_none());
    assert!(tick(&mut app, HOT + 0.05).is_none());
    assert!(tick(&mut app, OUT + 0.05).is_none(), "two-hour skip");
    let tomorrow = HOT + clock().seconds_per_day();
    assert!(tick(&mut app, tomorrow - 0.05).is_none());
    let old = tick(&mut app, tomorrow).unwrap();
    // Load in the middle of a note, exactly at the other call.
    app.world_mut().write_message(WorldLoaded);
    let read = |app: &mut App, dt, town| frame(app, tomorrow + dt, projection(clock(), town));
    assert!(read(&mut app, 0.2, OUT).is_none());
    assert!(app.world().get::<AudioPlayer>(old).is_none());
    assert!(read(&mut app, 0.3, OUT + 0.05).is_none());
    app.world_mut().write_message(WorldLoaded);
    assert!(read(&mut app, 0.4, HOT - 0.05).is_none());
    let new = read(&mut app, 0.45, HOT).unwrap();
    app.world_mut().despawn(new);
    assert!(read(&mut app, 0.5, HOT - 0.05).is_none());
    assert!(read(&mut app, 0.55, HOT).is_none(), "rewound");
    assert!(read(&mut app, 0.6, OUT - 0.05).is_none());
    assert!(frame(&mut app, tomorrow + 0.7, WorldClockState::default()).is_none());
    assert!(read(&mut app, 0.8, OUT).is_none(), "clock gap");
    assert!(frame(&mut app, tomorrow + 0.9, WorldClockState::default()).is_none());
    assert!(read(&mut app, 1.0, HOT - 0.05).is_none());
    assert!(
        read(&mut app, 1.05, HOT).is_none(),
        "rewind during clock gap"
    );
    app.world_mut().write_message(WorldLoaded);
    assert!(read(&mut app, 1.1, OUT - 0.05).is_none());
    app.world_mut().write_message(WorldLoaded);
    assert!(read(&mut app, 1.15, OUT).is_none(), "load across the edge");
}

#[test]
fn each_signal_is_consumed_at_the_three_dimensional_range_limit() {
    for offset in [Vec3::X, Vec3::Y] {
        let (mut app, player) = scene(COMMON_OVEN + offset * 180.1);
        for at in [HOT, OUT] {
            assert!(tick(&mut app, at - 0.05).is_none());
            assert!(tick(&mut app, at).is_none());
        }
        assert!(app.world().resource::<Assets<AudioSource>>().is_empty());
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation = COMMON_OVEN + offset * 180.0;
        assert!(tick(&mut app, OUT + 0.05).is_none(), "late arrival");
        for at in [HOT, OUT] {
            let now = at + clock().seconds_per_day();
            assert!(tick(&mut app, now - 0.05).is_none());
            let id = tick(&mut app, now).unwrap();
            let settings = app.world().get::<PlaybackSettings>(id).unwrap();
            assert_eq!(settings.spatial_scale.unwrap().0, spatial_scale(180.0).0);
            app.world_mut().despawn(id);
        }
    }
}

#[test]
fn cold_or_relocated_work_cannot_move_or_defer_a_call() {
    let (mut app, _) = scene(COMMON_OVEN);
    for (at, active, position) in [(HOT, false, COMMON_OVEN), (OUT, true, WICKMARKET)] {
        assert!(tick(&mut app, at - 0.05).is_none());
        app.world_mut().write_message(SoundscapeCue::WorkActivity {
            kind: WorkActivityKind::Baking,
            active,
            position,
        });
        assert!(tick(&mut app, at).is_none());
        assert_eq!(*app.world().resource::<OvenFire>(), OvenFire::Cold);
        app.world_mut().write_message(SoundscapeCue::WorkActivity {
            kind: WorkActivityKind::Baking,
            active: true,
            position: COMMON_OVEN,
        });
        assert!(tick(&mut app, at + 0.05).is_none());
    }
}

#[test]
fn shared_starts_keep_the_iron_kneading_flour_sack_and_wool_gate_crow() {
    let (mut app, _) = scene(COMMON_OVEN);
    let mut handles: HashMap<_, _> = ALL_SOUNDS
        .into_iter()
        .map(|s| (s, Handle::default()))
        .collect();
    for sound in [SoundscapeSound::DoughKneading, SoundscapeSound::FlourSack] {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(sound.asset_path());
        let handle = app
            .world_mut()
            .resource_mut::<Assets<AudioSource>>()
            .add(AudioSource {
                bytes: std::fs::read(file).unwrap().into(),
            });
        handles.insert(sound, handle);
    }
    app.insert_resource(SoundscapeAssets(handles))
        .add_systems(Startup, prepare_scrape)
        .add_systems(Update, scrape.after(tend))
        .add_systems(
            Update,
            (
                schedule_clock_sounds
                    .after(project_well_mechanism_activity)
                    .before(schedule_curfew_bell),
                cockcrow::schedule,
                spawn_due_sounds,
                update_virtualized_loops,
            )
                .chain_ignore_deferred()
                .before_ignore_deferred(discard_muted_sounds),
        );

    // Let the first opening coincide exactly with the 04:30 call.
    assert!(tick(&mut app, HOT - WARM_UP_S).is_none());
    assert!(tick(&mut app, HOT - 0.05).is_none());
    let long = tick(&mut app, HOT).unwrap();
    let mut players = app
        .world_mut()
        .query::<(Entity, &AudioPlayer, &Transform, &PlaybackSettings)>();
    let world = app.world();
    let assets = world.resource::<SoundscapeAssets>();
    let sack = assets.get(SoundscapeSound::FlourSack);
    let mut local = |handle: &Handle<AudioSource>| {
        let mut found = players.iter(world).filter(|(_, p, _, _)| &p.0 == handle);
        let (id, _, pos, settings) = found.next().unwrap();
        assert_eq!(pos.translation, COMMON_OVEN);
        assert_eq!(settings.spatial_scale.unwrap().0, spatial_scale(20.0).0);
        assert!(found.next().is_none());
        id
    };
    local(&sack);
    local(&assets.get(SoundscapeSound::DoughKneading));
    let iron = local(&world.resource::<IronScrape>().0);
    assert_eq!(world.get::<Call>(long), Some(&Call::BringDough));
    assert_eq!(*world.resource::<OvenFire>(), OvenFire::Open(HOT));
    let (mixer, output) = stereo_mixer();
    let _sinks = [long, iron].map(|id| spatial_sink(world, id, COMMON_OVEN, &mixer));
    let peak = output.take(2 * 44_100).map(f32::abs).fold(0.0, f32::max);
    assert!((0.25..1.0).contains(&peak), "horn and iron peak {peak}");
    eprintln!("04:30 horn and iron at Ansel's door, stereo peak {peak:.4}");

    // The existing Wool Gate yard has the last turn at 04:55–04:57.
    for i in 0..=20 {
        assert!(tick(&mut app, HOT + 62.5 + f64::from(i) * 0.25).is_none());
    }
    let mut shots = app
        .world_mut()
        .query_filtered::<(&Name, &Transform), With<PlayingSoundscapeOneShot>>();
    let yards: Vec<_> = shots
        .iter(app.world())
        .filter(|(name, _)| name.as_str() == "Hen yard cockcrow")
        .map(|(_, pos)| pos.translation)
        .collect();
    assert_eq!(yards, [HEN_YARD_ANCHORS[1]]);

    // A real work start queues a sack in the same frame as the pair.
    assert!(tick(&mut app, OUT - 0.05).is_none());
    app.world_mut().write_message(SoundscapeCue::WorkActivity {
        kind: WorkActivityKind::Baking,
        active: true,
        position: COMMON_OVEN,
    });
    let pair = tick(&mut app, OUT).unwrap();
    assert_eq!(app.world().get::<Call>(pair), Some(&Call::LoavesOut));
    assert_eq!(
        players
            .iter(app.world())
            .filter(|(_, p, _, _)| p.0 == sack)
            .count(),
        1
    );
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

fn amplitude(samples: &[f32], hz: f32) -> f32 {
    let step = Vec2::from_angle(std::f32::consts::TAU * hz / 22_050.0);
    let mut phase = Vec2::X;
    let mut sum = Vec2::ZERO;
    for &s in samples {
        sum += phase * s;
        phase = step.rotate(phase);
    }
    2.0 * sum.length() / samples.len() as f32
}

#[test]
fn decoded_players_have_one_long_blat_then_two_short_blats_with_a_breath() {
    let (mut app, _) = scene(COMMON_OVEN);
    for (at, call, length_ms) in [(HOT, Call::BringDough, 2200), (OUT, Call::LoavesOut, 1400)] {
        assert!(tick(&mut app, at - 0.05).is_none());
        let id = tick(&mut app, at).unwrap();
        let clip = source(app.world(), id);
        assert!(
            clip.bytes.as_ref() == recording(call),
            "repeatable {call:?}"
        );
        let decoder = clip.decoder();
        assert_eq!(
            (decoder.channels().get(), decoder.sample_rate().get()),
            (1, 22_050)
        );
        let pcm: Vec<_> = decoder.collect();
        let ms = |n: usize| n * 22_050 / 1000;
        assert_eq!(pcm.len(), ms(length_ms));
        assert!(pcm.iter().all(|s| s.abs() < 0.81));
        let notes: &[(usize, usize, f32)] = match call {
            Call::BringDough => &[(0, 2140, 174.0)],
            Call::LoavesOut => &[(0, 460, 177.0), (760, 1320, 172.0)],
        };
        let mut last = 0;
        for &(from, to, hz) in notes {
            assert!(pcm[ms(last)..=ms(from)].iter().all(|s| *s == 0.0));
            let body = &pcm[ms(from + 50)..ms(to - 80)];
            assert!(body.chunks_exact(ms(50)).all(|w| rms(w) > 0.16));
            let held = &pcm[ms(from + 150)..ms(from + 250)];
            assert!(amplitude(held, hz) > 0.18);
            assert!(amplitude(held, 2.0 * hz) > 0.10);
            assert!(amplitude(held, 3.0 * hz) > 0.05);
            let end = &pcm[ms(to - 100)..ms(to - 30)];
            assert!(
                amplitude(end, hz - 14.0) > amplitude(end, hz),
                "pitch should sag"
            );
            eprintln!("{call:?} {from}–{to} ms, {hz} Hz, RMS {:.4}", rms(body));
            last = to;
        }
        assert!(pcm[ms(last) - 1..].iter().all(|s| *s == 0.0));
        app.world_mut().despawn(id);
    }
}

fn stereo_mixer() -> (rodio::mixer::Mixer, rodio::mixer::MixerSource) {
    rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    )
}

fn spatial_sink(
    world: &World,
    id: Entity,
    at: Vec3,
    mixer: &rodio::mixer::Mixer,
) -> SpatialAudioSink {
    let origin = world.get::<Transform>(id).unwrap().translation;
    let settings = world.get::<PlaybackSettings>(id).unwrap();
    assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
    assert!(!settings.paused && !settings.muted);
    let scale = settings.spatial_scale.unwrap().0;
    let head = at + EYE_OFFSET * Vec3::Y;
    let ears = SpatialListener::new(0.18);
    let player = rodio::SpatialPlayer::connect_new(
        mixer,
        (origin * scale).to_array(),
        ((head + ears.left_ear_offset) * scale).to_array(),
        ((head + ears.right_ear_offset) * scale).to_array(),
    );
    player.append(source(world, id).decoder());
    let mut sink = SpatialAudioSink::new(player);
    sink.set_speed(settings.speed);
    sink.set_volume(settings.volume);
    sink
}

// Read the actual spatial sink in 50 ms blocks. Accelerate the town
// clock after the first sample, leaving the two blasts on audio time.
fn stereo(at: Vec3, start: f64, speech: std::ops::Range<usize>) -> Vec<Vec2> {
    let (mut app, _) = scene(at);
    assert!(tick(&mut app, start - 0.05).is_none());
    app.world_mut().resource_mut::<AudioActivity>().busy = speech.contains(&0);
    let id = tick(&mut app, start).unwrap();
    let (mixer, mut output) = stereo_mixer();
    let sink = spatial_sink(app.world(), id, at, &mixer);
    app.world_mut().entity_mut(id).insert(sink);
    let fast = clock().with_scale(start, 60.0);
    let mut levels = Vec::new();
    for block in 0..46 {
        let now = start + block as f64 * 0.05;
        app.world_mut().resource_mut::<AudioActivity>().busy = speech.contains(&block);
        assert_eq!(frame(&mut app, now, projection(fast, now)), Some(id));
        let mut power = Vec2::ZERO;
        for _ in 0..2205 {
            let sample = Vec2::new(
                output.next().unwrap_or_default(),
                output.next().unwrap_or_default(),
            );
            assert!(sample.abs().max_element() < 0.5);
            power += sample * sample;
        }
        levels.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 2205.0_f32.sqrt());
    }
    assert!(app.world().get::<SpatialAudioSink>(id).unwrap().empty());
    levels
}

#[test]
fn wickmarket_hears_both_signals_with_the_same_gap_at_sixty_times_speed() {
    let nav = navigation();
    let market = vec3_from_sim(nav.node_point(nav.place("The Wickmarket").unwrap().node));
    let distance = market.distance(COMMON_OVEN);
    assert!((109.0..110.0).contains(&distance));
    let long = stereo(market, HOT, 0..0);
    let pair = stereo(market, OUT, 0..0);
    assert!(long[1..40].iter().all(|s| s.length() > 0.004));
    assert!(long[44..].iter().all(|s| *s == Vec2::ZERO));
    for span in [1..7, 17..24] {
        assert!(pair[span].iter().all(|s| s.length() > 0.004));
    }
    for span in [10..15, 27..46] {
        assert!(pair[span].iter().all(|s| *s == Vec2::ZERO));
    }
    eprintln!(
        "Wickmarket {market:?}, {distance:.2} m from oven, stereo RMS {:?}",
        [
            long[20].length(),
            pair[4].length(),
            pair[12].length(),
            pair[20].length()
        ]
    );
}

#[test]
fn spatial_mix_pans_attenuates_and_ducks_then_recovers_during_the_note() {
    let at = COMMON_OVEN + Vec3::X * 4.0;
    let near = stereo(at, HOT, 0..0);
    let opposite = stereo(COMMON_OVEN - Vec3::X * 4.0, HOT, 0..0);
    let far = stereo(COMMON_OVEN + Vec3::X * 180.0, HOT, 0..0);
    let busy = stereo(at, HOT, 0..46);
    let speech = stereo(at, HOT, 6..16);
    let level = near[5];
    assert!(level.length() > 0.10 && (level.x - level.y).abs() > 0.03);
    assert!(level.distance(opposite[5].yx()) < 0.001);
    let falloff = far[5].length() / level.length();
    let duck = busy[5].length() / level.length();
    assert!((0.015..0.017).contains(&falloff));
    assert!((0.155..0.165).contains(&duck));
    let ratio = |i: usize| speech[i].length() / near[i].length();
    assert!((0.99..1.01).contains(&ratio(5)));
    assert!((0.55..0.85).contains(&ratio(6)));
    assert!((0.15..0.19).contains(&ratio(15)));
    assert!((0.18..0.35).contains(&ratio(16)));
    assert!((0.83..0.95).contains(&ratio(38)));
    eprintln!(
        "180 m / 4 m {falloff:.4}, busy {duck:.3}, speech gain {:?}",
        [5, 6, 15, 16, 38].map(ratio)
    );
}
