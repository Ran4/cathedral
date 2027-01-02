//! Where the pot of the player is before the eye, and the hand that has it. Everything here is in a frame
//! with its origin in the eye, that turns with the player but does not nod.

use bevy::prelude::*;

use super::{
    Pull,
    shape::{GRIP, HIGH, MOUTH_M, tipped},
};

/// Where the foot of the pot is before whoever looks straight ahead, on their feet with it in the hand.
const HELD: Vec3 = Vec3::new(0.235, -0.315, -0.50);
/// Where it is held out to somebody.
const OUT: Vec3 = Vec3::new(0.055, -0.215, -0.62);
/// The lips, from the eye.
const LIPS: Vec3 = Vec3::new(0.0, -0.088, -0.066);
/// The hand goes this share of the way with the head when it looks up or down.
const WITH_THE_HEAD: f32 = 0.50;
/// Where the elbow is: with the pot in the hand, over the table, and with it at the mouth.
const ELBOWS: [Vec3; 3] = [
    Vec3::new(0.47, -0.60, -0.14),
    Vec3::new(0.43, -0.33, 0.02),
    Vec3::new(0.40, -0.40, -0.17),
];
/// From where the empty hand comes to the pot, and goes to after it.
const AWAY: Vec3 = Vec3::new(0.40, -0.62, 0.08);
/// The sleeve is drawn longer than an arm, or its end would be seen by who looks down.
const LONGER: f32 = 1.35;
/// What is held before the eye is drawn so much nearer to it that it goes into no wall, and at the mouth
/// not so near that the camera does not see it.
const NEARER: [f32; 2] = [0.40, 0.80];

/// The middle of the handle in the right hand, from its wrist.
const IN_HAND: Vec3 = Vec3::new(0.0, -0.079, -0.026);

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Everything that is drawn of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Posed {
    pub pot: Transform,
    /// The hand and the sleeve, when the hand is in sight.
    pub arm: Option<[Transform; 2]>,
    /// How much nearer the eye it is drawn than it is.
    pub near: f32,
}

/// The hand of `scripts/figures/lantern_hand.py` seen in a mirror, shut round the handle of a pot: its
/// wrist in the frame of the pot. The thumb is up, and the back of the hand is turned from the pot.
pub(super) fn round_the_handle() -> Transform {
    let rotation = Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X));
    Transform::from_translation(GRIP - rotation * IN_HAND).with_rotation(rotation)
}

/// `stands` is the pot on the table, if there is one. `held` is how much it is the hand that has it and not
/// the table, `pitch` how the head is bent, `full` how much is in the pot, and `bob` what a step does.
pub(super) fn posed(pull: &Pull, stands: Option<Transform>, held: f32, pitch: f32, full: f32, bob: Vec3) -> Posed {
    let nod = Quat::from_rotation_x(pitch * WITH_THE_HEAD);
    let in_hand = Transform::from_translation(nod * HELD + bob).with_rotation(Quat::from_rotation_y(-0.15));
    let held = if stands.is_some() { smooth(held) } else { 1.0 };
    let rest = between(stands.unwrap_or(in_hand), in_hand, held);

    let out = Transform::from_translation(nod * OUT)
        .with_rotation(Quat::from_rotation_y(-0.45) * Quat::from_rotation_z(-0.10));
    let head = Quat::from_rotation_x(pitch);
    // Turned to the lips it is tipped about its near edge, whichever way its handle looks.
    let tip = head * Quat::from_rotation_x(tipped(full) * smooth(pull.tip) + 0.10);
    let lips = Transform::from_translation(head * LIPS - tip * Vec3::new(0.0, HIGH, MOUTH_M))
        .with_rotation(tip * Quat::from_rotation_y(-0.30));

    let mut pot = between(rest, lips, smooth(pull.up));
    pot = between(pot, out, smooth(pull.out));
    // Off the table before it goes anywhere.
    let lifted = smooth(pull.up.max(pull.out).max(held) * 5.0) * (1.0 - smooth(pull.up.max(pull.out).max(held)));
    pot.translation.y += 0.03 * lifted;

    let grasp = smooth(pull.grasp.max(held));
    let arm = (grasp > 0.0).then(|| {
        let mut hand = pot * round_the_handle();
        hand.translation = (nod * AWAY).lerp(hand.translation, grasp);
        let low = Quat::from_rotation_x(pitch * 0.2);
        let elbow = (low * ELBOWS[1]).lerp(low * ELBOWS[0] + bob * 0.3, held);
        let elbow = elbow.lerp(head * ELBOWS[2], smooth(pull.up.max(pull.out)));
        let elbow = elbow + Vec3::new(0.05, -0.12, 0.10) * (1.0 - grasp);
        let along = Quat::from_rotation_arc(Vec3::Y, (elbow - hand.translation).normalize());
        let sleeve = Transform::from_translation(hand.translation)
            .with_rotation(along)
            .with_scale(Vec3::new(1.0, LONGER, 1.0));
        [hand, sleeve]
    });
    // On the table it is where it is. The eye sees no difference, for it is the eye that it comes nearer to.
    let near = NEARER[0] + (NEARER[1] - NEARER[0]) * smooth(pull.up);
    Posed { pot, arm, near: 1.0 + (near - 1.0) * held }
}

fn between(a: Transform, b: Transform, t: f32) -> Transform {
    Transform {
        translation: a.translation.lerp(b.translation, t),
        rotation: a.rotation.slerp(b.rotation, t),
        scale: a.scale.lerp(b.scale, t),
    }
}
