//! Contact queries against the very triangles sent to the renderer. The
//! fit uses nominal support points while the reported mesh gaps include
//! creases inside a sole or tyre, even if none of its vertices lie there.
use super::{track::Run, *};

#[derive(Clone, Copy)]
pub(super) struct Sample<S, L> {
    pub hit: Hit<S>,
    span: Span<S, L>,
}

impl<S: Copy, L: Copy> Request<S, L> {
    fn fault(&self, reason: Reason) -> TeamFault<S, L> {
        TeamFault {
            xz: self.xz,
            ..self.anchor.fault(self.part, reason)
        }
    }
}

impl<S: Copy + Eq, L: Copy + Eq, C: Contacts<S, L>> Run<'_, S, L, C> {
    pub fn sample(&mut self, req: Request<S, L>) -> Result<Sample<S, L>, TeamFault<S, L>> {
        self.scratch.stats.passages += 1;
        let span = self.source.passage(req).map_err(|why| TeamFault {
            triangle: why.triangle,
            edge: why.edge,
            link: why.link,
            ..req.fault(Reason::Denied)
        })?;
        let matched = |s| {
            s == span.support
                || span.crossing.is_some_and(|c| {
                    (c.from == s && c.to == span.support) || (c.to == s && c.from == span.support)
                })
        };
        if !matched(req.anchor.support)
            || span
                .crossing
                .is_some_and(|c| c.to == c.from || (c.from != span.support && c.to != span.support))
            || req.previous.is_some_and(|p| {
                p.support != span.support
                    && (xz(p.xyz.into()).to_array() == req.xz
                        || !span
                            .crossing
                            .is_some_and(|c| c.from == p.support && c.to == span.support))
            })
        {
            return Err(TeamFault {
                link: span.crossing.map(|c| c.link),
                support: Some(span.support),
                ..req.fault(Reason::MissingLink)
            });
        }
        self.scratch.stats.points += 1;
        let Some(hit) = self.source.point(span.support, req.xz) else {
            return Err(TeamFault {
                support: Some(span.support),
                ..req.fault(Reason::MissingPoint)
            });
        };
        let n = DVec3::from(hit.normal);
        if hit.support != span.support
            || !DVec3::from(hit.xyz).is_finite()
            || xz(hit.xyz.into()).to_array() != req.xz
            || !n.is_finite()
            || n.y <= 0.
            || (n.length_squared() - 1.).abs() > 1e-6
        {
            return Err(TeamFault {
                support: Some(span.support),
                triangle: Some(hit.triangle),
                actual_y: Some(hit.xyz[1]),
                ..req.fault(Reason::InvalidHit)
            });
        }
        Ok(Sample { hit, span })
    }

    pub fn tyre(
        &mut self,
        req: Request<S, L>,
        bed: Frame,
        hub: DVec3,
        angle: f64,
    ) -> Result<Contact<S>, TeamFault<S, L>> {
        let sample = self.sample(req)?;
        let tread = &mut self.scratch.tread;
        let radius = self.input.dimensions.radius_m;
        tread.place(hub, bed, angle, radius);
        let previous = self.input.previous.and_then(|p| match req.part {
            Part::Tyre(i) => {
                let old = p.wheels[i].hub;
                let reach = old.distance(p.bed.origin) + radius + 0.05;
                Some((
                    Tread::bounds(p.bed, old, radius),
                    arc_error(p.bed, bed, reach),
                ))
            }
            _ => None,
        });
        measure(
            self.source,
            req,
            sample,
            Pad {
                end: Tread::bounds(bed, hub, radius),
                previous,
            },
            Surface::Tyre(tread),
            &mut self.scratch.stats,
        )
    }

    /// The host hoof's iron is a flat twelve-sided ring. First lay it in
    /// the anchor plane, then raise it onto the highest clipped contact.
    pub fn sole(
        &mut self,
        req: Request<S, L>,
        heading: DVec3,
        lift: f64,
    ) -> Result<(Frame, Contact<S>), TeamFault<S, L>> {
        let sample = self.sample(req)?;
        let n = DVec3::from(sample.hit.normal);
        let tangent = heading - DVec3::Y * (n.dot(heading) / n.y);
        let rotation = track::look(tangent, n).ok_or_else(|| req.fault(Reason::UnsupportedTilt))?;
        let mut sole = Frame {
            origin: sample.hit.xyz.into(),
            rotation,
        };
        let ring = sole_ring(sole);
        let previous = self.input.previous.and_then(|p| match req.part {
            Part::Hoof(i) => {
                let old = p.legs[i].joints[2];
                Some((sole_ring(old).map(xz), arc_error(old, sole, 0.13)))
            }
            _ => None,
        });
        let mut measured = measure(
            self.source,
            req,
            sample,
            Pad {
                end: ring.map(xz),
                previous,
            },
            Surface::Sole(&ring),
            &mut self.scratch.stats,
        )?;
        sole.origin.y += lift - measured.gap_m;
        measured.gap_m = lift;
        Ok((sole, measured))
    }
}

