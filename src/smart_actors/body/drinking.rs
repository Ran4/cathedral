//! Those who sit with the player drink from their pots, lift them in return, and whoever waits on the tables
//! comes with a board of full ones (`features/vardshuskvallen.md`, section 3).
//!
//! Who has a pot, what is in it and how often they have drunk, the engine says
//! (`cathedral_sim::evening::drinks`). A pot goes its own way, from the table to the lips and back
//! ([`Pull`]), and the right arm goes after it, over whatever the body does otherwise. Those who are too
//! far off for their hands to be seen leave theirs on the table.

use cathedral_sim::evening::drinks::Pot;

use super::*;
use crate::{
    evening::{
        PlayerEvening,
        mug::{GRIP, HIGH, MOUTH_M, Pull, Ware, on_the_table, tipped},
    },
    smart_actors::{SmartActorSet, hands::HeldProp, model::actor_id_from_sim},
};

#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (drink, bring)
            .chain_ignore_deferred()
            .after_ignore_deferred(animate_body_pose)
            .in_set(SmartActorSet::Present)
            .run_if(resource_exists::<Ware>)
            .run_if(resource_exists::<PlayerEvening>),
    );
}

/// So near the camera the hands of people are to be seen.
const SEEN_M: f32 = 25.0;
/// The lips, from the joint of the head.
pub(super) const LIPS: Vec3 = Vec3::new(0.0, 0.062, -0.104);
/// Where the foot of a pot is in the hand of whoever stands, and where it is held out, from the joint of the
/// chest.
const HELD: Vec3 = Vec3::new(0.150, 0.035, -0.300);
const OUT: Vec3 = Vec3::new(0.06, 0.210, -0.44);
/// The head goes back with the pot.
const BACK_RAD: f32 = 0.20;
/// Which way the elbow goes.
const ELBOW: Vec3 = Vec3::new(0.62, -0.75, 0.25);
/// Nobody stretches an arm further than this.
const ARM_M: f32 = 0.55;

/// The middle of the board with the pots, from the joint of the chest, and where the hands have it.
const BOARD: Vec3 = Vec3::new(0.0, 0.055, -0.375);
const BY_THE_EDGE_M: f32 = 0.195;
/// So long it takes to have both hands on it.
const TAKES_S: f32 = 0.3;

/// Somebody with a pot of their own.
#[derive(Component)]
pub(in crate::smart_actors) struct Drinker {
    pot: Entity,
    pull: Pull,
    /// How much it is the hand that has it, and not the table.
    held: f32,
    shut: bool,
}

/// Somebody who carries a board of them.
#[derive(Component)]
pub(in crate::smart_actors) struct Bearer {
    board: Entity,
    pots: usize,
    has: f32,
}

type Parts<'w, 's, 'a> = Query<'w, 's, &'a mut Transform, Without<ActorView>>;

/// From the chest and the head to where they stand, as the body has been laid in this frame.
fn joints(rig: &BodyRig, parts: &Parts) -> Option<[Transform; 2]> {
    let [pelvis, torso, head] = [rig.pelvis, rig.torso, rig.head].map(|part| parts.get(part).ok().copied());
    let chest = pelvis? * torso?;
    Some([chest, chest * head?])
}

/// The arm of one side on its way to `shaft`, which runs through `at` towards the thumb, both from where they
/// stand.
fn reach(rig: &BodyRig, parts: &mut Parts, chest: &Transform, side: f32, [at, shaft]: [Vec3; 2], elbow: Vec3, w: f32) {
    let (upper, fore, palm) = if side < 0.0 {
        (rig.left_upper_arm, rig.left_forearm, rig.left_palm)
    } else {
        (rig.right_upper_arm, rig.right_forearm, rig.right_palm)
    };
    let Ok(shoulder) = parts.get(upper).map(|upper| upper.translation) else {
        return;
    };
    let to_chest = chest.compute_affine().inverse();
    let at = to_chest.transform_point3(at) - shoulder;
    let shaft = to_chest.transform_vector3(shaft).normalize();
    let arm = at_work::Arm::grasp(side, at.clamp_length_max(ARM_M), shaft, elbow);
    let wrist = (arm.upper * arm.fore).inverse() * arm.hand;
    for (joint, to) in [(upper, arm.upper), (fore, arm.fore), (palm, wrist)] {
        if let Ok(mut joint) = parts.get_mut(joint) {
            joint.rotation = joint.rotation.slerp(to, w);
        }
    }
}

fn smooth(t: f32) -> f32 {
    smoothstep(0.0, 1.0, t)
}

fn between(a: Transform, b: Transform, t: f32) -> Transform {
    Transform {
        translation: a.translation.lerp(b.translation, t),
        rotation: a.rotation.slerp(b.rotation, t),
        ..a
    }
}

