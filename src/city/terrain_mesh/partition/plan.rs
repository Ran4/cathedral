//! Validate host ownership before clipping. A station, pad, or profile axis
//! may subdivide a line, but cannot create a support or a travel permission.

use cathedral_sim::street_surface::Patch;

use super::geom::{self, Bounds, Hit, Index, Location};
use super::{
    BTreeMap, BTreeSet, Boundary, EdgeKind, EdgeRef, FinishOutline, Link, ParentKey, PatchFinish,
    Profile, Result, SplitError, SplitFault as Fault, SplitSource as Source, SplitStats,
    StreetInput, TopOwner, Xz,
};

type Edges<'a> = BTreeMap<u32, Boundary<'a>>;
type Owners = BTreeMap<u32, Vec<(ParentKey, bool)>>;

fn patch_error(fault: Fault, patch: &Patch<'_>, edges: &Edges<'_>) -> SplitError {
    let mut err = SplitError::new(fault).owner((patch.support, patch.id));
    if let Some(r) = patch.outer.first()
        && let Some(e) = edges.get(&r.id)
    {
        let i = if r.reverse {
            e.xz.len().saturating_sub(2)
        } else {
            0
        };
        err = err.on(Source::Boundary(r.id), i as u32);
        err.xz = if r.reverse { e.xz.last() } else { e.xz.first() }.copied();
    }
    err
}

#[derive(Clone, Copy)]
pub(super) struct Line {
    pub a: Xz,
    pub b: Xz,
    pub source: Source,
    pub segment: u32,
    /// Sign of the determinant on the occupied side, zero for a guide.
    pub side: i8,
}

impl Line {
    pub fn bounds(self) -> Bounds {
        Bounds::of(&[self.a, self.b])
    }

    pub fn error(self, fault: Fault, key: ParentKey) -> SplitError {
        SplitError::new(fault)
            .owner(key)
            .on(self.source, self.segment)
            .at(self.a)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub id: usize,
    pub bounds: Bounds,
    pub side: i8,
}

pub(super) struct Parent {
    pub base: PatchFinish,
    pub rings: Vec<Vec<Xz>>,
    pub bounds: Bounds,
    pub lines: Vec<Line>,
    pub rows: Vec<Row>,
}

impl Parent {
    pub fn key(&self) -> ParentKey {
        (self.base.support, self.base.patch)
    }

    pub fn contains(&self, p: Xz) -> bool {
        self.bounds.contains(p)
            && geom::locate(&self.rings[0], p) == Location::Inside
            && self.rings[1..]
                .iter()
                .all(|h| geom::locate(h, p) == Location::Outside)
    }
}

pub(super) struct Plan<'a> {
    pub parents: Vec<Parent>,
    pub edges: Edges<'a>,
    pub links: Vec<Link>,
}

fn read_ring(
    refs: &[EdgeRef],
    key: ParentKey,
    hole: bool,
    edges: &Edges<'_>,
    owners: &mut Owners,
    lines: &mut Vec<Line>,
) -> Result<Vec<Xz>> {
    let start = lines.len();
    let mut ring = Vec::new();
    let mut last = None;
    for &r in refs {
        let err = SplitError::new(Fault::InvalidBoundary)
            .owner(key)
            .on(Source::Boundary(r.id), 0);
        let edge = edges.get(&r.id).ok_or(err)?;
        let points = edge.xz;
        if points.len() < 2 || edge.kind == EdgeKind::Interior {
            return Err(err);
        }
        let users = owners.entry(r.id).or_default();
        if let Some(&(other, rev)) = users.first()
            && (edge.kind != EdgeKind::Seam
                || other.0 != key.0
                || other == key
                || rev == r.reverse
                || users.len() > 1)
        {
            return Err(SplitError {
                kind: Fault::UnsharedEdge,
                ..err.at(points[0])
            });
        }
        users.push((key, r.reverse));
        for n in 0..points.len() - 1 {
            let i = if r.reverse { points.len() - 2 - n } else { n };
            let (a, b) = (points[i], points[i + 1]);
            let (p, q) = if r.reverse { (b, a) } else { (a, b) };
            let line = Line {
                a,
                b,
                source: Source::Boundary(r.id),
                segment: i as u32,
                side: if r.reverse { -1 } else { 1 },
            };
            if !geom::valid(a) || !geom::valid(b) || a == b {
                return Err(line.error(Fault::InvalidBoundary, key).pair(a, b));
            }
            if geom::rounded(a) == geom::rounded(b) {
                return Err(line.error(Fault::PrecisionLoss, key).pair(a, b));
            }
            if let Some(prev) = last
                && prev != p
            {
                return Err(line.error(Fault::OpenRing, key).pair(prev, p));
            }
            ring.push(p);
            last = Some(q);
            lines.push(line);
        }
    }
    let Some(end) = last else {
        return Err(SplitError::new(Fault::OpenRing).owner(key));
    };
    if end != ring[0] {
        return Err(lines[start].error(Fault::OpenRing, key).pair(end, ring[0]));
    }
    if let Some((i, p)) = geom::invalid(&ring) {
        return Err(lines[start + i].error(Fault::InvalidRing, key).at(p));
    }
    if (geom::area2(&ring) < 0.0) != hole {
        for line in &mut lines[start..] {
            line.side *= -1;
        }
    }
    Ok(ring)
}

