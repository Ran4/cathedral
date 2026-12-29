//! Choose the short connection at the end of the existing street route.
//! None of these bends is an extra waiting place or a street graph node.
use super::*;

/// Where the two walls of the porch are open, by X and Z: the arch to the square and the gate to
/// the yard (`scripts/bellstand/porch.py`).
const OPENINGS: [[f64; 4]; 2] = [
    [34.45, -169.1, 35.15, -164.9],
    [39.95, -171.26, 40.65, -167.86],
];
/// Outside right beside them, where they are not `inside`.
const CORNERS: [[f64; 4]; 2] = [
    [33.40, -165.25, 34.45, -165.0],
    [40.65, -171.6, 41.40, -167.6],
];
/// Where the porch ends towards Bell Way.
const MOUTH_Z: f64 = -163.4;

/// The way from the square to the yard. Nobody waits on it, and whoever waits and comes or goes by
/// the arch or the gate keeps to it. `WAYS` in `scripts/bake_navigation.py` leads the streets along
/// the same line, for those who only pass.
pub(super) const THROUGH: [[f64; 2]; 5] = [SQUARE, ARCH, CROSSING, GATE, YARD];
const SQUARE: [f64; 2] = [OUTER, -168.125];
const ARCH: [f64; 2] = [34.80, -168.125];
const CROSSING: [f64; 2] = [MIDDLE, -168.50];
const GATE: [f64; 2] = [40.30, -168.875];
const YARD: [f64; 2] = [41.80, -168.875];
/// How far from it they stand. Those who pass walk up to 0.45 m beside it, and then there are 0.6 m
/// between them.
const ASIDE_M: f64 = 1.05;

/// Does somebody who stands here leave the way through free? `slack` is what settling may take.
pub(super) fn off_the_way(p: Point, slack: f64) -> bool {
    let way = THROUGH.map(|[x, z]| Point::new(x, p.y, z));
    clearance(&way, &[p]) >= ASIDE_M - slack
}

/// Under the return, or in the porch. The arch belongs to both, and the gate to the porch.
pub(super) fn inside(p: Point, west: bool) -> bool {
    let [arch, gate] =
        OPENINGS.map(|[x0, z0, x1, z1]| (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.z));
    let room = if west {
        (31.90..34.45).contains(&p.x) && p.z <= -165.25
    } else {
        (35.15..39.95).contains(&p.x) && p.z <= MOUTH_Z
    };
    (p.y - WALK_Y).abs() <= 0.2 && (arch || (gate && !west) || (room && p.z >= -176.5))
}

/// The three ways into the porch.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Door {
    Mouth,
    Arch,
    Gate,
}

impl Door {
    /// How far along the leg from `a` to `b` one goes through it, in or out.
    fn on(self, a: Point, b: Point) -> Option<f64> {
        let t = match self {
            Self::Mouth => (MOUTH_Z - a.z) / (b.z - a.z),
            Self::Arch => (35.15 - a.x) / (b.x - a.x),
            Self::Gate => (39.95 - a.x) / (b.x - a.x),
        };
        let at = a + (b - a) * t;
        let met = match self {
            Self::Mouth => (35.15..=39.95).contains(&at.x),
            Self::Arch | Self::Gate => (-176.5..=MOUTH_Z).contains(&at.z),
        };
        // A leg along the wall gives no number between them.
        ((0.0..1.0).contains(&t) && met).then_some(t)
    }

    /// The first of them on a walk.
    fn first(walk: impl IntoIterator<Item = Point>) -> Option<Self> {
        let mut walk = walk.into_iter();
        let mut a = walk.next()?;
        walk.find_map(|b| {
            let doors = [Self::Mouth, Self::Arch, Self::Gate];
            let met = doors
                .into_iter()
                .filter_map(|door| Some((door.on(a, b)?, door)));
            let first = met.min_by(|p, q| p.0.total_cmp(&q.0));
            a = b;
            first.map(|(_, door)| door)
        })
    }
}

/// Does a walk go through the arch or the gate?
pub(super) fn by_an_opening(from: Point, path: &[Point]) -> bool {
    let starts = std::iter::once(&from).chain(path);
    starts
        .zip(path)
        .any(|(&a, &b)| Door::Arch.on(a, b).is_some() || Door::Gate.on(a, b).is_some())
}

