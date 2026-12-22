//! Divide the open ground of a city into local patches on one support.
//!
//! Seams run between corners of houses, and between a few raster points in
//! the open. No seam ends partway along a wall, so each visible wall belongs
//! to one patch. The houses are left out of the ground, whatever their height.
//! Leave a house out of the list if one can walk below it.
//!
//! The same records in another order give the same patches, corners and
//! numbers. Numbers are local to one division. Never persist them.
//!
//! Kerbs and ramps are taken out of the ground in the same way as houses. The
//! low side of the plan can be another owner's row of edges, such as a wharf.
use super::build::Bounds;
use super::cdt::{Fault, Net};
use super::fill::NEAR;
use super::geometry::*;
use super::{
    Boundary, EdgeKind, EdgeRef, ErrorKind, Link, Pad, Patch, Profile, StreetInput, SupportId,
    SurfaceError, Xz,
};
use std::collections::{BTreeMap, BTreeSet};

/// Boundary numbers: outer limits, seams and walls count from these. The
/// numbers from LIMIT_ID and below FREE_ID are taken.
pub const LIMIT_ID: u32 = 0x1000_0000;
pub const SEAM_ID: u32 = 0x2000_0000;
pub const WALL_ID: u32 = 0x3000_0000;
pub const FREE_ID: u32 = 0x4000_0000;

/// Target size of a patch. World aligned, like the raster of the open ground.
const PATCH_M: f64 = 64.0;
const OPEN_M: f64 = 32.0;
/// Distance from the open raster to houses and limits.
const CLEAR_M: f64 = 6.0;
/// A smaller patch joins the neighbour with the longest common seam.
const SMALL_M2: f64 = PATCH_M * PATCH_M / 8.0;

#[derive(Clone, Copy, Debug)]
pub struct House<'a> {
    pub id: u32,
    /// Closed implicitly, in either direction.
    pub xz: &'a [Xz],
}

/// A piece taken out of the ground: a kerb, or a ramp with its own support.
#[derive(Clone, Copy, Debug)]
pub struct Cut<'a> {
    pub id: u32,
    /// Closed implicitly, in either direction. Cuts may touch or overlap.
    pub xz: &'a [Xz],
    /// What the ground meets along each side, from xz[i] to the next corner.
    pub kinds: &'a [EdgeKind],
}

/// One straight edge of the row that replaces the low X side of the rectangle,
/// or a part of it. The row runs towards high Z. It begins and ends on that
/// side, and may turn inland in between. The caller keeps the boundary itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shore {
    /// The caller's boundary, in the direction of xz.
    pub edge: EdgeRef,
    pub xz: [Xz; 2],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CityInput<'a> {
    pub houses: &'a [House<'a>],
    pub cuts: &'a [Cut<'a>],
    pub shore: &'a [Shore],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub id: u32,
    pub kind: EdgeKind,
    pub xz: Vec<Xz>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub id: u32,
    pub outer: Vec<EdgeRef>,
    pub holes: Vec<Vec<EdgeRef>>,
    pub area_m2: f64,
}

/// The ground along side `wall` of a house, from xz[wall] to the next corner.
/// Its boundary runs in that direction. Overlapping houses hide a part of a
/// wall, so a side can have several boundaries, in order, or none.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HouseWall {
    pub house: u32,
    pub wall: u32,
    pub boundary: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CityGround {
    support: SupportId,
    areas: Vec<Area>,
    lines: Vec<Line>,
    walls: Vec<HouseWall>,
    cuts: Vec<HouseWall>,
}

impl CityGround {
    pub fn support(&self) -> SupportId {
        self.support
    }

    pub fn areas(&self) -> &[Area] {
        &self.areas
    }

