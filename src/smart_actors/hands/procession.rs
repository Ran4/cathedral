//! Borrowed brooms on the existing hand rig. The round owns the feet
//! and the ordinary gesture channel owns Crake's head.
use super::{ActorId, BodyRig, GripHolds, ItemPropAssets, PROP_IN_HAND_Y, body};
use crate::smart_actors::{SmartActorSet, local_engine::LocalEngine};
use bevy::prelude::*;
use cathedral_sim::round::procession::{BEARERS, PROVOST, ProcessionPose};

#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<Practice>()
        .add_systems(
            PostUpdate,
            follow_round
                .before_ignore_deferred(super::reconcile_hand_props)
                .in_set(SmartActorSet::ReconcileMirror),
        )
        .add_systems(
            PostUpdate,
            pose.after_ignore_deferred(body::animate_body_pose)
                .in_set(SmartActorSet::Present),
        );
}

#[derive(Resource, Default, PartialEq)]
pub(in crate::smart_actors) struct Practice(Option<ProcessionPose>);

impl Practice {
    pub(super) fn carries(&self, id: &ActorId) -> bool {
        self.0.is_some() && (id.0 == PROVOST || BEARERS.contains(&id.0.as_str()))
    }
}

fn follow_round(engine: NonSend<LocalEngine>, mut practice: ResMut<Practice>) {
    practice.set_if_neq(Practice(engine.round().and_then(|r| r.procession_pose())));
}

#[derive(Component)]
pub(in crate::smart_actors) struct Kit {
    prop: Entity,
    bandage: Option<Entity>,
    pub(super) offering: bool,
    reach: f32,
}

impl Kit {
    pub(super) fn put_away(&self, commands: &mut Commands, root: Entity) {
        for part in std::iter::once(self.prop).chain(self.bandage) {
            commands.entity(part).try_despawn();
        }
        commands.entity(root).remove::<Self>();
    }
}

const SHAFT: Vec3 = Vec3::new(0.0, 0.0, -0.44);
// Pelvis space. Like the boots this end stays on the stones when
// stature changes, even as the shoulders lean over the handle.
const CANE: Vec3 = Vec3::new(-0.31, 0.10, -0.27);

pub(super) fn equip(
    commands: &mut Commands,
    assets: &ItemPropAssets,
    root: Entity,
    rig: &BodyRig,
    id: &ActorId,
    offering: bool,
) {
    let mut wear = |name: &'static str, key: &str, parent, at| {
        commands
            .spawn((
                Name::new(name),
                Mesh3d(assets.models[key].clone()),
                MeshMaterial3d(assets.painted.clone()),
                Transform::from_translation(at),
                body::crowd_fade(),
                ChildOf(parent),
            ))
            .id()
    };
    let (prop, bandage) = if id.0 == PROVOST {
        (
            wear("Crake's cane", "walking_stick", rig.pelvis, CANE),
            Some(wear("Bound foot", "foot_wrap", rig.right_shin, Vec3::ZERO)),
        )
    } else {
        (
            wear("Practice broom", "rehearsal_broom", rig.torso, SHAFT),
            None,
        )
    };
    commands.entity(root).insert(Kit {
        prop,
        bandage,
        offering,
        reach: 0.0,
    });
}

// Two links to the centre of the palm. Solve in torso space so both
// hands stay on the same piece of wood under stride, build and breath.
pub(super) fn grip(side: f32, palm: Vec3) -> [Quat; 2] {
    let shoulder = body::LEFT_SHOULDER * vec3(-side, 1.0, 1.0);
    let to = palm - shoulder;
    let axis = to.normalize();
    let pole = vec3(side * 0.58, -1.0, 0.1);
    let bend = (pole - axis * pole.dot(axis)).normalize();
    let arm = 0.30;
    let hand = 0.30 - PROP_IN_HAND_Y;
    let along = (arm * arm - hand * hand + to.length_squared()) / (2.0 * to.length());
    let elbow = axis * along + bend * (arm * arm - along * along).max(0.0).sqrt();
    let upper = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
    let fore = Quat::from_rotation_arc(Vec3::NEG_Y, (to - elbow).normalize());
    [upper, upper.inverse() * fore]
}

fn pose(
    time: Res<Time>,
    practice: Res<Practice>,
    holds: Res<GripHolds>,
    mut people: Query<(&ActorId, &BodyRig, &mut Kit)>,
    mut parts: Query<&mut Transform>,
) {
    let Some(state) = practice.0 else { return };
    for (id, rig, mut kit) in &mut people {
        let free = !kit.offering && !holds.by_holder.contains_key(id);
        let mut turn = |part, rotation| {
            if let Ok(mut joint) = parts.get_mut(part)
                && joint.rotation != rotation
            {
                joint.rotation = rotation;
            }
        };
        if id.0 != PROVOST {
            for (side, y, upper, fore) in [
                (-1.0, 0.11, rig.left_upper_arm, rig.left_forearm),
                (1.0, 0.255, rig.right_upper_arm, rig.right_forearm),
            ] {
                if side > 0.0 && !free {
                    continue;
                }
                let [arm, elbow] = grip(side, SHAFT + vec3(0.015 * side, y, 0.0));
                turn(upper, arm);
                turn(fore, elbow);
            }
            continue;
        }

        // Stand on the left foot. The bound boot comes forward, toe
        // clear of the ground, and the weight goes onto the cane.
        turn(rig.right_thigh, Quat::from_rotation_x(0.38));
        turn(rig.right_shin, Quat::from_rotation_x(-0.23));
        turn(
            rig.torso,
            Quat::from_rotation_z(0.12) * Quat::from_rotation_x(-0.08),
        );
        if free {
            // From the near shoulder out towards the square, then lower
            // the hand as the file turns. Leave the head shake untouched.
            let rate = if state.dismissing { 2.7 } else { -2.0 };
            kit.reach = (kit.reach + rate * time.delta_secs()).clamp(0.0, 1.0);
            let u = kit.reach * kit.reach * (3.0 - 2.0 * kit.reach);
            let upper = Quat::from_rotation_arc(Vec3::NEG_Y, vec3(0.50, -0.32, -0.80).normalize());
            let fore = Quat::from_rotation_arc(Vec3::NEG_Y, vec3(0.78, 0.49, -0.50).normalize());
            turn(
                rig.right_upper_arm,
                Quat::from_rotation_z(0.13).slerp(upper, u),
            );
            turn(
                rig.right_forearm,
                Quat::from_rotation_x(0.22).slerp(upper.inverse() * fore, u),
            );
        }
        if let Ok(torso) = parts.get(rig.torso) {
            let at = torso.compute_affine().inverse().transform_point3(CANE);
            let [arm, elbow] = grip(-1.0, at);
            if let Ok(mut joint) = parts.get_mut(rig.left_upper_arm) {
                joint.rotation = arm;
            }
            if let Ok(mut joint) = parts.get_mut(rig.left_forearm) {
                joint.rotation = elbow;
            }
        }
    }
}
