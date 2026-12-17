//! Noll's planted foot rides one board through two board widths. The other
//! boot clears the rising planks, then takes his weight. Walking the same
//! curve backwards checks the load on its way down.

use super::*;
use crate::city::treadwheel::{AXLE_ABOVE_ROOT, FOOT_X, TREAD_ANGLE, TREAD_RADIUS, Tread};

#[derive(Component)]
pub(crate) struct Wheelman {
    boots: [Entity; 2],
    pub(crate) tread: Option<Tread>,
}

impl Wheelman {
    pub(super) fn new(left: Entity, right: Entity) -> Self {
        Self {
            boots: [left, right],
            tread: None,
        }
    }

    pub(super) fn stance(
        &self,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        tier: PoseTier,
    ) -> Option<(&Self, Tread)> {
        if let Some(tread) = self.tread.filter(|_| tier != PoseTier::C) {
            return Some((self, tread));
        }
        // A street boot is rigid on the shin. Give it back on dismount
        // or when the distant body settles into its standing pose.
        for foot in self.boots {
            if let Ok(mut boot) = parts.get_mut(foot)
                && boot.rotation != Quat::IDENTITY
            {
                boot.rotation = Quat::IDENTITY;
            }
        }
        None
    }

    pub(super) fn plant_feet(
        &self,
        pose: &mut PoseDeltas,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        rest: &RestPose,
        phase: f32,
        weight: f32,
    ) {
        let pitches = fit_stride(pose, rest, phase, weight);
        for (foot, pitch) in self.boots.into_iter().zip(pitches) {
            if let Ok(mut boot) = parts.get_mut(foot) {
                boot.rotation = Quat::from_rotation_x(pitch);
            }
        }
    }
}

/// Sagittal plane in pelvis coordinates, positive X forward (-Z on the
/// puppet), positive Y up. Undo the rig's different depth and height scales.
fn ankle(phase: f32, weight: f32, rest: &RestPose) -> (Vec2, f32) {
    let p = (phase - 0.25).rem_euclid(1.0);
    let (board, clearance) = if p < 0.5 {
        (3.0 - 4.0 * p, 0.0)
    } else {
        let swing = TAU * (p - 0.5);
        (2.0 - swing.cos(), 0.12 * swing.sin().powi(2))
    };
    let scale = rest.pelvis.scale;
    let radius = TREAD_RADIUS - FOOT_HEIGHT * scale.y - 0.004;
    let stance = (FOOT_X / radius).asin();
    let angle = stance + (board * TREAD_ANGLE - stance) * weight;
    let r = radius - clearance * weight;
    let forward = (r * angle.sin() - FOOT_X) / scale.z;
    let up = (AXLE_ABOVE_ROOT - r * angle.cos() - rest.pelvis.translation.y) / scale.y;
    let pitch = (angle.sin() * scale.z).atan2(angle.cos() * scale.y);
    (Vec2::new(forward, up), pitch)
}

/// Lower the hips just far enough to reach the trailing tread, then fold
/// each knee by the cosine rule. Keep the sole tangent to its own plank.
fn fit_stride(pose: &mut PoseDeltas, rest: &RestPose, phase: f32, weight: f32) -> [f32; 2] {
    let ankles = [phase, phase + 0.5].map(|p| ankle(p, weight, rest));
    let reach = THIGH_LENGTH + SHIN_LENGTH - 0.003;
    let mut hip = HIP_Y;
    for (point, _) in ankles {
        hip = hip.min(point.y + (reach * reach - point.x * point.x).max(0.0).sqrt());
    }
    pose.pelvis.translation.y = hip - HIP_Y;
    pose.torso.rotation *= Quat::from_rotation_x(-0.15 * weight);
    for arm in [&mut pose.left_forearm, &mut pose.right_forearm] {
        arm.rotation *= Quat::from_rotation_x(0.42 * weight);
    }

    let mut boots = [0.0; 2];
    for (i, ((point, pitch), (thigh, shin))) in ankles
        .into_iter()
        .zip([
            (&mut pose.left_thigh, &mut pose.left_shin),
            (&mut pose.right_thigh, &mut pose.right_shin),
        ])
        .enumerate()
    {
        let down = hip - point.y;
        let knee = ((point.x * point.x + down * down - THIGH_LENGTH.powi(2) - SHIN_LENGTH.powi(2))
            / (2.0 * THIGH_LENGTH * SHIN_LENGTH))
            .clamp(-1.0, 1.0)
            .acos();
        let swing = point.x.atan2(down)
            + (SHIN_LENGTH * knee.sin()).atan2(THIGH_LENGTH + SHIN_LENGTH * knee.cos());
        thigh.rotation = Quat::from_rotation_x(swing);
        shin.rotation = Quat::from_rotation_x(-knee);
        boots[i] = pitch - swing + knee;
    }
    boots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heel_and_toe_ride_one_board_through_the_support_phase() {
        let rest = rest_pose(&build_scales(Build::Male), 1.0);
        for i in 0..=32 {
            let phase = 0.25 + i as f32 / 64.0;
            let mut pose = PoseDeltas::default();
            let boots = fit_stride(&mut pose, &rest, phase, 1.0);
            // Recompose the actual articulated leg out to both ends of the
            // shoe. Its board starts four planks ahead of bottom dead centre.
            let thigh = rest.left_thigh.rotation * pose.left_thigh.rotation;
            let shin = thigh * pose.left_shin.rotation;
            let boot = shin * Quat::from_rotation_x(boots[0]);
            let ankle = rest.left_thigh.translation
                + thigh * rest.left_shin.translation
                + shin * (Vec3::Y * ANKLE_Y);
            let angle = (4.0 - 4.0 * phase) * TREAD_ANGLE;
            let tangent = Vec2::from_angle(angle);
            let outward = Vec2::new(tangent.y, -tangent.x);
            for z in [0.058, -0.168] {
                let sole = pose.pelvis.translation
                    + rest.pelvis.scale * (ankle + boot * Vec3::new(0.0, -FOOT_HEIGHT, z));
                let radial = Vec2::new(FOOT_X - sole.z, sole.y - AXLE_ABOVE_ROOT);
                assert!((radial.dot(outward) - TREAD_RADIUS).abs() < 0.01);
                assert!(radial.dot(tangent).abs() < 0.175);
            }
        }
    }
}
