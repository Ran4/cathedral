//! The stairs of the terraced city, in the holes that its ground has for them.
//!
//! The table in `terrain::stairs` says where each of them goes and how high its
//! corners are. Its treads are drawn like those of the trial steps, and what is seen
//! below them at the sides is fieldstone. `terrain::shoulders` has the rows of stone
//! that lie on the street beside them. A body stands on the stone itself.

use bevy::prelude::*;
use cathedral_sim::terrain::{Shoulder, Stair, shoulders, stairs};

use super::stair::{
    Axis, FIELDSTONE, FIELDSTONE_M, PAVING_M, Treads, draw_treads, grain, joints, stone,
};
use super::*;
use crate::city::{CityMaterials, MeshData, spawn_batch};
use crate::controller::CollisionWorld;

#[cfg(test)]
mod tests;

/// A flight up to the church is of its own light stone. The others are of the stone
/// of the streets, which gets as dark as they do in the rain.
const CHURCH_Y: f64 = 29.5;
/// How far the stone goes on below the lowest street beside it.
const BELOW_M: f32 = 0.4;
/// The slab of a tread at the side of a flight, with the fieldstone under it.
const SLAB_M: f32 = 0.14;
/// The street beside a stair is asked this far from it. The table keeps it 5 cm from
/// every wall and house.
const BESIDE_M: f64 = 0.03;
/// A stair in a street has the street at its sides, no farther below than this.
const OPEN_M: f32 = 0.35;
/// The stones along its sides: how wide, how far in over the treads, how far over the
/// slope, how tall and about how long.
const STRING_M: f64 = 0.30;
const INTO_M: f64 = 0.06;
const STRING_OVER_M: f32 = 0.13;
const STRING_TALL_M: f32 = 0.55;
const STRING_LONG_M: f64 = 1.2;
/// A dressed stone has six faces, each with corners of its own.
const STONE_CORNERS: usize = 24;
/// About how wide one stone is in a row beside a stair.
const SHOULDER_M: f64 = 1.1;
/// A tread that falls to one side has level solids no wider than this.
const PIECE_M: f64 = 1.5;
/// About one slab of a landing.
const FLAG_M: f64 = 0.8;

/// The stone by material, and what stops and carries a body: outline, bottom and
/// top.
#[derive(Default)]
pub(super) struct StepStone {
    pub light: MeshData,
    pub paving: MeshData,
    pub sides: MeshData,
    pub solids: Vec<([[f32; 2]; 4], [f32; 2])>,
}

/// The holes of the stairs, with what the street meets along each side.
pub(super) fn holes() -> Vec<(Quad, [EdgeKind; 4])> {
    let sides = [
        EdgeKind::Drop,
        EdgeKind::Ramp,
        EdgeKind::Drop,
        EdgeKind::Ramp,
    ];
    let hole = |stair: &Stair| {
        (
            stair.outline().map(|p| p.map(|v| f64::from(v as f32))),
            sides,
        )
    };
    stairs().iter().map(hole).collect()
}

/// The parts of a stair that are level across the way up, each from where to where
/// along it and how many steps it is up. Half a tread at either end is level with the
/// street.
fn treads(stair: &Stair) -> Vec<([f64; 2], u32)> {
    let long = stair.length();
    if stair.steps == 0 {
        return vec![([0.0, long], 0)];
    }
    let tread = long / f64::from(stair.steps);
    let riser = |step: u32| ((f64::from(step) - 0.5) * tread).clamp(0.0, long);
    let part = |step: u32| ([riser(step), riser(step + 1)], step);
    (0..=stair.steps).map(part).collect()
}

fn share(stair: &Stair, step: u32) -> f64 {
    f64::from(step) / f64::from(stair.steps.max(1))
}