/// Where a pot is before somebody: `stands` is where it is on the table, if there is one, and `to` the way to
/// whom they lift it to. All of it is as seen from where they stand.
fn pot_of(pull: &Pull, held: f32, stands: Option<Transform>, [chest, head]: &[Transform; 2], to: Vec3) -> Transform {
    let level = |at: Vec3, turn: f32| Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turn));
    let in_hand = level(chest.transform_point(HELD), -0.2);
    let rest = between(stands.unwrap_or(in_hand), in_hand, smooth(held));
    let tip = Quat::from_rotation_x(tipped(pull.full) * 0.95 * smooth(pull.tip) + 0.12);
    let lips = head.transform_point(LIPS);
    let drinks = Transform::from_translation(lips - tip * Vec3::new(0.0, HIGH, MOUTH_M))
        .with_rotation(tip * Quat::from_rotation_y(-0.25));
    let turn = to.x.atan2(-to.z).clamp(-0.9, 0.6);
    let way = Quat::from_rotation_y(-turn);
    let out = level(chest.translation + way * (OUT * chest.scale.y), -turn - 0.35);
    let mut pot = between(rest, drinks, smooth(pull.up));
    // Clear of what stands on the table, and of the chin.
    pot.translation.y += 0.05 * (std::f32::consts::PI * smooth(pull.up)).sin();
    between(pot, out, smooth(pull.out))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn drink(
    mut commands: Commands,
    time: Res<Time>,
    (evening, ware, land): (Res<PlayerEvening>, Res<Ware>, crate::ground::Land),
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut people: Query<(Entity, &ActorId, &Transform, &BodyRig, &BodyPoseState, Option<&mut Drinker>), With<ActorView>>,
    mut parts: Parts,
    mut seen: Query<&mut Visibility>,
    mut palms: needle::Palms,
) {
    let drinks = &evening.view.drinks.pots;
    let has_one = |id: &ActorId| drinks.iter().find(|(who, _)| actor_id_from_sim(who) == *id).map(|(_, pot)| pot);
    if drinks.is_empty() && people.iter().all(|(.., drinker)| drinker.is_none()) {
        return;
    }
    let Ok(eye) = camera.single().map(|camera| camera.translation()) else {
        return;
    };
    let (now, seconds) = (time.elapsed_secs_f64(), time.delta_secs().min(0.1));
    for (root, id, at, rig, state, drinker) in &mut people {
        let (pot, mut drinker) = match (has_one(id), drinker) {
            (None, None) => continue,
            (Some(pot), Some(drinker)) => (pot, drinker),
            (None, Some(mut drinker)) => {
                open(&mut drinker, rig, &mut parts, &mut palms);
                commands.entity(drinker.pot).try_despawn();
                commands.entity(root).try_remove::<Drinker>();
                continue;
            }
            (Some(pot), None) => {
                let mut pull = Pull::default();
                pull.step(pot, 0.0);
                let held = if stands(pot).is_some() { 0.0 } else { 1.0 };
                let pot = commands.spawn((
                    Name::new("A pot of the Hungry Ox"),
                    Mesh3d(ware.with(pot.drink, pull.full).clone()),
                    MeshMaterial3d(ware.glaze.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    crowd_fade(),
                    ChildOf(root),
                ));
                let pot = pot.id();
                commands.entity(root).try_insert(Drinker { pot, pull, held, shut: false });
                continue;
            }
        };
        let drinker = &mut *drinker;
        // Whoever holds something out, waves or is led off has no hand for it. What was begun is ended.
        let busy = state.right_arm_target(now).is_some() || state.offer_blend > 0.01 || state.gesture.is_some();
        if !busy || drinker.pull.is_on() {
            drinker.pull.step(pot, seconds);
        }
        let back = Transform::from_rotation(at.rotation.inverse()) * Transform::from_translation(-at.translation);
        let on_table = stands(pot).map(|foot| back * foot.with_translation(land.over(foot.translation)));
        drinker.held = move_toward(drinker.held, if on_table.is_some() { 0.0 } else { 1.0 }, seconds / 0.6);
        let near = state.tier == PoseTier::A && eye.distance(at.translation) < SEEN_M;
        let pull = if near { drinker.pull } else { Pull { full: drinker.pull.full, ..default() } };

        if near && let Ok(mut head) = parts.get_mut(rig.head) {
            let tips = smooth(pull.up) * 0.35 + smooth(pull.tip) * 0.65;
            head.rotation *= Quat::from_rotation_x(BACK_RAD * tips);
        }
        let Some(joints) = joints(rig, &parts) else {
            continue;
        };
        let to = back.transform_point(eye).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let place = pot_of(&pull, drinker.held, on_table, &joints, to);
        let grasp = smooth(pull.grasp.max(drinker.held));
        if near && grasp > 0.0 {
            let bar = [place.transform_point(GRIP), place.rotation * Vec3::Y];
            reach(rig, &mut parts, &joints[0], 1.0, bar, ELBOW, grasp);
            if grasp > 0.85 && !drinker.shut {
                drinker.shut = true;
                at_work::give_shape([at_work::Shape::Loose, at_work::Shape::Shut], rig, &mut palms);
            }
        }
        if !near || grasp < 0.6 {
            open(drinker, rig, &mut parts, &mut palms);
        }
        if let Ok(mut foot) = parts.get_mut(drinker.pot) {
            foot.set_if_neq(place);
        }
        if let Ok(mut seen) = seen.get_mut(drinker.pot) {
            let there = near || on_table.is_some();
            seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
        }
        give(&mut palms, drinker.pot, ware.with(pot.drink, pull.full));
    }
}

/// Another form for a pot or a board.
fn give(palms: &mut needle::Palms, what: Entity, form: &Handle<Mesh>) {
    if let Ok(mut mesh) = palms.meshes.get_mut(what)
        && mesh.0 != *form
    {
        mesh.0 = form.clone();
    }
}

/// Where a pot stands, or nowhere if it is in the hand.
fn stands(pot: &Pot) -> Option<Transform> {
    on_the_table(pot.at?)
}

/// Let go of it.
fn open(drinker: &mut Drinker, rig: &BodyRig, parts: &mut Parts, palms: &mut needle::Palms) {
    if !std::mem::take(&mut drinker.shut) {
        return;
    }
    at_work::give_shape([at_work::Shape::Loose; 2], rig, palms);
    at_work::turn(rig.right_palm, Quat::IDENTITY, parts);
}

/// Whoever brings a round has a board before them with so many pots on it. What they carry otherwise is
/// out of sight meanwhile.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn bring(
    mut commands: Commands,
    time: Res<Time>,
    (evening, ware): (Res<PlayerEvening>, Res<Ware>),
    mut people: Query<(Entity, &ActorId, &BodyRig, &BodyPoseState, Option<&mut Bearer>), With<ActorView>>,
    mut parts: Parts,
    props: Query<(Entity, &HeldProp)>,
    mut seen: Query<&mut Visibility>,
    mut palms: needle::Palms,
) {
    let brings = evening.view.drinks.brings.as_ref();
    let brings = brings.map(|(who, pots)| (actor_id_from_sim(who), usize::from(*pots)));
    if brings.is_none() && people.iter().all(|(.., bearer)| bearer.is_none()) {
        return;
    }
    let seconds = time.delta_secs().min(0.1);
    for (root, id, rig, state, bearer) in &mut people {
        let pots = brings.as_ref().filter(|(who, _)| who == id).map(|(_, pots)| *pots);
        let Some(mut bearer) = bearer else {
            if let Some(pots) = pots {
                let board = commands.spawn((
                    Name::new("A board with pots"),
                    Mesh3d(ware.board(pots).clone()),
                    MeshMaterial3d(ware.glaze.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    crowd_fade(),
                    ChildOf(root),
                ));
                let board = board.id();
                commands.entity(root).try_insert(Bearer { board, pots, has: 0.0 });
            }
            continue;
        };
        let near = state.tier == PoseTier::A;
        bearer.has = move_toward(bearer.has, if pots.is_some() && near { 1.0 } else { 0.0 }, seconds / TAKES_S);
        if let Some(pots) = pots.filter(|pots| *pots != bearer.pots) {
            bearer.pots = pots;
            give(&mut palms, bearer.board, ware.board(pots));
        }
        let shows = bearer.has >= 0.6;
        let held = props.iter().filter(|(_, prop)| prop.actor == *id && prop.side == BodySide::Left);
        for (part, on) in held.map(|(prop, _)| (prop, !shows)).chain([(bearer.board, shows)]) {
            if let Ok(mut seen) = seen.get_mut(part) {
                seen.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
        if bearer.has <= 0.0 {
            at_work::give_shape([at_work::Shape::Loose; 2], rig, &mut palms);
            for palm in [rig.left_palm, rig.right_palm] {
                at_work::turn(palm, Quat::IDENTITY, &mut parts);
            }
            if pots.is_none() {
                commands.entity(bearer.board).try_despawn();
                commands.entity(root).try_remove::<Bearer>();
            }
            continue;
        }
        let Some([chest, _]) = joints(rig, &parts) else {
            continue;
        };
        let middle = chest.transform_point(BOARD);
        let w = smooth(bearer.has);
        for side in [-1.0, 1.0] {
            let bar = [middle + Vec3::new(side * BY_THE_EDGE_M, 0.004, 0.02), Vec3::NEG_Z];
            reach(rig, &mut parts, &chest, side, bar, Vec3::new(0.45, -1.0, 0.45), w);
        }
        at_work::give_shape([at_work::Shape::Shut; 2], rig, &mut palms);
        if let Ok(mut board) = parts.get_mut(bearer.board) {
            board.set_if_neq(Transform::from_translation(middle));
        }
    }
}
