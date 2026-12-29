//! A raised bank with its kerb, ramp and openings, a shore, and platforms.
//! Each rule comes with a case that must break it.
use super::super::city::{self, CityGround, CityInput, Cut, House, Shore};
use super::super::geometry::{contains, length, lerp, project, sides, sub};
use super::*;

const LIMITS: [Xz; 2] = [[-80., -40.], [80., 40.]];
const RISE: f64 = 0.25;
const RUN: f64 = 2.6625;
const RAMP: u32 = 900;
const OPEN: [EdgeKind; 4] = [
    EdgeKind::Ramp,
    EdgeKind::Drop,
    EdgeKind::Ramp,
    EdgeKind::Drop,
];
/// Low Z, the bank side, high Z and the street side.
const KERB: [EdgeKind; 4] = [
    EdgeKind::Wall,
    EdgeKind::Drop,
    EdgeKind::Wall,
    EdgeKind::Wall,
];

fn rect([x0, z0, x1, z1]: [f64; 4]) -> [Xz; 4] {
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A bank from X 5 to 12 between a kerb and two houses. It is open at both
/// ends, between the houses, and in one gap of the kerb.
struct Bank {
    houses: [[Xz; 4]; 2],
    kerbs: [[Xz; 4]; 3],
    ramp: [Xz; 4],
    rects: [[Xz; 2]; 2],
}

impl Bank {
    fn new([from, to]: [f64; 2]) -> Self {
        Self {
            houses: [rect([12., -30., 20., -20.]), rect([12., -16., 20., 30.])],
            kerbs: [
                rect([4.875, -30., 5.125, -1.5]),
                rect([4.875, 1.5, 5.125, from]),
                rect([4.875, to, 5.125, 30.]),
            ],
            ramp: [[4.875, 1.5], [4.875, -1.5], [7., -1.5], [7., 1.5]],
            rects: [[[5., -30.], [8.5, 30.]], [[8.5, -30.], [12., 30.]]],
        }
    }

    fn margin(&self, run_m: f64) -> Margin {
        let mut solids: Vec<&[Xz]> = vec![&self.ramp[..]];
        solids.extend(self.houses.iter().map(|ring| &ring[..]));
        solids.extend(self.kerbs.iter().map(|ring| &ring[..]));
        Margin::new(RISE, run_m, &self.rects, &solids).unwrap()
    }

    fn ground(&self) -> CityGround {
        let houses = [1, 2].map(|id| House {
            id,
            xz: &self.houses[id as usize - 1],
        });
        let mut cuts = vec![Cut {
            id: RAMP,
            xz: &self.ramp,
            kinds: &OPEN,
        }];
        cuts.extend(self.kerbs.iter().zip(1..).map(|(xz, id)| Cut {
            id,
            xz,
            kinds: &KERB,
        }));
        let input = CityInput {
            houses: &houses,
            cuts: &cuts,
            shore: &[],
        };
        city::divide_city(STREET, LIMITS, &input).unwrap()
    }

    /// The ramp goes up to the height that `head` has.
    fn build(&self, margin: &Margin, head: &Margin) -> Result<StreetSurface, SurfaceError> {
        let ground = self.ground();
        let ramp = CutRamp::new(&ground, RAMP, HIGH, 500).unwrap();
        let patch = ramp.patch(head, SPACING);
        let edges = ramp
            .lines()
            .each_ref()
            .map(|line| border(line.id, &line.xz, line.kind));
        let parts = StreetInput {
            patches: &[patch],
            edges: &edges,
            pads: &[],
            links: ramp.links(),
        };
        ground.with_parts(SPACING, Profile::Raised { margin }, &parts, |all| {
            StreetSurface::build(all, slope)
        })
    }
}

/// The largest rise per metre between points 0.25 m apart on the bank.
fn steepest(margin: &Margin) -> f64 {
    let mut worst = 0_f64;
    for i in 0..=28 {
        for j in 0..=240 {
            let p = [5. + 0.25 * f64::from(i), -30. + 0.25 * f64::from(j)];
            let y = margin.rise(p);
            assert!((0. ..=RISE).contains(&y));
            for q in [[p[0] + 0.25, p[1]], [p[0], p[1] + 0.25]] {
                if q[0] <= 12. && q[1] <= 30. {
                    worst = worst.max((margin.rise(q) - y).abs() / 0.25);
                }
            }
        }
    }
    worst
}

#[test]
fn a_margin_comes_down_at_every_opening_and_nowhere_else() {
    let bank = Bank::new([12., 18.]);
    let margin = bank.margin(RUN);
    let mut feet = margin.feet().to_vec();
    feet.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(
        feet,
        [
            [[5., -30.], [8.5, -30.]],
            [[5., 12.], [5., 18.]],
            [[5., 30.], [8.5, 30.]],
            [[8.5, -30.], [12., -30.]],
            [[8.5, 30.], [12., 30.]],
            [[12., -20.], [12., -16.]],
        ]
    );
    for foot in feet {
        close(margin.rise(lerp(foot[0], foot[1], 0.4)), 0., 1e-12);
    }
    // The two lanes carry on as one, so nothing ends between them.
    assert_eq!(margin.ends().len(), 8);
    assert!(margin.ends().iter().all(|p| p[0] != 8.5));
    close(margin.rise([6., 15.]), RISE / RUN, 1e-12);
    close(margin.rise([5. + RUN, 15.]), RISE, 1e-12);
    // Full height by the kerb, by the ramp and by a wall 5 mm outside.
    for p in [[5.125, 5.], [7., 0.], [12.005, 0.]] {
        assert_eq!(margin.rise(p), RISE);
    }
    // The street, the house and the ground beyond the end have none.
    for p in [[4.5, 15.], [4.875, 5.], [12.02, 0.], [8., 30.02]] {
        assert_eq!(margin.rise(p), 0.);
    }
    assert!(steepest(&margin) <= RISE / RUN + 1e-12);
    // The ramp's own length would have been too steep for a whole bank.
    assert!(steepest(&bank.margin(1.825)) > RISE / RUN + 0.04);

    let solids: [&[Xz]; 0] = [];
    for (run, lo, hi) in [
        (0., [0., 0.], [1., 1.]),
        (f64::NAN, [0., 0.], [1., 1.]),
        (1., [1., 0.], [0., 1.]),
    ] {
        let err = Margin::new(RISE, run, &[[lo, hi]], &solids).unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidProfile);
    }
}

