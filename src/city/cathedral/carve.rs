//! A stonecutter's tools for the outside of the Lanthorn.
//!
//! Everything is drawn on a [`Wall`]: `u` along it, `y` up, `d` out of it, in metres.
//! Flat masonry is laid in small squares, so that [`weather`] has corners to stain.

use crate::city::MeshData;
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

/// Cut in a file of its own, and a tool like the rest.
pub(in crate::city) use super::saint::saint;

/// From, to.
pub(in crate::city) type Span = [f32; 2];

pub(in crate::city) const WARM: [f32; 3] = [1.0, 0.985, 0.955];
pub(in crate::city) const PALE: [f32; 3] = [1.12, 1.11, 1.08];
pub(in crate::city) const DEEP: [f32; 3] = [0.68, 0.66, 0.63];
pub(in crate::city) const SHADE: [f32; 3] = [0.40, 0.385, 0.37];
/// The paving round the church, worn darker than the walls.
pub(in crate::city) const FLAGS: [f32; 3] = [0.50, 0.445, 0.385];

/// Side views of two mouldings, from the bottom up: the share of the reach, the share
/// of the height.
pub(in crate::city) const STRING: &[Span] = &[
    [0., 0.],
    [0.55, 0.12],
    [0.62, 0.35],
    [1., 0.55],
    [1., 0.72],
    [0., 1.],
];
pub(in crate::city) const CORNICE: &[Span] = &[
    [0., 0.],
    [0.2, 0.06],
    [0.3, 0.3],
    [0.62, 0.42],
    [0.7, 0.62],
    [1., 0.72],
    [1., 0.93],
    [0.9, 1.],
    [0., 1.],
];

/// One batch under the chisel.
pub(in crate::city) struct Carving {
    pub(in crate::city) mesh: MeshData,
    /// Where on its picture a surface starts, so that the sides of a tower differ.
    pub(in crate::city) shift: Vec2,
    /// Metres of surface that the picture covers.
    tile: f32,
    /// Cut from a single block: no joint runs across it.
    pub(in crate::city) single: bool,
    /// How far the sides of a moulding are lit as the wall it lies on. A roll of a hand's
    /// breadth is thinner than a pixel from the square, and a dark side would break up
    /// into dashes.
    pub(in crate::city) soft: f32,
    /// The stone as it is cut for far away: what is off by less than this many metres is not cut
    /// at all, and what is round has as few sides. Near by it is 0.
    pub(in crate::city) coarse: f32,
}

impl Carving {
    pub(in crate::city) fn new(tile: f32) -> Self {
        Self {
            mesh: MeshData::default(),
            shift: Vec2::ZERO,
            tile,
            single: false,
            soft: 0.,
            coarse: 0.,
        }
    }

    /// Whether this is seen from far away only.
    pub(in crate::city) fn is_coarse(&self) -> bool {
        self.coarse > 0.
    }

    pub(in crate::city) fn brush(&mut self, colour: [f32; 3]) {
        self.mesh.set_brush(colour);
    }

    /// How many sides something round of this radius has, of those that it has near by.
    fn sides(&self, radius: f32, near: usize) -> usize {
        if !self.is_coarse() {
            return near;
        }
        let half = (1. - self.coarse / radius.max(self.coarse)).acos();
        ((PI / half).ceil() as usize).max(4).min(near)
    }

    fn picture(&self, at: Vec2) -> Vec2 {
        if self.single {
            // The middle of one large block of the limestone picture.
            // Some faces count from the axis of the church, and none may leave the block.
            vec2(0.236, 0.150) + at * 0.005 / self.tile
        } else {
            self.shift + at / self.tile
        }
    }

    /// Three or four corners, wound to face the way `normal` points.
    pub(in crate::city) fn face<const N: usize>(
        &mut self,
        mut points: [Vec3; N],
        normal: Vec3,
        mut uv: [Vec2; N],
    ) {
        let mut turn = (points[1] - points[0]).cross(points[2] - points[0]);
        if turn.length_squared() < 1e-10 {
            turn = (points[2] - points[0]).cross(points[N - 1] - points[0]);
        }
        if turn.length_squared() < 1e-10 {
            return;
        }
        if turn.dot(normal) < 0. {
            points.reverse();
            uv.reverse();
        }
        let first = self.mesh.positions.len() as u32;
        for (point, uv) in points.into_iter().zip(uv) {
            let uv = self.picture(uv);
            self.mesh.vertex(point, normal, uv);
        }
        for i in 2..N as u32 {
            self.mesh
                .indices
                .extend_from_slice(&[first, first + i - 1, first + i]);
        }
    }

    /// Four corners of something round, each with its own normal.
    pub(in crate::city) fn smooth(
        &mut self,
        mut points: [Vec3; 4],
        mut normals: [Vec3; 4],
        mut uv: [Vec2; 4],
    ) {
        let mut turn = (points[1] - points[0]).cross(points[2] - points[0]);
        if turn.length_squared() < 1e-12 {
            turn = (points[2] - points[0]).cross(points[3] - points[0]);
        }
        if turn.length_squared() < 1e-12 {
            return;
        }
        if turn.dot(normals.iter().sum()) < 0. {
            points.reverse();
            normals.reverse();
            uv.reverse();
        }
        let first = self.mesh.positions.len() as u32;
        for i in 0..4 {
            let uv = self.picture(uv[i]);
            self.mesh.vertex(points[i], normals[i], uv);
        }
        self.mesh.indices.extend_from_slice(&[
            first,
            first + 1,
            first + 2,
            first,
            first + 2,
            first + 3,
        ]);
    }

