//! A local approach may use two directed links even if it is not a graph
//! edge. Conversely a saved edge grants no right to exit a ramp sideways.

use super::*;
use crate::street_surface::{Boundary, EdgeKind, EdgeRef, Link, Patch, StreetInput, StreetSurface};

const RAMP: SupportId = SupportId(11);
const BANK: SupportId = SupportId(12);

// Old Cut openings. Each local pair is a real street anchor and door node.
const BREAKS: [(f64, f64, usize, usize); 7] = [
    (215.1, 1., 4031, 842),
    (152.9, -1., 4047, 769),
    (141.3, -1., 4050, 770),
    (137.8, 1., 4051, 857),
    (-45.8, -1., 4097, 788),
    (-198.3, 1., 4146, 906),
    (-203.1, -1., 4147, 820),
];

fn crossing(terrain: Terrain, z: f64, side: f64) -> StreetSurface {
    build_crossing(terrain, z, side, 1.825)
}

fn build_crossing(terrain: Terrain, z: f64, side: f64, run_m: f64) -> StreetSurface {
    let toe = if side < 0. { -218.35 } else { -208.65 };
    let lip = toe + side * run_m;
    let inside = toe + side * 0.30;
    let outer = toe + side * 7.;
    let inner = toe - side * 9.;
    let lo = z - 1.5;
    let hi = z + 1.5;
    let foot = [[toe, lo], [toe, hi]];
    let head = [[lip, lo], [lip, hi]];
    let road = [
        foot[1],
        [toe, z + 7.],
        [inner, z + 7.],
        [inner, z - 7.],
        [toe, z - 7.],
        foot[0],
    ];
    let rim = [
        head[1],
        [inside, hi],
        [inside, z + 7.],
        [outer, z + 7.],
        [outer, z - 7.],
        [inside, z - 7.],
        [inside, lo],
        head[0],
    ];
    let north = [foot[1], head[1]];
    let south = [head[0], foot[0]];
    let edges = [
        Boundary {
            id: 1,
            xz: &foot,
            kind: EdgeKind::Ramp,
        },
        Boundary {
            id: 2,
            xz: &road,
            kind: EdgeKind::Limit,
        },
        Boundary {
            id: 3,
            xz: &foot,
            kind: EdgeKind::Ramp,
        },
        Boundary {
            id: 4,
            xz: &north,
            kind: EdgeKind::Drop,
        },
        Boundary {
            id: 5,
            xz: &head,
            kind: EdgeKind::Ramp,
        },
        Boundary {
            id: 6,
            xz: &south,
            kind: EdgeKind::Drop,
        },
        Boundary {
            id: 7,
            xz: &head,
            kind: EdgeKind::Ramp,
        },
        Boundary {
            id: 8,
            xz: &rim,
            kind: EdgeKind::Drop,
        },
    ];
    let street = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let run = [
        EdgeRef::forward(3),
        EdgeRef::forward(4),
        EdgeRef::reversed(5),
        EdgeRef::forward(6),
    ];
    let top = [EdgeRef::forward(7), EdgeRef::forward(8)];
    let patches = [
        Patch {
            id: 1,
            support: ROAD,
            outer: &street,
            holes: &[],
            profile: mesh::Profile::Ground,
            spacing_m: 1.,
        },
        Patch {
            id: 2,
            support: RAMP,
            outer: &run,
            holes: &[],
            profile: mesh::Profile::Ramp {
                from: foot[0],
                to: head[0],
                from_m: 0.,
                to_m: 0.25,
            },
            spacing_m: 0.25,
        },
        Patch {
            id: 3,
            support: BANK,
            outer: &top,
            holes: &[],
            profile: mesh::Profile::Offset { rise_m: 0.25 },
            spacing_m: 0.5,
        },
    ];
    let links = [
        (1, ROAD, 1, RAMP, 3),
        (2, RAMP, 3, ROAD, 1),
        (3, RAMP, 5, BANK, 7),
        (4, BANK, 7, RAMP, 5),
    ]
    .map(|(id, from, a, to, b)| Link {
        id: LinkId(id),
        from,
        from_edge: EdgeRef::forward(a),
        to,
        to_edge: EdgeRef::forward(b),
    });
    StreetSurface::build(
        &StreetInput {
            patches: &patches,
            edges: &edges,
            pads: &[],
            links: &links,
        },
        |p| terrain.sample(p),
    )
    .unwrap()
}

