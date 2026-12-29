//! Where the cast stand at their posts. A walk to a post used to end on the street node
//! nearest it, and so did everybody's: at Coswald's Yard there are two of those for fifty
//! people. Now each has a place of their own there, the same every day, and a wander goes to
//! the point that it is aimed at. Nobody chooses to stand in somebody else, among the buyers
//! at a stall, in the way of the wagons (`features/folk_gar_ur_vagen_for_vagnar.md`), or in a
//! thing that is drawn and stops nobody. Whoever prays at the Lanthorn does so in its nave,
//! though the place itself has its street node outside (`features/forsamlingen_i_katedralen.md`).

use super::*;
use crate::custody::{STATION_PLACE_NAMES, guard_standings};
use crate::nav::LANTHORN;
use crate::weather::ShelterCover;

/// A place of one's own is this near the post, well inside [`ROUND_ARRIVE_RADIUS_M`].
const OWN_PLACE_M: f64 = 5.0;
const OWN_PLACE_ATTEMPTS: u64 = 96;
/// Nobody sets out for a point nearer than this to somebody else.
const ELBOW_ROOM_M: f64 = 0.6;
/// Nobody has a place nearer than this to a post or a mark where somebody else stands.
const POST_ROOM_M: f64 = 1.0;
/// Whoever stays on their place is there. A push on stage moves them a few centimetres.
pub(super) const AT_PLACE_M: f64 = 0.1;

/// The streets are open here, but it is no place to stand: the middle, and how far off.
pub const THINGS: [([f64; 2], f64); 6] = [
    // Averil's trestle, drawn without a collider: `trestle_pose` in
    // `src/city/bread_board.rs`.
    ([-14.475, 251.575], 1.05),
    // The barrel in Gaunt Passage: `GAUNT_BASE` in `src/city/missing_hen.rs`.
    ([-158.375, 13.625], 0.65),
    // The shed at Tanners' Slip, the house before it with its corner, and the wall that burned
    // behind it, until the streets are baked round them: `src/city/tanners.rs`.
    ([-289.8, -230.0], 5.0),
    ([-290.2, -221.2], 4.8),
    ([-293.7, -224.6], 0.8),
    ([-292.2, -236.4], 4.4),
];

/// The street node of the Lanthorn lies inside the corner of two outer walls. This is the
/// face of both, with room for a body.
const LANTHORN_CORNER: [f64; 2] = [-45.35, -5.65];
/// Four pairs of visitors there will not look at each other. The game draws each of them on
/// a spot reckoned from the street node (`src/smart_actors/body/averted_gaze.rs`), so that is
/// where they still go. Their two rows and the aisle between lie in the corner, this far out
/// from it.
const VISITORS_CORNER: [f64; 2] = [-48.5, -2.5];
pub const LANTHORN_VISITORS: [&str; 8] = [
    "e4bln", "e2rhs", "amt4p", "a2gpk", "c5tbo", "c7kbd", "bd7hb", "b0nll",
];

/// The congregation stands in rows across the nave, from this near the altar to the leaves
/// of the west doors. The gaps between them are in `nav/local.rs`.
const ROWS_Z: [f64; 2] = [35.3, 70.3];
const ROW_M: f64 = 1.4;
/// Half of a row, from beside the aisle out to the piers.
const HALF_ROW: usize = 10;
const SEATS_X: [f64; 2] = [1.45, 11.08];
/// The bell that ends the prayers empties the nave a row at a time, first the one nearest the
/// doors, over so long: a minute at the ordinary pace of the clock.
const LEAVING_DAYS: f64 = 24.0 / 1440.0;

/// The place in the nave of whoever comes `rank`th in the city by their id, a hand's breadth
/// off the straight row.
pub(super) fn in_the_nave(id: &ActorId, rank: usize) -> Option<Vec3> {
    let (row, seat) = (rank / (2 * HALF_ROW), rank % (2 * HALF_ROW));
    let stray = |salt| hash01(salt, id, 0) - 0.5;
    let step = (SEATS_X[1] - SEATS_X[0]) / (HALF_ROW - 1) as f64;
    let x = SEATS_X[0] + (seat / 2) as f64 * step + 0.2 * stray("nave_x");
    let x = if seat % 2 == 0 { x } else { -x };
    let z = ROWS_Z[0] + row as f64 * ROW_M;
    let place = Vec3::new(x, WALK_Y, z + 0.24 * stray("nave_z"));
    (z < ROWS_Z[1] + 0.5 * ROW_M).then_some(place)
}