    /// Corners in the plane of a wall.
    pub(in crate::city) fn flat<const N: usize>(&mut self, wall: &Wall, points: [Vec2; N], d: f32) {
        self.face(
            points.map(|p| wall.at(p.x, p.y, d)),
            wall.out,
            points.map(|p| vec2(p.x, -p.y)),
        );
    }
}

/// The upright plane a piece of the church is drawn on.
#[derive(Clone, Copy)]
pub(in crate::city) struct Wall {
    origin: Vec3,
    pub(in crate::city) along: Vec3,
    pub(in crate::city) up: Vec3,
    pub(in crate::city) out: Vec3,
}

impl Wall {
    pub(in crate::city) fn new(origin: Vec3, out: Vec3) -> Self {
        Self {
            origin,
            along: Vec3::Y.cross(out),
            up: Vec3::Y,
            out,
        }
    }

    /// The same plane from another point, with another way up: along an arch, say.
    pub(in crate::city) fn turned(&self, at: Vec2, up: Vec2) -> Self {
        let up = self.along * up.x + self.up * up.y;
        Self {
            origin: self.at(at.x, at.y, 0.),
            along: up.cross(self.out),
            up,
            out: self.out,
        }
    }

    pub(in crate::city) fn at(&self, u: f32, y: f32, d: f32) -> Vec3 {
        self.origin + self.along * u + self.up * y + self.out * d
    }
}

/// The part from `a` to `b` on one side (-1 or 1) of a middle line.
pub(in crate::city) fn beside(middle: f32, side: f32, [a, b]: Span) -> Span {
    let (a, b) = (middle + side * a, middle + side * b);
    [a.min(b), a.max(b)]
}

/// Equal pieces, none longer than `most`.
pub(in crate::city) fn split([lo, hi]: Span, most: f32) -> Vec<Span> {
    let n = ((hi - lo).abs() / most - 1e-4).ceil().max(1.) as usize;
    let at = |i: usize| lo + (hi - lo) * i as f32 / n as f32;
    (0..n).map(|i| [at(i), at(i + 1)]).collect()
}

pub(in crate::city) fn panel(m: &mut Carving, w: &Wall, u: Span, y: Span, d: f32, cell: f32) {
    for [a, b] in split(u, cell) {
        for [lo, hi] in split(y, cell) {
            m.flat(w, [vec2(a, lo), vec2(b, lo), vec2(b, hi), vec2(a, hi)], d);
        }
    }
}

/// The side of something that stands out from `d[0]` to `d[1]`, seen from `side`.
pub(in crate::city) fn cheek(m: &mut Carving, w: &Wall, u: f32, y: Span, d: Span, side: f32) {
    for [lo, hi] in split(y, 1.6) {
        let points = [
            vec2(d[0], lo),
            vec2(d[1], lo),
            vec2(d[1], hi),
            vec2(d[0], hi),
        ];
        m.face(
            points.map(|p| w.at(u, p.y, p.x)),
            w.along * side,
            points.map(|p| vec2(p.x, -p.y)),
        );
    }
}

/// A level surface, seen from above (`up` = 1) or below (-1).
pub(in crate::city) fn shelf(m: &mut Carving, w: &Wall, u: Span, y: f32, d: Span, up: f32) {
    let points = [
        vec2(u[0], d[0]),
        vec2(u[1], d[0]),
        vec2(u[1], d[1]),
        vec2(u[0], d[1]),
    ];
    m.face(points.map(|p| w.at(p.x, y, p.y)), w.up * up, points);
}

/// A block standing on something, without back or underside.
pub(in crate::city) fn footed(m: &mut Carving, w: &Wall, u: Span, y: Span, d: Span) {
    panel(m, w, u, y, d[1], 1.6);
    cheek(m, w, u[0], y, d, -1.);
    cheek(m, w, u[1], y, d, 1.);
    shelf(m, w, u, y[1], d, 1.);
}

/// A block standing out from the wall in the air.
pub(in crate::city) fn block(m: &mut Carving, w: &Wall, u: Span, y: Span, d: Span) {
    footed(m, w, u, y, d);
    shelf(m, w, u, y[0], d, -1.);
}

/// A sloping set-off: `d[1]` out at the foot, `d[0]` at the head. Its sides reach `back`.
pub(in crate::city) fn slope(m: &mut Carving, w: &Wall, u: Span, y: Span, d: Span, back: f32) {
    let run = (y[1] - y[0]).hypot(d[1] - d[0]);
    m.face(
        [
            w.at(u[0], y[0], d[1]),
            w.at(u[1], y[0], d[1]),
            w.at(u[1], y[1], d[0]),
            w.at(u[0], y[1], d[0]),
        ],
        w.out * (y[1] - y[0]) + w.up * (d[1] - d[0]),
        [
            vec2(u[0], 0.),
            vec2(u[1], 0.),
            vec2(u[1], -run),
            vec2(u[0], -run),
        ],
    );
    for (u, side) in [(u[0], -1.), (u[1], 1.)] {
        let points = [
            vec2(back, y[0]),
            vec2(d[1], y[0]),
            vec2(d[0], y[1]),
            vec2(back, y[1]),
        ];
        m.face(
            points.map(|p| w.at(u, p.y, p.x)),
            w.along * side,
            points.map(|p| vec2(p.x, -p.y)),
        );
    }
}

