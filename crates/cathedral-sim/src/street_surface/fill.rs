//! Fill patches with nearly equilateral triangles, for ground at city scale.
//!
//! Each named boundary is divided once, before any patch is filled. Rows of a
//! fixed world raster supply the interior points. Both sides of a seam
//! therefore hold the same corners by construction, in any order of the records.
use super::build::{Bounds, Edges, Plan, SPARE};
use super::cdt::{FRAME, Fault, Net};
use super::geometry::*;
use super::{Crew, ErrorKind, Margin, Pad, Profile, SupportId, SurfaceError, Xz};
use std::collections::{BTreeMap, BTreeSet};

/// A corner this close to a line belongs to it: just over one f32 step at 512 m.
pub(super) const NEAR: f64 = 4e-5;
/// Row distance and least clearance to a fixed line, in units of the spacing.
/// Even rows are nested when the spacing is halved.
const ROW: f64 = 0.875;
const KEEP: f64 = 0.45;
/// Halve a pad's blend at least once, but do not go below this spacing.
const FINEST: f64 = 0.25;
/// Finer ground on either side of the foot of a margin. The rise forms a cone
/// around each end of a foot, and a triangle at its tip is up to 1.4 times as
/// steep as the cone. This keeps such triangles smaller than a body.
const FOOT_M: f64 = 1.0;
/// The same around the end of a foot, where the slope turns on one point.
const END_M: f64 = 0.5;
const CELL: f64 = 8.0;
const MAX_POINTS: usize = 4_000_000;

type Line = [Xz; 2];

/// The corners along each segment of a named boundary, from its first to its last.
pub(super) type Runs = BTreeMap<(u32, usize), Vec<Xz>>;

/// One patch in triangles, and the runs of its own boundaries.
pub(super) struct Draft {
    /// No two of them have the same key.
    pub corners: Vec<Xz>,
    /// By their places among the corners.
    pub faces: Vec<[u32; 3]>,
    pub runs: Runs,
}

fn cell(p: Xz) -> [i32; 2] {
    p.map(|v| (v / CELL).floor() as i32)
}

fn away(p: Xz, ring: &[Xz]) -> f64 {
    if contains(p, ring) {
        return 0.0;
    }
    sides(ring)
        .map(|(a, b)| project(p, a, b).1)
        .fold(f64::INFINITY, f64::min)
}

/// A pad or a foot, which asks for `fine` spacing out to `blend`.
struct Fine<'a> {
    xz: &'a [Xz],
    blend: f64,
    fine: f64,
    /// Everything it can refine lies within these.
    reach: Bounds,
}

/// Wanted length of an edge on one support: finer within and around a pad.
struct Size<'a> {
    list: Vec<Fine<'a>>,
    cells: BTreeMap<[i32; 2], Vec<usize>>,
}

