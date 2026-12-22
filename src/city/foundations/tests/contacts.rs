use super::*;
use street::{BoundaryPart, EdgeKind, TriangleEdge};

const INNER: TriangleEdge = TriangleEdge {
    kind: EdgeKind::Interior,
    boundary: None,
    other: None,
    link: None,
};

#[derive(Default, Clone)]
struct Section {
    vertices: Vec<Vertex>,
    triangles: Vec<Triangle>,
    chains: Vec<BoundaryChain>,
    owners: Vec<Assignment>,
}

impl Section {
    fn strip(&mut self, key: BoundaryKey, points: &[Vertex], opposite: bool, solid: SolidId) {
        let start = self.vertices.len() as u32;
        let corners: Vec<_> = (start..start + points.len() as u32).collect();
        self.vertices.extend_from_slice(points);
        let mut parts = Vec::new();
        let kind = EdgeKind::Wall;
        for (i, pair) in points.windows(2).enumerate() {
            let slot = EdgeSlot {
                triangle: self.triangles.len() as u32,
                edge: 0,
            };
            let mut ids = [corners[i], corners[i + 1], self.vertices.len() as u32];
            let z = if opposite { 1. } else { -1. };
            self.vertices.push([pair[0][0], pair[0][1], z]);
            if opposite {
                ids.swap(0, 1);
            }
            self.triangles.push(Triangle {
                support: key.support,
                patch: 4,
                corners: ids,
                edges: [
                    TriangleEdge {
                        kind,
                        boundary: Some(key.id),
                        ..INNER
                    },
                    INNER,
                    INNER,
                ],
            });
            self.owners.push(Assignment {
                slot,
                owner: Owner::House(solid),
            });
            parts.push(BoundaryPart {
                segment: 0,
                t0: f64::from(pair[0][0] + 2.) / 4.,
                t1: f64::from(pair[1][0] + 2.) / 4.,
                forward: (!opposite).then_some(slot),
                reverse: opposite.then_some(slot),
            });
        }
        self.chains.push(BoundaryChain {
            id: key.id,
            support: key.support,
            kind,
            corners,
            parts,
        });
    }

    fn fit(&self, p: &FoundationPlan) -> Result<FoundationFit, FoundationError> {
        fit(
            p,
            &SurfaceView {
                vertices: &self.vertices,
                triangles: &self.triangles,
                nearby: Some(&[]),
                assignments: &self.owners,
                boundaries: &self.chains.iter().collect::<Vec<_>>(),
                obstacles: &[],
            },
        )
    }

    fn front() -> Self {
        let mut s = Self::default();
        s.strip(
            A,
            &[[-2., -0.1, 0.], [0., -0.4, 0.], [2., 0.2, 0.]],
            false,
            HOUSE,
        );
        s
    }
}

fn front() -> FoundationPlan {
    plan(
        &HouseInput {
            walls: &FRONT,
            ..house()
        },
        flat(99.),
    )
    .unwrap()
}

fn reverse(chain: &mut BoundaryChain) {
    chain.corners.reverse();
    chain.parts.reverse();
    for p in &mut chain.parts {
        (p.t0, p.t1) = (1. - p.t1, 1. - p.t0);
        std::mem::swap(&mut p.forward, &mut p.reverse);
    }
}

