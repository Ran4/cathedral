//! Air has no implicit walk mask. A named takeoff or landing matches an
//! actual bearing. Between them only the supplied world path and the
//! animal's volume determine clearance.

use super::clearance::{self, Span};
use super::geometry::{Axes, same_height, valid};
use super::{
    Bearing, Body, Bounds, Curve, CurvePoint, Fault, Kind, Problem, Report, SampleKey, Scratch,
    Site, Source, Space, Surface, WorldPoint, Xyz, Xz,
};

mod flock;
pub use flock::*;

/// Use Free for an intermediate knot or uninterrupted flight, Supported
/// at actual perches, takeoffs and landings. Never snap to a nearer floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End<S> {
    Free,
    Supported(Site<S>),
}

#[derive(Clone, Copy, Debug)]
pub struct Flight<'a, S> {
    pub key: SampleKey,
    pub index: usize,
    /// One actual line, parabola or cubic in world metres.
    pub curve: Curve,
    pub ends: [End<S>; 2],
    pub forward: Xz,
    /// Signed yaw range in XZ over this span, zero for fixed orientation.
    pub turn_rad: f64,
    /// Enclose the supplied phase, including wings, pitch and bank.
    pub body: Body<'a>,
    pub fraction: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct AirPoint<S> {
    pub sample: CurvePoint,
    pub ends: [Option<Bearing<S>>; 2],
    pub report: Report,
}

/// Check the entire supplied span, including the space below any raised
/// structure. For non-polynomial motions use bounded spans and include
/// their approximation error in the rig's envelope.
pub fn in_air<S: Copy + Eq>(
    input: &Flight<'_, S>,
    scene: &(impl Surface<S> + Space),
    scratch: &mut Scratch,
) -> Result<AirPoint<S>, Fault> {
    let curve = input.curve;
    let err = |why| Fault::new(input.key, curve.controls[0].xz, why).on_leg(input.index, 0.);
    input.body.validate().map_err(err)?;
    if !input.turn_rad.is_finite() {
        return Err(err(Problem::InvalidValue));
    }
    let sample = curve.sample(input.fraction).map_err(err)?;
    let mut report = Report::default();
    let mut ends = [None; 2];
    for (i, &end) in input.ends.iter().enumerate() {
        if let End::Supported(site) = end {
            let at = curve.controls[3 * i];
            let fault = |why| Fault {
                anchor: site.anchor_key(),
                ..Fault::new(input.key, at.xz, why).on_leg(input.index, i as f64)
            };
            let bearing = site.read(scene, &mut report.stats).map_err(fault)?;
            if bearing.at.xz != at.xz {
                return Err(fault(Problem::WrongAnchor));
            }
            if !same_height(bearing.at.world_y, at.world_y) {
                return Err(fault(Problem::InconsistentHeight));
            }
            ends[i] = Some(bearing);
        }
    }
    let axes = Axes::new(input.forward).map_err(err)?;
    let span = Span {
        key: input.key,
        leg: input.index,
        range: [0., 1.],
        curve,
        axes,
        turn: input.turn_rad,
    };
    clearance::check(
        span,
        &input.body,
        scene,
        &mut scratch.collision,
        &mut report,
    )?;
    report.stats.scratch_bytes = scratch.buffer_bytes();
    Ok(AirPoint {
        sample,
        ends,
        report,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HenPath {
    /// Results of the ordinary street supercover and prop exclusions.
    Street {
        mask_clear: bool,
        clear_of_props: bool,
    },
    /// The actual top of Bellstand, before applying the landing inset.
    Platform(Bounds),
}

/// Build a candidate in the host's existing escape order. An acceptable
/// destination still requires the body's [in_air] check before launch.
pub fn hen_arc<S: Copy + Eq>(
    from: Bearing<S>,
    to: Bearing<S>,
    path: HenPath,
) -> Result<Curve, Problem> {
    match (from.source, to.source, path) {
        (
            Source::Fixed {
                key: a,
                kind: Kind::Platform,
            },
            Source::Fixed {
                key: b,
                kind: Kind::Platform,
            },
            HenPath::Platform(bounds),
        ) => {
            if (a.owner, a.part) != (b.owner, b.part) || !valid(bounds.lo) || !valid(bounds.hi) {
                return Err(Problem::WrongAnchor);
            }
            for i in 0..2 {
                let (lo, hi) = (bounds.lo[i], bounds.hi[i]);
                if !(lo..=hi).contains(&from.at.xz[i])
                    || !(lo + 0.38..=hi - 0.38).contains(&to.at.xz[i])
                {
                    return Err(Problem::MissingSupport);
                }
            }
        }
        (
            Source::Fixed {
                kind: Kind::Lid, ..
            }
            | Source::Surface { .. },
            Source::Surface { .. },
            HenPath::Street {
                mask_clear,
                clear_of_props,
            },
        ) => {
            if !mask_clear {
                return Err(Problem::Masked);
            }
            if !clear_of_props {
                return Err(Problem::Clutter);
            }
        }
        _ => return Err(Problem::WrongAnchor),
    }
    Curve::arc(from.at, to.at, 0.85, 0.88)
}

/// The six existing raven landmarks with their original times. Supply
/// all six world heights including the intermediate approach, plus the
/// original local last-leg Y difference. Normalizing the lifted last leg
/// instead would also change horizontal motion on the approach.
pub fn raven_path(line: [(f64, WorldPoint); 6], local_last_dy: f64) -> Result<[Curve; 5], Problem> {
    if !valid([local_last_dy])
        || line.iter().any(|(t, p)| !t.is_finite() || !p.valid())
        || line.windows(2).any(|w| w[0].0 >= w[1].0)
    {
        return Err(Problem::InvalidCurve);
    }
    let delta = |i: usize, j: usize| -> Xyz {
        let (a, b) = (line[i].1.xyz(), line[j].1.xyz());
        std::array::from_fn(|k| b[k] - a[k])
    };
    let mut last = delta(4, 5);
    last[1] = local_last_dy;
    let length = last[0].hypot(last[1]).hypot(last[2]);
    if length == 0. {
        return Err(Problem::InvalidCurve);
    }
    let point = |i: usize| {
        let velocity = match i {
            0 => [0., 1.5, 5.],
            5 => last.map(|d| 2. * d / length),
            _ => delta(i - 1, i + 1).map(|d| d / (line[i + 1].0 - line[i - 1].0)),
        };
        CurvePoint {
            at: line[i].1,
            velocity,
        }
    };
    let arc = |i: usize| Curve::hermite(point(i), point(i + 1), line[i + 1].0 - line[i].0);
    Ok([arc(0)?, arc(1)?, arc(2)?, arc(3)?, arc(4)?])
}
