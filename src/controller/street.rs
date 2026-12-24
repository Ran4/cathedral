//! The steps of the player in the city that is not level.
//!
//! [`ground_support`](super::ground_support) solves a step on the triangles of the
//! street and on everything solid that stands there. It answers with a fault when a body
//! is where none can be. A game has to go on from there, so here that body is put back
//! on the street.
//!
//! The streets end at the edge of the plan, and the land goes on level from there. On
//! it, and in flight, the solids stop the player as in the level city, and the ground is
//! a height that nobody gets below.

use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::FRAC_PI_4;

use cathedral_sim::street_surface::{StreetSurface, SupportId};

use super::{ground_support as g, *};
use crate::{
    city::terrain_trial::{Shore, View},
    ground::Ground,
};

#[cfg(test)]
pub(crate) mod game;
#[cfg(test)]
mod tests;

/// A body is put down from this high, and lands by itself.
const DROP_M: f32 = 0.01;
/// The top of a solid this close to a surface goes on level with it.
const LEVEL_M: f64 = 0.002;
/// On the land beyond the plan the feet follow a slope down by so much in a step.
const FOLLOW_M: f32 = 0.05;
/// Nobody is so far below the ground beside them but by a hole in it.
const LOST_M: f32 = 2.5;
/// Whoever had to go up this far to get out of a solid is on top of it. A tread can be a
/// little less over the slope that the sim has for a stair.
const ON_TOP_M: f32 = 0.35;
/// How far around a place without room to look for some.
const AROUND_M: [f32; 5] = [0.5, 1.0, 2.0, 3.5, 6.0];
/// After so many refused steps in a row the player goes back to where they last stood.
const PATIENCE: u32 = 60;
/// So many refused steps are worth a line in the log.
const TOLD: u32 = 40;

/// Two floors that the old ground was, from corner to corner and up to the height of
/// theirs. That of the cathedral ends a metre before the street does, in its west door,
/// and the flags of the Stone House are only drawn.
const CHURCH_DOOR: [Vec3; 2] = [Vec3::new(-5.5, -1.0, 79.9), Vec3::new(5.5, 0.0, 81.0)];
const STONE_HOUSE: [Vec3; 2] = [Vec3::new(39.0, -2.2, -211.2), Vec3::new(50.0, 0.0, -203.2)];

/// From the feet of a standing body to its middle.
fn standing() -> f32 {
    PLAYER_HALF_SIZE.y + COLLISION_SKIN
}

/// The middle of a plan, its corners and the middles of its sides.
fn points([lo, hi]: [Vec2; 2]) -> [[f64; 2]; 9] {
    std::array::from_fn(|i| {
        let share = Vec2::new((i % 3) as f32, (i / 3) as f32) * 0.5;
        (lo + (hi - lo) * share).as_dvec2().to_array()
    })
}

/// One surface with every solid of the city bound to it.
struct Floor {
    street: &'static StreetSurface,
    /// The part of the plan that this surface answers for, from corner to corner.
    reach: [Vec2; 2],
    supports: Vec<SupportId>,
    /// These have room below them. All other ground is solid.
    decks: BTreeSet<SupportId>,
    /// The support of most of the surface, and of all that stands beside it.
    main: SupportId,
    bindings: g::Bindings,
    /// The keys of the solids go up to this one. Then come the barriers.
    solids: u32,
    barriers: usize,
}

impl Floor {
    fn new(street: &'static StreetSurface, world: &CollisionWorld) -> Result<Self, g::Fault> {
        let corners = street.vertices().iter().map(|v| Vec2::new(v[0], v[2]));
        let reach = corners.fold([Vec2::INFINITY, Vec2::NEG_INFINITY], |[lo, hi], p| {
            [lo.min(p), hi.max(p)]
        });
        let mut faces: BTreeMap<SupportId, usize> = BTreeMap::new();
        for face in street.triangles() {
            *faces.entry(face.support).or_default() += 1;
        }
        let main = faces.iter().max_by_key(|(_, count)| **count);
        let main = *main.ok_or(g::Fault::MissingSupport)?.0;
        let supports: Vec<SupportId> = faces.into_keys().collect();
        let decks = decks(street, &supports);
        let mut bindings = g::Bindings::new(street, world, |_| false)?;
        bindings.classify(|id| {
            if decks.contains(&street.triangles()[id as usize].support) {
                g::Below::Open
            } else {
                g::Below::Solid
            }
        });
        let mut floor = Self {
            street,
            reach,
            supports,
            decks,
            main,
            bindings,
            solids: 0,
            barriers: 0,
        };
        let boxes = world.boxes.iter().enumerate();
        let boxes = boxes.map(|(i, solid)| (g::Collider::Box(i), solid.bounds(), solid.max.y));
        let prisms = world.convex_prisms.iter().enumerate();
        let prisms = prisms.map(|(i, solid)| (g::Collider::Prism(i), solid.bounds(), solid.max_y));
        for (key, bounds, top) in boxes.chain(prisms) {
            // Whoever comes down on a solid can stand on it, as in the level city.
            let owner = g::Owner {
                id: g::SolidId(floor.solids),
                support: Some(floor.lid(bounds, top)),
            };
            floor.bindings.bind(key, owner)?;
            floor.solids += 1;
        }
        Ok(floor)
    }

