//! The one street of a whole city, with the landing of every house at its place in the
//! table. The terraced city is built here. The tests put A and B on their streets with
//! the same parts.

use super::*;
use crate::city::{
    self, OpeningKind,
    home_doors::Builder,
    plan::{Building, CityPlan},
    street_ground::StreetGround,
    terrain_trial,
};
use bevy::math::Vec2;
use cathedral_sim::{
    nav::NavData,
    street_surface::{Pad as StreetPad, StreetInput, StreetSurface},
    terrain::{Profile, Terrain},
};
use std::{collections::BTreeMap, sync::LazyLock};

/// The support of the street.
pub const ROAD: SupportId = SupportId(30);
/// Every lot has one house, and is planned alone.
const SOLID: SolidId = 1;
/// The street comes down or up to a landing over this distance. Agreed with
/// the owner of the street, who builds the same.
const BLEND_M: f64 = 3.;
/// Wall left between the ground and a window, measured below that window.
const BELOW_WINDOW: f32 = 0.60;
/// Without a window: 2.10 m left under a jetty or gallery at 3.15 m.
const BLIND_WALL: f32 = 1.05;

/// Ground and street continue below these four.
const PASSABLE: [&str; 4] = [
    "named_malt_house",
    "named_chain_bridge",
    "named_tally_bridge",
    "named_eel_bridge",
];

/// The street doors by the node before each, as the facade builder cuts them into the
/// unlifted houses.
pub(super) fn doors(plan: &CityPlan, nav: &NavData) -> BTreeMap<usize, StreetDoor> {
    let profile = city::cut_margin_profile(plan);
    let mut homes = Builder::new(Some(nav));
    let mut by_node = BTreeMap::new();
    for b in &plan.buildings {
        let (base, eave) = city::building_verticals(b);
        let address = nav.door(&b.id).filter(|_| base <= 0.1);
        let mut cuts = city::plan_facade_openings(b, address.map(|door| door.edge), base, eave);
        homes.mark(b, &mut cuts, &profile);
        let Some(address) = address else { continue };
        let edge = address.edge;
        let Some(cut) = cuts[edge]
            .iter()
            .find(|c| matches!(c.kind, OpeningKind::Door | OpeningKind::HomeDoor))
        else {
            continue;
        };
        assert_eq!(cut.hash, city::stable_hash(&b.id));
        let home = cut.kind == OpeningKind::HomeDoor;
        let a = Vec2::from_array(b.polygon[edge]);
        let next = Vec2::from_array(b.polygon[(edge + 1) % b.polygon.len()]);
        let dir = (next - a).normalize();
        let out = Vec2::new(dir.y, -dir.x) * city::plan::signed_area(&b.polygon).signum();
        let sample = a + dir * cut.along + out * 0.3;
        let local_rise = profile.ground_lift(sample.x, sample.y);
        let d = StreetDoor {
            edge,
            along: cut.along,
            bottom: cut.min_y(),
            width: cut.width,
            height: cut.height,
            local_rise,
            home,
            minimum: [1.45, 0.],
        };
        assert!(by_node.insert(address.node, d).is_none());
    }
    by_node
}

/// One house on its own plot: its door, and what the ground has to keep clear of.
#[derive(Clone)]
pub(super) struct Lot<'a> {
    pub building: &'a Building,
    pub door: StreetDoor,
    /// Where somebody stands before that door.
    pub stop: Stop,
    /// Highest ground against each original edge, above the shell base.
    pub clear: Vec<f64>,
    /// Edge, stretch and highest ground below each ground-floor window.
    pub windows: Vec<(usize, [f64; 2], f64)>,
    /// Boundary of the ground at each original edge.
    pub ids: Vec<u32>,
    /// Edges that stand partly or wholly in another house, and what shows.
    pub shown: Vec<(usize, Vec<(BoundaryKey, [Xz; 2])>)>,
    /// Outlines of the houses that a landing might reach.
    pub facing: Vec<Vec<Xz>>,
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

