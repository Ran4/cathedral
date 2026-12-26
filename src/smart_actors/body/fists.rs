//! A knife and a hammer are carried in a shut hand with the thumb up, and not across an open one.

use super::*;
use crate::smart_actors::{
    SmartActorSet,
    hands::{self, HeldProp},
};

#[cfg(test)]
mod tests;

/// From the palm forwards, as the hand is modelled, to the palm inwards and the thumb up.
const TURNED_RAD: f32 = -1.40;
/// The things lie so high over an open palm, with their shafts along X and the other end outwards.
const OVER_THE_PALM_M: f32 = 0.035;

fn turned() -> Quat {
    Quat::from_rotation_y(TURNED_RAD)
}

/// The left hand of whoever carries one. It is turned in the mesh, for the hand itself is turned
/// back whenever a habit ends.
pub(super) fn fist() -> Mesh {
    figures::busy_hand(figures::Doing::Gripping, BodySide::Left).rotated_by(turned())
}

/// Where such a thing is in the frame of the left hand.
pub(in crate::smart_actors) fn held() -> Transform {
    let wrist = Vec3::Y * (WRIST_Y - HAND_ANCHOR_Y);
    let shaft = wrist + turned() * at_work::SHAFT;
    Transform::from_translation(shaft - Vec3::Y * OVER_THE_PALM_M).with_rotation(turned())
}

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        shut.after_ignore_deferred(hands::reconcile_hand_props)
            .in_set(SmartActorSet::ReconcileMirror),
    );
}

/// Shuts the hand when there is something to hold, and opens it afterwards. A guest at a table has
/// it out of sight and the hand free.
#[allow(clippy::type_complexity)]
pub(in crate::smart_actors) fn shut(
    assets: Res<BodyAssets>,
    changed: Query<(), (With<HeldProp>, Or<(Added<HeldProp>, Changed<Visibility>)>)>,
    mut gone: RemovedComponents<HeldProp>,
    props: Query<(&HeldProp, &Visibility)>,
    people: Query<(&ActorId, &BodyRig)>,
    mut meshes: Query<&mut Mesh3d>,
) {
    if gone.read().count() == 0 && changed.is_empty() {
        return;
    }
    let shafts = props.iter().filter(|(prop, seen)| {
        prop.side == BodySide::Left
            && **seen != Visibility::Hidden
            && hands::has_a_shaft(&prop.visual_key)
    });
    let holders: HashSet<&ActorId> = shafts.map(|(prop, _)| &prop.actor).collect();
    for (id, rig) in &people {
        let Ok(mut mesh) = meshes.get_mut(rig.left_palm) else {
            continue;
        };
        let holds = holders.contains(id);
        if holds != (mesh.0 == assets.left_fist) {
            mesh.0 = if holds {
                assets.left_fist.clone()
            } else {
                assets.left_hand_mesh.clone()
            };
        }
    }
}
