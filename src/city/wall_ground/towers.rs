//! Cut the two gate towers out of the street *before* triangulation.
//! Use the same collision footprints as the opening for provenance, then
//! cut the visible stone. Projecting the larger boxes would hide real faces.

mod outline;

use super::{
    Contact, Face, Form, Frontage, Gate, GatePlan, Masonry, Opening, Part, Rect, SolidId,
    SupportId, WallPlan, Xz, ring,
};
use std::collections::BTreeSet;

/// The source of a single segment on the proposed street boundary.
/// The parameters always increase on the original masonry face, even
/// when the boundary traverses that interval in the opposite direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TowerSpan {
    pub face: Face,
    pub solid: SolidId,
    pub along: [f64; 2],
    pub reverse: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TowerChain {
    pub tower: Part,
    /// Open polyline, street on the left by default. Segment i runs from
    /// `xz[i]` to `xz[i+1]` and has exactly one source in `spans[i]`.
    pub xz: Vec<Xz>,
    pub spans: Vec<TowerSpan>,
}

impl TowerChain {
    /// Reverse the actual source polyline. Reversing only an EdgeRef when
    /// closing a patch does not change the source and needs no such call.
    pub fn reverse(&mut self) {
        self.xz.reverse();
        self.spans.reverse();
        for span in &mut self.spans {
            span.reverse = !span.reverse;
        }
    }

    /// Use when this whole polyline is a single Wall boundary. T1B may
    /// refine it freely. If the host splits the source itself, use spans
    /// and divide along at the corresponding fractions before calling fit.
    pub fn frontages(
        &self,
        support: SupportId,
        boundary: u32,
    ) -> impl Iterator<Item = Frontage> + '_ {
        (0u32..)
            .zip(&self.spans)
            .map(move |(segment, span)| Frontage {
                face: span.face,
                solid: span.solid,
                along: span.along,
                contact: Contact::Street {
                    support,
                    boundary,
                    segment,
                    interval: [0., 1.],
                    reverse: span.reverse,
                },
            })
    }
}

#[derive(Debug)]
pub(crate) struct TowerChains {
    /// Only this gate, its flanks and the contiguous runs up to and
    /// including one clear outer bay. Pass this plan to the existing fit.
    /// The sample count is that of the original plan, shared by all cuts.
    pub plan: WallPlan,
    /// Ordered by cadastral suffix, not by the storage order of masonry.
    pub chains: [TowerChain; 2],
    /// No street slot exists where the bodies overlap. Add these rows
    /// exactly once to the two chains' exposed frontages.
    pub covered: Vec<Frontage>,
}

impl TowerChains {
    /// Owned buffers only, as for WallPlan. No copy of StreetSurface.
    pub fn buffer_bytes(&self) -> usize {
        self.plan.buffer_bytes()
            + self.covered.capacity() * size_of::<Frontage>()
            + self
                .chains
                .iter()
                .map(|chain| {
                    chain.xz.capacity() * size_of::<Xz>()
                        + chain.spans.capacity() * size_of::<TowerSpan>()
                })
                .sum::<usize>()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TowerFault {
    Gate(Gate),
    Missing(Part),
    Duplicate(Part),
    DuplicateSolid(SolidId),
    Detached(Part),
    Pair {
        tower: Part,
        other: Part,
    },
    Height {
        part: Part,
        expected: f64,
        actual: f64,
    },
    Gap {
        face: Face,
        at: Xz,
    },
    Ambiguous {
        face: Face,
        at: Xz,
    },
    Precision {
        face: Face,
        at: Xz,
    },
}

impl std::fmt::Display for TowerFault {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "gate tower: {self:?}")
    }
}

impl std::error::Error for TowerFault {}

