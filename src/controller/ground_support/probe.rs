//! Pure queries against the same expanded volumes as the movement sweep.
//! Saved XYZ is never a starting guess for a depenetration or a floor search.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(in crate::controller) struct Standing {
    pub footing: Footing,
    /// Unexpanded top and the corresponding centre after f32 rounding.
    pub ground_y: f32,
    pub body_y: f32,
    /// Nearest physical underside over any part of the footprint.
    pub ceiling: Option<(f32, Source)>,
}

/// The closed contact interval and the open centre interval directly above
/// it. A missing upper bound means no overhead obstacle in this scene.
#[derive(Clone, Copy, Debug)]
pub(in crate::controller) struct Column {
    pub standing: Standing,
    pub contact_min: f32,
    pub contact_max: f32,
    pub below: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::controller) enum Location {
    Contact(Column),
    Air { column: Column, fall_m: f64 },
}

/// Check the actual body, including a flying body, with no support exemption.
/// The host must first establish map identity and coverage of the footprint.
/// This does not infer a walkable surface or permission to change support.
pub(in crate::controller) fn clearance(
    scene: &Scene<'_>,
    at: Vec3,
    scratch: &mut Scratch,
) -> Result<(), Fault> {
    let area = read(scene, at, scratch)?;
    area.check(at.y, None)
}

/// Frozen and stored poses. The first physical floor below the actual XYZ
/// must itself be eligible. A hint cannot look through an intervening solid.
pub(in crate::controller) fn locate(
    scene: &Scene<'_>,
    at: Vec3,
    support: Option<SupportId>,
    scratch: &mut Scratch,
) -> Result<Location, Fault> {
    let area = read(scene, at, scratch)?;
    let floor = area
        .spans()
        .filter(|s| s.hi <= at.y.next_up())
        .map(|s| s.hi)
        .max_by(f32::total_cmp);
    let Some(y) = floor else {
        area.check(at.y, None)?;
        return Err(Fault::MissingSupport);
    };
    let carrier = area.select(y, support, None);
    // Report a real obstruction before a missing or mismatched floor.
    area.check(at.y, carrier.as_ref().ok().copied())?;
    let carrier = carrier?;
    let column = area.describe(carrier)?;
    if at.y >= column.contact_min && at.y <= column.contact_max {
        return Ok(Location::Contact(column));
    }
    if let Some((_, source)) = column.standing.ceiling
        && column.below.is_some_and(|limit| at.y >= limit)
    {
        return Err(Fault::BlockedInterval(source));
    }
    if at.y <= column.contact_max {
        return Err(Fault::Occupied(carrier.source));
    }
    let fall_m = f64::from(at.y) - f64::from(column.standing.body_y);
    Ok(Location::Air { column, fall_m })
}

/// Target lookup BEFORE computing target Y. Only an explicitly corresponding
/// support may be queried. The source Y is deliberately absent. Check the
/// actual proposed XYZ again with locate after the host has projected it.
pub(in crate::controller) fn column(
    scene: &Scene<'_>,
    xz: Vec2,
    support: SupportId,
    scratch: &mut Scratch,
) -> Result<Column, Fault> {
    let area = read(scene, Vec3::new(xz.x, 0., xz.y), scratch)?;
    let carrier = area.named(support)?.ok_or(Fault::MissingSupport)?;
    area.describe(carrier)
}

/// Contact only. Absence of contact is no evidence about flight or free fall.
pub(in crate::controller) fn probe(
    scene: &Scene<'_>,
    at: Vec3,
    support: Option<SupportId>,
    scratch: &mut Scratch,
) -> Result<Option<Standing>, Fault> {
    prepare(scene, at, scratch)?;
    standing(scratch, Some(at.y), support, None)
}

/// Explicit placement on one named layer. This never runs as an end-of-tick
/// height correction. On a staircase its highest overlapping tread bears.
pub(in crate::controller) fn bearing(
    scene: &Scene<'_>,
    xz: Vec2,
    support: SupportId,
    scratch: &mut Scratch,
) -> Result<Option<Standing>, Fault> {
    prepare(scene, Vec3::new(xz.x, 0., xz.y), scratch)?;
    standing(scratch, None, Some(support), None)
}

fn prepare(scene: &Scene<'_>, at: Vec3, scratch: &mut Scratch) -> Result<(), Fault> {
    scene.validate(at, Vec3::ZERO)?;
    scratch.stats = Stats::default();
    scratch.prepare(scene, at, Vec3::ZERO);
    Ok(())
}

fn read<'a>(scene: &Scene<'_>, at: Vec3, scratch: &'a mut Scratch) -> Result<Footprint<'a>, Fault> {
    prepare(scene, at, scratch)?;
    Ok(Footprint {
        spans: &scratch.stationary,
        require_below: true,
    })
}

/// Requires a stationary prepare. All XZ overlaps are strict and stationary
/// at this point, including the ones that did not emit a walkable piece.
pub(super) fn standing(
    scratch: &Scratch,
    pose_y: Option<f32>,
    support: Option<SupportId>,
    prefer: Option<Face>,
) -> Result<Option<Standing>, Fault> {
    let area = Footprint {
        spans: &scratch.stationary,
        require_below: false,
    };
    let carrier = if let Some(y) = pose_y {
        let height = area
            .spans()
            .filter(|s| s.hi >= y.next_down() && s.hi <= y.next_up())
            .filter(|s| {
                s.foot
                    .is_some_and(|f| support.is_none_or(|id| id == f.support))
            })
            .map(|s| s.hi)
            .max_by(f32::total_cmp);
        let hit = height
            .map(|h| area.select(h, support, prefer))
            .transpose()?;
        area.check(y, hit)?;
        if hit.is_none()
            && let Some(key) = area.spans().find_map(|s| match s.source {
                Source::Solid(key, _) if s.foot.is_none() && s.hi == y => Some(key),
                _ => None,
            })
        {
            return Err(Fault::UnboundTop(key));
        }
        hit
    } else {
        area.named(support.ok_or(Fault::MissingSupport)?)?
    };
    let Some(span) = carrier else { return Ok(None) };
    let result = area.describe(span)?;
    if pose_y.is_some_and(|y| y < result.contact_min || y > result.contact_max) {
        return Err(Fault::Occupied(span.source));
    }
    Ok(Some(result.standing))
}