    /// Sorted by number.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    pub fn line(&self, id: u32) -> Option<&Line> {
        let i = self.lines.binary_search_by_key(&id, |line| line.id).ok()?;
        Some(&self.lines[i])
    }

    /// Put the stations of a foundation on a wall. They run from its first
    /// corner to its last, in order, and at most 0.04 mm off the line.
    pub fn refine_wall(
        &mut self,
        id: u32,
        stations: &[Xz],
    ) -> std::result::Result<(), SurfaceError> {
        let mut err = SurfaceError::new(ErrorKind::InvalidBoundary).on(id);
        err.support = Some(self.support);
        let line = match self.lines.binary_search_by_key(&id, |line| line.id) {
            Ok(i) if self.lines[i].kind == EdgeKind::Wall => &mut self.lines[i],
            _ => return Err(err),
        };
        let (a, b) = (line.xz[0], line.xz[line.xz.len() - 1]);
        if stations.len() < 2 || stations[0] != a || stations[stations.len() - 1] != b {
            return Err(err.at(a));
        }
        for w in stations.windows(2) {
            let forward = fraction(w[0], a, b) < fraction(w[1], a, b);
            if !finite(w[1]) || !forward || project(w[1], a, b).1 > NEAR {
                return Err(err.at(w[1]));
            }
        }
        line.xz = stations.to_vec();
        Ok(())
    }

    /// Sorted by house, wall and position along the wall.
    pub fn walls(&self) -> &[HouseWall] {
        &self.walls
    }

    /// The same for the cuts, with the number of the cut as `house`.
    pub fn cuts(&self) -> &[HouseWall] {
        &self.cuts
    }

    /// The builder's input, with ordinary ground on every patch. Build it with
    /// `StreetSurface::build_even`: the sweep needs coarser patches and leaves
    /// unequal stations on some seams.
    pub fn with_input<T>(
        &self,
        spacing_m: f64,
        pads: &[Pad<'_>],
        links: &[Link],
        consume: impl FnOnce(&StreetInput<'_>) -> T,
    ) -> T {
        let parts = StreetInput {
            pads,
            links,
            ..Default::default()
        };
        self.with_parts(spacing_m, Profile::Ground, &parts, consume)
    }

    /// The same with another profile, for ground with a margin, and together
    /// with the patches and edges of others: the ramps, or a wharf.
    pub fn with_parts<T>(
        &self,
        spacing_m: f64,
        profile: Profile<'_>,
        parts: &StreetInput<'_>,
        consume: impl FnOnce(&StreetInput<'_>) -> T,
    ) -> T {
        let holes: Vec<Vec<&[EdgeRef]>> = self
            .areas
            .iter()
            .map(|area| area.holes.iter().map(Vec::as_slice).collect())
            .collect();
        let mut patches: Vec<_> = self
            .areas
            .iter()
            .zip(&holes)
            .map(|(area, holes)| Patch {
                id: area.id,
                support: self.support,
                outer: &area.outer,
                holes,
                profile,
                spacing_m,
            })
            .collect();
        patches.extend_from_slice(parts.patches);
        let mut edges: Vec<_> = self
            .lines
            .iter()
            .map(|line| Boundary {
                id: line.id,
                xz: &line.xz,
                kind: line.kind,
            })
            .collect();
        edges.extend_from_slice(parts.edges);
        consume(&StreetInput {
            patches: &patches,
            edges: &edges,
            ..*parts
        })
    }
}

/// What lies on the other side of an edge of a patch.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Side {
    Limit,
    Wall(usize, usize),
    Seam(u32),
    Shore(usize),
}

/// Everything that bounds the ground, in delivered coordinates.
struct Outlines<'a> {
    /// Each corner of the outer limit in positive order, and its next edge.
    border: Vec<(Xz, Side)>,
    /// The houses by number, and then the cuts by number.
    rings: Vec<Vec<Xz>>,
    /// Of the sides of each ring. The sides of a house have none.
    kinds: Vec<&'a [EdgeKind]>,
    shore: Vec<Shore>,
}

impl Outlines<'_> {
    fn kind(&self, ring: usize, side: usize) -> EdgeKind {
        *self.kinds[ring].get(side).unwrap_or(&EdgeKind::Wall)
    }
}