impl<'a> Size<'a> {
    /// From outlines, the width of their blends and the spacing within.
    fn new(widest: f64, outlines: impl IntoIterator<Item = (&'a [Xz], f64, f64)>) -> Self {
        let mut size = Self {
            list: Vec::new(),
            cells: BTreeMap::new(),
        };
        for (xz, blend, fine) in outlines {
            let fine = fine.max(FINEST);
            if blend == 0.0 || fine >= widest {
                continue;
            }
            let far = blend + 2.0 * (widest - fine);
            let Bounds { min, max } = Bounds::of(xz);
            let reach = Bounds {
                min: min.map(|v| v - far),
                max: max.map(|v| v + far),
            };
            let [x0, z0] = cell(reach.min);
            let [x1, z1] = cell(reach.max);
            for x in x0..=x1 {
                for z in z0..=z1 {
                    let list = size.cells.entry([x, z]).or_default();
                    list.push(size.list.len());
                }
            }
            size.list.push(Fine {
                xz,
                blend,
                fine,
                reach,
            });
        }
        size
    }

    /// The finest spacing that anything asks for within these bounds.
    fn finest(&self, bounds: &Bounds) -> f64 {
        self.list
            .iter()
            .filter(|part| part.reach.meets(bounds, 0.0))
            .map(|part| part.fine)
            .fold(f64::INFINITY, f64::min)
    }

    fn at(&self, p: Xz, step: f64) -> f64 {
        let near = self.cells.get(&cell(p)).map(Vec::as_slice);
        near.unwrap_or_default().iter().fold(step, |size, &i| {
            let part = &self.list[i];
            // So far out it asks for nothing finer than the widest spacing.
            if part.reach.misses(p, SPARE) {
                return size;
            }
            size.min(part.fine + 0.5 * (away(p, part.xz) - part.blend).max(0.0))
        })
    }

    /// Append equal pieces of a-b, without a. None if there are too many.
    fn cut(&self, a: Xz, b: Xz, step: f64, out: &mut Vec<Xz>) -> Option<()> {
        let run = length(sub(b, a));
        let mid = lerp(a, b, 0.5);
        let [u, v, w] = [a, mid, b].map(|p| self.at(p, step));
        if u == v && v == w {
            let n = (run / u).ceil().max(1.0);
            if n > MAX_POINTS.saturating_sub(out.len()) as f64 {
                return None;
            }
            out.extend((1..=n as usize).map(|i| lerp(a, b, i as f64 / n)));
        } else if run <= u.min(v).min(w) {
            out.push(b);
        } else {
            self.cut(a, mid, step, out)?;
            self.cut(mid, b, step, out)?;
        }
        Some(())
    }
}

/// The sides of the pads, which the triangles must follow.
fn guides(plan: &Plan<'_>) -> Vec<Line> {
    let sides = plan.pads.iter().flat_map(|(_, pad)| sides(pad.xz));
    sides.map(|(a, b)| [a, b]).collect()
}

/// Where the lines a-b and c-d cross properly, measured along a-b.
fn meeting([a, b]: Line, [c, d]: Line) -> Option<Xz> {
    proper_cross(a, b, c, d).then(|| {
        let (u, v) = (orient(c, d, a), orient(c, d, b));
        lerp(a, b, u / (u - v))
    })
}

/// Divide one segment of a named boundary, for all its owners at once.
fn stations([a, b]: Line, size: &Size<'_>, step: f64, lines: &[Line]) -> Option<Vec<Xz>> {
    let mut fixed = BTreeMap::new();
    let mut beside = Vec::new();
    for &[c, d] in lines {
        for q in [c, d] {
            let (t, off) = project(q, a, b);
            if off <= NEAR {
                let t = fraction(q, a, b);
                if t > 0.0 && t < 1.0 {
                    fixed.insert(Key::of(q), (t, q));
                }
            } else if t > 0.0 && t < 1.0 {
                let foot = lerp(a, b, t);
                if off < KEEP * size.at(foot, step) {
                    beside.push((t, foot));
                }
            }
        }
        // A corner on the other line is that corner, not a crossing beside it.
        let corner = [c, d].iter().any(|&q| project(q, a, b).1 <= NEAR)
            || [a, b].iter().any(|&q| project(q, c, d).1 <= NEAR);
        if !corner && let Some(q) = meeting([a, b], [c, d]) {
            fixed.entry(Key::of(q)).or_insert((fraction(q, a, b), q));
        }
    }
    fixed.remove(&Key::of(a));
    fixed.remove(&Key::of(b));
    // A corner just beside the line needs a station opposite. Without it a
    // long, thin triangle passes the corner and bridges the edges of the pad.
    beside.sort_by(|p: &(f64, Xz), q| p.0.total_cmp(&q.0));
    for (t, foot) in beside {
        let clear = KEEP * size.at(foot, step);
        let known = fixed.values().map(|&(_, q): &(f64, Xz)| q);
        if known.chain([a, b]).all(|q| length(sub(q, foot)) >= clear) {
            fixed.insert(Key::of(foot), (t, foot));
        }
    }
    let mut stops: Vec<_> = fixed.into_values().collect();
    stops.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut run = vec![a];
    let mut from = a;
    for q in stops.into_iter().map(|(_, q)| q).chain([b]) {
        size.cut(from, q, step, &mut run)?;
        from = q;
    }
    Some(run)
}

struct Fill<'a, 'b> {
    plan: &'b Plan<'a>,
    size: &'b Size<'a>,
    /// Fixed edges, those of the border first.
    lines: Vec<Line>,
    border: usize,
    raw: BTreeMap<Key, Xz>,
}

impl Fill<'_, '_> {
    fn lost(&self, p: Xz) -> SurfaceError {
        self.plan.error(ErrorKind::PrecisionLoss).at(p)
    }

