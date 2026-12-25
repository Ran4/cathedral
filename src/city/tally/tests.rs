use super::*;
use crate::{
    city::{
        add_rotated_box_collider, building_verticals,
        carved::{Footprints, footprints},
        door_edges,
        pack::Solid,
        plan, plan_facade_openings, point_in_polygon, segment_distance_squared,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
};
use bevy::image::ImageLoaderSettings;
use cathedral_sim::{
    Dog, NavData,
    dogs::{seed_pack, step_dogs},
};
use std::collections::VecDeque;

/// Half the breadth of whoever plays.
const BODY_M: f32 = 0.35;
/// Whoever works at a post wanders this far from it (`round.rs`: 0.1 m less than
/// `ROUND_ARRIVE_RADIUS_M`).
const WANDER_M: f32 = 5.9;
/// The heads of the tallest people.
const HEAD_M: f32 = 1.9;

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

/// The solids over the level street, with their plans in the city.
fn solids() -> Vec<Solid> {
    let mut solids = pack().solids;
    for solid in &mut solids {
        for [x, z] in &mut solid.ring {
            (*x, *z) = (PLACE.x + *x, PLACE.y + *z);
        }
    }
    solids
}

fn meets_a_body(solid: &Solid) -> bool {
    solid.high >= WALK_BAND_LO && solid.low <= WALK_BAND_HI
}

/// How far a place is from a convex plan.
fn away(ring: &[[f32; 2]], at: Vec2) -> f32 {
    if point_in_polygon(at, ring) {
        return 0.0;
    }
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let near = sides.map(|(&a, &b)| segment_distance_squared(at, a.into(), b.into()));
    near.fold(f32::MAX, f32::min).sqrt()
}

/// How near a way comes to a plan.
fn beside(ring: &[[f32; 2]], [a, b]: [Vec2; 2]) -> f32 {
    let steps = (a.distance(b) / 0.05).ceil().max(1.0) as usize;
    let places = (0..=steps).map(|k| a.lerp(b, k as f32 / steps as f32));
    places.map(|at| away(ring, at)).fold(f32::MAX, f32::min)
}

/// What stops somebody who walks under the bridge at this place.
pub(in crate::city) fn stands_at(x: f32, z: f32) -> bool {
    thread_local! {
        static STANDING: Vec<Solid> = solids().into_iter().filter(meets_a_body).collect();
    }
    STANDING.with(|all| all.iter().any(|s| away(&s.ring, vec2(x, z)) < 0.001))
}

/// The two stands of the plan that are gone, as they stopped a body.
fn old_stands() -> Footprints {
    let plan = plan::load();
    let stands = STANDS.map(|id| {
        let stand = plan.fixtures.iter().find(|fixture| fixture.id == id);
        let stand = stand.unwrap_or_else(|| panic!("no {id}"));
        let mut world = CollisionWorld::default();
        let [x, z] = stand.position;
        let turn = stand.angle_deg.to_radians();
        add_rotated_box_collider(&mut world, vec3(x, 0.0, z), stand.size.into(), turn, 1.35);
        footprints(&world).remove(0)
    });
    stands.to_vec()
}

/// The solids of the level city as they were baked: without the bridge of today, and with the
/// two stands. Every stone of it must be there, once. When the streets are baked anew the file
/// has the stones and not the stands, and nothing is changed.
pub(in crate::city) fn before_the_bridge(mut built: Footprints, baked: &Footprints) -> Footprints {
    for solid in solids().into_iter().filter(meets_a_body) {
        if baked.contains(&solid.ring) {
            continue;
        }
        let at = built.iter().position(|ring| *ring == solid.ring);
        built.remove(at.unwrap_or_else(|| panic!("{:?} stops nobody", solid.ring)));
    }
    let mut stands: Vec<_> = old_stands()
        .into_iter()
        .filter_map(|ring| Some((baked.iter().position(|old| *old == ring)?, ring)))
        .collect();
    stands.sort_by_key(|(at, _)| *at);
    for (at, ring) in stands {
        assert!(!built.contains(&ring), "a stand is still there: {ring:?}");
        built.insert(at.min(built.len()), ring);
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
        faces += mesh.indices.len() / 3;
        let flat = ["cut", "rope", "iron", "dark", "glow"];
        if !flat.contains(&stands(name, None).1) {
            shadows += mesh.indices.len() / 3;
        }
    }
    println!("TALLY triangles={faces} shadows={shadows}");
    assert!((80_000..175_000).contains(&faces), "{faces} triangles");
    assert!(shadows < 120_000, "{shadows} in the shadow map");
}

#[test]
fn a_relief_is_read_as_numbers() {
    let mut settings = ImageLoaderSettings::default();
    assert!(settings.is_srgb, "nobody has to say it any more");
    numbers(&mut settings);
    assert!(!settings.is_srgb);
}

/// Where the Lantern Road cart comes in on a Lowmarket and turns, as in
/// `cathedral_sim::round::cart_road`, and half the breadth of its wheels.
const CART: [[f32; 2]; 12] = [
    [-183.0, 98.5],
    [-199.0, 95.5],
    [-212.0, 83.0],
    [-214.0, 68.0],
    [-212.625, 68.25],
    [-211.0, 67.5],
    [-209.25, 67.75],
    [-207.75, 69.0],
    [-207.375, 70.75],
    [-207.75, 72.5],
    [-209.0, 74.625],
    [-212.0, 83.0],
];
const WHEELS_M: f32 = 1.232;

/// Every way under the bridge is as open as when the streets were baked: the links in their whole
/// breadth, the room round the three posts and by the hoist, the places of the crowd and the cart.
#[test]
fn everybody_walks_and_stands_where_they_did() {
    let standing: Vec<_> = solids().into_iter().filter(|s| s.low < HEAD_M).collect();
    assert!(standing.len() >= 4);
    let stand = old_stands();
    // The pier is where nobody could go before either.
    let in_the_stand = |solid: &Solid| {
        let inside = |p: &[f32; 2]| point_in_polygon(Vec2::from(*p), &stand[0]);
        solid.ring.iter().all(inside)
    };
    let piers = standing.iter().filter(|solid| in_the_stand(solid));
    assert_eq!(piers.count(), 1);
    for (city, nav) in streets() {
        let links = nav.adjacency();
        let at = |node: usize| {
            let [x, z] = nav.node_xz(node);
            vec2(x as f32, z as f32)
        };
        let near = |node: &usize| at(*node).distance(PLACE) < 60.0;
        let mut ways = Vec::new();
        for node in (0..links.len()).filter(near) {
            for edge in &links[node] {
                ways.push(([at(node), at(edge.to)], edge.half_width_m as f32));
            }
        }
        assert!(ways.len() > 60, "{city}: {}", ways.len());
        let blocks = |ring: &[[f32; 2]]| ways.iter().find(|(way, room)| beside(ring, *way) < *room);
        let mut posts = Vec::new();
        for place in ["The Tallage", "The Tally Bridge", "Tallage toll-house"] {
            posts.push(at(nav.place(place).unwrap().node));
        }
        let spots = nav.resident_places().patches.iter().flat_map(|p| &p.spots);
        let spots: Vec<_> = spots
            .map(|spot| vec2(spot.xz[0] as f32, spot.xz[1] as f32))
            .collect();
        assert!(spots.len() > 500);
        for solid in &standing {
            // What stands out of a wall by less than a hand's breadth was never walked on.
            let walked = solid.ring.iter().any(|&[x, z]| {
                [-0.02, 0.02]
                    .iter()
                    .any(|e| nav.is_walkable(f64::from(x + e), f64::from(z + e)))
            });
            if !walked && !in_the_stand(solid) {
                continue;
            }
            assert!(blocks(&solid.ring).is_none(), "{city}: {:?}", solid.ring);
            if !in_the_stand(solid) {
                for post in &posts {
                    let off = away(&solid.ring, *post);
                    assert!(
                        off > WANDER_M + 0.3,
                        "{city}: {:?} {off} from {post}",
                        solid.ring
                    );
                }
            }
            assert!(spots.iter().all(|&spot| away(&solid.ring, spot) > 1.0));
            // Where the two tenders of the pawnshop's hoist stand (`rooms.json`).
            for tender in [vec2(-198.0, 38.0), vec2(-198.5, 41.0)] {
                let off = away(&solid.ring, tender);
                assert!(off > 2.5, "{city}: {:?} {off} from {tender}", solid.ring);
            }
            for way in CART.windows(2) {
                let off = beside(&solid.ring, [way[0].into(), way[1].into()]);
                assert!(
                    off > WHEELS_M + 0.3,
                    "{off} from the cart: {:?}",
                    solid.ring
                );
            }
        }
        // Control: a pier in the middle of the street, where the old picture has it.
        let middle = [
            [-215.0, 70.0],
            [-212.0, 70.0],
            [-212.0, 78.0],
            [-215.0, 78.0],
        ];
        assert!(blocks(&middle).is_some());
    }
}

/// A dog goes wherever the street net is open, and it was baked before all of this.
#[test]
fn the_dog_of_the_square_goes_through_nothing() {
    let standing: Vec<_> = solids().into_iter().filter(|s| s.low < 1.0).collect();
    for (city, nav) in streets() {
        // The way of some hundred strolls.
        let through = |dog: Dog| {
            let mut dog = [dog];
            (0..80_000).any(|_| {
                step_dogs(&mut dog, 0.25, &nav);
                let at = dog[0].position_m;
                let at = vec2(at.x as f32, at.z as f32);
                dog[0].is_moving() && standing.iter().any(|s| away(&s.ring, at) == 0.0)
            })
        };
        let mut pack = seed_pack(&nav).into_iter();
        let mut dog = pack.find(|dog| dog.id.as_str() == "dog_tallage").unwrap();
        assert!(!through(dog.clone()), "{city}");
        // Control: the leash it had before.
        dog.leash_m = 28.0;
        assert!(through(dog), "{city}");
    }
}

/// The places under and round the bridge where a body has room and that it can walk to from the
/// street before the bridge.
fn reached(all: &[Solid]) -> impl Fn(Vec2) -> bool + use<> {
    const STEP_M: f32 = 0.1;
    const SIZE: [usize; 2] = [480, 420];
    let low = vec2(-236.0, 54.0);
    let mut free = vec![true; SIZE[0] * SIZE[1]];
    for (cell, free) in free.iter_mut().enumerate() {
        let at = low + vec2((cell / SIZE[1]) as f32, (cell % SIZE[1]) as f32) * STEP_M;
        let square = [
            [-1.0, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
            [0.0, 0.0],
        ];
        let body = square.map(|corner| at + Vec2::from(corner) * BODY_M);
        *free = all.iter().all(|solid| {
            let inside = |p: &[f32; 2]| {
                let off = (Vec2::from(*p) - at).abs();
                off.max_element() < BODY_M
            };
            !body.iter().any(|&p| point_in_polygon(p, &solid.ring))
                && !solid.ring.iter().any(inside)
        });
    }
    let index = move |at: Vec2| {
        let cell = ((at - low) / STEP_M).round().as_ivec2();
        let holds = cell.x >= 0 && cell.y >= 0;
        let [i, j] = [cell.x as usize, cell.y as usize];
        (holds && i < SIZE[0] && j < SIZE[1]).then_some(i * SIZE[1] + j)
    };
    let start = index(vec2(-213.5, 58.0)).unwrap();
    assert!(free[start]);
    let mut seen = vec![false; free.len()];
    seen[start] = true;
    let mut next = VecDeque::from([start]);
    while let Some(cell) = next.pop_front() {
        let (i, j) = (cell / SIZE[1], cell % SIZE[1]);
        let around = [
            (i > 0).then(|| cell - SIZE[1]),
            (i + 1 < SIZE[0]).then(|| cell + SIZE[1]),
            (j > 0).then(|| cell - 1),
            (j + 1 < SIZE[1]).then(|| cell + 1),
        ];
        for cell in around.into_iter().flatten() {
            if free[cell] && !seen[cell] {
                seen[cell] = true;
                next.push_back(cell);
            }
        }
    }
    move |at| index(at).is_some_and(|cell| seen[cell])
}

/// The two houses, which the bridge goes between.
fn houses() -> Vec<Solid> {
    let plan = plan::load();
    let houses = plan.buildings.iter();
    let houses = houses.filter(|house| [WAREHOUSE, TOLL_HOUSE].contains(&house.id.as_str()));
    houses
        .map(|house| Solid {
            ring: house.polygon.clone(),
            low: 0.0,
            high: building_verticals(house).1,
        })
        .collect()
}

#[test]
fn a_body_goes_through_both_arches_the_hall_and_the_passage() {
    let mut all: Vec<_> = solids().into_iter().filter(meets_a_body).collect();
    all.extend(houses());
    let ways = [
        ("the west arch", vec2(-227.0, 71.6)),
        ("the middle arch", vec2(-211.0, 71.6)),
        ("the hall", vec2(-201.0, 73.6)),
        ("the passage", vec2(-195.5, 68.5)),
        ("the bench of the toll", vec2(-194.54, 78.54)),
        ("the counter of the toll", vec2(-193.7, 75.9)),
        ("the street behind", vec2(-213.5, 92.0)),
        ("before the warehouse", vec2(-231.1, 71.6)),
    ];
    let open = reached(&all);
    for (name, at) in ways {
        // The two posts are a hand's breadth from the wall of the toll-house.
        let near = [0.0, -0.1, -0.2, -0.3].map(|x| at + vec2(x, 0.0));
        assert!(near.into_iter().any(&open), "{name}");
    }
    // Control: a wall across the passage and the hall shuts both.
    let wall = |x0: f32, z0: f32, x1: f32, z1: f32| Solid {
        ring: vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]],
        low: 0.0,
        high: 2.0,
    };
    all.extend([
        wall(-205.2, 70.0, -205.0, 77.2),
        wall(-199.0, 67.0, -193.0, 67.2),
        wall(-199.0, 79.1, -193.0, 79.3),
    ]);
    let shut = reached(&all);
    assert!(!shut(vec2(-201.0, 73.6)) && !shut(vec2(-195.5, 72.0)));
    assert!(shut(vec2(-211.0, 71.6)));
}

