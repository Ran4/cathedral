//! The loft against the house round it, against `rooms.json`, and against who walks up there.

use super::*;
use crate::{
    city::{
        Building, CollisionWorld, FacadeOpening, building_verticals, built_collision_world, built_terraces,
        hungry_ox::RISE, plan, plan_facade_openings,
    },
    ground::Ground,
};
use cathedral_sim::rooms::{ROOMS_JSON, Rooms};
use std::collections::{HashMap, HashSet, VecDeque};

/// Half the width of a body, its height, and how high it steps (`controller.rs`).
const HALF: f32 = 0.35;
const TALL: f32 = 1.8;
const STEP_UP: f32 = 0.22;
/// Distance between the places where a body is tried.
const STEP: f32 = 0.1;

type Block = (Vec<Vec2>, f32, f32);

fn from_own(at: Vec2) -> Vec2 {
    CORNER + ALONG * at.x + INTO * at.y
}

fn house() -> Building {
    let plan = plan::load().buildings;
    plan.into_iter().find(|house| house.id == HOUSE).unwrap()
}

/// All that stops a body near the house in one of the cities, along its front and into it, and over
/// its floor.
fn blocks(climbs: bool) -> Vec<Block> {
    let (world, lift) = if climbs {
        let mut app = built_terraces();
        app.update();
        let mut world = app.world_mut().resource_mut::<CollisionWorld>();
        (
            std::mem::take(&mut *world),
            View::terraces().town_lift(HOUSE),
        )
    } else {
        (built_collision_world(), 0.0)
    };
    let mut blocks = world.solids();
    for (ring, low, high) in &mut blocks {
        for at in ring.iter_mut() {
            *at = own(*at);
        }
        (*low, *high) = (*low - lift, *high - lift);
    }
    blocks.retain(|(ring, ..)| {
        let low = ring.iter().copied().fold(Vec2::INFINITY, Vec2::min);
        let high = ring.iter().copied().fold(Vec2::NEG_INFINITY, Vec2::max);
        low.cmple(SIZE + 4.0).all() && high.cmpge(Vec2::splat(-4.0)).all()
    });
    blocks
}

/// Does a body of this width about a place meet a convex outline? It is square to the map and not
/// to the house, as in the game.
fn meets(ring: &[Vec2], at: Vec2, half: f32) -> bool {
    let map = [vec2(ALONG.x, INTO.x), vec2(ALONG.y, INTO.y)];
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let across = sides.map(|(a, b)| (*b - *a).perp().normalize_or_zero());
    map.into_iter().chain(across).all(|axis| {
        let shadow = ring.iter().map(|p| p.dot(axis));
        let low = shadow.clone().fold(f32::INFINITY, f32::min);
        let high = shadow.fold(f32::NEG_INFINITY, f32::max);
        let reach = half * (axis.dot(map[0]).abs() + axis.dot(map[1]).abs());
        at.dot(axis) + reach > low && at.dot(axis) - reach < high
    })
}

/// The passage before the stair.
const LOBBY: Rect = Rect {
    min: vec2(8.9, 2.0),
    max: vec2(13.0, 8.0),
};

