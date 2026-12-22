//! Exact overlap in XZ of a rigid sole envelope and the final triangles.
//! All clipping uses coordinates relative to the contact. An affine gap
//! reaches its extrema at vertices of the clipped polygon, including a ridge
//! or hole wholly inside the shoe. No per-actor allocation.

use super::{Contacts, DVec2, DVec3, Fault, Point, Slot, surface, xz};

#[derive(Clone, Copy)]
struct Polygon {
    // A convex quadrilateral clipped by three half-planes gains at most three points.
    points: [DVec3; 7],
    len: usize,
}

impl Polygon {
    fn new(quad: [DVec3; 4]) -> Self {
        let mut points = [DVec3::ZERO; 7];
        points[..4].copy_from_slice(&quad);
        Self { points, len: 4 }
    }

    fn vertices(&self) -> &[DVec3] {
        &self.points[..self.len]
    }

    fn area(&self) -> f64 {
        let p = self.vertices();
        if p.len() < 3 {
            return 0.0;
        }
        let a = xz(p[0]);
        0.5 * p[1..]
            .windows(2)
            .map(|w| (xz(w[0]) - a).perp_dot(xz(w[1]) - a))
            .sum::<f64>()
            .abs()
    }

    fn clip(&self, a: DVec2, b: DVec2) -> Self {
        let mut out = Self {
            points: [DVec3::ZERO; 7],
            len: 0,
        };
        let mut add = |point| {
            out.points[out.len] = point;
            out.len += 1;
        };
        let side = |p| (b - a).perp_dot(xz(p) - a);
        let Some(&last) = self.vertices().last() else {
            return *self;
        };
        let mut start = last;
        let mut s = side(start);
        for &end in self.vertices() {
            let e = side(end);
            if (s < 0.0 && e > 0.0) || (s > 0.0 && e < 0.0) {
                add(start.lerp(end, s / (s - e)));
            }
            if e <= 0.0 {
                add(end);
            }
            start = end;
            s = e;
        }
        out
    }

    fn inside(&self, corners: [DVec3; 3]) -> bool {
        (0..3).all(|i| {
            let a = xz(corners[i]);
            let edge = xz(corners[(i + 1) % 3]) - a;
            self.vertices()
                .iter()
                .all(|&p| edge.perp_dot(xz(p) - a) <= 0.0)
        })
    }

    /// At a riser a tilted toe cap or heel can cross the edge before its
    /// lowest point. Project the exposed end and side of the turnshoe. In
    /// the vertical direction of the shoe each projected strip starts on
    /// the sole, giving a conservative lower envelope even under a rounded
    /// upper. At most one of each pair of opposite sides projects outwards.
    fn overhang(&self, axis: usize, up: DVec3, height: f64) -> Option<Self> {
        let edge = xz(self.points[axis + 1] - self.points[axis]);
        let sweep = edge.perp_dot(xz(up));
        if sweep == 0.0 {
            return None;
        }
        let i = if sweep > 0.0 { axis } else { axis + 2 };
        let p = self.points[i];
        let q = self.points[(i + 1) % 4];
        let top = if axis == 1 {
            height + 0.046
        } else {
            // Same six longitudinal sections as body::foot_mesh, in
            // metres from the heel and above the ankle. At steep pitch
            // the instep can project farther than the end of the shoe.
            const PROFILE: [(f64, f64); 6] = [
                (0.0, 0.028),
                (0.030, 0.046),
                (0.076, 0.026),
                (0.140, 0.0),
                (0.194, -0.022),
                (0.226, -0.044),
            ];
            let across = self.area() / sweep.abs();
            PROFILE.into_iter().fold(0.0_f64, |high, (s, y)| {
                let inward = if i == 0 { s } else { 0.226 - s };
                high.max(height + y - inward / 0.226 * across)
            })
        };
        let rise = up * top;
        let side = Self::new([q, p, p + rise, q + rise]);
        (side.area() > 0.0).then_some(side)
    }

    /// Strictly inside the original clockwise quadrilateral. Tangency
    /// alone must not bring a different step or a wall into the query.
    fn cuts(&self, p: DVec2, q: DVec2) -> bool {
        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        for i in 0..4 {
            let a = xz(self.points[i]);
            let edge = xz(self.points[(i + 1) % 4]) - a;
            let u = edge.perp_dot(p - a);
            let v = edge.perp_dot(q - a);
            if u >= 0.0 && v >= 0.0 {
                return false;
            }
            if u >= 0.0 {
                lo = lo.max(u / (u - v));
            } else if v >= 0.0 {
                hi = hi.min(u / (u - v));
            }
        }
        lo < hi
    }

    fn intersect(mut self, corners: [DVec3; 3]) -> Self {
        for i in 0..3 {
            self = self.clip(xz(corners[i]), xz(corners[(i + 1) % 3]));
        }
        self
    }
}

#[derive(Clone, Copy)]
pub(super) struct Gaps<S> {
    pub min: f64,
    pub max: f64,
    pub limiting: Point<S>,
    pub step_min: Option<f64>,
}

struct Cover<S> {
    area: f64,
    gaps: Gaps<S>,
    joined: bool,
    step: bool,
}

impl<S: Copy> Cover<S> {
    fn new(reference: Point<S>) -> Self {
        Self {
            area: 0.0,
            joined: false,
            step: false,
            gaps: Gaps {
                min: f64::INFINITY,
                max: f64::NEG_INFINITY,
                limiting: reference,
                step_min: None,
            },
        }
    }

