//! Standing places in the lines at the stalls. The stall's FIFO is the
//! only reservation list. The places are derived again on restore. At the
//! Wickmarket bread board the line is straight; the others bend where the
//! ground asks for it (`stand_table.rs`).

use super::*;
use crate::nav::LocalPathBudget;

const BOARD_REACH_M: f64 = 0.75;
const STEP_M: f64 = 0.90;
const PEEK_M: f64 = 0.38;
const EXIT_M: f64 = 1.5;
/// Whoever has no business at a stall stands farther than this from its buyers.
const ROOM_M: f64 = 1.0;
/// The last 50 ms step can still get a 4.5 cm separation nudge on stage.
pub(super) const AT_PLACE_M: f64 = 0.08;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct BreadLine {
    keeper: Vec3,
    front: Vec3,
    along: Vec3,
    side: Vec3,
    capacity: usize,
    /// Every place of a line that bends.
    bends: Option<&'static stand_table::Line>,
}

impl BreadLine {
    /// The line that is worked out for a stall, if all of it is open ground here.
    fn bending(nav: &NavData, pitch: Vec3, line: &'static stand_table::Line) -> Option<Self> {
        let front = *line.places.first()?;
        let open = |pair: &[Vec3]| nav.segment_walkable_exact(pair[0], pair[1]);
        let whole = open(&[pitch, front])
            && line.places.windows(2).all(open)
            && line.keeper.is_none_or(|keeper| open(&[pitch, keeper]));
        let along = (front - pitch).try_normalize()?;
        whole.then_some(Self {
            keeper: line.keeper.unwrap_or(pitch),
            front,
            along,
            side: Vec3::Y.cross(along),
            capacity: line.places.len(),
            bends: Some(line),
        })
    }

    /// Whether the keeper has a place of their own behind the board.
    fn has_keeper(self) -> bool {
        self.bends.is_none_or(|line| line.keeper.is_some())
    }

    /// What whoever has the place `index` looks at: the board, or whoever is before them where the
    /// line bends.
    fn ahead(self, index: usize, pitch: Vec3) -> Vec3 {
        let before = index.checked_sub(1);
        let bends = self.bends.zip(before);
        bends.map_or(pitch, |(line, before)| line.places[before])
    }

    fn layout(nav: &NavData, pitch: Vec3) -> Self {
        // North leads away from the square's other trades. Check both versions
        // of each place and the shuffle between them on the eroded surface.
        // A completely blocked board has no places. It must not revert to
        // the ordinary stall's three-metre arrival circle.
        let mut best = Self {
            keeper: pitch,
            front: pitch,
            along: Vec3::X,
            side: Vec3::NEG_Z,
            capacity: 0,
            bends: None,
        };
        for along in [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z] {
            let keeper = pitch - along * BOARD_REACH_M;
            let front = pitch + along * BOARD_REACH_M;
            let side = Vec3::Y.cross(along);
            if !nav.segment_walkable_exact(keeper, front)
                || !nav.segment_walkable_exact(front - side * EXIT_M, front + side * EXIT_M)
            {
                continue;
            }
            let mut capacity = 1;
            let peek = side * PEEK_M;
            while capacity as f64 * STEP_M < STALL_SEEK_RADIUS_M {
                let next = front + along * (capacity as f64 * STEP_M);
                let previous = next - along * STEP_M;
                if !nav.segment_walkable_exact(previous, next)
                    || !nav.segment_walkable_exact(next, next + peek)
                    || !nav.segment_walkable_exact(previous, next + peek)
                    || !nav.segment_walkable_exact(previous + peek, next + peek)
                {
                    break;
                }
                capacity += 1;
            }
            let line = Self {
                keeper,
                front,
                along,
                side,
                capacity,
                bends: None,
            };
            if capacity >= 5 {
                return line;
            }
            if capacity > best.capacity {
                best = line;
            }
        }
        best
    }

