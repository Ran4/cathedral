//! Gaze targeting for stationary smart actors, and the player's sight of the
//! one the engine has them watch (M10).
//!
//! Actor bodies deliberately do not participate in the character controller's
//! collision world.  This module ray-tests the small set of semantic actor
//! volumes and asks the collision world, and the active barriers of shut doors
//! and gates, only for the nearest obstruction.

use bevy::prelude::*;
use cathedral_sim::things::Sighting;

use crate::controller::{
    CollisionWorld, DynamicBarrier, PlayerCamera, PlayerController, SeeThrough,
};
use crate::map::MapState;

use super::bridge::{BridgeCommand, BridgeHandle};
use super::config_menu::ConfigMenuState;
use super::interaction::PlayerSpatialState;
use super::inventory_ui::{InventoryUiState, PlayerThings};
use super::journal_ui::JournalUiState;
use super::model::ActorId;
use super::saving::WorldLoaded;

/// Maximum body-centre distance at which an actor can be identified under the
/// crosshair. This visual focus has no effect on who hears microphone speech.
pub const ACTOR_FOCUS_RADIUS_M: f32 = 20.0;

/// Maximum body-centre distance at which items can be exchanged.
pub const ITEM_FOCUS_RADIUS_M: f32 = 4.0;

const RAY_EPSILON: f32 = 1.0e-6;

/// How far off the player keeps somebody in view, and how far from the middle
/// of where the camera looks.
const SIGHT_RANGE_M: f32 = 30.0;
const SIGHT_CONE_DEGREES: f32 = 35.0;

/// How much nearer than the watched body something solid must be to hide it,
/// so the wall they brush past or the doorway they stand in does not.
pub(super) const SIGHT_SLACK_M: f32 = 0.3;

/// A local-space, axis-aligned interaction volume attached to an actor root.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ActorTarget {
    pub center: Vec3,
    pub half_extents: Vec3,
}

impl ActorTarget {
    pub const fn new(center: Vec3, half_extents: Vec3) -> Self {
        Self {
            center,
            half_extents,
        }
    }
}

impl Default for ActorTarget {
    fn default() -> Self {
        Self::new(Vec3::ZERO, Vec3::new(0.52, 0.93, 0.52))
    }
}

/// One unobstructed actor hit under the centre of the camera.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusedActor {
    pub actor_id: ActorId,
    pub entity: Entity,
    /// Distance along the centre-camera ray to the target volume.
    pub ray_distance_m: f32,
    /// Full three-dimensional distance between body centres.
    pub body_distance_m: f32,
}

/// Current gaze targets for visual context and item interactions.
///
/// The two values are intentionally independent. An actor can remain identified
/// between four and twenty metres while item interaction is disabled.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct ActorFocus {
    pub actor: Option<FocusedActor>,
    pub item: Option<FocusedActor>,
}

/// Ordered before microphone onset and typed input forwarding. The simulation
/// measures dwell from these samples; a crossing body never becomes a sustained
/// focus merely because it hit one ray. Hearing remains the full physical set.
pub(super) fn forward_conversation_attention(
    focus: Res<ActorFocus>,
    handle: Res<super::bridge::BridgeHandle>,
    runtime: Res<super::SmartActorRuntime>,
) {
    if runtime.interactions_enabled() {
        let _ = handle.try_send(super::bridge::BridgeCommand::PlayerAttention {
            actor_id: focus.actor.as_ref().map(|actor| actor.actor_id.clone()),
        });
    }
}

