use super::super::{Plane, Stats, WorldPoint};
use super::*;

#[derive(Clone, Copy, Debug)]
struct Face {
    enter: f64,
    exit: f64,
    id: u32,
    plane: Plane,
}

#[derive(Default, Debug)]
pub(crate) struct Cuts {
    faces: Vec<Face>,
    fractions: Vec<f64>,
}

// Clip the original leg against the three upward-wound half planes. Use
// the same endpoint order on both sides of each shared edge to compute
// exactly the same fraction there.
fn clip(m: Motion, mut lo: f64, mut hi: f64, vertices: [Xz; 3]) -> Option<(f64, f64)> {
    for i in 0..3 {
        let (p, q) = (vertices[i], vertices[(i + 1) % 3]);
        let (a, b, sign) = if p < q { (p, q, 1.) } else { (q, p, -1.) };
        let edge = sub(b, a);
        let x = sign * cross(edge, sub(m.from, a));
        let y = sign * cross(edge, sub(m.to, a));
        if x > 0. && y > 0. {
            return None;
        }
        if x > 0. {
            lo = lo.max(x / (x - y));
        } else if y > 0. {
            hi = hi.min(x / (x - y));
        }
        if lo >= hi {
            return None;
        }
    }
    Some((lo, hi))
}

impl Cuts {
    pub fn bytes(&self) -> usize {
        self.faces.capacity() * std::mem::size_of::<Face>()
            + self.fractions.capacity() * std::mem::size_of::<f64>()
    }

    fn collect<S: Copy + Eq>(
        &mut self,
        surface: &impl Surface<S>,
        support: S,
        m: Motion,
        range: [f64; 2],
        stats: &mut Stats,
    ) -> Result<(), Fault> {
        self.faces.clear();
        self.fractions.clear();
        self.fractions.extend(range);
        let [lo, hi] = range;
        let (a, b) = (m.xz(lo), m.xz(hi));
        let mut error = None;
        stats.bounds_queries += 1;
        surface.visit_bounds(
            support,
            [a[0].min(b[0]), a[1].min(b[1])],
            [a[0].max(b[0]), a[1].max(b[1])],
            &mut |tri| {
                stats.faces += 1;
                if error.is_some() {
                    return;
                }
                if tri.support != support {
                    error = Some(Problem::WrongSupport);
                    return;
                }
                let plane = match tri.plane() {
                    Ok(p) => p,
                    Err(p) => {
                        error = Some(p);
                        return;
                    }
                };
                if let Some((enter, exit)) = clip(m, lo, hi, tri.footprint()) {
                    self.faces.push(Face {
                        enter,
                        exit,
                        id: tri.id,
                        plane,
                    });
                    self.fractions.extend([enter, exit]);
                }
            },
        );
        if let Some(why) = error {
            return Err(m.fault(lo, why));
        }
        self.fractions.sort_unstable_by(f64::total_cmp);
        self.fractions.dedup();
        self.faces
            .sort_unstable_by(|a, b| a.enter.total_cmp(&b.enter).then(a.id.cmp(&b.id)));
        Ok(())
    }

    fn interval<S: Copy + Eq>(
        &self,
        surface: &impl Surface<S>,
        support: S,
        m: Motion,
        range: [f64; 2],
        first: &mut usize,
        stats: &mut Stats,
    ) -> Result<Face, Fault> {
        let [a, b] = range;
        while *first < self.faces.len() && self.faces[*first].exit <= a {
            *first += 1;
        }
        let mut selected = None;
        let mut covered = None::<Plane>;
        let mid = (a + b) * 0.5;
        let hit = point(surface, support, m.xz(mid), stats).map_err(|why| m.fault(a, why))?;
        for &face in &self.faces[*first..] {
            if face.enter > a {
                break;
            }
            if face.exit < b {
                continue;
            }
            if let Some(plane) = covered {
                for t in [a, b] {
                    let at = m.xz(t);
                    if !same_height(plane.at(at), face.plane.at(at)) {
                        return Err(m.fault(a, Problem::InconsistentHeight));
                    }
                }
            }
            covered = Some(face.plane);
            if face.id == hit.triangle {
                selected = Some(face);
            }
        }
        let face = selected.ok_or_else(|| m.fault(a, Problem::MissingSupport))?;
        if !same_height(hit.at.world_y, face.plane.at(hit.at.xz)) {
            return Err(m.fault(a, Problem::InconsistentHeight));
        }
        Ok(face)
    }
}

