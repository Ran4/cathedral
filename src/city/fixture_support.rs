//! Fit an upright fixture once, after its builder has chosen the opening,
//! yaw, scale and final XZ. All lengths are in metres.
//!
//! The builder supplies the original local heights on every bind. A solved
//! house, gate or site reference is sufficient even where nobody can walk.
//! Only a named surface can answer a bearing question. Retain the frame or
//! the resolved outlets, share them between consumers and leave child poses
//! relative to their parent. Nothing here runs on a clock or mutates a pose.

mod footprint;

#[cfg(test)]
mod tests;

pub type Xz = [f64; 2];

/// Stable identity in the builder's namespace, independent of mesh order.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FixtureKey {
    pub owner: u32,
    pub part: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalPoint {
    pub xz: Xz,
    pub local_y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPoint {
    pub xz: Xz,
    pub world_y: f64,
}

/// Point on the requested support. Copy the query XZ and the final hit,
/// including its upward normal, without resampling the terrain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit<S> {
    pub support: S,
    pub triangle: u32,
    pub at: WorldPoint,
    pub normal: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle<S> {
    pub support: S,
    pub id: u32,
    /// The three delivered XYZ positions in upward winding, as drawn.
    pub vertices: [[f32; 3]; 3],
}

/// Borrow the final, non-overlapping triangulation of one support at a time.
/// Visit each face whose XZ bounds intersect the closed search box once.
/// Point queries use the surface's usual tie break at a shared edge.
pub trait Surface<S> {
    fn point_on(&self, support: S, xz: Xz) -> Option<Hit<S>>;
    fn visit_bounds(&self, support: S, lo: Xz, hi: Xz, visit: &mut dyn FnMut(Triangle<S>));
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mount<S> {
    /// One and the same reference before and after the host was placed.
    Host {
        source: FixtureKey,
        local_ref_y: f64,
        world_ref_y: f64,
    },
    On {
        support: S,
        xz: Xz,
        local_ref_y: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Footprint<'a> {
    Point(Xz),
    /// Strictly convex ring in perimeter order, either winding, no closing copy.
    Convex(&'a [Xz]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Against<'a, S> {
    Surface {
        support: S,
        footprint: Footprint<'a>,
    },
    /// A named fastening or an extremum of a solid already known to overlap
    /// in XZ. Supply the actual underside for a ceiling. The owner selects
    /// the active solids and the swept parts of a moving assembly.
    Fixed { source: FixtureKey, at: WorldPoint },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    /// Inclusive band on fixture Y minus target Y. Negative means penetration.
    /// The owner may preserve an existing separation or inset explicitly.
    Contact { min: f64, max: f64 },
    /// Free height from the target up to the bottom of the fixture.
    Above { required: f64 },
    /// Free height from the top of the fixture up to the target.
    Below { required: f64 },
}

/// One foot, pin, or free space. Split a non-convex or stepped sole into
/// individual checks. The same rigid frame applies to every piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Check<'a, S> {
    pub id: u32,
    pub local_y: f64,
    pub against: Against<'a, S>,
    pub rule: Rule,
}

/// Roles carry no interaction, animation, lighting or sound policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Visual,
    Collider,
    Pivot,
    Grip,
    Look,
    Action,
    Seat,
    Flame,
    Smoke,
    Light,
    Sound,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outlet {
    pub id: u32,
    pub role: Role,
    pub at: LocalPoint,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedOutlet {
    pub id: u32,
    pub role: Role,
    pub at: WorldPoint,
}

#[derive(Clone, Copy, Debug)]
pub struct FixtureInput<'a, S> {
    pub key: FixtureKey,
    pub mount: Mount<S>,
    /// Required for the primary host and any secondary fixed contact.
    /// An obstacle can restrict free space without being a permitted host.
    pub allowed_hosts: &'a [FixtureKey],
    pub checks: &'a [Check<'a, S>],
    /// Unique IDs within this fixture. Many consumers can reuse one outlet.
    pub outlets: &'a [Outlet],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub key: FixtureKey,
    dy: f64,
}

impl Frame {
    pub fn dy(self) -> f64 {
        self.dy
    }

    /// Apply to a fresh local pose, e.g. the bar's current interpolated height.
    /// A previously resolved world point cannot be passed back to this method.
    pub fn place(self, point: LocalPoint) -> Option<WorldPoint> {
        let world_y = self.dy + point.local_y;
        (valid_xz(point.xz) && valid(point.local_y) && valid(world_y)).then_some(WorldPoint {
            xz: point.xz,
            world_y,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reference<S> {
    Host(FixtureKey),
    On(Hit<S>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source<S> {
    Fixed(FixtureKey),
    Face { support: S, triangle: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Witness<S> {
    pub source: Source<S>,
    pub at: WorldPoint,
    /// Measured separation in the direction specified by the rule.
    pub gap: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement<S> {
    pub id: u32,
    pub world_y: f64,
    pub min: Witness<S>,
    pub max: Witness<S>,
}

/// Capacity in bytes of owned vector buffers, excluding the allocator,
/// inline fields and the borrowed geometry. Scratch is released on return.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FitStats {
    pub point_queries: usize,
    pub bounds_queries: usize,
    pub candidates: usize,
    pub clipped_faces: usize,
    pub scratch_bytes: usize,
    pub output_bytes: usize,
}

#[derive(Debug, PartialEq)]
pub struct FixtureFit<S> {
    pub frame: Frame,
    pub reference: Reference<S>,
    pub measurements: Vec<Measurement<S>>,
    /// Minimum actual free height among Above and Below checks.
    pub min_clearance: Option<f64>,
    pub outlets: Vec<PlacedOutlet>,
    pub stats: FitStats,
}

impl<S> FixtureFit<S> {
    pub fn outlet(&self, id: u32) -> Option<&PlacedOutlet> {
        self.outlets.iter().find(|outlet| outlet.id == id)
    }
}

/// A bound on the one common shift, with the check responsible for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limit {
    pub check: u32,
    pub dy: f64,
}

/// Retain every measurement even when the chosen reference fails. No
/// replacement shift, adjusted geometry or usable outlets are published.
#[derive(Debug, PartialEq)]
pub struct Conflict<S> {
    pub dy: f64,
    pub first_rule: Rule,
    pub lower: Option<Limit>,
    pub upper: Option<Limit>,
    pub measurements: Vec<Measurement<S>>,
    pub stats: FitStats,
}

impl<S> Conflict<S> {
    /// False if even a different common height could not meet all the bands.
    pub fn has_common_height(&self) -> bool {
        !matches!((self.lower, self.upper), (Some(lo), Some(hi)) if lo.dy > hi.dy)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Part {
    Mount,
    Check(u32),
    Outlet(u32),
}

#[derive(Debug, PartialEq)]
pub struct FixtureFault<S> {
    pub key: FixtureKey,
    pub part: Part,
    pub reason: Fault<S>,
}

#[derive(Debug, PartialEq)]
pub enum Fault<S> {
    DuplicateId,
    UnapprovedHost(FixtureKey),
    InvalidHeight(f64),
    InvalidPoint(Xz),
    InvalidRule(Rule),
    MissingSupport {
        support: S,
        xz: Xz,
    },
    WrongSupport {
        expected: S,
        actual: S,
        triangle: u32,
    },
    InvalidHit {
        requested: Xz,
        hit: Hit<S>,
    },
    InvalidFootprint {
        support: S,
        corner: usize,
    },
    InvalidTriangle {
        support: S,
        triangle: u32,
    },
    /// A deficit indicates missing support. Excess indicates a duplicate
    /// or overlapping delivery. Both areas are in square metres. XZ tags
    /// the footprint by its first corner, which may itself be supported.
    Coverage {
        support: S,
        xz: Xz,
        expected: f64,
        covered: f64,
    },
    Conflict(Box<Conflict<S>>),
}

// The same positions must remain representable at the rendering boundary.
fn valid(value: f64) -> bool {
    value.abs() <= f64::from(f32::MAX)
}

fn valid_xz(xz: Xz) -> bool {
    xz.into_iter().all(valid)
}

fn height<S>(value: f64) -> Result<f64, Fault<S>> {
    if valid(value) {
        Ok(value)
    } else {
        Err(Fault::InvalidHeight(value))
    }
}

fn point<S: Copy + Eq>(
    surface: &impl Surface<S>,
    support: S,
    xz: Xz,
    stats: &mut FitStats,
) -> Result<Hit<S>, Fault<S>> {
    if !valid_xz(xz) {
        return Err(Fault::InvalidPoint(xz));
    }
    stats.point_queries += 1;
    let hit = surface
        .point_on(support, xz)
        .ok_or(Fault::MissingSupport { support, xz })?;
    if hit.support != support {
        return Err(Fault::WrongSupport {
            expected: support,
            actual: hit.support,
            triangle: hit.triangle,
        });
    }
    if hit.at.xz != xz
        || !valid(hit.at.world_y)
        || !hit.normal.into_iter().all(f64::is_finite)
        || hit.normal[1] <= 0.0
    {
        return Err(Fault::InvalidHit { requested: xz, hit });
    }
    Ok(hit)
}

impl<S: Copy + Eq> FixtureInput<'_, S> {
    fn permit(&self, source: FixtureKey) -> Result<(), Fault<S>> {
        if self.allowed_hosts.contains(&source) {
            Ok(())
        } else {
            Err(Fault::UnapprovedHost(source))
        }
    }

    fn resolve(
        &self,
        surface: &impl Surface<S>,
        stats: &mut FitStats,
    ) -> Result<(Frame, Reference<S>), Fault<S>> {
        let (reference, dy) = match self.mount {
            Mount::Host {
                source,
                local_ref_y,
                world_ref_y,
            } => {
                self.permit(source)?;
                (
                    Reference::Host(source),
                    height(world_ref_y)? - height(local_ref_y)?,
                )
            }
            Mount::On {
                support,
                xz,
                local_ref_y,
            } => {
                let local = height(local_ref_y)?;
                let hit = point(surface, support, xz, stats)?;
                (Reference::On(hit), hit.at.world_y - local)
            }
        };
        Ok((
            Frame {
                key: self.key,
                dy: height(dy)?,
            },
            reference,
        ))
    }
}

#[derive(Clone, Copy)]
struct Sample<S> {
    source: Source<S>,
    at: WorldPoint,
}

impl<S: Copy> Sample<S> {
    fn measure(self, world_y: f64, rule: Rule) -> Witness<S> {
        let difference = world_y - self.at.world_y;
        let gap = if matches!(rule, Rule::Below { .. }) {
            -difference
        } else {
            difference
        };
        Witness {
            source: self.source,
            at: self.at,
            gap,
        }
    }
}

struct Span<S> {
    low: Sample<S>,
    high: Sample<S>,
}

impl<S: Copy> Span<S> {
    fn single(sample: Sample<S>) -> Self {
        Self {
            low: sample,
            high: sample,
        }
    }
}

impl<S: Copy + Eq> Check<'_, S> {
    fn measure(
        self,
        input: &FixtureInput<'_, S>,
        frame: Frame,
        surface: &impl Surface<S>,
        scratch: &mut footprint::Scratch,
        stats: &mut FitStats,
    ) -> Result<Measurement<S>, Fault<S>> {
        let world_y = height(frame.dy + height(self.local_y)?)?;
        let valid_rule = match self.rule {
            Rule::Contact { min, max } => valid(min) && valid(max) && min <= max,
            Rule::Above { required } | Rule::Below { required } => {
                valid(required) && required >= 0.0
            }
        };
        if !valid_rule {
            return Err(Fault::InvalidRule(self.rule));
        }
        let span = match self.against {
            Against::Fixed { source, at } => {
                if matches!(self.rule, Rule::Contact { .. }) {
                    input.permit(source)?;
                }
                if !valid_xz(at.xz) {
                    return Err(Fault::InvalidPoint(at.xz));
                }
                height(at.world_y)?;
                Span::single(Sample {
                    source: Source::Fixed(source),
                    at,
                })
            }
            Against::Surface {
                support,
                footprint: Footprint::Point(xz),
            } => {
                let hit = point(surface, support, xz, stats)?;
                Span::single(Sample {
                    source: Source::Face {
                        support,
                        triangle: hit.triangle,
                    },
                    at: hit.at,
                })
            }
            Against::Surface {
                support,
                footprint: Footprint::Convex(ring),
            } => scratch.span(surface, support, ring, stats)?,
        };
        // A high spot leaves the least room below a shelf. A low soffit
        // leaves the least room above it.
        let (near, far) = match self.rule {
            Rule::Below { .. } => (span.low, span.high),
            _ => (span.high, span.low),
        };
        Ok(Measurement {
            id: self.id,
            world_y,
            min: near.measure(world_y, self.rule),
            max: far.measure(world_y, self.rule),
        })
    }
}

/// Intersect the permitted translations for diagnosis only. Always measure
/// against the original reference, including after finding a bad foot.
#[derive(Default)]
struct Limits {
    lower: Option<Limit>,
    upper: Option<Limit>,
    min_clearance: Option<f64>,
    first_failure: Option<(u32, Rule)>,
}

impl Limits {
    fn record<S>(&mut self, check: &Check<'_, S>, m: &Measurement<S>) {
        let nearest = m.min.at.world_y;
        let farthest = m.max.at.world_y;
        // Compare world levels directly. Subtracting the support again can
        // turn an exactly placed 95 mm step into an out-of-band gap.
        // The witnesses still report the full signed differences.
        let (lo, hi) = match check.rule {
            Rule::Contact { min, max } => (Some(nearest + min), Some(farthest + max)),
            Rule::Above { required } => (Some(nearest + required), None),
            Rule::Below { required } => (None, Some(nearest - required)),
        };
        let failed = lo.is_some_and(|y| m.world_y < y) || hi.is_some_and(|y| m.world_y > y);
        if !matches!(check.rule, Rule::Contact { .. }) {
            self.min_clearance = Some(self.min_clearance.map_or(m.min.gap, |v| v.min(m.min.gap)));
        }
        if let Some(dy) = lo.map(|y| y - check.local_y)
            && self.lower.is_none_or(|bound| dy > bound.dy)
        {
            self.lower = Some(Limit {
                check: check.id,
                dy,
            });
        }
        if let Some(dy) = hi.map(|y| y - check.local_y)
            && self.upper.is_none_or(|bound| dy < bound.dy)
        {
            self.upper = Some(Limit {
                check: check.id,
                dy,
            });
        }
        if failed && self.first_failure.is_none() {
            self.first_failure = Some((check.id, check.rule));
        }
    }
}

/// Bind one fixture. The input owns its local coordinates and permitted gaps.
/// On conflict the two limiting checks explain whether a rigid placement
/// would be possible. No replacement placement is selected here.
pub fn fit<S: Copy + Eq>(
    input: &FixtureInput<'_, S>,
    surface: &impl Surface<S>,
) -> Result<FixtureFit<S>, FixtureFault<S>> {
    let fault = |part, reason| FixtureFault {
        key: input.key,
        part,
        reason,
    };
    let mut stats = FitStats::default();
    let (frame, reference) = input
        .resolve(surface, &mut stats)
        .map_err(|why| fault(Part::Mount, why))?;
    let mut scratch = footprint::Scratch::default();
    let mut measurements = Vec::with_capacity(input.checks.len());
    let mut limits = Limits::default();
    // Lists are local to a single assembly (typically three to eight feet).
    // No city-wide map or per-check allocation is needed.
    for (i, check) in input.checks.iter().enumerate() {
        let part = Part::Check(check.id);
        if input.checks[..i].iter().any(|other| other.id == check.id) {
            return Err(fault(part, Fault::DuplicateId));
        }
        let measured = check
            .measure(input, frame, surface, &mut scratch, &mut stats)
            .map_err(|why| fault(part, why))?;
        limits.record(check, &measured);
        measurements.push(measured);
    }
    stats.scratch_bytes = scratch.bytes();
    stats.output_bytes = measurements.capacity() * std::mem::size_of::<Measurement<S>>();
    if let Some((id, first_rule)) = limits.first_failure {
        let conflict = Conflict {
            dy: frame.dy,
            first_rule,
            lower: limits.lower,
            upper: limits.upper,
            measurements,
            stats,
        };
        return Err(fault(Part::Check(id), Fault::Conflict(Box::new(conflict))));
    }

    let mut outlets = Vec::with_capacity(input.outlets.len());
    for (i, outlet) in input.outlets.iter().enumerate() {
        let part = Part::Outlet(outlet.id);
        if input.outlets[..i].iter().any(|other| other.id == outlet.id) {
            return Err(fault(part, Fault::DuplicateId));
        }
        let at = frame.place(outlet.at).ok_or_else(|| {
            let why = if !valid_xz(outlet.at.xz) {
                Fault::InvalidPoint(outlet.at.xz)
            } else {
                Fault::InvalidHeight(frame.dy + outlet.at.local_y)
            };
            fault(part, why)
        })?;
        outlets.push(PlacedOutlet {
            id: outlet.id,
            role: outlet.role,
            at,
        });
    }
    stats.output_bytes += outlets.capacity() * std::mem::size_of::<PlacedOutlet>();
    Ok(FixtureFit {
        frame,
        reference,
        measurements,
        min_clearance: limits.min_clearance,
        outlets,
        stats,
    })
}
