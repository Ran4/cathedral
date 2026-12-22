//! Use the same cadastral towers and original uninterrupted wall runs as
//! the ring. No list of pre-cut vertices belongs in the input to these tests.

use super::*;

fn ring_plan(model: Model) -> WallPlan {
    let terrain = Terrain::new(model).unwrap();
    let mut requests = Gate::ALL.map(request);
    let river = requests.iter_mut().find(|r| r.gate == Gate::River).unwrap();
    river.lane = Some([-96.625, -92.625]);
    plan(&input(&requests, true), |p| terrain.sample(p)).unwrap()
}

fn bay(edge: u32, run: u32, bay: u32) -> Part {
    Part::Curtain { edge, run, bay }
}

fn body(plan: &WallPlan, part: Part) -> &Masonry {
    plan.masonry.iter().find(|m| m.part == part).unwrap()
}

fn change(plan: &mut WallPlan, part: Part) -> &mut Masonry {
    plan.masonry.iter_mut().find(|m| m.part == part).unwrap()
}

fn on_face(plan: &WallPlan, face: Face, t: f64) -> Xz {
    let outline = body(plan, face.part).outline;
    let i = usize::from(face.edge);
    let (a, b) = (outline[i], outline[(i + 1) % 4]);
    std::array::from_fn(|k| a[k] + t * (b[k] - a[k]))
}

// Independent horizontal ray parity, including other nearby solids outside
// the returned subset. The large collision boxes would give different owners.
fn encloses(m: &Masonry, [x, z]: Xz) -> bool {
    let mut inside = false;
    for i in 0..4 {
        let [a, u] = m.outline[i];
        let [b, v] = m.outline[(i + 1) % 4];
        if (u > z) != (v > z) && x < a + (b - a) * (z - u) / (v - u) {
            inside = !inside;
        }
    }
    inside
}

fn rows(cut: &TowerChains) -> Vec<Frontage> {
    let mut rows = cut.covered.clone();
    rows.extend(cut.chains[0].frontages(STREET, 1));
    rows.extend(cut.chains[1].frontages(STREET, 3));
    rows
}

fn verify_ledger(full: &WallPlan, cut: &TowerChains) {
    let mut faces: BTreeMap<_, Vec<_>> = cut.plan.faces().map(|f| (f, Vec::new())).collect();
    for row in rows(cut) {
        let source = body(full, row.face.part);
        assert_eq!(row.solid, source.solid);
        assert_eq!(body(&cut.plan, source.part).datum, source.datum);
        let expected = match row.contact {
            Contact::Covered { by } => Some(by),
            Contact::Street { .. } => None,
        };
        let [lo, hi] = row.along;
        assert!(lo < hi);
        for fraction in [0.01, 0.5, 0.99] {
            let at = on_face(full, row.face, lo + fraction * (hi - lo));
            let mut owners = full
                .masonry
                .iter()
                .filter(|m| m.part != source.part && encloses(m, at))
                .map(|m| m.solid);
            assert_eq!(owners.next(), expected, "{row:?} at {at:?}");
            assert_eq!(owners.next(), None);
        }
        faces.get_mut(&row.face).unwrap().push(row.along);
    }
    for (face, mut intervals) in faces {
        intervals.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut cursor = 0.;
        for [lo, hi] in intervals {
            assert_eq!(lo, cursor, "{face:?}");
            cursor = hi;
        }
        assert_eq!(cursor, 1., "{face:?}");
    }
    for (tower, chain) in cut.chains.iter().enumerate() {
        assert_eq!(
            chain.tower,
            Part::Flank(cut.plan.gates[0].gate, tower as u8 + 1)
        );
        assert_eq!(chain.xz.len(), chain.spans.len() + 1);
        for (pair, span) in chain.xz.windows(2).zip(&chain.spans) {
            let mut along = span.along;
            if span.reverse {
                along.reverse();
            }
            for (&p, t) in pair.iter().zip(along) {
                let at = on_face(full, span.face, t);
                assert_eq!(p.map(|v| v as f32), at.map(|v| v as f32));
            }
        }
    }
}

