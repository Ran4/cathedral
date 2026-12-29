use super::*;

pub(super) fn distance_to_leg(a: Point, b: Point, q: Point) -> f64 {
    let v = b - a;
    let t = ((q - a).dot(v) / v.length_squared().max(1e-10)).clamp(0., 1.);
    q.distance(a + v * t)
}

// The navigation sweep uses square crate corners. The extra room beside
// the goods is a distance, measured radially even at those corners.
fn check_goods(nav: &NavData, a: Point, b: Point) {
    let radius = nav.grid().agent_radius_m;
    assert!(nav.segment_walkable_exact(a, b) && clear_of_goods(a, b, radius));
    for (x, z, r, _) in BASKETS {
        assert!(distance_to_leg(a, b, point([x as f64, z as f64])) >= 0.80 + r as f64);
    }
    let low = CRATE_CENTER - CRATE_SIZE * 0.5;
    let high = CRATE_CENTER + CRATE_SIZE * 0.5;
    for x in [low.x, high.x] {
        for z in [low.z, high.z] {
            assert!(distance_to_leg(a, b, point([x as f64, z as f64])) >= 0.80);
        }
    }
    for p in [a, b] {
        let q = point([
            p.x.clamp(low.x as f64, high.x as f64),
            p.z.clamp(low.z as f64, high.z as f64),
        ]);
        assert!(p.distance(q) >= 0.80, "{a:?} to {b:?} by {q:?}");
    }
}

pub(super) fn full_rows(nav: &NavData) -> Vec<Point> {
    let mut points: Vec<_> = nav
        .resident_places()
        .shelter_spots
        .iter()
        .filter(|s| s.shelter == "bellfoot_passage")
        .map(|slot| slot.spot.position())
        .filter(|&p| standing_room(p, 0.45))
        .collect();
    assert_eq!(points.len(), 6);
    points.extend(GROUND.alternate_xz.iter().copied().map(point));
    assert_eq!(points.len(), 18);
    points
}

#[test]
fn bellfoot_rows_clear_both_turns_the_shaft_and_the_goods_at_full_capacity() {
    let nav = nav();
    let seats = full_rows(&nav);
    let map = PrecipitationOcclusionMap::default();
    let shelters =
        ShelterMap::from_json_str(include_str!("../../../../assets/world/shelters.json")).unwrap();
    let porch = shelters
        .shelters()
        .iter()
        .find(|s| s.id == "bellfoot_passage")
        .unwrap();
    assert_eq!(seats.len(), porch.capacity);
    for (i, &p) in seats.iter().enumerate() {
        assert!(
            porch.contains(p) && nav.is_walkable(p.x, p.z) && covered(p) && standing_room(p, 0.45),
            "{p:?}"
        );
        assert!(seats[..i].iter().all(|other| p.distance(*other) >= 1.20));
        check_goods(&nav, p, p);
        // The very narrow light slit is visible even though there is
        // another, taller roof on its far side.
        for k in 0..=18 {
            let v = -0.45 + 0.05 * k as f64;
            for u in [-0.45, 0.45] {
                for q in [p + Point::new(u, 0., v), p + Point::new(v, 0., u)] {
                    assert!(
                        map.is_sheltered(q.as_vec3() + Vec3::Y * 0.85),
                        "{p:?} at {q:?}"
                    );
                }
            }
        }
        for line in [
            &[[37.50, -161.85], [37.50, -176.148]][..],
            &[[38.2, -159.0], [36.99, -168.853]],
            &[
                [38.46, -161.85],
                [38.46, -164.914],
                [39.598, -166.373],
                [39.598, -176.148],
            ],
            &[
                [39.598, -176.148],
                [39.598, -167.020],
                [38.091, -165.514],
                [38.091, -161.78],
            ],
            &[
                [33.21, -164.],
                [33.21, -169.875],
                [33.375, -170.875],
                [33.375, -175.625],
            ],
        ] {
            for pair in line.windows(2) {
                assert!(
                    distance_to_leg(point(pair[0]), point(pair[1]), p) >= 0.65,
                    "{p:?} near {pair:?}"
                );
            }
        }
    }
    // Positions from earlier showers. Each centre actually is sheltered.
    for p in [
        [32.159547, -169.39365],
        [38.64855, -171.62102],
        [37.52116, -166.31696],
        [38.97936, -164.11701],
        [36.625, -169.625],
        [36.995, -168.896],
        [38.25, -166.00],
        [33.443, -168.30],
    ]
    .map(point)
    {
        assert!(covered(p) && !standing_room(p, 0.45), "{p:?}");
    }
    // The last step in the market shower cut 3 cm from an approach
    // which was already less than 45 cm clear of the basket.
    let near_basket = point([36.473712, -170.137859]);
    assert!(covered(near_basket) && !standing_room(near_basket, 0.45));
    assert!(standing_room(point([36.437765, -170.164931]), 0.35));
    let offset = point([38.32, -171.625]);
    assert!(!standing_room(offset, 0.45) && standing_room(offset, 0.35));
    assert!(!standing_room(point([38.39, -171.625]), 0.35));
    assert!(standing_room(point([36.847, -164.249]), 0.45));
}

