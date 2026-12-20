use super::*;
use crate::city::{plan as city_plan, terrain_mesh};
use FinishSource as Source;

fn row(rows: &[FinishOutline<'_>], source: Source<'_>) -> usize {
    rows.iter().position(|r| r.source == source).unwrap()
}

#[test]
fn tally_mark_47_zero_and_484_stay_on_the_dry_street_under_a_separate_support() {
    let city = city_plan::load();
    let shapes = terrain_mesh::outlines(&city).unwrap();
    let mut ids: Vec<_> = (0..shapes.len()).collect();
    let mark = row(&shapes, Source::Mark { run: 47, stone: 0 });
    let centre = row(&shapes, Source::DryCentre);
    let lower = rect(-217., 65.5, -207.5, 74.5);
    // Adversarial independent upper support in the Tally projection.
    // The existing bridge roof itself grants no walking permission.
    let upper = rect(-244., 66.5, -183., 80.5);
    let a = [EdgeRef::forward(31)];
    let b = [EdgeRef::reversed(80)];
    let mut edges = [
        edge(31, EdgeKind::Limit, &lower),
        edge(80, EdgeKind::Drop, &upper),
    ];
    let mut parents = [
        patch(484, &a),
        Patch {
            support: DECK,
            profile: Profile::Level { world_y: 4.25 },
            ..patch(80, &b)
        },
    ];
    let ext = PatchFinish {
        support: DECK,
        owner: TopOwner::External,
        material: Mat::Yard,
        ..base(80)
    };
    let split = terrain_mesh::partition(
        &StreetInput {
            patches: &parents,
            edges: &edges,
            ..Default::default()
        },
        &shapes,
        &[(base(484), &ids), (ext, &[])],
    )
    .unwrap();
    edges.reverse();
    parents.reverse();
    ids.reverse();
    let reordered = terrain_mesh::partition(
        &StreetInput {
            patches: &parents,
            edges: &edges,
            ..Default::default()
        },
        &shapes,
        &[(ext, &[]), (base(484), &ids)],
    )
    .unwrap();
    assert_eq!(split, reordered);
    assert_eq!(split.stats.candidates, 5);
    assert_eq!(split.stats.holes, 2);
    assert_eq!(split.boundaries[&(DECK, 80)].len(), 4);
    assert!(split.links.is_empty());
    assert_eq!(at(&split, LAND, [-213.375, 73.625]), Some(Mat::DryCut));
    assert_eq!(at(&split, LAND, [-208.5, 66.75]), Some(Mat::Limestone));
    assert_eq!(at(&split, DECK, [-208.5, 66.75]), Some(Mat::Yard));
    let stone: Vec<_> = split
        .edges
        .iter()
        .filter(|e| e.parts.iter().any(|p| p.source == Src::Outline(mark)))
        .collect();
    assert_eq!(stone.len(), 4);
    assert!(
        stone
            .iter()
            .all(|e| e.kind == EdgeKind::Seam && e.support == LAND)
    );
    assert!(stone.iter().any(|e| {
        e.parts
            .iter()
            .any(|p| p.source == Src::Outline(centre) && p.segment == 1)
    }));
    let sums = areas(&split);
    close(sums[&Mat::Limestone], 2. * 0.269989471417);
    close(sums[&Mat::DryCut] + sums[&Mat::Limestone], 9.5 * 9.);
}

#[test]
fn six_toll_wall_intervals_keep_the_covered_tallage_cut_and_the_reversed_source() {
    let city = city_plan::load();
    let shapes = terrain_mesh::outlines(&city).unwrap();
    let ids = [
        row(&shapes, Source::Site("tallage")),
        row(
            &shapes,
            Source::Strip {
                road: "needle",
                segment: 3,
            },
        ),
        row(
            &shapes,
            Source::Strip {
                road: "tallage_to_gradine",
                segment: 0,
            },
        ),
    ];
    let outer = rect(-194., 52., -159., 97.);
    // The host supplies the start of F on FP/710#2. Segments 2 and 3 of
    // this station copy span [0,15/33] and [15/33,1] of the original wall.
    let wall = [
        [-193., 53.],
        [-160., 53.],
        [-160., 94.],
        [-175., 94.],
        [-193., 94.],
        [-193., 53.],
    ];
    let a = [EdgeRef::forward(1)];
    let h = [EdgeRef::forward(710)];
    let holes: &[&[EdgeRef]] = &[&h];
    let input = StreetInput {
        patches: &[Patch {
            holes,
            ..patch(114, &a)
        }],
        edges: &[
            edge(1, EdgeKind::Limit, &outer),
            edge(710, EdgeKind::Wall, &wall),
        ],
        ..Default::default()
    };
    let split = partition(&input, &shapes, &[(base(114), &ids)]).unwrap();
    let intervals: Vec<_> = split.boundaries[&(LAND, 710)]
        .iter()
        .copied()
        .filter(|&r| ends(&split, r).iter().all(|p| p[1] == 94.))
        .collect();
    assert_eq!(intervals.len(), 6);
    let xs = [
        -160.,
        -167.60266494750977,
        -172.78045459503824,
        -174.23611113423814,
        -174.3897581709192,
        -175.,
        -193.,
    ];
    let materials = [
        Mat::Cobbles,
        Mat::Ground,
        Mat::Cobbles,
        Mat::Cobbles,
        Mat::Paving,
        Mat::Paving,
    ];
    for (i, r) in intervals.into_iter().enumerate() {
        let e = &split.edges[r.id as usize];
        assert_eq!(e.kind, EdgeKind::Wall);
        let source = &e.parts[0];
        assert_eq!(source.source, Src::Boundary(710));
        assert!(source.reverse && r.reverse);
        let (offset, length) = if i < 5 {
            assert_eq!(source.segment, 2);
            (0., 15.)
        } else {
            assert_eq!(source.segment, 3);
            (15., 18.)
        };
        for (k, t) in [source.t0, source.t1].into_iter().enumerate() {
            close(ends(&split, r)[k][0], xs[i + k]);
            close((offset + length * t) / 33., (-160. - xs[i + k]) / 33.);
        }
        let owners: Vec<_> = split
            .patches
            .iter()
            .filter(|p| {
                std::iter::once(&p.outer)
                    .chain(&p.holes)
                    .flatten()
                    .any(|part| part.id == r.id && !part.reverse)
            })
            .collect();
        assert_eq!(owners.len(), 1);
        assert_eq!(owners[0].material, materials[i]);
    }
    for (x, m) in [
        (-174.6, Mat::Paving),
        (-174.05, Mat::Ground),
        (-173., Mat::Cobbles),
        (-169., Mat::Ground),
        (-164., Mat::Cobbles),
    ] {
        assert_eq!(at(&split, LAND, [x, 94.625]), Some(m));
    }
    close(areas(&split).values().sum(), 35. * 45. - 33. * 41.);

    // Independent variation. Keep FP/710 intact and introduce that station
    // via a coincident guide in the test. The host can then read all six
    // intervals directly on source segment 2. No height is evaluated here.
    let intact = rect(-193., 53., -160., 94.);
    let guide = [[-175., 94.], [-160., 94.], [-160., 94.625], [-175., 94.625]];
    let second = StreetInput {
        edges: &[
            edge(1, EdgeKind::Limit, &outer),
            edge(710, EdgeKind::Wall, &intact),
        ],
        pads: &[Pad {
            id: 1,
            support: LAND,
            xz: &guide,
            world_y: 0.,
            blend_m: 0.,
        }],
        ..input
    };
    let copy = partition(&second, &shapes, &[(base(114), &ids)]).unwrap();
    let parts: Vec<_> = copy.boundaries[&(LAND, 710)]
        .iter()
        .map(|r| copy.edges[r.id as usize].parts[0])
        .filter(|p| p.segment == 2)
        .collect();
    assert_eq!(parts.len(), 6);
    for (p, w) in parts.iter().zip(xs.windows(2)) {
        assert!(p.reverse);
        close(p.t0, (-160. - w[0]) / 33.);
        close(p.t1, (-160. - w[1]) / 33.);
    }
    for (mat, area) in areas(&split) {
        close(area, areas(&copy)[&mat]);
    }
}

#[test]
fn wagon_turn_preserves_old_caps_the_four_metre_band_and_the_unpaved_remainder() {
    let city = city_plan::load();
    let shapes = terrain_mesh::outlines(&city).unwrap();
    let mut ids: Vec<_> = (0..shapes.len()).collect();
    // R 375 to R 395, D -8 to D +8. The centreline misses the first overlap.
    let outer = [
        [-158.25321042121448, 91.14327523288858],
        [-138.26002134670037, 91.66518579105863],
        [-138.6775497932364, 107.65973705066992],
        [-158.67073886775052, 107.13782649249987],
        [-158.25321042121448, 91.14327523288858],
    ];
    let split = single(&outer, &shapes, &ids).unwrap();
    ids.rotate_left(137);
    ids.reverse();
    assert_eq!(split, single(&outer, &shapes, &ids).unwrap());
    assert_eq!(split.stats.candidates, 5);
    assert_eq!(split.claims.len(), 4);
    assert!(split.claims.iter().all(|r| r.wins));
    let sums = areas(&split);
    close(sums[&Mat::Cobbles], 183.070177761152);
    close(sums[&Mat::Ground], 136.929822238848);
    assert_eq!(at(&split, LAND, [-148.465, 99.402]), Some(Mat::Cobbles));
    assert_eq!(at(&split, LAND, [-148.465, 105.]), Some(Mat::Ground));
    // 20.196 mm of 5041 -> 114 have only the disc between two ribbons.
    let cap = row(
        &shapes,
        Source::Cap {
            road: "tallage_to_gradine",
            point: 1,
        },
    );
    let only = [-154.02, 94.625];
    assert_eq!(at(&split, LAND, only), Some(Mat::Cobbles));
    ids.retain(|&id| id != cap);
    assert_eq!(
        at(&single(&outer, &shapes, &ids).unwrap(), LAND, only),
        Some(Mat::Ground)
    );
    eprintln!(
        "T4A_PARTITION turn rows={} patches={} edges={} {:?}",
        shapes.len(),
        split.patches.len(),
        split.edges.len(),
        split.stats
    );
}

#[test]
fn needle_segment_two_keeps_the_visible_ten_micrometre_interval() {
    let city = city_plan::load();
    let shapes = terrain_mesh::outlines(&city).unwrap();
    let ids: Vec<_> = (0..shapes.len()).collect();
    let source = row(
        &shapes,
        Source::Strip {
            road: "needle",
            segment: 2,
        },
    );
    let split = single(&rect(-159.5, 110., -155.5, 114.), &shapes, &ids).unwrap();
    let end = [-157.05401611328125, 111.59861755371094];
    let e = split
        .edges
        .iter()
        .find(|e| {
            e.xz[1] == end
                && e.parts
                    .iter()
                    .any(|p| p.source == Src::Outline(source) && p.segment == 2 && p.reverse)
        })
        .unwrap();
    let [a, b] = e.xz;
    close(a[0], -157.0540240306043);
    close(a[1], 111.59862467924751);
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    assert!((length - 10.651632533e-6).abs() < 1e-12);
    let [u, v] = e.xz.map(|p| p.map(|x| x as f32 as f64));
    close((v[0] - u[0]).hypot(v[1] - u[1]) * 1e6, 17.059844799);
    assert_eq!(e.kind, EdgeKind::Seam);
    close(areas(&split).values().sum(), 16.);
}

#[test]
fn coincident_f32_knots_inside_the_west_disc_are_hidden_only_by_coverage() {
    let city = city_plan::load();
    let shapes = terrain_mesh::outlines(&city).unwrap();
    let ids: Vec<_> = (0..shapes.len()).collect();
    let source = row(
        &shapes,
        Source::Cap {
            road: "west_cut_link",
            point: 0,
        },
    );
    let split = single(&rect(-18., 293.5, -17., 294.5), &shapes, &ids).unwrap();
    assert_eq!(split.stats.candidates, 5);
    assert_eq!(split.claims.len(), 5);
    assert_eq!(
        split
            .claims
            .iter()
            .filter(|r| r.wins)
            .map(|r| r.row)
            .collect::<Vec<_>>(),
        [source]
    );
    assert!(split.stats.hidden_intervals >= 3);
    assert!(
        !split
            .edges
            .iter()
            .any(|e| e.xz.iter().any(|p| p.map(|v| v as f32) == [-17.5, 294.]))
    );
    assert_eq!(split.stats.seams, 0);
    assert_eq!(areas(&split)[&Mat::Cobbles], 1.);
}

#[test]
fn all_city_sources_match_the_independent_planar_inventory_before_support_selection() {
    let city = city_plan::load();
    let shapes = terrain_mesh::outlines(&city).unwrap();
    // Statistical frame for the footprint inventory only. It never becomes
    // a StreetSurface, a catch-all floor or an assignment of height.
    let frame = rect(-402.5, -500., 385., 390.);
    let ids: Vec<_> = (0..shapes.len()).collect();
    assert_eq!(ids.len(), 734);
    let start = std::time::Instant::now();
    let split = single(&frame, &shapes, &ids).unwrap();
    let elapsed = start.elapsed();
    eprintln!(
        "T4A_PARTITION city us={} patches={} edges={} claims={} {:?}",
        elapsed.as_micros(),
        split.patches.len(),
        split.edges.len(),
        split.claims.len(),
        split.stats
    );
    assert_eq!(split.claims.len(), 734);
    assert_eq!(split.claims.iter().filter(|c| c.wins).count(), 724);
    assert_eq!(split.stats.max_local_segments, 4702);
    // The full scan would compare more than 11 million unrelated pairs.
    assert!(split.stats.segment_pairs < 12_000);
    let expected = [
        (Mat::Ground, 34, 8, 573492.857615211),
        (Mat::Cobbles, 12, 12, 47591.794915164),
        (Mat::Paving, 16, 0, 22463.627779286),
        (Mat::Yard, 36, 0, 40809.703441942),
        (Mat::DryCut, 3, 54, 9402.824640301),
        (Mat::Limestone, 148, 0, 453.377839206),
        (Mat::CutMargin, 18, 0, 6660.813768891),
    ];
    let sums = areas(&split);
    assert_eq!(sums.len(), expected.len());
    for (m, outer, holes, area) in expected {
        let parts = split.patches.iter().filter(|p| p.material == m);
        assert_eq!(parts.clone().count(), outer, "{m:?}");
        assert_eq!(parts.map(|p| p.holes.len()).sum::<usize>(), holes, "{m:?}");
        // The procedural disc sines and cosines enter the old meshes as f32.
        assert!(
            (sums[&m] - area).abs() < 0.001,
            "{m:?} {} vs {area}",
            sums[&m]
        );
    }
    close(sums.values().sum(), 787.5 * 890.);
}
