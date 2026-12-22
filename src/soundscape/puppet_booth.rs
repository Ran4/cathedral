//! Only the booth can start or cut these short takes. Never put them on
//! the shared bell queue or into the sim's stream of perceived sounds.
use super::*;
use crate::{
    city::puppet_booth::{Cue, Hand, Show, VOICE, conduct},
    config::PersistedConfig,
};

#[cfg(test)]
mod tests;

const REACH: f32 = 16.;
const RATE: u32 = 22_050;

pub(crate) fn install(app: &mut App) {
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_systems(Startup, prepare)
            .add_systems(Update, play.after_ignore_deferred(conduct));
    }
}

#[derive(Resource)]
struct Takes {
    wood: Handle<AudioSource>,
    reed: Handle<AudioSource>,
    laugh: Handle<AudioSource>,
}

#[derive(Component)]
struct BoothSound;

fn prepare(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut add = |bytes: Vec<u8>| {
        sources.add(AudioSource {
            bytes: bytes.into(),
        })
    };
    commands.insert_resource(Takes {
        wood: add(clack()),
        reed: add(squeak()),
        laugh: add(laugh()),
    });
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut commands: Commands,
    time: Res<Time>,
    show: Res<Show>,
    takes: Res<Takes>,
    player: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    settings: Option<Res<PersistedConfig>>,
    mut loads: MessageReader<WorldLoaded>,
    playing: Query<Entity, With<BoothSound>>,
    land: Land,
) {
    let voice = land.over(VOICE);
    if loads.read().count() > 0
        || !show.playing()
        || settings.is_some_and(|s| !s.0.smart_actors.sounds.enabled)
        || !player
            .single()
            .is_ok_and(|at| at.translation.distance_squared(voice) <= REACH * REACH)
    {
        for entity in &playing {
            commands.entity(entity).try_despawn();
        }
        return;
    }
    let Some(cue) = show.cue() else { return };
    let (clip, speed, base_gain) = match cue {
        Cue::Clack(Hand::Boatman) => (&takes.wood, 0.94, 0.90),
        Cue::Clack(Hand::Butcher) => (&takes.wood, 1.08, 0.90),
        Cue::Squeak => (&takes.reed, 1., 0.47),
        Cue::Laugh => (&takes.laugh, 1., 0.60),
    };
    let busy_gain = 0.28;
    let current_gain = base_gain
        * if activity.is_some_and(|a| a.busy) {
            busy_gain
        } else {
            1.
        };
    commands.spawn((
        Name::new("Wickmarket puppets"),
        BoothSound,
        PlayingSoundscapeOneShot {
            spawned_at: time.elapsed_secs_f64(),
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(clip.clone()),
        PlaybackSettings::DESPAWN
            .with_speed(speed)
            .with_volume(Volume::Linear(current_gain))
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(REACH)),
        Transform::from_translation(voice),
    ));
}

fn record(seconds: f32, mut sample: impl FnMut(f32, f32) -> f32) -> Vec<u8> {
    let mut seed = 0x7ab5_cac1_u32;
    let samples: Vec<_> = (0..(seconds * RATE as f32) as usize)
        .map(|i| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            sample(i as f32 / RATE as f32, seed as i32 as f32 / i32::MAX as f32)
        })
        .collect();
    pcm16_wav(&samples, RATE)
}

fn tone(cycles: f32) -> f32 {
    (std::f32::consts::TAU * cycles).sin()
}

// A hard leading edge and three short, inharmonic modes of the two sticks.
fn clack() -> Vec<u8> {
    record(0.19, |t, noise| {
        let mode = |hz: f32, loss: f32| tone(hz * t) * (-loss * t).exp();
        (t * 2700.).min(1.)
            * (0.32 * mode(591., 39.)
                + 0.26 * mode(1380., 52.)
                + 0.14 * mode(2743., 83.)
                + 0.26 * noise * (-231. * t).exp())
    })
}

// A little reed squeezed sharply shut, slurring up and falling off.
fn squeak() -> Vec<u8> {
    let mut phase = 0.;
    record(0.34, |t, noise| {
        let x = t / 0.34;
        let breath = tone(0.5 * x).sqrt();
        phase += (846. + 618. * tone(0.54 * x) + 35. * tone(26. * t) + 52. * noise) / RATE as f32;
        breath * (0.37 * tone(phase) + 0.10 * tone(2. * phase) + 0.04 * noise)
    })
}

// The showman's three breathy "ha"s. After the air comes the voiced
// pulse, with the resonances of an open mouth and a descending pitch.
fn laugh() -> Vec<u8> {
    let mut phase = 0.;
    record(0.81, |t, noise| {
        for (start, length, pitch, strength) in [
            (0., 0.207, 258., 0.97),
            (0.243, 0.181, 232., 0.90),
            (0.461, 0.325, 206., 0.80),
        ] {
            let x = (t - start) / length;
            if (0.0..1.0).contains(&x) {
                let hz = pitch * (1. + 0.16 * tone(x * 0.67) - 0.18 * x);
                phase += hz / RATE as f32;
                let voiced = (x * 9.).min(1.);
                let mut voice = 0.14 * tone(phase);
                for n in 2..=13 {
                    let f = hz * n as f32;
                    let band = |centre: f32, width: f32| 1. / (1. + ((f - centre) / width).powi(2));
                    let weight = 0.205 * band(790., 117.)
                        + 0.13 * band(1210., 146.)
                        + 0.05 * band(2610., 180.);
                    voice += weight * tone(phase * n as f32);
                }
                return strength
                    * tone(x * 0.5)
                    * (1. - 0.43 * x)
                    * (voiced * voice + (0.22 - 0.18 * voiced) * noise);
            }
        }
        0.
    })
}
