//! A line or one cubic in Bernstein form. A projected coordinate stays
//! cubic, so clearance can be checked between samples without a frame rate.

use super::geometry::{blend, valid};
use super::{Problem, WorldPoint, Xyz};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvePoint {
    pub at: WorldPoint,
    pub velocity: Xyz,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve {
    pub(super) controls: [WorldPoint; 4],
    pub(super) line: bool,
    seconds: f64,
}

impl Curve {
    fn build(controls: [WorldPoint; 4], line: bool, seconds: f64) -> Result<Self, Problem> {
        if !controls.iter().all(|p| p.valid()) || !seconds.is_finite() || seconds <= 0. {
            return Err(Problem::InvalidCurve);
        }
        Ok(Self {
            controls,
            line,
            seconds,
        })
    }

    pub fn linear(from: WorldPoint, to: WorldPoint, seconds: f64) -> Result<Self, Problem> {
        Self::build([from, from, to, to], true, seconds)
    }

    /// The two velocities are in metres per second on this time span.
    pub fn hermite(from: CurvePoint, to: CurvePoint, seconds: f64) -> Result<Self, Problem> {
        let control = |p: CurvePoint, dt: f64| {
            let at = p.at.xyz();
            WorldPoint::from_xyz(std::array::from_fn(|i| at[i] + p.velocity[i] * dt))
        };
        Self::build(
            [
                from.at,
                control(from, seconds / 3.),
                control(to, -seconds / 3.),
                to.at,
            ],
            false,
            seconds,
        )
    }

    /// The supplied peak is the lift over the chord at half time. The
    /// original 3.4 t(1-t) hen arc uses 0.85 m, a raven hop uses 0.13 m.
    pub fn arc(
        from: WorldPoint,
        to: WorldPoint,
        peak_m: f64,
        seconds: f64,
    ) -> Result<Self, Problem> {
        if peak_m < 0. {
            return Err(Problem::InvalidCurve);
        }
        let control = |t| {
            let mut p = blend(from, to, t);
            p.world_y += peak_m * (4. / 3.);
            p
        };
        Self::build(
            [from, control(1. / 3.), control(2. / 3.), to],
            false,
            seconds,
        )
    }

    pub fn reversed(mut self) -> Self {
        self.controls.reverse();
        self
    }

    pub fn duration_s(&self) -> f64 {
        self.seconds
    }

    pub(super) fn at(&self, t: f64) -> WorldPoint {
        let [a, b, c, d] = self.controls;
        if self.line {
            return blend(a, d, t);
        }
        let mid = blend(b, c, t);
        blend(
            blend(blend(a, b, t), mid, t),
            blend(mid, blend(c, d, t), t),
            t,
        )
    }

    pub fn sample(&self, fraction: f64) -> Result<CurvePoint, Problem> {
        if !(0. ..=1.).contains(&fraction) {
            return Err(Problem::InvalidCurve);
        }
        let t = fraction;
        let s = 1. - t;
        let [a, b, c, d] = self.controls.map(WorldPoint::xyz);
        let velocity = std::array::from_fn(|i| {
            if self.line {
                (d[i] - a[i]) / self.seconds
            } else {
                3. * (s * s * (b[i] - a[i]) + 2. * t * s * (c[i] - b[i]) + t * t * (d[i] - c[i]))
                    / self.seconds
            }
        });
        let at = self.at(t);
        if !valid(velocity) || !at.valid() {
            return Err(Problem::InvalidCurve);
        }
        Ok(CurvePoint { at, velocity })
    }

    pub(super) fn project(&self, f: impl Fn(WorldPoint) -> f64) -> Scalar {
        Scalar {
            p: self.controls.map(f),
            line: self.line,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Scalar {
    p: [f64; 4],
    line: bool,
}

impl Scalar {
    pub fn diff(self, other: Self) -> Self {
        Self {
            p: std::array::from_fn(|i| self.p[i] - other.p[i]),
            line: self.line,
        }
    }

    pub fn valid(self) -> bool {
        self.p.iter().all(|n| n.is_finite())
    }

    pub fn nonnegative(self) -> bool {
        self.p.iter().all(|&n| n >= 0.)
    }

    pub fn at(self, t: f64) -> f64 {
        let [a, b, c, d] = self.p;
        let s = 1. - t;
        if self.line {
            return s * a + t * d;
        }
        s * s * (s * a + 3. * t * b) + t * t * (3. * s * c + t * d)
    }

    /// Real derivative roots in the open interval. Use the other root's
    /// product formula to avoid cancellation near the end of a flight.
    pub fn extrema(self, visit: &mut impl FnMut(f64)) {
        if self.line {
            return;
        }
        let [p, q, r, s] = self.p;
        let (u, v, w) = (q - p, r - q, s - r);
        let (a, b, c) = (u - 2. * v + w, 2. * (v - u), u);
        let mut emit = |t: f64| {
            if t > 0. && t < 1. {
                visit(t);
            }
        };
        if a == 0. {
            if b != 0. {
                emit(-c / b);
            }
            return;
        }
        let disc = b * b - 4. * a * c;
        if disc < 0. {
            return;
        }
        let k = -0.5 * (b + disc.sqrt().copysign(b));
        if k == 0. {
            emit(-b / (2. * a));
        } else {
            emit(k / a);
            emit(c / k);
        }
    }

    /// Boundaries of intervals with different signs. An isolated tangency
    /// is a zero-clearance witness, not a penetration.
    pub fn roots(self, out: &mut Vec<f64>) {
        if self.p.iter().all(|&x| x >= 0.) || self.p.iter().all(|&x| x <= 0.) {
            return;
        }
        if self.line {
            out.push(self.p[0] / (self.p[0] - self.p[3]));
            return;
        }
        let mut cuts = [0., 1., 1., 1.];
        let mut n = 1;
        self.extrema(&mut |t| {
            cuts[n] = t;
            n += 1;
        });
        cuts[1..n].sort_unstable_by(f64::total_cmp);
        for pair in cuts[..=n].windows(2) {
            let (mut lo, mut hi) = (pair[0], pair[1]);
            let (x, y) = (self.at(lo), self.at(hi));
            if x == 0. {
                out.push(lo);
            }
            if y == 0. || x == 0. || (x < 0.) == (y < 0.) {
                continue;
            }
            for _ in 0..60 {
                let t = 0.5 * (lo + hi);
                if t == lo || t == hi {
                    break;
                }
                if (self.at(t) < 0.) == (x < 0.) {
                    lo = t;
                } else {
                    hi = t;
                }
            }
            out.push((lo + hi) * 0.5);
        }
    }
}
