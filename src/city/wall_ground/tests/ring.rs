use super::*;
use bevy::prelude::Vec2;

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
    // The wall lies there in three runs, wherever each of them begins.
    let old = &export.footprints;
    let run = |first: &Masonry, count: usize| {
        let ring = first.footprint.map(|p| p.map(|x| x as f32));
        let mut same = (0..old.len()).filter(|&i| old[i].as_slice() == ring.as_slice());
        let at = same.next().expect("the run is in the export");
        assert_eq!(same.next(), None, "{:?} is there twice", first.part);
        &old[at..at + count]
    };
    let requests = Gate::ALL.map(request);
    let mut reversed = requests;
    reversed.reverse();
    for model in PROFILES {
        let terrain = Terrain::new(model).unwrap();
        let p = plan(&input(&reversed, true), |xz| terrain.sample(xz)).unwrap();
        assert_eq!(p.gates.len(), 5);
        assert_eq!(p.masonry.len(), 354 + 24 + 9);
        let geometry = run(&p.masonry[0], 354)
            .iter()
            .chain(run(&p.masonry[354], 24))
            .chain(run(&p.masonry[354 + 24], 9));
        let faces = p.masonry.iter().flat_map(Masonry::faces).count();
        assert_eq!(faces, 2 * 354 + 2 * 10 + 4 * (24 + 9));
        let mut omitted: BTreeSet<_> = (1..=28).collect();
        let mut previous = None;
        for (body, expected) in p.masonry.iter().zip(geometry) {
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
            Model::City => [8.400107, 11.000206, 7.999561, 0.799961, 1.246341],
        };
        for ((entrance, id), y) in p.gates.iter().zip(Gate::ALL).zip(expected) {
            assert_eq!(entrance.gate, id);
            close(entrance.seat.world_y, y);
        }
    }
}

