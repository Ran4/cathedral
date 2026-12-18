use super::*;
use crate::smart_actors::model::vec3_from_sim;
use bevy::audio::{Decodable, PlaybackMode, Source, SpatialListener};
use cathedral_sim::WorldClock;
use std::time::Duration;

fn decode(clip: Clip) -> Vec<f32> {
    let source = AudioSource {
        bytes: clip.render().into(),
    };
    assert!(source.bytes.as_ref() == clip.render(), "repeatable PCM");
    let decoder = source.decoder();
    assert_eq!(decoder.channels().get(), 1);
    assert_eq!(decoder.sample_rate().get(), 22_050);
    let pcm: Vec<_> = decoder.collect();
    assert_eq!(pcm.len() as f64 / 22_050.0, clip.seconds());
    assert!(pcm.iter().all(|s| s.abs() < 0.85));
    pcm
}

fn window(pcm: &[f32], from_ms: usize, to_ms: usize) -> &[f32] {
    &pcm[from_ms * 22_050 / 1000..to_ms * 22_050 / 1000]
}

fn rms(pcm: &[f32]) -> f32 {
    (pcm.iter().map(|s| s * s).sum::<f32>() / pcm.len() as f32).sqrt()
}

fn amplitude(pcm: &[f32], hz: f32) -> f32 {
    let step = Vec2::from_angle(std::f32::consts::TAU * hz / 22_050.0);
    let mut phase = Vec2::X;
    let mut sum = Vec2::ZERO;
    for &s in pcm {
        sum += phase * s;
        phase = step.rotate(phase);
    }
    2.0 * sum.length() / pcm.len() as f32
}

#[test]
fn two_decoded_crows_have_four_syllables_and_a_long_falling_note() {
    for (clip, ms, cries, gaps, tail) in [
        (
            Clip::Low,
            2200,
            [(70, 448.), (285, 500.), (540, 622.), (1230, 552.)],
            [212, 408, 744],
            (1990, 392.),
        ),
        (
            Clip::High,
            1820,
            [(50, 534.), (230, 598.), (415, 759.), (980, 689.)],
            [162, 336, 568],
            (1600, 520.),
        ),
    ] {
        let pcm = decode(clip);
        assert_eq!(pcm.len(), ms * 22_050 / 1000);
        assert!((0.18..0.5).contains(&rms(&pcm)));
        for start in gaps {
            assert_eq!(rms(window(&pcm, start, start + 8)), 0.0);
        }
        for (start, hz) in cries {
            let syllable = window(&pcm, start, start + 24);
            assert!(amplitude(syllable, hz) > 0.11, "{hz} Hz at {start} ms");
            assert!(
                amplitude(syllable, 2.0 * hz) > 0.06,
                "overtone at {start} ms"
            );
        }
        let end = window(&pcm, tail.0, tail.0 + 24);
        assert!(amplitude(end, tail.1) > 0.12);
        assert!(amplitude(end, cries[3].1) < 0.07);
        assert_eq!(rms(window(&pcm, ms - 20, ms)), 0.0);
    }
}

#[test]
fn decoded_reply_has_a_wooden_rattle_a_duller_shoe_and_one_cut_off_cluck() {
    let pcm = decode(Clip::Reply);
    for (from, to) in [(0, 140), (500, 760), (1070, 1190), (1440, 1700)] {
        assert_eq!(rms(window(&pcm, from, to)), 0.0, "{from}–{to} ms");
    }
    let shutter = window(&pcm, 145, 195);
    let shoe = window(&pcm, 765, 815);
    let cluck = window(&pcm, 1270, 1294);
    assert!(amplitude(shutter, 279.) > 0.18 && amplitude(shutter, 723.) > 0.06);
    assert!(amplitude(shoe, 113.) > 0.18 && amplitude(shoe, 723.) < 0.04);
    assert!(rms(window(&pcm, 215, 235)) > 0.07, "latch");
    assert!(rms(window(&pcm, 825, 845)) > 0.07, "sole");
    assert!(amplitude(cluck, 796.) > 0.14);
    assert!(amplitude(window(&pcm, 1360, 1390), 796.) < 0.08);
}

