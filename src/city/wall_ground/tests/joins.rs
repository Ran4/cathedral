use super::*;
use crate::city::MeshData;

#[test]
fn one_rigid_gate_seat_and_one_owner_per_final_interval() {
    for model in PROFILES {
        for gate in Gate::ALL {
            let (out, street) = approach(gate, model);
            let g = out.gates[0];
            let y = g.datum_y;
            let towers = if gate == Gate::Reed { 1 } else { 2 };
            let counts = out.stats;
            assert_eq!(counts.height_samples, 1);
            assert_eq!(
                counts.static_solids,
                towers + usize::from(gate != Gate::Reed)
            );
            assert_eq!(counts.passages, usize::from(gate != Gate::Reed));
            assert_eq!(
                counts.barriers,
                usize::from(matches!(gate, Gate::Stone | Gate::River))
            );
            assert_eq!(counts.leaves, 2 * counts.barriers);
            assert!(counts.candidates >= counts.tested_triangles);
            assert_eq!(counts.panel_triangles, 0);
            let mut slots = BTreeSet::new();
            for panel in &out.panels {
                assert!(slots.insert(panel.slot));
                assert_eq!(panel.support, STREET);
                assert_eq!(panel.bottom, panel.top);
                assert!(panel.bottom.iter().all(|q| q[1] == y));
                assert_eq!(panel.other, None);
                let chain = street.boundary(STREET, panel.boundary).unwrap();
                assert!(chain.parts.contains(&panel.source));
                assert_eq!(
                    Some(panel.slot),
                    panel.source.forward.or(panel.source.reverse)
                );
                assert_eq!(key(panel.face.part), Some(panel.solid));
            }
            assert_eq!(slots.len(), counts.contacts);
            let num_sides: usize = (2..2 + towers)
                .map(|id| street.boundary(STREET, id as u32).unwrap().parts.len())
                .sum();
            assert_eq!(counts.contacts, num_sides);
            for solid in &out.solids {
                assert_eq!(solid.datum_y, y);
                match solid.part {
                    Part::Store(_) => {
                        assert_eq!(solid.bottom_y, y + 8.5);
                        assert_eq!(solid.top_y, y + 19.0);
                    }
                    Part::Flank(_, _) => {
                        assert_eq!(solid.bottom_y, y);
                        assert_eq!(
                            solid.top_y,
                            y + if gate == Gate::Reed { 21.2 } else { 24.2 }
                        );
                    }
                    _ => panic!("unexpected solid"),
                }
            }
            if let Some(b) = g.barrier {
                assert_eq!(b.center()[1], y + 3.6);
                assert_eq!(b.hinges().map(|p| p[1]), [y; 2]);
                let floor = g.floor(&street, b.floor()).unwrap();
                assert_eq!([floor.min_y, floor.max_y], [f64::from(y); 2]);
                if let Some(bar) = b.bar {
                    assert_eq!(bar.locked_y, y + 3.25);
                    assert_eq!(bar.raised_y, y + 7.82);
                }
            }
        }
    }
}

#[test]
fn unseated_river_leaf_is_cut_by_the_rise_after_the_tower() {
    let p = prepare(Gate::River, Model::City);
    let terrain = Terrain::new(Model::City).unwrap();
    let far = [-337.08, -78.];
    close((terrain.sample(far).unwrap()[0] - 0.8) * 1000., 2.74354);
    let bounds = district(Gate::River);
    let (street, rows) = around(&p, bounds, 1.5, false, |xz| terrain.sample(xz));
    assert!(matches!(
        fit(
            &p,
            &SurfaceView {
                surface: &street,
                frontages: &rows
            }
        ),
        Err(WallFault::UnevenFloor {
            gate: Gate::River,
            ..
        })
    ));
    let (out, locked) = approach(Gate::River, Model::City);
    let level = f64::from(out.gates[0].datum_y);
    // The street through the gate is already a few millimetres off. The leaves meet more.
    let leaves = p.gates[0].barrier.unwrap().floor();
    let rough = p.gates[0].place().floor(&street, leaves).unwrap();
    assert!(rough.max_y > level + 0.01, "{rough:?}");
    assert_eq!(locked.point_on(STREET, far).unwrap().world_y, level);
    let beyond = out.gates[0].floor(&locked, square([-336., -92.], 0.4));
    assert!(beyond.unwrap().max_y > level);
}

