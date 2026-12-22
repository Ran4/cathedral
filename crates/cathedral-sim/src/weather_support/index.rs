use std::collections::BTreeSet;

use super::geometry::Facet;
use super::{
    Bounds, BuildStats, CoverFault, CoverInput, FaceId, Fault, Frame, Mesh, Receiver, Triangle,
    UpdateStats, Xz,
};

const CELL_M: f64 = 2.0;
// An array this large alone would exceed the existing weather map budget.
// Check before attempting to allocate on a corrupt extent or envelope.
const MAX_WORDS: usize = 8 * 1024 * 1024 / size_of::<u32>();

#[derive(Clone, Copy, Debug)]
struct Grid {
    bounds: Bounds,
    size: [usize; 2],
}

impl Grid {
    fn new<S>(input: &CoverInput<'_, S>) -> Result<Self, CoverFault<S>> {
        let bounds = input.bounds;
        if !bounds.valid() || (0..2).any(|i| bounds.lo[i] == bounds.hi[i]) {
            return Err(CoverFault::new(input.revision, Fault::BadBounds).at(bounds.lo));
        }
        let size =
            std::array::from_fn(|i| ((bounds.hi[i] - bounds.lo[i]) / CELL_M).ceil() as usize);
        if size.contains(&0) || size[0].saturating_mul(size[1]) >= MAX_WORDS {
            return Err(CoverFault::new(input.revision, Fault::Capacity).at(bounds.lo));
        }
        Ok(Self { bounds, size })
    }

    fn cell(self, p: Xz) -> [usize; 2] {
        std::array::from_fn(|i| {
            (((p[i] - self.bounds.lo[i]) / CELL_M).floor() as usize).min(self.size[i] - 1)
        })
    }

    fn cells(self, area: Bounds) -> impl Iterator<Item = ([usize; 2], usize)> {
        let [x0, z0] = self.cell(area.lo);
        let [x1, z1] = self.cell(area.hi);
        (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| ([x, z], z * self.size[0] + x)))
    }
}

#[derive(Clone, Copy, Debug)]
enum Kind<S> {
    Street(S),
    Fixed(usize),
    Leaf(usize),
}

#[derive(Clone, Copy, Debug)]
struct Group<S> {
    source: u32,
    bounds: Bounds,
    kind: Kind<S>,
}

#[derive(Debug)]
struct Leaf<S> {
    source: u32,
    envelope: Bounds,
    vertices: Vec<[f32; 3]>,
    triangles: Vec<Triangle<S>>,
}

impl<S: Copy> Leaf<S> {
    fn mesh(&self) -> Mesh<'_, S> {
        Mesh {
            source: self.source,
            vertices: &self.vertices,
            triangles: &self.triangles,
        }
    }

    fn set(&mut self, mesh: Mesh<'_, S>) {
        self.vertices.clear();
        self.vertices.extend_from_slice(mesh.vertices);
        self.triangles.clear();
        self.triangles.extend_from_slice(mesh.triangles);
    }
}

/// Compressed rows of local group references. Each street level delegates
/// the narrow search to its existing spatial index. A leaf retains its slot
/// for all poses in the declared envelope.
#[derive(Debug)]
pub struct CoverIndex<S> {
    grid: Grid,
    revision: u64,
    generation: u64,
    fixed_count: usize,
    groups: Vec<Group<S>>,
    leaves: Vec<Leaf<S>>,
    starts: Vec<u32>,
    references: Vec<u32>,
    stats: BuildStats,
}

