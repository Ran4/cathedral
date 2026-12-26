//! Merge local subdivisions before height assignment. One key per support
//! owns the final f32 point. Only complete subedges may become neighbours.
use super::build::{Edges, Plan};
use super::fill::{Draft, Runs};
use super::geometry::*;
use super::{
    BoundaryChain, BoundaryPart, EdgeKind, EdgeSlot, ErrorKind, Link, Profile, StreetSurface,
    SupportId, SurfaceError, Triangle, TriangleEdge, Xz,
};
use std::collections::{BTreeMap, BTreeSet};

type Splits = BTreeMap<[Key; 2], Vec<Xz>>;

fn ordered<T: Ord>(a: T, b: T) -> [T; 2] {
    if a < b { [a, b] } else { [b, a] }
}

/// The side between two corners, whichever of them comes first. Sorted as the pair would be.
fn side(a: u32, b: u32) -> u64 {
    let [a, b] = ordered(a, b).map(u64::from);
    (a << 32) | b
}

fn master(drafts: &[Draft], edges: &Edges<'_>, links: &[Link]) -> Result<Runs> {
    let mut runs = Runs::new();
    for draft in drafts {
        for (&key, points) in &draft.runs {
            runs.entry(key).or_default().extend_from_slice(points);
        }
    }
    let mut paired = BTreeSet::new();
    for link in links {
        let (a, b) = (link.from_edge, link.to_edge);
        if !paired.insert(ordered(a.id, b.id)) {
            continue;
        }
        let count = edges[&a.id].xz.len() - 1;
        for i in 0..count {
            let j = if a.reverse == b.reverse {
                i
            } else {
                count - 1 - i
            };
            let mut union = runs[&(a.id, i)].clone();
            union.extend_from_slice(&runs[&(b.id, j)]);
            runs.insert((a.id, i), union.clone());
            runs.insert((b.id, j), union);
        }
    }
    for (&(id, i), points) in &mut runs {
        let seg = &edges[&id].xz[i..=i + 1];
        let t = |q| fraction(q, seg[0], seg[1]);
        points.sort_by(|&a, &b| t(a).total_cmp(&t(b)));
        points.dedup_by(|a, b| length(sub(*a, *b)) <= 1e-10 && Key::of(*a) == Key::of(*b));
        for w in points.windows(2) {
            if Key::of(w[0]) == Key::of(w[1]) || t(w[0]) >= t(w[1]) {
                return Err(SurfaceError::new(ErrorKind::PrecisionLoss).on(id).at(w[0]));
            }
        }
    }
    Ok(runs)
}

fn extra_points(draft: &Draft, runs: &Runs, plan: &Plan<'_>) -> Result<Splits> {
    let mut splits = Splits::new();
    for (&key, old) in &draft.runs {
        let all = &runs[&key];
        let mut i = 0;
        for pair in old.windows(2) {
            let a = Key::of(pair[0]);
            let b = Key::of(pair[1]);
            let from = i;
            if a == b || all.get(i).map(|&p| Key::of(p)) != Some(a) {
                return Err(plan.error(ErrorKind::PrecisionLoss).on(key.0).at(pair[0]));
            }
            i += 1;
            while i < all.len() && Key::of(all[i]) != b {
                i += 1;
            }
            if i >= all.len() {
                return Err(plan.error(ErrorKind::UnsharedEdge).on(key.0).at(pair[1]));
            }
            if i > from + 1 {
                splits.insert(ordered(a, b), all[from..=i].to_vec());
            }
        }
        if i + 1 != all.len() {
            return Err(plan.error(ErrorKind::UnsharedEdge).on(key.0));
        }
    }
    Ok(splits)
}

struct Corner {
    raw: Xz,
    y: f64,
    ground: Option<[f64; 3]>,
    last_patch: u32,
}

#[derive(Default)]
struct Mesh {
    surface: StreetSurface,
    lookup: Quick<(SupportId, Key), u32>,
    corners: Vec<Corner>,
}

const INTERIOR: TriangleEdge = TriangleEdge {
    kind: EdgeKind::Interior,
    boundary: None,
    other: None,
    link: None,
};

