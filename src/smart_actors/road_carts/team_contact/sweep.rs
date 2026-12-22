//! Continuous checks for two supplied motions. Test the 15 separating axes
//! at an instant. A separating direction remains a witness over an interval
//! if its gap exceeds a bound on the travel of every corner. Subdivide only
//! unresolved intervals. Running out of precision or budget is never clear.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Clearance {
    Clear,
    Possible,
    Overlap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SweepFault {
    InvalidBox,
    InvalidMotion,
    DifferentParts,
    AmbiguousTurn,
}

/// One continuous time interval. Pivot translates linearly. Orientation
/// follows the short arc and local offsets and half sizes interpolate.
/// Supply every change of direction and every displayed pose separately.
/// For non-linear timing (e.g. a gate eased in real time) give a bound
/// on extra point travel or split at measured poses and bound each span.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub from: Envelope,
    pub to: Envelope,
    pub pivot: [DVec3; 2],
    pub deviation_m: f64,
}

impl Motion {
    pub fn fixed(e: Envelope) -> Self {
        Self::between(e, e)
    }

    pub fn between(from: Envelope, to: Envelope) -> Self {
        Self {
            from,
            to,
            pivot: [from.frame.origin, to.frame.origin],
            deviation_m: 0.,
        }
    }

    /// Use the actual hinges for moving leaves, even for the outer plank.
    pub fn about(mut self, pivot: [DVec3; 2]) -> Self {
        self.pivot = pivot;
        self
    }

    fn offsets(self) -> [DVec3; 2] {
        [
            self.from.frame.rotation.conjugate() * (self.from.frame.origin - self.pivot[0]),
            self.to.frame.rotation.conjugate() * (self.to.frame.origin - self.pivot[1]),
        ]
    }

    fn radius(self) -> f64 {
        let [a, b] = self.offsets();
        (a.length() + self.from.half.length()).max(b.length() + self.to.half.length())
    }

    /// Conservative world interval for the host's local obstacle query.
    /// Unlike the union of endpoint boxes, this includes rotating corners.
    pub fn bounds(self) -> Result<[DVec3; 2], SweepFault> {
        self.check()?;
        let [lo, hi] = self.from.bounds();
        let [end_lo, end_hi] = self.to.bounds();
        // For each corner p(t) = pivot(t) + R(t) * offset(t), the
        // interpolation error is at most max |p''| / 8. This keeps the
        // query tight on straight runs as well as small changes of yaw.
        let (turn, change) = self.turn_and_change();
        let error = turn * (turn * self.radius() + 2. * change) / 8.;
        let roundoff = 64.
            * f64::EPSILON
            * (1. + self.radius() + self.pivot[0].length() + self.pivot[1].length());
        let margin = DVec3::splat(error + roundoff + self.deviation_m);
        let bounds = [lo.min(end_lo) - margin, hi.max(end_hi) + margin];
        if !bounds.iter().all(|p| p.is_finite()) {
            return Err(SweepFault::InvalidMotion);
        }
        Ok(bounds)
    }

    fn at(self, t: f64) -> Envelope {
        if t == 0. {
            return self.from;
        }
        if t == 1. {
            return self.to;
        }
        let [a, b] = self.offsets();
        let rotation = self
            .from
            .frame
            .rotation
            .slerp(self.to.frame.rotation, t)
            .normalize();
        let origin = self.pivot[0].lerp(self.pivot[1], t) + rotation * a.lerp(b, t);
        Envelope {
            part: self.from.part,
            frame: Frame { origin, rotation },
            half: self.from.half.lerp(self.to.half, t),
            extent: if self.from.extent == self.to.extent {
                self.from.extent
            } else {
                Extent::Bound
            },
        }
    }

    fn check(self) -> Result<(), SweepFault> {
        self.from.validate()?;
        self.to.validate()?;
        if self.from.part != self.to.part {
            return Err(SweepFault::DifferentParts);
        }
        if !self.deviation_m.is_finite()
            || self.deviation_m < 0.
            || !self.pivot.into_iter().all(|p| p.is_finite())
            || !(self.radius() + self.deviation_m).is_finite()
        {
            return Err(SweepFault::InvalidMotion);
        }
        if self.from.frame.rotation.dot(self.to.frame.rotation).abs() < 1e-12 {
            return Err(SweepFault::AmbiguousTurn);
        }
        Ok(())
    }

    fn turn_and_change(self) -> (f64, f64) {
        let [a, b] = self.offsets();
        let angle = (self.to.frame.rotation * self.from.frame.rotation.conjugate()).normalize();
        let arc = 2.
            * DVec3::new(angle.x, angle.y, angle.z)
                .length()
                .atan2(angle.w.abs());
        (arc, a.distance(b) + self.from.half.distance(self.to.half))
    }

    fn spin_travel(self) -> f64 {
        let (turn, change) = self.turn_and_change();
        turn * self.radius() + change
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub id: u64,
    pub motion: Motion,
}

#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    pub clearance: Clearance,
    pub part: Part,
    pub obstacle: u64,
    pub obstacle_part: Part,
    /// Time fraction and interval of the witness or closest checked pose.
    pub at: f64,
    pub interval: [f64; 2],
    /// Largest separating-axis gap at the witness, positive for separation.
    /// This is not a Euclidean distance or the exact minimum over time.
    pub gap_m: f64,
    /// At the same instant, lift until first contact. None if the projections
    /// miss or the other body is wholly behind the upward ray.
    pub lift_m: Option<f64>,
    /// Minimum guaranteed separation along a witness axis over all checked
    /// intervals. Only a strictly positive bound certifies clearance.
    pub lower_m: f64,
    pub samples: usize,
}

