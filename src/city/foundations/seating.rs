//! Follow the actual chain, including sweep subdivisions not known at plan time.
//! Each interval has one owner even if the other patch sees it in reverse.

use std::collections::{BTreeMap, BTreeSet};

use super::{geometry::*, *};
use cathedral_sim::street_surface::{BoundaryPart, EdgeKind, TriangleEdge};

#[derive(Clone, Copy)]
struct Piece {
    slot: EdgeSlot,
    owner: Owner,
    segment: usize,
    interval: [f64; 2],
    station: [f64; 2],
    vertices: [Vertex; 2],
}

struct Bindings<'a> {
    plan: &'a FoundationPlan,
    view: &'a SurfaceView<'a>,
    owners: BTreeMap<EdgeSlot, Owner>,
    chains: BTreeMap<BoundaryKey, &'a BoundaryChain>,
}

impl<'a> Bindings<'a> {
    fn new(plan: &'a FoundationPlan, view: &'a SurfaceView<'a>) -> Result<Self, FoundationError> {
        let mut owners = BTreeMap::new();
        for &Assignment { slot, owner } in view.assignments {
            if owners.insert(slot, owner).is_some() {
                return Err(FoundationError {
                    slot: Some(slot),
                    ..FoundationError::new(&plan.building, Fault::InvalidOwner)
                });
            }
        }
        let mut chains = BTreeMap::new();
        let mut corners = BTreeMap::new();
        for &chain in view.boundaries {
            let key = BoundaryKey {
                support: chain.support,
                id: chain.id,
            };
            if chain.corners.len() < 2
                || chain.corners.len() != chain.parts.len() + 1
                || chains.insert(key, chain).is_some()
            {
                return Err(FoundationError {
                    boundary: Some(key),
                    ..FoundationError::new(&plan.building, Fault::BrokenChain)
                });
            }
            // Adjacent wall chains on a support must meet at one index.
            // Different levels can use the same XZ on separate supports.
            for &id in &chain.corners {
                let invalid = |fault| FoundationError {
                    boundary: Some(key),
                    support: Some(key.support),
                    ..FoundationError::new(&plan.building, fault)
                };
                let v = *view
                    .vertices
                    .get(id as usize)
                    .ok_or_else(|| invalid(Fault::InvalidTriangle))?;
                let key_xz = xz(v).map(|p| if p == 0. { 0 } else { (p as f32).to_bits() });
                if corners
                    .insert((key.support, key_xz), id)
                    .is_some_and(|prev| prev != id)
                {
                    return Err(invalid(Fault::BrokenChain).at(xz(v)));
                }
            }
        }
        Ok(Self {
            plan,
            view,
            owners,
            chains,
        })
    }

    fn side(&self, slot: EdgeSlot) -> Option<(&Triangle, TriangleEdge, [u32; 2])> {
        let t = self.view.triangles.get(slot.triangle as usize)?;
        let i = slot.edge as usize;
        let edge = *t.edges.get(i)?;
        Some((t, edge, [t.corners[i], t.corners[(i + 1) % 3]]))
    }

    fn pair(&self, [i, j]: [u32; 2]) -> Option<[Vertex; 2]> {
        let a = *self.view.vertices.get(i as usize)?;
        let b = *self.view.vertices.get(j as usize)?;
        (xz(a) != xz(b) && a.into_iter().chain(b).all(f32::is_finite)).then_some([a, b])
    }

