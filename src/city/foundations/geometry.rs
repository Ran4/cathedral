//! Small plan-space operations. Work relative to the local points, even when
//! the house stands hundreds of metres from the origin.

use super::{Vertex, Xz};

pub(super) fn xz(v: Vertex) -> Xz {
    [v[0] as f64, v[2] as f64]
}

pub(super) fn delivered(p: Xz) -> Xz {
    p.map(|x| (x as f32) as f64)
}

/// One local f32 interval per axis bounds rounding of the corners.
/// Used for reserving space, never for accepting a height discrepancy.
pub(super) fn corner_roundoff(points: &[Xz]) -> f64 {
    let m = points
        .iter()
        .flatten()
        .map(|x| x.abs() as f32)
        .fold(1., f32::max);
    f64::from(m.next_up() - m)
}

pub(super) fn finite(x: f64) -> bool {
    (x as f32).is_finite()
}

pub(super) fn sub(a: Xz, b: Xz) -> Xz {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn offset(p: Xz, dir: Xz, t: f64) -> Xz {
    [p[0] + t * dir[0], p[1] + t * dir[1]]
}

pub(super) fn lerp(a: Xz, b: Xz, t: f64) -> Xz {
    if t == 1. { b } else { offset(a, sub(b, a), t) }
}

pub(super) fn dot(a: Xz, b: Xz) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn cross(a: Xz, b: Xz) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(super) fn len(p: Xz) -> f64 {
    p[0].hypot(p[1])
}

pub(super) fn outward(a: Xz, b: Xz, sign: f64) -> Xz {
    let v = sub(b, a);
    let r = sign / len(v);
    [v[1] * r, -v[0] * r]
}

pub(super) fn edges(ring: &[Xz]) -> impl Iterator<Item = (Xz, Xz)> + '_ {
    ring.iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
}

pub(super) fn area(ring: &[Xz]) -> f64 {
    if ring.len() < 3 {
        return 0.;
    }
    let a = ring[0];
    ring[1..]
        .windows(2)
        .map(|p| cross(sub(p[0], a), sub(p[1], a)))
        .sum::<f64>()
        * 0.5
}

pub(super) fn side(a: Xz, b: Xz, p: Xz) -> f64 {
    cross(sub(b, a), sub(p, a))
}

fn crosses(a: Xz, b: Xz, c: Xz, d: Xz) -> bool {
    (0..2).all(|i| a[i].min(b[i]) <= c[i].max(d[i]) && c[i].min(d[i]) <= a[i].max(b[i]))
        && side(a, b, c) * side(a, b, d) <= 0.
        && side(c, d, a) * side(c, d, b) <= 0.
}

fn simple(ring: &[Xz], convex: bool) -> bool {
    let sign = area(ring).signum();
    let n = ring.len();
    if n < 3 || area(ring) == 0. {
        return false;
    }
    for (i, (a, b)) in edges(ring).enumerate() {
        let c = ring[(i + 2) % n];
        let turn = sign * side(a, b, c);
        if a == b || (convex && turn < 0.) || (turn == 0. && dot(sub(b, a), sub(c, b)) <= 0.) {
            return false;
        }
        for (j, (c, d)) in edges(ring).enumerate().skip(i + 2) {
            if !(i == 0 && j == n - 1) && crosses(a, b, c, d) {
                return false;
            }
        }
    }
    true
}

pub(super) fn valid(ring: &[Xz], convex: bool) -> bool {
    ring.iter().flatten().copied().all(finite)
        && simple(ring, convex)
        && simple(
            &ring.iter().copied().map(delivered).collect::<Vec<_>>(),
            convex,
        )
}

