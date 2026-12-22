use glam::DVec3;

use super::{Bounds, CoverFault, FaceId, Fault, Hit, Point, Receiver, Triangle, Xz};

pub(super) fn xz([x, _, z]: Point) -> Xz {
    [x, z]
}

pub(super) fn finite<const N: usize>(point: [f64; N]) -> bool {
    // All delivered corners are f32. Reject infinities and unrepresentable
    // queries before any conversion to a cell index or a street lookup.
    point.into_iter().all(|v| (v as f32).is_finite())
}

pub(super) fn same_height(a: f64, b: f64) -> bool {
    (a - b).abs() <= 32.0 * f64::EPSILON * a.abs().max(b.abs()).max(1.0)
}

pub(super) fn cross(a: Xz, b: Xz) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(super) fn sub(a: Xz, b: Xz) -> Xz {
    [a[0] - b[0], a[1] - b[1]]
}

// Clipping a convex polygon adds at most one vertex per half space. Include boundary vertices once, even at a jamb.
pub(super) fn clip(
    points: &[Point],
    out: &mut [Point],
    axis: usize,
    level: f64,
    above: bool,
) -> usize {
    if points.is_empty() {
        return 0;
    }
    let mut previous = points[points.len() - 1];
    let mut count = 0;
    for &p in points {
        let a = previous[axis] - level;
        let b = p[axis] - level;
        if a * b < 0. {
            let (lo, hi) = if a < 0. { (previous, p) } else { (p, previous) };
            let t = (level - lo[axis]) / (hi[axis] - lo[axis]);
            out[count] = std::array::from_fn(|i| lo[i] + t * (hi[i] - lo[i]));
            out[count][axis] = level;
            count += 1;
        }
        if b == 0. || (b > 0.) == above {
            out[count] = p;
            count += 1;
        }
        previous = p;
    }
    count
}

impl Bounds {
    pub(super) fn point(xz: Xz) -> Self {
        Self { lo: xz, hi: xz }
    }

    pub(super) fn valid(self) -> bool {
        finite(self.lo) && finite(self.hi) && self.lo[0] <= self.hi[0] && self.lo[1] <= self.hi[1]
    }

    pub(super) fn contains(self, point: Xz) -> bool {
        (0..2).all(|i| self.lo[i] <= point[i] && point[i] <= self.hi[i])
    }

    pub(super) fn intersects(self, other: Self) -> bool {
        (0..2).all(|i| self.hi[i] >= other.lo[i] && other.hi[i] >= self.lo[i])
    }

    pub(super) fn add(&mut self, p: Xz) {
        for (i, v) in p.into_iter().enumerate() {
            self.lo[i] = self.lo[i].min(v);
            self.hi[i] = self.hi[i].max(v);
        }
    }
}

/// A transient view, including the original corner order. No promoted
/// vertices, plane equations or per-cell heights live in the index.
#[derive(Clone, Copy)]
pub(super) struct Facet<S> {
    pub id: FaceId,
    pub tri: Triangle<S>,
    pub points: [Point; 3],
}

#[derive(Clone, Copy)]
pub(super) struct Sample<S> {
    pub hit: Hit<S>,
    pub boundary: bool,
}

impl<S: Copy> Facet<S> {
    pub fn load(
        rev: u64,
        id: FaceId,
        vertices: &[[f32; 3]],
        tri: Option<Triangle<S>>,
    ) -> Result<Self, CoverFault<S>> {
        let invalid = || CoverFault::new(rev, Fault::InvalidIndex).face(id);
        let tri = tri.ok_or_else(invalid)?;
        let mut points = [[0.; 3]; 3];
        for (point, i) in points.iter_mut().zip(tri.corners) {
            *point = vertices.get(i as usize).ok_or_else(invalid)?.map(f64::from);
        }
        Ok(Self { id, tri, points })
    }

    pub fn bounds(self) -> Bounds {
        let [a, b, c] = self.points.map(xz);
        let mut bounds = Bounds::point(a);
        bounds.add(b);
        bounds.add(c);
        bounds
    }

    fn normal(self) -> DVec3 {
        let [a, b, c] = self.points.map(DVec3::from_array);
        (b - a).cross(c - a)
    }

    pub fn validate(self, revision: u64) -> Result<(), CoverFault<S>> {
        let n = self.normal();
        if !self.points.into_iter().all(finite)
            || !n.is_finite()
            || n.length_squared() == 0.
            || (matches!(self.tri.receiver, Receiver::Support(_)) && n.y <= 0.)
            || (self.tri.roles.underside && n.y == 0.)
        {
            let mut error = CoverFault::new(revision, Fault::InvalidTriangle)
                .face(self.id)
                .at(xz(self.points[0]));
            if let Receiver::Support(s) = self.tri.receiver {
                error = error.on(s);
            }
            return Err(error);
        }
        Ok(())
    }

    fn sample(self, point: Point, t: f64, on: [bool; 3]) -> Sample<S> {
        let edges: [Option<u32>; 3] =
            std::array::from_fn(|i| if on[i] { self.tri.edges[i] } else { None });
        let hit = Hit {
            face: self.id,
            receiver: self.tri.receiver,
            patch: self.tri.patch,
            material: self.tri.material,
            roles: self.tri.roles,
            point,
            normal: self.normal().normalize().to_array(),
            t,
            edge: edges.iter().flatten().copied().min(),
        };
        Sample {
            hit,
            boundary: on.contains(&true),
        }
    }