/// Where a body gets that sets out in the passage, by the cell of its middle and how high its feet
/// are, in centimetres.
fn walk(blocks: &[Block]) -> HashMap<IVec2, HashSet<i32>> {
    let start = vec2(10.2, 3.85);
    let cell = |at: Vec2| (at / STEP).round().as_ivec2();
    let mut reached: HashMap<IVec2, HashSet<i32>> = HashMap::new();
    let mut next = VecDeque::from([(cell(start), 0)]);
    let mut near: HashMap<IVec2, Vec<&Block>> = HashMap::new();
    while let Some((here, feet)) = next.pop_front() {
        if !reached.entry(here).or_default().insert(feet) {
            continue;
        }
        for way in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            let there = here + way;
            let at = there.as_vec2() * STEP;
            // Only the house is asked about, with the stair, and not the street and the room below.
            if !Rect::new(-1.0, -1.0, 21.0, 29.0).contains(at) || (feet < 10 && !LOBBY.contains(at)) {
                continue;
            }
            let round = near.entry(there).or_insert_with(|| {
                let all = blocks.iter();
                all.filter(|(ring, ..)| meets(ring, at, HALF - 0.004))
                    .collect()
            });
            // What it stands on is the highest that it can step up on.
            let up = feet as f32 * 0.01;
            let ground = round
                .iter()
                .map(|(.., high)| *high)
                .filter(|high| *high <= up + STEP_UP + 0.001)
                .fold(0.0, f32::max);
            let free = round
                .iter()
                .all(|(_, low, high)| *high <= ground + 0.001 || *low >= ground + TALL);
            if free {
                next.push_back((there, (ground * 100.0).round() as i32));
            }
        }
    }
    reached
}

/// From the passage one goes up the stair step by step, along the corridor and into every room, and
/// never off the boards: not through a wall, not out of a window, and not down past the stair.
#[test]
fn one_walks_up_to_every_room_and_nowhere_else() {
    for climbs in [false, true] {
        let reached = walk(&blocks(climbs));
        let high = (FLOOR * 100.0).round() as i32;
        let there = |u: f32, v: f32| {
            let cell = (vec2(u, v) / STEP).round().as_ivec2();
            reached.get(&cell).is_some_and(|feet| feet.contains(&high))
        };
        for (name, u, v) in [
            ("at the head of the stair", 11.85, 9.9),
            ("at the turn", 11.85, 20.3),
            ("before the red door", 16.2, 20.3),
            ("in the blue room", 15.0, 11.5),
            ("at the blue window", 19.1, 10.5),
            ("in the green room", 15.0, 16.8),
            ("in the ochre room", 10.3, 13.0),
            ("in the chamber", 17.2, 24.0),
            ("before the chest", 16.05, 23.2),
            ("before the bed", 16.55, 25.7),
            ("before the grate", 16.9, 26.4),
            ("at the open window", 19.1, 22.7),
            ("under the shelf", 18.5, 27.1),
        ] {
            assert!(there(u, v), "climbs {climbs}: nobody gets {name}");
        }
        // Into the newer rooms, and up to every bed and every place to work there, as far as an arm reaches. The people have
        // less about them than the player (`BODY` in `ox_check.py`) and go in between the beds.
        let mut nobody = Vec::new();
        for (name, at) in rooms::places_upstairs() {
            let near = |by: [f32; 2]| there(at.x + by[0], at.y + by[1]);
            let near = (0..169).any(|k| near([k % 13 - 6, k / 13 - 6].map(|by| by as f32 * STEP)));
            nobody.extend((!near).then(|| format!("{at} in {name}")));
        }
        assert!(nobody.is_empty(), "climbs {climbs}: nobody gets to {nobody:?}");
        // In the city that climbs one comes by the store and the kitchen into the public room, whose floor is 60 centimetres up.
        let ground = if climbs { 100 } else { 30 };
        for (cell, feet) in &reached {
            let at = cell.as_vec2() * STEP;
            for feet in feet.iter().filter(|feet| **feet > ground) {
                let place = from_own(at).extend(*feet as f32 * 0.01 + 0.9).xzy();
                assert!(
                    zone(place).is_some() || rooms::room_at(place).is_some(),
                    "climbs {climbs}: outside the loft at {at}, {feet} cm up"
                );
                // One steps up on what is low, and the highest such thing in the newer rooms has fifteen centimetres.
                assert!(
                    *feet <= high + 15,
                    "climbs {climbs}: on top of something at {at}, {feet} cm up"
                );
            }
        }
        // Nobody is caught: from every place one comes back to the passage. A body goes the same way
        // up and down here, for no step is higher than it can climb.
        let rooms: HashSet<usize> = reached
            .iter()
            .filter(|(_, feet)| feet.contains(&high))
            .filter_map(|(cell, _)| {
                let at = from_own(cell.as_vec2() * STEP);
                zone(vec3(at.x, FLOOR + 0.9, at.y))
            })
            .collect();
        assert_eq!(rooms.len(), ZONES, "climbs {climbs}");
    }
}

