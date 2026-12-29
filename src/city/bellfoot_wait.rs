//! Goods along the posted wall. `bell_square::stand` has the solids of the two
//! baskets and the crate. Shelter walks keep clear of their visible feet.
mod aisles;
use bevy::prelude::Vec3;

pub(super) const CRATE_CENTER: Vec3 = Vec3::new(35.55, 0.32, -172.65);
pub(super) const CRATE_SIZE: Vec3 = Vec3::new(0.7, 0.64, 0.5);
pub(super) const BASKETS: [(f32, f32, f32, f32); 2] = [
    (35.15 + 0.55, -170.0, 0.34, 0.42),
    (35.15 + 0.5, -171.1, 0.30, 0.36),
];

use cathedral_sim::{
    NavData, Vec3 as Point, WALK_Y,
    nav::LocalPathBudget,
    weather::{WaitingGround, WaitingLeg},
};

/// Keep all eighteen original reservation indices. These offsets fill gaps
/// beside the goods and under the return when the other approaches are busy.
/// None of them is on the way from the arch to the gate (`aisles::THROUGH`).
pub(super) static GROUND: WaitingGround = WaitingGround {
    covered,
    standing_room,
    lead: Some(lead),
    legacy: aisles::legacy,
    entering: aisles::entering,
    clear: clear_of_goods,
    alternate_xz: &[
        [33.93, -166.625],
        [32.625, -174.90],
        [33.93, -169.875],
        [38.25, -166.75],
        [38.25, -174.20],
        [38.25, -170.3125],
        [38.25, -171.625],
        [38.25, -172.90],
        [36.78, -170.40],
        [35.625, -167.125],
        [35.875, -165.625],
        [36.825, -164.25],
    ],
    entry_nodes: &[563, 566],
    entrance: |p| if p.x < 34.45 { 565 } else { 563 },
    aisle_xz: &[
        [37.50, -167.125],
        [37.50, -169.625],
        [37.50, -171.625],
        [37.50, -173.625],
    ],
};

fn covered(p: Point) -> bool {
    super::walk_rain_surface(p.x as f32, p.z as f32).is_some_and(|(y, material)| {
        material != crate::weather::CoverMaterial::Open && (p.y as f32) < y - 0.15
    })
}

const MIDDLE: f64 = 37.50;
const RETURN: f64 = 33.21;
const BEND: f64 = 33.375;

/// The two sides of the porch have different circulation. Reserve the
/// mouth and its splayed turn under the stairs, a way to the baskets, and
/// the way through from the arch to the gate.
/// The outer row changes sides behind the last bend. Check *head* cover
/// at the edges too: the strip of daylight between stair and roof is real.
fn standing_room(p: Point, margin: f64) -> bool {
    let (x, z) = (p.x, p.z);
    // Reserve the settling allowance at the basket as well as at the eaves.
    // Once the person has stopped, measure the actual body instead.
    let slack = 0.45 - margin;
    let in_row = if x < 35.15 {
        (x >= RETURN + 0.64 - slack && x < 34.0)
            || (x <= BEND - 0.70 + slack && z <= -171.25 + slack)
    } else if x < MIDDLE {
        x >= 35.50
            && x <= MIDDLE - 0.64 + slack
            && (x <= 36.325 + slack || z < -170.0 + slack || z > -165.25 - slack)
    } else {
        x >= MIDDLE + 0.70 - slack
            && z <= -166.725 + slack
            && x <= if z <= -175.20 { 38.70 } else { 38.27 + slack }
    };
    if !in_row
        || !(-176.0..=-163.32).contains(&z)
        || x < 32.15
        || !clear_of_goods(p, p, margin)
        || !aisles::off_the_way(p, slack)
    {
        return false;
    }
    // Within these rows the eaves are straight. The east row stays on
    // the porch side of the slit until it is under the broad top landing.
    [-margin, margin].into_iter().all(|dx| {
        [-margin, margin]
            .into_iter()
            .all(|dz| covered(Point::new(x + dx, p.y + 0.8, z + dz)))
    })
}

