//! Small plan-space operations. Work relative to the local points, even when
//! the house stands hundreds of metres from the origin.

use cathedral_sim::street_surface::Xz;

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

fn bulges(ring: &[Xz]) -> bool {
    let sign = area(ring).signum();
    let n = ring.len();
    if n < 3 || area(ring) == 0. {
        return false;
    }
    for (i, (a, b)) in edges(ring).enumerate() {
        let c = ring[(i + 2) % n];
        let turn = sign * side(a, b, c);
        if a == b || turn < 0. || (turn == 0. && dot(sub(b, a), sub(c, b)) <= 0.) {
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

/// Is the ring convex, and is it still when its corners are rounded?
pub(super) fn convex(ring: &[Xz]) -> bool {
    bulges(ring) && bulges(&ring.iter().copied().map(delivered).collect::<Vec<_>>())
}

/// Where a body at this stop can reach: the nominal square and the f32 limits of the player.
pub(super) fn body(p: Xz) -> [Xz; 4] {
    const HALF: f64 = 0.352;
    let r = 0.35_f32 + 0.002_f32;
    let [x0, z0] = p.map(|v| (v - HALF).min(f64::from(v as f32 - r)));
    let [x1, z1] = p.map(|v| (v + HALF).max(f64::from(v as f32 + r)));
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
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