fn one_box() -> WallPlan {
    let outline = Rect {
        min: [-4., -1.6],
        max: [4., 1.6],
    }
    .corners();
    let walk = Rect {
        min: [-4., -2.35],
        max: [4., 2.35],
    }
    .corners();
    let part = Part::Curtain {
        edge: 2,
        run: 1,
        bay: 0,
    };
    WallPlan {
        gates: vec![],
        height_samples: 2,
        masonry: vec![Masonry {
            part,
            solid: key(part).unwrap(),
            outline,
            footprint: outline,
            datum: [2.84, 3.16, 3.16, 2.84],
            form: Form::Curtain {
                ends: [true, true],
                walk,
            },
        }],
    }
}

fn plane([x, z]: Xz) -> Option<[f64; 3]> {
    Some([3.0 + 0.04 * x - 0.02 * z, 0.04, -0.02])
}

#[test]
fn nonplanar_contact_uses_the_delivered_mesh_and_winds_outward() {
    let p = one_box();
    let mut previous = 0;
    for spacing in [2., 0.75] {
        let (street, rows) = around(&p, square([0., 0.], 8.), spacing, false, plane);
        close(street.point_on(STREET, [5., -2.]).unwrap().world_y, 3.24);
        assert!(street.point_on(STREET, [0., 0.]).is_none());
        let out = fit(
            &p,
            &SurfaceView {
                surface: &street,
                frontages: &rows,
            },
        )
        .unwrap();
        assert_eq!(
            out.stats.contacts,
            street.boundary(STREET, 2).unwrap().parts.len()
        );
        assert_eq!(out.stats.panel_triangles, 2 * out.stats.contacts);
        assert!(out.stats.contacts > previous);
        previous = out.stats.contacts;
        assert_eq!(out.solids.len(), 1);
        assert_eq!(out.caps.len(), 1);
        close(out.solids[0].bottom_y.into(), 2.808);
        close(out.solids[0].top_y.into(), 17.66);
        let cap = out.caps[0];
        assert_eq!(cap.solid, out.solids[0].solid);
        for (i, p) in cap.top.iter().enumerate() {
            close(p[1] as f64 - cap.bottom[i][1] as f64, 0.24);
            close(p[1].into(), 17.24 + 0.04 * p[0] as f64);
        }
        let mut limestone = MeshData::default();
        let mut paving = MeshData::default();
        out.append_mesh(&mut limestone, &mut paving);
        assert_eq!(limestone.indices.len(), 3 * out.stats.panel_triangles);
        assert_eq!(paving.indices.len(), 36);
        for panel in &out.panels {
            for [x, y, z] in panel.bottom {
                close(y as f64, 3. + 0.04 * x as f64 - 0.02 * z as f64);
                assert!(street.vertices().contains(&[x, y, z]));
            }
            for [x, y, _] in panel.top {
                close(y.into(), 17. + 0.04 * x as f64);
            }
        }
        for (&[x, _, z], &[nx, ny, nz]) in limestone.positions.iter().zip(&limestone.normals) {
            assert_eq!(ny, 0.);
            assert!(nx * x + nz * z > 0.);
        }
        assert!(paving.normals[0][1] > 0.);
        assert!(paving.normals[6][1] < 0.);
        assert!(
            paving
                .uvs
                .iter()
                .chain(&limestone.uvs)
                .flatten()
                .all(|x| x.is_finite())
        );
    }
}

