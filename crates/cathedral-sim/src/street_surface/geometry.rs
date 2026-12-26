use super::{ErrorKind, Patch, SupportId, SurfaceError, SurfaceHit, Triangle, Xz};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub(super) type Result<T> = std::result::Result<T, SurfaceError>;

impl SurfaceError {
    pub(super) fn new(kind: ErrorKind) -> Self {
        Self {
            kind,
            support: None,
            patch: None,
            boundary: None,
            pad: None,
            link: None,
            xz: None,
        }
    }

    pub(super) fn patch(mut self, patch: &Patch<'_>) -> Self {
        self.patch = Some(patch.id);
        self.support = Some(patch.support);
        self
    }

    pub(super) fn at(mut self, xz: Xz) -> Self {
        self.xz = Some(xz);
        self
    }

    pub(super) fn on(mut self, id: u32) -> Self {
        self.boundary = Some(id);
        self
    }
}

pub(super) fn finite(p: Xz) -> bool {
    p.into_iter().all(f64::is_finite)
}

pub(super) fn sub(a: Xz, b: Xz) -> Xz {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn dot(a: Xz, b: Xz) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn cross(a: Xz, b: Xz) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(super) fn orient(a: Xz, b: Xz, p: Xz) -> f64 {
    cross(sub(b, a), sub(p, a))
}

pub(super) fn length(v: Xz) -> f64 {
    v[0].hypot(v[1])
}

pub(super) fn mix(a: f64, b: f64, t: f64) -> f64 {
    if t == 0.0 {
        a
    } else if t == 1.0 {
        b
    } else {
        a + (b - a) * t
    }
}

pub(super) fn lerp(a: Xz, b: Xz, t: f64) -> Xz {
    [mix(a[0], b[0], t), mix(a[1], b[1], t)]
}

pub(super) fn project(p: Xz, a: Xz, b: Xz) -> (f64, f64) {
    let v = sub(b, a);
    let t = if a == b {
        0.0
    } else {
        (dot(sub(p, a), v) / dot(v, v)).clamp(0.0, 1.0)
    };
    (t, length(sub(p, lerp(a, b, t))))
}

pub(super) fn sides(ring: &[Xz]) -> impl Iterator<Item = (Xz, Xz)> + '_ {
    ring.iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
}

/// Whether the straight way between two points goes through a wall, given as a
/// convex ring in positive order. A way along its face, or from one point of it
/// out into the street, does not.
pub fn goes_through(wall: &[Xz; 4], from: Xz, to: Xz) -> bool {
    /// More than the rounding of a corner to f32 this far out.
    const SKIN_M: f64 = 1e-4;
    let (mut enters, mut leaves) = (0.0_f64, 1.0_f64);
    for (a, b) in sides(wall) {
        let [s, t] = [from, to].map(|p| orient(a, b, p) / length(sub(b, a)) - SKIN_M);
        if s <= 0.0 && t <= 0.0 {
            return false;
        }
        if s < 0.0 {
            enters = enters.max(s / (s - t));
        } else if t < 0.0 {
            leaves = leaves.min(s / (s - t));
        }
    }
    (leaves - enters) * length(sub(to, from)) > SKIN_M
}

pub(super) fn contains(p: Xz, ring: &[Xz]) -> bool {
    let [x, z] = p;
    let mut inside = false;
    for ([x0, z0], [x1, z1]) in sides(ring) {
        if (z0 > z) != (z1 > z) && x < x0 + (x1 - x0) * ((z - z0) / (z1 - z0)) {
            inside = !inside;
        }
    }
    inside
}

pub(super) fn on_side(a: Xz, b: Xz, p: Xz) -> bool {
    orient(a, b, p) == 0.0 && dot(sub(p, a), sub(p, b)) <= 0.0
}

pub(super) fn proper_cross(a: Xz, b: Xz, c: Xz, d: Xz) -> bool {
    let opposite = |v: f64, w: f64| (v > 0.0 && w < 0.0) || (v < 0.0 && w > 0.0);
    opposite(orient(a, b, c), orient(a, b, d)) && opposite(orient(c, d, a), orient(c, d, b))
}

