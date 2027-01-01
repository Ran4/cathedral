//! Eyes that blink and mouths that move (`features/implemented/figurerna.md` F4).
//!
//! The finest form of a head knows how its lids close and how its jaw falls
//! ([`heads::calm`]). Whoever is near enough to show that form blinks now and then, and moves the
//! mouth for as long as they are saying something. Nobody further off costs anything.

use super::*;
use bevy::{camera::primitives::Aabb, mesh::morph::MeshMorphWeights};

/// A blink: shut fast, held for a moment, opened a little slower.
const SHUT_S: f32 = 0.07;
const HOLD_S: f32 = 0.05;
const OPEN_S: f32 = 0.14;
/// How far the lids of the most tired, or the most drunk, hang when they do not blink.
const HEAVY_LIDS: f32 = 0.34;
/// The widest a mouth opens in talk. A full weight is a shout.
const TALK_WIDTH: f32 = 0.52;

/// How closed the eyes are, 0 to 1. One blink falls somewhere in every slot of a few seconds, and
/// now and then a second one straight after it.
fn lids(now: f64, seed: u32, carriage: Carriage) -> f32 {
    let slot = 2.9 + 2.1 * hash01(seed, 71);
    let beat = now / f64::from(slot) + f64::from(hash01(seed, 72));
    let turn = seed ^ (beat.floor() as i64 as u32).wrapping_mul(0x9E37_79B9);
    let into = beat.fract() as f32 * slot - hash01(turn, 73) * (slot - 0.8);
    let shut = |t: f32| {
        smoothstep(0.0, SHUT_S, t) * (1.0 - smoothstep(SHUT_S + HOLD_S, SHUT_S + HOLD_S + OPEN_S, t))
    };
    let again = if hash01(turn, 74) < 0.16 { shut(into - 0.36) } else { 0.0 };
    let heavy = HEAVY_LIDS * carriage.weariness.max(carriage.drunkenness);
    shut(into).max(again).max(heavy)
}

/// How open the mouth is while its owner talks: some four or five uneven syllables a second, with
/// a breath between the phrases.
fn mouth(now: f64, seed: u32) -> f32 {
    let wave = |hz: f64, salt: u32| {
        ((now * hz + f64::from(hash01(seed, salt))) * std::f64::consts::TAU).sin() as f32
    };
    let syllable = (0.5 + 0.5 * wave(4.3 + 0.8 * f64::from(hash01(seed, 75)), 76)).powf(0.8);
    let stress = 0.68 + 0.32 * wave(1.9, 77) * wave(0.7, 78);
    let phrase = smoothstep(-0.82, -0.55, wave(0.31, 79));
    TALK_WIDTH * syllable * stress * phrase
}

/// The renderer builds the programs that move a face when it first meets one, and does not draw the
/// head until they are done. So one face lies under the city from the start, for the opening title
/// to wait for.
pub(crate) fn bury_a_face(mut commands: Commands, assets: Option<Res<BodyAssets>>) {
    let Some(assets) = assets else {
        return;
    };
    let look = AppearanceSnapshot::default();
    let form = heads::HeadForm {
        detail: heads::Detail::Near,
        ..heads::HeadForm::of(&look)
    };
    commands.spawn((
        Name::new("Buried face"),
        Mesh3d(assets.heads.mesh(form)),
        MeshMaterial3d(assets.portrait(&look).face.clone()),
        heads::calm(),
        Transform::from_xyz(0.0, -90.0, 0.0),
        // It fades as the others do, for that is another program, but nowhere near the city.
        VisibilityRange {
            end_margin: 4000.0..5000.0,
            ..crowd_fade()
        },
    ));
}

/// Lay this moment's expression on every face that can show one.
pub(crate) fn move_faces(
    time: Res<Time>,
    reflex: Res<ReflexState>,
    people: Query<(
        &ActorId,
        &BodyRig,
        &BodyPoseState,
        Option<&abed::Sleeper>,
    )>,
    mut faces: Query<(&mut MeshMorphWeights, Option<&mut Aabb>)>,
) {
    let (now, dt) = (time.elapsed_secs_f64(), time.delta_secs());
    for (id, rig, state, abed) in &people {
        let Ok((mut face, bounds)) = faces.get_mut(rig.head) else {
            continue;
        };
        // The renderer looks up where a face keeps its weights only when it takes in the head anew,
        // and the first time is a frame too early. A head that never stirs would never blink.
        if let Some(mut bounds) = bounds {
            bounds.set_changed();
        }
        let MeshMorphWeights::Value { weights } = &mut *face else {
            continue;
        };
        let [eyes, jaw] = &mut weights[..] else {
            continue;
        };
        *eyes = lids(now, state.seed, state.carriage)
            .max(state.idle_arms.prayer_weight())
            .max(abed.map_or(0.0, abed::Sleeper::lids));
        let open = if reflex.is_talking(id, now) {
            mouth(now, state.seed)
        } else {
            0.0
        };
        // A jaw has some weight: it neither drops nor shuts in a frame.
        *jaw = move_toward(*jaw, open, dt * 5.5);
    }
}

#[cfg(test)]
mod tests;
