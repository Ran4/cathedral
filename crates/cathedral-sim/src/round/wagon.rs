//! The horse and the wagon of a road party take up the street. The simulation has only the
//! merchant who leads them, and the game draws the rest along his walk
//! (`src/smart_actors/road_carts/team.rs`), so people used to go straight through. Here is
//! where the two are. Whoever walks goes round a wagon that stands. One that drives they let
//! by: beside its way they wait, and in it they step aside. For the player the team waits
//! (`features/implemented/folk_gar_ur_vagen_for_vagnar.md`).
//!
//! `World::step_movement` asks, for those who walk near one. A day without a wagon costs
//! nothing. Nobody who stands is moved from here: nobody has their place in the way of the
//! wagons (`cart_road::leaves_room`).

use super::*;
use std::collections::VecDeque;

#[cfg(test)]
mod tests;

/// A part of the team: how far its middle is behind the merchant, how far before and behind
/// that on his walk it takes its direction, and half its length and its breadth.
type Part = (f64, f64, [f64; 2]);
/// The horse, and then the wagon.
const PARTS: [Part; 2] = [(2.12, 1.2, [1.2, 0.35]), (5.55, 1.0, [1.6, 1.2])];
/// The merchant himself and those who walk on either side of the horse's head.
const CREW: Part = (0.8, 0.6, [0.6, 1.4]);
/// The end of the wagon is so far behind him.
const LENGTH_M: f64 = 7.2;
/// His walk is kept in points so far apart, for a little longer than that.
const POINT_M: f64 = 0.25;
const KEPT_M: f64 = LENGTH_M + 1.0;
/// He has not walked so far in one step. The wagon is drawn behind him anew then.
const JUMP_M: f64 = 2.0;
/// A wagon stands when it has not moved for so long.
const STANDS_SECONDS: f64 = 1.0;

/// Whoever is further from the merchant does not meet his wagon yet, nor does a walk that
/// comes to it after more metres than this.
const NEAR_M: f64 = 14.0;
/// A walk that comes nearer to a wagon that stands is led round it, a little further off, so
/// that it needs it only once.
const CLEAR_M: f64 = 0.3;
const ROUND_M: f64 = 0.55;
/// One that drives has the street to itself so far to either side of his walk, and so far
/// before him. Whoever steps aside goes a little further.
const WAY_M: f64 = 1.6;
const AHEAD_M: f64 = 4.0;
const ASIDE_M: f64 = 1.8;
/// In a bend the wagon cuts the corner of his walk, and comes further out than that. Nobody
/// stays so near to it, wherever it is, and they step back so far at a time.
const BESIDE_M: f64 = 0.35;
const BACK_M: f64 = 0.5;
/// Somebody who walks before him and the same way keeps ahead of him, from here on.
const LEADS_M: f64 = 1.5;
/// The player goes where they like, so it is the team that stops, for so long. They are in
/// its way when they are so near to the walk before the wagon: half of the wagon, and
/// themselves. The merchant has come up to somebody at two metres, so it has to be less.
const WAITS_SECONDS: f64 = 10.0;
const PLAYER_M: f64 = 1.5;
/// The wagon begins so far behind him.
const FRONT_M: f64 = PARTS[1].0 - PARTS[1].2[0];

/// The walk that the wagon follows, its merchant's, the newest point first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Wagon {
    walk: VecDeque<Vec3>,
    /// For how long he has not moved, up to [`STANDS_SECONDS`].
    still: f64,
    /// For how long the player has been in its way, up to [`WAITS_SECONDS`]. A save has it
    /// only while they are.
    #[serde(default, skip_serializing_if = "is_free")]
    held: f64,
}

fn is_free(held: &f64) -> bool {
    *held == 0.0
}

