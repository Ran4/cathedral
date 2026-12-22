//! Level ground below the gates and the wells of the terraced city.
//!
//! On the hills before it every gate stands on a level place of the terrain, and
//! these six wells stand nearly level. The terraces are fitted to their streets,
//! and there the ground slopes below all of them. The other wells have a level of
//! their own in `street_ground`.

use super::{Profile, Terrain};
use crate::city::{
    plan,
    street_ground::StreetGround,
    wall_ground::{
        Gate, Rect, WallFault,
        stand::{self, River},
    },
};
use cathedral_sim::{
    street_surface::{Pad, StreetInput, SupportId, Xz, goes_through},
    terrain::walls,
};

/// A well, with the corners of its level ground from the middle of it. Its
/// aprons, troughs and drains stand inside, but for the sides of two aprons with
/// a terrace wall beside them: the low X of the Ford Well by a hand, and the high
/// X of the Reed Cistern, whose apron is half a metre high and hides the slope.
const WELLS: [(&str, [Xz; 2]); 6] = [
    ("ford_well", [[-5.2, -4.5], [5.5, 4.9]]),
    ("step_cistern", [[-4.4, -3.0], [3.5, 4.8]]),
    ("tenter_cistern", [[-3.8, -5.6], [3.8, 4.5]]),
    ("lodge_well", [[-4.5, -3.5], [4.5, 3.5]]),
    ("reed_cistern", [[-4.7, -4.8], [1.6, 5.2]]),
    ("bitter_well", [[-3.0, -2.5], [3.0, 2.8]]),
];

pub(super) struct Yard {
    pub ring: [Xz; 4],
    pub world_y: f64,
}

/// The yards that a city needs. `lift` gives the floor of a building. River Gate
/// has its own height in every city, and is always the terrain's at its middle.
pub(super) fn yards(profile: Profile, river: &River, lift: &dyn Fn(&str) -> f32) -> Vec<Yard> {
    if profile != Profile::City {
        let [min, max] = river.plate.map(|p| p.to_array().map(f64::from));
        return vec![Yard {
            ring: Rect { min, max }.corners(),
            world_y: river.gate.bottom_y.into(),
        }];
    }
    let city = plan::load();
    let floor = |id: &str| match id {
        "gate_river_1" | "gate_river_2" => river.gate.bottom_y,
        _ => lift(id),
    };
    let gates = stand::yards(&city, &floor).unwrap_or_else(|fault| panic!("{fault}"));
    let gates = gates.into_iter().map(|seat| Yard {
        ring: seat.ring_xz,
        world_y: seat.world_y,
    });
    let field = Terrain::new(profile).unwrap();
    let wells = WELLS.map(|(id, corners)| {
        let well = city.fixtures.iter().find(|fixture| fixture.id == id);
        let middle = well.unwrap_or_else(|| panic!("no {id}")).position;
        let middle = middle.map(f64::from);
        let [min, max] = corners.map(|way| [0, 1].map(|k| f64::from((middle[k] + way[k]) as f32)));
        let [world_y, ..] = field.sample(middle).unwrap();
        Yard {
            ring: Rect { min, max }.corners(),
            world_y,
        }
    });
    gates.chain(wells).collect()
}

/// The floors of the towers in the design of the terraced city.
fn floor(id: &str) -> f32 {
    let gates = [
        ("gate_wool", 8.4),
        ("gate_stone", 11.),
        ("gate_harne", 8.),
        ("gate_reed", 1.25),
    ];
    let gate = gates.into_iter().find(|(gate, _)| id.starts_with(gate));
    gate.unwrap_or_else(|| panic!("{id} has no floor here")).1
}