// Use the shipped projection and the same start as default_config.ron.
// Midnight after day 2 is 2,550 real seconds in. Only the audio systems
// run here, with no residents, routes, save files, window or audio device.
const MIDNIGHT: f64 = 2550.0;
const EARLY: f64 = MIDNIGHT + 400.0;

fn city_clock() -> WorldClock {
    WorldClock::new(3600.0, Office::Dayspring, 2, 0.05)
}

fn landmarks() -> [Vec3; 5] {
    let nav = cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    [
        "The Bellstand",
        "The Wool Gate",
        "Malt Passage",
        "Reed Cistern",
        "The Stone Gate",
    ]
    .map(|name| vec3_from_sim(nav.node_point(nav.place(name).unwrap().node)))
}

fn scene(listener: Vec3) -> (App, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<AudioActivity>()
        .init_resource::<Assets<AudioSource>>()
        .add_message::<WorldLoaded>()
        .add_systems(
            Update,
            (schedule, update_playing_one_shots).chain_ignore_deferred(),
        );
    let player = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            Transform::from_translation(listener),
        ))
        .id();
    (app, player)
}

// Return the one newly scheduled player. The caller either takes it out
// of the scene for inspection or gives it an in-memory spatial sink.
fn tick(app: &mut App, clock: WorldClock, elapsed: f64) -> Option<Entity> {
    let t = clock.at(elapsed);
    app.insert_resource(WorldClockState {
        present: true,
        day: t.day,
        fraction: t.fraction,
        weekday: t.weekday,
        office: t.office,
        brightness: clock.brightness(elapsed),
        scale: clock.scale(),
        seconds_per_day: clock.seconds_per_day(),
    });
    app.world_mut()
        .resource_mut::<Time>()
        .advance_to(Duration::from_secs_f64(elapsed));
    app.update();
    let mut query = app
        .world_mut()
        .query_filtered::<Entity, (With<PlayingSoundscapeOneShot>, Without<SpatialAudioSink>)>();
    let mut pending = query.iter(app.world());
    let first = pending.next();
    assert!(pending.next().is_none(), "multiple starts at {t:?}");
    first
}

fn inspect(app: &mut App, id: Entity, yard: usize, expected: Clip) -> AssetId<AudioSource> {
    let world = app.world();
    let at = world.get::<Transform>(id).unwrap().translation;
    assert_eq!(at, HEN_YARD_ANCHORS[yard]);
    let bed = STATIC_EMITTERS
        .iter()
        .find(|e| e.sound == SoundscapeSound::HensInYard && e.position == at)
        .unwrap();
    let clock = world.resource::<WorldClockState>();
    assert_eq!(clock.office, Office::Watch);
    assert!(!schedule_is_active(bed.schedule, Some(clock)));
    let handle = world.get::<AudioPlayer>(id).unwrap().0.id();
    let clip = world.resource::<Assets<AudioSource>>().get(handle).unwrap();
    assert!(clip.bytes.as_ref() == expected.render(), "yard {yard}");
    app.world_mut().despawn(id);
    handle
}

