//! The porch with its arch and its gate open to everybody, as the second bake has it. What asks the
//! streets of both cities needs the ways of Bellfoot in `WAYS` (`scripts/bake_navigation.py`).
use super::{
    rows::{distance_to_leg, full_rows},
    *,
};
use cathedral_sim::{ActorId, Character, Movement, WALK_SPEED_MPS, World};

/// Where three of the eighteen stood while the walls were whole to everybody.
const BEFORE: [[f64; 2]; 3] = [[33.93, -168.30], [38.25, -169.00], [36.125, -168.60]];
/// The middle of the square, and the houses on the far side of the yard.
const ENDS: [[f64; 2]; 2] = [[25.875, -174.125], [68.875, -159.125]];
/// Nobody passes nearer to anybody who stands.
const APART_M: f64 = 0.60;

fn cities() -> [(&'static str, NavData); 2] {
    [("level", nav()), ("terraces", NavData::terraced().unwrap())]
}

/// How near a walk comes to any of them.
fn nearest(walk: &[Point], feet: &[Point]) -> f64 {
    let legs = walk.windows(2);
    let each = legs.flat_map(|leg| {
        feet.iter()
            .map(move |&q| distance_to_leg(leg[0], leg[1], q))
    });
    each.fold(f64::INFINITY, f64::min)
}

fn without(seats: &[Point], seat: Point) -> Vec<Point> {
    seats.iter().copied().filter(|&p| p != seat).collect()
}

#[test]
fn bellfoot_nobody_waits_on_the_way_from_the_arch_to_the_gate() {
    let way = aisles::THROUGH.map(point);
    for p in full_rows(&nav()) {
        assert!(nearest(&way, &[p]) >= 1.05, "{p:?}");
    }
    // Nor does whoever finds a place of their own, or has settled a little beside it.
    let mut places = 0;
    for i in 0..90 {
        for j in 0..140 {
            let p = point([32.03 + 0.1 * f64::from(i), -176.98 + 0.1 * f64::from(j)]);
            let off = nearest(&way, &[p]);
            assert!(!standing_room(p, 0.45) || off >= 1.05, "{p:?}: {off}");
            assert!(!standing_room(p, 0.35) || off >= 0.949, "{p:?}: {off}");
            places += usize::from(standing_room(p, 0.45));
        }
    }
    assert!(places > 100, "{places}");
    // Control: the three from before. They have a roof and room, and stand in the way.
    for p in BEFORE.map(point) {
        assert!(covered(p) && clear_of_goods(p, p, 0.45), "{p:?}");
        assert!(
            nearest(&way, &[p]) < 0.45 && !standing_room(p, 0.35),
            "{p:?}"
        );
    }
}

/// The rule itself asks no streets.
#[test]
fn bellfoot_a_walk_by_the_arch_or_the_gate_is_laid_where_nobody_stands() {
    let seats = full_rows(&nav());
    let [square, yard, bell_way] = [[28.0, -168.5], [47.0, -168.5], [37.5, -158.9]].map(point);
    for &seat in &seats {
        let others = without(&seats, seat);
        let west = seat.x < 34.45;
        for (start, by_an_opening) in [(square, !west), (yard, true), (bell_way, false)] {
            if west && start == bell_way {
                continue;
            }
            let come = aisles::from_an_opening(start, &[seat], false);
            assert_eq!(come.is_some(), by_an_opening, "{start:?} to {seat:?}");
            let Some((from, to, walk)) = come else {
                continue;
            };
            assert_eq!((from, to), (0, 1));
            assert_eq!((walk[0], *walk.last().unwrap()), (start, seat));
            assert!(nearest(&walk, &others) >= 0.65, "{walk:?}");
            // And out again the same way.
            let go = aisles::from_an_opening(seat, &[start], true);
            assert_eq!(go, Some((0, 0, walk)));
        }
    }
    // Control: straight to their places they would walk over each other.
    let over = |&seat: &Point| nearest(&[yard, seat], &without(&seats, seat)) < 0.35;
    assert!(seats.iter().filter(|&seat| over(seat)).count() > 3);
}

fn body(world: &mut World, id: String, at: Point, path: Vec<Point>) -> ActorId {
    let mut who = Character::from_sheet(
        serde_json::from_value(serde_json::json!({
            "id": id, "name": id, "control": "llm", "back_story": "", "location_description": "",
            "position_m": { "x": at.x, "y": at.y, "z": at.z }
        }))
        .unwrap(),
    );
    if !path.is_empty() {
        who.state.movement = Some(Movement {
            exact_local: false,
            path,
            speed: WALK_SPEED_MPS,
            gait_phase: 0.,
            patrol: None,
            choke_wait: 0.,
        });
    }
    world.add_character(who);
    ActorId::from_raw(id)
}

#[test]
fn bellfoot_whoever_passes_comes_through_while_eighteen_wait() {
    for (city, nav) in cities() {
        let seats = full_rows(&nav);
        let [square, yard] = ENDS.map(point);
        let there = nav.route_between(square, yard).unwrap();
        for [x, z] in [aisles::THROUGH[1], aisles::THROUGH[3]] {
            let mut stops = there.points.iter();
            assert!(
                stops.any(|p| p.distance(point([x, z])) < 0.5),
                "{city}: the streets do not go through at {x} {z}"
            );
        }
        // Control: in the way of those who pass.
        assert!(nearest(&there.points, &BEFORE.map(point)) < 0.45, "{city}");
        let mut world = World::new();
        for (k, &p) in seats.iter().enumerate() {
            body(&mut world, format!("waits{k}"), p, Vec::new());
        }
        // Two from either side, as far beside each other as anybody walks.
        let mut walkers = Vec::new();
        for (k, (a, b)) in [(square, yard), (yard, square)].into_iter().enumerate() {
            let route = nav.route_between(a, b).unwrap();
            for lane in [-1.0, 1.0] {
                let walk = nav.offset_route(&route, lane);
                let near = nearest(&walk, &seats);
                assert!(near >= APART_M, "{city} {lane}: {near}");
                let id = body(
                    &mut world,
                    format!("passes{k}{lane}"),
                    walk[0],
                    walk[1..].to_vec(),
                );
                walkers.push((id, *walk.last().unwrap()));
            }
        }
        for _ in 0..800 {
            world.step_movement(0.05, &nav, Some(point(aisles::THROUGH[2])));
            for (id, _) in &walkers {
                let at = world.characters[id].position_m();
                let near = nearest(&[at, at], &seats);
                assert!(near >= APART_M, "{city} {id:?} at {at:?}: {near}");
            }
        }
        for (id, goal) in &walkers {
            let who = &world.characters[id];
            assert!(!who.is_walking(), "{city} {id:?} at {:?}", who.position_m());
            assert!(who.position_m().distance(*goal) < 0.1, "{city} {id:?}");
        }
    }
}

#[test]
fn bellfoot_whoever_waits_comes_and_goes_by_all_three_doors() {
    for (city, nav) in cities() {
        let radius = nav.grid().agent_radius_m;
        let seats = full_rows(&nav);
        let check = |leg: WaitingLeg, walk: &[Point], others: &[Point]| {
            let (from, to) = (walk[0], *walk.last().unwrap());
            let mut path = walk[1..].to_vec();
            assert!(
                lead(&nav, from, &mut path, leg, others),
                "{city}: nobody comes from {from:?} to {to:?}"
            );
            assert_eq!(path.last(), Some(&to));
            path.insert(0, from);
            assert!(path.windows(2).all(|leg| {
                nav.segment_walkable_exact(leg[0], leg[1]) && clear_of_goods(leg[0], leg[1], radius)
            }));
            let near = nearest(&path, others);
            assert!(near >= 0.65, "{city} {from:?} to {to:?}: {near}");
            path
        };
        // How often a walk goes in or out.
        let changes = |walk: &[Point]| {
            let under = |p: Point| aisles::inside(p, true) || aisles::inside(p, false);
            let legs = walk.windows(2);
            legs.filter(|leg| under(leg[0]) != under(leg[1])).count()
        };
        let (mut by_an_opening, mut straight) = (0, f64::INFINITY);
        // From the square, the yard and Bell Way, and right beside the corners.
        for start in [
            [27.0, -169.0],
            [31.4, -177.9],
            [47.0, -168.0],
            [43.0, -175.0],
            [41.2, -163.6],
            [37.5, -158.9],
            [31.0, -157.0],
        ]
        .map(point)
        {
            for &seat in &seats {
                let others = without(&seats, seat);
                let way = nav.local_route(start, seat, LocalPathBudget::VISIT);
                let mut way = way.expect("a way over the ground").points;
                if aisles::by_an_opening(start, &way) {
                    by_an_opening += 1;
                    straight = straight.min(nearest(&way, &others));
                }
                check(WaitingLeg::Arriving, &way, &others);
                way.reverse();
                check(WaitingLeg::Leaving, &way, &others);
            }
        }
        assert!(by_an_opening > 40, "{city}: only {by_an_opening}");
        // Control: the way over the ground alone leads over somebody.
        assert!(straight < 0.2, "{city}: {straight}");

        // From so far away that they come along the streets, on either side of them. Nobody goes in
        // by the gate, out to the square and in again.
        let mut round_about = 0;
        for far in [[3.625, -178.625], ENDS[1]].map(point) {
            for &seat in &seats {
                let others = without(&seats, seat);
                for lane in [-1.0, 1.0] {
                    let come = nav.connected_route(far, seat, lane).unwrap().points;
                    let go = nav.connected_route(seat, far, lane).unwrap().points;
                    for (leg, way) in [(WaitingLeg::Arriving, come), (WaitingLeg::Leaving, go)] {
                        round_about += usize::from(changes(&way) > 1);
                        let walk = check(leg, &way, &others);
                        assert_eq!(changes(&walk), 1, "{city}: {walk:?}");
                    }
                }
            }
        }
        // Control: the streets alone would lead some of them so.
        assert!(round_about > 4, "{city}: {round_about}");
        // And from one place to another, on both sides of the wall.
        for &a in &seats {
            for &b in seats.iter().filter(|&&b| b != a) {
                let others = without(&without(&seats, a), b);
                let way = nav.local_route(a, b, LocalPathBudget::VISIT).unwrap();
                check(WaitingLeg::Arriving, &way.points, &others);
            }
        }
    }
}
