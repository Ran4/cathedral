//! Commit cuts to the original boundary segments before closing any ring.
//! A one-way link shares geometry in both directions. Only the original
//! permission is expanded into a sequence of directed permissions.

use super::geom::{self, Bounds, Hit, Index, Point, point};
use super::overlay::{Piece, Sides};
use super::plan::{Parent, Plan};
use super::{
    BTreeMap, BTreeSet, EdgeKind, EdgeRef, FinishOutline, FinishSplit, ParentKey, Result,
    SplitEdge, SplitError, SplitFault as Fault, SplitLink, SplitPart, SplitSource as Source,
    SupportId, Xz, rings,
};

type Cuts = BTreeMap<(u32, u32), BTreeSet<Point>>;
type Pieces = BTreeMap<(SupportId, Point, Point), Piece>;

fn original(piece: &Piece) -> Option<(u32, u32)> {
    piece.parts.iter().find_map(|p| {
        if let Source::Boundary(id) = p.source {
            Some((id, p.segment))
        } else {
            None
        }
    })
}

// A near-vertical boundary can have several cuts at exactly the same X
// even in f64. Use its long axis for ordered queries. Swapping back recovers
// both original coordinates without re-evaluating the line.
fn station_order(plan: &Plan<'_>, (id, segment): (u32, u32)) -> impl Fn(Point) -> Point {
    let points = plan.edges[&id].xz;
    let i = segment as usize;
    let k = geom::dominant(points[i], points[i + 1]);
    move |mut p: Point| {
        p.0.swap(0, k);
        p
    }
}

fn gather(plan: &Plan<'_>, pieces: &[Vec<Piece>]) -> Cuts {
    let mut cuts = Cuts::new();
    for piece in pieces.iter().flatten() {
        if let Some(key) = original(piece) {
            let order = station_order(plan, key);
            cuts.entry(key)
                .or_default()
                .extend([order(piece.a), order(piece.b)]);
        }
    }
    for link in &plan.links {
        let (a, b) = (link.from_edge, link.to_edge);
        let n = plan.edges[&a.id].xz.len() - 1;
        for i in 0..n {
            let j = if a.reverse == b.reverse { i } else { n - 1 - i };
            let from = (a.id, i as u32);
            let to = (b.id, j as u32);
            let Some(mut all) = cuts.remove(&from) else {
                continue;
            };
            all.extend(cuts.remove(&to).unwrap_or_default());
            cuts.insert(from, all.clone());
            cuts.insert(to, all);
        }
    }
    cuts
}

