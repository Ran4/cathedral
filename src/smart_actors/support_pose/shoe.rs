//! A plant fixes the shoe's reference on the ground, including its heading.
//! The material point can roll heel -> sole -> toe without starting another
//! step. A swing has no lock and never gets pulled down to a lower floor.

use bevy::math::DMat3;

use super::{
    Contacts, DQuat, DVec2, DVec3, Fault, FootInput, FootLock, FootTarget, Load, Part, Point,
    PoseFault, RootPose, Sole, at, footprint, leg, surface, xz,
};

impl Sole {
    fn pivot(self, load: Load) -> Option<DVec3> {
        let pitch = match load {
            Load::Plant { pitch, .. } if pitch.abs() < std::f64::consts::FRAC_PI_2 => pitch,
            Load::Swing { clearance } if clearance.is_finite() && clearance >= 0.0 => 0.0,
            _ => return None,
        };
        match self {
            Self::Tip => (pitch == 0.0).then_some(DVec3::ZERO),
            Self::Boot {
                height,
                heel,
                toe,
                half_width,
            } => {
                if ![height, heel, toe, half_width]
                    .into_iter()
                    .all(|v| v.is_finite() && v > 0.0)
                {
                    return None;
                }
                let z = if pitch > 0.0 {
                    heel
                } else if pitch < 0.0 {
                    -toe
                } else {
                    0.0
                };
                Some(DVec3::new(0.0, -height, z))
            }
        }
    }

    fn envelope(self, pivot: DVec3) -> Option<([DVec3; 4], f64)> {
        let Self::Boot {
            heel,
            toe,
            half_width: w,
            height,
        } = self
        else {
            return None;
        };
        let front = -toe - pivot.z;
        let rear = heel - pivot.z;
        Some((
            [
                DVec3::new(-w, 0.0, rear),
                DVec3::new(w, 0.0, rear),
                DVec3::new(w, 0.0, front),
                DVec3::new(-w, 0.0, front),
            ],
            height,
        ))
    }
}

fn flat_rotation(frame: &leg::Frame, normal: DVec3, back: DVec2) -> Option<DQuat> {
    // Match the planted azimuth in world XZ. A tangent transforms as a
    // vector, whereas the plane normal transforms by the transpose.
    let up = frame.inverse_normal(normal)?;
    let tangent = at(back, -xz(normal).dot(back) / normal.y);
    let z = frame.inverse_vector(tangent).try_normalize()?;
    let x = up.cross(z).try_normalize()?;
    Some(DQuat::from_mat3(&DMat3::from_cols(x, up, x.cross(up))).normalize())
}

