//! What the ale does to the eyes: the picture sways, softly and slowly, from where one begins to feel it
//! at all ([`FELT`]), and the more the further one goes. It never spins, and it takes nothing from
//! the hand on the mouse: the player looks and walks as always.
//!
//! Only the eyes are moved, last of all in a frame, and put back first of all in the next. So
//! whatever reads or sets the camera in between has it as it would be without. The settings menu
//! turns it off (`config.ron: evening.sway`).

use std::f32::consts::TAU;

use bevy::{prelude::*, transform::TransformSystems};
use cathedral_sim::evening::ale::FELT;

use super::PlayerEvening;
use crate::{config::PersistedConfig, controller::PlayerCamera};

/// Who is as drunk as this sways as much as anybody does.
const MOST_AT: f32 = 0.85;
/// How far it goes then: the head to the side, up and down and round, in degrees, and the eyes to
/// the side and to and fro, in metres.
const ROLL: f32 = 2.4;
const NOD: f32 = 0.8;
const TURN: f32 = 1.1;
const ASIDE_M: f32 = 0.045;
const AHEAD_M: f32 = 0.025;
/// Whoever sits has the seat to keep them steady.
const SEATED: f32 = 0.7;
/// It comes and goes over some seconds, and never at once.
const EASES_S: f32 = 4.0;

pub(super) fn build(app: &mut App) {
    app.init_resource::<Swaying>()
        .add_systems(First, steady)
        .add_systems(PostUpdate, sway.before(TransformSystems::Propagate));
}

#[derive(Resource, Debug, Default)]
struct Swaying {
    /// How much it is now, from 0 to 1, on its way to what the ale says.
    much: f32,
    seconds: f32,
    /// The camera as it was before it was moved in this frame.
    before: Option<Transform>,
}

/// Put the eyes back.
fn steady(mut swaying: ResMut<Swaying>, mut camera: Query<&mut Transform, With<PlayerCamera>>) {
    if let Some(before) = swaying.bypass_change_detection().before.take()
        && let Ok(mut camera) = camera.single_mut()
    {
        *camera = before;
    }
}

/// How much it is for so much ale: nothing at all under [`FELT`].
fn wanted(ale: f32) -> f32 {
    ((ale - FELT as f32) / (MOST_AT - FELT as f32)).clamp(0.0, 1.0)
}

/// How the eyes are moved after so many seconds, in their own directions. Each way has two slow waves
/// that never come together again, and the head leans the way that the body goes.
fn moved(seconds: f32) -> Transform {
    let wave = |hz: f32, of: f32| (TAU * (hz * seconds + of)).sin();
    let side = 0.65 * wave(0.11, 0.0) + 0.35 * wave(0.173, 0.31);
    let ahead = 0.6 * wave(0.083, 0.12) + 0.4 * wave(0.151, 0.57);
    let round = 0.6 * wave(0.067, 0.43) + 0.4 * wave(0.129, 0.83);
    Transform {
        translation: Vec3::new(ASIDE_M * side, 0.0, AHEAD_M * ahead),
        rotation: Quat::from_euler(
            EulerRot::YXZ,
            (TURN * round).to_radians(),
            (NOD * ahead).to_radians(),
            (-ROLL * side).to_radians(),
        ),
        ..default()
    }
}

fn sway(
    time: Res<Time<Virtual>>,
    evening: Res<PlayerEvening>,
    config: Option<Res<PersistedConfig>>,
    sleep: Option<Res<crate::sleep::Sleep>>,
    dream: Option<Res<crate::dream::Dream>>,
    mut swaying: ResMut<Swaying>,
    mut camera: Query<&mut Transform, With<PlayerCamera>>,
) {
    // Whoever lies in bed lies still, and the raven of the dream is sober from the first.
    let on = config.is_none_or(|config| config.0.evening.sway) && !crate::dream::is_on(dream);
    let wanted = match on && crate::sleep::is_up(sleep) {
        true => wanted(evening.view.ale.player as f32),
        false => 0.0,
    };
    let swaying = swaying.bypass_change_detection();
    if wanted == 0.0 && swaying.much == 0.0 {
        return;
    }
    let seconds = time.delta_secs();
    swaying.seconds += seconds;
    swaying.much += (wanted - swaying.much) * (1.0 - (-seconds / EASES_S).exp());
    if !on || wanted == 0.0 && swaying.much < 0.002 {
        swaying.much = 0.0;
        return;
    }
    let Ok(mut camera) = camera.single_mut() else {
        return;
    };
    let sits = evening.view.seats.player.is_some();
    let much = swaying.much * if sits { SEATED } else { 1.0 };
    let by = moved(swaying.seconds);
    swaying.before = Some(*camera);
    let aside = camera.rotation * (by.translation * much);
    camera.translation += aside;
    camera.rotation *= Quat::IDENTITY.slerp(by.rotation, much);
}

#[cfg(test)]
mod tests;