fn segment(
    plan: &Plan<'_>,
    parent: &Parent,
    outlines: &[FinishOutline<'_>],
    part: &SplitPart,
) -> Result<(Xz, Xz)> {
    let i = part.segment as usize;
    match part.source {
        Source::Boundary(id) => {
            let p = plan.edges[&id].xz;
            Ok((p[i], p[i + 1]))
        }
        Source::Outline(id) => {
            let p = &outlines[id].xz;
            Ok((p[i], p[(i + 1) % p.len()]))
        }
        _ => parent
            .lines
            .iter()
            .find(|l| l.source == part.source && l.segment == part.segment)
            .map(|l| (l.a, l.b))
            .ok_or_else(|| {
                SplitError::new(Fault::InvalidGuide)
                    .owner(parent.key())
                    .on(part.source, part.segment)
            }),
    }
}

fn insert(all: &mut Pieces, key: ParentKey, mut piece: Piece) -> Result<()> {
    use std::collections::btree_map::Entry;
    match all.entry((key.0, piece.a, piece.b)) {
        Entry::Vacant(slot) => {
            slot.insert(piece);
        }
        Entry::Occupied(mut slot) => {
            let other = slot.get_mut();
            if original(&piece).is_none()
                || original(&piece) != original(other)
                || (0..2).any(|k| piece.sides[k].is_some() && other.sides[k].is_some())
            {
                let p = piece.parts[0];
                return Err(SplitError::new(Fault::Overlap)
                    .owner(key)
                    .on(p.source, p.segment)
                    .at(piece.a.0));
            }
            for k in 0..2 {
                other.sides[k] = other.sides[k].or(piece.sides[k]);
            }
            other.parts.append(&mut piece.parts);
        }
    }
    Ok(())
}

fn subdivide(
    plan: &Plan<'_>,
    outlines: &[FinishOutline<'_>],
    pieces: Vec<Vec<Piece>>,
    result: &mut FinishSplit,
) -> Result<Pieces> {
    let cuts = gather(plan, &pieces);
    let mut all = Pieces::new();
    for (parent, local) in plan.parents.iter().zip(pieces) {
        for piece in local {
            let Some(id) = original(&piece) else {
                insert(&mut all, parent.key(), piece)?;
                continue;
            };
            let order = station_order(plan, id);
            let (a, b) = (order(piece.a), order(piece.b));
            use std::ops::Bound::Excluded;
            let mut inside: Vec<_> = cuts[&id]
                .range((Excluded(a.min(b)), Excluded(a.max(b))))
                .copied()
                .map(order)
                .collect();
            if inside.is_empty() {
                insert(&mut all, parent.key(), piece)?;
                continue;
            }
            if a > b {
                inside.reverse();
            }
            result.stats.propagated_cuts += inside.len();
            let mut start = piece.a;
            for end in inside.into_iter().chain([piece.b]) {
                let mut sides = piece.sides;
                if start > end {
                    sides.reverse();
                }
                let mut parts = piece.parts.clone();
                for part in &mut parts {
                    let (p, q) = segment(plan, parent, outlines, part)?;
                    let (a, b) = if part.reverse {
                        (end, start)
                    } else {
                        (start, end)
                    };
                    part.t0 = geom::fraction(a.0, p, q);
                    part.t1 = geom::fraction(b.0, p, q);
                    part.reverse ^= start > end;
                    if !(0.0 <= part.t0 && part.t0 < part.t1 && part.t1 <= 1.0) {
                        return Err(SplitError::new(Fault::PrecisionLoss)
                            .owner(parent.key())
                            .on(part.source, part.segment)
                            .pair(a.0, b.0));
                    }
                }
                insert(
                    &mut all,
                    parent.key(),
                    Piece {
                        a: start.min(end),
                        b: start.max(end),
                        sides,
                        parts,
                    },
                )?;
                start = end;
            }
        }
    }
    Ok(all)
}

pub(super) fn error(fault: Fault, edge: &SplitEdge, sides: Sides) -> SplitError {
    let part = edge.parts[0];
    let mut err = SplitError::new(fault)
        .on(part.source, part.segment)
        .at(edge.xz[0]);
    if let Some(group) = sides.iter().flatten().next() {
        err = err.owner(group.key);
    }
    err
}

pub(super) fn directed(edge: &SplitEdge, r: EdgeRef) -> [Xz; 2] {
    let [a, b] = edge.xz;
    if r.reverse { [b, a] } else { [a, b] }
}

fn emit(plan: &Plan<'_>, all: Pieces, result: &mut FinishSplit) -> Result<Vec<Sides>> {
    let mut labels = Vec::with_capacity(all.len());
    result.edges.reserve_exact(all.len());
    let mut chains = BTreeMap::<_, Vec<(SplitPart, EdgeRef)>>::new();
    for ((support, a, b), mut piece) in all {
        let id = u32::try_from(result.edges.len()).map_err(|_| SplitError::new(Fault::Capacity))?;
        let source = original(&piece);
        let kind = source.map_or(EdgeKind::Seam, |(id, _)| plan.edges[&id].kind);
        piece
            .parts
            .sort_unstable_by_key(|p| (p.source, p.segment, p.reverse));
        piece.parts.dedup();
        let edge = SplitEdge {
            support,
            kind,
            xz: [a.0, b.0],
            parts: piece.parts,
        };
        let count = if kind == EdgeKind::Seam { 2 } else { 1 };
        if piece.sides.iter().flatten().count() != count {
            return Err(error(Fault::UnsharedEdge, &edge, piece.sides));
        }
        if let Some((old, _)) = source {
            let part = edge.parts[0]; // Boundary sorts before every kind of contributor.
            chains.entry((support, old)).or_default().push((
                part,
                EdgeRef {
                    id,
                    reverse: part.reverse,
                },
            ));
        }
        if kind == EdgeKind::Seam {
            result.stats.seams += 1;
        }
        result.edges.push(edge);
        labels.push(piece.sides);
    }
    for (key, mut chain) in chains {
        chain.sort_unstable_by(|(p, _), (q, _)| {
            p.segment.cmp(&q.segment).then(p.t0.total_cmp(&q.t0))
        });
        let original = plan.edges[&key.1].xz;
        let mut start = original[0];
        let (mut segment, mut t) = (0, 0.0);
        let mut refs = Vec::with_capacity(chain.len());
        for (part, r) in chain {
            let edge = &result.edges[r.id as usize];
            let [a, b] = directed(edge, r);
            if part.segment != segment || part.t0 != t || start != a {
                return Err(error(Fault::UnsharedEdge, edge, labels[r.id as usize]).pair(start, a));
            }
            start = b;
            t = part.t1;
            if t == 1.0 {
                segment += 1;
                t = 0.0;
            }
            refs.push(r);
        }
        if segment as usize + 1 != original.len()
            || t != 0.0
            || start != original[original.len() - 1]
        {
            let idx = refs[refs.len() - 1].id as usize;
            return Err(error(Fault::UnsharedEdge, &result.edges[idx], labels[idx]).at(start));
        }
        result.boundaries.insert(key, refs);
    }
    for parent in &plan.parents {
        for line in &parent.lines {
            if let Source::Boundary(id) = line.source
                && !result.boundaries.contains_key(&(parent.base.support, id))
            {
                return Err(line.error(Fault::UnsharedEdge, parent.key()));
            }
        }
    }
    Ok(labels)
}

fn link_parts(plan: &Plan<'_>, result: &mut FinishSplit, sides: &[Sides]) -> Result<()> {
    let at = |chain: &[EdgeRef], rev: bool, i: usize| {
        if rev {
            let r = chain[chain.len() - 1 - i];
            EdgeRef {
                id: r.id,
                reverse: !r.reverse,
            }
        } else {
            chain[i]
        }
    };
    for link in &plan.links {
        let from = &result.boundaries[&(link.from, link.from_edge.id)];
        let to = &result.boundaries[&(link.to, link.to_edge.id)];
        for i in 0..from.len() {
            let a = at(from, link.from_edge.reverse, i);
            let edge = &result.edges[a.id as usize];
            let err = || {
                error(Fault::InvalidLink, edge, sides[a.id as usize])
                    .on(Source::Link(link.id), i as u32)
            };
            if from.len() != to.len() {
                return Err(err());
            }
            let b = at(to, link.to_edge.reverse, i);
            if directed(edge, a) != directed(&result.edges[b.id as usize], b) {
                return Err(err());
            }
            result.links.push(SplitLink {
                parent: link.id,
                from: a,
                to: b,
            });
        }
    }
    Ok(())
}

// Check only retained edges. Two coincident vertices on independent decks
// are legal. Two different stations on one support must stay distinct.
fn delivery(edges: &[SplitEdge], sides: &[Sides], pairs: &mut [usize; 2]) -> Result<()> {
    let mut seen = BTreeMap::new();
    let mut rounded = Vec::with_capacity(edges.len());
    for (i, edge) in edges.iter().enumerate() {
        let out = edge.xz.map(geom::rounded);
        if out[0] == out[1] {
            return Err(error(Fault::PrecisionLoss, edge, sides[i]).pair(edge.xz[0], edge.xz[1]));
        }
        for (q, p) in out.into_iter().zip(edge.xz) {
            if let Some(prev) = seen.insert((edge.support, point(q)), p)
                && prev != p
            {
                return Err(error(Fault::PrecisionLoss, edge, sides[i]).pair(prev, p));
            }
        }
        rounded.push(out);
    }
    for delivery in [false, true] {
        let line = |i: usize| if delivery { rounded[i] } else { edges[i].xz };
        let index = Index::new((0..edges.len()).map(|i| Bounds::of(&line(i))).collect());
        index.pairs(|i, j| {
            if edges[i].support != edges[j].support {
                return Ok(());
            }
            pairs[usize::from(delivery)] += 1;
            let ([a, b], [c, d]) = (line(i), line(j));
            let fault = if delivery {
                Fault::PrecisionLoss
            } else {
                Fault::UnsharedEdge
            };
            match geom::hit(a, b, c, d) {
                Hit::None => Ok(()),
                Hit::Touch(p) if (p == a || p == b) && (p == c || p == d) => Ok(()),
                Hit::Touch(p) | Hit::Cross(p) | Hit::Overlap(p, _) => {
                    Err(error(fault, &edges[i], sides[i]).at(p))
                }
            }
        })?;
    }
    Ok(())
}

pub(super) fn finish(
    plan: &Plan<'_>,
    outlines: &[FinishOutline<'_>],
    pieces: Vec<Vec<Piece>>,
    result: &mut FinishSplit,
) -> Result<()> {
    let all = subdivide(plan, outlines, pieces, result)?;
    let sides = emit(plan, all, result)?;
    delivery(&result.edges, &sides, &mut result.stats.edge_pairs)?;
    link_parts(plan, result, &sides)?;
    rings::build(plan, &sides, result)
}