#[test]
fn street_ramp_and_bank_meet_without_a_step() {
    // The second gap is so near the ramp that it lowers one side of the head.
    for (gap, lowered) in [([12., 18.], false), ([2.25, 8.], true)] {
        let bank = Bank::new(gap);
        let margin = bank.margin(RUN);
        assert_eq!(margin.rise([7., 1.5]) < 0.21, lowered);
        assert_eq!(margin.rise([7., -1.5]), RISE);
        let mesh = bank.build(&margin, &margin).unwrap();
        certify(&mesh);
        for x in [4.875, 7.] {
            for z in [-1.5, -0.9, 0.1, 1.5] {
                let ramp = mesh.point_on(HIGH, [x, z]).unwrap().world_y;
                close(ramp, point(&mesh, [x, z]).world_y, 1e-6);
            }
        }
        let base = |p| slope(p).unwrap()[0];
        // The kerb stands between the street and the bank at full height.
        let row = [-10., 25.].map(|z| {
            let high = point(&mesh, [5.125, z]).world_y - base([5.125, z]);
            let low = point(&mesh, [4.875, z]).world_y - base([4.875, z]);
            (high, low)
        });
        for (high, low) in row {
            close(high, RISE, 1e-3);
            close(low, 0., 1e-6);
        }
        // Every part of the four ends may be passed, both ways.
        let mut open = BTreeMap::new();
        for t in mesh.triangles() {
            for link in t.edges.iter().filter_map(|e| e.link) {
                *open.entry(link).or_insert(0) += 1;
            }
        }
        let numbers: Vec<_> = open.keys().map(|link| link.0).collect();
        assert_eq!(numbers, [500, 501, 502, 503]);
        assert_eq!(open[&LinkId(500)], open[&LinkId(501)]);
        assert_eq!(open[&LinkId(502)], open[&LinkId(503)]);

        // A ramp to a fixed height only fits where nothing lowers the bank.
        let level = Margin::new(RISE, RUN, &[[[-200.; 2], [200.; 2]]], &[]).unwrap();
        let fixed = bank.build(&margin, &level);
        if lowered {
            assert_eq!(fixed.unwrap_err().kind, ErrorKind::ConflictingHeight);
        } else {
            certify(&fixed.unwrap());
        }
    }
}