#[test]
fn the_actual_interior_break_and_high_cut_share_vertices_with_the_existing_wall() {
    let p = front();
    assert_eq!(
        p.boundaries[0].raw_y.as_deref(),
        Some([99., 99.].as_slice())
    );
    let mut s = Section::front();
    let f = s.fit(&p).unwrap();
    assert_eq!(
        f.seats,
        [Seat {
            solid: HOUSE,
            lowest_y: -0.4,
            highest_y: 0.2
        }]
    );
    let [a, b] = &f.faces[..] else { panic!() };
    assert_eq!(a.foot, [s.vertices[0], s.vertices[1]]);
    assert_eq!(b.foot, [s.vertices[1], s.vertices[2]]);
    assert_eq!(b.join, [[0., 0., 0.], [2., 0.2, 0.]]);
    assert_eq!(a.interval, [0., 0.5]);
    assert_eq!(b.interval, [0.5, 1.]);
    let visible: Vec<_> = f.faces.iter().flat_map(Face::triangles).collect();
    assert_eq!(visible.len(), 3);
    let mut area = 0.;
    for [v, w, u] in visible {
        let normal_z = (w[0] - v[0]) * (u[1] - v[1]) - (u[0] - v[0]) * (w[1] - v[1]);
        assert!(normal_z < 0.);
        for x in [v, w, u] {
            assert_eq!(x[2], 0.);
        }
        area -= normal_z * 0.5;
    }
    close(f64::from(area), 0.9, 1e-6);
    reverse(&mut s.chains[0]);
    s.owners.reverse();
    assert_eq!(s.fit(&p).unwrap(), f);
    s.vertices[0][1] = 0.;
    s.vertices[1][1] = 0.;
    let flush = s.fit(&p).unwrap();
    assert_eq!(flush.faces.len(), 2);
    assert_eq!(flush.faces.iter().flat_map(Face::triangles).count(), 0);
}

#[test]
fn an_externally_owned_part_is_omitted_but_a_duplicate_or_wrong_owner_is_a_fault() {
    let p = front();
    let mut s = Section::front();
    s.owners[1].owner = Owner::Reserved(93);
    let f = s.fit(&p).unwrap();
    assert_eq!((f.reserved_parts, f.faces.len()), (1, 1));
    assert_eq!(f.faces[0].slot, s.owners[0].slot);
    s.owners[1].owner = Owner::House(93);
    assert_eq!(s.fit(&p).unwrap_err().fault, Fault::InvalidOwner);
    s.owners.pop();
    let e = s.fit(&p).unwrap_err();
    assert_eq!(
        (e.fault, e.station, e.solid),
        (Fault::InvalidOwner, Some(2.), Some(HOUSE))
    );
    s.owners.push(s.owners[0]);
    assert_eq!(s.fit(&p).unwrap_err().fault, Fault::InvalidOwner);
}

#[test]
fn seams_holes_water_and_links_cannot_be_filled_with_a_house_skirt() {
    let p = front();
    for kind in [
        EdgeKind::Water,
        EdgeKind::Hole,
        EdgeKind::Seam,
        EdgeKind::Ramp,
        EdgeKind::Stair,
        EdgeKind::Threshold,
    ] {
        let mut s = Section::front();
        s.chains[0].kind = kind;
        for t in &mut s.triangles {
            t.edges[0].kind = kind;
        }
        assert_eq!(s.fit(&p).unwrap_err().fault, Fault::InvalidBoundary);
    }
    let mut s = Section::front();
    s.triangles[0].edges[0].other = Some(s.owners[1].slot);
    assert_eq!(s.fit(&p).unwrap_err().fault, Fault::InvalidMate);
    s.triangles[0].edges[0].other = None;
    s.triangles[0].edges[0].link = Some(LinkId(2));
    assert_eq!(s.fit(&p).unwrap_err().fault, Fault::InvalidMate);
}

#[test]
fn the_ground_may_pass_a_window_limit_beside_the_window_but_not_below_it() {
    // From -0.4 at station 2 the ground rises evenly to 0.2 at station 4.
    let s = Section::front();
    let below = |along| {
        let mut p = front();
        p.keep_below(0, along, 0.).unwrap();
        s.fit(&p)
    };
    assert_eq!(below([2.5, 3.]).unwrap(), s.fit(&front()).unwrap());
    let e = below([2.5, 3.5]).unwrap_err();
    assert_eq!(
        (e.fault, e.edge, e.station),
        (Fault::GroundTooHigh, Some(0), Some(3.5))
    );
    let [limit, y] = e.comparison.unwrap();
    assert_eq!(limit, 0.);
    close(y, 0.05, 1e-6);
    close(e.xz.unwrap()[0], 1.5, 1e-12);
    // No ground touches the second wall, and a stretch has a length.
    let mut p = front();
    for (edge, along) in [(1, [1., 2.]), (0, [2., 2.]), (0, [0., f64::NAN])] {
        let e = p.keep_below(edge, along, 0.).unwrap_err();
        assert_eq!((e.fault, e.edge), (Fault::InvalidBoundary, Some(edge)));
    }
}

