//! Pure queries against the same expanded volumes as the movement sweep.
//! Saved XYZ is never a starting guess for a depenetration or a floor search.
use super::*;

#[cfg(test)]
pub(super) mod ask;

#[derive(Clone, Copy, Debug)]
pub(super) struct Standing {
    pub footing: Footing,
    /// The centre of a body at rest there, after f32 rounding.
    pub body_y: f32,
}

/// Check the actual body, including a flying body, with no support exemption.
/// The host must first establish map identity and coverage of the footprint.
/// This does not infer a walkable surface or permission to change support.
pub(in crate::controller) fn clearance(
    scene: &Scene<'_>,
    at: Vec3,
    scratch: &mut Scratch,
) -> Result<(), Fault> {
    scene.validate(at, Vec3::ZERO)?;
    scratch.prepare(scene, at, Vec3::ZERO);
    check(&scratch.stationary, at.y, None)
}

/// Whether a body with its centre at `y` rests on this support. Absence of
/// contact is no evidence about flight or free fall.
///
/// Requires a stationary prepare. All XZ overlaps are strict and stationary
/// at this point, including the ones that did not emit a walkable piece.
pub(super) fn standing(
    scratch: &Scratch,
    y: f32,
    support: SupportId,
    prefer: Option<Face>,
) -> Result<Option<Standing>, Fault> {
    let spans = &scratch.stationary;
    let own = spans.iter().filter_map(|s| {
        let foot = s.foot.filter(|f| f.support == support)?;
        Some((s, foot))
    });
    let near = y.next_down()..=y.next_up();
    let tops = own.clone().map(|(s, _)| s.hi);
    let top = tops.filter(|hi| near.contains(hi)).max_by(f32::total_cmp);
    // Equal faces on a seam agree.
    let carrier = top.and_then(|top| {
        let mut here = own.filter(|(s, _)| s.hi == top);
        let first = here.clone().next();
        here.find(|(_, foot)| Some(foot.bearing) == prefer)
            .or(first)
    });
    check(spans, y, carrier.map(|(s, _)| s))?;
    let Some((carrier, footing)) = carrier else {
        let unbound = spans.iter().find_map(|s| match s.source {
            Source::Solid(key, _) if s.foot.is_none() && s.hi == y => Some(key),
            _ => None,
        });
        return unbound.map_or(Ok(None), |key| Err(Fault::UnboundTop(key)));
    };

    let top = carrier.hi;
    check(spans, top, None)?;
    // The five one-bit negative legacy residuals are relative to the bearing
    // top only. Do not forgive a second obstacle, a different tread, or even
    // one bit of horizontal penetration.
    let below = top.next_down();
    let another = |s: &Span| !s.same_top(*carrier) && (s.contains(below) || s.hi == below);
    let least = if spans.iter().any(another) {
        top
    } else {
        below
    };
    let roofs = spans.iter().map(|s| s.lo).filter(|lo| *lo >= top);
    let most = roofs.fold(top.next_up(), f32::min);
    if y < least || y > most {
        return Err(Fault::Occupied(carrier.source));
    }
    Ok(Some(Standing {
        footing,
        body_y: top,
    }))
}

/// Nothing encloses a body with its centre there. One that rests a bit too low
/// on its bearing top is not in it.
fn check(spans: &[Span], y: f32, carrier: Option<&Span>) -> Result<(), Fault> {
    let rests = |s: &Span| carrier.is_some_and(|c| y == c.hi.next_down() && s.same_top(*c));
    let mut around = spans.iter().filter(|s| s.contains(y));
    around
        .find(|s| !rests(s))
        .map_or(Ok(()), |s| Err(Fault::Occupied(s.source)))
}

#[derive(Clone, Copy)]
pub(super) struct Span {
    pub source: Source,
    /// Rounded into an oblique side. It can bear a body but not enclose one.
    only_rounded: bool,
    foot: Option<Footing>,
    lo: f32,
    hi: f32,
}

impl Span {
    pub fn contains(self, y: f32) -> bool {
        !self.only_rounded && self.lo < y && y < self.hi
    }

    fn same_top(self, other: Self) -> bool {
        self.hi == other.hi
            && (self.source == other.source
                || matches!(
                    (self.source, other.source),
                    (Source::Surface(_), Source::Surface(_))
                ) && self.foot.map(|f| f.support) == other.foot.map(|f| f.support))
    }
}

impl Scratch {
    // Clip each candidate once per stationary request. Identity, occupancy,
    // roof and air checks all read this same local slice.
    pub(super) fn collect_spans(&mut self, scene: &Scene<'_>, xz: Vec2) {
        self.stationary
            .extend(self.solids.iter().filter_map(|&key| {
                let solid = scene.solid(key);
                solid.interval(xz, Vec2::ZERO)?;
                let (lo, hi) = solid.vertical();
                Some(Span {
                    source: scene.source(key),
                    only_rounded: solid.only_rounded(xz),
                    foot: scene.solid_footing(key),
                    lo,
                    hi,
                })
            }));
        self.stationary.extend(self.bands.iter().map(|band| Span {
            source: band.source(),
            only_rounded: false,
            foot: Some(scene.street_footing(band.id)),
            lo: band.lower(0.) as f32,
            hi: band.upper(0.) as f32,
        }));
    }
}