/// The lane under the return from one height to another. It changes sides at the bend.
fn under_the_return(from: f64, to: f64) -> Vec<[f64; 2]> {
    let mut lane = vec![[RETURN, from]];
    if to <= -170.875 {
        lane.extend([[RETURN, -169.875], [BEND, -170.875], [BEND, to]]);
    } else {
        lane.push([RETURN, to]);
    }
    lane
}

/// Whoever comes to a place by the arch or the gate, or goes from it, keeps to the way through, to
/// the aisle and to the lane under the return, where nobody waits. The straight way that the
/// streets give them leads over the places of others.
///
/// Returns which part of `path` that is, and how it runs from its outer end to the place. `None`
/// if the walk uses neither, and then it is one by the mouth or from the street as before.
pub(super) fn from_an_opening(
    from: Point,
    path: &[Point],
    leaving: bool,
) -> Option<(usize, usize, Vec<Point>)> {
    // The straight way turns at the corners of the openings, and those bends go too.
    let within = |p: &Point| {
        inside(*p, true)
            || inside(*p, false)
            || CORNERS
                .iter()
                .any(|&[x0, z0, x1, z1]| (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.z))
    };
    // From the outer end to the place, whether one comes or goes.
    let whole: Vec<Point> = if leaving {
        path.iter().rev().copied().chain([from]).collect()
    } else {
        std::iter::once(from).chain(path.iter().copied()).collect()
    };
    let place = *whole.last()?;
    let west = place.x < 34.45;
    let door = |k: usize| Door::first(whole[k..].iter().copied());
    // The street nearest to a place can lie across a wall from it. The way there from the yard leads
    // in by the gate, out to the square and in again. Whoever is in stays in.
    let first = whole.iter().position(within);
    let first = first.and_then(|k| k.checked_sub(1));
    let first = first.filter(|&k| door(k).is_some_and(|door| door != Door::Mouth));
    let last = || whole[..path.len()].iter().rposition(|p| !within(p));
    let k = first.or_else(last).unwrap_or(0);
    let (at, door) = (whole[k], door(k)?);
    let (start, end) = if leaving {
        (0, path.len() - 1 - k)
    } else {
        (k, path.len())
    };
    let in_the_porch = inside(at, false) && (35.15..39.95).contains(&at.x);
    let same_side = if west { at.x < 35.15 } else { in_the_porch };

    // One need not go out to the line of the way first, unless one would come slanting in over
    // those who stand beside the opening.
    let outside = |opening: [f64; 2], before: [f64; 2]| {
        let [dx, dz] = [at.x - opening[0], at.z - opening[1]].map(f64::abs);
        if dz <= 0.6 * dx || dx.hypot(dz) < 1.2 {
            vec![opening]
        } else {
            vec![before, opening]
        }
    };
    let mut way = match door {
        // Round the end of the wall it is nearer than through the porch.
        Door::Mouth if west => {
            let mut way = vec![[34.375, -162.875], [33.625, -163.875]];
            way.extend(under_the_return(-165.0, place.z));
            way
        }
        Door::Mouth => return None,
        Door::Arch | Door::Gate if same_side => return None,
        Door::Gate if at.x >= 39.95 => outside(GATE, YARD),
        Door::Arch if at.x < 34.45 && inside(at, true) => {
            let mut way = under_the_return(ARCH[1], at.z);
            way.reverse();
            way.push(ARCH);
            way
        }
        Door::Arch if at.x <= 35.15 => outside(ARCH, SQUARE),
        Door::Arch | Door::Gate => vec![[MIDDLE, at.z]],
    };
    if door != Door::Mouth {
        way.push(CROSSING);
        if west {
            way.push(ARCH);
            way.extend(under_the_return(ARCH[1], place.z));
        } else {
            way.push([MIDDLE, place.z]);
        }
    }
    let walk = |way: &[[f64; 2]]| {
        let mut walk = vec![at];
        walk.extend(way.iter().map(|&[x, z]| on_floor(x, z)));
        walk.push(place);
        walk.dedup_by(|b, a| a.distance(*b) <= 0.01);
        walk
    };
    let mut branch = walk(&way);
    // The streets lead straight over the places. By the aisle it can be nearer to go round the end
    // of the wall and in by the mouth.
    if !west && !within(&at) {
        let mut round = if door == Door::Gate {
            vec![[41.125, -162.875], [39.375, -162.875]]
        } else {
            // From the south past those who stand under the return, and not over them.
            let mut round = vec![[33.625, -163.875], [34.375, -162.875]];
            if at.z < -166.80 {
                round.insert(0, [OUTER, -166.80]);
            }
            round.extend([[35.125, -162.875], [35.625, -163.125]]);
            round
        };
        if door == Door::Gate {
            round.push([37.75, -163.125]);
            if place.z < -165.80 {
                round.push([MIDDLE, -165.80]);
            }
        } else if place.z <= -165.25 {
            round.extend([[36.125, -164.875], [MIDDLE, -165.125]]);
        } else {
            round.push([MIDDLE, -163.125]);
        }
        round.push([MIDDLE, place.z]);
        let round = walk(&round);
        let length = |walk: &[Point]| -> f64 { walk.windows(2).map(|p| p[0].distance(p[1])).sum() };
        if length(&round) < length(&branch) {
            branch = round;
        }
    }
    Some((start, end, branch))
}