    /// Require the declared drainage edge in 3D. A computed point along a
    /// diagonal f32 edge may be a few f64 roundoff units off its line, so
    /// exact equality of an XZ determinant is insufficient here.
    pub fn on_eave(self, point: Point, edge: u32) -> bool {
        self.tri.edges.iter().enumerate().any(|(i, &id)| {
            if id != Some(edge) {
                return false;
            }
            let a = self.points[i];
            let b = self.points[(i + 1) % 3];
            let k = if (b[0] - a[0]).abs() > (b[2] - a[2]).abs() {
                0
            } else {
                2
            };
            if a[k] == b[k] {
                return false;
            }
            let t = (point[k] - a[k]) / (b[k] - a[k]);
            (0. ..=1.).contains(&t)
                && (0..3).all(|j| same_height(a[j] + t * (b[j] - a[j]), point[j]))
        })
    }

    /// Use the same signed edge test, edge interpolation and gradient order
    /// as the street. Both windings are legal for an architectural sheet.
    pub fn vertical(self, q: Xz) -> Option<Sample<S>> {
        let p = self.points.map(xz);
        let h = self.points.map(|p| p[1]);
        let ab = sub(p[1], p[0]);
        let ac = sub(p[2], p[0]);
        let det = cross(ab, ac);
        if det == 0. {
            return None;
        }
        let mut edge_y = None;
        let mut on = [false; 3];
        for (i, flag) in on.iter_mut().enumerate() {
            let j = (i + 1) % 3;
            let (a, b, sign) = if self.tri.corners[i] < self.tri.corners[j] {
                (i, j, 1.)
            } else {
                (j, i, -1.)
            };
            let v = sub(p[b], p[a]);
            let u = sub(q, p[a]);
            let side = cross(v, u) * sign;
            if (det > 0. && side < 0.) || (det < 0. && side > 0.) {
                return None;
            }
            if side == 0. {
                *flag = true;
                let k = usize::from(v[1].abs() > v[0].abs());
                let f = u[k] / v[k];
                edge_y = Some(if f == 1. {
                    h[b]
                } else {
                    h[a] + (h[b] - h[a]) * f
                });
            }
        }
        let y = edge_y.unwrap_or_else(|| {
            let u = h[1] - h[0];
            let v = h[2] - h[0];
            let g = [(u * ac[1] - v * ab[1]) / det, (v * ab[0] - u * ac[0]) / det];
            let d = sub(q, p[0]);
            h[0] + (g[0] * d[0] + g[1] * d[1])
        });
        Some(self.sample([q[0], y, q[1]], 0., on))
    }

    /// Contact witness on an already named face. The maximum of a plane
    /// on the clipped footprint occurs at a vertex. On a level tread use
    /// the centroid of those vertices, safely away from a shared nose.
    pub fn bearing(self, rect: Bounds, solid: bool) -> Option<Hit<S>> {
        let mut a = [[0.; 3]; 7];
        let mut b = [[0.; 3]; 7];
        let n = clip(&self.points, &mut a, 0, rect.lo[0], true);
        let n = clip(&a[..n], &mut b, 0, rect.hi[0], false);
        let n = clip(&b[..n], &mut a, 2, rect.lo[1], true);
        let n = clip(&a[..n], &mut b, 2, rect.hi[1], false);
        let points = &b[..n];
        let y = points.iter().map(|p| p[1]).max_by(f64::total_cmp)?;
        if solid {
            let origin = xz(points[0]);
            if !points
                .windows(2)
                .any(|p| cross(sub(xz(p[0]), origin), sub(xz(p[1]), origin)) != 0.)
            {
                return None;
            }
        }
        let mut q = [0., 0.];
        let mut count = 0.;
        for p in points.iter().filter(|p| p[1] == y) {
            q[0] += p[0];
            q[1] += p[2];
            count += 1.;
        }
        q = q.map(|v| v / count);
        // A clipped edge can round just outside the original half space.
        // Keep the witness from the clipping itself in that case.
        Some(
            self.vertical(q)
                .unwrap_or_else(|| self.sample([q[0], y, q[1]], 0., [false; 3]))
                .hit,
        )
    }

    /// Shear into a plane transverse to the longest ray axis. Adjacent faces
    /// use identical projected coordinates, so a reversed edge has exactly
    /// the opposite sign. Coplanar travel does not cross a sheet.
    pub fn segment(self, from: Point, to: Point) -> Option<Sample<S>> {
        if xz(from) == xz(to) {
            let mut sample = self.vertical(xz(from))?;
            let t = (sample.hit.point[1] - from[1]) / (to[1] - from[1]);
            if !(0. ..=1.).contains(&t) {
                return None;
            }
            sample.hit.t = t;
            return Some(sample);
        }
        let d: Point = std::array::from_fn(|i| to[i] - from[i]);
        let mut k = 0;
        for i in [1, 2] {
            if d[i].abs() > d[k].abs() {
                k = i;
            }
        }
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let (sx, sy) = (d[i] / d[k], d[j] / d[k]);
        let p = self.points.map(|v| {
            let z = v[k] - from[k];
            [v[i] - from[i] - z * sx, v[j] - from[j] - z * sy]
        });
        let edges = [cross(p[0], p[1]), cross(p[1], p[2]), cross(p[2], p[0])];
        if edges.iter().any(|e| *e < 0.) && edges.iter().any(|e| *e > 0.) {
            return None;
        }
        let sum = edges[0] + edges[1] + edges[2];
        if sum == 0. {
            return None;
        }
        let [a, b, c] = self.points.map(|v| v[k] - from[k]);
        let t = (edges[1] * a + edges[2] * b + edges[0] * c) / (sum * d[k]);
        if !(0. ..=1.).contains(&t) {
            return None;
        }
        let point = if t == 1. {
            to
        } else {
            std::array::from_fn(|i| from[i] + t * d[i])
        };
        Some(self.sample(point, t, edges.map(|e| e == 0.)))
    }
}
