//! Houses with a room that only the player goes into.
//!
//! The net that people walk on is baked from what stops a body in `build_city`
//! (`collision_footprints.json`), and it goes round every house. A room that is cut out of a
//! house opens it to everybody when the streets are baked, unless the house has a row here.
//! Then its solids are compared as if it were whole, and an export writes it whole. Everywhere
//! else the city must still be what was baked, to the bit.

use super::{
    Building, CollisionWorld, add_footprint_colliders, building_verticals, plan, point_in_polygon,
    segment_distance_squared,
};
use crate::controller::{WALK_BAND_HI, WALK_BAND_LO};
use bevy::prelude::*;

pub(super) struct Carved {
    /// The id in the plan.
    pub house: &'static str,
    /// Where the house may be open now, as boxes [x0, z0, x1, z1] in the plan. It is solid
    /// in the rest of its plan, and what stands in the room stands within the old walls.
    pub free: &'static [[f32; 4]],
    /// How the boxes lie, if not along the axes of the plan: from a place in it to one in them.
    pub by: Option<fn(Vec2) -> Vec2>,
}

/// Add a row with the room, never before it: a row without a room fails.
pub(super) const CARVED: &[Carved] = &[
    Carved {
        house: "named_gaunt_house",
        // The wing to the street, the side of the lane, and the arcade to the yard.
        free: &[
            [-161.4, -15.9, -155.9, -5.9],
            [-157.8, -5.9, -155.9, 27.3],
            [-166.8, 26.1, -157.8, 27.3],
        ],
        by: None,
    },
    Carved {
        house: super::sluice::HOUSE,
        free: &super::sluice::OPEN,
        by: None,
    },
    // The room behind the gate to Maren's Green, until the next bake.
    Carved {
        house: super::green::WAREHOUSE,
        free: &super::green::OPEN,
        by: Some(super::green::own),
    },
];

/// What else stands within the plan of one of these houses, with the box that comes after it in the
/// export: a pier of the Eel Bridge within the warehouse of the Moorings, and then the other.
const GONE: &[(&str, [[f32; 4]; 2])] = &[(
    super::green::WAREHOUSE,
    [
        [-249.125, -273.1, -247.875, -271.85],
        [-249.125, -243.35, -247.875, -242.1],
    ],
)];

/// Glass and charcoal before the workshops of Cinder Row that have stood a little elsewhere since
/// the bake, by 17 cm at the most: the corners as they are, and as the bake had them. The list is
/// emptied before the next bake.
const MOVED: [[[f32; 8]; 2]; 9] = [
    [
        [
            -93.6274, 156.6408, -93.4293, 158.1264, -93.111, 158.0839, -93.3091, 156.5984,
        ],
        [
            -93.6286, 156.6402, -93.4303, 158.1271, -93.123, 158.0861, -93.3213, 156.5992,
        ],
    ],
    [
        [
            -94.752, 148.2277, -94.549, 149.7503, -94.2374, 149.7087, -94.4404, 148.1862,
        ],
        [
            -94.7703, 148.2211, -94.5661, 149.7531, -94.2674, 149.7133, -94.4717, 148.1813,
        ],
    ],
    [
        [
            -93.7664, 150.8517, -93.6132, 152.0005, -92.8205, 151.8948, -92.9737, 150.746,
        ],
        [
            -93.8404, 150.7929, -93.6996, 151.8492, -92.7957, 151.7287, -92.9366, 150.6724,
        ],
    ],
    [
        [
            -95.144, 145.274, -95.0025, 146.3354, -94.7229, 146.2982, -94.8644, 145.2367,
        ],
        [
            -95.1519, 145.2688, -95.0088, 146.3421, -94.7064, 146.3018, -94.8495, 145.2284,
        ],
    ],
    [
        [
            -95.5948, 142.5599, -95.5141, 143.1653, -95.3604, 143.1449, -95.4411, 142.5394,
        ],
        [
            -95.6425, 142.5613, -95.5611, 143.1721, -95.3516, 143.1441, -95.4331, 142.5334,
        ],
    ],
    [
        [
            -76.3085, 172.0126, -77.1875, 171.2115, -77.3738, 171.4158, -76.4948, 172.2169,
        ],
        [
            -76.3024, 172.0119, -77.1876, 171.2051, -77.3857, 171.4225, -76.5005, 172.2292,
        ],
    ],
    [
        [
            -87.5063, 137.4069, -87.6764, 136.1305, -88.4635, 136.2355, -88.2933, 137.5118,
        ],
        [
            -87.5505, 137.3179, -87.703, 136.1741, -88.45, 136.2737, -88.2975, 137.4175,
        ],
    ],
    [
        [
            -96.5719, 134.5561, -96.4229, 135.6732, -96.1664, 135.639, -96.3153, 134.5219,
        ],
        [
            -96.5731, 134.5562, -96.4241, 135.6739, -96.1605, 135.6387, -96.3095, 134.521,
        ],
    ],
    [
        [
            -96.79, 133.5762, -96.7094, 134.181, -96.5595, 134.161, -96.6402, 133.5562,
        ],
        [
            -96.8297, 133.5806, -96.7489, 134.1864, -96.5579, 134.1609, -96.6387, 133.5551,
        ],
    ],
];

