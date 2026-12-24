//! What only the tests ask of triangles and outlines.

use super::{geometry::*, *};

pub(super) fn xz(v: [f32; 3]) -> Xz {
    [v[0] as f64, v[2] as f64]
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

/// Do two convex outlines share a point, be it only on their edges?
pub(super) fn touches(a: &[Xz], b: &[Xz]) -> bool {
    let apart = |a: &[Xz], b: &[Xz]| {
        let sign = area(a).signum();
        edges(a).any(|(p, q)| b.iter().all(|&v| sign * side(p, q, v) < 0.))
    };
    !apart(a, b) && !apart(b, a)
}

/// The height of a triangle at a point, with the triangle in the plan beside it.
pub(super) fn height(t: [[f32; 3]; 3], [a, b, c]: [Xz; 3], p: Xz) -> f64 {
    let (u, v, w) = (sub(b, a), sub(c, a), sub(p, a));
    let [ya, yb, yc] = t.map(|v| v[1] as f64);
    ya + (cross(w, v) * (yb - ya) + cross(u, w) * (yc - ya)) / cross(u, v)
}
