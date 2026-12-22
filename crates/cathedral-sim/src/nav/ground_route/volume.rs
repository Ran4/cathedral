//! Swept clearance on each affine piece of the centre path. The foot-square
//! maximum is measured independently of the centre that the sim publishes.

use super::geometry::{Face, Interval, ROUNDING_M, mix};
use super::{Block, Clearance, DVec2, Edge, Report, Scene, SolidId, Vec3, WALK_Y, body, xz};

const FOOT: f64 = 0.35;
const HALF_HEIGHT: f64 = 0.90;
const SKIN: f64 = 0.002;
const PAD: f64 = FOOT + SKIN;
const LOW: f64 = WALK_Y - HALF_HEIGHT - SKIN;
const HIGH: f64 = WALK_Y + HALF_HEIGHT + SKIN;
const FULL_HEIGHT: f64 = 2.0 * (HALF_HEIGHT + SKIN);

/// Fixed or active vertical solid. Its top may also carry a floor supplied
/// through the surface adapter. Never exclude the solid by support id: the
/// very same box has to stop a head passing beneath its underside.
#[derive(Clone, Debug)]
pub struct Solid {
    id: SolidId,
    min_y: f64,
    max_y: f64,
    base: Option<Box<Solid>>,
    // Outward half-planes of the Minkowski sum with the padded body in XZ.
    planes: Vec<(DVec2, f64)>,
}

impl Solid {
    pub fn from_box(id: SolidId, min: Vec3, max: Vec3) -> Result<Self, Block> {
        if !min.is_finite() || !max.is_finite() || !min.cmplt(max).all() {
            return Err(Block::BadSolid(id));
        }
        Self::prism(
            id,
            &[
                [min.x, min.z],
                [max.x, min.z],
                [max.x, max.z],
                [min.x, max.z],
            ],
            min.y,
            max.y,
        )
    }

    /// One convex footprint, either winding, without a repeated last point.
    pub fn prism(
        id: SolidId,
        footprint: &[[f64; 2]],
        min_y: f64,
        max_y: f64,
    ) -> Result<Self, Block> {
        if footprint.len() < 3
            || !min_y.is_finite()
            || !max_y.is_finite()
            || min_y >= max_y
            || footprint.iter().flatten().any(|v| !v.is_finite())
        {
            return Err(Block::BadSolid(id));
        }
        let vertices = || footprint.iter().copied().map(DVec2::from_array);
        let mut planes = Vec::with_capacity(footprint.len() + 4);
        // Both the box axes and the prism normals are separating axes.
        let mut add = |n: DVec2| {
            let outer = vertices()
                .map(|p| p.dot(n))
                .fold(f64::NEG_INFINITY, f64::max);
            planes.push((n, outer + PAD * (n.x.abs() + n.y.abs())));
        };
        for axis in [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y] {
            add(axis);
        }
        let mut winding = 0.0_f64;
        for (a, b) in vertices().zip(vertices().cycle().skip(1)) {
            let d = b - a;
            let n = DVec2::new(d.y, -d.x)
                .try_normalize()
                .ok_or(Block::BadSolid(id))?;
            let mut positive = false;
            let mut negative = false;
            for p in vertices() {
                let v = (p - a).dot(n);
                positive |= v > 1e-10;
                negative |= v < -1e-10;
            }
            if positive == negative {
                return Err(Block::BadSolid(id));
            }
            let orientation = if positive { -1.0 } else { 1.0 };
            if winding != 0.0 && winding != orientation {
                return Err(Block::BadSolid(id));
            }
            winding = orientation;
            if n.x != 0.0 && n.y != 0.0 {
                add(n * orientation);
            }
        }
        if planes.iter().any(|(_, k)| !k.is_finite()) {
            return Err(Block::BadSolid(id));
        }
        Ok(Self {
            id,
            min_y,
            max_y,
            base: None,
            planes,
        })
    }

    /// Attach the actual core beneath a nosing (e.g. the Tallage flight).
    /// Keep both shapes and both ids for collisions, including on the way
    /// under the stair. Only their common surveyed top may carry a step.
    /// The core's entire bounding box must fit directly against that cap.
    pub fn with_base(mut self, base: Solid) -> Result<Self, Block> {
        if self.base.is_some()
            || base.base.is_some()
            || base.id == self.id
            || base.max_y != self.min_y
        {
            return Err(Block::BadSolid(base.id));
        }
        // The first four axes are +X, -X, +Z, -Z, padded equally on
        // both solids. Every corner of the core must be under the cap.
        let p = &base.planes;
        for x in [-p[1].1, p[0].1] {
            for z in [-p[3].1, p[2].1] {
                let corner = DVec2::new(x, z);
                if self.planes.iter().any(|(n, k)| n.dot(corner) > *k) {
                    return Err(Block::BadSolid(base.id));
                }
            }
        }
        self.base = Some(Box::new(base));
        Ok(self)
    }