/// Whoever stands in the hall under the tower sees no sky over its walls or over its arch.
#[test]
fn the_sky_does_not_show_over_the_walls_of_the_hall() {
    const EYE_M: f32 = 1.65;
    let faces = |pack: Pack| {
        let mut faces = Vec::new();
        for Batch { name, mesh, .. } in &pack.batches {
            // The ropes and the irons are thin, and what swings hangs elsewhere.
            if !matches!(*name, "wall" | "cut" | "oak" | "dark") {
                continue;
            }
            for face in mesh.indices.chunks_exact(3) {
                let ring = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
                let middle = (ring[0] + ring[1] + ring[2]) / 3.0;
                if (middle - vec3(12.0, 3.0, 0.1))
                    .abs()
                    .cmplt(vec3(4.5, 2.0, 4.5))
                    .all()
                {
                    faces.push(ring);
                }
            }
        }
        faces
    };
    // Whether there is a face that looks at the eye on the way to a place, or close behind it.
    let stops = |faces: &[[Vec3; 3]], eye: Vec3, at: Vec3| {
        let way = at - eye;
        faces.iter().any(|&[a, b, c]| {
            let normal = (b - a).cross(c - a);
            let turned = normal.dot(way);
            if turned >= 0.0 {
                return false;
            }
            let far = normal.dot(a - eye) / turned;
            let hit = eye + way * far;
            let inside = |p: Vec3, q: Vec3| (q - p).cross(hit - p).dot(normal) >= 0.0;
            (0.0..1.3).contains(&far) && inside(a, b) && inside(b, c) && inside(c, a)
        })
    };
    let mut places = Vec::new();
    for k in 0..20 {
        let x = HALL_X[0] + 0.7 + k as f32 * 0.29;
        places.extend(HALL_Z.map(|z| vec3(x, 3.76, z)));
        // Between the arch and the beam along the ceiling, whose foot is at 3.5 m.
        let along = (k as f32 - 9.5) * 0.1;
        let [foot, crown] = HALL_ARCH_Y;
        let arch = foot + (crown - foot) * (1.0 - along * along).sqrt();
        let [from, to] = HALL_Z;
        let z = (from + to) * 0.5 + along * (to - from) * 0.5;
        places.push(vec3(HALL_ARCH_X - 0.05, (arch + 3.5) * 0.5, z));
    }
    let open = |faces: &[[Vec3; 3]]| {
        let mut open = Vec::new();
        for x in [9.9, 11.2, 12.6, 14.0] {
            for z in [-2.8, -1.4, 0.1, 1.6, 3.0] {
                let eye = vec3(x, EYE_M, z);
                let seen = places.iter().filter(|at| !stops(faces, eye, **at));
                open.extend(seen.map(|at| (eye, *at)));
            }
        }
        open
    };
    let found = open(&faces(pack()));
    assert!(found.is_empty(), "{} as {:?}", found.len(), found.first());
    // Control: without what closes the hall there was sky in both places.
    let form = open(&faces(pack::read(PACK, MAGIC, "tally.bin")));
    let arch = form.iter().filter(|(_, at)| at.x < HALL_X[0] + 0.6).count();
    println!("TALLY sky in the hall: {} and {arch}", form.len() - arch);
    assert!(
        arch > 50 && form.len() - arch > 200,
        "{arch} {}",
        form.len()
    );
}

