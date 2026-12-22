//! Split a polygon into slabs along its longer axis. Every boundary, crown
//! and locked pad supplies constraints. A full column belongs to both
//! adjacent slabs, even at a concavity or the tip of a hole.
use super::build::{Edges, Plan};
use super::geometry::*;
use super::{ErrorKind, Profile, Xz};
use std::collections::BTreeMap;

pub(super) type Runs = BTreeMap<(u32, usize), Vec<Xz>>;

pub(super) struct Draft {
    pub faces: Vec<[Xz; 3]>,
    pub runs: Runs,
    pub columns: usize,
}

#[derive(Clone, Copy)]
struct Line {
    a: Xz,
    b: Xz,
    border: bool,
}

impl Line {
    fn new(a: Xz, b: Xz, border: bool) -> Self {
        if a[0] <= b[0] {
            Self { a, b, border }
        } else {
            Self { a: b, b: a, border }
        }
    }
    fn at(self, x: f64) -> f64 {
        mix(
            self.a[1],
            self.b[1],
            (x - self.a[0]) / (self.b[0] - self.a[0]),
        )
    }
}

// These limits guard allocating from an invalid spacing, before the host
// has a chance to inspect counts. They are per patch, not a city-wide grid.
const MAX_POINTS: usize = 4_000_000;
const COINCIDENT: f64 = 1e-10;

fn sorted(values: &mut Vec<f64>) {
    values.sort_by(f64::total_cmp);
    values.dedup_by(|a, b| (*a - *b).abs() <= COINCIDENT);
}

fn divide(knots: &mut Vec<f64>, step: f64, plan: &Plan<'_>, limit: usize) -> Result<Vec<f64>> {
    sorted(knots);
    let mut out = Vec::new();
    for pair in knots.windows(2) {
        let n = ((pair[1] - pair[0]) / step).ceil().max(1.0);
        if n > limit.saturating_sub(out.len()) as f64 {
            return Err(plan.error(ErrorKind::Capacity).at([pair[0], pair[1]]));
        }
        for i in 0..n as usize {
            out.push(mix(pair[0], pair[1], i as f64 / n));
        }
    }
    if let Some(&v) = knots.last() {
        out.push(v);
    }
    Ok(out)
}

fn near(a: &[f64], t: f64) -> Option<usize> {
    let i = a.partition_point(|&v| v < t - COINCIDENT);
    a.get(i)
        .filter(|&&v| (v - t).abs() <= COINCIDENT)
        .map(|_| i)
}

struct Column {
    x: f64,
    z: Vec<f64>,
}

impl Column {
    fn between(&self, a: f64, b: f64, plan: &Plan<'_>) -> Result<&[f64]> {
        let error = || plan.error(ErrorKind::PrecisionLoss).at([self.x, a]);
        let i = near(&self.z, a).ok_or_else(error)?;
        let j = near(&self.z, b).ok_or_else(error)?;
        if i > j {
            return Err(error());
        }
        Ok(&self.z[i..=j])
    }

    // Near a nearly vertical pad side the columns can be centimetres
    // apart. An unmatched cut half a metre up the next column then
    // makes an obtuse triangle and amplifies tiny height differences.
    // Merge projected ordinates in order, preserving every existing cut.
    fn match_cuts(
        &mut self,
        other: &Self,
        plan: &Plan<'_>,
        axis: usize,
        points: &mut usize,
    ) -> Result<()> {
        let dx = (self.x - other.x).abs();
        let reach = 0.5 * plan.patch.spacing_m;
        if dx >= reach || self.z.len() < 2 {
            return Ok(());
        }
        let mut merged = Vec::new();
        let (mut next, mut copied) = (0, 0);
        for &v in &other.z {
            while next < self.z.len() && self.z[next] <= v {
                next += 1;
            }
            if next == self.z.len() {
                break;
            }
            if next == 0 {
                continue;
            }
            let lo = self.z[next - 1].max(merged.last().copied().unwrap_or(f64::NEG_INFINITY));
            let hi = self.z[next];
            if (v - lo).min(hi - v) <= dx.max(COINCIDENT)
                || rounded(lo) >= rounded(v)
                || rounded(v) >= rounded(hi)
            {
                continue;
            }
            let p = if axis == 0 { [self.x, v] } else { [v, self.x] };
            if !plan
                .approaches
                .iter()
                .any(|landing| landing.match_cut(p, reach))
            {
                continue;
            }
            if *points >= MAX_POINTS {
                return Err(plan.error(ErrorKind::Capacity).at(p));
            }
            *points += 1;
            merged.extend_from_slice(&self.z[copied..next]);
            merged.push(v);
            copied = next;
        }
        if !merged.is_empty() {
            merged.extend_from_slice(&self.z[copied..]);
            self.z = merged;
        }
        Ok(())
    }
}

