use super::*;

// An independent, deliberately 2D reference. Extruding the old footprints
// illustrates the cost of treating every historical contact as a new wall.
// This is NOT a source of solid ids, heights or exemptions in production.
fn historical(index: usize) -> Solid {
    Solid::prism(index as u32, &footprints()[index], -20., 50.).unwrap()
}

#[test]
fn the_complete_street_graph_survives_projection_and_old_contacts_are_visible() {
    let nav = nav();
    assert_eq!(nav.baked_node_count(), 10169);
    assert_eq!(
        (nav.places().len(), nav.sites().len(), nav.doors().len()),
        (70, 23, 1101)
    );
    let cell = |v: f64| (v / 8.).floor() as i32;
    // Edges are at most 4 m. Include every candidate within 2.4 m of
    // their midpoint, then let the actual swept square decide.
    let mut bins = std::collections::BTreeMap::new();
    for (id, poly) in footprints().iter().enumerate() {
        let span = |i: usize| {
            let values = || poly.iter().map(|p| p[i]);
            cell(values().fold(f64::INFINITY, f64::min) - 2.4)
                ..=cell(values().fold(f64::NEG_INFINITY, f64::max) + 2.4)
        };
        let prism = historical(id);
        for x in span(0) {
            for z in span(1) {
                bins.entry((x, z))
                    .or_insert_with(Vec::new)
                    .push(prism.clone());
            }
        }
    }
    let mut edges = 0;
    let mut contacts = 0;
    let mut free_ends = 0;
    let high = Tiles::level(16.4);
    let low = Tiles::level(-3.);
    let high = high.scene(nav);
    let low = low.scene(nav);
    for (a, neighbours) in nav.adjacency().iter().enumerate() {
        for b in neighbours.iter().map(|e| e.to).filter(|&b| a < b) {
            let walk = nodes(&high, a, b);
            for s in [&high, &low] {
                for (u, v) in [(a, b), (b, a)] {
                    let step = nodes(s, u, v);
                    assert_eq!(s.check(step), Ok(step.to), "loss on {u} to {v}");
                }
            }
            edges += 1;
            let (p, q) = (walk.from, walk.to);
            assert!(xz(p.at).distance(xz(q.at)) <= 4.);
            let mid = (p.at + q.at) * 0.5;
            let fixed = bins
                .get(&(cell(mid.x), cell(mid.z)))
                .map_or(&[][..], Vec::as_slice);
            let scene = Scene { fixed, ..high };
            match scene.check(walk) {
                Ok(_) => (),
                Err(Block::Obstacle { .. }) => {
                    contacts += 1;
                    if [p, q]
                        .iter()
                        .all(|&point| scene.check(leg(point, point, Kind::Street)).is_ok())
                    {
                        free_ends += 1;
                    }
                }
                Err(reason) => panic!("unexpected failure on {a} to {b}: {reason:?}"),
            }
        }
    }
    assert_eq!((edges, contacts, free_ends), (10215, 1271, 575));
}