#[derive(Debug, Clone, Copy)]
struct TargetCandidate {
    center: Vec3,
    half_extents: Vec3,
    body_center: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TargetHit {
    index: usize,
    ray_distance: f32,
    body_distance: f32,
}

/// Updates both focus bands from the unique player camera.
///
/// Run this after transform propagation and before collecting interaction input.
pub fn update_actor_focus(
    mut focus: ResMut<ActorFocus>,
    doors: Option<Res<super::home_doors::HomeDoors>>,
    cameras: Query<&GlobalTransform, With<PlayerCamera>>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    actors: Query<(Entity, &ActorId, &ActorTarget, &GlobalTransform)>,
    collision_world: Res<CollisionWorld>,
    barriers: Query<(&DynamicBarrier, &Transform), Without<SeeThrough>>,
    map: Option<Res<MapState>>,
) {
    let (Ok(camera), Ok(player)) = (cameras.single(), players.single()) else {
        *focus = ActorFocus::default();
        return;
    };

    let origin = camera.translation();
    let body_origin = player.translation();
    // Who looks down at the map in their hands still faces whom they faced.
    let tilt = Quat::from_rotation_x(-map.map_or(0.0, |map| map.tilt));
    let direction = camera.rotation() * tilt * Vec3::NEG_Z;
    // A shut door's leaf, or a shut gate, hides who stands behind it as a wall
    // does, and a grate does not: the barriers that stop the player, as the controller builds them.
    let wall_distance = collision_world
        .nearest_ray_hit(origin, direction, ACTOR_FOCUS_RADIUS_M)
        .into_iter()
        .chain(
            barriers
                .iter()
                .filter(|(barrier, _)| barrier.active)
                .filter_map(|(barrier, transform)| {
                    ray_aabb_distance(origin, direction, transform.translation, barrier.half_size)
                }),
        )
        .min_by(f32::total_cmp);

    // Focus can only land within ACTOR_FOCUS_RADIUS_M of the player's body;
    // pre-cull the whole-cast query on a cheap squared distance (with a small
    // margin for actor extents) so the sort below handles a handful of
    // records, not all ~510.
    let cull_radius = ACTOR_FOCUS_RADIUS_M + 2.0;
    let mut actor_records: Vec<_> = actors
        .iter()
        .filter(|(_, id, _, transform)| {
            transform.translation().distance_squared(body_origin) <= cull_radius * cull_radius
                && doors.as_ref().is_none_or(|doors| {
                    doors.within_reach(id, body_origin, ACTOR_FOCUS_RADIUS_M)
                })
        })
        .map(|(entity, actor_id, target, transform)| {
            let (center, half_extents) = world_aabb(*target, transform);
            (
                entity,
                actor_id,
                TargetCandidate {
                    center,
                    half_extents,
                    body_center: transform.translation(),
                },
            )
        })
        .collect();
    actor_records.sort_by(|left, right| left.1.0.cmp(&right.1.0));
    let candidates: Vec<_> = actor_records
        .iter()
        .map(|(_, _, candidate)| *candidate)
        .collect();

    focus.actor = nearest_visible_target(
        origin,
        direction,
        body_origin,
        ACTOR_FOCUS_RADIUS_M,
        wall_distance,
        &candidates,
    )
    .map(|hit| focused_actor(&actor_records, hit));

    // A wall farther than four metres cannot affect item focus. Keeping the
    // already-computed distance avoids a second traversal of the static boxes.
    focus.item = nearest_visible_target(
        origin,
        direction,
        body_origin,
        ITEM_FOCUS_RADIUS_M,
        wall_distance,
        &candidates,
    )
    .map(|hit| focused_actor(&actor_records, hit))
    .filter(|hit| {
        doors.as_ref().is_none_or(|doors| {
            doors.within_reach(&hit.actor_id, body_origin, ITEM_FOCUS_RADIUS_M)
        })
    });
}

fn focused_actor(records: &[(Entity, &ActorId, TargetCandidate)], hit: TargetHit) -> FocusedActor {
    let (entity, actor_id, _) = records[hit.index];
    FocusedActor {
        actor_id: actor_id.clone(),
        entity,
        ray_distance_m: hit.ray_distance,
        body_distance_m: hit.body_distance,
    }
}

/// What the player's eyes at `origin`, looking along `forward`, make of the
/// middle of somebody's body at `target`: in view; in range and in view but
/// for something solid in the way, a static collider or one of `barriers`
/// (the active ones, each its centre and half size); or not in view. An
/// overlay drawn over the city is looking away from it.
pub fn sighting(
    origin: Vec3,
    forward: Vec3,
    target: Vec3,
    collision: &CollisionWorld,
    barriers: &[(Vec3, Vec3)],
    overlay_open: bool,
) -> Sighting {
    let offset = target - origin;
    let distance = offset.length();
    let (Some(along), Some(forward)) = (offset.try_normalize(), forward.try_normalize()) else {
        return Sighting::Away;
    };
    if overlay_open
        || distance > SIGHT_RANGE_M
        || along.dot(forward) < SIGHT_CONE_DEGREES.to_radians().cos()
    {
        return Sighting::Away;
    }
    let hidden = collision
        .nearest_ray_hit(origin, along, distance)
        .into_iter()
        .chain(
            barriers
                .iter()
                .filter_map(|&(centre, half)| ray_aabb_distance(origin, along, centre, half)),
        )
        .any(|hit| hit < distance - SIGHT_SLACK_M);
    if hidden {
        Sighting::Walled
    } else {
        Sighting::Seen
    }
}

/// The last sample [`report_watch_sight`] sent, and of whom. Forgotten when
/// a load replaces the world and while there is nobody to watch, so the first
/// sample of whoever is watched next is always sent.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub(super) struct WatchSight(pub Option<(ActorId, Sighting)>);

/// While the engine names somebody to watch ([`PlayerThings::watch`]), tell
/// it what the camera makes of the middle of their body whenever that
/// changes. The journal, the I-screen, the settings menu or the full map open
/// is looking away. After a load, or a start from a slot, nothing is said
/// until the player stands where the save put them and the watched body is
/// there to aim at: the camera and the bodies of the moment before would
/// break off the watch the save kept. Somebody already sampled who has no
/// body any more is out of sight.
#[allow(clippy::too_many_arguments)]
pub(super) fn report_watch_sight(
    things: Res<PlayerThings>,
    doors: Option<Res<super::home_doors::HomeDoors>>,
    spatial: Res<PlayerSpatialState>,
    journal: Res<JournalUiState>,
    inventory: Res<InventoryUiState>,
    menu: Res<ConfigMenuState>,
    map: Option<Res<MapState>>,
    cameras: Query<&GlobalTransform, With<PlayerCamera>>,
    bodies: Query<(&ActorId, &ActorTarget, &GlobalTransform)>,
    collision_world: Res<CollisionWorld>,
    barriers: Query<(&DynamicBarrier, &Transform), Without<SeeThrough>>,
    handle: Res<BridgeHandle>,
    mut loads: MessageReader<WorldLoaded>,
    mut sent: ResMut<WatchSight>,
) {
    if loads.read().count() > 0 {
        sent.0 = None;
    }
    let Some(watched) = things.watch.as_ref() else {
        if sent.0.is_some() {
            sent.0 = None;
        }
        return;
    };
    if spatial.restoring() {
        return;
    }
    let Ok(camera) = cameras.single() else {
        return;
    };
    let sighting = match bodies.iter().find(|(id, ..)| *id == watched) {
        Some((_, target, transform)) => {
            let overlay_open = journal.open
                || inventory.open
                || menu.open
                || map.is_some_and(|map| map.open);
            let barriers: Vec<(Vec3, Vec3)> = barriers
                .iter()
                .filter(|(barrier, _)| barrier.active)
                .map(|(barrier, transform)| (transform.translation, barrier.half_size))
                .collect();
            let sight = sighting(
                camera.translation(),
                *camera.forward(),
                world_aabb(*target, transform).0,
                &collision_world,
                &barriers,
                overlay_open,
            );
            if sight == Sighting::Seen && doors.as_ref().is_some_and(|d| d.hidden(watched)) {
                Sighting::Walled
            } else {
                sight
            }
        }
        None if sent.0.as_ref().is_some_and(|(actor, _)| actor == watched) => Sighting::Away,
        None => return,
    };
    let sample = (watched.clone(), sighting);
    if sent.0.as_ref() == Some(&sample) {
        return;
    }
    let command = BridgeCommand::PlayerSight {
        actor_id: watched.clone(),
        sighting,
    };
    if handle.try_send(command).is_ok() {
        sent.0 = Some(sample);
    }
}

fn world_aabb(target: ActorTarget, transform: &GlobalTransform) -> (Vec3, Vec3) {
    let affine = transform.affine();
    let matrix = affine.matrix3;
    let local_half = target.half_extents.abs();
    let world_half = matrix.x_axis.abs() * local_half.x
        + matrix.y_axis.abs() * local_half.y
        + matrix.z_axis.abs() * local_half.z;

    (affine.transform_point3(target.center), world_half.into())
}

fn nearest_visible_target(
    origin: Vec3,
    direction: Vec3,
    body_origin: Vec3,
    max_body_distance: f32,
    wall_distance: Option<f32>,
    candidates: &[TargetCandidate],
) -> Option<TargetHit> {
    if !origin.is_finite()
        || !direction.is_finite()
        || !body_origin.is_finite()
        || !max_body_distance.is_finite()
        || max_body_distance < 0.0
    {
        return None;
    }

    let direction = direction.try_normalize()?;
    let max_distance_squared = max_body_distance * max_body_distance;

    candidates
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            if !candidate.center.is_finite()
                || !candidate.half_extents.is_finite()
                || !candidate.body_center.is_finite()
                || candidate.half_extents.cmplt(Vec3::ZERO).any()
            {
                return None;
            }

            let body_distance_squared = body_origin.distance_squared(candidate.body_center);
            if body_distance_squared > max_distance_squared {
                return None;
            }

            let ray_distance =
                ray_aabb_distance(origin, direction, candidate.center, candidate.half_extents)?;
            if wall_distance.is_some_and(|wall| wall <= ray_distance) {
                return None;
            }
            if ray_distance == 0.0 && !stands_before(origin, direction, candidate.center) {
                return None;
            }

            Some(TargetHit {
                index,
                ray_distance,
                body_distance: body_distance_squared.sqrt(),
            })
        })
        .min_by(|left, right| {
            left.ray_distance
                .total_cmp(&right.ray_distance)
                .then_with(|| left.index.cmp(&right.index))
        })
}