/// All the stone of one stair. `street` is the height of the street around it.
fn raise(out: &mut StepStone, number: usize, stair: &Stair, street: &dyn Fn(Vec2) -> f32) {
    let axis = Axis {
        from: stair.foot,
        to: stair.head,
    };
    let long = stair.length();
    // How far the street beside it is below the slope of the stair, for each side.
    let falls = [0, 1].map(|k| {
        let out = [-BESIDE_M, BESIDE_M][k];
        [0.02, 0.25, 0.5, 0.75, 0.98].map(|share| {
            let side = stair.reach(share)[k];
            let at = axis.at(long * share, side + out).map(|v| v as f32);
            let y = stair.at(share, side) as f32;
            [y, y - street(Vec2::from_array(at))]
        })
    });
    let lowest = stair.heights[0][0].min(stair.heights[0][1]) as f32;
    let beside = falls.iter().flatten().map(|[y, fall]| y - fall);
    let bottom = beside.fold(lowest, f32::min) - BELOW_M;
    let light = stair.at(1.0, 0.0) > CHURCH_Y;
    let mesh = if light {
        &mut out.light
    } else {
        &mut out.paving
    };
    if stair.steps == 0 {
        landing(mesh, number, stair, &axis);
    } else {
        let tread_m = long / f64::from(stair.steps);
        let height = |step: usize, side: f64| {
            let up = share(stair, step as u32);
            let [left, right] = stair.reach(up);
            stair.at(up, side.clamp(left, right)) as f32 + PAVING_M
        };
        let flight = Treads {
            axis: &axis,
            first_row: 100 * (number + 1),
            first_riser_m: tread_m * 0.5,
            tread_m,
            steps: stair.steps as usize,
            walls: stair.sides,
            height: &height,
        };
        draw_treads(mesh, &flight);
        for (k, falls) in falls.iter().enumerate() {
            // A stair that comes out from a wall has nothing beside it.
            if falls[2..].iter().all(|[_, fall]| *fall < OPEN_M) {
                string(mesh, number * 2 + k, stair, &axis, k);
            }
        }
    }

    let corner = |along: f64, side: f64, y: f32| {
        let [x, z] = axis.at(along, side).map(|v| v as f32);
        Vec3::new(x, y, z)
    };
    let narrow = |[left, right]: Xz, part: f64| left + (right - left) * part;
    let wide = stair.sides.map(|[left, right]| right - left);
    let pieces = (wide[0].max(wide[1]) / PIECE_M).ceil().max(1.0);
    for ([from, to], step) in treads(stair) {
        let up = share(stair, step);
        let ends = [from, to].map(|along| (along, stair.reach(along / long)));
        for i in 0..pieces as u32 {
            let parts = [i, i + 1].map(|i| f64::from(i) / pieces);
            let [(from, foot), (to, head)] = ends;
            let outline = [
                (from, narrow(foot, parts[0])),
                (to, narrow(head, parts[0])),
                (to, narrow(head, parts[1])),
                (from, narrow(foot, parts[1])),
            ];
            let outline = outline.map(|(along, side)| axis.at(along, side).map(|v| v as f32));
            let middle = narrow(stair.reach(up), (parts[0] + parts[1]) * 0.5);
            out.solids
                .push((outline, [bottom, stair.at(up, middle) as f32]));
        }
        // What is seen of the stone at the sides, below the slab of the tread.
        for (k, [a, b]) in [[ends[1], ends[0]], ends].into_iter().enumerate() {
            let top = stair.at(up, stair.reach(up)[k]) as f32 + PAVING_M - SLAB_M;
            let foot = [a, b].map(|(along, reach)| corner(along, reach[k], bottom));
            panel(&mut out.sides, foot, top);
        }
    }
    if stair.steps == 0 {
        let top = stair.at(0.0, 0.0) as f32 + PAVING_M - SLAB_M;
        let [[a, b], [c, d]] = stair.sides;
        for (along, [a, b]) in [(0.0, [a, b]), (long, [d, c])] {
            let foot = [corner(along, a, bottom), corner(along, b, bottom)];
            panel(&mut out.sides, foot, top);
        }
    }
}

