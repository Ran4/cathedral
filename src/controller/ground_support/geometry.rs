//! Support of a moving square under a linear triangle, in f64 after the
//! controller and the mesh have each formed their actual f32 coordinates.
//!
//! In configuration space the swept face is a triangle plus an axis-aligned
//! box. Its separating axes are X/Y/Z, the triangle normal and each triangle
//! edge crossed with X/Y/Z. The horizontal axes clip the time interval. The
//! remaining axes bound centre Y by affine functions of time. Their lower
//! envelope above the face is the EXACT maximum over the clipped footprint,
//! including an edge crossing the square or a vertex entirely inside it.
//! The upper envelope below it is the corresponding underside.

use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Interval {
    pub lo: f64,
    pub hi: f64,
    pub inward_hit: DVec2,
}

impl Interval {
    pub const FULL: Self = Self {
        lo: 0.,
        hi: 1.,
        inward_hit: DVec2::ZERO,
    };

    // Keep margin + rate * t >= 0. For a horizontal face on which the motion
    // stays parallel, require positive overlap instead of edge contact.
    pub fn clip(&mut self, margin: f64, rate: f64, outward: DVec2) -> bool {
        if rate == 0. {
            return margin > 0. || (margin == 0. && outward == DVec2::ZERO);
        }
        let t = -margin / rate;
        if rate > 0. {
            if t > self.lo || (t == self.lo && self.inward_hit == DVec2::ZERO) {
                self.lo = t;
                self.inward_hit = outward;
            }
        } else {
            self.hi = self.hi.min(t);
        }
        self.lo < self.hi
    }

    pub fn axis(&mut self, q: f64, dq: f64, lo: f64, hi: f64, n: DVec2) -> bool {
        self.clip(q - lo, dq, -n) && self.clip(hi - q, -dq, n)
    }
}

fn support_radius(n: DVec2) -> f64 {
    f64::from(expansion().x) * (n.x.abs() + n.y.abs())
}

impl Passage {
    /// Test the named segment at the actual side impact. Inverting the
    /// rounded centre ± half operation needs the adjacent f32 bounds.
    /// This associates an already proven hit, it cannot create a hit.
    pub(super) fn touches(self, q: Vec2) -> bool {
        let a = self.a.as_dvec2();
        let d = self.b.as_dvec2() - a;
        let r = f64::from(expansion().x);
        let mut part = Interval::FULL;
        (0..2).all(|k| {
            part.axis(
                a[k],
                d[k],
                f64::from(q[k].next_down()) - r,
                f64::from(q[k].next_up()) + r,
                DVec2::ZERO,
            )
        })
    }
}