#[test]
fn refinement_cannot_erase_or_duplicate_a_contact() {
    let p = one_box();
    let (street, rows) = around(&p, square([0., 0.], 8.), 1.25, false, plane);
    let bind = |r: &[Frontage]| {
        fit(
            &p,
            &SurfaceView {
                surface: &street,
                frontages: r,
            },
        )
    };
    let count = bind(&rows).unwrap().stats.contacts;
    let mut split = rows.clone();
    let mut start = split.pop().unwrap();
    let mut end = start;
    let cut = street.boundary(STREET, 2).unwrap().parts[0].t1;
    assert!((0.0..1.0).contains(&cut));
    start.along[1] = cut;
    end.along[0] = cut;
    if let Contact::Street { interval, .. } = &mut start.contact {
        interval[1] = cut;
    }
    if let Contact::Street { interval, .. } = &mut end.contact {
        interval[0] = cut;
    }
    split.extend([end, start]);
    assert_eq!(bind(&split).unwrap().stats.contacts, count);
    assert!(matches!(
        bind(&split[..split.len() - 1]),
        Err(WallFault::Partition { .. })
    ));
    split.push(start);
    assert!(matches!(bind(&split), Err(WallFault::Partition { .. })));
    let mut mismatch = rows.clone();
    if let Contact::Street { reverse, .. } = &mut mismatch[0].contact {
        *reverse = true;
    }
    assert!(matches!(bind(&mismatch), Err(WallFault::Mismatch { .. })));
    mismatch[0].contact = Contact::Covered {
        by: mismatch[0].solid,
    };
    assert!(matches!(bind(&mismatch), Err(WallFault::InvalidFace(_))));
    mismatch[0].contact = Contact::Covered { by: SolidId(777) };
    let covered = bind(&mismatch).unwrap();
    assert_eq!(covered.stats.covered_intervals, 1);
    assert_eq!(covered.stats.inset_triangles, 2);
    assert_eq!(covered.insets[0].by, SolidId(777));
    assert_eq!(covered.insets[0].face, mismatch[0].face);
    assert_eq!(covered.insets[0].solid, mismatch[0].solid);
    let mut invalid = rows.clone();
    if let Contact::Street { support, .. } = &mut invalid[0].contact {
        *support = DECK;
    }
    assert!(matches!(
        bind(&invalid),
        Err(WallFault::InvalidContact { .. })
    ));
    invalid[0].solid = SolidId(0);
    assert!(matches!(bind(&invalid), Err(WallFault::Partition { .. })));

    let mut duplicate = p.clone();
    let mut extra = duplicate.masonry[0];
    extra.part = Part::Tower(99);
    extra.solid = SolidId(99);
    duplicate.masonry.push(extra);
    let mut both = rows.clone();
    both.extend(rows.iter().copied().map(|mut row| {
        row.face.part = extra.part;
        row.solid = extra.solid;
        row
    }));
    assert!(matches!(
        fit(
            &duplicate,
            &SurfaceView {
                surface: &street,
                frontages: &both
            }
        ),
        Err(WallFault::ClaimedTwice(_))
    ));
}

#[test]
fn higher_deck_and_four_good_corners_do_not_fill_a_hole_under_one_wheel() {
    let entrance = gate_at(Gate::River);
    let sweep = entrance
        .crossing(load(-94.625), Travel::IntoCity, OPEN)
        .unwrap();
    let area = sweep.footprint(-357.375, -339.875).unwrap();
    let outline = closed(district(Gate::River).corners());
    let hole = closed(square([-353., -95.625], 0.125).corners());
    let raised = closed(square([-353., -95.625], 4.).corners());
    let edges = [
        border(1, &outline, EdgeKind::Limit),
        border(2, &hole, EdgeKind::Hole),
        border(3, &raised, EdgeKind::Limit),
    ];
    let street = StreetSurface::build(
        &StreetInput {
            patches: &[
                Patch {
                    holes: &[&[EdgeRef::reversed(2)]],
                    ..ground(1, &[EdgeRef::forward(1)], 2.)
                },
                Patch {
                    profile: Profile::Level { world_y: 4.25 },
                    support: DECK,
                    ..ground(2, &[EdgeRef::forward(3)], 2.)
                },
            ],
            edges: &edges,
            ..Default::default()
        },
        |_| Some([0.; 3]),
    )
    .unwrap();
    for q in area.corners().into_iter().chain([[-353., -94.625]]) {
        assert_eq!(street.point_on(STREET, q).unwrap().world_y, 0.);
    }
    assert!(street.point_on(STREET, [-353., -95.625]).is_none());
    assert_eq!(
        street.point_on(DECK, [-353., -95.625]).unwrap().world_y,
        4.25
    );
    let err = entrance.floor(&street, area).unwrap_err();
    let WallFault::MissingFloor {
        missing_m2,
        support: STREET,
        ..
    } = err
    else {
        panic!("{err}")
    };
    close(missing_m2, 0.0625);
    assert!(matches!(
        entrance.floor(&street, square([-383., -94.5], 0.35)),
        Err(WallFault::MissingFloor { .. })
    ));
    assert!(matches!(
        entrance.floor(&street, square([-353., -94.5], 1e-8)),
        Err(WallFault::InvalidGate(_))
    ));
}