/// A tie takes the diagonal from the low left corner to the high right one.
fn fill(faces: &mut Vec<[Xz; 3]>, x: f64, left: &[f64], y: f64, right: &[f64], axis: usize) {
    let point = |u, v| if axis == 0 { [u, v] } else { [v, u] };
    let (mut i, mut j) = (0, 0);
    while i + 1 < left.len() || j + 1 < right.len() {
        let a = point(x, left[i]);
        let b = point(y, right[j]);
        let next = if j + 1 == right.len()
            || i + 1 < left.len() && (left[i + 1] - right[j]).abs() < (right[j + 1] - left[i]).abs()
        {
            i += 1;
            point(x, left[i])
        } else {
            j += 1;
            point(y, right[j])
        };
        faces.push([a, b, next]);
    }
}

pub(super) fn generate(plan: &Plan<'_>, edges: &Edges<'_>) -> Result<Draft> {
    let span = sub(plan.bounds.max, plan.bounds.min);
    let axis = usize::from(span[1] > span[0]);
    let rotate = |p: Xz| [p[axis], p[1 - axis]];
    let [x0, z0] = rotate(plan.bounds.min);
    let [x1, z1] = rotate(plan.bounds.max);
    let step = plan.patch.spacing_m;
    let mut lines = Vec::new();
    for ring in &plan.rings {
        for (a, b) in sides(ring) {
            lines.push(Line::new(rotate(a), rotate(b), true));
        }
    }
    if let Profile::Street { centre } = plan.patch.profile {
        for pair in centre.windows(2) {
            lines.push(Line::new(rotate(pair[0].xz), rotate(pair[1].xz), false));
        }
    }
    for pad in &plan.pads {
        for (a, b) in sides(pad.xz) {
            lines.push(Line::new(rotate(a), rotate(b), false));
        }
    }
    // A guide can continue into a neighbour, or cross a hole. Clip by
    // parity during filling, and add every genuine intersection beforehand.
    lines.retain(|l| {
        l.a[0] <= x1 && l.b[0] >= x0 && l.a[1].min(l.b[1]) <= z1 && l.a[1].max(l.b[1]) >= z0
    });
    let mut knots = vec![x0, x1];
    for (i, &l) in lines.iter().enumerate() {
        let a = l.a[0].max(x0);
        let b = l.b[0].min(x1);
        knots.extend([a, b]);
        if a < b {
            let rise = (l.at(a).clamp(z0, z1) - l.at(b).clamp(z0, z1)).abs();
            let pieces = (rise / step).ceil() as usize;
            if pieces > MAX_POINTS || knots.len() > MAX_POINTS - pieces {
                return Err(plan.error(ErrorKind::Capacity));
            }
            for j in 1..pieces {
                knots.push(mix(a, b, j as f64 / pieces as f64));
            }
        }
        if l.border {
            continue;
        }
        for r in &lines[..i] {
            if proper_cross(l.a, l.b, r.a, r.b) {
                let v = sub(l.b, l.a);
                let u = sub(r.b, r.a);
                let t = cross(sub(r.a, l.a), u) / cross(v, u);
                let x = mix(l.a[0], l.b[0], t);
                if (x0..=x1).contains(&x) {
                    knots.push(x);
                }
            }
        }
    }
    let xs = divide(&mut knots, step, plan, MAX_POINTS)?;
    let mut cols = Vec::with_capacity(xs.len());
    let mut points = 0;
    for &x in &xs {
        let mut cuts = Vec::new();
        for l in &lines {
            if x < l.a[0] - COINCIDENT || x > l.b[0] + COINCIDENT {
                continue;
            }
            if l.a[0] == l.b[0] {
                cuts.extend([l.a[1], l.b[1]]);
            } else {
                cuts.push(l.at(x.clamp(l.a[0], l.b[0])));
            }
        }
        cuts.retain(|z| *z >= z0 - COINCIDENT && *z <= z1 + COINCIDENT);
        let z = divide(&mut cuts, step, plan, MAX_POINTS - points)?;
        points += z.len();
        if points > MAX_POINTS {
            return Err(plan.error(ErrorKind::Capacity));
        }
        cols.push(Column { x, z });
    }
    // These are two bounded passes, before the union of boundary cuts.
    // An inserted point can therefore never leave a T-junction.
    if !plan.approaches.is_empty() {
        for i in 1..cols.len() {
            let (left, right) = cols.split_at_mut(i);
            right[0].match_cuts(&left[i - 1], plan, axis, &mut points)?;
        }
        for i in (1..cols.len()).rev() {
            let (left, right) = cols.split_at_mut(i);
            left[i - 1].match_cuts(&right[0], plan, axis, &mut points)?;
        }
    }
    let mut faces = Vec::new();
    let mut active = Vec::new();
    for pair in cols.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let mid = mix(a.x, b.x, 0.5);
        active.clear();
        for &l in &lines {
            if l.a[0] < mid && l.b[0] > mid {
                active.push((l.at(mid), l));
            }
        }
        active.sort_by(|l, r| l.0.total_cmp(&r.0));
        let mut inside = false;
        for (i, &(_, line)) in active.iter().enumerate() {
            if inside {
                let low = active[i - 1].1;
                let av = a.between(low.at(a.x), line.at(a.x), plan)?;
                let bv = b.between(low.at(b.x), line.at(b.x), plan)?;
                fill(&mut faces, a.x, av, b.x, bv, axis);
            }
            if line.border {
                inside = !inside;
            }
        }
        if inside {
            return Err(plan.error(ErrorKind::InvalidRing));
        }
    }
    if faces.is_empty() {
        return Err(plan.error(ErrorKind::PrecisionLoss));
    }

    // Record precisely those subdivisions that this patch put on each
    // named boundary. The neighbour can use a different axis and spacing.
    let mut runs = Runs::new();
    for reference in plan.references() {
        for (k, seg) in edges[&reference.id].xz.windows(2).enumerate() {
            let (a, b) = (rotate(seg[0]), rotate(seg[1]));
            let line = Line::new(a, b, true);
            let error = || {
                plan.error(ErrorKind::PrecisionLoss)
                    .on(reference.id)
                    .at(seg[0])
            };
            let i = near(&xs, line.a[0]).ok_or_else(error)?;
            let j = near(&xs, line.b[0]).ok_or_else(error)?;
            let mut run = Vec::new();
            if a[0] == b[0] {
                let c = &cols[i];
                for &z in c.between(a[1].min(b[1]), a[1].max(b[1]), plan)? {
                    run.push(rotate([c.x, z]));
                }
                if a[1] > b[1] {
                    run.reverse();
                }
            } else {
                for c in &cols[i..=j] {
                    let k = near(&c.z, line.at(c.x)).ok_or_else(error)?;
                    run.push(rotate([c.x, c.z[k]]));
                }
                if a[0] > b[0] {
                    run.reverse();
                }
            }
            if run.len() < 2 {
                return Err(error());
            }
            runs.insert((reference.id, k), run);
        }
    }
    Ok(Draft {
        faces,
        runs,
        columns: cols.len(),
    })
}