/// Whatever is drawn where a body would go has a solid, or is thinner than a hand.
#[test]
fn nothing_low_is_only_a_picture() {
    const SKIN_M: f32 = 0.16;
    let pack = pack();
    let mut all = solids();
    all.extend(houses());
    let loose = |all: &[Solid]| {
        let mut loose = Vec::new();
        for Batch { name, mesh, .. } in &pack.batches {
            let hangs = if name.starts_with(SWINGS) {
                PIVOT
            } else {
                Vec3::ZERO
            };
            for &corner in &mesh.positions {
                let at = Vec3::from(corner) + hangs + vec3(PLACE.x, 0.0, PLACE.y);
                let stopped = |solid: &Solid| {
                    solid.low - 0.3 < at.y
                        && at.y < solid.high + 0.3
                        && away(&solid.ring, at.xz()) < SKIN_M
                };
                if (0.2..2.3).contains(&at.y) && !all.iter().any(stopped) {
                    loose.push((*name, at));
                }
            }
        }
        loose
    };
    let found = loose(&all);
    assert!(found.is_empty(), "{} as {:?}", found.len(), found.first());
    // Control: without its solids the bridge is a picture.
    assert!(loose(&houses()).len() > 1_000);
}

#[test]
fn the_rain_ends_on_the_tiles() {
    let pack = pack();
    let tiles = pack
        .batches
        .iter()
        .find(|batch| batch.name == "tile")
        .unwrap();
    let mut covered = 0;
    for &corner in &tiles.mesh.positions {
        let at = Vec3::from(corner) + vec3(PLACE.x, 0.0, PLACE.y);
        // Not the pots on the chimneys, nor the roofs on the face of the warehouse, nor the end of
        // the bridge's roof, which goes in under the eaves of the tower.
        let hidden = at.x < -230.0 || (-205.7..-204.9).contains(&at.x);
        let Some(top) = roof(at.x, at.z).filter(|top| !hidden && at.y < top + 1.2) else {
            continue;
        };
        covered += 1;
        // The ends of the tower's roofs slope too, and the rain takes them for the ridge.
        assert!(at.y > top - 3.7, "tiles at {at} and the rain at {top}");
    }
    assert!(covered > 1_500, "{covered}");
    // Under the arches it is dry, and behind them and before them it is not.
    assert!(roof(-213.5, 71.6).is_some_and(|top| top > 13.0));
    assert!(roof(-194.5, 78.5).is_some());
    assert!(roof(-213.5, 77.0).is_none() && roof(-213.5, 67.0).is_none());
}

