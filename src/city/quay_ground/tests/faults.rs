use super::*;

fn failure(p: &QuayPlan, surface: &StreetSurface, sides: &[Side]) -> QuayFault {
    fit(p, &SurfaceView { surface, sides })
        .err()
        .expect("broken grant was accepted")
}

#[test]
fn the_geometric_partner_alone_does_not_authorise_a_return() {
    let p = make(&[PAIR]);
    let gate = Gate::new(Model::City);
    let s = street(&p, &gate, Model::City, Edit::NoReturn).unwrap();
    let sides = p.sides(&s).unwrap();
    let k = keys(PAIR);
    let first = s.boundary(k.wood, k.wood_edge).unwrap().parts[0]
        .reverse
        .unwrap();
    let edge = s.edge(first).unwrap();
    assert_eq!(edge.link, Some(k.ashore));
    let back = edge.other.unwrap();
    let edge = s.edge(back).unwrap();
    assert_eq!((edge.other, edge.link), (Some(first), None));
    assert_eq!(
        failure(&p, &s, &sides),
        QuayFault::NoHandoff {
            slot: back,
            link: k.aboard
        }
    );
}

#[test]
fn neither_missing_flat_seat_nor_one_ulp_higher_box_centre_is_flush() {
    let p = make(&[PAIR]);
    let gate = Gate::new(Model::Flat);
    assert_eq!((0.18_f32 + 0.35 / 2.).to_bits(), 0x3eb5c290);
    for edit in [Edit::NoSeat, Edit::OldBoxHeight] {
        let err = street(&p, &gate, Model::Flat, edit).unwrap_err();
        assert_eq!(err.kind, ErrorKind::ConflictingHeight);
        assert_eq!(err.link, Some(keys(PAIR).ashore));
        assert_eq!(err.xz.unwrap()[0], -402.5);
    }
}

#[test]
fn the_old_floor_must_not_live_on_under_the_water_or_deck() {
    let p = make(&[PAIR]);
    let gate = Gate::new(Model::City);
    let s = street(&p, &gate, Model::City, Edit::ExtraFloor).unwrap();
    let at = [-415., -85.5];
    assert_eq!(s.point_on(LAND, at).unwrap().world_y, 0.);
    assert_eq!(
        s.point_on(keys(PAIR).wood, at).unwrap().world_y as f32,
        0.355
    );
    assert!(matches!(
        failure(&p, &s, &p.sides(&s).unwrap()),
        QuayFault::LandInWater {
            support: LAND,
            patch: 3,
            reach: PAIR,
            ..
        }
    ));
}

#[test]
fn each_grant_keeps_its_physical_identity_and_original_interval() {
    let s = scene(Model::City, false);
    let reject = |rows: &[Side]| failure(&s.plan, &s.surface, rows);
    let mut list = s.sides.clone();
    let last = list.pop().unwrap();
    let slot = last.slot;
    assert_eq!(reject(&list), QuayFault::MissingSide(slot));
    let wrong = SolidId(last.solid.0 + (1 << 48));
    list.push(Side {
        solid: wrong,
        ..last
    });
    assert_eq!(
        reject(&list),
        QuayFault::WrongOwner {
            slot,
            expected: last.solid,
            actual: wrong
        }
    );
    list.pop();
    let mut change = last;
    change.source.t0 += 0.001;
    list.push(change);
    assert_eq!(reject(&list), QuayFault::InvalidSlot(slot));
    list.pop();
    list.extend([last, last]);
    assert_eq!(reject(&list), QuayFault::DuplicateSide(slot));
    list.pop();
    let ramp = s
        .surface
        .boundary(keys(PAIR).wood, keys(PAIR).wood_edge)
        .unwrap()
        .parts[0];
    let slot = ramp.reverse.unwrap();
    list.push(Side { slot, ..last });
    assert_eq!(reject(&list), QuayFault::UnknownSide(slot));
}

#[test]
fn unassigned_or_colliding_names_fail_before_delivery() {
    let k = keys(PAIR);
    assert_eq!(
        plan(&input(&[k, k])).unwrap_err(),
        QuayFault::InvalidLanding(PAIR)
    );
    let ids = [k];
    let old = input(&ids);
    let ids = [LandingKeys {
        aboard: k.ashore,
        ..k
    }];
    assert_eq!(
        plan(&input(&ids)).unwrap_err(),
        QuayFault::DuplicateLink(k.ashore)
    );
    let ids = [LandingKeys {
        land_edge: k.wood_edge,
        ..k
    }];
    assert_eq!(
        plan(&input(&ids)).unwrap_err(),
        QuayFault::DuplicateBoundary(k.wood_edge)
    );
    assert_eq!(
        plan(&QuayInput {
            patch_id: &|_| Some(999),
            ..old
        })
        .unwrap_err(),
        QuayFault::DuplicatePatch(999)
    );
    assert_eq!(
        plan(&QuayInput {
            solid_id: &|_| Some(SolidId(9)),
            ..old
        })
        .unwrap_err(),
        QuayFault::DuplicateSolid(SolidId(9))
    );
    let missing = Part::Post(6, 1);
    assert_eq!(
        plan(&QuayInput {
            solid_id: &|p| if p == missing { None } else { solid(p) },
            ..old
        })
        .unwrap_err(),
        QuayFault::MissingSolid(missing)
    );
    let bad = WaterRef {
        world_y: f64::NAN,
        ..WaterRef::SERLE
    };
    assert_eq!(
        plan(&QuayInput { water: bad, ..old }).unwrap_err(),
        QuayFault::InvalidInput
    );
}

#[test]
fn names_and_mesh_do_not_depend_on_the_order_of_input_or_grants() {
    let mut reaches = Reach::ALL;
    reaches.reverse();
    let gate = Gate::new(Model::City);
    let p = make(&reaches);
    let surface = street(&p, &gate, Model::City, Edit::None).unwrap();
    let a = scene(Model::City, true);
    assert_eq!(surface.vertices(), a.surface.vertices());
    assert_eq!(surface.triangles(), a.surface.triangles());
    let sides = p.sides(&surface).unwrap();
    let q = fit(
        &p,
        &SurfaceView {
            surface: &surface,
            sides: &sides,
        },
    )
    .unwrap();
    assert_eq!(q.solids, a.quay.solids);
    assert_eq!(q.batches.timber.positions, a.quay.batches.timber.positions);
    assert_eq!(q.batches.timber.indices, a.quay.batches.timber.indices);
    let small = scene(Model::City, false);
    for v in &small.quay.solids {
        assert_eq!(v.id, a.solid(v.part).id);
    }
    let separate = make(&[Reach::OneTwo, PAIR]);
    assert_eq!(separate.flat_pads(|r| u32::from(r.decks()[0])).len(), 2);
}
