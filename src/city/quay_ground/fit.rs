//! Resolve one host build. Check the actual directed slots, not the
//! original edge count, the order of the input or the nearest world Y.

use super::*;
use cathedral_sim::street_surface::BoundaryPart;
use layout::Owner;

/// A proposal or a grant for one exposed *physical* interval in the host
/// ledger. Ramps have two slots and no fascia. Internal seams have none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Side {
    pub slot: EdgeSlot,
    pub solid: SolidId,
    pub support: SupportId,
    pub boundary: u32,
    pub source: BoundaryPart,
}

pub(crate) struct SurfaceView<'a> {
    pub surface: &'a StreetSurface,
    pub sides: &'a [Side],
}

pub(super) fn ends(surface: &StreetSurface, slot: EdgeSlot) -> [[f32; 3]; 2] {
    let v = surface.triangles()[slot.triangle as usize].corners;
    [0, 1].map(|i| surface.vertices()[v[(slot.edge as usize + i) % 3] as usize])
}

fn horizontal([x, _, z]: [f32; 3]) -> Xz {
    [x as f64, z as f64]
}

fn check_height(surface: &StreetSurface, slot: EdgeSlot, expected: f32) -> Result<(), QuayFault> {
    let tri = &surface.triangles()[slot.triangle as usize];
    for point in ends(surface, slot) {
        if point[1] != expected {
            return Err(QuayFault::Height {
                support: tri.support,
                patch: tri.patch,
                expected,
                point,
            });
        }
    }
    Ok(())
}

impl QuayPlan {
    /// Enumerate exactly the proposed slots for the host to arbitrate. The
    /// authoritative assignments must be returned to fit, in any order.
    pub fn sides(&self, surface: &StreetSurface) -> Result<Vec<Side>, QuayFault> {
        let mut sides = Vec::new();
        for line in &self.lines {
            let support = line.support;
            let boundary = line.id;
            let chain = surface
                .boundary(support, boundary)
                .ok_or(QuayFault::MissingChain { support, boundary })?;
            let bad = |segment, at| QuayFault::WrongChain {
                support,
                boundary,
                segment,
                at,
            };
            if chain.kind != line.kind || chain.corners.len() != chain.parts.len() + 1 {
                return Err(bad(0, 0.));
            }
            let mut segment = 0;
            let mut at = 0.;
            for (i, &part) in chain.parts.iter().enumerate() {
                if segment as usize + 1 >= line.points.len()
                    || part.segment != segment
                    || part.t0 != at
                    || part.t0 >= part.t1
                    || part.t1 > 1.
                {
                    return Err(bad(segment, at));
                }
                let a = line.points[segment as usize];
                let b = line.points[segment as usize + 1];
                for (j, t) in [(i, part.t0), (i + 1, part.t1)] {
                    let actual = horizontal(surface.vertices()[chain.corners[j] as usize]);
                    let expected = [0, 1].map(|k| f64::from((a[k] + (b[k] - a[k]) * t) as f32));
                    if actual != expected {
                        return Err(bad(segment, t));
                    }
                }
                let slot = part
                    .forward
                    .or(part.reverse)
                    .ok_or_else(|| bad(segment, at))?;
                let e = surface.edge(slot).ok_or(QuayFault::InvalidSlot(slot))?;
                if e.kind != line.kind || e.boundary != Some(boundary) {
                    return Err(QuayFault::InvalidSlot(slot));
                }
                if let Some(owner) = line.owner {
                    // The dry outline runs up the bank and around the sheds.
                    // The outer timber ring and holes leave material on the
                    // other side. The incident triangle must agree.
                    if e.other.is_some()
                        || e.link.is_some()
                        || part.forward.is_some() != matches!(owner, Owner::Fixed(_))
                    {
                        return Err(QuayFault::InvalidSlot(slot));
                    }
                    let name = match owner {
                        Owner::Fixed(name) => name,
                        Owner::Timber(p) => {
                            let plate = self.plate(p);
                            let [u, v] = ends(surface, slot).map(horizontal);
                            if surface.triangles()[slot.triangle as usize].patch != plate.patch {
                                return Err(QuayFault::InvalidSlot(slot));
                            }
                            plate
                                .panels
                                .iter()
                                .find(|(_, r)| r.covers(u) && r.covers(v))
                                .ok_or(QuayFault::InvalidSlot(slot))?
                                .0
                        }
                    };
                    sides.push(Side {
                        slot,
                        solid: self.solids[&name],
                        support,
                        boundary,
                        source: part,
                    });
                } else if line.kind == EdgeKind::Seam {
                    let mate = e.other.ok_or(QuayFault::InvalidSlot(slot))?;
                    if Some(mate) != part.reverse
                        || e.link.is_some()
                        || surface.edge(mate).is_none_or(|m| m.other != Some(slot))
                    {
                        return Err(QuayFault::InvalidSlot(slot));
                    }
                }
                if part.t1 == 1. {
                    segment += 1;
                    at = 0.;
                } else {
                    at = part.t1;
                }
            }
            if segment as usize + 1 != line.points.len() || at != 0. {
                return Err(bad(segment, at));
            }
        }
        Ok(sides)
    }
}