    fn answers_for(&self, plan: Vec2) -> bool {
        let [lo, hi] = self.reach;
        plan.cmpge(lo).all() && plan.cmple(hi).all()
    }

    /// The support that the top of a solid belongs to. It takes a link to step from one
    /// support to another, and a solid has none. So this is the surface that goes on
    /// level with the top, or else the one that the solid stands on.
    fn lid(&self, bounds: [Vec2; 2], top: f32) -> SupportId {
        // Without decks it is all one street but for a few ramps in it.
        if self.decks.is_empty() {
            return self.main;
        }
        let ([lo, hi], [first, last]) = (bounds, self.reach);
        if lo.cmpgt(last).any() || hi.cmplt(first).any() {
            return self.main;
        }
        let mut level: BTreeMap<SupportId, usize> = BTreeMap::new();
        let mut under: Option<(f64, SupportId)> = None;
        for at in points(bounds) {
            for &support in &self.supports {
                let Some(hit) = self.street.point_on(support, at) else {
                    continue;
                };
                let over = f64::from(top) - hit.world_y;
                if over.abs() <= LEVEL_M {
                    *level.entry(support).or_default() += 1;
                } else if over > 0.0 && under.is_none_or(|(least, _)| over < least) {
                    under = Some((over, support));
                }
            }
        }
        let level = level.into_iter().max_by_key(|&(_, count)| count);
        level
            .map(|(support, _)| support)
            .or(under.map(|(_, support)| support))
            .unwrap_or(self.main)
    }

    /// Bind doors and gates that are shut and stalls that are open. They are only known
    /// by their place in the list, so there is nothing to undo when one goes.
    fn bar(&mut self, count: usize) -> Result<(), g::Fault> {
        while self.barriers < count {
            let owner = g::Owner {
                id: g::SolidId(self.solids + self.barriers as u32),
                support: Some(self.main),
            };
            let key = g::Collider::Active(self.barriers);
            self.bindings.bind(key, owner)?;
            self.barriers += 1;
        }
        Ok(())
    }

    /// The middle of a body that is taken straight up here, until none of it is in the
    /// ground. Below a deck there can be room for all of it.
    fn above(&self, at: Vec3) -> f32 {
        let half = Vec2::splat(PLAYER_HALF_SIZE.x + COLLISION_SKIN);
        let plan = points([at.xz() - half, at.xz() + half]);
        let mut layers: Vec<(f32, bool)> = Vec::new();
        for &support in &self.supports {
            let hits = plan
                .iter()
                .filter_map(|&p| self.street.point_on(support, p));
            let top = hits.map(|hit| hit.world_y).max_by(f64::total_cmp);
            layers.extend(top.map(|y| (y as f32 + standing(), self.decks.contains(&support))));
        }
        layers.sort_by(|a, b| a.0.total_cmp(&b.0));
        layers.into_iter().fold(at.y, |y, (least, deck)| {
            let under = deck && y <= least - 2.0 * standing();
            if y < least && !under {
                least + DROP_M
            } else {
                y
            }
        })
    }
}

/// The supports that lie over another one. Some places of each tell.
fn decks(street: &StreetSurface, supports: &[SupportId]) -> BTreeSet<SupportId> {
    let mut asked: BTreeMap<SupportId, usize> = BTreeMap::new();
    let mut found = BTreeSet::new();
    for face in street.triangles() {
        let count = asked.entry(face.support).or_default();
        *count += 1;
        if *count > 200 || supports.len() < 2 {
            continue;
        }
        let corners = face
            .corners
            .map(|i| Vec3::from_array(street.vertices()[i as usize]).as_dvec3());
        let middle = (corners[0] + corners[1] + corners[2]) / 3.0;
        let others = supports.iter().filter(|&&other| other != face.support);
        let mut below = others.filter_map(|&other| street.point_on(other, [middle.x, middle.z]));
        if below.any(|hit| hit.world_y < middle.y - LEVEL_M) {
            found.insert(face.support);
        }
    }
    found
}

