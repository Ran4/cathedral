//! Where the cast stand at their posts. A walk to a post used to end on the street node
//! nearest it, and so did everybody's: at Coswald's Yard there are two of those for fifty
//! people. Now each has a place of their own there, the same every day, and a wander goes to
//! the point that it is aimed at. Nobody chooses to stand in somebody else, among the buyers
//! at a stall, in the way of the wagons (`features/implemented/folk_gar_ur_vagen_for_vagnar.md`), or in a
//! thing that is drawn and stops nobody. Whoever prays at the Lanthorn does so in its nave,
//! though the place itself has its street node outside (`features/implemented/forsamlingen_i_katedralen.md`).

use super::*;
use crate::custody::{STATION_PLACE_NAMES, guard_standings};
use crate::gate_leaves;
use crate::nav::LANTHORN;
use crate::weather::ShelterCover;

/// A place of one's own is this near the post, well inside [`ROUND_ARRIVE_RADIUS_M`].
pub(super) const OWN_PLACE_M: f64 = 5.0;
const OWN_PLACE_ATTEMPTS: u64 = 96;
/// There is not room for everybody so near on a market day. The last of them stand farther out on
/// the square, and are at their post there.
const OUT_ON_THE_SQUARE_M: f64 = 9.0;
/// Whoever finds such a place taken stands within this of it.
const BESIDE_IT_M: f64 = 2.0;
/// Nobody sets out for a point nearer than this to somebody else.
const ELBOW_ROOM_M: f64 = 0.6;
/// How far apart the points lie that somebody chooses between when theirs is taken.
const SIDESTEP_M: f64 = 0.65;
/// And when there is nothing left among the first places somebody thinks of.
const SEARCH_M: f64 = 0.2;
/// Those of one house stand about its door by day, well inside [`HOME_ARRIVE_RADIUS_M`], and so do
/// those who have their work or their corner in one place that has no name.
const DOORSTEP_M: f64 = 2.0;
/// Nobody has a place nearer than this to a post or a mark where somebody else stands.
const POST_ROOM_M: f64 = 1.0;
/// Whoever stays on their place is there. A push on stage moves them a few centimetres.
pub(super) const AT_PLACE_M: f64 = 0.1;

