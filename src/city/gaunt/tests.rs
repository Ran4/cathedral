//! The room under the Gaunt house against what is drawn there, against who walks past, and
//! against what the case next door has to be able to count on.

use super::solids::{ARCH, BEAMS, GATE_Z, all, wall_x};
use super::*;
use crate::{
    city::{
        CollisionWorld, MeshData, add_footprint_colliders, building_verticals,
        built_collision_world, built_terraces, gator, plan, plan_facade_openings, point_in_polygon,
    },
    ground::{City, Ground},
};
use cathedral_sim::{
    NavData, WALK_Y,
    rooms::{ROOMS_JSON, Rooms},
};
use std::collections::HashSet;

/// Half the width of a body, and its height.
const HALF: f32 = 0.35;
const TALL: f32 = 1.8;
/// Distance between the places where a body is tried.
const STEP: f32 = 0.1;
/// The room and what lies round it.
const FROM: Vec2 = vec2(-172.0, -24.0);
const TO: Vec2 = vec2(-152.0, 31.0);

/// An outline in the plan, the bottom and the top.
type Block = (Vec<Vec2>, f32, f32);

/// Does a square of this half size about a place meet a convex outline?
fn meets(ring: &[Vec2], at: Vec2, half: f32) -> bool {
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let across = sides.map(|(a, b)| (*b - *a).perp().normalize_or_zero());
    [Vec2::X, Vec2::Y].into_iter().chain(across).all(|axis| {
        let shadow = ring.iter().map(|p| p.dot(axis));
        let low = shadow.clone().fold(f32::INFINITY, f32::min);
        let high = shadow.fold(f32::NEG_INFINITY, f32::max);
        let (middle, reach) = (at.dot(axis), half * (axis.x.abs() + axis.y.abs()));
        middle + reach > low && middle - reach < high
    })
}

/// Round the room in one of the cities, as the game builds it.
struct Place {
    blocks: Vec<Block>,
    land: Ground,
}

impl Place {
    fn of(city: City) -> Self {
        let (land, world) = match city {
            City::Level => (Ground::default(), built_collision_world()),
            City::Terraces => {
                let mut app = built_terraces();
                app.update();
                let mut world = app.world_mut().resource_mut::<CollisionWorld>();
                let land = Ground::on(terrain_trial::View::terraces().feet());
                (land, std::mem::take(&mut *world))
            }
        };
        let mut blocks = world.solids();
        blocks.retain(|(ring, ..)| {
            let low = ring.iter().copied().fold(Vec2::INFINITY, Vec2::min);
            let high = ring.iter().copied().fold(Vec2::NEG_INFINITY, Vec2::max);
            low.cmple(TO + 1.0).all() && high.cmpge(FROM - 1.0).all()
        });
        Self { blocks, land }
    }

    /// Where a body can get to from the middle of the lane with its feet this high over
    /// the street, and where it could be in the room besides.
    fn walk(&self, over: f32) -> [HashSet<IVec2>; 2] {
        let size = ((TO - FROM) / STEP).as_ivec2();
        let free: HashSet<IVec2> = (0..size.x)
            .flat_map(|i| (0..size.y).map(move |j| ivec2(i, j)))
            .filter(|&cell| {
                let at = place(cell);
                let foot = self.land.y(at) + over;
                !self.blocks.iter().any(|(ring, low, high)| {
                    *low < foot + TALL - over.min(0.1)
                        && *high > foot
                        && meets(ring, at, HALF - 0.004)
                })
            })
            .collect();
        let start = ((vec2(-158.4, 8.0) - FROM) / STEP).as_ivec2();
        assert!(free.contains(&start), "nobody can stand in the lane");
        let mut reached = HashSet::from([start]);
        let mut next = vec![start];
        while let Some(cell) = next.pop() {
            for way in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let cell = cell + way;
                if free.contains(&cell) && reached.insert(cell) {
                    next.push(cell);
                }
            }
        }
        let in_the_room = |at: Vec2| {
            let [middle, half, _] = ARCH;
            at.x < wall_x(at.y)
                && (at.x > middle - half && at.y > GATE_Z[1] && at.y < -5.9
                    || at.x > WALL_X && at.y > -5.9 && at.y < 27.3
                    || at.x > -166.8 && at.y > 26.1 && at.y < 27.3)
        };
        let missed = free.difference(&reached).copied();
        let missed = missed.filter(|&cell| in_the_room(place(cell))).collect();
        [reached, missed]
    }
}

fn place(cell: IVec2) -> Vec2 {
    FROM + (cell.as_vec2() + 0.5) * STEP
}