#[test]
fn a_partly_hidden_wall_keeps_its_stations_and_never_hides_its_door() {
    // Another house covers the middle two metres of the edge.
    let other = BoundaryKey { id: 24, ..A };
    let shown = [(A, [[-2., 0.], [-1., 0.]]), (other, [[1., 0.], [2., 0.]])];
    let mut s = Section::default();
    s.strip(A, &[[-2., -0.1, 0.], [-1., -0.3, 0.]], false, HOUSE);
    s.strip(other, &[[1., -0.2, 0.], [2., 0.2, 0.]], false, HOUSE);
    for chain in &mut s.chains {
        (chain.parts[0].t0, chain.parts[0].t1) = (0., 1.);
    }
    assert!(s.fit(&front()).is_err());
    let mut p = front();
    p.show_wall(0, &shown).unwrap();
    let starts: Vec<_> = p.boundaries.iter().map(|b| (b.key, b.start)).collect();
    assert_eq!(starts, [(A, 0.), (other, 3.)]);
    assert_eq!(s.fit(&p).unwrap().faces.len(), 2);

    // A window is measured from the corner of the edge, before or after.
    p.keep_below(0, [3.2, 3.75], 0.).unwrap();
    let mut q = front();
    q.keep_below(0, [3.2, 3.75], 0.).unwrap();
    q.show_wall(0, &shown).unwrap();
    assert_eq!(p, q);
    let e = s.fit(&p).unwrap_err();
    assert_eq!(
        (e.fault, e.edge, e.boundary, e.station),
        (Fault::GroundTooHigh, Some(0), Some(other), Some(3.75))
    );

    let mut hidden = front();
    hidden.show_wall(0, &[]).unwrap();
    assert!(hidden.boundaries.is_empty());
    let [(_, first), (_, last)] = shown;
    for wrong in [
        vec![(A, last), (other, first)],
        vec![(A, first), (A, last)],
        vec![(A, [first[1], first[0]])],
        vec![(A, [[-2., 0.001], first[1]])],
        vec![(A, [first[0], [2.001, 0.]])],
    ] {
        let mut p = front();
        let e = p.show_wall(0, &wrong).unwrap_err();
        assert_eq!((e.fault, e.edge), (Fault::InvalidBoundary, Some(0)));
        assert_eq!(p, front());
    }
    assert!(front().show_wall(1, &shown).is_err());
    let mut entered = plan(&wall_house(&[entrance(door())]), flat(0.)).unwrap();
    assert!(entered.show_wall(0, &shown).is_err());
    assert!(entered.show_wall(0, &[(A, [first[0], last[1]])]).is_ok());
}

#[test]
fn a_moved_corner_missing_station_or_high_interior_vertex_reports_its_source() {
    let p = front();
    let s = Section::front();
    let mut broken = s.clone();
    broken.chains[0].parts[1].t0 = 0.51;
    assert_eq!(broken.fit(&p).unwrap_err().fault, Fault::BrokenChain);
    let mut broken = s.clone();
    broken.vertices[1][2] = -0.001;
    assert_eq!(broken.fit(&p).unwrap_err().fault, Fault::BrokenChain);
    let mut broken = s.clone();
    broken.vertices[1][1] = 1_f32.next_up();
    let e = broken.fit(&p).unwrap_err();
    assert_eq!(
        (e.fault, e.edge, e.boundary, e.solid),
        (Fault::GroundTooHigh, Some(0), Some(A), Some(HOUSE))
    );
    assert_eq!(
        (e.xz, e.triangle, e.station),
        (Some([0., 0.]), Some(0), Some(2.))
    );
    assert_eq!(e.comparison, Some([1., f64::from(1_f32.next_up())]));
    let mut broken = s.clone();
    broken.triangles[0].corners[2] = u32::MAX;
    assert_eq!(broken.fit(&p).unwrap_err().fault, Fault::InvalidTriangle);
    let mut broken = s.clone();
    broken.chains[0].corners.pop();
    broken.chains[0].parts.pop();
    assert_eq!(broken.fit(&p).unwrap_err().fault, Fault::BrokenChain);
    broken.chains.clear();
    assert_eq!(broken.fit(&p).unwrap_err().fault, Fault::MissingBoundary);
}