/// The rectangle in positive order, with the shore in place of its low X side.
fn border(lo: Xz, hi: Xz, shore: &[Shore]) -> Vec<(Xz, Side)> {
    // Each run leaves its last corner to the next one.
    let limit = |run: Vec<Xz>| {
        let n = run.len() - 1;
        run.into_iter().take(n).map(|p| (p, Side::Limit))
    };
    let [xs, zs] = [0, 1].map(|k| pieces(lo[k], hi[k]));
    let down = |from: f64, to: f64| -> Vec<Xz> {
        let steps = if from == to {
            vec![to]
        } else {
            pieces(to, from)
        };
        steps.into_iter().rev().map(|z| [lo[0], z]).collect()
    };
    let mut list = Vec::new();
    list.extend(limit(xs.iter().map(|&x| [x, lo[1]]).collect()));
    list.extend(limit(zs.iter().map(|&z| [hi[0], z]).collect()));
    list.extend(limit(xs.iter().rev().map(|&x| [x, hi[1]]).collect()));
    if let (Some(first), Some(last)) = (shore.first(), shore.last()) {
        list.extend(limit(down(hi[1], last.xz[1][1])));
        let edges = shore.iter().enumerate().rev();
        list.extend(edges.map(|(i, edge)| (edge.xz[1], Side::Shore(i))));
        list.extend(limit(down(first.xz[0][1], lo[1])));
    } else {
        list.extend(limit(down(hi[1], lo[1])));
    }
    list
}

/// Rings by the raster cells within reach of their bounds.
struct Near(BTreeMap<[i32; 2], Vec<usize>>);

impl Near {
    const CELL: f64 = 16.0;

    fn cell(p: Xz) -> [i32; 2] {
        p.map(|v| (v / Self::CELL).floor() as i32)
    }