/// The nodes, the doors and the chest of `rooms.json` are where the loft has them.
#[test]
fn the_loft_agrees_with_rooms_json() {
    let rooms = Rooms::parse(ROOMS_JSON).unwrap();
    let ours = |id: &str| id.starts_with("ox_");
    let solids = blocks(false);
    let mut nodes = 0;
    for &(a, b) in &rooms.edges {
        let (a, b) = (&rooms.nodes[a], &rooms.nodes[b]);
        if !ours(&a.id) || !ours(&b.id) {
            continue;
        }
        nodes += 1;
        let (from, to) = (a.at.as_vec3(), b.at.as_vec3());
        // Two who sit at one table are at one place.
        let samples = ((from.distance(to) / 0.1).ceil() as usize).max(1);
        for k in 0..=samples {
            let body = from.lerp(to, k as f32 / samples as f32);
            let feet = body.y - 0.91;
            let at = own(body.xz());
            let under = solids.iter().filter(|(ring, ..)| meets(ring, at, 0.02));
            let (mut ground, mut low) = (0.0_f32, f32::INFINITY);
            for (_, from, to) in under {
                if *to <= feet + 0.25 {
                    ground = ground.max(*to);
                } else {
                    low = low.min(*from);
                }
            }
            let edge = format!("{} - {}", a.id, b.id);
            assert!((feet - ground).abs() < 0.25, "{edge}: {feet} over {ground}");
            assert!(low > ground + TALL, "{edge}: the head meets {low} at {at}");
            assert!(
                feet < 0.1 || zone(body).is_some() || rooms::room_at(body).is_some() || at.x < 11.0,
                "{edge}: outside the loft at {at}"
            );
        }
    }
    assert!(nodes > 15, "{nodes} ways");
    let doors = rooms.thresholds.iter().filter(|d| ours(&d.id) && !d.gap);
    let doors: Vec<_> = doors.collect();
    assert_eq!(doors.len(), DOORS.len() + super::rooms::PLAN.leaves.len());
    for door in doors {
        let high = doorway(&door.id).or_else(|| super::rooms::hung(&door.id).map(|hung| hung.high));
        let high = high.unwrap_or_else(|| panic!("no leaf for {}", door.id));
        let [a, b] = door.jambs.map(|at| own(Vec2::from(at.map(|c| c as f32))));
        let (low, top) = (door.floor_y as f32, door.floor_y as f32 + high);
        // Clear of the walls, and a wall at both jambs.
        let meets = |at: Vec2, y: f32| {
            solids
                .iter()
                .any(|(ring, low, high)| *low < y && *high > y && meets(ring, at, 0.01))
        };
        for share in [0.03, 0.5, 0.97] {
            for y in [low + 0.1, low + 1.0, top - 0.05] {
                assert!(!meets(a.lerp(b, share), y), "{} is walled up", door.id);
            }
        }
        for share in [-0.06, 1.06] {
            assert!(
                meets(a.lerp(b, share), low + 1.0),
                "{} has no jamb",
                door.id
            );
        }
    }
    let chest = rooms
        .furniture
        .iter()
        .find(|piece| ours(&piece.id))
        .unwrap();
    let middle = (chest.min + chest.max) * 0.5;
    let own_things: Vec<_> = told("thing").filter(|n| n[0] as usize == CHAMBER).collect();
    let there = own_things.iter().any(|n| {
        let ring: Vec<Vec2> = n[3..]
            .chunks_exact(2)
            .map(|p| own(CORNER + vec2(p[0], p[1])))
            .collect();
        let at = ring.iter().sum::<Vec2>() / ring.len() as f32;
        at.distance(vec2(middle.x as f32, middle.z as f32)) < 0.05
    });
    assert!(there, "the chest is somewhere else");
}