/// A level moulding that reaches `reach` out from `d`, closed at both ends.
pub(in crate::city) fn moulding(
    m: &mut Carving,
    w: &Wall,
    u: Span,
    y: Span,
    d: f32,
    reach: f32,
    profile: &[Span],
) {
    let points: Vec<Vec2> = profile
        .iter()
        .map(|p| vec2(d + reach * p[0], y[0] + (y[1] - y[0]) * p[1]))
        .collect();
    let points = relief(points, m.coarse);
    let mut run = 0.;
    for edge in points.windows(2) {
        let (p, q) = (edge[0], edge[1]);
        let step = q - p;
        for [a, b] in split(u, 3.) {
            m.face(
                [
                    w.at(a, p.y, p.x),
                    w.at(b, p.y, p.x),
                    w.at(b, q.y, q.x),
                    w.at(a, q.y, q.x),
                ],
                w.out * step.y - w.up * step.x,
                [
                    vec2(a, -run),
                    vec2(b, -run),
                    vec2(b, -run - step.length()),
                    vec2(a, -run - step.length()),
                ],
            );
        }
        run += step.length();
        for (u, side) in [(u[0], -1.), (u[1], 1.)] {
            let points = [vec2(d, p.y), p, q, vec2(d, q.y)];
            m.face(
                points.map(|p| w.at(u, p.y, p.x)),
                w.along * side,
                points.map(|p| vec2(p.x, -p.y)),
            );
        }
    }
}

/// A row of small stones below a cornice.
pub(in crate::city) fn corbels(m: &mut Carving, w: &Wall, u: Span, y: f32, d: f32) {
    let n = ((u[1] - u[0]) / 0.62).max(1.) as usize;
    for i in 0..n {
        let x = u[0] + (i as f32 + 0.5) * (u[1] - u[0]) / n as f32;
        let (u, y, d) = ([x - 0.13, x + 0.13], [y - 0.34, y + 0.28], [d, d + 0.3]);
        if m.is_coarse() {
            // The cornice lies on them.
            panel(m, w, u, y, d[1], 1.6);
            cheek(m, w, u[0], y, d, -1.);
            cheek(m, w, u[1], y, d, 1.);
            shelf(m, w, u, y[0], d, -1.);
        } else {
            block(m, w, u, y, d);
        }
    }
}

/// A pointed arch over an opening from `u - half` to `u + half`, struck from two centres.
#[derive(Clone, Copy)]
pub(in crate::city) struct Arch {
    pub(in crate::city) u: f32,
    pub(in crate::city) half: f32,
    pub(in crate::city) spring: f32,
    pub(in crate::city) rise: f32,
}

impl Arch {
    pub(in crate::city) fn new(u: f32, half: f32, spring: f32, rise: f32) -> Self {
        Self {
            u,
            half,
            spring,
            rise,
        }
    }

    /// The curve from the left springing over the point to the right one, `n` pieces a
    /// side, moved `grow` outward from the same two centres.
    pub(in crate::city) fn curve(&self, grow: f32, n: usize) -> Vec<Vec2> {
        let radius = (self.half * self.half + self.rise * self.rise) / (2. * self.half);
        let centre = radius - self.half;
        let radius = radius + grow;
        let top = (-centre / radius).clamp(-1., 1.).acos();
        let left: Vec<Vec2> = (0..=n)
            .map(|i| {
                let (sin, cos) = (PI + (top - PI) * i as f32 / n as f32).sin_cos();
                vec2(self.u + centre + radius * cos, self.spring + radius * sin)
            })
            .collect();
        let right = left[..n].iter().rev();
        let right = right.map(|p| vec2(2. * self.u - p.x, p.y));
        left.iter().copied().chain(right).collect()
    }
}

/// A curve on two straight legs down to `foot`.
pub(in crate::city) fn stilted(curve: &[Vec2], foot: f32) -> Vec<Vec2> {
    let (first, last) = (curve[0], curve[curve.len() - 1]);
    std::iter::once(first.with_y(foot))
        .chain(curve.iter().copied())
        .chain(std::iter::once(last.with_y(foot)))
        .collect()
}

/// A whole circle, the way that keeps its outside on the left.
pub(in crate::city) fn ring(at: Vec2, radius: f32, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / n as f32).sin_cos();
            at + vec2(-cos, sin) * radius
        })
        .collect()
}

/// The upper half of a circle, from left to right.
pub(in crate::city) fn half_ring(at: Vec2, radius: f32, n: usize) -> Vec<Vec2> {
    (0..=n)
        .map(|i| {
            let (sin, cos) = (PI * i as f32 / n as f32).sin_cos();
            at + vec2(-cos, sin) * radius
        })
        .collect()
}

/// Half a round bar for [`sweep`], from `r` to `r + width` away from the curve.
pub(in crate::city) fn roll(r: f32, width: f32, d: f32, out: f32) -> [Vec2; 5] {
    [
        vec2(r, d),
        vec2(r + 0.14 * width, d + 0.7 * out),
        vec2(r + 0.5 * width, d + out),
        vec2(r + 0.86 * width, d + 0.7 * out),
        vec2(r + width, d),
    ]
}

/// A bevelled glazing bar, `half` to either side of the curve.
pub(in crate::city) fn bead(half: f32, d: Span) -> [Vec2; 4] {
    [
        vec2(-half, d[0]),
        vec2(-half * 0.45, d[1]),
        vec2(half * 0.45, d[1]),
        vec2(half, d[0]),
    ]
}

/// Draws a profile along a curve on the wall. A profile point is the distance from the
/// curve, away from the opening, and the depth.
pub(in crate::city) fn sweep(m: &mut Carving, w: &Wall, path: &[Vec2], profile: &[Vec2]) {
    draw(m, w, path, profile, false);
}

