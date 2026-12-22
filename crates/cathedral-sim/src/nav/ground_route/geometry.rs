//! Exact intervals on a straight XZ leg. All calculations widen the delivered
//! f32 corners before subtracting. No resampling of the raw height field.

use super::{Block, DVec2, Edge, EdgeSlot, Hit, Mask, Scene, Triangle, Vec3, xz};

/// Local tolerance for evaluating a point interpolated on a shared edge.
/// Never used to weld different delivery corners or expand the street mask.
pub(super) const ROUNDING_M: f64 = 1e-9;
const MAX_STEP_M: f64 = 0.22;

#[derive(Clone, Copy, Debug)]
pub(super) struct Interval {
    pub lo: f64,
    pub hi: f64,
}

impl Interval {
    pub const FULL: Self = Self { lo: 0.0, hi: 1.0 };

    /// Retain the part where the linear function with these endpoint
    /// values is non-negative. No slope threshold hides a short crossing.
    pub fn clip(&mut self, a: f64, b: f64) -> bool {
        if a < 0.0 {
            if b < 0.0 {
                return false;
            }
            self.lo = self.lo.max(a / (a - b));
        } else if b < 0.0 {
            self.hi = self.hi.min(a / (a - b));
        }
        self.lo <= self.hi
    }

    pub fn intersect(self, other: Self) -> Option<Self> {
        let lo = self.lo.max(other.lo);
        let hi = self.hi.min(other.hi);
        (lo <= hi).then_some(Self { lo, hi })
    }

    pub fn at(self, t: f64) -> f64 {
        self.lo + (self.hi - self.lo) * t
    }
}

pub(super) fn mix(a: DVec2, b: DVec2, t: f64) -> DVec2 {
    // Keep an exact waypoint (including signed zero) on the final tick.
    if t == 1.0 {
        b
    } else if t == 0.0 {
        a
    } else {
        a + (b - a) * t
    }
}

#[derive(Clone, Copy)]
pub(super) struct Face<S, L> {
    pub id: u32,
    pub support: S,
    pub mask: Mask,
    pub edges: [Edge<L>; 3],
    pub corners: [Vec3; 3],
    inward: [DVec2; 3],
    gradient: DVec2,
}

impl<S: Copy, L: Copy> Face<S, L> {
    fn new(id: u32, tri: Triangle<S, L>) -> Result<Self, Block> {
        let corners = tri
            .corners
            .map(|[x, y, z]| Vec3::new(x.into(), y.into(), z.into()));
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        if !normal.is_finite() || normal.y == 0.0 {
            return Err(Block::BadTriangle(id));
        }
        let inward = std::array::from_fn(|i| {
            let d = xz(corners[(i + 1) % 3] - corners[i]);
            // Positive 3D normal.y means clockwise in XZ.
            DVec2::new(d.y, -d.x) * (normal.y.signum() / d.length())
        });
        let gradient = -xz(normal) / normal.y;
        if !gradient.is_finite() || inward.iter().any(|d| !d.is_finite()) {
            return Err(Block::BadTriangle(id));
        }
        Ok(Self {
            id,
            support: tri.support,
            mask: tri.mask,
            edges: tri.edges,
            corners,
            inward,
            gradient,
        })
    }

    pub fn slot(&self, i: usize) -> EdgeSlot {
        EdgeSlot {
            triangle: self.id,
            edge: i as u8,
        }
    }

    pub fn height(&self, p: DVec2) -> f64 {
        let origin = self.corners[0];
        origin.y + (p - xz(origin)).dot(self.gradient)
    }

    pub fn side(&self, i: usize, p: DVec2) -> f64 {
        self.inward[i].dot(p - xz(self.corners[i]))
    }

    pub fn contains(&self, p: DVec2) -> bool {
        (0..3).all(|i| self.side(i, p) >= -ROUNDING_M)
    }

    pub fn inward(&self, i: usize) -> DVec2 {
        self.inward[i]
    }

    /// Interval covered by this face. Snap only roundoff on boundary points.
    pub fn interval(&self, a: DVec2, b: DVec2) -> Option<Interval> {
        let mut range = Interval::FULL;
        let snap = |d: f64| if d.abs() <= ROUNDING_M { 0.0 } else { d };
        for i in 0..3 {
            if !range.clip(snap(self.side(i, a)), snap(self.side(i, b))) {
                return None;
            }
        }
        Some(range)
    }
}

impl<S: Copy + Eq, L: Copy + Eq> Scene<'_, S, L> {
    pub(super) fn face(&self, id: u32) -> Result<Face<S, L>, Block> {
        Face::new(id, self.surface.triangle(id).ok_or(Block::BadTriangle(id))?)
    }

    pub(super) fn pick(&self, support: S, p: DVec2) -> Result<(Hit, Face<S, L>), Block> {
        if !p.is_finite() {
            return Err(Block::NonFinite);
        }
        let at = p.to_array();
        let hit = self
            .surface
            .point_on(support, at)
            .ok_or(Block::NoSupport { xz: at })?;
        let face = self.face(hit.triangle)?;
        if face.support != support
            || !face.contains(p)
            || !hit.world_y.is_finite()
            || (hit.world_y - face.height(p)).abs() > ROUNDING_M
        {
            return Err(Block::BadTriangle(hit.triangle));
        }
        Ok((hit, face))
    }

    /// Check the *physical* mate in both directions. Permission to use a link
    /// is checked separately, only when the centre crosses its boundary.
    pub(super) fn mate(&self, face: &Face<S, L>, i: usize) -> Result<Option<Face<S, L>>, Block> {
        let edge = face.edges[i];
        let Some(other) = edge.other() else {
            return Ok(None);
        };
        let here = face.slot(i);
        let j = usize::from(other.edge);
        if j >= 3 || other.triangle == face.id {
            return Err(Block::BadEdge(here));
        }
        let next = self.face(other.triangle)?;
        let back = next.edges[j];
        let same = face.support == next.support;
        let valid_kind = match (edge, back) {
            (Edge::Seam(_), Edge::Seam(_)) => same && face.mask == next.mask,
            (Edge::Portal { .. }, Edge::Portal { .. }) => !same,
            (
                Edge::Step {
                    tread, outgoing, ..
                },
                Edge::Step {
                    tread: upper,
                    outgoing: reverse,
                    ..
                },
            ) => !same && tread == upper && (outgoing.is_some() || reverse.is_some()),
            _ => false,
        };
        let paired = |a: Vec3, b: Vec3| {
            if matches!(edge, Edge::Step { .. }) {
                xz(a) == xz(b)
            } else {
                a == b
            }
        };
        if !valid_kind
            || back.other() != Some(here)
            || !paired(face.corners[i], next.corners[(j + 1) % 3])
            || !paired(face.corners[(i + 1) % 3], next.corners[j])
            || face.inward[i].dot(next.inward[j]) >= 0.0
        {
            return Err(Block::BadEdge(here));
        }
        // A well-formed step can still be impassable. Treat the whole
        // paired interval as closed unless its linear rise is in range
        // everywhere. It must not invalidate a walk on the near side.
        if matches!(edge, Edge::Step { .. })
            && ((face.corners[i].y - next.corners[(j + 1) % 3].y).abs() > MAX_STEP_M
                || (face.corners[(i + 1) % 3].y - next.corners[j].y).abs() > MAX_STEP_M)
        {
            return Ok(None);
        }
        Ok(Some(next))
    }
}
