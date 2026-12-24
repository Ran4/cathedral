use super::*;
use crate::{
    city::{
        carved::Footprints,
        coswald::tests::{away, beside},
        pack::Solid,
        plan, point_in_polygon, scold,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
};
use cathedral_sim::NavData;
use std::collections::VecDeque;

/// Half the breadth of whoever plays, and how high a step they take.
const BODY_M: f32 = 0.35;
const STEP_UP_M: f32 = 0.22;
/// The heads of the tallest people.
const HEAD_M: f32 = 1.9;
/// A loaded cart with its driver, and half its breadth with some room.
const LOAD: [f32; 2] = [3.0, 0.75];
/// The middle of Harne Road where it goes by the corner of the watch-house, under the arch.
const ROAD: [Vec2; 4] = [
    vec2(32.44, -198.41),
    vec2(33.38, -201.88),
    vec2(34.94, -205.49),
    vec2(39.75, -216.10),
];
/// What somebody carries on the head or the shoulder.
const BURDEN_M: f32 = 2.5;
/// The platform of the crier in the plan.
const BOARDS: [f32; 4] = [10.3, -171.0, 23.3, -163.0];

/// Bellfoot Passage, and its two walls as the streets were baked round them.
const PORCH: [f32; 4] = [34.45, -176.5, 40.65, -163.5];
const WALLS: [[f32; 4]; 2] = [
    [34.45, -176.5, 35.15, -163.5],
    [39.95, -176.5, 40.65, -163.5],
];
/// From where to where along Z each of them is open: the arch to the square, and the gate.
const OPENINGS: [[f32; 2]; 2] = [[-169.1, -164.9], [-171.26, -167.86]];
/// The table and the planks in there. They stand where the walls keep everybody away.
const ASIDE: [[f32; 4]; 2] = [
    [35.15, -172.3, 35.49, -169.95],
    [38.45, -176.5, 39.75, -176.27],
];

fn streets() -> [(&'static str, NavData); 2] {
    let level = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    );
    [
        ("level", level.unwrap()),
        ("terraces", NavData::terraced().unwrap()),
    ]
}

/// The solids over the level square, with their plans in the city.
fn solids() -> Vec<Solid> {
    let mut solids = pack().solids;
    for solid in &mut solids {
        for [x, z] in &mut solid.ring {
            (*x, *z) = (PLACE.x + *x, PLACE.y + *z);
        }
    }
    solids
}

fn boxed([x0, z0, x1, z1]: [f32; 4], low: f32, high: f32) -> Solid {
    Solid {
        ring: vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]],
        low,
        high,
    }
}

fn block() -> Vec<[f32; 2]> {
    let houses = plan::load().buildings;
    let tower = houses.into_iter().find(|house| house.id == HOUSE);
    tower.unwrap().polygon
}

fn on_the_platform(ring: &[[f32; 2]]) -> bool {
    let [x0, z0, x1, z1] = BOARDS;
    let within = |&[x, z]: &[f32; 2]| {
        (x0 - 0.01..=x1 + 0.01).contains(&x) && (z0 - 0.01..=z1 + 0.01).contains(&z)
    };
    ring.iter().all(within)
}

/// Is all of a solid on this plan?
fn on(ring: &[[f32; 2]], [x0, z0, x1, z1]: [f32; 4]) -> bool {
    let within = |&[x, z]: &[f32; 2]| {
        (x0 - 0.002..=x1 + 0.002).contains(&x) && (z0 - 0.002..=z1 + 0.002).contains(&z)
    };
    ring.iter().all(within)
}

/// The solids of Bellfoot Passage without its stairs, which are not in the pack.
pub(in crate::city) fn porch() -> Vec<Solid> {
    let mut solids = solids();
    solids.retain(|solid| solid.low < 4.0 && on(&solid.ring, PORCH));
    solids
}

fn by_the_walls(solid: &Solid) -> bool {
    let mut plans = WALLS.iter().chain(&ASIDE);
    plans.any(|plan| on(&solid.ring, *plan))
}

fn meets_a_body(solid: &Solid) -> bool {
    solid.high >= WALK_BAND_LO && solid.low <= WALK_BAND_HI
}

