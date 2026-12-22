//! Every ordinary house on the one street ground of the city, with the bank of
//! the Cut, the level places and all walls, landings and neighbours at once. A
//! lot built alone, as in whole_city.rs, has no bank, no neighbour's landing,
//! no facing wall and no hidden wall.
//!
//! One line per house and case goes to stdout, then the deviations together.
//!
//! The private pictures of the whole city stand on this same ground.

use super::{whole_city::*, *};
use bevy::math::Vec2;
use city::{
    footings::tests::drawn_depth,
    street_ground::{Stairs, StreetGround},
};
use std::collections::{BTreeMap, BTreeSet};
use street::{StreetInput, StreetSurface};

/// Their landings are part of the level yard of the city wall. Its owner builds
/// it, and here it is missing.
const IN_THE_YARD: [&str; 2] = ["gate_river_1", "gate_river_2"];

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

/// House, edge and number of stretches that meet the ground. Every other wall
/// is one whole stretch. The anchorhold stands in the side of the chapel.
const HIDDEN: [(&str, usize, usize); 4] = [
    ("named_anchorhold", 0, 1),
    ("named_anchorhold", 2, 1),
    ("named_anchorhold", 3, 0),
    ("named_ilvane_chapel", 1, 2),
];

/// The same for the walls that the three flights up to the Bell meet. The sides
/// of the flights count as stretches.
const PARTED: [(&str, usize, usize); 5] = [
    ("omb_f0180", 2, 5),
    ("omb_f0181", 2, 3),
    ("omb_f0183", 0, 3),
    ("omb_f0184", 0, 3),
    ("omb_f0185", 0, 3),
];

/// Beside those flights the ground behind this house would pass its limit, so
/// there it stands on a level of its own, on A and on B. Every other house and
/// all landings keep the level that they have without steps.
const RAISED: (&str, [f64; 2]) = ("omb_f0181", [10.594318, 13.168779]);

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

/// Every ordinary house outside the yard, in one order, and their ground.
struct Delivery {
    lots: Vec<Lot>,
    seats: Vec<TownSeat>,
    plans: Vec<FoundationPlan>,
    ground: StreetGround,
    street: StreetSurface,
}

/// Seat the houses together and build their one street. `rebuilt` makes the
/// changes agreed for proposal A. Trial steps move no house but [RAISED].
fn delivery(
    terrain: Terrain,
    rebuilt: bool,
    steps: Option<Stairs>,
    yards: &[street::Pad<'_>],
) -> Delivery {
    let lots: Vec<_> = if rebuilt {
        LOTS.iter().map(Lot::rebuilt).collect()
    } else {
        LOTS.to_vec()
    };
    let (drains, cellars) = if rebuilt {
        agreed(&lots)
    } else {
        Default::default()
    };
    let rules = TownRules {
        cellars: &cellars,
        ..RULES
    };
    let drafts = drafts(&lots, terrain);
    let mut seats = town(&drafts, &rules, terrain, &drains);
    let mut ground = street_ground(steps);
    if steps.is_some() {
        let height = |q: Xz| Some(drained(terrain, &drains, q)?[0]);
        let beside = town_beside(&drafts, &rules, terrain, &drains, |q| {
            Some(ground.street_y(height, q)? - STREET.street_y(height, q)?)
        });
        for (seat, beside) in seats.iter_mut().zip(beside) {
            if steps == Some(Stairs::EastCut) && seat.building == RAISED.0 {
                *seat = beside;
                continue;
            }
            // The house stays, and only the ground along its walls has moved.
            let down = beside.datum_y - seat.datum_y;
            let walls = beside.walls.into_iter();
            seat.walls = walls
                .map(|(edge, span)| (edge, span.map(|y| y + down)))
                .collect();
            seat.verdict = seat.verdict.max(beside.verdict);
        }
    }

    let mut lots = attach(&lots, &ground);
    lots.retain(|lot| !IN_THE_YARD.contains(&lot.building.id.as_str()));
    seats.retain(|seat| !IN_THE_YARD.contains(&seat.building.as_str()));
    let plans: Vec<_> = lots
        .iter()
        .zip(&seats)
        .map(|(lot, seat)| lot.seated(seat, terrain).unwrap_or_else(|e| panic!("{e}")))
        .collect();
    let street = deliver(&mut ground, &plans, terrain, &drains, yards);
    Delivery {
        lots,
        seats,
        plans,
        ground,
        street,
    }
}

/// The ground of the whole city as the delivered tables have it: A with the
/// agreed rebuilds, B without them. A level city has no landings of its own.
/// The process says whether one of its streets has trial steps.
/// `yards` are the pads of the other owners, on [ROAD]. Their ids start above
/// those of the houses, which count from one.
pub(in crate::city) fn picture_ground(
    profile: GroundProfile,
    yards: &[street::Pad<'_>],
) -> (StreetSurface, Vec<TownSeat>) {
    let terrain = Terrain::new(profile).unwrap();
    let steps = crate::terrain_trial::input::steps();
    if profile == GroundProfile::Flat {
        let street = deliver(&mut street_ground(steps), &[], terrain, &[], yards);
        return (street, Vec::new());
    }
    let city = delivery(terrain, profile == GroundProfile::A, steps, yards);
    (city.street, city.seats)
}

/// Steepest quarter metre from a door to the next node of each street link.
fn steepest(lot: &Lot, s: &StreetSurface) -> f64 {
    let from = NAV.node_xz(lot.node);
    let mut most = 0_f64;
    for link in &NAV.adjacency()[lot.node] {
        let to = NAV.node_xz(link.to);
        let run = geometry::len(geometry::sub(to, from));
        let n = (run / 0.25).ceil().max(1.);
        let mut last = None;
        for i in 0..=n as usize {
            let q = geometry::lerp(from, to, i as f64 / n);
            let y = s.point_on(ROAD, q).map(|hit| hit.world_y);
            if let (Some(a), Some(b)) = (last, y) {
                most = most.max(f64::abs(b - a) * n / run);
            }
            last = y;
        }
    }
    most
}

fn chains<'a>(p: &FoundationPlan, s: &'a StreetSurface) -> Vec<&'a BoundaryChain> {
    let lines = p.boundaries.iter().map(|line| line.key);
    lines
        .map(|key| s.boundary(key.support, key.id).unwrap())
        .collect()
}

