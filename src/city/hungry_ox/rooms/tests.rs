//! The newer rooms against their plan, against `rooms.json`, and against who can see them.

use super::*;
use cathedral_sim::rooms::{ROOMS_JSON, Rooms};

fn room(name: &str) -> usize {
    PLAN.rooms.iter().position(|room| room.name == name).unwrap()
}

/// What an eye over a place of the house sees, with these doors open.
fn sees(eye: [f32; 3], open: &[&'static str]) -> [bool; ALL] {
    let open = open.iter().copied().collect();
    Sight::of(eye.into(), &open).seen
}

fn names(seen: [bool; ALL]) -> Vec<&'static str> {
    let old = ["the passage", "the public room", "the hall"];
    let all = PLAN.rooms.iter().map(|room| room.name).chain(old);
    all.zip(seen).filter_map(|(name, seen)| seen.then_some(name)).collect()
}

/// What a room has in its file is in that room: the files stand in the order of the plan.
#[test]
fn every_room_has_its_own_file_and_keeps_within_its_walls() {
    let (mut triangles, mut meshes) = (0, 0);
    for climbs in [false, true] {
        for (at, room) in PLAN.rooms.iter().enumerate() {
            let made = made(at, climbs);
            for n in made.told("thing") {
                assert!(n[0] < n[1] && n[1] < room.high + 0.3, "{}: {n:?}", room.name);
                for p in n[2..].chunks_exact(2) {
                    let plan = own(CORNER + vec2(p[0], p[1]));
                    assert!(room.holds(plan, 0.06), "{} has something at {plan}", room.name);
                }
            }
            for n in made.told("lamp").chain(made.told("candle")).chain(made.told("fire")) {
                let plan = own(CORNER + vec2(n[0], n[2]));
                assert!(room.holds(plan, 0.3), "{} has a light at {plan}", room.name);
            }
            if climbs && at != STORE {
                continue;
            }
            for Batch { name, mesh, .. } in pack::read(made.bin, MAGIC, room.name).batches {
                let count = mesh.positions.len();
                assert!(count > 0 && mesh.indices.iter().all(|&i| (i as usize) < count));
                for &[x, y, z] in &mesh.positions {
                    let plan = vec2(vec2(x, z).dot(ALONG), vec2(x, z).dot(INTO));
                    assert!(room.holds(plan, 0.55), "{}: {name} at {plan}", room.name);
                    // The steam over the mash goes on behind the ceiling.
                    let most = room.high + if name == " flame" { 0.8 } else { 0.6 };
                    assert!((-0.4..most).contains(&y), "{}: {name}, {y} up", room.name);
                }
                if !climbs {
                    triangles += mesh.indices.len() / 3;
                    meshes += 1;
                }
            }
        }
    }
    println!("OX ROOMS triangles={triangles} meshes={meshes}");
    assert!(triangles < 3_000_000 && meshes < 196);
}

/// Every door has its leaf with its light, in the cube that `dev_house` stretches, and the candles of a room on its own doors alone.
#[test]
fn every_door_has_a_leaf() {
    let mut told = vec![String::new(); PLAN.leaves.len()];
    for Batch { name, mesh, .. } in pack::read(LEAVES, MAGIC, "ox_doors.bin").batches {
        let (door, dusk) = coat(&name);
        told[door].push_str(&name[..1]);
        let id = PLAN.leaves[door].id;
        let way = PLAN.ways.iter().find(|way| way.id == id).unwrap();
        assert!(dusk.is_none_or(|room| way.rooms.contains(&room)), "{name}: {id}");
        assert_eq!(dusk.is_some(), name.starts_with('*'));
        // The iron stands out from the boards, the bolt goes into the frame, the foot in under the floor, and the laths into the hole.
        let most = vec3(0.54, 0.51, 1.04);
        for at in &mesh.positions {
            assert!(Vec3::from_array(*at).abs().cmple(most).all(), "{id}: {at:?}");
        }
    }
    for (leaf, told) in PLAN.leaves.iter().zip(told) {
        // The leaf comes first, and then what light there is.
        assert!(told.starts_with(' ') && told.matches(' ').count() == 1, "{}: {told:?}", leaf.id);
        assert!(told.len() > 1, "{} is black by day and at dusk", leaf.id);
    }
}