/// A finite boundary is swept against the square, including both endpoints.
/// Clipping only to the infinite line would open the next wall past a ramp.
pub(super) fn edge_interval(a: Vec2, b: Vec2, q: DVec2, d: DVec2) -> Option<Interval> {
    let a = a.as_dvec2();
    let b = b.as_dvec2();
    let r = f64::from(expansion().x);
    let lo = a.min(b) - DVec2::splat(r);
    let hi = a.max(b) + DVec2::splat(r);
    let n = (b - a).perp().normalize();
    let pad = support_radius(n);
    let mut time = Interval::FULL;
    (time.axis(q.x, d.x, lo.x, hi.x, DVec2::X)
        && time.axis(q.y, d.y, lo.y, hi.y, DVec2::Y)
        && time.axis(n.dot(q - a), n.dot(d), -pad, pad, n))
    .then_some(time)
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Line {
    pub y: f64,
    pub dy: f64,
    pub gradient: DVec2,
}

impl Line {
    pub fn at(self, t: f64) -> f64 {
        self.y + self.dy * t
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Piece {
    pub time: Interval,
    pub line: Line,
    pub owner: Footing,
}

#[derive(Debug)]
pub(super) struct Panel {
    points: [DVec2; 3],
    ys: [f64; 3],
    pub bounds: Bounds,
    gradient: DVec2,
    upward: bool,
}

impl Panel {
    pub fn new(corners: [[f32; 3]; 3]) -> Self {
        let v = corners.map(|p| Vec3::from_array(p).as_dvec3());
        let normal = (v[1] - v[0]).cross(v[2] - v[0]);
        let gradient = -normal.xz() / normal.y;
        let points = v.map(|p| p.xz());
        let bounds = Bounds {
            lo: points[0].min(points[1]).min(points[2]),
            hi: points[0].max(points[1]).max(points[2]),
        };
        Self {
            points,
            ys: v.map(|p| p.y),
            gradient,
            bounds,
            upward: normal.y > 0.,
        }
    }

    pub fn band(&self, id: u32, q: DVec2, d: DVec2) -> Option<Band> {
        self.clip(Source::Surface(id), q, d)
    }

    pub fn clip(&self, source: Source, q: DVec2, d: DVec2) -> Option<Band> {
        let mut time = Interval::FULL;
        let r = f64::from(expansion().x);
        let Bounds { lo, hi } = self.bounds;
        if !time.axis(q.x, d.x, lo.x - r, hi.x + r, DVec2::X)
            || !time.axis(q.y, d.y, lo.y - r, hi.y + r, DVec2::Y)
        {
            return None;
        }
        for i in 0..3 {
            // Ordered upward in XYZ gives clockwise winding in XZ.
            let a = self.points[i];
            let n = (self.points[(i + 1) % 3] - a).perp().normalize();
            if !time.clip(support_radius(n) - n.dot(q - a), -n.dot(d), n) {
                return None;
            }
        }

        let mut band = Band {
            source,
            can_bear: true,
            time,
            grade: self.gradient.length(),
            top: [Line::default(); 8],
            bottom: [Line::default(); 8],
            count: 0,
            bottom_count: 0,
        };
        let mut add_axis = |gradient: DVec2| {
            if band.top[..band.count]
                .iter()
                .any(|l| l.gradient == gradient)
            {
                return;
            }
            // Work near the actual query. This also keeps steep, narrow
            // triangles from subtracting world-scale plane intercepts.
            let h = |i: usize| self.ys[i] + gradient.dot(q - self.points[i]);
            let (a, b, c) = (h(0), h(1), h(2));
            let pad = support_radius(gradient) + f64::from(expansion().y);
            let dy = gradient.dot(d);
            band.top[band.count] = Line {
                y: a.max(b).max(c) + pad,
                dy,
                gradient,
            };
            band.bottom[band.count] = Line {
                y: a.min(b).min(c) - pad,
                dy,
                gradient,
            };
            band.count += 1;
        };
        add_axis(DVec2::ZERO);
        add_axis(self.gradient);
        for i in 0..3 {
            let j = (i + 1) % 3;
            let edge = self.points[j] - self.points[i];
            let rise = self.ys[j] - self.ys[i];
            if edge.x != 0. {
                add_axis(DVec2::new(rise / edge.x, 0.));
            }
            if edge.y != 0. {
                add_axis(DVec2::new(0., rise / edge.y));
            }
        }
        band.bottom_count = band.count;
        Some(band)
    }
}

#[derive(Debug)]
pub(super) struct Band {
    pub source: Source,
    // The part of a clipped wall outside its walk cannot acquire the
    // walk's permission just because both volumes have the same solid id.
    pub can_bear: bool,
    pub time: Interval,
    pub grade: f64,
    top: [Line; 8],
    bottom: [Line; 8],
    count: usize,
    bottom_count: usize,
}

impl Band {
    pub fn to_bedrock(&mut self) {
        self.bottom_count = 0;
    }

    pub fn with_underside(mut self, bottom: Self) -> Self {
        self.bottom = bottom.bottom;
        self.bottom_count = bottom.bottom_count;
        self
    }

    pub fn wall(source: Source, time: Interval, bottom: f32, top: &[Line]) -> Self {
        let mut band = Self {
            source,
            can_bear: false,
            time,
            grade: 0.,
            top: [Line::default(); 8],
            bottom: [Line::default(); 8],
            count: top.len(),
            bottom_count: 1,
        };
        band.top[..top.len()].copy_from_slice(top);
        band.bottom[0].y = f64::from(bottom);
        band
    }

    pub fn footing(&self, scene: &Scene<'_>) -> Option<Footing> {
        if !self.can_bear {
            return None;
        }
        match self.source {
            Source::Surface(id) => Some(Footing {
                support: scene.street.triangles()[id as usize].support,
                bearing: Face::Triangle(id),
                via: None,
            }),
            Source::Solid(key, _) => scene.solid_footing(key),
            Source::Edge(_) => None,
        }
    }

    pub fn upper(&self, t: f64) -> f64 {
        self.top[..self.count]
            .iter()
            .map(|l| l.at(t))
            .fold(f64::INFINITY, f64::min)
    }

    pub fn lower(&self, t: f64) -> f64 {
        self.bottom[..self.bottom_count]
            .iter()
            .map(|l| l.at(t))
            .fold(f64::NEG_INFINITY, f64::max)
    }

    pub fn emit(&self, support: SupportId, out: &mut Vec<Piece>) {
        let bearing = match self.source {
            Source::Surface(id) => Face::Triangle(id),
            Source::Solid(_, Some(id)) if self.can_bear => Face::SolidTop(id),
            _ => return,
        };
        let owner = Footing {
            support,
            bearing,
            via: None,
        };
        let top = &self.top[..self.count];
        for &line in top {
            let mut time = self.time;
            if top
                .iter()
                .all(|other| time.clip(other.y - line.y, other.dy - line.dy, DVec2::ZERO))
            {
                out.push(Piece { time, line, owner });
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Bounds {
    pub lo: DVec2,
    pub hi: DVec2,
}

impl Bounds {
    pub fn sweep(q: DVec2, d: DVec2) -> Self {
        let pad = DVec2::splat(f64::from(expansion().x));
        Self {
            lo: q.min(q + d) - pad,
            hi: q.max(q + d) + pad,
        }
    }

    fn overlaps(self, b: Self) -> bool {
        self.lo.cmple(b.hi).all() && self.hi.cmpge(b.lo).all()
    }

    pub fn union(self, b: Self) -> Self {
        Self {
            lo: self.lo.min(b.lo),
            hi: self.hi.max(b.hi),
        }
    }
}

/// Median splits once at binding time. Do not iterate over the city for every
/// change of support inside a tick. The original slice order stays intact.
#[derive(Debug, Default)]
pub(super) struct Index {
    order: Vec<u32>,
    nodes: Vec<Node>,
}

#[derive(Debug)]
struct Node {
    bounds: Bounds,
    first: usize,
    end: usize,
    skip: usize,
}

impl Index {
    pub fn build(items: impl Iterator<Item = Bounds>) -> Self {
        let boxes: Vec<_> = items.collect();
        let mut index = Self {
            order: (0..boxes.len() as u32).collect(),
            nodes: Vec::new(),
        };
        if !boxes.is_empty() {
            index.split(&boxes, 0, boxes.len());
        }
        index
    }

    fn split(&mut self, boxes: &[Bounds], first: usize, end: usize) {
        let bounds = self.order[first..end]
            .iter()
            .map(|&i| boxes[i as usize])
            .reduce(Bounds::union)
            .unwrap();
        let slot = self.nodes.len();
        self.nodes.push(Node {
            bounds,
            first,
            end,
            skip: 0,
        });
        if end - first > 8 {
            let size = bounds.hi - bounds.lo;
            let k = usize::from(size.y > size.x);
            let mid = first + (end - first) / 2;
            let centre = |i: u32| {
                let b = boxes[i as usize];
                b.lo[k] + b.hi[k]
            };
            self.order[first..end].select_nth_unstable_by(mid - first, |&i, &j| {
                centre(i).total_cmp(&centre(j)).then(i.cmp(&j))
            });
            self.split(boxes, first, mid);
            self.split(boxes, mid, end);
        }
        self.nodes[slot].skip = self.nodes.len();
    }

    pub fn query(&self, bounds: Bounds, out: &mut Vec<u32>) {
        out.clear();
        let mut cursor = 0;
        while cursor < self.nodes.len() {
            let node = &self.nodes[cursor];
            if !node.bounds.overlaps(bounds) {
                cursor = node.skip;
                continue;
            }
            cursor += 1;
            if node.skip == cursor {
                out.extend_from_slice(&self.order[node.first..node.end]);
            }
        }
        out.sort_unstable();
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Closed {
    pub slot: EdgeSlot,
    pub from: SupportId,
    pub a: Vec2,
    pub b: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Exit {
    Open(Passage),
    Shut(Closed),
}

impl Street {
    /// Build once. The flag callback identifies ramp *triangle indices*. It is
    /// solely for diagnostics. Never ask a raw terrain function for height.
    pub fn new(street: &StreetSurface, is_ramp: impl Fn(u32) -> bool) -> Result<Self, Fault> {
        let vertices = street.vertices();
        let triangles = street.triangles();
        let mut result = Self::default();
        let mut bounds = std::collections::BTreeMap::new();
        for (i, face) in triangles.iter().enumerate() {
            let id = i as u32;
            let mut xyz = [[0.; 3]; 3];
            for (p, &index) in xyz.iter_mut().zip(&face.corners) {
                *p = *vertices
                    .get(index as usize)
                    .ok_or(Fault::InvalidTriangle(id))?;
            }
            let panel = Panel::new(xyz);
            if !panel.upward || !panel.gradient.is_finite() {
                return Err(Fault::InvalidTriangle(id));
            }
            result.ramp.push(is_ramp(id));
            bounds
                .entry((face.support, face.patch))
                .and_modify(|b: &mut Bounds| {
                    *b = b.union(panel.bounds);
                })
                .or_insert(panel.bounds);
            for (e, edge) in face.edges.iter().enumerate() {
                let slot = EdgeSlot {
                    triangle: id,
                    edge: e as u8,
                };
                let Some(other) = edge.other else {
                    if let Some(link) = edge.link {
                        return Err(Fault::InvalidLink(link));
                    }
                    // No opposite face: a real end. The caller supplies any
                    // physical wall and explicit passage to an existing solid.
                    continue;
                };
                let opposite = triangles
                    .get(other.triangle as usize)
                    .ok_or(Fault::InvalidEdge(slot))?;
                let back = opposite
                    .edges
                    .get(other.edge as usize)
                    .ok_or(Fault::InvalidEdge(slot))?;
                if back.other != Some(slot) {
                    return Err(Fault::InvalidEdge(slot));
                }
                let source = [xyz[e], xyz[(e + 1) % 3]].map(Vec3::from_array);
                let other_i = other.edge as usize;
                let mut target = [Vec3::ZERO; 2];
                for (j, point) in target.iter_mut().enumerate() {
                    let index = opposite.corners[(other_i + 1 - j) % 3] as usize;
                    *point =
                        Vec3::from_array(*vertices.get(index).ok_or(Fault::InvalidEdge(slot))?);
                }
                let step = |kind| matches!(kind, EdgeKind::Threshold | EdgeKind::Stair);
                let [a, b] = source.map(|v| v.xz());
                if [a, b] != target.map(|v| v.xz())
                    || (source != target && (!step(edge.kind) || !step(back.kind)))
                {
                    return Err(Fault::InvalidEdge(slot));
                }
                if opposite.support == face.support {
                    if source != target || edge.link.is_some() {
                        return Err(Fault::InvalidEdge(slot));
                    }
                    continue;
                }
                if !step(edge.kind) && edge.kind != EdgeKind::Ramp {
                    return Err(Fault::InvalidEdge(slot));
                }
                let exit = match edge.link {
                    Some(link) => Exit::Open(Passage {
                        id: link,
                        from: face.support,
                        to: opposite.support,
                        kind: edge.kind,
                        a,
                        b,
                    }),
                    None => Exit::Shut(Closed {
                        slot,
                        from: face.support,
                        a,
                        b,
                    }),
                };
                result.exits.entry(id).or_default().push(exit);
            }
        }
        result.patches = bounds.keys().map(|(support, _)| *support).collect();
        result.index = Index::build(bounds.into_values());
        Ok(result)
    }
}

impl Band {
    /// At a fixed centre height, intersect an axis recovery ray with this
    /// same band. A parallel tangent is not an interval of penetration.
    pub fn occupied_until(&self, y: f32) -> Option<f64> {
        let mut time = self.time;
        for (sign, planes) in [
            (1., &self.top[..self.count]),
            (-1., &self.bottom[..self.bottom_count]),
        ] {
            for line in planes {
                let margin = sign * (line.y - f64::from(y));
                if (line.dy == 0. && line.y as f32 == y)
                    || !time.clip(margin, sign * line.dy, DVec2::ZERO)
                {
                    return None;
                }
            }
        }
        Some(time.hi)
    }

    /// Clip a linear piece of centre motion to the expanded face. Time on
    /// return is local to [a,b]. Resting or sliding on the boundary is free.
    pub fn hit(&self, a: f64, b: f64, start_y: f64, end_y: f64) -> Option<Contact> {
        if self.time.hi <= a || self.time.lo >= b {
            return None;
        }
        let dt = b - a;
        let mut enter = (self.time.lo - a) / dt;
        let mut exit = (self.time.hi - a) / dt;
        let side = self.time.inward_hit;
        let mut normal = Vec3::new(side.x as f32, 0., side.y as f32);
        for (sign, planes) in [
            (1., &self.top[..self.count]),
            (-1., &self.bottom[..self.bottom_count]),
        ] {
            for plane in planes {
                let mut m0 = sign * (plane.at(a) - start_y);
                let mut m1 = sign * (plane.at(b) - end_y);
                // Only cancel arithmetic noise on the f64 affine pieces. Air
                // starts at a stored f32 centre, possibly rounded onto a face.
                if m0.abs() < 1e-10 || (a == 0. && plane.at(a) as f32 == start_y as f32) {
                    m0 = 0.;
                }
                if m1.abs() < 1e-10 || (b == 1. && plane.at(b) as f32 == end_y as f32) {
                    m1 = 0.;
                }
                if m0 <= 0. && m1 <= 0. && !(m0 < 0. && m1 == 0.) {
                    return None;
                }
                if m0 <= 0. && m1 > m0 {
                    let t = -m0 / (m1 - m0);
                    if t >= enter {
                        enter = t;
                        let g = plane.gradient;
                        normal =
                            (Vec3::new(-g.x as f32, 1., -g.y as f32) * sign as f32).normalize();
                    }
                } else if m0 > 0. && m1 <= 0. {
                    exit = exit.min(m0 / (m0 - m1));
                }
                if enter > exit {
                    return None;
                }
            }
        }
        if !(0. ..=1.).contains(&enter)
            || normal == Vec3::ZERO
            || exit <= 0.
            || (enter == exit && enter < 1.)
        {
            return None;
        }
        Some(Contact {
            time: enter as f32,
            normal,
            source: self.source,
        })
    }
}
