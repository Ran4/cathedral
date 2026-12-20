//! Face walk. Every occupied side of each retained interval is consumed
//! once. Walk with the occupied side on the positive determinant side.
//! This gives positive outer rings and negative holes in the XZ plane.

use std::cmp::Ordering;

use super::assemble::{directed, error};
use super::geom::{self, Bounds, Index, Location, Point, point};
use super::overlay::{Group, Sides};
use super::plan::Plan;
use super::{
    BTreeMap, BTreeSet, EdgeRef, FinishSplit, Result, SplitEdge, SplitError, SplitFault as Fault,
    SplitPatch, SupportId, Xz,
};

// Two half-edges per segment. Flipping the low bit follows its mate.
fn reference(h: usize) -> EdgeRef {
    EdgeRef {
        id: (h / 2) as u32,
        reverse: h % 2 == 1,
    }
}

fn angle(origin: Xz, a: Xz, b: Xz) -> Ordering {
    let lower = |q: Xz| q[1] < origin[1] || q[1] == origin[1] && q[0] < origin[0];
    lower(a).cmp(&lower(b)).then_with(|| {
        let d = geom::orient(origin, a, b);
        if d > 0.0 {
            Ordering::Less
        } else if d < 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    })
}

fn successors(edges: &[SplitEdge], sides: &[Sides]) -> Result<Vec<usize>> {
    let mut stars = BTreeMap::<(SupportId, Point), Vec<usize>>::new();
    for (i, e) in edges.iter().enumerate() {
        for j in 0..2 {
            stars
                .entry((e.support, point(e.xz[j])))
                .or_default()
                .push(2 * i + j);
        }
    }
    let mut next = vec![0; edges.len() * 2];
    let end = |h: usize| edges[h / 2].xz[1 - h % 2];
    for ((_, p), mut star) in stars {
        star.sort_unstable_by(|&a, &b| angle(p.0, end(a), end(b)));
        if star.len() > 2 {
            // Rounding can invert the order of rays at a common vertex
            // without making two non-incident segments intersect.
            let mut projected = star.clone();
            projected.sort_unstable_by(|&a, &b| {
                angle(
                    geom::rounded(p.0),
                    geom::rounded(end(a)),
                    geom::rounded(end(b)),
                )
            });
            let offset = projected.iter().position(|&h| h == star[0]).unwrap();
            projected.rotate_left(offset);
            if projected != star {
                let i = star[0] / 2;
                return Err(error(Fault::PrecisionLoss, &edges[i], sides[i]).at(p.0));
            }
        }
        let mut prev = star[star.len() - 1];
        for h in star {
            let incoming = h ^ 1;
            if sides[incoming / 2][incoming % 2] != sides[prev / 2][prev % 2] {
                return Err(error(Fault::OpenRing, &edges[h / 2], sides[h / 2]).at(p.0));
            }
            next[incoming] = prev;
            prev = h;
        }
    }
    Ok(next)
}

struct Ring {
    refs: Vec<EdgeRef>,
    xz: Vec<Xz>,
    area: f64,
}

fn cycles(edges: &[SplitEdge], sides: &[Sides]) -> Result<BTreeMap<Group, Vec<Ring>>> {
    let next = successors(edges, sides)?;
    let mut used = vec![false; next.len()];
    let mut groups = BTreeMap::<Group, Vec<Ring>>::new();
    for start in 0..next.len() {
        let Some(group) = sides[start / 2][start % 2] else {
            continue;
        };
        if used[start] {
            continue;
        }
        let mut h = start;
        let mut refs = Vec::new();
        let mut xz = Vec::new();
        let mut vertices = BTreeSet::new();
        loop {
            let edge = &edges[h / 2];
            let p = edge.xz[h % 2];
            if used[h] || !vertices.insert(point(p)) {
                return Err(error(Fault::PinchedRing, edge, sides[h / 2])
                    .owner(group.key)
                    .at(p));
            }
            used[h] = true;
            refs.push(reference(h));
            xz.push(p);
            h = next[h];
            if h == start {
                break;
            }
        }
        let area = geom::area2(&xz);
        let projected = geom::area2(&xz.iter().copied().map(geom::rounded).collect::<Vec<_>>());
        if area == 0.0 || projected == 0.0 || (area > 0.0) != (projected > 0.0) {
            return Err(
                error(Fault::PrecisionLoss, &edges[start / 2], sides[start / 2]).owner(group.key),
            );
        }
        groups
            .entry(group)
            .or_default()
            .push(Ring { refs, xz, area });
    }
    Ok(groups)
}