/// The two walls of Bellfoot Passage. Only the player goes through the arch and the gate in them:
/// the rules for those who wait there for the rain to end know of one way in, by the mouth
/// (`bellfoot_wait.rs`).
const WALLED: [[f32; 4]; 2] = super::bell_square::PORCH_WALLS;

/// The solids that a standing body meets, as the export writes them.
pub(super) type Footprints = Vec<Vec<[f32; 2]>>;

/// Distance between the places in a house that are asked whether they are solid.
const GRAIN_M: f32 = 0.2;
/// What is so near a wall of the plan stands on it.
const ON_THE_WALL_M: f32 = 0.002;

pub(super) fn footprints(world: &CollisionWorld) -> Footprints {
    let solids = world.solid_footprints_in_band(WALK_BAND_LO, WALK_BAND_HI);
    let corners = |ring: Vec<Vec2>| ring.into_iter().map(|p| p.to_array()).collect();
    solids.into_iter().map(corners).collect()
}

/// The solids of the level city as the streets are baked round them, in the order of the export.
pub(super) fn exported(built: &CollisionWorld) -> Result<Footprints, String> {
    let mut all = as_baked(built, CARVED, &WALLED)?;
    for [now, then] in MOVED {
        let mut rings = all.iter_mut();
        let ring = rings.find(|ring| ring.iter().flatten().eq(&now));
        let ring = ring.ok_or_else(|| format!("nothing stands at {now:?}"))?;
        *ring = then.chunks_exact(2).map(|at| [at[0], at[1]]).collect();
    }
    Ok(all)
}