/// The yard is the only way out of the room: past the gate there is none, nor through a wall
/// or a slit, on foot or in a jump. And wherever there is room for a body, it can walk away.
#[test]
fn nobody_is_caught_in_the_room_or_gets_out_by_the_gate() {
    for city in [City::Level, City::Terraces] {
        let mut here = Place::of(city);
        // The feet are a hand over the ground, which is not quite level.
        for over in [0.1, 0.6, 1.15] {
            let [reached, missed] = here.walk(over);
            for at in reached.iter().map(|&cell| place(cell)) {
                assert!(
                    at.y > GATE_Z[1],
                    "{city:?}: past the gate at {at}, {over} m up"
                );
                assert!(
                    at.x < wall_x(at.y),
                    "{city:?}: in the house at {at}, {over} m up"
                );
                let yard = at.y > 24.0;
                assert!(
                    at.x > -161.4 || yard,
                    "{city:?}: through a wall at {at}, {over} m up"
                );
            }
            if over == 0.1 {
                let caught: Vec<Vec2> = missed.iter().map(|&cell| place(cell)).take(8).collect();
                assert!(caught.is_empty(), "{city:?}: no way out from {caught:?}");
                let there = |x: f32, z: f32| {
                    reached
                        .iter()
                        .any(|&cell| place(cell).distance(vec2(x, z)) < 0.2)
                };
                // By the gate, behind the cart, by the grate, in the arcade and in the yard.
                for (x, z) in [
                    (-160.0, -14.7),
                    (-157.6, -12.0),
                    (-157.2, 10.1),
                    (-160.0, 26.7),
                    (-169.0, 27.0),
                ] {
                    assert!(there(x, z), "{city:?}: nobody gets to {x}, {z}");
                }
            }
        }
        // Without the gate one walks straight out, so the walk above does tell.
        let gates = here.blocks.len();
        here.blocks.retain(|(ring, ..)| {
            let z = ring.iter().map(|p| p.y);
            z.clone().fold(f32::INFINITY, f32::min) != GATE_Z[0]
        });
        assert_eq!(here.blocks.len(), gates - 1);
        let [reached, _] = here.walk(0.1);
        assert!(reached.iter().any(|&cell| place(cell).y < -17.0));
    }
}

/// Under the house there is no street. The floor laid there is level with it to a few
/// centimetres: farther up and the sim would take the player for somebody upstairs.
#[test]
fn the_room_has_a_floor_in_the_city_that_climbs() {
    let here = Place::of(City::Terraces);
    let house = plan::load()
        .buildings
        .into_iter()
        .find(|b| b.id == HOUSE)
        .unwrap();
    let [reached, _] = here.walk(0.1);
    let mut inside = 0;
    for at in reached.into_iter().map(place) {
        if !point_in_polygon(at, &house.polygon) {
            continue;
        }
        inside += 1;
        let street = here.land.y(at);
        let floor = here
            .blocks
            .iter()
            .filter(|(ring, ..)| meets(ring, at, 0.001));
        let floor = floor
            .map(|(.., top)| top - street)
            .filter(|over| *over < 0.5);
        let floor = floor.fold(f32::NEG_INFINITY, f32::max);
        assert!(
            (-0.08..0.075).contains(&floor),
            "the floor at {at} is {floor} m over the street"
        );
    }
    assert!(inside > 2000, "only {inside} places in the room");
}

/// A body never stands in what is drawn. The walls are a little uneven, so it may reach a
/// hand into their stones.
#[test]
fn whatever_is_drawn_stands_in_its_solid() {
    let [reached, _] = Place::of(City::Level).walk(0.1);
    let hand = 0.13;
    let near = ((HALF - hand) / STEP).floor() as i32;
    for batch in unpack() {
        for corner in &batch.corners {
            let p = corner.place;
            // The salt along the wall lies on the floor.
            if !(0.20..TALL - 0.05).contains(&p.y) {
                continue;
            }
            let cell = ((p.xz() - FROM) / STEP).floor().as_ivec2();
            let met = (-near..=near)
                .flat_map(|i| (-near..=near).map(move |j| cell + ivec2(i, j)))
                .find(|cell| reached.contains(cell));
            assert!(
                met.is_none(),
                "{} at {p} is where a body can be, at {}",
                batch.name,
                place(met.unwrap())
            );
        }
    }
}

