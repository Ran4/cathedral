//! Validate a resident's chosen XZ movement on the finished street geometry.
//!
//! The caller owns destinations, the path cursor, time, speed, gait, queueing
//! and rerouting. A triangle crossing consumes **no** waypoint or tick. Supply
//! the previous support and the intended support explicitly, including on a
//! restored path. A height, a triangle index and a pair of XZs can't identify
//! a storey or grant a transition.
//!
//! A surface adapter lends the final delivery corners and the authoritative
//! point query. The two id types can be the surface's own SupportId and LinkId.
//! Solids are plain values, so no renderer, physics engine or file is needed.

use super::{LocalPathBudget, LocalRoute, NavData, WALK_Y};
use crate::math::Vec3;
pub use crate::street_surface::{EdgeSlot, LinkId, SupportId};
use glam::DVec2;

mod advance;
mod delivery;
mod geometry;
mod passage;
mod volume;

pub use advance::{Advance, StepBlock};
pub use delivery::Delivery;
pub use volume::Solid;

/// Stable host-assigned key, using the controller's numeric representation.
/// A collision slot, triangle index or vector position is not a solid id.
pub type SolidId = u32;

#[cfg(test)]
mod tests;

/// Body centre in simulation metres and stable identity of its support.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose<S = SupportId> {
    pub at: Vec3,
    pub support: S,
}

