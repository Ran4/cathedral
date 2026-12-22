//! Contact and clearance for the city's free animals.
//!
//! The caller owns the route, load generation, animation, clock and cues. A
//! ground mark always names a support at the actual XZ. A fixture is already
//! placed. An airborne pose has no implicit floor. Everything is in metres,
//! +Y up, +X north, +Z west. Local forward is -Z in an upright body frame.
//! To keep a +X-forward rig's local values unchanged for a heading
//! `[dx, dz]`, supply `[dz, -dx]` as frame forward. Its +Z then points
//! right. Already scaled world offsets use unit scale.
//!
//! Validate a queue with [sweep], then use [on_path] for a particular leg
//! and fraction, including the first partially travelled leg. A successful
//! check is evidence for one scene and sample only. Recheck live obstacles
//! when the animal actually moves. [place] takes the current contact phase
//! from the rig. [in_air] checks the entire supplied curve, including its
//! endpoints, against solid volumes in a known region.

mod air;
mod clearance;
mod contact;
mod curve;
mod geometry;
mod ground;
mod interaction;

pub use air::*;
pub use clearance::{Body, Bounds, Coverage, Lower, Part, Plane, Solid, Space};
pub use contact::*;
pub use curve::{Curve, CurvePoint};
pub use ground::*;
pub use interaction::*;

#[cfg(test)]
mod tests;

pub type Xz = [f64; 2];
pub type Xyz = [f64; 3];

/// Opaque keys from the host. A sequence belongs to an individual in a
/// loaded world. A world load invalidates even a stationary contact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SampleKey {
    pub model: u64,
    pub load: u64,
    pub animal: u32,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPoint {
    pub xz: Xz,
    pub world_y: f64,
}

impl WorldPoint {
    pub const fn new(xz: Xz, world_y: f64) -> Self {
        Self { xz, world_y }
    }

    pub const fn xyz(self) -> Xyz {
        [self.xz[0], self.world_y, self.xz[1]]
    }

    pub const fn from_xyz([x, y, z]: Xyz) -> Self {
        Self::new([x, z], y)
    }

    fn valid(self) -> bool {
        geometry::valid(self.xyz())
    }
}

/// World point on the requested final, rendered triangle. Keep XZ so a
/// stale hit for an adjacent paw cannot silently satisfy this question.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit<S> {
    pub support: S,
    pub triangle: u32,
    pub at: WorldPoint,
    pub normal: Xyz,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle<S> {
    pub support: S,
    pub id: u32,
    /// Delivered XYZ, in upward winding. No extra offset or material lift.
    pub vertices: [[f32; 3]; 3],
}

pub trait Surface<S> {
    /// Use the normal point-query tie break even on a shared edge.
    fn point_on(&self, support: S, xz: Xz) -> Option<Hit<S>>;

    /// Visit the faces of the selected layer intersecting these closed
    /// horizontal bounds, including degenerate point and line bounds.
    fn visit_bounds(&self, support: S, lo: Xz, hi: Xz, visit: &mut dyn FnMut(Triangle<S>));
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub point_queries: usize,
    pub bounds_queries: usize,
    pub faces: usize,
    pub masks: usize,
    pub seams: usize,
    pub links: usize,
    pub solid_queries: usize,
    pub solids: usize,
    pub part_pairs: usize,
    /// Retained vector capacities only. Excludes the borrowed scene and rig.
    pub scratch_bytes: usize,
}

/// Signed vertical separation at horizontal overlap. Positive above or
/// below a finite solid, zero at contact, negative inside. Fractions are
/// expressed on the original leg or flight span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clearance {
    pub leg: usize,
    pub fraction: f64,
    pub at: WorldPoint,
    pub solid: u32,
    pub part: u32,
    pub gap_m: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Report {
    pub stats: Stats,
    pub closest: Option<Clearance>,
}

/// Reuse across calls. No geometry, contact state or route identity is
/// consulted from a previous call.
#[derive(Debug, Default)]
pub struct Scratch {
    ground: ground::Cuts,
    collision: clearance::Work,
}

impl Scratch {
    pub fn buffer_bytes(&self) -> usize {
        self.ground.bytes() + self.collision.bytes()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Problem {
    InvalidValue,
    InvalidBody,
    InvalidCurve,
    InvalidNormal,
    InvalidTriangle(u32),
    InvalidSolid(u32),
    InvalidSequence,
    StaleSample,
    MissingSupport,
    WrongSupport,
    InconsistentHeight,
    WrongAnchor,
    MissingOpening,
    InvalidContact,
    InvalidLink,
    BrokenSeam {
        from: u32,
        to: u32,
    },
    StepOutOfReach {
        change_m: f64,
    },
    Masked,
    Clutter,
    UnknownVolume,
    /// First contact is at Fault::fraction. Retain the worst clearance
    /// within this checked span, even if a different part entered first.
    Blocked {
        solid: u32,
        part: u32,
        worst: Clearance,
        /// Union of intrusions in this span, as a fraction of the
        /// original leg. On a flight multiply by Curve::duration_s().
        occupied: f64,
    },
}

/// The key and original ordinal locate a failing passage without creating
/// new waypoints or requiring an old checkpoint to carry graph ids.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fault {
    pub key: SampleKey,
    pub leg: Option<usize>,
    pub fraction: f64,
    pub crossing: Option<usize>,
    pub contact: Option<u32>,
    pub anchor: Option<AnchorKey>,
    pub xz: Xz,
    pub problem: Problem,
}

impl Fault {
    fn new(key: SampleKey, xz: Xz, problem: Problem) -> Self {
        Self {
            key,
            leg: None,
            fraction: 0.,
            crossing: None,
            contact: None,
            anchor: None,
            xz,
            problem,
        }
    }

    fn on_leg(mut self, leg: usize, fraction: f64) -> Self {
        self.leg = Some(leg);
        self.fraction = fraction;
        self
    }
}

fn point<S: Copy + Eq>(
    surface: &impl Surface<S>,
    support: S,
    xz: Xz,
    stats: &mut Stats,
) -> Result<Hit<S>, Problem> {
    if !geometry::valid(xz) {
        return Err(Problem::InvalidValue);
    }
    stats.point_queries += 1;
    let hit = surface
        .point_on(support, xz)
        .ok_or(Problem::MissingSupport)?;
    if hit.support != support {
        return Err(Problem::WrongSupport);
    }
    if hit.at.xz != xz || !hit.at.valid() {
        return Err(Problem::InvalidValue);
    }
    geometry::normal(hit.normal)?;
    Ok(hit)
}