    fn cells(ring: &[Xz], reach: f64) -> impl Iterator<Item = [i32; 2]> {
        let Bounds { min, max } = Bounds::of(ring);
        let [x0, z0] = Self::cell(min.map(|v| v - reach));
        let [x1, z1] = Self::cell(max.map(|v| v + reach));
        (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| [x, z]))
    }

    fn new(rings: &[Vec<Xz>], reach: f64) -> Self {
        let mut cells: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (i, ring) in rings.iter().enumerate() {
            for cell in Self::cells(ring, reach) {
                cells.entry(cell).or_default().push(i);
            }
        }
        Self(cells)
    }

    /// Rings whose bounds may meet those of this one.
    fn around(&self, ring: &[Xz]) -> BTreeSet<usize> {
        Self::cells(ring, 0.0)
            .filter_map(|cell| self.0.get(&cell))
            .flatten()
            .copied()
            .collect()
    }

    fn at(&self, p: Xz) -> &[usize] {
        self.0
            .get(&Self::cell(p))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

struct Group {
    cell: [i32; 2],
    order: usize,
    faces: Vec<u32>,
    area: f64,
}

const FREE: usize = usize::MAX;
const SHUT: usize = usize::MAX - 1;

/// The coarse net between the corners of the plan, and the patch of each face.
struct Coarse {
    net: Net,
    /// By edge, in both directions.
    fixed: BTreeMap<[u32; 2], Side>,
    /// Group of a face, FREE if it has none yet or SHUT if it is not ground.
    label: Vec<usize>,
    centre: Vec<Xz>,
    groups: Vec<Option<Group>>,
}

fn wrong(fault: Fault) -> SurfaceError {
    let (Fault::Crossing(p) | Fault::Lost(p)) = fault;
    SurfaceError::new(ErrorKind::PrecisionLoss).at(p)
}

fn before(a: Xz, b: Xz) -> std::cmp::Ordering {
    a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
}

/// Equal pieces no longer than the open raster.
fn pieces(lo: f64, hi: f64) -> Vec<f64> {
    let n = ((hi - lo) / OPEN_M).ceil().max(1.0);
    (0..=n as usize)
        .map(|i| f64::from(rounded(mix(lo, hi, i as f64 / n))))
        .collect()
}

impl Coarse {
    fn new(lo: Xz, hi: Xz, plan: &Outlines<'_>) -> Result<Self> {
        let rings = &plan.rings;
        let limit: Vec<Xz> = plan.border.iter().map(|&(p, _)| p).collect();
        let near = Near::new(rings, CLEAR_M);
        // Only overlapping houses cross. A corner on a wall needs no point.
        let mut cuts: BTreeMap<(usize, usize), Vec<Xz>> = BTreeMap::new();
        for (h, ring) in rings.iter().enumerate() {
            for g in near.around(ring).into_iter().filter(|&g| g > h) {
                for (w, (a, b)) in sides(ring).enumerate() {
                    for (u, (c, d)) in sides(&rings[g]).enumerate() {
                        if proper_cross(a, b, c, d) {
                            let (s, t) = (orient(c, d, a), orient(c, d, b));
                            let q = Key::of(lerp(a, b, s / (s - t))).xz();
                            cuts.entry((h, w)).or_default().push(q);
                            cuts.entry((g, u)).or_default().push(q);
                        }
                    }
                }
            }
        }

        let mut points: BTreeSet<Key> = limit.iter().map(|&p| Key::of(p)).collect();
        points.extend(rings.iter().flatten().map(|&p| Key::of(p)));
        points.extend(cuts.values().flatten().map(|&p| Key::of(p)));
        let [i0, j0] = lo.map(|v| (v / OPEN_M).floor() as i32);
        let [i1, j1] = hi.map(|v| (v / OPEN_M).ceil() as i32);
        for i in i0..=i1 {
            for j in j0..=j1 {
                let shift = if j.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                let p = [(f64::from(i) + shift) * OPEN_M, f64::from(j) * OPEN_M];
                let open = contains(p, &limit)
                    && sides(&limit).all(|(a, b)| project(p, a, b).1 > CLEAR_M)
                    && !near.at(p).iter().any(|&r| {
                        contains(p, &rings[r])
                            || sides(&rings[r]).any(|(a, b)| project(p, a, b).1 < CLEAR_M)
                    });
                if open {
                    points.insert(Key::of(p));
                }
            }
        }
        let mut order: Vec<_> = points.iter().map(|p| p.xz()).collect();
        let band = |p: Xz| (p[1] / OPEN_M).floor();
        order.sort_by(|&p, &q| {
            let along = p[0].total_cmp(&q[0]);
            band(p)
                .total_cmp(&band(q))
                .then(if band(p).rem_euclid(2.0) == 0.0 {
                    along
                } else {
                    along.reverse()
                })
                .then(p[1].total_cmp(&q[1]))
        });
        let mut net = Net::new(lo, hi);
        let mut ids = BTreeMap::new();
        for p in order {
            ids.insert(Key::of(p), net.insert(p).map_err(wrong)?);
        }

        let mut fixed = BTreeMap::new();
        let mut fix = |a: Xz, b: Xz, side: Side| -> Result<()> {
            let (u, v) = (ids[&Key::of(a)], ids[&Key::of(b)]);
            let path = net.constrain(u, v).map_err(wrong)?;
            if let Side::Shore(i) = side
                && path.len() != 2
            {
                // Its owner has no corner there.
                let err = SurfaceError::new(ErrorKind::UnsharedEdge).at(a);
                return Err(err.on(plan.shore[i].edge.id));
            }
            for w in path.windows(2) {
                fixed.insert([w[0], w[1]], side);
                fixed.insert([w[1], w[0]], side);
            }
            Ok(())
        };
        for ((a, b), &(_, side)) in sides(&limit).zip(&plan.border) {
            fix(a, b, side)?;
        }
        for (h, ring) in rings.iter().enumerate() {
            for (w, (a, b)) in sides(ring).enumerate() {
                let mut stops = cuts.remove(&(h, w)).unwrap_or_default();
                stops.sort_by(|&p, &q| fraction(p, a, b).total_cmp(&fraction(q, a, b)));
                let mut from = a;
                for q in stops.into_iter().chain([b]) {
                    if q != from {
                        fix(from, q, Side::Wall(h, w))?;
                    }
                    from = q;
                }
            }
        }

        let centre: Vec<Xz> = net
            .faces
            .iter()
            .map(|face| {
                let [a, b, c] = face.map(|i| net.plan[i as usize]);
                [0, 1].map(|k| (a[k] + b[k] + c[k]) / 3.0)
            })
            .collect();
        let label = centre
            .iter()
            .map(|&p| {
                let ground =
                    contains(p, &limit) && !near.at(p).iter().any(|&r| contains(p, &rings[r]));
                if ground { FREE } else { SHUT }
            })
            .collect();
        Ok(Self {
            net,
            fixed,
            label,
            centre,
            groups: Vec::new(),
        })
    }

    fn corners(&self, t: u32) -> [u32; 3] {
        self.net.faces[t as usize]
    }

    /// The face across each edge, unless the edge is fixed.
    fn neighbours(&self, t: u32) -> [Option<u32>; 3] {
        let t = t as usize;
        [0, 1, 2].map(|k| (!self.net.fixed[t][k]).then_some(self.net.mates[t][k]))
    }

    fn place(&self, a: &u32, b: &u32) -> std::cmp::Ordering {
        before(self.centre[*a as usize], self.centre[*b as usize]).then(a.cmp(b))
    }

    /// Grow patches from the middle of each cell. The faces of a patch around
    /// any corner stay in one unbroken fan. Its rings then never touch.
    fn grow(&mut self) {
        let mut cells: BTreeMap<[i32; 2], BTreeSet<u32>> = BTreeMap::new();
        for (t, p) in self.centre.iter().enumerate() {
            if self.label[t] == FREE {
                let cell = p.map(|v| (v / PATCH_M).floor() as i32);
                cells.entry(cell).or_default().insert(t as u32);
            }
        }
        for (cell, mut left) in cells {
            let middle = cell.map(|i| (f64::from(i) + 0.5) * PATCH_M);
            let gap = |t: &u32| {
                let v = sub(self.centre[*t as usize], middle);
                dot(v, v)
            };
            let mut seeds: Vec<_> = left.iter().copied().collect();
            seeds.sort_by(|a, b| gap(a).total_cmp(&gap(b)).then(self.place(a, b)));
            let mut order = 0;
            for seed in seeds {
                if !left.remove(&seed) {
                    continue;
                }
                let group = self.groups.len();
                let mut faces = vec![seed];
                self.label[seed as usize] = group;
                let mut touched = BTreeSet::from(self.corners(seed));
                loop {
                    let mut front: Vec<_> = faces
                        .iter()
                        .flat_map(|&t| self.neighbours(t))
                        .flatten()
                        .filter(|t| left.contains(t))
                        .collect();
                    front.sort_by(|a, b| self.place(a, b));
                    front.dedup();
                    let before = faces.len();
                    for t in front {
                        let shared = self
                            .neighbours(t)
                            .map(|m| m.is_some_and(|m| self.label.get(m as usize) == Some(&group)));
                        let v = self.corners(t);
                        if (0..3)
                            .all(|i| !touched.contains(&v[i]) || shared[i] || shared[(i + 2) % 3])
                        {
                            self.label[t as usize] = group;
                            left.remove(&t);
                            touched.extend(v);
                            faces.push(t);
                        }
                    }
                    if faces.len() == before {
                        break;
                    }
                }
                let area = faces.iter().map(|&t| self.area(t)).sum();
                self.groups.push(Some(Group {
                    cell,
                    order,
                    faces,
                    area,
                }));
                order += 1;
            }
        }
    }

    fn area(&self, t: u32) -> f64 {
        let [a, b, c] = self.corners(t).map(|i| self.net.plan[i as usize]);
        orient(a, b, c) * 0.5
    }

    /// Join small patches where the fans still hold. The rest remain.
    fn join(&mut self) {
        let mut waiting: BTreeSet<usize> = (0..self.groups.len()).collect();
        loop {
            let small = waiting
                .iter()
                .filter_map(|&g| Some((self.groups[g].as_ref()?.area, g)))
                .filter(|&(area, _)| area < SMALL_M2)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((_, g)) = small else {
                return;
            };
            match self.partner(g) {
                Some(other) => {
                    let part = self.groups[g].take().expect("a waiting patch");
                    for &t in &part.faces {
                        self.label[t as usize] = other;
                    }
                    let whole = self.groups[other].as_mut().expect("a labelled patch");
                    whole.faces.extend(part.faces);
                    whole.area += part.area;
                }
                None => {
                    waiting.remove(&g);
                }
            }
        }
    }

    fn partner(&self, g: usize) -> Option<usize> {
        let own = &self.groups[g].as_ref()?.faces;
        let corners: BTreeSet<u32> = own.iter().flat_map(|&t| self.corners(t)).collect();
        let mut seams: BTreeMap<usize, (f64, BTreeSet<u32>)> = BTreeMap::new();
        for &t in own {
            let v = self.corners(t);
            for (k, m) in self.neighbours(t).into_iter().enumerate() {
                let other = m.and_then(|m| self.label.get(m as usize)).copied();
                let Some(other) = other.filter(|&o| o != g && o < SHUT) else {
                    continue;
                };
                let (a, b) = (v[k], v[(k + 1) % 3]);
                let [p, q] = [a, b].map(|i| self.net.plan[i as usize]);
                let seam = seams.entry(other).or_default();
                seam.0 += length(sub(q, p));
                seam.1.extend([a, b]);
            }
        }
        let mut order: Vec<_> = seams.into_iter().collect();
        order.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then(a.0.cmp(&b.0)));
        order
            .into_iter()
            .find(|(other, (_, seam))| {
                self.groups[*other].as_ref().is_some_and(|group| {
                    group
                        .faces
                        .iter()
                        .flat_map(|&t| self.corners(t))
                        .all(|v| !corners.contains(&v) || seam.contains(&v))
                })
            })
            .map(|(other, _)| other)
    }
}

