use std::time::Instant;

use cathedral_sim::street_surface::Station;

use super::*;
use crate::city::{BATCH_TILE_M, CUT_FURNITURE, CutProp, plan, split_batch_into_tiles};

const G: [Xz; 4] = [
    [-353.375, -94.625],
    [-335.875, -93.625],
    [-290.375, -91.125],
    [-213.375, -87.625],
];
const DOORS: [Xz; 2] = [[-317.625, -97.625], [-278.375, -95.625]];

/// A bounded rendering fixture on the real River Cartway centreline. The
/// side street spans 444–29–445. Two small test pads are centred on the
/// actual door probes, on the unpaved side of the street. The host supplies
/// the final intersection and foundation plans in the game.
fn river(base: Terrain, spacing: f64) -> StreetSurface {
    let axis = |x: f64| -91. + (x + 290.5) / if x < -290.5 { 18. } else { 22. };
    let side = |x: f64, offset: f64| [x, axis(x) + offset];
    let (a, b) = (|x| side(x, -4.26), |x| side(x, 4.26));
    let end = f64::from(-218.35_f32);
    let centre = [
        (-354., 0.),
        (-334., 0.),
        (-325., 0.051),
        (-306., 0.051),
        (-295., 0.),
        (-290.5, 0.),
        (-284., 0.),
        (-274., 0.051),
        (-238., 0.051),
        (-226., 0.),
        (end, 0.),
    ]
    .map(|(x, crown_m)| Station {
        xz: [x, axis(x)],
        half_width_m: 4.25,
        crown_m,
    });
    let front = [a(-329.), a(-290.5), a(-266.)];
    let homes = [
        front[0],
        side(-329., -6.5),
        side(-290.5, -6.5),
        side(-266., -6.5),
        front[2],
    ];
    let east = [a(-338.), [-338., -155.], [-334., -155.], a(-334.)];
    let west = [b(-334.), [-334., -9.], [-338., -9.], b(-338.)];
    let cut = [
        a(end),
        [end, -100.],
        [-208.65, -100.],
        [-208.65, -62.],
        [end, -62.],
        b(end),
    ];
    let start = [a(-354.), a(-338.)];
    let east_join = [a(-338.), a(-334.)];
    let before_homes = [a(-334.), a(-329.)];
    let after_homes = [a(-266.), a(end)];
    let dry_join = [a(end), b(end)];
    let back = [b(end), b(-290.5), b(-334.)];
    let west_join = [b(-334.), b(-338.)];
    let gate = [b(-338.), b(-354.), a(-354.)];
    let edges = [
        boundary(1, EdgeKind::Limit, &start),
        boundary(2, EdgeKind::Seam, &east_join),
        boundary(3, EdgeKind::Limit, &before_homes),
        boundary(4, EdgeKind::Seam, &front),
        boundary(5, EdgeKind::Limit, &after_homes),
        boundary(6, EdgeKind::Seam, &dry_join),
        boundary(7, EdgeKind::Limit, &back),
        boundary(8, EdgeKind::Seam, &west_join),
        boundary(9, EdgeKind::Limit, &gate),
        boundary(10, EdgeKind::Wall, &homes),
        boundary(11, EdgeKind::Limit, &east),
        boundary(12, EdgeKind::Limit, &west),
        boundary(13, EdgeKind::Limit, &cut),
    ];
    let run = [1, 2, 3, 4, 5, 6, 7, 8, 9].map(EdgeRef::forward);
    let arms = [(2, 11), (8, 12), (4, 10), (6, 13)]
        .map(|(joint, outer)| [EdgeRef::reversed(joint), EdgeRef::forward(outer)]);
    let patches = [
        Patch {
            profile: Profile::Street { centre: &centre },
            ..patch(28, &run, spacing)
        },
        patch(444, &arms[0], spacing),
        patch(445, &arms[1], spacing),
        patch(1032, &arms[2], spacing.min(0.75)),
        patch(31, &arms[3], spacing),
    ];
    let locks = DOORS.map(|[x, z]| {
        [
            [x - 0.625, z - 0.375],
            [x + 0.625, z - 0.375],
            [x + 0.625, z + 0.375],
            [x - 0.625, z + 0.375],
        ]
    });
    let pads = [0, 1].map(|i| Pad {
        id: [1032, 1046][i],
        support: LAND,
        xz: &locks[i],
        world_y: base.sample(DOORS[i]).unwrap()[0],
        blend_m: 0.75,
    });
    StreetSurface::build(
        &StreetInput {
            patches: &patches,
            edges: &edges,
            pads: &pads,
            links: &[],
        },
        |p| base.sample(p),
    )
    .unwrap()
}

