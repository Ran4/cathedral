//! The one street of a whole city, with the landing of every house at its place in the
//! table.

use super::{houses::Place, planning::Seat};
use crate::{
    city::{
        self, OpeningKind,
        plan::{Building, CityPlan},
        street_ground::StreetGround,
        terrain_trial,
    },
    start,
};
use cathedral_sim::{
    nav::NavData,
    street_surface::{Pad, StreetInput, StreetSurface, SupportId, Xz},
    terrain::{Profile, Terrain},
};
use std::{collections::BTreeMap, panic, sync::LazyLock, thread};

/// The support of the street.
pub const ROAD: SupportId = SupportId(30);
/// The street comes down or up to a landing over this distance. Agreed with
/// the owner of the street, who builds the same.
const BLEND_M: f64 = 3.;

/// Ground and street continue below these four.
const PASSABLE: [&str; 4] = [
    "named_malt_house",
    "named_chain_bridge",
    "named_tally_bridge",
    "named_eel_bridge",
];

/// A street door as the facade builder cuts it into the unlifted house.
#[derive(Clone, Copy, Debug)]
pub(super) struct Door {
    /// The wall that it is in, and its middle along that wall.
    pub edge: usize,
    pub along: f32,
    pub width: f32,
}

/// Part of a wall that meets the ground, by its boundary there. It runs in the direction
/// of the wall.
pub(super) type Stretch = (u32, [Xz; 2]);

/// One house on its own plot: its door, and what stands around it.
#[derive(Clone)]
pub(super) struct Lot<'a> {
    pub building: &'a Building,
    pub door: Door,
    /// Where somebody stands before that door.
    pub stop: Xz,
    /// What meets the ground of each wall, in order. Where another house or a terrace wall
    /// covers a wall it has several stretches, or none.
    pub walls: Vec<Vec<Stretch>>,
    /// Outlines of the houses that the landing might reach.
    pub facing: Vec<Vec<Xz>>,
}

impl Lot<'_> {
    /// The landings of the gate towers are part of the level yards of their gates.
    pub fn in_a_gate(&self) -> bool {
        self.building.id.starts_with("gate_")
    }
}

/// Every house that fills its plot down to the ground, with its outline. The number is its
/// place in the plan, from one.
fn solid(plan: &CityPlan) -> Vec<(u32, &Building, Vec<Xz>)> {
    let ring = |b: &Building| b.polygon.iter().map(|p| p.map(f64::from)).collect();
    let all = (1..).zip(&plan.buildings).map(|(id, b)| (id, b, ring(b)));
    all.filter(|(_, b, _)| !PASSABLE.contains(&b.id.as_str()))
        .collect()
}

/// The least and the most of an outline along X and along Z.
fn bounds(ring: &[Xz]) -> [Xz; 2] {
    let along = |k: usize| ring.iter().map(move |p| p[k]);
    [
        [0, 1].map(|k| along(k).fold(f64::INFINITY, f64::min)),
        [0, 1].map(|k| along(k).fold(f64::NEG_INFINITY, f64::max)),
    ]
}

/// Could a landing at a house within the one bounds reach a house within the other?
fn within_reach([low, high]: [Xz; 2], [from, to]: [Xz; 2]) -> bool {
    (0..2).all(|k| low[k] <= to[k] + 3. && from[k] <= high[k] + 3.)
}