/// The streets are open here, but it is no place to stand: the middle, and how far off.
const THINGS: [([f64; 2], f64); 2] = [
    // Averil's trestle, drawn without a collider: `trestle_pose` in
    // `src/city/bread_board.rs`.
    ([-14.475, 251.575], 1.05),
    // The barrel in Gaunt Passage: `GAUNT_BASE` in `src/city/missing_hen.rs`.
    ([-158.375, 13.625], 0.65),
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

/// Where the others are who stand within `reach` of `at`, or whose walk ends there. Whoever is only
/// passing takes no place.
fn taken_about(world: &World, id: &ActorId, at: Vec3, reach: f64) -> Vec<Vec3> {
    let others = world.characters.iter();
    let ends =
        others.filter(|(id_of, who)| who.state.presence == crate::Presence::InCity && *id_of != id);
    let ends = ends.map(|(_, who)| {
        let walk = who.state.movement.as_ref();
        let end = walk.and_then(|walk| walk.path.last()).copied();
        end.unwrap_or(who.position_m())
    });
    ends.filter(|end| end.distance(at) < reach + ELBOW_ROOM_M)
        .collect()
}

/// `at`, or, while somebody has that place, the nearest one beside it that `may` be taken, on the
/// side that `id` comes from. `None` if there is no room within `reach`.
pub(super) fn free_beside(
    world: &World,
    nav: &NavData,
    id: &ActorId,
    at: Vec3,
    reach: f64,
    may: impl Fn(Vec3) -> bool,
) -> Option<Vec3> {
    let taken = taken_about(world, id, at, reach);
    let free = |p: Vec3| is_apart(p, &taken);
    if free(at) && may(at) {
        return Some(at);
    }
    let from = world.characters.get(id)?.position_m() - at;
    let facing = from.z.atan2(from.x);
    rings(at, facing, SIDESTEP_M, reach)
        .find(|p| free(*p) && may(*p) && nav.segment_walkable_exact(at, *p))
}

/// Whether a body at `place` stands in nobody who stands at one of `others`.
fn is_apart(place: Vec3, others: &[Vec3]) -> bool {
    others
        .iter()
        .all(|other| place.distance(*other) >= ELBOW_ROOM_M)
}

/// Points on rings about `at`, the nearest first, `step` apart. On each it goes to the left and to
/// the right by turns, away from the side that is `facing`.
fn rings(at: Vec3, facing: f64, step: f64, reach: f64) -> impl Iterator<Item = Vec3> {
    const TAU: f64 = std::f64::consts::TAU;
    (1..=(reach / step) as usize).flat_map(move |ring| {
        let count = (TAU * ring as f64) as usize;
        (0..count).map(move |k| {
            let turn = k.div_ceil(2) as f64 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let angle = facing + turn * TAU / count as f64;
            at + Vec3::new(angle.cos(), 0.0, angle.sin()) * (ring as f64 * step)
        })
    })
}

impl Round {
    /// Whether `id` goes on to a place of their own at the post `at`. Not at home, not
    /// at the exact marks that are no named place of the city, and not whoever keeps a
    /// stall there, who has to stay near it.
    pub(super) fn stands_apart(&self, nav: &NavData, id: &ActorId, at: Vec3) -> bool {
        self.has_a_post_at(nav, id, at) && self.by_the_stall(id, at).is_none()
    }

    /// Whether `id` has a post at `at` that they stand and wander about, also at a stall.
    pub(super) fn has_a_post_at(&self, nav: &NavData, id: &ActorId, at: Vec3) -> bool {
        let legs = &self.people[id].legs;
        let post = legs.iter().any(|leg| leg.at == at && !leg.is_home);
        let named = || {
            let mut places = nav.places().iter();
            gate_leaves::is_post(at) || places.any(|place| nav.node_point(place.node) == at)
        };
        let visits = || LANTHORN_VISITORS.contains(&id.as_str()) && at == LANTHORN;
        post && named() && !visits()
    }

    /// Whether a wander of `id` to `target` is about such a post.
    pub(super) fn wanders_apart(&self, nav: &NavData, id: &ActorId, target: Vec3) -> bool {
        let mut legs = self.people[id].legs.iter();
        legs.any(|leg| {
            leg.at.distance(target) <= ROUND_ARRIVE_RADIUS_M && self.has_a_post_at(nav, id, leg.at)
        })
    }

    /// Whether `id` may set out for `target` when they wander about their post.
    pub(super) fn is_free(&self, world: &World, nav: &NavData, id: &ActorId, target: Vec3) -> bool {
        let near = || world.characters_within_refs(target, ELBOW_ROOM_M, Some(id));
        self.leaves_room(world, nav, target)
            && near().is_empty()
            && (self.crowded || taken_about(world, id, target, 0.0).is_empty())
    }

    /// Whether somebody stands at `at`, or is on the way there.
    pub(super) fn is_taken(&self, world: &World, id: &ActorId, at: Vec3) -> bool {
        !self.crowded && !taken_about(world, id, at, 0.0).is_empty()
    }

    /// Whether somebody else has chosen to wait out the rain at `at`. They may still go by a stall on
    /// the way, and then they neither stand there nor walk there yet.
    pub(super) fn is_claimed(&self, id: &ActorId, at: Vec3) -> bool {
        let claims = self.weather_shelter_intents.iter();
        let mut others = claims.filter(|(who, _)| *who != id);
        others.any(|(_, claim)| claim.target.distance(at) < ELBOW_ROOM_M)
    }

    /// [`free_beside`], unless a test wants the city as it was before.
    pub(super) fn free_near(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
        reach: f64,
        may: impl Fn(Vec3) -> bool,
    ) -> Option<Vec3> {
        if self.crowded {
            return Some(at);
        }
        free_beside(world, nav, id, at, reach, may)
    }

    /// Where a walk of `id` to `at` ends: on the place that is theirs there, or beside it while
    /// somebody else has it. `None` for the street node itself.
    pub(super) fn stand_at(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
    ) -> Option<Vec3> {
        if nav.rooms().space_of(at).is_some() {
            // Up in a room the way there ends on the very place.
            return None;
        }
        if let Some(place) = self.fixed_place(world, nav, id, at, world.current_time) {
            return Some(place);
        }
        let own = self.own_place(world, nav, id, at);
        if self.crowded {
            return own;
        }
        if let Some(own) = own.or_else(|| self.by_the_stall(id, at)) {
            let may = |p: Vec3| {
                let near = p.distance(at) < ROUND_ARRIVE_RADIUS_M - 0.4;
                let far_out = own.distance(at) > OWN_PLACE_M;
                let near = near || far_out && p.distance(own) < BESIDE_IT_M - 0.1;
                p == own || near && self.leaves_room(world, nav, p)
            };
            return self
                .free_near(world, nav, id, own, OWN_PLACE_M, may)
                .or(Some(own));
        }
        // The game draws the visitors at the Lanthorn apart.
        if LANTHORN_VISITORS.contains(&id.as_str()) && at == LANTHORN {
            return None;
        }
        // At night the houses take in whoever lives there, and nobody sees them at the door. But
        // the door of one can be the work of another, as Ansel's oven is, and those without a
        // house share corners.
        let person = &self.people[id];
        let within = person.home == Some(at) && person.under_curfew(world.current_time?);
        let beside = (!within).then(|| self.free_near(world, nav, id, at, DOORSTEP_M, |_| true));
        beside.flatten().filter(|p| *p != at)
    }

    /// Where `id`, who is where they belong at `anchor`, steps when they stand in somebody. That one
    /// stays: whoever is the first to notice it moves. `None` when nobody is there, or there is no
    /// room beside them that is `open`.
    pub(super) fn step_out_of(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        anchor: Vec3,
        open: impl Fn(Vec3) -> bool,
    ) -> Option<Vec3> {
        // A walk in a crowd may end a few centimetres beside its point. So whoever lacks only that
        // much room goes where they have as much to spare, or stays.
        const SLACK_M: f64 = 0.05;
        let here = world.characters[id].position_m();
        // At home at night they are drawn within, and whoever is in custody stands where the law
        // puts them.
        let seen = |who: &ActorId| {
            !world.characters[who].is_walking()
                && !world.custody.holds(who)
                && self.home_rest(world, who).is_none()
        };
        let near = |reach| {
            let near = world.characters_within_refs(here, reach, Some(id));
            near.into_iter().any(seen)
        };
        if self.crowded || !near(ELBOW_ROOM_M - 1e-6) || !seen(id) {
            return None;
        }
        let room = match near(ELBOW_ROOM_M - SLACK_M) {
            true => ELBOW_ROOM_M,
            false => ELBOW_ROOM_M + SLACK_M,
        };
        // Whoever keeps a stall has to be at its board, and the visitors are drawn apart.
        let visits = LANTHORN_VISITORS.contains(&id.as_str()) && anchor == LANTHORN;
        if visits || self.by_the_stall(id, anchor).is_some() {
            return None;
        }
        let post = self.has_a_post_at(nav, id, anchor);
        let radius = match self.people[id].home == Some(anchor) {
            true => HOME_ARRIVE_RADIUS_M,
            false => ROUND_ARRIVE_RADIUS_M,
        };
        let far = here.distance(anchor).max(radius - 0.1);
        let others = taken_about(world, id, here, DOORSTEP_M);
        let may = |p: Vec3| {
            let near =
                p.distance(anchor) <= far && others.iter().all(|who| p.distance(*who) >= room);
            near && open(p) && (!post || self.leaves_room(world, nav, p))
        };
        free_beside(world, nav, id, here, DOORSTEP_M, may)
    }

    /// Whether `id` is at their post although they stand far out on the square: on their own place
    /// there or beside it.
    pub(super) fn is_out_on_the_square(&self, id: &ActorId, at: Vec3, position: Vec3) -> bool {
        let mut own = self.own_places.get(id).into_iter().flatten();
        own.any(|[post, place]| {
            let far = *post == at && place.distance(at) > OWN_PLACE_M;
            far && place.distance(position) <= BESIDE_IT_M
        })
    }

    /// Whoever keeps a stall is at their post beside it, as near as the post lets them.
    pub(super) fn by_the_stall(&self, id: &ActorId, at: Vec3) -> Option<Vec3> {
        let mut stalls = self.stalls.iter();
        let stall = stalls.find(|stall| {
            let near = stall.keeper_place().distance(at) <= STALL_PITCH_REACH_M;
            near && stall.vendor.as_ref() == Some(id)
        })?;
        let mut legs = self.people[id].legs.iter();
        let post = legs.any(|leg| leg.at == at && !leg.is_home);
        post.then(|| stall.beside(at))
    }

    /// Whether `p` is clear as below, and neither in the room of the Hungry Ox nor by a place where
    /// somebody works or plays, which all belong to somebody.
    pub(super) fn leaves_room(&self, world: &World, nav: &NavData, p: Vec3) -> bool {
        !ox_room::inside(p) && !at_work::taken(p) && self.is_clear(world, nav, p)
    }

    /// Whether a body at `p` stands clear of the buyers at a stall, of the market's awnings,
    /// which are for the rain, of what is drawn there, of the wagons and of the leaves of the great
    /// gates.
    pub(super) fn is_clear(&self, world: &World, nav: &NavData, p: Vec3) -> bool {
        let thing = |([x, z], off): &([f64; 2], f64)| p.distance(Vec3::new(*x, p.y, *z)) < *off;
        let mut awnings = world.shelters.shelters().iter();
        let walled = p.x > LANTHORN_CORNER[0] || p.z < LANTHORN_CORNER[1];
        let taken = walled || p.x > VISITORS_CORNER[0] && p.z < VISITORS_CORNER[1];
        self.stalls.iter().all(|stall| stall.leaves_room(p))
            && !THINGS.iter().any(thing)
            && !awnings.any(|roof| roof.cover == ShelterCover::Canvas && roof.contains(p))
            && !(taken && LANTHORN.distance(p) <= ROUND_ARRIVE_RADIUS_M)
            && cart_road::leaves_room(nav, p)
            && gate_leaves::leave_room(p)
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
        if nav.rooms().space_of(at).is_some() {
            // Up in a room the way there ends on the very place.
            return None;
        }
        if let Some(place) = self.fixed_place(world, nav, id, at, world.current_time) {
            return Some(place);
        }
        if !outings::is_stop(id, at) && !self.stands_apart(nav, id, at) {
            return None;
        }
        let mut kept = self.own_places.get(id).into_iter().flatten();
        let kept = kept.find(|[post, _]| *post == at && !self.crowded);
        if let Some([_, place]) = kept {
            return Some(*place);
        }
        self.first_thought(world, nav, id, at, &[])
    }

    /// A save from before the places were shared out has none.
    pub(crate) fn share_out_if_new(&mut self, world: &World, nav: &NavData) {
        if self.own_places.is_empty() {
            self.share_out_places(world, nav);
        }
    }

    /// Gives everybody a place at each post of their round, so far from everybody else's that
    /// nobody stands in anybody while all are where they belong. Whoever may go only a step from
    /// their post chooses first, and then whoever has to be near it. A place stays the same from
    /// then on. When somebody's round changes they get one at the new post, clear of all the others,
    /// and leave the old one.
    pub(super) fn share_out_places(&mut self, world: &World, nav: &NavData) {
        let mut shared = std::mem::take(&mut self.own_places);
        shared.retain(|id, places| {
            let legs = self.people.get(id).map(|person| &person.legs);
            let has = |post: Vec3| legs.is_some_and(|legs| legs.iter().any(|leg| leg.at == post));
            places.retain(|[post, _]| has(*post) || outings::is_stop(id, *post));
            !places.is_empty()
        });
        let mut taken = self.kept_for_somebody(world, nav);
        taken.extend(shared.values().flatten().map(|[_, place]| *place));
        let mut people: Vec<_> = self.people.iter().collect();
        let reach = |person: &Townsperson| person.leash_m.min(OWN_PLACE_M);
        // Whoever sells at a counter has to be near it. Idonea chooses her way by where Havise Ashe
        // stands, who has always stood by the middle of the market.
        let sells = |id: &ActorId| {
            id.as_str() == pie_basket::ASHE
                || self.counters.values().any(|counter| counter.seller == *id)
        };
        people.sort_by(|(one, a), (other, b)| {
            let first = reach(a).total_cmp(&reach(b));
            first.then_with(|| sells(other).cmp(&sells(one)))
        });
        let mut grounds: Vec<(Vec3, Vec<Vec3>)> = Vec::new();
        for (id, person) in people {
            let stops = outings::stops_of(id, nav.is_terraced());
            for at in person.legs.iter().map(|leg| leg.at).chain(stops) {
                let mut own = shared.get(id).into_iter().flatten();
                // Whoever may not take a step stands on the very point.
                if person.leash_m <= 0.0
                    || own.any(|[post, _]| *post == at)
                    || self.fixed_place(world, nav, id, at, None).is_some()
                    || !outings::is_stop(id, at) && !self.stands_apart(nav, id, at)
                {
                    continue;
                }
                // Whoever is out is at a stop only when they are near it.
                let far = match outings::is_stop(id, at) {
                    true => OWN_PLACE_M,
                    false => OUT_ON_THE_SQUARE_M,
                };
                let far = far.min(person.leash_m);
                let place = self.first_thought(world, nav, id, at, &taken).or_else(|| {
                    if !grounds.iter().any(|(post, _)| *post == at) {
                        grounds.push((at, self.ground_about(world, nav, at)));
                    }
                    let (_, ground) = grounds.iter().find(|(post, _)| *post == at)?;
                    let mut near = ground.iter().filter(|place| place.distance(at) <= far);
                    near.find(|place| is_apart(**place, &taken)).copied()
                });
                if let Some(place) = place {
                    taken.push(place);
                    shared.entry(id.clone()).or_default().push([at, place]);
                }
            }
        }
        self.own_places = shared;
    }

    /// The places that are somebody's without being shared out: of the watch, of those who pray and
    /// of the guests of the Hungry Ox, and where whoever keeps a stall waits for its hours.
    fn kept_for_somebody(&self, world: &World, nav: &NavData) -> Vec<Vec3> {
        let fixed = self.people.iter().flat_map(|(id, person)| {
            let posts = person.legs.iter().map(|leg| leg.at);
            // Whoever may not take a step stands on the very point.
            let pinned = person.leash_m <= 0.0;
            posts.filter_map(move |at| {
                let fixed = self.fixed_place(world, nav, id, at, None);
                fixed.or_else(|| pinned.then_some(at))
            })
        });
        let keepers = self.stalls.iter().filter_map(|stall| {
            let site = nav.place(&stall.site)?;
            Some(stall.beside(nav.node_point(site.node)))
        });
        fixed.chain(keepers).collect()
    }

    /// The first place that comes to `id` about `at` and lies clear of what is `taken`.
    fn first_thought(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
        taken: &[Vec3],
    ) -> Option<Vec3> {
        let near = self.people[id].leash_m.min(OWN_PLACE_M);
        let posts = self.posts_about(at);
        let clear = |place: Vec3| {
            // The street node itself is for those who may not leave it, and for the passers-by.
            let aside = near <= 0.0 || place.distance(at) >= ELBOW_ROOM_M;
            aside && is_apart(place, taken) && self.is_ground(world, nav, at, &posts, place)
        };
        wander_target(nav, id, 0, at, near, OWN_PLACE_ATTEMPTS, clear)
    }

    /// Everywhere about `at` that somebody can have a place, the nearest first.
    fn ground_about(&self, world: &World, nav: &NavData, at: Vec3) -> Vec<Vec3> {
        let posts = self.posts_about(at);
        rings(at, 0.0, SEARCH_M, OUT_ON_THE_SQUARE_M)
            .filter(|place| place.distance(at) >= ELBOW_ROOM_M)
            .filter(|place| nav.is_walkable(place.x, place.z))
            .filter(|place| self.is_ground(world, nav, at, &posts, *place))
            .collect()
    }

    /// Whether whoever has their post at `at` can have a place at `place`, which nobody passes and
    /// which is kept for nobody. The other `posts` lie about it.
    fn is_ground(
        &self,
        world: &World,
        nav: &NavData,
        at: Vec3,
        posts: &[Vec3],
        place: Vec3,
    ) -> bool {
        let off = |mark: &Vec3| place.distance(*mark) > POST_ROOM_M;
        posts.iter().chain(&one_shadow::STALLS).all(off)
            && hangman::leaves_room(place)
            && self.leaves_room(world, nav, place)
            && nav.segment_walkable_exact(at, place)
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
            .or_else(|| self.playing_place(nav, id, at, time?))
            .or_else(|| self.listening_place(world, nav, id, at, time?))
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
            place.is_some_and(|place| gate_leaves::post_at(name, nav.node_point(place.node)) == at)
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
        let near = OUT_ON_THE_SQUARE_M + POST_ROOM_M;
        let legs = self.people.values().flat_map(|person| &person.legs);
        let posts = legs.map(|leg| leg.at).filter(|post| *post != at);
        posts.filter(|post| post.distance(at) <= near).collect()
    }
}