#[test]
fn river_keeps_one_buried_end_and_one_projecting_end_in_both_cities() {
    for profile in PROFILES {
        let full = ring_plan(profile);
        let cut = full.tower_chains(Gate::River).unwrap();
        assert_eq!(cut.plan.gates.len(), 1);
        assert_eq!(cut.plan.height_samples, full.height_samples);
        assert!(cut.buffer_bytes() > cut.plan.buffer_bytes());
        assert_eq!(cut.plan.masonry.len(), 11);
        assert_eq!(cut.plan.faces().count(), 28);
        assert_eq!(cut.covered.len(), 18);
        let [a, b] = &cut.chains;
        assert_eq!((a.spans.len(), b.spans.len()), (9, 13));
        assert_eq!(a.xz[0], body(&full, bay(4, 1, 29)).outline[3]);
        assert_eq!(a.xz[9], body(&full, bay(4, 1, 29)).outline[0]);
        assert_eq!(b.xz[0], body(&full, bay(5, 0, 4)).outline[1]);
        assert_eq!(b.xz[13], body(&full, bay(5, 0, 4)).outline[2]);
        assert!(cut.covered.iter().any(|r| {
            r.face
                == Face {
                    part: bay(4, 1, 32),
                    edge: 1,
                }
                && r.along == [0., 1.]
                && matches!(r.contact, Contact::Covered { by } if Some(by) == key(a.tower))
        }));
        for (s, edge) in b.spans[5..8].iter().zip([0, 3, 2]) {
            assert_eq!(
                s.face,
                Face {
                    part: bay(5, 0, 0),
                    edge
                }
            );
        }
        let hidden = cut
            .covered
            .iter()
            .find(|r| {
                r.face
                    == Face {
                        part: b.tower,
                        edge: 0,
                    }
            })
            .unwrap();
        assert!(matches!(hidden.contact, Contact::Covered { by } if Some(by) == key(bay(5, 0, 0))));
        let width = (hidden.along[1] - hidden.along[0]) * 24.;
        close(width, 3.20533289);
        close(b.xz[5][0], -355.05022515);
        close(b.xz[8][0], -358.25555804);
        verify_ledger(&full, &cut);
    }
}

#[test]
fn reordered_host_keys_reach_both_sides_of_every_river_contact() {
    let mut full = ring_plan(Model::City);
    let original = full.tower_chains(Gate::River).unwrap();
    full.masonry.reverse();
    for (i, m) in full.masonry.iter_mut().enumerate() {
        m.solid = SolidId(90_000 + i as u64);
    }
    let cut = full.tower_chains(Gate::River).unwrap();
    for (a, b) in original.chains.iter().zip(&cut.chains) {
        assert_eq!(a.xz, b.xz);
        assert_eq!(a.spans.len(), b.spans.len());
        for (old, new) in a.spans.iter().zip(&b.spans) {
            assert_ne!(old.solid, new.solid);
            assert_eq!(old.face, new.face);
            assert_eq!(old.along, new.along);
        }
    }
    verify_ledger(&full, &cut);
}

#[test]
fn stone_includes_the_clear_first_bay_and_keeps_the_sloping_shoulder() {
    let full = ring_plan(Model::City);
    let cut = full.tower_chains(Gate::Stone).unwrap();
    let [a, b] = &cut.chains;
    let end = bay(1, 0, 0);
    let tower = Rect::bounds(&body(&full, a.tower).outline);
    assert!(body(&full, end).outline.iter().all(|p| p[1] > tower.max[1]));
    assert_eq!(a.spans.iter().filter(|s| s.face.part == end).count(), 3);
    assert_eq!(a.spans[0].face.part, bay(1, 0, 4));
    assert_eq!(b.spans[0].face.part, bay(0, 0, 25));
    let outer = body(&cut.plan, bay(0, 0, 26));
    assert_eq!(outer.datum[1], cut.plan.gates[0].seat.world_y);
    assert!(outer.datum[0] > outer.datum[1]);
    verify_ledger(&full, &cut);
}

#[test]
fn harne_changes_axis_and_orders_by_tower_suffix_even_with_shuffled_stones() {
    let mut full = ring_plan(Model::City);
    let original = full.tower_chains(Gate::Harne).unwrap();
    full.masonry.reverse();
    full.gates.reverse();
    let cut = full.tower_chains(Gate::Harne).unwrap();
    assert_eq!(original.chains, cut.chains);
    let [a, b] = &cut.chains;
    let x = Gate::Harne.center()[0];
    assert!(a.xz.iter().all(|p| p[0] > x));
    assert!(b.xz.iter().all(|p| p[0] < x));
    verify_ledger(&full, &cut);
}

