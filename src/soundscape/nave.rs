//! The snuffer catches the bronze rim just behind the bell's attack.
//! Never send these small contacts back to the sim as public bells.

use super::*;
use crate::scene::nave::NaveRite;

#[cfg(test)]
mod tests;

const RATE: u32 = 22_050;

/// One dry contact, a pair of close bronze modes that beat as they die
/// away, and two brighter partials with a much shorter life.
fn bronze_wav() -> Vec<u8> {
    let mut samples = vec![0.0; RATE as usize * 6 / 5];
    let mut seed = 0x5ca7_61b0_u32;
    for (i, sample) in samples.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32 - 0.09;
        if t <= 0.0 {
            continue;
        }
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        let mode =
            |hz: f32, damping: f32| (std::f32::consts::TAU * hz * t).sin() * (-damping * t).exp();
        let attack = (t / 0.0015).min(1.0);
        let release = ((1.10 - t) / 0.08).clamp(0.0, 1.0);
        *sample = attack
            * release
            * (0.18 * noise * (-178.0 * t).exp()
                + 0.34 * mode(473.0, 4.8)
                + 0.12 * mode(479.0, 5.7)
                + 0.23 * mode(1257.0, 9.0)
                + 0.12 * mode(2611.0, 21.0));
    }
    pcm16_wav(&samples, RATE)
}

#[derive(Component)]
pub(super) struct Snuffer;

#[allow(clippy::too_many_arguments)]
pub(super) fn play(
    mut commands: Commands,
    time: Res<Time>,
    rite: Option<Res<NaveRite>>,
    listener: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut clip: Local<Option<Handle<AudioSource>>>,
    mut loads: MessageReader<WorldLoaded>,
    playing: Query<Entity, With<Snuffer>>,
    land: Land,
) {
    if loads.read().count() > 0 {
        for entity in &playing {
            commands.entity(entity).try_despawn();
        }
        return;
    }
    let Some(at) = rite.and_then(|r| r.knock) else {
        return;
    };
    let Ok(player) = listener.single() else {
        return;
    };
    if !inside_lanthorn_interior(land.level(player.translation)) {
        return;
    }
    let handle = clip.get_or_insert_with(|| {
        sources.add(AudioSource {
            bytes: Arc::from(bronze_wav()),
        })
    });
    let base_gain = 0.56;
    let busy_gain = 0.24;
    let current_gain = base_gain
        * if activity.is_some_and(|a| a.busy) {
            busy_gain
        } else {
            1.0
        };
    commands.spawn((
        Name::new("Lanthorn snuffer on bronze"),
        Snuffer,
        PlayingSoundscapeOneShot {
            spawned_at: time.elapsed_secs_f64(),
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(handle.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(current_gain))
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(200.0)),
        Transform::from_translation(land.over(at)),
    ));
}
