//! Road-cart presentation on a *chosen* surface. The caller owns travel,
//! clock, permission to cross, history provenance and all gameplay decisions.
//! All distances are metres. World +Y is up, local -Z forward, +X right.
//! Keep one ordered XZ trail after interpolation and avoidance. Never pass
//! eye, seated, leader or kerb Y into this solver.
//!
//! Call once per displayed motion sample, including stationary poses. Reset
//! the history at a real entry. A restore needs evidence from the same world,
//! party, trip, time, load and surface revision. In particular a v8 leader
//! transform alone cannot seed an entry. Use diagnostic for proposed traces.

use bevy::math::{DMat3, DQuat, DVec2, DVec3};
use bevy::prelude::Transform;
pub use cathedral_sim::CartLoadKind;
use std::f64::consts::TAU;

#[path = "team_contact/diagnostic.rs"]
pub mod diagnostic;
#[path = "team_contact/ground.rs"]
mod ground;
#[path = "team_contact/horse.rs"]
mod horse;
#[path = "team_contact/sweep.rs"]
mod sweep;
#[path = "team_contact/track.rs"]
mod track;
#[path = "team_contact/volumes.rs"]
mod volumes;

pub use sweep::{Clearance, Encounter, Motion, Obstacle, SweepFault, sweep};
pub use volumes::{Envelope, Extent};

pub type Xz = [f64; 2];
pub type Xyz = [f64; 3];

/// Increasing horizontal chainage. A change of support takes effect exactly
/// at this knot, on an explicitly traversed link. Keep bends when decimating.
#[derive(Clone, Copy, Debug)]
pub struct Knot<S, L> {
    pub s_m: f64,
    pub xz: Xz,
    pub support: S,
    pub incoming: Option<L>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dimensions {
    pub wagon_m: f64,
    pub horse_m: f64,
    pub half_base_m: f64,
    pub half_track_m: f64,
    pub radius_m: f64,
    pub horse_half_m: f64,
    pub stride_m: f64,
}

impl Default for Dimensions {
    fn default() -> Self {
        Self {
            wagon_m: 5.55,
            horse_m: 2.12,
            half_base_m: 1.,
            half_track_m: 1.10,
            radius_m: 0.52,
            horse_half_m: 1.20,
            stride_m: 1.64,
        }
    }
}

/// The horse's displayed cycle, blend and animation clock. Never derive them
/// from the merchant's gait or advance them a second time here.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gait {
    pub phase: f64,
    pub walk: f64,
    pub clock_s: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    /// Actual admission at the gate, including the authored run-in.
    Entry,
    /// Another sample from this turnout, including a stop or a load change.
    Follow,
    /// First display after absence in the same live world, with an
    /// independently retained trail and displayed gait. No world load.
    Revealed,
    /// The caller attests to this trace and initial roll. If available, pass
    /// the matching saved pose too, for the planted feet at the same instant.
    Restored,
}

pub struct TeamInput<'a, S, L> {
    pub trail: &'a [Knot<S, L>],
    pub origin: Origin,
    pub dimensions: Dimensions,
    pub gait: Gait,
    pub load: &'a [CartLoadKind],
    pub previous: Option<&'a TeamPose<S>>,
    /// Used when previous is absent. Radians about local +X, left then right.
    pub initial_roll: [f64; 2],
    pub dt_s: f64,
}