/// Both directions share the same bends. Keep the public street route up
/// to the entrance. Only replace its connector inside the waiting area.
fn lead(
    nav: &NavData,
    from: Point,
    path: &mut Vec<Point>,
    leg: WaitingLeg,
    feet: &[Point],
) -> bool {
    let Some(&next) = path.first() else {
        return true;
    };
    let leaving = leg == WaitingLeg::Leaving;
    let place = if leaving { from } else { *path.last().unwrap() };
    let west = place.x < 34.45;
    let inside = |p| aisles::inside(p, west);
    if !inside(place) || (leg == WaitingLeg::Resuming && !aisles::legacy(from, path)) {
        return true;
    }

    // Whoever was pushed may start a few centimetres inside a basket clearance.
    // Escape towards the mouth before turning across the basket's face.
    let radius = nav.grid().agent_radius_m;
    let (bx, bz, br, _) = BASKETS[0];
    let recovery = if from.z >= bz as f64
        && from.distance(Point::new(bx as f64, WALK_Y, bz as f64)) < br as f64 + radius
    {
        Point::new(from.x, WALK_Y, bz as f64 + br as f64 + radius + 0.1)
    } else {
        from
    };

    // Only splice the local part after all its segments have passed.
    // Local resident routes include their starting point, street walks do not.
    let opening = aisles::from_an_opening(recovery, path, leaving);
    let west_join = west.then(|| aisles::western_join(path, leaving)).flatten();
    if leaving
        && opening.is_none()
        && let Some(i) = west_join
        && aisles::forward_exit(nav, from, path, i, feet)
    {
        return true;
    }
    let (start, end, mut branch) =
        opening.unwrap_or_else(|| connector(nav, from, recovery, path, west_join, leaving, feet));
    // Something may stand between where the street leaves them and the first turn.
    if branch.len() > 1
        && !nav.segment_walkable_exact(branch[0], branch[1])
        && let Some(round) = nav.local_route(branch[0], branch[1], LocalPathBudget::VISIT)
    {
        branch.splice(..2, round.points);
    }
    aisles::past_bays(&mut branch, feet);
    if leaving {
        branch.reverse();
    }
    if recovery != from && start == 0 {
        branch.insert(0, from);
    }
    if !branch.windows(2).all(|pair| {
        nav.segment_walkable_exact(pair[0], pair[1]) && clear_of_goods(pair[0], pair[1], radius)
    }) {
        // By the arch or the gate the streets themselves have a way that is free of the walls.
        // Rather that one than nobody getting in or out.
        return aisles::by_an_opening(from, path);
    }
    if leaving {
        branch.pop();
    }
    if !branch.is_empty() && (next != from || start != 0) {
        branch.remove(0);
    }
    path.splice(start..end, branch);
    aisles::mouth(nav, from, path, feet);
    if leaving {
        aisles::past_return(nav, from, path, feet);
    }
    true
}