#[test]
fn wool_meets_a_diamond_instead_of_the_curtain_and_reed_has_no_pair() {
    let full = ring_plan(Model::Flat);
    let tower = Part::Flank(Gate::Wool, 1);
    let other = Part::Tower(26);
    let edge = Rect::bounds(&body(&full, tower).outline).min[1];
    let tip = Rect::bounds(&body(&full, other).outline).max[1];
    close(tip - edge, 3.48528);
    assert_eq!(
        full.tower_chains(Gate::Wool).unwrap_err(),
        TowerFault::Pair { tower, other }
    );
    let mut without = full.clone();
    without.masonry.retain(|m| m.part != other);
    assert_eq!(
        without.tower_chains(Gate::Wool).unwrap_err(),
        TowerFault::Detached(tower)
    );
    assert_eq!(
        full.tower_chains(Gate::Reed).unwrap_err(),
        TowerFault::Gate(Gate::Reed)
    );
    let local = prepare(Gate::River, Model::Flat);
    assert_eq!(
        local.tower_chains(Gate::River).unwrap_err(),
        TowerFault::Detached(Part::Flank(Gate::River, 1))
    );
}

// Close only the test patch. The west and east limits are the real ends
// of the four metre River lane. No floor is supplied under the stone.
fn river_patch(model: Model, flip: [bool; 2]) -> (TowerChains, StreetSurface) {
    let terrain = Terrain::new(model).unwrap();
    let mut cut = ring_plan(model).tower_chains(Gate::River).unwrap();
    let [a, b] = &cut.chains;
    let lane = cut.plan.gates[0].lane.unwrap();
    let connect = |p: Xz, x: f64, q: Xz| [p, [x, p[1]], [x, q[1]], q];
    let east = connect(*a.xz.last().unwrap(), lane.max[0], b.xz[0]);
    let west = connect(*b.xz.last().unwrap(), lane.min[0], a.xz[0]);
    for (chain, reversed) in cut.chains.iter_mut().zip(flip) {
        if reversed {
            chain.reverse();
        }
    }
    let edges = [
        border(1, &cut.chains[0].xz, EdgeKind::Wall),
        border(2, &east, EdgeKind::Limit),
        border(3, &cut.chains[1].xz, EdgeKind::Wall),
        border(4, &west, EdgeKind::Limit),
    ];
    let outer = [
        EdgeRef {
            id: 1,
            reverse: flip[0],
        },
        EdgeRef::forward(2),
        EdgeRef {
            id: 3,
            reverse: flip[1],
        },
        EdgeRef::forward(4),
    ];
    let surface = StreetSurface::build(
        &StreetInput {
            patches: &[ground(28, &outer, 2.)],
            edges: &edges,
            pads: &cut.plan.pads().collect::<Vec<_>>(),
            links: &[],
        },
        |p| terrain.sample(p),
    )
    .unwrap();
    (cut, surface)
}

#[test]
fn actual_river_patch_owns_every_refined_wall_slot_once_both_ways() {
    for (model, flip) in [
        (Model::City, [false, false]),
        (Model::City, [false, true]),
        (Model::Flat, [true, true]),
    ] {
        let (cut, surface) = river_patch(model, flip);
        let mut contacts = rows(&cut);
        contacts.reverse();
        let out = fit(
            &cut.plan,
            &SurfaceView {
                surface: &surface,
                frontages: &contacts,
            },
        )
        .unwrap();
        assert_eq!(out.stats.static_solids, 12);
        assert_eq!(out.stats.cap_triangles, 76);
        assert_eq!(out.stats.covered_intervals, 18);
        assert_eq!(out.stats.inset_triangles, 30);
        assert_eq!((out.stats.leaves, out.stats.barriers), (2, 1));
        assert!(out.panels.len() > 22);
        let mut slots = BTreeSet::new();
        for boundary in [1, 3] {
            for part in &surface.boundary(STREET, boundary).unwrap().parts {
                assert!(slots.insert(part.forward.or(part.reverse).unwrap()));
            }
        }
        for panel in &out.panels {
            assert!(slots.remove(&panel.slot));
            let t = &surface.triangles()[panel.slot.triangle as usize];
            for v in panel.bottom {
                assert!(
                    t.corners
                        .iter()
                        .any(|&i| surface.vertices()[i as usize] == v)
                );
            }
        }
        assert!(slots.is_empty());
        assert!(surface.point_on(STREET, [-353.375, -94.625]).is_some());
        // This is the end projecting into the gate. There is ground on
        // either side of it, but no triangles through its visible width.
        assert!(surface.point_on(STREET, [-357., -82.]).is_none());
        for x in [-360., -354.] {
            assert!(surface.point_on(STREET, [x, -82.]).is_some());
        }
    }
}

