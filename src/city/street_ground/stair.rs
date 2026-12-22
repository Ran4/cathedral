//! A trial of steps in a street, beside the same street as a slope.
//!
//! The street up from the Wickmarket gets level ground between two walls and
//! then eight steps, which take the whole climb. Nothing is filled up. The
//! ground outside the walls and above the steps stays as it is.
//!
//! The steps have one support, a slope through the middle of every tread. A
//! body on it is never more than half a step from the stone. Both its ends
//! are linked to the street like those of a ramp. The stones are only drawn,
//! and only the walls stop a body.

use bevy::prelude::*;

use super::cut::placed;
use super::*;
use crate::city::{CityMaterials, MeshData, add_dressed_stone, spawn_batch, stable_hash};
use crate::controller::CollisionWorld;

/// A straight line up a street. Places along it are given as metres from its
/// first point towards the second, and to the right of it.
pub(super) struct Axis {
    pub from: Xz,
    pub to: Xz,
}

impl Axis {
    fn along(&self) -> Xz {
        let d = [self.to[0] - self.from[0], self.to[1] - self.from[1]];
        d.map(|v| v / d[0].hypot(d[1]))
    }

    pub fn local(&self, [x, z]: Xz) -> Xz {
        let [ux, uz] = self.along();
        let [x, z] = [x - self.from[0], z - self.from[1]];
        [x * ux + z * uz, z * ux - x * uz]
    }

    pub fn at(&self, s: f64, side: f64) -> Xz {
        let [ux, uz] = self.along();
        [
            self.from[0] + ux * s - uz * side,
            self.from[1] + uz * s + ux * side,
        ]
    }

    pub fn ring(&self, [s0, s1]: Xz, [a, b]: Xz) -> Quad {
        let corners = [
            self.at(s0, a),
            self.at(s0, b),
            self.at(s1, b),
            self.at(s1, a),
        ];
        corners.map(|p| p.map(|v| f64::from(v as f32)))
    }
}

/// Two corners of the street called West Approach. All places here are given
/// as metres from the first towards the second, and metres to the right.
const FROM: Xz = [-17.5, 248.5];
const TO: Xz = [-7.0, 199.5];
const STREET: Axis = Axis { from: FROM, to: TO };
/// The ground leaves the slope here, beyond the last stall, and is level
/// `LEVEL_M` farther on. The walls begin here too.
const YARD_M: f64 = 26.0;
const LEVEL_M: f64 = 2.5;
const STEPS: usize = 8;
pub(super) const TREAD_M: f64 = 0.36;
const FIRST_RISER_M: f64 = 37.4;
/// The support reaches half a tread beyond the first and the last riser.
const FOOT_M: f64 = FIRST_RISER_M - TREAD_M * 0.5;
const HEAD_M: f64 = FIRST_RISER_M + TREAD_M * (STEPS as f64 - 0.5);
/// The walls end before the corner where most people turn off.
const END_M: f64 = 40.3;
/// The walls stand inside the seven metres of the street.
const HALF_M: f64 = 3.15;
const WALL_M: f64 = 0.35;
/// The place of the flight among the holes.
pub(super) const FLIGHT: u32 = 2;

/// How far the paving is drawn above the ground.
pub(super) const PAVING_M: f32 = 0.024;
/// The crown of a wall above the ground outside. A body steps up 0.22 m.
const PARAPET_M: f32 = 0.40;
const COPING_M: f32 = 0.12;
const LIP_M: f64 = 0.05;
/// A piece of wall that stops a body has a level top.
const PIECE_M: f64 = 0.72;
const BELOW_M: f32 = 0.25;
/// The fieldstone has this scale on the houses.
pub(super) const FIELDSTONE_M: f32 = 3.5;
/// The fieldstone of the houses gives back 3 % of the light and is black in
/// the shade. These walls are as light as the terrace walls.
pub(super) const FIELDSTONE: [f32; 3] = [3.5, 3.5, 3.5];

fn along() -> Xz {
    STREET.along()
}

/// Metres along the street and to the right of its middle.
fn local(p: Xz) -> Xz {
    STREET.local(p)
}

fn at(s: f64, side: f64) -> Xz {
    STREET.at(s, side)
}

fn ring(reach: Xz, sides: Xz) -> Quad {
    STREET.ring(reach, sides)
}