/// The file has every room, with its daylight and its candle, and stays within its walls.
#[test]
fn the_file_is_whole_and_of_a_size_for_the_house() {
    let pack = pack::read(LOFT, MAGIC, "hungry_ox_loft.bin");
    let (mut corners, mut triangles) = (0, 0);
    let mut layers = HashSet::new();
    for Batch { name, mesh, .. } in &pack.batches {
        let zone = name[..1].parse::<usize>().unwrap();
        layers.insert((zone, name[1..2].to_string()));
        let count = mesh.positions.len();
        assert!(count > 0 && mesh.indices.iter().all(|&i| (i as usize) < count));
        corners += count;
        triangles += mesh.indices.len() / 3;
        for &[x, y, z] in &mesh.positions {
            let at = vec2(vec2(x, z).dot(ALONG), vec2(x, z).dot(INTO));
            // The wall of the stair goes a little way into the floor of the passage.
            let low = if zone == 0 { -0.06 } else { UP };
            assert!((low..HIGH + 0.35).contains(&y), "{name} at {at}, {y}");
            // The board over the stair door hangs in the passage.
            let inside = at.cmpgt(vec2(8.9, -0.01)).all() && at.cmplt(vec2(20.02, 28.0)).all();
            assert!(inside, "{name} at {at}");
        }
    }
    println!(
        "LOFT corners={corners} triangles={triangles} batches={}",
        pack.batches.len()
    );
    assert!(corners < 150_000 && triangles < 135_000);
    for zone in 1..ZONES {
        for layer in [" ", "+", "*"] {
            assert!(layers.contains(&(zone, layer.to_string())), "{zone}{layer}");
        }
    }
    assert!(told("lamp").count() >= 5 && told("candle").count() == ZONES - 1);
    for lamp in told("lamp").chain(told("candle")) {
        let at = CORNER + vec2(lamp[1], lamp[3]);
        let there = zone(vec3(at.x, lamp[2], at.y));
        // One lantern hangs over the stair door, in the passage.
        assert!(there == Some(lamp[0] as usize) || lamp[2] < UP, "{lamp:?}");
    }
}

/// What is drawn at any hour of the public room, the passage and the old part of the loft, on level ground, and whether each mesh
/// has two sides.
pub(in crate::city::hungry_ox) fn of_the_older_rooms(climbs: bool) -> Vec<(MeshData, bool)> {
    use crate::city::hungry_ox::{LEVEL, MAGIC as OX, TERRACES};
    let mut meshes = Vec::new();
    let bytes = if climbs { TERRACES } else { LEVEL };
    for Batch { name, mut mesh, .. } in pack::read(bytes, OX, "hungry_ox_*.bin").batches {
        if name.starts_with('+') || name == "flame" {
            continue;
        }
        open_the_stair(&mut mesh);
        rooms::reach_the_leaves(&mut mesh, &[rooms::IN_PASSAGE, rooms::IN_TAPROOM], climbs);
        meshes.push((mesh, name == "plain" || name == "glow"));
    }
    for Batch { name, mut mesh, .. } in pack::read(LOFT, MAGIC, "hungry_ox_loft.bin").batches {
        if name[1..].starts_with(' ') {
            rooms::reach_the_leaves(&mut mesh, &[rooms::IN_HALL], climbs);
            let thin = !name.ends_with("oak") && !name.ends_with("lime");
            meshes.push((mesh, thin));
        }
    }
    meshes
}

