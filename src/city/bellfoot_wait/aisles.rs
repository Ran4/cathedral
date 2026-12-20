//! Choose the short connection at the end of the existing street route.
//! None of these bends is an extra waiting place or a street graph node.
use super::*;

pub(super) fn inside(p: Point, west: bool) -> bool {
    (p.y - WALK_Y).abs() <= 0.2
        && p.z >= -176.5
        && if west {
            (31.90..34.45).contains(&p.x) && p.z <= -165.25
        } else {
            (35.15..39.95).contains(&p.x) && p.z <= -163.4
        }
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