impl Wagon {
    /// A wagon comes through the gate straight behind its merchant. After a save that did not
    /// know of it, the game draws it so too.
    fn new(at: Vec3, yaw: f64) -> Self {
        let back = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        Self {
            walk: [at, at + back * KEPT_M].into(),
            still: STANDS_SECONDS,
            held: 0.0,
        }
    }

    fn follow(&mut self, at: Vec3, yaw: f64, dt: f64) {
        let step = self.walk[0].distance(at);
        if step > JUMP_M {
            *self = Self::new(at, yaw);
        } else if step == 0.0 {
            self.still = (self.still + dt).min(STANDS_SECONDS);
        } else {
            self.still = 0.0;
            if self.walk[0].distance(self.walk[1]) < POINT_M {
                self.walk[0] = at;
            } else {
                self.walk.push_front(at);
            }
            let (mut length, mut kept) = (0.0, 1);
            while kept < self.walk.len() && length < KEPT_M {
                length += self.walk[kept - 1].distance(self.walk[kept]);
                kept += 1;
            }
            self.walk.truncate(kept);
        }
    }

    /// Count for how long `player` has been in its way. There is none of them to wait for
    /// while the merchant stands.
    fn wait_for(&mut self, player: Option<Vec3>, dt: f64) {
        let stops = |at: Vec3| {
            let mut way = vec![self.walk[0]];
            let rest = self.walk.iter().skip(1).copied();
            way.extend(along(self.walk[0], rest, FRONT_M));
            let on_foot = (at.y - WALK_Y).abs() <= 1.0;
            on_foot && nearest(&way, Vec3 { y: WALK_Y, ..at }).0 < PLAYER_M
        };
        self.held = if player.is_some_and(stops) {
            (self.held + dt).min(WAITS_SECONDS)
        } else {
            0.0
        };
    }

    /// Whether it waits for the player. When it has waited long enough it goes on, whether
    /// they are gone or not, so that no wagon is ever shut in.
    fn waits(&self) -> bool {
        self.held > 0.0 && self.held < WAITS_SECONDS
    }

    /// The walk as the game is told of it: a point for every metre or so.
    pub(super) fn told(&self) -> Vec<Vec3> {
        let last = self.walk.len() - 1;
        let points = self.walk.iter().enumerate();
        let points = points.filter(|(i, _)| i % 3 == 0 || *i == last);
        points.map(|(_, &point)| point).collect()
    }

    /// The plans of some parts of the team, each with so much room about it.
    fn bodies<const N: usize>(&self, parts: [Part; N], room: f64) -> [[Vec3; 4]; N] {
        let behind = |metres| {
            let rest = self.walk.iter().skip(1).copied();
            let walked = along(self.walk[0], rest, metres);
            walked.last().copied().unwrap_or(self.walk[0])
        };
        parts.map(|(middle, half, [long, broad])| {
            let [fore, aft] = [middle - half, middle + half].map(behind);
            let ahead = (fore - aft).normalize_or(Vec3::NEG_Z);
            let side = ahead.cross(Vec3::Y);
            let corner = |end: f64, out: f64| {
                let end = (fore + aft) / 2.0 + ahead * (end * (long + room));
                end + side * (out * (broad + room))
            };
            [
                corner(1.0, 1.0),
                corner(1.0, -1.0),
                corner(-1.0, -1.0),
                corner(-1.0, 1.0),
            ]
        })
    }

    /// The outline of horse and wagon with so much room about them.
    pub(super) fn outline(&self, room: f64) -> Vec<Vec3> {
        hull(self.bodies(PARTS, room).concat())
    }

    /// The street that it takes as it drives, from before the merchant to the end of the
    /// wagon, and which of its points he is at. `path` is where he goes.
    fn way(&self, path: &[Vec3]) -> (Vec<Vec3>, usize) {
        let mut way = along(self.walk[0], path.iter().copied(), AHEAD_M);
        way.reverse();
        let led = way.len();
        way.push(self.walk[0]);
        let rest = self.walk.iter().skip(1).copied();
        way.extend(along(self.walk[0], rest, LENGTH_M));
        (way, led)
    }

