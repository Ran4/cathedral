//! Every ordinary house on the one street ground of the city, with the bank of
//! the Cut, the level places and all walls, landings and neighbours at once. A
//! lot built alone, as in whole_city.rs, has no bank, no neighbour's landing,
//! no facing wall and no hidden wall.
//!
//! One line per house goes to stdout, then the deviations together.
//!
//! The private pictures of the whole city stand on this same ground.

use super::{whole_city::*, *};
use city::street_ground::{Stairs, StreetGround};
use std::collections::BTreeMap;
use street::{StreetInput, StreetSurface};

/// The landing of this tower is part of the level yard of its gate. The owner of the city
/// wall builds the yard, and here it is missing. In A and B only River Gate has one.
fn in_a_yard(profile: GroundProfile, id: &str) -> bool {
    let gates = match profile {
        GroundProfile::City => "gate_",
        _ => "gate_river_",
    };
    id.starts_with(gates)
}

/// The landings that end at the house across the lane.
const SHORT: [&str; 26] = [
    "omb_f0076",
    "omb_f0094",
    "omb_f0101",
    "omb_f0148",
    "omb_f0166",
    "omb_f0186",
    "omb_f0195",
    "omb_f0197",
    "omb_f0225",
    "omb_f0248",
    "omb_f0284",
    "omb_f0298",
    "omb_f0300",
    "omb_f0305",
    "omb_f0306",
    "omb_f0313",
    "omb_f0319",
    "omb_f0323",
    "omb_f0355",
    "omb_f0357",
    "omb_f0366",
    "omb_f0393",
    "omb_f0432",
    "omb_i0049",
    "omb_i0064",
    "omb_i0086",
];

/// House, edge and number of stretches that meet the ground. The anchorhold
/// stands in the side of the chapel. Only a terrace wall parts any other.
const HIDDEN: [(&str, usize, usize); 4] = [
    ("named_anchorhold", 0, 1),
    ("named_anchorhold", 2, 1),
    ("named_anchorhold", 3, 0),
    ("named_ilvane_chapel", 1, 2),
];

