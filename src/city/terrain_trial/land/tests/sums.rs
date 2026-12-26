//! Sums over the ground of both cities, to lay beside those of another build. Whoever makes the
//! ground faster and changes nothing gets the same ones, to the last bit. No sum stands here, for
//! the ground is meant to change when somebody works on it.
//!
//! ```sh
//! cargo test --workspace -- --ignored --nocapture slow::the_ground_has_sums 2>&1 | grep GROUND_SUM
//! ```
//!
//! Two builds have the same ground if all these lines are the same. `GROUND_STATS` also tells how
//! much memory was set aside, which may differ.

use super::*;
use crate::city::{paving::Paving, quay_ground::Serle};
use cathedral_sim::street_surface::{EdgeRef, EdgeSlot, SupportId};
use std::collections::BTreeSet;

/// One line for a list of numbers. Another number, or another order, gives another sum.
fn tell(place: &str, what: &str, words: impl IntoIterator<Item = u64>) -> usize {
    let (mut count, mut sum) = (0, 0xcbf2_9ce4_8422_2325_u64);
    for word in words {
        // Without the turn the uppermost bit, the sign of a height, would stay where it is, and
        // the next sign that changes would hide the first.
        sum = (sum.rotate_left(5) ^ word).wrapping_mul(0x0000_0100_0000_01b3);
        count += 1;
    }
    eprintln!("GROUND_SUM {place} {what} n={count} sum={sum:016x}");
    count
}

fn or_none(number: Option<u32>) -> u64 {
    number.map_or(u64::MAX, u64::from)
}

fn slot(slot: Option<EdgeSlot>) -> u64 {
    slot.map_or(u64::MAX, |slot| {
        u64::from(slot.triangle) * 4 + u64::from(slot.edge)
    })
}

/// Points over a rectangle, so far apart along both axes.
fn raster([lo, hi]: [Point; 2], apart: f64) -> impl Iterator<Item = Point> {
    let [xs, zs] = [0, 1].map(|k| ((hi[k] - lo[k]) / apart) as u32);
    (0..=xs).flat_map(move |i| {
        (0..=zs).map(move |j| [lo[0] + f64::from(i) * apart, lo[1] + f64::from(j) * apart])
    })
}

/// All that anybody can ask a surface for.
fn tell_surface(place: &str, surface: &StreetSurface) {
    let (vertices, faces) = (surface.vertices(), surface.triangles());
    let bits = vertices.iter().flatten().map(|v| u64::from(v.to_bits()));
    tell(place, "vertices", bits);
    let words = faces.iter().flat_map(|face| {
        let [a, b, c] = face.corners;
        [a, b, c, face.support.0, face.patch].map(u64::from)
    });
    tell(place, "triangles", words);
    let words = faces.iter().flat_map(|face| face.edges).flat_map(|edge| {
        let link = edge.link.map(|link| link.0);
        [
            edge.kind as u64,
            or_none(edge.boundary),
            slot(edge.other),
            or_none(link),
        ]
    });
    tell(place, "edges", words);

    let mut words = Vec::new();
    for chain in surface.boundaries() {
        assert_eq!(surface.boundary(chain.support, chain.id), Some(chain));
        words.extend([chain.id, chain.support.0].map(u64::from));
        words.extend([chain.kind as u64, chain.parts.len() as u64]);
        words.extend(chain.corners.iter().map(|&corner| u64::from(corner)));
        for part in &chain.parts {
            words.extend([
                u64::from(part.segment),
                part.t0.to_bits(),
                part.t1.to_bits(),
            ]);
            words.extend([slot(part.forward), slot(part.reverse)]);
        }
    }
    tell(place, "boundaries", words);
    let end = |edge: EdgeRef| u64::from(edge.id) * 2 + u64::from(edge.reverse);
    let words = surface.links().iter().flat_map(|link| {
        let supports = [link.id.0, link.from.0, link.to.0].map(u64::from);
        supports
            .into_iter()
            .chain([end(link.from_edge), end(link.to_edge)])
    });
    tell(place, "links", words);
    let stats = surface.stats();
    let counts = [
        stats.patches,
        stats.height_samples,
        stats.vertices,
        stats.triangles,
        stats.boundary_parts,
        stats.index_cells,
        stats.index_entries,
        stats.max_cell_triangles,
    ];
    eprintln!("GROUND_STATS {place} {stats:?}");
    tell(place, "stats", counts.map(|count| count as u64));

    let ends: [fn(f64, f64) -> f64; 2] = [f64::min, f64::max];
    let whole = ends.map(|end| {
        let plan = vertices.iter().map(|&[x, _, z]| [x, z].map(f64::from));
        plan.reduce(|p, q| [end(p[0], q[0]), end(p[1], q[1])])
            .unwrap()
    });
    let supports: BTreeSet<SupportId> = faces.iter().map(|face| face.support).collect();
    // The order in which triangles are found: in each of the squares that they are kept in, over
    // many squares, and in all of them.
    let first = whole[0].map(|v| (v / 4.).floor() * 4.);
    let squares = raster([first, whole[1]], 4.).map(|lo| [lo, lo.map(|v| (v + 4.).next_down())]);
    let many = raster(whole, 47.).map(|p| [p.map(|v| v - 21.), p.map(|v| v + 21.)]);
    let mut found = Vec::new();
    for [lo, hi] in squares.chain(many).chain([whole]) {
        for &support in &supports {
            surface.visit_bounds(support, lo, hi, |id| found.push(u64::from(id)));
            found.push(u64::MAX);
        }
    }
    tell(place, "order", found);
    let mut hits = Vec::new();
    for p in raster(whole, 1.3) {
        for hit in supports
            .iter()
            .filter_map(|&support| surface.point_on(support, p))
        {
            let [dx, dz] = hit.gradient;
            hits.push(u64::from(hit.triangle));
            hits.extend([hit.world_y, dx, dz].map(f64::to_bits));
        }
    }
    assert!(tell(place, "hits", hits) > 1_000, "{place}");
}

