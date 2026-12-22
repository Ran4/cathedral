//! Adapter over a borrowed set of final triangles. Nothing here reconstructs
//! a floor from the city's height function, route nodes or nearby layers.

use super::{DVec2, DVec3, Fault, Point, at, xz};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Hit<S> {
    pub support: S,
    pub triangle: u32,
    pub world_y: f64,
    pub normal: [f64; 3],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Face<S> {
    pub support: S,
    /// As drawn, with upward winding. Do not round the query to a vertex.
    pub corners: [[f32; 3]; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Slot {
    pub triangle: u32,
    /// From this corner to the next in cyclic order.
    pub edge: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JoinKind {
    Ramp,
    Threshold,
    Stair,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Edge<L> {
    /// Interior or sewn to another triangle on this same support.
    Inside,
    /// Includes all unpaired boundaries, walls, water and holes.
    Closed,
    /// Physical partner. Only the outgoing side carries permission.
    Pair {
        other: Slot,
        kind: JoinKind,
        link: Option<L>,
    },
}

/// Bind to the same immutable surface throughout both calls. Revision identifies
/// that geometry across frames. Point ties and the order/uniqueness of bounds
/// candidates are those of the source surface.
pub(crate) trait Contacts<S, L> {
    fn revision(&self) -> u64;
    fn point_on(&self, support: S, xz: [f64; 2]) -> Option<Hit<S>>;
    fn face(&self, triangle: u32) -> Option<Face<S>>;
    fn visit_bounds(&self, support: S, lo: [f64; 2], hi: [f64; 2], visit: impl FnMut(u32));
    fn edge(&self, slot: Slot) -> Edge<L>;
}

/// The approved segment crossing this slot, supplied by the movement owner.
/// Retain it while a foot is on the other side. The two samples bracket the
/// crossing, even if several simulation updates arrived in one render frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Crossing<S, L> {
    pub from: S,
    pub to: S,
    pub link: L,
    pub slot: Slot,
    pub before: [f64; 2],
    pub after: [f64; 2],
    pub body_clear: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Join<S, L> {
    pub from: S,
    pub to: S,
    pub link: L,
    segment: Segment,
}

impl<S: Copy + Eq, L: Copy + Eq> Join<S, L> {
    pub fn opposite(&self, support: S) -> Option<S> {
        if support == self.from {
            Some(self.to)
        } else if support == self.to {
            Some(self.from)
        } else {
            None
        }
    }

    /// Return whether this boundary is a step. Every exposed edge inside
    /// a divided sole must refer back to the same approved outgoing link.
    pub fn boundary(
        &self,
        support: S,
        slot: Slot,
        contacts: &impl Contacts<S, L>,
    ) -> Result<Option<bool>, Fault> {
        let source = match contacts.edge(slot) {
            Edge::Inside => return Ok(None),
            Edge::Closed => return Err(Fault::BlockedCrossing),
            Edge::Pair { other, .. } => {
                if support == self.from {
                    slot
                } else if matches!(contacts.edge(other), Edge::Pair { other: back, .. } if back == slot)
                {
                    other
                } else {
                    return Err(Fault::BlockedCrossing);
                }
            }
        };
        let segment = paired(self.from, self.to, self.link, source, contacts)?;
        Ok(Some(segment.step))
    }

    pub fn spans(&self, from: DVec2, to: DVec2, contacts: &impl Contacts<S, L>) -> bool {
        if self.segment.spans(from, to) {
            return true;
        }
        // A named link can be split into several delivered slots. The body
        // and a laterally offset foot need not meet the same one.
        let mut found = false;
        let lo = from.min(to).to_array();
        let hi = from.max(to).to_array();
        contacts.visit_bounds(self.from, lo, hi, |triangle| {
            for edge in 0..3 {
                if found {
                    break;
                }
                let slot = Slot { triangle, edge };
                if let Edge::Pair { link: Some(id), .. } = contacts.edge(slot)
                    && id == self.link
                {
                    found = paired(self.from, self.to, self.link, slot, contacts)
                        .is_ok_and(|s| s.spans(from, to));
                }
            }
        });
        found
    }
}

#[derive(Clone, Copy, Debug)]
struct Segment {
    a: DVec2,
    b: DVec2,
    step: bool,
}

impl Segment {
    /// Upward winding in XYZ is clockwise in XZ. A permitted crossing
    /// elsewhere on the same pair of decks cannot be used at the foot.
    fn spans(&self, from: DVec2, to: DVec2) -> bool {
        let edge = self.b - self.a;
        let u = edge.perp_dot(from - self.a);
        let v = edge.perp_dot(to - self.a);
        if !u.is_finite() || !v.is_finite() || u > 0.0 || v < 0.0 || v <= u {
            return false;
        }
        let along = (from.lerp(to, -u / (v - u)) - self.a).dot(edge);
        (0.0..=edge.length_squared()).contains(&along)
    }
}

pub(super) fn sample<S: Copy + Eq, L>(
    support: S,
    pos: DVec2,
    contacts: &impl Contacts<S, L>,
) -> Result<Point<S>, Fault> {
    if !pos.is_finite() {
        return Err(Fault::InvalidInput);
    }
    let hit = contacts
        .point_on(support, pos.to_array())
        .ok_or(Fault::MissingSurface)?;
    if hit.support != support {
        return Err(Fault::WrongSupport);
    }
    let n = DVec3::from_array(hit.normal);
    if !hit.world_y.is_finite() || !n.is_finite() || n.y <= 0.0 || !n.is_normalized() {
        return Err(Fault::BadTriangle(hit.triangle));
    }
    Ok(Point {
        support,
        triangle: hit.triangle,
        world: at(pos, hit.world_y),
        normal: n,
    })
}

pub(super) fn triangle<S: Copy + Eq, L>(
    support: S,
    id: u32,
    contacts: &impl Contacts<S, L>,
) -> Result<[DVec3; 3], Fault> {
    let face = contacts.face(id).ok_or(Fault::BadTriangle(id))?;
    if face.support != support {
        return Err(Fault::WrongSupport);
    }
    let vertices = face.corners.map(|p| DVec3::from_array(p.map(f64::from)));
    let [a, b, c] = vertices;
    if vertices.iter().any(|v| !v.is_finite()) || (b - a).cross(c - a).y <= 0.0 {
        return Err(Fault::BadTriangle(id));
    }
    Ok(vertices)
}

fn endpoints<S: Copy + Eq, L>(
    support: S,
    slot: Slot,
    contacts: &impl Contacts<S, L>,
) -> Result<[DVec3; 2], Fault> {
    let edge = usize::from(slot.edge);
    if edge >= 3 {
        return Err(Fault::BlockedCrossing);
    }
    let corners = triangle(support, slot.triangle, contacts)?;
    Ok([corners[edge], corners[(edge + 1) % 3]])
}

pub(super) fn validate<S: Copy + Eq, L: Copy + Eq>(
    crossing: Crossing<S, L>,
    current: S,
    contacts: &impl Contacts<S, L>,
) -> Result<Join<S, L>, Fault> {
    let Crossing {
        from,
        to,
        link,
        slot,
        before,
        after,
        body_clear,
    } = crossing;
    if !body_clear || from == to || (current != from && current != to) {
        return Err(Fault::BlockedCrossing);
    }
    let segment = paired(from, to, link, slot, contacts)?;
    if !segment.spans(DVec2::from_array(before), DVec2::from_array(after)) {
        return Err(Fault::BlockedCrossing);
    }
    Ok(Join {
        from,
        to,
        link,
        segment,
    })
}

fn paired<S: Copy + Eq, L: Copy + Eq>(
    from: S,
    to: S,
    link: L,
    slot: Slot,
    contacts: &impl Contacts<S, L>,
) -> Result<Segment, Fault> {
    let [start, end] = endpoints(from, slot, contacts)?;
    let Edge::Pair {
        link: Some(outgoing),
        kind,
        other,
    } = contacts.edge(slot)
    else {
        return Err(Fault::BlockedCrossing);
    };
    let [opposite_end, opposite_start] = endpoints(to, other, contacts)?;
    let Edge::Pair {
        other: back,
        kind: opposite_kind,
        ..
    } = contacts.edge(other)
    else {
        return Err(Fault::BlockedCrossing);
    };
    if outgoing != link || back != slot {
        return Err(Fault::BlockedCrossing);
    }
    let a = xz(start);
    let b = xz(end);
    let limit = match (kind, opposite_kind) {
        (JoinKind::Ramp, _) | (_, JoinKind::Ramp) => 0.0,
        _ => 0.22,
    };
    if xz(opposite_start) != a
        || xz(opposite_end) != b
        || (opposite_start.y - start.y).abs() > limit
        || (opposite_end.y - end.y).abs() > limit
    {
        return Err(Fault::BlockedCrossing);
    }

    let step = opposite_start.y != start.y || opposite_end.y != end.y;
    Ok(Segment { a, b, step })
}