    /// The wagon as it is now, for those who walk. `path` is where its merchant goes.
    fn in_the_street(&self, path: &[Vec3]) -> InTheStreet {
        let does = if self.still < STANDS_SECONDS {
            let (way, led) = self.way(path);
            let beside = self.outline(BESIDE_M);
            Does::Drive { way, led, beside }
        } else {
            Does::Stand([CLEAR_M, ROUND_M].map(|room| self.outline(room)))
        };
        InTheStreet {
            merchant: self.walk[0],
            does,
        }
    }
}

/// A wagon as it is for those who walk, in one step of the movement.
pub(crate) struct InTheStreet {
    merchant: Vec3,
    does: Does,
}

enum Does {
    /// Its outline, and the one that a walk round it follows.
    Stand([Vec<Vec3>; 2]),
    /// Its way, which point of it the merchant is at, and the outline that nobody stays in.
    Drive {
        way: Vec<Vec3>,
        led: usize,
        beside: Vec<Vec3>,
    },
}

impl InTheStreet {
    /// Whether somebody at `from`, on their way along `path`, waits for it now. Their way is
    /// led round it or out of its way first, if it has to be. Where the street has no room for
    /// that, they walk on as if there were no wagon: nobody is ever shut in by one.
    pub(crate) fn holds_up(&self, nav: &NavData, from: Vec3, path: &mut Vec<Vec3>) -> bool {
        if from.distance(self.merchant) > NEAR_M || crate::nav::off_plane(from) {
            return false;
        }
        match &self.does {
            Does::Stand([clear, round]) => {
                lead_round(nav, clear, round, from, path);
                false
            }
            Does::Drive { way, led, beside } => lets_by(nav, way, *led, beside, from, path),
        }
    }
}

impl Round {
    /// The wagons in the city, each as it is now.
    pub(crate) fn wagons(&self, world: &World) -> Vec<InTheStreet> {
        let parties = self.road_parties.values();
        let wagons = parties.filter_map(|party| {
            let wagon = party.wagon.as_ref()?;
            let merchant = world.characters.get(&party.leader)?;
            let walk = merchant.state.movement.as_ref();
            Some(wagon.in_the_street(walk.map_or(&[][..], |walk| &walk.path[..])))
        });
        wagons.collect()
    }

    /// Whether `id` belongs to a team that waits for the player to get out of its way.
    pub(crate) fn waits_for_player(&self, id: &ActorId) -> bool {
        self.road_parties.values().any(|party| {
            let waits = party.wagon.as_ref().is_some_and(Wagon::waits);
            waits && party.members.contains(id)
        })
    }

    /// Every wagon comes after its merchant, who has had `dt` seconds to walk. `player` is
    /// where the player is.
    pub(crate) fn pull_wagons(&mut self, world: &World, player: Option<Vec3>, dt: f64) {
        for party in self.road_parties.values_mut() {
            let seen = road_cart_is_visible(party, world);
            let merchant = world.characters.get(&party.leader).filter(|_| seen);
            let Some(merchant) = merchant else {
                party.wagon = None;
                continue;
            };
            let (at, yaw) = (merchant.position_m(), merchant.facing_yaw());
            match &mut party.wagon {
                Some(wagon) => {
                    wagon.follow(at, yaw, dt);
                    wagon.wait_for(player.filter(|_| merchant.is_walking()), dt);
                }
                wagon => *wagon = Some(Wagon::new(at, yaw)),
            }
        }
    }
}

