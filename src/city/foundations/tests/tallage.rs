use super::*;
use street::{Boundary, EdgeKind, EdgeRef, Profile, StreetInput, StreetSurface};

fn at_room(id: &str) -> (Stop, f64) {
    let i = NAV.rooms().nodes.iter().position(|n| n.id == id).unwrap();
    let node = NAV.baked_node_count() + i;
    (stop(node), NAV.node_point(node).y - 0.91)
}

fn rect(x0: f64, z0: f64, x1: f64, z1: f64) -> [Xz; 4] {
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

fn copp<'a>(accesses: &'a [Access<'a>], spans: &'a [Span<'a>]) -> HouseInput<'a> {
    let b = building("named_copp_shop");
    let (base, eave) = city::building_verticals(b);
    HouseInput {
        building: &b.id,
        polygon: &b.polygon,
        shell: [base, eave],
        datum: Datum::At(at_room("shop_foot").0.xz),
        accesses,
        spans,
        ..house()
    }
}

/// Independent pieces of surface at each landing. These checks cover
/// contacts only. They do not add a connection across a closed threshold.
fn patches(p: &FoundationPlan, t: Terrain) -> StreetSurface {
    let rims: Vec<_> = p
        .pads
        .iter()
        .map(|pad| {
            let mut rim = pad.outline.clone();
            rim.push(rim[0]);
            rim
        })
        .collect();
    let edges: Vec<_> = rims
        .iter()
        .enumerate()
        .map(|(i, r)| Boundary {
            id: i as u32,
            kind: EdgeKind::Limit,
            xz: r,
        })
        .collect();
    let refs: Vec<_> = edges
        .iter()
        .map(|edge| [EdgeRef::forward(edge.id)])
        .collect();
    let rows: Vec<_> = p
        .pads
        .iter()
        .enumerate()
        .map(|(i, pad)| patch(i as u32, pad.support, &refs[i], Profile::Ground))
        .collect();
    let pads: Vec<_> = p.pads.iter().map(locked).collect();
    StreetSurface::build(
        &StreetInput {
            edges: &edges,
            patches: &rows,
            pads: &pads,
            links: &[],
        },
        |q| t.sample(q),
    )
    .unwrap()
}

fn landing<'a>(id: u32, support: SupportId, outline: &'a [Xz], node: &str) -> Access<'a> {
    let (foot, local) = at_room(node);
    Access {
        stop: Some(foot),
        ..site(id, support, outline, Level::Local(local))
    }
}

#[test]
fn the_two_first_nosings_and_delivery_679_have_a_common_shell_and_distinct_feet() {
    let blocks = city::tallage::tallage_solids();
    let shop = blocks
        .iter()
        .find(|(lo, hi)| lo.x == -190.4 && hi.x == -189.05 && hi.y == 0.35)
        .unwrap();
    let court = blocks
        .iter()
        .find(|(lo, hi)| lo.x == -181.3 && hi.x == -179.8 && hi.y == 0.175)
        .unwrap();
    close(f64::from(shop.1.z), 41.43, 4e-6);
    close(f64::from(court.0.z), 26.13, 4e-6);
    // Exact controller contact at the first court tread (no synthetic epsilon).
    let first_overlap = 25.778001785_f32;
    let touch = first_overlap.next_down();
    assert_eq!(touch + (0.35_f32 + 0.002), court.0.z);
    assert!(touch.next_down() + (0.35_f32 + 0.002) < court.0.z);
    assert!(first_overlap + (0.35_f32 + 0.002) > court.0.z);
    let shop_box = rect(-190.4, f64::from(shop.1.z), -189.05, 43.);
    let court_box = rect(-181.3, 24.5, -179.8, f64::from(court.0.z));
    let goods = rect(-189.7, 46.6, -188., 48.);
    let front = rect(-199., 34.35, -197., 35.65);
    let delivery = stop(679);
    assert_eq!(delivery.xz, [-188.875, 47.375]);
    assert_eq!(NAV.door("named_copp_shop").unwrap().node, 679);
    let accesses = [
        landing(10, ROAD, &front, "shop_foot"),
        landing(11, SupportId(3), &shop_box, "shop_stair_foot"),
        landing(12, COURT, &court_box, "court_foot"),
        Access {
            stop: Some(delivery),
            ..site(13, ROAD, &goods, Level::Local(0.))
        },
    ];
    for (profile, expected) in PROFILES.into_iter().zip([0., 13.000217411]) {
        let t = Terrain::new(profile).unwrap();
        let p = plan(&copp(&accesses, &[]), |q| t.sample(q)).unwrap();
        close(p.datum_y, expected, 1e-8);
        close(p.shell_world[0], expected + 6.30, 1e-6);
        assert!(p.boundaries.is_empty());
        assert!(p.pads.iter().all(|q| q.door.is_none()));
        let surface = patches(&p, t);
        let f = finish(&p, &surface, &[]).unwrap();
        assert!(f.faces.is_empty() && f.seats.is_empty());
        for (pad, local_y) in p.pads.iter().zip([0., 0.175, 0., 0.]) {
            let at = surface
                .point_on(pad.support, pad.stop.unwrap().xz)
                .unwrap()
                .world_y;
            close(at, expected + local_y, 1e-6);
        }
        for (i, tread, name) in [
            (1, shop.1.y, "shop_stair_low"),
            (2, court.1.y, "court_stair_low"),
        ] {
            let first = p.anchor(LevelRef::House(f64::from(tread))).unwrap();
            close(first - p.pads[i].world_y, 0.175, 1e-6);
            close(first - expected, at_room(name).1, 1e-6);
        }
        for floor in [
            "court_landing",
            "court_door",
            "service_door",
            "shop_stair_top",
        ] {
            close(
                p.anchor(LevelRef::House(at_room(floor).1)).unwrap(),
                expected + 3.325,
                1e-6,
            );
        }
    }
}

#[test]
fn the_beam_and_both_pans_move_together_the_writers_legs_have_their_own_pad() {
    let platform = rect(-175.8, 30.5, -172.2, 32.7);
    let desk = rect(-171.8, 25.3, -170.2, 27.5);
    let left = rect(-175.1, 30.8, -174.7, 31.2);
    let right = rect(-173.3, 30.8, -172.9, 31.2);
    let north = at_room("the lower beam").0;
    let writer = at_room("the writer's station").0;
    let accesses = [
        Access {
            stop: Some(north),
            ..site(20, COURT, &platform, Level::GroundAt([-174., 31.]))
        },
        Access {
            stop: Some(writer),
            ..site(21, COURT, &desk, Level::GroundAt(writer.xz))
        },
    ];
    let pans = [(63, &left), (64, &right)].map(|(solid, outline)| Span {
        support: COURT,
        solid,
        outline,
        underside: LevelRef::Pad(20, 1.85),
        required: 1.804,
    });
    for profile in PROFILES {
        let t = Terrain::new(profile).unwrap();
        let p = plan(&copp(&accesses, &pans), |q| t.sample(q)).unwrap();
        let s = patches(&p, t);
        let f = finish(&p, &s, &[]).unwrap();
        close(f.min_clearance.unwrap(), 1.85, 1e-6);
        for (id, locations) in [
            (20, [[-175.5, 31.], [-172.5, 31.], north.xz]),
            (21, [[-171.55, 25.65], [-170.45, 25.65], writer.xz]),
        ] {
            for q in locations {
                let ground = s.point_on(COURT, q).unwrap().world_y;
                close(ground, p.anchor(LevelRef::Pad(id, 0.)).unwrap(), 1e-6);
            }
        }
        assert!(p.anchor(LevelRef::Pad(22, 0.)).is_none());
        if profile != GroundProfile::Flat {
            // The unadjusted beam on the shop datum would catch the player.
            let raw = t.sample([-173.1, 31.]).unwrap()[0];
            assert!(p.datum_y + 1.85 - raw < 1.804);
            assert!(p.pads[1].world_y - p.datum_y > 0.15);
            let rigid = pans.map(|s| Span {
                underside: LevelRef::House(1.85),
                ..s
            });
            let wrong = plan(&copp(&accesses, &rigid), |q| t.sample(q)).unwrap();
            assert_eq!(
                finish(&wrong, &s, &[]).unwrap_err().fault,
                Fault::Obstructed
            );
        }
    }
}

#[test]
fn the_three_real_tallage_barriers_remain_relative_to_their_own_room_floors() {
    let mut count = 0;
    for ((leaf, closed), (barrier, _, pose)) in city::dev_house::door_leaves() {
        let door = &leaf.door;
        if !door.id.starts_with("tallage_") {
            continue;
        }
        count += 1;
        assert_eq!(barrier.0, door.id);
        let p = stop(NAV.baked_node_count() + door.node);
        let [a, b] = door.jambs;
        let width = (a[1] - b[1]).abs();
        let direction = (b[1] - a[1]).signum();
        let x1 = a[0] + width * direction;
        let outline = rect(
            a[0].min(x1) - 0.25,
            a[1].min(b[1]),
            a[0].max(x1) + 0.25,
            a[1].max(b[1]),
        );
        let access = Access {
            sweeps: &[Sweep {
                outline: &outline,
                local_y: [0., 2.2],
            }],
            ..site(35, SupportId(89), &outline, Level::Local(door.floor_y))
        };
        for profile in PROFILES {
            let t = Terrain::new(profile).unwrap();
            let plan = plan(&copp(&[access], &[]), |q| t.sample(q)).unwrap();
            let mesh = patches(&plan, t);
            let y = mesh.point_on(SupportId(89), p.xz).unwrap().world_y;
            close(y, plan.datum_y + door.floor_y, 1e-6);
            assert_eq!(closed.translation, pose.translation);
            let center = plan
                .anchor(LevelRef::House(f64::from(pose.translation.y)))
                .unwrap();
            close(center - y, 1.1, 2e-6);
            assert_eq!(plan.reserved[0].kind, SpaceKind::Sweep);
            assert!(finish(&plan, &mesh, &[]).is_ok());
            let fixed = Obstacle {
                solid: 901,
                outline: &outline,
                world_y: [center, center + 0.5],
            };
            let e = finish(&plan, &mesh, &[fixed]).unwrap_err();
            assert_eq!(
                (e.fault, e.access, e.solid),
                (Fault::Obstructed, Some(35), Some(901))
            );
        }
    }
    assert_eq!(count, 3);
}

#[test]
fn node_484_passes_under_tally_and_the_lamp_is_lower_than_the_deck() {
    let b = building("named_tally_bridge");
    let (base, eave) = city::building_verticals(b);
    let p = stop(484);
    assert_eq!(p.xz, [-213.375, 73.625]);
    assert_eq!(base, 4.25);
    let crossing = rect(-214., 73., -212.5, 74.5);
    let lamp = rect(-213.60, 73.75, -213.40, 73.95);
    let over = [
        Span {
            support: ROAD,
            solid: 501,
            outline: &crossing,
            underside: LevelRef::House(4.075),
            required: 1.804,
        },
        Span {
            support: ROAD,
            solid: 502,
            outline: &lamp,
            underside: LevelRef::House(3.315),
            required: 1.804,
        },
    ];
    for profile in PROFILES {
        let t = Terrain::new(profile).unwrap();
        let plan = plan(
            &HouseInput {
                building: &b.id,
                polygon: &b.polygon,
                shell: [base, eave],
                datum: Datum::At(p.xz),
                spans: &over,
                ..house()
            },
            |q| t.sample(q),
        )
        .unwrap();
        assert!(plan.pads.is_empty() && plan.boundaries.is_empty());
        let s = StreetSurface::build(
            &StreetInput {
                edges: &[Boundary {
                    id: 82,
                    kind: EdgeKind::Limit,
                    xz: &[
                        [-215., 72.],
                        [-212., 72.],
                        [-212., 75.],
                        [-215., 75.],
                        [-215., 72.],
                    ],
                }],
                patches: &[patch(80, ROAD, &[EdgeRef::forward(82)], Profile::Ground)],
                ..Default::default()
            },
            |q| t.sample(q),
        )
        .unwrap();
        let f = finish(&plan, &s, &[]).unwrap();
        assert!(f.faces.is_empty() && f.seats.is_empty());
        close(f.min_clearance.unwrap(), 3.315, 1e-6);
        let ground = s.point_on(ROAD, p.xz).unwrap().world_y;
        close(plan.shell_world[0] - ground, 4.25, 1e-6);
        close(t.sample(stop(486).xz).unwrap()[0], plan.datum_y, 1e-8);
    }
}

#[test]
fn the_court_approach_has_its_own_support_across_the_old_blocked_cells() {
    // Measured outlines 292 and 293 have different fronts and separate
    // obstacle identities. Only the nose is the first tread's upper face.
    let solids = city::tallage::tallage_solids();
    let i = solids
        .iter()
        .position(|(lo, hi)| lo.x == -181.3 && hi.x == -179.8 && hi.y == 0.175)
        .unwrap();
    let (body, nose) = (solids[i - 1], solids[i]);
    assert_eq!(body.1.y, nose.0.y);
    assert_eq!(body.1.z, nose.1.z);
    close(f64::from(nose.1.y - nose.0.y), 0.04, 1e-7);
    close(f64::from(body.0.z - nose.0.z), 0.03, 1e-6);
    let [x0, x1, z1, z2] = [nose.0.x, nose.1.x, nose.0.z, nose.1.z].map(f64::from);
    let x = -180.55;
    let z0 = 25.75;
    assert!(NAV.is_walkable(x, 25.625));
    assert!(!NAV.is_walkable(x, z0));
    assert!(!NAV.is_walkable(x, 26.125));
    let apron = SupportId(70);
    let tread = SupportId(71);
    let key = |support, id| BoundaryKey { support, id };
    let (in_a, in_b) = (key(ROAD, 10), key(apron, 11));
    let (out_a, out_b) = (key(apron, 12), key(tread, 13));
    let pass = |from, to, id| Crossing {
        from,
        to,
        id: LinkId(id),
    };
    let crossings = [
        pass(in_a, in_b, 30),
        pass(in_b, in_a, 31),
        pass(out_a, out_b, 32),
        pass(out_b, out_a, 33),
    ];
    let links = crossings.map(|c| street::Link {
        id: c.id,
        from: c.from.support,
        from_edge: EdgeRef::forward(c.from.id),
        to: c.to.support,
        to_edge: EdgeRef::forward(c.to.id),
    });
    let front = rect(x0, 24.5, x1, z0);
    let toe = rect(x0, z0, x1, z1);
    let accesses = [
        landing(10, ROAD, &front, "court_foot"),
        Access {
            crossings: &crossings,
            ..site(11, apron, &toe, Level::Local(0.))
        },
    ];
    let entry = [[x0, z0], [x1, z0]];
    let lip = [[x0, z1], [x1, z1]];
    let edges = [
        Boundary {
            id: 10,
            kind: EdgeKind::Ramp,
            xz: &entry,
        },
        Boundary {
            id: 11,
            kind: EdgeKind::Ramp,
            xz: &entry,
        },
        Boundary {
            id: 12,
            kind: EdgeKind::Stair,
            xz: &lip,
        },
        Boundary {
            id: 13,
            kind: EdgeKind::Stair,
            xz: &lip,
        },
        Boundary {
            id: 14,
            kind: EdgeKind::Limit,
            xz: &[[x1, z0], [x1, 24.5], [x0, 24.5], [x0, z0]],
        },
        Boundary {
            id: 15,
            kind: EdgeKind::Limit,
            xz: &[[x0, z0], [x0, z1]],
        },
        Boundary {
            id: 16,
            kind: EdgeKind::Limit,
            xz: &[[x1, z1], [x1, z0]],
        },
        Boundary {
            id: 17,
            kind: EdgeKind::Limit,
            xz: &[[x0, z1], [x0, z2], [x1, z2], [x1, z1]],
        },
    ];
    let street = [EdgeRef::forward(10), EdgeRef::forward(14)];
    let core = [
        EdgeRef::reversed(11),
        EdgeRef::forward(15),
        EdgeRef::forward(12),
        EdgeRef::forward(16),
    ];
    let step = [EdgeRef::reversed(13), EdgeRef::forward(17)];
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let p = plan(&copp(&accesses, &[]), |q| terrain.sample(q)).unwrap();
        let h = p.anchor(LevelRef::House(f64::from(nose.1.y))).unwrap();
        let s = StreetSurface::build(
            &StreetInput {
                patches: &[
                    patch(1, ROAD, &street, Profile::Ground),
                    patch(2, apron, &core, Profile::Ground),
                    patch(3, tread, &step, Profile::Level { world_y: h }),
                ],
                edges: &edges,
                links: &links,
                pads: &[locked(&p.pads[0]), locked(&p.pads[1])],
            },
            |q| terrain.sample(q),
        )
        .unwrap();
        let f = finish(&p, &s, &[]).unwrap();
        assert!(f.faces.is_empty());
        assert!(s.point_on(ROAD, [x, 25.875]).is_none());
        let y = s.point_on(apron, [x, 25.875]).unwrap().world_y;
        close(y, p.datum_y, 1e-6);
        close(
            s.point_on(tread, [x, 26.16]).unwrap().world_y - y,
            0.175,
            1e-6,
        );
        assert!(!NAV.is_walkable(x, 25.875));
    }
}