impl<S> Pose<S> {
    /// Horizontal metres for the existing pace, arrival and range rules.
    /// A short distance does not establish a common layer or clear passage.
    pub fn distance_xz(&self, other: &Self) -> f64 {
        xz(self.at).distance(xz(other.at))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind<L = LinkId> {
    Street,
    Local,
    /// One actual, directed crossing of the named boundary.
    Link(L),
}

/// The destination XZ is exact. Its Y is advisory (e.g. before a lateral
/// displacement). The origin must be a live pose on its declared support.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg<S = SupportId, L = LinkId> {
    pub from: Pose<S>,
    pub to: Pose<S>,
    pub kind: Kind<L>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge<L = LinkId> {
    /// No passage. The physical extent of a wall or rail is a separate solid.
    Boundary,
    /// A shared edge on one continuous support, including across patches.
    Seam(EdgeSlot),
    /// Physical mate, with permission in this direction only if named.
    Portal {
        other: EdgeSlot,
        outgoing: Option<L>,
    },
    /// An explicitly surveyed stair or threshold. Only this kind may have
    /// different heights at matching XZs. `tread` names the fixed supporting
    /// solid, if any, never a door or another active barrier.
    Step {
        other: EdgeSlot,
        outgoing: Option<L>,
        tread: Option<SolidId>,
    },
}

impl<L: Copy> Edge<L> {
    fn other(self) -> Option<EdgeSlot> {
        match self {
            Self::Boundary => None,
            Self::Seam(s) | Self::Portal { other: s, .. } | Self::Step { other: s, .. } => Some(s),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mask {
    /// Keep the exact conservative sweep of the existing eroded street grid.
    Street,
    /// An explicitly authored surface with its own extent, e.g. a loft over
    /// a blocked street cell. Never inferred from the height or the leg kind.
    Authored,
}

/// Geometry from the final mesh, in its original winding and precision.
#[derive(Clone, Copy, Debug)]
pub struct Triangle<S = SupportId, L = LinkId> {
    pub corners: [[f32; 3]; 3],
    pub support: S,
    pub mask: Mask,
    pub edges: [Edge<L>; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub triangle: u32,
    pub world_y: f64,
}

/// A read-only view of **one** generation of the surface. The point query
/// must use the requested layer, including at a seam, and return None in a hole.
pub trait Surface<S = SupportId, L = LinkId> {
    fn point_on(&self, support: S, xz: [f64; 2]) -> Option<Hit>;
    fn triangle(&self, triangle: u32) -> Option<Triangle<S, L>>;
}

/// Supply all fixed and currently active solids touching the swept box,
/// including other layers and undersides. A caller may use a spatial index
/// to select these slices. Their order does not grant collision priority.
pub struct Scene<'a, S = SupportId, L = LinkId> {
    pub nav: &'a NavData,
    pub surface: &'a dyn Surface<S, L>,
    pub fixed: &'a [Solid],
    pub active: &'a [Solid],
}

/// Keep the simulation's exact named marks and the projected path separate.
/// Only `route` goes into the existing exact-local intent. The caller retains
/// the matching poses and rechecks the actual step against live obstacles.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalWalk<S = SupportId> {
    pub route: LocalRoute,
    pub poses: Vec<Pose<S>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub fraction: f64,
    pub from: EdgeSlot,
    pub to: EdgeSlot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report<S = SupportId> {
    pub pose: Pose<S>,
    /// Visual foot at the destination, before the simulation's +0.91.
    pub foot_y: f64,
    /// Highest support under the actual foot square at the destination.
    pub bearing_y: f64,
    /// Largest bearing and largest simultaneous bearing minus point height
    /// anywhere on the leg. Neither correction is applied to the pose.
    pub peak_bearing_y: f64,
    pub max_rise_m: f64,
    /// Least space above the swept body (skin included), if there was a roof.
    pub overhead: Option<Clearance>,
    pub crossings: Vec<Crossing>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clearance {
    pub solid: SolidId,
    pub fraction: f64,
    pub gap_m: f64,
}

/// Geometry errors and ordinary stops remain distinguishable. The caller
/// decides which failures may request a new path. No failure moves the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Block {
    NonFinite,
    NoSupport {
        xz: [f64; 2],
    },
    BadTriangle(u32),
    BadEdge(EdgeSlot),
    BadSolid(SolidId),
    StaleOrigin {
        expected: Vec3,
        actual: Vec3,
    },
    WrongLayer,
    Boundary {
        at: Vec3,
        edge: EdgeSlot,
    },
    Masked {
        fraction: f64,
        at: Vec3,
        triangle: u32,
    },
    Obstacle {
        solid: SolidId,
        fraction: f64,
        at: Vec3,
        triangle: u32,
        bottom: f64,
        top: f64,
        /// Least clearance to this obstacle on the first blocked triangle.
        worst: Clearance,
    },
    NoLocalRoute,
}

fn xz(v: Vec3) -> DVec2 {
    DVec2::new(v.x, v.z)
}

fn body(p: DVec2, y: f64) -> Vec3 {
    Vec3::new(p.x, y + WALK_Y, p.y)
}

impl<S: Copy + Eq, L: Copy + Eq> Scene<'_, S, L> {
    /// Project a selected support at XZ. This point query alone is never
    /// permission to move. Use check for placement (even a zero-length leg).
    pub fn pose(&self, support: S, at: [f64; 2]) -> Result<Pose<S>, Block> {
        let p = DVec2::from_array(at);
        let (hit, _) = self.pick(support, p)?;
        Ok(Pose {
            at: body(p, hit.world_y),
            support,
        })
    }

    /// Check a full planned stretch or the actual, possibly shorter, step.
    pub fn check(&self, leg: Leg<S, L>) -> Result<Pose<S>, Block> {
        self.inspect(leg).map(|report| report.pose)
    }

    /// Eligibility for the street separation pass depends on the named
    /// surface, not on a world height. Rooms retain their own movement rules.
    pub fn on_street(&self, pose: Pose<S>) -> Result<bool, Block> {
        if !pose.at.is_finite() {
            return Err(Block::NonFinite);
        }
        let (_, face) = self.pick(pose.support, xz(pose.at))?;
        Ok(face.mask == Mask::Street)
    }

    /// Recheck all three stretches affected by the existing separation pass.
    /// `walked` ends at the already accepted step. `next` starts there and
    /// retains its intended support and link. On error keep the unpushed pose.
    pub fn shove(
        &self,
        walked: Leg<S, L>,
        candidate: [f64; 2],
        next: Option<Leg<S, L>>,
    ) -> Result<Pose<S>, Block> {
        if !self.on_street(walked.to)? {
            return Err(Block::WrongLayer);
        }
        let target = self.pose(walked.to.support, candidate)?;
        let moved = self.check(Leg {
            to: target,
            ..walked
        })?;
        self.check(Leg {
            from: walked.to,
            to: moved,
            kind: Kind::Local,
        })?;
        if let Some(next) = next {
            if next.from != walked.to {
                return Err(Block::WrongLayer);
            }
            self.check(Leg {
                from: moved,
                ..next
            })?;
        }
        Ok(moved)
    }

    /// Same bounded local search, endpoints, expansion count and XZ length.
    /// No widened budget, snapping, link discovery or city-wide fallback.
    pub fn local(
        &self,
        from: Pose<S>,
        to: Pose<S>,
        budget: LocalPathBudget,
    ) -> Result<LocalWalk<S>, Block> {
        if from.support != to.support || !self.on_street(from)? || !self.on_street(to)? {
            return Err(Block::WrongLayer);
        }
        let route = self
            .nav
            .local_route(from.at, to.at, budget)
            .ok_or(Block::NoLocalRoute)?;
        let mut poses = Vec::with_capacity(route.points.len());
        let mut current = from;
        for &at in &route.points {
            current = self.check(Leg {
                from: current,
                to: Pose {
                    at,
                    support: to.support,
                },
                kind: Kind::Local,
            })?;
            poses.push(current);
        }
        Ok(LocalWalk { route, poses })
    }

    /// Validate a caller-supplied local approach, e.g. street, ramp, bank.
    /// No graph edge is required or created. Every link needs its own leg.
    /// Charge all bends and crossings to one XZ budget, with zero searches.
    /// The caller keeps the original goal and ordered, labelled legs.
    pub fn local_via(&self, legs: &[Leg<S, L>], budget: LocalPathBudget) -> Result<f64, Block> {
        let Some(first) = legs.first() else {
            return Err(Block::NoLocalRoute);
        };
        if !(0.0..=LocalPathBudget::VISIT.max_distance_m).contains(&budget.max_distance_m)
            || !(1..=LocalPathBudget::VISIT.max_expansions).contains(&budget.max_expansions)
        {
            return Err(Block::NoLocalRoute);
        }
        let mut current = first.from;
        let mut length = 0.0;
        for &leg in legs {
            if leg.from != current || leg.kind == Kind::Street {
                return Err(Block::NoLocalRoute);
            }
            length += leg.from.distance_xz(&leg.to);
            if length > budget.max_distance_m {
                return Err(Block::NoLocalRoute);
            }
            current = self.check(leg)?;
        }
        Ok(length)
    }
}

/// Filter the frozen neighbour list by actual layer before counting neighbours.
/// The existing on-stage, distance, direction and priority rules stay with M2.
pub fn same_layer<S: Eq>(a: &Pose<S>, b: &Pose<S>) -> bool {
    a.support == b.support && a.at.is_finite() && b.at.is_finite()
}