/// Indices are front left, front right, back left, back right. Paired
/// timbers are left then right. Axles are front then back.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Part {
    Trail,
    Bed,
    Rail(usize),
    Axle(usize),
    Tyre(usize),
    Hub(usize),
    Load(CartLoadKind, usize),
    Drawbar,
    Tree,
    Shaft(usize),
    Trace(usize),
    Horse,
    Head,
    Tail,
    Upper(usize),
    Lower(usize),
    Hoof(usize),
    /// Only for a caller-supplied reference load or person.
    Probe(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit<S> {
    pub support: S,
    pub triangle: u32,
    pub xyz: Xyz,
    pub normal: Xyz,
}

/// Edges run i -> (i+1)%3 in the same order as the widened f32 vertices.
/// For a portal, read incoming from the *other* slot. It conveys no
/// permission to travel in reverse.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edge<L> {
    Shared,
    Closed,
    Portal {
        outgoing: Option<L>,
        incoming: Option<L>,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Face<S, L> {
    pub support: S,
    pub triangle: u32,
    pub xyz: [Xyz; 3],
    pub edges: [Edge<L>; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct Request<S, L> {
    pub part: Part,
    /// Interpolated reference on the approved path, not necessarily under
    /// this wheel or foot. The offset contact can cross at a different time.
    pub anchor: Knot<S, L>,
    pub xz: Xz,
    pub previous: Option<Hit<S>>,
}

#[derive(Clone, Copy, Debug)]
pub struct Crossing<S, L> {
    pub from: S,
    pub to: S,
    pub link: L,
}

#[derive(Clone, Copy, Debug)]
pub struct Span<S, L> {
    pub support: S,
    /// At most one already authorised transition under this footprint.
    /// Split the host step if more are needed.
    pub crossing: Option<Crossing<S, L>>,
}

#[derive(Clone, Copy, Debug)]
pub struct Denied<L> {
    pub triangle: Option<u32>,
    pub edge: Option<u8>,
    pub link: Option<L>,
}

/// Borrow the final surface. No elevation lookup by proximity, no cache
/// keyed by horizontal position alone. Queries may be repeated during fit.
pub trait Contacts<S, L> {
    fn point(&self, support: S, xz: Xz) -> Option<Hit<S>>;
    fn visit(&self, support: S, lo: Xz, hi: Xz, emit: impl FnMut(Face<S, L>));
    /// Check the offset path from its *own* last anchor, including any
    /// necessary sweep and direction checks. This must be side-effect free.
    fn passage(&self, request: Request<S, L>) -> Result<Span<S, L>, Denied<L>>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    InvalidInput,
    ShortTrail,
    InvalidTrail,
    HistoryMismatch,
    FoldedTrail,
    Denied,
    MissingPoint,
    InvalidHit,
    MissingFace,
    InvalidFace,
    Boundary,
    MissingLink,
    UnsupportedTilt,
    DegenerateHitch,
    UnreachableFoot,
}

#[derive(Clone, Copy, Debug)]
pub struct TeamFault<S, L> {
    pub reason: Reason,
    pub part: Part,
    /// Requested station, including on ShortTrail.
    pub s_m: f64,
    pub xz: Xz,
    pub support: Option<S>,
    pub link: Option<L>,
    pub triangle: Option<u32>,
    pub edge: Option<u8>,
    pub expected_y: Option<f64>,
    pub actual_y: Option<f64>,
}

/// Engine-independent pose arithmetic. Convert only at the host boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin: DVec3,
    pub rotation: DQuat,
}

impl Frame {
    pub fn point(self, local: DVec3) -> DVec3 {
        self.origin + self.rotation * local
    }

    pub fn relative_to(self, parent: Self) -> Self {
        let inverse = parent.rotation.conjugate();
        Self {
            origin: inverse * (self.origin - parent.origin),
            rotation: inverse * self.rotation,
        }
    }

    pub fn transform(self) -> Transform {
        Transform::from_translation(self.origin.as_vec3()).with_rotation(self.rotation.as_quat())
    }

    fn forward(self) -> DVec3 {
        self.rotation * DVec3::NEG_Z
    }
    fn right(self) -> DVec3 {
        self.rotation * DVec3::X
    }
    fn up(self) -> DVec3 {
        self.rotation * DVec3::Y
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Axis {
    pub left: DVec3,
    pub right: DVec3,
}

/// Gap is positive for air, negative for penetration, always vertical.
/// The point under the nominal centre and the limiting mesh vertex or
/// clipped edge can lie on different faces.
#[derive(Clone, Copy, Debug)]
pub struct Contact<S> {
    pub anchor: Hit<S>,
    pub limiting: Hit<S>,
    pub gap_m: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Wheel<S> {
    pub hub: DVec3,
    pub contact: Contact<S>,
    /// Signed residual at the ideal round wheel's nominal bottom.
    pub residual_m: f64,
    pub rolled_m: f64,
    pub sideways_m: f64,
    pub slip_m: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Leg<S> {
    /// World frames for upper, lower and sole, in existing joint order.
    pub joints: [Frame; 3],
    pub contact: Contact<S>,
    pub planted: bool,
    pub lift_m: f64,
    /// Minimal change to the upper attachment to keep both bones rigid.
    pub root_shift_m: f64,
    pub drift_m: f64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Stats {
    pub points: usize,
    pub passages: usize,
    pub visits: usize,
    pub faces: usize,
    pub peak_faces: usize,
    pub clipped: usize,
    pub fit_rounds: usize,
}

#[derive(Default)]
pub struct Scratch {
    /// Also available after a fault. Reset for each call to pose.
    pub stats: Stats,
    tread: ground::Tread,
}

#[derive(Clone, Debug)]
pub struct TeamPose<S> {
    pub origin: Origin,
    pub leader_xz: Xz,
    pub s_m: f64,
    pub support: S,
    pub bed: Frame,
    pub axles: [Axis; 2],
    pub wheels: [Wheel<S>; 4],
    pub roll: [f64; 2],
    pub horse: Frame,
    pub legs: [Leg<S>; 4],
    pub pin: DVec3,
    pub tree: DVec3,
    /// From the cross-tree to the tip, in world space.
    pub shafts: [[DVec3; 2]; 2],
    pub bar: Frame,
    pub rear_corners: [DVec3; 2],
    pub load_bounds: [Option<Envelope>; 4],
    pub gait: Gait,
    pub metrics: Stats,
    dimensions: Dimensions,
}

impl<S> TeamPose<S> {
    /// Local child transforms, indexed by 2 * axle + side. Drive the
    /// existing mesh with these angles exactly once, also on first display.
    pub fn wheels_local(&self) -> [Transform; 4] {
        let d = self.dimensions;
        std::array::from_fn(|i| {
            Frame {
                origin: DVec3::new(
                    side(i) * d.half_track_m,
                    d.radius_m,
                    -fore(i) * d.half_base_m,
                ),
                rotation: DQuat::from_rotation_x(self.roll[i % 2]),
            }
            .transform()
        })
    }

    /// Bed is absolute. Shafts and bar are children of the bed. The three
    /// leg parts are children of the shafts. Keep the existing animated
    /// body, head, jaw and tail under those same parents.
    pub fn shafts_local(&self) -> Transform {
        self.horse.relative_to(self.bed).transform()
    }

    pub fn drawbar_local(&self) -> Transform {
        let mut local = self.bar.relative_to(self.bed).transform();
        local.scale.z = self.pin.distance(self.tree) as f32;
        local
    }

    pub fn legs_local(&self) -> [[Transform; 3]; 4] {
        std::array::from_fn(|i| {
            self.legs[i]
                .joints
                .map(|f| f.relative_to(self.horse).transform())
        })
    }
}

fn xz(v: DVec3) -> DVec2 {
    DVec2::new(v.x, v.z)
}
fn xyz(p: DVec2, y: f64) -> DVec3 {
    DVec3::new(p.x, y, p.y)
}
fn side(i: usize) -> f64 {
    if i % 2 == 0 { -1. } else { 1. }
}
fn fore(i: usize) -> f64 {
    if i < 2 { 1. } else { -1. }
}

/// No route advance or hidden state. Only replace the previous accepted
/// pose after the caller has also checked clearance for this interval.
pub fn pose<S: Copy + Eq, L: Copy + Eq>(
    input: &TeamInput<'_, S, L>,
    contacts: &impl Contacts<S, L>,
    scratch: &mut Scratch,
) -> Result<TeamPose<S>, TeamFault<S, L>> {
    scratch.stats = Stats::default();
    track::solve(input, contacts, scratch)
}

#[cfg(test)]
#[path = "team_contact/tests.rs"]
mod tests;