/// The part of a walk by the mouth, or from the street to the lane under the return, that is laid
/// again, and how it runs from its outer end to the place.
fn connector(
    nav: &NavData,
    from: Point,
    recovery: Point,
    path: &[Point],
    west_join: Option<usize>,
    leaving: bool,
    feet: &[Point],
) -> (usize, usize, Vec<Point>) {
    let radius = nav.grid().agent_radius_m;
    let place = if leaving {
        recovery
    } else {
        *path.last().unwrap()
    };
    let west = place.x < 34.45;
    let inside = |p| aisles::inside(p, west);
    let (start, end, at) = if leaving {
        let i = west_join
            .or_else(|| path.iter().position(|&p| !inside(p)))
            .unwrap_or(path.len() - 1);
        (0, i, path[i])
    } else if inside(from) {
        (0, path.len(), recovery)
    } else {
        let i = west_join
            .or_else(|| path.iter().rposition(|&p| !inside(p)))
            .map_or(0, |k| k + 1);
        (i, path.len(), if i > 0 { path[i - 1] } else { recovery })
    };
    let mut branch = vec![at];
    let mut add = |x, z| {
        let q = Point::new(x, WALK_Y, z);
        if branch.last().unwrap().distance(q) > 0.01 {
            branch.push(q);
        }
    };
    // Let a local correction of a bad old stop take a short, free step.
    let short = ((inside(at) && at.distance(place) < 1.5)
        || (!west && !feet.is_empty() && place.z > -166.0 && at.distance(place) < 3.2))
        && nav.segment_walkable_exact(at, place)
        && clear_of_goods(at, place, radius);
    if !short && west {
        if at.x < 31.9 && place.x < RETURN {
            // West street: approach the exposed row side-on.
            add(31.825, place.z);
        } else {
            // Under the return the row changes sides behind the bend.
            let lane = |z| if z <= -170.875 { BEND } else { RETURN };
            // A street bend beyond the back of the stair already leads
            // away from the mouth. Join on that side of the occupied row.
            if at.x < 31.9 && at.z <= -169.875 {
                add(aisles::OUTER, -169.60);
            } else {
                add(lane(at.z), at.z.min(-165.0));
            }
            if at.z >= -169.875 && place.z <= -170.875 {
                add(RETURN, -169.875);
                add(BEND, -170.875);
            } else if at.x >= 31.9 && at.z <= -170.875 && place.z >= -169.875 {
                add(BEND, -170.875);
                add(RETURN, -169.875);
            }
            add(lane(place.z), place.z);
        }
    } else if !short {
        if inside(at) {
            add(MIDDLE, at.z);
        } else if at.x < 36.25 && place.z <= -165.25 {
            add(36.125, -164.875);
            add(MIDDLE, -165.125);
        } else {
            add(MIDDLE, -163.125);
        }
        // Turn at this bay. An early diagonal brushes the person in the
        // preceding bay, particularly at the back below the light slit.
        add(MIDDLE, place.z);
    }

    branch.push(place);
    aisles::around_people(nav, &mut branch, feet, west);
    (start, end, branch)
}

/// Sweep the visitor's radius against the two baskets and the square corners
/// of the crate. The baked street already accounts for the porch and stairs.
fn clear_of_goods(a: Point, b: Point, radius: f64) -> bool {
    if a.z.min(b.z) > -169. || a.x.min(b.x) > 37. || a.x.max(b.x) < 34. || a.z.max(b.z) < -174. {
        return true;
    }
    let dx = b.x - a.x;
    let dz = b.z - a.z;
    let len2 = dx * dx + dz * dz;
    for (x, z, r, _) in BASKETS {
        let (x, z) = (x as f64 - a.x, z as f64 - a.z);
        let t = if len2 > 0. {
            ((x * dx + z * dz) / len2).clamp(0., 1.)
        } else {
            0.
        };
        let limit = (r as f64 + radius).powi(2);
        // A legacy stop can be a couple of centimetres inside the new
        // clearance. Allow a strictly outward first segment only.
        if t == 0. && len2 > 0. && (x - dx).powi(2) + (z - dz).powi(2) >= limit {
            continue;
        }
        if (x - t * dx).powi(2) + (z - t * dz).powi(2) < limit {
            return false;
        }
    }
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    let mut inside = true;
    let mut escape = false;
    let mut margin = f64::INFINITY;
    for (origin, dir, centre, size) in [
        (a.x, dx, CRATE_CENTER.x, CRATE_SIZE.x),
        (a.z, dz, CRATE_CENTER.z, CRATE_SIZE.z),
    ] {
        let centre = centre as f64 - origin;
        let extent = (size as f64) * 0.5 + radius;
        inside &= centre.abs() <= extent;
        let gap = extent - centre.abs();
        if gap < margin {
            margin = gap;
            escape = dir * centre <= 0. && (dir - centre).abs() > extent;
        }
        if dir.abs() < 1e-10 {
            if centre.abs() > extent {
                return true;
            }
        } else {
            let enter = (centre - extent) / dir;
            let exit = (centre + extent) / dir;
            t0 = t0.max(enter.min(exit));
            t1 = t1.min(enter.max(exit));
        }
    }
    // A prior save may start within the newly moved box. Permit an
    // immediate retreat through the near face, never a through path.
    t0 > t1 || (inside && escape)
}