fn river_finishes() -> [PatchFinish; 5] {
    [
        finish(28, Mat::Cobbles),
        finish(31, Mat::DryCut),
        finish(444, Mat::Cobbles),
        finish(445, Mat::Cobbles),
        finish(1032, Mat::Ground),
    ]
}

#[test]
fn gate_to_cut_at_two_densities_on_flat_a_and_b_including_both_doors() {
    for (profile, gate, cut) in [
        (Region::Flat, 0., 0.),
        (Region::A, 0.8, 5.3),
        (Region::B, 0.8, 8.1),
    ] {
        let base = Terrain::new(profile).unwrap();
        let mut previous = 0;
        for spacing in [2., 1.] {
            let begin = Instant::now();
            let surface = river(base, spacing);
            let surface_time = begin.elapsed();
            let patches = river_finishes();
            let edges = openings(&surface);
            let begin = Instant::now();
            let result = build(
                &surface,
                &FinishPlan {
                    patches: &patches,
                    edges: &edges,
                },
            )
            .unwrap();
            let mesh_time = begin.elapsed();
            eprintln!(
                "T4A 28–31 {profile:?} {spacing}m surface={surface_time:?} {:?} mesh={mesh_time:?} {:?}",
                surface.stats(),
                result.stats
            );
            check_tops(&surface, &patches, &result);
            assert_eq!(result.groups.len(), 3);
            assert!(result.stats.top_triangles > previous);
            previous = result.stats.top_triangles;
            assert!(result.stats.total.vertices < result.stats.top_triangles);
            let street = &result.groups[&Mat::Cobbles];
            let dry = &result.groups[&Mat::DryCut];
            close(check_hit(&surface, LAND, street, G[0]), gate, 0.002);
            close(check_hit(&surface, LAND, dry, G[3]), cut, 0.002);
            for p in [G[1], G[2], [-335.875, -154.125], [-335.875, -10.125]] {
                check_hit(&surface, LAND, street, p);
            }
            check_hit(&surface, LAND, dry, [-213.375, -63.125]);
            for p in DOORS {
                let h = check_hit(&surface, LAND, &result.groups[&Mat::Ground], p);
                close(h, base.sample(p).unwrap()[0], 3e-7);
                assert!(vertical(street, p).is_empty());
            }
            let boundary = f64::from(-218.35_f32);
            for x in [boundary - 0.001, boundary, boundary + 0.001] {
                let p = [x, -87.625];
                check_hit(&surface, LAND, if x < boundary { street } else { dry }, p);
                if x != boundary {
                    assert!(vertical(if x < boundary { dry } else { street }, p).is_empty());
                }
            }
            // One crown on the flat reference, with all legacy +24 mm
            // ribbons and +24.2 mm caps removed from the finished top.
            if profile == Region::Flat {
                let y = check_hit(&surface, LAND, street, [-306., -91. - 15.5 / 18.]);
                close(y, 0.051, 2e-6);
            }
        }
    }
}

#[test]
fn existing_128m_tiles_keep_every_world_triangle_normal_and_uv() {
    let surface = river(Terrain::new(Region::A).unwrap(), 1.);
    let mut result = draw(&surface, &river_finishes());
    let mesh = result.groups.remove(&Mat::Cobbles).unwrap();
    let triangles = |mesh: &MeshData| {
        mesh.indices
            .chunks_exact(3)
            .map(|indices| {
                [0, 1, 2].map(|i| {
                    let v = indices[i] as usize;
                    (
                        mesh.positions[v].map(f32::to_bits),
                        mesh.normals[v].map(f32::to_bits),
                        mesh.uvs[v].map(f32::to_bits),
                        mesh.colors[v].map(f32::to_bits),
                    )
                })
            })
            .collect::<Vec<_>>()
    };
    let mut before = triangles(&mesh);
    let vertices = mesh.positions.len();
    let tiles = split_batch_into_tiles(mesh, BATCH_TILE_M);
    assert!(tiles.len() >= 3);
    let after_vertices: usize = tiles.iter().map(|(_, _, m)| m.positions.len()).sum();
    assert!(after_vertices > vertices);
    let mut after: Vec<_> = tiles
        .iter()
        .flat_map(|(_, _, tile)| triangles(tile))
        .collect();
    before.sort_unstable();
    after.sort_unstable();
    assert_eq!(before, after);
}