#[test]
fn bellfoot_final_legs_pass_the_other_seventeen_in_both_directions() {
    let nav = nav();
    let seats = full_rows(&nav);
    for &p in &seats {
        let outer = p.x < 35.;
        let entry = nav.node_point(if outer { 566 } else { 563 });
        let via = if outer {
            point([33.625, -166.4375])
        } else {
            nav.node_point(562)
        };
        let mut path = vec![via, p];
        assert!(lead(&nav, entry, &mut path, WaitingLeg::Arriving, &[]));
        assert_eq!(path.last(), Some(&p));
        let mut old = vec![via, p];
        assert!(lead(&nav, entry, &mut old, WaitingLeg::Resuming, &[]));
        assert_eq!(path, old);
        let mut local = vec![entry, via, p];
        assert!(lead(&nav, entry, &mut local, WaitingLeg::Arriving, &[]));
        assert_eq!(&local[1..], path);
        let mut back = vec![via, entry];
        assert!(lead(&nav, p, &mut back, WaitingLeg::Leaving, &[]));
        assert!(back.iter().eq(local.iter().rev().skip(1)));
        for (j, pair) in local.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            check_goods(&nav, a, b);
            check_goods(&nav, b, a);
            for &q in &seats {
                if p != q {
                    assert!(
                        distance_to_leg(a, b, q) >= 0.70,
                        "{a:?} to {b:?} touches {q:?}"
                    );
                }
            }
            let mut remaining = path[j..].to_vec();
            assert!(lead(&nav, a, &mut remaining, WaitingLeg::Resuming, &[]));
            assert_eq!(remaining, path[j..]);
        }
    }
}

#[test]
fn bellfoot_whoever_was_pushed_against_the_basket_can_still_leave() {
    let nav = nav();
    let r = nav.grid().agent_radius_m;
    // The cells of the streets leave these open, nearer to the basket than
    // a body may walk. The first step must move away from it, in rain and
    // when the claim expires.
    let via = nav.node_point(562);
    let gate = nav.node_point(563);
    for from in [[36.04, -169.72], [36.10, -169.55], [35.90, -169.45]].map(point) {
        assert!(nav.is_walkable(from.x, from.z) && !clear_of_goods(from, from, r));
        for (leg, target) in [
            (WaitingLeg::Leaving, gate),
            (WaitingLeg::Arriving, point([38.25, -169.])),
        ] {
            let mut path = vec![via, target];
            assert!(lead(&nav, from, &mut path, leg, &[]));
            assert_eq!(path.last(), Some(&target));
            assert_eq!(path[0].x, from.x);
            assert!(path[0].z > from.z);
            for (a, b) in std::iter::once(from)
                .chain(path.iter().copied())
                .zip(path.iter().copied())
            {
                assert!(nav.segment_walkable_exact(a, b) && clear_of_goods(a, b, r));
                assert!(clear_of_goods(b, b, r));
            }
        }
    }
}