pub(crate) fn configure_waiting_ground(
    map: &mut cathedral_sim::weather::ShelterMap,
) -> Result<(), cathedral_sim::weather::ShelterError> {
    map.bind_waiting_ground("bellfoot_passage", &GROUND)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec2;
    use bevy::math::Vec3Swizzles;

    #[test]
    fn bellfoot_goods_rest_along_the_wall_beyond_the_four_weather_approaches() {
        let c = CRATE_CENTER;
        let half = CRATE_SIZE * 0.5;
        let low = c - half;
        let high = c + half;
        // The porch flags run from -0.03 through +0.05, as under the baskets.
        assert!((-0.03..=0.05).contains(&low.y));
        assert!(low.x > 35.15 && high.x < 36.0 && low.z > -176.5 && high.z < -163.5);
        let distance = |p: Vec2| p.distance(p.clamp(low.xz(), high.xz()));
        for (x, z, r, _) in BASKETS {
            assert!(distance(Vec2::new(x, z)) - r > 0.99);
        }
        let nav = cathedral_sim::NavData::from_parts(
            include_str!("../../assets/world/navigation.json"),
            include_bytes!("../../assets/world/navigation.bin"),
        )
        .unwrap();
        for spot in &nav.resident_places().shelter_spots {
            assert!(distance(Vec2::new(spot.spot.xz[0] as f32, spot.spot.xz[1] as f32)) > 1.0);
        }
        for spot in nav.resident_places().patches.iter().flat_map(|p| &p.spots) {
            assert!(distance(Vec2::new(spot.xz[0] as f32, spot.xz[1] as f32)) > 1.0);
        }
        // Last legs saved in the continuing downpour. The former box cut all four.
        let node = nav.node_xz(562);
        let start = Vec2::new(node[0] as f32, node[1] as f32);
        for (x, z) in [
            (35.6609, -169.3288),
            (36.1301, -169.0143),
            (35.6500, -169.4752),
            (35.8555, -169.4570),
        ] {
            let end = Vec2::new(x, z);
            for (a, b) in [(start, end), (end, start)] {
                let t = (-168.36 - a.y) / (b.y - a.y);
                let crossing = a.lerp(b, t);
                assert!((0.0..1.0).contains(&t) && (35.35..=36.05).contains(&crossing.x));
                assert!(distance(crossing) > 2.9 && a.y.min(b.y) - high.z > 2.9);
            }
        }
    }
}

#[cfg(test)]
mod shelter_checks {
    mod openings;
    mod rows;
    use super::*;
    use crate::weather::PrecipitationOcclusionMap;
    use cathedral_sim::{NavData, ShelterMap, WALK_Y};

    fn point([x, z]: [f64; 2]) -> Point {
        Point::new(x, WALK_Y, z)
    }
    fn nav() -> NavData {
        NavData::from_parts(
            include_str!("../../assets/world/navigation.json"),
            include_bytes!("../../assets/world/navigation.bin"),
        )
        .unwrap()
    }