// Inspect just the next leg. A street point outside the room is left to
// the street. Once on a guided aisle the remaining turns stay put.
pub(super) fn legacy(from: Point, path: &[Point]) -> bool {
    let (Some(&next), Some(&place)) = (path.first(), path.last()) else {
        return false;
    };
    let west = place.x < 34.45;
    if !inside(place, west) {
        return false;
    }
    // A saved walk to the outer row may still include a round trip
    // through the other entrance. Catch it at the street turn, before
    // reaching the gate, and only while that trip is still ahead.
    if west && outer_turn(next) && path.iter().take(7).any(loop_end) {
        return true;
    }
    if !inside(next, west) {
        return false;
    }
    if next == place {
        return place.z <= -166.0
            && (from.z - place.z).abs() > 0.75
            && (from.x - place.x).abs() > 0.1
            && from.distance(place) >= 1.5;
    }
    // The former lane approached via the inner blind end or the node
    // under the outer stair. Ignore the bends of an already accepted walk.
    if west {
        (33.45..33.85).contains(&next.x)
    } else {
        (35.30..36.08).contains(&next.x) && (-167.50..-164.75).contains(&next.z)
    }
}

// The western stair has its own access to the street. A nearest-node
// connection via the blind end under the inner roof would turn around
// inside the crowd and walk straight back out. Keep the actual errand.
pub(super) fn western_join(path: &[Point], leaving: bool) -> Option<usize> {
    let at_street = |p: &Point| {
        (p.y - WALK_Y).abs() <= 0.2
            && (29.0..=33.15).contains(&p.x)
            && (-169.50..=-164.80).contains(&p.z)
    };
    if leaving {
        let turn = path.iter().position(loop_end)?;
        path.iter()
            .enumerate()
            .skip(turn + 1)
            .find(|(_, p)| at_street(p))
            .map(|(i, _)| i)
    } else {
        let turn = path.iter().rposition(loop_end)?;
        path[..turn].iter().rposition(at_street)
    }
}

fn loop_end(p: &Point) -> bool {
    inside(*p, false) && p.z <= -166.8
}

// The opposite end of the same public street can already be ahead
// of the waiting row. If walking back to its first intermediate point
// would reverse the walk, join the next stretch from the side. Never
// step past a destination, door or corner on the far side of the wall.
pub(super) fn forward_exit(
    nav: &NavData,
    seat: Point,
    path: &mut Vec<Point>,
    turn: usize,
    feet: &[Point],
) -> bool {
    let pick = path[turn];
    let Some(&next) = path.get(turn + 1) else {
        return false;
    };
    if !outer_turn(pick)
        || (next.y - WALK_Y).abs() > 0.2
        || !(28.5..31.0).contains(&next.x)
        || !(-170.5..-167.5).contains(&next.z)
        || (pick - seat).dot(next - pick) >= 0.
    {
        return false;
    }

    // Only the two intermediate points on the link from the shelter
    // mouth. Allow the lateral offset already chosen by the street.
    let route = [seat, next];
    if clearance(&route, feet) < 2. * nav.grid().agent_radius_m || !clear(nav, &route) {
        return false;
    }
    let keep = usize::from(path.first() == Some(&seat));
    path.drain(keep..=turn);
    true
}

fn outer_turn(p: Point) -> bool {
    (p.y - WALK_Y).abs() <= 0.2 && (31.3..32.1).contains(&p.x) && (-166.9..-166.0).contains(&p.z)
}