impl WallPlan {
    /// Derive the two interrupted runs from a ring plan. A detached tower,
    /// a missing bay or an ambiguous union is not a request to bridge a gap.
    pub fn tower_chains(&self, gate: Gate) -> Result<TowerChains, TowerFault> {
        let mut matches = self.gates.iter().filter(|g| g.gate == gate);
        let g = matches.next().ok_or(TowerFault::Gate(gate))?;
        let opening = g.opening.ok_or(TowerFault::Gate(gate))?;
        let store = g.store.ok_or(TowerFault::Gate(gate))?;
        if matches.next().is_some() || store.part != Part::Store(gate) || g.blocked_by.is_some() {
            return Err(TowerFault::Gate(gate));
        }
        let datum = g.seat.world_y as f32;
        height(store.part, datum.into(), store.datum_y.into())?;
        height(
            store.part,
            (datum + opening.headroom_m as f32).into(),
            store.bottom_y.into(),
        )?;
        let mut ids = BTreeSet::from([store.solid]);
        if let Some(b) = g.barrier {
            height(Part::Barrier(gate), datum.into(), b.bottom_y.into())?;
            if !ids.insert(b.solid) {
                return Err(TowerFault::DuplicateSolid(b.solid));
            }
        }

        let mut masonry = Vec::new();
        let mut covered = Vec::new();
        let mut build = |suffix| {
            let part = Part::Flank(gate, suffix);
            let mut candidates = self.masonry.iter().filter(|m| m.part == part);
            let tower = candidates.next().ok_or(TowerFault::Missing(part))?;
            if candidates.next().is_some() {
                return Err(TowerFault::Duplicate(part));
            }
            let (arm, outer_edge) = arm_at(g, opening, tower, &self.masonry)?;
            for body in std::iter::once(tower).chain(arm.iter().copied()) {
                if !ids.insert(body.solid) {
                    return Err(TowerFault::DuplicateSolid(body.solid));
                }
                masonry.push(*body);
            }
            outline::trace(tower, &arm, outer_edge, &mut covered)
        };
        let chains = [build(1)?, build(2)?];
        masonry.sort_by_key(|m| m.part);
        covered.sort_by(|a, b| a.face.cmp(&b.face).then(a.along[0].total_cmp(&b.along[0])));
        Ok(TowerChains {
            plan: WallPlan {
                gates: vec![g.clone()],
                masonry,
                height_samples: self.height_samples,
            },
            chains,
            covered,
        })
    }
}

fn height(part: Part, expected: f64, actual: f64) -> Result<(), TowerFault> {
    if actual != expected || !(actual as f32).is_finite() {
        return Err(TowerFault::Height {
            part,
            expected,
            actual,
        });
    }
    Ok(())
}

fn station(m: &Masonry, end: usize) -> Xz {
    let a = m.outline[end];
    let b = m.outline[3 - end];
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

fn curtain(part: Part) -> Option<((u32, u32), u32)> {
    match part {
        Part::Curtain { edge, run, bay } => Some(((edge, run), bay)),
        _ => None,
    }
}

/// Pick the actual run penetrating this flank, then walk *from the gate*
/// to its last overlap. At Stone the first bay ends short of the tower.
/// At River one gate end is buried and the other projects into the throat.
fn arm_at<'a>(
    g: &GatePlan,
    opening: Opening,
    tower: &Masonry,
    bodies: &'a [Masonry],
) -> Result<(Vec<&'a Masonry>, u8), TowerFault> {
    let part = tower.part;
    let wrong = |other| TowerFault::Pair { tower: part, other };
    let extent = Rect::bounds(&tower.outline);
    let seat = Rect::bounds(&g.seat.ring_xz);
    let axis = 1 - g.gate.depth_axis();
    let centre = g.gate.center()[axis];
    let side = usize::from(extent.min[axis] > centre);
    if !matches!(tower.form, Form::Flank { .. })
        || !extent.valid()
        || tower.footprint != tower.outline
        || !tower
            .outline
            .iter()
            .all(|&q| seat.contains(q) && extent.corners().contains(&q))
        || side == 0 && extent.max[axis] >= centre
    {
        return Err(wrong(Part::Store(g.gate)));
    }
    for y in tower.datum {
        height(part, g.seat.world_y, y)?;
    }
    let inward = |r: Rect| if side == 0 { r.max[axis] } else { r.min[axis] };
    if let Some(gear) = g.barrier
        && (inward(extent) != f64::from(gear.z[side])
            || part != Part::Flank(g.gate, side as u8 + 1))
    {
        return Err(wrong(Part::Barrier(g.gate)));
    }

    let (arm, outer) = connected_run(g, part, extent, side, bodies)?;

    // The part named by the opening must be the actual limiting box,
    // even if another bay of the very same run was supplied by mistake.
    let bound = opening.sides[side];
    let limit = if side == 0 {
        opening.strip.min[axis]
    } else {
        opening.strip.max[axis]
    };
    let mut found = false;
    for body in std::iter::once(tower).chain(arm.iter().copied()) {
        let r = Rect::bounds(&body.footprint);
        if !seat.touches(r) {
            continue;
        }
        let x = inward(r);
        if (side == 0 && x > limit) || (side == 1 && x < limit) {
            return Err(wrong(body.part));
        }
        found |= body.part == bound && x == limit;
    }
    if !found {
        return Err(wrong(bound));
    }
    Ok((arm, outer))
}