/// The two walls and the flight, with what the ground meets along each side.
/// The flight is cut a little way into both walls, so that they close it.
pub(super) fn holes() -> [(Quad, [EdgeKind; 4]); 3] {
    let wall = |side: f64| {
        let faces = [side * HALF_M, side * (HALF_M + WALL_M)];
        (ring([YARD_M, END_M], faces), [EdgeKind::Wall; 4])
    };
    let middle = HALF_M + WALL_M * 0.5;
    let open = [
        EdgeKind::Ramp,
        EdgeKind::Drop,
        EdgeKind::Ramp,
        EdgeKind::Drop,
    ];
    let flight = ring([FOOT_M, HEAD_M], [-middle, middle]);
    [wall(-1.0), wall(1.0), (flight, open)]
}

/// The regional ground with the level yard and the slope of the steps. The
/// lowest step is level with the yard, and the highest has the old ground's
/// small fall across the street.
pub(super) fn ground_y(terrain: impl Fn(Xz) -> Option<f64>, p: Xz) -> Option<f64> {
    let y = terrain(p)?;
    let [s, side] = local(p);
    if s <= YARD_M || s >= HEAD_M || side.abs() > HALF_M + WALL_M * 0.5 {
        return Some(y);
    }
    let yard = terrain(at(YARD_M, 0.0))?;
    if s <= FOOT_M {
        let share = ((s - YARD_M) / LEVEL_M).min(1.0);
        return Some(yard * share + y * (1.0 - share));
    }
    let head = terrain(at(HEAD_M, side))?;
    Some(yard + (head - yard) * (s - FOOT_M) / (HEAD_M - FOOT_M))
}

/// The stone by material, and the pieces of wall that stop a body: outline,
/// bottom and top.
#[derive(Default)]
pub(super) struct StairStone {
    pub steps: MeshData,
    pub copings: MeshData,
    pub walls: MeshData,
    pub solids: Vec<([[f32; 2]; 4], [f32; 2])>,
}

/// Asks for the height of the street only where the street itself goes on.
/// There is none under the walls and the steps.
struct Heights<'a>(&'a dyn Fn(Vec2) -> f32);

impl Heights<'_> {
    fn street(&self, s: f64, side: f64) -> f32 {
        (self.0)(Vec2::from_array(at(s, side).map(|v| v as f32)))
    }

    fn yard(&self) -> f32 {
        self.street(FOOT_M - 1.0, 0.0)
    }

    /// The top of the drawn stone after so many steps, zero for the yard.
    fn tread(&self, step: usize, side: f64) -> f32 {
        let within = HALF_M - 0.05;
        let head = self.street(HEAD_M + 0.01, side.clamp(-within, within));
        let share = step as f32 / STEPS as f32;
        self.yard() + (head - self.yard()) * share + PAVING_M
    }

    fn crown(&self, s: f64, wall: f64) -> f32 {
        self.street(s, wall * (HALF_M + WALL_M + 0.05)) + PARAPET_M
    }
}

/// One stone along the street: its reach there and to the side. `y` gives the
/// height of a corner, from its place and whether it is at the top. The box
/// is `tall` before it is moved.
pub(super) fn stone(
    mesh: &mut MeshData,
    axis: &Axis,
    [s0, s1]: Xz,
    [a, b]: Xz,
    tall: f32,
    y: impl Fn(f64, f64, bool) -> f32,
) {
    let [s, side] = [(s0 + s1) * 0.5, (a + b) * 0.5].map(|v| v as f32);
    let half = Vec3::new((b - a).abs() as f32, tall, (s1 - s0) as f32) * 0.5;
    placed(
        [mesh],
        // Seen along -Z the street climbs, and X is to the right of it.
        |[mesh]| add_dressed_stone(mesh, Vec3::new(side, 0.0, -s), half),
        |p| {
            let (s, side) = (-f64::from(p.z), f64::from(p.x));
            let [x, z] = axis.at(s, side).map(|v| v as f32);
            Vec3::new(x, y(s, side, p.y > 0.0), z)
        },
    );
}

/// A number from zero to one that belongs to one stone.
pub(super) fn grain(part: &str, i: usize, j: usize) -> f64 {
    f64::from(stable_hash(&format!("{part} {i} {j}")) % 1024) / 1023.0
}

/// Cuts a length into about equal parts whose joints are not in line.
pub(super) fn joints([lo, hi]: Xz, n: usize, part: &str, row: usize) -> Vec<f64> {
    let long = (hi - lo) / n as f64;
    let at = |i: usize| match i {
        0 => lo,
        i if i == n => hi,
        i => lo + long * (i as f64 + 0.5 * (grain(part, row, i) - 0.5)),
    };
    (0..=n).map(at).collect()
}