    fn overlap(&self, a: DVec2, b: DVec2, floor: Line) -> Option<Interval> {
        let mut span = Interval::FULL;
        let mut inside = |u: f64, v: f64| {
            // Touching a face and travelling parallel to it is a slide.
            (u > 0.0 || v > 0.0) && span.clip(u, v)
        };
        if !inside(self.max_y - (floor.a + LOW), self.max_y - (floor.b + LOW)) {
            return None;
        }
        for &(n, k) in &self.planes {
            if !inside(k - n.dot(a), k - n.dot(b)) {
                return None;
            }
        }
        (span.lo < span.hi).then_some(span)
    }

    // Both ends must be on the very same side of this fixed solid, with
    // its actual top at the higher step. An id alone never clears a wall.
    fn carries_edge(&self, a: Vec3, b: Vec3, inside: Vec3) -> bool {
        if a.y != self.max_y || b.y != self.max_y {
            return false;
        }
        let mut on_edge = false;
        for &(n, k) in &self.planes {
            let h = k - PAD * (n.x.abs() + n.y.abs());
            let u = h - n.dot(xz(a));
            let v = h - n.dot(xz(b));
            if u < -ROUNDING_M || v < -ROUNDING_M {
                return false;
            }
            on_edge |= u.abs() <= ROUNDING_M && v.abs() <= ROUNDING_M && n.dot(xz(inside)) < h;
        }
        on_edge
    }
}

/// A linear quantity on the local [0,1] of a single triangle crossing.
#[derive(Clone, Copy)]
struct Line {
    a: f64,
    b: f64,
}

impl Line {
    fn at(self, t: f64) -> f64 {
        if t == 1.0 {
            self.b
        } else {
            self.a + t * (self.b - self.a)
        }
    }
}

fn band(r: &mut Interval, a: f64, b: f64) -> bool {
    r.clip(FOOT + a, FOOT + b) && r.clip(FOOT - a, FOOT - b)
}

/// A point or line of tangency with a higher tread is not bearing area.
/// The five separating axes are the square's X/Z and the face normals.
fn area<S: Copy, L: Copy>(face: &Face<S, L>, a: DVec2, b: DVec2) -> Option<Interval> {
    let mut r = Interval::FULL;
    let mut inside = |u: f64, v: f64| (u > 0. || v > 0.) && r.clip(u, v);
    for axis in 0..2 {
        let [x, y, z] = face.corners.map(|v| xz(v)[axis]);
        let lo = x.min(y).min(z);
        let hi = x.max(y).max(z);
        if !inside(a[axis] + FOOT - lo, b[axis] + FOOT - lo)
            || !inside(hi - (a[axis] - FOOT), hi - (b[axis] - FOOT))
        {
            return None;
        }
    }
    for i in 0..3 {
        let n = face.inward(i);
        let offset = DVec2::new(FOOT * n.x.signum(), FOOT * n.y.signum());
        if !inside(face.side(i, a + offset), face.side(i, b + offset)) {
            return None;
        }
    }
    (r.lo < r.hi).then_some(r)
}

/// When the moving square meets a finite edge. In addition to the two box
/// axes, project on the normal of the edge to exclude corner near misses.
fn touches(a: DVec2, b: DVec2, u: DVec2, v: DVec2) -> Option<Interval> {
    let d = v - u;
    let mut r = Interval::FULL;
    let normal = DVec2::new(-d.y, d.x);
    for n in [DVec2::X, DVec2::Y]
        .into_iter()
        .chain((d.x != 0.0 && d.y != 0.0).then_some(normal))
    {
        let e = n.dot(u);
        let f = n.dot(v);
        let radius = PAD * (n.x.abs() + n.y.abs());
        let lo = e.min(f) - radius;
        let hi = e.max(f) + radius;
        if !r.clip(n.dot(a) - lo, n.dot(b) - lo) || !r.clip(hi - n.dot(a), hi - n.dot(b)) {
            return None;
        }
    }
    Some(r)
}