/// Boundaries in the order in which the patches first meet them.
#[derive(Default)]
struct Lines {
    lines: Vec<Line>,
    seams: BTreeMap<Vec<u32>, u32>,
    walls: Vec<(usize, usize, f64, u32)>,
    limits: u32,
}

impl Lines {
    /// Name a chain of corners seen from one patch.
    fn name(&mut self, side: Side, mut chain: Vec<u32>, net: &Net, plan: &Outlines<'_>) -> EdgeRef {
        let at = |i: usize, chain: &[u32]| net.plan[chain[i] as usize];
        let last = chain.len() - 1;
        let (first, end) = (at(0, &chain), at(last, &chain));
        if let Side::Shore(i) = side {
            let Shore { edge, xz } = plan.shore[i];
            return EdgeRef {
                id: edge.id,
                reverse: edge.reverse != (first == xz[1]),
            };
        }
        let rings = &plan.rings;
        let reverse = match side {
            Side::Wall(h, w) => {
                let ring = &rings[h];
                let along = sub(ring[(w + 1) % ring.len()], ring[w]);
                dot(sub(end, first), along) < 0.0
            }
            // A closed line starts at its first corner in either direction.
            _ if chain[0] == chain[last] => before(at(1, &chain), at(last - 1, &chain)).is_gt(),
            _ => before(first, end).is_gt(),
        };
        if reverse {
            chain.reverse();
        }
        let xz: Vec<_> = chain.iter().map(|&i| net.plan[i as usize]).collect();
        let (kind, id) = match side {
            Side::Seam(_) => {
                if let Some(&id) = self.seams.get(&chain) {
                    return EdgeRef { id, reverse };
                }
                let id = SEAM_ID + self.seams.len() as u32;
                self.seams.insert(chain, id);
                (EdgeKind::Seam, id)
            }
            Side::Wall(h, w) => {
                let id = WALL_ID + self.walls.len() as u32;
                let ring = &rings[h];
                let t = fraction(xz[0], ring[w], ring[(w + 1) % ring.len()]);
                self.walls.push((h, w, t, id));
                (plan.kind(h, w), id)
            }
            Side::Limit | Side::Shore(_) => {
                self.limits += 1;
                (EdgeKind::Limit, LIMIT_ID + self.limits - 1)
            }
        };
        self.lines.push(Line { id, kind, xz });
        EdgeRef { id, reverse }
    }
}