/// The room behind a shut door is not drawn, so nobody may see past the edge of the leaf from either side, however close they stand
/// to the wall.
#[test]
fn no_slit_is_left_beside_a_shut_door() {
    use crate::city::hungry_ox::{loft::tests::of_the_older_rooms, tests::Drawn};
    for climbs in [false, true] {
        let older = Drawn::all(&of_the_older_rooms(climbs));
        let rooms: Vec<Drawn> = (0..ROOMS).map(|room| Drawn::all(&drawn_in(room, climbs).collect::<Vec<_>>())).collect();
        let (mut looks, mut slits) = (0, Vec::new());
        for Batch { name, mut mesh, .. } in pack::read(LEAVES, MAGIC, "ox_doors.bin").batches {
            if !name.starts_with(' ') {
                continue;
            }
            let id = PLAN.leaves[coat(&name).0].id;
            let way = PLAN.ways.iter().find(|way| way.id == id).unwrap();
            let (axis, along, hole) = (way.axis, 1 - way.axis, way.hole);
            let here = way.rooms.iter().filter(|room| **room < ROOMS);
            let floor = here.map(|room| PLAN.rooms[*room].lift(climbs)).fold(0.0, f32::max);
            // As `dev_house` hangs it.
            let hung = hung(id).unwrap();
            let [hinge, end] = hung.shut.map(|at| at - CORNER);
            let (x, wide) = ((end - hinge).normalize(), hinge.distance(end));
            let middle = (hinge + end) * 0.5;
            for at in &mut mesh.positions {
                let plan = middle + x * (at[0] * (wide + 0.02)) + vec2(-x.y, x.x) * (at[2] * 0.06);
                *at = [plan.x, floor + hung.high * 0.5 + at[1] * (hung.high + 0.02), plan.y];
            }
            let leaf = Drawn::all(&[(mesh, false)]);
            for (side, &near) in way.rooms.iter().enumerate() {
                let drawn = rooms.get(near).unwrap_or(&older);
                // On which side of the wall it is: one of the two is always new.
                let beyond = |out: f32| {
                    let mut at = hole.center();
                    at[axis] += out * 0.5;
                    at
                };
                let is_high = |room: usize| PLAN.rooms[room].holds(beyond(1.0), 0.0);
                let out = if near < ROOMS { is_high(near) } else { !is_high(way.rooms[1 - side]) };
                let (out, wall, far) = if out { (1.0, hole.max[axis], hole.min[axis]) } else { (-1.0, hole.min[axis], hole.max[axis]) };
                let place = |along_: f32, y: f32, off: f32| {
                    let mut plan = Vec2::ZERO;
                    plan[axis] = off;
                    plan[along] = along_;
                    vec3(plan.x, floor + y, plan.y)
                };
                let (from, to) = (hole.min[along], hole.max[along]);
                for (off, aside, up) in [0.3, 0.8].into_iter().flat_map(|off| {
                    let aside = [-0.3, 0.1, 0.5, 0.9, 1.3];
                    aside.into_iter().flat_map(move |aside| [0.3, 1.5].map(|up| (off, aside, up)))
                }) {
                    let eye = place(from + (to - from) * aside, up, wall + out * off);
                    for k in 0..120 {
                        let t = (k / 4) as f32 / 29.0;
                        for by in [-0.008, 0.0, 0.008] {
                            let (a, y) = match k % 4 {
                                0 => (from - by, hung.high * t),
                                1 => (to + by, hung.high * t),
                                2 => (from + (to - from) * t, -by),
                                _ => (from + (to - from) * t, hung.high + by),
                            };
                            let to = place(a, y, far) - eye;
                            let (way, most) = (to.normalize(), to.length() + 0.25);
                            looks += 1;
                            if !leaf.stops(eye, way, most) && !drawn.stops(eye, way, most) {
                                slits.push((id, eye, place(a, y, far)));
                            }
                        }
                    }
                }
            }
        }
        println!("OX DOORS climbs={climbs} looks={looks} slits={}", slits.len());
        let by: std::collections::BTreeMap<_, _> = slits.iter().map(|slit| (slit.0, slit)).collect();
        assert!(slits.is_empty(), "climbs {climbs}: {} looks go past the edge of a leaf: {by:?}", slits.len());
    }
}

