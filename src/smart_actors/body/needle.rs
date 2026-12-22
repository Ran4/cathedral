//! Belwyn's ward belongs to one passing stride. It never takes the sim's
//! gesture slot, changes the gait or borrows either prop anchor.

use super::*;
use crate::ground::Land;
use bevy::ecs::system::SystemParam;

#[cfg(debug_assertions)]
mod capture;
#[cfg(test)]
mod tests;

// The two lengths of paving meet at (-113.4, 161). Use the actual walking
// node and the bisector of the Wickmarket and Tallage legs at that bend.
const PINCH: Vec2 = Vec2::new(-113.375, 161.125);
const ALONG: Vec2 = Vec2::new(0.647, 0.7625);
const APPROACH_M: f32 = 2.0;
const OUTER_LANE_M: f32 = 2.6;
const REACH_M: f32 = 1.12;
const HOLD_M: f32 = 0.56;

// Occupations aren't in the public snapshot. Check this list against the
// complete cast in tests, including Renn, whose title is "Wall-wright".
const MASONS: [&str; 10] = [
    "b4hst", "b5ewk", "b6clm", "b9stt", "brn5o", "p002g", "p002h", "p002i", "p002j", "p002k",
];

#[derive(Debug, Default, Clone, Copy)]
pub(super) enum Passage {
    #[default]
    Outside,
    Approaching(f32),
    Raised {
        direction: f32,
        since: f64,
    },
    Passed,
}

impl Passage {
    pub(super) fn raised(self) -> bool {
        matches!(self, Self::Raised { .. })
    }

    fn step(&mut self, root: &Transform, free: bool, now: f64) -> f32 {
        let delta = root.translation.xz() - PINCH;
        if delta.length_squared() > APPROACH_M * APPROACH_M + OUTER_LANE_M * OUTER_LANE_M
            || (root.translation.y + GROUND_Y).abs() > 0.2
        {
            *self = Self::Outside;
            return 0.0;
        }
        let facing = ALONG.dot(root.forward().xz());
        let direction = facing.signum();
        let along = ALONG.dot(delta) * direction;
        let right = ALONG.perp_dot(delta) * direction;
        // The paving is only 1.2 m wide, but the baked clearance here
        // puts keep-right lanes up to (3.653 - 0.35) * 0.7 = 2.31 m off
        // centre (2.56 m on the way in). Reject the two side streets by
        // heading, even when their walkers pass right over the stone.
        if along.abs() > APPROACH_M || !(-0.6..=OUTER_LANE_M).contains(&right) {
            *self = Self::Outside;
            return 0.0;
        }
        if !free || facing.abs() < 0.92 {
            *self = match *self {
                Self::Raised { .. } | Self::Passed => Self::Passed,
                _ => Self::Outside,
            };
            return 0.0;
        }
        // Require an approach before the lift. Merely spawning, turning
        // or resuming a walk on the stone cannot start another salute.
        match *self {
            Self::Outside if along < -REACH_M => *self = Self::Approaching(direction),
            Self::Approaching(d) if direction == d && (-REACH_M..0.0).contains(&along) => {
                *self = Self::Raised {
                    direction,
                    since: now,
                };
            }
            _ => {}
        }
        let Self::Raised {
            direction: d,
            since,
        } = *self
        else {
            return 0.0;
        };
        let age = (now - since) as f32;
        if d != direction || along.abs() > REACH_M || age >= 1.3 {
            *self = Self::Passed;
            return 0.0;
        }
        // At 2.1 m/s this lasts just over one second. A slowed walker
        // still lets go after one breath.
        (1.0 - smoothstep(HOLD_M, REACH_M, along.abs())) * (1.0 - smoothstep(1.05, 1.3, age))
    }
}

#[derive(SystemParam)]
pub(crate) struct Palms<'w, 's> {
    pub(super) assets: Res<'w, BodyAssets>,
    pub(super) meshes: Query<'w, 's, &'static mut Mesh3d>,
    land: Land<'w>,
    #[cfg(debug_assertions)]
    shots: capture::Shots<'w, 's>,
}

impl Palms<'_, '_> {
    fn restore(&mut self, palm: Entity, parts: &mut Query<&mut Transform, Without<ActorView>>) {
        if let Ok(mut mesh) = self.meshes.get_mut(palm) {
            mesh.0 = self.assets.left_hand_mesh.clone();
        }
        if let Ok(mut hand) = parts.get_mut(palm) {
            hand.rotation = Quat::IDENTITY;
        }
    }