/// Nobody up there sees past the walls into the empty house or at the sky, but out of the windows
/// and down the stair to the passage.
#[test]
fn the_loft_has_no_holes() {
    use crate::city::hungry_ox::tests::Drawn;
    let mut meshes = of_the_older_rooms(false);
    meshes.extend(rooms::drawn(false));
    let drawn = Drawn::all(&meshes);
    let eyes = [
        vec3(10.2, 1.6, 3.85),
        vec3(10.2, 1.6, 9.0),
        vec3(11.85, 1.8, 3.9),
        vec3(11.85, 3.6, 7.0),
        vec3(11.85, 5.5, 9.6),
        vec3(11.85, 5.5, 12.6),
        vec3(11.85, 5.5, 18.0),
        vec3(11.9, 5.5, 20.3),
        vec3(16.2, 5.5, 20.4),
        vec3(13.5, 5.5, 11.5),
        vec3(18.5, 5.5, 10.2),
        vec3(18.5, 5.5, 13.3),
        vec3(13.5, 5.5, 16.8),
        vec3(18.5, 5.5, 18.8),
        vec3(10.1, 5.5, 11.2),
        vec3(10.2, 5.5, 14.8),
        vec3(16.2, 5.5, 22.0),
        vec3(18.9, 5.5, 22.5),
        vec3(18.3, 5.5, 26.8),
        vec3(16.6, 5.5, 25.6),
        // With the head on the pillow, and in the corner behind the door.
        vec3(15.55, 4.75, 26.5),
        vec3(15.3, 5.5, 21.6),
        // Before the ways into the west corridor, the closet and the brown room, and close by the posts of the last.
        vec3(11.4, 5.5, 16.6),
        vec3(11.5, 5.5, 19.3),
        vec3(12.0, 5.5, 19.8),
        vec3(13.4, 5.5, 20.7),
    ];
    let (low, high) = (vec3(0.0, -0.06, 0.0), vec3(SIZE.x, HIGH + 0.6, SIZE.y));
    let mut leaks = Vec::new();
    for eye in eyes {
        for k in 0..3_000 {
            let up = 1.0 - (2.0 * k as f32 + 1.0) / 3_000.0;
            let turn = (k as f32 + 0.5) * 2.399_963_2;
            let flat = (1.0 - up * up).sqrt();
            let way = vec3(flat * turn.cos(), up, flat * turn.sin());
            let side = Vec3::select(way.cmpgt(Vec3::ZERO), high, low);
            let most = ((side - eye) / way).min_element();
            if drawn.stops(eye, way, most) {
                continue;
            }
            let at = eye + way * most;
            let window = at.x > SIZE.x - 0.01
                && WINDOWS.iter().any(|(_, [from, to])| {
                    // The painted casing covers the edge from without (`glaze`).
                    (from - 0.01..to + 0.01).contains(&at.z)
                        && (SILL - 0.03..HEAD + 0.01).contains(&at.y)
                });
            // Under the ox, from the foot of the stair.
            let door = at.z < 0.01 && (9.34..10.66).contains(&at.x) && at.y < 2.3;
            if !window && !door && !rooms::is_at_a_window(at) {
                leaks.push((eye, at));
            }
        }
    }
    let some = &leaks[..leaks.len().min(14)];
    assert!(
        leaks.is_empty(),
        "{} holes, from and to {some:?}",
        leaks.len()
    );
}

/// Whoever lies in the bed of the chamber sees the inside of it, and not the floor through the board with the oxen or the beams
/// through the one with the vine. Oak is only drawn from before.
#[test]
fn nobody_sees_through_the_bed_that_they_lie_in() {
    use crate::city::hungry_ox::tests::Drawn;
    let drawn = Drawn::all(&of_the_older_rooms(false));
    let eye = pillow().eye;
    let plan = own(eye.xz());
    let eye = vec3(plan.x, eye.y, plan.y);
    // The far side of the two boards, as `box_bed` in `loft.py` has them.
    let far = [(16.055, [0.06, 0.50]), (16.092, [1.80, 1.98])];
    for (u, [low, high]) in far {
        for (i, j) in (0..=12).flat_map(|i| (0..=40).map(move |j| (i, j))) {
            let y = FLOOR + low + (high - low) * i as f32 / 12.0;
            let to = vec3(u, y, 24.80 + 1.90 * j as f32 / 40.0);
            let way = to - eye;
            assert!(drawn.stops(eye, way.normalize(), way.length()), "through the bed at {to}");
        }
    }
}