#[test]
fn bellfoot_keeps_the_street_and_does_not_send_the_back_row_through_its_neighbours() {
    let nav = nav();
    let start = point([34.375, -162.875]);
    let street = point([35.125, -162.875]);
    let gate = nav.node_point(563);
    for seat in [[38.25, -171.625], [38.25, -173.625]].map(point) {
        let mut path = vec![
            street,
            gate,
            point([35.75, -165.125]),
            nav.node_point(562),
            seat,
        ];
        assert!(lead(&nav, start, &mut path, WaitingLeg::Arriving, &[]));
        assert_eq!(&path[..2], &[street, gate]);
        for neighbour in [
            [35.549, -166.975],
            [36.246, -168.31],
            [36.847, -164.249],
            [36.26, -165.746],
            [38.25, -166.75],
            [38.25, -169.],
            [38.25, -170.3125],
            [38.25, -171.625],
        ]
        .map(point)
        {
            if neighbour == seat {
                continue;
            }
            for pair in path.windows(2) {
                assert!(
                    distance_to_leg(pair[0], pair[1], neighbour) >= 0.74,
                    "{pair:?} near {neighbour:?}"
                );
            }
        }
    }
}

// Preserve the last metre and the visit after the walk. These exercise
// real streets and the deployed nav grid, with an occupied middle aisle.

#[test]
fn bellfoot_street_beyond_the_return_never_sends_the_walker_back_to_the_mouth() {
    let nav = nav();
    let seat = point([33.93, -166.625]);
    let bend = point([31.375, -176.625]);
    let errand = point([31.625, -178.625]);
    let others: Vec<_> = full_rows(&nav).into_iter().filter(|q| *q != seat).collect();
    // The last turn around the masonry belongs to the street walk.
    // An invented shortcut from the bend crosses the eroded corner.
    assert!(!nav.segment_walkable_exact(bend, errand));
    let tail = nav
        .local_route(
            bend,
            errand,
            cathedral_sim::nav::LocalPathBudget::CHANGE_SPOT,
        )
        .expect("free last metres to the food stall")
        .points;
    assert_eq!(tail.first(), Some(&bend));
    assert_eq!(tail.last(), Some(&errand));
    for feet in [&[][..], &others] {
        let mut path = tail.clone();
        assert!(lead(&nav, seat, &mut path, WaitingLeg::Leaving, feet));
        assert!(path.ends_with(&tail));
        let mut previous = seat;
        let mut length = 0.;
        for b in path {
            assert!(
                b.z <= previous.z && nav.segment_walkable_exact(previous, b),
                "{previous:?} to {b:?}"
            );
            assert!(
                feet.iter()
                    .all(|q| distance_to_leg(previous, b, *q) >= 0.70)
            );
            length += previous.distance(b);
            if b == bend {
                assert!(length < 11.20);
            }
            previous = b;
        }
        assert_eq!(previous, errand);
        assert!(length < seat.distance(errand) + 1.25, "detour {length}");
    }

    // Same corner from the other aisle. Its street diagonal passes
    // through an occupied bay even though the nav cells are clear.
    let a = point([33.875, -163.625]);
    let q = point([32.625, -171.625]);
    assert!(distance_to_leg(a, bend, q) < 0.35);
    let mut path = tail.clone();
    aisles::past_return(&nav, a, &mut path, &[]);
    assert_eq!(path, tail);
    aisles::past_return(&nav, a, &mut path, &[q]);
    assert!(path.len() > tail.len() && path.ends_with(&tail));
    path.insert(0, a);
    for pair in path.windows(2) {
        assert!(nav.segment_walkable_exact(pair[0], pair[1]));
        assert!(distance_to_leg(pair[0], pair[1], q) >= 0.85);
    }
}