fn axes(frame: Frame) -> [DVec3; 3] {
    [frame.right(), frame.up(), -frame.forward()]
}

fn radius(axes: [DVec3; 3], half: DVec3, n: DVec3) -> f64 {
    half.x * axes[0].dot(n).abs() + half.y * axes[1].dot(n).abs() + half.z * axes[2].dot(n).abs()
}

// At a fixed time, intersect the intervals of vertical translation for
// all axes. This clips the top to the actual overlapping XZ footprint:
// a high corner beyond the eaves cannot consume headroom under the beam.
fn separation(a: Envelope, b: Envelope) -> (f64, Option<f64>) {
    let aa = axes(a.frame);
    let bb = axes(b.frame);
    let delta = b.frame.origin - a.frame.origin;
    let mut gap = f64::NEG_INFINITY;
    let (mut lower, mut upper) = (f64::NEG_INFINITY, f64::INFINITY);
    let mut axis = |n: DVec3| {
        let r = radius(aa, a.half, n) + radius(bb, b.half, n);
        let d = delta.dot(n);
        gap = gap.max(d.abs() - r);
        if n.y == 0. {
            if d.abs() > r {
                upper = f64::NEG_INFINITY;
            }
        } else {
            let from = (d - r) / n.y;
            let to = (d + r) / n.y;
            lower = lower.max(from.min(to));
            upper = upper.min(from.max(to));
        }
    };
    for n in aa.into_iter().chain(bb) {
        axis(n);
    }
    for i in aa {
        for j in bb {
            if let Some(n) = i.cross(j).try_normalize() {
                axis(n);
            }
        }
    }
    (gap, (lower <= upper && upper >= 0.).then_some(lower))
}

/// Static or moving pair. The host matches obstacles by stable identity
/// and splits on appearance, disappearance, reversal and barrier changes.
pub fn sweep(moving: Motion, obstacle: Obstacle) -> Result<Encounter, SweepFault> {
    moving.check()?;
    let other = obstacle.motion;
    other.check()?;
    let relative = (moving.pivot[1] - moving.pivot[0]) - (other.pivot[1] - other.pivot[0]);
    let speed = relative.length() + moving.spin_travel() + other.spin_travel();
    let deviation = moving.deviation_m + other.deviation_m;
    if !(speed + deviation).is_finite() {
        return Err(SweepFault::InvalidMotion);
    }
    let mut report = Encounter {
        clearance: Clearance::Clear,
        part: moving.from.part,
        obstacle: obstacle.id,
        obstacle_part: other.from.part,
        at: 0.,
        interval: [0., 0.],
        gap_m: f64::INFINITY,
        lift_m: None,
        lower_m: f64::INFINITY,
        samples: 0,
    };
    // Relative-motion bound, plus rounding protection in world space.
    let roundoff = 64.
        * f64::EPSILON
        * (1.
            + moving.radius()
            + other.radius()
            + moving.pivot[0].length()
            + moving.pivot[1].length()
            + other.pivot[0].length()
            + other.pivot[1].length());
    let sample = |t: f64, interval: [f64; 2], final_check: bool, result: &mut Encounter| {
        let a = moving.at(t);
        let b = other.at(t);
        let (gap, lift) = separation(a, b);
        let bound = gap - roundoff - speed * (interval[1] - interval[0]) * 0.5 - deviation;
        let certain = a.extent == Extent::Cuboid
            && b.extent == Extent::Cuboid
            && (deviation == 0. || t == 0. || t == 1.);
        let state = if gap < -roundoff && certain {
            Clearance::Overlap
        } else if gap <= roundoff || (final_check && bound <= 0.) {
            Clearance::Possible
        } else {
            Clearance::Clear
        };
        if state > result.clearance || (state == result.clearance && gap < result.gap_m) {
            result.clearance = state;
            result.at = t;
            result.interval = interval;
            result.gap_m = gap;
            result.lift_m = lift;
        }
        result.samples += 1;
        if bound > 0. || final_check || gap <= roundoff {
            result.lower_m = result.lower_m.min(bound);
            true
        } else {
            false
        }
    };
    if speed == 0. {
        sample(0., [0., 1.], true, &mut report);
        // A load can become present on a motionless bed at the end of
        // the interval. Keep the witnessed cuboid separate from the
        // conservative bound before the exchange.
        if moving.from.extent != moving.to.extent || other.from.extent != other.to.extent {
            sample(1., [1., 1.], true, &mut report);
        }
    } else {
        for t in [0., 1.] {
            sample(t, [t, t], false, &mut report);
        }
        // Depth-first subdivision, bounded work and no allocator on the
        // motion path. Short-circuit only when this pair has a witness.
        let mut stack = [[0., 1.]; 24];
        let mut len = 1;
        while len > 0 {
            len -= 1;
            let range = stack[len];
            let mid = (range[0] + range[1]) * 0.5;
            let final_check = len + 2 > stack.len()
                || report.samples >= 256
                || speed * (range[1] - range[0]) <= 1e-6;
            if !sample(mid, range, final_check, &mut report) {
                stack[len] = [mid, range[1]];
                stack[len + 1] = [range[0], mid];
                len += 2;
            }
        }
    }
    if !report.gap_m.is_finite() || !report.lower_m.is_finite() {
        return Err(SweepFault::InvalidMotion);
    }
    Ok(report)
}
