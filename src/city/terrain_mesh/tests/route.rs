use super::*;
use crate::city::plan;

/// A test-only resolved section of R. The measured oblique seams use the
/// actual east half of the Tallage polygon, the four-metre wagon strip,
/// the Gradine edge and the west forecourt. The host resolves individual
/// cross streets and the rest of the city before the game build.
fn upper_route(base: Terrain) -> StreetSurface {
    let west = f64::from(-218.35_f32);
    let east = f64::from(-208.65_f32);
    let dry_end = [[east, 24.8268287365], [east, 103.4564220801]];
    let stone_start = [
        [-174.425219346, 96.723158331],
        [-174.702588926, 100.717280409],
    ];
    let apron = [[-3.5, 101.185061647], [-3.5, 105.], [-10.641484587, 105.]];
    let dry = [
        dry_end[1],
        [east, 105.],
        [west, 105.],
        [west, -90.],
        [east, -90.],
        dry_end[0],
    ];
    let square = [dry_end[0], [-187.6, 23.8], [-171.5, 54.6], stone_start[0]];
    let north = [stone_start[1], [-175., 105.], dry_end[1]];
    let low = [stone_start[0], apron[0]];
    let high = [apron[2], stone_start[1]];
    let floor = [
        apron[0],
        [-3.5, 80.],
        [3.5, 80.],
        [3.5, 110.],
        [-39., 110.],
        [-39., 105.],
        apron[2],
    ];
    let tally = [
        [-244., 66.5],
        [-183., 66.5],
        [-183., 80.5],
        [-244., 80.5],
        [-244., 66.5],
    ];
    let edges = [
        boundary(1, EdgeKind::Seam, &dry_end),
        boundary(2, EdgeKind::Limit, &dry),
        boundary(3, EdgeKind::Limit, &square),
        boundary(4, EdgeKind::Seam, &stone_start),
        boundary(5, EdgeKind::Limit, &north),
        boundary(6, EdgeKind::Limit, &low),
        boundary(7, EdgeKind::Seam, &apron),
        boundary(8, EdgeKind::Limit, &high),
        boundary(9, EdgeKind::Threshold, &floor),
        boundary(10, EdgeKind::Wall, &tally),
    ];
    let up = base.sample([-213.375, 73.625]).unwrap()[0] + 4.25;
    StreetSurface::build(
        &StreetInput {
            patches: &[
                patch(31, &[EdgeRef::forward(1), EdgeRef::forward(2)], 2.),
                patch(
                    484,
                    &[
                        EdgeRef::reversed(1),
                        EdgeRef::forward(3),
                        EdgeRef::forward(4),
                        EdgeRef::forward(5),
                    ],
                    2.,
                ),
                patch(
                    12,
                    &[
                        EdgeRef::reversed(4),
                        EdgeRef::forward(6),
                        EdgeRef::forward(7),
                        EdgeRef::forward(8),
                    ],
                    1.,
                ),
                patch(13, &[EdgeRef::reversed(7), EdgeRef::forward(9)], 0.75),
                Patch {
                    support: UPPER,
                    profile: Profile::Level { world_y: up },
                    ..patch(77, &[EdgeRef::forward(10)], 4.)
                },
            ],
            edges: &edges,
            ..Default::default()
        },
        |p| base.sample(p),
    )
    .unwrap()
}

#[test]
fn tally_underpass_wagon_bends_and_west_foot_are_continuous_in_both_directions() {
    let route = [
        [-213.375, -87.625],
        [-213.375, 4.875],
        [-213.375, 41.],
        [-206., 57.],
        [-206., 65.75],
        [-212.5, 70.],
        [-213.375, 73.625],
        [-212., 83.],
        [-199., 95.5],
        [-183., 98.5],
        [0.125, 103.280371486],
        [0.125, 95.125],
        [0.125, 81.625],
        [0.125, 80.],
    ];
    let patches = [
        finish(31, Mat::DryCut),
        finish(484, Mat::Paving),
        finish(12, Mat::Cobbles),
        finish(13, Mat::Paving),
        PatchFinish {
            support: UPPER,
            owner: TopOwner::External,
            ..finish(77, Mat::Yard)
        },
    ];
    for (profile, tally, church) in [
        (Region::Flat, 0., 0.),
        (Region::A, 7.6, 16.4),
        (Region::B, 10.4, 19.4),
    ] {
        let surface = upper_route(Terrain::new(profile).unwrap());
        let result = draw(&surface, &patches);
        let dry = &result.groups[&Mat::DryCut];
        let paving = &result.groups[&Mat::Paving];
        close(check_hit(&surface, LAND, dry, route[6]), tally, 0.001);
        close(
            surface.point_on(UPPER, route[6]).unwrap().world_y,
            tally + 4.25,
            0.001,
        );
        for x in [0.125, 1.55] {
            close(check_hit(&surface, LAND, paving, [x, 80.]), church, 0.001);
            assert!(vertical(paving, [x, 79.999]).is_empty());
        }
        let mut path = route;
        for _ in 0..2 {
            for pair in path.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
                let n = (dx.hypot(dz) * 2.).ceil() as usize;
                for i in 0..=n {
                    let t = i as f64 / n as f64;
                    let p = if i == n {
                        b
                    } else {
                        [a[0] + t * dx, a[1] + t * dz]
                    };
                    let hit = surface
                        .point_on(LAND, p)
                        .unwrap_or_else(|| panic!("gap on R at {p:?}"));
                    // All triangles were checked bit for bit by draw.
                    // Also intersect the visible buffer at each station.
                    if i == 0 {
                        let id = surface.triangles()[hit.triangle as usize].patch;
                        let key = patches.iter().find(|f| f.patch == id).unwrap().material;
                        check_hit(&surface, LAND, &result.groups[&key], p);
                    }
                }
            }
            path.reverse();
        }
    }
}