fn mesh_bounds<S: Copy + Eq>(
    input: &CoverInput<'_, S>,
    mesh: Mesh<'_, S>,
    envelope: Option<Bounds>,
) -> Result<Bounds, CoverFault<S>> {
    let bad = |kind| CoverFault::new(input.revision, kind).source(mesh.source);
    let count = u32::try_from(mesh.triangles.len()).map_err(|_| bad(Fault::Capacity))?;
    let mut bounds = envelope;
    for i in 0..count {
        let face = mesh_face(input.revision, mesh, i)?;
        face.validate(input.revision)?;
        if let Receiver::Support(s) = face.tri.receiver
            && !input.supports.contains(&s)
        {
            return Err(bad(Fault::UnknownSupport)
                .on(s)
                .face(face.id)
                .at(face.bounds().lo));
        }
        let b = face.bounds();
        if let Some(limit) = envelope {
            if let Some(p) = [b.lo, b.hi].into_iter().find(|&p| !limit.contains(p)) {
                return Err(bad(Fault::OutsideEnvelope).face(face.id).at(p));
            }
        } else {
            let outer = bounds.get_or_insert(b);
            outer.add(b.lo);
            outer.add(b.hi);
        }
    }
    bounds.ok_or_else(|| bad(Fault::InvalidTriangle))
}

fn mesh_face<S: Copy>(
    revision: u64,
    mesh: Mesh<'_, S>,
    triangle: u32,
) -> Result<Facet<S>, CoverFault<S>> {
    let id = FaceId {
        source: mesh.source,
        triangle,
    };
    Facet::load(
        revision,
        id,
        mesh.vertices,
        mesh.triangles.get(triangle as usize).copied(),
    )
}

/// Build once after finalising the street and architecture. All support ids
/// and source numbers are host-assigned. The index borrows nothing after
/// construction, so it can be stored alongside the immutable city.
pub fn prepare<S: Copy + Eq>(input: &CoverInput<'_, S>) -> Result<CoverIndex<S>, CoverFault<S>> {
    let grid = Grid::new(input)?;
    let revision = input.revision;
    let fault = |kind| CoverFault::new(revision, kind);
    let mut sources = BTreeSet::new();
    let mut register = |source| {
        if sources.insert(source) {
            Ok(())
        } else {
            Err(fault(Fault::DuplicateSource).source(source))
        }
    };
    for (i, &id) in input.supports.iter().enumerate() {
        if input.supports[..i].contains(&id) {
            return Err(fault(Fault::DuplicateSupport).on(id));
        }
    }

    let cells = grid.size[0] * grid.size[1];
    let mut stats = BuildStats {
        cells,
        ..Default::default()
    };
    let mut groups = Vec::new();
    if let Some((source, street)) = input.street {
        register(source)?;
        stats.street_triangles = street.triangle_count();
        let count = u32::try_from(stats.street_triangles)
            .map_err(|_| fault(Fault::Capacity).source(source))?;
        let mut extents = vec![None::<Bounds>; input.supports.len()];
        // The street commonly emits long runs of one level. Resolve its
        // generic id once per run instead of searching per triangle.
        let mut last = None;
        for triangle in 0..count {
            let id = FaceId { source, triangle };
            let face = Facet::load(revision, id, street.vertices(), street.triangle(triangle))?;
            face.validate(revision)?;
            let Receiver::Support(s) = face.tri.receiver else {
                return Err(fault(Fault::InvalidTriangle).face(id));
            };
            let slot = match last {
                Some((prev, i)) if prev == s => i,
                _ => input.supports.iter().position(|&x| x == s).ok_or_else(|| {
                    fault(Fault::UnknownSupport)
                        .on(s)
                        .face(id)
                        .at(face.bounds().lo)
                })?,
            };
            last = Some((s, slot));
            let b = face.bounds();
            let outer = extents[slot].get_or_insert(b);
            outer.add(b.lo);
            outer.add(b.hi);
        }
        for (&s, extent) in input.supports.iter().zip(extents) {
            if let Some(bounds) = extent {
                groups.push(Group {
                    source,
                    bounds,
                    kind: Kind::Street(s),
                });
            }
        }
    }
    for (i, &mesh) in input.fixed.iter().enumerate() {
        register(mesh.source)?;
        let bounds = mesh_bounds(input, mesh, None)?;
        stats.fixed_triangles += mesh.triangles.len();
        groups.push(Group {
            source: mesh.source,
            bounds,
            kind: Kind::Fixed(i),
        });
    }
    let mut leaves = Vec::with_capacity(input.openings.len());
    for (i, opening) in input.openings.iter().enumerate() {
        let mesh = opening.initial;
        let source = mesh.source;
        register(source)?;
        if !opening.envelope.valid() {
            return Err(fault(Fault::BadBounds)
                .source(source)
                .at(opening.envelope.lo));
        }
        let bounds = mesh_bounds(input, mesh, Some(opening.envelope))?;
        leaves.push(Leaf {
            source,
            envelope: bounds,
            vertices: mesh.vertices.to_vec(),
            triangles: mesh.triangles.to_vec(),
        });
        groups.push(Group {
            source,
            bounds,
            kind: Kind::Leaf(i),
        });
    }
    groups.retain(|group| grid.bounds.intersects(group.bounds));
    groups.sort_by_key(|g| g.source);
    stats.groups = groups.len();
    u32::try_from(groups.len()).map_err(|_| fault(Fault::Capacity))?;
    let mut starts = vec![0_u32; cells + 1];
    for group in &groups {
        for (_, cell) in grid.cells(group.bounds) {
            starts[cell] += 1;
            stats.references += 1;
            if stats.references >= MAX_WORDS {
                return Err(fault(Fault::Capacity).source(group.source));
            }
        }
    }
    // Turn the histogram into exclusive ends. Filling backwards turns the
    // same array into starts, without a second full-size cursor buffer.
    let mut end = 0;
    for count in &mut starts {
        stats.max_cell_groups = stats.max_cell_groups.max(*count as usize);
        end += *count;
        *count = end;
    }
    let mut references = vec![0; stats.references];
    for (i, group) in groups.iter().enumerate().rev() {
        for (_, cell) in grid.cells(group.bounds) {
            starts[cell] -= 1;
            references[starts[cell] as usize] = i as u32;
        }
    }
    let mut index = CoverIndex {
        grid,
        revision,
        generation: 0,
        fixed_count: input.fixed.len(),
        groups,
        leaves,
        starts,
        references,
        stats,
    };
    index.measure();
    Ok(index)
}