fn check_holes(rings: &[Vec<Xz>], lines: &[Line], key: ParentKey) -> Result<()> {
    if rings.len() == 1 {
        return Ok(());
    }
    let mut start = 0;
    let mut ring_for_line = Vec::with_capacity(lines.len());
    let mut first = Vec::new();
    for (i, ring) in rings.iter().enumerate() {
        first.push(start);
        start += ring.len();
        ring_for_line.resize(start, i);
        if i > 0 && geom::locate(&rings[0], ring[0]) != Location::Inside {
            return Err(lines[first[i]].error(Fault::InvalidHole, key));
        }
    }
    Index::new(lines.iter().map(|l| l.bounds()).collect()).pairs(|i, j| {
        if ring_for_line[i] != ring_for_line[j] {
            let (l, r) = (lines[i], lines[j]);
            match geom::hit(l.a, l.b, r.a, r.b) {
                Hit::None => (),
                Hit::Overlap(p, _) | Hit::Touch(p) | Hit::Cross(p) => {
                    return Err(r.error(Fault::InvalidHole, key).at(p));
                }
            }
        }
        Ok(())
    })?;
    let holes = &rings[1..];
    Index::new(holes.iter().map(|h| Bounds::of(h)).collect()).pairs(|i, j| {
        for (u, v) in [(i, j), (j, i)] {
            if geom::locate(&holes[u], holes[v][0]) == Location::Inside {
                return Err(lines[first[v + 1]].error(Fault::InvalidHole, key));
            }
        }
        Ok(())
    })
}

fn check_neighbours(a: &Parent, b: &Parent) -> Result<()> {
    // Called before adding guides. Only a named seam or an isolated common
    // vertex may be shared. A T junction requires a station on the long side.
    let index = Index::new(b.lines.iter().map(|l| l.bounds()).collect());
    let mut found = Vec::new();
    for &l in &a.lines {
        index.query(l.bounds(), &mut found);
        for &j in &found {
            let r = b.lines[j];
            if l.source == r.source && l.segment == r.segment {
                if l.side == r.side {
                    return Err(l.error(Fault::Overlap, a.key()));
                }
                continue;
            }
            match geom::hit(l.a, l.b, r.a, r.b) {
                Hit::None => (),
                Hit::Touch(p) if (p == l.a || p == l.b) && (p == r.a || p == r.b) => (),
                Hit::Touch(p) | Hit::Overlap(p, _) => {
                    return Err(l.error(Fault::UnsharedEdge, a.key()).at(p));
                }
                Hit::Cross(p) => return Err(l.error(Fault::Overlap, a.key()).at(p)),
            }
        }
    }
    for (u, v) in [(a, b), (b, a)] {
        let sources: BTreeSet<_> = v.lines.iter().map(|l| l.source).collect();
        for (&p, &l) in u.rings[0].iter().zip(&u.lines) {
            if sources.contains(&l.source) {
                continue;
            }
            // An inscribed polygon can share all its corner positions
            // with a larger one and still overlap along its chords.
            for probe in [p, geom::midpoint(l.a, l.b)] {
                if v.contains(probe) {
                    return Err(l.error(Fault::Overlap, u.key()).at(probe));
                }
            }
        }
    }
    Ok(())
}

