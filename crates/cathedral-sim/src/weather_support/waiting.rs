//! Whole-body weather geometry for an already proposed waiting place.
//!
//! Project opaque triangles upstream of each rain-facing side of the body
//! onto that side. A vertical fall sees only the top. An oblique fall can
//! enter from two sides as well, even below an otherwise dry awning.
//!
//! To test the union we sweep the projected polygons. Between consecutive
//! vertex and crossing abscissae all interval endpoints have a fixed order.
//! One interior section per such strip therefore suffices, including for
//! small holes that a centre-and-corners or uniform sampling test would miss.

use super::geometry::{clip, finite, sub, xz};
use super::{
    Bounds, Contact, CoverFault, CoverIndex, Fault, Frame, Hit, Point, Probe, Receiver, Xz,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaitingBody<S> {
    pub contact: Contact<S>,
    pub footprint: Bounds,
    pub bottom_y: f64,
    pub top_y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaitingCover<S> {
    pub contact: Hit<S>,
    /// A witness on the body reached by the given rain, or None if dry.
    pub leak: Option<Point>,
    /// A point in the footprint with no triangle of the named support.
    /// This is a separate observation, not a clearance or movement ruling.
    pub unsupported: Option<Xz>,
}

#[derive(Clone, Copy, Debug)]
struct Edge {
    a: Xz,
    b: Xz,
}

impl Edge {
    fn height(self, x: f64) -> f64 {
        self.a[1] + (self.b[1] - self.a[1]) * ((x - self.a[0]) / (self.b[0] - self.a[0]))
    }

    fn crossing(self, other: Self, rect: Bounds) -> Option<f64> {
        let l = self.a[0].max(other.a[0]).max(rect.lo[0]);
        let r = self.b[0].min(other.b[0]).min(rect.hi[0]);
        if l >= r {
            return None;
        }
        let a = self.height(l) - other.height(l);
        let b = self.height(r) - other.height(r);
        if a * b >= 0. {
            return None;
        }
        let x = l + (r - l) * (a / (a - b));
        let z = self.height(x);
        (rect.lo[1] < z && z < rect.hi[1]).then_some(x)
    }
}

/// Reuse this buffer for a sequence of waiting candidates. Never used by
/// the droplet or listener paths. Bound work for malformed coincident meshes
/// and report exhaustion explicitly, without awarding shelter.
#[derive(Debug, Default)]
pub struct WaitingScratch {
    edges: Vec<Edge>,
    ends: Vec<usize>,
    cuts: Vec<f64>,
    spans: Vec<Xz>,
}

impl WaitingScratch {
    pub fn buffer_bytes(&self) -> usize {
        self.edges.capacity() * size_of::<Edge>()
            + self.ends.capacity() * size_of::<usize>()
            + self.cuts.capacity() * size_of::<f64>()
            + self.spans.capacity() * size_of::<Xz>()
    }

    fn reset(&mut self, rect: Bounds) {
        self.edges.clear();
        self.ends.clear();
        self.cuts.clear();
        self.cuts.extend([rect.lo[0], rect.hi[0]]);
    }

    fn polygon(&mut self, rect: Bounds, vertices: &[Xz]) -> Result<(), ()> {
        if vertices.len() < 3 {
            return Ok(());
        }
        let mut b = Bounds::point(vertices[0]);
        for &v in &vertices[1..] {
            b.add(v);
        }
        if !b.intersects(rect) {
            return Ok(());
        }
        let mut a = vertices[vertices.len() - 1];
        for &b in vertices {
            if a[0] > rect.lo[0] && a[0] < rect.hi[0] {
                self.cuts.push(a[0]);
            }
            if a[0] != b[0] {
                // Both users of a shared edge evaluate it in the same order.
                let edge = if a[0] < b[0] {
                    Edge { a, b }
                } else {
                    Edge { a: b, b: a }
                };
                let d = sub(edge.b, edge.a);
                for z in [rect.lo[1], rect.hi[1]] {
                    if d[1] != 0. {
                        let t = (z - edge.a[1]) / d[1];
                        let x = edge.a[0] + t * d[0];
                        if t > 0. && t < 1. && x > rect.lo[0] && x < rect.hi[0] {
                            self.cuts.push(x);
                        }
                    }
                }
                for &old in &self.edges {
                    if let Some(x) = edge.crossing(old, rect) {
                        self.cuts.push(x);
                    }
                }
                self.edges.push(edge);
            }
            a = b;
        }
        self.ends.push(self.edges.len());
        if self.edges.len() > 2048 || self.cuts.len() > 32768 || self.ends.len() > 1024 {
            Err(())
        } else {
            Ok(())
        }
    }

    fn gap(&mut self, rect: Bounds) -> Option<Xz> {
        self.cuts.sort_unstable_by(f64::total_cmp);
        let scale = rect
            .lo
            .into_iter()
            .chain(rect.hi)
            .map(f64::abs)
            .fold(1., f64::max);
        // Only absorb roundoff from f64 clipping and projection. No f32
        // skin or arbitrary millimetre margin closes real openings.
        let tol = scale * 64. * f64::EPSILON;
        for pair in self.cuts.windows(2) {
            if pair[1] - pair[0] <= tol {
                continue;
            }
            let x = (pair[0] + pair[1]) * 0.5;
            self.spans.clear();
            let mut first = 0;
            for &end in &self.ends {
                let mut low = f64::INFINITY;
                let mut high = f64::NEG_INFINITY;
                for &edge in &self.edges[first..end] {
                    if edge.a[0] <= x && x <= edge.b[0] {
                        let z = edge.height(x);
                        low = low.min(z);
                        high = high.max(z);
                    }
                }
                first = end;
                if low < high {
                    self.spans.push([low, high]);
                }
            }
            self.spans.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
            let mut covered = rect.lo[1];
            for &[low, high] in &self.spans {
                if low > covered + tol {
                    return Some([x, (covered + low.min(rect.hi[1])) * 0.5]);
                }
                covered = covered.max(high);
                if covered >= rect.hi[1] - tol {
                    break;
                }
            }
            if covered < rect.hi[1] - tol {
                return Some([x, (covered + rect.hi[1]) * 0.5]);
            }
        }
        None
    }
}

#[derive(Clone, Copy)]
struct Side {
    axis: usize,
    at: f64,
    rect: Bounds,
    axes: [usize; 2],
}

impl Side {
    fn point(self, q: Xz) -> Point {
        let mut p = [0.; 3];
        p[self.axis] = self.at;
        p[self.axes[0]] = q[0];
        p[self.axes[1]] = q[1];
        p
    }

    fn shadow(self, tri: [Point; 3], rain: Point, scratch: &mut WaitingScratch) -> Result<(), ()> {
        let k = self.axis;
        let mut a = [[0.; 3]; 5];
        let mut b = [[0.; 3]; 5];
        let start = self.at - rain[k];
        let n = clip(&tri, &mut a, k, self.at.min(start), true);
        let n = clip(&a[..n], &mut b, k, self.at.max(start), false);
        if n < 3 || b[..n].iter().all(|v| v[k] == self.at) {
            return Ok(());
        }
        let mut polygon = [[0.; 2]; 5];
        for (pair, v) in polygon.iter_mut().zip(&b[..n]) {
            let t = (self.at - v[k]) / rain[k];
            *pair = self.axes.map(|i| v[i] + rain[i] * t);
        }
        scratch.polygon(self.rect, &polygon[..n])
    }
}

impl<S: Copy + Eq> CoverIndex<S> {
    /// Measure an already placed body. Rain is the displacement from an
    /// upstream source plane to the body, e.g. [0,-40,0] for 40 m of vertical
    /// rain. Include the whole overhead reach of interest. This is geometry
    /// only. Route, body clearance, occupancy and access stay with the host.
    pub fn waiting_cover(
        &self,
        frame: &Frame<'_, S>,
        body: WaitingBody<S>,
        rain: Point,
        scratch: &mut WaitingScratch,
    ) -> Result<WaitingCover<S>, CoverFault<S>> {
        self.check(frame)?;
        let foot = body.contact;
        let pos = xz(foot.point);
        let rect = body.footprint;
        let error = |kind| self.fault(kind).on(foot.support).at(pos);
        if !rect.valid()
            || (0..2).any(|i| rect.lo[i] >= rect.hi[i])
            || !rect.contains(pos)
            || !frame.input.bounds.contains(rect.lo)
            || !frame.input.bounds.contains(rect.hi)
            || !finite([body.bottom_y, body.top_y])
            || body.bottom_y >= body.top_y
        {
            return Err(error(Fault::BadBounds));
        }
        if !finite(rain) || rain[1] >= 0. {
            return Err(error(Fault::InvalidSegment));
        }
        let probe = Probe {
            point: [pos[0], body.top_y, pos[1]],
            contact: Some(foot),
        };
        let contact = self
            .cover_at(frame, probe)?
            .contact
            .ok_or_else(|| error(Fault::MissingContact))?;
        scratch.reset(rect);
        self.visit(frame, rect, false, |face, _| {
            if face.tri.receiver == Receiver::Support(foot.support) {
                frame.count(|c| c.projected += 1);
                scratch
                    .polygon(rect, &face.points.map(xz))
                    .map_err(|_| error(Fault::ScratchFull).face(face.id))?;
            }
            Ok(())
        })?;
        let unsupported = scratch.gap(rect);
        let lo = [rect.lo[0], body.bottom_y, rect.lo[1]];
        let hi = [rect.hi[0], body.top_y, rect.hi[1]];
        for (axis, axes) in [(1, [0, 2]), (0, [2, 1]), (2, [0, 1])] {
            if rain[axis] == 0. {
                continue;
            }
            let rect = Bounds {
                lo: axes.map(|i| lo[i]),
                hi: axes.map(|i| hi[i]),
            };
            let side = Side {
                axis,
                at: if rain[axis] > 0. { lo[axis] } else { hi[axis] },
                rect,
                axes,
            };
            let mut area = Bounds::point(xz(side.point(rect.lo)));
            for q in [rect.lo, rect.hi] {
                let p = xz(side.point(q));
                area.add(p);
                area.add(sub(p, xz(rain)));
            }
            scratch.reset(rect);
            self.visit(frame, area, false, |face, _| {
                if face.tri.roles.rain {
                    frame.count(|c| c.projected += 1);
                    side.shadow(face.points, rain, scratch)
                        .map_err(|_| error(Fault::ScratchFull).face(face.id))?;
                }
                Ok(())
            })?;
            if let Some(point) = scratch.gap(rect) {
                return Ok(WaitingCover {
                    contact,
                    unsupported,
                    leak: Some(side.point(point)),
                });
            }
        }
        Ok(WaitingCover {
            contact,
            unsupported,
            leak: None,
        })
    }
}