#[test]
fn river_fit_rejects_missing_inset_wrong_chain_and_wrong_floor() {
    let (mut cut, surface) = river_patch(Model::Flat, [true, false]);
    let bind = |p: &WallPlan, frontages: &[Frontage]| {
        fit(
            p,
            &SurfaceView {
                surface: &surface,
                frontages,
            },
        )
        .unwrap_err()
    };
    let mut missing = rows(&cut);
    let r = missing.remove(0);
    assert_eq!(
        bind(&cut.plan, &missing),
        WallFault::Partition {
            face: r.face,
            at: r.along[0]
        }
    );
    let mut wrong = rows(&cut);
    let face = Face {
        part: bay(4, 1, 29),
        edge: 0,
    };
    let bad = wrong.iter_mut().find(|r| r.face == face).unwrap();
    let Contact::Street { boundary, .. } = &mut bad.contact else {
        panic!()
    };
    *boundary = 3;
    assert!(matches!(bind(&cut.plan, &wrong), WallFault::Mismatch { face: f, .. } if f == face));
    cut.plan.gates[0].seat.world_y += 0.1;
    assert!(matches!(
        bind(&cut.plan, &rows(&cut)),
        WallFault::UnevenFloor {
            gate: Gate::River,
            ..
        }
    ));
}

#[test]
fn reversing_a_split_face_preserves_its_increasing_source_interval() {
    let full = ring_plan(Model::Flat);
    let mut cut = full.tower_chains(Gate::River).unwrap();
    let orig = cut.chains.clone();
    for chain in &mut cut.chains {
        chain.reverse();
    }
    verify_ledger(&full, &cut);
    let chain: &TowerChain = &cut.chains[1];
    let span: TowerSpan = chain.spans[7];
    assert_eq!(
        span.face,
        Face {
            part: bay(5, 0, 0),
            edge: 0
        }
    );
    close(span.along[1], 0.77683609);
    assert!(!span.reverse);
    assert!(matches!(
        chain.frontages(STREET, 42).nth(7).unwrap().contact,
        Contact::Street {
            support: STREET,
            boundary: 42,
            segment: 7,
            reverse: false,
            ..
        }
    ));
    for chain in &mut cut.chains {
        chain.reverse();
    }
    assert_eq!(orig, cut.chains);
}

#[test]
fn even_a_gap_hidden_inside_the_second_tower_breaks_the_run() {
    let full = ring_plan(Model::Flat);
    let joint = bay(5, 0, 2);
    let mut missing = full.clone();
    missing.masonry.retain(|m| m.part != joint);
    assert!(matches!(missing.tower_chains(Gate::River),
        Err(TowerFault::Gap { face, .. }) if face.part == bay(5, 0, 3)));
    for cap in [false, true] {
        let mut split = full.clone();
        let body = change(&mut split, joint);
        let Form::Curtain { walk, .. } = &mut body.form else {
            panic!()
        };
        let corner = if cap {
            &mut walk[0]
        } else {
            &mut body.outline[0]
        };
        corner[0] += 0.001;
        assert!(matches!(split.tower_chains(Gate::River),
            Err(TowerFault::Gap { face, .. }) if face.part == joint));
    }
}