/// A candidate *handoff* only. The deck belongs to the waterfront owner.
/// Unequal resolution and opposite source directions must give the same cut.
fn shore(model: Model, both_ways: bool, rise: f64) -> StreetSurface {
    let terrain = Terrain::new(model).unwrap();
    let (a, b) = ([-402.5, -106.5], [-402.5, -102.5]);
    let raw_flat = model == Model::Flat && !both_ways;
    let kind = if raw_flat || rise != 0. {
        EdgeKind::Threshold
    } else {
        EdgeKind::Ramp
    };
    let outward = [a, b];
    let inward = [b, a];
    let water = [b, [-421.6, -102.5], [-421.6, -106.5], a];
    let land = [a, [-386., -106.5], [-386., -102.5], b];
    let edges = [
        border(1, &outward, kind),
        border(2, &water, EdgeKind::Water),
        border(3, &inward, kind),
        border(4, &land, EdgeKind::Limit),
    ];
    let l = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let r = [EdgeRef::forward(3), EdgeRef::forward(4)];
    let links = [
        Link {
            id: LinkId(17),
            from: DECK,
            from_edge: l[0],
            to: STREET,
            to_edge: EdgeRef::reversed(3),
        },
        Link {
            id: LinkId(18),
            from: STREET,
            from_edge: EdgeRef::reversed(3),
            to: DECK,
            to_edge: l[0],
        },
    ];
    let world_y = 0.355 + rise;
    // On N only, explicitly seat the dry side for the positive case.
    // The local taper is an input to T1B, never a rise added on readback.
    let pad = Pad {
        id: 5,
        support: STREET,
        world_y: 0.355,
        blend_m: 12.,
        xz: &[a, [-402.25, -106.5], [-402.25, -102.5], b],
    };
    StreetSurface::build(
        &StreetInput {
            patches: &[
                Patch {
                    profile: Profile::Level { world_y },
                    support: DECK,
                    ..ground(1, &l, 0.7)
                },
                ground(2, &r, 1.5),
            ],
            edges: &edges,
            links: if both_ways { &links } else { &links[..1] },
            pads: if model == Model::Flat && !raw_flat {
                std::slice::from_ref(&pad)
            } else {
                &[]
            },
        },
        |p| terrain.sample(p),
    )
    .unwrap()
}