/// As [`sweep`], round a closed curve.
pub(in crate::city) fn hoop(m: &mut Carving, w: &Wall, path: &[Vec2], profile: &[Vec2]) {
    draw(m, w, path, profile, true);
}

/// A line without the corners that it can do without: no point of it moves further than `most`.
pub(in crate::city) fn fewer(line: &[Vec2], most: f32) -> Vec<Vec2> {
    let kept = keep(line.len(), most, |i, from, to| {
        aside(line[i], line[from], line[to])
    });
    kept.into_iter().map(|i| line[i]).collect()
}

/// The same of a closed one, which keeps at least three.
fn fewer_round(line: &[Vec2], most: f32) -> Vec<Vec2> {
    if most <= 0. {
        return line.to_vec();
    }
    // From one corner to the one furthest from it, and home again.
    let turned = (1..line.len()).max_by(|&a, &b| {
        let far = |i: usize| line[i].distance_squared(line[0]);
        far(a).total_cmp(&far(b))
    });
    let turned = turned.unwrap_or(0);
    let round: Vec<Vec2> = line.iter().chain(&line[..1]).copied().collect();
    let mut kept = fewer(&round[..=turned], most);
    kept.pop();
    kept.extend(fewer(&round[turned..], most));
    kept.pop();
    if kept.len() < 3 { line.to_vec() } else { kept }
}

/// Which places of a row are kept, the first and the last among them, so that none that is left
/// out is further than `most` from the line between its neighbours. `aside(i, from, to)` says how
/// far that is.
fn keep(n: usize, most: f32, aside: impl Fn(usize, usize, usize) -> f32) -> Vec<usize> {
    if most <= 0. || n < 3 {
        return (0..n).collect();
    }
    let mut kept = vec![0, n - 1];
    let mut spans = vec![(0, n - 1)];
    while let Some((from, to)) = spans.pop() {
        let worst = (from + 1..to)
            .map(|i| (i, aside(i, from, to)))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, off)) = worst
            && off > most
        {
            kept.push(i);
            spans.extend([(from, i), (i, to)]);
        }
    }
    kept.sort_unstable();
    kept
}

/// How far a point is from the line between two others.
fn aside(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let along = b - a;
    let share = (p - a).dot(along) / along.length_squared().max(1e-12);
    p.distance(a + along * share.clamp(0., 1.))
}

/// The side view of a moulding in fewer corners. However slight, it still stands out: without
/// that it would lie in the wall behind it.
fn relief(profile: Vec<Vec2>, most: f32) -> Vec<Vec2> {
    let mut kept = fewer(&profile, most);
    if kept.len() == 2 && profile.len() > 2 {
        let off = |p: &Vec2| aside(*p, kept[0], kept[1]);
        let far = profile.iter().map(off).fold(0., f32::max);
        let crest: Vec<Vec2> = profile
            .iter()
            .filter(|p| off(p) > far - 1e-3)
            .copied()
            .collect();
        kept.insert(1, crest.iter().sum::<Vec2>() / crest.len() as f32);
    }
    kept
}

fn draw(m: &mut Carving, w: &Wall, path: &[Vec2], profile: &[Vec2], closed: bool) {
    let path = &if closed {
        fewer_round(path, m.coarse)
    } else {
        fewer(path, m.coarse)
    };
    let profile = &relief(profile.to_vec(), m.coarse);
    let n = path.len();
    // Away from the opening at every point, long enough to mitre the corner there.
    let away: Vec<Vec2> = (0..n)
        .map(|i| {
            let i = if closed { i } else { i.clamp(1, n - 1) };
            path[i] - path[(i + n - 1) % n]
        })
        .zip((0..n).map(|i| {
            let i = if closed { i } else { i.min(n - 2) };
            path[(i + 1) % n] - path[i]
        }))
        .map(|(before, after)| {
            let (a, b) = (before.perp().normalize(), after.perp().normalize());
            let mid = (a + b).normalize_or(a);
            mid / mid.dot(a).max(0.35)
        })
        .collect();
    let mut length = vec![0.];
    for i in 1..=n {
        length.push(length[i - 1] + path[i % n].distance(path[i - 1]));
    }
    for edge in profile.windows(2) {
        let (p, q) = (edge[0], edge[1]);
        let lean = (q - p).normalize_or_zero();
        let at = |k: usize, r: Vec2| {
            let on = path[k] + away[k] * r.x;
            w.at(on.x, on.y, r.y)
        };
        let normal = |k: usize| {
            let away = away[k].normalize();
            let side = (w.along * away.x + w.up * away.y) * -lean.y + w.out * lean.x;
            side.lerp(w.out, m.soft)
        };
        let normals: Vec<Vec3> = (0..n).map(normal).collect();
        let (v, t) = (p.x + p.y, q.x + q.y);
        for i in 0..if closed { n } else { n - 1 } {
            let j = (i + 1) % n;
            m.smooth(
                [at(i, p), at(j, p), at(j, q), at(i, q)],
                [normals[i], normals[j], normals[j], normals[i]],
                [
                    vec2(length[i], v),
                    vec2(length[i + 1], v),
                    vec2(length[i + 1], t),
                    vec2(length[i], t),
                ],
            );
        }
    }
}

/// A hole in a wall: `u`, and how far down and up it is open there.
pub(in crate::city) type Hole = Vec<[f32; 3]>;