fn claim_vertices(
    ring: &Ring,
    seen: &mut BTreeSet<Point>,
    group: Group,
    edges: &[SplitEdge],
    sides: &[Sides],
) -> Result<()> {
    for (&p, r) in ring.xz.iter().zip(&ring.refs) {
        if !seen.insert(point(p)) {
            let i = r.id as usize;
            return Err(error(Fault::PinchedRing, &edges[i], sides[i])
                .owner(group.key)
                .at(p));
        }
    }
    Ok(())
}

pub(super) fn build(plan: &Plan<'_>, sides: &[Sides], result: &mut FinishSplit) -> Result<()> {
    let parents: BTreeMap<_, _> = plan.parents.iter().map(|p| (p.key(), p.base)).collect();
    let groups = cycles(&result.edges, sides)?;
    let mut owned = BTreeSet::new();
    let mut found = Vec::new();
    for (group, rings) in groups {
        for ring in &rings {
            result.stats.largest_ring = result.stats.largest_ring.max(ring.refs.len());
        }
        let (outer, holes): (Vec<_>, Vec<_>) = rings.into_iter().partition(|r| r.area > 0.0);
        result.stats.holes += holes.len();
        let index = Index::new(outer.iter().map(|r| Bounds::of(&r.xz)).collect());
        let mut inner: Vec<Vec<Ring>> = (0..outer.len()).map(|_| Vec::new()).collect();
        for hole in holes {
            let p = hole.xz[0];
            index.query(Bounds::of(&[p]), &mut found);
            let host = found
                .iter()
                .copied()
                .filter(|&i| geom::locate(&outer[i].xz, p) == Location::Inside)
                .min_by(|&i, &j| outer[i].area.total_cmp(&outer[j].area));
            let Some(host) = host else {
                let i = hole.refs[0].id as usize;
                return Err(error(Fault::InvalidHole, &result.edges[i], sides[i])
                    .owner(group.key)
                    .at(p));
            };
            inner[host].push(hole);
        }
        for (ring, holes) in outer.into_iter().zip(inner) {
            let mut vertices = BTreeSet::new();
            for r in std::iter::once(&ring).chain(&holes) {
                claim_vertices(r, &mut vertices, group, &result.edges, sides)?;
            }
            let area = ring.area + holes.iter().map(|h| h.area).sum::<f64>();
            if area <= 0.0 {
                let r = ring.refs[0];
                let edge = &result.edges[r.id as usize];
                return Err(error(Fault::InvalidHole, edge, sides[r.id as usize])
                    .owner(group.key)
                    .at(directed(edge, r)[0]));
            }
            if !holes.is_empty() {
                let delivered: Vec<_> = ring.xz.iter().copied().map(geom::rounded).collect();
                for hole in &holes {
                    let p = hole.xz[0];
                    if geom::locate(&delivered, geom::rounded(p)) != Location::Inside {
                        let i = hole.refs[0].id as usize;
                        return Err(error(Fault::PrecisionLoss, &result.edges[i], sides[i])
                            .owner(group.key)
                            .pair(p, geom::rounded(p)));
                    }
                }
            }
            result.patches.push(SplitPatch {
                parent: parents[&group.key],
                material: group.material,
                outer: ring.refs,
                holes: holes.into_iter().map(|h| h.refs).collect(),
            });
            owned.insert(group.key);
        }
    }
    for &key in parents.keys() {
        if !owned.contains(&key) {
            return Err(SplitError::new(Fault::InvalidRing).owner(key));
        }
    }
    Ok(())
}