fn sole_ring(sole: Frame) -> [DVec3; 12] {
    std::array::from_fn(|i| {
        let (s, c) = (TAU * i as f64 / 12.).sin_cos();
        sole.point(DVec3::new(0.094 * c, 0., 0.115 * s - 0.015))
    })
}

/// Same 32 sections, eight profile samples and diagonals as the iron band
/// around the wooden wheel. The rolling radius remains smooth, so the 32
/// facets do not make a loaded wagon bounce at each wheel rotation.
#[derive(Default)]
pub(super) struct Tread {
    vertices: [[DVec3; 8]; 32],
    radial: [DVec3; 32],
}

impl Tread {
    fn place(&mut self, hub: DVec3, bed: Frame, roll: f64, radius: f64) {
        let axis = bed.right();
        let up = bed.up();
        let back = -bed.forward();
        let profile: [(f64, DVec3); 8] = std::array::from_fn(|j| {
            let (s, c) = (TAU * j as f64 / 8.).sin_cos();
            (radius - 0.016 + 0.016 * c, axis * (0.05 * s))
        });
        for i in 0..32 {
            let (s, c) = (roll + TAU * i as f64 / 32.).sin_cos();
            let radial = up * c + back * s;
            self.radial[i] = radial;
            self.vertices[i] = profile.map(|(r, offset)| hub + radial * r + offset);
        }
    }

    /// Conservative XZ strip required for the whole tread. It can touch a
    /// closed edge from within. Do not silently bridge a cut-out or a wall.
    fn bounds(bed: Frame, hub: DVec3, radius: f64) -> [DVec2; 4] {
        let t = xz(bed.forward()).normalize();
        let r = t.perp();
        let h = xz(hub);
        let half = |n: DVec2| {
            radius * n.dot(xz(bed.forward())).hypot(n.dot(xz(bed.up())))
                + 0.05 * n.dot(xz(bed.right())).abs()
        };
        let a = t * half(t);
        let b = r * half(r);
        [h - a - b, h + a - b, h + a + b, h - a + b]
    }
}