/// Nobody who walks past in the lane has to step round anything, in either city.
#[test]
fn the_way_through_the_lane_is_as_free_as_it_was() {
    let solids = all(0.0, None);
    let level = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    );
    for nav in [level, NavData::terraced()] {
        let nav = nav.expect("the streets");
        let grid = nav.grid();
        let cell = |v: f32, from: f64| ((f64::from(v) - from) / grid.cell_m) as usize;
        let mut walked = 0;
        for row in cell(FROM.y, grid.z0)..cell(TO.y, grid.z0) {
            for col in cell(FROM.x, grid.x0)..cell(TO.x, grid.x0) {
                let (x, z) = grid.centre(row, col);
                if !nav.is_walkable(x, z) {
                    continue;
                }
                walked += 1;
                let at = vec2(x as f32, z as f32);
                for solid in solids.iter().filter(|solid| solid.y[0] < TALL + 0.3) {
                    let ring: Vec<Vec2> = solid.ring.iter().map(|&p| p.into()).collect();
                    assert!(
                        !meets(&ring, at, 0.3),
                        "something stands in the way at {at}"
                    );
                }
            }
        }
        assert!(
            walked > 1000,
            "only {walked} places in the lane and round it"
        );
    }
}

/// The houses round the Tallage, the Gaunt house with its room or as it was baked.
fn houses(carved: bool) -> CollisionWorld {
    let mut world = CollisionWorld::default();
    for house in &plan::load().buildings {
        let (base, eaves) = building_verticals(house);
        if !(carved && add_solids(&mut world, house, [base, eaves], None)) {
            add_footprint_colliders(&mut world, &house.polygon, base, eaves);
        }
    }
    world
}

/// Whoever is in the room sees no more of the street in the east than through the old wall,
/// and is seen no more from there. The people and the places of the case see each other
/// exactly as before, and the middle of the lane is as hidden from them as it was. One thing
/// is new: past the wider arch from the yard they see the bend at the end of the lane.
/// Hearing asks for the distance and for the rooms, and this is none.
#[test]
fn the_case_next_door_sees_and_hears_what_it_did() {
    let (now, before) = (houses(true), houses(false));
    let open = |world: &CollisionWorld, a: Vec3, b: Vec3| {
        world
            .nearest_ray_hit(a, (b - a).normalize(), a.distance(b))
            .is_none()
    };

    let rooms = Rooms::parse(ROOMS_JSON).expect("rooms.json parses");
    let mut places: Vec<Vec3> = rooms.nodes.iter().map(|node| node.at.as_vec3()).collect();
    places.retain(|at| at.x < 0.0);
    // Where the case posts its people (`alibi_in_stone.json`).
    for (x, z) in [
        (-171.0, 27.0),
        (-174.0, 29.8),
        (-193.6, 75.9),
        (-194.54, 78.54),
    ] {
        places.push(vec3(x, WALK_Y as f32, z));
    }
    // The nodes "The old Gaunt house" and "Gaunt Passage", in the lane.
    for z in [8.125, 15.125] {
        places.push(vec3(-158.375, WALK_Y as f32, z));
    }
    assert!(places.len() > 15, "only {} places", places.len());
    for &a in &places {
        for &b in places.iter().filter(|b| b.distance(a) > 0.1) {
            for up in [0.0, 0.65] {
                let (a, b) = (a + Vec3::Y * up, b + Vec3::Y * 0.3);
                assert_eq!(open(&now, a, b), open(&before, a, b), "from {a} to {b}");
            }
        }
    }

    let writer = vec3(-171.0, WALK_Y as f32, 27.0);
    let bend = vec3(-158.625, WALK_Y as f32 + 0.3, 24.875);
    assert!(open(&now, writer, bend) && !open(&before, writer, bend));

    let (mut looks, mut across) = (0, 0);
    for z in -14..=24 {
        for x in [-160.8, -159.9, -159.0, -158.4, -157.4, -156.6] {
            for y in [1.0, 1.56] {
                let eye = vec3(x, y, z as f32);
                if now.contains_point(eye) {
                    continue;
                }
                assert_eq!(rooms.space_of(eye.as_dvec3()), None, "{eye} is in a room");
                for street in [-16.4, -19.0, -23.0] {
                    for x in (-175..=-145).step_by(2) {
                        let there = vec3(x as f32, 1.2, street);
                        looks += 1;
                        assert!(!open(&now, eye, there), "{there} is seen from {eye}");
                    }
                }
                across += usize::from(open(&now, eye, vec3(-158.4, 1.2, 15.1)));
            }
        }
    }
    assert!(
        looks > 5000 && across > 50,
        "{looks} looks, {across} along the lane"
    );
}

