//! The city curtain with its towers and its five entrances.
//!
//! `plan` reads the cadastral plan and a height at each corner. `stand` seats the
//! ring on the ground of a city, draws it and lets it stop whoever comes. The gate
//! towers themselves are houses, and the city clock moves the leaves.

// The passages of the gates are only read by the tests.
#![cfg_attr(not(test), allow(dead_code, unused_imports))]

mod entrance;
mod mesh;
mod passage;
mod ring;
mod sides;
pub(crate) mod stand;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use cathedral_sim::street_surface::Xz;

use super::plan::CityPlan;

pub(crate) use entrance::{Gate, GatePlan, GateRequest};
pub(crate) use passage::{Barrier, GateFit, Opening, Rect};
pub(crate) use ring::{Form, Masonry};
pub(crate) use sides::{Face, SolidFit, WalkCap};
pub(crate) use stand::Skirt;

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
}

#[derive(Debug, Default)]
pub(crate) struct WallFit {
    pub gates: Vec<GateFit>,
    pub skirts: Vec<Skirt>,
    pub caps: Vec<WalkCap>,
    pub solids: Vec<SolidFit>,
}

impl WallFit {
    fn place(&mut self, gate: &GatePlan) {
        self.solids.extend(gate.store);
        self.gates.push(gate.place());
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WallFault {
    InvalidPlan,
    InvalidGate(Gate),
    UnknownSolid(Part),
    DuplicateSolid(SolidId),
    MissingHeight { part: Part, xz: Xz },
    InvalidHeight { part: Part, xz: Xz },
    Obstruction { gate: Gate, part: Part },
    InvalidMotion,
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
    let mut height = |part, xz| {
        let v = sample(xz).ok_or(WallFault::MissingHeight { part, xz })?;
        let y = v[0] as f32;
        if !v.into_iter().all(f64::is_finite) || !y.is_finite() || y + 0.24 <= y {
            return Err(WallFault::InvalidHeight { part, xz });
        }
        Ok(v[0])
    };

    let mut requests = BTreeMap::new();
    for &request in input.gates {
        if requests.insert(request.gate, request).is_some() {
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
    Ok(WallPlan { gates, masonry })
}
