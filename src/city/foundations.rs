//! Fit one rigid building to a street. The host chooses real local openings and
//! bindings before calling [plan], then gives the resulting boundaries and pads
//! to the street builder. [fit] consumes only its final f32 geometry.
//!
//! XZ coordinates, stations and height differences are in metres. A local
//! height always belongs to the original, upright building. Add the datum
//! exactly once, after choosing doors, storeys, jetties and Cut gaps.
//! Ordinary doors do not turn a solid house into a traversable interior.
//!
//! The host maps stable ids to the street and collision tables. A triangle id
//! or slot only addresses the current delivery. No scene mutation or IO here.

mod coverage;
mod geometry;
mod houses;
mod levels;
mod limits;
mod planning;
mod rebuild;
mod seating;
mod town;

pub use cathedral_sim::street_surface::{BoundaryChain, EdgeSlot, LinkId, SupportId, Triangle, Xz};
pub use houses::{FLOORS, LANDINGS, Place, TERRACED, column, places};
pub use planning::plan;
pub use rebuild::{Change, Drain, changes};
pub use seating::fit;
pub use town::{TownClash, TownRules, TownSeat, Verdict, seat_town};

#[cfg(test)]
pub(in crate::city) mod tests;

pub type Vertex = [f32; 3];
pub type SolidId = u32;
pub type AccessId = u32;

const HALF: f64 = 0.352;
const STANDING: f64 = 1.804;
/// The leaf grows by this much at most, from 2.405 to 2.655 m. An opening that
/// itself starts lower, by an agreed rebuild, gets a leaf longer by that too.
pub const DOOR_DROP: f32 = 0.25;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct BoundaryKey {
    pub support: SupportId,
    pub id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub node: usize,
    pub xz: Xz,
}

#[derive(Clone, Copy, Debug)]
pub enum Datum {
    /// Regional level 0.30 m outside the actual cut, before local paving.
    Door(AccessId),
    /// Authored point, for instance the shop foot or the door's nav stop.
    At(Xz),
    /// A datum already agreed with the owner, e.g. a linked structure.
    Fixed(f64),
}

#[derive(Clone, Copy, Debug)]
pub enum Wall {
    /// No ground skirt or ground hole here. Used under bridges and raised shells.
    Open,
    /// The highest permitted ground is local to this wall. Set from the
    /// existing wall/sill clearance, not from an absolute walking band.
    Ground {
        boundary: BoundaryKey,
        solid: SolidId,
        max_local_y: f64,
    },
}

/// A separate exposed step between two terraces, not an automatic connection.
#[derive(Clone, Copy, Debug)]
pub struct Retaining<'a> {
    pub solid: SolidId,
    pub toe: BoundaryKey,
    pub crest: BoundaryKey,
    /// Same stations at the toe and crest. The high side lies to the left
    /// of the directed line in XZ, so that the wall faces (dz, -dx).
    pub line: &'a [Xz],
}

/// A standard street opening already cut by the facade builder. The old
/// Cut margin is a *local* rise. Neither it nor the step belongs in sample().
/// A negative rise, at most [DOOR_DROP], lowers the foot of the opening into
/// the base of the wall. The head stays, and [fit] leaves the doorway open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreetDoor {
    pub edge: usize,
    pub along: f32,
    pub bottom: f32,
    pub width: f32,
    pub height: f32,
    pub local_rise: f32,
    pub home: bool,
    /// Minimum width and depth requested by the site owner. The stone and
    /// the axis-aligned body at the stop can enlarge this reservation.
    pub minimum: [f64; 2],
}

#[derive(Clone, Copy, Debug)]
pub enum Level {
    /// Local level of the shop, steps, court or a secondary entrance.
    Local(f64),
    /// Independent support, e.g. one platform for a beam and both pans.
    GroundAt(Xz),
}

#[derive(Clone, Copy, Debug)]
pub enum Landing<'a> {
    Street(StreetDoor),
    /// Convex, ordered core supplied by the site owner. Use separate cores
    /// for the two feet of a flight or a non-convex yard.
    Site {
        outline: &'a [Xz],
        level: Level,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Street,
    Ramp,
}