    /// Check the geometric partner separately from a travel permission.
    fn validate_side(
        &self,
        chain: &BoundaryChain,
        slot: EdgeSlot,
        ids: [u32; 2],
    ) -> Result<(), Fault> {
        let (triangle, side, indices) = self.side(slot).ok_or(Fault::InvalidTriangle)?;
        coverage::triangle(self.view, slot.triangle).ok_or(Fault::InvalidTriangle)?;
        if triangle.support != chain.support
            || indices != ids
            || side.boundary != Some(chain.id)
            || side.kind != chain.kind
        {
            return Err(Fault::BrokenChain);
        }
        let ab = self.pair(ids).ok_or(Fault::BrokenChain)?;
        if side.link.is_some()
            && !matches!(
                side.kind,
                EdgeKind::Ramp | EdgeKind::Stair | EdgeKind::Threshold
            )
        {
            return Err(Fault::InvalidMate);
        }
        if let Some(other) = side.other {
            coverage::triangle(self.view, other.triangle).ok_or(Fault::InvalidMate)?;
            let (mate, back, ba) = self.side(other).ok_or(Fault::InvalidMate)?;
            let [b, a] = self.pair(ba).ok_or(Fault::InvalidMate)?;
            if slot == other
                || back.other != Some(slot)
                || ab.map(xz) != [xz(a), xz(b)]
                || (mate.support == triangle.support && ab != [a, b])
            {
                return Err(Fault::InvalidMate);
            }
        } else if side.link.is_some() {
            return Err(Fault::InvalidMate);
        }
        Ok(())
    }

    fn incident(&self, chain: &BoundaryChain, i: usize) -> Result<(), Fault> {
        let part = &chain.parts[i];
        let (a, b) = (chain.corners[i], chain.corners[i + 1]);
        if let Some(slot) = part.forward {
            self.validate_side(chain, slot, [a, b])?;
        }
        if let Some(slot) = part.reverse {
            self.validate_side(chain, slot, [b, a])?;
        }
        match (part.forward, part.reverse) {
            (None, None) => Err(Fault::BrokenChain),
            (Some(f), Some(r)) if self.side(f).and_then(|(_, e, _)| e.other) != Some(r) => {
                Err(Fault::InvalidMate)
            }
            _ => Ok(()),
        }
    }

    fn assigned(&self, part: &BoundaryPart) -> Option<(EdgeSlot, Owner)> {
        let mut found = [part.forward, part.reverse]
            .into_iter()
            .flatten()
            .filter_map(|s| self.owners.get(&s).map(|&owner| (s, owner)));
        let one = found.next()?;
        found.next().is_none().then_some(one)
    }