    fn full(&self) -> SurfaceError {
        self.plan.error(ErrorKind::Capacity)
    }

    fn keep(&mut self, run: &[Xz]) {
        for &p in run {
            self.raw.entry(Key::of(p)).or_insert(p);
        }
        self.lines.extend(run.windows(2).map(|w| [w[0], w[1]]));
    }

    /// Add the parts of a guide inside this patch, divided at every contact.
    fn follow(&mut self, guides: &[Line], i: usize) -> Result<()> {
        let [c, d] = guides[i];
        let mut fixed = BTreeMap::new();
        let mut stop = |q: Xz| {
            fixed.entry(Key::of(q)).or_insert((fraction(q, c, d), q));
        };
        stop(c);
        stop(d);
        for &q in self.lines[..self.border].iter().flatten() {
            if project(q, c, d).1 <= NEAR {
                stop(q);
            }
        }
        for (j, &other) in guides.iter().enumerate() {
            if i == j {
                continue;
            }
            for q in other {
                if project(q, c, d).1 <= NEAR {
                    stop(q);
                }
            }
            // The same division whichever of the two guides is followed.
            if let Some(q) = meeting(guides[i.min(j)], guides[i.max(j)]) {
                stop(q);
            }
        }
        let mut stops: Vec<_> = fixed.into_values().collect();
        stops.retain(|&(t, _)| (0.0..=1.0).contains(&t));
        stops.sort_by(|p, q| p.0.total_cmp(&q.0));
        for w in stops.windows(2) {
            let (a, b) = (w[0].1, w[1].1);
            let mid = lerp(a, b, 0.5);
            let on_border = self.lines[..self.border]
                .iter()
                .any(|&[u, v]| project(mid, u, v).1 <= NEAR);
            if on_border || !self.plan.interior(mid) {
                continue;
            }
            // Two pads can share a side in opposite directions.
            let (a, b) = if Key::of(a) < Key::of(b) {
                (a, b)
            } else {
                (b, a)
            };
            let mut run = vec![a];
            self.size
                .cut(a, b, self.plan.patch.spacing_m, &mut run)
                .ok_or(self.full())?;
            self.keep(&run);
        }
        Ok(())
    }

    /// Interior points of one raster, clear of all fixed lines.
    fn raster(&mut self, s: f64, coarsest: bool) -> Result<()> {
        let (dz, clear) = (s * ROW, s * KEEP);
        let Bounds { min, max } = self.plan.bounds;
        let (i0, i1) = ((min[0] / s).floor() - 1.0, (max[0] / s).ceil() + 1.0);
        let (j0, j1) = ((min[1] / dz).floor(), (max[1] / dz).ceil());
        let columns = i1 - i0 + 1.0;
        if columns * (j1 - j0 + 1.0) > MAX_POINTS as f64 {
            return Err(self.full());
        }
        let shift = |j: f64| {
            if j.rem_euclid(2.0) == 1.0 {
                s * 0.5
            } else {
                0.0
            }
        };
        let steps = |lo: f64, hi: f64| {
            let n = if hi < lo { 0 } else { (hi - lo) as usize + 1 };
            (0..n).map(move |k| lo + k as f64)
        };
        let place = |i: f64, j: f64| ((j - j0) * columns + i - i0) as usize;
        let mut blocked = vec![false; (columns * (j1 - j0 + 1.0)) as usize];
        for &[a, b] in &self.lines {
            let lo = |k: usize| a[k].min(b[k]) - clear;
            let hi = |k: usize| a[k].max(b[k]) + clear;
            for j in steps((lo(1) / dz).floor().max(j0), (hi(1) / dz).ceil().min(j1)) {
                let from = ((lo(0) - shift(j)) / s).floor().max(i0);
                let to = ((hi(0) - shift(j)) / s).ceil().min(i1);
                for i in steps(from, to) {
                    let p = [i * s + shift(j), j * dz];
                    if project(p, a, b).1 < clear {
                        blocked[place(i, j)] = true;
                    }
                }
            }
        }
        for j in steps(j0, j1) {
            let z = j * dz;
            let mut cuts = Vec::new();
            for (a, b) in self.plan.rings.iter().flat_map(|ring| sides(ring)) {
                if (a[1] > z) != (b[1] > z) {
                    cuts.push(a[0] + (b[0] - a[0]) * ((z - a[1]) / (b[1] - a[1])));
                }
            }
            cuts.sort_by(f64::total_cmp);
            for pair in cuts.chunks_exact(2) {
                let from = ((pair[0] - shift(j)) / s).ceil().max(i0);
                let to = ((pair[1] - shift(j)) / s).floor().min(i1);
                for i in steps(from, to) {
                    let p = [i * s + shift(j), z];
                    let wanted = self.size.at(p, self.plan.patch.spacing_m);
                    if !blocked[place(i, j)] && (coarsest || 2.0 * s > wanted * 1.0001) {
                        self.raw.entry(Key::of(p)).or_insert(p);
                    }
                }
            }
        }
        Ok(())
    }