#[test]
fn wrong_throat_pair_and_reused_solid_are_not_valid_provenance() {
    let full = ring_plan(Model::City);
    let tower = Part::Flank(Gate::River, 2);
    for other in [Part::Flank(Gate::Stone, 1), bay(5, 0, 1)] {
        let mut wrong = full.clone();
        let river = wrong
            .gates
            .iter_mut()
            .find(|g| g.gate == Gate::River)
            .unwrap();
        river.opening.as_mut().unwrap().sides[1] = other;
        assert_eq!(
            wrong.tower_chains(Gate::River).unwrap_err(),
            TowerFault::Pair { tower, other }
        );
    }
    let mut wrong = full.clone();
    let solid = body(&wrong, tower).solid;
    change(&mut wrong, bay(5, 0, 2)).solid = solid;
    assert_eq!(
        wrong.tower_chains(Gate::River).unwrap_err(),
        TowerFault::DuplicateSolid(solid)
    );
}

#[test]
fn a_rigid_tower_or_one_unlocked_joint_at_a_different_height_is_rejected() {
    let full = ring_plan(Model::City);
    let part = Part::Flank(Gate::River, 1);
    let mut wrong = full.clone();
    let expected = body(&wrong, part).datum[0];
    let actual = expected + 0.001;
    change(&mut wrong, part).datum = [actual; 4];
    assert_eq!(
        wrong.tower_chains(Gate::River).unwrap_err(),
        TowerFault::Height {
            part,
            expected,
            actual
        }
    );

    let mut wrong = full.clone();
    let part = bay(0, 0, 26);
    let m = change(&mut wrong, part);
    let expected = m.datum[0];
    let actual = expected - 0.001;
    m.datum[0] = actual;
    m.datum[3] = actual;
    assert_eq!(
        wrong.tower_chains(Gate::Stone).unwrap_err(),
        TowerFault::Height {
            part,
            expected,
            actual
        }
    );
}

#[test]
fn additional_terminal_or_duplicate_real_bay_is_ambiguous() {
    let mut full = ring_plan(Model::Flat);
    let part = bay(5, 0, 1);
    let duplicate = *body(&full, part);
    full.masonry.push(duplicate);
    assert_eq!(
        full.tower_chains(Gate::River).unwrap_err(),
        TowerFault::Duplicate(part)
    );
    full.masonry.pop();
    let Form::Curtain { ends, .. } = &mut change(&mut full, part).form else {
        panic!()
    };
    ends[0] = true;
    assert!(matches!(full.tower_chains(Gate::River),
        Err(TowerFault::Ambiguous { face, .. }) if face == Face { part, edge: 3 }));
}

// Move just the back of the first real flank up to the joint in its run.
// The throat, tower identifiers and both unmodified bays remain in place.
fn move_back(plan: &mut WallPlan, z: f64) {
    let m = change(plan, Part::Flank(Gate::River, 1));
    m.outline[0][1] = z;
    m.outline[1][1] = z;
    m.footprint = m.outline;
}

#[test]
fn a_joint_crossing_inside_a_tower_face_switches_covering_owner_exactly_once() {
    let mut full = ring_plan(Model::Flat);
    let m = body(&full, bay(4, 1, 30));
    let z = (m.outline[1][1] + m.outline[2][1]) * 0.5;
    move_back(&mut full, z);
    let cut = full.tower_chains(Gate::River).unwrap();
    let face = Face {
        part: cut.chains[0].tower,
        edge: 0,
    };
    let hidden: Vec<_> = cut.covered.iter().filter(|r| r.face == face).collect();
    assert_eq!(hidden.len(), 2);
    assert_eq!(hidden[0].along[1], hidden[1].along[0]);
    for (r, n) in hidden.iter().zip([31, 30]) {
        assert!(matches!(r.contact, Contact::Covered { by } if Some(by) == key(bay(4, 1, n))));
    }
    verify_ledger(&full, &cut);
}

#[test]
fn a_touching_end_and_a_distinct_cut_lost_in_f32_both_fail_closed() {
    let mut full = ring_plan(Model::Flat);
    let z = body(&full, bay(4, 1, 30)).outline[1][1];
    move_back(&mut full, z);
    assert!(matches!(
        full.tower_chains(Gate::River),
        Err(TowerFault::Ambiguous { .. })
    ));
    move_back(&mut full, z - 1e-8);
    assert!(matches!(
        full.tower_chains(Gate::River),
        Err(TowerFault::Precision { .. })
    ));
}