/// Name every wall after its boundary in the divided ground. That ground has no
/// boundary where a flight of steps meets a wall. The wall follows the side of
/// the flight there, between the same two points.
fn attach(lots: &[Lot], ground: &StreetGround) -> Vec<Lot> {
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
    let houses: BTreeMap<_, _> = solid()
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
        let (house, ring) = houses[lot.building.id.as_str()];
        for edge in 0..ring.len() {
            let ids = walls.remove(&(house, edge)).unwrap_or_default();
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

/// The street of the whole city with the stations and landings of its houses,
/// and the pads of the other owners.
fn deliver(
    ground: &mut StreetGround,
    plans: &[FoundationPlan],
    terrain: Terrain,
    drains: &[Drain],
    yards: &[street::Pad<'_>],
) -> StreetSurface {
    // The side of a flight is one straight edge and needs no station.
    let lines = plans.iter().flat_map(|p| &p.boundaries);
    for line in lines.filter(|line| line.key.support == ROAD) {
        ground
            .refine_wall(line.key.id, &line.xz)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let landings = plans.iter().zip(1..).flat_map(|(p, id)| {
        p.pads
            .iter()
            .map(move |pad| street::Pad { id, ..locked(pad) })
    });
    let pads: Vec<_> = landings.chain(yards.iter().copied()).collect();
    let others = StreetInput {
        pads: &pads,
        ..Default::default()
    };
    ground
        .build(|q| drained(terrain, drains, q), &others)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Every ordinary house outside the yard, in one order, and their street.
struct Delivery {
    lots: Vec<Lot>,
    plans: Vec<FoundationPlan>,
    street: StreetSurface,
}

/// Put the houses at their places and build their one street. `yards` are the pads of
/// the other owners, on [ROAD]. Their ids start above those of the houses, which count
/// from one.
fn delivery(
    profile: GroundProfile,
    places: &BTreeMap<String, Place>,
    steps: Option<Stairs>,
    yards: &[street::Pad<'_>],
) -> Delivery {
    let terrain = Terrain::new(profile).unwrap();
    // The changes are agreed for proposal A.
    let (lots, drains) = if profile == GroundProfile::A {
        let lots: Vec<_> = LOTS.iter().map(Lot::rebuilt).collect();
        let drains = drains(&lots);
        (lots, drains)
    } else {
        (LOTS.to_vec(), Vec::new())
    };
    let mut ground = street_ground(profile, steps);
    let mut lots = attach(&lots, &ground);
    lots.retain(|lot| !in_a_yard(profile, &lot.building.id));
    let seated = |lot: &Lot| {
        let place = places[&lot.building.id];
        lot.seated(place, terrain).unwrap_or_else(|e| panic!("{e}"))
    };
    let plans: Vec<_> = lots.iter().map(seated).collect();
    let street = deliver(&mut ground, &plans, terrain, &drains, yards);
    Delivery {
        lots,
        plans,
        street,
    }
}

/// The ground of the whole city with every house at its place. A level city has no
/// landings of its own, and so no places. The process says whether one of its streets
/// has trial steps.
pub(in crate::city) fn picture_ground(
    profile: GroundProfile,
    places: &BTreeMap<String, Place>,
    yards: &[street::Pad<'_>],
) -> StreetSurface {
    let steps = crate::terrain_trial::input::steps();
    if profile == GroundProfile::Flat {
        let terrain = Terrain::new(profile).unwrap();
        let mut ground = street_ground(profile, steps);
        return deliver(&mut ground, &[], terrain, &[], yards);
    }
    delivery(profile, places, steps, yards).street
}

fn chains<'a>(p: &FoundationPlan, s: &'a StreetSurface) -> Vec<&'a BoundaryChain> {
    let lines = p.boundaries.iter().map(|line| line.key);
    lines
        .map(|key| s.boundary(key.support, key.id).unwrap())
        .collect()
}

/// The middle of each part of a wall that no ground meets.
fn gaps(ring: &[Xz], edge: usize, parts: &[(BoundaryKey, [Xz; 2])]) -> Vec<Xz> {
    let [mut at, end] = [edge, (edge + 1) % ring.len()].map(|i| ring[i]);
    let mut gaps = Vec::new();
    for [from, to] in parts.iter().map(|part| part.1).chain([[end; 2]]) {
        if geometry::len(geometry::sub(from, at)) > 1e-4 {
            gaps.push(geometry::lerp(at, from, 0.5));
        }
        at = to;
    }
    gaps
}

/// The ground ends at both faces of a terrace wall, half a metre apart, and so does the
/// base of a house where such a wall runs into it.
fn in_a_terrace_wall(p: Xz) -> bool {
    let near = |way: &[Xz]| {
        let along = geometry::sub(way[1], way[0]);
        let share = geometry::dot(along, geometry::sub(p, way[0])) / geometry::dot(along, along);
        let at = geometry::lerp(way[0], way[1], share.clamp(0., 1.));
        geometry::len(geometry::sub(p, at)) < 1.
    };
    let walls = cathedral_sim::terrain::walls().iter();
    walls.flat_map(|line| line.windows(2)).any(near)
}

/// The tallest base that a house may show.
const PLINTH_M: f64 = 1.80;
/// These stand on the edge of a terrace and show a whole cellar storey to the lower one.
const TALL: [&str; 3] = ["named_masons_lodge", "named_moorings_3", "omb_f0137"];
const TALLEST_M: f64 = 3.32;

#[test]
fn every_house_stands_on_the_ground_of_the_whole_city() {
    /// The floors are in whole millimetres, and the base is measured to the centimetre.
    const ROUND_M: f64 = 0.01;
    let Delivery {
        lots,
        plans,
        street: s,
    } = &delivery(GroundProfile::City, &table::terraced(), None, &[]);
    let terrain = Terrain::new(GroundProfile::City).unwrap();

    println!("T2B_STREET\thouse\tfloor\tlanding\tground\tbase\tfit");
    let (mut hidden, mut short, mut tall, mut faults) = (vec![], vec![], vec![], vec![]);
    let (mut widest, mut tallest, mut parted) = (0_f64, 0_f64, 0);
    for (lot, p) in lots.iter().zip(plans) {
        let id = lot.building.id.as_str();
        let ring: Vec<Xz> = lot
            .building
            .polygon
            .iter()
            .map(|p| p.map(f64::from))
            .collect();
        for (edge, parts) in &lot.shown {
            if gaps(&ring, *edge, parts).into_iter().all(in_a_terrace_wall) {
                parted += 1;
            } else {
                hidden.push((id, *edge, parts.len()));
            }
        }
        let alone = Lot {
            facing: Vec::new(),
            ..lot.clone()
        };
        let landing = p.pads[0].world_y - p.datum_y;
        let place = Place {
            floor: p.datum_y,
            landing,
        };
        let full = alone.seated(place, terrain).unwrap();
        if full.pads[0].outline != p.pads[0].outline {
            short.push(id);
        }

        // The delivered corners along every wall.
        let chains = chains(p, s);
        let corners = chains.iter().flat_map(|chain| &chain.corners);
        let heights = corners.map(|&i| f64::from(s.vertices()[i as usize][1]) - p.shell_world[0]);
        let [foot, top] = heights.fold([f64::MAX, f64::MIN], |[low, high], y| {
            [low.min(y), high.max(y)]
        });
        if -foot > PLINTH_M + ROUND_M {
            tall.push(id);
        }
        tallest = tallest.max(-foot);
        widest = widest.max(under_the_stone(&p.pads[0], s));

        let fit = finish_on(p, s, &chains, &[]).map_err(|e| e.to_string());
        let outcome = match fit.and_then(|f| open_doorway(p, &f)) {
            Ok(()) => "ok".to_owned(),
            Err(e) => {
                faults.push(format!("{id} {e}"));
                e
            }
        };
        println!(
            "T2B_STREET\t{id}\t{:.3}\t{landing:+.3}\t{top:.3}\t{:.3}\t{outcome}",
            p.datum_y, -foot
        );
    }
    println!(
        "T2B_TOTAL\thouses {}\tfaults {}\tparted walls {parted}\ttallest base {tallest:.3}\twidest joint {widest:.7}",
        plans.len(),
        faults.len()
    );
    hidden.sort_unstable();
    short.sort_unstable();
    tall.sort_unstable();
    assert!(parted > 0, "no house meets a terrace wall");
    assert!(faults.is_empty(), "{faults:#?}");
    assert_eq!(hidden, HIDDEN);
    assert_eq!(short, SHORT);
    assert_eq!(tall, TALL);
    assert!(tallest < TALLEST_M && widest < 1e-6, "{tallest} {widest}");

    // Control: a house 5 cm lower than its place no longer meets the street.
    let at = lots.iter().position(|lot| lot.building.id == "omb_f0082");
    let mut lowered = plans[at.unwrap()].clone();
    for pad in &mut lowered.pads {
        pad.world_y -= 0.05;
    }
    assert_eq!(finish(&lowered, s, &[]).unwrap_err().fault, Fault::NotLevel);
}

#[test]
fn the_pictures_get_every_landing_and_the_yard_of_another_owner() {
    // The size of the yard in the River Gate, between its towers.
    let yard = street::Pad {
        id: 0x4000_0000,
        support: ROAD,
        xz: &[[-366., -111.], [-366., -78.], [-336., -78.], [-336., -111.]],
        world_y: 0.8,
        blend_m: 5.,
    };
    let height = |s: &StreetSurface, q: Xz| s.point_on(ROAD, q).unwrap().world_y;

    let level = picture_ground(GroundProfile::Flat, &BTreeMap::new(), &[yard]);
    close(height(&level, [-350., -95.]), 0.8, 1e-6);
    close(height(&level, [-330., -95.]), 0., 1e-6);

    let places = table::terraced();
    let hill = picture_ground(GroundProfile::City, &places, &[yard]);
    close(height(&hill, [-350., -95.]), 0.8, 1e-6);
    for lot in LOTS.iter() {
        let id = lot.building.id.as_str();
        if !in_a_yard(GroundProfile::City, id) {
            let y = height(&hill, NAV.node_xz(lot.node));
            assert!((y - places[id].landing_y()).abs() < 1e-5, "{id} {y}");
        }
    }
}