#[test]
fn a_cut_names_its_sides_and_a_ramp_needs_both_ends() {
    let bank = Bank::new([12., 18.]);
    let ground = bank.ground();
    assert_eq!(ground.walls().len(), 8);
    let kinds = |id| {
        let of = ground.cuts().iter().filter(move |side| side.house == id);
        of.map(|side| ground.line(side.boundary).unwrap().kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(RAMP), OPEN);
    // The end towards the ramp lies inside it, so nobody meets it.
    assert_eq!(kinds(1), [KERB[0], KERB[1], KERB[3]]);
    assert_eq!(kinds(3), KERB);
    for cut in [1, 77] {
        let err = CutRamp::new(&ground, cut, HIGH, 500).unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidLink);
    }

    let xz = rect([0., 0., 2., 1.]);
    let cut = |id, kinds| Cut { id, xz: &xz, kinds };
    let seam = [EdgeKind::Seam; 4];
    for (cuts, kind) in [
        (vec![cut(1, &KERB[..3])], ErrorKind::InvalidHole),
        (vec![cut(1, &seam)], ErrorKind::InvalidHole),
        (vec![cut(1, &KERB), cut(1, &KERB)], ErrorKind::DuplicateId),
    ] {
        let input = CityInput {
            cuts: &cuts,
            ..Default::default()
        };
        let err = city::divide_city(STREET, LIMITS, &input).unwrap_err();
        assert_eq!(err.kind, kind);
    }
}

/// Along the low X side, round a shed, and on. One edge is stored backwards.
fn shore() -> [Shore; 5] {
    let points = [
        [-80., -40.],
        [-80., -10.],
        [-70., -10.],
        [-70., 10.],
        [-80., 10.],
        [-80., 25.],
    ];
    [0, 1, 2, 3, 4].map(|i| Shore {
        edge: EdgeRef {
            id: 701 + i as u32,
            reverse: i == 2,
        },
        xz: [points[i], points[i + 1]],
    })
}

#[test]
fn a_shore_keeps_its_corners_and_one_owner_for_each_edge() {
    let shore = shore();
    let house = rect([-60., -20., -50., -8.]);
    let input = CityInput {
        houses: &[House { id: 1, xz: &house }],
        cuts: &[],
        shore: &shore,
    };
    let ground = city::divide_city(STREET, LIMITS, &input).unwrap();
    let area: f64 = ground.areas().iter().map(|a| a.area_m2).sum();
    close(area, 160. * 80. - 10. * 20. - 10. * 12., 1e-6);
    assert!(ground.lines().iter().all(|line| line.id >= city::LIMIT_ID));
    for line in ground.lines().iter().filter(|l| l.kind == EdgeKind::Limit) {
        // Its own limit on this side is only what the shore leaves.
        let low = line
            .xz
            .windows(2)
            .filter(|w| w.iter().all(|p| p[0] == -80.));
        assert!(low.flatten().all(|p| p[1] >= 25.));
    }
    let own = shore.map(|edge| {
        let [a, b] = edge.xz;
        if edge.edge.reverse { [b, a] } else { [a, b] }
    });
    let edges: Vec<_> = shore
        .iter()
        .zip(&own)
        .map(|(edge, xz)| border(edge.edge.id, xz, EdgeKind::Water))
        .collect();
    let parts = StreetInput {
        edges: &edges,
        ..Default::default()
    };
    // The builder refuses an edge with no owner, two owners or a loose end.
    let mesh = ground
        .with_parts(SPACING, Profile::Ground, &parts, |all| {
            StreetSurface::build(all, slope)
        })
        .unwrap();
    certify(&mesh);
    for edge in &shore {
        let chain = mesh.boundary(STREET, edge.edge.id).unwrap();
        assert!(chain.parts.iter().all(|part| part.segment == 0));
    }
    assert!(mesh.point_on(STREET, [-75., 0.]).is_none());
    assert!(mesh.point_on(STREET, [-69.9, 0.]).is_some());
    assert!(mesh.point_on(STREET, [-80., 0.]).is_none());
    assert!(mesh.point_on(STREET, [-80., -20.]).is_some());

    let refuse = |change: &dyn Fn(&mut Vec<Shore>), house: &[Xz]| {
        let mut row = shore.to_vec();
        change(&mut row);
        let input = CityInput {
            houses: &[House { id: 1, xz: house }],
            cuts: &[],
            shore: &row,
        };
        city::divide_city(STREET, LIMITS, &input).unwrap_err().kind
    };
    let gap = refuse(&|row| row[1].xz[0] = [-80., -11.], &house);
    assert_eq!(gap, ErrorKind::InvalidBoundary);
    let inland = refuse(&|row| row.truncate(2), &house);
    assert_eq!(inland, ErrorKind::InvalidBoundary);
    let taken = refuse(&|row| row[0].edge.id = city::SEAM_ID, &house);
    assert_eq!(taken, ErrorKind::DuplicateId);
    let twice = refuse(&|row| row[0].edge.id = 702, &house);
    assert_eq!(twice, ErrorKind::DuplicateId);
    // A house in the shed, and one with a wall through its back.
    for bad in [[-78., -5., -72., 5.], [-75., -5., -60., 5.]] {
        assert_eq!(refuse(&|_| (), &rect(bad)), ErrorKind::InvalidHole);
    }
}