/// The smoke rises out of the pots.
#[test]
fn every_chimney_has_its_mouth() {
    let pack = pack();
    let tiles = pack.batches.iter().find(|batch| batch.name == "tile");
    let pots = &tiles.unwrap().mesh.positions;
    for mouth in CHIMNEYS {
        let near = pots.iter().map(|&p| mouth.distance(p.into()));
        let near = near.fold(f32::MAX, f32::min);
        assert!(near < 0.4, "no pot at {mouth}, the nearest is {near} off");
    }
}

/// The lanterns that give light hang where the light comes from.
#[test]
fn every_light_has_its_lantern() {
    let pack = pack();
    let glow = pack.batches.iter().find(|batch| batch.name == "glow");
    let glass = &glow.unwrap().mesh.positions;
    for (lamp, ..) in LANTERNS {
        let near = glass.iter().map(|&p| lamp.distance(p.into()));
        let near = near.fold(f32::MAX, f32::min);
        assert!(
            near < 0.35,
            "no lantern at {lamp}, the nearest is {near} off"
        );
    }
}

#[test]
fn the_lantern_burns_in_the_evening() {
    let at = |brightness: f64| {
        flame(Some(&WorldClockState {
            present: true,
            brightness,
            ..default()
        }))
    };
    assert_eq!(at(1.0), 0.0);
    assert_eq!(at(0.05), 1.0);
    assert!((0.0..1.0).contains(&at(0.6)));
    assert_eq!(flame(None), 0.0);
}