pub(super) fn touch(a: Xz, b: Xz, c: Xz, d: Xz) -> bool {
    proper_cross(a, b, c, d)
        || on_side(a, b, c)
        || on_side(a, b, d)
        || on_side(c, d, a)
        || on_side(c, d, b)
}

pub(super) fn simple(points: &[Xz]) -> bool {
    if points.len() < 3 {
        return false;
    }
    let mut area = 0.0;
    for (i, (a, b)) in sides(points).enumerate() {
        if a == b {
            return false;
        }
        area += orient(points[0], a, b);
        let c = points[(i + 2) % points.len()];
        if orient(a, b, c) == 0.0 && dot(sub(b, a), sub(c, b)) <= 0.0 {
            return false;
        }
        for (j, (c, d)) in sides(points).enumerate().skip(i + 2) {
            if i == 0 && j + 1 == points.len() {
                continue;
            }
            if touch(a, b, c, d) {
                return false;
            }
        }
    }
    area != 0.0
}

/// Horizontal key of a *delivered* vertex. Normalize signed zero in the
/// calculation too, so ordering of the source records cannot change the bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) struct Key([u32; 2]);

/// A table that is asked a million times while a city is laid. Its order means nothing, so
/// nobody may go through it without sorting what comes out.
pub(super) type Quick<K, V> = HashMap<K, V, BuildHasherDefault<Mixed>>;

/// The keys are our own numbers, and nobody picks them to be slow. Each word goes into a product,
/// whose upper bits depend on all of it. They are the ones a table looks at first.
#[derive(Default)]
pub(super) struct Mixed(u64);

impl Hasher for Mixed {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u32(&mut self, word: u32) {
        self.write_u64(word.into());
    }

    fn write_u64(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
}

pub(super) fn rounded(f: f64) -> f32 {
    let x = f as f32;
    if x == 0.0 { 0.0 } else { x }
}

impl Key {
    pub(super) fn of(p: Xz) -> Self {
        Self(p.map(|v| rounded(v).to_bits()))
    }
    pub(super) fn xz(self) -> Xz {
        self.0.map(|v| f32::from_bits(v) as f64)
    }
}

pub(super) fn plan(p: [f32; 3]) -> Xz {
    [p[0] as f64, p[2] as f64]
}

pub(super) fn fraction(q: Xz, a: Xz, b: Xz) -> f64 {
    let k = usize::from((b[1] - a[1]).abs() > (b[0] - a[0]).abs());
    (q[k] - a[k]) / (b[k] - a[k])
}

pub(super) fn hit(id: u32, face: &Triangle, vertices: &[[f32; 3]], q: Xz) -> Option<SurfaceHit> {
    if !finite(q) {
        return None;
    }
    let v = face.corners.map(|i| vertices[i as usize]);
    let p = v.map(plan);
    let h = v.map(|v| v[1] as f64);
    let mut edge_y = None;
    for i in 0..3 {
        let j = (i + 1) % 3;
        // The two users of a shared edge evaluate exactly the same determinant.
        let (a, b, sign) = if face.corners[i] < face.corners[j] {
            (i, j, 1.0)
        } else {
            (j, i, -1.0)
        };
        let side = orient(p[a], p[b], q) * sign;
        if side > 0.0 {
            return None;
        }
        if side == 0.0 {
            edge_y = Some(mix(h[a], h[b], fraction(q, p[a], p[b])));
        }
    }
    let [u, w] = sub(p[1], p[0]);
    let [s, t] = sub(p[2], p[0]);
    let a = h[1] - h[0];
    let b = h[2] - h[0];
    let den = u * t - s * w;
    let gradient = [(a * t - b * w) / den, (b * u - a * s) / den];
    let world_y = edge_y.unwrap_or_else(|| h[0] + dot(gradient, sub(q, p[0])));
    Some(SurfaceHit {
        support: face.support,
        triangle: id,
        world_y,
        gradient,
    })
}

const BIN_M: f64 = 4.0;
fn bin(q: Xz) -> [i32; 2] {
    q.map(|x| (x / BIN_M).floor() as i32)
}

#[derive(Debug, Default)]
pub(super) struct Index {
    cells: Quick<(SupportId, i32, i32), Vec<u32>>,
}

impl Index {
    pub(super) fn at(&self, s: SupportId, q: Xz) -> Option<&[u32]> {
        let [x, z] = bin(q);
        self.cells.get(&(s, x, z)).map(Vec::as_slice)
    }