    #[test]
    fn bellfoot_waiters_share_the_real_rain_surface_and_the_eighteen_slot_indices() {
        let map = PrecipitationOcclusionMap::default();
        let mut shelters =
            ShelterMap::from_json_str(include_str!("../../assets/world/shelters.json")).unwrap();
        let before = shelters.shelters().to_owned();
        let nav = nav();
        let fingerprint = |s: &ShelterMap| {
            cathedral_sim::checkpoint::geometry_fingerprint(
                Some(&nav),
                &cathedral_sim::AreaMap::default(),
                s,
            )
        };
        let old = fingerprint(&shelters);
        configure_waiting_ground(&mut shelters).unwrap();
        assert_eq!(fingerprint(&shelters), old);
        assert_eq!(before, shelters.shelters());
        let index = before
            .iter()
            .position(|s| s.id == "bellfoot_passage")
            .unwrap();
        assert_eq!(before[index].capacity, 18);
        for i in 0..before.len() {
            assert_eq!(shelters.waiting_ground(i).is_some(), i == index);
        }
        let all: Vec<_> = nav
            .resident_places()
            .shelter_spots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.shelter == before[index].id)
            .map(|(i, slot)| (i, slot.spot.position()))
            .collect();
        assert_eq!(all.len(), 18);
        let covered: Vec<_> = all
            .iter()
            .filter(|(_, p)| (GROUND.covered)(*p))
            .map(|&(i, _)| i)
            .collect();
        assert_eq!(covered, [0, 1, 4, 5, 6, 9, 10, 11, 13, 14, 15]);
        let mut points: Vec<_> = all
            .iter()
            .filter_map(|&(_, p)| (GROUND.covered)(p).then_some(p))
            .collect();
        // The old seven additional points remain valid checks on the geometry.
        // Some do not give a whole person enough room to wait.
        points.extend(
            [
                [32.625, -167.625],
                [36.625, -167.875],
                [38.625, -167.875],
                [36.625, -165.875],
                [38.625, -165.875],
                [36.625, -164.125],
                [38.625, -164.125],
            ]
            .map(point),
        );
        assert_eq!(points.len(), 18);
        for (i, &p) in points.iter().enumerate() {
            assert!(before[index].contains(p) && (GROUND.covered)(p));
            assert!(map.is_sheltered(p.as_vec3() + Vec3::Y * 0.65));
            assert!(nav.is_walkable(p.x, p.z));
            assert!(points[..i].iter().all(|other| p.distance(*other) >= 1.74));
            let (entry, lane) = if p.x < 35. {
                (566, 33.625)
            } else {
                (563, 37.625)
            };
            let a = nav.node_point(entry);
            let path = [a, point([lane, a.z]), point([lane, p.z]), p];
            for segment in path.windows(2) {
                for (u, v) in [(segment[0], segment[1]), (segment[1], segment[0])] {
                    assert!(nav.segment_walkable_exact(u, v), "{u:?} to {v:?}");
                    assert!((GROUND.clear)(u, v, nav.grid().agent_radius_m));
                    let d = v - u;
                    for &q in &points {
                        if q == p {
                            continue;
                        }
                        let t = ((q - u).dot(d) / d.length_squared().max(1e-10)).clamp(0., 1.);
                        assert!(q.distance(u + d * t) >= 0.99);
                    }
                }
            }
        }
        // Real nominal seeks in the same downpour, either side of the hem.
        for (x, z, expected) in [
            (32.627, -165.710, false),
            (33.180, -165.099, false),
            (33.918, -166.510, true),
            (35.661, -169.329, true),
            (32.15955, -169.39365, true),
            (32., -167., false),
            (38.2, -163.31, false),
            (38.2, -163.32, true),
            (33.25, -165.99, false),
            (33.25, -166., true),
        ] {
            let p = point([x, z]);
            assert_eq!((GROUND.covered)(p), expected);
            assert_eq!(map.is_sheltered(p.as_vec3() + Vec3::Y * 0.65), expected);
        }
        for y in [4.20, 4.21, 5.102, 9.612] {
            let p = Point::new(37.5, y, -167.);
            assert!(!(GROUND.covered)(p) && !map.is_sheltered(p.as_vec3()));
        }
    }

    #[test]
    fn the_goods_leave_a_real_aisle_and_a_way_out_of_an_old_stop() {
        let nav = nav();
        let r = nav.grid().agent_radius_m;
        let old = point([35.6608954, -169.3288171]);
        let centre = nav.node_point(562);
        assert!(!(GROUND.clear)(old, old, r));
        assert!((GROUND.clear)(old, centre, r));
        assert!(!(GROUND.clear)(centre, old, r));
        let centre_of_box = point([CRATE_CENTER.x as f64, CRATE_CENTER.z as f64]);
        let edge = centre_of_box + Point::X * 0.68;
        let outside = edge + Point::X;
        assert!(!(GROUND.clear)(edge, edge, r));
        assert!((GROUND.clear)(edge, outside, r));
        assert!(!(GROUND.clear)(outside, edge, r));
        assert!(!(GROUND.clear)(edge, centre_of_box - Point::X, r));
        for (x, z, rad, _) in BASKETS {
            let basket = point([x as f64, z as f64]);
            assert!(!(GROUND.clear)(basket - Point::Z, basket + Point::Z, r));
            let east = basket + Point::X * (rad as f64 + r + 0.001);
            assert!((GROUND.clear)(east, east, r));
        }
        let far = point([36.625, -175.625]);
        let turn = point([37.625, -169.625]);
        assert!(!(GROUND.clear)(centre, far, r));
        for (u, v) in [(centre, turn), (turn, far), (far, turn), (turn, centre)] {
            assert!((GROUND.clear)(u, v, r) && nav.segment_walkable_exact(u, v));
        }
    }
}
