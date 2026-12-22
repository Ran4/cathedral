use super::*;

fn wall(id: usize) -> Solid {
    Solid::prism(id as u32, &footprints()[id], -20., 50.).unwrap()
}

#[test]
fn the_21_occupied_leaves_behind_25_single_connections_are_not_safe_arrivals() {
    // All still have walkable grid points. These are old plan contacts,
    // not permissions to block an existing trip or to move its post.
    let tiles = Tiles::level(12.);
    for (node, id) in [
        (474, 1816),
        (509, 712),
        (530, 735),
        (538, 736),
        (547, 701),
        (578, 1817),
        (585, 1821),
        (630, 760),
        (1003, 847),
        (1083, 872),
        (1400, 937),
        (1498, 968),
        (1665, 1019),
        (1850, 1071),
        (1951, 1090),
        (1958, 1697),
        (2137, 1126),
        (2139, 1130),
        (2369, 1203),
        (2660, 1786),
        (2807, 1658),
    ] {
        let obstacles = [wall(id)];
        let scene = Scene {
            fixed: &obstacles,
            ..tiles.scene(nav())
        };
        let arrive = nodes(&scene, node, node);
        assert!(nav().segment_walkable_exact(arrive.from.at, arrive.to.at));
        assert_eq!(nav().adjacency()[node].len(), 1);
        assert!(
            matches!(scene.check(arrive),Err(Block::Obstacle{ solid, .. }) if solid == id as u32)
        );
    }
    assert_eq!(nav().place("Doctor Ferrant's house").unwrap().node, 509);
    assert_eq!(nav().door("named_ferrant_house").unwrap().node, 681);
    let homes: serde_json::Value = serde_json::from_str(HOMES).unwrap();
    assert_eq!(homes["homes"]["fc2hb"]["door_node"], 2139);
    assert_eq!(nav().door("omb_f0357").unwrap().node, 2139);
    assert_eq!(nav().door("omb_f0323").unwrap().node, 1958);
}

#[test]
fn the_last_four_edges_to_1958_have_no_licence_to_ignore_cell_319_2195() {
    let path = nav().route_nodes(1958, 1959).unwrap();
    assert_eq!(path.nodes, [1958, 8886, 8887, 8888, 1959]);
    let tiles = Tiles::level(9.);
    let fixed = [wall(1697)];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let cell = nav().grid().centre(319, 2195);
    assert_eq!(cell, (183.875, -400.625));
    assert!(!nav().is_walkable(cell.0, cell.1));
    let blocked = street(&scene, [183.749, -400.5], [183.749, -400.5]);
    assert!(matches!(
        scene.check(blocked),
        Err(Block::Obstacle { solid: 1697, .. })
    ));
    // A proposed line clears the prism by moving east. This crosses a
    // blocked cell. Miss neither the sliver nor the reverse approach.
    for (a, b) in [
        ([183.575, -400.775], [183.767, -400.55]),
        ([183.767, -400.55], [183.575, -400.775]),
    ] {
        let leg = street(&scene, a, b);
        assert!(matches!(scene.check(leg), Err(Block::Masked { .. })));
    }
}

#[test]
fn a_common_corner_must_keep_all_three_branches_of_222() {
    let tiles = Tiles::level(6.);
    let fixed = [wall(762)];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let old = nodes(&scene, 222, 222);
    assert_eq!(nav().adjacency()[222].len(), 3);
    assert!(matches!(scene.check(old), Err(Block::Obstacle { .. })));
    // Candidate only. This is not a new node or an alternative final target.
    let bend = scene.pose(1, [-150.625, 295.75]).unwrap();
    for a in [6187, 6191, 6192] {
        let p = scene.pose(1, nav().node_xz(a)).unwrap();
        for (u, v) in [(p, bend), (bend, p)] {
            assert_eq!(scene.check(leg(u, v, Kind::Local)), Ok(v));
        }
    }
}

