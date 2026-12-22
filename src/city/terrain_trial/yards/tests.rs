use super::*;
use crate::city::{
    foundations::{FLOORS, TERRACED, column},
    street_ground::StreetGround,
    wall_ground::{Gate, WallFault},
};
use cathedral_sim::{
    street_surface::{Pad, StreetInput, SupportId, goes_through},
    terrain::walls,
};

/// The floors of the houses of the terraced city.
fn floors() -> impl Fn(&str) -> f32 {
    let floors = column(TERRACED, "floor", FLOORS);
    move |id: &str| floors[id] as f32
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
    let yards = yards(Profile::City, &stand::river(&city, &field), &floors());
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
    let yards = yards(Profile::City, &stand::river(&city, &field), &floors());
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
fn a_gate_needs_two_towers_on_one_floor_and_river_gate_the_height_of_its_leaves() {
    let city = plan::load();
    let floors = floors();
    let crooked = |id: &str| floors(id) + if id == "gate_stone_2" { 0.1 } else { 0. };
    let found = stand::yards(&city, &crooked);
    assert!(matches!(found, Err(WallFault::InvalidGate(Gate::Stone))));
    // The level city has no other yard.
    for (profile, count) in [(Profile::Flat, 1), (Profile::City, 11)] {
        let river = stand::river(&city, &Terrain::new(profile).unwrap());
        let plate = river.plate.map(|p| p.to_array().map(f64::from));
        let yards = yards(profile, &river, &floors);
        assert_eq!(yards.len(), count);
        let below = yards
            .iter()
            .find(|yard| [yard.ring[0], yard.ring[2]] == plate);
        let height = below.map(|yard| yard.world_y);
        assert_eq!(height, Some(f64::from(river.gate.bottom_y)));
    }
}