#[derive(Clone, Copy, Debug)]
pub struct Approach {
    pub target: Stop,
    pub way: Way,
    /// Local profile at the target, e.g. a kerb, ramp or road crown.
    /// The sample supplied to plan does not already contain this rise.
    pub local_rise: f64,
}

/// Directed link required at a boundary of the landing. The opposite
/// direction, if required, is a separate entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Crossing {
    pub id: LinkId,
    pub from: BoundaryKey,
    pub to: BoundaryKey,
}

/// One convex part of the free volume required for an authored door or
/// passage. The owner supplies its sweep, including returns and fixtures.
#[derive(Clone, Copy, Debug)]
pub struct Sweep<'a> {
    pub outline: &'a [Xz],
    /// Height interval relative to this landing, before its one placement.
    pub local_y: [f64; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Access<'a> {
    pub id: AccessId,
    pub support: SupportId,
    pub landing: Landing<'a>,
    /// Host-approved transition width outside the locked core.
    pub blend_m: f64,
    /// A standing stop, not the hinge, slab centre or closed barrier.
    pub stop: Option<Stop>,
    pub approaches: &'a [Approach],
    pub crossings: &'a [Crossing],
    pub sweeps: &'a [Sweep<'a>],
    /// Optional agreed limits for the locked world level of this core.
    /// A conflict must go back to the owner, never shift the building silently.
    pub allowed_y: Option<[f64; 2]>,
}

/// Required free height under a known beam, deck, pan or overhang. Supply
/// only the part above the walking surface, excluding the piers themselves.
#[derive(Clone, Copy, Debug)]
pub struct Span<'a> {
    pub support: SupportId,
    pub solid: SolidId,
    pub outline: &'a [Xz],
    pub underside: LevelRef,
    pub required: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum LevelRef {
    House(f64),
    /// Local to a named platform, e.g. the scales in the Tallage court.
    Pad(AccessId, f64),
}