fn check_links(links: &[Link], edges: &Edges<'_>, owners: &Owners) -> Result<()> {
    let mut sent = BTreeSet::new();
    let mut paired = BTreeMap::new();
    for (i, &link) in links.iter().enumerate() {
        let (a, b) = (link.from_edge, link.to_edge);
        let mut err = SplitError::new(Fault::InvalidLink).on(Source::Link(link.id), 0);
        err.support = Some(link.from);
        if let Some(first) = owners.get(&a.id).and_then(|v| v.first()) {
            err = err.owner(first.0).at(edges[&a.id].xz[0]);
        }
        if i > 0 && links[i - 1].id == link.id {
            return Err(SplitError {
                kind: Fault::DuplicateId,
                ..err
            });
        }
        if link.from == link.to || !sent.insert(a.id) {
            return Err(err);
        }
        for (r, other, support) in [(a, b, link.from), (b, a, link.to)] {
            if !owners
                .get(&r.id)
                .is_some_and(|v| v.len() == 1 && v[0].0.0 == support)
                || !matches!(
                    edges[&r.id].kind,
                    EdgeKind::Ramp | EdgeKind::Stair | EdgeKind::Threshold
                )
                || paired
                    .insert(r.id, other.id)
                    .is_some_and(|prev| prev != other.id)
            {
                return Err(err);
            }
        }
        let (p, q) = (edges[&a.id].xz, edges[&b.id].xz);
        if p.len() != q.len() {
            return Err(err);
        }
        for (j, &pt) in p.iter().enumerate() {
            let k = if a.reverse == b.reverse {
                j
            } else {
                q.len() - 1 - j
            };
            if pt != q[k] {
                return Err(err
                    .on(Source::Link(link.id), j.min(p.len() - 2) as u32)
                    .pair(pt, q[k]));
            }
        }
    }
    Ok(())
}

fn add_guides(parents: &mut [Parent], index: &Index, input: &StreetInput<'_>) -> Result<()> {
    let mut found = Vec::new();
    let mut pads = input.pads.to_vec();
    pads.sort_by_key(|p| p.id);
    for (i, pad) in pads.iter().enumerate() {
        let mut err = SplitError::new(Fault::InvalidGuide).on(Source::Pad(pad.id), 0);
        err.support = Some(pad.support);
        if i > 0 && pads[i - 1].id == pad.id {
            return Err(SplitError {
                kind: Fault::DuplicateId,
                ..err
            });
        }
        if pad.xz.is_empty() {
            return Err(err);
        }
        if let Some((j, p)) = geom::invalid(pad.xz) {
            if geom::valid(p) {
                index.query(Bounds::of(&[p]), &mut found);
                if let Some(&j) = found
                    .iter()
                    .find(|&&j| parents[j].base.support == pad.support)
                {
                    err = err.owner(parents[j].key());
                }
            }
            return Err(err.on(Source::Pad(pad.id), j as u32).at(p));
        }
        index.query(Bounds::of(pad.xz), &mut found);
        found.retain(|&id| parents[id].base.support == pad.support);
        let Some(&id) = found.first() else {
            return Err(err.at(pad.xz[0]));
        };
        let delivery: Vec<_> = pad.xz.iter().copied().map(geom::rounded).collect();
        if let Some((j, _)) = geom::invalid(&delivery) {
            return Err(SplitError::new(Fault::PrecisionLoss)
                .owner(parents[id].key())
                .on(Source::Pad(pad.id), j as u32)
                .pair(pad.xz[j], pad.xz[(j + 1) % pad.xz.len()]));
        }
        for &id in &found {
            for (j, (a, b)) in geom::sides(pad.xz).enumerate() {
                let line = Line {
                    a,
                    b,
                    source: Source::Pad(pad.id),
                    segment: j as u32,
                    side: 0,
                };
                if parents[id].bounds.meets(line.bounds()) {
                    parents[id].lines.push(line);
                }
            }
        }
    }
    let axes: BTreeMap<_, _> = input
        .patches
        .iter()
        .filter_map(|p| {
            if let Profile::Street { centre } = p.profile {
                Some((p.id, centre))
            } else {
                None
            }
        })
        .collect();
    for parent in parents {
        if let Some(centre) = axes.get(&parent.base.patch) {
            for (i, w) in centre.windows(2).enumerate() {
                let line = Line {
                    a: w[0].xz,
                    b: w[1].xz,
                    source: Source::Axis(parent.base.patch),
                    segment: i as u32,
                    side: 0,
                };
                if !geom::valid(line.a) || !geom::valid(line.b) || line.a == line.b {
                    return Err(line
                        .error(Fault::InvalidGuide, parent.key())
                        .pair(line.a, line.b));
                }
                if geom::rounded(line.a) == geom::rounded(line.b) {
                    return Err(line
                        .error(Fault::PrecisionLoss, parent.key())
                        .pair(line.a, line.b));
                }
                if parent.bounds.meets(line.bounds()) {
                    parent.lines.push(line);
                }
            }
        }
    }
    Ok(())
}

