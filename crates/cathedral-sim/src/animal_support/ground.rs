//! A borrowed, already selected route. One saved target can traverse
//! several links. Neither a link nor a change of triangle consumes a tick.

use super::clearance::{self, Span};
use super::geometry::{Axes, cross, dot, mix, same_height, sub, unit, valid};
use super::{
    Body, Curve, Fault, Hit, Problem, Report, SampleKey, Scratch, Space, Surface, Xz, point,
};

mod delivery;
pub(super) use delivery::Cuts;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark<S> {
    pub support: S,
    pub xz: Xz,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    /// Continuous at the crossing.
    Ramp,
    Threshold,
    Stair,
}

/// The host resolves stable keys against the current world, including
/// the old walk mask and permissions. No resident volume is requested.
pub trait Scene<S, L>: Surface<S> + Space {
    /// The ordinary exact mask for a street, the authored extent on a
    /// separate platform. A high Y alone never waives the street test.
    fn mask_clear(&self, support: S, from: Xz, to: Xz) -> bool;

    /// True only across interior edges or a shared seam of this support.
    /// At a vertex this can require a connected fan of adjacent faces.
    fn seam(&self, support: S, from_triangle: u32, to_triangle: u32, at: Xz) -> bool;

    /// Validate the actual matched edge, XZ, direction and permission.
    /// A closed direction has no link, even when there is a physical mate.
    fn link(&self, id: L, from: S, to: S, at: Xz, travel: Xz) -> Option<Join>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing<S, L> {
    /// Fraction on the original straight XZ leg. Strictly increasing.
    pub fraction: f64,
    pub link: L,
    pub to: S,
}

#[derive(Clone, Copy, Debug)]
pub struct Leg<'a, S, L> {
    /// Index in the supplied queue, independent of graph node ids.
    pub index: usize,
    pub to: Mark<S>,
    /// Body heading for this span, not necessarily the XZ displacement.
    pub forward: Xz,
    pub crossings: &'a [Crossing<S, L>],
}

/// Permitted change of bearing for this animal in this pose, in world
/// metres. A threshold still needs a directed link and clear volume.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limits {
    pub rise_m: f64,
    pub drop_m: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Track<'a, S, L> {
    pub key: SampleKey,
    /// The current body, even if the previous goal has been consumed.
    pub start: Mark<S>,
    pub forward: Xz,
    pub legs: &'a [Leg<'a, S, L>],
    pub limits: Limits,
}

#[derive(Clone, Copy, Debug)]
pub struct Checked<'a, S, L> {
    track: Track<'a, S, L>,
    pub start: Hit<S>,
    pub end: Hit<S>,
    /// For gait and timing. Vertical lift and link count add no distance.
    pub plan_m: f64,
    pub report: Report,
}

/// Evidence for a foot on the other side of a validated crossing.
/// A nearby surface with similar height is not a transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transition<S> {
    pub(super) key: SampleKey,
    pub(super) from: S,
    pub(super) to: S,
}