    fn place(self, index: usize, count: usize) -> Option<Vec3> {
        if index >= self.capacity {
            return None;
        }
        if let Some(line) = self.bends {
            return Some(line.places[index]);
        }
        let aside = if index > 0 && index + 1 == count {
            PEEK_M
        } else {
            0.0
        };
        Some(self.front + self.along * (index as f64 * STEP_M) + self.side * aside)
    }

    fn walk_to_place(
        world: &mut World,
        nav: &NavData,
        id: &ActorId,
        target: Vec3,
        budget: LocalPathBudget,
    ) -> bool {
        let actor = &world.characters[id];
        if actor.state.movement.as_ref().and_then(|m| m.path.last()) == Some(&target) {
            return true;
        }
        let from = actor.position_m();
        if from.distance(target) <= AT_PLACE_M {
            if actor.state.movement.is_some() {
                world.characters.get_mut(id).unwrap().state.movement = None;
            }
            return true;
        }
        if !crate::nav::off_plane(from)
            && nav.on_layer(from).is_none()
            && let Some(route) = nav.local_route(from, target, budget)
        {
            set_route(world, id, route.points.into_iter().skip(1).collect());
            return true;
        }
        false
    }
}

impl FoodStall {
    /// Whether somebody who stands at `p` is out of the way of the buyers here.
    pub(super) fn leaves_room(&self, p: Vec3) -> bool {
        if let Some(line) = self.bread_line.and_then(|line| line.bends) {
            let mut places = line.places.iter().chain(&line.keeper);
            return p.distance(self.pitch) > ROOM_M
                && places.all(|place| p.distance(*place) > ROOM_M);
        }
        let [from, to] = match self.bread_line {
            Some(line) => {
                let long = line.capacity as f64 * STEP_M;
                [line.keeper, line.front + line.along * long]
            }
            None => [self.pitch; 2],
        };
        let along = to - from;
        let share = (p - from).dot(along) / along.length_squared().max(1e-9);
        p.distance(from + along * share.clamp(0.0, 1.0)) > ROOM_M
    }

    pub(super) fn staffed(&self, world: &World) -> bool {
        self.vendor.as_ref().is_some_and(|id| {
            if !world.is_present(id) {
                return false;
            }
            let actor = &world.characters[id];
            match self.bread_line {
                Some(line) if line.bends.is_none() => {
                    line.capacity > 0
                        && !world.custody.holds(id)
                        && !actor.is_walking()
                        && actor.position_m().distance(line.keeper) <= AT_PLACE_M
                }
                _ => actor.position_m().distance(self.pitch) <= STALL_PITCH_REACH_M,
            }
        })
    }

    /// Whether this is Averil's board, where one sells only from the very place behind it.
    pub(super) fn is_bread_board(&self) -> bool {
        self.bread_line.is_some_and(|line| line.bends.is_none())
    }

    /// As near to that as whoever has their post at `at` gets without leaving it.
    pub(super) fn beside(&self, at: Vec3) -> Vec3 {
        let way = self.keeper_place() - at;
        at + way * (standing::OWN_PLACE_M / way.length()).min(1.0)
    }

    /// Where whoever keeps the stall stands.
    pub(super) fn keeper_place(&self) -> Vec3 {
        let line = self.bread_line.filter(|line| line.has_keeper());
        line.map_or(self.pitch, |line| line.keeper)
    }

    pub(super) fn join_point(&self) -> Option<Vec3> {
        match self.bread_line {
            Some(line) => line.place(self.queue.len(), self.queue.len() + 1),
            None => Some(self.pitch),
        }
    }

    pub(super) fn at_back(&self, position: Vec3) -> bool {
        match self.bread_line {
            Some(_) => self
                .join_point()
                .is_some_and(|p| position.distance(p) <= AT_PLACE_M),
            None => position.distance(self.pitch) <= STALL_ARRIVE_RADIUS_M,
        }
    }

    /// A fresh intent or a walk for an examination can take the feet even
    /// while the food errand is live. Never replace that walk with a shuffle.
    pub(super) fn buyer_diverted(&self, world: &World, person: &Townsperson, id: &ActorId) -> bool {
        world.custody.holds(id)
            || (self.bread_line.is_some()
                && (person.travel_for_intent || things::walking(world, id)))
    }

