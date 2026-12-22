use super::*;
use city::{
    OpeningKind,
    home_doors::{Builder, tests::threshold},
    street_ground::SPACING_M,
};
use std::collections::BTreeMap;
use street::{Boundary, EdgeKind, EdgeRef, Profile, StreetInput, StreetSurface};

/// Use the actual door choice and hash from the unlifted building, before
/// the public API receives its copy of the opening. No substitute nav graph.
pub(super) static CUTS: LazyLock<BTreeMap<usize, StreetDoor>> = LazyLock::new(|| {
    let profile = city::cut_margin_profile(&CITY);
    let edges = city::door_edges();
    let mut homes = Builder::new(Some(&NAV));
    let mut by_node = BTreeMap::new();
    for b in &CITY.buildings {
        let (base, eave) = city::building_verticals(b);
        let edge = edges.get(&b.id).copied().filter(|_| base <= 0.1);
        let mut cuts = city::plan_facade_openings(b, edge, base, eave);
        homes.mark(b, &mut cuts, &profile);
        let Some(edge) = edge else { continue };
        let Some(cut) = cuts[edge]
            .iter()
            .find(|c| matches!(c.kind, OpeningKind::Door | OpeningKind::HomeDoor))
        else {
            continue;
        };
        let address = NAV.door(&b.id).unwrap();
        assert_eq!(edge, address.edge);
        assert_eq!(cut.hash, city::stable_hash(&b.id));
        let home = cut.kind == OpeningKind::HomeDoor;
        use bevy::prelude::Vec2;
        let a = Vec2::from_array(b.polygon[edge]);
        let next = Vec2::from_array(b.polygon[(edge + 1) % b.polygon.len()]);
        let dir = (next - a).normalize();
        let out = Vec2::new(dir.y, -dir.x) * city::plan::signed_area(&b.polygon).signum();
        let sample = a + dir * cut.along + out * 0.3;
        let local_rise = profile.ground_lift(sample.x, sample.y);
        let d = StreetDoor {
            edge,
            along: cut.along,
            bottom: cut.min_y(),
            width: cut.width,
            height: cut.height,
            local_rise,
            home,
            minimum: [1.45, 0.],
        };
        assert!(by_node.insert(address.node, d).is_none());
    }
    by_node
});

fn trial(
    id: &str,
    datum: Datum,
    minimum: Option<[f64; 2]>,
    limits: TrialLimits,
    sample: impl FnMut(Xz) -> Option<[f64; 3]>,
) -> Result<FoundationPlan, FoundationError> {
    let b = building(id);
    let (base, eave) = city::building_verticals(b);
    let node = NAV.door(id).unwrap().node;
    let mut d = CUTS[&node];
    if matches!(node, 1032 | 1046 | 1806) {
        d.minimum = [1.60, 1.20];
    }
    if let Some(size) = minimum {
        d.minimum = size;
    }
    let approaches: Vec<_> = NAV.adjacency()[node]
        .iter()
        .map(|edge| Approach {
            target: stop(edge.to),
            way: Way::Street,
            local_rise: 0.,
        })
        .collect();
    let a = Access {
        stop: Some(stop(node)),
        approaches: &approaches,
        ..entrance(d)
    };
    let walls: Vec<_> = (0..b.polygon.len())
        .map(|i| Wall::Ground {
            boundary: BoundaryKey {
                support: ROAD,
                id: i as u32 + 10,
            },
            solid: HOUSE,
            max_local_y: 1.,
        })
        .collect();
    plan(
        &HouseInput {
            building: id,
            polygon: &b.polygon,
            shell: [base, eave],
            datum,
            walls: &walls,
            accesses: &[a],
            limits,
            ..house()
        },
        sample,
    )
}

