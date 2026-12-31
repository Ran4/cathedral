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

/// A flight up to the church is of a paler stone than the others, and colder: so many times
/// their colour. It is cut and laid as they are. It had the picture of the walls of the church,
/// whose courses are so much smaller than a step that the stair looked plaited.
const CHURCH_Y: f64 = 29.5;
const CHURCH_STONE: [f32; 3] = [1.24, 1.25, 1.27];
/// How far the paving is drawn above the ground.
const PAVING_M: f32 = 0.024;
/// The fieldstone has this scale on the houses.
const FIELDSTONE_M: f32 = 7.0;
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
/// The kerb along either side of a flight: how far in over the treads, how far over the
/// slope, how much of a stone is below that at least, and about how long one is. No part
/// of a side shorter than the last has any.
const INTO_M: f64 = 0.05;
const KERB_OVER_M: f32 = 0.13;
const KERB_DEEP_M: f32 = 0.42;
const KERB_LONG_M: f64 = 1.2;
const LEAST_KERB_M: f64 = 0.15;
/// It is so wide, or goes so far into the wall that stands no farther out than the second.
/// It is asked for this often along the side.
const KERB_M: f64 = 0.25;
const REACH_M: f64 = 0.45;
const INTO_WALL_M: f64 = 0.06;
const KERB_STEP_M: f64 = 0.1;
/// No stone goes down to a street that is farther below than this.
const DEEP_M: f32 = 1.5;
/// So much of it is over the street, where that is the higher one.
const PROUD_M: f32 = 0.03;
/// Behind every joint is dark stone, so much lower and farther in.
const SUNK_M: f64 = 0.012;
const DARK: [f32; 3] = [0.6; 3];
/// About how wide one stone is in a row beside a stair, and how high the steps are that
/// carry a body on its slope.
const SHOULDER_M: f64 = 1.1;
const LEVEL_M: f32 = 0.12;
/// A row that ends beside a stair comes down to the kerb there, this much farther along than
/// it falls, but on no more than such a part of a stone. A lower step than the last stays.
const EASE: f64 = 1.6;
const EASE_STONE: f64 = 0.9;
const LEAST_FALL_M: f32 = 0.05;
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