    pub(super) fn leave(
        &mut self,
        passage: &mut Passage,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
    ) {
        if passage.raised() {
            self.restore(rig.left_palm, parts);
        }
        *passage = Passage::Outside;
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn pass(
        &mut self,
        pose: &mut PoseDeltas,
        state: &mut BodyPoseState,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        id: &ActorId,
        root: &Transform,
        speed: f32,
        occupied: bool,
    ) {
        let raised = state.needle.raised();
        let walking = speed > SETTLED_SPEED_MPS as f32 || (raised && speed > 0.);
        let free = walking
            && !occupied
            && state.gesture.is_none()
            && !state.dance
            && state.dance_blend <= 0.001
            && state.talk_blend <= 0.001
            && !state.carry_target
            && state.carry_blend <= 0.001
            && state.right_arm_target(state.last_eval).is_none()
            && state.offer_blend <= 0.001;
        // Nobody else in the city needs to know how high they stand.
        let mut level = *root;
        if root.translation.xz().distance(PINCH) < APPROACH_M + OUTER_LANE_M {
            level.translation = self.land.level(root.translation);
        }
        let weight = state.needle.step(&level, free, state.last_eval);
        if !state.needle.raised() {
            if raised {
                self.restore(rig.left_palm, parts);
            }
            return;
        }
        let mason = MASONS.contains(&id.0.as_str());
        #[cfg(debug_assertions)]
        if raised {
            self.shots.at_bend(id, rig, mason, state.last_eval);
        }
        if !raised
            && !mason
            && let Ok(mut mesh) = self.meshes.get_mut(rig.left_palm)
        {
            mesh.0 = self.assets.two_fingers_mesh.clone();
        }
        let wrist = cover(pose, &state.rest, mason, weight);
        if let Ok(mut palm) = parts.get_mut(rig.left_palm) {
            palm.rotation = wrist;
        }
    }
}

/// Solve in torso space. Head and hand ride the same step, even as the
/// shoulders roll. A child's head grows at a different rate from the arms.
fn cover(pose: &mut PoseDeltas, rest: &RestPose, mason: bool, weight: f32) -> Quat {
    let bow = Quat::from_rotation_x(-0.30);
    // The face looks down -Z. The wearer's left is -X. With the fingers
    // along local -Y, turn them up and in, thumb towards the chin.
    let (eye, contact, hand) = if mason {
        (
            Vec3::new(0.0, 0.124, -0.126),
            Vec3::new(0.0, -0.083, 0.0),
            bow * Quat::from_rotation_z(PI - 1.26),
        )
    } else {
        (
            Vec3::new(-0.030, 0.124, -0.100),
            Vec3::new(-0.018, -0.139, 0.0),
            bow * Quat::from_rotation_x(0.16)
                * Quat::from_rotation_y(0.30)
                * Quat::from_rotation_z(PI - 0.60),
        )
    };
    let wrist = rest.head.translation + bow * (rest.head.scale * eye) - hand * contact;
    let reach = wrist - LEFT_SHOULDER;
    let distance = reach.length();
    let axis = reach / distance;
    let pole = Vec3::new(-0.9, -1.0, -0.6);
    let out = (pole - axis * pole.dot(axis)).normalize();
    let a = UPPER_ARM_LENGTH;
    let b = FOREARM_LENGTH;
    let along = (a * a + distance * distance - b * b) / (2.0 * distance);
    let elbow = axis * along + out * (a * a - along * along).max(0.0).sqrt();
    let upper = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
    let fore = Quat::from_rotation_arc(Vec3::NEG_Y, upper.inverse() * (reach - elbow).normalize());
    pose.head.blend_over(JointDelta::from_rotation(bow), weight);
    pose.left_upper_arm.blend_over(
        JointDelta::from_rotation(rest.left_upper_arm.rotation.inverse() * upper),
        weight,
    );
    pose.left_forearm.blend_over(
        JointDelta::from_rotation(rest.left_forearm.rotation.inverse() * fore),
        weight,
    );
    Quat::IDENTITY.slerp((upper * fore).inverse() * hand, weight)
}

/// Same wrist as the normal left hand. Keep a sliver of light between
/// the two pads. The other fingers fold back against the palm.
pub(super) fn two_fingers() -> Mesh {
    let palm = loft(
        &[
            Ring::new(0.006, 0.029, 0.025).boxy(2.6),
            Ring::new(-0.030, 0.036, 0.025).boxy(3.0),
            Ring::new(-0.073, 0.040, 0.021).boxy(3.2),
            Ring::new(-0.093, 0.034, 0.014).boxy(3.0),
        ],
        LIMB_SECTORS,
        Caps::BOTH,
        CLOTH_TILE_M,
    );
    let finger = |x: f32, length: f32, curl: f32| {
        loft(
            &[
                Ring::new(0.0, 0.011, 0.013),
                Ring::new(-0.019, 0.011, 0.011),
                Ring::new(0.010 - length, 0.009, 0.009),
                Ring::new(0.003 - length, 0.007, 0.007),
                Ring::new(-length, 0.003, 0.003),
            ],
            10,
            Caps::BOTH,
            CLOTH_TILE_M,
        )
        .rotated_by(Quat::from_rotation_x(-curl))
        .translated_by(Vec3::new(x, -0.076, 0.0))
    };
    let thumb = loft(
        &[
            Ring::new(0.0, 0.017, 0.016),
            Ring::new(-0.029, 0.015, 0.014).at(-0.016, 0.005),
            Ring::new(-0.054, 0.012, 0.011).at(-0.021, 0.010),
            Ring::new(-0.062, 0.006, 0.006).at(-0.020, 0.012),
        ],
        10,
        Caps::BOTH,
        CLOTH_TILE_M,
    )
    .translated_by(Vec3::new(-0.025, -0.020, 0.0));
    merge_meshes([
        palm,
        thumb,
        finger(-0.029, 0.089, 0.0),
        finger(-0.007, 0.096, 0.0),
        finger(0.015, 0.045, 0.88),
        finger(0.032, 0.038, 1.05),
    ])
}