/// The widest opening in the base along one wall, from corner to corner. A step
/// between two parts of it counts too.
fn opening(p: &FoundationPlan, f: &FoundationFit, edge: usize, [from, to]: [Xz; 2]) -> f64 {
    let (mut at, mut foot, mut widest) = (from, None, 0_f64);
    for face in &f.faces {
        let line = p.boundaries.iter().find(|b| b.key == face.key).unwrap();
        if line.edge != Some(edge) {
            continue;
        }
        let [a, b] = face.foot;
        let step = foot.map_or(0., |y: f32| f64::from((a[1] - y).abs()));
        widest = widest.max(geometry::len(geometry::sub(geometry::xz(a), at)));
        widest = widest.max(step);
        (at, foot) = (geometry::xz(b), Some(b[1]));
    }
    widest.max(geometry::len(geometry::sub(to, at)))
}

/// What a city with the three flights has to show beside the checks of every
/// city. `before` are the seats of the same city without them.
fn beside_the_flights(before: &[TownSeat], city: &Delivery, terrain: Terrain, level: f64) {
    /// The stone of a tread lies at most half a riser, 0.081 m, below the slope
    /// that stands for it here. The base has to go 0.10 m into the ground.
    const LEAST_M: f32 = 0.10 + 0.085;
    let Delivery {
        lots,
        seats,
        plans,
        ground,
        street: s,
    } = city;

    // One house is raised, to the level in the table of the pictures, and its
    // landing stays. The other seats are kept on purpose. The checks of every
    // city, and those of the links and the base below, judge them here.
    let moved = |of: fn(&TownSeat) -> f64| {
        let pairs = before.iter().zip(seats);
        let moved = pairs.filter(|(old, new)| of(old) != of(new));
        moved
            .map(|(_, new)| new.building.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(moved(|seat| seat.datum_y), [RAISED.0]);
    assert!(moved(|seat| seat.landing_y).is_empty());
    let at = lots
        .iter()
        .position(|lot| lot.building.id == RAISED.0)
        .unwrap();
    close(seats[at].datum_y, level, 1e-5);

    // Control: at its old level the ground is over the limit.
    let old = lots[at].seated(&before[at], terrain).unwrap();
    let e = finish_on(&old, s, &chains(&old, s), &[]).unwrap_err();
    assert_eq!(e.fault, Fault::GroundTooHigh, "{e}");

    // No link from a door to the street becomes too steep.
    let steep = |street: &StreetGround| {
        let pairs = plans.iter().zip(seats);
        let steep = pairs.filter(|(p, seat)| past_its_links(p, seat, terrain, street) > 1e-5);
        steep.map(|(p, _)| p.building.as_str()).collect::<Vec<_>>()
    };
    assert_eq!(steep(ground), steep(&STREET));

    // A point on a wall can be rounded into its house, so look beside it too.
    let height = |at: Vec2| {
        let [x, z] = at.to_array().map(f64::from);
        let near = [[0., 0.], [1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
        let hit = near.into_iter().find_map(|[i, j]| {
            let q = [x + i * 0.002, z + j * 0.002];
            s.point_on(ROAD, q).or_else(|| s.point_on(STEPS, q))
        });
        hit.unwrap_or_else(|| panic!("no ground at {at}")).world_y as f32
    };
    let mut parted = 0;
    for ((lot, seat), p) in lots.iter().zip(seats).zip(plans) {
        let id = lot.building.id.as_str();
        let on_steps = |line: &BoundaryPlan| line.key.support == STEPS;
        let sides = p.boundaries.iter().filter(|line| on_steps(line));
        let edges: BTreeSet<usize> = sides.filter_map(|line| line.edge).collect();
        if edges.is_empty() {
            continue;
        }
        // The base goes on from the street to the steps and back. Control:
        // without the sides of the flights it is open there.
        let mut bare = p.clone();
        bare.boundaries.retain(|line| !on_steps(line));
        let [whole, open] = [p, &bare]
            .map(|p| finish_on(p, s, &chains(p, s), &[]).unwrap_or_else(|e| panic!("{e}")));
        let ring = &lot.building.polygon;
        for &edge in &edges {
            let ends = [edge, (edge + 1) % ring.len()].map(|i| ring[i].map(f64::from));
            let widest = opening(p, &whole, edge, ends);
            assert!(widest < 1e-4, "{id} {edge} {widest}");
            assert!(opening(&bare, &open, edge, ends) > 0.7, "{id} {edge}");
        }
        parted += edges.len();
        // And as it is drawn, it goes into the ground below the treads.
        let landing = (seat.landing_y - seat.datum_y) as f32;
        let depth = drawn_depth(lot.building, seat.datum_y as f32, landing, &height);
        println!(
            "T2B_STEPS\t{id}\t{:.6}\t{landing:+.6}\tfoot {depth:.3}",
            seat.datum_y
        );
        assert!(depth >= LEAST_M, "{id} {depth}");
    }
    assert_eq!(parted, PARTED.len());
}

#[test]
fn every_house_stands_on_the_ground_of_the_whole_city() {
    let mut wrong = Vec::new();
    let mut before = Vec::new();

    println!("T2B_STREET\tcase\thouse\tverdict\tground\tbase\tsurvey\tsteepest\tfit");
    let cities = [
        (
            "A",
            GroundProfile::A,
            false,
            vec!["named_gaunt_salt_1"],
            vec!["named_gaunt_salt_1"],
        ),
        (
            "B",
            GroundProfile::B,
            false,
            vec![
                "named_gaunt_salt_1",
                "named_shambles_6",
                "reserve_church_river",
            ],
            vec![
                "named_gaunt_salt_1",
                "named_ilvane_chapel",
                "named_shambles_6",
                "reserve_church_river",
            ],
        ),
        (
            "A rebuilt",
            GroundProfile::A,
            true,
            vec![],
            vec!["named_gaunt_salt_1"],
        ),
    ];
    // Each of them without steps, and then with the three flights.
    let cases = cities
        .iter()
        .flat_map(|city| [(city, None), (city, Some(Stairs::EastCut))]);
    for ((case, profile, rebuilt, uncontacted, tall), steps) in cases {
        let (profile, rebuilt) = (*profile, *rebuilt);
        let case = format!("{case}{}", if steps.is_some() { " with steps" } else { "" });
        let terrain = Terrain::new(profile).unwrap();
        let city = delivery(terrain, rebuilt, steps, &[]);
        let Delivery {
            lots,
            seats,
            plans,
            street: s,
            ..
        } = &city;

        let mut hidden = Vec::new();
        let (mut short, mut refused, mut high) = (vec![], BTreeSet::new(), BTreeSet::new());
        let (mut other, mut steep) = (Vec::new(), Vec::new());
        let (mut widest, mut beyond) = (0_f64, f64::MIN);
        for ((lot, seat), p) in lots.iter().zip(seats).zip(plans) {
            let id = lot.building.id.as_str();
            hidden.extend(
                lot.shown
                    .iter()
                    .map(|(edge, parts)| (id, *edge, parts.len())),
            );
            let alone = Lot {
                facing: Vec::new(),
                ..lot.clone()
            };
            let full = alone.seated(seat, terrain).unwrap();
            if full.pads[0].outline != p.pads[0].outline {
                short.push(id);
            }

            // The delivered corners along every wall against the survey.
            let chains = chains(p, s);
            let base = p.shell_world[0];
            let (mut top, mut foot, mut over) = (f64::MIN, f64::MAX, f64::MIN);
            for (line, chain) in p.boundaries.iter().zip(&chains) {
                let (_, [_, surveyed]) = *seat
                    .walls
                    .iter()
                    .find(|wall| Some(wall.0) == line.edge)
                    .unwrap();
                for &corner in &chain.corners {
                    let y = f64::from(s.vertices()[corner as usize][1]) - base;
                    top = top.max(y);
                    foot = foot.min(y);
                    over = over.max(y - surveyed);
                }
            }
            beyond = beyond.max(over);
            if -foot > RULES.plinth + AIM {
                high.insert(id);
            }
            widest = widest.max(under_the_stone(&p.pads[0], s));

            let outcome = match finish_on(p, s, &chains, &[]) {
                Ok(f) => match open_doorway(p, &f) {
                    Ok(()) => "ok".to_owned(),
                    Err(e) => {
                        other.push(format!("{id} {e}"));
                        e
                    }
                },
                Err(e) if e.fault == Fault::GroundTooHigh => {
                    refused.insert(id);
                    let [limit, y] = e.comparison.unwrap();
                    format!("ground {:.3} over its limit", y - limit)
                }
                Err(e) => {
                    other.push(format!("{id} {e}"));
                    format!("{:?}", e.fault)
                }
            };
            let slope = steepest(lot, s);
            if slope > RULES.ramp_grade {
                steep.push((id, (slope * 1000.).round() / 1000.));
            }
            println!(
                "T2B_STREET\t{case}\t{id}\t{:?}\t{top:.3}\t{:.3}\t{over:+.4}\t{slope:.3}\t{outcome}",
                seat.verdict, -foot
            );
        }
        // For review only. A quarter metre beside a landing can be steeper
        // than the whole link, which the seats already keep to its grade.
        println!("T2B_STEEP\t{case}\t{}\t{steep:?}", steep.len());

        let list: &[&str] = match (rebuilt, profile) {
            (true, _) => &[
                "named_gaunt_house",
                "named_glaziers_guild",
                "named_saint_marens",
            ],
            (_, GroundProfile::A) => REBUILD[0],
            _ => REBUILD[1],
        };
        let mut expected: BTreeSet<&str> = list.iter().copied().collect();
        expected.retain(|id| !uncontacted.contains(id));
        hidden.sort_unstable();
        short.sort_unstable();
        let mut check = |what: &str, actual: String, expected: String| {
            if actual != expected {
                wrong.push(format!("{case} {what}: {actual} expected {expected}"));
            }
        };
        let parted: &[_] = if steps.is_some() { &PARTED } else { &[] };
        check(
            "hidden walls",
            format!("{hidden:?}"),
            format!("{:?}", [&HIDDEN[..], parted].concat()),
        );
        check("short landings", format!("{short:?}"), format!("{SHORT:?}"));
        check(
            "ground refusals",
            format!("{refused:?}"),
            format!("{expected:?}"),
        );
        check(
            "tall bases",
            format!("{high:?}"),
            format!("{:?}", tall.iter().collect::<BTreeSet<_>>()),
        );
        check("other faults", format!("{other:#?}"), "[]".to_owned());
        check(
            "open joint",
            (widest > 1e-6).to_string(),
            "false".to_owned(),
        );
        check(
            "above the survey",
            (beyond > AIM).to_string(),
            "false".to_owned(),
        );
        println!(
            "T2B_TOTAL\t{case}\thouses {}\trefused {}\tother {}\twidest joint {widest:.7}\tabove the survey {beyond:+.4}",
            plans.len(),
            refused.len(),
            other.len()
        );

        // Control: a house 5 cm lower than its seat no longer meets the street.
        let at = lots
            .iter()
            .position(|l| l.building.id == "omb_f0082")
            .unwrap();
        let mut lowered = plans[at].clone();
        for pad in &mut lowered.pads {
            pad.world_y -= 0.05;
        }
        assert_eq!(finish(&lowered, s, &[]).unwrap_err().fault, Fault::NotLevel);

        if steps.is_some() {
            let level = RAISED.1[usize::from(profile == GroundProfile::B)];
            beside_the_flights(&before, &city, terrain, level);
        }
        before = city.seats;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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

    let (level, none) = picture_ground(GroundProfile::Flat, &[yard]);
    assert!(none.is_empty());
    close(height(&level, [-350., -95.]), 0.8, 1e-6);
    close(height(&level, [-330., -95.]), 0., 1e-6);

    let (hill, seats) = picture_ground(GroundProfile::A, &[yard]);
    close(height(&hill, [-350., -95.]), 0.8, 1e-6);
    assert_eq!(seats.len(), LOTS.len() - IN_THE_YARD.len());
    for seat in &seats {
        let id = &seat.building;
        assert!(!IN_THE_YARD.contains(&id.as_str()), "{id}");
        let lot = LOTS.iter().find(|lot| lot.building.id == *id).unwrap();
        let y = height(&hill, NAV.node_xz(lot.node));
        assert!((y - seat.landing_y).abs() < 1e-5, "{id} {y}");
    }
}