/// Lead a walk that goes through a wagon that stands round it, the shortest way that is open.
fn lead_round(nav: &NavData, clear: &[Vec3], round: &[Vec3], from: Vec3, path: &mut Vec<Vec3>) {
    // Whoever is in it already just walks out.
    if crosses(clear, from, from) {
        return;
    }
    let (mut before, mut far) = (from, 0.0);
    let mut into = None;
    for (index, &next) in path.iter().enumerate() {
        if far > NEAR_M || crate::nav::off_plane(next) {
            return;
        }
        if crosses(clear, before, next) {
            into = Some(index);
            break;
        }
        far += before.distance(next);
        before = next;
    }
    let Some(into) = into else { return };
    // Some points of the way can lie in the wagon. The last one can, for whoever goes to it,
    // and it can lie close beside it.
    let last = path.len() - 1;
    let is_out = |index: usize| {
        let outline = if index == last { clear } else { round };
        !crosses(outline, path[index], path[index])
    };
    let Some(out) = (into..=last).find(|&index| is_out(index)) else {
        return;
    };
    if !crate::nav::off_plane(path[out])
        && let Some(corners) = way_round(nav, clear, round, before, path[out])
    {
        path.splice(into..out, corners);
    }
}

/// The corners to go by from `a` to `b`, round the outline `round`, whichever way is shorter.
fn way_round(nav: &NavData, clear: &[Vec3], round: &[Vec3], a: Vec3, b: Vec3) -> Option<Vec<Vec3>> {
    let count = round.len();
    let open = |from, to| !crosses(clear, from, to) && nav.segment_walkable_exact(from, to);
    let sides: Vec<bool> = (0..count)
        .map(|i| open(round[i], round[(i + 1) % count]))
        .collect();
    let on: Vec<bool> = round.iter().map(|&corner| open(a, corner)).collect();
    let off: Vec<bool> = round.iter().map(|&corner| open(corner, b)).collect();
    let mut best: Option<(f64, Vec<Vec3>)> = None;
    for first in (0..count).filter(|&i| on[i]) {
        for back in [false, true] {
            let mut at = first;
            let mut way = vec![round[first]];
            let mut length = a.distance(round[first]);
            loop {
                let whole = length + round[at].distance(b);
                if off[at] && best.as_ref().is_none_or(|(least, _)| whole < *least) {
                    best = Some((whole, way.clone()));
                }
                let next = (at + if back { count - 1 } else { 1 }) % count;
                if next == first || !sides[if back { next } else { at }] {
                    break;
                }
                length += round[at].distance(round[next]);
                way.push(round[next]);
                at = next;
            }
        }
    }
    best.map(|(_, way)| way)
}

/// Whether somebody waits for a wagon that drives. In its way they step aside first, and out
/// of the bends that it cuts.
fn lets_by(
    nav: &NavData,
    way: &[Vec3],
    led: usize,
    beside: &[Vec3],
    from: Vec3,
    path: &mut Vec<Vec3>,
) -> bool {
    let Some(&next) = path.first().filter(|next| !crate::nav::off_plane(**next)) else {
        return false;
    };
    let Some(ahead) = (next - from).try_normalize() else {
        return false;
    };
    let is_clear = |p| nearest(way, p).0 >= WAY_M && !crosses(beside, p, p);
    if is_clear(from + ahead * from.distance(next).min(0.2)) {
        return false;
    }
    if is_clear(from) {
        return true;
    }
    let (off, foot, leg) = nearest(way, from);
    // On the way out of it, or before it and as fast.
    let drives = (way[leg] - way[leg + 1]).normalize_or_zero();
    let leads = leg < led && ahead.dot(drives) > 0.7 && foot.distance(way[led]) > LEADS_M;
    if leads || is_clear(next) && from.distance(next) <= WAY_M + ASIDE_M {
        return false;
    }
    let side = drives.cross(Vec3::Y);
    let side = side * (from - foot).dot(side).signum();
    let sides = [ASIDE_M.max(off + BACK_M), -ASIDE_M].map(|out| foot + side * out);
    let mut open = sides.into_iter();
    let aside = open.find(|&to| is_clear(to) && nav.segment_walkable_exact(from, to));
    if let Some(to) = aside {
        // Back to where they were, if they cannot go on from there.
        let on = nav.segment_walkable_exact(to, next);
        path.splice(0..0, [to, from].into_iter().take(if on { 1 } else { 2 }));
    }
    false
}