#[derive(Clone, Copy)]
enum Surface<'a> {
    Tyre(&'a Tread),
    Sole(&'a [DVec3; 12]),
}

struct Plane {
    at: DVec3,
    n: DVec3,
    corners: [DVec2; 3],
}

impl Plane {
    fn new([a, b, c]: [DVec3; 3]) -> Option<Self> {
        let n = (b - a).cross(c - a).try_normalize()?;
        (n.y > 0. && n.is_finite()).then_some(Self {
            at: a,
            n,
            corners: [xz(a), xz(b), xz(c)],
        })
    }

    fn gap(&self, p: DVec3) -> f64 {
        self.n.dot(p - self.at) / self.n.y
    }

    fn contains(&self, p: DVec2) -> bool {
        (0..3).all(|i| {
            let a = self.corners[i];
            (self.corners[(i + 1) % 3] - a).perp_dot(p - a) <= 0.
        })
    }

    // visit_bounds is a broad phase. In particular both triangles of a
    // large rectangle have the same bounds. Reject the far half before
    // clipping hundreds of little mesh faces. Ground winding is clockwise
    // in XZ, while the pad winding is counterclockwise.
    fn misses(&self, pad: &[DVec2]) -> bool {
        (0..3).any(|i| {
            let a = self.corners[i];
            let edge = self.corners[(i + 1) % 3] - a;
            pad.iter().all(|&p| edge.perp_dot(p - a) > 0.)
        }) || (0..pad.len()).any(|i| {
            let a = pad[i];
            let edge = pad[(i + 1) % pad.len()] - a;
            self.corners.iter().all(|&p| edge.perp_dot(p - a) < 0.)
        })
    }

    // Clip a mesh triangle to the vertical prism of a ground triangle.
    // The gap is affine on the resulting convex polygon, so a minimum is
    // attained at one of its at most six vertices.
    fn clip(&self, mesh: [DVec3; 3], min: &mut Minimum, stats: &mut Stats) {
        if mesh.iter().all(|&p| self.gap(p) >= min.gap) {
            return;
        }
        stats.clipped += 1;
        let mut polygon = [DVec3::ZERO; 8];
        polygon[..3].copy_from_slice(&mesh);
        let mut count = 3;
        for i in 0..3 {
            let a = self.corners[i];
            let line = self.corners[(i + 1) % 3] - a;
            let mut from = polygon[count - 1];
            let mut d = line.perp_dot(xz(from) - a);
            let mut used = 0;
            let mut next = [DVec3::ZERO; 8];
            for &to in &polygon[..count] {
                let e = line.perp_dot(xz(to) - a);
                if (d < 0. && e > 0.) || (d > 0. && e < 0.) {
                    next[used] = from.lerp(to, d / (d - e));
                    used += 1;
                }
                if e <= 0. {
                    next[used] = to;
                    used += 1;
                }
                d = e;
                from = to;
            }
            if used == 0 {
                return;
            }
            polygon = next;
            count = used;
        }
        for &p in &polygon[..count] {
            min.offer(self, p);
        }
    }

    fn minimum(&self, shape: Surface<'_>, stats: &mut Stats) -> Minimum {
        let mut min = Minimum {
            gap: f64::INFINITY,
            p: DVec3::ZERO,
        };
        match shape {
            Surface::Sole(ring) => {
                for &p in ring {
                    if self.contains(xz(p)) {
                        min.offer(self, p);
                    }
                }
                for i in 1..11 {
                    self.clip([ring[0], ring[i], ring[i + 1]], &mut min, stats);
                }
            }
            Surface::Tyre(t) => {
                // All profile radii are positive. First maximise penetration
                // for an infinite plane, then handle the constrained case.
                let mut lowest = 0;
                for i in 1..32 {
                    if t.radial[i].dot(self.n) < t.radial[lowest].dot(self.n) {
                        lowest = i;
                    }
                }
                let mut full = Minimum {
                    gap: f64::INFINITY,
                    p: DVec3::ZERO,
                };
                for &v in &t.vertices[lowest] {
                    full.offer(self, v);
                }
                if self.contains(xz(full.p)) {
                    return full;
                }

                // Start near the bottom, so most faces need no clipping.
                for step in 0..32 {
                    let i = (lowest
                        + if step % 2 == 0 {
                            step / 2
                        } else {
                            31 - step / 2
                        })
                        % 32;
                    let a = &t.vertices[i];
                    let b = &t.vertices[(i + 1) % 32];
                    for j in 0..8 {
                        let k = (j + 1) % 8;
                        self.clip([a[j], b[j], a[k]], &mut min, stats);
                        self.clip([b[j], b[k], a[k]], &mut min, stats);
                    }
                }
            }
        }
        min
    }
}

struct Minimum {
    gap: f64,
    p: DVec3,
}
impl Minimum {
    fn offer(&mut self, plane: &Plane, p: DVec3) {
        let gap = plane.gap(p);
        if gap < self.gap {
            self.p = p;
            self.gap = gap;
        }
    }
}

// Cyrus-Beck clipping against a CCW convex footprint. A boundary strictly
// inside the footprint matters even when both its ends are in the interior.
fn cuts(pad: &[DVec2], a: DVec2, b: DVec2) -> bool {
    let mut lo: f64 = 0.;
    let mut hi: f64 = 1.;
    for i in 0..pad.len() {
        let edge = pad[(i + 1) % pad.len()] - pad[i];
        let x = edge.perp_dot(a - pad[i]);
        let y = edge.perp_dot(b - pad[i]);
        if x <= 0. && y <= 0. {
            return false;
        }
        if x <= 0. {
            lo = lo.max(x / (x - y));
        }
        if y <= 0. {
            hi = hi.min(x / (x - y));
        }
        if hi <= lo {
            return false;
        }
    }
    true
}

fn crosses(p: DVec2, q: DVec2, a: DVec2, b: DVec2) -> bool {
    let det = (q - p).perp_dot(b - a);
    if det == 0. {
        return false;
    }
    let along = (a - p).perp_dot(b - a) / det;
    let across = (a - p).perp_dot(q - p) / det;
    (0. ..=1.).contains(&along) && (0. ..=1.).contains(&across)
}

// For a point turning at a fixed radius, the interpolation error between
// the arc and the chord is bounded by max |p''| / 8. This also covers a
// translating pivot. A rolling tyre uses an enclosing cylinder, so its
// spin about the axle contributes no extra sweep.
fn arc_error(a: Frame, b: Frame, reach: f64) -> f64 {
    reach * a.rotation.angle_between(b.rotation).powi(2) / 8.
}

struct Pad<const N: usize> {
    end: [DVec2; N],
    previous: Option<([DVec2; N], f64)>,
}

impl<const N: usize> Pad<N> {
    fn touches(&self, a: DVec2, b: DVec2) -> bool {
        let Some((old, extra)) = &self.previous else {
            return cuts(&self.end, a, b);
        };
        // A separating direction for the two end footprints together
        // excludes the entire swept strip, including its outside flank.
        // Absence of such a witness reports a possible boundary conflict.
        let separate = |axis: DVec2| {
            let Some(n) = axis.try_normalize() else {
                return false;
            };
            let extent = n.dot(b - a);
            let high = extent.max(0.) + *extra;
            let low = extent.min(0.) - *extra;
            let vertices = old.iter().chain(&self.end);
            vertices.clone().all(|&p| n.dot(p - a) >= high)
                || vertices.clone().all(|&p| n.dot(p - a) <= low)
        };
        if separate((b - a).perp()) || separate((self.end[0] - old[0]).perp()) {
            return false;
        }
        for i in 0..N {
            let j = (i + 1) % N;
            if separate((old[j] - old[i]).perp()) || separate((self.end[j] - self.end[i]).perp()) {
                return false;
            }
        }
        true
    }
}

fn measure<S: Copy + Eq, L: Copy + Eq, const N: usize>(
    source: &impl Contacts<S, L>,
    req: Request<S, L>,
    sample: Sample<S, L>,
    pad: Pad<N>,
    shape: Surface<'_>,
    stats: &mut Stats,
) -> Result<Contact<S>, TeamFault<S, L>> {
    let point = DVec2::from(req.xz);
    let from = req.previous.map_or(point, |p| xz(p.xyz.into()));
    let mut lo = from.min(point);
    let mut hi = from.max(point);
    for &p in &pad.end {
        lo = lo.min(p);
        hi = hi.max(p);
    }
    if let Some((old, extra)) = pad.previous {
        for p in old {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        lo -= DVec2::splat(extra);
        hi += DVec2::splat(extra);
    }
    let mut fault = None;
    let mut best: Option<Contact<S>> = None;
    let mut matched = false;
    let mut portal = [false; 2];
    let span = sample.span;
    let other = span
        .crossing
        .map(|c| if span.support == c.from { c.to } else { c.from });
    for (index, support) in [Some(span.support), other].into_iter().enumerate() {
        let Some(support) = support else {
            break;
        };
        if index == 1 && !portal[0] {
            break;
        }
        let start = stats.faces;
        stats.visits += 1;
        source.visit(support, lo.to_array(), hi.to_array(), |face| {
            stats.faces += 1;
            if fault.is_some() {
                return;
            }
            let failure = |reason| TeamFault {
                support: Some(support),
                triangle: Some(face.triangle),
                ..req.fault(reason)
            };
            let Some(plane) = Plane::new(face.xyz.map(DVec3::from)) else {
                fault = Some(failure(Reason::InvalidFace));
                return;
            };
            if face.support != support {
                fault = Some(failure(Reason::InvalidFace));
                return;
            }
            if index == 0 && face.triangle == sample.hit.triangle {
                let error = plane.gap(sample.hit.xyz.into());
                if !error.is_finite()
                    || error.abs() > 1e-6
                    || plane.n.dot(sample.hit.normal.into()) < 1. - 1e-6
                {
                    fault = Some(TeamFault {
                        actual_y: Some(sample.hit.xyz[1]),
                        expected_y: Some(sample.hit.xyz[1] - error),
                        ..failure(Reason::InvalidHit)
                    });
                    return;
                }
                matched = true;
            }
            for (j, edge) in face.edges.into_iter().enumerate() {
                if edge == Edge::Shared {
                    continue;
                }
                let a = plane.corners[j];
                let b = plane.corners[(j + 1) % 3];
                if !pad.touches(a, b) && !crosses(from, point, a, b) {
                    continue;
                }
                if let (Edge::Portal { outgoing, incoming }, Some(c)) = (edge, span.crossing)
                    && (if support == c.from {
                        outgoing
                    } else {
                        incoming
                    }) == Some(c.link)
                {
                    portal[index] = true;
                    continue;
                }
                let (reason, link) = match edge {
                    Edge::Portal { outgoing, .. } => (Reason::MissingLink, outgoing),
                    _ => (Reason::Boundary, None),
                };
                fault = Some(TeamFault {
                    edge: Some(j as u8),
                    link,
                    ..failure(reason)
                });
                return;
            }
            if plane.misses(&pad.end) {
                if index == 0 && face.triangle == sample.hit.triangle {
                    fault = Some(failure(Reason::InvalidHit));
                }
                return;
            }
            let min = plane.minimum(shape, stats);
            if min.gap.is_finite()
                && best.is_none_or(|old| {
                    min.gap < old.gap_m
                        || (min.gap == old.gap_m && face.triangle < old.limiting.triangle)
                })
            {
                let ground = min.p - DVec3::Y * min.gap;
                let limiting = Hit {
                    support,
                    triangle: face.triangle,
                    xyz: ground.to_array(),
                    normal: plane.n.to_array(),
                };
                best = Some(Contact {
                    anchor: sample.hit,
                    limiting,
                    gap_m: min.gap,
                });
            }
        });
        stats.peak_faces = stats.peak_faces.max(stats.faces - start);
        if let Some(f) = fault {
            return Err(f);
        }
    }
    if !matched || best.is_none() {
        return Err(TeamFault {
            support: Some(span.support),
            triangle: Some(sample.hit.triangle),
            ..req.fault(Reason::MissingFace)
        });
    }
    if portal[0] != portal[1]
        || (req.previous.is_some_and(|p| p.support != span.support) && !portal[0])
    {
        return Err(TeamFault {
            link: span.crossing.map(|c| c.link),
            ..req.fault(Reason::MissingLink)
        });
    }
    Ok(best.expect("a clipped contact was required above"))
}