fn link(a: Position, b: Position, id: u32) -> Journey {
    travel(a, b, Travel::Link(LinkId(id)))
}

fn path(a: Position, b: Position) -> Journey {
    travel(a, b, Travel::Local)
}

#[test]
fn all_seven_openings_allow_the_surveyed_local_approach_both_ways() {
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        for (z, side, a, b) in BREAKS {
            let mesh = crossing(terrain, z, side);
            let view = delivery(&mesh);
            let scene = survey(&view);
            let p = city_node(&scene, a);
            let q = scene.pose(BANK, nav().node_xz(b)).unwrap();
            let start = xz(p.at);
            let end = xz(q.at);
            let middle = if side < 0. { -219.2625 } else { -207.7375 };
            let on_ramp = start.lerp(end, (middle - start.x) / (end.x - start.x));
            let m = scene.pose(RAMP, on_ramp.to_array()).unwrap();
            let direct = start.distance(end);
            let outward = [link(p, m, 1), link(m, q, 3)];
            let back = [link(q, m, 4), link(m, p, 2)];
            for legs in [outward, back] {
                near(
                    scene
                        .local_via(&legs, LocalPathBudget::CHANGE_SPOT)
                        .unwrap(),
                    direct,
                    1e-10,
                );
                for leg in legs {
                    let report = scene.inspect(leg).unwrap();
                    assert_eq!(report.pose, leg.to);
                    let changes = report
                        .crossings
                        .iter()
                        .filter(|c| {
                            let t = mesh.triangles();
                            t[c.from.triangle as usize].support != t[c.to.triangle as usize].support
                        })
                        .count();
                    assert_eq!(changes, 1);
                }
            }
            assert_eq!(
                scene.local(p, q, LocalPathBudget::VISIT),
                Err(Block::WrongLayer)
            );
            assert!(scene.check(link(p, q, 1)).is_err());
            assert!(scene.check(link(m, p, 1)).is_err());
            let short = LocalPathBudget {
                max_distance_m: direct - 0.01,
                ..LocalPathBudget::VISIT
            };
            assert_eq!(scene.local_via(&outward, short), Err(Block::NoLocalRoute));
            let broken = [outward[0], back[0]];
            assert_eq!(
                scene.local_via(&broken, LocalPathBudget::VISIT),
                Err(Block::NoLocalRoute)
            );
            if a == 4097 {
                assert!(!nav().adjacency()[a].iter().any(|e| e.to == b));
                let graph = nav().route_nodes(a, b).unwrap();
                assert_eq!(graph.nodes.len(), 40);
                near(graph.length_m, 129.09399714, 1e-6);
                near(direct, 11.03294945, 1e-8);
                let obstruction = [block(
                    71,
                    [middle - 0.002, -5., z - 1.5],
                    [middle + 0.002, 25., z + 1.5],
                )];
                let closed = Survey {
                    active: &obstruction,
                    ..scene
                };
                assert!(matches!(
                    closed.local_via(&outward, LocalPathBudget::VISIT),
                    Err(Block::Obstacle { solid: 71, .. })
                ));
            }
        }
    }
}