#[test]
fn only_what_looked_into_the_room_is_walled_up() {
    let doors = crate::city::door_edges();
    let mut gone = Vec::new();
    for house in &plan::load().buildings {
        let (base, eaves) = building_verticals(house);
        let door = doors.get(&house.id).copied();
        let old = plan_facade_openings(house, door, base, eaves);
        let mut new = old.clone();
        wall_up(house, &mut new);
        for (edge, (old, new)) in old.iter().zip(&new).enumerate() {
            assert!(new.len() == old.len() || [HOUSE, NEIGHBOUR].contains(&house.id.as_str()));
            for window in old {
                if !new.iter().any(|kept| kept.hash == window.hash) {
                    assert!(matches!(window.kind, OpeningKind::Window { .. }));
                    assert!(window.max_y() < HEAD);
                    gone.push((house.id.clone(), edge));
                }
            }
        }
        let cut = cut(house, &new);
        assert_eq!(cut.is_some(), house.id == HOUSE);
        let Some(cut) = cut else { continue };
        for (edge, [from, to]) in CUTS {
            let ring = &house.polygon;
            let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]].map(Vec2::from_array);
            assert!(from >= 0.0 && from < to && to < a.distance(b) + 0.01);
            assert_eq!(cut[edge].len(), new[edge].len() + 1);
        }
    }
    let count = |id: &str| gone.iter().filter(|(house, _)| house == id).count();
    assert_eq!([count(HOUSE), count(NEIGHBOUR)], [6, 5], "{gone:?}");
}

/// The first builds had a grey ledge along the whole left side of the room, half a metre up: the
/// course under Ferrant's plaster, which stands out a centimetre more than the stone before it.
#[test]
fn no_course_of_the_house_next_door_comes_through_the_wall() {
    let plan = plan::load();
    let house = plan.buildings.iter().find(|house| house.id == NEIGHBOUR);
    let house = house.expect("Doctor Ferrant's house");
    let ledges = |stops: &[Vec<FacadeOpening>]| {
        let mut stone = MeshData::default();
        gator::add_course(&mut stone, &house.polygon, 0.65, stops);
        assert!(!stone.positions.is_empty());
        let seen = stone.positions.chunks(4).filter(|quad| {
            let from = quad.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
            let to = quad.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
            // The stone is 0.025 m before the plaster where it is thinnest.
            let proud = quad.iter().any(|p| p[0] - ferrant_x(p[2]) > 0.025);
            proud && to > -5.6 && from < 20.45
        });
        seen.count()
    };
    let mut stops = vec![Vec::new(); house.polygon.len()];
    assert!(ledges(&stops) > 0);
    stop(house, &mut stops);
    assert_eq!(ledges(&stops), 0);
}

#[test]
fn the_pack_is_whole_and_of_a_size_for_the_street() {
    let batches = unpack();
    let names: Vec<_> = batches.iter().map(|batch| batch.name).collect();
    let want = [
        "salt", "stone", "field", "floor", "timber", "slate", "cloth", "plain", "iron", "glass",
    ];
    assert_eq!(names, want);
    let mut triangles = 0;
    for batch in &batches {
        let name = batch.name;
        triangles += batch.triangles.len() / 3;
        let (mut right, mut wrong) = (0.0, 0.0);
        for three in batch.triangles.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| batch.corners[three[k] as usize]);
            let turn = (b.place - a.place).cross(c.place - a.place);
            let faces = turn.dot(a.normal + b.normal + c.normal) >= 0.0;
            *(if faces { &mut right } else { &mut wrong }) += turn.length();
        }
        assert!(
            wrong < 0.01 * right,
            "{name}: {wrong} of {right} is inside out"
        );
        for corner in &batch.corners {
            let Corner {
                place,
                normal,
                tangent,
                light,
                day,
                ..
            } = *corner;
            assert!((normal.length() - 1.0).abs() < 1e-3, "{name} at {place}");
            assert!(
                (tangent.truncate().length() - 1.0).abs() < 1e-3,
                "{name} at {place}"
            );
            assert!((0.0..=1.0).contains(&light.x), "{name} at {place}");
            assert!((0.0..=1e5).contains(&light.y) && (0.0..=1e5).contains(&day));
            let (low, high) = (vec3(-167.1, -0.8, -16.3), vec3(-155.1, 4.6, 27.7));
            assert!(
                place.cmpge(low).all() && place.cmple(high).all(),
                "{name} at {place}"
            );
        }
    }
    eprintln!("GAUNT_TRIANGLES {triangles}");
    assert!(triangles < 115_000, "{triangles} triangles");
}