/// The doors and the holes are where people go through them.
#[test]
fn the_ways_are_those_of_rooms_json() {
    let rooms = Rooms::parse(ROOMS_JSON).unwrap();
    for way in PLAN.ways.iter().filter(|way| way.rooms[0] < ROOMS || way.rooms[1] < ROOMS) {
        // Nobody climbs through the hatch.
        let there = rooms.thresholds.iter().find(|there| there.id == way.id);
        let Some(there) = there else {
            assert!(["ox_hatch_door", "ox_landing_door"].contains(&way.id), "{}", way.id);
            continue;
        };
        assert_eq!(there.gap, !way.shuts, "{}", way.id);
        let along = 1 - way.axis;
        let jambs = there.jambs.map(|at| own(Vec2::from(at.map(|c| c as f32)))[along]);
        let (low, high) = (jambs[0].min(jambs[1]), jambs[0].max(jambs[1]));
        let off = (low - way.hole.min[along]).abs() + (high - way.hole.max[along]).abs();
        assert!(off < 0.05, "{}: {low} to {high}", way.id);
        let floor = way.rooms.iter().filter(|room| **room < ROOMS).map(|room| PLAN.rooms[*room].lift(false));
        let floor = floor.fold(0.0, f32::max);
        assert!((there.floor_y as f32 - floor).abs() < 0.01, "{}: {}", way.id, there.floor_y);
    }
}

#[test]
fn one_sees_as_far_as_the_doors_let_one() {
    let (kitchen, dance, games) = (room("kitchen"), room("dance"), room("games"));
    // At the casks one has the kitchen behind its hatch, and not the store behind that.
    let seen = sees([13.0, 1.6, 20.5], &[]);
    assert!(seen[IN_TAPROOM] && seen[kitchen] && !seen[room("store")], "{:?}", names(seen));
    // By the larder door, when it stands open.
    let open = ["ox_larder_door", "ox_kitchen_door"];
    let seen = sees([15.6, 1.6, 19.7], &open);
    assert!(seen[room("store")], "{:?}", names(seen));
    // From the middle one has the dancing floor, and from the corner by it nothing of the games.
    let seen = sees([13.0, 1.6, 25.5], &[]);
    assert!(seen[dance] && !seen[games], "{:?}", names(seen));
    // In Ede Rook's room with the door shut one has that alone, and the passage when it is open.
    assert_eq!(names(sees([4.0, 1.6, 13.0], &[])), ["games"]);
    let seen = names(sees([6.0, 1.6, 10.7], &["ox_games_door"]));
    assert!(seen.contains(&"the passage") && !seen.contains(&"dormitory"), "{seen:?}");
    // In the doorway one has both.
    let seen = sees([8.96, 1.6, 10.65], &["ox_games_door"]);
    assert!(seen[games] && seen[IN_PASSAGE], "{:?}", names(seen));

    // On the loft: the whole corridor from the hall, and a room behind its door.
    let landing = room("landing");
    assert!(sees([11.85, 5.5, 16.6], &[])[landing]);
    assert!(!sees([11.85, 5.5, 11.0], &[])[room("orange")]);
    assert_eq!(names(sees([2.5, 5.5, 13.0], &[])), ["orange"]);
    let seen = names(sees([2.6, 5.5, 15.0], &["ox_orange_door"]));
    assert_eq!(seen, ["landing", "orange"]);
    let seen = names(sees([2.0, 5.5, 20.0], &["ox_white_door"]));
    assert!(!seen.contains(&"kitchen") && !seen.contains(&"the public room"), "{seen:?}");

    // On the stair, with its door to the passage open and shut.
    let low = [11.85, 2.0, 4.6];
    assert!(sees(low, &["ox_stair_door"])[IN_PASSAGE] && !sees(low, &[])[IN_PASSAGE]);

    // In the street one has the rooms behind their windows, as long as the glass is clear.
    let seen = sees([5.8, 1.7, -4.0], &[]);
    assert!(seen[room("brewhouse")] && !seen[room("orange")], "{:?}", names(seen));
    assert!(sees([-5.0, 1.7, 11.0], &[])[games]);
    assert_eq!(names(sees([-50.0, 1.7, 11.0], &[])), [""; 0]);
    assert_eq!(names(sees([10.0, 40.0, 14.0], &[])), [""; 0]);
}

