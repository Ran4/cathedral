//! Intersect explicit owner choices before the street is built. Keep both
//! witnesses even on a failed plan. This is a feasibility screen against
//! the sampled profile. Only fit can check the delivered contacts.

use super::{geometry::*, *};

fn include(
    range: &mut Option<DatumRange>,
    source: LimitSource,
    support: SupportId,
    xz: Xz,
    [lo, hi]: [f64; 2],
) {
    let lower = DatumBound {
        y: lo,
        source,
        support,
        xz,
    };
    let upper = DatumBound { y: hi, ..lower };
    let r = range.get_or_insert(DatumRange { lower, upper });
    if lo > r.lower.y {
        r.lower = lower;
    }
    if hi < r.upper.y {
        r.upper = upper;
    }
}

/// Survey the original boundary at most 10 cm apart. The selected trial
/// limits are comparisons on these samples, not extrema of an unknown
/// continuous function or limits on movement.
pub(super) fn survey(
    building: &str,
    endpoints: impl Iterator<Item = (Xz, Xz)>,
    mut visit: impl FnMut(Xz) -> Result<(), FoundationError>,
) -> Result<(), FoundationError> {
    for (a, b) in endpoints {
        let n = (len(sub(b, a)) / 0.10).ceil();
        if n > u32::MAX as f64 {
            return Err(FoundationError::new(building, Fault::InvalidBoundary).at(a));
        }
        let count = n as u32;
        for i in 0..=count {
            visit(lerp(a, b, f64::from(i) / n))?;
        }
    }
    Ok(())
}

pub(super) fn check(
    input: &HouseInput<'_>,
    plan: &FoundationPlan,
    ground: &mut impl FnMut(Xz) -> Result<f64, FoundationError>,
) -> Result<Option<DatumRange>, FoundationError> {
    let rules = input.limits;
    let valid_band = |[lo, hi]: [f64; 2]| finite(lo) && finite(hi) && lo <= hi;
    let invalid = || FoundationError::new(input.building, Fault::InvalidAccess);
    if rules.wall.is_some_and(|b| !valid_band(b))
        || [rules.pad_change, rules.street_grade, rules.ramp_grade]
            .into_iter()
            .flatten()
            .any(|v| !finite(v) || v < 0.)
    {
        return Err(invalid());
    }
    let mut range = None;
    if let Some([low, high]) = rules.wall {
        let base = f64::from(input.shell[0]);
        for line in &plan.boundaries {
            let Some(edge) = line.edge else { continue };
            survey(
                input.building,
                line.xz.windows(2).map(|p| (p[0], p[1])),
                |q| {
                    let raw = ground(q).map_err(|e| FoundationError {
                        boundary: Some(line.key),
                        support: Some(line.key.support),
                        edge: Some(edge),
                        solid: Some(line.solid),
                        ..e
                    })?;
                    include(
                        &mut range,
                        LimitSource::Wall(edge),
                        line.key.support,
                        q,
                        [raw - high - base, raw - low - base],
                    );
                    Ok(())
                },
            )?;
        }
    }
    for (a, pad) in input.accesses.iter().zip(&plan.pads) {
        let error = || FoundationError {
            access: Some(a.id),
            support: Some(a.support),
            ..invalid()
        };
        let q = a.stop.map_or(pad.outline[0], |p| p.xz);
        let local = match a.landing {
            Landing::Street(d) => f64::from(d.bottom + d.local_rise),
            Landing::Site {
                level: Level::Local(h),
                ..
            } => h,
            Landing::Site {
                level: Level::GroundAt(_),
                ..
            } => {
                // This platform can be constrained but cannot move the house.
                if let Some(band @ [lo, hi]) = a.allowed_y {
                    if !valid_band(band) {
                        return Err(error().at(q));
                    }
                    if !(lo..=hi).contains(&pad.world_y) {
                        return Err(FoundationError {
                            fault: Fault::ConflictingLevel,
                            ..error().at(q).values(pad.world_y.clamp(lo, hi), pad.world_y)
                        });
                    }
                }
                continue;
            }
        };
        if let Some(band @ [lo, hi]) = a.allowed_y {
            if !valid_band(band) {
                return Err(error().at(q));
            }
            include(
                &mut range,
                LimitSource::Agreed(a.id),
                a.support,
                q,
                [lo - local, hi - local],
            );
        }
        if let (Landing::Street(d), Some(change)) = (a.landing, rules.pad_change) {
            survey(input.building, edges(&pad.outline), |point| {
                let raw = ground(point).map_err(|e| FoundationError {
                    access: Some(a.id),
                    support: Some(a.support),
                    edge: Some(d.edge),
                    ..e
                })?;
                let anchor = raw - f64::from(d.bottom);
                include(
                    &mut range,
                    LimitSource::Pad(a.id),
                    a.support,
                    point,
                    [anchor - change, anchor + change],
                );
                Ok(())
            })?;
        }
        for approach in &pad.approaches {
            let grade = match approach.way {
                Way::Street => rules.street_grade,
                Way::Ramp => rules.ramp_grade,
            };
            let Some(grade) = grade else { continue };
            let delta = grade * approach.run;
            let anchor = approach.target_y - local;
            let source = LimitSource::Approach {
                access: a.id,
                node: approach.target.node,
            };
            include(
                &mut range,
                source,
                a.support,
                approach.target.xz,
                [anchor - delta, anchor + delta],
            );
        }
    }
    if let Some(r) = range {
        let chosen = plan.datum_y;
        let lo = r.lower.y;
        let hi = r.upper.y;
        if !(lo..=hi).contains(&chosen) {
            let point = if chosen < lo { r.lower } else { r.upper };
            let values = if lo > hi { [lo, hi] } else { [point.y, chosen] };
            let mut err = FoundationError {
                support: Some(point.support),
                range: Some(Box::new(r)),
                comparison: Some(values),
                ..FoundationError::new(input.building, Fault::ConflictingLevel).at(point.xz)
            };
            match point.source {
                LimitSource::Wall(edge) => {
                    err.edge = Some(edge);
                    if let Wall::Ground {
                        boundary, solid, ..
                    } = input.walls[edge]
                    {
                        err.boundary = Some(boundary);
                        err.solid = Some(solid);
                    }
                }
                LimitSource::Pad(id)
                | LimitSource::Agreed(id)
                | LimitSource::Approach { access: id, .. } => {
                    err.access = Some(id);
                    err.edge = plan
                        .pads
                        .iter()
                        .find(|p| p.id == id)
                        .and_then(|p| p.door.map(|d| d.opening.edge));
                }
            }
            return Err(err);
        }
    }
    Ok(range)
}