/// What frames the windows of the warehouse towards the square goes round them, and nothing stands
/// before the glass: also where the house is lower than the square.
#[test]
fn the_frames_on_the_warehouse_fit_its_windows_in_both_cities() {
    /// The lower and the upper corner of each.
    type Parts = Vec<(Vec2, Vec2)>;
    let plan = plan::load();
    let house = plan.buildings.iter().find(|house| house.id == WAREHOUSE);
    let house = house.unwrap();
    let (base, eaves) = building_verticals(house);
    let [[x0, z], [x1, end]] = [house.polygon[0], house.polygon[1]];
    assert!(z == end && x0 < x1);
    let pack = pack();
    // The parts on the wall as (left, foot, right, top), with the stones by themselves.
    let parts = |lifted: &dyn Fn(&str) -> f32| {
        let (mut all, mut stones) = (Vec::new(), Vec::new());
        for Batch { name, mesh, .. } in &pack.batches {
            let place = vec3(PLACE.x, lifted(name), PLACE.y);
            for face in mesh.indices.chunks_exact(3) {
                let corners =
                    [0, 1, 2].map(|k| place + Vec3::from(mesh.positions[face[k] as usize]));
                let near = |at: &Vec3| (z - 0.45..z + 0.05).contains(&at.z);
                if name.starts_with(SWINGS) || !corners.iter().all(near) {
                    continue;
                }
                let [a, b, c] = corners.map(|at| at.xy());
                let part = (a.min(b).min(c), a.max(b).max(c));
                if name.starts_with(HANGS) && name.ends_with("cut") {
                    stones.push(part);
                }
                all.push(part);
            }
        }
        (all, stones)
    };
    let misfits = |lift: f32, (all, stones): (Parts, Parts)| {
        let rows = plan_facade_openings(house, None, base + lift, eaves + lift);
        assert_eq!(rows[0].len(), 12);
        let bad = rows[0].iter().filter(|pane| {
            let at = vec2(x0 + pane.along, pane.center_y);
            let half = vec2(pane.width, pane.height) * 0.5;
            let over = |low: Vec2, high: Vec2| {
                let meets = |&(a, b): &(Vec2, Vec2)| a.cmplt(high).all() && b.cmpgt(low).all();
                (all.iter().any(meets), stones.iter().any(meets))
            };
            let covered = over(at - half + 0.03, at + half - 0.03).0;
            // A hand's breadth of stone on each side.
            let sides = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|way| {
                let beside = at + way * (half + 0.06);
                over(beside - 0.03, beside + 0.03).1
            });
            covered || sides.contains(&false)
        });
        bad.count()
    };
    let view = View::terraces();
    for (city, trial) in [("level", None), ("terraces", Some(&view))] {
        let lift = trial.map_or(0.0, |view| view.town_lift(WAREHOUSE));
        let bad = misfits(lift, parts(&|name| stands(name, trial).0));
        assert_eq!(bad, 0, "{city}");
    }
    // Control: at the height of the square they stood across every one of them.
    let lift = view.town_lift(WAREHOUSE);
    let bad = misfits(lift, parts(&|_| level(Some(&view))));
    assert_eq!(bad, 12);
}