/// The public room, by the doors and the windows that it always had.
#[test]
fn the_public_room_is_drawn_for_those_who_can_see_it() {
    let seen = |x: f32, y: f32| {
        let seen = sees([x, 1.6, y], &[]);
        seen[IN_TAPROOM] || seen[IN_PASSAGE]
    };
    for (x, y) in [
        // Within, under the ox, and in the Cut before the door and far down it.
        (14.0, 22.0),
        (10.0, -2.5),
        (25.0, 22.0),
        (40.0, 10.0),
        (60.0, 60.0),
        // In the lane, and past its corner.
        (12.0, 30.0),
        (19.0, 30.5),
        // Along the wall, where only the sides of a window show.
        (21.5, 33.0),
    ] {
        assert!(seen(x, y), "{x} {y}");
    }
    for (x, y) in [
        // On the blind side, and flat along the front.
        (-6.0, 14.0),
        (-30.0, 20.0),
        (-30.0, 27.9),
        (-60.0, -0.3),
        // Behind the house over the way, and behind the warehouse.
        (12.0, -20.0),
        (12.0, 40.0),
        // On the other side of the city.
        (300.0, 150.0),
        (60.0, -500.0),
    ] {
        assert!(!seen(x, y), "{x} {y}");
    }
}

#[test]
fn a_room_goes_and_comes_with_the_eye() {
    use super::super::{Taproom, Within, leave_out_the_room};
    let mut app = App::new();
    app.init_resource::<InSight>()
        .insert_resource(Evenings { burning: [0.0; ROOMS], lit: Default::default() })
        .add_systems(Update, (look_about, (show_the_rooms, leave_out_the_room)).chain());
    let world = app.world_mut();
    world.spawn((Taproom(0.0), Transform::default()));
    let old = world.spawn((Within, Visibility::default())).id();
    let part = |room, evening| (Beyond { room, evening }, Visibility::default());
    let kitchen = world.spawn(part(room("kitchen"), false)).id();
    let candle = world.spawn(part(room("kitchen"), true)).id();
    let orange = world.spawn(part(room("orange"), false)).id();
    let camera = world.spawn((PlayerCamera, GlobalTransform::default())).id();
    let burning = room("kitchen");
    for (at, up, wanted) in [
        ([14.0, 22.0], 1.6, [true, true, false, false]),
        ([-30.0, 20.0], 6.0, [false; 4]),
        ([300.0, 150.0], 6.0, [false; 4]),
        // From the chamber nothing of them.
        ([17.0, 24.0], 5.5, [false; 4]),
        ([2.5, 13.0], 5.5, [false, false, false, true]),
    ] {
        let at = CORNER + ALONG * at[0] + INTO * at[1];
        let at = GlobalTransform::from_xyz(at.x, up, at.y);
        app.world_mut().entity_mut(camera).insert(at);
        app.update();
        let drawn = [old, kitchen, candle, orange]
            .map(|part| *app.world().get::<Visibility>(part).unwrap() != Visibility::Hidden);
        assert_eq!(drawn, wanted, "{at:?}");
    }
    // The flame is there when somebody has lit it.
    let at = CORNER + ALONG * 14.0 + INTO * 22.0;
    app.world_mut().entity_mut(camera).insert(GlobalTransform::from_xyz(at.x, 1.6, at.y));
    app.world_mut().resource_mut::<Evenings>().burning[burning] = 1.0;
    app.update();
    assert_ne!(*app.world().get::<Visibility>(candle).unwrap(), Visibility::Hidden);
}