/// The solids with every carved house and these walls whole again. An error tells which row of
/// the lists is not true.
fn as_baked(
    built: &CollisionWorld,
    carved: &[Carved],
    walled: &[[f32; 4]],
) -> Result<Footprints, String> {
    let houses = plan::load().buildings;
    let mut all = footprints(built);
    for row in carved {
        let name = row.house;
        let at = houses.iter().position(|house| house.id == name);
        let at = at.ok_or_else(|| format!("{name} is not in the plan"))?;
        let plan = &houses[at].polygon;
        let whole = whole(&houses[at]);
        let (own, rest): (Footprints, _) = all.into_iter().partition(|ring| within(ring, plan));
        if own == whole {
            return Err(format!("{name} is whole: take its row away"));
        }
        measure(row, plan, &own)?;
        all = rest;
        // The houses come in the order of the plan, and some have no foot.
        let after = houses[..at].iter().rev().find_map(|house| {
            let foot = self::whole(house);
            let place = (!foot.is_empty()).then(|| all.windows(foot.len()).position(|w| w == foot));
            place.flatten().map(|place| place + foot.len())
        });
        let after = after.ok_or_else(|| format!("no house stands before {name}"))?;
        drop(all.splice(after..after, whole));
        for &(_, [pier, next]) in GONE.iter().filter(|(house, _)| *house == name) {
            let ring = |[x0, z0, x1, z1]: [f32; 4]| vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
            let next = all.iter().position(|solid| *solid == ring(next));
            let next = next.ok_or_else(|| format!("nothing comes after the pier in {name}"))?;
            all.insert(next, ring(pier));
        }
    }
    for wall in walled {
        let [x0, z0, x1, z1] = *wall;
        let whole = vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        let at = all.iter().position(|ring| within(ring, &whole));
        let at = at.ok_or_else(|| format!("nothing stands in the wall at {wall:?}"))?;
        all.retain(|ring| !within(ring, &whole));
        all.insert(at, whole);
    }
    Ok(all)
}

/// A house as the bake had it.
fn whole(house: &Building) -> Footprints {
    let mut world = CollisionWorld::default();
    let (base, eaves) = building_verticals(house);
    add_footprint_colliders(&mut world, &house.polygon, base, eaves);
    footprints(&world)
}

/// Does a solid stand within the walls of a house, or on them? Its sides are followed, for
/// one can cut across a corner of the yard though both its ends are in the house.
pub(super) fn within(ring: &[[f32; 2]], plan: &[[f32; 2]]) -> bool {
    let corners = || ring.iter().copied().map(Vec2::from_array);
    let mut sides = corners().zip(corners().cycle().skip(1));
    let walls = || plan.iter().zip(plan.iter().cycle().skip(1));
    let inside = |p: Vec2| {
        let beside = |(&a, &b): (&[f32; 2], &[f32; 2])| {
            segment_distance_squared(p, a.into(), b.into()) <= ON_THE_WALL_M * ON_THE_WALL_M
        };
        point_in_polygon(p, plan) || walls().any(beside)
    };
    // Most of the city is somewhere else.
    corners().all(inside)
        && sides.all(|(a, b)| {
            let steps = (a.distance(b) / GRAIN_M).ceil().max(1.0);
            (1..steps as usize).all(|k| inside(a.lerp(b, k as f32 / steps)))
        })
}