#[test]
fn quay_five_ends_at_the_bank_and_needs_a_real_return_permission() {
    for model in PROFILES {
        let terrain = Terrain::new(model).unwrap();
        for outside in [
            [-419.6, -85.5],
            [-402.5001, -104.5],
            [350., 390.01],
            [10., -500.01],
        ] {
            assert!(terrain.sample(outside).is_none());
        }
        let one = shore(model, false, 0.);
        let seam = one.boundary(DECK, 1).unwrap();
        assert!(seam.parts.len() > 2);
        for part in &seam.parts {
            let from = part.forward.or(part.reverse).unwrap();
            if model == Model::Flat {
                // N retains the old 355 mm difference. A directed edge
                // cannot turn a high deck into a flush crossing.
                assert_eq!(handoff(&one, from), Err(WallFault::NoHandoff(from)));
            } else {
                let (id, back) = handoff(&one, from).unwrap();
                assert_eq!(id, LinkId(17));
                assert_eq!(one.edge(back).unwrap().other, Some(from));
                assert_eq!(handoff(&one, back), Err(WallFault::NoHandoff(back)));
            }
        }
        let two = shore(model, true, 0.);
        for part in &two.boundary(DECK, 1).unwrap().parts {
            let slot = part.forward.or(part.reverse).unwrap();
            assert_eq!(two.edge(slot).unwrap().kind, EdgeKind::Ramp);
            let (_, back) = handoff(&two, slot).unwrap();
            assert_eq!(handoff(&two, back), Ok((LinkId(18), slot)));
        }
        let high = shore(model, true, 0.095);
        let edge = high.boundary(DECK, 1).unwrap().parts[0];
        let slot = edge.forward.or(edge.reverse).unwrap();
        assert_eq!(handoff(&high, slot), Err(WallFault::NoHandoff(slot)));
    }
}

#[test]
fn the_shed_gap_connects_the_landward_strip_to_river_28_and_29() {
    // Shed 05 and 06 are in build_ground and the collision export, outside
    // the cadastral building list. Use their actual f32 solid corners.
    #[derive(serde::Deserialize)]
    struct Export {
        footprints: Vec<Vec<[f32; 2]>>,
    }
    let old: Export = serde_json::from_str(include_str!(
        "../../../../assets/world/collision_footprints.json"
    ))
    .unwrap();
    let shed = |i: usize| {
        let v = &old.footprints[i - 1];
        Rect {
            min: v[0].map(f64::from),
            max: v[2].map(f64::from),
        }
    };
    let (a, b) = (shed(5), shed(6));
    let quay = [-419.6, -85.5];
    let gate = nav().node_xz(28);
    let next = nav().node_xz(29);
    let dx = gate[0] - quay[0];
    let dz = gate[1] - quay[1];
    let t = (a.min[0] - 0.352 - quay[0]) / dx;
    close(t * dx.hypot(dz), 9.739149);
    assert!(a.contains([a.min[0], quay[1] + t * dz]));
    let mid = (a.min[1] + b.max[1]) * 0.5;
    assert_eq!(a.min[1] - b.max[1], 11.);
    assert_eq!(mid, -104.5);
    assert_eq!(a.max[0], b.max[0]);
    let edge = a.max[0];
    let outline = [
        [-402.5, b.max[1]],
        [edge, b.max[1]],
        [edge, -140.],
        [-324., -140.],
        [-324., -49.],
        [edge, -49.],
        [edge, a.min[1]],
        [-402.5, a.min[1]],
        [-402.5, b.max[1]],
    ];
    for model in PROFILES {
        let terrain = Terrain::new(model).unwrap();
        let r = GateRequest {
            lane: Some([-96.625, -92.625]),
            ..request(Gate::River)
        };
        let p = plan(&input(&[r], false), |q| terrain.sample(q)).unwrap();
        let anchor = p.gates[0].approaches().unwrap();
        assert_eq!(anchor.outside, [[-366., -96.625], [-366., -92.625]]);
        assert_eq!(anchor.inside, [[-337., -96.625], [-337., -92.625]]);
        let (street, rows) = around_polygon(&p, &outline, 2., true, |q| terrain.sample(q));
        let out = fit(
            &p,
            &SurfaceView {
                surface: &street,
                frontages: &rows,
            },
        )
        .unwrap();
        let g = out.gates[0];
        let retreat = g.crossing(load(-94.625), Travel::IntoCity, SHUT).unwrap();
        assert!(retreat.before_swing(-366.));
        assert!(retreat.before_swing(-357.375));
        let back_out = retreat.footprint(-366., -357.375).unwrap();
        assert!(g.floor(&street, back_out).unwrap().triangles > 0);
        assert!(
            p.masonry
                .iter()
                .all(|body| body.margin(back_out).unwrap() > 0.)
        );
        assert!(street.point_on(STREET, quay).is_none());
        assert!(street.point_on(STREET, [-400., -95.]).is_none());
        let land = Rect {
            min: [-402.5, mid - 2.],
            max: [edge, mid + 2.],
        };
        assert!(g.floor(&street, land).unwrap().triangles > 0);
        // The roofs of the two sheds end 4.5 m from the middle of the passage,
        // so the wagon goes under the open sky. Even at the eaves there is
        // room for a man under them. The old cones met over the middle.
        let clear = 19. - f64::from(crate::city::SHED_EAVES.y);
        close(clear, 4.5);
        let under_eaves = g.floor(&street, square([-397.6, mid], clear)).unwrap();
        assert!(5.8 - under_eaves.max_y > 1.804);
        // Cover the slant by overlapping swept boxes. These audit the
        // reserved band, not the dynamics of turning a 10 m load.
        let bend = [-366., gate[1]];
        for (u, v) in [([edge, mid], bend), (bend, gate), (gate, next)] {
            let at =
                |i: usize| -> Xz { std::array::from_fn(|k| u[k] + (v[k] - u[k]) * i as f64 / 16.) };
            for i in 0..16 {
                let mut area = Rect::bounds(&[at(i), at(i + 1)]);
                area.min = area.min.map(|n| n - 1.312);
                area.max = area.max.map(|n| n + 1.312);
                assert!(g.floor(&street, area).unwrap().triangles > 0);
                assert!(p.masonry.iter().all(|body| body.margin(area).unwrap() > 0.));
            }
        }
        let y = street.point_on(STREET, gate).unwrap().world_y;
        close(y, g.datum_y as f64);
        if model != Model::Flat {
            assert!(street.point_on(STREET, next).unwrap().world_y > y);
        }
    }
}