fn read_parent(
    patch: &Patch<'_>,
    base: PatchFinish,
    selected: &[usize],
    edges: &Edges<'_>,
    owners: &mut Owners,
    outlines: &[FinishOutline<'_>],
    cache: &mut BTreeMap<usize, Row>,
    stats: &mut SplitStats,
) -> Result<Parent> {
    let key = (patch.support, patch.id);
    let mut lines = Vec::new();
    let mut rings = vec![read_ring(
        patch.outer,
        key,
        false,
        edges,
        owners,
        &mut lines,
    )?];
    for hole in patch.holes {
        rings.push(read_ring(hole, key, true, edges, owners, &mut lines)?);
    }
    check_holes(&rings, &lines, key)?;
    let bounds = Bounds::of(&rings[0]);
    let mut rows = Vec::new();
    let mut selection = selected.to_vec();
    selection.sort_unstable();
    for (i, &id) in selection.iter().enumerate() {
        let err = SplitError::new(Fault::InvalidSelection)
            .owner(key)
            .on(Source::Outline(id), 0)
            .at(rings[0][0]);
        if base.owner == TopOwner::External || (i > 0 && selection[i - 1] == id) {
            return Err(err);
        }
        let shape = &outlines.get(id).ok_or(err)?.xz;
        if let std::collections::btree_map::Entry::Vacant(slot) = cache.entry(id) {
            if shape.is_empty() {
                return Err(SplitError {
                    kind: Fault::InvalidOutline,
                    ..err
                });
            }
            if let Some((j, p)) = geom::invalid(shape) {
                return Err(SplitError::new(Fault::InvalidOutline)
                    .owner(key)
                    .on(Source::Outline(id), j as u32)
                    .at(p));
            }
            slot.insert(Row {
                id,
                bounds: Bounds::of(shape),
                side: if geom::area2(shape) > 0.0 { 1 } else { -1 },
            });
        }
        let row = cache[&id];
        if bounds.meets(row.bounds) {
            rows.push(row);
        }
    }
    stats.selected += selected.len();
    stats.candidates += rows.len();
    Ok(Parent {
        base,
        rings,
        bounds,
        lines,
        rows,
    })
}

pub(super) fn prepare<'a>(
    input: &StreetInput<'a>,
    outlines: &[FinishOutline<'_>],
    selection: &[(PatchFinish, &[usize])],
    stats: &mut SplitStats,
) -> Result<Plan<'a>> {
    let mut edges = Edges::new();
    for &edge in input.edges {
        if let Some(prev) = edges.insert(edge.id, edge) {
            let mut err = SplitError::new(Fault::DuplicateId).on(Source::Boundary(edge.id), 0);
            err.xz = prev.xz.first().copied();
            err.other_xz = edge.xz.first().copied();
            if let Some(p) = input.patches.iter().find(|p| {
                p.outer
                    .iter()
                    .chain(p.holes.iter().flat_map(|r| r.iter()))
                    .any(|r| r.id == edge.id)
            }) {
                err = err.owner((p.support, p.id));
            }
            return Err(err);
        }
    }
    let mut selected = BTreeMap::new();
    for &(base, rows) in selection {
        let key = (base.support, base.patch);
        if selected.insert(key, (base, rows)).is_some() {
            return Err(SplitError::new(Fault::DuplicateId).owner(key));
        }
    }
    let mut parents = Vec::with_capacity(input.patches.len());
    let mut patches = input.patches.to_vec();
    patches.sort_by_key(|p| (p.support, p.id));
    let mut ids = BTreeSet::new();
    let mut owners = Owners::new();
    let mut cache = BTreeMap::new();
    for p in &patches {
        let key = (p.support, p.id);
        if !ids.insert(p.id) {
            return Err(patch_error(Fault::DuplicateId, p, &edges));
        }
        let (base, rows) = selected
            .remove(&key)
            .ok_or_else(|| patch_error(Fault::MissingSelection, p, &edges))?;
        parents.push(read_parent(
            p,
            base,
            rows,
            &edges,
            &mut owners,
            outlines,
            &mut cache,
            stats,
        )?);
    }
    if let Some((&key, _)) = selected.first_key_value() {
        return Err(SplitError::new(Fault::InvalidSelection).owner(key));
    }
    for edge in edges.values() {
        let count = if edge.kind == EdgeKind::Seam { 2 } else { 1 };
        let uses = owners.get(&edge.id);
        if uses.map(Vec::len) != Some(count) {
            let mut err = SplitError::new(Fault::UnsharedEdge).on(Source::Boundary(edge.id), 0);
            if let Some(v) = uses {
                err = err.owner(v[0].0);
            }
            err.xz = edge.xz.first().copied();
            return Err(err);
        }
    }
    let index = Index::new(parents.iter().map(|p| p.bounds).collect());
    index.pairs(|i, j| {
        if parents[i].base.support != parents[j].base.support {
            return Ok(());
        }
        stats.parent_pairs += 1;
        check_neighbours(&parents[i], &parents[j])
    })?;
    let mut links = input.links.to_vec();
    links.sort_by_key(|l| l.id);
    check_links(&links, &edges, &owners)?;
    add_guides(&mut parents, &index, input)?;
    stats.parents = parents.len();
    Ok(Plan {
        parents,
        edges,
        links,
    })
}