impl<S: Copy + Eq, L: Copy + Eq, W: Scene<S, L>> Walker<'_, S, L, W> {
    fn mask_error(&mut self, m: Motion, lo: f64, hi: f64) -> Option<Fault> {
        let s = self.current.support;
        let from = m.xz(lo);
        let mut clear = |t| {
            self.report.stats.masks += 1;
            self.scene.mask_clear(s, from, m.xz(t))
        };
        if clear(hi) {
            return None;
        }
        // Only on failure. The closed prefix predicate is monotone. Do
        // not replace the ordinary supercover with sparse point probes.
        let (mut a, mut b) = (lo, hi);
        if from == m.xz(hi) || !clear(lo) {
            return Some(m.fault(lo, Problem::Masked));
        }
        for _ in 0..56 {
            let t = (a + b) * 0.5;
            if t == a || t == b {
                break;
            }
            if clear(t) {
                a = t;
            } else {
                b = t;
            }
        }
        Some(m.fault(b, Problem::Masked))
    }

    fn seam(&mut self, m: Motion, t: f64, old: u32, new: u32) -> Result<(), Fault> {
        if old != new {
            self.report.stats.seams += 1;
            if !self.scene.seam(self.current.support, old, new, m.xz(t)) {
                return Err(m.fault(t, Problem::BrokenSeam { from: old, to: new }));
            }
        }
        Ok(())
    }

    pub(super) fn piece(&mut self, m: Motion, lo: f64, hi: f64) -> Result<(), Fault> {
        let mask = self.mask_error(m, lo, hi);
        let geometry = self.trace(m, lo, hi);
        match (mask, geometry) {
            (Some(f), Err(g)) if g.fraction < f.fraction => Err(g),
            (Some(f), _) => Err(f),
            (None, result) => result,
        }
    }

    fn trace(&mut self, m: Motion, lo: f64, hi: f64) -> Result<(), Fault> {
        let support = self.current.support;
        let mut at = self.current.at;
        if m.xz(lo) == m.xz(hi) {
            let curve = Curve::linear(at, at, 1.).map_err(|p| m.fault(lo, p))?;
            return clearance::check(
                m.span([lo, hi], curve),
                self.body,
                self.scene,
                &mut self.scratch.collision,
                &mut self.report,
            );
        }
        self.scratch
            .ground
            .collect(self.scene, support, m, [lo, hi], &mut self.report.stats)?;
        let mut prev = self.current.triangle;
        let mut first = 0;
        for i in 1..self.scratch.ground.fractions.len() {
            let cuts = &self.scratch.ground.fractions;
            let (a, b) = (cuts[i - 1], cuts[i]);
            let face = self.scratch.ground.interval(
                self.scene,
                support,
                m,
                [a, b],
                &mut first,
                &mut self.report.stats,
            )?;
            self.seam(m, a, prev, face.id)?;
            if !same_height(at.world_y, face.plane.at(at.xz)) {
                return Err(m.fault(a, Problem::InconsistentHeight));
            }
            let xz = m.xz(b);
            let end = WorldPoint::new(xz, face.plane.at(xz));
            let curve = Curve::linear(at, end, 1.).map_err(|p| m.fault(a, p))?;
            clearance::check(
                m.span([a, b], curve),
                self.body,
                self.scene,
                &mut self.scratch.collision,
                &mut self.report,
            )?;
            prev = face.id;
            at = end;
        }
        let end = point(self.scene, support, m.xz(hi), &mut self.report.stats)
            .map_err(|p| m.fault(hi, p))?;
        self.seam(m, hi, prev, end.triangle)?;
        if !same_height(end.at.world_y, at.world_y) {
            return Err(m.fault(hi, Problem::InconsistentHeight));
        }
        self.current = end;
        Ok(())
    }
}