// A side entrance is a pair of authored bends down the centre of
// the porch. No normal street link or address follows this line.
// Once in it, or leaving a loaded overlap, keep going.
pub(super) fn entering(from: Point, path: &[Point]) -> bool {
    let [turn, along, ..] = path else {
        return false;
    };
    turn.x == MIDDLE
        && along.x == MIDDLE
        && turn.y == WALK_Y
        && along.y == WALK_Y
        && (from.y - WALK_Y).abs() <= 0.2
        && (-175.70..=-166.).contains(&turn.z)
        && (-175.70..=-163.).contains(&along.z)
        && (turn.z - along.z).abs() > 0.25
        && (from.z - turn.z).abs() < 0.40
        && (0.46..=1.15).contains(&(from.x - MIDDLE).abs())
}

fn on_floor(x: f64, z: f64) -> Point {
    Point::new(x, WALK_Y, z)
}

fn clearance(route: &[Point], feet: &[Point]) -> f64 {
    let mut best = f64::INFINITY;
    for pair in route.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let d = b - a;
        for &p in feet {
            let t = ((p - a).dot(d) / d.length_squared().max(1e-10)).clamp(0., 1.);
            // A legacy pair can already overlap. Allow the outward step.
            if t == 0. && a == route[0] && b.distance_squared(p) > a.distance_squared(p) {
                continue;
            }
            best = best.min((a + d * t).distance_squared(p));
        }
    }
    best.sqrt()
}

fn clear(nav: &NavData, route: &[Point]) -> bool {
    route.windows(2).all(|s| {
        nav.segment_walkable_exact(s[0], s[1])
            && clear_of_goods(s[0], s[1], nav.grid().agent_radius_m)
    })
}

// Preserve the straight passage when it is free. Probe the side of the
// opening and a slightly earlier turn into the bay only when necessary.
// An already crowded exit must still let the occupant start moving.
pub(super) fn around_people(nav: &NavData, branch: &mut Vec<Point>, feet: &[Point], west: bool) {
    let width = nav.grid().agent_radius_m * 2.;
    if feet.is_empty() || clearance(branch, feet) >= width {
        return;
    }
    let a = branch[0];
    let b = *branch.last().unwrap();
    let mut best = clearance(branch, feet);
    let mut try_bends = |via: &[Point]| -> bool {
        let mut path = vec![a];
        for &p in via.iter().chain([&b]) {
            if path.last().unwrap().distance(p) > 0.01 {
                path.push(p);
            }
        }
        let room = clearance(&path, feet);
        if room > best + 1e-6 && clear(nav, &path) {
            best = room;
            *branch = path;
            return room >= width;
        }
        false
    };
    if west {
        // Use the outside edge for the far two bays if the central bend
        // is occupied. No shortcut through the intervening wall.
        if a.x < 32. || b.x < 33. {
            try_bends(&[on_floor(31.825, a.z), on_floor(31.825, b.z)]);
        }
        return;
    }
    if inside(a, false) {
        // In the old cluster there may already be somebody behind us,
        // with another immediately beside the goods. Walk along the
        // open face before crossing the corner, then return to the
        // middle rather than cutting down the occupied row.
        let (x, z, _, _) = BASKETS[0];
        let (x, z) = (x as f64, z as f64);
        if (z..=z + 1.5).contains(&a.z) && a.x < x + 0.75 && b.z <= z {
            let mut turns = vec![
                on_floor(a.x, z + 0.79),
                on_floor(a.x.max(x + 0.425), z + 0.79),
                on_floor(x + 0.785, z + 0.19),
            ];
            if b.x < MIDDLE && try_bends(&turns) {
                return;
            }
            turns.extend([on_floor(MIDDLE, z + 0.19), on_floor(MIDDLE, b.z)]);
            if try_bends(&turns) {
                return;
            }
        }
        try_bends(&[on_floor(MIDDLE, a.z), on_floor(MIDDLE, b.z)]);
        return;
    }

    // The arch is wider than the middle aisle. A turn at its lip can
    // pass a visitor without passing through the people along either side.
    let straight = &[
        on_floor(37.75, -163.125),
        on_floor(37.75, -165.10),
        on_floor(MIDDLE, -165.80),
    ][..];
    let around = &[
        on_floor(37.40, -163.125),
        on_floor(38.36, -163.75),
        on_floor(38.30, -165.925),
        on_floor(MIDDLE, -166.025),
    ][..];
    let near = &[on_floor(36.125, -164.875), on_floor(MIDDLE, -165.125)][..];
    for mouth in [near, straight, around] {
        for advance in [0., 0.50, -0.50] {
            let z = b.z + advance;
            if z > mouth.last().unwrap().z || z < -176.0 {
                continue;
            }
            let mut turns = mouth.to_vec();
            turns.push(on_floor(MIDDLE, z));
            turns.push(on_floor(b.x, z));
            if try_bends(&turns) {
                return;
            }
        }
    }
}

