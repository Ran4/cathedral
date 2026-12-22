//! Every ordinary house on the one street ground of the city, with the bank of
//! the Cut, the level places and all walls, landings and neighbours at once. A
//! lot built alone, as in whole_city.rs, has no bank, no neighbour's landing,
//! no facing wall and no hidden wall.
//!
//! One line per house and case goes to stdout, then the deviations together.
//!
//! The private pictures of the whole city stand on this same ground.

use super::{whole_city::*, *};
use std::collections::{BTreeMap, BTreeSet};
use street::{StreetInput, StreetSurface, city::CityGround};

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

/// Name every wall after its boundary in the divided ground.
fn attach(lots: &[Lot], ground: &CityGround) -> Vec<Lot> {
    let houses: BTreeMap<_, _> = solid()
        .map(|(id, b, ring)| (b.id.as_str(), (id, ring)))
        .collect();
    let mut walls: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for wall in ground.walls() {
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
            let stretches: Vec<_> = ids
                .into_iter()
                .map(|id| {
                    let xz = &ground.line(id).unwrap().xz;
                    (BoundaryKey { support: ROAD, id }, [xz[0], xz[xz.len() - 1]])
                })
                .collect();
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
    plans: &[FoundationPlan],
    terrain: Terrain,
    drains: &[Drain],
    yards: &[street::Pad<'_>],
) -> StreetSurface {
    let mut ground = street_ground();
    for line in plans.iter().flat_map(|p| &p.boundaries) {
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
    street: StreetSurface,
}

/// Seat the houses together and build their one street. `rebuilt` makes the
/// changes agreed for proposal A.
fn delivery(terrain: Terrain, rebuilt: bool, yards: &[street::Pad<'_>]) -> Delivery {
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
    let mut seats = town(&drafts(&lots, terrain), &rules, terrain, &drains);

    let mut lots = attach(&lots, STREET.city());
    lots.retain(|lot| !IN_THE_YARD.contains(&lot.building.id.as_str()));
    seats.retain(|seat| !IN_THE_YARD.contains(&seat.building.as_str()));
    let plans: Vec<_> = lots
        .iter()
        .zip(&seats)
        .map(|(lot, seat)| lot.seated(seat, terrain).unwrap_or_else(|e| panic!("{e}")))
        .collect();
    let street = deliver(&plans, terrain, &drains, yards);
    Delivery {
        lots,
        seats,
        plans,
        street,
    }
}

/// The ground of the whole city as the delivered tables have it: A with the
/// agreed rebuilds, B without them. A level city has no landings of its own.
/// `yards` are the pads of the other owners, on [ROAD]. Their ids start above
/// those of the houses, which count from one.
pub(in crate::city) fn picture_ground(
    profile: GroundProfile,
    yards: &[street::Pad<'_>],
) -> (StreetSurface, Vec<TownSeat>) {
    let terrain = Terrain::new(profile).unwrap();
    if profile == GroundProfile::Flat {
        return (deliver(&[], terrain, &[], yards), Vec::new());
    }
    let city = delivery(terrain, profile == GroundProfile::A, yards);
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

#[test]
fn every_house_stands_on_the_ground_of_the_whole_city() {
    let mut wrong = Vec::new();

    println!("T2B_STREET\tcase\thouse\tverdict\tground\tbase\tsurvey\tsteepest\tfit");
    for (case, profile, rebuilt, uncontacted, tall) in [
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
    ] {
        let terrain = Terrain::new(profile).unwrap();
        let Delivery {
            lots,
            seats,
            plans,
            street: s,
        } = delivery(terrain, rebuilt, &[]);

        let mut hidden = Vec::new();
        let (mut short, mut refused, mut high) = (vec![], BTreeSet::new(), BTreeSet::new());
        let (mut other, mut steep) = (Vec::new(), Vec::new());
        let (mut widest, mut beyond) = (0_f64, f64::MIN);
        for ((lot, seat), p) in lots.iter().zip(&seats).zip(&plans) {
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
            let chains: Vec<_> = p
                .boundaries
                .iter()
                .map(|line| s.boundary(ROAD, line.key.id).unwrap())
                .collect();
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
            widest = widest.max(under_the_stone(&p.pads[0], &s));

            let outcome = match finish_on(p, &s, &chains, &[]) {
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
            let slope = steepest(lot, &s);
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
        check("hidden walls", format!("{hidden:?}"), format!("{HIDDEN:?}"));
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
        assert_eq!(
            finish(&lowered, &s, &[]).unwrap_err().fault,
            Fault::NotLevel
        );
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
