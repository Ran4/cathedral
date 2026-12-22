//! Geometry in the host's XZ plane. Point identity stays exact through
//! clipping. Projection to the delivery format is a separate check.

use std::cmp::Ordering;

use super::Xz;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Point(pub Xz);

pub(super) fn point(p: Xz) -> Point {
    Point(p.map(|v| if v == 0.0 { 0.0 } else { v }))
}

pub(super) fn valid(p: Xz) -> bool {
    p.into_iter().all(|v| (v as f32).is_finite())
}

pub(super) fn rounded(p: Xz) -> Xz {
    point(p.map(|v| v as f32 as f64)).0
}

// All points put in ordered collections have finite coordinates.
impl Eq for Point {}

impl PartialOrd for Point {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

impl Ord for Point {
    fn cmp(&self, rhs: &Self) -> Ordering {
        self.0.partial_cmp(&rhs.0).expect("finite XZ")
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Bounds {
    lo: Xz,
    hi: Xz,
}

impl Bounds {
    pub fn of(points: &[Xz]) -> Self {
        let p = points[0];
        let mut b = Self { lo: p, hi: p };
        for &q in &points[1..] {
            b.include(q);
        }
        b
    }

    fn include(&mut self, p: Xz) {
        for (i, v) in p.into_iter().enumerate() {
            self.lo[i] = self.lo[i].min(v);
            self.hi[i] = self.hi[i].max(v);
        }
    }

    pub fn meets(self, b: Self) -> bool {
        (0..2).all(|i| self.lo[i] <= b.hi[i] && b.lo[i] <= self.hi[i])
    }

    pub fn contains(self, p: Xz) -> bool {
        (0..2).all(|i| self.lo[i] <= p[i] && p[i] <= self.hi[i])
    }
}

/// Median tree for both local contour work and the city-wide parent/edge
/// checks. Each original index occurs once, including long through streets.
pub(super) struct Index {
    bounds: Vec<Bounds>,
    tree: Vec<(Bounds, usize)>,
}

impl Index {
    pub fn new(bounds: Vec<Bounds>) -> Self {
        fn build(nodes: &mut [(Bounds, usize)]) {
            if nodes.len() < 2 {
                return;
            }
            let mut envelope = nodes[0].0;
            for (b, _) in &nodes[1..] {
                envelope.include(b.lo);
                envelope.include(b.hi);
            }
            let k = dominant(envelope.lo, envelope.hi);
            let centre = |b: &Bounds| b.lo[k] + b.hi[k];
            let middle = nodes.len() / 2;
            let (left, mid, right) = nodes.select_nth_unstable_by(middle, |(a, i), (b, j)| {
                centre(a).total_cmp(&centre(b)).then(i.cmp(j))
            });
            mid.0 = envelope;
            build(left);
            build(right);
        }
        let mut tree: Vec<_> = bounds.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        build(&mut tree);
        Self { bounds, tree }
    }

    pub fn query(&self, b: Bounds, found: &mut Vec<usize>) {
        fn visit(nodes: &[(Bounds, usize)], bounds: &[Bounds], b: Bounds, found: &mut Vec<usize>) {
            if nodes.is_empty() {
                return;
            }
            let mid = nodes.len() / 2;
            let (envelope, id) = nodes[mid];
            if !b.meets(envelope) {
                return;
            }
            if b.meets(bounds[id]) {
                found.push(id);
            }
            visit(&nodes[..mid], bounds, b, found);
            visit(&nodes[mid + 1..], bounds, b, found);
        }
        found.clear();
        visit(&self.tree, &self.bounds, b, found);
        found.sort_unstable();
    }

    pub fn pairs<E>(&self, mut f: impl FnMut(usize, usize) -> Result<(), E>) -> Result<(), E> {
        let mut found = Vec::new();
        for (i, &bounds) in self.bounds.iter().enumerate() {
            self.query(bounds, &mut found);
            for &j in &found {
                if j > i {
                    f(i, j)?;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn sides(ring: &[Xz]) -> impl Iterator<Item = (Xz, Xz)> + '_ {
    ring.iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
}

pub(super) fn dominant(a: Xz, b: Xz) -> usize {
    usize::from((b[1] - a[1]).abs() > (b[0] - a[0]).abs())
}

pub(super) fn fraction(p: Xz, a: Xz, b: Xz) -> f64 {
    if p == a {
        return 0.0;
    }
    if p == b {
        return 1.0;
    }
    let k = dominant(a, b);
    (p[k] - a[k]) / (b[k] - a[k])
}

pub(super) fn midpoint(a: Xz, b: Xz) -> Xz {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

// Exact sum of the six signed products in the orientation determinant.
// Each product contributes at most two terms. Growing a non-overlapping
// expansion by one term preserves the sign even at a nearly straight jamb.
fn careful_det(a: Xz, b: Xz, c: Xz) -> f64 {
    let mut terms = [0.0; 12];
    let mut len = 0;
    for (p, q) in [(a, b), (b, c), (c, a)] {
        for (x, y) in [(p[0], q[1]), (-p[1], q[0])] {
            let prod = x * y;
            for mut t in [x.mul_add(y, -prod), prod] {
                if t == 0.0 {
                    continue;
                }
                let mut n = 0;
                for i in 0..len {
                    let u = terms[i];
                    let s = t + u;
                    let v = s - t;
                    let err = (t - (s - v)) + (u - v);
                    if err != 0.0 {
                        terms[n] = err;
                        n += 1;
                    }
                    t = s;
                }
                if t != 0.0 {
                    terms[n] = t;
                    n += 1;
                }
                len = n;
            }
        }
    }
    terms[..len].iter().sum()
}

pub(super) fn orient(a: Xz, b: Xz, p: Xz) -> f64 {
    if p == a || p == b {
        return 0.0;
    }
    let u = (b[0] - a[0]) * (p[1] - a[1]);
    let v = (b[1] - a[1]) * (p[0] - a[0]);
    let d = u - v;
    if d.abs() > 8.0 * f64::EPSILON * (u.abs() + v.abs()) || u == 0.0 && v == 0.0 {
        d
    } else {
        careful_det(a, b, p)
    }
}

pub(super) fn area2(ring: &[Xz]) -> f64 {
    sides(ring).map(|(a, b)| orient(ring[0], a, b)).sum()
}

#[derive(PartialEq, Eq)]
pub(super) enum Location {
    Inside,
    Outside,
    On,
}

pub(super) fn locate(ring: &[Xz], p: Xz) -> Location {
    let mut inside = false;
    for (a, b) in sides(ring) {
        let crosses = (a[1] > p[1]) != (b[1] > p[1]);
        if !crosses && !Bounds::of(&[a, b]).contains(p) {
            continue;
        }
        let d = orient(a, b, p);
        if d == 0.0 && Bounds::of(&[a, b]).contains(p) {
            return Location::On;
        }
        if crosses && (d > 0.0) == (b[1] > a[1]) {
            inside = !inside;
        }
    }
    if inside {
        Location::Inside
    } else {
        Location::Outside
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hit {
    None,
    Touch(Xz),
    Cross(Xz),
    Overlap(Xz, Xz),
}

fn crossing(a: Xz, b: Xz, c: Xz, d: Xz) -> Xz {
    // Canonical endpoints make independently discovered intersections
    // identical, also when a neighbour follows a chain in reverse.
    let ordered = |p, q| if point(p) < point(q) { (p, q) } else { (q, p) };
    let (a, b) = ordered(a, b);
    let (c, d) = ordered(c, d);
    let (a, b, c, d) = if (point(a), point(b)) <= (point(c), point(d)) {
        (a, b, c, d)
    } else {
        (c, d, a, b)
    };
    // Two coincident kerbs can end at different stations. Interpolate
    // on the crossing street independent of either kerb's length.
    for (p, q, r, s) in [(a, b, c, d), (c, d, a, b)] {
        for k in 0..2 {
            if p[k] == q[k] {
                let (u, v) = if (p[k] - r[k]).abs() <= (p[k] - s[k]).abs() {
                    (r, s)
                } else {
                    (s, r)
                };
                let t = (p[k] - u[k]) / (v[k] - u[k]);
                let mut out = p;
                out[1 - k] = (v[1 - k] - u[1 - k]).mul_add(t, u[1 - k]);
                return out;
            }
        }
    }
    let x = careful_det(c, d, a).abs();
    let y = careful_det(c, d, b).abs();
    let (p, q, t) = if x <= y {
        (a, b, x / (x + y))
    } else {
        (b, a, y / (x + y))
    };
    std::array::from_fn(|k| (q[k] - p[k]).mul_add(t, p[k]))
}

pub(super) fn hit(a: Xz, b: Xz, c: Xz, d: Xz) -> Hit {
    let ab = Bounds::of(&[a, b]);
    let cd = Bounds::of(&[c, d]);
    if !ab.meets(cd) {
        return Hit::None;
    }
    let (u, v) = (orient(a, b, c), orient(a, b, d));
    if u == 0.0 && v == 0.0 {
        let (a, b, c, d) = (point(a), point(b), point(c), point(d));
        let lo = a.min(b).max(c.min(d));
        let hi = a.max(b).min(c.max(d));
        return match lo.cmp(&hi) {
            Ordering::Less => Hit::Overlap(lo.0, hi.0),
            Ordering::Equal => Hit::Touch(lo.0),
            Ordering::Greater => Hit::None,
        };
    }
    let (w, t) = (orient(c, d, a), orient(c, d, b));
    for (det, p, bounds) in [(u, c, ab), (v, d, ab), (w, a, cd), (t, b, cd)] {
        if det == 0.0 && bounds.contains(p) {
            return Hit::Touch(p);
        }
    }
    let opposite = |x: f64, y: f64| x < 0.0 && y > 0.0 || x > 0.0 && y < 0.0;
    if opposite(u, v) && opposite(w, t) {
        Hit::Cross(crossing(a, b, c, d))
    } else {
        Hit::None
    }
}

/// Return the first offending source segment and position, if any.
/// Polygon closure is implicit. Collinear stations in order are legal.
pub(super) fn invalid(ring: &[Xz]) -> Option<(usize, Xz)> {
    if ring.len() < 3 {
        return Some((0, ring.first().copied().unwrap_or_default()));
    }
    let mut bounds = Vec::with_capacity(ring.len());
    for (i, (a, b)) in sides(ring).enumerate() {
        if !valid(a) || a == b {
            return Some((i, a));
        }
        bounds.push(Bounds::of(&[a, b]));
    }
    Index::new(bounds)
        .pairs(|i, j| {
            let inc = |k| (k + 1) % ring.len();
            match hit(ring[i], ring[inc(i)], ring[j], ring[inc(j)]) {
                Hit::None => Ok(()),
                Hit::Touch(_) if inc(i) == j || inc(j) == i => Ok(()),
                Hit::Overlap(p, _) | Hit::Cross(p) | Hit::Touch(p) => Err((i, p)),
            }
        })
        .err()
        .or_else(|| (area2(ring) == 0.0).then_some((0, ring[0])))
}