    pub(super) fn insert(&mut self, i: u32, face: &Triangle, points: [Xz; 3]) -> Result<usize> {
        let [a, b, c] = points.map(bin);
        let [x0, z0] = std::array::from_fn(|k| a[k].min(b[k]).min(c[k]));
        let [x1, z1] = std::array::from_fn(|k| a[k].max(b[k]).max(c[k]));
        let size = (x1 as i64 - x0 as i64 + 1).saturating_mul(z1 as i64 - z0 as i64 + 1);
        if size > 1_000_000 {
            let mut error = SurfaceError::new(ErrorKind::Capacity).at(points[0]);
            error.support = Some(face.support);
            error.patch = Some(face.patch);
            return Err(error);
        }
        for x in x0..=x1 {
            for z in z0..=z1 {
                self.cells.entry((face.support, x, z)).or_default().push(i);
            }
        }
        Ok(size as usize)
    }

    pub(super) fn len(&self) -> usize {
        self.cells.len()
    }

    pub(super) fn storage(&self) -> (usize, usize) {
        let mut max_len = 0;
        let mut bytes = 0;
        for cell in self.cells.values() {
            max_len = max_len.max(cell.len());
            bytes += cell.capacity() * std::mem::size_of::<u32>();
        }
        (max_len, bytes)
    }

    pub(super) fn visit(&self, s: SupportId, lo: Xz, hi: Xz, mut visit: impl FnMut([i32; 2], u32)) {
        let [x0, z0] = bin(lo);
        let [x1, z1] = bin(hi);
        let mut cell = |x, z, ids: &[u32]| {
            for &id in ids {
                visit([x, z], id);
            }
        };
        // A body moves in a small set of bins. A large query must remain
        // bounded by the number of bins that there are.
        let wide = x1 as i64 - x0 as i64 + 1;
        let bins = wide.saturating_mul(z1 as i64 - z0 as i64 + 1);
        if bins <= self.cells.len() as i64 {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    if let Some(ids) = self.cells.get(&(s, x, z)) {
                        cell(x, z, ids);
                    }
                }
            }
        } else {
            let present = self
                .cells
                .keys()
                .filter(|&&(of, x, z)| of == s && (x0..=x1).contains(&x) && (z0..=z1).contains(&z));
            let mut present: Vec<_> = present.collect();
            present.sort_unstable();
            for key in present {
                cell(key.1, key.2, &self.cells[key]);
            }
        }
    }
}

impl super::StreetSurface {
    /// Visit each candidate whose plan bounds intersect the closed search
    /// rectangle exactly once, in stable order. No layer change, and no allocation
    /// for a rectangle the size of a body.
    /// The caller performs the actual triangle/volume test.
    pub fn visit_bounds(&self, support: SupportId, lo: Xz, hi: Xz, mut visit: impl FnMut(u32)) {
        if !finite(lo) || !finite(hi) || lo[0] > hi[0] || lo[1] > hi[1] {
            return;
        }
        self.index.visit(support, lo, hi, |cell, id| {
            let [a, b, c] = self.triangles[id as usize]
                .corners
                .map(|i| plan(self.vertices[i as usize]));
            let mut first = lo;
            for axis in 0..2 {
                let min = a[axis].min(b[axis]).min(c[axis]);
                let max = a[axis].max(b[axis]).max(c[axis]);
                if max < lo[axis] || min > hi[axis] {
                    return;
                }
                first[axis] = first[axis].max(min);
            }
            if bin(first) == cell {
                visit(id);
            }
        });
    }
}