    /// The corners and the triangles between them.
    fn triangles(self) -> Result<(Vec<Xz>, Vec<[u32; 3]>)> {
        // Neighbours in a band follow each other, so each walk stays short.
        let band = |p: Xz| (p[1] / (4.0 * self.plan.patch.spacing_m)).floor();
        let mut order: Vec<_> = self.raw.iter().map(|(&k, &p)| (k.xz(), p)).collect();
        order.sort_by(|(p, _), (q, _)| {
            let along = p[0].total_cmp(&q[0]);
            band(*p)
                .total_cmp(&band(*q))
                .then(if band(*p).rem_euclid(2.0) == 0.0 {
                    along
                } else {
                    along.reverse()
                })
                .then(p[1].total_cmp(&q[1]))
        });
        let wrong = |fault: Fault| match fault {
            Fault::Crossing(p) | Fault::Lost(p) => self.lost(p),
        };
        let Bounds { min, max } = self.plan.bounds;
        let mut net = Net::new(min, max);
        let mut corners = BTreeMap::new();
        let mut raw = Vec::with_capacity(order.len());
        for (p, q) in order {
            let id = net.insert(p).map_err(wrong)?;
            if (id - FRAME) as usize != raw.len() {
                return Err(self.lost(q));
            }
            corners.insert(Key::of(q), id);
            raw.push(q);
        }
        let mut border = BTreeSet::new();
        for (i, &[a, b]) in self.lines.iter().enumerate() {
            let (u, v) = (corners[&Key::of(a)], corners[&Key::of(b)]);
            let path = net.constrain(u, v).map_err(wrong)?;
            if i < self.border {
                // Another corner on the line would lack its partner next door.
                if path.len() != 2 {
                    return Err(self.lost(a));
                }
                border.extend([[u, v], [v, u]]);
            }
        }
        let mut inside = vec![None; net.faces.len()];
        let mut open = vec![net.outside()];
        inside[net.outside() as usize] = Some(false);
        while let Some(t) = open.pop() {
            let t = t as usize;
            for k in 0..3 {
                let m = net.mates[t][k] as usize;
                if m >= inside.len() || inside[m].is_some() {
                    continue;
                }
                let edge = [net.faces[t][k], net.faces[t][(k + 1) % 3]];
                inside[m] = inside[t].map(|v| v != border.contains(&edge));
                open.push(m as u32);
            }
        }
        let faces = net.faces.iter().zip(inside);
        let faces = faces.filter(|&(_, v)| v == Some(true));
        let faces = faces.map(|(face, _)| face.map(|i| i - FRAME)).collect();
        Ok((raw, faces))
    }
}

/// What refines the ground of one support.
#[derive(Default)]
struct Found<'a> {
    widest: f64,
    pads: BTreeMap<u32, Pad<'a>>,
    margins: Vec<&'a Margin>,
}

