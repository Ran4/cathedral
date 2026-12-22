//! Borrow the authoritative surface. Slots are local to this generation.
//! No second vertex table, grid or layer inference from the profile.

use super::{Edge, EdgeSlot, Hit, LinkId, Mask, SolidId, SupportId, Surface, Triangle};
use crate::street_surface::{EdgeKind, StreetSurface};

/// The host explicitly selects a walking mask for each connected layer.
/// Return None for unbound layers. For a solid stair or threshold, assign
/// its fixed supporting solid to both edge slots, never an active door.
pub struct Delivery<'a> {
    pub mesh: &'a StreetSurface,
    pub mask: &'a dyn Fn(SupportId) -> Option<Mask>,
    pub tread: &'a dyn Fn(EdgeSlot) -> Option<SolidId>,
}

impl Delivery<'_> {
    fn edge(&self, slot: EdgeSlot) -> Option<Edge> {
        use EdgeKind::*;
        let edge = self.mesh.edge(slot)?;
        match edge.kind {
            Interior | Seam => Some(Edge::Seam(edge.other?)),
            Limit | Wall | Hole | Water | Drop => Some(Edge::Boundary),
            Ramp | Stair | Threshold => {
                let Some(other) = edge.other else {
                    return Some(Edge::Boundary);
                };
                let mate = self.mesh.edge(other)?;
                let outgoing = edge.link;
                if edge.kind == Ramp || mate.kind == Ramp {
                    Some(Edge::Portal { other, outgoing })
                } else {
                    Some(Edge::Step {
                        other,
                        outgoing,
                        tread: (self.tread)(slot),
                    })
                }
            }
        }
    }
}

impl Surface for Delivery<'_> {
    fn point_on(&self, support: SupportId, xz: [f64; 2]) -> Option<Hit> {
        let p = self.mesh.point_on(support, xz)?;
        Some(Hit {
            triangle: p.triangle,
            world_y: p.world_y,
        })
    }

    fn triangle(&self, triangle: u32) -> Option<Triangle<SupportId, LinkId>> {
        let t = self.mesh.triangles().get(triangle as usize)?;
        let edge = |edge| self.edge(EdgeSlot { triangle, edge });
        Some(Triangle {
            corners: t.corners.map(|i| self.mesh.vertices()[i as usize]),
            support: t.support,
            mask: (self.mask)(t.support)?,
            edges: [edge(0)?, edge(1)?, edge(2)?],
        })
    }
}