/// A row of stones along one side of a stair in a street. It goes from the ends of the
/// treads over the gap to the wall or the house, and into that.
fn string(mesh: &mut MeshData, row: usize, stair: &Stair, axis: &Axis, k: usize) {
    let long = stair.length();
    let count = (long / STRING_LONG_M).round().max(1.0) as usize;
    let along = joints([0.0, long], count, "string", row);
    for (i, reach) in along.windows(2).enumerate() {
        let shade = 0.70 + 0.10 * grain("string shade", row, i) as f32;
        mesh.set_brush([shade; 3]);
        let edge = |s: f64| stair.reach((s / long).clamp(0.0, 1.0))[k];
        let sides = |s: f64| match k {
            0 => [edge(s) + INTO_M - STRING_M, edge(s) + INTO_M],
            _ => [edge(s) - INTO_M, edge(s) - INTO_M + STRING_M],
        };
        let y = |s: f64, up: bool| {
            let y = stair.at((s / long).clamp(0.0, 1.0), edge(s)) as f32 + STRING_OVER_M;
            if up { y } else { y - STRING_TALL_M }
        };
        let reach = [reach[0], reach[1]];
        fitted(mesh, axis, reach, [0.0, 1.0], STRING_TALL_M, sides, y);
    }
    mesh.reset_brush();
}

/// A stone between two lines along the axis that need not go straight along it. `part` is
/// how much of the width between them it takes. It leaves room for the joints.
fn fitted(
    mesh: &mut MeshData,
    axis: &Axis,
    reach: Xz,
    part: Xz,
    tall: f32,
    sides: impl Fn(f64) -> Xz,
    y: impl Fn(f64, bool) -> f32,
) {
    const JOINT_M: f64 = 0.003;
    let [left, right] = sides((reach[0] + reach[1]) * 0.5);
    let wide = right - left;
    stone(
        mesh,
        axis,
        [reach[0] + JOINT_M, reach[1] - JOINT_M],
        [part[0] * wide + JOINT_M, part[1] * wide - JOINT_M],
        tall,
        |s, _, up| y(s, up),
    );
    // Made as a straight box beside the axis, and moved out between the lines.
    let first = mesh.positions.len() - STONE_CORNERS;
    for p in &mut mesh.positions[first..] {
        let [s, side] = axis.local([p[0], p[2]].map(f64::from));
        let [left, right] = sides(s);
        let side = left + (right - left) * side / wide;
        let [x, z] = axis.at(s, side).map(|v| v as f32);
        (p[0], p[2]) = (x, z);
    }
}

/// The stones of one row beside a stair, each from below the street to its own level.
fn shoulder(out: &mut StepStone, number: usize, row: &Shoulder, street: &dyn Fn(Vec2) -> f32) {
    let [a, b, c, d] = row.outline;
    // Up along the left side, straight across the beginning.
    let axis = Axis {
        from: a,
        to: [a[0] + d[1] - a[1], a[1] - d[0] + a[0]],
    };
    let ([long, to_left], [_, to_right], [_, wide]) = (axis.local(b), axis.local(c), axis.local(d));
    let sides = |s: f64| [to_left * s / long, wide + (to_right - wide) * s / long];
    // It goes a little way in over the treads of its stair.
    let middle = |p: Xz, q: Xz| [0, 1].map(|k| (p[k] + q[k]) * 0.5);
    let inner = [middle(a, b), middle(c, d)];
    let mut churches = stairs()
        .iter()
        .filter(|stair| stair.at(1.0, 0.0) > CHURCH_Y);
    let mesh = if churches.any(|stair| inner.iter().any(|&p| stair.holds(p))) {
        &mut out.light
    } else {
        &mut out.paving
    };
    for i in 0..row.stones {
        let reach = [i, i + 1].map(|i| long * f64::from(i) / f64::from(row.stones));
        let ([l0, r0], [l1, r1]) = (sides(reach[0]), sides(reach[1]));
        let corners = [
            (reach[0], l0),
            (reach[1], l1),
            (reach[1], r1),
            (reach[0], r0),
        ];
        let outline = corners.map(|(s, side)| axis.at(s, side).map(|v| v as f32));
        let beside = outline.map(|p| street(Vec2::from_array(p)));
        let top = row.top(i) as f32;
        let bottom = beside.into_iter().fold(top, f32::min) - BELOW_M;
        out.solids.push((outline, [bottom, top]));
        let place = number * 16 + i as usize;
        let count = (((r0 - l0 + r1 - l1) * 0.5) / SHOULDER_M).round().max(1.0) as usize;
        let parts = joints([0.0, 1.0], count, "shoulder", place);
        for (k, part) in parts.windows(2).enumerate() {
            let shade = 0.70 + 0.10 * grain("shoulder shade", place, k) as f32;
            mesh.set_brush([shade; 3]);
            let (part, tall) = ([part[0], part[1]], top + PAVING_M - bottom);
            let y = |_: f64, up: bool| if up { bottom + tall } else { bottom };
            fitted(mesh, &axis, reach, part, tall, sides, y);
        }
    }
    mesh.reset_brush();
}

