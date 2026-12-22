use super::*;

#[test]
fn old_export_keeps_all_chunks_diamonds_and_gate_towers_in_place() {
    #[derive(serde::Deserialize)]
    struct Export {
        footprints: Vec<Vec<[f32; 2]>>,
    }
    let export: Export = serde_json::from_str(include_str!(
        "../../../../assets/world/collision_footprints.json"
    ))
    .unwrap();
    // The exported low band contains no overhead solids or animated gates.
    // These are comparison ranges in the old bake, not the host's keys.
    let old = &export.footprints;
    let geometry = old[340..698]
        .iter()
        .chain(&old[1824..1848])
        .chain(&old[764..773]);
    let requests = Gate::ALL.map(request);
    let mut reversed = requests;
    reversed.reverse();
    let mut counts = Vec::new();
    for model in PROFILES {
        let terrain = Terrain::new(model).unwrap();
        let p = plan(&input(&reversed, true), |xz| terrain.sample(xz)).unwrap();
        counts.push(p.height_samples);
        assert_eq!(p.gates.len(), 5);
        assert_eq!(p.masonry.len(), 358 + 24 + 9);
        assert_eq!(p.faces().count(), 2 * 358 + 2 * 10 + 4 * (24 + 9));
        let mut omitted: BTreeSet<_> = (1..=28).collect();
        let mut previous = None;
        for (body, expected) in p.masonry.iter().zip(geometry.clone()) {
            assert_eq!(
                body.footprint.map(|p| p.map(|x| x as f32)).as_slice(),
                expected.as_slice(),
                "{:?}",
                body.part
            );
            if model == Model::Flat {
                assert_eq!(body.datum, [0.; 4]);
            }
            match body.form {
                Form::Curtain { ends, walk } => {
                    let dist = |p: Xz, q: Xz| (q[0] - p[0]).hypot(q[1] - p[1]);
                    close(dist(body.outline[0], body.outline[3]), 3.2);
                    close(dist(walk[0], walk[3]), 4.7);
                    let at = |i: usize| (body.outline[i], walk[i], body.datum[i]);
                    if !ends[0] {
                        assert_eq!(previous, Some(at(0)));
                    }
                    previous = Some(at(1));
                }
                Form::Tower { shaft } => {
                    let Part::Tower(n) = body.part else { panic!() };
                    assert!(omitted.remove(&n));
                    let seed = crate::city::stable_hash(&format!("wall-tower-{}", n - 1));
                    assert_eq!(shaft, 18. + (seed % 500) as f32 / 100.);
                    assert_eq!(body.datum, [body.datum[0]; 4]);
                }
                Form::Flank { eave, ridge } => {
                    let reed = body.part == Part::Flank(Gate::Reed, 1);
                    assert_eq!(eave, if reed { 17. } else { 20. });
                    assert_eq!(ridge, eave + 4.2);
                }
            }
        }
        assert_eq!(omitted, BTreeSet::from([2, 6, 15, 18]));
        let expected = match model {
            Model::Flat => [0.; 5],
            Model::A => [8.4, 11., 8., 0.8, 1.25],
            Model::B => [10.1, 7.4, 5.5, 0.8, 1.45],
            Model::City => unreachable!(),
        };
        for ((entrance, id), y) in p.gates.iter().zip(Gate::ALL).zip(expected) {
            assert_eq!(entrance.gate, id);
            close(entrance.seat.world_y, y);
        }
    }
    assert!(counts.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(counts[0] < 358 + 10 + 24 + 5);
}

#[test]
fn five_actual_throats_and_no_passage_through_reed() {
    for (gate, width, ends) in [
        (Gate::River, 24.92, [-111., -86.08]),
        (Gate::Stone, 13.42, [93.08, 106.5]),
        (Gate::Wool, 13.84, [-31.42, -17.58]),
        (Gate::Harne, 13.836628, [3.528822, 17.36545]),
    ] {
        let g = gate_at(gate);
        let opening = g.opening.unwrap();
        close(opening.width_m, width);
        let cross = 1 - gate.depth_axis();
        close(opening.strip.min[cross], ends[0]);
        close(opening.strip.max[cross], ends[1]);
        assert_eq!(g.store.unwrap().bottom_y, 8.5);
        assert_eq!(g.store.unwrap().top_y, 19.0);
        assert!(
            opening
                .sides
                .iter()
                .any(|side| matches!(side, Part::Curtain { .. }))
        );
        let wrong = GateRequest {
            lane: Some([ends[0] - 0.1, ends[0] + 1.]),
            ..request(gate)
        };
        assert!(matches!(plan(&input(&[wrong], false), |_| Some([0.;3])),
            Err(WallFault::Obstruction { part, .. }) if part == opening.sides[0]));
    }

    let p = prepare(Gate::Reed, Model::Flat);
    let g = p.gates[0].place();
    assert!(g.opening.is_none() && g.store.is_none() && g.barrier.is_none());
    assert_eq!(g.blocked_by, Some(Part::Flank(Gate::Reed, 1)));
    let q = nav().node_xz(42);
    assert_eq!(q, [-309.125, -382.875]);
    assert!(nav().is_walkable(q[0], q[1]));
    let m = p.masonry[0];
    assert!(m.margin(square(Gate::Reed.center(), 0.35)).unwrap() < -6.);
    assert!(m.margin(square(q, 0.35)).unwrap() < 0.);
    close(m.margin(square(q, 0.352)).unwrap(), -0.066505);
    let wrong = GateRequest {
        lane: Some([-375., -374.]),
        ..request(Gate::Reed)
    };
    assert!(matches!(
        plan(&input(&[wrong], false), |_| Some([0.; 3])),
        Err(WallFault::Obstruction {
            part: Part::Flank(Gate::Reed, 1),
            ..
        })
    ));
}

#[test]
fn tower_contact_and_lost_trail_are_not_a_height_error() {
    // At the second bend the leader is clear. Recreating the axle from its
    // tangent puts the rear hub through the west face of gate_stone_2.
    for model in PROFILES {
        let p = prepare(Gate::Stone, model);
        let tower = p
            .masonry
            .iter()
            .find(|m| m.part == Part::Flank(Gate::Stone, 2))
            .unwrap();
        assert!(tower.margin(square([329.418, 121.992], 0.352)).unwrap() > 4.7);
        assert!(tower.margin(square([332.150, 116.033], 0.001)).unwrap() > 2.3);
        close(
            tower.margin(square([334.601, 117.838], 0.001)).unwrap(),
            -0.102,
        );
    }
    assert!(nav().is_walkable(-24.375, 337.725));
    for z in [342.275, 344.275] {
        assert!(!nav().is_walkable(-24.375, z));
    }
}

#[test]
fn no_fallback_for_missing_or_duplicate_identity_or_unknown_height() {
    let r = request(Gate::River);
    assert!(matches!(
        plan(&input(&[r], true), |_| Some([0.; 3])),
        Err(WallFault::InvalidPlan)
    ));
    assert!(matches!(
        plan(&input(&[r, r], false), |_| Some([0.; 3])),
        Err(WallFault::InvalidGate(_))
    ));
    assert!(matches!(
        plan(&input(&[r], false), |_| None),
        Err(WallFault::MissingHeight { .. })
    ));
    assert!(matches!(
        plan(&input(&[r], false), |_| Some([f64::NAN; 3])),
        Err(WallFault::InvalidHeight { .. })
    ));
    let gates = [r];
    let wrong = WallInput {
        solid_id: &|_| None,
        ..input(&gates, false)
    };
    assert!(matches!(
        plan(&wrong, |_| Some([0.; 3])),
        Err(WallFault::UnknownSolid(_))
    ));
    let repeated = WallInput {
        solid_id: &|_| Some(SolidId(5)),
        ..wrong
    };
    assert!(matches!(
        plan(&repeated, |_| Some([0.; 3])),
        Err(WallFault::DuplicateSolid(SolidId(5)))
    ));
}

#[test]
fn actual_defence_tower_keeps_its_shaft_and_lid_when_the_curtain_enters() {
    let gates = Gate::ALL.map(request);
    let terrain = Terrain::new(Model::B).unwrap();
    let full = plan(&input(&gates, true), |q| terrain.sample(q)).unwrap();
    let tower = *full
        .masonry
        .iter()
        .find(|m| m.part == Part::Tower(1))
        .unwrap();
    let local = WallPlan {
        masonry: vec![tower],
        gates: vec![],
        height_samples: 1,
    };
    let (street, mut rows) = around(&local, square([332.5, 339.5], 13.), 2., false, |q| {
        terrain.sample(q)
    });
    let chain = street.boundary(STREET, 2).unwrap();
    let part = chain.parts.iter().find(|p| p.segment == 3).unwrap();
    let split = part.t1;
    assert!((0.0..1.0).contains(&split));
    let by = key(Part::Curtain {
        edge: 0,
        run: 0,
        bay: 1,
    })
    .unwrap();
    let mut inset = rows[0];
    inset.along[1] = split;
    inset.contact = Contact::Covered { by };
    rows[0].along[0] = split;
    if let Contact::Street { interval, .. } = &mut rows[0].contact {
        interval[0] = split;
    }
    rows.push(inset);
    let out = fit(
        &local,
        &SurfaceView {
            surface: &street,
            frontages: &rows,
        },
    )
    .unwrap();
    let lid = out.solids[0].eave_y.unwrap();
    let high = out.insets[0];
    assert_eq!(high.top[0][1], lid);
    assert_eq!(
        high.top[1],
        out.panels.iter().find(|p| p.face.edge == 3).unwrap().top[0]
    );
    assert!(high.top[0][1] - high.bottom[0][1] > 17.9);
    assert_eq!(out.stats.contacts + 1, chain.parts.len());
    assert_eq!(out.stats.cap_triangles, 2);
    let mut stone = crate::city::MeshData::default();
    let mut paving = crate::city::MeshData::default();
    out.append_mesh(&mut stone, &mut paving);
    assert!(stone.positions.iter().rev().take(6).all(|p| p[1] == lid));
    assert!(paving.indices.is_empty());
    assert_eq!(
        stone.indices.len(),
        3 * (out.stats.panel_triangles + out.stats.inset_triangles + 2)
    );
}