const HILL: [f64; 2] = [0.1, -0.01];

fn hill([x, z]: Xz) -> Option<[f64; 3]> {
    Some([5. + HILL[0] * x + HILL[1] * z, HILL[0], HILL[1]])
}

/// The steepest triangle within a distance of an outline, and of those that
/// touch one of its corners.
fn steepest_near(mesh: &StreetSurface, outline: &[Xz], reach: f64) -> [f64; 2] {
    steepest_where(mesh, &[outline], reach, |_| true)
}

/// The same around several outlines, for the triangles with their middle in
/// one place.
fn steepest_where(
    mesh: &StreetSurface,
    outlines: &[&[Xz]],
    reach: f64,
    place: impl Fn(Xz) -> bool,
) -> [f64; 2] {
    let mut worst = [0_f64; 2];
    for (i, t) in mesh.triangles().iter().enumerate() {
        let p = t.corners.map(|k| {
            let [x, _, z] = mesh.vertices()[k as usize].map(f64::from);
            [x, z]
        });
        let at = [0, 1].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.);
        let near = outlines.iter().any(|outline| {
            contains(at, outline) || sides(outline).any(|(a, b)| project(at, a, b).1 < reach)
        });
        if near && place(at) {
            let hit = mesh.hit_on(i as u32, at).unwrap();
            let corner = outlines.iter().any(|o| p.iter().any(|q| o.contains(q)));
            let worst = &mut worst[usize::from(corner)];
            *worst = worst.max(length(hit.gradient));
        }
    }
    worst
}

#[test]
fn a_platform_is_level_and_the_ground_reaches_it_gently() {
    let platform = Platform {
        lo: [5.5, -1.5],
        hi: [14.5, 7.5],
        drop_m: 0.,
        reach_m: 8.,
    };
    let outline = platform.outline();
    let height = |p| hill(p).map(|h| h[0]);
    let world_y = platform.world_y(height).unwrap();
    close(world_y, 5.97, 1e-12);
    let pad = |blend_m| Pad {
        id: 1,
        support: STREET,
        xz: &outline,
        world_y,
        blend_m,
    };
    let ground = divide(LIMITS, &[]);
    let moved = |p| {
        let [y, gx, gz] = hill(p)?;
        Some([y + platform.shift_between(&[], p, height)?, gx, gz])
    };
    let mesh = paved(&ground, &[pad(0.)], |all| StreetSurface::build(all, moved)).unwrap();
    certify(&mesh);
    for v in mesh.vertices() {
        let p = [f64::from(v[0]), f64::from(v[2])];
        let within = (0..2).all(|k| platform.lo[k] <= p[k] && p[k] <= platform.hi[k]);
        if within {
            assert_eq!(v[1], world_y as f32);
        }
        // Eight metres out the hill is as before.
        if sides(&outline).all(|(a, b)| project(p, a, b).1 >= 8.) && !within {
            close(f64::from(v[1]), height(p).unwrap(), 2e-6);
        }
    }
    // A gentle blend of the pad alone gives the same ground.
    let same = paved(&ground, &[pad(8.)], |all| {
        StreetSurface::build_with(&Alone, all, &[], hill)
    })
    .unwrap();
    assert_eq!(same.triangles(), mesh.triangles());
    for (a, b) in same.vertices().iter().zip(mesh.vertices()) {
        close(f64::from(a[1]), f64::from(b[1]), 2e-6);
    }
    // The difference at a corner over the reach, on top of the hill itself.
    let limit = length(HILL) + (0.45 + 0.045) / 8.;
    let [gentle, corner] = steepest_near(&mesh, &outline, 8.);
    assert!(gentle < limit + 0.01, "{gentle} against {limit}");
    // One triangle by a corner takes in the turn between two sides.
    assert!(corner < limit + 0.025, "{corner} against {limit}");
    // The blend of an ordinary pad is much steeper far out.
    let blended = paved(&ground, &[pad(8.)], |all| StreetSurface::build(all, hill)).unwrap();
    let [steep, _] = steepest_near(&blended, &outline, 8.);
    assert!(steep > limit + 0.04, "{steep} against {limit}");
}