#[test]
fn a_local_bend_preserves_both_ends_and_does_not_ignore_a_new_barrier() {
    let tiles = Tiles::level(7.);
    for (a, b, solid, via) in [
        (1041, 1040, 854, [-323.375, -98.375]),
        (1280, 1279, 909, [-100.81165, 175.03819]),
        (1313, 1314, 919, [-74.14177, 147.96397]),
        // Seven contacts with free ends on Tam's five planned journeys.
        (2419, 2420, 821, [-202.184, -193.37314]),
        (4951, 60, 38, [139.08401, 183.084]),
        (64, 4969, 37, [130.91599, 185.316]),
        (155, 5683, 760, [86.86194, 319.72992]),
        (6199, 6200, 1521, [-180.54938, 287.63321]),
        (15, 452, 105, [-13.53743, 224.94153]),
        (4899, 451, 105, [-7.40638, 224.94153]),
    ] {
        let fixed = [historical(solid)];
        let active = [block(
            2000,
            [via[0] - 0.01, 6., via[1] - 0.01],
            [via[0] + 0.01, 9., via[1] + 0.01],
        )];
        let scene = Scene {
            fixed: &fixed,
            ..tiles.scene(nav())
        };
        let turn = scene.pose(1, via).unwrap();
        for (start, goal) in [(a, b), (b, a)] {
            let direct = nodes(&scene, start, goal);
            assert!(matches!(scene.check(direct), Err(Block::Obstacle { .. })));
            let detour = [
                leg(direct.from, turn, Kind::Local),
                leg(turn, direct.to, Kind::Local),
            ];
            let distance = scene
                .local_via(&detour, LocalPathBudget::CHANGE_SPOT)
                .unwrap();
            assert!(distance > xz(direct.from.at).distance(xz(direct.to.at)));
            let closed = Scene {
                active: &active,
                ..scene
            };
            assert!(matches!(
                closed.local_via(&detour, LocalPathBudget::CHANGE_SPOT),
                Err(Block::Obstacle { solid: 2000, .. })
            ));
        }
    }
    // A bend cannot validate an endpoint that is itself occupied.
    for (owner, door) in [(1130, 2139), (1697, 1958)] {
        let fixed = [historical(owner)];
        let scene = Scene {
            fixed: &fixed,
            ..tiles.scene(nav())
        };
        assert!(matches!(
            scene.check(nodes(&scene, door, door)),
            Err(Block::Obstacle { .. })
        ));
    }
}

#[test]
fn a_clear_direct_line_is_not_a_graph_edge_or_an_unbounded_local_route() {
    let nav = nav();
    let tiles = Tiles::level(19.4);
    let scene = tiles.scene(nav);
    for (a, b, count, length, direct) in [
        (31, 119, 371, 1407.169764, 66.5),
        (467, 3998, 235, 896.212314, 36.),
    ] {
        let route = nav.route_nodes(a, b).unwrap();
        assert_eq!(route.nodes.len(), count + 1);
        near(route.length_m, length, 1e-5);
        let walk = nodes(&scene, a, b);
        near(walk.from.distance_xz(&walk.to), direct, 1e-10);
        assert_eq!(
            scene.local(walk.from, walk.to, LocalPathBudget::VISIT),
            Err(Block::NoLocalRoute)
        );
        assert_eq!(
            scene.check(Leg {
                kind: Kind::Local,
                ..walk
            }),
            Ok(walk.to)
        );
        for pair in route.nodes.windows(2) {
            let edge = nodes(&scene, pair[0], pair[1]);
            assert_eq!(scene.check(edge), Ok(edge.to));
        }
    }
    let from = nodes(&scene, 68, 1303);
    assert!(matches!(scene.check(from), Err(Block::Masked { .. })));
    let route = nav.route_nodes(68, 1303).unwrap();
    assert_eq!(route.nodes.len(), 20);
    assert!(route.nodes.contains(&67));
    near(route.length_m, 68.075132, 1e-5);
    for pair in route.nodes.windows(2) {
        let leg = nodes(&scene, pair[0], pair[1]);
        assert_eq!(scene.check(leg), Ok(leg.to));
    }
}

#[test]
fn the_two_corner_route_9440_and_narrow_8777_survive_delivery_rounding() {
    let tiles = Tiles::level(13.);
    let corners = [historical(1454), historical(1499), historical(1581)];
    let scene = Scene {
        fixed: &corners,
        ..tiles.scene(nav())
    };
    for (a, b, via) in [
        (
            9865,
            3262,
            &[[-167.95_f32, -90.375], [-168.04, -90.125]][..],
        ),
        (2838, 9567, &[[182.69999, -322.51627]][..]),
    ] {
        let direct = nodes(&scene, a, b);
        assert!(matches!(scene.check(direct), Err(Block::Obstacle { .. })));
        let mut points = vec![direct.from];
        points.extend(
            via.iter()
                .map(|&p| scene.pose(1, p.map(f64::from)).unwrap()),
        );
        points.push(direct.to);
        for pair in points.windows(2) {
            for (p, q) in [(pair[0], pair[1]), (pair[1], pair[0])] {
                assert_eq!(scene.check(leg(p, q, Kind::Local)), Ok(q));
            }
        }
    }
}