pub(super) fn body(p: Xz) -> [Xz; 4] {
    // Include both the nominal square and the f32 limits of the player at
    // this stop. A standing reservation does not choose the player's support.
    let r = 0.35_f32 + 0.002_f32;
    let [x0, z0] = p.map(|v| (v - super::HALF).min(f64::from(v as f32 - r)));
    let [x1, z1] = p.map(|v| (v + super::HALF).max(f64::from(v as f32 + r)));
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// The plan core is convex. An interior target has no remaining run.
pub(super) fn nearest(ring: &[Xz], p: Xz) -> Xz {
    let s = area(ring).signum();
    let mut inside = true;
    let mut best = (f64::INFINITY, p);
    for (a, b) in edges(ring) {
        let v = sub(b, a);
        inside &= s * side(a, b, p) >= 0.;
        let q = lerp(a, b, (dot(v, sub(p, a)) / dot(v, v)).clamp(0., 1.));
        let distance = len(sub(q, p));
        if distance < best.0 {
            best = (distance, q);
        }
    }
    if inside { p } else { best.1 }
}

/// Could this delivered point have been rounded from this input segment?
/// Clip the segment parameter against the exact rounding bin on each axis.
pub(super) fn on_edge(p: Xz, a: Xz, b: Xz) -> bool {
    let (mut t0, mut t1) = (0_f64, 1_f64);
    for i in 0..2 {
        let value = p[i] as f32;
        let lo = (p[i] + f64::from(value.next_down())) * 0.5;
        let hi = (p[i] + f64::from(value.next_up())) * 0.5;
        let d = b[i] - a[i];
        if d == 0. {
            if !(lo..=hi).contains(&a[i]) {
                return false;
            }
        } else {
            let (s, t) = ((lo - a[i]) / d, (hi - a[i]) / d);
            t0 = t0.max(s.min(t));
            t1 = t1.min(s.max(t));
        }
    }
    t0 <= t1 + 8. * f64::EPSILON
}

/// The part of a convex ring on one side of a line. The first corners stay
/// first if they are on that side.
pub(super) fn cut(ring: &[Xz], a: Xz, b: Xz, sign: f64, out: &mut Vec<Xz>) {
    out.clear();
    for (p, q) in edges(ring) {
        let dp = sign * side(a, b, p);
        let dq = sign * side(a, b, q);
        if dp >= 0. {
            out.push(p);
        }
        if (dp < 0. && dq > 0.) || (dp > 0. && dq < 0.) {
            out.push(lerp(p, q, dp / (dp - dq)));
        }
    }
}

/// Convex clipping. Every extremum of a linear height on the clipped region
/// is at a returned vertex, including crossings where neither polygon has a vertex.
pub(super) fn clip(subject: &[Xz], window: &[Xz]) -> Vec<Xz> {
    let mut out = subject.to_vec();
    let mut tmp = Vec::with_capacity(subject.len() + window.len());
    let sign = area(window).signum();
    for (a, b) in edges(window) {
        if out.len() < 3 {
            return Vec::new();
        }
        cut(&out, a, b, sign, &mut tmp);
        std::mem::swap(&mut tmp, &mut out);
    }
    out
}

/// Positive area only. A shared point or an edge may legitimately touch.
pub(super) fn overlaps(a: &[Xz], b: &[Xz]) -> bool {
    !separated(a, b, false) && !separated(b, a, false)
}

pub(super) fn touches(a: &[Xz], b: &[Xz]) -> bool {
    !separated(a, b, true) && !separated(b, a, true)
}

fn separated(a: &[Xz], b: &[Xz], include_edge: bool) -> bool {
    let sign = area(a).signum();
    edges(a).any(|(p, q)| {
        b.iter().all(|&v| {
            let d = sign * side(p, q, v);
            if include_edge { d < 0. } else { d <= 0. }
        })
    })
}

pub(super) fn height(t: [Vertex; 3], [a, b, c]: [Xz; 3], p: Xz) -> f64 {
    let (u, v, w) = (sub(b, a), sub(c, a), sub(p, a));
    let [ya, yb, yc] = t.map(|v| v[1] as f64);
    ya + (cross(w, v) * (yb - ya) + cross(u, w) * (yc - ya)) / cross(u, v)
}