/// The solids of the level city as they were baked, with the two whole walls of the porch where they
/// were in the list and without what is there now, once each. When the streets are baked anew the
/// file has the openings, and nothing is changed.
pub(in crate::city) fn before_the_arch(mut built: Footprints, baked: &Footprints) -> Footprints {
    let old = |wall: [f32; 4]| {
        let whole = boxed(wall, 0.0, 1.0).ring;
        baked.iter().position(|ring| {
            let mut corners = ring.iter().zip(&whole);
            ring.len() == 4 && corners.all(|(&a, &b)| Vec2::from(a).distance(b.into()) < 0.001)
        })
    };
    let [Some(south), Some(north)] = WALLS.map(old) else {
        return built;
    };
    for solid in porch().into_iter().filter(meets_a_body) {
        let at = built.iter().position(|ring| *ring == solid.ring);
        built.remove(at.unwrap_or_else(|| panic!("{:?} stops nobody", solid.ring)));
    }
    for at in [south, north] {
        built.insert(at, baked[at].clone());
    }
    built
}

/// The solids of the level city as they were baked. What stands on the platform of the crier is
/// taken away, once each, and leaves the plan of it. The tower is a row in `carved::CARVED`.
pub(in crate::city) fn before_the_crier(mut built: Footprints, baked: &Footprints) -> Footprints {
    let on_top = solids().into_iter().filter(|solid| {
        solid.high >= WALK_BAND_LO && solid.low <= WALK_BAND_HI && on_the_platform(&solid.ring)
    });
    for solid in on_top {
        if baked.contains(&solid.ring) {
            continue;
        }
        let at = built.iter().position(|ring| *ring == solid.ring);
        built.remove(at.unwrap_or_else(|| panic!("{:?} stops nobody", solid.ring)));
    }
    built
}

#[test]
fn the_pack_is_whole_and_every_face_looks_the_way_it_is_lit() {
    let pack = pack();
    let (mut faces, mut shadows) = (0, 0);
    for Batch {
        name,
        mesh,
        tangents,
    } in &pack.batches
    {
        let count = mesh.positions.len();
        let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
        assert!(count > 0 && others == [count; 3] && tangents.len() == count);
        let places = mesh.positions.iter().flatten();
        let mut all = places.chain(mesh.uvs.iter().flatten());
        assert!(all.all(|v| v.is_finite()));
        for (normal, tangent) in mesh.normals.iter().zip(tangents) {
            let along = Vec4::from(*tangent);
            assert!(along.w.abs() == 1.0 && along.xyz().dot((*normal).into()).abs() < 0.05);
        }
        let mut turned = 0;
        for face in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
            turned += usize::from((b - a).cross(c - a).dot(normals.sum()) <= 0.0);
        }
        assert!(
            turned * 1_000 <= mesh.indices.len() / 3,
            "{name}: {turned} turned"
        );
        // More light than there is would shine at night.
        assert!(mesh.colors.iter().all(|c| c[3] <= 1.01), "{name}");
        faces += mesh.indices.len() / 3;
        if ["stone", "rubble", "lime", "oak", "slate", "tile"].contains(name) {
            shadows += mesh.indices.len() / 3;
        }
    }
    eprintln!("BELLSTAND faces={faces} shadows={shadows}");
    // A third of them are the porch.
    assert!((40_000..95_000).contains(&faces), "{faces} faces");
    assert!(shadows < 75_000, "{shadows} in the shadow map");
}

/// The streets were baked round the block of the plan, the platform and the walls of the porch.
/// Nothing that stops a body is anywhere else but what stands close by those walls, so nobody has
/// less room than before.
#[test]
fn nothing_low_stands_outside_the_old_plan() {
    let block = block();
    let stray = |all: &[Solid]| -> Vec<[f32; 2]> {
        let low = all.iter().filter(|solid| solid.low < 2.5);
        low.filter(|solid| !on_the_platform(&solid.ring) && !by_the_walls(solid))
            .flat_map(|solid| solid.ring.clone())
            .filter(|&[x, z]| away(&block, vec2(x, z)) > 0.002)
            .collect()
    };
    let mut all = solids();
    assert!(all.iter().filter(|solid| solid.low < 2.5).count() > 20);
    assert_eq!(stray(&all), Vec::<[f32; 2]>::new());
    // Control: a buttress one foot out in the street.
    all.push(boxed([33.5, -186.0, 34.0, -185.0], 0.0, 9.0));
    assert_eq!(stray(&all).len(), 2);
}

