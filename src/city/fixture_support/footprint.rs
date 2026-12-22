//! Intersect one convex footprint with the delivered triangles. An affine
//! height attains its extrema at vertices of the intersection, including
//! crossings on its edges and vertices strictly inside the footprint.

use super::{Fault, FitStats, Sample, Source, Span, Surface, Triangle, WorldPoint, Xz, valid_xz};

fn sub(a: Xz, b: Xz) -> Xz {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: Xz, b: Xz) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn area(ring: &[Xz]) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let base = ring[0];
    ring[1..]
        .windows(2)
        .map(|pair| cross(sub(pair[0], base), sub(pair[1], base)))
        .sum::<f64>()
        * 0.5
}

struct Bounds {
    lo: Xz,
    hi: Xz,
    expected: f64,
    roundoff: f64,
}

fn bounds<S: Copy>(support: S, ring: &[Xz]) -> Result<Bounds, Fault<S>> {
    let bad = |corner| Fault::InvalidFootprint { support, corner };
    if ring.len() < 3 {
        return Err(bad(ring.len()));
    }
    let mut lo = ring[0];
    let mut hi = ring[0];
    for (i, &p) in ring.iter().enumerate() {
        if !valid_xz(p) {
            return Err(bad(i));
        }
        for axis in 0..2 {
            lo[axis] = lo[axis].min(p[axis]);
            hi[axis] = hi[axis].max(p[axis]);
        }
    }

    let signed = area(ring);
    let extent = sub(hi, lo);
    let scale = extent[0].max(extent[1]);
    // Bound area roundoff in the local XZ frame. This is never a contact
    // tolerance and never changes which side of an edge a point lies on.
    let roundoff = 64.0 * f64::EPSILON * scale * scale;
    if signed.abs() <= roundoff * ring.len() as f64 {
        return Err(bad(0));
    }
    // Testing only successive turns would also accept a star polygon.
    for (i, &a) in ring.iter().enumerate() {
        let j = (i + 1) % ring.len();
        let edge = sub(ring[j], a);
        for (k, &p) in ring.iter().enumerate() {
            if k != i && k != j && signed.signum() * cross(edge, sub(p, a)) <= 0.0 {
                return Err(bad(k));
            }
        }
    }
    Ok(Bounds {
        lo,
        hi,
        expected: signed.abs(),
        roundoff,
    })
}

/// Signed double area relative to an oriented line. Reversing a shared
/// edge negates the same two terms even when the footprint is far from zero.
fn side(a: Xz, b: Xz, p: Xz) -> f64 {
    cross(a, b) + cross(sub(b, a), p)
}

fn clip(input: &[Xz], output: &mut Vec<Xz>, a: Xz, b: Xz) {
    output.clear();
    let Some(mut start) = input.last().copied() else {
        return;
    };
    let mut previous = side(a, b, start);
    for &end in input {
        let current = side(a, b, end);
        // Emit an endpoint on the line only once. A crossing needs two
        // strictly opposite signs, so its denominator cannot vanish.
        if (previous < 0.0 && current > 0.0) || (previous > 0.0 && current < 0.0) {
            let t = previous / (previous - current);
            let d = sub(end, start);
            output.push([start[0] + t * d[0], start[1] + t * d[1]]);
        }
        if current >= 0.0 {
            output.push(end);
        }
        start = end;
        previous = current;
    }
}

fn first<S>(a: &Sample<S>, b: &Sample<S>) -> bool {
    let number = |sample: &Sample<S>| match &sample.source {
        Source::Face { triangle, .. } => Some(*triangle),
        Source::Fixed(_) => None,
    };
    (a.at.xz, number(a)) < (b.at.xz, number(b))
}

fn include<S: Copy>(span: &mut Option<Span<S>>, p: Sample<S>) {
    let Some(extrema) = span else {
        *span = Some(Span::single(p));
        return;
    };
    let y = p.at.world_y;
    if y < extrema.low.at.world_y || (y == extrema.low.at.world_y && first(&p, &extrema.low)) {
        extrema.low = p;
    }
    if y > extrema.high.at.world_y || (y == extrema.high.at.world_y && first(&p, &extrema.high)) {
        extrema.high = p;
    }
}

/// One pair of small buffers per fit, reused across all faces and feet.
#[derive(Default)]
pub(super) struct Scratch {
    polygon: Vec<Xz>,
    next: Vec<Xz>,
}