/// The plate is on the street below a wall. Its blend goes on along that street,
/// but the street above the wall keeps its height, also at the very face of it.
#[test]
fn a_blend_ends_at_a_wall_in_its_way() {
    let wall = rect([16., -12., 16.5, 12.]);
    let plate = rect([10., -2., 14., 2.]);
    let cuts = [Cut {
        id: 1,
        xz: &wall,
        kinds: &[EdgeKind::Wall; 4],
    }];
    let input = CityInput {
        cuts: &cuts,
        ..Default::default()
    };
    let ground = city::divide_city(STREET, LIMITS, &input).unwrap();
    let height = |p| hill(p).map(|h| h[0]);
    let platform = Platform {
        lo: plate[0],
        hi: plate[2],
        drop_m: 0.5,
        reach_m: 8.,
    };
    let pad = Pad {
        id: 1,
        support: STREET,
        xz: &plate,
        world_y: platform.world_y(height).unwrap(),
        blend_m: 8.,
    };
    // How far the ground has moved: above the wall, and below it.
    let moved = |walls: &[[Xz; 4]]| {
        let mesh = paved(&ground, &[pad], |all| {
            StreetSurface::build_with(&Alone, all, walls, hill)
        });
        let mesh = mesh.unwrap();
        certify(&mesh);
        let mut most = [0_f64; 2];
        for v in mesh.vertices() {
            let p = [f64::from(v[0]), f64::from(v[2])];
            let by = f64::from(v[1]) - height(p).unwrap();
            // The plain formula says the same everywhere.
            let shift = platform.shift_between(walls, p, height).unwrap();
            close(by, shift, 1e-5);
            if (-2.0..=2.0).contains(&p[1]) {
                let side = usize::from(p[0] < 16.25);
                most[side] = most[side].max(by.abs());
            }
        }
        most
    };
    let [above, below] = moved(&[wall]);
    assert!(above < 1e-5 && below > 0.4, "{above} {below}");
    // Control: without the wall it goes on through.
    let [above, _] = moved(&[]);
    assert!(above > 0.2, "{above}");
}

/// The last part first, as threads may well do it.
struct Backwards;

impl Crew for Backwards {
    fn each<T: Send>(&self, count: usize, part: impl Fn(usize) -> T + Sync) -> Vec<T> {
        let mut found: Vec<T> = (0..count).rev().map(part).collect();
        found.reverse();
        found
    }
}

#[test]
fn a_crew_gives_the_same_ground_in_any_order() {
    let (ring, plate) = (rect([-20., -10., 20., 12.]), rect([24., -2., 28., 2.]));
    let ground = divide(LIMITS, &[House { id: 1, xz: &ring }]);
    let pad = Pad {
        id: 1,
        support: STREET,
        xz: &plate,
        world_y: hill([26., 0.]).unwrap()[0] + 0.3,
        blend_m: 3.,
    };
    let [alone, shared] = [false, true].map(|shared| {
        let mesh = paved(&ground, &[pad], |all| {
            assert!(all.patches.len() > 1, "one patch has no order");
            if shared {
                StreetSurface::build_with(&Backwards, all, &[], hill)
            } else {
                StreetSurface::build_with(&Alone, all, &[], hill)
            }
        });
        mesh.unwrap()
    });
    assert_eq!(alone.vertices(), shared.vertices());
    assert_eq!(alone.triangles(), shared.triangles());
    assert_eq!(alone.stats(), shared.stats());
}

