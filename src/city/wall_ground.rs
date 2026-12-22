//! Fit the city curtain and its five entrances once, when building the street.
//!
//! The first pass reads the host's cadastral plan. Its pads, footprints and
//! ordered sides are constraints for the street builder. The second pass reads
//! the delivered f32 mesh, including every extra vertex on a shared edge.
//! It never samples terrain, advances the office clock or moves an actor.
//!
//! The host owns the actual solids, allocation of stable keys, partitioning
//! where buildings overlap, and registration of the moving mechanisms.
//! WallPlan::tower_chains supplies the local partition where the curtain
//! enters a gate tower, before the host adds street and material seams.

mod entrance;
mod gear;
mod mesh;
mod passage;
mod ring;
mod sides;
pub(crate) mod stand;
mod surface;
#[cfg(test)]
mod tests;
mod towers;

use std::collections::{BTreeMap, BTreeSet};

use cathedral_sim::street_surface::{EdgeSlot, Pad, StreetSurface, SupportId, Xz};

use super::plan::CityPlan;

pub(crate) use entrance::{Approaches, Gate, GatePlan, GateRequest, Seat};
pub(crate) use gear::{MovingPart, Volume};
pub(crate) use passage::{Bar, Barrier, Crossing, Drive, Envelope, GateFit, Opening, Rect, Travel};
pub(crate) use ring::{Form, Masonry};
pub(crate) use sides::{Contact, Face, Frontage, Inset, Panel, SolidFit, WalkCap};
pub(crate) use stand::Skirt;
pub(crate) use surface::{Floor, handoff};
pub(crate) use towers::{TowerChain, TowerChains, TowerFault, TowerSpan};

/// Supplied by the host. A collision footprint's index in an export is never
/// a persistent key. Optional pieces keep their original numbers when skipped.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct SolidId(pub u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Part {
    Curtain {
        edge: u32,
        run: u32,
        bay: u32,
    },
    /// One-based, as on the existing "Wall tower NN" entities.
    Tower(u32),
    /// The cadastral gate tower suffix, starting at one.
    Flank(Gate, u8),
    Store(Gate),
    Barrier(Gate),
}

pub(super) struct WallInput<'a> {
    pub city: &'a CityPlan,
    /// Only these gates are seated. The full ring requires all five.
    pub gates: &'a [GateRequest],
    pub ring: bool,
    pub solid_id: &'a dyn Fn(Part) -> Option<SolidId>,
}

#[derive(Clone, Debug)]
pub(crate) struct WallPlan {
    pub gates: Vec<GatePlan>,
    pub masonry: Vec<Masonry>,
    pub height_samples: usize,
}

impl WallPlan {
    /// Allocated vector buffers, excluding the allocator and the borrowed
    /// host geometry. No triangle index or copy of the street is retained.
    pub fn buffer_bytes(&self) -> usize {
        self.gates.capacity() * size_of::<GatePlan>()
            + self.masonry.capacity() * size_of::<Masonry>()
    }

    pub fn pads(&self) -> impl Iterator<Item = Pad<'_>> {
        self.gates.iter().map(|gate| gate.seat.pad())
    }

    /// The host partitions each supplied face exactly once. A covered piece
    /// must still appear in the ledger with the solid hiding it.
    pub fn faces(&self) -> impl Iterator<Item = Face> + '_ {
        self.masonry.iter().flat_map(Masonry::faces)
    }
}

/// All references point into one build. The host can hand back different
/// supports on the two sides of the same stretch of wall.
pub(crate) struct SurfaceView<'a> {
    pub surface: &'a StreetSurface,
    pub frontages: &'a [Frontage],
}

#[derive(Debug)]
pub(crate) struct WallFit {
    pub gates: Vec<GateFit>,
    pub panels: Vec<Panel>,
    pub insets: Vec<Inset>,
    /// Only where the ground runs on beneath the stone. See [`stand`].
    pub skirts: Vec<Skirt>,
    pub caps: Vec<WalkCap>,
    pub solids: Vec<SolidFit>,
    pub stats: FitStats,
}

impl WallFit {
    fn new(plan: &WallPlan) -> Self {
        Self {
            gates: Vec::new(),
            panels: Vec::new(),
            insets: Vec::new(),
            skirts: Vec::new(),
            caps: Vec::new(),
            solids: Vec::new(),
            stats: FitStats {
                height_samples: plan.height_samples,
                ..Default::default()
            },
        }
    }

    fn place(&mut self, gate: &GatePlan) {
        let placed = gate.place();
        if let Some(store) = placed.store {
            self.solids.push(store);
        }
        if placed.barrier.is_some() {
            self.stats.leaves += 2;
            self.stats.barriers += 1;
        }
        self.stats.passages += usize::from(gate.opening.is_some());
        self.gates.push(placed);
    }

    fn tally(&mut self) {
        self.stats.static_solids = self.solids.len();
        self.stats.panel_triangles = self.panels.iter().map(Panel::triangle_count).sum();
        self.stats.inset_triangles = 2 * self.insets.len();
        self.stats.skirt_triangles = 2 * self.skirts.len();
        self.stats.cap_triangles = self
            .caps
            .iter()
            .map(|cap| 8 + 2 * cap.ends.iter().filter(|&&end| end).count())
            .sum::<usize>()
            + 2 * self
                .solids
                .iter()
                .filter(|s| matches!(s.part, Part::Tower(_)))
                .count();
        self.stats.contacts = self.panels.len();
    }