// A long clear line can still collect several successive sideways
// pushes during simultaneous arrivals. In an occupied row pass the
// aisle turns in order, instead of aiming straight at the far end.
pub(super) fn past_bays(branch: &mut Vec<Point>, feet: &[Point]) {
    if !feet
        .iter()
        .any(|q| (q.x - MIDDLE).abs() <= 1.25 && q.z < -166.0)
    {
        return;
    }
    for i in (1..branch.len()).rev() {
        let (a, b) = (branch[i - 1], branch[i]);
        if a.x != MIDDLE || b.x != MIDDLE || (a.z - b.z).abs() <= 2.5 {
            continue;
        }
        let mut turns: Vec<_> = GROUND
            .aisle_xz
            .iter()
            .copied()
            .filter(|&[_, z]| z > a.z.min(b.z) + 0.35 && z < a.z.max(b.z) - 0.35)
            .map(|[x, z]| on_floor(x, z))
            .collect();
        if a.z < b.z {
            turns.reverse();
        }
        branch.splice(i..i, turns);
    }
}

// The southern street is outside the return. A diagonal from the
// porch corner to that street can cut across the two outer waiting
// places. Keep both street points, and only bend this crossing if used.
pub(super) const OUTER: f64 = 31.80;
pub(super) fn past_return(nav: &NavData, from: Point, path: &mut Vec<Point>, feet: &[Point]) {
    if !feet.iter().any(|q| inside(*q, true)) {
        return;
    }
    let mut a = from;
    for i in 0..path.len() {
        let b = path[i];
        if (32.0..34.45).contains(&a.x)
            && (-165.25..-162.0).contains(&a.z)
            && (31.0..31.9).contains(&b.x)
            && (-178.0..-171.0).contains(&b.z)
            && (a.y - WALK_Y).abs() <= 0.2
            && (b.y - WALK_Y).abs() <= 0.2
        {
            let width = 2. * nav.grid().agent_radius_m;
            let bends = [on_floor(OUTER, -166.80), on_floor(OUTER, -170.625)];
            let route = [a, bends[0], bends[1], b];
            if clearance(&[a, b], feet) < width
                && clearance(&route, feet) >= width
                && clear(nav, &route)
            {
                path.splice(i..i, bends);
            }
            return;
        }
        // End at the first street beyond the two approaches.
        if !(31.0..40.0).contains(&b.x) || !(-177.0..-161.0).contains(&b.z) {
            break;
        }
        a = b;
    }
}

// Where the street clips the stair foot, come from the western half of
// the same opening if the direct segment would skim a person at the bend.
pub(super) fn mouth(nav: &NavData, from: Point, path: &mut Vec<Point>, feet: &[Point]) {
    if !feet
        .iter()
        .any(|q| (36.0..39.3).contains(&q.x) && (-161.9..-157.).contains(&q.z))
    {
        return;
    }
    let mut a = from;
    for i in 0..path.len() {
        let b = path[i];
        if (34.0..41.).contains(&a.x)
            && (34.0..41.).contains(&b.x)
            && a.z.min(b.z) >= -163.5
            && a.z.max(b.z) < -155.
            && clearance(&[a, b], feet) < 2. * nav.grid().agent_radius_m
        {
            let turn = on_floor(37.35, -158.1);
            let low = on_floor(37.35, -160.2);
            let bends = if a.z > b.z { [turn, low] } else { [low, turn] };
            let mut j = i;
            let near_foot = |q: Point| q.z >= -160.2 && q.z <= -158.1 && q.x >= 35. && q.x < 39.;
            if i > 0 && near_foot(a) {
                a = if i == 1 { from } else { path[i - 2] };
            }
            let start = if i > 0 && near_foot(path[i - 1]) {
                i - 1
            } else {
                i
            };
            if i + 1 < path.len() && near_foot(b) {
                j += 1;
            }
            let end = path[j];
            if a.z.max(end.z) >= turn.z && a.z.min(end.z) <= low.z {
                let route = [a, bends[0], bends[1], end];
                if clear(nav, &route) && clearance(&route, feet) >= 2. * nav.grid().agent_radius_m {
                    path.splice(start..j, bends);
                }
            }
            return;
        }
        a = b;
    }
}
