//! An independent plan-space check for the test corridors, separate from
//! the player solver. It clips whole triangles, including small holes which
//! centre and corner samples cannot see.

use super::*;

fn dot(a: Xz, b: Xz) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn sub(a: Xz, b: Xz) -> Xz {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn distance(a: Xz, b: Xz) -> f64 {
    let [x, z] = sub(a, b);
    x.hypot(z)
}

pub(super) fn length(path: &[Xz]) -> f64 {
    path.windows(2).map(|p| distance(p[0], p[1])).sum()
}

/// First contact of a translating axis-aligned square with a convex hull.
pub(super) fn contact(a: Xz, b: Xz, r: f64, hull: &[Xz]) -> Option<f64> {
    meeting(a, b, r, hull).map(|[enter, _]| enter)
}

/// Fractions of the leg at which the square first and last touches the hull.
/// Each facet of the sum is parallel to an original edge of either polygon.
fn meeting(a: Xz, b: Xz, r: f64, hull: &[Xz]) -> Option<[f64; 2]> {
    let mut enter = 0_f64;
    let mut leave = 1_f64;
    let edges = hull
        .iter()
        .zip(hull.iter().cycle().skip(1))
        .map(|(&p, &q)| {
            let [dx, dz] = sub(q, p);
            [-dz, dx]
        });
    for n in [[1., 0.], [0., 1.]].into_iter().chain(edges) {
        let d = r * (n[0].abs() + n[1].abs());
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for &p in hull {
            let v = dot(n, p);
            min = min.min(v - d);
            max = max.max(v + d);
        }
        let start = dot(n, a);
        let speed = dot(n, sub(b, a));
        if speed == 0. {
            if start < min || start > max {
                return None;
            }
        } else {
            let lo = (min - start) / speed;
            let hi = (max - start) / speed;
            enter = enter.max(lo.min(hi));
            leave = leave.min(lo.max(hi));
            if enter > leave {
                return None;
            }
        }
    }
    Some([enter, leave])
}

#[derive(Default, Debug)]
pub(super) struct Cover {
    pub area: f64,
    pub lo: f64,
    pub hi: f64,
}

fn trim(points: &mut Vec<[f64; 3]>, temp: &mut Vec<[f64; 3]>, n: Xz, limit: f64) {
    temp.clear();
    let offset = |[x, _, z]: [f64; 3]| dot(n, [x, z]) - limit;
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        let u = offset(a);
        let v = offset(b);
        if u <= 0. {
            temp.push(a);
        }
        if (u > 0. && v < 0.) || (u < 0. && v > 0.) {
            let t = u / (u - v);
            temp.push([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t));
        }
    }
    std::mem::swap(points, temp);
}

pub(super) fn expected(a: Xz, b: Xz, r: f64) -> f64 {
    let [dx, dz] = sub(b, a);
    4. * r * r + 2. * r * (dx.abs() + dz.abs())
}

/// A diagonal sweep is its AABB intersected with a strip along the path.
pub(super) fn cover(
    surface: &StreetSurface,
    supports: &[SupportId],
    a: Xz,
    b: Xz,
    r: f64,
) -> Cover {
    let min = [0, 1].map(|i| a[i].min(b[i]) - r);
    let max = [0, 1].map(|i| a[i].max(b[i]) + r);
    let [dx, dz] = sub(b, a);
    let n = [-dz, dx];
    let d = r * (dx.abs() + dz.abs());
    let mut out = Cover {
        lo: f64::INFINITY,
        hi: f64::NEG_INFINITY,
        ..Default::default()
    };
    let mut points = Vec::with_capacity(10);
    let mut temp = Vec::with_capacity(10);
    for &support in supports {
        surface.visit_bounds(support, min, max, |index| {
            points.clear();
            points.extend(
                surface.triangles()[index as usize]
                    .corners
                    .map(|i| surface.vertices()[i as usize].map(f64::from)),
            );
            for (axis, limit) in [
                ([1., 0.], max[0]),
                ([-1., 0.], -min[0]),
                ([0., 1.], max[1]),
                ([0., -1.], -min[1]),
                (n, dot(n, a) + d),
                ([-n[0], -n[1]], -dot(n, a) + d),
            ] {
                trim(&mut points, &mut temp, axis, limit);
                if points.len() < 3 {
                    return;
                }
            }
            let [x, _, z] = points[0];
            for v in points[1..].windows(2) {
                let [u, _, s] = v[0];
                let [w, _, t] = v[1];
                out.area += 0.5 * ((u - x) * (t - z) - (w - x) * (s - z)).abs();
            }
            for &[_, y, _] in &points {
                out.lo = out.lo.min(y);
                out.hi = out.hi.max(y);
            }
        });
    }
    out
}

/// The floor under the body while it overlaps the hull in plan, if the solid
/// is in the way there. A leg can run down a slope, so its lowest point says
/// nothing about the ground beside an obstacle at the other end.
pub(super) fn obstruction(
    surface: &StreetSurface,
    supports: &[SupportId],
    [a, b]: [Xz; 2],
    hull: &[Xz],
    [bottom_y, top_y]: [f32; 2],
) -> Option<Cover> {
    let [from, to] = meeting(a, b, R, hull)?.map(|t| [0, 1].map(|i| a[i] + (b[i] - a[i]) * t));
    let c = cover(surface, supports, from, to, R);
    let want = expected(from, to, R);
    assert!(
        (c.area - want).abs() < 1e-8,
        "{from:?} -> {to:?}: {c:?}, expected {want}"
    );
    (f64::from(top_y) > c.lo && f64::from(bottom_y) < c.hi + HEIGHT).then_some(c)
}

/// The first fixed solid in the way of the leg. The timber and the bank are
/// walked on, their tops are the floor itself.
pub(super) fn obstacle(s: &Scene, supports: &[SupportId], leg: [Xz; 2]) -> Option<String> {
    for item in &s.quay.solids {
        if matches!(item.lid, Lid::Timber { .. } | Lid::Bank(_)) {
            continue;
        }
        let hull: Vec<_> = item.footprint.outline().map(|p| p.map(f64::from)).collect();
        let y = [item.bottom_y, item.top_y];
        if let Some(floor) = obstruction(&s.surface, supports, leg, &hull, y) {
            return Some(format!("{:?} {y:?} over {floor:?}", item.part));
        }
    }
    for wall in &s.wall.solids {
        let y = [wall.bottom_y, wall.top_y];
        if let Some(floor) = obstruction(&s.surface, supports, leg, &wall.footprint, y) {
            return Some(format!("{:?} {y:?} over {floor:?}", wall.part));
        }
    }
    None
}

pub(super) fn carried(s: &Scene, wood: SupportId, path: &[Xz]) {
    let supports = [wood, LAND];
    for pair in path.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let c = cover(&s.surface, &supports, a, b, R);
        let want = expected(a, b, R);
        assert!(
            (c.area - want).abs() < 1e-8,
            "{a:?} -> {b:?}: {c:?}, expected {want}"
        );
        assert!(
            c.lo >= 0. && c.hi <= 1. && c.hi - c.lo < 0.5,
            "{a:?} -> {b:?} {c:?}"
        );
        for (i, p) in footprints().iter().enumerate() {
            assert!(
                contact(a, b, R, p).is_none(),
                "old footprint {i}: {a:?} -> {b:?}"
            );
        }
        if let Some(solid) = obstacle(s, &supports, [a, b]) {
            panic!("{solid}: {a:?} -> {b:?}");
        }
    }
}
