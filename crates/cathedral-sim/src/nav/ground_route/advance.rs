//! One street step towards one bound queue entry. The caller supplies the
//! chosen, ordered line and owns its cursor, the clock and any retry.

use super::{Block, Kind, Leg, Pose, Scene, SupportId, WALK_Y, xz};

/// A checked prefix on the supplied surface. Internal knots are the destinations of
/// `legs[..passed_knots]` in input order. Render those turns before `pose`.
/// Unless `reached`, resume at `legs[passed_knots]` with its origin replaced
/// by `pose`. Never spend the same `walked_m` twice on a retry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Advance<S = SupportId> {
    pub pose: Pose<S>,
    pub walked_m: f64,
    /// Unspent part of this step, including any surplus at the real goal.
    pub unused_m: f64,
    /// XZ length still to walk to this goal along the selected line.
    pub remaining_m: f64,
    pub passed_knots: usize,
    pub reached: bool,
}

/// Only `Stopped` can have nonzero consumption. The failed sweep never
/// contributes distance, even when its diagnostic contains a hit fraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StepBlock<S = SupportId> {
    /// No certified starting pose. Do not repair it by projecting its XZ.
    Origin(Block),
    /// The origin is valid but no usable distance was supplied.
    Budget { pose: Pose<S> },
    /// The line cannot represent this request. Nothing was consumed.
    Plan {
        pose: Pose<S>,
        unused_m: f64,
        leg: usize,
        reason: Block,
    },
    /// `progress.passed_knots` is also the index of the failed leg.
    Stopped { progress: Advance<S>, reason: Block },
}

// Only the selected line to one queue head. No searches or obstacle scans
// past the end of the actual step. Reject disconnected or reversed inputs
// before certifying any progress.
fn bound_length<S: Copy + Eq, L: Copy>(
    current: Pose<S>,
    goal: Pose<S>,
    legs: &[Leg<S, L>],
) -> Result<f64, (usize, Block)> {
    if legs.is_empty() {
        return Err((0, Block::NoLocalRoute));
    }
    if !goal.at.is_finite() {
        return Err((legs.len() - 1, Block::NonFinite));
    }
    if goal.support != current.support {
        return Err((legs.len() - 1, Block::WrongLayer));
    }
    let mut previous = current;
    let mut total = 0.0_f64;
    for (i, leg) in legs.iter().enumerate() {
        if !leg.from.at.is_finite() || !leg.to.at.is_finite() {
            return Err((i, Block::NonFinite));
        }
        if leg.from.support != current.support
            || leg.to.support != current.support
            || matches!(leg.kind, Kind::Link(_))
        {
            return Err((i, Block::WrongLayer));
        }
        if leg.from != previous || (leg.from == goal && leg.to != goal) {
            return Err((i, Block::NoLocalRoute));
        }
        let end = total + leg.from.distance_xz(&leg.to);
        if !end.is_finite() {
            return Err((i, Block::NonFinite));
        }
        if end == total && xz(leg.from.at) != xz(leg.to.at) {
            return Err((i, Block::NoLocalRoute));
        }
        total = end;
        previous = leg.to;
    }
    if previous != goal {
        return Err((legs.len() - 1, Block::NoLocalRoute));
    }

    Ok(total)
}

impl<S: Copy + Eq, L: Copy + Eq> Scene<'_, S, L> {
    /// Spend one finite, nonnegative horizontal allowance on the current
    /// street target. Supply the actual body, exact bound target and only
    /// their remaining sublegs. The host verifies model, full coverage,
    /// route authority and local search limits before calling.
    ///
    /// Bind each knot and the goal to the finished surface in advance.
    /// This operation accepts Street and Local legs on one street support.
    /// Keep directed links in the host's separately bound crossing check.
    /// No mutation, time advance, waypoint removal or automatic reroute.
    pub fn advance(
        &self,
        current: Pose<S>,
        goal: Pose<S>,
        legs: &[Leg<S, L>],
        budget_m: f64,
    ) -> Result<Advance<S>, StepBlock<S>> {
        self.verify_start(current).map_err(StepBlock::Origin)?;
        if !budget_m.is_finite() || budget_m < 0. {
            return Err(StepBlock::Budget { pose: current });
        }

        let total = bound_length(current, goal, legs).map_err(|(leg, reason)| StepBlock::Plan {
            pose: current,
            unused_m: budget_m,
            leg,
            reason,
        })?;
        let mut progress = Advance {
            pose: current,
            walked_m: 0.,
            unused_m: budget_m,
            remaining_m: total,
            passed_knots: 0,
            reached: false,
        };
        for (i, &leg) in legs.iter().enumerate() {
            let length = leg.from.distance_xz(&leg.to);
            let end = progress.walked_m + length;
            let stop = |reason| StepBlock::Stopped { progress, reason };
            let mut step = leg;
            if end > budget_m {
                if progress.unused_m == 0. {
                    break;
                }
                let a = xz(leg.from.at);
                let b = xz(leg.to.at);
                let p = a + (b - a) / length * progress.unused_m;
                if p == a {
                    // This allowance cannot move the body even one XZ ulp.
                    break;
                }
                step.to.at.x = p.x;
                step.to.at.z = p.y;
            }
            let pose = self.check(step).map_err(stop)?;
            // A clipped endpoint may round to the exact knot in world
            // coordinates. Count it once, without starting the next leg.
            let full = xz(pose.at) == xz(leg.to.at);
            // A partial sweep must not hide a missing or stale next knot.
            let expected = if full {
                pose
            } else {
                self.pose(leg.to.support, xz(leg.to.at).to_array())
                    .map_err(stop)?
            };
            if expected != leg.to {
                return Err(stop(Block::StaleOrigin {
                    expected: expected.at,
                    actual: leg.to.at,
                }));
            }
            progress.pose = pose;
            progress.walked_m = end.min(budget_m);
            progress.unused_m = budget_m - progress.walked_m;
            progress.remaining_m = total - end + pose.distance_xz(&leg.to);
            if !full {
                break;
            }
            if i + 1 == legs.len() {
                progress.reached = true;
            } else {
                progress.passed_knots += 1;
            }
        }
        Ok(progress)
    }

    fn verify_start(&self, current: Pose<S>) -> Result<(), Block> {
        let start = self.inspect(Leg {
            from: current,
            to: current,
            kind: Kind::Street,
        })?;
        if !self.on_street(current)? {
            return Err(Block::WrongLayer);
        }
        // Use the two exact walk-height representations accepted on restore.
        // The geometric tolerance of a triangle seam is not a save tolerance.
        if current.at.y != start.pose.at.y && current.at.y - WALK_Y != start.foot_y {
            return Err(Block::StaleOrigin {
                expected: start.pose.at,
                actual: current.at,
            });
        }
        Ok(())
    }
}