#[test]
fn five_actual_throats_and_no_passage_through_reed() {
    // The first two are as wide as the space between their towers, and of the others the ends of the wall take a little.
    for (gate, width, ends, by_the_wall) in [
        (Gate::River, 33., [-111., -78.], false),
        (Gate::Stone, 24., [82.5, 106.5], false),
        (Gate::Wool, 13.84, [-31.42, -17.58], true),
        (Gate::Harne, 13.836628, [3.528822, 17.36545], true),
    ] {
        let g = gate_at(gate);
        let opening = g.opening.unwrap();
        close(opening.width_m, width);
        let cross = 1 - gate.depth_axis();
        close(opening.strip.min[cross], ends[0]);
        close(opening.strip.max[cross], ends[1]);
        assert_eq!(g.store.unwrap().bottom_y, 8.5);
        assert_eq!(g.store.unwrap().top_y, 19.0);
        let wall = |side: &Part| matches!(side, Part::Curtain { .. });
        assert_eq!(opening.sides.iter().any(wall), by_the_wall, "{gate:?}");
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

/// Both gates at a corner of the wall had the end of its next side standing between their towers, until the
/// fifty-third build. Two bays of each went, and no other.
#[test]
fn the_wall_does_not_go_on_into_a_gate_round_the_corner() {
    let p = plan(&input(&Gate::ALL.map(request), true), |_| Some([0.; 3])).unwrap();
    let bays = |edge: u32| {
        let own = p.masonry.iter().filter_map(move |body| match body.part {
            Part::Curtain {
                edge: at,
                run: 0,
                bay,
            } if at == edge => Some(bay),
            _ => None,
        });
        own.collect::<Vec<_>>()
    };
    let polygon = &city().wall_polygon_xz;
    for (gate, edge) in [(Gate::Stone, 1), (Gate::River, 5)] {
        let [start, end] = [edge, edge + 1].map(|i| Vec2::from_array(polygon[i]));
        assert_eq!(crate::city::bays_in_a_gate(polygon, edge, start, end), 2);
        let count = (start.distance(end) / 8.).ceil() as u32;
        assert_eq!(bays(edge as u32), (2..count).collect::<Vec<_>>());

        // Between the towers there is nothing left of it, and both that went stood there.
        let towers = [1, 2].map(|n| {
            let own = |body: &&Masonry| body.part == Part::Flank(gate, n);
            Rect::bounds(&p.masonry.iter().find(own).unwrap().outline)
        });
        let [a, b] = if towers[0].min[1] < towers[1].min[1] {
            towers
        } else {
            [towers[1], towers[0]]
        };
        let passage = Rect {
            min: [a.min[0], a.max[1]],
            max: [a.max[0], b.min[1]],
        };
        for body in &p.masonry {
            if matches!(body.part, Part::Curtain { .. }) {
                let room = body.margin(passage).unwrap();
                assert!(room >= 0., "{:?} is {room} m into {gate:?}", body.part);
            }
        }
        let bay = start.distance(end) / count as f32;
        let way = (end - start).normalize();
        for n in 0..2 {
            let [u, v] = [n, n + 1].map(|k| start + way * bay * k as f32);
            let pad = Vec2::splat(0.65 * 3.2);
            let old = Rect {
                min: (u.min(v) - pad).as_dvec2().to_array(),
                max: (u.max(v) + pad).as_dvec2().to_array(),
            };
            assert!(old.touches(passage), "bay {n} of {gate:?}");
        }
    }
    // The other sides begin at a corner without a gate, or at the far side of one.
    for edge in [0, 2, 3, 4, 6] {
        assert_eq!(bays(edge)[0], 0, "edge {edge}");
    }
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
    assert!(nav().is_walkable(353.24, 94.625) && !nav().is_walkable(353.26, 94.625));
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

/// One bay alone, on ground that falls along it and across it.
#[test]
fn the_stone_of_a_bay_is_drawn_outwards_from_its_foot_to_its_walk() {
    let long = |half: f64| {
        let (min, max) = ([-4., -half], [4., half]);
        Rect { min, max }.corners()
    };
    let part = Part::Curtain {
        edge: 2,
        run: 1,
        bay: 0,
    };
    let bay = WallPlan {
        gates: vec![],
        masonry: vec![Masonry {
            part,
            solid: key(part).unwrap(),
            outline: long(1.6),
            footprint: long(1.6),
            datum: [2.84, 3.16, 3.16, 2.84],
            form: Form::Curtain {
                ends: [true, true],
                walk: long(2.35),
            },
        }],
    };
    let out = stand::raise(&bay, &|p| 3. + 0.04 * p.x - 0.02 * p.y);
    assert_eq!(
        (out.solids.len(), out.caps.len(), out.skirts.len()),
        (1, 1, 4)
    );
    let foot = 2.808 - f64::from(stand::FOOT_M);
    close(out.solids[0].bottom_y.into(), foot);
    close(out.solids[0].top_y.into(), 17.66);
    let cap = out.caps[0];
    assert_eq!(cap.solid, out.solids[0].solid);
    for (top, bottom) in cap.top.iter().zip(&cap.bottom) {
        close(f64::from(top[1] - bottom[1]), 0.24);
        close(top[1].into(), 17.24 + 0.04 * f64::from(top[0]));
    }
    for wall in &out.skirts {
        for ([_, low, _], [x, high, _]) in wall.bottom.into_iter().zip(wall.top) {
            close(low.into(), foot);
            close(high.into(), 17. + 0.04 * f64::from(x));
        }
    }
    let mut limestone = crate::city::MeshData::default();
    let mut paving = crate::city::MeshData::default();
    out.append_mesh(&mut limestone, &mut paving);
    assert_eq!((limestone.indices.len(), paving.indices.len()), (24, 36));
    for (&[x, _, z], &[nx, ny, nz]) in limestone.positions.iter().zip(&limestone.normals) {
        assert_eq!(ny, 0.);
        assert!(nx * x + nz * z > 0.);
    }
    assert!(paving.normals[0][1] > 0.);
    assert!(paving.normals[6][1] < 0.);
    let mut uvs = paving.uvs.iter().chain(&limestone.uvs).flatten();
    assert!(uvs.all(|x| x.is_finite()));
}