    fn pieces(
        &self,
        line: &BoundaryPlan,
        used: &mut BTreeSet<EdgeSlot>,
    ) -> Result<Vec<Piece>, FoundationError> {
        let err = |fault| FoundationError {
            boundary: Some(line.key),
            edge: line.edge,
            solid: Some(line.solid),
            support: Some(line.key.support),
            ..FoundationError::new(&self.plan.building, fault)
        };
        let chain = *self
            .chains
            .get(&line.key)
            .ok_or_else(|| err(Fault::MissingBoundary))?;
        let source = &line.xz;
        if source.len() < 2 {
            return Err(err(Fault::InvalidBoundary));
        }
        let first = self
            .view
            .vertices
            .get(chain.corners[0] as usize)
            .ok_or_else(|| err(Fault::InvalidTriangle))?;
        let reversed = xz(*first) != delivered(source[0]);
        let mut pieces = Vec::with_capacity(chain.parts.len());
        let (mut segment, mut next, mut station) = (0usize, 0., line.start);
        for k in 0..chain.parts.len() {
            let i = if reversed {
                chain.parts.len() - 1 - k
            } else {
                k
            };
            let part = &chain.parts[i];
            let j = part.segment as usize;
            let [lo, hi] = if reversed {
                [1. - part.t1, 1. - part.t0]
            } else {
                [part.t0, part.t1]
            };
            let local = |fault| FoundationError {
                slot: part.forward.or(part.reverse),
                triangle: part.forward.or(part.reverse).map(|s| s.triangle),
                station: Some(
                    station
                        + source
                            .get(segment..=segment + 1)
                            .map_or(0., |p| len(sub(p[1], p[0])) * lo),
                ),
                ..err(fault)
            };
            if j >= source.len() - 1
                || segment >= source.len() - 1
                || (if reversed { source.len() - 2 - j } else { j }) != segment
                || lo != next
                || !(lo < hi && hi <= 1.)
            {
                return Err(local(Fault::BrokenChain));
            }
            self.incident(chain, i).map_err(local)?;
            let (slot, owner) = self
                .assigned(part)
                .ok_or_else(|| local(Fault::InvalidOwner))?;
            if !used.insert(slot) || matches!(owner, Owner::House(id) if id != line.solid) {
                return Err(local(Fault::InvalidOwner));
            }
            if matches!(owner, Owner::House(_))
                && !matches!(
                    chain.kind,
                    EdgeKind::Wall | EdgeKind::Limit | EdgeKind::Drop
                )
            {
                // In particular, never infer a plinth across a water edge,
                // open arch, shared street seam, ramp or door link.
                return Err(local(Fault::InvalidBoundary));
            }
            let mut ids = [chain.corners[i], chain.corners[i + 1]];
            if reversed {
                ids.reverse();
            }
            let vertices = self.pair(ids).ok_or_else(|| local(Fault::BrokenChain))?;
            let a = source[segment];
            let b = source[segment + 1];
            let length = len(sub(b, a));
            for (p, t) in vertices.into_iter().zip([lo, hi]) {
                let expected = lerp(a, b, t);
                if !on_source(xz(p), expected, t) {
                    return Err(FoundationError {
                        station: Some(station + length * t),
                        slot: Some(slot),
                        triangle: Some(slot.triangle),
                        ..err(Fault::BrokenChain).at(xz(p))
                    });
                }
                // The threshold abuts this very wall. Check the shared
                // vertices directly, even if a caller's search omits them.
                for pad in &self.plan.pads {
                    if let Some(door) = pad.door
                        && Some(door.opening.edge) == line.edge
                        && pad.support == line.key.support
                        && on_edge(xz(p), pad.outline[0], pad.outline[1])
                        && p[1] != pad.world_y as f32
                    {
                        return Err(FoundationError {
                            access: Some(pad.id),
                            station: Some(station + length * t),
                            slot: Some(slot),
                            triangle: Some(slot.triangle),
                            ..err(Fault::NotLevel)
                                .at(xz(p))
                                .values(pad.world_y, p[1] as f64)
                        });
                    }
                }
            }
            pieces.push(Piece {
                slot,
                owner,
                segment,
                interval: [lo, hi],
                vertices,
                station: [station + length * lo, station + length * hi],
            });
            next = hi;
            if hi == 1. {
                segment += 1;
                next = 0.;
                station += length;
            }
        }
        if segment + 1 != source.len() || next != 0. {
            return Err(FoundationError {
                station: Some(station),
                ..err(Fault::BrokenChain)
            });
        }
        Ok(pieces)
    }

    fn crossings(&self, pad: &Pad) -> Result<(), FoundationError> {
        for link in &pad.crossings {
            let err = || FoundationError {
                access: Some(pad.id),
                support: Some(link.from.support),
                boundary: Some(link.from),
                ..FoundationError::new(&self.plan.building, Fault::MissingLink)
            };
            let chain = *self.chains.get(&link.from).ok_or_else(err)?;
            let target = *self.chains.get(&link.to).ok_or_else(err)?;
            if chain.parts.len() != target.parts.len() {
                return Err(err());
            }
            let first = |c: &BoundaryChain| xz(self.view.vertices[c.corners[0] as usize]);
            let reverse = first(chain) != first(target);
            for (i, p) in chain.parts.iter().enumerate() {
                let j = if reverse {
                    target.parts.len() - 1 - i
                } else {
                    i
                };
                let part = &target.parts[j];
                for (line, k) in [(chain, i), (target, j)] {
                    self.incident(line, k).map_err(|fault| FoundationError {
                        fault,
                        slot: line.parts[k].forward.or(line.parts[k].reverse),
                        boundary: Some(BoundaryKey {
                            support: line.support,
                            id: line.id,
                        }),
                        support: Some(line.support),
                        ..err()
                    })?;
                }
                let valid = [p.forward, p.reverse].into_iter().flatten().any(|slot| {
                    let Some((_, side, ab)) = self.side(slot) else {
                        return false;
                    };
                    let Some((other, back, ba)) = side.other.and_then(|s| self.side(s)) else {
                        return false;
                    };
                    if side.link != Some(link.id)
                        || other.support != link.to.support
                        || back.boundary != Some(link.to.id)
                        || side.other != part.forward.or(part.reverse)
                    {
                        return false;
                    }
                    let (Some(a), Some([q, r])) = (self.pair(ab), self.pair(ba)) else {
                        return false;
                    };
                    if !edges(&pad.outline).any(|(s, t)| a.iter().all(|&v| on_edge(xz(v), s, t))) {
                        return false;
                    }
                    a.into_iter().zip([r, q]).all(|(from, to)| {
                        let y = if pad.support == link.from.support {
                            from[1]
                        } else {
                            to[1]
                        };
                        if y != pad.world_y as f32 {
                            return false;
                        }
                        use EdgeKind::{Ramp, Stair, Threshold};
                        match (side.kind, back.kind) {
                            (Ramp, Ramp | Stair | Threshold) | (Stair | Threshold, Ramp) => {
                                from == to
                            }
                            (Stair | Threshold, Stair | Threshold) => {
                                from[1].max(to[1]) <= from[1].min(to[1]) + 0.22
                            }
                            _ => false,
                        }
                    })
                });
                if !valid {
                    return Err(FoundationError {
                        slot: p.forward.or(p.reverse),
                        xz: Some(xz(self.view.vertices[chain.corners[i] as usize])),
                        triangle: p.forward.or(p.reverse).map(|s| s.triangle),
                        ..err()
                    });
                }
            }
        }
        Ok(())
    }
}

