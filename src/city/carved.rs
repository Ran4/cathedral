//! Houses that a room was cut out of after the streets were baked.
//!
//! The bake took every house for solid. `collision_footprints.json` has the whole plan of
//! each, and the net that people walk on goes round it. A room cut out of a house later is
//! for the player alone: the file and the net stay as they are, and nobody else walks in.
//! Every such house has a row here. Its solids are compared as if it were whole, and a new
//! export writes it whole. Everywhere else the city must still be what was baked, to the bit.

use super::{
    Building, CollisionWorld, add_footprint_colliders, building_verticals,
    drapers::{HALLS, ROOMS},
    plan, point_in_polygon, segment_distance_squared,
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

/// The row of a cloth hall, whose room lies as the house does.
macro_rules! hall {
    ($k:literal) => {
        Carved {
            house: HALLS[$k].house,
            free: &ROOMS[$k],
            by: Some(|at| HALLS[$k].of(at)),
        }
    };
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
    Carved {
        house: super::bell_square::HOUSE,
        free: &super::bell_square::OPEN,
        by: None,
    },
    Carved {
        house: super::hungry_ox::HOUSE,
        // The public room, and the passage to it from the front.
        free: &super::hungry_ox::OPEN,
        by: None,
    },
    // The open workshops of the glaziers, and the arches to them from Cinder Row (`fronts/works.rs`).
    Carved {
        house: "omb_f0143",
        free: &[
            [-76.45, 170.01, -72.59, 173.82],
            [-78.75, 167.92, -75.32, 171.33],
        ],
        by: None,
    },
    Carved {
        house: "omb_f0144",
        free: &[
            [-95.99, 157.15, -93.19, 161.04],
            [-96.34, 154.47, -93.69, 157.27],
        ],
        by: None,
    },
    Carved {
        house: "omb_f0145",
        free: &[
            [-97.09, 148.87, -94.43, 151.78],
            [-97.49, 145.90, -94.80, 149.00],
            [-97.86, 143.08, -95.21, 145.88],
        ],
        by: None,
    },
    Carved {
        house: super::maren::CHURCH,
        // The churchyard round the smaller church.
        free: &super::maren::GARTHS,
        by: None,
    },
    // The room behind the gate to Maren's Green.
    Carved {
        house: super::green::WAREHOUSE,
        free: &super::green::OPEN,
        by: Some(super::green::own),
    },
    // Along the front of each cloth hall.
    hall!(0),
    hall!(1),
    hall!(2),
    hall!(3),
    hall!(4),
    hall!(5),
];

/// What the bake had in the plan of one of these houses as well, with the box that comes after it
/// in the export: the old tower of Saint Maren's, and then the first of the parish towers. And a pier
/// of the Eel Bridge, which the city still has, within the warehouse of the Moorings, and then the
/// other.
const GONE: &[(&str, [[f32; 4]; 2])] = &[
    (
        super::maren::CHURCH,
        [
            [-162.75, -289.85, -154.25, -281.35],
            [70.25, 297.75, 76.75, 304.25],
        ],
    ),
    (
        super::green::WAREHOUSE,
        [
            [-249.125, -273.1, -247.875, -271.85],
            [-249.125, -243.35, -247.875, -242.1],
        ],
    ),
];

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

/// The solids of the level city with every carved house whole again, in the order of the
/// export. An error tells which row of the list is not true.
pub(super) fn as_baked(built: &CollisionWorld, carved: &[Carved]) -> Result<Footprints, String> {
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
        for &(_, [tower, next]) in GONE.iter().filter(|(house, _)| *house == name) {
            let ring = |[x0, z0, x1, z1]: [f32; 4]| vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
            let next = all.iter().position(|solid| *solid == ring(next));
            let next = next.ok_or_else(|| format!("nothing comes after the tower of {name}"))?;
            all.insert(next, ring(tower));
        }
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
        assert_eq!(as_baked(&carved, &list(ROOM)).unwrap(), baked);
        assert_ne!(
            as_baked(&carved, &[]).unwrap(),
            baked,
            "a room without a row"
        );

        // A cart that stands out in the lane is not of the house.
        let mut lane = shell;
        lane[3] = [-158.4, 2.0, -156.5, 4.0];
        assert_ne!(as_baked(&town(Some(&lane)), &list(ROOM)).unwrap(), baked);

        let fails = |own: Option<&[[f32; 4]]>, free| as_baked(&town(own), &list(free)).unwrap_err();
        assert!(fails(None, ROOM).contains("is whole"));
        assert!(fails(Some(&shell), &[[-157.8, -5.9, -155.0, 20.0]]).contains("is open at"));
        assert!(fails(Some(&shell), ROOM_AND_NONE).contains("has no room"));
        let nobody = [Carved {
            house: "nobody",
            free: ROOM,
            by: None,
        }];
        assert!(
            as_baked(&carved, &nobody)
                .unwrap_err()
                .contains("not in the plan")
        );
    }
}