#[test]
fn bellfoot_joins_the_free_side_of_the_first_basket_before_the_occupied_row() {
    let nav = nav();
    let visitor = point([36.795, -168.941]);
    let neighbour = point([36.246, -168.31]);
    let basket = point([BASKETS[0].0 as f64, BASKETS[0].1 as f64]);
    let bays = [
        [38.25, -170.3125],
        [38.25, -171.625],
        [36.625, -171.625],
        [38.25, -173.625],
    ]
    .map(point);
    for (a, b) in [
        ([36.172, -169.030], [38.25, -171.625]),
        ([35.552, -168.653], [36.625, -175.625]),
        ([36.106, -167.256], [38.25, -173.625]),
    ] {
        let start = point(a);
        let target = point(b);
        let mut occupants = vec![neighbour, visitor];
        occupants.extend(bays.into_iter().filter(|q| *q != target));
        let mut path = vec![target];
        assert!(lead(
            &nav,
            start,
            &mut path,
            WaitingLeg::Arriving,
            &occupants
        ));
        assert_eq!(path.last(), Some(&target));
        let mut a = start;
        for b in path {
            assert!(nav.segment_walkable_exact(a, b));
            assert!(distance_to_leg(a, b, basket) > BASKETS[0].2 as f64 + 0.40);
            for &q in &occupants {
                assert!(
                    distance_to_leg(a, b, q) + 1e-6 >= start.distance(q).min(0.7),
                    "{a:?} to {b:?} by {q:?}"
                );
            }
            if a.x == MIDDLE && b.x == MIDDLE {
                assert!(a.distance(b) < 3.0);
            }
            a = b;
        }
    }
}

#[test]
fn bellfoot_resume_turns_towards_the_outer_row_before_the_wrong_door() {
    let nav = nav();
    let seat = point([33.945, -166.886]);
    let corner = nav.node_point(4690);
    let at = nav.node_point(4689);
    let mut path = vec![
        corner,
        nav.node_point(566),
        nav.node_point(565),
        nav.node_point(563),
        nav.node_point(562),
        nav.node_point(563),
        nav.node_point(565),
        nav.node_point(566),
        seat,
    ];
    assert!(aisles::legacy(at, &path));
    assert!(lead(&nav, at, &mut path, WaitingLeg::Resuming, &[]));
    assert_eq!(path.first(), Some(&corner));
    assert_eq!(path.last(), Some(&seat));
    assert!(!aisles::legacy(at, &path));
    let mut a = at;
    for b in path {
        assert!(b.x < 34.45 && nav.segment_walkable_exact(a, b));
        a = b;
    }

    // A real visit at the bend, a crossing already in use, and a
    // different direction all keep their original street connection.
    let far = point([32.625, -171.625]);
    let block = (far + at) * 0.5;
    for (mut path, feet) in [
        (vec![corner], vec![]),
        (vec![corner, at], vec![block]),
        (vec![corner, nav.node_point(566)], vec![]),
    ] {
        let old = path.clone();
        assert!(!aisles::forward_exit(&nav, far, &mut path, 0, &feet));
        assert_eq!(path, old);
    }
}

#[test]
fn bellfoot_reconnects_the_old_wall_approach_once_even_without_more_rain() {
    let nav = nav();
    let seat = point([38.625, -175.625]);
    let start = nav.node_point(563);
    let mut path = vec![point([35.75, -165.125]), nav.node_point(562), seat];
    let others = [
        [36.05, -167.0],
        [38.25, -173.625],
        [37.50, -165.20],
        [38.25, -166.75],
    ]
    .map(point);
    assert!(aisles::legacy(start, &path));
    assert!(lead(&nav, start, &mut path, WaitingLeg::Resuming, &others));
    assert_eq!(path.last(), Some(&seat));
    let mut a = start;
    for (n, &b) in path.iter().enumerate() {
        assert!(!aisles::legacy(a, &path[n..]));
        assert!(nav.segment_walkable_exact(a, b));
        for q in others {
            assert!(distance_to_leg(a, b, q) >= 0.70, "{a:?} to {b:?} by {q:?}");
        }
        a = b;
    }
}