/// The stones of one flight.
pub(super) struct Treads<'a> {
    pub axis: &'a Axis,
    /// Gives the stones of each flight a grain of their own.
    pub first_row: usize,
    pub first_riser_m: f64,
    pub tread_m: f64,
    pub steps: usize,
    /// The two walls that the steps go in under, at the foot and at the head.
    pub walls: [Xz; 2],
    /// The top of the drawn stone after so many steps, at a place to the side.
    pub height: &'a dyn Fn(usize, f64) -> f32,
}

pub(super) fn draw_treads(mesh: &mut MeshData, flight: &Treads) {
    const JOINT_M: f64 = 0.004;
    const SUNK_M: f32 = 0.012;
    const LONG_M: f64 = 1.26;
    let &Treads {
        axis,
        first_row,
        first_riser_m,
        tread_m,
        steps,
        walls,
        height,
    } = flight;
    let foot = first_riser_m - tread_m * 0.5;
    let head = first_riser_m + tread_m * (steps as f64 - 0.5);
    // The first is a slab in the street, the last goes in under the paving.
    for step in 0..=steps {
        let row = first_row + step;
        let share = step as f64 / steps as f64;
        let [left, right] = [0, 1].map(|k| walls[0][k] + (walls[1][k] - walls[0][k]) * share);
        let across = [left - 0.02, right + 0.02];
        let [middle, half] = [(left + right) * 0.5, (right - left) * 0.5];
        let stones = ((right - left) / LONG_M).round().max(1.0) as usize;
        let riser = first_riser_m + tread_m * (step as f64 - 1.0);
        let reach = if step == 0 {
            [foot - 0.08, first_riser_m + 0.06]
        } else if step == steps {
            [riser, head + 0.10]
        } else {
            [riser, riser + tread_m + 0.06]
        };
        // The slab at either end lies just above the paving, over its whole
        // width. The others are worn where people walk.
        let (proud, worn_m) = if step % steps == 0 {
            (0.004, 0.0)
        } else {
            (0.0, 0.008)
        };
        let below = height(step.saturating_sub(1), 0.0) - 0.10;
        let tall = height(step, 0.0) - below;
        let top = |side: f64| height(step, side) + proud;
        // Dark stone behind the joints.
        mesh.set_brush([0.45; 3]);
        stone(
            mesh,
            axis,
            [reach[0] + f64::from(SUNK_M), reach[1]],
            across,
            tall,
            |_, side, up| if up { top(side) - SUNK_M } else { below },
        );
        for (i, w) in joints(across, stones, "step", row).windows(2).enumerate() {
            let shade = 0.74 + 0.10 * grain("shade", row, i) as f32;
            mesh.set_brush([shade; 3]);
            let front = reach[0] + 0.006 * grain("front", row, i);
            let first = mesh.uvs.len();
            stone(
                mesh,
                axis,
                [front, reach[1]],
                [w[0] + JOINT_M, w[1] - JOINT_M],
                tall,
                |_, side, up| {
                    if up {
                        let worn = 1.0 - ((side - middle) / half).powi(2).min(1.0);
                        top(side) - worn_m * worn as f32
                    } else {
                        below
                    }
                },
            );
            // Every stone shows a part of its own of the pattern. With the same
            // part on every step there would be bands down the flight.
            let part = ["pattern across", "pattern up"].map(|name| grain(name, row, i) as f32);
            for uv in &mut mesh.uvs[first..] {
                *uv = [uv[0] + part[0], uv[1] + part[1]];
            }
        }
    }
    mesh.reset_brush();
}

