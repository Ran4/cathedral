use super::{Problem, WorldPoint, Xyz, Xz};

pub(super) fn valid<const N: usize>(v: [f64; N]) -> bool {
    v.into_iter().all(|n| n.abs() <= f64::from(f32::MAX))
}

pub(super) fn normal(n: Xyz) -> Result<(), Problem> {
    let len2 = n[0] * n[0] + n[1] * n[1] + n[2] * n[2];
    if !valid(n) || n[1] <= 0. || (len2 - 1.).abs() > 8. * f64::from(f32::EPSILON) {
        return Err(Problem::InvalidNormal);
    }
    Ok(())
}

pub(super) fn sub(a: Xz, b: Xz) -> Xz {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn add(a: Xz, v: Xz, scale: f64) -> Xz {
    [a[0] + scale * v[0], a[1] + scale * v[1]]
}

pub(super) fn dot(a: Xz, b: Xz) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn cross(a: Xz, b: Xz) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(super) fn right([x, z]: Xz) -> Xz {
    [-z, x]
}

pub(super) fn unit(v: Xz) -> Result<Xz, Problem> {
    let len = v[0].hypot(v[1]);
    if !valid(v) || len == 0. {
        return Err(Problem::InvalidValue);
    }
    Ok([v[0] / len, v[1] / len])
}

/// Preserve the exact input endpoints, especially on a named edge.
pub(super) fn mix(a: Xz, b: Xz, t: f64) -> Xz {
    if t == 1. { b } else { add(a, sub(b, a), t) }
}

pub(super) fn blend(a: WorldPoint, b: WorldPoint, t: f64) -> WorldPoint {
    if t == 1. {
        b
    } else {
        WorldPoint::new(mix(a.xz, b.xz, t), a.world_y + (b.world_y - a.world_y) * t)
    }
}

/// Rounding allowance for evaluating the same delivered surface twice.
/// No use for gameplay ranges, movement permissions or widening a mask.
pub(super) fn same_height(a: f64, b: f64) -> bool {
    (a - b).abs() <= 128. * f64::EPSILON * a.abs().max(b.abs()).max(1.)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Axes {
    pub x: Xz,
    pub z: Xz,
}

impl Axes {
    pub fn new(forward: Xz) -> Result<Self, Problem> {
        let f = unit(forward)?;
        Ok(Self {
            x: right(f),
            z: [-f[0], -f[1]],
        })
    }

    pub fn place(self, at: WorldPoint, local: Xyz, scale: f64) -> WorldPoint {
        WorldPoint::new(
            add(
                add(at.xz, self.x, local[0] * scale),
                self.z,
                local[2] * scale,
            ),
            at.world_y + local[1] * scale,
        )
    }

    pub fn local(self, at: WorldPoint, p: WorldPoint, scale: f64) -> Xyz {
        let offset = sub(p.xz, at.xz);
        [
            dot(offset, self.x) / scale,
            (p.world_y - at.world_y) / scale,
            dot(offset, self.z) / scale,
        ]
    }
}
