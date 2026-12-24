//! Every ordinary house on the one street ground of the city, with the bank of
//! the Cut, the level places and all walls, landings and neighbours at once.
//!
//! One line per house goes to stdout, then the deviations together.
//!
//! The private pictures of the whole city stand on this same ground.

use super::{geometry::*, meets::*, *};
use cathedral_sim::street_surface::StreetInput;
use city::street_ground::StreetGround;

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

/// The street of the level city. It has no landings of its own.
pub(in crate::city) fn level_street(yards: &[Pad<'_>]) -> StreetSurface {
    let ramps = std::array::from_fn(|i| SupportId(900 + i as u32));
    let ground = StreetGround::new(&CITY, ROAD, ramps, &[]).unwrap();
    let terrain = Terrain::new(Profile::Flat).unwrap();
    let others = StreetInput {
        pads: yards,
        ..Default::default()
    };
    ground.build(|q| terrain.sample(q), &others).unwrap()
}

/// The middle of each part of a wall that no ground meets.
fn gaps([mut at, end]: [Xz; 2], stretches: &[Stretch]) -> Vec<Xz> {
    let mut gaps = Vec::new();
    for [from, to] in stretches.iter().map(|part| part.1).chain([[end; 2]]) {
        if len(sub(from, at)) > 1e-4 {
            gaps.push(lerp(at, from, 0.5));
        }
        at = to;
    }
    gaps
}

/// The ground ends at both faces of a terrace wall, half a metre apart, and so does the
/// base of a house where such a wall runs into it.
fn in_a_terrace_wall(p: Xz) -> bool {
    let near = |way: &[Xz]| {
        let along = sub(way[1], way[0]);
        let share = dot(along, sub(p, way[0])) / dot(along, along);
        let at = lerp(way[0], way[1], share.clamp(0., 1.));
        len(sub(p, at)) < 1.
    };
    let walls = cathedral_sim::terrain::walls().iter();
    walls.flat_map(|line| line.windows(2)).any(near)
}

/// The tallest base that a house may show.
pub(super) const PLINTH_M: f64 = 1.80;
/// These stand on the edge of a terrace and show a whole cellar storey to the lower one.
pub(super) const TALL: [&str; 3] = ["named_masons_lodge", "named_moorings_3", "omb_f0137"];
pub(super) const TALLEST_M: f64 = 3.32;

#[test]
fn every_house_stands_on_the_ground_of_the_whole_city() {
    /// The floors are in whole millimetres, and the base is measured to the centimetre.
    const ROUND_M: f64 = 0.01;
    let places = table::terraced();
    let seats = seats(&HOUSES, &places);
    let street = street_of(&seats, &[]);

    println!("T2B_STREET\thouse\tfloor\tlanding\tbase\tfit");
    let (mut hidden, mut short, mut tall, mut faults) = (vec![], vec![], vec![], vec![]);
    let (mut tallest, mut parted) = (0_f64, 0);
    for (lot, seat) in HOUSES.iter().zip(&seats) {
        let id = lot.building.id.as_str();
        let Place { floor, landing } = places[id];
        for (edge, stretches) in lot.walls.iter().enumerate() {
            let gaps = gaps(lot.wall(edge), stretches);
            if gaps.is_empty() {
                continue;
            }
            if gaps.into_iter().all(in_a_terrace_wall) {
                parted += 1;
            } else {
                hidden.push((id, edge, stretches.len()));
            }
        }
        let alone = Lot {
            facing: Vec::new(),
            ..lot.clone()
        };
        if alone.landing(places[id]).unwrap().outline != seat.landing.outline {
            short.push(id);
        }

        let (base, outcome) = match check(lot, floor, seat, &street) {
            Ok(base) => (base, "ok".to_owned()),
            Err(gap) => {
                faults.push(format!("{id} {gap:?}"));
                (f64::NAN, format!("{gap:?}"))
            }
        };
        if base > PLINTH_M + ROUND_M {
            tall.push(id);
        }
        tallest = tallest.max(base);
        println!("T2B_STREET\t{id}\t{floor:.3}\t{landing:+.3}\t{base:.3}\t{outcome}");
    }
    println!(
        "T2B_TOTAL\thouses {}\tfaults {}\tparted walls {parted}\ttallest base {tallest:.3}",
        seats.len(),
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
    assert!(tallest < TALLEST_M, "{tallest}");

    // Controls, all with one house of this street.
    let at = HOUSES.iter().position(|lot| lot.building.id == "omb_f0082");
    let (lot, good) = (&HOUSES[at.unwrap()], &seats[at.unwrap()]);
    let floor = places["omb_f0082"].floor;
    let result = |floor: f64, change: &dyn Fn(&mut Seat)| {
        let mut seat = good.clone();
        change(&mut seat);
        check(lot, floor, &seat, &street)
    };
    assert!(result(floor, &|_| ()).is_ok());
    // On a lower floor the ground comes too near a window before it is too high on a wall.
    assert!(result(floor - 0.35, &|_| ()).is_ok());
    let low = result(floor - 0.40, &|_| ());
    assert!(matches!(low, Err(Gap::TooHigh { .. })), "{low:?}");
    let sunk = result(floor, &|seat| seat.landing.world_y -= 0.05);
    assert!(matches!(sunk, Err(Gap::NotLevel { .. })), "{sunk:?}");
    // Half a metre farther out the street has its own slope, though all of the edge that it
    // shares with this landing is level.
    let long = result(floor, &|seat| {
        for p in &mut seat.landing.outline[2..] {
            *p = offset(*p, lot.out(), 0.5);
        }
    });
    assert!(matches!(long, Err(Gap::NotLevel { .. })), "{long:?}");
    // There is no street inside the house.
    let inside = result(floor, &|seat| {
        for p in &mut seat.landing.outline {
            *p = offset(*p, lot.out(), -0.2);
        }
    });
    assert!(matches!(inside, Err(Gap::Uncovered { .. })), "{inside:?}");
    // A station that the street does not have, the wall of another edge, and none at all.
    let front = lot.walls[..lot.door.edge]
        .iter()
        .map(Vec::len)
        .sum::<usize>();
    let moved = result(floor, &|seat| {
        let line = &mut seat.walls[front].xz;
        line[1] = lerp(line[0], line[1], 0.99);
    });
    let swapped = result(floor, &|seat| {
        seat.walls[front].boundary = seat.walls[(front + 1) % seat.walls.len()].boundary;
    });
    let lost = result(floor, &|seat| seat.walls[front].boundary = u32::MAX);
    for open in [moved, swapped, lost] {
        assert!(
            matches!(open, Err(Gap::Open { edge, .. }) if edge == lot.door.edge),
            "{open:?}"
        );
    }
}

#[test]
fn the_pictures_get_every_landing_and_the_yard_of_another_owner() {
    // The size of the yard in the River Gate, between its towers.
    let yard = Pad {
        id: 0x4000_0000,
        support: ROAD,
        xz: &[[-366., -111.], [-366., -78.], [-336., -78.], [-336., -111.]],
        world_y: 0.8,
        blend_m: 5.,
    };
    let height = |s: &StreetSurface, q: Xz| s.point_on(ROAD, q).unwrap().world_y;

    let level = level_street(&[yard]);
    close(height(&level, [-350., -95.]), 0.8, 1e-6);
    close(height(&level, [-330., -95.]), 0., 1e-6);

    let places = table::terraced();
    let hill = terraced_street(&places, &[yard]);
    close(height(&hill, [-350., -95.]), 0.8, 1e-6);
    for lot in HOUSES.iter() {
        let id = &lot.building.id;
        let y = height(&hill, lot.stop);
        assert!((y - places[id].landing_y()).abs() < 1e-5, "{id} {y}");
    }
}
