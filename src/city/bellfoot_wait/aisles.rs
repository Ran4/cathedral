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
    if !inside(place, west) || !inside(next, west) {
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
    let loop_end = |p: &Point| inside(*p, false) && p.z <= -166.8;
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
        // A previous guest can start in a group beside the baskets.
        // Leave through the near corner, keeping the goods on one side.
        let (x, z, _, _) = BASKETS[0];
        let (x, z) = (x as f64, z as f64);
        if a.z >= z
            && a.x < x + 0.75
            && b.z <= z
            && try_bends(&[
                on_floor(x + 0.425, z + 0.79),
                on_floor(x + 0.775, z + 0.30),
                on_floor(b.x, b.z.max(z - 0.1)),
            ])
        {
            return;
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