/// Outside its boxes the house is still solid, and in each of them there is room.
fn measure(row: &Carved, plan: &[[f32; 2]], own: &Footprints) -> Result<(), String> {
    let corners = || plan.iter().copied().map(Vec2::from_array);
    let low = corners().fold(Vec2::INFINITY, Vec2::min);
    let size = corners().fold(Vec2::NEG_INFINITY, Vec2::max) - low;
    let steps = (size / GRAIN_M).ceil().as_uvec2();
    let mut room = vec![false; row.free.len()];
    for i in 0..steps.x {
        for j in 0..steps.y {
            // Not on a round number, where two solids meet.
            let p = low + (UVec2::new(i, j).as_vec2() + vec2(0.5371, 0.4693)) * GRAIN_M;
            if !point_in_polygon(p, plan) || own.iter().any(|ring| point_in_polygon(p, ring)) {
                continue;
            }
            let q = row.by.map_or(p, |by| by(p));
            let mut allowed = false;
            for (room, &[x0, z0, x1, z1]) in room.iter_mut().zip(row.free) {
                if x0 <= q.x && q.x <= x1 && z0 <= q.y && q.y <= z1 {
                    *room = true;
                    allowed = true;
                }
            }
            if !allowed {
                return Err(format!("{} is open at {p}, outside its boxes", row.house));
            }
        }
    }
    match room.iter().position(|room| !room) {
        Some(k) => Err(format!("{} has no room in {:?}", row.house, row.free[k])),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUSE: &str = "named_gaunt_house";
    /// A room along the west wall of its yard, from corner to corner.
    const ROOM: &[[f32; 4]] = &[[-157.8, -5.9, -155.0, 26.1]];
    /// The same, and a box in the middle of the house where nothing is cut out.
    const ROOM_AND_NONE: &[[f32; 4]] = &[ROOM[0], [-140.0, 0.0, -138.0, 2.0]];

    /// Every house of the plan, the one with these solids in its place.
    fn town(own: Option<&[[f32; 4]]>) -> CollisionWorld {
        let mut world = CollisionWorld::default();
        for house in &plan::load().buildings {
            let (base, eaves) = building_verticals(house);
            match own.filter(|_| house.id == HOUSE) {
                Some(own) => {
                    for &[x0, z0, x1, z1] in own {
                        world.add_box(vec3(x0, base, z0), vec3(x1, eaves, z1));
                    }
                }
                None => add_footprint_colliders(&mut world, &house.polygon, base, eaves),
            }
        }
        world
    }

    #[test]
    fn a_carved_house_is_whole_again_and_nothing_else_is_forgiven() {
        let baked = footprints(&town(None));
        let list = |free| {
            [Carved {
                house: HOUSE,
                free,
                by: None,
            }]
        };
        // The two wings, the long side, and a cart in the room.
        let shell = [
            [-166.8, -15.9, -121.8, -5.9],
            [-155.0, -5.9, -121.8, 26.1],
            [-166.8, 26.1, -121.8, 32.1],
            [-156.5, 2.0, -155.2, 4.0],
        ];
        let carved = town(Some(&shell));
        assert_ne!(footprints(&carved), baked);
        assert_eq!(as_baked(&carved, &list(ROOM), &[]).unwrap(), baked);
        assert_ne!(
            as_baked(&carved, &[], &[]).unwrap(),
            baked,
            "a room without a row"
        );

        // A cart that stands out in the lane is not of the house.
        let mut lane = shell;
        lane[3] = [-158.4, 2.0, -156.5, 4.0];
        assert_ne!(
            as_baked(&town(Some(&lane)), &list(ROOM), &[]).unwrap(),
            baked
        );

        let fails =
            |own: Option<&[[f32; 4]]>, free| as_baked(&town(own), &list(free), &[]).unwrap_err();
        assert!(fails(None, ROOM).contains("is whole"));
        assert!(fails(Some(&shell), &[[-157.8, -5.9, -155.0, 20.0]]).contains("is open at"));
        assert!(fails(Some(&shell), ROOM_AND_NONE).contains("has no room"));
        let nobody = [Carved {
            house: "nobody",
            free: ROOM,
            by: None,
        }];
        assert!(
            as_baked(&carved, &nobody, &[])
                .unwrap_err()
                .contains("not in the plan")
        );
    }

    /// A wall with an opening is one wall again, and the post that stands across its end stays.
    #[test]
    fn a_wall_with_an_opening_is_one_wall_again() {
        const WALL: [f32; 4] = [0.0, 0.0, 1.0, 10.0];
        let post = [0.2, 9.8, 0.8, 10.2];
        let town = |boxes: &[[f32; 4]]| {
            let mut world = CollisionWorld::default();
            for &[x0, z0, x1, z1] in boxes {
                world.add_box(vec3(x0, 0.0, z0), vec3(x1, 3.0, z1));
            }
            world
        };
        let built = town(&[
            [5.0, 0.0, 6.0, 1.0],
            [0.0, 0.0, 1.0, 4.0],
            post,
            [0.0, 6.0, 1.0, 10.0],
        ]);
        let whole = town(&[[5.0, 0.0, 6.0, 1.0], WALL, post]);
        assert_eq!(as_baked(&built, &[], &[WALL]).unwrap(), footprints(&whole));
        let gone = as_baked(&town(&[post]), &[], &[WALL]);
        assert!(gone.unwrap_err().contains("nothing stands in the wall"));
    }
}