// Never accept a remnant of the old plate under the named riverbank.
// Contact along the shore is allowed. Check strict overlap on the two
// rectangle axes and the three edge normals of the upward triangle.
fn dry_bank(plan: &QuayPlan, surface: &StreetSurface) -> Result<(), QuayFault> {
    for landing in plan.landings() {
        let support = landing.keys.land;
        let bounds = Rect {
            min: [plan.water.bounds.min[0], landing.ends[0][1]],
            max: landing.ends[1],
        };
        let mut fault = None;
        surface.visit_bounds(support, bounds.min, bounds.max, |triangle| {
            if fault.is_some() {
                return;
            }
            let face = &surface.triangles()[triangle as usize];
            let t = face
                .corners
                .map(|i| horizontal(surface.vertices()[i as usize]));
            for k in 0..2 {
                if t.iter().all(|p| p[k] >= bounds.max[k])
                    || t.iter().all(|p| p[k] <= bounds.min[k])
                {
                    return;
                }
            }
            for i in 0..3 {
                let [x, z] = t[i];
                let [u, v] = t[(i + 1) % 3];
                if bounds
                    .corners()
                    .into_iter()
                    .all(|[a, b]| (u - x) * (b - z) >= (v - z) * (a - x))
                {
                    return;
                }
            }
            fault = Some(QuayFault::LandInWater {
                support,
                patch: face.patch,
                triangle,
                reach: landing.keys.reach,
            });
        });
        if let Some(e) = fault {
            return Err(e);
        }
    }
    Ok(())
}

/// Check both authorizations even when the geometric partners are present.
/// The returned height comes from a delivered corner, never a new f32 sum.
fn landings(plan: &QuayPlan, surface: &StreetSurface, stats: &mut Stats) -> Result<f32, QuayFault> {
    let mut height = None;
    for landing in &plan.landings {
        let keys = landing.keys;
        let chain = surface
            .boundary(keys.wood, keys.wood_edge)
            .ok_or(QuayFault::InvalidLanding(keys.reach))?;
        let arm = plan.plate(Platform::Arm(keys.reach));
        for part in &chain.parts {
            let from = part
                .forward
                .or(part.reverse)
                .ok_or(QuayFault::InvalidLanding(keys.reach))?;
            let to = surface
                .edge(from)
                .and_then(|e| e.other)
                .ok_or(QuayFault::NoHandoff {
                    slot: from,
                    link: keys.ashore,
                })?;
            if surface.triangles()[from.triangle as usize].patch != arm.patch {
                return Err(QuayFault::InvalidSlot(from));
            }
            for (slot, mate, id) in [(from, to, keys.ashore), (to, from, keys.aboard)] {
                let err = QuayFault::NoHandoff { slot, link: id };
                let link = surface.link(id).ok_or(err)?;
                let edge = surface.edge(slot).ok_or(err)?;
                let back = surface.edge(mate).ok_or(err)?;
                let a = surface.triangles()[slot.triangle as usize].support;
                let b = surface.triangles()[mate.triangle as usize].support;
                let [u, v] = ends(surface, slot);
                if edge.kind != EdgeKind::Ramp
                    || edge.link != Some(id)
                    || edge.other != Some(mate)
                    || link.from != a
                    || link.to != b
                    || edge.boundary != Some(link.from_edge.id)
                    || back.boundary != Some(link.to_edge.id)
                    || ends(surface, mate) != [v, u]
                    || (slot == to && (a != keys.land || edge.boundary != Some(keys.land_edge)))
                {
                    return Err(err);
                }
                check_height(surface, slot, plan.water.deck_y() as f32)?;
                height = Some(u[1]);
            }
            stats.landing_intervals += 1;
        }
    }
    height.ok_or(QuayFault::InvalidInput)
}

