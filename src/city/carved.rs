//! Houses with a room that only the player goes into.
//!
//! The net that people walk on is baked from what stops a body in `build_city`
//! (`collision_footprints.json`), and it goes round every house. A room that is cut out of a
//! house opens it to everybody when the streets are baked, unless the house has a row here.
//! Then its solids are compared as if it were whole, and an export writes it whole. Everywhere
//! else the city must still be what was baked, to the bit.

use super::{
    Building, CollisionWorld, add_footprint_colliders, building_verticals, fronts::works, hungry_ox,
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
    },
    Carved {
        house: super::sluice::HOUSE,
        free: &super::sluice::OPEN,
    },
    // The way out to the river, where none of the city has anything to do.
    Carved {
        house: super::gates::postern::TOWER,
        free: &super::gates::postern::OPEN,
    },
];

/// The solids that a standing body meets, as the export writes them.
pub(super) type Footprints = Vec<Vec<[f32; 2]>>;

/// Distance between the places in a house that are asked whether they are solid.
const GRAIN_M: f32 = 0.2;
/// What is so near a wall of the plan stands on it.
const ON_THE_WALL_M: f32 = 0.002;
/// A stool that was made again stands where it stood but for two centimetres.
const AS_GOOD_AS_M: f32 = 0.03;

pub(super) fn footprints(world: &CollisionWorld) -> Footprints {
    let solids = world.solid_footprints_in_band(WALK_BAND_LO, WALK_BAND_HI);
    let corners = |ring: Vec<Vec2>| ring.into_iter().map(|p| p.to_array()).collect();
    solids.into_iter().map(corners).collect()
}

/// The solids of the level city as the streets are baked round them, in the order of the export.
pub(super) fn exported(built: &CollisionWorld) -> Result<Footprints, String> {
    without_the_stair(as_baked(built, CARVED)?)
}

/// The Hungry Ox has its stair and eleven rooms where it was solid when the streets were baked. Nobody
/// gets from there to anything but the passage and the public room, and every wall and every bed of
/// them stands where the house was solid, so the streets need not be baked again.
fn without_the_stair(mut all: Footprints) -> Result<Footprints, String> {
    let then = footprints(&hungry_ox::baked_block());
    let now = footprints(&hungry_ox::block());
    if let Some(ring) = now.iter().find(|ring| !is_covered(ring, &then)) {
        return Err(format!("the Hungry Ox has a solid beside its old ones: {ring:?}"));
    }
    let at = all.windows(now.len()).position(|these| these == now);
    let at = at.ok_or("the Hungry Ox does not stand as it is told")?;
    drop(all.splice(at..at + now.len(), then));
    Ok(all)
}

/// Whether all of a convex solid is where the old ones were. They were divided in another way.
fn is_covered(ring: &[[f32; 2]], old: &Footprints) -> bool {
    let corners: Vec<Vec2> = ring.iter().copied().map(Vec2::from_array).collect();
    let middle = corners.iter().sum::<Vec2>() / corners.len() as f32;
    let far = corners.iter().map(|at| at.distance(middle)).fold(0.0, f32::max);
    let rounds = (far / GRAIN_M).ceil() as usize;
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    let edge: Vec<Vec2> = sides
        .flat_map(|(&a, &b)| {
            let steps = (a.distance(b) / GRAIN_M).ceil() as usize;
            (0..steps).map(move |k| a.lerp(b, k as f32 / steps as f32))
        })
        .collect();
    let mut places = edge.iter().flat_map(|&at| {
        (0..=rounds).map(move |k| middle.lerp(at, k as f32 / rounds as f32))
    });
    places.all(|at| old.iter().any(|ring| is_inside(at, ring, AS_GOOD_AS_M)))
}

/// In an outline, or on its walls.
fn is_inside(p: Vec2, plan: &[[f32; 2]], off: f32) -> bool {
    let mut walls = plan.iter().zip(plan.iter().cycle().skip(1));
    point_in_polygon(p, plan)
        || walls.any(|(&a, &b)| {
            segment_distance_squared(p, a.into(), b.into()) <= off * off
        })
}

/// The solids with every carved house whole again. An error tells which row of
/// the lists is not true.
fn as_baked(built: &CollisionWorld, carved: &[Carved]) -> Result<Footprints, String> {
    let houses = plan::load().buildings;
    // Nobody but the player goes up on the wall, and the streets are baked round what its stairs stand on.
    let steps: Vec<_> = works::steps().collect();
    let mut all = footprints(built);
    all.retain(|ring| !steps.contains(ring));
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
    let inside = |p: Vec2| is_inside(p, plan, ON_THE_WALL_M);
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
            let mut allowed = false;
            for (room, &[x0, z0, x1, z1]) in room.iter_mut().zip(row.free) {
                if x0 <= p.x && p.x <= x1 && z0 <= p.y && p.y <= z1 {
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
        let list = |free| [Carved { house: HOUSE, free }];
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
        }];
        assert!(
            as_baked(&carved, &nobody)
                .unwrap_err()
                .contains("not in the plan")
        );
    }
}
