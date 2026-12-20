use super::*;

fn distance_to_leg(a: Point, b: Point, q: Point) -> f64 {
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

fn full_rows(nav: &NavData) -> Vec<Point> {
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
fn bellfoot_an_old_crowd_inside_the_basket_clearance_can_still_leave() {
    let nav = nav();
    let r = nav.grid().agent_radius_m;
    // Already present in the old city. The first step must move away
    // from the basket, in rain and when the old claim expires.
    let via = nav.node_point(562);
    let gate = nav.node_point(563);
    for from in [
        [35.6609, -169.3288],
        [35.6355, -169.5179],
        [35.8683, -169.5002],
    ]
    .map(point)
    {
        assert!(!clear_of_goods(from, from, r));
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
        assert_eq!(&out[out.len() - 2..], &[join, street]);
        assert!(out.iter().all(|p| p.x < 34.45));
        let mut a = seat;
        for b in out {
            assert!(nav.segment_walkable_exact(a, b), "{a:?} to {b:?}");
            assert!(others.iter().all(|q| distance_to_leg(a, b, *q) >= 0.70));
            a = b;
        }
    }
}
