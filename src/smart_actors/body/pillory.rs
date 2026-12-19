//! Two fixed grips. The prisoner stays in the three apertures whatever
//! the gaze or gesture layers request. Only Gile's left arm is at work.
use super::*;
use crate::{
    city::pillory::{DEPTH, SEAM, WRIST},
    smart_actors::{SmartActorSet, hands::PROP_IN_HAND_Y},
};
use cathedral_sim::custody::pillory::{AUBIN, FEET};

#[derive(Resource, Default, PartialEq)]
pub(crate) struct Duty {
    /// An actual occupant, including on reload. Never inferred from time alone.
    pub day: Option<i64>,
    pub serving: bool,
    pub sounds: bool,
}

#[derive(Component)]
pub(crate) struct Kit(pub(in crate::smart_actors) Entity);

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<Duty>().add_systems(
        PostUpdate,
        pose.after_ignore_deferred(animate_body_pose)
            .in_set(SmartActorSet::Present),
    );
}

// Solve from the shoulder to a point on the forearm in torso space.
// The two stocks constrain the cuffs, the ladle constrains the palm.
fn reach(socket: Vec3, goal: Vec3, length: f32, pole: Vec3) -> (Quat, Quat) {
    let v = goal - socket;
    let axis = v.normalize();
    let bend = (pole - axis * pole.dot(axis)).normalize();
    let arm = UPPER_ARM_LENGTH;
    let along = (arm * arm - length * length + v.length_squared()) / (2.0 * v.length());
    let elbow = axis * along + bend * (arm * arm - along * along).max(0.0).sqrt();
    let upper = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
    let fore = Quat::from_rotation_arc(Vec3::NEG_Y, (v - elbow).normalize());
    (upper, upper.inverse() * fore)
}

fn bent(mut rest: RestPose) -> RestPose {
    rest.torso.rotation = Quat::from_rotation_x(-1.05);
    rest.head.rotation = Quat::from_rotation_x(0.56);
    let inverse = (rest.pelvis.compute_affine() * rest.torso.compute_affine()).inverse();
    let cuff = |side: f32, socket: Vec3| {
        reach(
            socket,
            inverse.transform_point3(vec3(side * WRIST, SEAM + GROUND_Y, -DEPTH)),
            0.195,
            inverse.transform_vector3(vec3(0.0, 0.42, 1.0)),
        )
    };
    (rest.left_upper_arm.rotation, rest.left_forearm.rotation) =
        cuff(-1.0, rest.left_upper_arm.translation);
    (rest.right_upper_arm.rotation, rest.right_forearm.rotation) =
        cuff(1.0, rest.right_upper_arm.translation);
    rest
}

pub(in crate::smart_actors) fn pose(
    mut people: Query<(&ActorId, &Transform, &BodyRig, &mut BodyPoseState, &Kit), With<ActorView>>,
    mut parts: Query<&mut Transform, Without<ActorView>>,
) {
    for (id, root, rig, mut state, kit) in &mut people {
        // On leaving, even a distant stationary body must shed this pose.
        state.at_rest = false;
        if id.0 == AUBIN {
            // Absorb a final separation nudge on the puppet, never on
            // the authoritative actor or on a walker still en route.
            let offset = root.rotation.inverse()
                * (crate::smart_actors::model::vec3_from_sim(FEET) - root.translation);
            let shift = offset.clamp_length_max(0.05);
            let mut rest = bent(state.rest);
            rest.pelvis.translation += shift;
            write_pose(&mut parts, rig, &rest, &PoseDeltas::default());
            if let Ok(mut prop) = parts.get_mut(kit.0) {
                prop.translation = shift + vec3(0.0, 0.889 + GROUND_Y, -DEPTH - 0.075);
            }
        } else {
            let (upper, fore) = reach(
                LEFT_SHOULDER,
                vec3(-0.210, 0.052, -0.418),
                -HAND_ANCHOR_Y - PROP_IN_HAND_Y,
                vec3(-0.6, -1.0, 0.1),
            );
            if let Ok([pelvis, torso, mut arm, mut elbow, mut ladle]) = parts.get_many_mut([
                rig.pelvis,
                rig.torso,
                rig.left_upper_arm,
                rig.left_forearm,
                kit.0,
            ]) {
                arm.rotation = upper;
                elbow.rotation = fore;
                // The handle sits in his palm. Keep the water level even
                // through a breath or an offer in the other hand.
                ladle.translation = Vec3::Y * PROP_IN_HAND_Y;
                ladle.rotation = (pelvis.rotation * torso.rotation * upper * fore).inverse();
            }
        }
    }
}