#[test]
fn lanthorn_post_464_and_the_eight_visible_stands_remain_distinct() {
    let nav = nav();
    assert_eq!(nav.place("The Lanthorn").unwrap().node, 464);
    assert_eq!(nav.route_nodes(7719, 464).unwrap().nodes, [7719, 7718, 464]);
    let stands = [
        ("e4bln", [-47.82, -5.57]),
        ("e2rhs", [-46.94, -3.58]),
        ("amt4p", [-45.49, -3.55]),
        ("a2gpk", [-45.38, -5.59]),
        ("c5tbo", [-46.21, -3.10]),
        ("c7kbd", [-46.21, -5.59]),
        ("bd7hb", [-45.38, -4.375]),
        ("b0nll", [-47.015, -5.59]),
    ];
    let post = nav.node_point(464);
    assert_eq!(xz(post).to_array(), [-44.375, -6.625]);
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let mesh = terrain_mesh(terrain, [-53., -42.], [-10., -1.], 1., &[]);
        let view = delivery(&mesh);
        let y = terrain.sample(nav.node_xz(464)).unwrap()[0];
        let walls = [
            block(1, [-45., y, -7.], [-43., y + 18., 78.]),
            block(2, [-67., y, -8.], [-44., y + 18., -6.]),
        ];
        let scene = Survey {
            fixed: &walls,
            ..survey(&view)
        };
        let goal = marked(&scene, post);
        assert_eq!(xz(goal.at), xz(post));
        for (a, b) in [(7719, 7718), (7718, 464), (464, 464)] {
            let path = travel(city_node(&scene, a), city_node(&scene, b), Travel::Street);
            assert!(matches!(scene.check(path), Err(Block::Obstacle { .. })));
        }
        for (name, point) in stands {
            let stand = scene.pose(ROAD, point).unwrap();
            assert!(goal.distance_xz(&stand) < 4.4, "{name}");
            assert_eq!(
                scene.check(travel(stand, stand, Travel::Local)),
                Ok(stand),
                "{name}"
            );
            assert_eq!(
                stand.at.y,
                mesh.point_on(ROAD, point).unwrap().world_y + WALK_Y
            );
            assert_eq!((stand.at.y - WALK_Y).abs() <= 0.1, profile == Profile::Flat);
        }
        assert_eq!(nav.node_point(464), post);
    }
}

#[test]
fn stone_and_river_gate_nodes_are_inside_the_closed_leaves() {
    let tiles = Tiles::level(6.);
    for (node, x, z, end) in [(28, -353.5, -111., -78.), (20, 346.5, 82.5, 106.5)] {
        let barrier = [block(77, [x - 0.52, 6., z], [x + 0.52, 13.2, end])];
        let open = tiles.scene(nav());
        let waiting = nodes(&open, node, node);
        near((waiting.from.at.x - x).abs(), 0.125, 1e-12);
        assert_eq!(open.check(waiting), Ok(waiting.to));
        let closed = Scene {
            active: &barrier,
            ..open
        };
        assert!(matches!(
            closed.check(waiting),
            Err(Block::Obstacle { solid: 77, .. })
        ));
        for e in &nav().adjacency()[node] {
            let step = nodes(&closed, e.to, node);
            assert!(matches!(
                closed.check(step),
                Err(Block::Obstacle { solid: 77, .. })
            ));
        }
    }
}

#[test]
fn a_market_dogs_distance_is_planar_and_the_saved_base_is_an_input() {
    let nav = nav();
    let pack = crate::dogs::seed_pack(nav);
    let dog = |name| pack.iter().find(|d| d.name == name).unwrap();
    let pip = dog("Pip");
    let bracken = dog("Bracken");
    let cinder = dog("Cinder");
    assert_eq!(bracken.base, nav.node_point(3842));
    assert_eq!(cinder.base, nav.node_point(766));
    assert_eq!(xz(pip.base).to_array(), [-221.2, -255.5]);
    assert_eq!(pip.leash_m, 24.);
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        for (dog, dir, radius) in [
            (bracken, Vec3::X, 6.),
            (pip, Vec3::X, 6.),
            (pip, Vec3::Z, 24.),
        ] {
            let at = dog.base;
            let end = at + dir * radius;
            let mesh = terrain_mesh(
                terrain,
                [at.x - 1., end.x + 1.],
                [at.z - 1., end.z + 1.],
                0.5,
                &[],
            );
            let view = delivery(&mesh);
            let scene = survey(&view);
            let base = marked(&scene, at);
            let near = marked(&scene, end);
            let far = marked(&scene, end + dir * 0.001);
            assert!(same_layer(&base, &near));
            assert_eq!(base.distance_xz(&near), radius);
            assert!(base.distance_xz(&far) > radius);
            assert_eq!(scene.check(travel(base, near, Travel::Local)), Ok(near));
            if profile != Profile::Flat && (dog.name == "Bracken" || radius == 24.) {
                assert!(base.at.distance_squared(near.at) > radius * radius);
                assert!((near.at.y - WALK_Y).abs() > 1.);
            }
            // A carrier upstairs can have the same plan distance.
            let upstairs = Position {
                support: SupportId(99),
                ..near
            };
            assert_eq!(base.distance_xz(&upstairs), radius);
            assert!(!same_layer(&base, &upstairs));
            // An already bound point around the old base stays exact. A
            // malformed remaining leg fails before any caller commits it.
            let saved = marked(&scene, at + dir * 0.125);
            let here = marked(&scene, at + dir * 0.25);
            let next = marked(&scene, at + dir * 0.30);
            let mut last = travel(next, near, Travel::Local);
            let first = travel(here, next, Travel::Local);
            let budget = LocalPathBudget::VISIT;
            assert!(scene.local_via(&[first, last], budget).is_ok());
            last.to.at.x = f64::NAN;
            assert_eq!(
                scene.local_via(&[first, last], budget),
                Err(Block::NonFinite)
            );
            assert_eq!(xz(saved.at), xz(at + dir * 0.125));
            assert_eq!(
                next.at.y,
                mesh.point_on(ROAD, xz(next.at).to_array()).unwrap().world_y + WALK_Y
            );
        }
    }
}