#[test]
fn each_watch_reaches_all_five_hen_yards_once_before_kindling_across_midnight() {
    let clock = city_clock();
    let ears = landmarks();
    let (mut app, listener) = scene(ears[2]);
    let mut mornings = Vec::new();
    assert!(tick(&mut app, clock, 0.0).is_none());
    for day in [6, 7] {
        let midnight = MIDNIGHT + f64::from(day - 3) * 3600.0;
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation = ears[2];
        for offset in [-1.0, 0.0, 300.0, 399.95] {
            assert!(tick(&mut app, clock, midnight + offset).is_none());
        }
        let early = midnight + 400.0;
        let t = clock.at(early);
        assert_eq!((t.day, t.hour_minute()), (i64::from(day), (2, 40)));
        let cock = tick(&mut app, clock, early).unwrap();
        let malt = inspect(&mut app, cock, 2, Clip::Low);
        assert!(tick(&mut app, clock, early).is_none(), "paused");
        assert!(tick(&mut app, clock, early + 2.19).is_none());
        let reply = tick(&mut app, clock, early + 2.20).unwrap();
        inspect(&mut app, reply, 2, Clip::Reply);
        assert!(tick(&mut app, clock, early + 4.0).is_none());

        // Stand at each shipped landmark for its whole five-minute slot.
        // Sample six game seconds at a time, independently of the jitter.
        let mut morning = Vec::new();
        for (slot, yard) in [3, 0, 2, 4, 1].into_iter().enumerate() {
            let ear = ears[yard];
            assert!(HEN_YARD_ANCHORS[yard].distance(ear) < 85.0);
            app.world_mut()
                .get_mut::<Transform>(listener)
                .unwrap()
                .translation = ear;
            let start = midnight + 687.5 + slot as f64 * 12.5;
            for frame in 0..50 {
                let elapsed = start + f64::from(frame) * 0.25;
                let Some(id) = tick(&mut app, clock, elapsed) else {
                    continue;
                };
                assert!(elapsed - start <= 5.0);
                let voice = if slot % 2 == 0 { Clip::Low } else { Clip::High };
                let handle = inspect(&mut app, id, yard, voice);
                if yard == 2 {
                    assert_eq!(handle, malt, "the same bird again");
                }
                morning.push((elapsed - midnight) * 24.0);
            }
            assert_eq!(morning.len(), slot + 1, "day {day}, yard {yard}");
        }
        assert!(morning.windows(2).all(|pair| pair[1] - pair[0] >= 180.0));
        assert!(morning[0] >= 16_500.0 && morning[4] <= 17_820.0);
        assert!(tick(&mut app, clock, midnight + 750.0).is_none());
        assert_eq!(
            app.world().resource::<WorldClockState>().office,
            Office::Kindling
        );
        let times: Vec<_> = morning
            .iter()
            .map(|&s| {
                let s = s as u32;
                format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
            })
            .collect();
        eprintln!(
            "Day {day}, 02:40 at Malt Passage, dawn calls at {}",
            times.join(", ")
        );
        mornings.push(morning);
    }
    assert_ne!(mornings[0], mornings[1]);
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 3);
}

#[test]
fn late_join_load_and_clock_gaps_do_not_replay_a_crow_or_leave_a_reply() {
    let clock = city_clock();
    let (mut app, _) = scene(HEN_YARD_ANCHORS[2]);
    app.update(); // no clock
    app.insert_resource(WorldClockState::default());
    app.update(); // still waiting for the first projection
    assert!(tick(&mut app, clock, EARLY + 0.5).is_none());
    assert!(tick(&mut app, clock, EARLY + 2.8).is_none());
    assert!(app.world().resource::<Assets<AudioSource>>().is_empty());

    let tomorrow = EARLY + 3600.0;
    assert!(tick(&mut app, clock, tomorrow - 0.05).is_none());
    let cock = tick(&mut app, clock, tomorrow + 0.05).unwrap();
    inspect(&mut app, cock, 2, Clip::Low);
    app.world_mut().write_message(WorldLoaded);
    assert!(tick(&mut app, clock, tomorrow + 0.2).is_none());
    assert!(tick(&mut app, clock, tomorrow + 2.3).is_none());
    // At 04:54 all four earlier turns have gone by and none is owed.
    assert!(tick(&mut app, clock, tomorrow + 335.0).is_none());
    assert!(tick(&mut app, clock, tomorrow + 350.0).is_none());
    assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 1);
}