/// Every ordinary house with a street door, in the order of the plan, against the divided
/// ground.
pub(super) fn lots<'a>(plan: &'a CityPlan, nav: &NavData, ground: &StreetGround) -> Vec<Lot<'a>> {
    let city = ground.city();
    let mut walls: BTreeMap<_, Vec<Stretch>> = BTreeMap::new();
    for wall in city.walls() {
        let xz = &city.line(wall.boundary).unwrap().xz;
        let stretch = (wall.boundary, [xz[0], xz[xz.len() - 1]]);
        let of_wall = walls.entry((wall.house, wall.wall as usize));
        of_wall.or_default().push(stretch);
    }
    let solid = solid(plan);
    // Every house is held against every other.
    let sizes: Vec<_> = solid.iter().map(|(.., ring)| bounds(ring)).collect();
    let lot = |own: usize| {
        let (number, building, ring) = (solid[own].0, solid[own].1, &solid[own].2);
        let address = nav.door(&building.id)?;
        let edge = address.edge;
        let (base, eave) = city::building_verticals(building);
        // A shell on piers or over other rooms has no door in its wall.
        if base > 0.1 {
            return None;
        }
        let facade = city::plan_facade_openings(building, Some(edge), base, eave);
        let door = facade[edge].iter().find(|o| o.kind == OpeningKind::Door)?;
        let near = |&i: &usize| i != own && within_reach(sizes[own], sizes[i]);
        let facing = (0..solid.len()).filter(near).map(|i| solid[i].2.clone());
        Some(Lot {
            building,
            door: Door {
                edge,
                along: door.along,
                width: door.width,
            },
            stop: nav.node_xz(address.node),
            walls: (0..ring.len())
                .map(|edge| walls.get(&(number, edge)).cloned().unwrap_or_default())
                .collect(),
            facing: facing.collect(),
        })
    };
    (0..solid.len()).filter_map(lot).collect()
}

/// The ground between the terrace walls, without any height. The river side is straight.
/// It is divided once, for the street here and for the stone that is laid on it.
pub(in crate::city) fn terraced_ground() -> &'static StreetGround {
    static GROUND: LazyLock<StreetGround> = LazyLock::new(|| {
        let ramps = std::array::from_fn(|i| SupportId(900 + i as u32));
        StreetGround::terraced(&city::plan::load(), ROAD, ramps, &[])
            .unwrap_or_else(|e| panic!("{e}"))
    });
    &GROUND
}

/// The houses at their places in the table.
pub(super) fn seats(lots: &[Lot<'_>], places: &BTreeMap<String, Place>) -> Vec<Seat> {
    let seat = |lot: &Lot| {
        let id = &lot.building.id;
        lot.seat(places[id])
            .unwrap_or_else(|fault| panic!("{id} at {:?}: {fault:?}", places[id]))
    };
    lots.iter().map(seat).collect()
}

/// The one street of these houses. `yards` are the pads of the other owners, on [ROAD].
/// Their ids start above those of the houses, which count from one.
pub(super) fn street_of(seats: &[Seat], yards: &[Pad<'_>]) -> StreetSurface {
    let terrain = Terrain::new(Profile::City).expect("the terraced city");
    // The houses put their stations on the walls of a copy.
    let mut ground = terraced_ground().clone();
    for line in seats.iter().flat_map(|seat| &seat.walls) {
        ground
            .refine_wall(line.boundary, &line.xz)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let landings = (1..).zip(seats).map(|(id, seat)| Pad {
        id,
        support: ROAD,
        xz: &seat.landing.outline,
        world_y: seat.landing.world_y,
        blend_m: BLEND_M,
    });
    let pads: Vec<_> = landings.chain(yards.iter().copied()).collect();
    let others = StreetInput {
        pads: &pads,
        ..Default::default()
    };
    ground
        .build(|q| terrain.sample(q), &others)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The street of the terraced city with every house at its place.
pub fn terraced_street(places: &BTreeMap<String, Place>, yards: &[Pad<'_>]) -> StreetSurface {
    let plan = city::plan::load();
    // Neither needs the other.
    let (ground, nav) = thread::scope(|scope| {
        let nav = scope.spawn(|| {
            let nav = terrain_trial::navigation();
            start::done("ground: ways");
            nav
        });
        let ground = terraced_ground();
        start::done("ground: divided");
        let nav = nav.join();
        (
            ground,
            nav.unwrap_or_else(|fault| panic::resume_unwind(fault)),
        )
    });
    let mut lots = lots(&plan, &nav, ground);
    lots.retain(|lot| !lot.in_a_gate());
    let seats = seats(&lots, places);
    start::done("ground: seats");
    street_of(&seats, yards)
}