/// At any instant the clipped foot polygon has three possible kinds of
/// vertices: triangle corners inside the square, square corners inside the
/// triangle and intersections of their edges. Each such vertex travels on
/// a line over a closed interval. Its height, and its difference to the
/// centre height, have their extrema at the ends of that interval. This also
/// finds an intermediate peak that neither end pose stands on.
fn bearing<S: Copy, L: Copy>(
    face: &Face<S, L>,
    a: DVec2,
    b: DVec2,
    mut emit: impl FnMut(Interval, Line),
) {
    let Some(active) = area(face, a, b) else {
        return;
    };
    let mut record = |span: Interval, line: Line| {
        if let Some(span) = span.intersect(active) {
            emit(span, line);
        }
    };
    for i in 0..3 {
        let v = face.corners[i];
        let u = face.corners[(i + 1) % 3];
        let p = xz(v);
        let d = xz(u) - p;
        let mut span = Interval::FULL;
        if band(&mut span, p.x - a.x, p.x - b.x) && band(&mut span, p.y - a.y, p.y - b.y) {
            record(span, Line { a: v.y, b: v.y });
        }
        // A parallel edge contributes through its endpoints or the square
        // corners, so division by a zero component is never necessary.
        for (axis, other) in [(0, 1), (1, 0)] {
            if d[axis] == 0.0 {
                continue;
            }
            for side in [-FOOT, FOOT] {
                let alpha = (a[axis] + side - p[axis]) / d[axis];
                let beta = (b[axis] + side - p[axis]) / d[axis];
                let mut span = Interval::FULL;
                if span.clip(alpha, beta)
                    && span.clip(1.0 - alpha, 1.0 - beta)
                    && band(
                        &mut span,
                        p[other] + d[other] * alpha - a[other],
                        p[other] + d[other] * beta - b[other],
                    )
                {
                    record(
                        span,
                        Line {
                            a: v.y + (u.y - v.y) * alpha,
                            b: v.y + (u.y - v.y) * beta,
                        },
                    );
                }
            }
        }
    }
    for dx in [-FOOT, FOOT] {
        for dz in [-FOOT, FOOT] {
            let offset = DVec2::new(dx, dz);
            if let Some(span) = face.interval(a + offset, b + offset) {
                record(
                    span,
                    Line {
                        a: face.height(a + offset),
                        b: face.height(b + offset),
                    },
                );
            }
        }
    }
}

/// Portion of one triangle span where the padded XZ box overlaps a solid
/// whose top is above the walker's lower limit. Intersect *this* interval
/// with each height line: a hill before the arch cannot lower its clearance.
struct Window<'a> {
    solid: &'a Solid,
    cap: Option<&'a Solid>,
    span: Interval,
    treads: Vec<Interval>,
    worst: (f64, f64),
    first: Option<(f64, f64)>,
}

impl Window<'_> {
    /// Require continuous coverage of the entire contact, even where one
    /// physical tread was divided among several boundary parts.
    fn carried(&mut self) -> bool {
        self.treads.sort_unstable_by(|a, b| a.lo.total_cmp(&b.lo));
        let mut through = self.span.lo;
        for part in &self.treads {
            if part.lo > through {
                break;
            }
            through = through.max(part.hi);
            if through >= self.span.hi {
                return true;
            }
        }
        false
    }

    fn check(&mut self, span: Interval, height: Line, above: f64) {
        let Some(overlap) = self.span.intersect(span) else {
            return;
        };
        let gap = |t| self.solid.min_y - (height.at(t) + above);
        let lo = gap(overlap.lo);
        let hi = gap(overlap.hi);
        let (t, m) = if lo <= hi {
            (overlap.lo, lo)
        } else {
            (overlap.hi, hi)
        };
        if m < self.worst.1 || (m == self.worst.1 && t < self.worst.0) {
            self.worst = (t, m);
        }
        if m < 0.0 {
            let entry = if lo <= 0.0 {
                overlap.lo
            } else {
                overlap.at(lo / (lo - hi))
            };
            let top = height.at(entry) + above;
            if self
                .first
                .is_none_or(|(t, y)| entry < t || (entry == t && top > y))
            {
                self.first = Some((entry, top));
            }
        }
    }
}

