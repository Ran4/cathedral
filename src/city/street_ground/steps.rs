//! The stairs of the terraced city, in the holes that its ground has for them.
//!
//! The table in `terrain::stairs` says where each of them goes and how high its
//! corners are. The street is never quite straight across, so the treads follow it at
//! both ends. What is seen below them is fieldstone. `terrain::shoulders` has the rows
//! of stone that lie on the street beside them. A body stands on the stone itself.

use bevy::prelude::*;
use cathedral_sim::terrain::{Shoulder, Stair, shoulders, stairs};

use super::cut::placed;
use super::*;
use crate::city::{CityMaterials, MeshData, add_dressed_stone, spawn_batch, stable_hash};
use crate::controller::CollisionWorld;

#[cfg(test)]
mod tests;

/// A flight up to the church is of its own light stone. The others are of the stone
/// of the streets, which gets as dark as they do in the rain.
const CHURCH_Y: f64 = 29.5;
/// How far the paving is drawn above the ground.
const PAVING_M: f32 = 0.024;
/// The fieldstone has this scale on the houses.
const FIELDSTONE_M: f32 = 3.5;
/// The fieldstone of the houses gives back 3 % of the light and is black in the shade.
/// This is as light as the terrace walls.
const FIELDSTONE: [f32; 3] = [3.5; 3];
/// How far the stone goes on below the lowest street beside it.
const BELOW_M: f32 = 0.4;
/// The slab of a tread at the side of a flight, with the fieldstone under it.
const SLAB_M: f32 = 0.14;
/// At either end of a flight the fieldstone begins this far down in the slab.
const END_SLAB_M: f32 = 0.05;
/// The street beside a stair is asked this far from it. The table keeps it 5 cm from
/// every wall and house.
const BESIDE_M: f64 = 0.03;
/// Across either end of a flight it is asked at so many places. Where it is farther off
/// than the second a house, a wall or a landing is there instead.
const PLACES: usize = 17;
const MEETS_M: f64 = 0.25;
/// Along the sides of a stair the street is asked about this often.
const EDGE_M: f64 = 0.25;
/// A stair in a street has the street at its sides, no farther below than this, or a wall
/// no farther away than the second.
const OPEN_M: f32 = 0.36;
const WALL_M: f64 = 0.22;
/// The stones along its sides: how wide, how far in over the treads, how far over the
/// slope, how tall and about how long.
const STRING_M: f64 = 0.30;
const INTO_M: f64 = 0.05;
const STRING_OVER_M: f32 = 0.13;
const STRING_TALL_M: f32 = 0.55;
const STRING_LONG_M: f64 = 1.2;
/// Behind every joint is dark stone, so much lower and farther in.
const SUNK_M: f64 = 0.012;
const DARK: [f32; 3] = [0.45; 3];
/// About how wide one stone is in a row beside a stair.
const SHOULDER_M: f64 = 1.1;
/// A tread that falls to one side has level solids no wider than this. No solid has the
/// tread fall farther than the second from one side of it to the other. They are parted
/// at some of so many places across.
const PIECE_M: f64 = 1.5;
const PIECE_FALL_M: f64 = 0.06;
const CUTS: usize = 64;
/// About one slab of a landing.
const FLAG_M: f64 = 0.8;

/// A straight line up a stair. Places along it are metres from its first point towards
/// the second, and to the right of it.
struct Axis {
    from: Xz,
    to: Xz,
}

impl Axis {
    fn along(&self) -> Xz {
        let d = [self.to[0] - self.from[0], self.to[1] - self.from[1]];
        d.map(|v| v / d[0].hypot(d[1]))
    }

    fn local(&self, [x, z]: Xz) -> Xz {
        let [ux, uz] = self.along();
        let [x, z] = [x - self.from[0], z - self.from[1]];
        [x * ux + z * uz, z * ux - x * uz]
    }

    fn at(&self, s: f64, side: f64) -> Xz {
        let [ux, uz] = self.along();
        [
            self.from[0] + ux * s - uz * side,
            self.from[1] + uz * s + ux * side,
        ]
    }
}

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

/// A stair as it is built. The ends of a flight follow the street that they meet, and
/// every tread in between takes its share of that.
struct Flight<'a> {
    stair: &'a Stair,
    /// How far the street is above the table, from left to right across the foot and
    /// across the head.
    over: [[f64; PLACES]; 2],
}