/// The walls of the porch are whole but for the arch and the gate, and people go upright through
/// those.
#[test]
fn the_porch_is_open_at_the_arch_and_at_the_gate_only() {
    let porch = porch();
    for ([x0, z0, x1, z1], [from, to]) in WALLS.into_iter().zip(OPENINGS) {
        let count = ((z1 - z0) / 0.1) as usize;
        let mut open = 0;
        for k in 0..count {
            let z = z0 + (k as f32 + 0.43) * 0.1;
            let lowest = |x: f32| {
                let over = porch
                    .iter()
                    .filter(|s| point_in_polygon([x, z].into(), &s.ring));
                over.map(|solid| solid.low).fold(f32::MAX, f32::min)
            };
            let way = (from..to).contains(&z);
            for x in [x0 + 0.02, (x0 + x1) * 0.5, x1 - 0.02] {
                assert_eq!(lowest(x) > 0.0, way, "{x} {z}");
            }
            // Out in the middle of an opening there is room for the head.
            if (from + 0.9..to - 0.9).contains(&z) {
                let head = lowest((x0 + x1) * 0.5);
                assert!((HEAD_M..3.0).contains(&head), "{z}: {head}");
                open += 1;
            }
        }
        assert!(open > 10, "{open}");
    }
}

/// The table and the planks are no nearer than the walls are to where people walk, in both cities.
#[test]
fn nobody_walks_into_what_stands_in_the_porch() {
    let [x0, z0, x1, z1] = PORCH;
    for (city, nav) in streets() {
        let walked_into = |bodies: &[Solid]| {
            let mut hits = 0;
            for i in 0..((x1 - x0) / 0.05) as usize {
                for j in 0..((z1 - z0) / 0.05) as usize {
                    let at = vec2(x0, z0) + (vec2(i as f32, j as f32) + 0.47) * 0.05;
                    hits += usize::from(
                        nav.is_walkable(at.x.into(), at.y.into())
                            && bodies.iter().any(|s| point_in_polygon(at, &s.ring)),
                    );
                }
            }
            hits
        };
        let mut bodies = porch();
        bodies.retain(meets_a_body);
        assert_eq!(walked_into(&bodies), 0, "{city}");
        // Control: a table of the usual breadth.
        let [x, from, _, to] = ASIDE[0];
        bodies.push(boxed([x, from, x + 0.65, to], 0.0, 0.8));
        assert!(walked_into(&bodies) > 100, "{city}");
    }
}

/// Carts with their loads go under the arch by the road, and everybody else along the ways of
/// both cities, as far beside a way as it is wide. The street falls away to the south, so there
/// is only more room there than on the square.
#[test]
fn a_loaded_cart_goes_under_the_arch() {
    for (city, nav) in streets() {
        let links = nav.adjacency();
        let at = |node: usize| {
            let [x, z] = nav.node_xz(node);
            vec2(x as f32, z as f32)
        };
        let near = |node: &usize| at(*node).distance(vec2(20.0, -190.0)) < 60.0;
        let mut ways = Vec::new();
        for node in (0..links.len()).filter(near) {
            for edge in links[node].iter().filter(|edge| edge.to > node) {
                ways.push(([at(node), at(edge.to)], edge.half_width_m as f32));
            }
        }
        for place in ROAD {
            let nodes = (0..links.len()).map(|node| at(node).distance(place));
            assert!(
                nodes.fold(f32::MAX, f32::min) < 0.3,
                "{city}: no road at {place}"
            );
        }
        let hit = |solid: &Solid| {
            let [high, half] = LOAD;
            let mut near = ways.iter();
            let folk =
                solid.low < BURDEN_M && near.any(|(way, wide)| beside(&solid.ring, *way) < *wide);
            let mut road = ROAD.windows(2);
            let cart =
                solid.low < high && road.any(|way| beside(&solid.ring, [way[0], way[1]]) < half);
            solid.high > HEAD_M && (folk || cart)
        };
        let under = ways.iter().filter(|([a, b], _)| {
            (0..=8).any(|k| {
                let p = a.lerp(*b, k as f32 / 8.0);
                roof(p.x, p.y).is_some()
            })
        });
        assert!(under.count() > 0, "{city}: no way goes under the arch");
        let mut all = solids();
        all.retain(|solid| !on_the_platform(&solid.ring));
        // The walls of the watch-house are beside the ways, and were when it was one block.
        all.retain(|solid| solid.low > 0.5);
        assert!(!all.iter().any(hit), "{city}: too low");
        // Control: the same arch, a man lower.
        for solid in &mut all {
            solid.low -= 1.8;
        }
        assert!(all.iter().any(hit), "{city}: any height will do");
    }
}