pub(in crate::city) fn below(curve: &[Vec2], sill: f32) -> Hole {
    curve.iter().map(|p| [p.x, sill, p.y]).collect()
}

pub(in crate::city) fn round_hole(at: Vec2, radius: f32, n: usize) -> Hole {
    half_ring(at, radius, n)
        .iter()
        .map(|p| [p.x, 2. * at.y - p.y, p.y])
        .collect()
}

/// A panel with a hole in it.
pub(in crate::city) fn pierced(m: &mut Carving, w: &Wall, [u, y]: [Span; 2], d: f32, hole: &Hole) {
    const CELL: f32 = 1.3;
    // Its edge below and above.
    let edges = [1, 2].map(|k| -> Vec<Vec2> { hole.iter().map(|p| vec2(p[0], p[k])).collect() });
    let hole: Hole = keep(hole.len(), m.coarse, |i, from, to| {
        let off = |edge: &Vec<Vec2>| aside(edge[i], edge[from], edge[to]);
        off(&edges[0]).max(off(&edges[1]))
    })
    .into_iter()
    .map(|i| hole[i])
    .collect();
    let (first, last) = (hole[0][0], hole[hole.len() - 1][0]);
    if first > u[0] + 1e-4 {
        panel(m, w, [u[0], first], y, d, CELL);
    }
    if last < u[1] - 1e-4 {
        panel(m, w, [last, u[1]], y, d, CELL);
    }
    for pair in hole.windows(2) {
        let ([a, lo0, hi0], [b, lo1, hi1]) = (pair[0], pair[1]);
        for ([y0, y1], [z0, z1]) in [([y[0], lo0], [y[0], lo1]), ([hi0, y[1]], [hi1, y[1]])] {
            let tall = (y1 - y0).max(z1 - z0);
            if tall < 1e-3 || b - a < 1e-4 {
                continue;
            }
            let n = (tall / CELL).ceil();
            for k in 0..n as usize {
                let (s, t) = (k as f32 / n, (k + 1) as f32 / n);
                let (left, right) = (|s: f32| y0 + (y1 - y0) * s, |s: f32| z0 + (z1 - z0) * s);
                m.flat(
                    w,
                    [
                        vec2(a, left(s)),
                        vec2(b, right(s)),
                        vec2(b, right(t)),
                        vec2(a, left(t)),
                    ],
                    d,
                );
            }
        }
    }
}

/// Glass, a door or a field in an arched opening.
pub(in crate::city) fn fill(m: &mut Carving, w: &Wall, curve: &[Vec2], sill: f32, d: f32) {
    for pair in curve.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        m.flat(w, [a.with_y(sill), b.with_y(sill), b, a], d);
    }
}

/// Painted glass in an arched window. The picture is as wide as the window and as high,
/// with one light to either side of the mullion. The batch has to have a tile of 1.
pub(in crate::city) fn glaze(m: &mut Carving, w: &Wall, curve: &[Vec2], sill: f32, d: f32) {
    let left = vec2(curve[0].x, sill);
    let wide = curve[curve.len() - 1].x - left.x;
    for pair in curve.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let points = [a.with_y(sill), b.with_y(sill), b, a];
        m.face(
            points.map(|p| w.at(p.x, p.y, d)),
            w.out,
            points.map(|p| (p - left) * vec2(1., -1.) / wide),
        );
    }
}

/// A small round light with the flower of the same picture.
pub(in crate::city) fn roundel(m: &mut Carving, w: &Wall, at: Vec2, radius: f32, d: f32) {
    const SIDES: usize = 16;
    let rim = ring(Vec2::ZERO, 1., SIDES);
    for i in 0..SIDES {
        let points = [Vec2::ZERO, rim[i], rim[(i + 1) % SIDES]];
        m.face(
            points.map(|p| w.at(at.x + p.x * radius, at.y + p.y * radius, d)),
            w.out,
            points.map(|p| vec2(0.75, 0.30) + p * vec2(0.105, -0.105)),
        );
    }
}

/// A turned body: radius and height from the bottom up.
pub(in crate::city) fn lathe(m: &mut Carving, at: Vec3, rings: &[Span], sides: usize) {
    let line: Vec<Vec2> = rings.iter().copied().map(Vec2::from_array).collect();
    let rings: Vec<Span> = fewer(&line, m.coarse)
        .iter()
        .map(|p| p.to_array())
        .collect();
    let sides = m.sides(rings.iter().map(|ring| ring[0]).fold(0., f32::max), sides);
    let way = |i: usize| {
        let (sin, cos) = (TAU * i as f32 / sides as f32).sin_cos();
        vec3(cos, 0., sin)
    };
    for pair in rings.windows(2) {
        let ([r0, y0], [r1, y1]) = (pair[0], pair[1]);
        let lean = vec2(y1 - y0, r0 - r1).normalize_or_zero();
        let wide = TAU * r0.max(r1) / sides as f32;
        for i in 0..sides {
            let (a, b) = (way(i), way(i + 1));
            let (na, nb) = (a * lean.x + Vec3::Y * lean.y, b * lean.x + Vec3::Y * lean.y);
            let u = [i as f32 * wide, (i + 1) as f32 * wide];
            m.smooth(
                [
                    at + a * r0 + Vec3::Y * y0,
                    at + b * r0 + Vec3::Y * y0,
                    at + b * r1 + Vec3::Y * y1,
                    at + a * r1 + Vec3::Y * y1,
                ],
                [na, nb, nb, na],
                [
                    vec2(u[0], -y0),
                    vec2(u[1], -y0),
                    vec2(u[1], -y1),
                    vec2(u[0], -y1),
                ],
            );
        }
    }
}