impl<'a> Flight<'a> {
    fn new(stair: &'a Stair, street: &dyn Fn(Vec2) -> f32) -> Self {
        let long = stair.length();
        let meet = |along: f64, share: f64| -> [f64; PLACES] {
            let [left, right] = stair.reach(share);
            let found: [Option<f64>; PLACES] = std::array::from_fn(|i| {
                let side = left + (right - left) * i as f64 / (PLACES - 1) as f64;
                let at = stair.place(along, side).map(|v| v as f32);
                let over = f64::from(street(Vec2::from_array(at))) - stair.at(share, side);
                (over.abs() < MEETS_M).then_some(over)
            });
            // Where there is no street the nearest place with one counts.
            std::array::from_fn(|i| {
                let met = (0..PLACES).filter_map(|k| Some((k.abs_diff(i), found[k]?)));
                let nearest = met.min_by_key(|&(away, _)| away);
                nearest.map_or(0.0, |(_, over)| over)
            })
        };
        let over = match stair.steps {
            0 => [[0.0; PLACES]; 2],
            _ => [meet(-BESIDE_M, 0.0), meet(long + BESIDE_M, 1.0)],
        };
        Self { stair, over }
    }

    /// The top of the solid stone after so many steps, at a place to the side.
    fn top(&self, step: u32, side: f64) -> f64 {
        self.slope(share(self.stair, step), side)
    }

    /// Where the solids of a tread are parted, as shares of its width. It is the same for
    /// every tread, so that a body meets the same part of the next one, a step higher.
    /// Parts that change on the way up can lie more than the 0.22 m apart that it steps.
    fn parts(&self) -> Vec<f64> {
        let [foot, head] = self.stair.sides.map(|[left, right]| right - left);
        let part = |cut: usize| cut as f64 / CUTS as f64;
        // Between its two ends no tread falls farther than the worse of them.
        let level = |step: u32, from: usize, to: usize| {
            let [left, right] = self.stair.reach(share(self.stair, step));
            let tops = (from..=to).map(|cut| self.top(step, left + (right - left) * part(cut)));
            let [low, high] = tops.fold([f64::MAX, f64::MIN], |[low, high], y| {
                [low.min(y), high.max(y)]
            });
            high - low <= PIECE_FALL_M
        };
        let one = |from: usize, to: usize| {
            part(to - from) * foot.max(head) <= PIECE_M
                && level(0, from, to)
                && level(self.stair.steps, from, to)
        };
        let (mut parts, mut from) = (vec![0.0], 0);
        while from < CUTS {
            let to = (from + 1..=CUTS).take_while(|&to| one(from, to)).last();
            from = to.unwrap_or(from + 1);
            parts.push(part(from));
        }
        parts
    }

    /// The slope through the middle of the treads, after a share of the way up.
    fn slope(&self, up: f64, side: f64) -> f64 {
        let [left, right] = self.stair.reach(up);
        let side = side.clamp(left, right);
        let across = (side - left) / (right - left) * (PLACES - 1) as f64;
        let i = (across as usize).min(PLACES - 2);
        let part = across - i as f64;
        let [foot, head] = self
            .over
            .map(|over| over[i] + (over[i + 1] - over[i]) * part);
        self.stair.at(up, side) + foot + (head - foot) * up
    }
}

/// Is a place in the hole of this wall?
fn within(wall: &Quad, p: Xz) -> bool {
    let turn = |i: usize| {
        let (a, b) = (wall[i], wall[(i + 1) % 4]);
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    };
    (0..4).all(|i| turn(i) >= 0.0) || (0..4).all(|i| turn(i) <= 0.0)
}