    fn include(
        &mut self,
        polygon: Polygon,
        [a, b, c]: [DVec3; 3],
        support: S,
        triangle: u32,
        origin: DVec3,
        sole: bool,
    ) {
        let area = polygon.area();
        if area == 0.0 {
            return;
        }
        self.area += area;
        let n = (b - a).cross(c - a);
        let mut lowest = None;
        for &p in polygon.vertices() {
            let gap = n.dot(p - a) / n.y;
            if gap < self.gaps.min {
                self.gaps.min = gap;
                lowest = Some(origin + p - DVec3::Y * gap);
            }
            if sole {
                self.gaps.max = self.gaps.max.max(gap);
            }
        }
        if let Some(world) = lowest {
            self.gaps.limiting = Point {
                support,
                triangle,
                world,
                normal: n.normalize(),
            };
        }
    }
}

fn check_area(actual: f64, expected: f64, tolerance: f64) -> Result<(), Fault> {
    if actual < expected - tolerance {
        Err(Fault::Uncovered {
            area_m2: expected - actual,
        })
    } else if actual > expected + tolerance {
        Err(Fault::Overlap {
            area_m2: actual - expected,
        })
    } else {
        Ok(())
    }
}

/// A split footprint is legal only where *all* exposed edges inside the
/// shoe are reciprocal partners of this approved link. The actual split
/// can visit several subsegments. A hole elsewhere cannot borrow a deck.
pub(super) fn gaps<S: Copy + Eq, L: Copy + Eq>(
    ground: Point<S>,
    corners: [DVec3; 4],
    up: DVec3,
    height: f64,
    join: Option<surface::Join<S, L>>,
    contacts: &impl Contacts<S, L>,
) -> Result<Gaps<S>, Fault> {
    let relative = |p: DVec3| p - ground.world;
    let quad = Polygon::new(corners.map(relative));
    let area = quad.area();
    if !area.is_finite()
        || area <= 0.0
        || !up.is_finite()
        || ground.normal.dot(up) <= 0.0
        || (corners[1] - corners[0]).cross(corners[2] - corners[0]).y <= 0.0
    {
        return Err(Fault::InvalidInput);
    }
    let face = surface::triangle(ground.support, ground.triangle, contacts)?.map(relative);
    // On one plane the gap increases up the shoe. Only test the flat
    // envelope if that plane also contains the projected upper.
    let top = up * (height + 0.046);
    if quad.inside(face) && Polygon::new(corners.map(|p| relative(p) + top)).inside(face) {
        let mut cover = Cover::new(ground);
        cover.include(
            quad,
            face,
            ground.support,
            ground.triangle,
            ground.world,
            true,
        );
        return Ok(cover.gaps);
    }

    let sides = [0, 1].map(|i| quad.overhang(i, up, height));
    let pieces = || std::iter::once(&quad).chain(sides.iter().flatten());
    let area = pieces().map(Polygon::area).sum::<f64>();
    // Only for accumulated polygon areas. Never expand an edge or a stair.
    let tolerance = 1.0e-9 * area;
    let mut lo = DVec2::INFINITY;
    let mut hi = DVec2::NEG_INFINITY;
    for &p in pieces().flat_map(Polygon::vertices) {
        let point = xz(p + ground.world);
        lo = lo.min(point);
        hi = hi.max(point);
    }
    let collect = |support| -> Result<Cover<S>, Fault> {
        let mut cover = Cover::new(ground);
        let mut visit = |id| -> Result<(), Fault> {
            let vertices = surface::triangle(support, id, contacts)?.map(relative);
            for (index, &piece) in pieces().enumerate() {
                let part = piece.intersect(vertices);
                if part.len < 3 {
                    continue;
                }
                if let Some(join) = join {
                    for i in 0..3 {
                        let slot = Slot {
                            triangle: id,
                            edge: i as u8,
                        };
                        if piece.cuts(xz(vertices[i]), xz(vertices[(i + 1) % 3]))
                            && let Some(step) = join.boundary(support, slot, contacts)?
                        {
                            cover.joined = true;
                            cover.step |= step;
                        }
                    }
                }
                cover.include(part, vertices, support, id, ground.world, index == 0);
            }
            Ok(())
        };
        let mut result = Ok(());
        contacts.visit_bounds(support, lo.to_array(), hi.to_array(), |id| {
            if result.is_ok() {
                result = visit(id);
            }
        });
        result?;
        Ok(cover)
    };
    let main = collect(ground.support)?;
    if main.area >= area - tolerance || !main.joined {
        check_area(main.area, area, tolerance)?;
        return Ok(main.gaps);
    }

    let other = join
        .and_then(|j| j.opposite(ground.support))
        .ok_or(Fault::BlockedCrossing)?;
    let second = collect(other)?;
    if !second.joined {
        return Err(Fault::BlockedCrossing);
    }
    check_area(main.area + second.area, area, tolerance)?;
    let mut gaps = main.gaps;
    if second.gaps.min < gaps.min {
        gaps.min = second.gaps.min;
        gaps.limiting = second.gaps.limiting;
    }
    gaps.max = gaps.max.max(second.gaps.max);
    if main.step || second.step {
        gaps.step_min = Some(second.gaps.min);
    }
    Ok(gaps)
}