#[test]
fn daylight_reference_29_to_30_needs_only_a_lit_opaque_mesh() {
    let s = river(Terrain::new(Region::A).unwrap(), 2.);
    let mut result = draw(&s, &river_finishes());
    let stone = result.groups.remove(&Mat::Cobbles).unwrap();
    let y29 = check_hit(&s, LAND, &stone, G[1]);
    let y30 = check_hit(&s, LAND, &stone, G[2]);
    assert!(y30 > y29 + 1.9);
    let mesh = stone.into_mesh();
    assert!(mesh.attribute(Mesh::ATTRIBUTE_POSITION).is_some());
    assert!(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
    assert!(mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some());
    assert!(mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_none());
    assert!(mesh.indices().is_some());
    let matte = reference_material();
    assert!(!matte.unlit);
    assert!(matte.cull_mode.is_some());
    assert!(matte.base_color_texture.is_none());
    assert!(matte.normal_map_texture.is_none());
    assert!(matte.metallic_roughness_texture.is_none());
}

// Isolate a sealed ramp. The host supplies neighbouring supports and the
// two link pairs in the integrated Cut. Measure grade on visible triangles.
fn ramp_grade(region: Region, mut ring: Vec<Xz>, z: f64) -> f64 {
    let (from, to) = (ring[0], ring[1]);
    ring.push(from);
    let base = Terrain::new(region).unwrap();
    let surface = StreetSurface::build(
        &StreetInput {
            patches: &[Patch {
                profile: Profile::Ramp {
                    from,
                    to,
                    from_m: 0.,
                    to_m: 0.25,
                },
                ..patch(1, &[EdgeRef::forward(1)], 0.25)
            }],
            edges: &[boundary(1, EdgeKind::Drop, &ring)],
            ..Default::default()
        },
        |p| base.sample(p),
    )
    .unwrap();
    let mesh = draw(&surface, &[finish(1, Mat::Limestone)]);
    let stone = &mesh.groups[&Mat::Limestone];
    for t in [0., 0.07, 0.25, 0.5, 0.75, 0.97, 1.] {
        let p = [from[0] + t * (to[0] - from[0]), z];
        let h = check_hit(&surface, LAND, stone, p);
        close(h, base.sample(p).unwrap()[0] + 0.25 * t, 0.001);
    }
    stone
        .indices
        .chunks_exact(3)
        .map(|indices| {
            let [a, b, c] = points(stone, indices).map(|p| Vec3::from_array(p).as_dvec3());
            let n = (b - a).cross(c - a);
            n.x.hypot(n.z) / n.y
        })
        .fold(0., f64::max)
}

#[test]
fn actual_cut_ramps_follow_the_whole_grade_once_instead_of_four_box_tops() {
    let city = plan::load();
    let list = outlines(&city).unwrap();
    let mut comparisons = 0;
    for outline in &list {
        let FinishSource::Ramp { fixture } = outline.source else {
            continue;
        };
        let (kind, _, z) = CUT_FURNITURE[fixture];
        assert_eq!(kind, CutProp::KerbBreak);
        for region in [Region::Flat, Region::A, Region::B] {
            let current = ramp_grade(region, outline.xz.clone(), f64::from(z));
            if z == -198.3 || z == 215.1 {
                // Counterexample only. Leave the host's two-lane outline
                // intact and take the far X directly from the third lane.
                let mut longer = outline.xz.clone();
                let third = list
                    .iter()
                    .find(|f| {
                        f.material == Mat::CutMargin
                            && f.xz[0][0] == longer[1][0]
                            && f.xz[0][1] <= longer[0][1]
                            && f.xz[2][1] >= longer[2][1]
                    })
                    .unwrap();
                let head = third.xz[1][0];
                assert_eq!(head, -205.9875030517578);
                longer[1][0] = head;
                longer[2][0] = head;
                let trial = ramp_grade(region, longer, f64::from(z));
                eprintln!(
                    "T4A Cut east Z={z} {region:?} max slope two={current:.6} three={trial:.6}"
                );
                assert!(trial < current);
                if z == -198.3 && region == Region::B {
                    assert!(current > 0.16 && trial < 0.16);
                }
                comparisons += 1;
            }
        }
    }
    assert_eq!(comparisons, 6);
}
