//! One foot against the wall, in the lanes off Bellfounders' Yard.
//! All displacement is below the actor root. The mover, conversation
//! distance and first sample of the next walk still start at the spot.

use super::*;
use crate::{
    city::wall_rest::{Frontages, Wall},
    controller::CollisionWorld,
    ground::Land,
    smart_actors::{
        SmartActorSet, WorldClockState,
        actors::{NAME_ANCHOR_Y, NameAnchor, SPEECH_ANCHOR_Y, SpeechAnchor},
        home_doors::HomeDoors,
        local_engine::LocalEngine,
        saving::WorldLoaded,
        targeting::ActorTarget,
    },
};
use cathedral_sim::{Office, nav::residents::SPOT_ARRIVAL_M, round::residents::ResidentPhase};

mod pose;
use pose::Frame;
pub(super) use pose::restore;
#[cfg(debug_assertions)]
mod evidence;
#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    // All the joints, the ray volume and the label offsets written here
    // will be seen together after the next transform propagation.
    app.add_systems(
        PostUpdate,
        prepare
            .after_ignore_deferred(track_reflex_signals)
            .before_ignore_deferred(animate_body_pose)
            .in_set(SmartActorSet::Present),
    );
    #[cfg(debug_assertions)]
    evidence::install(app);
}

/// Only the town's generated residents carry this. Allocate a pose only
/// for the handful of people close enough to see using the wall.
#[derive(Component, Default)]
pub(crate) struct Idler {
    pose: Option<Box<Frame>>,
}

impl Idler {
    pub(super) fn pose(&self) -> Option<&Frame> {
        self.pose.as_deref()
    }
}

#[derive(Clone, Copy)]
struct Place {
    at: Vec2,
    wall: Wall,
}

/// Rank the actual occupants of each street, not the thousands of empty
/// positions. Retain a lean through unrelated comings and goings. Facing,
/// camera distance, clothing and ECS iteration order never choose a body.
#[derive(Default)]
struct Neighbours(HashMap<ActorId, Place>);

impl Neighbours {
    fn choose(&mut self, mirror: &WorldMirror, map: &Frontages) {
        let mut streets = HashMap::<usize, (usize, Vec<_>)>::new();
        for person in mirror.actors() {
            let Some(status) = &person.resident else {
                continue;
            };
            if status.phase != ResidentPhase::Lingering
                || status.destination_spot.is_some()
                || status.optional_walk
                || status.sheltered
            {
                continue;
            }
            let Some(spot) = status.spot.as_ref().and_then(|id| map.0.get(id)) else {
                continue;
            };
            if spot.patch != status.patch {
                continue;
            }
            let (total, clear) = streets.entry(spot.lane).or_default();
            *total += 1;
            if let Some(wall) = spot.wall {
                let id = &person.id;
                let rank = fnv1a(id.0.as_bytes()).wrapping_mul(0x9E37_79B1);
                clear.push((
                    (!self.0.contains_key(id), !wall.plaster, rank, id),
                    Place { at: spot.at, wall },
                ));
            }
        }
        self.0.clear();
        for (total, mut clear) in streets.into_values() {
            clear.sort_unstable_by_key(|&(key, _)| key);
            for ((_, _, _, id), place) in clear.into_iter().take((total + 1) / 3) {
                self.0.insert(id.clone(), place);
            }
        }
    }
}

fn open(clock: &WorldClockState) -> bool {
    clock.present
        && matches!(
            clock.office,
            Office::HighWick | Office::Waning | Office::Lamplight
        )
}

pub(super) fn available(state: &BodyPoseState, now: f64) -> bool {
    state.idle_arms.hands_free
        && !state.carry_target
        && state.carry_blend < 0.001
        && state.right_arm_target(now).is_none()
        && state.offer_blend < 0.001
        && state.gesture.is_none()
        && !state.needle.raised()
        && !state.dance
        && state.dance_blend < 0.001
        && state.talk_blend < 0.001
}