impl Round {
    /// Whether `id` goes on to a place of their own at the post `at`. Not at home, not
    /// at the exact marks that are no named place of the city, and not whoever keeps a
    /// stall, who has to stay near it.
    pub(super) fn stands_apart(&self, nav: &NavData, id: &ActorId, at: Vec3) -> bool {
        let legs = &self.people[id].legs;
        let post = legs.iter().any(|leg| leg.at == at && !leg.is_home);
        let named = || {
            let mut places = nav.places().iter();
            places.any(|place| nav.node_point(place.node) == at)
        };
        let keeps = |stall: &FoodStall| stall.vendor.as_ref() == Some(id);
        let visits = || LANTHORN_VISITORS.contains(&id.as_str()) && at == LANTHORN;
        post && named() && !self.stalls.iter().any(keeps) && !visits()
    }

    /// Whether a wander of `id` to `target` is about such a post.
    pub(super) fn wanders_apart(&self, nav: &NavData, id: &ActorId, target: Vec3) -> bool {
        let mut legs = self.people[id].legs.iter();
        legs.any(|leg| {
            leg.at.distance(target) <= ROUND_ARRIVE_RADIUS_M && self.stands_apart(nav, id, leg.at)
        })
    }

    /// Whether `id` may set out for `target` when they wander about their post.
    pub(super) fn is_free(&self, world: &World, nav: &NavData, id: &ActorId, target: Vec3) -> bool {
        let near = || world.characters_within_refs(target, ELBOW_ROOM_M, Some(id));
        self.leaves_room(world, nav, target) && near().is_empty()
    }

    /// Whether a body at `p` stands clear of the buyers at a stall, of the market's awnings,
    /// which are for the rain, of what is drawn there, of the wagons, and of the room of the
    /// Hungry Ox and the places in the open houses, which all belong to somebody.
    fn leaves_room(&self, world: &World, nav: &NavData, p: Vec3) -> bool {
        let thing = |([x, z], off): &([f64; 2], f64)| p.distance(Vec3::new(*x, p.y, *z)) < *off;
        let mut awnings = world.shelters.shelters().iter();
        let walled = p.x > LANTHORN_CORNER[0] || p.z < LANTHORN_CORNER[1];
        let taken = walled || p.x > VISITORS_CORNER[0] && p.z < VISITORS_CORNER[1];
        self.stalls.iter().all(|stall| stall.leaves_room(p))
            && !THINGS.iter().any(thing)
            && !awnings.any(|roof| roof.cover == ShelterCover::Canvas && roof.contains(p))
            && !(taken && LANTHORN.distance(p) <= ROUND_ARRIVE_RADIUS_M)
            && cart_road::leaves_room(nav, p)
            && !ox_room::inside(p)
            && !at_work::taken(p)
    }

    /// Where `id` stands when their round takes them to `at`, the same every day. `None`
    /// if they have no place of their own there, or if no open ground was found.
    pub(super) fn own_place(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
    ) -> Option<Vec3> {
        if let Some(place) = self.fixed_place(world, nav, id, at, world.current_time) {
            return Some(place);
        }
        if !outings::is_stop(id, at) && !self.stands_apart(nav, id, at) {
            return None;
        }
        let near = self.people[id].leash_m.min(OWN_PLACE_M);
        let posts = self.posts_about(at);
        let clear = |place: Vec3| {
            let off = |mark: &Vec3| place.distance(*mark) > POST_ROOM_M;
            posts.iter().chain(&one_shadow::STALLS).all(off)
                && hangman::leaves_room(place)
                && self.leaves_room(world, nav, place)
                && nav.segment_walkable_exact(at, place)
        };
        wander_target(nav, id, 0, at, near, OWN_PLACE_ATTEMPTS, clear)
    }

    /// Where `id` stays until the next bell, if they do: the watch of a station, whoever prays
    /// at the Lanthorn, the guests of the Hungry Ox, and those who work in an open house, whose
    /// place goes by the hour.
    pub(super) fn fixed_place(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
        time: Option<WorldTime>,
    ) -> Option<Vec3> {
        self.guard_place(world, nav, id, at)
            .or_else(|| self.prayer_place(id, at))
            .or_else(|| self.ox_place(world, nav, id, at))
            .or_else(|| self.open_work_place(nav, id, at, time?))
    }