#[test]
fn bellfoot_opposing_walks_finish_and_the_street_outside_keeps_its_usual_step() {
    use cathedral_sim::{ActorId, Character, Movement, ShelterMap, WALK_SPEED_MPS, World};
    let nav = nav();
    let mut map =
        ShelterMap::from_json_str(include_str!("../../../../assets/world/shelters.json")).unwrap();
    configure_waiting_ground(&mut map).unwrap();
    let mut world = World::new();
    world.shelters = std::sync::Arc::new(map);
    let add = |world: &mut World, id: &str, from: Point, path: Vec<Point>| {
        let mut c = Character::from_sheet(serde_json::from_value(serde_json::json!({
            "id": id, "name": id, "control": "llm", "back_story": "", "location_description": "",
            "position_m": { "x": from.x, "y": from.y, "z": from.z }
        })).unwrap());
        c.state.movement = Some(Movement {
            exact_local: false,
            path,
            speed: WALK_SPEED_MPS,
            gait_phase: 0.,
            patrol: None,
            choke_wait: 0.,
        });
        world.add_character(c);
        ActorId::from_raw(id)
    };
    let gate = nav.node_point(563);
    let left = point([36.625, -173.625]);
    let right = point([38.25, -173.625]);
    let mut arriving = vec![nav.node_point(562), left];
    let mut leaving = vec![nav.node_point(562), gate];
    assert!(lead(
        &nav,
        gate,
        &mut arriving,
        WaitingLeg::Arriving,
        &[right]
    ));
    assert!(lead(
        &nav,
        right,
        &mut leaving,
        WaitingLeg::Leaving,
        &[gate, left]
    ));
    let mut elsewhere = world.clone();
    let a = add(&mut world, "in", gate, arriving);
    let b = add(&mut world, "out", right, leaving);
    let mut nearest = f64::INFINITY;
    for _ in 0..180 {
        world.step_movement(0.05, &nav, Some(gate));
        let p = world.characters[&a].position_m();
        let q = world.characters[&b].position_m();
        nearest = nearest.min(p.distance(q));
        assert!(clear_of_goods(p, p, 0.35) && clear_of_goods(q, q, 0.35));
    }
    eprintln!("Bellfoot opposing walks: {nearest:.4} m");
    assert!(nearest > 0.35);
    for (id, goal) in [(a, left), (b, gate)] {
        assert!(!world.characters[&id].is_walking());
        assert!(world.characters[&id].position_m().distance(goal) < 0.10);
    }

    // Start the side walker on either edge. A through walker already
    // on the crossing gets one short head start. With an empty crossing,
    // a walker on the deck or a different goal, keep the first step.
    for side in [-1., 1.] {
        let start = point([MIDDLE + side * 0.75, -170.3125]);
        let turn = point([MIDDLE, start.z]);
        let along = point([MIDDLE, -167.125]);
        for situation in ["busy", "free", "above", "same_street", "pinned"] {
            let mut here = elsewhere.clone();
            let path = if situation == "same_street" {
                vec![turn, point([38.25, -169.])]
            } else {
                vec![turn, along]
            };
            let who = add(&mut here, "side", start, path);
            let mut other = turn;
            other.z -= 0.40;
            if situation == "above" {
                other.y += 4.192;
            }
            if situation == "free" {
                other.z -= 1.75;
            }
            let through = add(
                &mut here,
                "along",
                other,
                vec![Point::new(MIDDLE, other.y, -165.125)],
            );
            let mut held = 0;
            let mut first = 0;
            for step in 1..=90 {
                // In the worst case the other walk is continually replaced
                // by one just behind it. The side walk must not deadlock.
                if situation == "pinned" && step <= 19 {
                    here.characters.get_mut(&through).unwrap().state.position_m = other;
                }
                here.step_movement(0.05, &nav, Some(gate));
                let c = &here.characters[&who];
                if c.position_m() != start && first == 0 {
                    first = step;
                }
                if c.is_walking() && c.state.movement.as_ref().unwrap().speed == 0. {
                    held += 1;
                }
                if step == 1 {
                    assert_eq!(
                        c.position_m() == start,
                        matches!(situation, "busy" | "pinned"),
                        "{side} {situation}"
                    );
                }
            }
            assert!((1..=16).contains(&first), "{side} {situation} {first}");
            assert!(held <= 15, "{side} {situation} {held}");
            assert!(!here.characters[&who].is_walking());
            assert!(!here.characters[&through].is_walking());
        }
    }

    // The same meeting in an ordinary street with and without the host
    // geometry must give identical positions at every engine step.
    let p = point([-215., -195.]);
    let q = point([-215., -185.]);
    add(&mut elsewhere, "north", p, vec![q]);
    add(&mut elsewhere, "south", q, vec![p]);
    let mut control = elsewhere.clone();
    control.shelters = Default::default();
    for _ in 0..130 {
        elsewhere.step_movement(0.05, &nav, Some(p));
        control.step_movement(0.05, &nav, Some(p));
        assert_eq!(elsewhere.characters, control.characters);
    }
    assert!(elsewhere.characters.values().all(|c| !c.is_walking()));
}