fn still_at(engine: &LocalEngine, id: &ActorId, spot: &str) -> bool {
    let Some((world, round)) = engine.world().zip(engine.round()) else {
        return false;
    };
    let who = cathedral_sim::ActorId::from_raw(&id.0);
    world.is_present(&who)
        && round.resident_reservations().owner(spot) == Some(&who)
        && world.characters.get(&who).is_some_and(|c| {
            c.is_settled()
                && !c.is_walking()
                && c.state.intent.is_none()
                && c.state.resident.as_ref().is_some_and(|s| {
                    s.phase == ResidentPhase::Lingering && s.spot.as_deref() == Some(spot)
                })
        })
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(
    time: Res<Time>,
    clock: Res<WorldClockState>,
    map: Option<Res<Frontages>>,
    mirror: Res<WorldMirror>,
    engine: Option<NonSend<LocalEngine>>,
    doors: Option<Res<HomeDoors>>,
    collision: Option<Res<CollisionWorld>>,
    land: Land,
    inbox: Res<MovementInbox>,
    reflex: Res<ReflexState>,
    mut loads: MessageReader<WorldLoaded>,
    mut neighbours: Local<Neighbours>,
    cameras: Query<&GlobalTransform, With<PlayerCamera>>,
    mut people: Query<
        (
            &ActorId,
            &Transform,
            &BodyRig,
            &mut BodyPoseState,
            &Children,
            &mut ActorTarget,
            &mut Idler,
        ),
        (
            With<ActorView>,
            Without<seated::Seat>,
            Without<Wheelman>,
            Without<pillory::Kit>,
        ),
    >,
    anchors: Query<Has<NameAnchor>, Or<(With<NameAnchor>, With<SpeechAnchor>)>>,
    mut parts: Query<&mut Transform, Without<ActorView>>,
) {
    let replaced = loads.read().count() > 0;
    let Some(map) = map else { return };
    if replaced {
        neighbours.0.clear();
    }
    if mirror.is_changed() || map.is_changed() || replaced {
        neighbours.choose(&mirror, &map);
    }
    if people.is_empty() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let dt = time.delta_secs().min(0.25);
    let eye = cameras.single().ok().map(GlobalTransform::translation);
    let present = open(&clock);
    let busy = reflex.referenced_ids(now);
    for (id, root, rig, mut state, children, mut target, mut idler) in &mut people {
        let place = neighbours.0.get(id).filter(|_| present);
        if place.is_none() && idler.pose.is_none() {
            continue;
        }
        let was_active = idler.pose.is_some();
        let here = root.translation;
        let door = doors
            .as_ref()
            .is_some_and(|d| d.hidden(id) || d.gait(id).is_some());
        // A door owns the full crossing, including its first step. Never
        // sweep from a previous world or across a teleport.
        let reset = replaced
            || door
            || state.limp.is_some()
            || state.tier != PoseTier::A
            || eye.is_none_or(|p| p.distance_squared(here) > TIER_A_DISTANCE_M.powi(2))
            || idler
                .pose()
                .is_some_and(|f| f.start.distance_squared(here) > 1.5 * 1.5);
        let sample = inbox.0.get(id);
        let walking = state.walk_blend > 0.001
            || sample.is_some_and(|s| {
                s.speed >= SETTLED_SPEED_MPS as f32
                    && state
                        .history
                        .is_none_or(|h| h.seq != s.seq || now - h.t0 <= SAMPLE_STALE_SECONDS)
            });
        let free = available(&state, now)
            && !walking
            && !busy.contains(id)
            && !sample.is_some_and(|s| s.swaddle_lift.is_some());
        let next = place.filter(|place| {
            !reset
                && free
                && (land.level(here).y + GROUND_Y).abs() < 0.05
                && here.xz().distance(place.at) <= SPOT_ARRIVAL_M as f32 + 0.0001
                && engine.as_ref().is_none_or(|engine| {
                    mirror
                        .actor(id)
                        .and_then(|a| a.resident.as_ref()?.spot.as_deref())
                        .is_some_and(|spot| still_at(engine, id, spot))
                })
        });
        if reset {
            if was_active {
                // There is no push-off envelope across a load or a door.
                // Start the next ordinary hand pose with loose wrists.
                state.idle_arms.release(rig, &mut parts);
            }
            idler.pose = None;
        } else {
            if let Some(place) = next
                && idler.pose.is_none()
            {
                let gear = mirror.actor(id).unwrap().appearance.headgear;
                idler.pose = Some(Box::new(Frame::new(place.wall, here, gear, state.seed)));
            }
            if let Some(frame) = idler.pose.as_deref_mut() {
                let stay = next.is_some_and(|p| p.wall == frame.wall);
                frame.step(root, &state.rest, dt, stay, walking);
                if frame.progress == 0. {
                    idler.pose = None;
                } else {
                    frame.watch(eye, state.rest.pelvis.scale.y, collision.as_deref(), now);
                }
            }
        }
        if idler.pose.is_none() {
            if !was_active {
                continue;
            }
            pose::restore(rig, &mut parts);
        }
        // Keep the focus ray on the visible body. The separate range
        // test in targeting still measures from the unchanged root.
        let offset = idler
            .pose()
            .map_or(Vec3::ZERO, |f| f.local(root, f.body.translation));
        let drop = head_drop(state.rest.pelvis.scale.y);
        let centre = offset - Vec3::Y * (0.5 * drop);
        if target.center != centre {
            target.center = centre;
        }
        let anchor = idler
            .pose()
            .map_or(Vec3::ZERO, |f| f.local(root, f.eyes.translation));
        for child in children.iter() {
            let Ok(name) = anchors.get(child) else {
                continue;
            };
            let y = if name { NAME_ANCHOR_Y } else { SPEECH_ANCHOR_Y };
            if let Ok(mut part) = parts.get_mut(child) {
                let at = anchor + Vec3::Y * (y - drop);
                if part.translation != at {
                    part.translation = at;
                }
            }
        }
    }
}