/// The lofts hide windows of the warehouse, and the tower a part of the arcade of the toll-house.
/// Everything else on the two houses is as it was.
#[test]
fn the_houses_keep_what_is_seen_of_them() {
    let plan = plan::load();
    let doors = door_edges();
    let mut gone = 0;
    for house in &plan.buildings {
        let (base, eaves) = building_verticals(house);
        let before = plan_facade_openings(house, doors.get(&house.id).copied(), base, eaves);
        let mut after = before.clone();
        wall_up(house, &mut after);
        let count = |rows: &[Vec<FacadeOpening>]| rows.iter().map(Vec::len).sum::<usize>();
        let less = count(&before) - count(&after);
        assert!(less == 0 || house.id == WAREHOUSE, "{}", house.id);
        gone += less;
        for (edge, (a, b)) in house
            .polygon
            .iter()
            .zip(house.polygon.iter().cycle().skip(1))
            .enumerate()
        {
            let length = Vec2::from(*a).distance(Vec2::from(*b));
            let runs = arcade(house, edge, length);
            let kept: f32 = runs.iter().map(|run| run[1] - run[0]).sum();
            if house.id == TOLL_HOUSE && a[0] == -193.0 && b[0] == -193.0 {
                assert_eq!(runs.len(), 2);
                assert!((length - kept - (TOWER_Z[1] - TOWER_Z[0])).abs() < 0.001);
            } else {
                assert_eq!(kept, length, "{} {edge}", house.id);
            }
        }
    }
    assert!((2..=8).contains(&gone), "{gone} windows");
}