    /// Two people may have set out for the same free place. Near the board
    /// steer the later arrival to the new back, without reserving it on foot
    /// or re-laying a long journey every time the line moves.
    pub(super) fn follow_back(
        &self,
        world: &mut World,
        nav: &NavData,
        id: &ActorId,
        time: WorldTime,
    ) {
        let actor = &world.characters[id];
        let Some(walk) = &actor.state.movement else {
            return; // interrupted
        };
        let Some(target) = self.join_point().filter(|_| {
            self.open.is_open(time.office, time.weekday)
                && self.staffed(world)
                && stall_weather_open(world, self)
        }) else {
            world.characters.get_mut(id).unwrap().state.movement = None;
            return;
        };
        let from = actor.position_m();
        if from.distance(target) > STALL_ARRIVE_RADIUS_M
            && walk
                .path
                .last()
                .is_some_and(|old| from.distance(*old) > STALL_ARRIVE_RADIUS_M)
        {
            return;
        }
        if !BreadLine::walk_to_place(world, nav, id, target, LocalPathBudget::VISIT) {
            world.characters.get_mut(id).unwrap().state.movement = None;
        }
    }

    /// Start counting for the next buyer immediately, including their step
    /// forward in the four seconds. Only exchange goods across the board.
    pub(super) fn at_counter(&self, world: &World, id: &ActorId) -> bool {
        self.bread_line.is_none_or(|line| {
            let buyer = &world.characters[id];
            self.queue.first() == Some(id)
                && !buyer.is_walking()
                && buyer.position_m().distance(line.front) <= AT_PLACE_M
        })
    }

    pub(super) fn leave_counter(&self, world: &mut World, id: &ActorId) {
        let Some(actor) = world.characters.get_mut(id) else {
            return;
        };
        let from = actor.position_m();
        actor.state.movement = None;
        if let Some(line) = self.bread_line {
            // Eating takes longer than one sale. Leave room on either side
            // for two overlapping meals, preferring the less crowded side.
            let exits = [from - line.side * EXIT_M, from + line.side * EXIT_M];
            let nav = world.nav.as_deref();
            let open = |p: &Vec3| nav.is_none_or(|nav| nav.segment_walkable_exact(from, *p));
            // Nobody eats in somebody else.
            let free = |p: Vec3| {
                let beside = |nav: &NavData| {
                    let clear = |p| self.leaves_room(p) && nav.segment_walkable_exact(from, p);
                    standing::free_beside(world, nav, id, p, EXIT_M, clear)
                };
                nav.and_then(beside).unwrap_or(p)
            };
            if let Some(exit) = exits
                .into_iter()
                .filter(open)
                .map(free)
                .min_by_key(|p| world.characters_within_refs(*p, STEP_M, Some(id)).len())
            {
                set_route(world, id, vec![exit]);
            }
        }
    }
}

impl Round {
    pub(crate) fn lay_bread_line(&mut self, nav: &NavData) {
        for stall in &mut self.stalls {
            stall.bread_line = if stall.trade == "bread" && stall.site == "The Wickmarket" {
                Some(BreadLine::layout(nav, stall.pitch))
            } else {
                stand_table::line(&stall.name)
                    .and_then(|line| BreadLine::bending(nav, stall.pitch, line))
            };
        }
    }

    /// Whether `id` would find a place in the line at a stall, also when all who are on their way
    /// there have come.
    pub(super) fn has_room_in_line(&self, stall: usize, id: &ActorId) -> bool {
        let Some(line) = self.stalls[stall].bread_line else {
            return true;
        };
        let coming = self.people.iter().filter(|(who, person)| {
            let errand = person.food.as_ref().filter(|errand| errand.stall == stall);
            *who != id && errand.is_some_and(|errand| errand.phase == FoodPhase::Approaching)
        });
        self.stalls[stall].queue.len() + coming.count() < line.capacity
    }