/// Every ordinary house with a street door, in the order of the plan.
pub(super) fn lots<'a>(plan: &'a CityPlan, nav: &NavData) -> Vec<Lot<'a>> {
    let doors = doors(plan, nav);
    let solid = solid(plan);
    // Every house is held against every other.
    let sizes: Vec<_> = solid.iter().map(|(.., ring)| bounds(ring)).collect();
    let lot = |building: &'a Building| {
        // The cathedral has its own builder and floor.
        if building.id == "named_lanthorn" {
            return None;
        }
        let address = nav.door(&building.id)?;
        let node = address.node;
        let door = *doors.get(&node)?;
        let (base, eave) = city::building_verticals(building);
        let facade = city::plan_facade_openings(building, Some(address.edge), base, eave);
        let mut windows = Vec::new();
        for (edge, wall) in facade.iter().enumerate() {
            for o in wall {
                let most = o.min_y() - base - BELOW_WINDOW;
                if matches!(o.kind, OpeningKind::Window { .. }) && most < BLIND_WALL {
                    let stretch = [-0.5, 0.5].map(|side| f64::from(o.along + o.width * side));
                    windows.push((edge, stretch, f64::from(most)));
                }
            }
        }
        let own = solid.iter().position(|(_, b, _)| b.id == building.id)?;
        let near = |&i: &usize| i != own && within_reach(sizes[own], sizes[i]);
        let facing = (0..solid.len()).filter(near).map(|i| solid[i].2.clone());
        Some(Lot {
            building,
            door,
            stop: Stop {
                node,
                xz: nav.node_xz(node),
            },
            clear: vec![f64::from(BLIND_WALL); facade.len()],
            windows,
            ids: (10..).take(facade.len()).collect(),
            shown: Vec::new(),
            facing: facing.collect(),
        })
    };
    plan.buildings.iter().filter_map(lot).collect()
}

impl Lot<'_> {
    /// The house at its place in the table.
    pub fn seated(
        &self,
        place: Place,
        terrain: Terrain,
    ) -> Result<FoundationPlan, FoundationError> {
        let (base, eave) = city::building_verticals(self.building);
        let door = StreetDoor {
            local_rise: (place.landing - f64::from(self.door.bottom)) as f32,
            ..self.door
        };
        let access = Access {
            id: 1,
            support: ROAD,
            landing: Landing::Street(door),
            blend_m: BLEND_M,
            stop: Some(self.stop),
            approaches: &[],
            crossings: &[],
            sweeps: &[],
        };
        let walls: Vec<_> = self
            .clear
            .iter()
            .zip(&self.ids)
            .map(|(&max_local_y, &id)| Wall::Ground {
                boundary: BoundaryKey { support: ROAD, id },
                solid: SOLID,
                max_local_y,
            })
            .collect();
        let mut house = plan(
            &HouseInput {
                building: &self.building.id,
                polygon: &self.building.polygon,
                shell: [base, eave],
                datum: Datum::Fixed(place.floor),
                walls: &walls,
                accesses: &[access],
                retaining: &[],
                spans: &[],
            },
            |q| terrain.sample(q),
        )?;
        for &(edge, along, most) in &self.windows {
            house.keep_below(edge, along, most)?;
        }
        for ring in &self.facing {
            house.end_landings_at(ring)?;
        }
        for (edge, stretches) in &self.shown {
            house.show_wall(*edge, stretches)?;
        }
        Ok(house)
    }
}