/// The door is cut out of the wall of the passage, and nothing else of the room is gone.
#[test]
fn the_stair_door_is_open_in_the_wall_of_the_passage() {
    use crate::city::hungry_ox::{LEVEL, MAGIC as OX, TERRACES};
    let size = |mesh: &MeshData| {
        let at = |k: u32| Vec3::from(mesh.positions[k as usize]);
        let faces = mesh.indices.chunks_exact(3);
        faces
            .map(|f| (at(f[1]) - at(f[0])).cross(at(f[2]) - at(f[0])).length() * 0.5)
            .sum::<f32>()
    };
    for bytes in [LEVEL, TERRACES] {
        let mut gone = 0.0;
        for Batch { name, mut mesh, .. } in pack::read(bytes, OX, "hungry_ox_*.bin").batches {
            if name.starts_with('+') || name.starts_with("out ") {
                continue;
            }
            let before = size(&mesh);
            open_the_stair(&mut mesh);
            gone += before - size(&mesh);
            for face in mesh.indices.chunks_exact(3) {
                let middle = face
                    .iter()
                    .map(|k| Vec3::from(mesh.positions[*k as usize]))
                    .sum::<Vec3>()
                    / 3.0;
                let at = vec2(middle.xz().dot(ALONG), middle.xz().dot(INTO));
                let inside = STAIR_DOOR.inflate(-0.02).contains(at)
                    && (FIRST_STEP + 0.02..STAIR_DOOR_HEAD - 0.02).contains(&middle.y);
                assert!(!inside, "{name} stands in the door at {at}, {}", middle.y);
            }
        }
        let door = 1.10 * (STAIR_DOOR_HEAD - FIRST_STEP);
        println!("LOFT stair door: {gone:.2} m² of {door:.2}");
        assert!(gone > door * 0.95, "only {gone} m² are gone");
    }
}

/// The windows of the plain house that the loft has its own for are gone, and no others. They were
/// where those are now, so that the wall looks as it did.
#[test]
fn the_windows_are_those_that_the_wall_had() {
    let house = house();
    let (base, eaves) = building_verticals(&house);
    let door = crate::city::door_edges().get(HOUSE).copied();
    let old: Vec<Vec<FacadeOpening>> = plan_facade_openings(&house, door, base, eaves);
    let mut new = old.clone();
    wall_up(&mut new);
    assert_eq!(old[1].len() - new[1].len(), WINDOWS.len());
    let gone = old[1].iter().filter(|a| {
        !new[1]
            .iter()
            .any(|b| b.along == a.along && b.center_y == a.center_y)
    });
    for (old, (_, [from, to])) in gone.zip({
        let mut all = WINDOWS;
        all.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
        all
    }) {
        let off =
            (old.along - (from + to) * 0.5).abs() + (old.center_y - (SILL + HEAD) * 0.5).abs();
        assert!(
            off < 0.3,
            "{} at {}, {}",
            old.width,
            old.along,
            old.center_y
        );
    }
}