/// Where the lists of the solids are. They move when somebody builds more.
fn stamp(world: &CollisionWorld) -> [usize; 4] {
    let (boxes, prisms) = (&world.boxes, &world.convex_prisms);
    [
        boxes.as_ptr() as usize,
        boxes.len(),
        prisms.as_ptr() as usize,
        prisms.len(),
    ]
}

/// All that the player can stand on in the city that is not level.
#[derive(Resource)]
pub(super) struct Streets {
    /// The wharves with the river, if they are there, and the city. The first that
    /// answers for a place counts.
    floors: Vec<Floor>,
    /// The solids that the floors are bound to.
    bound: [usize; 4],
    /// The height of the streets, and of the land beyond them.
    land: Ground,
    scratch: g::Scratch,
    /// Where the last step ended, and on which floor. A body that is somewhere else was
    /// taken there by the map, a save or a script.
    at: Vec3,
    floor: Option<usize>,
    /// What bears the body, or bore it before it left the ground.
    foot: Option<g::Footing>,
    /// Where the player last stood on a street.
    safe: Vec3,
    /// How many steps in a row were refused, and how many in all.
    refused: [u32; 2],
    /// What the solver said to the last step as it was wished: what was in the way first,
    /// or why there is no such step.
    #[cfg(test)]
    said: Option<Result<Option<g::Contact>, g::Fault>>,
}

impl Streets {
    fn new(
        city: &'static StreetSurface,
        shore: Option<&'static StreetSurface>,
        world: &CollisionWorld,
        land: Ground,
    ) -> Result<Self, g::Fault> {
        let city = Floor::new(city, world)?;
        let mut floors = Vec::new();
        if let Some(shore) = shore {
            let mut shore = Floor::new(shore, world)?;
            // The two lie over the same strip of land and change in the middle of it.
            shore.reach[1].x = shore.reach[1].x.midpoint(city.reach[0].x);
            floors.push(shore);
        }
        floors.push(city);
        Ok(Self {
            floors,
            bound: stamp(world),
            land,
            scratch: g::Scratch::default(),
            at: Vec3::NAN,
            floor: None,
            foot: None,
            safe: Vec3::NAN,
            refused: [0; 2],
            #[cfg(test)]
            said: None,
        })
    }

    fn floor_at(&self, at: Vec3) -> Option<usize> {
        // North and south of the plan only the river goes on, not the land beside it.
        let [lo, hi] = self.floors.last()?.reach;
        if at.x >= lo.x && !(lo.y..=hi.y).contains(&at.z) {
            return None;
        }
        self.floors
            .iter()
            .position(|floor| floor.answers_for(at.xz()))
    }

    /// The height of the land for a body, where there is any. The river has none.
    fn land_at(&self, at: Vec3) -> Option<f32> {
        let bank = self.floors.last().map(|city| city.reach[0].x);
        let there = bank.is_some_and(|bank| at.x >= bank);
        there.then(|| self.land.y(at.xz()) + standing())
    }

    fn refuse(&mut self, fault: g::Fault, at: Vec3) {
        self.refused[1] += 1;
        if self.refused[1] <= TOLD {
            bevy::log::warn!("[walk] {fault:?} at {at}");
        }
    }

    fn solve(
        &mut self,
        number: usize,
        world: &CollisionWorld,
        active: &[SolidBox],
        motion: g::Motion,
    ) -> Result<g::Outcome, g::Fault> {
        let floor = &mut self.floors[number];
        floor.bar(active.len())?;
        let scene = g::Scene {
            street: floor.street,
            world,
            active,
            bindings: &floor.bindings,
        };
        g::solve(&scene, motion, &mut self.scratch)
    }