/// An upright face of fieldstone. Its foot goes to the right for whoever looks at it.
fn panel(mesh: &mut MeshData, [a, b]: [Vec3; 2], top: f32) {
    if top <= a.y || a == b {
        return;
    }
    let up = Vec3::Y * (top - a.y);
    let normal = (b - a).cross(Vec3::Y).normalize();
    let along = (b - a).normalize();
    let points = [a, b, b + up, a + up];
    // The pattern goes on from one tread to the next.
    let uvs = points.map(|p| Vec2::new(p.dot(along), p.y) / FIELDSTONE_M);
    mesh.quad(points, normal, uvs);
}

fn landing(mesh: &mut MeshData, number: usize, stair: &Stair, axis: &Axis) {
    let long = stair.length();
    let [left, right] = stair.sides[0];
    let top = stair.at(0.0, 0.0) as f32 + PAVING_M;
    let count = |metres: f64| (metres / FLAG_M).round().max(1.0) as usize;
    let rows = count(long);
    for row in 0..rows {
        let reach = [row, row + 1].map(|i| long * i as f64 / rows as f64);
        let across = joints(
            [left, right],
            count(right - left),
            "landing",
            number * 8 + row,
        );
        for (i, side) in across.windows(2).enumerate() {
            let shade = 0.74 + 0.10 * grain("landing shade", number * 8 + row, i) as f32;
            mesh.set_brush([shade; 3]);
            stone(
                mesh,
                axis,
                [reach[0] + 0.003, reach[1] - 0.003],
                [side[0] + 0.003, side[1] - 0.003],
                SLAB_M,
                |_, _, up| if up { top } else { top - SLAB_M },
            );
        }
    }
    mesh.reset_brush();
}

pub(super) fn step_stone(street: &dyn Fn(Vec2) -> f32) -> StepStone {
    let mut stone = StepStone::default();
    stone.sides.set_brush(FIELDSTONE);
    for (number, stair) in stairs().iter().enumerate() {
        raise(&mut stone, number, stair, street);
    }
    for (number, row) in shoulders().iter().enumerate() {
        shoulder(&mut stone, number, row, street);
    }
    stone
}

/// Draws the stairs, and carries whoever walks on them. Does nothing in a city
/// without terraces.
#[allow(dead_code)] // The private city calls it from `build_city`.
pub(in crate::city) fn build_steps(
    commands: &mut Commands,
    mesh_assets: &mut Assets<Mesh>,
    materials: &CityMaterials,
    collision_world: &mut CollisionWorld,
    ground: &StreetGround,
    street: &dyn Fn(Vec2) -> f32,
) {
    if ground.walls.is_empty() {
        return;
    }
    let stone = step_stone(street);
    eprintln!(
        "T1B_STEPS stairs={} shoulders={} solids={}",
        stairs().len(),
        shoulders().len(),
        stone.solids.len()
    );
    for (outline, [bottom, top]) in stone.solids {
        collision_world.add_convex_prism(&outline, bottom, top);
    }
    for (material, data, name) in [
        (&materials.limestone, stone.light, "Terrace stairs to the church"),
        (&materials.paving, stone.paving, "Terrace stairs"),
        (&materials.fieldstone, stone.sides, "Terrace stair sides"),
    ] {
        spawn_batch(commands, mesh_assets, material, data, name);
    }
}