impl<S: Copy + Eq, L: Copy + Eq> Scene<'_, S, L> {
    pub(super) fn measure(
        &self,
        centre: &Face<S, L>,
        a: DVec2,
        b: DVec2,
        leg: Interval,
        report: &mut Report<S>,
    ) -> Result<(), Block> {
        let floor = Line {
            a: centre.height(a),
            b: centre.height(b),
        };
        let mut windows: Vec<_> = self
            .fixed
            .iter()
            .map(|s| (s, Some(s)))
            .chain(self.active.iter().map(|s| (s, None)))
            .flat_map(|(s, cap)| {
                std::iter::once(s)
                    .chain(s.base.as_deref())
                    .map(move |part| (part, cap))
            })
            .filter_map(|(solid, cap)| {
                let span = solid.overlap(a, b, floor)?;
                let mut w = Window {
                    solid,
                    cap,
                    span,
                    treads: Vec::new(),
                    worst: (0.0, f64::INFINITY),
                    first: None,
                };
                w.check(span, floor, HIGH);
                Some(w)
            })
            .collect();

        // Walk only the connected faces touched by the footprint. A deck
        // directly above this lane never becomes a candidate by proximity.
        // A foot can straddle a physical portal before the centre crosses.
        // Intersect reach along the chain of mates. A link touched at the
        // end cannot put a different deck under the foot at the beginning.
        let mut faces = vec![(*centre, Interval::FULL)];
        let mut i = 0;
        while i < faces.len() {
            let (face, reach) = faces[i];
            let at_end = leg.hi == 1.0 && reach.hi == 1.0 && area(&face, b, b).is_some();
            bearing(&face, a, b, |span, support| {
                let Some(span) = reach.intersect(span) else {
                    return;
                };
                for t in [span.lo, span.hi] {
                    let y = support.at(t);
                    report.peak_bearing_y = report.peak_bearing_y.max(y);
                    report.max_rise_m = report.max_rise_m.max(y - floor.at(t));
                }
                if at_end && span.hi == 1.0 {
                    report.bearing_y = report.bearing_y.max(support.b);
                }
                for w in &mut windows {
                    w.check(span, support, FULL_HEIGHT);
                }
            });
            for j in 0..3 {
                let edge = face.edges[j];
                let Some(other) = edge.other() else { continue };
                let u = face.corners[j];
                let v = face.corners[(j + 1) % 3];
                let Some(span) = touches(a, b, xz(u), xz(v)).and_then(|s| s.intersect(reach))
                else {
                    continue;
                };
                let seen = faces
                    .iter()
                    .any(|(f, r)| f.id == other.triangle && r.lo <= span.lo && r.hi >= span.hi);
                if seen && !matches!(edge, Edge::Step { tread: Some(_), .. }) {
                    continue;
                }
                let Some(next) = self.mate(&face, j)? else {
                    continue;
                };
                if let Edge::Step {
                    tread: Some(id), ..
                } = edge
                {
                    let k = usize::from(other.edge);
                    let p = next.corners[k];
                    let q = next.corners[(k + 1) % 3];
                    // Visit only from the high side. The two sides can meet
                    // again through other edges of a split stair or landing.
                    if u.y >= q.y && v.y >= p.y {
                        for w in &mut windows {
                            if let Some(cap) = w.cap
                                && cap.id == id
                                && cap.carries_edge(u, v, face.corners[(j + 2) % 3])
                            {
                                w.treads.push(span);
                            }
                        }
                    }
                }
                if !seen {
                    faces.push((next, span));
                }
            }
            i += 1;
        }

        let mut first: Option<(f64, f64, Clearance)> = None;
        for mut w in windows {
            if w.carried() {
                continue;
            }
            let solid = w.solid.id;
            let (time, gap_m) = w.worst;
            let fraction = leg.at(time);
            let worst = Clearance {
                solid,
                fraction,
                gap_m,
            };
            if report
                .overhead
                .is_none_or(|c| (gap_m, fraction, solid) < (c.gap_m, c.fraction, c.solid))
            {
                report.overhead = Some(worst);
            }
            if let Some((t, top)) = w.first
                && first.is_none_or(|(old, _, c)| (t, solid) < (old, c.solid))
            {
                first = Some((t, top, worst));
            }
        }
        if let Some((t, top, worst)) = first {
            let y = floor.at(t);
            return Err(Block::Obstacle {
                solid: worst.solid,
                fraction: leg.at(t),
                at: body(mix(a, b, t), y),
                triangle: centre.id,
                bottom: y + LOW,
                top,
                worst,
            });
        }
        Ok(())
    }
}