    /// Whether `target` is where `id` keeps a stall.
    pub(super) fn has_their_board_at(&self, id: &ActorId, target: Vec3) -> bool {
        let mut stalls = self.stalls.iter();
        stalls.any(|stall| stall.vendor.as_ref() == Some(id) && stall.keeper_place() == target)
    }

    /// For the tests alone: everybody goes to the very point again, as before
    /// `features/implemented/ingen_star_i_nagon.md`.
    #[doc(hidden)]
    pub fn stand_in_each_other(&mut self) {
        self.crowded = true;
        for stall in &mut self.stalls {
            if !stall.is_bread_board() {
                stall.bread_line = None;
            }
        }
    }

    pub(super) fn bread_vendor_post(
        &self,
        world: &World,
        id: &ActorId,
        leg: &RoundLeg,
        time: WorldTime,
    ) -> Option<Vec3> {
        let stall = self.stalls.iter().find(|stall| {
            stall
                .bread_line
                .is_some_and(|line| line.capacity > 0 && line.has_keeper())
                && stall.vendor.as_ref() == Some(id)
                && stall.site == leg.label
                && stall.open.is_open(time.office, time.weekday)
                && stall_weather_open(world, stall)
        })?;
        Some(stall.bread_line?.keeper)
    }

    /// The service pass has just removed sales, refusals and cancellations.
    /// Retarget only people whose places changed, never a fixed city route.
    pub(super) fn advance_bread_line(&mut self, world: &mut World, nav: &NavData) {
        for stall in &mut self.stalls {
            let Some(line) = stall.bread_line else {
                continue;
            };
            let count = stall.queue.len();
            let mut index = 0;
            stall.queue.retain(|id| {
                if line.place(index, count).is_some_and(|target| {
                    BreadLine::walk_to_place(world, nav, id, target, LocalPathBudget::CHANGE_SPOT)
                }) {
                    index += 1;
                    return true;
                }
                // A displaced customer or an old save can have a place one
                // cannot reach. Do not trap the entire FIFO behind it.
                if let Some(person) = self.people.get_mut(id) {
                    person.food = None;
                }
                false
            });
            if stall
                .serving
                .as_ref()
                .is_some_and(|(id, _)| Some(id) != stall.queue.first())
            {
                stall.serving = None;
            }
        }
    }

    pub(crate) fn face_bread_line(
        &self,
        world: &mut World,
        time: WorldTime,
        moved: &mut BTreeSet<ActorId>,
    ) {
        for stall in &self.stalls {
            let Some(line) = stall.bread_line else {
                continue;
            };
            if !stall.open.is_open(time.office, time.weekday)
                || !stall_weather_open(world, stall)
                || !stall.staffed(world)
            {
                continue;
            }
            let mut face = |id: &ActorId, place: Vec3, toward: Vec3| {
                if !world.is_present(id) || world.custody.holds(id) {
                    return;
                }
                let actor = world.characters.get_mut(id).unwrap();
                if actor.is_walking() || actor.position_m().distance(place) > AT_PLACE_M {
                    return;
                }
                let to = toward - actor.position_m();
                let yaw = (-to.x).atan2(-to.z);
                if actor.facing_yaw() != yaw || actor.speed() != 0.0 {
                    actor.state.facing_yaw = yaw;
                    // The last waypoint may still carry the speed of the
                    // final stride. Publish the settled pose with this turn.
                    if let Some(walk) = &mut actor.state.movement {
                        walk.speed = 0.0;
                    }
                    moved.insert(id.clone());
                }
            };
            if let Some(keeper) = stall.vendor.as_ref().filter(|_| line.has_keeper()) {
                // At the Tallage one stands at the board itself.
                let at_the_board = line.keeper == stall.pitch;
                let toward = if at_the_board {
                    line.front
                } else {
                    stall.pitch
                };
                face(keeper, line.keeper, toward);
            }
            for (index, id) in stall.queue.iter().enumerate() {
                if let Some(place) = line.place(index, stall.queue.len()) {
                    face(id, place, line.ahead(index, stall.pitch));
                }
            }
        }
    }
}