/// A slender column with its base and capital.
pub(in crate::city) fn colonnette(m: &mut Carving, at: Vec3, r: f32, [lo, hi]: Span, sides: usize) {
    let rings = [
        [1.75, lo],
        [1.75, lo + 0.9 * r],
        [1.15, lo + 1.8 * r],
        [1., lo + 2.2 * r],
        [1., hi - 3.6 * r],
        [1.25, hi - 3.2 * r],
        [1.1, hi - 2.9 * r],
        [1.75, hi - 0.9 * r],
        [1.95, hi - 0.8 * r],
        [1.95, hi],
        [0., hi],
    ];
    lathe(m, at, &rings.map(|[wide, y]| [wide * r, y]), sides);
}

/// A slender column that begins half way up a wall, on a corbel.
pub(in crate::city) fn hanging(m: &mut Carving, at: Vec3, r: f32, y: Span, sides: usize) {
    let corbel = [
        [0., -4.4],
        [0.75, -3.2],
        [1.05, -1.8],
        [1.75, -0.4],
        [1.75, 0.],
    ];
    let foot = at + Vec3::Y * y[0];
    lathe(m, foot, &corbel.map(|[wide, y]| [wide * r, y * r]), sides);
    colonnette(m, at, r, y, sides);
}

/// A crocket: a knob of leaves on a short stem that leans `out` and curls up.
pub(in crate::city) fn bud(m: &mut Carving, at: Vec3, out: Vec3, size: f32) {
    let out = out.normalize();
    let side = Vec3::Y.cross(out).normalize_or(Vec3::X) * size * 0.36;
    let up = Vec3::Y * size;
    let heart = at + out * size * 0.42 + up * 0.18;
    if m.is_coarse() {
        // Two leaves that meet in front.
        let tip = heart + out * size * 0.36 - up * 0.2;
        let top = heart + up * 0.46;
        for way in [side, -side] {
            m.face(
                [heart + way - up * 0.3, tip, top],
                out * side.length() + way + up * 0.1,
                [vec2(0., 0.), vec2(size, 0.), vec2(size / 2., -size)],
            );
        }
        return;
    }
    let round = [
        heart - out * size * 0.4 - up * 0.3,
        heart + side,
        heart + out * size * 0.36 + up * 0.1,
        heart - side,
    ];
    let tops = [
        heart + up * 0.46 + out * size * 0.08,
        heart - up * 0.4 - out * size * 0.1,
    ];
    for top in tops {
        for i in 0..4 {
            let (a, b) = (round[i], round[(i + 1) % 4]);
            let normal = (b - a).cross(top - a);
            let outward = normal.dot((a + b + top) / 3. - heart);
            m.face(
                [a, b, top],
                if outward < 0. { -normal } else { normal },
                [vec2(0., 0.), vec2(size, 0.), vec2(size / 2., -size)],
            );
        }
    }
}

/// A four-sided spire with crockets up its edges and a finial.
pub(in crate::city) fn spire(
    m: &mut Carving,
    at: Vec3,
    half: f32,
    y: Span,
    buds: usize,
    size: f32,
) {
    let foot = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .map(|(x, z)| at + vec3(x * half, y[0], z * half));
    let tip = at + Vec3::Y * y[1];
    for i in 0..4 {
        let (a, b) = (foot[i], foot[(i + 1) % 4]);
        let middle = (a + b) / 2.;
        let normal = (b - a).cross(tip - a);
        let outward = normal.dot((middle - at).with_y(0.));
        m.face(
            [a, b, tip],
            if outward < 0. { -normal } else { normal },
            [
                vec2(0., 0.),
                vec2(2. * half, 0.),
                vec2(half, -tip.distance(middle)),
            ],
        );
        for j in 0..buds {
            let t = (j as f32 + 0.6) / (buds as f32 + 0.5);
            bud(
                m,
                a.lerp(tip, t),
                (a - at).with_y(0.),
                size * (1. - 0.45 * t),
            );
        }
    }
    let k = size * 0.55;
    let rings = [
        [0.25, -1.2],
        [0.9, -0.4],
        [0.35, 0.1],
        [1.35, 0.9],
        [0.4, 1.5],
        [0., 2.4],
    ];
    lathe(m, tip, &rings.map(|[r, y]| [r * k, y * k]), 6);
}

/// A small gable that stands `out` from `d`: `half` wide, from `y[0]` to its tip.
pub(in crate::city) fn gablet(
    m: &mut Carving,
    w: &Wall,
    u: f32,
    half: f32,
    y: Span,
    d: f32,
    out: f32,
) {
    let tip = vec2(u, y[1]);
    let feet = [vec2(u - half, y[0]), vec2(u + half, y[0])];
    m.flat(w, [feet[0], feet[1], tip], d + out);
    for (foot, side) in feet.into_iter().zip([-1., 1.]) {
        m.face(
            [
                w.at(foot.x, foot.y, d),
                w.at(foot.x, foot.y, d + out),
                w.at(tip.x, tip.y, d + out),
                w.at(tip.x, tip.y, d),
            ],
            w.along * side * (y[1] - y[0]) + w.up * half,
            [
                vec2(0., 0.),
                vec2(out, 0.),
                vec2(out, -half),
                vec2(0., -half),
            ],
        );
    }
    shelf(m, w, [u - half, u + half], y[0], [d, d + out], -1.);
}