/// The selected bays stay in polygon order so that edge 1 and edge 3
/// at every joint can be checked against the original walk and stone.
fn connected_run<'a>(
    g: &GatePlan,
    part: Part,
    extent: Rect,
    side: usize,
    bodies: &'a [Masonry],
) -> Result<(Vec<&'a Masonry>, u8), TowerFault> {
    let wrong = |other| TowerFault::Pair { tower: part, other };
    let axis = 1 - g.gate.depth_axis();
    let mut run = None;
    let mut hits = BTreeSet::new();
    for body in bodies {
        if body.part == part || !extent.touches(Rect::bounds(&body.outline)) {
            continue;
        }
        let gap = ring::margin(body.outline, extent).map_err(|_| wrong(body.part))?;
        if gap > 0. {
            continue;
        }
        // Keep exact contacts for the segment test. It can name the
        // actual face and vertex if the end just touches the flank.
        let (id, _) = curtain(body.part).ok_or_else(|| wrong(body.part))?;
        if run.is_some_and(|r| r != id) {
            return Err(wrong(body.part));
        }
        run = Some(id);
        hits.insert(body.part);
    }
    let id = run.ok_or(TowerFault::Detached(part))?;
    let mut arm: Vec<_> = bodies
        .iter()
        .filter(|m| curtain(m.part).is_some_and(|(key, _)| key == id))
        .collect();
    arm.sort_unstable_by_key(|m| m.part);
    for pair in arm.windows(2) {
        if pair[0].part == pair[1].part {
            return Err(TowerFault::Duplicate(pair[0].part));
        }
    }
    let first = *arm.first().ok_or(TowerFault::Detached(part))?;
    let toward_positive = station(first, 1)[axis] > station(first, 0)[axis];
    let ascending = toward_positive == (side == 1);
    let touches = |m: &&Masonry| hits.contains(&m.part);
    let (last, outer) = if ascending {
        (arm.iter().rposition(touches), 1)
    } else {
        (arm.iter().position(touches), 3)
    };
    let last = last.ok_or(TowerFault::Detached(part))?;
    if (ascending && last + 1 == arm.len()) || (!ascending && last == 0) {
        let m = arm[last];
        return Err(TowerFault::Gap {
            face: Face {
                part: m.part,
                edge: outer,
            },
            at: m.outline[usize::from(outer)],
        });
    }
    if ascending {
        arm.truncate(last + 2);
    } else {
        arm.drain(..last - 1);
    }
    check_run(&arm, g, part, toward_positive, ascending)?;
    Ok((arm, outer))
}

fn check_run(
    arm: &[&Masonry],
    g: &GatePlan,
    tower: Part,
    toward_positive: bool,
    ascending: bool,
) -> Result<(), TowerFault> {
    let seat = Rect::bounds(&g.seat.ring_xz);
    let axis = 1 - g.gate.depth_axis();
    for (i, &m) in arm.iter().enumerate() {
        let part = m.part;
        let Form::Curtain { ends, walk } = m.form else {
            return Err(TowerFault::Pair { tower, other: part });
        };
        let face = |edge| Face { part, edge };
        let expected = [ascending && i == 0, !ascending && i + 1 == arm.len()];
        for end in 0..2 {
            let at = station(m, end);
            let edge = if end == 0 { 3 } else { 1 };
            if ends[end] != expected[end] {
                return Err(if ends[end] {
                    TowerFault::Ambiguous {
                        face: face(edge),
                        at,
                    }
                } else {
                    TowerFault::Gap {
                        face: face(edge),
                        at,
                    }
                });
            }
            height(part, m.datum[end], m.datum[3 - end])?;
            // Only the original stations inside the seat are locked. The
            // cut through a sloping outer bay need not be at the seat datum.
            if seat.contains(at) {
                height(part, g.seat.world_y, m.datum[end])?;
            }
        }
        let delta = station(m, 1)[axis] - station(m, 0)[axis];
        if delta == 0. || (delta > 0.) != toward_positive {
            return Err(TowerFault::Ambiguous {
                face: face(0),
                at: m.outline[0],
            });
        }
        if i > 0 {
            let prev = arm[i - 1];
            let Form::Curtain {
                walk: prev_walk, ..
            } = prev.form
            else {
                return Err(TowerFault::Missing(prev.part));
            };
            let next_bay = curtain(prev.part).and_then(|(id, n)| n.checked_add(1).map(|k| (id, k)));
            if next_bay != curtain(part)
                || prev.outline[1] != m.outline[0]
                || prev.outline[2] != m.outline[3]
                || prev_walk[1] != walk[0]
                || prev_walk[2] != walk[3]
            {
                return Err(TowerFault::Gap {
                    face: face(3),
                    at: m.outline[0],
                });
            }
            height(part, prev.datum[1], m.datum[0])?;
        }
    }
    Ok(())
}
