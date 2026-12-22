//! Continuous translation of the animal's upright boxes against convex
//! solids. All time parameters are on the input curve. Both a rail and
//! the underside of an occupied deck are real obstacles.

use super::curve::Scalar;
use super::geometry::{Axes, add, cross, dot, right, sub, valid};
use super::{Clearance, Curve, Fault, Problem, Report, SampleKey, Triangle, WorldPoint, Xyz, Xz};

mod projection;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub lo: Xz,
    pub hi: Xz,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// The caller can account for the entire requested region, including
    /// solid earth below its top and any intentionally empty columns.
    Complete,
    Unknown,
}

/// Borrow only the nearby convex pieces of the world, including the
/// backing of the street, undersides, fixed and active obstructions. Never
/// discard an earth column because its visible top is above the query.
pub trait Space {
    fn visit_solids(&self, bounds: Bounds, visit: &mut dyn FnMut(Solid<'_>)) -> Coverage;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub origin: WorldPoint,
    pub gradient: Xz,
}

impl Plane {
    pub const fn level(world_y: f64) -> Self {
        Self {
            origin: WorldPoint::new([0., 0.], world_y),
            gradient: [0., 0.],
        }
    }

    pub fn at(self, xz: Xz) -> f64 {
        self.origin.world_y + dot(sub(xz, self.origin.xz), self.gradient)
    }

    fn valid(self) -> bool {
        self.origin.valid() && valid(self.gradient)
    }
}

impl<S> Triangle<S> {
    pub fn footprint(&self) -> [Xz; 3] {
        self.vertices.map(|[x, _, z]| [f64::from(x), f64::from(z)])
    }

    /// Interpolate exactly the supplied delivery vertices.
    pub fn plane(&self) -> Result<Plane, Problem> {
        let [a, b, c] = self
            .vertices
            .map(|v| WorldPoint::from_xyz(v.map(f64::from)));
        let u = sub(b.xz, a.xz);
        let v = sub(c.xz, a.xz);
        let d = cross(u, v);
        if !a.valid() || !b.valid() || !c.valid() || d >= 0. {
            return Err(Problem::InvalidTriangle(self.id));
        }
        let (p, q) = (b.world_y - a.world_y, c.world_y - a.world_y);
        let gradient = [(p * v[1] - q * u[1]) / d, (u[0] * q - v[0] * p) / d];
        if !valid(gradient) {
            return Err(Problem::InvalidTriangle(self.id));
        }
        Ok(Plane {
            origin: a,
            gradient,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lower {
    /// Filled all the way down. Being wholly below the top is an intrusion.
    Earth,
    /// An actual finite underside. There may be free air below this slab.
    Underside(Plane),
}

#[derive(Clone, Copy, Debug)]
pub struct Solid<'a> {
    pub id: u32,
    /// Convex, in perimeter order, no repeated closing point.
    pub footprint: &'a [Xz],
    pub top: Plane,
    pub lower: Lower,
}

impl Solid<'_> {
    fn edges(&self) -> impl Iterator<Item = (Xz, Xz)> + '_ {
        self.footprint
            .iter()
            .copied()
            .zip(self.footprint.iter().copied().cycle().skip(1))
    }

    fn validate(&self) -> Result<(), Problem> {
        let bad = Problem::InvalidSolid(self.id);
        if self.footprint.len() < 3
            || !self.top.valid()
            || matches!(self.lower, Lower::Underside(p) if !p.valid())
        {
            return Err(bad);
        }
        let mut sign = 0.;
        for (a, b) in self.edges() {
            if !valid(a) || a == b || !valid([self.top.at(a)]) {
                return Err(bad);
            }
            if let Lower::Underside(p) = self.lower
                && (!valid([p.at(a)]) || p.at(a) > self.top.at(a))
            {
                return Err(bad);
            }
            let edge = sub(b, a);
            let mut off_line = false;
            for &p in self.footprint {
                let d = cross(edge, sub(p, a));
                if d != 0. {
                    off_line = true;
                    if sign != 0. && sign != d.signum() {
                        return Err(bad);
                    }
                    sign = d.signum();
                }
            }
            if !off_line {
                return Err(bad);
            }
        }
        Ok(())
    }
}

/// A measured body region in local ground-up units before build scale.
/// Supply separate boxes for e.g. belly, muzzle, ears, tail and each wing.
/// For changing poses cover their full motion over this particular span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub id: u32,
    pub min: Xyz,
    pub max: Xyz,
}

impl Part {
    fn valid(self) -> bool {
        valid(self.min) && valid(self.max) && (0..3).all(|i| self.min[i] < self.max[i])
    }

    /// Enclose all yaw rotations of this part from zero to the specified
    /// signed angle in XZ. Cover the coordinate extrema between the ends.
    pub fn yaw_envelope(self, angle: f64) -> Result<Self, Problem> {
        use std::f64::consts::{FRAC_PI_2, TAU};
        if !self.valid() || !angle.is_finite() {
            return Err(Problem::InvalidBody);
        }
        let mut out = self;
        let (lo, hi) = (angle.clamp(-TAU, 0.), angle.clamp(0., TAU));
        let include = |out: &mut Self, x: f64, z: f64| {
            out.min[0] = out.min[0].min(x);
            out.min[2] = out.min[2].min(z);
            out.max[0] = out.max[0].max(x);
            out.max[2] = out.max[2].max(z);
        };
        let (s, c) = angle.sin_cos();
        for x in [self.min[0], self.max[0]] {
            for z in [self.min[2], self.max[2]] {
                include(&mut out, x * c - z * s, x * s + z * c);
                let r = x.hypot(z);
                let a = z.atan2(x);
                for (i, p) in [[r, 0.], [0., r], [-r, 0.], [0., -r]]
                    .into_iter()
                    .enumerate()
                {
                    let t = (i as f64 * FRAC_PI_2 - a).rem_euclid(TAU);
                    if t <= hi || t - TAU >= lo {
                        include(&mut out, p[0], p[1]);
                    }
                }
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Body<'a> {
    pub parts: &'a [Part],
    pub scale: f64,
}

impl Body<'_> {
    pub(super) fn validate(&self) -> Result<(), Problem> {
        if self.parts.is_empty() || !valid([self.scale]) || self.scale <= 0. {
            return Err(Problem::InvalidBody);
        }
        for (i, part) in self.parts.iter().enumerate() {
            if !part.valid()
                || self.parts[..i].iter().any(|p| p.id == part.id)
                || !valid(part.min.map(|n| n * self.scale))
                || !valid(part.max.map(|n| n * self.scale))
            {
                return Err(Problem::InvalidBody);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct Span {
    pub key: SampleKey,
    pub leg: usize,
    pub range: [f64; 2],
    pub curve: Curve,
    pub axes: Axes,
    pub turn: f64,
}

impl Span {
    fn fraction(self, t: f64) -> f64 {
        if t == 1. {
            self.range[1]
        } else {
            self.range[0] + t * (self.range[1] - self.range[0])
        }
    }

    fn fault(self, t: f64, problem: Problem) -> Fault {
        Fault::new(self.key, self.curve.at(t).xz, problem).on_leg(self.leg, self.fraction(t))
    }
}

#[derive(Debug, Default)]
pub(super) struct Work {
    horizontal: Vec<Scalar>,
    vertical: Vec<Scalar>,
    cuts: Vec<f64>,
    boxes: Vec<Part>,
    overlaps: Vec<[f64; 2]>,
}

impl Work {
    pub fn bytes(&self) -> usize {
        (self.horizontal.capacity() + self.vertical.capacity()) * std::mem::size_of::<Scalar>()
            + self.cuts.capacity() * std::mem::size_of::<f64>()
            + self.boxes.capacity() * std::mem::size_of::<Part>()
            + self.overlaps.capacity() * std::mem::size_of::<[f64; 2]>()
    }

    fn occupied(&mut self, span: Span) -> f64 {
        self.overlaps.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        let mut through = 0_f64;
        let mut total = 0.;
        for &[a, b] in &self.overlaps {
            if b > through {
                total += b - a.max(through);
                through = b;
            }
        }
        total * (span.range[1] - span.range[0])
    }
}

fn best(a: &mut Option<Clearance>, b: Clearance) {
    if a.is_none_or(|x| {
        (b.gap_m, b.leg, b.fraction, b.solid, b.part)
            < (x.gap_m, x.leg, x.fraction, x.solid, x.part)
    }) {
        *a = Some(b);
    }
}

/// A turn at a waypoint has no translation or assigned time. The box
/// enclosing the whole turn can cover corners the nose never reaches.
/// Refine only a conflicting turn, testing the actual middle orientation
/// first. Below the angular resolution of a unit f32 heading keep the
/// conservative answer. Never mint an extra motion step.
pub(super) fn at_turn(
    span: Span,
    body: &Body<'_>,
    scene: &impl Space,
    work: &mut Work,
    report: &mut Report,
) -> Result<(), Fault> {
    let before = report.closest;
    match check(span, body, scene, work, report) {
        Err(Fault {
            problem: Problem::Blocked { .. },
            ..
        }) if span.turn.abs() > f64::from(f32::EPSILON) => {}
        result => return result,
    }
    report.closest = before;
    let turn = span.turn * 0.5;
    let (sin, cos) = turn.sin_cos();
    let [x, z] = span.axes.z;
    let axes =
        Axes::new([z * sin - x * cos, -x * sin - z * cos]).map_err(|why| span.fault(0., why))?;
    check(
        Span {
            axes,
            turn: 0.,
            ..span
        },
        body,
        scene,
        work,
        report,
    )?;
    at_turn(Span { turn, ..span }, body, scene, work, report)?;
    at_turn(Span { axes, turn, ..span }, body, scene, work, report)
}

pub(super) fn check(
    span: Span,
    body: &Body<'_>,
    scene: &impl Space,
    work: &mut Work,
    report: &mut Report,
) -> Result<(), Fault> {
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    work.boxes.clear();
    work.overlaps.clear();
    for &part in body.parts {
        let mut p = if span.turn == 0. {
            part
        } else {
            part.yaw_envelope(span.turn)
                .map_err(|why| span.fault(0., why))?
        };
        p.min = p.min.map(|x| x * body.scale);
        p.max = p.max.map(|x| x * body.scale);
        for x in [p.min[0], p.max[0]] {
            for z in [p.min[2], p.max[2]] {
                let q = add([span.axes.x[0] * x, span.axes.x[1] * x], span.axes.z, z);
                for root in span.curve.controls {
                    for i in 0..2 {
                        lo[i] = lo[i].min(root.xz[i] + q[i]);
                        hi[i] = hi[i].max(root.xz[i] + q[i]);
                    }
                }
            }
        }
        work.boxes.push(p);
    }
    if !valid(lo) || !valid(hi) {
        return Err(span.fault(0., Problem::InvalidBody));
    }
    report.stats.solid_queries += 1;
    let mut error = None;
    let mut first: Option<(f64, u32, u32)> = None;
    let mut worst = None;
    let coverage = scene.visit_solids(Bounds { lo, hi }, &mut |solid| {
        report.stats.solids += 1;
        if error.is_some() {
            return;
        }
        if let Err(why) = solid.validate() {
            error = Some(why);
            return;
        }
        for i in 0..work.boxes.len() {
            let part = work.boxes[i];
            report.stats.part_pairs += 1;
            match work.measure(span, &solid, part) {
                Err(why) => {
                    error = Some(why);
                    return;
                }
                Ok(None) => (),
                Ok(Some((entry, near))) => {
                    best(&mut worst, near);
                    if let Some(t) = entry {
                        let found = (t, solid.id, part.id);
                        if first.is_none_or(|old| found < old) {
                            first = Some(found);
                        }
                    }
                }
            }
        }
    });
    if let Some(why) = error {
        return Err(span.fault(0., why));
    }
    if coverage != Coverage::Complete {
        return Err(span.fault(0., Problem::UnknownVolume));
    }
    if let Some(near) = worst {
        best(&mut report.closest, near);
        if let Some((t, solid, part)) = first {
            return Err(span.fault(
                t,
                Problem::Blocked {
                    solid,
                    part,
                    worst: near,
                    occupied: work.occupied(span),
                },
            ));
        }
    }
    Ok(())
}
