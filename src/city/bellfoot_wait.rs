//! Goods along the posted wall. The two baskets and the crate are dressing,
//! not new street solids. Shelter walks must still respect their visible feet.
use bevy::prelude::Vec3;

pub(super) const CRATE_CENTER: Vec3 = Vec3::new(35.55, 0.32, -172.65);
pub(super) const CRATE_SIZE: Vec3 = Vec3::new(0.7, 0.64, 0.5);
pub(super) const BASKETS: [(f32, f32, f32, f32); 2] = [
    (35.15 + 0.55, -170.0, 0.34, 0.42),
    (35.15 + 0.5, -171.1, 0.30, 0.36),
];

use cathedral_sim::{Vec3 as Point, weather::WaitingGround};

/// These are continuations of the two standing rows, not new baked slots.
/// Keep the middle of the passage and the approach along the west wall open.
pub(super) static GROUND: WaitingGround = WaitingGround {
    covered: |p| {
        super::walk_rain_surface(p.x as f32, p.z as f32).is_some_and(|(y, material)| {
            material != crate::weather::CoverMaterial::Open && (p.y as f32) < y - 0.15
        })
    },
    clear: clear_of_goods,
    alternate_xz: &[
        [32.625, -167.625],
        [36.625, -167.875],
        [38.625, -167.875],
        [36.625, -165.875],
        [38.625, -165.875],
        [36.625, -164.125],
        [38.625, -164.125],
    ],
    entry_nodes: &[563, 566],
    aisle_xz: &[
        [37.625, -167.125],
        [37.625, -169.625],
        [37.625, -171.625],
        [37.625, -173.625],
    ],
};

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
        points.extend(GROUND.alternate_xz.iter().copied().map(point));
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