#[test]
fn edge_4538_leaves_the_ramp_via_the_lip_and_still_ends_at_463() {
    let doc: serde_json::Value = serde_json::from_str(NAVIGATION).unwrap();
    let edge = &doc["edges"][4538];
    assert_eq!((edge[0].as_u64(), edge[1].as_u64()), (Some(462), Some(463)));
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let mesh = crossing(terrain, 152.9, -1.);
        let view = delivery(&mesh);
        let mut scene = survey(&view);
        let p = |support, node| scene.pose(support, nav().node_xz(node)).unwrap();
        let start = p(ROAD, 460);
        let first = p(RAMP, 461);
        let second = p(RAMP, 462);
        let end = p(BANK, 463);
        let branch = p(BANK, 7717);
        let lower = scene.pose(ROAD, [-217.875, 153.875]).unwrap();
        let lip = scene.pose(BANK, [-220.575, 153.975]).unwrap();
        let bend = scene.pose(BANK, [-220.575, 154.8125]).unwrap();
        let Err(Block::Boundary { at, .. }) = scene.check(link(second, end, 3)) else {
            panic!()
        };
        near(at.z, f64::from(154.4_f32), 1e-8);
        // Existing kerb footprint and local 0.24 m wall. Its height here is
        // sampled at the corner under test, not across the whole city.
        let h = terrain.sample([-218.35, 154.4]).unwrap()[0];
        let kerb = [Solid::prism(169, &footprints()[169], h - 0.1, h + 0.24).unwrap()];
        scene.fixed = &kerb;
        assert!(matches!(
            scene.check(link(start, first, 1)),
            Err(Block::Obstacle { solid: 169, .. })
        ));
        let budget = LocalPathBudget::CHANGE_SPOT;
        for legs in [
            [path(start, lower), link(lower, first, 1)],
            [link(first, lower, 2), path(lower, start)],
        ] {
            near(scene.local_via(&legs, budget).unwrap(), 0.75, 1e-9);
        }
        for straight in [
            path(first, second),
            path(second, first),
            link(second, branch, 3),
            link(branch, second, 4),
        ] {
            assert_eq!(scene.check(straight), Ok(straight.to));
        }
        for legs in [
            [link(second, lip, 3), path(lip, bend), path(bend, end)],
            [path(end, bend), path(bend, lip), link(lip, second, 4)],
        ] {
            near(scene.local_via(&legs, budget).unwrap(), 3.965712733, 1e-8);
        }
        assert_eq!(xz(end.at).to_array(), nav().node_xz(463));
    }
}

#[test]
fn west_cut_checks_the_riser_even_when_all_old_cells_are_clear() {
    let tiles = Tiles::level(5.);
    let solids = [Solid::prism(179, &footprints()[179], 4.9, 5.24).unwrap()];
    let scene = Scene {
        fixed: &solids,
        ..tiles.scene(nav())
    };
    let cross = |z| street(&scene, [-218.35, z], [-220.175, z]);
    let tight = cross(-46.955);
    assert!(nav().segment_walkable_exact(tight.from.at, tight.to.at));
    assert!(matches!(
        scene.check(tight),
        Err(Block::Obstacle { solid: 179, .. })
    ));
    assert_eq!(scene.check(cross(-46.945)), Ok(cross(-46.945).to));
    assert!(scene.check(cross(-60.)).is_err());
    let open = cross(-45.8);
    assert_eq!(scene.check(open), Ok(open.to));
}

#[test]
fn the_east_third_strip_is_a_counterproposal_not_a_grade_ban() {
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        for (z, a, b) in [(-198.3, 4146, 906), (215.1, 4031, 842)] {
            let measures = [1.825, 2.6625].map(|run| {
                let mesh = build_crossing(terrain, z, 1., run);
                let view = delivery(&mesh);
                let scene = survey(&view);
                let p = city_node(&scene, a);
                let q = scene.pose(BANK, nav().node_xz(b)).unwrap();
                let t = (-208.65 + 0.5 * run - p.at.x) / (q.at.x - p.at.x);
                let m = scene
                    .pose(RAMP, xz(p.at).lerp(xz(q.at), t).to_array())
                    .unwrap();
                let out = [link(p, m, 1), link(m, q, 3)];
                let back = [link(q, m, 4), link(m, p, 2)];
                for legs in [out, back] {
                    near(
                        scene
                            .local_via(&legs, LocalPathBudget::CHANGE_SPOT)
                            .unwrap(),
                        p.distance_xz(&q),
                        1e-10,
                    );
                }
                let mut slope = 0.0_f64;
                for (id, face) in mesh.triangles().iter().enumerate() {
                    if face.support != RAMP {
                        continue;
                    }
                    let mut centre = DVec2::ZERO;
                    for k in face.corners {
                        let [x, _, z] = mesh.vertices()[k as usize];
                        centre += DVec2::new(x.into(), z.into());
                    }
                    let hit = mesh.hit_on(id as u32, (centre / 3.).to_array()).unwrap();
                    slope = slope.max(DVec2::from_array(hit.gradient).length());
                }
                let rise = out
                    .iter()
                    .map(|&leg| scene.inspect(leg).unwrap().max_rise_m)
                    .fold(0., f64::max);
                (slope, rise)
            });
            let [(old, high), (proposed, lower)] = measures;
            assert!(proposed < old && lower < high);
            if profile == Profile::B && z < 0. {
                assert!(old > 0.16 && proposed < 0.16);
            }
        }
    }
}