/// A square shaft with four gables under a spire.
#[derive(Clone, Copy)]
pub(in crate::city) struct Pinnacle {
    pub(in crate::city) half: f32,
    pub(in crate::city) foot: f32,
    pub(in crate::city) shaft: f32,
    pub(in crate::city) top: f32,
    pub(in crate::city) buds: usize,
    pub(in crate::city) size: f32,
}

impl Pinnacle {
    pub(in crate::city) fn raise(&self, m: &mut Carving, at: Vec3) {
        let &Self { half, foot, .. } = self;
        let head = foot + self.shaft;
        for out in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
            let w = &Wall::new(at, out);
            panel(m, w, [-half, half], [foot, head], half, 1.6);
            let wide = [-half - 0.06, half + 0.06];
            moulding(m, w, wide, [head - 0.22, head], half, 0.09, STRING);
            let gable = [head, head + half * 2.5];
            gablet(m, w, 0., half * 1.02, gable, half * 0.55, half * 0.5);
            if half > 0.42 {
                let arch = Arch::new(0., half * 0.5, foot + self.shaft * 0.72, half * 0.8);
                let path = stilted(&arch.curve(0., 4), foot + self.shaft * 0.1);
                sweep(m, w, &path, &roll(0., half * 0.16, half, 0.07));
            }
        }
        spire(m, at, half * 0.8, [head, self.top], self.buds, self.size);
    }
}

/// A straight glazing bar.
pub(in crate::city) fn bar(m: &mut Carving, w: &Wall, a: Vec2, b: Vec2, half: f32, d: Span) {
    sweep(m, w, &[a, b], &bead(half, d));
}

/// A round stick between two points, as thick as `r[0]` at one end and `r[1]` at the other:
/// a sleeve, a staff, a beard.
pub(in crate::city) fn limb(m: &mut Carving, a: Vec3, b: Vec3, r: Span) {
    let axis = (b - a).normalize();
    let across = axis.any_orthonormal_vector();
    let over = axis.cross(across);
    let way = |i: usize| {
        let (sin, cos) = (TAU * i as f32 / 6.).sin_cos();
        across * cos + over * sin
    };
    for i in 0..6 {
        let (p, q) = (way(i), way(i + 1));
        m.smooth(
            [a + p * r[0], a + q * r[0], b + q * r[1], b + p * r[1]],
            [p, q, q, p],
            [vec2(0., 0.), vec2(0.1, 0.), vec2(0.1, -1.), vec2(0., -1.)],
        );
        m.face([b, b + p * r[1], b + q * r[1]], axis, [vec2(0., -1.); 3]);
    }
}

/// Closed rings of corners, one above the other, joined into a body.
pub(in crate::city) fn loft(m: &mut Carving, rings: &[Vec<Vec3>], round: bool) {
    for pair in rings.windows(2) {
        let (low, high) = (&pair[0], &pair[1]);
        let n = low.len();
        let mut middle = Vec3::ZERO;
        for i in 0..n {
            middle += (low[i] + high[i]) / (2 * n) as f32;
        }
        for i in 0..if round { n } else { n - 1 } {
            let j = (i + 1) % n;
            let normal = (low[j] - low[i]).cross(high[i] - low[i]);
            let outward = normal.dot(low[i] + high[j] - middle * 2.);
            let u = i as f32 * 0.1;
            m.face(
                [low[i], low[j], high[j], high[i]],
                if outward < 0. { -normal } else { normal },
                [
                    vec2(u, 0.),
                    vec2(u + 0.1, 0.),
                    vec2(u + 0.1, -0.3),
                    vec2(u, -0.3),
                ],
            );
        }
    }
}

/// A rounded surface through rows of corners: a row runs from left to right as one faces it,
/// and the next one lies above. With each corner goes how bright it is to look at, up to 1.
pub(in crate::city) fn skin(m: &mut Carving, rows: &[Vec<(Vec3, f32)>]) {
    let first = m.mesh.positions.len() as u32;
    let wide = rows[0].len();
    for (j, row) in rows.iter().enumerate() {
        let (below, above) = (
            &rows[j.saturating_sub(1)],
            &rows[(j + 1).min(rows.len() - 1)],
        );
        for (i, &(at, light)) in row.iter().enumerate() {
            let along = row[(i + 1).min(wide - 1)].0 - row[i.saturating_sub(1)].0;
            let up = above[i].0 - below[i].0;
            let uv = m.picture(vec2(i as f32 * 0.05, -(j as f32) * 0.08));
            m.mesh.vertex_shaded(at, along.cross(up), uv, light * light);
        }
    }
    for j in 0..rows.len() - 1 {
        for i in 0..wide - 1 {
            let a = first + (j * wide + i) as u32;
            let b = a + wide as u32;
            // Split along the shorter way, so that the two halves of a face are alike.
            let rise = rows[j][i].0.distance_squared(rows[j + 1][i + 1].0);
            let fall = rows[j][i + 1].0.distance_squared(rows[j + 1][i].0);
            let two = if rise <= fall {
                [a, a + 1, b + 1, a, b + 1, b]
            } else {
                [a, a + 1, b, a + 1, b + 1, b]
            };
            m.mesh.indices.extend_from_slice(&two);
        }
    }
}