/// They stand level, and the street behind a terrace wall beside them stays as it
/// was. Two divisions of one slope differ by some centimetres here and there.
#[test]
fn every_gate_and_well_of_the_terraced_city_stands_level() {
    const LAND: SupportId = SupportId(3);
    const STEPS: usize = 40;
    const BLEND_M: f64 = 5.;
    let city = plan::load();
    let field = Terrain::new(Profile::City).unwrap();
    let yards = yards(Profile::City, &stand::river(&city, &field), &floor);
    let pads: Vec<_> = (1..)
        .zip(&yards)
        .map(|(id, yard)| Pad {
            id,
            support: LAND,
            xz: &yard.ring,
            world_y: yard.world_y,
            blend_m: BLEND_M,
        })
        .collect();
    let ramps = std::array::from_fn(|i| SupportId(21 + i as u32));
    let streets = StreetGround::terraced(&city, LAND, ramps, &[]).unwrap();
    let build = |pads: &[Pad]| {
        let others = StreetInput {
            pads,
            ..Default::default()
        };
        streets.build(|p| field.sample(p), &others).unwrap()
    };
    let grounds = [build(&[]), build(&pads)];
    let mut sloping = Vec::new();
    let (mut behind, mut moved) = (0, 0);
    for yard in &yards {
        let [min, _, max, _] = yard.ring;
        let count = [0, 1].map(|k| ((max[k] - min[k] + 2. * BLEND_M) * 2.) as u32);
        for i in 0..=count[0] {
            for j in 0..=count[1] {
                let p = [(min[0], i), (min[1], j)]
                    .map(|(low, step)| low - BLEND_M + f64::from(step) * 0.5);
                let edge = [0, 1].map(|k| p[k].clamp(min[k], max[k]));
                let through = |wall: &[Xz; 4]| goes_through(wall, p, edge);
                if !streets.walls().iter().any(through) {
                    continue;
                }
                let hits = grounds.each_ref().map(|ground| ground.point_on(LAND, p));
                if let [Some(before), Some(after)] = hits {
                    behind += 1;
                    moved += usize::from((before.world_y - after.world_y).abs() > 0.1);
                }
            }
        }
        let (mut off, mut asked) = ([0_f64; 2], 0);
        for i in 0..=STEPS {
            for j in 0..=STEPS {
                let share = [i, j].map(|n| n as f64 / STEPS as f64);
                let p = [0, 1].map(|k| min[k] + (max[k] - min[k]) * share[k]);
                // There is no ground below the towers.
                for (off, ground) in off.iter_mut().zip(&grounds) {
                    if let Some(hit) = ground.point_on(LAND, p) {
                        asked += 1;
                        *off = off.max((hit.world_y - yard.world_y).abs());
                    }
                }
            }
        }
        assert!(asked > 500, "{asked}");
        assert!(off[1] < 1e-5, "{off:?} at {min:?}");
        sloping.push(off[0]);
    }
    eprintln!("T7A_YARDS behind={behind} moved={moved} without them {sloping:.3?}");
    assert!(behind > 250 && moved * 20 < behind, "{moved} of {behind}");
    assert_eq!(sloping.len(), 11);
    assert!(sloping.iter().filter(|off| **off > 0.15).count() > 4);
}

/// Level ground through a terrace wall would lift the lower street to the upper.
/// Every yard ends before the stone of the walls, which are half a metre thick.
#[test]
fn no_terrace_wall_reaches_a_yard() {
    const HALF_M: f64 = 0.25;
    let city = plan::load();
    let field = Terrain::new(Profile::City).unwrap();
    let yards = yards(Profile::City, &stand::river(&city, &field), &floor);
    let reached = |[min, _, max, _]: [Xz; 4]| {
        walls().iter().flat_map(|wall| wall.windows(2)).any(|way| {
            (0..=200).any(|i| {
                let share = f64::from(i) / 200.;
                let [x, z] = [0, 1].map(|k| {
                    let at = way[0][k] + (way[1][k] - way[0][k]) * share;
                    at - at.clamp(min[k], max[k])
                });
                x.hypot(z) < HALF_M
            })
        })
    };
    for yard in &yards {
        assert!(!reached(yard.ring), "{:?}", yard.ring);
    }
    // The whole apron of the Reed Cistern would reach the wall beside it.
    let apron = Rect {
        min: [-201., -232.1],
        max: [-192., -223.5],
    };
    assert!(reached(apron.corners()));
}

#[test]
fn a_gate_needs_two_towers_on_one_floor_and_the_hills_only_river_gates_yard() {
    let city = plan::load();
    let crooked = |id: &str| floor(id) + if id == "gate_stone_2" { 0.1 } else { 0. };
    let found = stand::yards(&city, &|id| match id {
        "gate_river_1" | "gate_river_2" => 0.8,
        _ => crooked(id),
    });
    assert!(matches!(found, Err(WallFault::InvalidGate(Gate::Stone))));
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let river = stand::river(&city, &Terrain::new(profile).unwrap());
        let yards = yards(profile, &river, &floor);
        assert_eq!(yards.len(), 1);
        assert_eq!(yards[0].world_y, f64::from(river.gate.bottom_y));
        let [min, _, max, _] = yards[0].ring;
        let plate = river.plate.map(|p| p.to_array().map(f64::from));
        assert_eq!([min, max], plate);
    }
}