impl<S: Copy + Eq, L: Copy + Eq> Checked<'_, S, L> {
    pub fn transition(&self, index: usize, crossing: usize) -> Option<Transition<S>> {
        let legs = self.track.legs;
        let i = index.checked_sub(legs.first()?.index)?;
        let leg = legs.get(i)?;
        let to = leg.crossings.get(crossing)?.to;
        let from = if crossing > 0 {
            leg.crossings[crossing - 1].to
        } else if i > 0 {
            legs[i - 1].to.support
        } else {
            self.track.start.support
        };
        Some(Transition {
            key: self.track.key,
            from,
            to,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathSample {
    pub key: SampleKey,
    pub index: usize,
    pub fraction: f64,
    /// Only affects an exact crossing, e.g. a trailing stance paw.
    pub side: Side,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPoint<S> {
    pub hit: Hit<S>,
    /// Skip precisely these crossings if continuing from the sampled pose.
    pub passed: usize,
}

/// Sample the chosen leg at its own XZ. Never interpolate height between
/// saved endpoints. The host supplies the same surface generation.
pub fn on_path<S: Copy + Eq, L: Copy + Eq>(
    checked: &Checked<'_, S, L>,
    sample: PathSample,
    surface: &impl Surface<S>,
) -> Result<PathPoint<S>, Fault> {
    let path = checked.track;
    let err =
        |why| Fault::new(sample.key, path.start.xz, why).on_leg(sample.index, sample.fraction);
    if sample.key != path.key {
        return Err(err(Problem::StaleSample));
    }
    let Some(i) = path
        .legs
        .first()
        .and_then(|leg| sample.index.checked_sub(leg.index))
    else {
        return Err(err(Problem::InvalidSequence));
    };
    let Some(leg) = path.legs.get(i) else {
        return Err(err(Problem::InvalidSequence));
    };
    if !(0. ..=1.).contains(&sample.fraction) {
        return Err(err(Problem::InvalidValue));
    }
    let from = if i == 0 {
        path.start
    } else {
        path.legs[i - 1].to
    };
    let passed = leg.crossings.partition_point(|c| {
        c.fraction < sample.fraction
            || (sample.side == Side::After && c.fraction == sample.fraction)
    });
    let support = if passed == 0 {
        from.support
    } else {
        leg.crossings[passed - 1].to
    };
    let xz = mix(from.xz, leg.to.xz, sample.fraction);
    let hit = point(surface, support, xz, &mut super::Stats::default())
        .map_err(|why| Fault { xz, ..err(why) })?;
    Ok(PathPoint { hit, passed })
}

#[derive(Clone, Copy)]
struct Motion {
    key: SampleKey,
    index: usize,
    from: Xz,
    to: Xz,
    axes: Axes,
}

impl Motion {
    fn xz(self, t: f64) -> Xz {
        mix(self.from, self.to, t)
    }

    fn fault(self, t: f64, why: Problem) -> Fault {
        Fault::new(self.key, self.xz(t), why).on_leg(self.index, t)
    }

    fn span(self, range: [f64; 2], curve: Curve) -> Span {
        Span {
            key: self.key,
            leg: self.index,
            range,
            curve,
            axes: self.axes,
            turn: 0.,
        }
    }
}

struct Walker<'a, S, L, W> {
    scene: &'a W,
    track: Track<'a, S, L>,
    body: &'a Body<'a>,
    scratch: &'a mut Scratch,
    report: Report,
    current: Hit<S>,
    forward: Xz,
}

impl<S: Copy + Eq, L: Copy + Eq, W: Scene<S, L>> Walker<'_, S, L, W> {
    fn turn(&mut self, motion: Motion, forward: Xz) -> Result<(), Fault> {
        let angle = cross(self.forward, forward).atan2(dot(self.forward, forward));
        if angle != 0. {
            let at = self.current.at;
            let curve = Curve::linear(at, at, 1.).map_err(|p| motion.fault(0., p))?;
            let axes = Axes::new(self.forward).map_err(|p| motion.fault(0., p))?;
            let span = Span {
                axes,
                turn: angle,
                ..motion.span([0., 0.], curve)
            };
            clearance::at_turn(
                span,
                self.body,
                self.scene,
                &mut self.scratch.collision,
                &mut self.report,
            )?;
        }
        self.forward = forward;
        Ok(())
    }

    fn change(&mut self, motion: Motion, c: Crossing<S, L>) -> Result<(), Fault> {
        let t = c.fraction;
        let at = motion.xz(t);
        let from = self.current.support;
        if from == c.to || motion.from == motion.to {
            return Err(motion.fault(t, Problem::InvalidLink));
        }
        self.report.stats.links += 1;
        let join = self
            .scene
            .link(c.link, from, c.to, at, sub(motion.to, motion.from))
            .ok_or_else(|| motion.fault(t, Problem::InvalidLink))?;
        let next =
            point(self.scene, c.to, at, &mut self.report.stats).map_err(|p| motion.fault(t, p))?;
        let (a, b) = (self.current.at, next.at);
        if !same_height(a.world_y, b.world_y) {
            if join == Join::Ramp {
                return Err(motion.fault(t, Problem::InconsistentHeight));
            }
            let change_m = b.world_y - a.world_y;
            let limits = self.track.limits;
            if change_m > limits.rise_m || -change_m > limits.drop_m {
                return Err(motion.fault(t, Problem::StepOutOfReach { change_m }));
            }
            // The body occupies the intermediate heights even though a
            // discontinuity adds no horizontal travel to the saved route.
            let curve = Curve::linear(a, b, 1.).map_err(|p| motion.fault(t, p))?;
            clearance::check(
                motion.span([t, t], curve),
                self.body,
                self.scene,
                &mut self.scratch.collision,
                &mut self.report,
            )?;
        }
        self.current = next;
        Ok(())
    }

    fn leg(&mut self, leg: Leg<'_, S, L>) -> Result<f64, Fault> {
        let start = self.current.at.xz;
        let error = |why| Fault::new(self.track.key, start, why).on_leg(leg.index, 0.);
        if !valid(leg.to.xz) {
            return Err(error(Problem::InvalidValue));
        }
        let forward = unit(leg.forward).map_err(error)?;
        let axes = Axes::new(forward).map_err(error)?;
        let motion = Motion {
            key: self.track.key,
            index: leg.index,
            from: start,
            to: leg.to.xz,
            axes,
        };
        self.turn(motion, forward)?;
        let mut t = 0.;
        for (i, &c) in leg.crossings.iter().enumerate() {
            if !(0. ..=1.).contains(&c.fraction) || (i > 0 && c.fraction <= t) {
                return Err(Fault {
                    crossing: Some(i),
                    ..motion.fault(t, Problem::InvalidSequence)
                });
            }
            self.piece(motion, t, c.fraction)?;
            self.change(motion, c).map_err(|f| Fault {
                crossing: Some(i),
                ..f
            })?;
            t = c.fraction;
        }
        if self.current.support != leg.to.support {
            return Err(motion.fault(t, Problem::WrongSupport));
        }
        self.piece(motion, t, 1.)?;
        let [dx, dz] = sub(motion.to, start);
        Ok(dx.hypot(dz))
    }
}

/// Check the current pose and every remaining target in order. The
/// separately saved base, leash and food state are deliberately absent.
/// Supply the animal's own dimensions and update the pose envelope when
/// checking more detailed motion against the current scene.
pub fn sweep<'a, S: Copy + Eq, L: Copy + Eq>(
    track: Track<'a, S, L>,
    body: &Body<'_>,
    scene: &impl Scene<S, L>,
    scratch: &mut Scratch,
) -> Result<Checked<'a, S, L>, Fault> {
    let error = |why| Fault::new(track.key, track.start.xz, why);
    let Limits { rise_m, drop_m } = track.limits;
    if !valid([rise_m, drop_m]) || rise_m < 0. || drop_m < 0. {
        return Err(error(Problem::InvalidValue));
    }
    body.validate().map_err(error)?;
    let forward = unit(track.forward).map_err(error)?;
    let mut report = Report::default();
    let start = point(
        scene,
        track.start.support,
        track.start.xz,
        &mut report.stats,
    )
    .map_err(error)?;
    let mut w = Walker {
        scene,
        track,
        body,
        scratch,
        report,
        current: start,
        forward,
    };
    let mut plan_m = 0.;
    if track.legs.is_empty() {
        let xz = track.start.xz;
        let motion = Motion {
            key: track.key,
            index: 0,
            from: xz,
            to: xz,
            axes: Axes::new(forward).map_err(error)?,
        };
        w.piece(motion, 0., 0.)
            .map_err(|f| Fault { leg: None, ..f })?;
    }
    for (i, &leg) in track.legs.iter().enumerate() {
        if i != 0 && track.legs[i - 1].index.checked_add(1) != Some(leg.index) {
            return Err(
                Fault::new(track.key, w.current.at.xz, Problem::InvalidSequence)
                    .on_leg(leg.index, 0.),
            );
        }
        plan_m += w.leg(leg)?;
    }
    w.report.stats.scratch_bytes = w.scratch.buffer_bytes();
    Ok(Checked {
        track,
        start,
        end: w.current,
        plan_m,
        report: w.report,
    })
}