/// All the stone of one stair. `street` is the height of the street around it, and
/// `walls` are the holes of the terrace walls.
fn raise(
    out: &mut StepStone,
    number: usize,
    stair: &Stair,
    street: &dyn Fn(Vec2) -> f32,
    walls: &[Quad],
) {
    let flight = Flight::new(stair, street);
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
        draw_treads(mesh, number, &flight, &axis);
        for (k, falls) in falls.iter().enumerate() {
            // A stair that comes out from a wall has nothing beside it. Right beside a wall
            // there is a narrow gap, however deep.
            let open = falls[2..].iter().all(|[_, fall]| *fall < OPEN_M);
            let beside = |share: f64| {
                let side = stair.reach(share)[k] + [-WALL_M, WALL_M][k];
                let p = axis.at(long * share, side);
                open || walls.iter().any(|wall| within(wall, p))
            };
            string(mesh, number * 2 + k, &flight, &axis, k, &beside);
        }
    }

    let corner = |along: f64, side: f64| {
        let [x, z] = axis.at(along, side).map(|v| v as f32);
        Vec3::new(x, bottom, z)
    };
    let narrow = |[left, right]: Xz, part: f64| left + (right - left) * part;
    let pieces = flight.parts();
    for ([from, to], step) in treads(stair) {
        let up = share(stair, step);
        let ends = [from, to].map(|along| (along, stair.reach(along / long)));
        for parts in pieces.windows(2) {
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
                .push((outline, [bottom, flight.top(step, middle) as f32]));
        }
        // What is seen of the stone at the sides, below the slab of the tread.
        for (k, [a, b]) in [[ends[1], ends[0]], ends].into_iter().enumerate() {
            let top = flight.top(step, stair.reach(up)[k]) as f32 + PAVING_M - SLAB_M;
            let foot = [a, b].map(|(along, reach)| corner(along, reach[k]));
            panel(&mut out.sides, foot, [top; 2]);
        }
    }
    // The street beside it can be the higher one. Its edge has nothing under it, so it
    // gets a side of its own.
    let count = (long / EDGE_M).ceil() as u32;
    for (k, out_m) in [-BESIDE_M, BESIDE_M].into_iter().enumerate() {
        let beside = |i: u32| {
            let along = long * f64::from(i) / f64::from(count);
            let side = stair.reach(along / long)[k];
            let at = along.clamp(BESIDE_M, long - BESIDE_M);
            let at = axis.at(at, side + out_m).map(|v| v as f32);
            let edge = street(Vec2::from_array(at));
            let higher = edge > stair.at(along / long, side) as f32;
            (corner(along, side), edge, higher)
        };
        for i in 0..count {
            // The foot goes to the right for whoever is on the stair.
            let places = if k == 0 { [i, i + 1] } else { [i + 1, i] };
            let ends = places.map(&beside);
            if ends.iter().any(|&(_, _, higher)| higher) {
                let feet = ends.map(|(foot, _, _)| foot);
                panel(&mut out.sides, feet, ends.map(|(_, edge, _)| edge));
            }
        }
    }
    // And below the first slab and the last, where the street falls away at a corner.
    let slab = if stair.steps == 0 { SLAB_M } else { END_SLAB_M };
    for (along, step, order) in [(0.0, 0, [0.0, 1.0]), (long, stair.steps, [1.0, 0.0])] {
        let [from, to] = order;
        for i in 0..4 {
            let sides = [i, i + 1].map(|i| {
                let part = from + (to - from) * f64::from(i) / 4.0;
                narrow(stair.reach(along / long), part)
            });
            let tops = sides.map(|side| flight.top(step, side) as f32 + PAVING_M - slab);
            panel(&mut out.sides, sides.map(|side| corner(along, side)), tops);
        }
    }
}

/// One stone along a stair: its reach there and to the side. `y` gives the height of a
/// corner, from its place and whether it is at the top. The box is `tall` before it is
/// moved.
fn stone(
    mesh: &mut MeshData,
    axis: &Axis,
    [s0, s1]: Xz,
    [a, b]: Xz,
    tall: f32,
    y: impl Fn(f64, f64, bool) -> f32,
) {
    let wide = b - a;
    let sides = |_: f64| [a, b];
    let y = |s: f64, part: f64, up: bool| y(s, a + wide * part, up);
    fitted(mesh, axis, [s0, s1], tall, sides, y);
}

/// The same between two lines along the axis that need not go straight along it. Here
/// `y` has the part of the way from the left line to the right one.
fn fitted(
    mesh: &mut MeshData,
    axis: &Axis,
    [s0, s1]: Xz,
    tall: f32,
    sides: impl Fn(f64) -> Xz,
    y: impl Fn(f64, f64, bool) -> f32,
) {
    let [a, b] = sides((s0 + s1) * 0.5);
    let wide = b - a;
    let half = Vec3::new(wide as f32, tall, (s1 - s0) as f32) * 0.5;
    // Seen along -Z the stair climbs, and X is to the right of it.
    let middle = Vec3::new(a as f32 + half.x, 0.0, -((s0 + s1) * 0.5) as f32);
    placed(
        [mesh],
        |[mesh]| add_dressed_stone(mesh, middle, half),
        |p| {
            let (s, part) = (-f64::from(p.z), (f64::from(p.x) - a) / wide);
            let [left, right] = sides(s);
            let [x, z] = axis.at(s, left + (right - left) * part).map(|v| v as f32);
            Vec3::new(x, y(s, part, p.y > 0.0), z)
        },
    );
}