/// From the street one sees the room behind a window, from the passage the stair, and up there all.
#[test]
fn the_loft_is_drawn_for_whoever_can_see_it() {
    let none = [false; ZONES];
    assert_eq!(seen(vec2(-40.0, 10.0), 1.6, false), none);
    assert_eq!(seen(vec2(10.0, 24.0), 1.6, false), none, "in the room below");
    assert!(seen(vec2(10.0, 8.0), 1.6, true)[0]);
    // In the west corridor one has the doors in the other before one, and behind the lilac door nothing.
    assert_eq!(seen(vec2(8.0, 16.6), 5.5, true), [true; ZONES]);
    assert_eq!(seen(vec2(7.0, 13.0), 5.5, false), none);
    // Close to the front one has the three windows, at a slant. Jonet Pell has none.
    assert_eq!(seen(vec2(24.0, 22.5), 1.6, false), [true, true, true, false, true]);
    // One's own is the one that is seen from afar.
    assert_eq!(
        seen(vec2(44.0, 22.5), 1.6, false),
        [true, false, false, false, true]
    );
    assert_eq!(seen(vec2(17.0, 24.0), 5.5, false), [true; ZONES]);
    assert_eq!(seen(vec2(90.0, 22.5), 1.6, false), none);
}

/// Each leaf fills the cube that it is stretched from, and the board hangs on the side of the
/// corridor, where one can read it.
#[test]
fn the_doors_are_painted_planks() {
    for (_, zone, high) in DOORS {
        let mesh = planks(PAINT[zone], vec3(1.0, high, LEAF_M));
        for at in &mesh.positions {
            let at = Vec3::from(*at).abs();
            assert!(at.x <= 0.5 && at.y <= 0.5 && at.z < 0.75, "{at}");
        }
        assert!(mesh.positions.len() < 1_200);
    }
    let board = to_let(vec3(1.0, 2.1, LEAF_M));
    assert!(board.positions.iter().all(|at| at[2] > 0.5));
    for words in ["28 OWED\nPLEASE\nBERTRAN", "LOCK CHANGED\nASK BERTRAN"] {
        let chalk = chalked(words, vec3(1.0, 2.1, LEAF_M));
        assert!(chalk.positions.len() > 200);
        for at in &chalk.positions {
            // On the planks, and clear of the ledges.
            assert!(
                at[0].abs() < 0.45 && (0.046..0.354).contains(&at[1]),
                "{at:?}"
            );
            assert!((0.34..0.40).contains(&at[2]), "{at:?}");
        }
    }
    let rooms = Rooms::parse(ROOMS_JSON).unwrap();
    let door = rooms
        .thresholds
        .iter()
        .find(|d| d.id == "ox_chamber_door")
        .unwrap();
    let [hinge, latch] = door.jambs.map(|at| own(Vec2::from(at.map(|c| c as f32))));
    // The leaf looks along `inward` with its back (`door_leaves`), and the corridor is before it.
    let along = (latch - hinge).normalize();
    let inward = vec2(along.y, -along.x);
    let corridor = hinge - inward;
    assert!(corridor.y < hinge.y, "the board hangs in the chamber");
}

/// The licence hangs on the free wall between the red door and the lantern, before nothing that is
/// drawn there, and is read from the corridor.
#[test]
fn the_licence_hangs_beside_the_red_door() {
    let of = |at: &[f32; 3]| {
        let plan = vec2(at[0], at[2]);
        vec3(plan.dot(ALONG), at[1], plan.dot(INTO))
    };
    let (low, high) = (
        LICENCE - LICENCE_HALF.extend(0.03),
        LICENCE + LICENCE_HALF.extend(0.0),
    );
    let paper = licence();
    for (at, out) in paper.positions.iter().zip(&paper.normals) {
        let (at, out) = (of(at), of(out));
        let there = at.cmpge(low - 1e-3).all() && at.cmple(high + 1e-3).all();
        assert!(there, "{at}");
        assert!(
            out.z < 0.5 || at.z > LICENCE.z - 0.02,
            "{at} looks at the wall"
        );
    }
    assert!(paper.positions.len() > 800, "nothing is written there");
    // What one sees first at each place is the paper, and none of the letters is the wrong way round.
    let mut drawn = 0;
    for Batch { name, mesh, .. } in pack::read(LOFT, MAGIC, "hungry_ox_loft.bin").batches {
        if !name.starts_with("0 ") {
            continue;
        }
        for at in mesh.positions.iter().map(of) {
            let before =
                at.xy().cmpgt(low.xy() - 0.02).all() && at.xy().cmplt(high.xy() + 0.02).all();
            let before = before && (LICENCE.z - 0.25..LICENCE.z - 0.004).contains(&at.z);
            assert!(!before, "{name} hangs there, at {at}");
            drawn += usize::from((at - LICENCE).length() < 1.0);
        }
    }
    assert!(drawn > 50, "{drawn}: that is not the wall");
}

