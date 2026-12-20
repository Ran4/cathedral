//! A stationary occupancy test is deliberately independent of the legacy
//! parallel sweep. A one-ULP overlap is material here, even at Tallage.
use super::*;
use trace::same_height;

#[derive(Clone, Copy, Debug)]
pub(in crate::controller) struct Standing {
    pub footing: Footing,
    /// Unexpanded top and the corresponding centre after f32 rounding.
    pub ground_y: f32,
    pub body_y: f32,
    /// Nearest physical underside over any part of the footprint.
    pub ceiling: Option<(f32, Source)>,
}

/// Recover contact at the given pose without searching for another floor.
/// Pass a known support at a shared boundary. With no identity an exact
/// multi-support contact is ambiguous, not an invitation to choose by order.
pub(in crate::controller) fn probe(
    scene: &Scene<'_>,
    at: Vec3,
    support: Option<SupportId>,
    scratch: &mut Scratch,
) -> Result<Option<Standing>, Fault> {
    scene.validate(at, Vec3::ZERO)?;
    scratch.stats = Stats::default();
    scratch.prepare(scene, at, Vec3::ZERO);
    standing(scene, scratch, at.xz(), Some(at.y), support, None)
}

/// Explicit placement on one named layer. This never runs as an end-of-tick
/// height correction. On a staircase its highest overlapping tread bears.
pub(in crate::controller) fn bearing(
    scene: &Scene<'_>,
    xz: Vec2,
    support: SupportId,
    scratch: &mut Scratch,
) -> Result<Option<Standing>, Fault> {
    let at = Vec3::new(xz.x, 0., xz.y);
    scene.validate(at, Vec3::ZERO)?;
    scratch.stats = Stats::default();
    scratch.prepare(scene, at, Vec3::ZERO);
    standing(scene, scratch, xz, None, Some(support), None)
}

/// Requires a stationary prepare. All XZ overlaps are strict and stationary
/// at this point, including the ones that did not emit a walkable piece.
pub(super) fn standing(
    scene: &Scene<'_>,
    scratch: &Scratch,
    xz: Vec2,
    pose_y: Option<f32>,
    support: Option<SupportId>,
    prefer: Option<Face>,
) -> Result<Option<Standing>, Fault> {
    let mut best: Option<(Footing, f32, f32)> = None;
    let mut consider = |foot: Footing, y: f32, ground: f32| -> Result<(), Fault> {
        if support.is_some_and(|s| s != foot.support)
            || pose_y.is_some_and(|body| !same_height(f64::from(body), f64::from(y)))
        {
            return Ok(());
        }
        if let Some((old, height, _)) = best {
            if old.support != foot.support {
                return Err(Fault::Ambiguous(old.support, foot.support));
            }
            if height > y || (height == y && prefer != Some(foot.bearing)) {
                return Ok(());
            }
        }
        best = Some((foot, y, ground));
        Ok(())
    };
    for band in &scratch.bands {
        let top = band.upper(0.);
        let face = &scene.street.triangles()[band.id as usize];
        consider(
            Footing {
                support: face.support,
                bearing: Face::Triangle(band.id),
                via: None,
            },
            top as f32,
            (top - f64::from(expansion().y)) as f32,
        )?;
    }
    for &key in &scratch.solids {
        let solid = scene.solid(key);
        if solid.interval(xz, Vec2::ZERO).is_none() {
            continue;
        }
        if let Some(foot) = scene.solid_footing(key) {
            consider(foot, solid.vertical().1, solid.caps().1)?;
        } else if pose_y == Some(solid.vertical().1) {
            return Err(Fault::UnboundTop(key));
        }
    }

    let Some(y) = pose_y.or_else(|| best.map(|s| s.1)) else {
        return Ok(None);
    };
    let mut ceiling: Option<(f32, Source)> = None;
    let mut check = |lo: f32, hi: f32, underside: f32, source: Source| -> Result<(), Fault> {
        if lo < y && y < hi {
            return Err(Fault::Occupied(source));
        }
        if lo >= y && ceiling.is_none_or(|(h, _)| underside < h) {
            ceiling = Some((underside, source));
        }
        Ok(())
    };
    for &key in &scratch.solids {
        let solid = scene.solid(key);
        if solid.interval(xz, Vec2::ZERO).is_some() {
            let (lo, hi) = solid.vertical();
            check(lo, hi, solid.caps().0, scene.source(key))?;
        }
    }
    for band in &scratch.bands {
        let lo = band.lower(0.);
        check(
            lo as f32,
            band.upper(0.) as f32,
            (lo + f64::from(expansion().y)) as f32,
            Source::Surface(band.id),
        )?;
    }
    Ok(best.map(|(footing, body_y, ground_y)| Standing {
        footing,
        ground_y,
        body_y,
        ceiling,
    }))
}