#[test]
fn consecutive_walls_must_share_the_same_final_corner_on_one_support() {
    let next = BoundaryKey {
        support: ROAD,
        id: 25,
    };
    let wall = Wall::Ground {
        boundary: next,
        solid: HOUSE,
        max_local_y: 1.,
    };
    let p = plan(
        &HouseInput {
            walls: &[GROUND, wall, Wall::Open, Wall::Open],
            ..house()
        },
        flat(0.),
    )
    .unwrap();
    let mut s = Section::front();
    let slot = EdgeSlot {
        triangle: 2,
        edge: 0,
    };
    s.vertices.extend([[2., -0.1, 3.], [3., -0.1, 1.]]);
    s.triangles.push(Triangle {
        support: ROAD,
        patch: 4,
        corners: [2, 5, 6],
        edges: [
            TriangleEdge {
                kind: EdgeKind::Wall,
                boundary: Some(next.id),
                ..INNER
            },
            INNER,
            INNER,
        ],
    });
    s.owners.push(Assignment {
        slot,
        owner: Owner::House(HOUSE),
    });
    s.chains.push(BoundaryChain {
        id: next.id,
        support: ROAD,
        kind: EdgeKind::Wall,
        corners: vec![2, 5],
        parts: vec![BoundaryPart {
            segment: 0,
            t0: 0.,
            t1: 1.,
            forward: Some(slot),
            reverse: None,
        }],
    });
    let f = s.fit(&p).unwrap();
    assert_eq!(f.faces[1].foot[1], f.faces[2].foot[0]);
    s.vertices.push([2., 0.201, 0.]);
    s.chains[1].corners[0] = 7;
    s.triangles[2].corners[0] = 7;
    let e = s.fit(&p).unwrap_err();
    assert_eq!(
        (e.fault, e.boundary, e.xz),
        (Fault::BrokenChain, Some(next), Some([2., 0.]))
    );
}

#[test]
fn the_two_sides_of_a_terrace_keep_separate_supports_and_matching_stations() {
    let wall = Retaining {
        solid: 87,
        toe: A,
        crest: B,
        line: &[[-2., 0.], [2., 0.]],
    };
    let p = plan(
        &HouseInput {
            retaining: &[wall],
            ..house()
        },
        |_| None,
    )
    .unwrap();
    assert_eq!(p.samples, 0);
    let mut s = Section::default();
    s.strip(A, &[[-2., 3., 0.], [0., 3.1, 0.], [2., 3.2, 0.]], false, 87);
    s.strip(
        B,
        &[[-2., 3.35, 0.], [0., 3.3, 0.], [2., 3.2, 0.]],
        true,
        87,
    );
    reverse(&mut s.chains[1]);
    let f = s.fit(&p).unwrap();
    assert_eq!(f.faces.len(), 2);
    assert_eq!(f.faces[0].foot[1], s.vertices[1]);
    assert_eq!(f.faces[0].join[1], s.vertices[6]);
    assert_eq!(f.faces[0].crest_slot, Some(s.owners[2].slot));
    assert_eq!(f.faces[1].triangles().count(), 1);
    assert_eq!(
        f.seats,
        [Seat {
            solid: 87,
            lowest_y: 3.,
            highest_y: 3.35
        }]
    );
    let mut unequal = s.clone();
    unequal.owners[2].owner = Owner::Reserved(90);
    assert_eq!(unequal.fit(&p).unwrap_err().fault, Fault::InvalidOwner);
    let mut unequal = s.clone();
    unequal.vertices[6][1] = 3.;
    assert_eq!(unequal.fit(&p).unwrap_err().fault, Fault::GroundTooHigh);
    let mut unequal = Section::default();
    unequal.strip(A, &[[-2., 3., 0.], [2., 3.2, 0.]], false, 87);
    unequal.strip(
        B,
        &[[-2., 3.35, 0.], [0., 3.3, 0.], [2., 3.2, 0.]],
        true,
        87,
    );
    let e = unequal.fit(&p).unwrap_err();
    assert_eq!(e.fault, Fault::UnequalStations);
    assert_eq!(
        (e.boundary, e.station, e.xz),
        (Some(B), Some(2.), Some([0., 0.]))
    );
}