/// Over the boards of the ceiling lies a dark sheet, and over that the rooms that are painted
/// behind the windows of the next floor. Were it over them, they would shine between the boards.
#[test]
fn nothing_of_the_rooms_above_is_seen_between_the_boards() {
    let plan = plan::load().buildings;
    let house = plan.iter().find(|house| house.id == HOUSE).unwrap();
    let (base, eaves) = building_verticals(house);
    // As `add_window_room` has it: so far below its window.
    let rooms = plan_facade_openings(house, None, base, eaves)
        .iter()
        .flatten()
        .map(|window| window.min_y() - 0.75)
        .filter(|floor| *floor > BEAMS)
        .fold(f32::INFINITY, f32::min);
    let batches = unpack();
    let ceiling = |name: &str| -> Vec<f32> {
        let batch = batches.iter().find(|batch| batch.name == name).unwrap();
        // The boards lie flat. The joists are crooked, and one goes up through the boards.
        let corners = batch
            .corners
            .iter()
            .filter(|corner| corner.normal == Vec3::NEG_Y);
        let heights = corners.map(|corner| corner.place.y);
        heights.filter(|y| (3.73..HEAD).contains(y)).collect()
    };
    let (boards, sheet) = (ceiling("timber"), ceiling("stone"));
    assert!(boards.len() > 100 && sheet.len() == 16);
    let highest = boards.into_iter().fold(0.0, f32::max);
    for y in sheet {
        assert!(
            highest < y && y < rooms,
            "boards {highest}, sheet {y}, rooms {rooms}"
        );
    }
}

/// The lamps of the game are those whose light was baked.
#[test]
fn the_lanterns_burn_where_the_scripts_have_them() {
    let text = include_str!("../../../scripts/gaunt/lamps.py").replace('_', "");
    let numbers = |line: &str| -> Vec<f32> {
        line.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter_map(|word| word.parse().ok())
            .collect()
    };
    let after = |name: &str| {
        let start = text.find(name).unwrap_or_else(|| panic!("no {name}"));
        text[start..]
            .lines()
            .skip(1)
            .take_while(|line| line.starts_with("    (("))
    };
    let lamps: Vec<Vec<f32>> = after("LAMPS = [").map(numbers).collect();
    let here = LANTERNS.map(|(at, lumens, reach)| vec![at.x, at.y, at.z, lumens, reach]);
    assert_eq!(lamps, here);
    // Where the light of a lantern is, there is a flame within a hand or two.
    let glass = unpack()
        .into_iter()
        .find(|batch| batch.name == "glass")
        .unwrap();
    for (at, ..) in LANTERNS {
        let flame = glass.corners.iter().map(|corner| corner.place.distance(at));
        assert!(
            flame.fold(f32::INFINITY, f32::min) < 0.4,
            "no lantern burns at {at}"
        );
    }
}

/// The rain ends on the slates that are drawn, and falls where there are none.
#[test]
fn the_lane_is_dry_under_its_roof_and_nowhere_else() {
    let slates = unpack()
        .into_iter()
        .find(|batch| batch.name == "slate")
        .unwrap();
    let mut met = 0;
    for corner in &slates.corners {
        let p = corner.place;
        let inward = vec2(p.x.clamp(-161.9, WALL_X - 0.01), p.z.clamp(-5.85, 20.6));
        if p.x > -162.0
            && p.z < 21.0
            && let Some(y) = roof(inward.x + 0.01, inward.y)
        {
            met += 1;
            assert!((y - p.y).abs() < 0.05, "the slates at {p} are not at {y}");
        }
    }
    assert!(met >= 8, "only {met} corners of the roof");
    for z in 0..=52 {
        let z = -5.6 + z as f32 * 0.5;
        assert!(
            roof(-158.4, z).is_some_and(|y| y > BEAMS && y < 4.4),
            "rain at {z}"
        );
    }
    for (x, z) in [
        (-158.4, 21.5),
        (-158.4, 25.0),
        (-164.0, 25.5),
        (-157.7, 5.0),
        (-162.5, -5.6),
    ] {
        assert_eq!(roof(x, z), None, "a roof at {x}, {z}");
    }
}

#[test]
fn the_day_in_the_arch_goes_with_the_clock() {
    let at = |brightness| {
        day(Some(&WorldClockState {
            present: true,
            brightness,
            ..default()
        }))
    };
    assert_eq!(day(None), 1.0);
    assert_eq!([at(0.05), at(1.0)], [0.0, 1.0]);
    assert!(at(0.3) > 0.2 && at(0.3) < 0.3);
}
