//! Source heights are evidence. The target surface is already final: there
//! is no extra terrain lookup, centre-line snap or absolute Y layer test.

use super::{Binding, Fault, Height, Role, Sample};
use crate::WALK_Y;

pub(super) fn validate<S>(role: Role, y: f64, sample: Sample<S>) -> Result<Binding<S>, Fault> {
    use Height::*;
    if !y.is_finite() {
        return Err(Fault::InvalidSample);
    }
    let body = y as f32;
    match (role, sample.height) {
        (Role::Player, Contact { rest, min, max }) => {
            if ![rest, min, max, body].iter().all(|n| n.is_finite()) || !(min..=max).contains(&rest)
            {
                return Err(Fault::InvalidSample);
            }
            if !(min..=max).contains(&body) {
                return Err(Fault::WrongHeight);
            }
        }
        (Role::Player, Air { rest, above, below }) => {
            if ![rest, above, below, body].iter().all(|n| n.is_finite())
                || rest > above
                || above >= below
            {
                return Err(Fault::InvalidSample);
            }
            if body <= above || body >= below {
                return Err(Fault::BlockedInterval);
            }
            return Ok(Binding::Air(sample.surface));
        }
        (Role::Body | Role::Dog, Walk { floor }) => {
            if !floor.is_finite() {
                return Err(Fault::InvalidSample);
            }
            // Account for which operand the old representation stored. This
            // never grants a tolerance in metres or exempts an elevated leg.
            if y != floor + WALK_Y && y - WALK_Y != floor {
                return Err(Fault::WrongHeight);
            }
        }
        (Role::Player | Role::Body | Role::Dog, _) => return Err(Fault::InvalidSample),
        (_, Anchor { reference }) if reference.is_finite() => {}
        _ => return Err(Fault::InvalidSample),
    }
    Ok(Binding::On(sample.surface))
}

pub(super) fn project(y: f64, source: Height, target: Height) -> Result<f64, Fault> {
    use Height::*;
    let result = match (source, target) {
        (Walk { .. }, Walk { floor }) => floor + WALK_Y,
        (Anchor { reference: from }, Anchor { reference: to }) => {
            if from == to {
                y
            } else {
                to + (y - from)
            }
        }
        (Contact { rest: from, .. }, Contact { rest: to, .. })
        | (Air { rest: from, .. }, Air { rest: to, .. }) => {
            // Keep the clearance (also the real f32 contact residual at
            // P88). Round once, onto the actual controller representation.
            if from == to {
                y
            } else {
                f64::from((f64::from(to) + (y - f64::from(from))) as f32)
            }
        }
        _ => return Err(Fault::InvalidSample),
    };
    if result.is_finite() {
        Ok(result)
    } else {
        Err(Fault::InvalidSample)
    }
}