#[test]
fn a_way_along_a_wall_or_out_from_it_does_not_go_through_it() {
    let wall = rect([0., 0., 10., 0.5]);
    for (from, to, through) in [
        ([5., -1.], [5., 2.], true),
        ([5., 0.], [5., 2.], true),
        ([5., 2.], [5., 0.5], false),
        ([5., 0.], [5., -2.], false),
        ([1., 0.5], [9., 0.5], false),
        ([1., 0.], [9., 0.], false),
        ([1., -1.], [9., -1.], false),
        ([9., 1.], [10.5, -0.5], true),
        ([10., 1.], [11.5, -0.5], false),
        // The rounding of a corner to f32 is not a way in.
        ([1., 0.500_01], [9., 0.499_99], false),
    ] {
        assert_eq!(goes_through(&wall, from, to), through, "{from:?} {to:?}");
        assert_eq!(goes_through(&wall, to, from), through, "{to:?} {from:?}");
    }
}

/// It comes to the same, to the last bit, as to ask every pad.
#[test]
fn a_pad_out_of_reach_has_no_say_in_a_height() {
    use build::{Bounds, Plan};
    let outline = |[x, z]: Xz| {
        [
            [x, z],
            [x + 1.4, z + 0.3],
            [x + 1.1, z + 1.7],
            [x - 0.3, z + 1.4],
        ]
    };
    let outlines = [[0., 0.], [2.5, 0.4], [-4., 3.], [5., -6.]].map(outline);
    let pads: Vec<_> = (1..)
        .zip(&outlines)
        .zip([0., 3., 8., 5.])
        .map(|((id, xz), blend_m)| Pad {
            id,
            support: STREET,
            xz,
            world_y: hill(xz[0]).unwrap()[0] + 0.1 * f64::from(id),
            blend_m,
        })
        .collect();
    let plan = |all: bool, gentle: bool| Plan {
        patch: ground(1, &ONE, 1.),
        rings: Vec::new(),
        pads: pads
            .iter()
            .map(|&pad| {
                let everywhere = Bounds {
                    min: [f64::NEG_INFINITY; 2],
                    max: [f64::INFINITY; 2],
                };
                (if all { everywhere } else { Bounds::of(pad.xz) }, pad)
            })
            .collect(),
        walls: vec![rect([1.6, -3., 2., 6.])],
        bounds: Bounds::of(&OUTER),
        gentle,
    };

    let mut points: Vec<Xz> = (0..90)
        .flat_map(|i| (0..90).map(move |j| [i, j].map(|v| f64::from(v) * 0.37 - 16.)))
        .collect();
    // Right where a blend ends, and beside the edge of a pad that has none.
    for pad in &pads {
        let ends = [pad.blend_m, fill::NEAR, 0.];
        for (corner, end) in pad.xz.iter().flat_map(|p| ends.map(|end| (p, end))) {
            for over in [-2e-6, -1e-9, 0., 1e-9, 9e-7, 2e-6, 3e-5] {
                let away = end + over;
                let [x, z] = *corner;
                points.extend([[x + away, z], [x - away, z], [x, z + away], [x, z - away]]);
            }
        }
    }
    for gentle in [false, true] {
        let (near, all) = (plan(false, gentle), plan(true, gentle));
        let mut moved = 0;
        for &p in &points {
            let [near, all] = [&near, &all].map(|plan| plan.height(p, hill(p), &hill).unwrap());
            assert_eq!(near.to_bits(), all.to_bits(), "{p:?} {gentle}");
            moved += usize::from(all != hill(p).unwrap()[0]);
        }
        assert!((1_000..points.len() - 1_000).contains(&moved), "{moved}");
    }
}