pub(super) fn generate(
    plans: &[Plan<'_>],
    edges: &Edges<'_>,
    crew: &impl Crew,
) -> Result<Vec<Draft>> {
    let mut found: BTreeMap<SupportId, Found<'_>> = BTreeMap::new();
    for plan in plans {
        let found = found.entry(plan.patch.support).or_default();
        found.widest = found.widest.max(plan.patch.spacing_m);
        found
            .pads
            .extend(plan.pads.iter().map(|&(_, pad)| (pad.id, pad)));
        if let Profile::Raised { margin } | Profile::Climb { margin, .. } = plan.patch.profile
            && !found.margins.iter().any(|&m| std::ptr::eq(m, margin))
        {
            found.margins.push(margin);
        }
    }
    // A gentle blend is meant to be longer, and needs its triangles as small.
    let gentle = plans.iter().any(|plan| plan.gentle);
    let share = if gentle { 1.0 / 3.0 } else { 0.5 };
    let sizes: BTreeMap<_, _> = found
        .into_iter()
        .map(|(support, found)| {
            let pads = found.pads.into_values();
            let pads = pads.map(|pad| (pad.xz, pad.blend_m, pad.blend_m * share));
            let feet = found.margins.iter().flat_map(|margin| margin.feet());
            let feet = feet.map(|foot| (&foot[..], FOOT_M, FOOT_M * 0.5));
            let ends = found.margins.iter().flat_map(|margin| margin.ends());
            let ends = ends.map(|end| (std::slice::from_ref(end), END_M, END_M * 0.5));
            let all = pads.chain(feet).chain(ends);
            (support, Size::new(found.widest, all))
        })
        .collect();
    let guides: Vec<_> = plans.iter().map(guides).collect();
    let mut owners: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, plan) in plans.iter().enumerate() {
        for r in plan.references() {
            owners.entry(r.id).or_default().push(i);
        }
    }
    let mut runs = Runs::new();
    for (&id, list) in &owners {
        let plan = &plans[list[0]];
        let step = list
            .iter()
            .map(|&i| plans[i].patch.spacing_m)
            .fold(f64::INFINITY, f64::min);
        for (k, w) in edges[&id].xz.windows(2).enumerate() {
            let bounds = Bounds::of(w);
            let near: Vec<_> = list
                .iter()
                .flat_map(|&i| &guides[i])
                .filter(|line| bounds.meets(&Bounds::of(&line[..]), KEEP * step))
                .copied()
                .collect();
            let run = stations([w[0], w[1]], &sizes[&plan.patch.support], step, &near)
                .ok_or(plan.error(ErrorKind::Capacity).on(id).at(w[0]))?;
            runs.insert((id, k), run);
        }
    }
    let draft = |i: usize| -> Result<Draft> {
        let (plan, guides) = (&plans[i], &guides[i]);
        let size = &sizes[&plan.patch.support];
        let mut fill = Fill {
            plan,
            size,
            lines: Vec::new(),
            border: 0,
            raw: BTreeMap::new(),
        };
        let mut own = Runs::new();
        for r in plan.references() {
            for k in 0..edges[&r.id].xz.len() - 1 {
                let run = &runs[&(r.id, k)];
                fill.keep(run);
                own.insert((r.id, k), run.clone());
            }
        }
        fill.border = fill.lines.len();
        for i in 0..guides.len() {
            fill.follow(guides, i)?;
        }
        let mut s = plan.patch.spacing_m;
        let finest = size.finest(&plan.bounds);
        fill.raster(s, true)?;
        while s > finest * 1.0001 {
            s *= 0.5;
            fill.raster(s, false)?;
        }
        let (corners, faces) = fill.triangles()?;
        if faces.is_empty() {
            return Err(plan.error(ErrorKind::PrecisionLoss));
        }
        Ok(Draft {
            corners,
            faces,
            runs: own,
        })
    };
    crew.each(plans.len(), draft).into_iter().collect()
}
