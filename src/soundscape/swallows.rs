//! The court call moves as a flock. The much shorter rush travels with
//! one bird coming past the listener, even if it leaves the picture.

use super::*;
use crate::{city::swallows::COURTS, controller::PlayerCamera};

pub(super) const fn calls(court: usize) -> StaticEmitter {
    StaticEmitter {
        key: 26 + court as u64,
        sound: SoundscapeSound::SwallowsOverCourt,
        position: COURTS[court].sky,
        schedule: EmitterSchedule::DaylightAnimals,
        priority: 36,
    }
}

const RATE: u32 = 22_050;
const CARRY: f32 = 9.;

fn click_and_rush() -> Vec<u8> {
    use std::f32::consts::TAU;
    let mut pcm = vec![0.; RATE as usize * 3 / 10];
    let mut seed = 0xa595_ee13_u32;
    let (mut air, mut bass) = (0., 0.);
    for (i, sample) in pcm.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        air += 0.41 * (noise - air);
        bass += 0.075 * (air - bass);
        let pulse = |at: f32, radius: f32| (1. - ((t - at) / radius).powi(2)).max(0.).powi(2);
        // A bill snap, then two soft bands of air a wingbeat apart.
        let tick =
            pulse(0.010, 0.006) * (0.50 * (TAU * t * (3910. - 69_000. * t)).sin() + 0.22 * noise);
        let wings = 0.72 * pulse(0.091, 0.076) + 0.43 * pulse(0.224, 0.070);
        *sample = tick + wings * (air - bass);
    }
    pcm16_wav(&pcm, RATE)
}

#[derive(Component)]
pub(super) struct Pass {
    court: usize,
    bird: usize,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn flyby(
    mut commands: Commands,
    time: Res<Time>,
    swallows: Option<Res<Swallows>>,
    listener: Query<&GlobalTransform, With<PlayerCamera>>,
    activity: Option<Res<AudioActivity>>,
    mut passes: Query<(Entity, &Pass, &mut Transform)>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut clip: Local<Option<Handle<AudioSource>>>,
    mut next: Local<f64>,
    land: Land,
) {
    let flock = swallows.as_ref().and_then(|s| s.0.as_ref());
    for (entity, pass, mut source) in &mut passes {
        if let Some(flock) = flock.filter(|f| f.court == pass.court) {
            source.translation = flock.birds[pass.bird].at;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let now = time.elapsed_secs_f64();
    let (Some(flock), Ok(listener)) = (flock, listener.single()) else {
        return;
    };
    if now < *next || time.delta_secs() == 0. {
        return;
    }
    let eye = listener.translation();
    let Some(bird) = flock.birds.iter().position(|bird| {
        let to_ear = eye - bird.at;
        let ahead = to_ear.dot(bird.rotation * Vec3::X);
        land.level(bird.at).y < 2.7
            && to_ear.length_squared() < 2.45 * 2.45
            && (0.55..1.85).contains(&ahead)
    }) else {
        return;
    };
    *next = now + 2.6 + (bird % 7) as f64 * 0.24;
    let clip = clip.get_or_insert_with(|| {
        sources.add(AudioSource {
            bytes: Arc::from(click_and_rush()),
        })
    });
    let base_gain = 0.44;
    let busy_gain = 0.18;
    let current_gain = base_gain
        * if activity.as_ref().is_some_and(|a| a.busy) {
            busy_gain
        } else {
            1.
        };
    commands.spawn((
        Name::new("Passing swallow"),
        Pass {
            court: flock.court,
            bird,
        },
        PlayingSoundscapeOneShot {
            spawned_at: now,
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(clip.clone()),
        PlaybackSettings::DESPAWN
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(CARRY))
            .with_speed(0.95 + (bird % 5) as f32 * 0.026)
            .with_volume(Volume::Linear(current_gain)),
        Transform::from_translation(flock.birds[bird].at),
    ));
}

#[cfg(test)]
mod tests;