/// From a little after Lamplight until two in the night, over midnight.
#[test]
fn the_lamps_of_the_house_burn_until_the_last_have_gone() {
    for (hour, burning) in [(12.0, 0.0), (16.0, 0.0), (21.0, 1.0), (23.9, 1.0), (1.0, 1.0), (2.5, 0.0), (7.0, 0.0)] {
        assert_eq!(of_the_house(hour / 24.0), burning, "{hour}");
    }
}

/// Whoever lies upstairs hears the company through the boards, and whoever dances has it beside them.
#[test]
fn the_company_is_heard_in_every_room() {
    let from = |name: &str| {
        let plan = PLAN.rooms[room(name)].middle();
        let at = heard_from(room(name), plan, 1.35);
        (own(at.xz()).distance(plan), at.y)
    };
    for (name, far, low) in [("dance", 10.5, false), ("kitchen", 9.0, false), ("games", 12.0, true), ("brewhouse", 14.0, true), ("dormitory", 14.0, true)] {
        let (away, high) = from(name);
        assert!(away < far, "{name}: {away} m off");
        assert_eq!(high < 1.0, low, "{name}: {high} up");
    }
}

/// Nobody's coins lie drawn where one shoves, while the cut lines, the tallow and the coins at the head are there still.
#[test]
fn the_long_board_is_free_to_shove_on() {
    use cathedral_sim::evening::shove::board::{END_X, HALF_M, START_X, TOP_M, on_the_board};
    let games = room("games");
    for climbs in [true, false] {
        // The middles of all the faces that lie on the wood, along the board, and how high over it they are.
        let on_it = |batches: Vec<Batch>| -> Vec<(String, [f64; 2])> {
            let mut faces = Vec::new();
            for Batch { name, mesh, .. } in batches {
                for face in mesh.indices.chunks_exact(3) {
                    let sum: glam::DVec3 = face.iter().map(|k| Vec3::from(mesh.positions[*k as usize]).as_dvec3()).sum();
                    let (at, corner) = (sum / 3.0, CORNER.as_dvec2());
                    let [along, across] = on_the_board(cathedral_sim::Vec3::new(at.x + corner.x, 0.0, at.z + corner.y));
                    let high = at.y - TOP_M;
                    if (END_X..1.9).contains(&along) && across.abs() < HALF_M && (0.0009..0.012).contains(&high) {
                        faces.push((name[1..].to_owned(), [along, high]));
                    }
                }
            }
            faces
        };
        let before = on_it(pack::read(made(games, climbs).bin, MAGIC, "games").batches);
        let now = on_it(batches(games, climbs));
        let coins = |faces: &[(String, [f64; 2])], from: f64, to: f64| {
            faces.iter().filter(|(name, [along, _])| name == "games" && (from..to).contains(along)).count()
        };
        assert!(coins(&before, END_X, 0.9) > 200, "{}", coins(&before, END_X, 0.9));
        assert_eq!(coins(&now, END_X, 0.9), 0);
        assert_eq!(coins(&now, START_X, 1.9), coins(&before, START_X, 1.9));
        let others = |faces: &[(String, [f64; 2])]| faces.iter().filter(|(name, _)| name != "games").count();
        assert_eq!(others(&now), others(&before), "only the coins are gone");
    }
}
