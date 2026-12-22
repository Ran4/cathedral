//! The iron oven door, its fire and its scrape have one clock. Keep it
//! running in muted games too. Only playback needs an audio device.

use super::*;

mod horn;

const WARM_UP_S: f64 = 10.0;
const OPEN_S: f64 = 5.0;
const REACH_M: f32 = 20.0;

pub(super) fn install(app: &mut App) {
    app.init_resource::<OvenFire>()
        .add_systems(Update, tend.in_set(SoundscapeSet::ProjectActivity));
    if app.is_plugin_added::<AudioPlugin>() {
        horn::install(app);
        app.add_systems(Startup, prepare_scrape)
            .add_systems(Update, scrape.after(tend));
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum OvenFire {
    #[default]
    Cold,
    Banked,
    Open(f64),
}

impl OvenFire {
    /// The iron tips down as it scrapes, then shuts faster than it opened.
    pub(crate) fn opening(self, now: f64) -> f32 {
        let Self::Open(start) = self else { return 0.0 };
        let t = now - start;
        let x = (t / 0.48).min((OPEN_S - t) / 0.28).clamp(0.0, 1.0) as f32;
        x * x * (3.0 - 2.0 * x)
    }
}

#[derive(Default)]
struct Shift {
    day: Option<i64>,
    next: f64,
    turn: u32,
}

fn tend(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    work: Res<WorkSoundState>,
    mut loads: MessageReader<WorldLoaded>,
    mut shift: Local<Shift>,
    mut fire: ResMut<OvenFire>,
) {
    let now = time.elapsed_secs_f64();
    let day = clock
        .as_deref()
        .filter(|clock| {
            // A projected stop (or work at another site) replaces the fallback,
            // just as it does for the kneading loop. The oven's work radius is
            // the one on quern_common_oven in food.json.
            schedule_is_active(EmitterSchedule::Bakehouse, Some(clock))
                && work.0.get(&WorkActivityKind::Baking).is_none_or(|job| {
                    job.active && job.position.xz().distance_squared(COMMON_OVEN.xz()) <= 8.0 * 8.0
                })
        })
        .map(|clock| clock.day);
    if loads.read().count() > 0 || day != shift.day {
        *shift = Shift {
            day,
            next: now + WARM_UP_S,
            turn: 0,
        };
        fire.set_if_neq(if day.is_some() {
            OvenFire::Banked
        } else {
            OvenFire::Cold
        });
        return;
    }
    let Some(day) = day else { return };
    if now >= shift.next {
        // 30–55 s shut, 35–60 s between openings. Start at the observed
        // edge so even a long frame produces just one scrape and a full
        // five seconds of light. Changing bell speed does not speed it up.
        let jitter = unit(stable_hash(&format!("{day}/{}/quern", shift.turn)));
        shift.next = now + OPEN_S + 30.0 + 25.0 * jitter;
        shift.turn += 1;
        *fire = OvenFire::Open(now);
    } else if matches!(*fire, OvenFire::Open(at) if now - at >= OPEN_S) {
        *fire = OvenFire::Banked;
    }
}

#[derive(Resource)]
struct IronScrape(Handle<AudioSource>);

fn prepare_scrape(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    commands.insert_resource(IronScrape(sources.add(AudioSource {
        bytes: Arc::from(iron_wav()),
    })));
}

/// One dry drag on the masonry, then the iron coming to rest. A rough
/// band of friction excites three inharmonic modes of the plate. Generate
/// the mono clip once, outside the audio thread, like the weather stems.
fn iron_wav() -> Vec<u8> {
    use std::f32::consts::TAU;
    const RATE: u32 = 22_050;
    let mut seed = 0x71c8_2635_u32;
    let (mut low, mut high) = (0.0, 0.0);
    let mut samples = Vec::with_capacity(RATE as usize);
    for i in 0..RATE {
        let t = i as f32 / RATE as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        low += 0.10 * (noise - low);
        high += 0.60 * (noise - high);
        let grit = high - low;
        let drag = (t / 0.04).min((0.46 - t) / 0.09).clamp(0.0, 1.0);
        let chatter = 0.7 + 0.3 * (TAU * (13.0 * t + 19.0 * t * t)).sin();
        let ring = |s: f32| {
            (TAU * 337.0 * s).sin()
                + 0.57 * (TAU * 882.0 * s).sin()
                + 0.28 * (TAU * 2073.0 * s).sin()
        };
        let stop = (t - 0.46).max(0.0);
        let impact = (stop * 800.0).min(1.0) * (-13.0 * stop).exp();
        samples.push(
            drag * chatter * (0.48 * grit + 0.07 * ring(t))
                + impact * (0.31 * ring(stop) + 0.22 * grit * (-95.0 * stop).exp()),
        );
    }
    pcm16_wav(&samples, RATE)
}

fn scrape(
    mut commands: Commands,
    fire: Res<OvenFire>,
    clip: Res<IronScrape>,
    player: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    land: Land,
) {
    if !fire.is_changed() {
        return;
    }
    let OvenFire::Open(spawned_at) = *fire else {
        return;
    };
    let Ok(listener) = player.single() else {
        return;
    };
    let oven = land.over(COMMON_OVEN);
    if listener.translation.distance_squared(oven) > REACH_M * REACH_M {
        return;
    }
    let base_gain = 0.82;
    let busy_gain = 0.35;
    let busy = activity.is_some_and(|activity| activity.busy);
    let current_gain = base_gain * if busy { busy_gain } else { 1.0 };
    commands.spawn((
        Name::new("Soundscape: common oven iron"),
        PlayingSoundscapeOneShot {
            spawned_at,
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(clip.0.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(current_gain))
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(REACH_M)),
        Transform::from_translation(oven),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn watch() -> WorldClockState {
        WorldClockState {
            present: true,
            day: 2,
            office: Office::Watch,
            weekday: Weekday::Highmarket,
            fraction: Office::Watch.start_fraction(),
            ..default()
        }
    }

    fn kitchen() -> App {
        let mut app = App::new();
        app.init_resource::<Time>()
            .insert_resource(watch())
            .add_plugins(SoundscapePlugin);
        app
    }

    fn tick(app: &mut App, seconds: f64) -> OvenFire {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f64(seconds));
        app.update();
        *app.world().resource::<OvenFire>()
    }

    #[test]
    fn one_watch_continues_through_kindling_and_stops_at_dayspring() {
        let mut app = kitchen();
        app.world_mut().resource_mut::<WorldClockState>().present = false;
        assert_eq!(tick(&mut app, 0.0), OvenFire::Cold);
        app.insert_resource(watch());
        assert_eq!(tick(&mut app, 0.0), OvenFire::Banked);
        assert_eq!(tick(&mut app, WARM_UP_S), OvenFire::Open(WARM_UP_S));
        app.insert_resource(WorldClockState {
            office: Office::Kindling,
            scale: 60.0,
            ..watch()
        });
        let fire = tick(&mut app, 4.99);
        assert_eq!(fire, OvenFire::Open(WARM_UP_S));
        assert_eq!(fire.opening(WARM_UP_S), 0.0);
        assert!((0.49..0.51).contains(&fire.opening(WARM_UP_S + 0.24)));
        assert_eq!(fire.opening(WARM_UP_S + 4.5), 1.0);
        assert_eq!(tick(&mut app, 0.01), OvenFire::Banked);
        assert!(matches!(tick(&mut app, 60.0), OvenFire::Open(_)));
        app.world_mut().resource_mut::<WorldClockState>().office = Office::Dayspring;
        assert_eq!(tick(&mut app, 0.0), OvenFire::Cold);
        app.insert_resource(WorldClockState {
            weekday: Weekday::Bellday,
            ..watch()
        });
        assert_eq!(tick(&mut app, 90.0), OvenFire::Cold);
        assert!(!app.world().contains_resource::<IronScrape>());
    }

    #[test]
    fn gaps_vary_and_a_paused_clock_never_reopens() {
        let mut app = kitchen();
        tick(&mut app, 0.0);
        let mut gaps = std::collections::BTreeSet::new();
        let mut last = WARM_UP_S;
        assert_eq!(tick(&mut app, last), OvenFire::Open(last));
        for _ in 0..6 {
            assert_eq!(tick(&mut app, 0.0), OvenFire::Open(last));
            assert_eq!(tick(&mut app, 5.0), OvenFire::Banked);
            assert_eq!(tick(&mut app, 29.0), OvenFire::Banked);
            for gap in 30..=55 {
                if let OvenFire::Open(at) = tick(&mut app, 1.0) {
                    assert_eq!(at - last, f64::from(gap) + 5.0);
                    gaps.insert(gap);
                    last = at;
                    break;
                }
            }
            assert_eq!(tick(&mut app, 0.0), OvenFire::Open(last));
        }
        assert!(gaps.len() >= 3, "intervals repeated: {gaps:?}");
    }

    #[test]
    fn work_override_and_load_cancel_the_old_fire() {
        let mut app = kitchen();
        let cue = |active, position| SoundscapeCue::WorkActivity {
            kind: WorkActivityKind::Baking,
            position,
            active,
        };
        tick(&mut app, 0.0);
        assert!(matches!(tick(&mut app, WARM_UP_S), OvenFire::Open(_)));
        app.world_mut().write_message(cue(false, COMMON_OVEN));
        assert_eq!(tick(&mut app, 0.0), OvenFire::Cold);
        app.world_mut().write_message(cue(true, Vec3::ZERO));
        assert_eq!(tick(&mut app, 60.0), OvenFire::Cold);
        app.world_mut().write_message(cue(true, COMMON_OVEN));
        assert_eq!(tick(&mut app, 0.0), OvenFire::Banked);
        assert!(matches!(tick(&mut app, WARM_UP_S), OvenFire::Open(_)));
        app.world_mut().write_message(WorldLoaded);
        assert_eq!(tick(&mut app, 0.0), OvenFire::Banked);
        assert!(
            !app.world()
                .resource::<WorkSoundState>()
                .0
                .contains_key(&WorkActivityKind::Baking)
        );
        assert_eq!(tick(&mut app, WARM_UP_S - 0.1), OvenFire::Banked);
    }

    #[test]
    fn kneading_and_the_morning_sack_share_ansels_door() {
        let homes: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/world/homes.json")).unwrap();
        let door = &homes["homes"]["danqn"];
        assert_eq!(door["building"], "omb_i0363");
        let point: [f32; 2] = serde_json::from_value(door["point"].clone()).unwrap();
        assert_eq!(COMMON_OVEN.xz(), Vec2::from_array(point));
        let kneading = STATIC_EMITTERS
            .iter()
            .find(|e| e.sound == SoundscapeSound::DoughKneading)
            .unwrap();
        assert_eq!(kneading.position, COMMON_OVEN);
        assert!(!schedule_is_active(kneading.schedule, None));
        assert!(schedule_is_active(kneading.schedule, Some(&watch())));

        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ClockSoundState>()
            .init_resource::<WorkSoundState>()
            .init_resource::<ScheduledSounds>()
            .insert_resource(watch())
            .add_systems(Update, schedule_clock_sounds);
        app.update();
        app.world_mut().resource_mut::<WorldClockState>().office = Office::Kindling;
        app.update();
        let sounds = &app.world().resource::<ScheduledSounds>().0;
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].sound, SoundscapeSound::FlourSack);
        assert_eq!(sounds[0].position, kneading.position);
    }

    #[test]
    fn one_spatial_scrape_on_the_opening_edge_and_none_out_of_earshot() {
        // Run the real producer and inspect its playback components without
        // installing AudioPlugin or opening an output device.
        let mut app = kitchen();
        app.init_resource::<Assets<AudioSource>>()
            .insert_resource(AudioActivity { busy: true })
            .add_systems(Startup, prepare_scrape)
            .add_systems(Update, scrape.after(tend));
        let listener = app
            .world_mut()
            .spawn((
                PlayerController::default(),
                Transform::from_translation(COMMON_OVEN),
            ))
            .id();
        tick(&mut app, 0.0);
        tick(&mut app, WARM_UP_S);
        tick(&mut app, 0.0);
        tick(&mut app, 2.0);
        tick(&mut app, 3.0);
        let mut sounds = app.world_mut().query::<(
            &PlayingSoundscapeOneShot,
            &PlaybackSettings,
            &Transform,
            &AudioPlayer,
        )>();
        let (sound, playback, position, source) = sounds.single(app.world()).unwrap();
        assert_eq!(source.0, app.world().resource::<IronScrape>().0);
        assert_eq!(position.translation, COMMON_OVEN);
        assert_eq!(sound.spawned_at, WARM_UP_S);
        assert!(playback.spatial);
        assert_eq!(playback.spatial_scale.unwrap().0, spatial_scale(20.0).0);
        assert!(matches!(playback.mode, bevy::audio::PlaybackMode::Despawn));
        assert_eq!(
            playback.volume.to_linear(),
            sound.base_gain * sound.busy_gain
        );
        assert!(sound.current_gain > 0.0 && sound.current_gain < sound.base_gain);
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation
            .x += 21.0;
        assert!(matches!(tick(&mut app, 60.0), OvenFire::Open(_)));
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation = COMMON_OVEN;
        tick(&mut app, 1.0);
        assert_eq!(
            sounds.iter(app.world()).count(),
            1,
            "no late scrape on approach"
        );
        app.world_mut().resource_mut::<AudioActivity>().busy = false;
        tick(&mut app, 60.0);
        assert_eq!(sounds.iter(app.world()).count(), 2);
        assert!(
            sounds
                .iter(app.world())
                .any(|(s, _, _, _)| s.current_gain == s.base_gain)
        );
    }

    #[test]
    fn iron_pcm_has_a_drag_a_stop_and_a_quiet_tail_without_clipping() {
        let bytes = iron_wav();
        assert_eq!(bytes, iron_wav());
        let reader = hound::WavReader::new(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(reader.spec().channels, 1);
        assert_eq!(reader.spec().sample_rate, 22_050);
        assert_eq!(reader.spec().bits_per_sample, 16);
        let samples: Vec<_> = reader
            .into_samples::<i16>()
            .map(|s| f32::from(s.unwrap()) / f32::from(i16::MAX))
            .collect();
        assert_eq!(samples.len(), 22_050);
        assert_eq!(samples[0], 0.0);
        assert!(samples.iter().all(|s| s.abs() < 0.99));
        let rms =
            |part: &[f32]| (part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32).sqrt();
        assert!(rms(&samples[1500..8000]) > 0.05, "missing drag");
        assert!(rms(&samples[10200..11200]) > 0.10, "missing iron stop");
        assert!(rms(&samples[20000..]) < 0.002, "ring never died away");
    }
}