fn allocations(
    plan: &QuayPlan,
    view: &SurfaceView<'_>,
    proposed: &[Side],
    top: f32,
) -> Result<BTreeMap<u8, f32>, QuayFault> {
    let mut ledger = BTreeMap::new();
    for &side in view.sides {
        if ledger.insert(side.slot, side).is_some() {
            return Err(QuayFault::DuplicateSide(side.slot));
        }
    }
    let mut bases = BTreeMap::new();
    for side in proposed {
        let slot = side.slot;
        let assigned = ledger.remove(&slot).ok_or(QuayFault::MissingSide(slot))?;
        if assigned.solid != side.solid {
            return Err(QuayFault::WrongOwner {
                slot,
                expected: side.solid,
                actual: assigned.solid,
            });
        }
        if assigned != *side {
            return Err(QuayFault::InvalidSlot(slot));
        }
        let k = plan
            .lines
            .binary_search_by_key(&side.boundary, |l| l.id)
            .unwrap();
        if let Some(Owner::Fixed(Part::Shed(n))) = plan.lines[k].owner {
            let base = bases.entry(n).or_insert(top);
            for [_, y, _] in ends(view.surface, slot) {
                if y <= plan.footing_y {
                    return Err(QuayFault::Obstruction(Part::Shed(n)));
                }
                *base = (*base).max(y);
            }
        } else {
            // The mouth of the bank and the whole exposed edge share
            // the working freeboard, including both ends on flat terrain.
            check_height(view.surface, slot, top)?;
        }
    }
    if let Some((&slot, _)) = ledger.first_key_value() {
        return Err(QuayFault::UnknownSide(slot));
    }
    Ok(bases)
}

pub(crate) fn fit(plan: &QuayPlan, view: &SurfaceView<'_>) -> Result<QuayFit, QuayFault> {
    let proposed = plan.sides(view.surface)?;
    dry_bank(plan, view.surface)?;
    let mut out = QuayFit {
        water: plan.water,
        solids: Vec::with_capacity(plan.members.len()),
        fixtures: Vec::new(),
        batches: Batches::default(),
        stats: Stats::default(),
    };
    let top = landings(plan, view.surface, &mut out.stats)?;
    let bases = allocations(plan, view, &proposed, top)?;
    structure::place(plan, view.surface, top, &bases, &mut out)?;
    mesh::build(plan, view.surface, &proposed, top, &bases, &mut out)?;
    out.stats.buffer_bytes += out.solids.capacity() * size_of::<Solid>()
        + out.fixtures.capacity() * size_of::<Fixture>()
        + out
            .solids
            .iter()
            .map(|s| match &s.footprint {
                Footprint::Box(_) => 0,
                Footprint::Prism(p) => p.capacity() * size_of::<[f32; 2]>(),
            })
            .sum::<usize>();
    Ok(out)
}