/// Optional *planning* constraints for a named trial. No implicit slope cap
/// and no movement permission. A conflict calls for a new plan from the host.
#[derive(Clone, Copy, Debug, Default)]
pub struct TrialLimits {
    /// Allowed regional ground interval relative to the local shell base
    /// along closed walls, e.g. [-0.90, 0.30] in one pilot comparison.
    pub wall: Option<[f64; 2]>,
    /// Maximum absolute regrading over a street door's core, before the
    /// same local paving is added on both sides.
    pub pad_change: Option<f64>,
    /// Apply only to the owner's listed targets of datum-bound landings.
    pub street_grade: Option<f64>,
    pub ramp_grade: Option<f64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LimitSource {
    Wall(usize),
    Pad(AccessId),
    Approach { access: AccessId, node: usize },
    Agreed(AccessId),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatumBound {
    pub y: f64,
    pub source: LimitSource,
    pub support: SupportId,
    pub xz: Xz,
}

/// A reversed interval on an error identifies the two incompatible sites.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatumRange {
    pub lower: DatumBound,
    pub upper: DatumBound,
}

pub struct HouseInput<'a> {
    pub building: &'a str,
    pub polygon: &'a [[f32; 2]],
    /// Existing shell base and eaves, in local metres.
    pub shell: [f32; 2],
    pub datum: Datum,
    pub limits: TrialLimits,
    /// Exactly one entry per original edge, even for an open undercroft.
    pub walls: &'a [Wall],
    pub accesses: &'a [Access<'a>],
    pub retaining: &'a [Retaining<'a>],
    pub spans: &'a [Span<'a>],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorSeat {
    pub opening: StreetDoor,
    pub center: Xz,
    pub out: Xz,
    pub probe: Xz,
    /// World height of the top of the original stone.
    pub sill_y: f64,
    /// Head of the original opening. Does not move relative to the shell.
    pub lintel_y: f64,
    /// Clear height from sill to head. Use the existing local leaf geometry.
    pub clear_height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Transition {
    pub target: Stop,
    pub way: Way,
    pub nearest: Xz,
    pub target_y: f64,
    /// Shortest available run, not the graph length or a speed limit.
    pub run: f64,
    pub rise: f64,
    pub review: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pad {
    pub id: AccessId,
    pub support: SupportId,
    pub outline: Vec<Xz>,
    pub world_y: f64,
    pub blend_m: f64,
    pub stop: Option<Stop>,
    pub door: Option<DoorSeat>,
    pub approaches: Vec<Transition>,
    pub crossings: Vec<Crossing>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpaceKind {
    Standing,
    Sweep,
    /// Reserved visual space inside an ordinary, still solid house.
    Recess,
    /// A physical or visual underside over a street or a yard.
    Overhead,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reservation {
    pub kind: SpaceKind,
    pub access: Option<AccessId>,
    pub support: SupportId,
    pub outline: Vec<Xz>,
    /// Standing body, leaf envelope or required clear band below an underside.
    pub world_y: [f64; 2],
    /// Own solid exempted from the visual recess or naming the underside.
    pub solid: Option<SolidId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundaryPlan {
    pub key: BoundaryKey,
    pub solid: SolidId,
    pub edge: Option<usize>,
    /// Metres from the first corner of that edge to the first point here.
    pub start: f64,
    /// Source segments in order. Never connect the last point to the first.
    pub xz: Vec<Xz>,
    /// Original profile at wall stations, before any local street work.
    /// None for a terrace, whose edges have no shared profile, and for a
    /// wall that is partly hidden.
    pub raw_y: Option<Vec<f64>>,
    pub role: Role,
    /// Stretches of the wall with a lower limit than its role gives.
    pub low: Vec<Low>,
}

/// The ground stays below this world height along part of a wall. Stations
/// are in metres from the first corner of the original edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Low {
    pub along: [f64; 2],
    pub highest: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Wall { highest: f64, outward: Xz },
    Toe { crest: BoundaryKey },
    Crest { toe: BoundaryKey },
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundationPlan {
    pub building: String,
    pub datum_y: f64,
    /// None when the host specified no constraints on the common datum.
    pub range: Option<DatumRange>,
    pub shell_world: [f64; 2],
    pub pads: Vec<Pad>,
    pub boundaries: Vec<BoundaryPlan>,
    pub reserved: Vec<Reservation>,
    pub samples: usize,
}

impl FoundationPlan {
    /// Keep the ground lower along part of one wall, e.g. below a window. The
    /// height is local to the shell, like the limit of the whole wall.
    pub fn keep_below(
        &mut self,
        edge: usize,
        along: [f64; 2],
        max_local_y: f64,
    ) -> Result<(), FoundationError> {
        let highest = self.datum_y + max_local_y;
        let mut found = false;
        if along.into_iter().all(geometry::finite)
            && along[0] < along[1]
            && geometry::finite(highest)
        {
            for line in &mut self.boundaries {
                if line.edge == Some(edge) {
                    line.low.push(Low { along, highest });
                    found = true;
                }
            }
        }
        if found {
            return Ok(());
        }
        Err(FoundationError {
            edge: Some(edge),
            ..FoundationError::new(&self.building, Fault::InvalidBoundary)
        })
    }

    /// Resolve a local attachment only after the facade or fixture owner
    /// selected its floor, edge and station. A missing pad has no fallback.
    pub fn anchor(&self, level: LevelRef) -> Option<f64> {
        let y = match level {
            LevelRef::House(height) => self.datum_y + height,
            LevelRef::Pad(id, height) => self.pads.iter().find(|p| p.id == id)?.world_y + height,
        };
        geometry::finite(y).then_some(y)
    }

    /// Gather a conservative local triangle set for SurfaceView::nearby.
    /// Assignments and boundaries retain their original mesh indices.
    pub fn nearby(&self, surface: &cathedral_sim::street_surface::StreetSurface) -> Vec<u32> {
        let mut ids = Vec::new();
        let mut visit = |support, outline: &[Xz]| {
            let mut lo = [f64::INFINITY; 2];
            let mut hi = [f64::NEG_INFINITY; 2];
            for &p in outline {
                let rounded = geometry::delivered(p);
                for i in 0..2 {
                    lo[i] = lo[i].min(p[i]).min(rounded[i]);
                    hi[i] = hi[i].max(p[i]).max(rounded[i]);
                }
            }
            surface.visit_bounds(support, lo, hi, |id| ids.push(id));
        };
        for pad in &self.pads {
            visit(pad.support, &pad.outline);
        }
        for space in &self.reserved {
            if space.kind == SpaceKind::Overhead {
                visit(space.support, &space.outline);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Owner {
    House(SolidId),
    /// A specific other owner (e.g. the town wall or a gate tower).
    Reserved(SolidId),
}

#[derive(Clone, Copy, Debug)]
pub struct Assignment {
    pub slot: EdgeSlot,
    pub owner: Owner,
}

/// A convex piece of an existing solid, in final world coordinates.
/// Leave decorative slabs and passable dynamic doors out of the solid set.
pub struct Obstacle<'a> {
    pub solid: SolidId,
    pub outline: &'a [Xz],
    pub world_y: [f64; 2],
}

pub struct SurfaceView<'a> {
    pub vertices: &'a [Vertex],
    pub triangles: &'a [Triangle],
    /// All triangles touching a core or a clearance polygon. None selects
    /// the entire (small) surface. Keep original indices in either case.
    pub nearby: Option<&'a [u32]>,
    pub boundaries: &'a [&'a BoundaryChain],
    /// One assignment per physical wall interval, including reservations.
    pub assignments: &'a [Assignment],
    pub obstacles: &'a [Obstacle<'a>],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub key: BoundaryKey,
    pub solid: SolidId,
    pub slot: EdgeSlot,
    pub crest_slot: Option<EdgeSlot>,
    pub segment: usize,
    pub interval: [f64; 2],
    /// Ordered quads, possibly tapering to a triangle or to a flush join.
    pub foot: [Vertex; 2],
    /// Existing wall ends at this line. Do not draw another wall behind it.
    pub join: [Vertex; 2],
    pub outward: Xz,
}

impl Face {
    /// Only exposed stone, with consistent outward winding. A level join
    /// still carries contact information but emits no degenerate geometry.
    pub fn triangles(&self) -> impl Iterator<Item = [Vertex; 3]> {
        let [a, b] = self.foot;
        let [c, d] = self.join;
        let reverse =
            (b[2] - a[2]) as f64 * self.outward[0] - (b[0] - a[0]) as f64 * self.outward[1] < 0.;
        [
            (c[1] > a[1]).then_some([a, c, b]),
            (d[1] > b[1]).then_some([b, c, d]),
        ]
        .into_iter()
        .flatten()
        .map(move |mut t| {
            if reverse {
                t.swap(1, 2);
            }
            t
        })
    }
}

/// For the host to extend the named existing collider within its own XZ
/// footprint, never a new walkable floor or one solid per street triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub solid: SolidId,
    pub lowest_y: f32,
    pub highest_y: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FoundationFit {
    pub faces: Vec<Face>,
    pub seats: Vec<Seat>,
    pub reserved_parts: usize,
    pub checked_triangles: usize,
    pub min_clearance: Option<f64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    InvalidHouse,
    UnknownHeight,
    InvalidAccess,
    InvalidOpening,
    InvalidBoundary,
    ConflictingLevel,
    MissingBoundary,
    InvalidTriangle,
    InvalidMate,
    InvalidOwner,
    MissingLink,
    BrokenChain,
    GroundTooHigh,
    UnequalStations,
    Uncovered,
    Overlap,
    NotLevel,
    Obstructed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundationError {
    pub building: String,
    pub fault: Fault,
    pub access: Option<AccessId>,
    pub edge: Option<usize>,
    pub boundary: Option<BoundaryKey>,
    pub support: Option<SupportId>,
    pub triangle: Option<u32>,
    pub station: Option<f64>,
    pub slot: Option<EdgeSlot>,
    pub solid: Option<SolidId>,
    pub xz: Option<Xz>,
    /// Expected and actual metres, or square metres for missing coverage.
    pub comparison: Option<[f64; 2]>,
    pub range: Option<Box<DatumRange>>,
}

impl FoundationError {
    fn new(building: &str, fault: Fault) -> Self {
        Self {
            building: building.to_owned(),
            fault,
            access: None,
            edge: None,
            boundary: None,
            support: None,
            triangle: None,
            station: None,
            slot: None,
            solid: None,
            xz: None,
            comparison: None,
            range: None,
        }
    }

    fn at(mut self, point: Xz) -> Self {
        self.xz = Some(point);
        self
    }

    fn values(mut self, expected: f64, actual: f64) -> Self {
        self.comparison = Some([expected, actual]);
        self
    }
}

impl std::fmt::Display for FoundationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "foundation {self:?}")
    }
}

impl std::error::Error for FoundationError {}