/// Is another flight at this place, right past an end of `stair`?
fn joins(stair: &Stair, at: Xz) -> bool {
    let mut others = stairs().iter().filter(|other| other.steps > 0);
    others.any(|other| !std::ptr::eq(other, stair) && other.holds(at))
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
            // One that ends at the side of another is as high there as the table says. The
            // ground under the other is as steep as that one, and would lay it askew.
            if joins(stair, stair.place(along, (left + right) * 0.5)) {
                return [0.0; PLACES];
            }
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
    let lowest = stair.heights[0][0].min(stair.heights[0][1]) as f32;
    let beside = [0.02, 0.25, 0.5, 0.75, 0.98].into_iter().flat_map(|share| {
        let [left, right] = stair.reach(share);
        [left - BESIDE_M, right + BESIDE_M].map(|side| (share, side))
    });
    let beside = beside.map(|(share, side)| axis.at(long * share, side).map(|v| v as f32));
    let beside = beside.map(|at| street(Vec2::from_array(at)));
    let bottom = beside.fold(lowest, f32::min) - BELOW_M;
    let mesh = &mut out.paving;
    let first = mesh.colors.len();
    if stair.steps == 0 {
        landing(mesh, number, stair, &axis);
    } else {
        draw_treads(mesh, number, &flight, &axis);
        for right in [false, true] {
            let side = Side::new(number, &flight, right, walls);
            draw_kerb(mesh, &side, &side.kerb(street));
        }
    }
    if of_the_church(stair) {
        make_pale(mesh, first);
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

/// One side of a flight, with what stands near it.
struct Side<'a> {
    flight: &'a Flight<'a>,
    number: usize,
    right: bool,
    walls: Vec<&'a Quad>,
    others: Vec<(usize, &'a Stair)>,
    rows: Vec<&'a Shoulder>,
}

/// A stone of the kerb. Its two ends are so far up the stair, and each has its own width out
/// from the steps and its own height over their slope.
#[derive(Clone, Copy, Debug)]
struct KerbStone {
    reach: Xz,
    wide: Xz,
    over: [f32; 2],
    bottom: f32,
}

impl KerbStone {
    /// A value that changes evenly from one end to the other.
    fn between(&self, [a, b]: Xz, along: f64) -> f64 {
        a + (b - a) * (along - self.reach[0]) / (self.reach[1] - self.reach[0])
    }
}

impl<'a> Side<'a> {
    fn new(number: usize, flight: &'a Flight<'a>, right: bool, walls: &'a [Quad]) -> Self {
        let [lo, hi] = bounds(&flight.stair.outline());
        let near = |ring: &Quad| {
            let [low, high] = bounds(ring);
            (0..2).all(|k| low[k] < hi[k] + 1.0 && lo[k] - 1.0 < high[k])
        };
        let others = stairs().iter().enumerate();
        Self {
            flight,
            number,
            right,
            walls: walls.iter().filter(|wall| near(wall)).collect(),
            others: others
                .filter(|&(i, other)| i != number && near(&other.outline()))
                .collect(),
            rows: shoulders()
                .iter()
                .filter(|row| near(&row.outline))
                .collect(),
        }
    }

    fn share(&self, along: f64) -> f64 {
        (along / self.flight.stair.length()).clamp(0.0, 1.0)
    }

    fn edge(&self, along: f64) -> f64 {
        self.flight.stair.reach(self.share(along))[usize::from(self.right)]
    }

    fn slope(&self, along: f64) -> f32 {
        self.flight.slope(self.share(along), self.edge(along)) as f32
    }

    /// A place so far up the stair and so far out from its steps.
    fn place(&self, along: f64, out: f64) -> Xz {
        let along = along.clamp(BESIDE_M, self.flight.stair.length() - BESIDE_M);
        let out = if self.right { out } else { -out };
        self.flight.stair.place(along, self.edge(along) + out)
    }

    fn in_a_wall(&self, p: Xz) -> bool {
        self.walls.iter().any(|wall| within(wall, p))
    }

    /// Does a stair that goes another way end at this place, about as high as this one?
    fn leads_on(&self, along: f64) -> bool {
        let (p, y) = (self.place(along, 0.12), f64::from(self.slope(along)));
        let way = |stair: &Stair| [0, 1].map(|k| (stair.head[k] - stair.foot[k]) / stair.length());
        let own = way(self.flight.stair);
        self.others.iter().any(|(_, other)| {
            let [x, z] = way(other);
            let [up, side] = other.local(p);
            let ends = [(0.0, -up), (1.0, up - other.length())];
            let meets = ends.into_iter().any(|(share, past)| {
                let [left, right] = other.reach(share);
                (-0.15..0.5).contains(&past)
                    && left < side
                    && side < right
                    && (other.at(share, side) - y).abs() < 0.35
            });
            other.steps > 0 && (x * own[0] + z * own[1]).abs() < 0.7 && meets
        })
    }

    /// How wide the kerb is there. There is none before the end of another stair or where a
    /// row of stones lies, and two stairs side by side have one between them.
    fn wide(&self, along: f64) -> Option<f64> {
        if self.leads_on(along) {
            return None;
        }
        for i in 0..=14 {
            let out = 0.02 + (REACH_M - 0.03) / 14.0 * f64::from(i);
            let (p, wide) = (self.place(along, out), (out + INTO_WALL_M).max(0.15));
            if self.rows.iter().any(|row| row.holds(p)) {
                return (out > 0.1).then_some(wide);
            }
            if let Some((other, _)) = self.others.iter().find(|(_, other)| other.holds(p)) {
                return (*other > self.number).then_some(wide);
            }
            if self.in_a_wall(p) {
                return Some(wide);
            }
        }
        Some(KERB_M)
    }

    /// The stones of the kerb, in one row or more. They cover the edge of the street, and
    /// where that is higher than the steps they go up with it.
    fn kerb(&self, street: &dyn Fn(Vec2) -> f32) -> Vec<Vec<KerbStone>> {
        let long = self.flight.stair.length();
        let count = (long / KERB_STEP_M).round().max(4.0) as usize;
        let along = |i: usize| long * i as f64 / count as f64;
        let ground = |p: Xz| street(Vec2::from_array(p.map(|v| v as f32)));
        let walled = |s: f64| {
            let mut outs = (1..=9).map(|k| REACH_M / 9.0 * f64::from(k));
            outs.any(|out| self.in_a_wall(self.place(s, out)))
        };
        let deep = |i: &usize| {
            let s = along(*i);
            !walled(s) && self.slope(s) - ground(self.place(s, KERB_M)) > DEEP_M
        };
        // A high side with nothing beside it stays as it is, up to its rail.
        if (0..=count).filter(deep).count() as f64 * KERB_STEP_M > 1.0 {
            return Vec::new();
        }
        let wide = |i| if deep(&i) { None } else { self.wide(along(i)) };
        let mut wide: Vec<Option<f64>> = (0..=count).map(wide).collect();
        // A bit with nothing beside it, before or past a wall, is no wider than the stones
        // along the wall. They would end in a point there.
        let mut i = 0;
        while i <= count {
            let free = wide[i..].iter().take_while(|w| **w == Some(KERB_M));
            let free = free.count();
            let beside = [
                i.checked_sub(1).and_then(|k| wide[k]),
                wide.get(i + free).copied().flatten(),
            ];
            let wall = beside.into_iter().flatten().reduce(f64::max);
            if let (1..=5, Some(wall)) = (free, wall) {
                wide[i..i + free].fill(Some(wall.min(KERB_M)));
            }
            i += free.max(1);
        }
        let wide = wide;
        // Half a stone to either side the widest counts, so that no gap is left.
        let widest = |i: usize| {
            let near = &wide[i.saturating_sub(5)..(i + 6).min(wide.len())];
            near.iter().flatten().copied().fold(0.0, f64::max)
        };
        let mut rows = Vec::new();
        let mut from = 0;
        while from <= count {
            let run = wide[from..].iter().take_while(|w| w.is_some()).count();
            let last = from + run.max(1) - 1;
            if along(last) - along(from) >= LEAST_KERB_M {
                // The highest and the lowest street under it at every place.
                let under = (from..=last).map(|i| {
                    let outs = (0..8).map(|k| BESIDE_M + 0.06 * f64::from(k));
                    let places = outs.take_while(|&out| out < widest(i));
                    let places = places.map(|out| self.place(along(i), out));
                    let open = places.filter(|&p| !self.in_a_wall(p));
                    let ys = open.map(ground);
                    let ends = ys
                        .map(|y| [y; 2])
                        .reduce(|a, b| [a[0].max(b[0]), a[1].min(b[1])]);
                    ends.unwrap_or([self.slope(along(i)) - PAVING_M; 2])
                });
                let under: Vec<[f32; 2]> = under.collect();
                rows.push(self.row(from, last, &along, &widest, &under, last == count));
            }
            from += run + 1;
        }
        rows
    }

    /// One unbroken row of it, between two of the places.
    fn row(
        &self,
        from: usize,
        last: usize,
        along: &dyn Fn(usize) -> f64,
        widest: &dyn Fn(usize) -> f64,
        under: &[[f32; 2]],
        to_the_head: bool,
    ) -> Vec<KerbStone> {
        let ends = [along(from), along(last)];
        let stones = ((ends[1] - ends[0]) / KERB_LONG_M).round().max(1.0) as usize;
        let row = self.number * 2 + usize::from(self.right);
        let joints = joints(ends, stones, "string", row);
        let step = along(1);
        let index = |s: f64| ((s / step).round() as usize).clamp(from, last);
        let street = |i: usize| under[i - from][0] + PAVING_M - self.slope(along(i));
        // Both stones at a joint are as high there as the street needs beside either.
        let mut over: Vec<f32> = (0..=stones)
            .map(|j| {
                let near = index(joints[j.saturating_sub(1)])..=index(joints[(j + 1).min(stones)]);
                near.map(|i| street(i) + PROUD_M)
                    .fold(KERB_OVER_M, f32::max)
            })
            .collect();
        // At the head the last one comes down to the street, but covers it all the way.
        if to_the_head {
            let first = index(joints[stones - 1]);
            let least = (first + 1..last).filter_map(|i| {
                let part = (i - first) as f32 / (last - first) as f32;
                let over = street(i) + 0.02 - over[stones - 1] * (1.0 - part);
                (part > 0.3).then_some(over / part)
            });
            over[stones] = least.fold((street(last) + 0.01).max(0.012), f32::max);
        }
        let stone = |i: usize| {
            let reach = [joints[i], joints[i + 1]];
            let [a, b] = reach.map(index);
            let lowest = under[a - from..=b - from].iter().map(|ys| ys[1]);
            let deep = reach.map(|s| self.slope(s) - KERB_DEEP_M);
            KerbStone {
                reach,
                wide: [a, b].map(widest),
                over: [over[i], over[i + 1]],
                bottom: lowest.fold(deep[0].min(deep[1]), f32::min) - 0.1,
            }
        };
        (0..stones).map(stone).collect()
    }
}

/// The kerb goes from the ends of the treads over the gap to the wall, and into that.
fn draw_kerb(mesh: &mut MeshData, side: &Side, rows: &[Vec<KerbStone>]) {
    let stair = side.flight.stair;
    let axis = Axis {
        from: stair.foot,
        to: stair.head,
    };
    for (row, stones) in rows.iter().enumerate() {
        for (i, stone) in stones.iter().enumerate() {
            let sides = |s: f64| {
                let (edge, wide) = (side.edge(s), stone.between(stone.wide, s));
                if side.right {
                    [edge - INTO_M, edge + wide]
                } else {
                    [edge - wide, edge + INTO_M]
                }
            };
            let y = |s: f64, _: f64, up: bool| {
                let over = stone.between(stone.over.map(f64::from), s) as f32;
                if up {
                    side.slope(s) + over
                } else {
                    stone.bottom
                }
            };
            let tall = KERB_OVER_M + KERB_DEEP_M;
            // The dark stone goes on behind the joint to the next one.
            let on = if i + 1 < stones.len() {
                SUNK_M
            } else {
                -SUNK_M
            };
            let [from, to] = stone.reach;
            mesh.set_brush(DARK);
            fitted(
                mesh,
                &axis,
                [from + SUNK_M, to + on],
                tall,
                |s| farther_in(sides(s)),
                |s, part, up| y(s, part, up) - SUNK_M as f32,
            );
            let seed = side.number * 2 + usize::from(side.right);
            let shade = 0.70 + 0.10 * grain("string shade", seed, row * 100 + i) as f32;
            mesh.set_brush([shade; 3]);
            fitted(mesh, &axis, [from + 0.003, to - 0.003], tall, sides, y);
        }
    }
    mesh.reset_brush();
}

/// Between two lines, but behind the stone that goes from one to the other.
fn farther_in([left, right]: Xz) -> Xz {
    [left + SUNK_M, right - SUNK_M]
}

/// The stones of one row beside a stair, from below the street up to one even slope. A body
/// that has jumped up on them stands on low steps along it.
fn shoulder(
    out: &mut StepStone,
    number: usize,
    row: &Shoulder,
    street: &dyn Fn(Vec2) -> f32,
    walls: &[Quad],
) {
    let [a, b, c, d] = row.outline;
    // Up along the left side, straight across the beginning.
    let axis = Axis {
        from: a,
        to: [a[0] + d[1] - a[1], a[1] - d[0] + a[0]],
    };
    let ([long, to_left], [_, to_right], [_, wide]) = (axis.local(b), axis.local(c), axis.local(d));
    let sides = |s: f64| [to_left * s / long, wide + (to_right - wide) * s / long];
    let place = |s: f64, share: f64| {
        let [left, right] = sides(s);
        axis.at(s, left + (right - left) * share)
    };
    let ground = |p: Xz| street(Vec2::from_array(p.map(|v| v as f32)));
    // The slope is that of the table, but over the street everywhere.
    let table = |s: f64| (row.tops[0] + (row.tops[1] - row.tops[0]) * s / long) as f32;
    let spots = (0..=8 * row.stones).flat_map(|i| (1..8).map(move |k| (i, k)));
    let spots = spots.map(|(i, k)| {
        let s = long * f64::from(i) / f64::from(8 * row.stones);
        (s, place(s, f64::from(k) / 8.0))
    });
    let spots = spots.filter(|&(_, p)| {
        !walls.iter().any(|wall| within(wall, p)) && !stairs().iter().any(|stair| stair.holds(p))
    });
    // Another row can go on right where this one ends, or end where it begins.
    let mut others = shoulders().iter();
    let goes_on = others.any(|next| [next.outline[0], next.outline[3]] == [b, c]);
    let mut others = shoulders().iter();
    let follows = others.any(|last| [last.outline[1], last.outline[2]] == [a, d]);
    // There it is as high as the table says again, for the other to meet it.
    let left = |s: f64| {
        if goes_on {
            (1.0 - s / long) as f32
        } else {
            1.0
        }
    };
    let low = spots.map(|(s, p)| (ground(p) + PROUD_M + LEVEL_M * 0.5 - table(s), left(s)));
    let low = low.filter(|&(need, left)| need > 0.0 && left > 0.0);
    let lift = low.map(|(need, left)| need / left).fold(0.0, f32::max);
    let top = |s: f64| table(s) + lift * left(s);

    // It goes a little way in over the treads of its stair.
    let middle = |p: Xz, q: Xz| [0, 1].map(|k| (p[k] + q[k]) * 0.5);
    let inner = [middle(a, b), middle(c, d)];
    // At an end where no other row meets it the stone comes down to the kerb: how far, and
    // on how long a way. What stops a body stays as high there, and nobody steps up on it.
    let flights = inner.into_iter().zip([[a, b], [d, c]]);
    let flights = flights.filter_map(|(p, ends)| {
        let stair = stairs().iter().find(|stair| stair.holds(p))?;
        Some((Flight::new(stair, street), ends))
    });
    let flights: Vec<(Flight, [Xz; 2])> = flights.collect();
    let ease = |end: usize, s: f64| {
        let kerbs = flights.iter().map(|(flight, ends)| {
            let [along, side] = flight.stair.local(ends[end]);
            let up = (along / flight.stair.length()).clamp(0.0, 1.0);
            flight.slope(up, side) as f32 + KERB_OVER_M
        });
        let across = (0..=8).map(|k| place(s, f64::from(k) / 8.0));
        let open = across.filter(|&p| !walls.iter().any(|wall| within(wall, p)));
        let street = open.map(|p| ground(p) + PAVING_M + PROUD_M);
        let low = street.fold(kerbs.reduce(f32::max)?, f32::max);
        let fall = f64::from(top(s) + PAVING_M - low);
        let run = (fall * EASE).min(EASE_STONE * long / f64::from(row.stones));
        (fall > f64::from(LEAST_FALL_M)).then_some([fall, run])
    };
    let eased = [
        if follows { None } else { ease(0, 0.0) },
        if goes_on { None } else { ease(1, long) },
    ];
    let drawn = |s: f64| {
        let ends = eased.into_iter().zip([s, long - s]);
        let down = ends.filter_map(|(ease, from_end)| {
            let [fall, run] = ease?;
            Some(fall * (1.0 - from_end / run).max(0.0))
        });
        top(s) + PAVING_M - down.sum::<f64>() as f32
    };
    let [first, last] = eased.map(|ease| ease.map(|[_, run]| run));
    let bends = [first, last.map(|run| long - run)];
    let mesh = &mut out.paving;
    let begun = mesh.colors.len();
    // On to the next row.
    let end = if goes_on {
        long + SUNK_M
    } else {
        long - SUNK_M
    };
    let bottom = |[from, to]: Xz| {
        let corners = [(from, 0.0), (to, 0.0), (to, 1.0), (from, 1.0)];
        let beside = corners.map(|(s, share)| ground(place(s, share)));
        beside.into_iter().fold(top(from).min(top(to)), f32::min) - BELOW_M
    };
    let rise = (row.tops[1] - row.tops[0]).abs() as f32;
    let levels = row.stones.max((rise / LEVEL_M).ceil() as u32);
    for i in 0..levels {
        let reach = [i, i + 1].map(|i| long * f64::from(i) / f64::from(levels));
        let [from, to] = reach;
        let corners = [(from, 0.0), (to, 0.0), (to, 1.0), (from, 1.0)];
        let outline = corners.map(|(s, share)| place(s, share).map(|v| v as f32));
        let level = top((from + to) * 0.5);
        out.solids.push((outline, [bottom(reach), level]));
    }
    for i in 0..row.stones {
        let [from, to] = [i, i + 1].map(|i| long * f64::from(i) / f64::from(row.stones));
        let ([l0, r0], [l1, r1]) = (sides(from), sides(to));
        let seed = number * 16 + i as usize;
        let count = (((r0 - l0 + r1 - l1) * 0.5) / SHOULDER_M).round().max(1.0) as usize;
        let parts = joints([0.0, 1.0], count, "shoulder", seed);
        // Where it begins to come down there is one more joint.
        let mut ends = vec![from, to];
        ends.extend(bends.into_iter().flatten().filter(|&s| from < s && s < to));
        ends.sort_by(f64::total_cmp);
        for reach in ends.windows(2) {
            let reach = [reach[0], reach[1]];
            let bottom = bottom(reach);
            let tall = drawn(reach[0]).max(drawn(reach[1])) - bottom;
            let y = |s: f64, _: f64, up: bool| if up { drawn(s) } else { bottom };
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
            for (k, part) in parts.windows(2).enumerate() {
                let shade = 0.70 + 0.10 * grain("shoulder shade", seed, k) as f32;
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
    }
    mesh.reset_brush();
    let mut churches = stairs().iter().filter(|stair| of_the_church(stair));
    if churches.any(|stair| inner.iter().any(|&p| stair.holds(p))) {
        make_pale(mesh, begun);
    }
}

fn of_the_church(stair: &Stair) -> bool {
    stair.at(1.0, 0.0) > CHURCH_Y
}

/// Turns all that was drawn from this corner on into the stone of the church.
fn make_pale(mesh: &mut MeshData, first: usize) {
    for colour in &mut mesh.colors[first..] {
        for (part, tone) in colour.iter_mut().zip(CHURCH_STONE) {
            *part *= tone;
        }
    }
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
        shoulder(&mut stone, number, row, street, walls);
    }
    stone
}

/// Draws the stairs, and carries whoever walks on them. Does nothing in a city
/// without terraces.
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
    for (outline, [bottom, top]) in stone.solids {
        collision_world.add_convex_prism(&outline, bottom, top);
    }
    for (material, data, name) in [
        (&materials.paving, stone.paving, "Terrace stairs"),
        (&materials.rubble, stone.sides, "Terrace stair sides"),
    ] {
        spawn_batch(commands, mesh_assets, material, data, name);
    }
}