fn tell_layer(place: &str, what: &str, layer: &MeshData) {
    let told = layer.uvs_b.is_empty() && layer.fine.is_empty();
    assert!(told, "{place} {what} has more than these sums tell");
    let triples = layer.positions.iter().chain(&layer.normals).flatten();
    let rest = layer
        .uvs
        .iter()
        .flatten()
        .chain(layer.colors.iter().flatten());
    let bits = triples.chain(rest).map(|v| u64::from(v.to_bits()));
    let corners = layer.indices.iter().map(|&corner| u64::from(corner));
    tell(place, what, bits.chain(corners));
}

/// It lays all the stone of the city three times.
mod slow {
    use super::*;

    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn the_ground_has_sums_to_lay_beside_those_of_another_build() {
        let around = [
            [GROUND_MIN_X, GROUND_MIN_Z].map(f64::from),
            [GROUND_MAX_X, GROUND_MAX_Z].map(f64::from),
        ];
        let city = plan::load();
        let paved = |place: &str, view: Option<&View>| {
            let paving = Paving::of(&city.sites, &city.roads, view);
            for (what, layer) in [
                ("soil", &paving.soil),
                ("squares", &paving.squares),
                ("yards", &paving.yards),
                ("cobbles", &paving.cobbles),
                ("cut", &paving.cut),
                ("banks", &paving.banks),
            ] {
                tell_layer(place, what, layer);
            }
        };
        for profile in [Profile::Flat, Profile::City] {
            let (town, place) = (View::town(profile, false), format!("{profile:?}"));
            let land = town.land();
            tell_surface(&place, &land.surface);
            tell(&place, "top", land.top.iter().map(|y| y.to_bits()));
            tell(&place, "street", land.street.iter().map(|y| y.to_bits()));
            let metres = raster(around, 1.).flat_map(|p| {
                let ids = land.metres.at(p).iter().map(|&id| u64::from(id));
                ids.chain([u64::MAX])
            });
            tell(&place, "metres", metres);
            let feet = town.feet();
            let heights = raster(around, 1.7).map(|[x, z]| Vec2::new(x as f32, z as f32));
            let heights = heights.flat_map(|at| [town.ground(at), feet(at)]);
            tell(&place, "heights", heights.map(|y| u64::from(y.to_bits())));
            paved(&place, Some(&town));
            let serle = Serle::new(&|at| town.terrain(at)[0]);
            tell_surface(&format!("{place}-Serle"), &serle.surface);
        }
        paved("Level", None);
    }
}