/// End stations must be bit-for-bit deliverable. At a new interior split
/// allow one ULP when reconstructing the fraction from the opposite end.
/// Geometry always uses the delivered vertex itself.
fn on_source(actual: Xz, expected: Xz, t: f64) -> bool {
    actual.into_iter().zip(expected).all(|(a, b)| {
        let (a, b) = (a as f32, b as f32);
        a == b || (t > 0. && t < 1. && (a == b.next_up() || a == b.next_down()))
    })
}

/// Consume the final support mesh once. Never grade it here. For a wall
/// straddling its datum, raise the end of the wall cut on the high side.
/// The triangular return and the wall share this same line. No new vertex is
/// inserted partway along a delivered street edge.
pub fn fit(
    plan: &FoundationPlan,
    view: &SurfaceView<'_>,
) -> Result<FoundationFit, FoundationError> {
    for pad in &plan.pads {
        if !valid(&pad.outline, true) || !finite(pad.world_y) {
            return Err(FoundationError {
                access: Some(pad.id),
                support: Some(pad.support),
                ..FoundationError::new(&plan.building, Fault::InvalidAccess)
            });
        }
    }
    let bindings = Bindings::new(plan, view)?;
    let mut used = BTreeSet::new();
    let mut fit = FoundationFit::default();
    let mut seats = BTreeMap::<SolidId, Seat>::new();
    for line in &plan.boundaries {
        if matches!(line.role, Role::Crest { .. }) {
            continue;
        }
        let lower = bindings.pieces(line, &mut used)?;
        let error = |fault| FoundationError {
            boundary: Some(line.key),
            support: Some(line.key.support),
            edge: line.edge,
            solid: Some(line.solid),
            ..FoundationError::new(&plan.building, fault)
        };
        let upper = if let Role::Toe { crest } = line.role {
            let other = plan
                .boundaries
                .iter()
                .find(|p| p.key == crest)
                .ok_or_else(|| error(Fault::MissingBoundary))?;
            let pieces = bindings.pieces(other, &mut used)?;
            if pieces.len() != lower.len() {
                let i = lower
                    .iter()
                    .zip(&pieces)
                    .take_while(|(a, b)| xz(a.vertices[1]) == xz(b.vertices[1]))
                    .count();
                let (piece, key) = match (lower.get(i), pieces.get(i)) {
                    (Some(a), Some(b)) if b.station[1] < a.station[1] => (b, crest),
                    (Some(a), _) => (a, line.key),
                    (_, Some(b)) => (b, crest),
                    _ => return Err(error(Fault::UnequalStations)),
                };
                return Err(FoundationError {
                    boundary: Some(key),
                    support: Some(key.support),
                    slot: Some(piece.slot),
                    triangle: Some(piece.slot.triangle),
                    station: Some(piece.station[1]),
                    ..error(Fault::UnequalStations).at(xz(piece.vertices[1]))
                });
            }
            Some(pieces)
        } else {
            None
        };
        for (i, p) in lower.iter().enumerate() {
            let at = |fault, j: usize| FoundationError {
                slot: Some(p.slot),
                triangle: Some(p.slot.triangle),
                station: Some(p.station[j]),
                ..error(fault).at(xz(p.vertices[j]))
            };
            let foot = p.vertices;
            let (join, crest_slot, normal) = if let Some(top) = &upper {
                let q = top[i];
                if p.owner != q.owner {
                    return Err(at(Fault::InvalidOwner, 0));
                }
                for j in 0..2 {
                    if xz(foot[j]) != xz(q.vertices[j]) || p.segment != q.segment {
                        return Err(at(Fault::UnequalStations, j));
                    }
                    if foot[j][1] > q.vertices[j][1] {
                        return Err(at(Fault::GroundTooHigh, j)
                            .values(q.vertices[j][1] as f64, foot[j][1] as f64));
                    }
                }
                (
                    q.vertices,
                    Some(q.slot),
                    outward(xz(foot[0]), xz(foot[1]), 1.),
                )
            } else if let Role::Wall { highest, outward } = line.role {
                if matches!(p.owner, Owner::House(_)) {
                    for (j, v) in foot.iter().enumerate() {
                        if v[1] > highest as f32 {
                            return Err(at(Fault::GroundTooHigh, j).values(highest, v[1] as f64));
                        }
                    }
                    // The ground is straight along a part, so its highest
                    // point below a window is at an end of the shared stretch.
                    let [from, to] = p.station;
                    for low in &line.low {
                        let ends = [low.along[0].max(from), low.along[1].min(to)];
                        if ends[0] > ends[1] {
                            continue;
                        }
                        for station in ends {
                            let t = (station - from) / (to - from);
                            let [a, b] = foot.map(|v| f64::from(v[1]));
                            let y = a + (b - a) * t;
                            if y > low.highest {
                                return Err(FoundationError {
                                    station: Some(station),
                                    ..at(Fault::GroundTooHigh, 0)
                                        .at(lerp(xz(foot[0]), xz(foot[1]), t))
                                        .values(low.highest, y)
                                });
                            }
                        }
                    }
                }
                let base = plan.shell_world[0] as f32;
                (foot.map(|[x, y, z]| [x, y.max(base), z]), None, outward)
            } else {
                return Err(error(Fault::InvalidBoundary));
            };
            if matches!(p.owner, Owner::Reserved(_)) {
                fit.reserved_parts += 1;
                continue;
            }
            let seat = seats.entry(line.solid).or_insert(Seat {
                solid: line.solid,
                lowest_y: foot[0][1],
                highest_y: join[0][1],
            });
            for [_, y, _] in foot.into_iter().chain(join) {
                seat.lowest_y = seat.lowest_y.min(y);
                seat.highest_y = seat.highest_y.max(y);
            }
            // A door that starts below the shell continues through the base.
            // The jambs are stations, so a part is either in or beside it.
            let middle = (p.station[0] + p.station[1]) * 0.5;
            if plan.pads.iter().any(|pad| {
                pad.support == line.key.support
                    && pad.door.is_some_and(|DoorSeat { opening, .. }| {
                        pad.world_y < plan.shell_world[0] - 1e-6
                            && Some(opening.edge) == line.edge
                            && (middle - f64::from(opening.along)).abs()
                                < f64::from(opening.width) * 0.5
                    })
            }) {
                continue;
            }
            fit.faces.push(Face {
                key: line.key,
                solid: line.solid,
                slot: p.slot,
                crest_slot,
                segment: p.segment,
                interval: p.interval,
                foot,
                join,
                outward: normal,
            });
        }
    }
    fit.seats = seats.into_values().collect();
    for pad in &plan.pads {
        bindings.crossings(pad)?;
    }
    coverage::check(plan, view, &mut fit)?;
    Ok(fit)
}