#[test]
fn range_is_three_dimensional_and_turning_up_the_clock_does_not_rush_the_reply() {
    let yard = HEN_YARD_ANCHORS[2];
    let clock = city_clock();
    let (mut app, listener) = scene(yard + Vec3::Y * 250.1);
    assert!(tick(&mut app, clock, EARLY).is_none());
    app.world_mut()
        .get_mut::<Transform>(listener)
        .unwrap()
        .translation = yard + Vec3::X * 160.1;
    assert!(tick(&mut app, clock, EARLY + 0.1).is_none());
    assert!(tick(&mut app, clock, EARLY + 2.2).is_none());
    assert!(app.world().resource::<Assets<AudioSource>>().is_empty());

    let tomorrow = EARLY + 3600.0;
    app.world_mut()
        .get_mut::<Transform>(listener)
        .unwrap()
        .translation = yard + Vec3::X * 250.0;
    let cock = tick(&mut app, clock, tomorrow).unwrap();
    inspect(&mut app, cock, 2, Clip::Low);
    app.world_mut()
        .get_mut::<Transform>(listener)
        .unwrap()
        .translation = yard + Vec3::X * 160.0;
    let fast = clock.with_scale(tomorrow, 60.0);
    assert!(tick(&mut app, fast, tomorrow + 2.15).is_none());
    let reply = tick(&mut app, fast, tomorrow + 2.2).unwrap();
    inspect(&mut app, reply, 2, Clip::Reply);
    assert!(tick(&mut app, fast, tomorrow + 4.0).is_none());
}

#[test]
fn at_sixty_times_speed_a_single_poll_can_cross_the_entire_wrong_minute() {
    let (mut app, _) = scene(HEN_YARD_ANCHORS[2]);
    let start = EARLY - 0.10;
    let clock = city_clock().with_scale(start, 60.0);
    // 02:39:57.6 -> 02:41:09.6. No reading in the intended minute.
    assert!(tick(&mut app, clock, start).is_none());
    let cock = tick(&mut app, clock, start + 0.05).unwrap();
    inspect(&mut app, cock, 2, Clip::Low);
    let mut heard = Vec::new();
    for frame in 2..=120 {
        let elapsed = start + f64::from(frame) * 0.05;
        if let Some(id) = tick(&mut app, clock, elapsed) {
            heard.push(frame);
            let clip = if frame < 90 { Clip::Reply } else { Clip::Low };
            inspect(&mut app, id, 2, clip);
        }
    }
    // Malt calls in turn. Its neighbour at the Stone Gate would now
    // overlap it, and there is no backlog on entering Kindling.
    assert_eq!(heard.len(), 2);
    assert!((45..=46).contains(&heard[0]));
    assert!((104..=107).contains(&heard[1]));
    assert_eq!(
        app.world().resource::<WorldClockState>().office,
        Office::Kindling
    );
}