pub(super) fn plan<S: Copy + Eq, L: Copy + Eq>(
    root: &RootPose<S, L>,
    floor: Point<S>,
    frame: &leg::Frame,
    part: Part,
    foot: &FootInput<S>,
    contacts: &impl Contacts<S, L>,
) -> Result<FootTarget<S>, PoseFault<S, L>> {
    let fault = |pos: DVec2, reason| PoseFault {
        part,
        xz: pos.to_array(),
        support: Some(foot.support),
        link: root.join.map(|j| j.link),
        reason,
    };
    let invalid = || fault(xz(frame.root), Fault::InvalidInput);
    if !foot.ankle.is_finite() || !foot.rotation.is_normalized() {
        return Err(invalid());
    }
    let pivot = foot.sole.pivot(foot.load).ok_or_else(invalid)?;
    let rotation = foot.rotation.normalize();
    let raw = frame.point(foot.ankle + rotation * pivot);
    if !raw.is_finite() {
        return Err(invalid());
    }
    let reuse = match foot.load {
        Load::Plant { id, .. } => foot.previous.filter(|lock| lock.id == id),
        Load::Swing { .. } => None,
    };
    if reuse
        .is_some_and(|p| p.part != part || p.support != foot.support || p.revision != root.revision)
    {
        return Err(fault(xz(raw), Fault::StaleLock));
    }
    let pos = match (reuse, foot.load, foot.plant_xz) {
        (Some(p), _, _) => p.centre + p.back * pivot.z,
        (None, Load::Plant { .. }, Some([x, z])) => {
            xz(frame.root + frame.yaw * DVec3::new(x, 0.0, z))
        }
        _ => xz(raw),
    };
    if !pos.is_finite() {
        return Err(invalid());
    }
    if foot.support != floor.support {
        let join = root
            .join
            .filter(|j| j.opposite(floor.support) == Some(foot.support))
            .ok_or_else(|| fault(pos, Fault::WrongSupport))?;
        // Even a stale plant after a teleport must not turn a local slot
        // lookup into a city-wide bounds query. This is a conservative lower
        // bound before the exact unscaled sphere intersection.
        let across = xz(frame.point(foot.leg.hip)).distance(pos) / frame.scale.max_element()
            - pivot.length();
        if across > foot.leg.max_reach {
            return Err(fault(
                pos,
                Fault::OutOfReach {
                    across_m: across,
                    maximum_m: foot.leg.max_reach,
                },
            ));
        }
        // A trailing plant on the departure side is not a request to walk
        // back. Test the segment in the order of the already approved motion.
        let across = if floor.support == join.from {
            join.spans(xz(floor.world), pos, contacts)
        } else {
            join.spans(pos, xz(floor.world), contacts)
        };
        if !across {
            return Err(fault(pos, Fault::BlockedCrossing));
        }
    }
    let ground = surface::sample(foot.support, pos, contacts).map_err(|why| fault(pos, why))?;

    let (boot, lock, reference, clearance) = match foot.load {
        Load::Swing { clearance } => (rotation, None, raw, clearance),
        Load::Plant { id, pitch } => {
            let (boot, back) = if foot.sole == Sole::Tip {
                (rotation, DVec2::ZERO)
            } else {
                let heading =
                    reuse.map_or_else(|| xz(frame.vector(rotation * DVec3::Z)), |l| l.back);
                let flat = flat_rotation(frame, ground.normal, heading).ok_or_else(invalid)?;
                (
                    flat * DQuat::from_rotation_x(pitch),
                    xz(frame.vector(flat * DVec3::Z)),
                )
            };
            let lock = reuse.unwrap_or(FootLock {
                id,
                part,
                support: foot.support,
                revision: root.revision,
                centre: pos - back * pivot.z,
                back,
            });
            (boot, Some(lock), ground.world, 0.0)
        }
    };

    let mut gap = reference.y - ground.world.y;
    let mut max_gap = gap;
    let mut min_gap = gap;
    let mut limiting = ground;
    if let Some((envelope, height)) = foot.sole.envelope(pivot) {
        let corners = envelope.map(|v| reference + frame.vector(boot * v));
        let up = frame.vector(boot * DVec3::Y);
        let span = footprint::gaps(ground, corners, up, height, root.join, contacts)
            .map_err(|why| fault(pos, why))?;
        if lock.is_some()
            && let Some(other) = span.step_min
            && other < -1.0e-9
        {
            // Moving this plant to the top would change its named support.
            return Err(fault(
                pos,
                Fault::Riser {
                    penetration_m: -other,
                },
            ));
        }
        if span.min < min_gap - 1.0e-10 {
            limiting = span.limiting;
        }
        min_gap = min_gap.min(span.min);
        max_gap = max_gap.max(span.max);
    }
    let lift = (clearance - min_gap).max(0.0);
    gap += lift;
    max_gap += lift;
    let target = reference + DVec3::Y * lift;
    let ankle = target - frame.vector(boot * pivot);
    let (fit, reach) = leg::Fit::new(frame, foot.leg, frame.inverse_point(ankle), boot)
        .map_err(|why| fault(pos, why))?;
    let unturn = frame.yaw.conjugate();
    Ok(FootTarget {
        ground,
        limiting,
        local: unturn * (target - frame.root),
        ankle_local: unturn * (ankle - frame.root),
        normal: unturn * ground.normal,
        lock,
        flat_gap: raw.y - floor.world.y,
        terrain_delta: floor.world.y - ground.world.y,
        original_xz: xz(raw).to_array(),
        gap,
        min_gap: min_gap + lift,
        max_gap,
        reach,
        fit,
    })
}