/// Of somebody so close that the eye is within their volume: whether the player looks at them, and
/// not past them. Whoever brushes by at the player's side is no more in view than one behind them.
fn stands_before(origin: Vec3, direction: Vec3, center: Vec3) -> bool {
    let to_them = (center - origin).xz();
    to_them.dot(direction.xz().normalize_or_zero()) > to_them.length() * 0.7
}

/// Returns the entry distance for a ray and axis-aligned box.
pub(super) fn ray_aabb_distance(
    origin: Vec3,
    direction: Vec3,
    center: Vec3,
    half_extents: Vec3,
) -> Option<f32> {
    if !origin.is_finite()
        || !direction.is_finite()
        || !center.is_finite()
        || !half_extents.is_finite()
        || half_extents.cmplt(Vec3::ZERO).any()
    {
        return None;
    }

    let min = center - half_extents;
    let max = center + half_extents;
    let mut entry: f32 = 0.0;
    let mut exit = f32::INFINITY;

    for axis in 0..3 {
        let origin_axis = origin[axis];
        let direction_axis = direction[axis];
        if direction_axis.abs() <= RAY_EPSILON {
            if origin_axis < min[axis] || origin_axis > max[axis] {
                return None;
            }
            continue;
        }

        let inverse = direction_axis.recip();
        let mut near = (min[axis] - origin_axis) * inverse;
        let mut far = (max[axis] - origin_axis) * inverse;
        if near > far {
            std::mem::swap(&mut near, &mut far);
        }
        entry = entry.max(near);
        exit = exit.min(far);
        if entry > exit {
            return None;
        }
    }

    (exit >= 0.0).then_some(entry.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(z: f32) -> TargetCandidate {
        TargetCandidate {
            center: Vec3::new(0.0, 0.0, z),
            half_extents: Vec3::splat(0.5),
            body_center: Vec3::new(0.0, 0.0, z),
        }
    }

    #[test]
    fn ray_aabb_returns_entry_distance_and_rejects_misses() {
        assert_eq!(
            ray_aabb_distance(Vec3::ZERO, Vec3::Z, Vec3::Z * 5.0, Vec3::splat(0.5)),
            Some(4.5)
        );
        assert_eq!(
            ray_aabb_distance(Vec3::X * 2.0, Vec3::Z, Vec3::Z * 5.0, Vec3::splat(0.5)),
            None
        );
    }

    #[test]
    fn nearest_actor_volume_wins_independent_of_input_order() {
        let targets = [target(8.0), target(3.0), target(12.0)];
        let hit = nearest_visible_target(Vec3::ZERO, Vec3::Z, Vec3::ZERO, 20.0, None, &targets)
            .expect("an actor should be hit");

        assert_eq!(hit.index, 1);
        assert_eq!(hit.ray_distance, 2.5);
    }

    #[test]
    fn static_wall_blocks_actor_but_not_actor_in_front_of_it() {
        let targets = [target(8.0), target(3.0)];
        let hit =
            nearest_visible_target(Vec3::ZERO, Vec3::Z, Vec3::ZERO, 20.0, Some(5.0), &targets)
                .expect("near actor should remain visible");
        assert_eq!(hit.index, 1);

        assert_eq!(
            nearest_visible_target(Vec3::ZERO, Vec3::Z, Vec3::ZERO, 20.0, Some(2.0), &targets,),
            None
        );
    }

    #[test]
    fn body_distance_cutoffs_are_inclusive() {
        let actor_edge = target(ACTOR_FOCUS_RADIUS_M);
        let item_edge = target(ITEM_FOCUS_RADIUS_M);

        assert!(
            nearest_visible_target(
                Vec3::ZERO,
                Vec3::Z,
                Vec3::ZERO,
                ACTOR_FOCUS_RADIUS_M,
                None,
                &[actor_edge],
            )
            .is_some()
        );
        assert!(
            nearest_visible_target(
                Vec3::ZERO,
                Vec3::Z,
                Vec3::ZERO,
                ITEM_FOCUS_RADIUS_M,
                None,
                &[item_edge],
            )
            .is_some()
        );
        assert!(
            nearest_visible_target(
                Vec3::ZERO,
                Vec3::Z,
                Vec3::ZERO,
                ITEM_FOCUS_RADIUS_M,
                None,
                &[target(ITEM_FOCUS_RADIUS_M + 0.001)],
            )
            .is_none()
        );
    }

    #[test]
    fn origin_inside_target_hits_at_zero() {
        let hit =
            nearest_visible_target(Vec3::ZERO, Vec3::Z, Vec3::ZERO, 4.0, None, &[target(0.4)])
                .expect("origin starts inside target");
        assert_eq!(hit.ray_distance, 0.0);
    }

    /// The pictures of build 59 offered a pen through a shut door, to somebody who went by at the
    /// player's shoulder.
    #[test]
    fn nobody_at_the_players_side_or_back_is_under_the_crosshair() {
        for to_them in [Vec3::X * 0.4, Vec3::X * -0.4, Vec3::Z * -0.4, Vec3::ZERO] {
            let mut beside = target(0.0);
            beside.center += to_them;
            beside.body_center += to_them;
            let door = Some(3.0);
            for look in [Vec3::Z, Vec3::new(0.0, -0.5, 1.0), Vec3::NEG_Y] {
                let hit =
                    nearest_visible_target(Vec3::ZERO, look, Vec3::ZERO, 4.0, door, &[beside]);
                assert_eq!(hit, None, "{to_them} {look}");
            }
        }
    }

    /// Somebody 10 m ahead, 20° off the middle of the view: in view with
    /// nothing between, behind a wall halfway there, and not behind one that
    /// stands at their back or that they brush against.
    #[test]
    fn sighting_is_seen_unless_something_solid_stands_short_of_the_target() {
        let target = Quat::from_rotation_y(20f32.to_radians()) * Vec3::NEG_Z * 10.0;
        let open = CollisionWorld::default();
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::NEG_Z, target, &open, &[], false),
            Sighting::Seen
        );

        let mut walled = CollisionWorld::default();
        walled.add_box(Vec3::new(-10.0, -2.0, -5.5), Vec3::new(10.0, 2.0, -5.0));
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::NEG_Z, target, &walled, &[], false),
            Sighting::Walled
        );

        let mut behind = CollisionWorld::default();
        behind.add_box(Vec3::new(-10.0, -2.0, -12.0), Vec3::new(10.0, 2.0, -11.0));
        let brushed = target - target.normalize() * 0.2;
        behind.add_box(brushed - Vec3::splat(0.05), brushed + Vec3::splat(0.05));
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::NEG_Z, target, &behind, &[], false),
            Sighting::Seen
        );
    }

    /// A shut door's barrier hides as a wall does; out of range, outside the
    /// cone, or with an overlay over the city, nobody is in view.
    #[test]
    fn sighting_walls_at_a_barrier_and_is_away_out_of_range_cone_or_under_an_overlay() {
        let open = CollisionWorld::default();
        let ahead = Vec3::NEG_Z * 10.0;
        let leaf = [(Vec3::NEG_Z * 4.0, Vec3::new(1.0, 2.0, 0.1))];
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::NEG_Z, ahead, &open, &leaf, false),
            Sighting::Walled
        );
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::NEG_Z, ahead, &open, &[], true),
            Sighting::Away
        );
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::NEG_Z, Vec3::NEG_Z * 30.5, &open, &[], false),
            Sighting::Away
        );
        let wide = Quat::from_rotation_y(36f32.to_radians()) * ahead;
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::NEG_Z, wide, &open, &[], false),
            Sighting::Away
        );
        // Out of view is out of view, whatever stands in the way.
        assert_eq!(
            sighting(Vec3::ZERO, Vec3::Z, ahead, &open, &leaf, false),
            Sighting::Away
        );
    }

    #[test]
    fn camera_ray_and_body_proximity_use_distinct_origins() {
        let candidate = TargetCandidate {
            center: Vec3::new(0.0, 1.5, 5.0),
            half_extents: Vec3::new(0.5, 1.0, 0.5),
            body_center: Vec3::new(0.0, 0.0, 5.0),
        };
        let camera_origin = Vec3::new(0.0, 1.5, 0.0);

        assert!(
            nearest_visible_target(camera_origin, Vec3::Z, Vec3::ZERO, 5.0, None, &[candidate],)
                .is_some()
        );
        assert!(
            nearest_visible_target(
                camera_origin,
                Vec3::Z,
                Vec3::new(0.0, 0.0, -0.01),
                5.0,
                None,
                &[candidate],
            )
            .is_none()
        );
    }
}