// Follow the whole 02:40 exchange through Bevy's normal one-shot gains
// and Rodio's spatial player. Read stereo RMS in 50 ms blocks instead of
// opening the output device. Both players feed the same continuous mixer.
fn exchange(ear: Vec3, speech: std::ops::Range<usize>) -> Vec<Vec2> {
    let (mut app, _) = scene(ear);
    let clock = city_clock();
    assert!(tick(&mut app, clock, EARLY - 0.05).is_none());
    let head = ear + crate::controller::EYE_OFFSET * Vec3::Y;
    let ears = SpatialListener::new(0.18);
    let (mixer, mut output) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let mut starts = Vec::new();
    let mut levels = Vec::new();
    for block in 0..84 {
        app.world_mut().resource_mut::<AudioActivity>().busy = speech.contains(&block);
        if let Some(id) = tick(&mut app, clock, EARLY + block as f64 * 0.05) {
            starts.push(block);
            let world = app.world();
            let at = world.get::<Transform>(id).unwrap().translation;
            assert_eq!(at, Vec3::new(148.625, 1.0, 39.375));
            let handle = &world.get::<AudioPlayer>(id).unwrap().0;
            let clip = world.resource::<Assets<AudioSource>>().get(handle).unwrap();
            let settings = world.get::<PlaybackSettings>(id).unwrap();
            assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
            assert!(!settings.paused && !settings.muted);
            let scale = settings.spatial_scale.unwrap().0;
            let player = rodio::SpatialPlayer::connect_new(
                &mixer,
                (at * scale).to_array(),
                ((head + ears.left_ear_offset) * scale).to_array(),
                ((head + ears.right_ear_offset) * scale).to_array(),
            );
            player.append(clip.decoder());
            let mut sink = SpatialAudioSink::new(player);
            sink.set_speed(settings.speed);
            sink.set_volume(settings.volume);
            app.world_mut().entity_mut(id).insert(sink);
        }
        let mut power = Vec2::ZERO;
        for _ in 0..2205 {
            let frame = Vec2::new(output.next().unwrap(), output.next().unwrap());
            assert!(frame.abs().max_element() < 0.65);
            power += frame * frame;
        }
        levels.push(Vec2::new(power.x.sqrt(), power.y.sqrt()) / 2205.0_f32.sqrt());
    }
    assert_eq!(starts, [0, 44]);
    let mut sinks = app.world_mut().query::<&SpatialAudioSink>();
    assert!(sinks.iter(app.world()).all(|sink| sink.empty()));
    levels
}

#[test]
fn malt_passage_navigation_point_hears_crow_shutter_shoe_cluck_then_silence() {
    let passage = landmarks()[2];
    let distance = passage.distance(HEN_YARD_ANCHORS[2]);
    assert!((81.0..82.0).contains(&distance));
    let mix = exchange(passage, 0..0);
    // Blocks beginning 1.20, 2.35, 2.95 and 3.45 seconds after the call.
    let levels = [24, 47, 59, 69].map(|i| mix[i].length());
    eprintln!(
        "Malt Passage {passage:?}, {distance:.2} m from yard 2, stereo RMS (crow, shutter, shoe, cluck) {levels:?}"
    );
    assert!(levels[0] > 0.015);
    assert!(levels[1..].iter().all(|&level| level > 0.005));
    for span in [44..46, 55..59, 66..67, 74..84] {
        assert!(mix[span].iter().all(|&v| v == Vec2::ZERO));
    }
}

#[test]
fn spatial_mix_pans_attenuates_and_ducks_both_players_then_recovers() {
    let yard = HEN_YARD_ANCHORS[2];
    let ear = yard + Vec3::X * 4.0;
    let near = exchange(ear, 0..0);
    let other = exchange(yard - Vec3::X * 4.0, 0..0);
    let far = exchange(yard + Vec3::X * 155.0, 0..0);
    let busy = exchange(ear, 0..84);
    for block in [24, 47, 59, 69] {
        let level = near[block];
        assert!((level.x - level.y).abs() > 0.025);
        assert!(level.distance(other[block].yx()) < 0.001);
        let falloff = far[block].length() / level.length();
        let expected = if block == 24 { 0.041 } else { 0.017 };
        assert!((falloff - expected).abs() < 0.002);
        assert!((busy[block].length() / level.length() - 0.16).abs() < 0.005);
    }
    let speech = exchange(ear, 6..20);
    let ratio = |block: usize| speech[block].length() / near[block].length();
    assert!((0.99..1.01).contains(&ratio(2)));
    assert!((0.55..0.85).contains(&ratio(6)), "attack");
    assert!((0.15..0.19).contains(&ratio(16)), "duck");
    assert!((0.18..0.35).contains(&ratio(20)), "release");
    assert!((0.65..0.85).contains(&ratio(32)));
    assert!((0.99..1.01).contains(&ratio(47)), "reply");
}