fn address(id: &str, datum: Datum, sample: impl FnMut(Xz) -> Option<[f64; 3]>) -> FoundationPlan {
    trial(id, datum, None, TrialLimits::default(), sample).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_real_988_moving_leaves_keep_local_height_and_hinge_at_plus_eleven_centimetres() {
    let mut active = 0;
    let mut raised = 0;
    assert_eq!(NAV.doors().len(), 1101);
    for a in NAV.doors() {
        let Some(d) = CUTS.get(&a.node).filter(|d| d.home) else {
            continue;
        };
        let old = threshold(a.node);
        let p = address(&a.building, Datum::Door(1), flat(0.11));
        let pad = &p.pads[0];
        let seat = pad.door.unwrap();
        assert_eq!(
            seat.center,
            [f64::from(old.sill.x), f64::from(old.sill.z)],
            "{}",
            a.building
        );
        assert_eq!(seat.sill_y, 0.11 + f64::from(old.sill.y));
        assert_eq!(seat.clear_height, f64::from(old.height));
        assert_eq!(seat.opening.edge, a.edge);
        assert_eq!(seat.opening.along, d.along);
        close(seat.out[0], f64::from(old.out.x), 3e-7);
        close(seat.out[1], f64::from(old.out.z), 3e-7);
        assert_eq!(pad.stop, Some(stop(a.node)));
        let shifted = city::home_doors::Threshold {
            sill: old.sill + bevy::prelude::Vec3::Y * 0.11,
            ..old
        };
        for swing in [0., 0.5, 1.] {
            let (before, after) = (old.pose(swing), shifted.pose(swing));
            assert_eq!(before.rotation, after.rotation);
            assert_eq!(before.scale, after.scale);
            assert_eq!(before.translation.x, after.translation.x);
            assert_eq!(before.translation.z, after.translation.z);
            close(
                f64::from(after.translation.y - before.translation.y),
                0.11,
                1e-6,
            );
        }
        active += 1;
        raised += usize::from(d.local_rise > 0.1);
    }
    assert_eq!(active, 988);
    assert_eq!(raised, 18);
    assert_eq!(CUTS.values().filter(|d| d.local_rise == 0.25).count(), 22);
    for special in [679, 3497, 721, 642, 639, 635, 636] {
        assert!(!CUTS.get(&special).is_some_and(|d| d.home));
    }
    assert_eq!(
        city::building_verticals(building("named_old_sluice")),
        (0., 12.5)
    );
    assert_eq!(city::building_verticals(building("named_copp_shop")).0, 6.3);
}

#[test]
fn cartway_fronts_rear_row_and_street_corners_keep_plan_order_on_all_three_profiles() {
    let mut row: Vec<_> = (82..=92).map(|i| format!("omb_f{i:04}")).collect();
    row.extend(
        [
            "omb_i0177",
            "omb_i0380",
            "omb_i0228",
            "omb_i0550",
            "omb_f0365",
        ]
        .map(str::to_owned),
    );
    for (index, profile) in PROFILES.into_iter().enumerate() {
        let terrain = Terrain::new(profile).unwrap();
        for id in &row {
            let b = building(id);
            let p = address(id, Datum::Door(1), |q| terrain.sample(q));
            let pad = &p.pads[0];
            assert_eq!(p.boundaries.len(), b.polygon.len());
            for (i, line) in p.boundaries.iter().enumerate() {
                assert_eq!(line.edge, Some(i));
                assert_eq!(line.xz[0], b.polygon[i].map(f64::from));
                assert_eq!(
                    *line.xz.last().unwrap(),
                    b.polygon[(i + 1) % b.polygon.len()].map(f64::from)
                );
                assert_eq!(line.raw_y.as_ref().unwrap().len(), line.xz.len());
                for (&q, &y) in line.xz.iter().zip(line.raw_y.as_ref().unwrap()) {
                    assert_eq!(y, terrain.sample(q).unwrap()[0]);
                }
            }
            let node = pad.stop.unwrap().node;
            assert_eq!(node, NAV.door(id).unwrap().node);
            let (expected, approaches): ([f64; 3], &[usize]) = match node {
                1032 => ([0., 1.591646681, 2.080295874], &[4580, 8353]),
                1046 => ([0., 2.8, 4.05], &[4602, 8362, 8363]),
                _ => continue,
            };
            close(p.datum_y, expected[index], 2e-6);
            let seat = pad.door.unwrap();
            assert_eq!(seat.opening.edge, 2);
            assert_eq!(pad.approaches.len(), approaches.len());
            for &target in approaches {
                assert!(pad.approaches.iter().any(|a| a.target == stop(target)));
            }
            close(
                geometry::len(geometry::sub(pad.outline[1], pad.outline[0])),
                1.6,
                1e-9,
            );
            let depth = geometry::len(geometry::sub(pad.outline[3], pad.outline[0]));
            if node == 1032 {
                close(depth, 1.21081, 0.0001);
            } else {
                close(depth, 1.2, 1e-9);
            }
        }
    }
}

/// Small cut-out around a single real house. Preserve all corners, with an
/// actual hole for the house and a sloping patch right up to each wall.
fn street_around(p: &FoundationPlan, terrain: Terrain) -> StreetSurface {
    surround(p, 0.65, |input| {
        StreetSurface::build(input, |q| terrain.sample(q))
    })
    .unwrap_or_else(|e| panic!("{} {e}", p.building))
}

/// The same cut-out by the builder and with the spacing of the whole city.
pub(super) fn try_street(
    p: &FoundationPlan,
    sample: impl Fn(Xz) -> Option<[f64; 3]>,
) -> Result<StreetSurface, street::SurfaceError> {
    surround(p, SPACING_M, |input| {
        StreetSurface::build_gentle(input, sample)
    })
}

fn surround(
    p: &FoundationPlan,
    spacing_m: f64,
    build: impl FnOnce(&StreetInput<'_>) -> Result<StreetSurface, street::SurfaceError>,
) -> Result<StreetSurface, street::SurfaceError> {
    let (mut x0, mut x1, mut z0, mut z1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for &[x, z] in p.boundaries.iter().flat_map(|w| &w.xz) {
        x0 = x0.min(x - 4.);
        x1 = x1.max(x + 4.);
        z0 = z0.min(z - 4.);
        z1 = z1.max(z + 4.);
    }
    let rim = [[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]];
    let mut edges = vec![Boundary {
        id: 1,
        kind: EdgeKind::Limit,
        xz: &rim,
    }];
    let mut hole = Vec::new();
    for line in &p.boundaries {
        edges.push(Boundary {
            id: line.key.id,
            kind: EdgeKind::Wall,
            xz: &line.xz,
        });
        hole.push(EdgeRef::forward(line.key.id));
    }
    let pads: Vec<_> = p.pads.iter().map(locked).collect();
    let outer = [EdgeRef::forward(1)];
    build(&StreetInput {
        edges: &edges,
        pads: &pads,
        links: &[],
        patches: &[street::Patch {
            holes: &[hole.as_slice()],
            spacing_m,
            ..patch(9, ROAD, &outer, Profile::Ground)
        }],
    })
}

#[test]
fn actual_1032_and_1046_share_every_wall_corner_and_leave_no_plinth_in_the_street() {
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        for id in ["omb_f0082", "omb_f0087"] {
            let p = address(id, Datum::Door(1), |q| terrain.sample(q));
            let s = street_around(&p, terrain);
            let f = finish(&p, &s, &[]).unwrap_or_else(|e| panic!("{profile:?} {e}"));
            assert_eq!(f.seats.len(), 1);
            let pad = &p.pads[0];
            let [x, z] = pad.stop.unwrap().xz;
            for dx in [-0.352, 0., 0.352] {
                for dz in [-0.352, 0., 0.352] {
                    let hit = s.point_on(ROAD, [x + dx, z + dz]).unwrap();
                    assert_eq!(hit.world_y, f64::from(pad.world_y as f32));
                    assert_eq!(hit.gradient, [0., 0.]);
                }
            }
            for w in &p.boundaries {
                let c = s.boundary(ROAD, w.key.id).unwrap();
                let faces: Vec<_> = f.faces.iter().filter(|v| v.key == w.key).collect();
                assert_eq!(faces.len(), c.parts.len());
                assert!(faces.len() > w.xz.len() - 1);
                for (face, ij) in faces.iter().zip(c.corners.windows(2)) {
                    assert_eq!(
                        face.foot,
                        [s.vertices()[ij[0] as usize], s.vertices()[ij[1] as usize]]
                    );
                    // At 1041 even a small proud skirt could steal clearance.
                    for (toe, head) in face.foot.into_iter().zip(face.join) {
                        assert_eq!([toe[0], toe[2]], [head[0], head[2]]);
                    }
                }
            }
            if profile == GroundProfile::Flat {
                assert_eq!(f.faces.iter().flat_map(Face::triangles).count(), 0);
            } else if id == "omb_f0082" {
                assert!(f.seats[0].lowest_y < pad.world_y as f32 - 0.30);
                assert!(f.seats[0].highest_y > pad.world_y as f32 + 0.30);
            }
        }
    }
}

#[test]
fn near_1041_a_graph_edge_can_be_clear_at_both_ends_yet_cut_the_corner_halfway() {
    let b = building("omb_f0082");
    let outline: Vec<_> = b.polygon.iter().map(|p| p.map(f64::from)).collect();
    let (u, v) = (outline[2], outline[3]);
    let dx = v[0] - u[0];
    let dz = v[1] - u[1];
    let (p, q) = (NAV.node_xz(1041), NAV.node_xz(1040));
    let distance =
        (dz * (p[0] - v[0]) - dx * (p[1] - v[1]) - 0.352 * (dx.abs() + dz.abs())) / dx.hypot(dz);
    close(distance, 0.01121589, 1e-7);
    let at = |[x, z]: Xz| {
        geometry::overlaps(
            &outline,
            &[
                [x - 0.352, z - 0.352],
                [x + 0.352, z - 0.352],
                [x + 0.352, z + 0.352],
                [x - 0.352, z + 0.352],
            ],
        )
    };
    assert!(!at(p) && !at(q));
    assert!(at([(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5]));
    let m = [-323.375, -98.375];
    // These are axis-parallel legs, so the complete sweep is one rectangle.
    for (a, b) in [(p, m), (m, p), (m, q), (q, m)] {
        let [x, z] = [a[0].min(b[0]) - 0.352, a[1].min(b[1]) - 0.352];
        let [x1, z1] = [a[0].max(b[0]) + 0.352, a[1].max(b[1]) + 0.352];
        assert!(!geometry::overlaps(
            &outline,
            &[[x, z], [x, z1], [x1, z1], [x1, z]]
        ));
    }
    for (a, b) in [(1032, 8353), (8353, 1041), (1041, 1040)] {
        assert!(NAV.adjacency()[a].iter().any(|e| e.to == b));
        assert!(NAV.adjacency()[b].iter().any(|e| e.to == a));
    }
}

#[test]
fn the_1046_control_also_has_a_baseline_corner_collision_on_1053_to_1054() {
    let b = building("omb_f0087");
    let outline: Vec<_> = b.polygon.iter().map(|p| p.map(f64::from)).collect();
    let a = NAV.node_xz(1053);
    let b = NAV.node_xz(1054);
    let mid = [-284.375, -96.125];
    // Choose a point strictly within the intersection, not a tangent.
    let hit = (1..20).any(|i| {
        let q = geometry::lerp(a, b, f64::from(i) / 20.);
        geometry::overlaps(&outline, &geometry::body(q))
    });
    assert!(hit);
    for (a, b) in [(a, mid), (mid, b), (b, mid), (mid, a)] {
        let [lo, hi] = [
            [a[0].min(b[0]), a[1].min(b[1])],
            [a[0].max(b[0]), a[1].max(b[1])],
        ];
        let [x, z] = geometry::body(lo)[0];
        let [u, v] = geometry::body(hi)[2];
        assert!(!geometry::overlaps(
            &outline,
            &[[x, z], [u, z], [u, v], [x, v]]
        ));
    }
}

fn pilot_limits() -> TrialLimits {
    TrialLimits {
        wall: Some([-0.9, 0.3]),
        pad_change: Some(0.10),
        street_grade: Some(0.12),
        ramp_grade: None,
    }
}

#[test]
fn pilot_datum_is_not_silently_adjusted_and_the_broader_landing_costs_headroom() {
    let a = Terrain::new(GroundProfile::A).unwrap();
    let b = Terrain::new(GroundProfile::B).unwrap();
    for (width, upper, shortfall) in [(1.45, 1.645368, 0.297326), (1.60, 1.640624, 0.306326)] {
        let attempt = |datum, t: Terrain| {
            trial(
                "omb_f0082",
                datum,
                Some([width, 1.2]),
                pilot_limits(),
                |q| t.sample(q),
            )
        };
        let raw = attempt(Datum::Door(1), a).unwrap_err();
        assert_eq!(raw.fault, Fault::ConflictingLevel);
        close(raw.comparison.unwrap()[1], 1.591647, 2e-6);
        let pilot = attempt(Datum::Fixed(1.64), a).unwrap();
        let range = pilot.range.unwrap();
        close(range.lower.y, 1.636111, 0.00005);
        close(range.upper.y, upper, 0.00005);
        assert!(matches!(range.lower.source, LimitSource::Wall(_)));
        assert_eq!(range.upper.source, LimitSource::Pad(1));
        assert_eq!(pilot.datum_y, 1.64);
        let final_surface = street_around(&pilot, a);
        let f = finish(&pilot, &final_surface, &[]).unwrap();
        assert!(f.seats[0].highest_y < 1.94);
        let e = attempt(Datum::Door(1), b).unwrap_err();
        assert_eq!(e.fault, Fault::ConflictingLevel);
        let rejected = e.range.unwrap();
        close(rejected.lower.y - rejected.upper.y, shortfall, 0.00005);
        assert_eq!(
            rejected.upper.source,
            LimitSource::Approach {
                access: 1,
                node: 8353
            }
        );
        let control = trial(
            "omb_f0087",
            Datum::Door(1),
            Some([width, 1.2]),
            pilot_limits(),
            |q| b.sample(q),
        )
        .unwrap();
        close(control.datum_y, 4.05, 1e-8);
    }
}

#[test]
fn two_neighbours_of_1043_can_rule_out_every_level_even_without_a_wall_limit() {
    let a = Terrain::new(GroundProfile::A).unwrap();
    let b = Terrain::new(GroundProfile::B).unwrap();
    let rear =
        |t: Terrain, limits| trial("omb_f0085", Datum::Door(1), None, limits, |q| t.sample(q));
    let just_street = TrialLimits {
        street_grade: Some(0.12),
        ..Default::default()
    };
    assert!(rear(a, just_street).is_ok());
    let e = rear(b, just_street).unwrap_err();
    assert_eq!(e.fault, Fault::ConflictingLevel);
    let r = e.range.unwrap();
    assert_eq!(
        r.lower.source,
        LimitSource::Approach {
            access: 1,
            node: 1045
        }
    );
    assert_eq!(
        r.upper.source,
        LimitSource::Approach {
            access: 1,
            node: 8359
        }
    );
    close(r.lower.y - r.upper.y, 0.021234, 0.00005);
    for (t, gap) in [(a, 0.016445), (b, 0.307760)] {
        let e = rear(t, pilot_limits()).unwrap_err();
        let r = e.range.unwrap();
        close(r.lower.y - r.upper.y, gap, 0.00005);
    }
}

#[test]
fn a_concave_house_and_a_mortared_door_are_not_resolved_by_an_average() {
    for (profile, gaunt, chapel) in [
        (GroundProfile::A, 5.104253, 1.269316),
        (GroundProfile::B, 5.185421, 4.743117),
    ] {
        let terrain = Terrain::new(profile).unwrap();
        for (id, span) in [
            ("named_gaunt_house", gaunt),
            ("named_ilvane_chapel", chapel),
        ] {
            let b = building(id);
            let d = NAV.door(id).unwrap();
            let datum = Datum::At(NAV.node_xz(d.node));
            let (base, eave) = city::building_verticals(b);
            let walls: Vec<_> = (0..b.polygon.len())
                .map(|i| Wall::Ground {
                    boundary: BoundaryKey {
                        support: ROAD,
                        id: i as u32,
                    },
                    solid: HOUSE,
                    max_local_y: 1.,
                })
                .collect();
            let e = plan(
                &HouseInput {
                    building: id,
                    polygon: &b.polygon,
                    datum,
                    shell: [base, eave],
                    walls: &walls,
                    limits: TrialLimits {
                        wall: Some([-0.9, 0.3]),
                        ..Default::default()
                    },
                    ..house()
                },
                |q| terrain.sample(q),
            )
            .unwrap_err();
            assert_eq!(e.fault, Fault::ConflictingLevel);
            let r = e.range.unwrap();
            close(r.lower.y - r.upper.y, span - 1.20, 0.00005);
            assert!(matches!(r.lower.source, LimitSource::Wall(_)));
            assert!(matches!(r.upper.source, LimitSource::Wall(_)));
        }
    }
}

#[test]
fn at_3816_a_single_shifted_node_cannot_replace_the_stone_pad_and_the_5331_link() {
    // Two separate dead ends. The opposite door stop is not a wall station.
    let graph = NAV.adjacency();
    for (id, node, neighbour) in [("omb_i0495", 3816, 5331), ("omb_f0148", 1320, 1321)] {
        let door = NAV.door(id).unwrap();
        assert_eq!((door.node, door.edge), (node, 3), "{id}");
        assert_eq!(graph[node].len(), 1, "{id}");
        assert_eq!(graph[node][0].to, neighbour, "{id}");
        assert!(graph[neighbour].iter().any(|e| e.to == node), "{id}");
    }

    // Project the high corner onto the actual closing edge of omb_f0148.
    let corner = building("omb_i0495").polygon[2].map(f64::from);
    let opposite = &building("omb_f0148").polygon;
    assert_eq!(opposite.len(), 4);
    let start = opposite[3].map(f64::from);
    let end = opposite[0].map(f64::from);
    let edge = geometry::sub(end, start);
    let fraction = geometry::dot(geometry::sub(corner, start), edge) / geometry::dot(edge, edge);
    assert!(fraction > 0. && fraction < 1.);
    let foot = geometry::lerp(start, end, fraction);
    let gap = geometry::sub(corner, foot);
    close(geometry::dot(gap, edge), 0., 1e-10);
    close(geometry::len(geometry::sub(foot, start)), 5.965848, 1e-6);
    close(geometry::len(gap), 1.061827, 1e-6);

    // Measured point levels for the J79 comparison. These three samples are
    // not a continuous terrain model and are never given to the street builder.
    for (profile, raw_expected, grade, adjusted, node, end, revised_grade) in [
        (
            GroundProfile::A,
            13.974921,
            0.124988,
            13.731562942,
            13.707175454,
            13.406678609,
            0.115937,
        ),
        (
            GroundProfile::B,
            16.776726,
            0.128585,
            16.562029221,
            16.538363094,
            16.239256189,
            0.115184,
        ),
    ] {
        let t = Terrain::new(profile).unwrap();
        let p = address("omb_i0495", Datum::Door(1), |q| t.sample(q));
        let pad = &p.pads[0];
        let door = pad.door.unwrap();
        close(p.datum_y, raw_expected, 2e-6);
        assert!(door.opening.home);
        assert_eq!((door.opening.edge, pad.stop.unwrap().node), (3, 3816));
        let depth = geometry::len(geometry::sub(pad.outline[3], pad.outline[0]));
        close(depth, 1.239361, 0.00005);
        let [leg] = &pad.approaches[..] else { panic!() };
        assert_eq!(leg.target, stop(5331));
        close(leg.run, 2.802248, 0.00005);
        close(-leg.rise / leg.run, grade, 0.00001);
        assert!(leg.review);
        if profile == GroundProfile::A {
            close(door.sill_y - node, 0.362746, 2e-6);
        }
        let j = address("omb_i0495", Datum::Fixed(adjusted), |q| {
            let [raw, dx, dz] = t.sample(q)?;
            let h = if q == NAV.node_xz(5331) {
                end
            } else if q == NAV.node_xz(3816) {
                node
            } else {
                raw
            };
            Some([h, dx, dz])
        });
        let locked = &j.pads[0];
        assert_eq!(locked.outline, pad.outline);
        let a = &locked.approaches[0];
        close(locked.door.unwrap().sill_y - locked.world_y, 0.095, 1e-7);
        close(-a.rise / a.run, revised_grade, 0.00002);
        assert!(!a.review);
        assert_eq!(p.boundaries[2].xz[0], corner);
        let s = street_around(&p, t);
        let result = finish(&p, &s, &[]);
        if profile == GroundProfile::B {
            let e = result.unwrap_err();
            assert_eq!(e.fault, Fault::GroundTooHigh);
            assert_eq!(e.xz, Some(corner));
            close(e.comparison.unwrap()[1] - p.datum_y, 1.004661, 0.00002);
        } else {
            let fit = result.unwrap();
            close(
                f64::from(fit.seats[0].highest_y) - p.datum_y,
                0.961369,
                0.00002,
            );
        }
    }
}

#[test]
fn the_toll_house_branch_to_7813_is_measured_independently_of_the_bridge() {
    for (profile, expected) in [(GroundProfile::A, 0.110211), (GroundProfile::B, 0.110979)] {
        let t = Terrain::new(profile).unwrap();
        let p = address("named_toll_house", Datum::Door(1), |q| t.sample(q));
        let pad = &p.pads[0];
        assert_eq!(pad.stop, Some(stop(767)));
        let [leg] = &pad.approaches[..] else { panic!() };
        assert_eq!(leg.target, stop(7813));
        close(leg.rise / leg.run, expected, 0.00001);
        assert!(leg.rise > 0.08 * leg.run);
        assert_eq!(p.boundaries[2].xz[0], [-160., 94.]);
    }
}

#[test]
fn changing_the_1806_reference_does_not_move_the_two_places_or_the_five_at_the_gap() {
    for (id, node, graph, n, levels) in [
        (
            "omb_f0290",
            1806,
            6032,
            2,
            [[9.382026, 9.423894], [16.288021, 16.255786]],
        ),
        (
            "omb_f0388",
            2201,
            9045,
            5,
            [[13.621979, 13.716430], [11.330574, 11.370597]],
        ),
    ] {
        let patch = NAV
            .resident_places()
            .patches
            .iter()
            .find(|p| p.building == id)
            .unwrap();
        assert_eq!(patch.spots.len(), n);
        assert_eq!(patch.graph_node, graph);
        assert_eq!(patch.graph_path.last(), Some(&NAV.node_xz(graph)));
        assert_eq!(patch.home_building.is_some(), node == 1806);
        if node == 1806 {
            assert_eq!(patch.home_path.last(), Some(&NAV.node_xz(node)));
        }
        for (i, profile) in [GroundProfile::A, GroundProfile::B].into_iter().enumerate() {
            let terrain = Terrain::new(profile).unwrap();
            let raw = address(id, Datum::Door(1), |q| terrain.sample(q));
            let locked = address(id, Datum::At(stop(node).xz), |q| terrain.sample(q));
            let primary = &locked.pads[0];
            assert_eq!(primary.door.unwrap().opening.home, node == 1806);
            assert_eq!(primary.outline, raw.pads[0].outline);
            let surface = street_around(&locked, terrain);
            finish(&locked, &surface, &[]).unwrap();
            let hit = surface.point_on(ROAD, stop(node).xz).unwrap();
            close(hit.world_y, terrain.sample(stop(node).xz).unwrap()[0], 1e-6);
            if node == 1806 {
                close(hit.world_y, [9.682044, 15.936535][i], 2e-6);
                close(locked.datum_y - raw.datum_y, [0.008068, -0.008291][i], 2e-6);
            }
            for (k, spot) in patch.spots.iter().enumerate() {
                let h = terrain.sample(spot.xz).unwrap()[0];
                if k == 0 || k == n - 1 {
                    close(h, levels[i][usize::from(k != 0)], 2e-6);
                }
                assert!((h - locked.datum_y).abs() > 0.03);
                // The resident gets the street under their own feet.
                let at = surface.point_on(ROAD, spot.xz).unwrap();
                assert!((at.world_y - locked.datum_y).abs() > 0.03);
                close(at.world_y, h, 0.015);
            }
        }
    }
}

#[test]
fn the_six_sills_are_selected_locally_then_bracket_and_paw_share_one_lift() {
    let edges = city::door_edges();
    for (id, edge, index) in [
        ("omb_f0170", 2, 1),
        ("omb_f0136", 0, 0),
        ("omb_i0396", 2, 1),
        ("omb_f0164", 0, 1),
        ("omb_f0220", 2, 1),
        ("named_gaunt_house", 2, 2),
    ] {
        let b = building(id);
        let (base, eave) = city::building_verticals(b);
        let cuts = city::plan_facade_openings(b, edges.get(id).copied(), base, eave);
        let window = cuts[edge]
            .iter()
            .filter(|o| o.min_y() < 2. && matches!(o.kind, OpeningKind::Window { shutters: false }))
            .nth(index)
            .unwrap();
        let local = f64::from(window.min_y());
        for profile in PROFILES {
            let t = Terrain::new(profile).unwrap();
            let placement = address(id, Datum::Door(1), |q| t.sample(q));
            let paw = placement.anchor(LevelRef::House(local)).unwrap();
            let bracket = placement.anchor(LevelRef::House(local - 0.04)).unwrap();
            close(bracket + 0.04, paw, 1e-12);
            close(paw - placement.datum_y, local, 1e-12);
            if profile != GroundProfile::Flat && id == "omb_f0220" {
                assert!(paw > 2.);
            }
        }
    }
}

#[test]
fn at_2908_an_extra_fifteen_centimetres_turns_a_two_mm_interval_into_a_conflict() {
    let rules = TrialLimits {
        wall: Some([-1.20, 0.60]),
        ..pilot_limits()
    };
    let probe =
        |t: Terrain, datum, size| trial("omb_i0116", datum, Some(size), rules, |p| t.sample(p));
    let a = Terrain::new(GroundProfile::A).unwrap();
    let raw = probe(a, Datum::Door(1), [1.45, 0.]).unwrap_err();
    assert_eq!(raw.fault, Fault::ConflictingLevel);
    assert!(raw.range.as_ref().unwrap().lower.y < raw.range.as_ref().unwrap().upper.y);
    let selected = probe(a, Datum::Fixed(14.707), [1.45, 0.]).unwrap();
    assert_eq!(selected.pads[0].stop, Some(stop(2908)));
    let r = selected.range.unwrap();
    close(r.lower.y, 14.705862, 0.00002);
    close(r.upper.y, 14.707980, 0.00002);
    let wider = probe(a, Datum::Fixed(14.707), [1.60, 1.20]).unwrap_err();
    let r = wider.range.unwrap();
    assert_eq!(r.lower.source, LimitSource::Pad(1));
    assert!(matches!(r.upper.source, LimitSource::Wall(_)));
    close(r.lower.y - r.upper.y, 0.004566, 0.00002);
    let b = Terrain::new(GroundProfile::B).unwrap();
    for size in [[1.45, 0.], [1.60, 1.20]] {
        let r = probe(b, Datum::Door(1), size).unwrap_err().range.unwrap();
        assert!(r.lower.y > r.upper.y + 0.12);
    }
}

/// Intersect the actual XZ line with each delivered triangle independently.
/// Compare the local slope with the planning distance without assuming any
/// particular blend formula. A maximum can occur on a very short subinterval.
fn segment_peaks(s: &StreetSurface, from: Xz, to: Xz) -> [f64; 2] {
    let v = geometry::sub(to, from);
    let len = v[0].hypot(v[1]);
    let lo = [from[0].min(to[0]), from[1].min(to[1])];
    let hi = [from[0].max(to[0]), from[1].max(to[1])];
    let mut parts = Vec::new();
    s.visit_bounds(ROAD, lo, hi, |id| {
        let p = s.triangles()[id as usize]
            .corners
            .map(|index| geometry::xz(s.vertices()[index as usize]));
        let (mut begin, mut end) = (0_f64, 1_f64);
        for i in 0..3 {
            let a = p[i];
            let b = p[(i + 1) % 3];
            let side = |q: Xz| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
            let (left, right) = (side(from), side(to));
            if left > 0. && right > 0. {
                return;
            }
            if left > 0. {
                begin = begin.max(left / (left - right));
            }
            if right > 0. {
                end = end.min(left / (left - right));
            }
        }
        if end > begin {
            let mid = geometry::lerp(from, to, (begin + end) * 0.5);
            let [gx, gz] = s.hit_on(id, mid).unwrap().gradient;
            parts.push((
                begin,
                end,
                [
                    (gx * v[0] + gz * v[1]).abs() / len,
                    (gz * v[0] - gx * v[1]).abs() / len,
                ],
            ));
        }
    });
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut until = 0_f64;
    let mut peak = [0_f64; 2];
    for (begin, end, slopes) in parts {
        assert!(begin <= until + 1e-10, "uncovered from {until} to {begin}");
        until = until.max(end);
        for i in 0..2 {
            peak[i] = peak[i].max(slopes[i]);
        }
    }
    assert_eq!(until, 1.);
    peak
}

#[test]
fn the_actual_grade_on_1032_to_8353_is_measured_separately_from_the_plan() {
    for profile in PROFILES {
        let t = Terrain::new(profile).unwrap();
        let p = trial(
            "omb_f0082",
            Datum::Door(1),
            Some([1.45, 1.25]),
            TrialLimits::default(),
            |q| t.sample(q),
        )
        .unwrap();
        let pad = &p.pads[0];
        let leg = pad
            .approaches
            .iter()
            .find(|a| a.target.node == 8353)
            .unwrap();
        let from = stop(1032).xz;
        let to = leg.target.xz;
        let s = street_around(&p, t);
        finish(&p, &s, &[]).unwrap();
        let peak = segment_peaks(&s, from, to);
        let back = segment_peaks(&s, to, from);
        close(peak[0], back[0], 1e-10);
        close(peak[1], back[1], 1e-10);
        let dy = s.point_on(ROAD, to).unwrap().world_y - s.point_on(ROAD, from).unwrap().world_y;
        assert!(peak[0] + 1e-8 >= dy.abs() / geometry::len(geometry::sub(to, from)));
        if profile == GroundProfile::Flat {
            assert_eq!(peak, [0., 0.]);
        }
        println!(
            "T2B 1032–8353 {profile:?} pad=1.45x1.25 blend=2.0 run={:.6} planned={:.6} peak_along={:.6} peak_across={:.6}",
            leg.run,
            leg.rise.abs() / leg.run,
            peak[0],
            peak[1]
        );
    }
}