/// Name every wall after its boundary in the divided ground. That ground has no
/// boundary where a flight of steps meets a wall. The wall follows the side of
/// the flight there, between the same two points.
fn attach<'a>(lots: &[Lot<'a>], plan: &CityPlan, ground: &StreetGround) -> Vec<Lot<'a>> {
    let city = ground.city();
    let flights: Vec<_> = ground
        .flights()
        .iter()
        .flat_map(|flight| {
            let [_, right, _, left] = flight.lines();
            [right, left].map(|line| {
                let support = flight.support();
                let key = BoundaryKey {
                    support,
                    id: line.id,
                };
                (key, [line.xz[0], line.xz[1]])
            })
        })
        .collect();
    let houses: BTreeMap<_, _> = solid(plan)
        .into_iter()
        .map(|(id, b, ring)| (b.id.as_str(), (id, ring)))
        .collect();
    let mut walls: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for wall in city.walls() {
        walls
            .entry((wall.house, wall.wall as usize))
            .or_default()
            .push(wall.boundary);
    }
    let mut lots = lots.to_vec();
    for lot in &mut lots {
        let (house, ring) = &houses[lot.building.id.as_str()];
        for edge in 0..ring.len() {
            let ids = walls.remove(&(*house, edge)).unwrap_or_default();
            let mut stretches: Vec<(BoundaryKey, [Xz; 2])> = Vec::new();
            for id in ids {
                let xz = &city.line(id).unwrap().xz;
                let [from, to] = [xz[0], xz[xz.len() - 1]];
                if let Some(&(_, [_, last])) = stretches.last() {
                    let side = flights
                        .iter()
                        .find(|(_, ends)| *ends == [last, from] || *ends == [from, last]);
                    stretches.extend(side.map(|&(key, _)| (key, [last, from])));
                }
                stretches.push((BoundaryKey { support: ROAD, id }, [from, to]));
            }
            match stretches[..] {
                [(key, ends)] if ends == [ring[edge], ring[(edge + 1) % ring.len()]] => {
                    lot.ids[edge] = key.id;
                }
                _ => lot.shown.push((edge, stretches)),
            }
        }
    }
    lots
}

/// The houses that a street was built with, in one order, and that street.
pub(super) struct Delivery<'a> {
    pub lots: Vec<Lot<'a>>,
    pub plans: Vec<FoundationPlan>,
    pub street: StreetSurface,
}

/// Put the houses at their places and build their one street. `height` is the terrain
/// with what is dug in it. `yards` are the pads of the other owners, on [ROAD]. Their ids
/// start above those of the houses, which count from one.
pub(super) fn deliver<'a>(
    plan: &CityPlan,
    lots: &[Lot<'a>],
    places: &BTreeMap<String, Place>,
    mut ground: StreetGround,
    terrain: Terrain,
    height: impl Fn(Xz) -> Option<[f64; 3]>,
    yards: &[StreetPad<'_>],
) -> Delivery<'a> {
    let lots = attach(lots, plan, &ground);
    let seated = |lot: &Lot| {
        let place = places[&lot.building.id];
        lot.seated(place, terrain).unwrap_or_else(|e| panic!("{e}"))
    };
    let plans: Vec<_> = lots.iter().map(seated).collect();
    // The side of a flight is one straight edge and needs no station.
    let lines = plans.iter().flat_map(|p| &p.boundaries);
    for line in lines.filter(|line| line.key.support == ROAD) {
        ground
            .refine_wall(line.key.id, &line.xz)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let landings = plans.iter().zip(1..).flat_map(|(p, id)| {
        p.pads.iter().map(move |pad| StreetPad {
            id,
            support: pad.support,
            xz: &pad.outline,
            world_y: pad.world_y,
            blend_m: pad.blend_m,
        })
    });
    let pads: Vec<_> = landings.chain(yards.iter().copied()).collect();
    let others = StreetInput {
        pads: &pads,
        ..Default::default()
    };
    let street = ground
        .build(height, &others)
        .unwrap_or_else(|e| panic!("{e}"));
    Delivery {
        lots,
        plans,
        street,
    }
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

/// The terraced city. The landings of the gate towers are part of the level yards of their
/// gates, which the owner of the city wall gives as `yards`.
pub(super) fn terraced<'a>(
    plan: &CityPlan,
    lots: &[Lot<'a>],
    places: &BTreeMap<String, Place>,
    yards: &[StreetPad<'_>],
) -> Delivery<'a> {
    let terrain = Terrain::new(Profile::City).expect("the terraced city");
    let mut lots = lots.to_vec();
    lots.retain(|lot| !lot.building.id.starts_with("gate_"));
    let height = |q: Xz| terrain.sample(q);
    // The houses put their stations on the walls of a copy.
    let ground = terraced_ground().clone();
    deliver(plan, &lots, places, ground, terrain, height, yards)
}

/// The street of the terraced city with every house at its place, for the game and for its
/// pictures.
pub fn terraced_street(places: &BTreeMap<String, Place>, yards: &[StreetPad<'_>]) -> StreetSurface {
    let plan = city::plan::load();
    let lots = lots(&plan, &terrain_trial::navigation());
    terraced(&plan, &lots, places, yards).street
}
