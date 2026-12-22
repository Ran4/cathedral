use cathedral_sim::street_surface::{Pad, Patch, Station, StreetSurface};

use super::*;
use FinishMaterial as Mat;
use SplitFault as Fault;
use SplitSource as Src;

mod city;
mod ownership;
mod precision;
mod seams;

const LAND: SupportId = SupportId(10);
const DECK: SupportId = SupportId(21);

fn patch(id: u32, outer: &[EdgeRef]) -> Patch<'_> {
    Patch {
        id,
        support: LAND,
        outer,
        holes: &[],
        profile: Profile::Ground,
        spacing_m: 1.0,
    }
}

fn base(patch: u32) -> PatchFinish {
    PatchFinish {
        support: LAND,
        patch,
        material: Mat::Ground,
        owner: TopOwner::Terrain,
    }
}

fn edge(id: u32, kind: EdgeKind, xz: &[Xz]) -> Boundary<'_> {
    Boundary { id, kind, xz }
}

fn rect(x: f64, z: f64, r: f64, t: f64) -> [Xz; 5] {
    [[x, z], [r, z], [r, t], [x, t], [x, z]]
}

fn tile(name: &'static str, material: Mat, corners: [Xz; 5]) -> FinishOutline<'static> {
    FinishOutline {
        source: FinishSource::Site(name),
        material,
        xz: corners[..4].to_vec(),
    }
}

fn single(outer: &[Xz], outlines: &[FinishOutline<'_>], rows: &[usize]) -> Result<FinishSplit> {
    let ring = [EdgeRef::forward(31)];
    partition(
        &StreetInput {
            patches: &[patch(31, &ring)],
            edges: &[edge(31, EdgeKind::Limit, outer)],
            ..Default::default()
        },
        outlines,
        &[(base(31), rows)],
    )
}

fn ends(split: &FinishSplit, r: EdgeRef) -> [Xz; 2] {
    let [a, b] = split.edges[r.id as usize].xz;
    if r.reverse { [b, a] } else { [a, b] }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-8, "{a} vs {b}");
}

// Independent check by walking the public references as the host would.
// Count both directed uses, including those on hole perimeters.
fn areas(split: &FinishSplit) -> BTreeMap<Mat, f64> {
    let mut uses = vec![[0usize; 2]; split.edges.len()];
    let mut sums = BTreeMap::new();
    for p in &split.patches {
        let mut sum = 0.0;
        for (i, ring) in std::iter::once(&p.outer).chain(&p.holes).enumerate() {
            assert!(ring.len() >= 3);
            let start = ends(split, ring[0])[0];
            let mut last = start;
            let mut area = 0.0;
            for &r in ring {
                let idx = r.id as usize;
                assert_eq!(split.edges[idx].support, p.parent.support);
                uses[idx][usize::from(r.reverse)] += 1;
                let [a, b] = ends(split, r);
                assert_eq!(last, a);
                area +=
                    (a[0] - start[0]) * (b[1] - start[1]) - (a[1] - start[1]) * (b[0] - start[0]);
                last = b;
            }
            assert_eq!(last, start);
            assert!(if i == 0 { area > 0.0 } else { area < 0.0 });
            sum += area * 0.5;
        }
        assert!(sum > 0.0);
        *sums.entry(p.material).or_insert(0.0) += sum;
    }
    for (edge, u) in split.edges.iter().zip(uses) {
        if edge.kind == EdgeKind::Seam {
            assert_eq!(u, [1, 1]);
        } else {
            assert_eq!(u[0] + u[1], 1);
        }
        for part in &edge.parts {
            assert!(0.0 <= part.t0 && part.t0 < part.t1 && part.t1 <= 1.0);
        }
    }
    sums
}

fn at(split: &FinishSplit, support: SupportId, [x, z]: Xz) -> Option<Mat> {
    let inside = |ring: &[EdgeRef]| {
        let mut count = 0;
        for &r in ring {
            let [[u, v], [p, q]] = ends(split, r);
            if (v > z) != (q > z) && u + (z - v) * (p - u) / (q - v) > x {
                count += 1;
            }
        }
        count % 2 == 1
    };
    let mut hits = split.patches.iter().filter(|p| {
        p.parent.support == support && inside(&p.outer) && !p.holes.iter().any(|h| inside(h))
    });
    let first = hits.next().map(|p| p.material);
    assert!(hits.next().is_none(), "overlap at {x},{z}");
    first
}

/// Exercise the actual T1B input contract with fresh non-local ids. Project
/// ownership and the choice of profiles remain with the host in production.
fn deliver(split: &FinishSplit, original: &StreetInput<'_>) -> StreetSurface {
    let rename = |r: EdgeRef| EdgeRef {
        id: 10000 + r.id,
        ..r
    };
    let edges: Vec<_> = split
        .edges
        .iter()
        .enumerate()
        .map(|(i, e)| edge(10000 + i as u32, e.kind, &e.xz))
        .collect();
    let rings: Vec<Vec<Vec<_>>> = split
        .patches
        .iter()
        .map(|p| {
            std::iter::once(&p.outer)
                .chain(&p.holes)
                .map(|ring| ring.iter().copied().map(rename).collect())
                .collect()
        })
        .collect();
    let holes: Vec<Vec<_>> = rings
        .iter()
        .map(|rs| rs[1..].iter().map(Vec::as_slice).collect())
        .collect();
    let patches: Vec<_> = split
        .patches
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let parent = original
                .patches
                .iter()
                .find(|q| q.id == p.parent.patch)
                .unwrap();
            Patch {
                id: 20000 + i as u32,
                outer: &rings[i][0],
                holes: &holes[i],
                ..*parent
            }
        })
        .collect();
    let links: Vec<_> = split
        .links
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let parent = original.links.iter().find(|x| x.id == l.parent).unwrap();
            Link {
                id: LinkId(30000 + i as u32),
                from_edge: rename(l.from),
                to_edge: rename(l.to),
                ..*parent
            }
        })
        .collect();
    StreetSurface::build(
        &StreetInput {
            patches: &patches,
            edges: &edges,
            pads: original.pads,
            links: &links,
        },
        |[x, z]| Some([0.02 * x + 0.03 * z, 0.02, 0.03]),
    )
    .unwrap()
}