#[test]
fn the_licence_hangs_for_as_long_as_there_is_one() {
    use crate::smart_actors::lodging::PlayerLodging;
    let mut app = App::new();
    app.init_resource::<PlayerLodging>()
        .add_systems(Update, hang_the_licence);
    let paper = app.world_mut().spawn((Licence, Visibility::Hidden)).id();
    for (is_licensed, seen) in [
        (false, Visibility::Hidden),
        (true, Visibility::Inherited),
        (false, Visibility::Hidden),
    ] {
        app.world_mut().resource_mut::<PlayerLodging>().is_licensed = is_licensed;
        app.update();
        assert_eq!(app.world().get::<Visibility>(paper), Some(&seen));
    }
}

/// Who is up there counts from the floor of the house in both cities, and who is in one of the rooms below
/// from that of the room.
#[test]
fn a_place_in_the_loft_is_the_same_in_the_sim_and_in_the_drawn_city() {
    let view = View::terraces();
    let ground = Ground::on(view.feet());
    let lift = view.town_lift(HOUSE);
    let rooms = Rooms::parse(ROOMS_JSON).unwrap();
    let mut all = 0;
    // One of them stands in the lane behind the house, on the ground of the street.
    let within = |at: cathedral_sim::Vec3| own(at.as_vec3().xz()).y < SIZE.y;
    for node in rooms.nodes.iter().filter(|node| node.id.starts_with("ox_") && within(node.at)) {
        let drawn = ground.raise(node.at);
        // The kitchen and the dancing floor are as high as the public room.
        let at = node.at.as_vec3();
        let higher = if at.y < UP { rooms::higher_where_it_climbs(own(at.xz())) } else { 0.0 };
        assert!(
            (drawn.y - node.at.y - f64::from(lift + higher)).abs() < 0.005,
            "{} is at {} in the drawn city",
            node.id,
            drawn.y
        );
        let back = ground.lower(drawn);
        assert!((back.y - node.at.y).abs() < 1e-4, "{}: {}", node.id, back.y);
        all += 1;
    }
    assert!(all > 15);
    // Under the chamber is the room with its people, on a floor of its own.
    let plan = from_own(vec2(17.2, 24.4));
    let below = ground.raise(cathedral_sim::Vec3::new(plan.x.into(), 0.91, plan.y.into()));
    assert!((below.y - 0.91 - f64::from(lift + RISE)).abs() < 0.005);
    assert!((ground.lower(below).y - 0.91).abs() < 1e-4);
}

/// The door at the head of the stair, on the right, is in the plan, and whoever stands before it in the corridor reads that it is
/// nailed up, and nobody else does: not whoever is on the stair, in the room behind the next door, or under the floor.
#[test]
fn whoever_stands_before_the_nailed_door_reads_so() {
    let told = |u: f32, v: f32, y: f32| {
        let plan = from_own(vec2(u, v));
        is_before_the_nailed_door(Vec3::new(plan.x, y, plan.y))
    };
    let up = FLOOR + 0.91;
    assert!(told(11.7, 9.85, up) && told(12.2, 10.2, up));
    for (u, v, y) in [(11.7, 8.9, up), (11.7, 11.2, up), (10.9, 9.85, up), (13.0, 9.85, up), (11.7, 9.85, 0.91)] {
        assert!(!told(u, v, y), "{u} {v} {y}");
    }
}