/// Divide the rectangle between two corners, without the houses in it.
///
/// A house must lie inside the rectangle and have a simple outline. Houses
/// may touch or overlap. Two outlines closer than one f32 step can cross
/// after rounding. That gives PrecisionLoss at the place.
pub fn divide(
    support: SupportId,
    bounds: [Xz; 2],
    houses: &[House<'_>],
) -> std::result::Result<CityGround, SurfaceError> {
    let input = CityInput {
        houses,
        ..Default::default()
    };
    divide_city(support, bounds, &input)
}

/// The same with kerbs, ramps and a shore.
///
/// A shore edge keeps its two corners, and one patch has the whole of it. No
/// seam can end partway along, and no house or cut may touch it there.
pub fn divide_city(
    support: SupportId,
    [lo, hi]: [Xz; 2],
    input: &CityInput<'_>,
) -> std::result::Result<CityGround, SurfaceError> {
    let [lo, hi] = [lo, hi].map(|p| Key::of(p).xz());
    let mut bad = SurfaceError::new(ErrorKind::InvalidRing);
    bad.support = Some(support);
    if !finite(lo) || !finite(hi) || lo[0] >= hi[0] || lo[1] >= hi[1] {
        return Err(bad.at(lo));
    }
    let mut shore = input.shore.to_vec();
    let mut numbers = BTreeSet::new();
    for i in 0..shore.len() {
        let err = SurfaceError {
            kind: ErrorKind::InvalidBoundary,
            xz: Some(shore[i].xz[0]),
            ..bad
        }
        .on(shore[i].edge.id);
        if (LIMIT_ID..FREE_ID).contains(&shore[i].edge.id) || !numbers.insert(shore[i].edge.id) {
            return Err(SurfaceError {
                kind: ErrorKind::DuplicateId,
                ..err
            });
        }
        shore[i].xz = shore[i].xz.map(|p| Key::of(p).xz());
        let [a, b] = shore[i].xz;
        let within = |p: Xz| (0..2).all(|k| lo[k] <= p[k] && p[k] <= hi[k]);
        let joined = if i == 0 {
            a[0] == lo[0]
        } else {
            a == shore[i - 1].xz[1]
        };
        let ended = i + 1 < shore.len() || b[0] == lo[0];
        if !within(a) || !within(b) || !joined || !ended {
            return Err(err);
        }
    }
    let border = border(lo, hi, &shore);
    let limit: Vec<Xz> = border.iter().map(|&(p, _)| p).collect();
    let turn: f64 = sides(&limit).map(|(a, b)| orient(limit[0], a, b)).sum();
    if turn <= 0.0 || !simple(&limit) {
        return Err(bad.at(shore.first().map_or(lo, |edge| edge.xz[0])));
    }

    let mut houses = input.houses.to_vec();
    houses.sort_by_key(|house| house.id);
    let mut cuts = input.cuts.to_vec();
    cuts.sort_by_key(|cut| cut.id);
    let all: Vec<(u32, &[Xz], &[EdgeKind])> = houses
        .iter()
        .map(|house| (house.id, house.xz, &[] as &[EdgeKind]))
        .chain(cuts.iter().map(|cut| (cut.id, cut.xz, cut.kinds)))
        .collect();
    let mut rings: Vec<Vec<Xz>> = Vec::with_capacity(all.len());
    for (i, &(id, xz, kinds)) in all.iter().enumerate() {
        let err = SurfaceError {
            kind: if i > 0 && i != houses.len() && all[i - 1].0 == id {
                ErrorKind::DuplicateId
            } else {
                ErrorKind::InvalidHole
            },
            xz: xz.first().copied(),
            ..bad
        };
        let ring: Vec<_> = xz.iter().map(|&p| Key::of(p).xz()).collect();
        let within = |&p: &Xz| {
            (0..2).all(|k| lo[k] < p[k] && p[k] < hi[k])
                && (shore.is_empty() || contains(p, &limit))
        };
        // Only the builder can make these two kinds.
        let named = |kind: &EdgeKind| !matches!(kind, EdgeKind::Interior | EdgeKind::Seam);
        let sound = i < houses.len() || kinds.len() == ring.len() && kinds.iter().all(named);
        let twice = err.kind == ErrorKind::DuplicateId;
        if twice || !sound || !ring.iter().all(within) || !simple(&ring) {
            return Err(err);
        }
        rings.push(ring);
    }
    let plan = Outlines {
        border,
        rings,
        kinds: all.iter().map(|part| part.2).collect(),
        shore,
    };

    let mut coarse = Coarse::new(lo, hi, &plan)?;
    coarse.grow();
    coarse.join();
    let Coarse {
        net,
        fixed,
        label,
        groups,
        ..
    } = coarse;
    let mut order: Vec<_> = (0..groups.len()).filter(|&g| groups[g].is_some()).collect();
    order.sort_by_key(|&g| groups[g].as_ref().map(|group| (group.cell, group.order)));
    let names: BTreeMap<usize, u32> = order.iter().copied().zip(1..).collect();

    let mut lines = Lines::default();
    let mut areas = Vec::with_capacity(order.len());
    for (g, group) in order.iter().filter_map(|&g| Some((g, groups[g].as_ref()?))) {
        let mut next = BTreeMap::new();
        for &t in &group.faces {
            for k in 0..3 {
                let [a, b] = [k, (k + 1) % 3].map(|i| net.faces[t as usize][i]);
                let side = match fixed.get(&[a, b]) {
                    Some(&side) => side,
                    None => {
                        let other = label[net.mates[t as usize][k] as usize];
                        if other == g {
                            continue;
                        }
                        let Some(&name) = names.get(&other) else {
                            return Err(bad.at(net.plan[a as usize]));
                        };
                        Side::Seam(name)
                    }
                };
                if next.insert(a, (b, side)).is_some() {
                    return Err(bad.at(net.plan[a as usize]));
                }
            }
        }
        let mut rings_of = Vec::new();
        while let Some(start) = next
            .keys()
            .copied()
            .min_by(|&a, &b| before(net.plan[a as usize], net.plan[b as usize]))
        {
            let mut ring = Vec::new();
            let mut a = start;
            while let Some((b, side)) = next.remove(&a) {
                ring.push((a, side));
                a = b;
            }
            if a != start {
                return Err(bad.at(net.plan[a as usize]));
            }
            let n = ring.len();
            let turn = (0..n).find(|&i| ring[i].1 != ring[(i + n - 1) % n].1);
            ring.rotate_left(turn.unwrap_or(0));
            let mut refs = Vec::new();
            let mut i = 0;
            while i < n {
                let side = ring[i].1;
                let mut chain = vec![ring[i].0];
                while i < n && ring[i].1 == side {
                    i += 1;
                    chain.push(ring[i % n].0);
                }
                refs.push(lines.name(side, chain, &net, &plan));
            }
            let points: Vec<_> = ring.iter().map(|&(v, _)| net.plan[v as usize]).collect();
            let area: f64 = sides(&points).map(|(a, b)| orient(points[0], a, b)).sum();
            rings_of.push((area > 0.0, refs));
        }
        let (mut outer, holes): (Vec<_>, Vec<_>) = rings_of.into_iter().partition(|r| r.0);
        let Some((_, outline)) = outer.pop().filter(|_| outer.is_empty()) else {
            return Err(bad);
        };
        areas.push(Area {
            id: names[&g],
            outer: outline,
            holes: holes.into_iter().map(|(_, refs)| refs).collect(),
            area_m2: group.area,
        });
    }
    let Lines {
        mut lines,
        mut walls,
        ..
    } = lines;
    lines.sort_by_key(|line| line.id);
    walls.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)));
    let split = walls.partition_point(|wall| wall.0 < houses.len());
    let mut walls: Vec<_> = walls
        .into_iter()
        .map(|(ring, wall, _, boundary)| HouseWall {
            house: all[ring].0,
            wall: wall as u32,
            boundary,
        })
        .collect();
    let cuts = walls.split_off(split);
    Ok(CityGround {
        support,
        areas,
        lines,
        walls,
        cuts,
    })
}