/// Does a body at a place meet a convex solid? It does unless some side keeps them apart.
fn meets(ring: &[[f32; 2]], at: Vec2) -> bool {
    let corners = || ring.iter().map(|&p| Vec2::from(p));
    let sides = corners().zip(corners().cycle().skip(1));
    let across = sides.map(|(a, b)| (b - a).perp().normalize());
    across.chain([Vec2::X, Vec2::Y]).all(|way| {
        let reach = BODY_M * (way.x.abs() + way.y.abs());
        let along = corners().map(|p| p.dot(way));
        let (low, high) = along.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
        let middle = at.dot(way);
        middle + reach > low + 1e-4 && middle - reach < high - 1e-4
    })
}

/// How many places on the paving round the tower have room for a body and no way out to the
/// middle of the square.
fn shut_in(all: &[Solid]) -> usize {
    const STEP_M: f32 = 0.1;
    const SIZE: [usize; 2] = [340, 460];
    let at = |i: usize, j: usize| vec2(27.0, -206.0) + vec2(i as f32, j as f32) * STEP_M;
    let walls: Vec<_> = all
        .iter()
        .filter(|solid| solid.high > WALK_BAND_LO + STEP_UP_M && solid.low < WALK_BAND_HI)
        .collect();
    let free: Vec<bool> = (0..SIZE[0] * SIZE[1])
        .map(|cell| {
            let p = at(cell / SIZE[1], cell % SIZE[1]);
            !walls.iter().any(|solid| meets(&solid.ring, p))
        })
        .collect();
    let mut reached = vec![false; free.len()];
    assert!(free[230]);
    reached[230] = true;
    let mut next = VecDeque::from([230]);
    while let Some(cell) = next.pop_front() {
        let (i, j) = (cell / SIZE[1], cell % SIZE[1]);
        let beside = [
            (i > 0).then(|| cell - SIZE[1]),
            (i + 1 < SIZE[0]).then(|| cell + SIZE[1]),
            (j > 0).then(|| cell - 1),
            (j + 1 < SIZE[1]).then(|| cell + 1),
        ];
        for cell in beside.into_iter().flatten() {
            if free[cell] && !reached[cell] {
                reached[cell] = true;
                next.push_back(cell);
            }
        }
    }
    (0..free.len()).filter(|&k| free[k] && !reached[k]).count()
}

/// One can step in between the buttresses, and out again.
#[test]
fn a_body_finds_its_way_out_from_between_the_buttresses() {
    let mut all = solids();
    // The gaol, whose wall is near the door.
    all.push(boxed([39.0, -211.2, 50.0, -203.2], 0.0, 4.4));
    let bay = vec2(34.9, -183.4);
    assert!(
        !all.iter()
            .any(|solid| solid.low < HEAD_M && meets(&solid.ring, bay))
    );
    assert_eq!(shut_in(&all), 0);
    // Control: boards across the bay.
    all.push(boxed([33.8, -185.9, 33.9, -180.9], 0.0, 1.5));
    assert!(shut_in(&all) > 50);
}