    /// Where `id` prays in the nave, if prayer is all that brings them to `at` and that is
    /// the Lanthorn.
    pub(super) fn prayer_place(&self, id: &ActorId, at: Vec3) -> Option<Vec3> {
        let person = self.people.get(id)?;
        let mut here = person.legs.iter().filter(|leg| leg.at == at).peekable();
        let prays = here.peek().is_some() && here.all(|leg| leg.doing == Arrival::Pray);
        let visits = LANTHORN_VISITORS.contains(&id.as_str());
        let enters = at == LANTHORN && prays && !visits && person.leash_m > 0.0;
        enters.then(|| self.nave_place(id)).flatten()
    }

    /// The place that is kept for `id` in the nave of the Lanthorn, whether they pray or not:
    /// everybody else keeps theirs when somebody's round changes.
    pub(super) fn nave_place(&self, id: &ActorId) -> Option<Vec3> {
        let rank = self.people.keys().position(|who| who == id)?;
        in_the_nave(id, rank)
    }

    /// Where in the nave an errand to `point` ends, if that is the Lanthorn. The eight visitors
    /// are drawn at their corner outside, and the road parties have no place in the city.
    pub(super) fn goes_in(&self, id: &ActorId, point: Vec3) -> Option<Vec3> {
        let enters = point == LANTHORN && !LANTHORN_VISITORS.contains(&id.as_str());
        enters.then(|| self.nave_place(id)).flatten()
    }

    /// Whether prayer in the nave is what the round asks of `id` now.
    pub(super) fn is_called_in(&self, id: &ActorId, time: WorldTime) -> bool {
        let leg = self
            .people
            .get(id)
            .and_then(|person| round_leg(person, time));
        leg.is_some_and(|leg| self.prayer_place(id, leg.at).is_some())
    }

    /// Whether `id`, who the bell has called away from their place in the nave, still waits
    /// there for the rows behind to leave.
    pub(super) fn waits_to_leave(&self, id: &ActorId, from: Vec3, time: WorldTime) -> bool {
        let since = time.fraction - time.office.start_fraction();
        if !(0.0..LEAVING_DAYS).contains(&since) {
            return false;
        }
        let place = self.prayer_place(id, LANTHORN);
        place
            .filter(|at| at.distance(from) <= 1.0)
            .is_some_and(|at| {
                let rows_behind = (ROWS_Z[1] - at.z) / (ROWS_Z[1] - ROWS_Z[0]);
                since < LEAVING_DAYS * rows_behind
            })
    }

    /// Where one of the watch stands at the station `at`: beside whoever is kept there, who
    /// has the middle, and at a gate beside the wagons that come in. Everybody posted there has
    /// their own side, by their ids.
    fn guard_place(&self, world: &World, nav: &NavData, id: &ActorId, at: Vec3) -> Option<Vec3> {
        let station = |name: &&str| {
            let place = nav.place(name);
            place.is_some_and(|place| nav.node_point(place.node) == at)
        };
        let guards = |who: &ActorId| {
            let actor = world.characters.get(who);
            actor.is_some_and(crate::notices::is_law)
                && self.people[who].legs.iter().any(|leg| leg.at == at)
        };
        // Whoever is pinned stands where their post is.
        if self.people[id].leash_m <= 0.0 || !guards(id) || !STATION_PLACE_NAMES.iter().any(station)
        {
            return None;
        }
        let before = self.people.keys().take_while(|who| *who != id);
        let before = before.filter(|who| guards(who)).count();
        let posts = self.posts_about(at);
        let clear = |place: &Vec3| {
            let mut posts = posts.iter();
            posts.all(|post| post.distance(*place) > POST_ROOM_M)
                && cart_road::leaves_room(nav, *place)
        };
        guard_standings(nav, at).filter(clear).nth(before)
    }

    /// The other posts and doors that somebody's round goes to near `at`.
    fn posts_about(&self, at: Vec3) -> Vec<Vec3> {
        let near = OWN_PLACE_M + POST_ROOM_M;
        let legs = self.people.values().flat_map(|person| &person.legs);
        let posts = legs.map(|leg| leg.at).filter(|post| *post != at);
        posts.filter(|post| post.distance(at) <= near).collect()
    }
}
