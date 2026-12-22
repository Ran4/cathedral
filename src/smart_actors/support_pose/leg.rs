//! Reach and the two-bone solution live in unscaled pelvis space. World
//! vertical, the floor normal and the vector to a sole transform differently.

use super::{DQuat, DVec3, Fault, Stance};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Leg {
    pub hip: DVec3,
    /// Existing absolute thigh rotation in the pelvis, including rest splay.
    pub thigh: DQuat,
    pub upper: f64,
    pub lower: f64,
    /// Narrow these for an existing gait, e.g. equal values for a stiff knee.
    pub min_reach: f64,
    pub max_reach: f64,
}

impl Leg {
    pub(crate) fn new(hip: DVec3, thigh: DQuat, upper: f64, lower: f64) -> Self {
        Self {
            hip,
            thigh,
            upper,
            lower,
            min_reach: (upper - lower).abs(),
            max_reach: upper + lower,
        }
    }

    fn valid(self) -> bool {
        self.hip.is_finite()
            && self.thigh.is_normalized()
            && self.upper.is_finite()
            && self.upper > 0.0
            && self.lower.is_finite()
            && self.lower > 0.0
            && self.min_reach >= (self.upper - self.lower).abs()
            && self.min_reach <= self.max_reach
            && self.max_reach <= self.upper + self.lower
            && self.max_reach.is_finite()
    }
}

/// World metres down from the supplied pelvis. Negative values raise it.
/// The host can intersect this with tighter clearance or grip constraints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DropRange {
    pub min: f64,
    pub max: f64,
}

impl DropRange {
    pub(crate) fn intersection(self, other: Self) -> Option<Self> {
        let min = self.min.max(other.min);
        let max = self.max.min(other.max);
        (min <= max).then_some(Self { min, max })
    }

    pub(crate) fn nearest(self) -> f64 {
        0.0_f64.clamp(self.min, self.max)
    }
}

/// Absolute joint-local rotations. The existing rest/delta writer removes
/// the rest rotation once, as in the limp solver. A peg has no visible boot.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rotations {
    pub thigh: DQuat,
    pub shin: DQuat,
    pub foot: DQuat,
}

pub(super) struct Frame {
    pub root: DVec3,
    pub yaw: DQuat,
    pub origin: DVec3,
    pub rotation: DQuat,
    pub scale: DVec3,
}

impl Frame {
    pub fn new<S>(root: DVec3, yaw: f64, stance: &Stance<S>) -> Option<Self> {
        if !stance.translation.is_finite()
            || !stance.rotation.is_normalized()
            || !stance.scale.is_finite()
            || stance.scale.min_element() <= 0.0
        {
            return None;
        }
        let yaw = DQuat::from_rotation_y(yaw);
        Some(Self {
            root,
            yaw,
            origin: root + yaw * stance.translation,
            rotation: yaw * stance.rotation.normalize(),
            scale: stance.scale,
        })
    }

    pub fn vector(&self, v: DVec3) -> DVec3 {
        self.rotation * (self.scale * v)
    }

    pub fn inverse_vector(&self, v: DVec3) -> DVec3 {
        (self.rotation.conjugate() * v) / self.scale
    }

    pub fn point(&self, v: DVec3) -> DVec3 {
        self.origin + self.vector(v)
    }

    pub fn inverse_point(&self, v: DVec3) -> DVec3 {
        self.inverse_vector(v - self.origin)
    }

    pub fn inverse_normal(&self, n: DVec3) -> Option<DVec3> {
        (self.scale * (self.rotation.conjugate() * n)).try_normalize()
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Fit {
    leg: Leg,
    to: DVec3,
    up: DVec3,
    boot: DQuat,
}

impl Fit {
    pub fn new(
        frame: &Frame,
        leg: Leg,
        ankle: DVec3,
        boot: DQuat,
    ) -> Result<(Self, DropRange), Fault> {
        if !leg.valid() || !ankle.is_finite() || !boot.is_normalized() {
            return Err(Fault::InvalidInput);
        }
        let to = ankle - leg.hip;
        let up = frame.inverse_vector(DVec3::Y);
        // Lowering the pelvis by d leaves the target fixed, changing the
        // unscaled hip-to-ankle vector to to + d*up. Intersect that line
        // with both reach spheres, retaining the lower half of the stroke.
        let a = up.length_squared();
        let mid = -to.dot(up) / a;
        let across = (to + mid * up).length_squared();
        if !mid.is_finite() || !across.is_finite() || !a.is_finite() || a <= 0.0 {
            return Err(Fault::InvalidInput);
        }
        if across > leg.max_reach.powi(2) {
            return Err(Fault::OutOfReach {
                across_m: across.sqrt(),
                maximum_m: leg.max_reach,
            });
        }
        let limit = |radius: f64| mid - ((radius * radius - across).max(0.0) / a).sqrt();
        let reach = DropRange {
            min: limit(leg.max_reach),
            max: limit(leg.min_reach),
        };
        if !reach.min.is_finite() || !reach.max.is_finite() {
            return Err(Fault::InvalidInput);
        }
        Ok((Self { leg, to, up, boot }, reach))
    }

    pub fn rotations(&self, drop_m: f64, reach: DropRange) -> Option<Rotations> {
        if !(reach.min..=reach.max).contains(&drop_m) {
            return None;
        }
        let leg = self.leg;
        let target = self.to + drop_m * self.up;
        let cosine = (target.length_squared() - leg.upper.powi(2) - leg.lower.powi(2))
            / (2.0 * leg.upper * leg.lower);
        let shin = DQuat::from_rotation_x(-cosine.clamp(-1.0, 1.0).acos());
        // Preserve the animated bend plane. For an already reachable,
        // unmodified swing the correction to the original thigh is identity.
        let rest = leg.thigh.normalize();
        let bent = rest * (DVec3::NEG_Y * leg.upper + shin * (DVec3::NEG_Y * leg.lower));
        let thigh = DQuat::from_rotation_arc(bent.try_normalize()?, target.try_normalize()?) * rest;
        let foot = (thigh * shin).conjugate() * self.boot;
        Some(Rotations { thigh, shin, foot })
    }
}