    pub fn buffer_bytes(&self) -> usize {
        self.gates.capacity() * size_of::<GateFit>()
            + self.panels.capacity() * size_of::<Panel>()
            + self.insets.capacity() * size_of::<Inset>()
            + self.skirts.capacity() * size_of::<Skirt>()
            + self.solids.capacity() * size_of::<SolidFit>()
            + self.caps.capacity() * size_of::<WalkCap>()
    }

    /// Append to the host's existing material batches before tiling. The host
    /// keeps the slate roofs, upper stores and cadastral tower facades.
    pub(super) fn append_mesh(
        &self,
        limestone: &mut super::MeshData,
        paving: &mut super::MeshData,
    ) {
        mesh::append(self, limestone, paving);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FitStats {
    pub height_samples: usize,
    pub static_solids: usize,
    pub barriers: usize,
    pub leaves: usize,
    pub passages: usize,
    pub candidates: usize,
    pub tested_triangles: usize,
    pub contacts: usize,
    pub covered_intervals: usize,
    pub panel_triangles: usize,
    pub inset_triangles: usize,
    pub skirt_triangles: usize,
    /// Additional walk and tower lid triangles in append_mesh.
    pub cap_triangles: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WallFault {
    InvalidPlan,
    InvalidGate(Gate),
    UnknownSolid(Part),
    DuplicateSolid(SolidId),
    MissingHeight {
        part: Part,
        xz: Xz,
    },
    InvalidHeight {
        part: Part,
        xz: Xz,
    },
    InvalidFace(Face),
    Partition {
        face: Face,
        at: f64,
    },
    InvalidContact {
        face: Face,
        boundary: u32,
        support: SupportId,
    },
    ClaimedTwice(EdgeSlot),
    Mismatch {
        face: Face,
        slot: EdgeSlot,
        expected: Xz,
        actual: Xz,
    },
    Buried {
        face: Face,
        slot: EdgeSlot,
        point: [f32; 3],
        top: f32,
    },
    Obstruction {
        gate: Gate,
        part: Part,
    },
    MissingFloor {
        gate: Gate,
        support: SupportId,
        area: Rect,
        missing_m2: f64,
    },
    UnevenFloor {
        gate: Gate,
        support: SupportId,
        triangle: u32,
        xz: Xz,
        expected: f32,
        actual: f64,
    },
    InvalidMotion,
    NoHandoff(EdgeSlot),
}

impl std::fmt::Display for WallFault {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "wall ground: {self:?}")
    }
}

impl std::error::Error for WallFault {}

pub(super) fn plan(
    input: &WallInput<'_>,
    sample: impl Fn(Xz) -> Option<[f64; 3]>,
) -> Result<WallPlan, WallFault> {
    let mut keys = BTreeSet::new();
    let mut bind = |part| {
        let id = (input.solid_id)(part).ok_or(WallFault::UnknownSolid(part))?;
        if !keys.insert(id) {
            return Err(WallFault::DuplicateSolid(id));
        }
        Ok(id)
    };
    let mut height_samples = 0;
    let mut height = |part, xz| {
        height_samples += 1;
        let v = sample(xz).ok_or(WallFault::MissingHeight { part, xz })?;
        let y = v[0] as f32;
        if !v.into_iter().all(f64::is_finite) || !y.is_finite() || y + 0.24 <= y {
            return Err(WallFault::InvalidHeight { part, xz });
        }
        Ok(v[0])
    };

    let mut requests = BTreeMap::new();
    let mut pad_ids = BTreeSet::new();
    for &request in input.gates {
        if requests.insert(request.gate, request).is_some() || !pad_ids.insert(request.pad_id) {
            return Err(WallFault::InvalidGate(request.gate));
        }
    }
    if requests.is_empty() || input.ring && requests.len() != Gate::ALL.len() {
        return Err(WallFault::InvalidPlan);
    }

    // Even the first two approaches need the old box on the adjacent wall
    // edge. It intrudes into each throat well beyond the visual masonry.
    let layout = ring::layout(&input.city.wall_polygon_xz)?;
    let mut masonry = Vec::new();
    let mut gates = Vec::new();
    for request in requests.into_values() {
        gates.push(entrance::prepare(
            input.city,
            request,
            &layout,
            &mut bind,
            &mut height,
            &mut masonry,
        )?);
    }
    if input.ring {
        ring::prepare(layout, &gates, &mut bind, &mut height, &mut masonry)?;
    }
    masonry.sort_by_key(|m| m.part);
    Ok(WallPlan {
        gates,
        masonry,
        height_samples,
    })
}

pub(crate) fn fit(plan: &WallPlan, view: &SurfaceView<'_>) -> Result<WallFit, WallFault> {
    let mut fit = WallFit::new(plan);
    for gate in &plan.gates {
        surface::check_gate(gate, view.surface, &mut fit.stats)?;
        fit.place(gate);
    }
    sides::fit(plan, view, &mut fit)?;
    fit.tally();
    Ok(fit)
}
