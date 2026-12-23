//! Where the cast stand at their posts. A walk to a post used to end on the street node
//! nearest it, and so did everybody's: at Coswald's Yard there are two of those for fifty
//! people. Now each has a place of their own there, the same every day, and a wander goes to
//! the point that it is aimed at. Nobody chooses to stand in somebody else, among the buyers
//! at a stall, or in a thing that is drawn and stops nobody.

use super::*;
use crate::custody::{STATION_PLACE_NAMES, guard_standings};
use crate::weather::ShelterCover;

/// A place of one's own is this near the post, well inside [`ROUND_ARRIVE_RADIUS_M`].
const OWN_PLACE_M: f64 = 5.0;
/// Close to four hundred pray at the Lanthorn on a Bellday. Not farther out than the census
/// looks for them.
const CONGREGATION_M: f64 = CENSUS_POST_RADIUS_M;
const OWN_PLACE_ATTEMPTS: u64 = 96;
/// Nobody sets out for a point nearer than this to somebody else.
const ELBOW_ROOM_M: f64 = 0.6;
/// Nobody has a place nearer than this to a post or a mark where somebody else stands.
const POST_ROOM_M: f64 = 1.0;
/// Whoever stays on their place is there. A push on stage moves them a few centimetres.
pub(super) const AT_PLACE_M: f64 = 0.1;

/// The streets are open here, but it is no place to stand: the middle, and how far off.
const THINGS: [([f64; 2], f64); 3] = [
    // Averil's trestle, drawn without a collider: `trestle_pose` in
    // `src/city/bread_board.rs`.
    ([-14.475, 251.575], 1.05),
    // The barrel in Gaunt Passage: `GAUNT_BASE` in `src/city/missing_hen.rs`.
    ([-158.375, 13.625], 0.65),
    // Where the Lantern Road cart stands at the Tallage on a Lowmarket: `cart_road`.
    ([-214.0, 68.0], 1.5),
];

const LANTHORN: &str = "The Lanthorn";
/// Its street node lies inside the corner of two outer walls. This is the face of both, with
/// room for a body.
const LANTHORN_CORNER: [f64; 2] = [-45.35, -5.65];
/// Four pairs of visitors there will not look at each other. The game draws each of them on
/// a spot reckoned from the street node (`src/smart_actors/body/averted_gaze.rs`), so that is
/// where they still go. Their two rows and the aisle between lie in the corner, this far out
/// from it.
const VISITORS_CORNER: [f64; 2] = [-48.5, -2.5];
pub const LANTHORN_VISITORS: [&str; 8] = [
    "e4bln", "e2rhs", "amt4p", "a2gpk", "c5tbo", "c7kbd", "bd7hb", "b0nll",
];

fn lanthorn(nav: &NavData) -> Option<Vec3> {
    nav.place(LANTHORN).map(|place| nav.node_point(place.node))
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
        let visits = || LANTHORN_VISITORS.contains(&id.as_str()) && lanthorn(nav) == Some(at);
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
    /// which are for the rain, and of what is drawn there.
    fn leaves_room(&self, world: &World, nav: &NavData, p: Vec3) -> bool {
        let thing = |([x, z], off): &([f64; 2], f64)| p.distance(Vec3::new(*x, p.y, *z)) < *off;
        let mut awnings = world.shelters.shelters().iter();
        let walled = p.x > LANTHORN_CORNER[0] || p.z < LANTHORN_CORNER[1];
        let taken = walled || p.x > VISITORS_CORNER[0] && p.z < VISITORS_CORNER[1];
        self.stalls.iter().all(|stall| stall.leaves_room(p))
            && !THINGS.iter().any(thing)
            && !awnings.any(|roof| roof.cover == ShelterCover::Canvas && roof.contains(p))
            && !(taken && lanthorn(nav).is_some_and(|at| at.distance(p) <= CONGREGATION_M))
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
        if let Some(place) = self.guard_place(world, nav, id, at) {
            return Some(place);
        }
        if !self.stands_apart(nav, id, at) {
            return None;
        }
        let near = match self.prays(nav, id, at) {
            true => CONGREGATION_M,
            false => OWN_PLACE_M,
        };
        let near = self.people[id].leash_m.min(near);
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

    /// Where `id` stays until the next bell, if they do: the watch of a station, and
    /// whoever prays at the Lanthorn.
    pub(super) fn fixed_place(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
    ) -> Option<Vec3> {
        self.guard_place(world, nav, id, at).or_else(|| {
            self.prays(nav, id, at)
                .then(|| self.own_place(world, nav, id, at))
                .flatten()
        })
    }

    /// Whether prayer is all that brings `id` to `at`, and that is the Lanthorn.
    fn prays(&self, nav: &NavData, id: &ActorId, at: Vec3) -> bool {
        let mut here = self.people[id].legs.iter().filter(|leg| leg.at == at);
        lanthorn(nav) == Some(at) && here.all(|leg| leg.doing == Arrival::Pray)
    }

    /// Where one of the watch stands at the station `at`: beside whoever is kept there, who
    /// has the middle. Everybody posted there has their own side, by their ids.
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
        let clear = |place: &Vec3| posts.iter().all(|post| post.distance(*place) > POST_ROOM_M);
        guard_standings(nav, at).filter(clear).nth(before)
    }

    /// The other posts and doors that somebody's round goes to near `at`.
    fn posts_about(&self, at: Vec3) -> Vec<Vec3> {
        let near = CONGREGATION_M + POST_ROOM_M;
        let legs = self.people.values().flat_map(|person| &person.legs);
        let posts = legs.map(|leg| leg.at).filter(|post| *post != at);
        posts.filter(|post| post.distance(at) <= near).collect()
    }
}
