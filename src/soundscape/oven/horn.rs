//! Ansel's two calls share the fire's working mornings. The town clock
//! starts a call, but the breath between blasts belongs to the recording.

use super::*;

#[cfg(test)]
mod tests;

const CARRY_M: f32 = 180.0;
const RATE: u32 = 22_050;

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        play.after_ignore_deferred(tend)
            .before_ignore_deferred(update_playing_one_shots),
    );
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    BringDough,
    LoavesOut,
}

#[derive(Default)]
struct Horn {
    latest: Option<WorldClockState>,
    clips: [Option<Handle<AudioSource>>; 2],
}

impl Horn {
    fn crossing(&mut self, clock: Option<&WorldClockState>) -> Option<Call> {
        let Some(now) = clock.filter(|c| c.present) else {
            // A gap interrupts a crossing, but does not make an earlier
            // call available again. Only WorldLoaded replaces the timeline.
            if let Some(last) = &mut self.latest {
                last.present = false;
            }
            return None;
        };
        // Keep the furthest reading on this timeline through pauses and
        // rewinds. The first reading only establishes where we joined.
        if self
            .latest
            .is_some_and(|p| (p.day, p.fraction) > (now.day, now.fraction))
        {
            return None;
        }
        let prev = self.latest.replace(*now)?;
        let (at, call) = match now.office {
            Office::Watch => (4.5 / 24.0, Call::BringDough),
            Office::Kindling => (6.5 / 24.0, Call::LoavesOut),
            _ => return None,
        };
        // Match the sim's boundary tolerance. A single 20 Hz poll at
        // 60× covers 72 town seconds. Allow two polls across a rate
        // change, but never play through a backlog after a time jump.
        let edge = at - 1e-9;
        let gap = (0.1 * prev.scale.max(now.scale) / now.seconds_per_day)
            .clamp(1.0 / 1440.0, 3.0 / 1440.0);
        (prev.present
            && prev.day == now.day
            && prev.fraction < edge
            && edge <= now.fraction
            && now.fraction - prev.fraction <= gap + 1e-9)
            .then_some(call)
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut commands: Commands,
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    fire: Res<OvenFire>,
    mut loads: MessageReader<WorldLoaded>,
    playing: Query<Entity, With<Call>>,
    player: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut horn: Local<Horn>,
    land: Land,
) {
    if loads.read().count() > 0 {
        for entity in &playing {
            commands.entity(entity).try_despawn();
        }
        horn.latest = None;
    }
    // Consume a turn even when the oven is cold or nobody is in earshot.
    let Some(call) = horn.crossing(clock.as_deref()) else {
        return;
    };
    let oven = land.over(COMMON_OVEN);
    if *fire == OvenFire::Cold
        || !player
            .single()
            .is_ok_and(|p| p.translation.distance_squared(oven) <= CARRY_M * CARRY_M)
    {
        return;
    }
    let handle = horn.clips[call as usize].get_or_insert_with(|| {
        sources.add(AudioSource {
            bytes: recording(call).into(),
        })
    });
    let base_gain = 0.62;
    let busy_gain = 0.16;
    let current_gain = base_gain
        * if activity.is_some_and(|a| a.busy) {
            busy_gain
        } else {
            1.0
        };
    commands.spawn((
        Name::new("Soundscape: common oven horn"),
        call,
        PlayingSoundscapeOneShot {
            spawned_at: time.elapsed_secs_f64(),
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(handle.clone()),
        PlaybackSettings::DESPAWN
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(CARRY_M))
            .with_volume(Volume::Linear(current_gain)),
        Transform::from_translation(oven),
    ));
}

fn recording(call: Call) -> Vec<u8> {
    let ms = |n: usize| n * RATE as usize / 1000;
    let mut pcm = match call {
        Call::BringDough => vec![0.0; ms(2200)],
        Call::LoavesOut => vec![0.0; ms(1400)],
    };
    match call {
        Call::BringDough => blast(&mut pcm[..ms(2140)], 174.0),
        Call::LoavesOut => {
            blast(&mut pcm[..ms(460)], 177.0);
            blast(&mut pcm[ms(760)..ms(1320)], 172.0);
        }
    }
    pcm16_wav(&pcm, RATE)
}

/// A lip buzz that starts flat, locks onto the horn and sags as the
/// breath runs out. The upper partials bite hardest under full pressure.
fn blast(pcm: &mut [f32], pitch: f32) {
    use std::f32::consts::TAU;
    let duration = (pcm.len() - 1) as f32 / RATE as f32;
    let mut seed = 0x416e_7365 ^ pcm.len() as u32;
    let mut phase = 0.0;
    let mut air = 0.0;
    for (i, sample) in pcm.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let left = duration - t;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        air += 0.12 * (noise - air);
        let flutter = (TAU * (5.1 * t + 0.08 * (17.0 * t).sin())).sin();
        let pressure = (t / 0.12).min(left / 0.17).min(1.0);
        let hz = pitch - 24.0 * (1.0 - pressure) + 1.6 * flutter + 5.0 * air;
        phase = (phase + TAU * hz / RATE as f32) % (2.0 * TAU);
        let (first, cos) = phase.sin_cos();
        let second = 2.0 * cos * first;
        let third = 2.0 * cos * second - first;
        let fourth = 2.0 * cos * third - second;
        let fifth = 2.0 * cos * fourth - third;
        let buzz =
            0.72 * first + 0.55 * second + pressure * (0.43 * third + 0.28 * fourth + 0.18 * fifth);
        let rasp = 1.0 + 0.09 * (phase * 0.5).sin() + 0.06 * flutter + 0.21 * air;
        let breath = (noise - air) * (0.05 + 0.14 * (1.0 - pressure));
        let envelope = (t / 0.048).min(left / 0.11).min(1.0);
        *sample = 0.80 * envelope * (buzz * rasp + breath).tanh();
    }
}