impl Scratch {
    pub(super) fn bytes(&self) -> usize {
        (self.polygon.capacity() + self.next.capacity()) * std::mem::size_of::<Xz>()
    }

    fn intersect<S: Copy>(
        &mut self,
        ring: &[Xz],
        face: Triangle<S>,
        span: &mut Option<Span<S>>,
    ) -> Result<f64, Fault<S>> {
        let bad = || Fault::InvalidTriangle {
            support: face.support,
            triangle: face.id,
        };
        if !face.vertices.iter().flatten().all(|v| v.is_finite()) {
            return Err(bad());
        }

        // Work about a footprint corner. Keep vertex Y in world metres.
        let origin = ring[0];
        let mut xyz = face
            .vertices
            .map(|[x, y, z]| (sub([f64::from(x), f64::from(z)], origin), f64::from(y)));
        let ab = sub(xyz[1].0, xyz[0].0);
        let ac = sub(xyz[2].0, xyz[0].0);
        let twice = cross(ab, ac);
        let scale = ab.into_iter().chain(ac).map(f64::abs).fold(0.0, f64::max);
        // An upward XYZ face is clockwise in XZ. Reject a reversed
        // delivery, then walk the accepted face counterclockwise to clip.
        if twice >= -16.0 * f64::EPSILON * scale * scale {
            return Err(bad());
        }
        xyz.swap(1, 2);
        let [(a, ay), (b, by), (c, cy)] = xyz;
        self.polygon.clear();
        self.polygon.extend(ring.iter().map(|&p| sub(p, origin)));
        for (u, v) in [(a, b), (b, c), (c, a)] {
            clip(&self.polygon, &mut self.next, u, v);
            if self.next.len() < 3 {
                return Ok(0.0);
            }
            std::mem::swap(&mut self.polygon, &mut self.next);
        }
        let covered = area(&self.polygon).abs();
        if covered == 0.0 {
            return Ok(0.0);
        }
        for &p in &self.polygon {
            let wb = side(c, a, p) / twice.abs();
            let wc = side(a, b, p) / twice.abs();
            let world_y = ay + wb * (by - ay) + wc * (cy - ay);
            let xz = [origin[0] + p[0], origin[1] + p[1]];
            if !super::valid(world_y) || !valid_xz(xz) {
                return Err(bad());
            }
            include(
                span,
                Sample {
                    source: Source::Face {
                        support: face.support,
                        triangle: face.id,
                    },
                    at: WorldPoint { xz, world_y },
                },
            );
        }
        Ok(covered)
    }

    pub(super) fn span<S: Copy + Eq>(
        &mut self,
        surface: &impl Surface<S>,
        support: S,
        ring: &[Xz],
        stats: &mut FitStats,
    ) -> Result<Span<S>, Fault<S>> {
        let Bounds {
            lo,
            hi,
            expected,
            roundoff,
        } = bounds(support, ring)?;
        // A convex polygon gains at most one corner per clipping line.
        for buffer in [&mut self.polygon, &mut self.next] {
            buffer.clear();
            buffer.reserve_exact(ring.len() + 3);
        }
        let mut span = None;
        let mut error = None;
        let mut covered = 0.0;
        let mut pieces = 0usize;
        stats.bounds_queries += 1;
        surface.visit_bounds(support, lo, hi, &mut |face| {
            stats.candidates += 1;
            if error.is_some() {
                return;
            }
            if face.support != support {
                error = Some(Fault::WrongSupport {
                    expected: support,
                    actual: face.support,
                    triangle: face.id,
                });
                return;
            }
            match self.intersect(ring, face, &mut span) {
                Ok(area) if area > 0.0 => {
                    covered += area;
                    pieces += 1;
                }
                Ok(_) => {}
                Err(why) => error = Some(why),
            }
        });
        if let Some(reason) = error {
            return Err(reason);
        }
        stats.clipped_faces += pieces;
        let span = span.ok_or(Fault::MissingSupport {
            support,
            xz: ring[0],
        })?;
        // The surface guarantees disjoint face interiors on this support.
        // Thus a deficit detects even a hole wholly inside the footprint.
        let tolerance = roundoff * (ring.len() + pieces) as f64;
        if (expected - covered).abs() > tolerance || expected <= tolerance {
            return Err(Fault::Coverage {
                support,
                xz: ring[0],
                expected,
                covered,
            });
        }
        Ok(span)
    }
}
