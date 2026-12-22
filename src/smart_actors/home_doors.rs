//! The door lets its owner in. This is a projection like the puppets:
//! the round, the movement samples, hearing and the save remain untouched.

mod light;
mod passage;

#[cfg(debug_assertions)]
mod evidence;

#[cfg(test)]
mod tests;

use super::{
    actors::ActorView,
    local_engine::LocalEngine,
    model::{ActorId, WorldMirror},
    saving::WorldLoaded,
};
use crate::{
    city::{
        CutMarginProfile,
        home_doors::{HomeLeaf, Threshold, Thresholds},
    },
    controller::PlayerCamera,
    ground::Land,
};
use bevy::{
    ecs::system::SystemParam,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use cathedral_sim::{NavData, Vec3 as Point, round::home_doors::HomeRest};
use passage::{Passage, Stage};
use std::collections::VecDeque;

pub(super) fn install(app: &mut App) {
    app.init_resource::<HomeDoors>().add_message::<Contact>();
    light::install(app);
    #[cfg(debug_assertions)]
    evidence::install(app);
}

#[derive(Clone, Copy, Debug, Message)]
pub(crate) enum Contact {
    Step { at: Vec3, left: bool },
    Latch { at: Vec3 },
}

struct Visit {
    actor: Entity,
    leaf: Entity,
    walk: Passage,
    stature: f32,
    // Restore *before* reconcile and the motion interpolator read a
    // starting point. Neither can inherit the walk through the wall.
    original: Option<Transform>,
}

#[derive(Default)]
struct Swing {
    waiting: VecDeque<ActorId>,
    amount: f32,
    opened: bool,
}

impl Swing {
    fn advance(&mut self, dt: f32) -> bool {
        if self.waiting.is_empty() {
            self.amount = (self.amount - dt / 0.55).max(0.);
        } else {
            self.amount = (self.amount + dt / 0.65).min(1.);
            self.opened |= self.amount == 1.;
        }
        self.amount == 0. && std::mem::take(&mut self.opened)
    }
}

#[derive(Resource, Default)]
pub(crate) struct HomeDoors {
    visits: HashMap<ActorId, Visit>,
    moving: HashMap<Entity, (Threshold, Swing)>,
    previous: HashSet<Entity>,
    nearby: HashSet<Entity>,
    day: Option<f64>,
}

impl HomeDoors {
    pub fn hidden(&self, id: &ActorId) -> bool {
        self.visits.get(id).is_some_and(|visit| visit.walk.hidden)
    }

    pub(super) fn gait(&self, id: &ActorId) -> Option<(f32, f32)> {
        let stride = self.visits.get(id)?.walk.stride;
        Some((stride.phase, stride.speed))
    }

    /// An offset puppet cannot lend its actor a longer reach.
    pub(super) fn within_reach(&self, id: &ActorId, player: Vec3, range: f32) -> bool {
        self.visits.get(id).is_none_or(|v| {
            !v.walk.hidden
                && v.original.is_none_or(|raw| {
                    raw.translation.distance_squared(player) <= range * range
                        && v.walk.position.distance_squared(player.xz()) <= range * range
                })
        })
    }

    fn queue(&mut self) {
        for (_, swing) in self.moving.values_mut() {
            swing.waiting.retain(|id| {
                self.visits
                    .get(id)
                    .is_some_and(|visit| visit.walk.needs_leaf())
            });
        }
        let mut arriving = Vec::new();
        for (id, visit) in &self.visits {
            if visit.walk.needs_leaf() {
                let (_, swing) = self
                    .moving
                    .entry(visit.leaf)
                    .or_insert_with(|| (visit.walk.door, Swing::default()));
                if !swing.waiting.contains(id) {
                    arriving.push((id, visit.leaf));
                }
            }
        }
        // Simultaneous arrivals must not depend on ECS or hash order.
        arriving.sort_unstable_by(|a, b| a.0.cmp(b.0));
        for (id, leaf) in arriving {
            self.moving
                .get_mut(&leaf)
                .unwrap()
                .1
                .waiting
                .push_back(id.clone());
        }
    }
}

pub(super) fn restore(
    mut doors: ResMut<HomeDoors>,
    mut actors: Query<&mut Transform, With<ActorView>>,
) {
    for visit in doors.visits.values_mut() {
        if let Some(raw) = visit.original.take()
            && let Ok(mut root) = actors.get_mut(visit.actor)
        {
            root.set_if_neq(raw);
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct DoorwayView<'w, 's> {
    people: Query<
        'w,
        's,
        (
            Entity,
            &'static ActorId,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        With<ActorView>,
    >,
    leaves: Query<'w, 's, &'static mut Transform, (With<HomeLeaf>, Without<ActorView>)>,
    contacts: MessageWriter<'w, Contact>,
    loads: MessageReader<'w, 's, WorldLoaded>,
    land: Land<'w>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn animate(
    time: Res<Time>,
    engine: NonSend<LocalEngine>,
    mirror: Res<WorldMirror>,
    thresholds: Option<Res<Thresholds>>,
    margin: Option<Res<CutMarginProfile>>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut view: DoorwayView,
    mut doors: ResMut<HomeDoors>,
) {
    let doors = &mut *doors;
    let day = engine
        .world()
        .and_then(|w| w.current_time)
        .map(|t| t.game_days());
    view.begin(doors, day);
    let Some(thresholds) = thresholds else { return };
    let (Some(world), Some(round)) = (engine.world(), engine.round()) else {
        return;
    };
    let Some(nav) = world.nav.as_deref() else {
        return;
    };
    let eye = camera.single().ok().map(GlobalTransform::translation);
    let dt = time.delta_secs().min(0.25);

    // Bodies finish fading at 150 m. Start tracking a little earlier,
    // including the longest connector. Distance, never camera direction,
    // controls this cull. A household first seen asleep settles silently.
    std::mem::swap(&mut doors.previous, &mut doors.nearby);
    doors.nearby.clear();
    for (entity, id, root, mut visibility) in &mut view.people {
        if eye.is_some_and(|eye| eye.distance_squared(root.translation) > 185_f32.powi(2)) {
            if doors.visits.remove(id).is_some() {
                visibility.set_if_neq(Visibility::Inherited);
            }
            continue;
        }
        let Some((actor_id, actor)) = world.characters.get_key_value(id.0.as_str()) else {
            continue;
        };
        doors.nearby.insert(entity);
        let rest = round.home_rest(world, actor_id);
        if let Some(visit) = doors.visits.get_mut(id) {
            if visit.actor != entity
                || !world.is_present(actor_id)
                || world.custody.holds(actor_id)
                || world.custody.is_escorting(actor_id)
            {
                doors.visits.remove(id);
                visibility.set_if_neq(Visibility::Inherited);
            } else if rest.is_none() {
                visit.walk.leave(nav, actor.position_m());
            }
        } else if let Some(rest @ (HomeRest::AtDoor | HomeRest::Frontage { .. })) = rest
            && let Some(place) = world.places.home_of(actor_id)
            && let Some((leaf, door)) = thresholds.get(place.point)
            && let Some(mut walk) = Passage::arrive(
                door,
                rest,
                nav,
                actor.position_m(),
                &root,
                !doors.previous.contains(&entity),
            )
        {
            let stature = mirror.actor(id).map_or(1., |a| a.appearance.stature());
            if walk.stage == Stage::Approach
                && let Some(motion) = &actor.state.movement
            {
                walk.stride.phase = motion.gait_phase as f32;
            }
            doors.visits.insert(
                id.clone(),
                Visit {
                    actor: entity,
                    leaf,
                    walk,
                    stature,
                    original: None,
                },
            );
        }
    }
    doors
        .visits
        .retain(|_, visit| doors.nearby.contains(&visit.actor));
    view.present(doors, nav, margin.as_deref(), dt, |id| {
        world.characters[id.0.as_str()].position_m()
    });
}

impl DoorwayView<'_, '_> {
    fn begin(&mut self, doors: &mut HomeDoors, day: Option<f64>) {
        if self.loads.read().count() == 0 && day >= doors.day {
            doors.day = day;
            return;
        }
        for visit in doors.visits.values() {
            if let Ok((.., mut visibility)) = self.people.get_mut(visit.actor) {
                visibility.set_if_neq(Visibility::Inherited);
            }
        }
        for (leaf, (door, _)) in &doors.moving {
            if let Ok(mut root) = self.leaves.get_mut(*leaf) {
                root.set_if_neq(door.pose(0.));
            }
        }
        *doors = HomeDoors { day, ..default() };
    }

    fn present(
        &mut self,
        doors: &mut HomeDoors,
        nav: &NavData,
        margin: Option<&CutMarginProfile>,
        dt: f32,
        live: impl Fn(&ActorId) -> Point,
    ) {
        doors.queue();
        doors.moving.retain(|leaf, (door, swing)| {
            let old = swing.amount;
            if swing.advance(dt) {
                self.contacts.write(Contact::Latch { at: door.latch() });
            }
            if old != swing.amount
                && let Ok(mut root) = self.leaves.get_mut(*leaf)
            {
                root.set_if_neq(door.pose(swing.amount));
            }
            swing.amount > 0. || !swing.waiting.is_empty()
        });

        doors.visits.retain(|id, visit| {
            let Ok((_, _, mut root, mut visibility)) = self.people.get_mut(visit.actor) else {
                return false;
            };
            let walk = &mut visit.walk;
            if walk.stage != Stage::Inside {
                let before = walk.stride.phase;
                let swing = doors.moving.get(&visit.leaf).map(|(_, s)| s);
                if walk.needs_leaf() && swing.is_some_and(|s| s.waiting.front() != Some(id)) {
                    // Hold a second approach a stride back from the sill.
                    // A second departure is still hidden inside.
                    walk.stride.speed = 0.;
                } else {
                    walk.advance(nav, live(id), swing.map_or(0., |s| s.amount), dt);
                }
                if walk.stage == Stage::Done {
                    visibility.set_if_neq(Visibility::Inherited);
                    return false;
                }
                visit.original = Some(*root);
                root.set_if_neq(walk.body(margin, &self.land));
                if let Some(step) = walk.footfall(before, visit.stature, &root) {
                    self.contacts.write(step);
                }
            }
            visibility.set_if_neq(if walk.hidden {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            true
        });
    }
}