#[test]
fn a_gentle_blend_does_not_double_the_slope_by_a_door() {
    let ground = divide(LIMITS, &[]);
    let plates = [rect([20., 0., 21.25, 1.5]), rect([22.25, 0., 23.5, 1.5])];
    let pad = |i: usize| Pad {
        id: i as u32 + 1,
        support: STREET,
        xz: &plates[i],
        world_y: hill(lerp(plates[i][0], plates[i][2], 0.5)).unwrap()[0],
        blend_m: 3.,
    };
    let gentle = |pads: &[Pad<'_>]| {
        let mesh = paved(&ground, pads, |all| {
            StreetSurface::build_with(&Alone, all, &[], hill)
        });
        mesh.unwrap()
    };
    // The step at a corner over the blend, on top of the hill itself.
    let limit = length(HILL) + (0.0625 + 0.0075) / 3.;
    let one = gentle(&[pad(0)]);
    certify(&one);
    let [side, corner] = steepest_near(&one, &plates[0], 3.);
    let worst = side.max(corner);
    assert!(worst < limit + 0.005, "{worst} against {limit}");
    let ordinary = paved(&ground, &[pad(0)], |all| StreetSurface::build(all, hill));
    let [steep, _] = steepest_near(&ordinary.unwrap(), &plates[0], 3.);
    assert!(steep > limit + 0.06, "{steep} against {limit}");

    // Two blends that reach over each other's plate leave both level.
    let both = gentle(&[pad(0), pad(1)]);
    certify(&both);
    let outlines: [&[Xz]; 2] = [&plates[0], &plates[1]];
    let between = |q: Xz| plates[0][2][0] < q[0] && q[0] < plates[1][0][0];
    let [side, corner] = steepest_where(&both, &outlines, 3., |q| !between(q));
    assert!(side < limit + 0.005, "{side} against {limit}");
    assert!(corner < limit + 0.01, "{corner} against {limit}");
    // The plates are one metre apart and as high as the hill at their own
    // middles. The street between them has that metre to make up the whole
    // difference, so it cannot be flatter than a straight line across. It is
    // no steeper either.
    let across = pad(1).world_y - pad(0).world_y;
    let [side, corner] = steepest_where(&both, &outlines, 3., between);
    let worst = side.max(corner);
    assert!(worst > across - 1e-3, "{worst} against {across}");
    assert!(worst < across + 0.005, "{worst} against {across}");
    // The ordinary blends are too steep where there is room enough.
    let ordinary = paved(&ground, &[pad(0), pad(1)], |all| {
        StreetSurface::build(all, hill)
    });
    let [steep, _] = steepest_where(&ordinary.unwrap(), &outlines, 3., |q| !between(q));
    assert!(steep > limit + 0.06, "{steep} against {limit}");
    for (i, plate) in plates.iter().enumerate() {
        for q in plate {
            let [x, z] = q.map(|v| v as f32);
            let mut all = both.vertices().iter();
            let corner = all.find(|v| (v[0], v[2]) == (x, z)).unwrap();
            assert_eq!(corner[1], pad(i).world_y as f32);
        }
    }
}

#[test]
fn a_corner_beside_a_seam_has_a_station_opposite() {
    let ground = divide(LIMITS, &[]);
    let far = |line: &city::Line| length(sub(line.xz[1], line.xz[0]));
    let seam = ground
        .lines()
        .iter()
        .filter(|line| line.kind == EdgeKind::Seam && line.xz.len() == 2)
        .max_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap();
    let [a, b] = [seam.xz[0], seam.xz[1]];
    let t = sub(b, a).map(|v| v / far(seam));
    // A diamond whose corner stops 60 mm from the line.
    let foot = lerp(a, b, 0.43);
    let at = |along: f64, out: f64| {
        [
            foot[0] + t[0] * along - t[1] * out,
            foot[1] + t[1] * along + t[0] * out,
        ]
    };
    let diamond = [at(0., 0.06), at(2., 2.06), at(0., 4.06), at(-2., 2.06)];
    let pad = Pad {
        id: 1,
        support: STREET,
        xz: &diamond,
        world_y: slope(diamond[0]).unwrap()[0],
        blend_m: 0.,
    };
    let mesh = paved(&ground, &[pad], |all| StreetSurface::build(all, slope)).unwrap();
    certify(&mesh);
    let chain = mesh.boundary(STREET, seam.id).unwrap();
    let gap = chain
        .corners
        .iter()
        .map(|&i| {
            let [x, _, z] = mesh.vertices()[i as usize].map(f64::from);
            length(sub([x, z], foot))
        })
        .fold(f64::INFINITY, f64::min);
    assert!(gap < 1e-4, "the nearest station is {gap} m away");
}
