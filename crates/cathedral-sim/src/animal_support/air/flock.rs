use super::super::geometry::{dot, sub, valid};
use super::super::{CurvePoint, Hit, Plane, Problem, WorldPoint, Xz};

/// Height and its time derivative in metres and metres per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Height {
    pub y: f64,
    pub rise: f64,
}

impl Height {
    fn check(self) -> Result<Self, Problem> {
        if !valid([self.y, self.rise]) {
            return Err(Problem::InvalidCurve);
        }
        Ok(self)
    }

    /// Lift an existing relative motion once, including the derivative
    /// along a smooth air reference at the current position.
    pub fn above(self, reference: Plane, xz: Xz, velocity: Xz) -> Result<Self, Problem> {
        if !reference.origin.valid() || !valid(reference.gradient) || !valid(xz) || !valid(velocity)
        {
            return Err(Problem::InvalidValue);
        }
        Self {
            y: self.y + reference.at(xz),
            rise: self.rise + dot(velocity, reference.gradient),
        }
        .check()
    }
}

/// Keep the old orbit and relative climb. The player's movement can
/// change the landing XZ until 0.85 s after the flock takes off. Its
/// weight and derivative stay zero until then. Ease into the final
/// *individual* bearing before the end of that bird's original clock.
pub fn pigeon_height<S>(
    start: Hit<S>,
    landing: Hit<S>,
    index: usize,
    elapsed_s: f64,
    relative: Height,
) -> Result<Height, Problem> {
    if index >= 12 || !elapsed_s.is_finite() || !start.at.valid() || !landing.at.valid() {
        return Err(Problem::InvalidValue);
    }
    relative.check()?;
    let delay = 0.018 * index as f64;
    let end = delay + 3.45;
    let a = start.at.world_y;
    let b = landing.at.world_y;
    if elapsed_s <= delay {
        return Ok(Height { y: a, rise: 0. });
    }
    if elapsed_s >= end {
        return Ok(Height { y: b, rise: 0. });
    }
    let span = end - 0.85;
    let t = ((elapsed_s - 0.85) / span).max(0.);
    let blend = t * t * (3. - 2. * t);
    Height {
        y: a + (b - a) * blend + relative.y,
        rise: relative.rise + (b - a) * 6. * t * (1. - t) / span,
    }
    .check()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skim {
    pub xz: Xz,
    pub velocity: Xz,
    /// Both samples already use their own smooth world references.
    pub high: Height,
    pub low: Height,
    /// The caller's existing per-bird descent weight.
    pub weight: f64,
}

/// Preserve the established lane, timing and bank. Clear the highest
/// relevant head using its solved world Y, including the slope term
/// when entering and leaving the pass. Feed the same result to rendering,
/// the clearance spans and both sounds.
pub fn swallow(input: Skim, heads: &[WorldPoint]) -> Result<CurvePoint, Problem> {
    let Skim {
        xz,
        velocity,
        high,
        low,
        weight,
    } = input;
    if !valid(xz) || !valid(velocity) || !(0. ..=1.).contains(&weight) {
        return Err(Problem::InvalidCurve);
    }
    high.check()?;
    low.check()?;
    let mut h = Height {
        y: high.y * (1. - weight) + low.y * weight,
        rise: high.rise * (1. - weight) + low.rise * weight,
    };
    for &head in heads {
        if !head.valid() {
            return Err(Problem::InvalidValue);
        }
        let away = sub(xz, head.xz);
        let distance = away[0].hypot(away[1]);
        let u = ((2.1 - distance) / 1.55).clamp(0., 1.);
        let over = u * u * (3. - 2. * u);
        let lift = head.world_y + 0.43 - low.y;
        let y = low.y + lift * over;
        if y > h.y {
            let speed = if distance == 0. {
                0.
            } else {
                dot(away, velocity) / distance
            };
            h = Height {
                y,
                rise: low.rise * (1. - over) - lift * 6. * u * (1. - u) * speed / 1.55,
            };
        }
    }
    h.check()?;
    Ok(CurvePoint {
        at: WorldPoint::new(xz, h.y),
        velocity: [velocity[0], h.rise, velocity[1]],
    })
}