fn buffer<T>(v: &Vec<T>) -> usize {
    v.capacity() * size_of::<T>()
}

impl<S: Copy + Eq> CoverIndex<S> {
    fn measure(&mut self) {
        let stats = &mut self.stats;
        stats.buffer_bytes = buffer(&self.starts)
            + buffer(&self.references)
            + buffer(&self.groups)
            + buffer(&self.leaves);
        stats.moving_triangles = 0;
        for leaf in &self.leaves {
            stats.buffer_bytes += buffer(&leaf.vertices) + buffer(&leaf.triangles);
            stats.moving_triangles += leaf.triangles.len();
        }
    }

    pub fn stats(&self) -> BuildStats {
        self.stats
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub(super) fn fault(&self, kind: Fault) -> CoverFault<S> {
        CoverFault::new(self.revision, kind)
    }

    pub(super) fn check(&self, frame: &Frame<'_, S>) -> Result<(), CoverFault<S>> {
        let input = frame.input;
        if self.revision != input.revision
            || self.grid.bounds != input.bounds
            || self.fixed_count != input.fixed.len()
            || self.leaves.len() != input.openings.len()
            || self.stats.street_triangles != input.street.map_or(0, |(_, s)| s.triangle_count())
        {
            return Err(self.fault(Fault::StaleRevision));
        }
        if self.generation != frame.generation {
            return Err(self.fault(Fault::StaleGeneration));
        }
        Ok(())
    }

    /// Validate the entire batch before changing any slot. A failure leaves
    /// the previous frame usable. Changes to static geometry require prepare.
    pub fn update(
        &mut self,
        frame: &Frame<'_, S>,
        changes: &[Mesh<'_, S>],
    ) -> Result<UpdateStats, CoverFault<S>> {
        self.check(frame)?;
        let mut stats = UpdateStats {
            generation: self.generation,
            changed: changes.len(),
            triangles: 0,
        };
        if changes.is_empty() {
            return Ok(stats);
        }
        stats.generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| self.fault(Fault::Capacity))?;
        let mut slots = Vec::with_capacity(changes.len());
        for &mesh in changes {
            let Some(slot) = self.leaves.iter().position(|l| l.source == mesh.source) else {
                return Err(self.fault(Fault::UnknownOpening).source(mesh.source));
            };
            if slots.contains(&slot) {
                return Err(self.fault(Fault::DuplicateSource).source(mesh.source));
            }
            mesh_bounds(frame.input, mesh, Some(self.leaves[slot].envelope))?;
            stats.triangles += mesh.triangles.len();
            slots.push(slot);
        }
        for (i, &mesh) in slots.into_iter().zip(changes) {
            self.leaves[i].set(mesh);
        }
        self.generation = stats.generation;
        self.measure();
        Ok(stats)
    }

    /// A closed rectangle emits a group exactly once, at the lowest row and
    /// column shared with its box. Long sweeps and bodies need no visited set.
    pub(super) fn visit(
        &self,
        frame: &Frame<'_, S>,
        area: Bounds,
        point_lookup: bool,
        mut emit: impl FnMut(Facet<S>, Option<f64>) -> Result<(), CoverFault<S>>,
    ) -> Result<(), CoverFault<S>> {
        if !area.valid() {
            return Err(self.fault(Fault::BadBounds).at(area.lo));
        }
        if !self.grid.bounds.intersects(area) {
            return Ok(());
        }
        let start = self.grid.cell(area.lo);
        for (cell, id) in self.grid.cells(area) {
            let refs = &self.references[self.starts[id] as usize..self.starts[id + 1] as usize];
            frame.count(|c| {
                c.cells += 1;
                c.references += refs.len() as u64;
            });
            for &slot in refs {
                let group = self.groups[slot as usize];
                if !group.bounds.intersects(area) {
                    continue;
                }
                let first = self.grid.cell(group.bounds.lo);
                if cell != [start[0].max(first[0]), start[1].max(first[1])] {
                    continue;
                }
                frame.count(|c| c.groups += 1);
                let stale = || {
                    self.fault(Fault::StaleRevision)
                        .source(group.source)
                        .at(area.lo)
                };
                let mesh = match group.kind {
                    Kind::Fixed(i) => frame.input.fixed[i],
                    Kind::Leaf(i) => self.leaves[i].mesh(),
                    Kind::Street(s) => {
                        let Some((source, street)) = frame.input.street else {
                            return Err(stale());
                        };
                        if source != group.source {
                            return Err(stale());
                        }
                        let mut one = |triangle: u32, y: Option<f64>| {
                            frame.count(|c| c.triangles += 1);
                            let id = FaceId { source, triangle };
                            let face = Facet::load(
                                self.revision,
                                id,
                                street.vertices(),
                                street.triangle(triangle),
                            )?;
                            if face.tri.receiver != Receiver::Support(s) {
                                return Err(self
                                    .fault(Fault::InvalidIndex)
                                    .face(id)
                                    .on(s)
                                    .at(area.lo));
                            }
                            emit(face, y)
                        };
                        if point_lookup {
                            frame.count(|c| c.street_points += 1);
                            if let Some((triangle, y)) = street.point_on(s, area.lo) {
                                one(triangle, Some(y))?;
                            }
                        } else {
                            frame.count(|c| c.street_bounds += 1);
                            let mut result = Ok(());
                            street.visit_bounds(s, area.lo, area.hi, &mut |i| {
                                if result.is_ok() {
                                    result = one(i, None);
                                }
                            });
                            result?;
                        }
                        continue;
                    }
                };
                if mesh.source != group.source {
                    return Err(stale());
                }
                frame.count(|c| c.triangles += mesh.triangles.len() as u64);
                for i in 0..mesh.triangles.len() {
                    let facet = mesh_face(self.revision, mesh, i as u32)?;
                    if facet.bounds().intersects(area) {
                        emit(facet, None)?;
                    }
                }
            }
        }
        Ok(())
    }
}