/// A number from zero to one that belongs to one stone.
fn grain(part: &str, i: usize, j: usize) -> f64 {
    f64::from(stable_hash(&format!("{part} {i} {j}")) % 1024) / 1023.0
}

/// Cuts a length into about equal parts whose joints are not in line.
fn joints([lo, hi]: Xz, n: usize, part: &str, row: usize) -> Vec<f64> {
    let long = (hi - lo) / n as f64;
    let at = |i: usize| match i {
        0 => lo,
        i if i == n => hi,
        i => lo + long * (i as f64 + 0.5 * (grain(part, row, i) - 0.5)),
    };
    (0..=n).map(at).collect()
}

/// The stones of one flight.
fn draw_treads(mesh: &mut MeshData, number: usize, flight: &Flight, axis: &Axis) {
    const JOINT_M: f64 = 0.004;
    const LONG_M: f64 = 1.26;
    let stair = flight.stair;
    let (long, steps) = (stair.length(), stair.steps);
    let tread_m = long / f64::from(steps);
    let height = |step: u32, side: f64| flight.top(step, side) as f32 + PAVING_M;
    // The first is a slab in the street, the last goes in under the paving.
    for step in 0..=steps {
        let row = 100 * (number + 1) + step as usize;
        let [left, right] = stair.reach(share(stair, step));
        let across = [left - 0.02, right + 0.02];
        let [middle, half] = [(left + right) * 0.5, (right - left) * 0.5];
        let riser = tread_m * (f64::from(step) - 0.5);
        let reach = if step == 0 {
            [-0.08, tread_m * 0.5 + 0.06]
        } else if step == steps {
            [riser, long + 0.10]
        } else {
            [riser, riser + tread_m + 0.06]
        };
        // The slab at either end lies just above the paving, over its whole width, and
        // has shorter stones to follow it. The others are worn where people walk.
        let (proud, worn_m, about_m) = if step % steps == 0 {
            (0.004, 0.0, LONG_M * 0.5)
        } else {
            (0.0, 0.008, LONG_M)
        };
        let stones = ((right - left) / about_m).round().max(1.0) as usize;
        let top = |side: f64| height(step, side) + proud;
        let places = || (0..=16).map(|k| (right - left) * f64::from(k) / 16.0 + left);
        let before = places().map(|side| height(step.saturating_sub(1), side));
        let below = before.fold(f32::INFINITY, f32::min) - 0.10;
        let tall = top(middle) - below;
        // The dark stone lies below the lowest dip in the top.
        let dip = |side: f64| {
            let part = ((side - left) / (right - left)) as f32;
            top(left) + (top(right) - top(left)) * part - top(side)
        };
        let sunk = SUNK_M as f32 + places().map(dip).fold(0.0, f32::max);
        mesh.set_brush(DARK);
        stone(
            mesh,
            axis,
            [reach[0] + SUNK_M, reach[1]],
            across,
            tall,
            |_, side, up| if up { top(side) - sunk } else { below },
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

/// A row of stones along one side of a stair in a street. It goes from the ends of the
/// treads over the gap to the wall or the house, and into that. `beside` tells after what
/// share of the way up there is a stone.
fn string(
    mesh: &mut MeshData,
    row: usize,
    flight: &Flight,
    axis: &Axis,
    k: usize,
    beside: &dyn Fn(f64) -> bool,
) {
    let stair = flight.stair;
    let long = stair.length();
    let count = (long / STRING_LONG_M).round().max(1.0) as usize;
    let along = joints([0.0, long], count, "string", row);
    let lies: Vec<bool> = along
        .windows(2)
        .map(|reach| {
            // Near both its ends, so that none hangs out past a wall.
            let into = 0.35_f64.min((reach[1] - reach[0]) * 0.5);
            beside((reach[0] + into) / long) && beside((reach[1] - into) / long)
        })
        .collect();
    let edge = |s: f64| stair.reach((s / long).clamp(0.0, 1.0))[k];
    let sides = |s: f64| match k {
        0 => [edge(s) + INTO_M - STRING_M, edge(s) + INTO_M],
        _ => [edge(s) - INTO_M, edge(s) - INTO_M + STRING_M],
    };
    let y = |s: f64, _: f64, up: bool| {
        let y = flight.slope((s / long).clamp(0.0, 1.0), edge(s)) as f32 + STRING_OVER_M;
        if up { y } else { y - STRING_TALL_M }
    };
    for (i, reach) in along.windows(2).enumerate().filter(|&(i, _)| lies[i]) {
        // The dark stone goes on behind the joint to the next one.
        let on = if lies.get(i + 1) == Some(&true) {
            SUNK_M
        } else {
            -SUNK_M
        };
        mesh.set_brush(DARK);
        let dark = [reach[0] + SUNK_M, reach[1] + on];
        fitted(
            mesh,
            axis,
            dark,
            STRING_TALL_M,
            |s| farther_in(sides(s)),
            |s, part, up| y(s, part, up) - SUNK_M as f32,
        );
        let shade = 0.70 + 0.10 * grain("string shade", row, i) as f32;
        mesh.set_brush([shade; 3]);
        let reach = [reach[0] + 0.003, reach[1] - 0.003];
        fitted(mesh, axis, reach, STRING_TALL_M, sides, y);
    }
    mesh.reset_brush();
}

/// Between two lines, but behind the stone that goes from one to the other.
fn farther_in([left, right]: Xz) -> Xz {
    [left + SUNK_M, right - SUNK_M]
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
    // Another row can go on right where this one ends.
    let mut others = shoulders().iter();
    let goes_on = others.any(|next| [next.outline[0], next.outline[3]] == [b, c]);
    let end = if goes_on {
        long + SUNK_M
    } else {
        long - SUNK_M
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
        let tall = top + PAVING_M - bottom;
        let y = |_: f64, _: f64, up: bool| if up { bottom + tall } else { bottom };
        // On to the next one, so that nobody sees through between the two.
        let dark = [reach[0] + SUNK_M, (reach[1] + SUNK_M).min(end)];
        mesh.set_brush(DARK);
        fitted(
            mesh,
            &axis,
            dark,
            tall,
            |s| farther_in(sides(s)),
            |s, part, up| y(s, part, up) - SUNK_M as f32,
        );
        let place = number * 16 + i as usize;
        let count = (((r0 - l0 + r1 - l1) * 0.5) / SHOULDER_M).round().max(1.0) as usize;
        let parts = joints([0.0, 1.0], count, "shoulder", place);
        for (k, part) in parts.windows(2).enumerate() {
            let shade = 0.70 + 0.10 * grain("shoulder shade", place, k) as f32;
            mesh.set_brush([shade; 3]);
            let reach = [reach[0] + 0.003, reach[1] - 0.003];
            let between = |s: f64| {
                let ([left, right], [a, b]) = (sides(s), [part[0], part[1]]);
                let wide = right - left;
                [left + wide * a + 0.003, left + wide * b - 0.003]
            };
            fitted(mesh, &axis, reach, tall, between, y);
        }
    }
    mesh.reset_brush();
}

/// An upright face of fieldstone. Its foot goes to the right for whoever looks at it.
fn panel(mesh: &mut MeshData, [a, b]: [Vec3; 2], tops: [f32; 2]) {
    if tops[0].min(tops[1]) <= a.y || a == b {
        return;
    }
    let normal = (b - a).cross(Vec3::Y).normalize();
    let along = (b - a).normalize();
    let points = [a, b, b.with_y(tops[1]), a.with_y(tops[0])];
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

pub(super) fn step_stone(street: &dyn Fn(Vec2) -> f32, walls: &[Quad]) -> StepStone {
    let mut stone = StepStone::default();
    stone.sides.set_brush(FIELDSTONE);
    for (number, stair) in stairs().iter().enumerate() {
        raise(&mut stone, number, stair, street, walls);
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
    let stone = step_stone(street, &ground.walls);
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
        (
            &materials.limestone,
            stone.light,
            "Terrace stairs to the church",
        ),
        (&materials.paving, stone.paving, "Terrace stairs"),
        (&materials.fieldstone, stone.sides, "Terrace stair sides"),
    ] {
        spawn_batch(commands, mesh_assets, material, data, name);
    }
}