    /// Room for a body right here: up out of the ground, and out of a wall the shortest
    /// way, as the level city does it. The shortest way out of a house can be down, but
    /// there is nothing below it. Also tells how far up the body had to go to get out of
    /// what stands there.
    fn room(
        &mut self,
        world: &CollisionWorld,
        active: &[SolidBox],
        mut at: Vec3,
    ) -> Option<(Vec3, f32)> {
        let mut up = 0.0;
        if let Some(least) = self.land_at(at).filter(|least| at.y < least - LOST_M) {
            at.y = least;
        }
        for _ in 0..8 {
            let Some(number) = self.floor_at(at) else {
                let least = self.land_at(at).unwrap_or(at.y);
                return Some((at.with_y(at.y.max(least)), up));
            };
            let floor = &mut self.floors[number];
            floor.bar(active.len()).ok()?;
            at.y = floor.above(at);
            let before = at.y;
            depenetrate(
                &mut at,
                PLAYER_HALF_SIZE,
                &world.boxes,
                active,
                &world.convex_prisms,
                &mut CollisionContacts::default(),
            );
            if at.y < before - DROP_M {
                return None;
            }
            up += at.y - before;
            let scene = g::Scene {
                street: floor.street,
                world,
                active,
                bindings: &floor.bindings,
            };
            match g::clearance(&scene, at, &mut self.scratch) {
                Ok(()) => return Some((at, up)),
                // A ridge between the points that were asked.
                Err(g::Fault::Occupied(g::Source::Surface(_))) => at.y += DROP_M,
                Err(_) => {}
            }
        }
        None
    }

    /// The nearest place that has room, or else where the player last stood. The way out of
    /// a house can end on a stall beside it, so a place on the street comes before that.
    fn seat(&mut self, world: &CollisionWorld, active: &[SolidBox], at: Vec3) -> Vec3 {
        let around = AROUND_M.into_iter().flat_map(|far| {
            (0..8).map(move |eighth| {
                let way = Vec2::from_angle(eighth as f32 * FRAC_PI_4) * far;
                Vec3::new(way.x, 0.0, way.y)
            })
        });
        let mut on_top = None;
        for off in std::iter::once(Vec3::ZERO).chain(around) {
            match self.room(world, active, at + off) {
                Some((place, up)) if up < ON_TOP_M => return place,
                Some((place, _)) => on_top = on_top.or(Some(place)),
                None => {}
            }
        }
        on_top.unwrap_or(if self.safe.is_finite() { self.safe } else { at })
    }

    /// Nothing is built once the game runs. If something is after all, the streets have
    /// to be bound to it.
    fn keep_up(&mut self, world: &CollisionWorld) {
        if self.bound == stamp(world) {
            return;
        }
        for floor in &mut self.floors {
            let reach = floor.reach;
            match Floor::new(floor.street, world) {
                Ok(new) => *floor = Floor { reach, ..new },
                Err(fault) => bevy::log::error!("[walk] the streets are not bound: {fault:?}"),
            }
        }
        self.bound = stamp(world);
        self.foot = None;
    }

    /// The step of a body from `at` by `delta`, however it got there.
    pub(super) fn step(
        &mut self,
        world: &CollisionWorld,
        active: &[SolidBox],
        at: Vec3,
        delta: Vec3,
        controller: &PlayerController,
    ) -> MovementResult {
        self.keep_up(world);
        let moved = at != self.at;
        let mut movement = if controller.flying {
            self.fly(world, active, at, delta, controller)
        } else if let Some(number) = self.floor_at(at) {
            let known = !moved && self.floor == Some(number);
            self.walk(number, world, active, (at, known), delta, controller)
        } else {
            self.roam(world, active, at, delta, controller)
        };
        if controller.flying || self.floor_at(at).is_none() {
            (self.floor, self.foot) = (None, None);
        }
        // Down a hole that nobody knew of. It is still there right above.
        let end = movement.position;
        if !controller.flying
            && let Some(least) = self.land_at(end)
            && end.y < least - LOST_M
        {
            self.refuse(g::Fault::MissingSupport, end);
            movement.position = if self.safe.is_finite() {
                self.safe
            } else {
                self.seat(world, active, end.with_y(least + DROP_M))
            };
            movement.contacts.add(Vec3::Y);
            (self.floor, self.foot) = (None, None);
        }
        self.at = movement.position;
        movement
    }