/// The points of a walk from `at`, without it, for so many metres. The last one is there.
fn along(mut at: Vec3, points: impl Iterator<Item = Vec3>, metres: f64) -> Vec<Vec3> {
    let mut left = metres;
    let mut walk = Vec::new();
    for next in points {
        let length = at.distance(next);
        if length >= left {
            walk.push(at + (next - at) * (left / length));
            break;
        }
        walk.push(next);
        left -= length;
        at = next;
    }
    walk
}

/// How far `p` is from a way, the point of it that is nearest, and which leg that is on.
fn nearest(way: &[Vec3], p: Vec3) -> (f64, Vec3, usize) {
    let legs = way.windows(2).enumerate().map(|(leg, ends)| {
        let delta = ends[1] - ends[0];
        let share = (p - ends[0]).dot(delta) / delta.length_squared().max(1e-9);
        let at = ends[0] + delta * share.clamp(0.0, 1.0);
        (at.distance(p), at, leg)
    });
    legs.min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("a way has two points")
}

/// What a team takes up of the street on a walk of its merchant, step by step: the plans of
/// those who lead the horse, of the horse and of the wagon, each with so much room about it.
/// At first they come straight behind him.
pub fn drive(walk: &[Vec3], room: f64) -> Vec<[Vec3; 4]> {
    const STEP_M: f64 = 0.2;
    let parts = [CREW, PARTS[0], PARTS[1]];
    let ahead = walk[1] - walk[0];
    let mut wagon = Wagon::new(walk[0], (-ahead.x).atan2(-ahead.z));
    let mut all = wagon.bodies(parts, room).to_vec();
    for leg in walk.windows(2) {
        let steps = (leg[0].distance(leg[1]) / STEP_M).ceil();
        for step in 1..=steps as usize {
            wagon.follow(leg[0].lerp(leg[1], step as f64 / steps), 0.0, 0.0);
            all.extend(wagon.bodies(parts, room));
        }
    }
    all
}

/// The outline of the points on the ground, counterclockwise with x to the right and z up.
fn hull(mut points: Vec<Vec3>) -> Vec<Vec3> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.z.total_cmp(&b.z)));
    let turns =
        |a: Vec3, b: Vec3, c: Vec3| (b.x - a.x) * (c.z - a.z) - (b.z - a.z) * (c.x - a.x) > 0.0;
    let half = |points: &mut dyn Iterator<Item = Vec3>| {
        let mut side: Vec<Vec3> = Vec::new();
        for point in points {
            while side.len() > 1 && !turns(side[side.len() - 2], side[side.len() - 1], point) {
                side.pop();
            }
            side.push(point);
        }
        side.pop();
        side
    };
    let mut outline = half(&mut points.iter().copied());
    outline.extend(half(&mut points.iter().rev().copied()));
    outline
}

/// Whether the walk from `a` to `b` goes into an outline. From a point to itself: whether
/// the point is in it.
pub(super) fn crosses(outline: &[Vec3], a: Vec3, b: Vec3) -> bool {
    let (mut enters, mut leaves) = (0.0_f64, 1.0_f64);
    for (i, &corner) in outline.iter().enumerate() {
        let side = outline[(i + 1) % outline.len()] - corner;
        let outside = |p: Vec3| (p.x - corner.x) * side.z - (p.z - corner.z) * side.x;
        let [from, to] = [a, b].map(outside);
        if from > 0.0 && to > 0.0 {
            return false;
        } else if from > 0.0 {
            enters = enters.max(from / (from - to));
        } else if to > 0.0 {
            leaves = leaves.min(from / (from - to));
        }
    }
    enters < leaves
}