#[test]
fn quay_05_and_open_water_never_acquire_a_ground_sheet() {
    let shore = [[-402.5, -110.], [-402.5, -100.]];
    let land = [shore[1], [-396., -100.], [-396., -110.], shore[0]];
    let deck = [
        [-427.6, -99.],
        [-411.6, -99.],
        [-411.6, -72.],
        [-427.6, -72.],
        [-427.6, -99.],
    ];
    let base = Terrain::new(Region::A).unwrap();
    // Existing visible deck dimensions, with a separate test support.
    // No implicit level outside the terrain and no claim of walkability.
    let surface = StreetSurface::build(
        &StreetInput {
            patches: &[
                patch(1, &[EdgeRef::forward(1), EdgeRef::forward(2)], 1.),
                Patch {
                    support: UPPER,
                    profile: Profile::Level { world_y: 0.355 },
                    ..patch(5, &[EdgeRef::forward(3)], 2.)
                },
            ],
            edges: &[
                boundary(1, EdgeKind::Water, &shore),
                boundary(2, EdgeKind::Limit, &land),
                boundary(3, EdgeKind::Water, &deck),
            ],
            ..Default::default()
        },
        |p| base.sample(p),
    )
    .unwrap();
    let result = draw(
        &surface,
        &[
            finish(1, Mat::Ground),
            PatchFinish {
                support: UPPER,
                owner: TopOwner::External,
                ..finish(5, Mat::Ground)
            },
        ],
    );
    let earth = &result.groups[&Mat::Ground];
    assert!(surface.point_on(UPPER, [-419.6, -85.5]).is_some());
    for xz in [[-419.6, -85.5], [-425.1, -104.5], [-402.501, -104.5]] {
        assert!(base.sample(xz).is_none());
        assert!(surface.point_on(LAND, xz).is_none());
        assert!(vertical(earth, xz).is_empty());
    }
    check_hit(&surface, LAND, earth, [-402.5, -104.5]);
}

#[test]
fn laid_kerbs_retain_world_uvs_and_the_four_sounding_tints_without_a_second_lift() {
    let city = plan::load();
    let list = outlines(&city).unwrap();
    let base = Terrain::new(Region::A).unwrap();
    for z in [286., 190., -134., -362.] {
        let kerb = list
            .iter()
            .find(|f| {
                matches!(f.source, FinishSource::Kerb { .. }) && f.xz[0][1] <= z && z <= f.xz[2][1]
            })
            .unwrap();
        let x0 = kerb.xz[0][0];
        let x1 = kerb.xz[1][0];
        let lo = kerb.xz[0][1].max(z - 1.);
        let hi = kerb.xz[2][1].min(z + 1.);
        let strip = [[x0, lo], [x1, lo], [x1, hi], [x0, hi], [x0, lo]];
        let surface = StreetSurface::build(
            &StreetInput {
                patches: &[Patch {
                    profile: Profile::Offset { rise_m: 0.25 },
                    ..patch(1, &[EdgeRef::forward(1)], 0.5)
                }],
                edges: &[boundary(1, EdgeKind::Drop, &strip)],
                ..Default::default()
            },
            |p| base.sample(p),
        )
        .unwrap();
        let result = draw(&surface, &[finish(1, Mat::Limestone)]);
        let stone = &result.groups[&Mat::Limestone];
        assert!(
            stone
                .colors
                .iter()
                .all(|c| c[0] < 0.90 && c[0] == c[1] && c[3] == 1.)
        );
        for (p, uv) in stone.positions.iter().zip(&stone.uvs) {
            assert_eq!(*uv, [p[2] / 2.4, p[0] / 2.4]);
        }
        let xz = [(x0 + x1) * 0.5, z];
        close(
            check_hit(&surface, LAND, stone, xz),
            base.sample(xz).unwrap()[0] + 0.25,
            0.001,
        );
    }
}