impl Mesh {
    fn corner(
        &mut self,
        plan: &Plan<'_>,
        q: Xz,
        sample: &impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<u32> {
        let key = Key::of(q);
        let id = self.lookup.get(&(plan.patch.support, key)).copied();
        let (pt, mut ground) = if let Some(i) = id {
            let saved = &self.corners[i as usize];
            if length(sub(saved.raw, q)) > 1e-10 {
                return Err(plan.error(ErrorKind::PrecisionLoss).at(q));
            }
            if saved.last_patch == plan.patch.id {
                return Ok(i);
            }
            (saved.raw, saved.ground)
        } else {
            (q, None)
        };
        if !matches!(plan.patch.profile, Profile::Level { .. }) && ground.is_none() {
            self.surface.stats.height_samples += 1;
            let response = sample(pt).ok_or_else(|| plan.error(ErrorKind::MissingHeight).at(pt))?;
            if !response.iter().all(|v| v.is_finite()) {
                return Err(plan.error(ErrorKind::NonFinite).at(pt));
            }
            ground = Some(response);
        }
        let y = plan.height(pt, ground, sample)?;
        if !rounded(y).is_finite() {
            return Err(plan.error(ErrorKind::NonFinite).at(pt));
        }
        if let Some(i) = id {
            let prev = &mut self.corners[i as usize];
            if (prev.y - y).abs() > 1e-10 || rounded(prev.y) != rounded(y) {
                return Err(plan.error(ErrorKind::ConflictingHeight).at(pt));
            }
            prev.last_patch = plan.patch.id;
            prev.ground = ground;
            return Ok(i);
        }
        let i = u32::try_from(self.corners.len()).map_err(|_| plan.error(ErrorKind::Capacity))?;
        self.corners.push(Corner {
            raw: pt,
            y,
            ground,
            last_patch: plan.patch.id,
        });
        self.lookup.insert((plan.patch.support, key), i);
        self.surface
            .vertices
            .push([rounded(pt[0]), rounded(y), rounded(pt[1])]);
        Ok(i)
    }

    fn trace(
        &mut self,
        plan: &Plan<'_>,
        edges: &Edges<'_>,
        runs: &Runs,
        sample: &impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<()> {
        for r in plan.references() {
            let edge = edges[&r.id];
            let mut chain = BoundaryChain {
                id: r.id,
                support: plan.patch.support,
                kind: edge.kind,
                corners: Vec::new(),
                parts: Vec::new(),
            };
            for (k, segment) in edge.xz.windows(2).enumerate() {
                let seq = &runs[&(r.id, k)];
                let mut t0 = 0.0;
                for (j, &pt) in seq.iter().enumerate() {
                    let i = self.corner(plan, pt, sample).map_err(|e| e.on(r.id))?;
                    if j == 0 {
                        if k > 0 && chain.corners.last() != Some(&i) {
                            return Err(plan.error(ErrorKind::UnsharedEdge).on(r.id).at(pt));
                        }
                        if k == 0 {
                            chain.corners.push(i);
                        }
                    } else {
                        let t1 = if j + 1 == seq.len() {
                            1.0
                        } else {
                            fraction(pt, segment[0], segment[1])
                        };
                        if t1 <= t0 || t1 > 1.0 {
                            return Err(plan.error(ErrorKind::PrecisionLoss).on(r.id).at(pt));
                        }
                        chain.parts.push(BoundaryPart {
                            segment: k as u32,
                            t0,
                            t1,
                            forward: None,
                            reverse: None,
                        });
                        chain.corners.push(i);
                        t0 = t1;
                    }
                }
            }
            self.surface
                .boundaries
                .entry((chain.support, chain.id))
                .or_insert(chain);
        }
        Ok(())
    }

    fn emit(
        &mut self,
        plan: &Plan<'_>,
        p: [Xz; 3],
        splits: &Splits,
        depth: u8,
        sample: &impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<()> {
        // An original triangle may have extra cuts on at most three sides.
        // Each split replaces one complete original side by strict subintervals.
        if depth > 3 {
            return Err(plan.error(ErrorKind::UnsharedEdge).at(p[0]));
        }
        if !splits.is_empty() {
            for k in 0..3 {
                let key = ordered(Key::of(p[k]), Key::of(p[(k + 1) % 3]));
                if let Some(extra) = splits.get(&key) {
                    for pair in extra.windows(2) {
                        self.emit(
                            plan,
                            [pair[0], pair[1], p[(k + 2) % 3]],
                            splits,
                            depth + 1,
                            sample,
                        )?;
                    }
                    return Ok(());
                }
            }
        }
        let mut corners = [0; 3];
        for i in 0..3 {
            corners[i] = self.corner(plan, p[i], sample)?;
        }
        self.face(plan, p, corners)
    }

    /// Between corners that the surface already has.
    fn face(&mut self, plan: &Plan<'_>, p: [Xz; 3], mut corners: [u32; 3]) -> Result<()> {
        let mut pts = corners.map(|i| plan_point(&self.surface, i));
        let raw = orient(p[0], p[1], p[2]);
        let area = orient(pts[0], pts[1], pts[2]);
        let longest = (0..3)
            .map(|k| length(sub(pts[k], pts[(k + 1) % 3])))
            .fold(0.0, f64::max);
        if !area.is_finite() || raw * area <= 0.0 || area.abs() <= longest * 1e-7 {
            return Err(plan.error(ErrorKind::PrecisionLoss).at(p[0]));
        }
        if area > 0.0 {
            corners.swap(1, 2);
            pts.swap(1, 2);
        }
        let face = Triangle {
            corners,
            support: plan.patch.support,
            patch: plan.patch.id,
            edges: [INTERIOR; 3],
        };
        let id = u32::try_from(self.surface.triangles.len())
            .map_err(|_| plan.error(ErrorKind::Capacity))?;
        self.surface.stats.index_entries += self.surface.index.insert(id, &face, pts)?;
        self.surface.triangles.push(face);
        Ok(())
    }
}

fn plan_point(surface: &StreetSurface, id: u32) -> Xz {
    plan(surface.vertices[id as usize])
}
fn vertices_of(mesh: &StreetSurface, slot: EdgeSlot) -> [u32; 2] {
    let v = mesh.triangles[slot.triangle as usize].corners;
    let k = slot.edge as usize;
    [v[k], v[(k + 1) % 3]]
}

fn edge_mut(mesh: &mut StreetSurface, slot: EdgeSlot) -> &mut TriangleEdge {
    &mut mesh.triangles[slot.triangle as usize].edges[slot.edge as usize]
}

fn unpaired(mesh: &StreetSurface, slot: EdgeSlot) -> SurfaceError {
    let t = &mesh.triangles[slot.triangle as usize];
    let mut err =
        SurfaceError::new(ErrorKind::UnsharedEdge).at(plan_point(mesh, vertices_of(mesh, slot)[0]));
    err.support = Some(t.support);
    err.patch = Some(t.patch);
    err.boundary = t.edges[slot.edge as usize].boundary;
    err
}

fn connect(mesh: &mut StreetSurface) -> Result<()> {
    let mut named = Quick::default();
    for (&key, chain) in &mesh.boundaries {
        for (i, pair) in chain.corners.windows(2).enumerate() {
            if named.insert(side(pair[0], pair[1]), (key, i)).is_some() {
                let mut err = SurfaceError::new(ErrorKind::UnsharedEdge)
                    .on(chain.id)
                    .at(plan_point(mesh, pair[0]));
                err.support = Some(chain.support);
                return Err(err);
            }
        }
    }

    let mut pending = Quick::default();
    for t in 0..mesh.triangles.len() {
        for k in 0..3 {
            let slot = EdgeSlot {
                triangle: t as u32,
                edge: k,
            };
            let [a, b] = vertices_of(mesh, slot);
            let edge = side(a, b);
            if let Some(&(key, i)) = named.get(&edge) {
                let chain = mesh.boundaries.get_mut(&key).expect("named boundary");
                let part = &mut chain.parts[i];
                let incident = if a == chain.corners[i] {
                    &mut part.forward
                } else {
                    &mut part.reverse
                };
                if incident.replace(slot).is_some() {
                    return Err(unpaired(mesh, slot).on(key.1));
                }
                let kind = chain.kind;
                let e = edge_mut(mesh, slot);
                e.boundary = Some(key.1);
                e.kind = kind;
                if kind != EdgeKind::Seam {
                    continue;
                }
            }
            if let Some(other) = pending.remove(&edge) {
                if vertices_of(mesh, other) != [b, a] {
                    return Err(unpaired(mesh, slot));
                }
                edge_mut(mesh, other).other = Some(slot);
                edge_mut(mesh, slot).other = Some(other);
            } else {
                pending.insert(edge, slot);
            }
        }
    }
    if let Some((_, &slot)) = pending.iter().min_by_key(|&(&edge, _)| edge) {
        return Err(unpaired(mesh, slot));
    }
    for chain in mesh.boundaries.values() {
        for (i, part) in chain.parts.iter().enumerate() {
            let uses = usize::from(part.forward.is_some()) + usize::from(part.reverse.is_some());
            if uses != if chain.kind == EdgeKind::Seam { 2 } else { 1 } {
                let mut err = SurfaceError::new(ErrorKind::UnsharedEdge)
                    .on(chain.id)
                    .at(plan_point(mesh, chain.corners[i]));
                err.support = Some(chain.support);
                return Err(err);
            }
        }
    }
    Ok(())
}

fn bind(mesh: &mut StreetSurface, link: Link) -> Result<()> {
    let a = (link.from, link.from_edge.id);
    let b = (link.to, link.to_edge.id);
    let mut err = SurfaceError::new(ErrorKind::InvalidLink).on(a.1);
    err.link = Some(link.id);
    err.support = Some(link.from);
    let len = mesh.boundaries[&a].parts.len();
    if len != mesh.boundaries[&b].parts.len() {
        return Err(err);
    }
    for i in 0..len {
        let j = if link.from_edge.reverse == link.to_edge.reverse {
            i
        } else {
            len - 1 - i
        };
        let pa = mesh.boundaries[&a].parts[i];
        let pb = mesh.boundaries[&b].parts[j];
        let from = pa.forward.or(pa.reverse).ok_or(err)?;
        let to = pb.forward.or(pb.reverse).ok_or(err)?;
        let smooth = mesh.boundaries[&a].kind == EdgeKind::Ramp
            || mesh.boundaries[&b].kind == EdgeKind::Ramp;
        for (u, v) in vertices_of(mesh, from)
            .into_iter()
            .zip(vertices_of(mesh, to).into_iter().rev())
        {
            if plan_point(mesh, u) != plan_point(mesh, v) {
                return Err(err.at(plan_point(mesh, u)));
            }
            if smooth && mesh.vertices[u as usize][1] != mesh.vertices[v as usize][1] {
                return Err(SurfaceError {
                    kind: ErrorKind::ConflictingHeight,
                    ..err.at(plan_point(mesh, u))
                });
            }
        }
        let src = edge_mut(mesh, from);
        src.other = Some(to);
        src.link = Some(link.id);
        edge_mut(mesh, to).other = Some(from);
    }
    Ok(())
}

pub(super) fn assemble(
    plans: &[Plan<'_>],
    drafts: Vec<Draft>,
    edges: &Edges<'_>,
    links: Vec<Link>,
    height: impl Fn(Xz) -> Option<[f64; 3]>,
) -> Result<StreetSurface> {
    let runs = master(&drafts, edges, &links)?;
    let mut mesh = Mesh::default();
    for (plan, draft) in plans.iter().zip(drafts) {
        let extra = extra_points(&draft, &runs, plan)?;
        mesh.trace(plan, edges, &runs, &height)?;
        // A corner has some six triangles, and is looked up for the first of them.
        let mut known = vec![None; draft.corners.len()];
        for face in draft.faces {
            let p = face.map(|i| draft.corners[i as usize]);
            if !extra.is_empty() {
                mesh.emit(plan, p, &extra, 0, &height)?;
                continue;
            }
            let mut corners = [0; 3];
            for k in 0..3 {
                let place = &mut known[face[k] as usize];
                corners[k] = match *place {
                    Some(id) => id,
                    None => *place.insert(mesh.corner(plan, p[k], &height)?),
                };
            }
            mesh.face(plan, p, corners)?;
        }
    }
    let mut surface = mesh.surface;
    connect(&mut surface)?;
    for &link in &links {
        bind(&mut surface, link)?;
    }
    surface.links = links;
    surface.stats.patches = plans.len();
    surface.stats.vertices = surface.vertices.len();
    surface.stats.triangles = surface.triangles.len();
    surface.stats.index_cells = surface.index.len();
    let (busiest, index_bytes) = surface.index.storage();
    surface.stats.max_cell_triangles = busiest;
    surface.stats.buffer_bytes = index_bytes
        + surface.vertices.capacity() * std::mem::size_of::<[f32; 3]>()
        + surface.triangles.capacity() * std::mem::size_of::<Triangle>()
        + surface.links.capacity() * std::mem::size_of::<Link>()
        + surface
            .boundaries
            .values()
            .map(|chain| {
                chain.corners.capacity() * std::mem::size_of::<u32>()
                    + chain.parts.capacity() * std::mem::size_of::<BoundaryPart>()
            })
            .sum::<usize>();
    surface.stats.boundary_parts = surface
        .boundaries
        .values()
        .map(|chain| chain.parts.len())
        .sum();
    Ok(surface)
}