#[derive(Clone, Copy)]
pub(super) struct Span {
    pub source: Source,
    /// Rounded into an oblique side. It can bear a body but not enclose one.
    only_rounded: bool,
    unknown_below: bool,
    foot: Option<Footing>,
    lo: f32,
    hi: f32,
    underside: f32,
    ground: f32,
}

impl Span {
    pub fn contains(self, y: f32) -> bool {
        !self.only_rounded && self.covers(y)
    }

    fn covers(self, y: f32) -> bool {
        self.lo < y && y < self.hi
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
                let (underside, ground) = solid.caps();
                Some(Span {
                    source: scene.source(key),
                    only_rounded: solid.only_rounded(xz),
                    unknown_below: false,
                    foot: scene.solid_footing(key),
                    lo,
                    hi,
                    underside,
                    ground,
                })
            }));
        self.stationary.extend(self.bands.iter().map(|band| {
            let e = f64::from(expansion().y);
            let lo = band.lower(0.);
            let hi = band.upper(0.);
            Span {
                source: band.source,
                only_rounded: false,
                unknown_below: matches!(band.source, Source::Surface(id) if scene.bindings.below.get(id as usize).is_none()),
                foot: band.footing(scene),
                lo: lo as f32,
                hi: hi as f32,
                underside: (lo + e) as f32,
                ground: (hi - e) as f32,
            }
        }));
    }
}

struct Footprint<'a> {
    spans: &'a [Span],
    require_below: bool,
}

impl Footprint<'_> {
    fn spans(&self) -> impl Iterator<Item = Span> + '_ {
        self.spans.iter().copied()
    }

    fn check(&self, y: f32, carrier: Option<Span>) -> Result<(), Fault> {
        for s in self.spans() {
            if s.contains(y) && !carrier.is_some_and(|c| y == c.hi.next_down() && s.same_top(c)) {
                return Err(Fault::Occupied(s.source));
            }
            if self.require_below
                && s.lo >= y
                && let Source::Surface(id) = s.source
                && s.unknown_below
            {
                return Err(Fault::UnknownUnderside(id));
            }
        }
        Ok(())
    }

    /// Pick one support at an already identified physical height. Equal
    /// faces on a seam agree. No array-order choice between different ids.
    fn select(
        &self,
        y: f32,
        support: Option<SupportId>,
        prefer: Option<Face>,
    ) -> Result<Span, Fault> {
        let mut best: Option<Span> = None;
        let mut other = None;
        let mut unbound = None;
        for s in self.spans().filter(|s| s.hi == y) {
            let Some(f) = s.foot else {
                if let Source::Solid(key, _) = s.source {
                    unbound = Some(key);
                }
                continue;
            };
            if let Some(expected) = support
                && expected != f.support
            {
                other = Some(Fault::WrongSupport {
                    expected,
                    found: f.support,
                });
                continue;
            }
            if let Some(old) = best.and_then(|s| s.foot) {
                if old.support != f.support {
                    return Err(Fault::Ambiguous(old.support, f.support));
                }
                if Some(f.bearing) != prefer {
                    continue;
                }
            }
            best = Some(s);
        }
        best.ok_or_else(|| {
            other
                .or_else(|| unbound.map(Fault::UnboundTop))
                .unwrap_or(Fault::MissingSupport)
        })
    }

    fn named(&self, support: SupportId) -> Result<Option<Span>, Fault> {
        let candidates = || {
            self.spans()
                .filter(move |s| s.foot.is_some_and(|f| f.support == support))
        };
        let Some(y) = candidates().map(|s| s.hi).max_by(f32::total_cmp) else {
            return Ok(None);
        };
        // Lower treads hidden by higher treads cannot fit the body. Two
        // independently usable levels at this XZ require distinct host ids.
        if candidates().any(|s| s.hi < y && !self.spans().any(|other| other.covers(s.hi))) {
            return Err(Fault::Ambiguous(support, support));
        }
        self.select(y, Some(support), None).map(Some)
    }

    fn describe(&self, carrier: Span) -> Result<Column, Fault> {
        let y = carrier.hi;
        self.check(y, None)?;
        let mut roof: Option<Span> = None;
        let mut contact_min = y.next_down();
        for s in self.spans() {
            if s.lo >= y && roof.is_none_or(|r| s.lo < r.lo) {
                roof = Some(s);
            }
            // The five one-bit negative legacy residuals are relative to
            // the bearing top only. Do not forgive a second obstacle, a
            // different tread, or even one bit of horizontal penetration.
            if !s.same_top(carrier) && (s.contains(contact_min) || s.hi == contact_min) {
                contact_min = y;
            }
        }
        let below = roof.map(|s| s.lo);
        let standing = Standing {
            footing: carrier.foot.ok_or(Fault::MissingSupport)?,
            ground_y: carrier.ground,
            body_y: y,
            ceiling: roof.map(|s| (s.underside, s.source)),
        };
        Ok(Column {
            standing,
            contact_min,
            contact_max: y.next_up().min(below.unwrap_or(f32::MAX)),
            below,
        })
    }
}