/// The street has a hole as large as the block of the plan, and the soil in it lies a metre down in
/// the city that climbs. Where the walls stand back there are flags, so nobody looks into it.
#[test]
fn there_are_flags_between_the_buttresses() {
    let pack = pack();
    let stone = pack.batches.iter().find(|batch| batch.name == "stone");
    let mesh = &stone.unwrap().mesh;
    let corners = |face: &[u32]| [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
    let flat: Vec<[Vec2; 3]> = mesh
        .indices
        .chunks_exact(3)
        .map(corners)
        .filter(|face| face.iter().all(|p| (-0.04..0.03).contains(&p.y)))
        .map(|face| face.map(|p| p.xz() + PLACE))
        .collect();
    let walls = solids();
    // The places in the open parts that see the soil, if the first `flags` were not there.
    let bare = |flags: &[[Vec2; 3]]| {
        let mut bare = 0;
        for [x0, z0, x1, z1] in OPEN {
            let count = |from: f32, to: f32| ((to - from) / 0.2) as usize;
            for i in 0..count(x0, x1) {
                for j in 0..count(z0, z1) {
                    let at = vec2(x0, z0) + (vec2(i as f32, j as f32) + 0.47) * 0.2;
                    let built = walls
                        .iter()
                        .any(|solid| solid.low <= 0.0 && point_in_polygon(at, &solid.ring));
                    let paved = flags
                        .iter()
                        .any(|face| point_in_polygon(at, &face.map(|p| p.to_array())));
                    bare += usize::from(!built && !paved);
                }
            }
        }
        bare
    };
    assert_eq!(bare(&flat), 0);
    // Control: without them.
    assert!(bare(&[]) > 400);
}

/// The flags carry whoever steps in there, level with the street to a few centimetres. In the
/// level city the ground goes on under all of it.
#[test]
fn the_open_parts_have_a_floor_in_the_city_that_climbs() {
    let view = View::terraces();
    let walls = solids();
    let falls = |world: &CollisionWorld| {
        let solids = world.solids();
        let (mut places, mut falls) = (0, 0);
        for [x0, z0, x1, z1] in OPEN {
            let count = |from: f32, to: f32| ((to - from) / 0.1) as usize;
            for i in 0..count(x0, x1) {
                for j in 0..count(z0, z1) {
                    let at = vec2(x0, z0) + (vec2(i as f32, j as f32) + 0.47) * 0.1;
                    let mut low = walls.iter().filter(|solid| solid.low <= 0.0);
                    if low.any(|solid| point_in_polygon(at, &solid.ring)) {
                        continue;
                    }
                    places += 1;
                    let street = view.ground(at);
                    let over = solids.iter().filter(|(ring, ..)| {
                        let ring: Vec<_> = ring.iter().map(|p| p.to_array()).collect();
                        point_in_polygon(at, &ring)
                    });
                    let over = over.map(|(.., top)| top - street).filter(|top| *top < 0.5);
                    let floor = over.fold(f32::NEG_INFINITY, f32::max);
                    falls += usize::from(!(-0.08..0.075).contains(&floor));
                }
            }
        }
        (places, falls)
    };
    let mut world = CollisionWorld::default();
    stand(&mut world, Some(&view));
    let (places, bare) = falls(&world);
    assert!(places > 2_000, "only {places} places");
    assert_eq!(bare, 0);
    // Control: the walls alone, at their height.
    let mut world = CollisionWorld::default();
    stand(&mut world, None);
    world.trial_lift([0, 0], view.town_lift(HOUSE));
    assert_eq!(falls(&world), (places, places));
}

/// How high one comes on the way up to the stand where the crier has his place, from paving that is
/// `street` over the floor of the tower. `None` if a step is higher than one that a body takes.
fn climb(street: f32) -> Option<f32> {
    const UP: [Vec2; 5] = [
        vec2(12.15, -172.2),
        vec2(12.15, -169.2),
        vec2(14.0, -169.2),
        vec2(17.4, -169.2),
        vec2(17.4, -166.4),
    ];
    let mut all = solids();
    // The plan's own box stands on the paving, and the pack on the floor of the tower.
    all.push(boxed(BOARDS, street, street + STEP_M));
    let mut feet = street;
    for pair in UP.windows(2) {
        let steps = (pair[0].distance(pair[1]) / 0.05).ceil() as usize;
        for k in 0..=steps {
            let at = pair[0].lerp(pair[1], k as f32 / steps as f32);
            let under = |solid: &&Solid| meets(&solid.ring, at) && solid.low < feet + 1.8;
            let tops = all.iter().filter(under).map(|solid| solid.high);
            let top = tops.fold(street, f32::max);
            if top > feet + STEP_UP_M {
                return None;
            }
            feet = top;
        }
    }
    Some(feet)
}

#[test]
fn the_platform_has_steps_all_the_way() {
    let view = View::terraces();
    let foot = view.ground(vec2(12.15, -171.5)) - view.town_lift(HOUSE);
    assert!(foot < -0.02, "the paving is {foot} m over the floor");
    for street in [0.0, foot] {
        let top = climb(street).unwrap_or_else(|| panic!("shut from {street}"));
        assert!((top - 1.9).abs() < 0.01, "{top}");
    }
    // Control: paving a hand lower.
    assert_eq!(climb(-0.1), None);
}

/// The rail at the back of the landing of the watch ends short of the tower, 8.71 m up. A pier
/// stands in the gap.
#[test]
fn nobody_falls_between_the_landing_and_the_tower() {
    let open = |all: &[Solid]| {
        (0..=12)
            .map(|k| vec2(33.8 + k as f32 * 0.05, -176.42))
            .filter(|&at| {
                !all.iter().any(|solid| {
                    solid.low < 8.8 && solid.high > 9.9 && point_in_polygon(at, &solid.ring)
                })
            })
            .count()
    };
    let mut all = solids();
    assert_eq!(open(&all), 0);
    // Control: without the pier.
    all.retain(|solid| (solid.low - 8.16).abs() > 0.01);
    assert!(open(&all) > 8);
}

/// The hen of tomorrow stands on a corner of the boards (`missing_hen`), under the open sky.
#[test]
fn the_corner_of_the_hen_is_free() {
    let feet = vec2(10.9, -163.6);
    let over = |solid: &Solid| solid.high > 0.81 && away(&solid.ring, feet) < 0.45;
    assert!(!solids().iter().any(over));
    let under = |solid: &Solid| solid.high == 0.8 && point_in_polygon(feet, &solid.ring);
    assert!(solids().iter().any(under));
}

/// Over her whole swing the bell touches no stone and no timber of the tower.
#[test]
fn the_scold_swings_clear_of_her_tower() {
    let mut world = CollisionWorld::default();
    stand(&mut world, None);
    let hits = |world: &CollisionWorld| {
        let every = scold::tests::the_whole_swing();
        every.filter(|&at| world.contains_point(at)).count()
    };
    assert!(scold::tests::the_whole_swing().count() > 5_000);
    assert_eq!(hits(&world), 0);
    // Control: a rail across the arch at the height of her lip.
    world.add_box(vec3(34.6, 26.4, -185.7), vec3(34.8, 27.4, -181.0));
    assert!(hits(&world) > 0);
}

/// The street of the square and the floor of the tower are one height.
#[test]
fn the_square_is_level_in_both_cities() {
    let view = View::terraces();
    let floor = view.town_lift(HOUSE);
    let [x0, z0, x1, z1] = BOARDS;
    let feet = [
        [x0, z0],
        [x1, z0],
        [x1, z1],
        [x0, z1],
        [33.8, -190.0],
        [33.8, -178.0],
    ];
    for [x, z] in feet {
        let street = view.ground(vec2(x, z));
        assert!(
            (street - floor).abs() < 0.12,
            "{x} {z}: {street}, not {floor}"
        );
    }
}

/// The galleries hang at the height of the tower, and their houses stand lower in the city that
/// climbs. No roof of a gallery comes over the eaves there.
#[test]
fn the_galleries_stay_under_the_eaves() {
    let view = View::terraces();
    let houses = plan::load().buildings;
    let over = |raise: f32| {
        let mut over = Vec::new();
        for id in ["omb_i0217", "omb_f0213", "omb_f0200", "omb_f0197"] {
            let house = houses.iter().find(|house| house.id == id).unwrap();
            let eave = crate::city::building_verticals(house).1;
            let lower = (view.town_lift(id) - view.town_lift(HOUSE)).min(0.0);
            let at_the_wall = |solid: &Solid| {
                let mut ring = solid.ring.iter();
                solid.low > HEAD_M && ring.all(|&at| away(&house.polygon, at.into()) < 2.2)
            };
            let hung: Vec<_> = solids().into_iter().filter(at_the_wall).collect();
            assert!(!hung.is_empty(), "{id} has no gallery");
            let top = hung.iter().map(|solid| solid.high).fold(f32::MIN, f32::max);
            if top + raise > eave + lower {
                over.push((id, top, eave + lower));
            }
        }
        over
    };
    let high = over(0.0);
    assert!(high.is_empty(), "{high:?}");
    // Control: a storey higher.
    assert!(!over(3.0).is_empty());
}

#[test]
fn every_light_has_its_lantern() {
    let pack = pack();
    let glow = pack.batches.iter().find(|batch| batch.name == "glow");
    let glow = &glow.unwrap().mesh.positions;
    for lamp in LAMPS {
        let near = glow
            .iter()
            .map(|&p| (Vec3::from(p) + vec3(PLACE.x, 0.0, PLACE.y)).distance(lamp));
        assert!(near.fold(f32::MAX, f32::min) < 0.35, "{lamp}");
    }
}

/// The rain ends on the tiles of the covered way, and beside them it falls on the road.
#[test]
fn the_rain_ends_on_the_covered_way() {
    let middle = (WAY[0] + WAY[1]) * 0.5;
    let over = roof(middle.x, middle.y).unwrap();
    let tiles = pack();
    let tiles = tiles.batches.iter().find(|batch| batch.name == "tile");
    let near = tiles
        .unwrap()
        .mesh
        .positions
        .iter()
        .filter(|p| vec2(p[0], p[2]).distance(middle - PLACE) < 1.2);
    let top = near.map(|p| p[1]).fold(f32::MIN, f32::max);
    assert!((top - over).abs() < 0.35, "{top} and not {over}");
    assert!(roof(24.0, -200.0).is_none() && roof(38.0, -212.0).is_none());
}