    fn walk(
        &mut self,
        number: usize,
        world: &CollisionWorld,
        active: &[SolidBox],
        (at, known): (Vec3, bool),
        delta: Vec3,
        controller: &PlayerController,
    ) -> MovementResult {
        // Nobody knows yet whether there is room in a place that is new.
        let start = if known {
            at
        } else {
            self.foot = None;
            self.seat(world, active, at)
        };
        let mut number = self.floor_at(start).unwrap_or(number);
        let fall = g::Mode::Fall(self.foot.map(|foot| foot.support));
        let mode = match self.foot {
            Some(foot) if controller.grounded => g::Mode::Walk(foot),
            _ => fall,
        };
        let motion = |at: Vec3, delta: Vec3, mode: g::Mode| g::Motion { at, delta, mode };
        let mut found = self.solve(number, world, active, motion(start, delta, mode));
        #[cfg(test)]
        {
            self.said = Some(found.as_ref().map(|out| out.hit).map_err(|fault| *fault));
        }
        // Where the street climbs below a low ceiling the way is shut, but not the place.
        let still = Vec3::Y * delta.y;
        if found.is_err() {
            found = self.solve(number, world, active, motion(start, still, mode));
        }
        // What bore the body can be gone, as when a stall closes below it.
        if found.is_err() && matches!(mode, g::Mode::Walk(_)) {
            found = self.solve(number, world, active, motion(start, delta, fall));
        }
        if let Err(fault) = found {
            self.refuse(fault, start);
            let room = self.seat(world, active, start);
            if let Some(other) = self.floor_at(room) {
                number = other;
                let fall = g::Mode::Fall(None);
                found = self.solve(number, world, active, motion(room, still, fall));
            }
        }
        self.floor = Some(number);
        match found {
            Ok(out) => {
                self.refused[0] = 0;
                if let Some(foot) = out.footing {
                    self.foot = Some(foot);
                    if matches!(foot.bearing, g::Face::Triangle(_)) {
                        self.safe = out.movement.position;
                    }
                }
                out.movement
            }
            Err(_) => {
                self.refused[0] += 1;
                self.foot = None;
                let back = self.refused[0] > PATIENCE && self.safe.is_finite();
                let mut contacts = CollisionContacts::default();
                contacts.add(Vec3::Y);
                MovementResult {
                    position: if back { self.safe } else { at },
                    contacts,
                }
            }
        }
    }

    /// A body in flight goes where it likes over the ground. One that hangs still keeps
    /// its place to the bit, for whoever put it there to take a picture.
    fn fly(
        &mut self,
        world: &CollisionWorld,
        active: &[SolidBox],
        at: Vec3,
        delta: Vec3,
        controller: &PlayerController,
    ) -> MovementResult {
        let mut movement = level_step(world, active, at, delta, controller);
        if delta != Vec3::ZERO {
            let end = movement.position;
            let least = match self.floor_at(end) {
                Some(number) => self.floors[number].above(end),
                None => self.land_at(end).unwrap_or(end.y),
            };
            if least > end.y {
                movement.position.y = least;
                movement.contacts.add(Vec3::Y);
            }
        }
        movement
    }

    /// Beyond the streets the land is only a height.
    fn roam(
        &mut self,
        world: &CollisionWorld,
        active: &[SolidBox],
        at: Vec3,
        delta: Vec3,
        controller: &PlayerController,
    ) -> MovementResult {
        let mut movement = level_step(world, active, at, delta, controller);
        let end = movement.position;
        if let Some(least) = self.land_at(end) {
            let walks = controller.grounded && controller.velocity.y <= 0.0;
            if end.y < least || walks && end.y < least + FOLLOW_M {
                movement.position.y = least;
                movement.contacts.add(Vec3::Y);
            }
        }
        movement
    }
}

/// Bind the streets to all that is solid, once everything is built, and put the player
/// down on them. The level city has no streets to bind.
pub(super) fn lay_streets(world: &mut World) {
    let Some(view) = world.get_resource::<View>() else {
        return;
    };
    let (city, church, land) = (view.surface(), view.church(), Ground::on(view.feet()));
    let shore = world.remove_resource::<Shore>();
    // It is needed for as long as the game lasts, as the streets are.
    let shore = shore.map(|shore| &*Box::leak(Box::new(shore.0)));

    let mut players =
        world.query_filtered::<(&mut PhysicalPosition, &mut Transform), With<PlayerController>>();
    world.resource_scope(|world, mut solids: Mut<CollisionWorld>| {
        let cells = land.y((STONE_HOUSE[0].xz() + STONE_HOUSE[1].xz()) * 0.5);
        for (floor, y) in [(CHURCH_DOOR, church), (STONE_HOUSE, cells)] {
            let [lo, hi] = floor.map(|corner| corner + Vec3::Y * y);
            solids.add_box(lo, hi);
        }
        let mut streets = match Streets::new(city, shore, &solids, land) {
            Ok(streets) => streets,
            Err(fault) => {
                bevy::log::error!("[walk] nobody can walk in this city: {fault:?}");
                return;
            }
        };
        for (mut physical, mut transform) in players.iter_mut(world) {
            let at = streets.seat(&solids, &[], physical.current);
            streets.safe = at;
            (physical.previous, physical.current) = (at, at);
            transform.translation = at;
        }
        world.insert_resource(streets);
    });
}