#[test]
fn the_dry_apron_is_one_support_at_minus_366_in_both_directions() {
    let terrain = Terrain::new(Model::City).unwrap();
    let r = GateRequest {
        lane: Some([-96.625, -92.625]),
        ..request(Gate::River)
    };
    let p = plan(&input(&[r], false), |q| terrain.sample(q)).unwrap();
    let gate = &p.gates[0];
    let joins = gate.approaches().unwrap();
    let [a, b] = joins.outside;
    let [c, d] = joins.inside;
    // A clipped strip of the diagonal from the downstream shed corners.
    // The full street around it is wider to carry a turning body.
    let approach = [b, [-383., -101.19005], [-383., -105.19005], a];
    let throat = [a, c, d, b];
    let edges = [
        border(1, &joins.outside, EdgeKind::Seam),
        border(2, &approach, EdgeKind::Limit),
        border(3, &throat, EdgeKind::Limit),
    ];
    let paths = [
        [EdgeRef::forward(1), EdgeRef::forward(2)],
        [EdgeRef::reversed(1), EdgeRef::forward(3)],
    ];
    let street = StreetSurface::build(
        &StreetInput {
            patches: &[ground(1, &paths[0], 1.6), ground(2, &paths[1], 0.7)],
            pads: &[gate.seat.pad()],
            edges: &edges,
            links: &[],
        },
        |q| terrain.sample(q),
    )
    .unwrap();
    let section = street.boundary(STREET, 1).unwrap();
    assert!(section.parts.len() > 2);
    for &id in &section.corners {
        let [x, y, z] = street.vertices()[id as usize];
        assert_eq!([x, y], [-366., gate.seat.world_y as f32]);
        assert!((-96.625..=-92.625).contains(&z));
    }
    for part in &section.parts {
        let (a, b) = (part.forward.unwrap(), part.reverse.unwrap());
        for (u, v) in [(a, b), (b, a)] {
            let edge = street.edge(u).unwrap();
            assert_eq!(edge.kind, EdgeKind::Seam);
            assert_eq!(edge.other, Some(v));
            assert_eq!(edge.link, None);
            assert_eq!(handoff(&street, u), Err(WallFault::NoHandoff(u)));
        }
    }
    gate.place()
        .floor(&street, square([-366., -94.625], 0.352))
        .unwrap();
}
