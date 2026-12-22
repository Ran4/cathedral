use super::*;

fn rooms() -> NavData {
    nav().clone().with_rooms(ROOMS).unwrap()
}

fn id(nav: &NavData, name: &str) -> usize {
    nav.baked_node_count() + nav.rooms().nodes.iter().position(|p| p.id == name).unwrap()
}

#[test]
fn cobbs_work_trip_keeps_the_court_foot_room_post_and_door() {
    let nav = rooms();
    let start = nav.place("Gaunt Passage").unwrap().node;
    let goal = id(&nav, "the comparison room");
    let walk = nav.route_nodes(start, goal).unwrap();
    let via: Vec<_> = [
        "court_foot",
        "court_stair_low",
        "court_stair_mid",
        "court_stair_top",
        "court_landing",
        "court_door",
        "court_in",
        "the comparison room",
    ]
    .map(|name| id(&nav, name))
    .to_vec();
    assert!(walk.nodes.ends_with(&via));
    assert_eq!(walk.nodes[walk.nodes.len() - via.len() - 1], 6833);
    assert!(!walk.nodes.contains(&id(&nav, "shop_foot")));
    let ground = Tiles::level(8.);
    let scene = ground.scene(&nav);
    let approach = nodes(&scene, 6833, via[0]);
    assert_eq!(scene.check(approach), Ok(approach.to));
    let mut upper = Tiles::default();
    upper.rect(3, Mask::Authored, [-189., -179.], [30., 37.], |_, _| {
        8. + 3.325
    });
    let floor = upper.scene(&nav);
    let p = |i| floor.pose(3, nav.node_xz(via[i])).unwrap();
    for i in 4..7 {
        let part = leg(p(i), p(i + 1), Kind::Local);
        assert_eq!(floor.check(part), Ok(part.to));
    }
    let leaf = [block(
        40,
        [-181.51, 11.325, 31.35],
        [-181.39, 13.525, 32.45],
    )];
    let locked = Scene {
        active: &leaf,
        ..floor
    };
    assert!(matches!(
        locked.check(leg(p(4), p(5), Kind::Local)),
        Err(Block::Obstacle { solid: 40, .. })
    ));
    assert_eq!(nav.node_point(goal), *walk.points.last().unwrap());
}

#[test]
fn court_stair_body_reaches_the_second_nosing_before_the_first_centre() {
    let nav = rooms();
    let feet = nav.node_point(id(&nav, "court_foot"));
    let low = nav.node_point(id(&nav, "court_stair_low"));
    assert!(!nav.segment_walkable_exact(feet, low));
    assert!(nav.segment_passable(feet, low));
    let nose = |i: usize| footprints()[i][0][1] as f32;
    let x = [-181.3, -179.8];
    let mut tiles = Tiles::default();
    let lane = tiles.rect(1, Mask::Street, x, [24., 25.5], |_, _| 0.);
    // Explicit, test-only approach outside the old eroded street mask.
    let pad = tiles.rect(2, Mask::Authored, x, [25.5, nose(293)], |_, _| 0.);
    let first = tiles.rect(3, Mask::Authored, x, [nose(293), nose(295)], |_, _| 0.175);
    let second = tiles.rect(4, Mask::Authored, x, [nose(295), nose(297)], |_, _| 0.35);
    tiles.portal(lane.top, pad.bottom, 9, Some(10));
    tiles.step(pad.top, first.bottom, Some(293));
    tiles.set(
        first.top,
        Edge::Step {
            other: second.bottom,
            outgoing: Some(13),
            tread: Some(295),
        },
    );
    tiles.set(
        second.bottom,
        Edge::Step {
            other: first.top,
            outgoing: Some(14),
            tread: Some(295),
        },
    );
    let tread = |n: usize, h: f32| {
        let y = f64::from(h - 0.04);
        let core = Solid::prism(n as u32, &footprints()[n], 0., y).unwrap();
        let top = Solid::prism(n as u32 + 1, &footprints()[n + 1], y, f64::from(h)).unwrap();
        top.with_base(core).unwrap()
    };
    let staircase = [
        tread(292, 0.175),
        tread(294, 0.35),
        block(610, [-181.3, 2.60, 25.88], [-179.35, 2.895, 26.16]),
    ];
    let scene = Scene {
        fixed: &staircase,
        ..tiles.scene(&nav)
    };
    let a = scene.pose(1, xz(feet).to_array()).unwrap();
    let b = scene.pose(2, [feet.x, 25.75]).unwrap();
    let c = scene.pose(3, xz(low).to_array()).unwrap();
    let up = [leg(a, b, Kind::Link(9)), leg(b, c, Kind::Link(11))];
    let down = [leg(c, b, Kind::Link(12)), leg(b, a, Kind::Link(10))];
    for run in [up, down] {
        near(
            scene.local_via(&run, LocalPathBudget::VISIT).unwrap(),
            1.16,
            1e-10,
        );
    }
    let report = scene.inspect(up[1]).unwrap();
    near(report.pose.at.y, low.y, 1e-7);
    near(report.bearing_y, 0.35, 1e-7);
    assert!(report.overhead.unwrap().gap_m > 0.4);
    // A lower piece protruding in front of this top is a real obstruction.
    let cap = block(44, [0., 0.135, 1.], [2., 0.175, 2.]);
    let wrong = block(45, [0., 0., 0.99], [2., 0.135, 2.]);
    assert!(matches!(cap.with_base(wrong), Err(Block::BadSolid(45))));
}

#[test]
fn the_pawnshop_sill_has_a_real_street_connector_and_live_leaf() {
    let nav = rooms();
    let foot = id(&nav, "shop_foot");
    let door = id(&nav, "shop_door");
    assert!(nav.adjacency()[foot].iter().any(|e| e.to == 7768));
    let mut tiles = Tiles::default();
    let front = footprints()[246][0][0] as f32;
    let z = [34.4, 35.6];
    let lane = tiles.rect(1, Mask::Street, [-199., -196.875], z, |_, _| 0.);
    let pad = tiles.rect(2, Mask::Authored, [-196.875, front], z, |_, _| 0.);
    let floor = tiles.rect(3, Mask::Authored, [front, -189.05], z, |_, _| 0.175);
    tiles.portal(lane.right, pad.left, 9, Some(10));
    tiles.step(pad.right, floor.left, Some(246));
    let fixed = [
        Solid::prism(246, &footprints()[246], 0., f64::from(0.175_f32)).unwrap(),
        block(247, [-196.3, 0., 29.85], [-196., 3.1, 34.4]),
        block(248, [-196.3, 0., 35.6], [-196., 3.1, 46.6]),
        block(249, [-196.3, 2.375, 34.4], [-196., 3.1, 35.6]),
    ];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(&nav)
    };
    let a = scene.pose(1, nav.node_xz(foot)).unwrap();
    let b = scene.pose(2, [-196.7, 35.]).unwrap();
    let c = scene.pose(3, nav.node_xz(door)).unwrap();
    let walk = [leg(a, b, Kind::Link(9)), leg(b, c, Kind::Link(11))];
    near(
        scene.local_via(&walk, LocalPathBudget::VISIT).unwrap(),
        2.05,
        1e-9,
    );
    near(c.at.y, nav.node_point(door).y, 1e-7);
    let leaf = [block(901, [-196.2, 0.175, 34.4], [-196.1, 2.375, 35.6])];
    let closed = Scene {
        active: &leaf,
        ..scene
    };
    assert!(matches!(
        closed.check(walk[1]),
        Err(Block::Obstacle { solid: 901, .. })
    ));
}
