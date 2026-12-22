//! The stairs in the ground of the terraced city: where the street ends the stone
//! begins, and nobody finds a hole in them.
use super::*;
use crate::city::plan;
use cathedral_sim::terrain::{Profile as Model, Terrain};

const LAND: SupportId = SupportId(3);
/// The street before a stair is asked so far from its edge.
const BEFORE_M: f64 = 0.03;

fn inside(outline: &[[f32; 2]; 4], [x, z]: Xz) -> bool {
    let ring = outline.map(|p| p.map(f64::from));
    (0..4).all(|i| {
        let (a, b) = (ring[i], ring[(i + 1) % 4]);
        (b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0]) >= -1e-6
    })
}

/// Places at these shares of the width of a stair, after a share of the way up.
fn across<const N: usize>(stair: &Stair, up: f64, shares: [f64; N]) -> [f64; N] {
    let [left, right] = stair.reach(up);
    shares.map(|share| left + (right - left) * share)
}

#[test]
fn a_stair_is_stone_from_end_to_end_and_the_street_meets_it() {
    let field = Terrain::new(Model::City).unwrap();
    let ramps = std::array::from_fn(|i| SupportId(21 + i as u32));
    let ground = StreetGround::terraced(&plan::load(), LAND, ramps, &[]).unwrap();
    let mesh = ground.build(|p| field.sample(p), &StreetInput::default());
    let mesh = mesh.unwrap();
    let height = |p: Xz| Some(field.sample(p)?[0]);

    let (mut asked, mut met) = (0, 0);
    // The street against the stone, and against the table alone.
    let (mut worst, mut table, mut faults) = (0.0_f64, 0.0_f64, Vec::new());
    for (number, stair) in stairs().iter().enumerate() {
        let mut stone = StepStone::default();
        // As in the game: the drawn street, and the terrain where there is none.
        let street = |at: Vec2| {
            let p = at.to_array().map(f64::from);
            let hit = mesh.point_on(LAND, p).map(|hit| hit.world_y);
            hit.unwrap_or_else(|| height(p).unwrap()) as f32
        };
        raise(&mut stone, number, stair, &street);
        let flight = Flight::new(stair, &street);
        assert_eq!(stone.light.is_empty(), stair.at(1.0, 0.0) <= CHURCH_Y);
        assert_eq!(stone.paving.is_empty(), !stone.light.is_empty());

        let axis = Axis {
            from: stair.foot,
            to: stair.head,
        };
        let long = stair.length();
        for i in 0..60 {
            // Never right on a riser.
            let share = (f64::from(i) + 0.37) / 60.0;
            for side in across(stair, share, [0.02, 0.3, 0.6, 0.95]) {
                let along = long * share;
                let p = axis.at(along, side);
                asked += 1;
                // Nothing of the street comes up through it.
                if mesh.point_on(LAND, p).is_some() {
                    faults.push(format!("{number} has ground in it at {p:?}"));
                }
                let tops = stone.solids.iter().filter(|(ring, _)| inside(ring, p));
                let top = tops.map(|(_, [_, top])| *top).fold(f32::MIN, f32::max);
                let step = treads(stair)
                    .into_iter()
                    .rfind(|([from, to], _)| (*from..=*to).contains(&along));
                let off = (f64::from(top) - flight.top(step.unwrap().1, side)).abs();
                // A tread that falls to one side has level pieces.
                if off > 0.08 {
                    faults.push(format!("{number} is {off} off its stone at {p:?}"));
                }
            }
        }
        if stair.steps == 0 {
            continue;
        }
        for (along, share) in [(-BEFORE_M, 0.0), (long + BEFORE_M, 1.0)] {
            for side in across(stair, share, [0.1, 0.5, 0.9]) {
                // A house, a wall, a landing or the side of another stair can be there
                // instead.
                let beyond = axis.at(along + 5.0 * (along - long * share), side);
                if stairs().iter().any(|other| other.holds(beyond)) {
                    continue;
                }
                if let Some(hit) = mesh.point_on(LAND, axis.at(along, side)) {
                    met += 1;
                    let step = if share == 0.0 { 0 } else { stair.steps };
                    worst = worst.max((hit.world_y - flight.top(step, side)).abs());
                    table = table.max((hit.world_y - stair.at(share, side)).abs());
                }
            }
        }
    }
    eprintln!(
        "T1B_STAIRS stairs={} asked={asked} met={met} worst={worst:.3} table={table:.3} faults={}",
        stairs().len(),
        faults.len()
    );
    assert!(faults.is_empty(), "{faults:#?}");
    assert!(met > 4 * stairs().len(), "{met}");
    assert!(worst < 0.03, "{worst}");
    // Control: the table has straight ends, and the street has not.
    assert!((0.1..0.22).contains(&table), "{table}");

    // The rows beside them lie on the street, and it comes up through none of the stones.
    let mut stone = StepStone::default();
    for (number, row) in shoulders().iter().enumerate() {
        shoulder(&mut stone, number, row, &|at| {
            let p = at.to_array().map(f64::from);
            ground.street_y(height, p).unwrap() as f32
        });
    }
    let (mut asked, mut through) = (0, [0; 2]);
    let mut covers = [f64::INFINITY, f64::NEG_INFINITY];
    for (ring, [bottom, top]) in &stone.solids {
        let [a, b, c, d] = ring.map(|p| p.map(f64::from));
        for (s, w) in (0..36).map(|i| (f64::from(i % 6), f64::from(i / 6))) {
            let [s, w] = [s, w].map(|v| 0.02 + 0.96 * v / 5.0);
            let p = [0, 1].map(|k| {
                let (left, right) = (a[k] + (b[k] - a[k]) * s, d[k] + (c[k] - d[k]) * s);
                left + (right - left) * w
            });
            let Some(hit) = mesh.point_on(LAND, p) else {
                continue;
            };
            asked += 1;
            let over = f64::from(*top) - hit.world_y;
            covers = [covers[0].min(over), covers[1].max(over)];
            assert!(
                f64::from(*bottom) < hit.world_y,
                "nothing under it at {p:?}"
            );
            // Control: with the stones a third of a metre lower it does.
            through[0] += usize::from(over < 0.0);
            through[1] += usize::from(over < 0.33);
        }
    }
    eprintln!(
        "T1B_SHOULDERS rows={} stones={} asked={asked} through={through:?} over={covers:.2?}",
        shoulders().len(),
        stone.solids.len()
    );
    assert_eq!(through[0], 0);
    assert!(through[1] > 100, "{through:?}");
}