/// Points along the left half of an arch, `step` apart, each with the way up the arch.
pub(in crate::city) fn climb(half: &[Vec2], step: f32) -> Vec<(Vec2, Vec2)> {
    let long: f32 = half.windows(2).map(|p| p[0].distance(p[1])).sum();
    let n = (long / step).max(1.) as usize;
    let mut places = Vec::new();
    let mut run = 0.;
    for pair in half.windows(2) {
        let piece = pair[0].distance(pair[1]);
        while places.len() < n && (places.len() as f32 + 0.3) * long / n as f32 <= run + piece {
            let share = ((places.len() as f32 + 0.3) * long / n as f32 - run) / piece;
            places.push((
                pair[0].lerp(pair[1], share),
                (pair[1] - pair[0]).normalize(),
            ));
        }
        run += piece;
    }
    places
}

/// What the rain has washed down from a ledge at `y[1]`, a hand before a flat wall. The
/// picture is as high as the stain; the batch has to have a tile of 1.
pub(in crate::city) fn stain(m: &mut Carving, w: &Wall, u: Span, y: Span, d: f32) {
    const PICTURE: f32 = 7.;
    let points = [
        vec2(u[0], y[0]),
        vec2(u[1], y[0]),
        vec2(u[1], y[1]),
        vec2(u[0], y[1]),
    ];
    // Every stain starts elsewhere in the picture.
    let start = (u[0] * 0.37 + y[1] * 0.61 + w.out.x * 0.29).rem_euclid(1.);
    m.face(
        points.map(|p| w.at(p.x, p.y, d + 0.025)),
        w.out,
        points.map(|p| vec2(start + (p.x - u[0]) / PICTURE, (y[1] - p.y) / (y[1] - y[0]))),
    );
}

/// Smooth noise in space, -1 to 1.
fn noise(p: Vec3) -> f32 {
    let knot = |x: i32, y: i32, z: i32| {
        let hash = (x.wrapping_mul(374_761_393) as u32)
            .wrapping_add(y.wrapping_mul(668_265_263) as u32)
            .wrapping_add(z.wrapping_mul(2_147_483_647) as u32);
        let hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
        ((hash ^ (hash >> 16)) & 0xffff) as f32 / 32_767.5 - 1.
    };
    let cell = p.floor();
    let t = p - cell;
    let t = t * t * (Vec3::splat(3.) - t * 2.);
    let cell = cell.as_ivec3();
    let row = |y: i32, z: i32| {
        let a = knot(cell.x, cell.y + y, cell.z + z);
        a + (knot(cell.x + 1, cell.y + y, cell.z + z) - a) * t.x
    };
    let sheet = |z: i32| row(0, z) + (row(1, z) - row(0, z)) * t.y;
    sheet(0) + (sheet(1) - sheet(0)) * t.z
}

/// Four hundred years of rain and smoke, painted into the corners of a mesh. Water runs
/// black from the `ledges`; the foot is brown with damp and hands; what lies deep behind the
/// west front stays dark.
pub(in crate::city) fn weather(mesh: &mut MeshData, ledges: &[f32]) {
    for ((p, n), colour) in mesh
        .positions
        .iter()
        .zip(&mesh.normals)
        .zip(&mut mesh.colors)
    {
        let (p, up, west) = (Vec3::from_array(*p), n[1], n[2].abs() > 0.2);
        let run = noise(p * vec3(1.15, 0.06, 1.15));
        let cloud = noise(p * vec3(0.11, 0.09, 0.11));
        let mut light = 1. + 0.13 * cloud + 0.08 * noise(p * 0.45);
        let mut soot = 0.0_f32;
        let mut moss = 0.;
        if up < 0.4 {
            light += 0.09 * run;
            for below in ledges.iter().map(|y| y - p.y) {
                if (0.0..7.0).contains(&below) {
                    soot = soot.max((1. - below / 7.) * (0.62 + 0.6 * run));
                }
            }
            soot *= 0.42;
        }
        // Damp and dirt climb the lowest metres, unevenly.
        // Not the flags: they are swept.
        let flags = up > 0.4 && p.y < 0.1;
        let foot = if flags {
            0.
        } else {
            (1. - p.y / (6.5 + 2.5 * cloud)).clamp(0., 1.)
        };
        light -= 0.34 * foot;
        if up > 0.4 {
            light -= 0.20 + 0.10 * run;
            moss = if flags { 0. } else { 0.07 };
        } else if up < -0.5 {
            light -= 0.30;
        }
        if west && p.z > 77. {
            light -= 0.11 * (81. - p.z).clamp(0., 3.);
        }
        let light = (light - soot).max(0.2);
        colour[0] *= light;
        colour[1] *= light * (1. + moss * 0.6 - 0.035 * foot);
        colour[2] *= light * (1. - moss + soot * 0.10 - 0.11 * foot);
    }
}

/// Under a roof no rain falls. The stone is brown where hands and shoulders reach it, dark
/// with the smoke of candles under the vaults, and never quite even.
pub(in crate::city) fn wear(mesh: &mut MeshData) {
    for ((p, n), colour) in mesh
        .positions
        .iter()
        .zip(&mesh.normals)
        .zip(&mut mesh.colors)
    {
        let (p, up) = (Vec3::from_array(*p), n[1]);
        let mut light = 1. + 0.12 * noise(p * 0.09) + 0.08 * noise(p * 0.43);
        let foot = if up < 0.5 {
            (1. - p.y / 3.5).clamp(0., 1.)
        } else {
            0.
        };
        let smoke = ((p.y - 24.) / 18.).clamp(0., 1.);
        light -= 0.18 * foot + 0.14 * smoke;
        colour[0] *= light;
        colour[1] *= light * (1. - 0.03 * foot - 0.02 * smoke);
        colour[2] *= light * (1. - 0.09 * foot - 0.06 * smoke);
    }
}