fn wall(stone_of: &mut StairStone, heights: &Heights, side: f64, row: usize) {
    let faces = [HALF_M, HALF_M + WALL_M];
    let wide = [HALF_M - LIP_M, HALF_M + WALL_M + LIP_M];
    let to_side = |[a, b]: Xz| if side > 0.0 { [a, b] } else { [-b, -a] };
    let foot = heights.yard() - BELOW_M;
    let crown = |s: f64| heights.crown(s.clamp(YARD_M, END_M), side);

    let n = ((END_M - YARD_M) / PIECE_M).ceil() as usize;
    let stop = |i: usize| YARD_M + (END_M - YARD_M) * i as f64 / n as f64;
    for i in 0..n {
        let reach = [stop(i), stop(i + 1)];
        let middle = (reach[0] + reach[1]) * 0.5;
        let lowest = [reach[0], middle, reach[1]].map(crown);
        let top = lowest.into_iter().fold(f32::INFINITY, f32::min);
        let outline = ring(reach, faces.map(|v| v * side));
        let outline = outline.map(|p| p.map(|v| v as f32));
        stone_of.solids.push((outline, [foot, top]));

        for (face, out) in [(faces[0], -side), (faces[1], side)] {
            let corner = |s: f64, y: f32| {
                let [x, z] = at(s, face * side).map(|v| v as f32);
                Vec3::new(x, y, z)
            };
            let [a, b] = if out > 0.0 {
                reach
            } else {
                [reach[1], reach[0]]
            };
            let points = [
                corner(a, foot),
                corner(b, foot),
                corner(b, crown(b) - COPING_M),
                corner(a, crown(a) - COPING_M),
            ];
            let [ux, uz] = along().map(|v| (v * out) as f32);
            let uvs = [a, b, b, a].map(|s| (s * out) as f32);
            let uvs = [0, 1, 2, 3].map(|i| Vec2::new(uvs[i], points[i].y - foot) / FIELDSTONE_M);
            stone_of.walls.quad(points, Vec3::new(-uz, 0.0, ux), uvs);
        }
    }

    // A squared stone at either end, and the coping between them.
    const POST_M: f64 = 0.42;
    let mesh = &mut stone_of.copings;
    for reach in [
        [YARD_M - LIP_M, YARD_M - LIP_M + POST_M],
        [END_M + LIP_M - POST_M, END_M + LIP_M],
    ] {
        let top = crown((reach[0] + reach[1]) * 0.5) + 0.10;
        mesh.set_brush([0.80; 3]);
        stone(
            mesh,
            &STREET,
            reach,
            to_side(wide),
            top - foot,
            |_, _, up| if up { top } else { foot },
        );
    }
    let between = [YARD_M - LIP_M + POST_M, END_M + LIP_M - POST_M];
    for (i, w) in joints(between, 14, "coping", row).windows(2).enumerate() {
        let shade = 0.76 + 0.08 * grain("coping shade", row, i) as f32;
        mesh.set_brush([shade; 3]);
        stone(
            mesh,
            &STREET,
            [w[0] + 0.003, w[1] - 0.003],
            to_side(wide),
            COPING_M,
            |s, _, up| crown(s) - if up { 0.0 } else { COPING_M },
        );
    }
    mesh.reset_brush();
}

/// All the stone. `street` is the height of the street with the steps in it.
pub(super) fn stair_stone(street: &dyn Fn(Vec2) -> f32) -> StairStone {
    let heights = Heights(street);
    let mut stone = StairStone::default();
    let treads = Treads {
        axis: &STREET,
        first_row: 0,
        first_riser_m: FIRST_RISER_M,
        tread_m: TREAD_M,
        steps: STEPS,
        walls: [[-HALF_M, HALF_M]; 2],
        height: &|step, side| heights.tread(step, side),
    };
    draw_treads(&mut stone.steps, &treads);
    stone.walls.set_brush(FIELDSTONE);
    for (row, side) in [-1.0, 1.0].into_iter().enumerate() {
        wall(&mut stone, &heights, side, row);
    }
    stone
}

/// Draws the steps, with their walls if they have any, and stops bodies at
/// those walls. Does nothing in the city without steps.
#[allow(dead_code)] // The private city calls it from `build_city`.
pub(in crate::city) fn build_stair(
    commands: &mut Commands,
    mesh_assets: &mut Assets<Mesh>,
    materials: &CityMaterials,
    collision_world: &mut CollisionWorld,
    ground: &StreetGround,
    street: &dyn Fn(Vec2) -> f32,
) {
    let Some(stairs) = ground.stairs else {
        return;
    };
    // The limestone suits the steps below the church. In the street up from the
    // Cut it is far lighter than the cobbles and stays light in the rain.
    let (name, tread, stone) = match stairs {
        Stairs::WestApproach => ("West Approach", &materials.limestone, stair_stone(street)),
        Stairs::EastCut => ("East Cut", &materials.paving, east_cut::stair_stone(street)),
    };
    for (outline, [bottom, top]) in stone.solids {
        collision_world.add_convex_prism(&outline, bottom, top);
    }
    for (material, data, part) in [
        (tread, stone.steps, "steps"),
        (&materials.limestone, stone.copings, "copings"),
        (&materials.fieldstone, stone.walls, "walls"),
    ] {
        spawn_batch(
            commands,
            mesh_assets,
            material,
            data,
            format!("{name} {part}"),
        );
    }
}

#[cfg(test)]
mod tests;