#[test]
fn bellfoot_detours_cover_both_directions_and_keep_the_public_route() {
    let nav = nav();
    let gate = nav.node_point(563);
    let pivot = nav.node_point(562);
    let mut along = full_rows(&nav);
    for visitor in [point([37.50, -165.20]), point([37.50, -172.0])] {
        let seat = point([38.25, -171.625]);
        along.retain(|p| *p != seat);
        let mut neighbours = along.clone();
        neighbours.push(visitor);
        let mut path = vec![pivot, seat];
        assert!(lead(
            &nav,
            gate,
            &mut path,
            WaitingLeg::Arriving,
            &neighbours
        ));
        let mut way_out = vec![pivot, gate];
        assert!(lead(
            &nav,
            seat,
            &mut way_out,
            WaitingLeg::Leaving,
            &neighbours
        ));
        path.insert(0, gate);
        assert!(way_out.iter().eq(path.iter().rev().skip(1)));
        for stops in path.windows(2) {
            assert!(nav.segment_walkable_exact(stops[0], stops[1]));
            for &p in &neighbours {
                assert!(
                    distance_to_leg(stops[0], stops[1], p) >= 0.70,
                    "{stops:?} at {p:?}"
                );
            }
        }
    }

    let join = nav.node_point(4690);
    let street = nav.node_point(4689);
    for seat in along.iter().copied().filter(|p| p.x < 34.45) {
        let mut out = vec![
            nav.node_point(566),
            gate,
            pivot,
            gate,
            nav.node_point(566),
            join,
            street,
        ];
        let others: Vec<_> = along.iter().copied().filter(|p| *p != seat).collect();
        assert!(lead(&nav, seat, &mut out, WaitingLeg::Leaving, &others));
        if (-174.0..-167.0).contains(&seat.z) {
            // The through route is already ahead of the back row. The last one there
            // goes round the others, by the side of the street.
            assert_eq!(out.as_slice(), &[street]);
        } else {
            assert!(out.ends_with(&[join, street]));
        }
        assert!(out.iter().all(|p| p.x < 34.45));
        let mut a = seat;
        for b in out {
            assert!(nav.segment_walkable_exact(a, b), "{a:?} to {b:?}");
            assert!(others.iter().all(|q| distance_to_leg(a, b, *q) >= 0.70));
            a = b;
        }
    }
}
