//! The room of the Hungry Ox against the house round it, against who walks in and past, and against
//! what it may cost.

use super::*;
use crate::{
    city::{
        building_verticals, built_collision_world, built_terraces, plan, plan_facade_openings,
        point_in_polygon,
    },
    ground::Ground,
};
use std::collections::HashSet;

/// Half the width of a body, and its height.
const HALF: f32 = 0.35;
const TALL: f32 = 1.8;
/// Distance between the places where a body is tried.
const STEP: f32 = 0.1;
/// The house and what lies round it.
const FROM: Vec2 = vec2(-252.0, -357.0);
const TO: Vec2 = vec2(-223.0, -319.0);
/// What all of it may have within, where nothing else is drawn. The Ilvane has 65 000 triangles.
const TRIANGLES: usize = 72_000;
const CORNERS: usize = 100_000;

fn packs() -> [(bool, pack::Pack); 2] {
    [(false, LEVEL), (true, TERRACES)]
        .map(|(climbs, bytes)| (climbs, pack::read(bytes, MAGIC, "hungry_ox_*.bin")))
}

fn the_house() -> Building {
    let plan = plan::load().buildings;
    plan.into_iter().find(|house| house.id == HOUSE).unwrap()
}

/// Its openings as the game has them, before anything is taken away.
fn openings(house: &Building) -> Vec<Vec<FacadeOpening>> {
    let (base, eaves) = building_verticals(house);
    let door = crate::city::door_edges().get(HOUSE).copied();
    plan_facade_openings(house, door, base, eaves)
}

#[test]
fn the_axes_are_those_of_the_plan() {
    let ring = the_house().polygon;
    let corners = [Vec2::ZERO, vec2(20.0, 0.0), SIZE, vec2(0.0, 28.0)];
    for (at, want) in ring.iter().zip(corners) {
        let at = own(Vec2::from(*at));
        assert!(at.distance(want) < 0.02, "{at} is not {want}");
    }
}

#[test]
fn the_files_are_whole_and_of_a_size_for_the_street() {
    let within = ["oak", "stone", "plaster", "plain", "glow", "flame"];
    let day = ["+oak", "+stone", "+plaster", "+plain"];
    let out = ["out oak", "out iron", "out ston"];
    for (climbs, pack) in packs() {
        let names: Vec<_> = pack.batches.iter().map(|batch| batch.name).collect();
        assert_eq!(names, [&within[..], &day[..], &out[..]].concat());
        let (mut corners, mut triangles, mut again) = (0, 0, 0);
        for Batch { name, mesh, .. } in &pack.batches {
            let count = mesh.positions.len();
            assert!(count > 0, "{name}");
            assert!(mesh.indices.chunks_exact(3).remainder().is_empty());
            assert!([mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()] == [count; 3]);
            assert!(mesh.indices.iter().all(|&i| (i as usize) < count), "{name}");
            for &[x, y, z] in &mesh.positions {
                let at = own(CORNER + vec2(x, z));
                let near = at.cmpge(vec2(-0.1, -0.1)).all() && at.cmple(vec2(24.6, 32.1)).all();
                assert!(near && (-0.1..4.0).contains(&y), "{name} at {at}, {y}");
            }
            if within.contains(name) {
                corners += count;
                triangles += mesh.indices.len() / 3;
            } else if day.contains(name) {
                again += mesh.indices.len() / 3;
            }
        }
        println!("HUNGRY OX climbs={climbs} corners={corners} triangles={triangles} day={again}");
        assert!((30_000..TRIANGLES).contains(&triangles), "{triangles}");
        assert!(corners < CORNERS, "{corners} corners");
        assert!(again * 2 < triangles, "{again} triangles for the day");
    }
}

/// The room is dark with lights in it, as in the picture: most of it is close to black, and what
/// burns is not. By day the floor at the door to the Cut is the brightest of the stone.
#[test]
fn the_corners_have_the_light_of_the_room() {
    let bright = |c: [f32; 4]| Vec3::from_slice(&lit(c)).dot(vec3(0.2126, 0.7152, 0.0722));
    for (climbs, pack) in packs() {
        let batch = |name: &str| pack.batches.iter().find(|b| b.name == name).unwrap();
        for name in ["oak", "stone", "plaster"] {
            let mut light: Vec<f32> = batch(name).mesh.colors.iter().map(|&c| bright(c)).collect();
            light.sort_by(f32::total_cmp);
            let at = |share: f32| light[(light.len() as f32 * share) as usize];
            assert!(
                at(0.5) < 0.6 && at(0.95) > 0.02,
                "{name}: {} {}",
                at(0.5),
                at(0.95)
            );
        }
        let glow = batch("glow").mesh.colors.iter().map(|&c| bright(c));
        assert!(glow.fold(0.0, f32::max) > 0.8);
        let up = if climbs { RISE } else { 0.0 };
        let floor = batch("+stone");
        let light = |near: &dyn Fn(Vec2) -> bool| {
            let mesh = &floor.mesh;
            let corners = mesh.positions.iter().zip(&mesh.colors);
            let there = corners
                .filter(|([x, y, z], _)| (y - up).abs() < 0.05 && near(own(CORNER + vec2(*x, *z))));
            there.map(|(_, &c)| bright(c)).fold(0.0, f32::max)
        };
        let door = light(&|at| at.distance(vec2(19.0, 22.2)) < 0.8);
        let deep = light(&|at| ROOM.contains(at) && at.x < 13.0 && at.y < 24.0);
        assert!(
            door > 0.1 && door > 4.0 * deep,
            "{door} at the door, {deep} within"
        );
    }
}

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

/// The house and the street round it in one of the cities, as the game builds them.
struct Place {
    blocks: Vec<Block>,
    land: Ground,
    /// The floor of the house, and that of the room.
    floor: f32,
    room: f32,
}

impl Place {
    fn of(climbs: bool) -> Self {
        let (land, world, floor) = if climbs {
            let mut app = built_terraces();
            app.update();
            let mut world = app.world_mut().resource_mut::<CollisionWorld>();
            let view = View::terraces();
            let floor = view.town_lift(HOUSE);
            (Ground::on(view.feet()), std::mem::take(&mut *world), floor)
        } else {
            (Ground::default(), built_collision_world(), 0.0)
        };
        let mut blocks = world.solids();
        blocks.retain(|(ring, ..)| {
            let low = ring.iter().copied().fold(Vec2::INFINITY, Vec2::min);
            let high = ring.iter().copied().fold(Vec2::NEG_INFINITY, Vec2::max);
            low.cmple(TO + 1.0).all() && high.cmpge(FROM - 1.0).all()
        });
        let room = floor + if climbs { RISE } else { 0.0 };
        Self {
            blocks,
            land,
            floor,
            room,
        }
    }

    /// What one stands on at a place: the floors, the four steps of the passage, or the street.
    fn floor(&self, at: Vec2) -> f32 {
        let inside = own(at);
        if inside.cmplt(Vec2::ZERO).any() || inside.cmpgt(SIZE).any() {
            return self.land.y(at);
        }
        let steps = ((self.room - self.floor) / 0.15).round();
        // The last step is a hand and a half before the wall of the room.
        let gone = (inside.y - (PASSAGE.max.y - 0.25 - 0.30 * steps)) / 0.30;
        let gone = (gone.floor() + 1.0).clamp(0.0, steps);
        self.floor + 0.15 * gone
    }

    /// Where a body can be with its feet this high over what is highest under it, and where of
    /// that it can get to from the middle of the room.
    fn walk(&self, over: f32) -> [HashSet<IVec2>; 2] {
        let size = ((TO - FROM) / STEP).as_ivec2();
        let free: HashSet<IVec2> = (0..size.x)
            .flat_map(|i| (0..size.y).map(move |j| ivec2(i, j)))
            .filter(|&cell| {
                let at = place(cell);
                let under = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [0.0; 2]];
                let under = under.map(|by| self.floor(at + Vec2::from(by) * HALF));
                let foot = under.into_iter().fold(f32::NEG_INFINITY, f32::max) + over;
                !self.blocks.iter().any(|(ring, low, high)| {
                    *low < foot + TALL - over.min(0.1)
                        && *high > foot
                        && meets(ring, at, HALF - 0.004)
                })
            })
            .collect();
        let start = ((from_own(MIDDLE) - FROM) / STEP).as_ivec2();
        assert!(free.contains(&start), "nobody can stand in the room");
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
        [free, reached]
    }
}

/// A free place in the middle of the room.
const MIDDLE: Vec2 = vec2(11.4, 21.2);

fn from_own(at: Vec2) -> Vec2 {
    CORNER + ALONG * at.x + INTO * at.y
}

fn place(cell: IVec2) -> Vec2 {
    FROM + (cell.as_vec2() + 0.5) * STEP
}

/// One comes in under the ox, from the Cut and through two of the bays, and goes out by them
/// again. There is no other way out, on foot or in a jump, and nowhere to be caught.
#[test]
fn the_room_has_four_ways_in_and_nobody_is_caught_there() {
    for climbs in [false, true] {
        let here = Place::of(climbs);
        for over in [0.05, 0.6, 1.1] {
            let [free, reached] = here.walk(over);
            for at in reached.iter().map(|&cell| own(place(cell))) {
                let house = at.cmpgt(Vec2::ZERO).all() && at.cmplt(SIZE).all();
                let door = HOLES.iter().any(|hole| {
                    let [from, to] = hole.along;
                    let (along, deep) = match hole.edge {
                        0 => (at.x, at.y),
                        1 => (at.y, SIZE.x - at.x),
                        _ => (SIZE.x - at.x, SIZE.y - at.y),
                    };
                    hole.y[0] == 0.0 && deep < WALL + 0.1 && along > from && along < to
                });
                let between = at.x > 9.35 && at.x < 10.65 && at.y > 17.7 && at.y < 18.35;
                assert!(
                    !house || door || between || ROOM.contains(at) || PASSAGE.contains(at),
                    "climbs {climbs}: in the wall at {at}, {over} m up"
                );
            }
            if over > 0.1 {
                continue;
            }
            let there = |x: f32, y: f32| {
                let at = from_own(vec2(x, y));
                reached.iter().any(|&cell| place(cell).distance(at) < 0.2)
            };
            for (name, x, y) in [
                ("under the ox", 10.0, -0.8),
                ("in the passage", 10.0, 8.0),
                ("at the casks", 15.2, 19.75),
                ("at the door to the Cut", 18.6, 22.25),
                ("in the yard before it", 20.9, 22.25),
                ("in the first bay", 12.3, 27.0),
                ("in the lane", 12.3, 28.9),
                ("in the third bay", 18.55, 27.0),
            ] {
                assert!(there(x, y), "climbs {climbs}: nobody gets {name}");
            }
            let caught: Vec<Vec2> = free
                .difference(&reached)
                .map(|&cell| own(place(cell)))
                .filter(|at| ROOM.contains(*at) || PASSAGE.contains(*at))
                .collect();
            assert!(
                caught.is_empty(),
                "climbs {climbs}: no way out of {caught:?}"
            );
        }
    }
}

/// Nobody walks through a table or a leaf of a door. What hangs on the walls may touch a
/// shoulder.
#[test]
fn whatever_is_drawn_stands_in_its_solid() {
    let here = Place::of(false);
    let [_, reached] = here.walk(0.05);
    let near = ((HALF - 0.16) / STEP).floor() as i32;
    let [(_, pack), _] = packs();
    let solid = pack
        .batches
        .iter()
        .filter(|b| ["oak", "stone", "plain"].contains(&b.name));
    for Batch { name, mesh, .. } in solid {
        for &[x, y, z] in &mesh.positions {
            if !(0.22..TALL - 0.12).contains(&y) {
                continue;
            }
            let at = CORNER + vec2(x, z);
            // The pegs, the cloaks on them and the brackets of the candles stand out from the walls.
            let part = [ROOM, PASSAGE]
                .into_iter()
                .find(|part| part.contains(own(at)));
            if y > 0.6 && part.is_some_and(|part| !part.inflate(-0.30).contains(own(at))) {
                continue;
            }
            let cell = ((at - FROM) / STEP).floor().as_ivec2();
            let met = (-near..=near)
                .flat_map(|i| (-near..=near).map(move |j| cell + ivec2(i, j)))
                .find(|cell| reached.contains(cell));
            assert!(
                met.is_none(),
                "{name} at {}, {y} is where a body can be",
                own(at)
            );
        }
    }
}

/// All that stops a body is within the old walls, so the net that people walk on is still true.
#[test]
fn nothing_stands_outside_the_old_walls() {
    for climbs in [false, true] {
        let all: Vec<_> = solids(climbs).collect();
        assert!((50..90).contains(&all.len()), "{} solids", all.len());
        for (ring, low, high) in all {
            assert!(low < high);
            for at in ring {
                let at = own(at.into());
                let off = (at - SIZE).max(-at).max_element();
                assert!(off < 0.002, "{at} is outside, from {low} to {high}");
            }
        }
    }
}

/// People walk past along the walls, and stand in the lane under the roof. What is drawn there
/// is over their heads or flat on the ground.
#[test]
fn nobody_outside_has_anything_in_the_way() {
    for (climbs, pack) in packs() {
        let (land, floor) = if climbs {
            let view = View::terraces();
            let floor = view.town_lift(HOUSE);
            (Ground::on(view.feet()), floor)
        } else {
            (Ground::default(), 0.0)
        };
        let mut roof = 0;
        for Batch { name, mesh, .. } in &pack.batches {
            for &[x, y, z] in &mesh.positions {
                let at = CORNER + vec2(x, z);
                let own = own(at);
                if own.cmpge(vec2(-0.03, -0.03)).all() && own.cmple(SIZE + 0.03).all() {
                    continue;
                }
                let over = floor + y - land.y(at);
                let hangs = over > 2.2 && (*name == "out iron" || *name == "glow");
                assert!(
                    over > 2.5 || hangs || (-0.06..0.06).contains(&over),
                    "{name} at {own} is {over} m over the ground"
                );
                roof += usize::from(*name == "out oak");
            }
        }
        assert!(roof > 100, "only {roof} corners of the roof over the lane");
        // The rain ends on it, and not on those under it.
        let lane = from_own(vec2(14.0, 29.5));
        assert_eq!(
            super::roof(lane.x, lane.y),
            Some((LANE_ROOF, CoverMaterial::Timber))
        );
        let yard = from_own(vec2(21.0, 22.0));
        assert_eq!(super::roof(yard.x, yard.y), None);
    }
}

/// The door under the ox and the windows in the way are gone, and only those. No room that is
/// painted behind another window comes into the real ones.
#[test]
fn only_what_was_in_the_way_is_walled_up() {
    let house = the_house();
    let old = openings(&house);
    let mut new = old.clone();
    wall_up(&house, &mut new);
    let gone: Vec<usize> = old
        .iter()
        .zip(&new)
        .map(|(a, b)| a.len() - b.len())
        .collect();
    assert_eq!(gone, [1, 1, 1, 0]);
    for (edge, window) in new
        .iter()
        .enumerate()
        .flat_map(|(e, o)| o.iter().map(move |o| (e, o)))
    {
        let half = window.width * 0.5 + 0.45;
        let (from, to) = (window.along - half, window.along + half);
        // As `add_window_room` has it: a metre and a half deep, and so far below its window.
        let (a, b) = match edge {
            0 => (vec2(from, 0.0), vec2(to, 1.5)),
            1 => (vec2(18.5, from), vec2(20.0, to)),
            2 => (vec2(20.0 - to, 26.5), vec2(20.0 - from, 28.0)),
            _ => (vec2(0.0, 28.0 - to), vec2(1.5, 28.0 - from)),
        };
        let painted = Rect { min: a, max: b };
        let real = [ROOM, PASSAGE]
            .iter()
            .any(|part| !part.intersect(painted).is_empty());
        let floor = window.min_y() - 0.75;
        assert!(
            !real || floor > CEILING + RISE,
            "the room behind {edge}, {}",
            window.along
        );
    }
    for climbs in [false, true] {
        let cut = cut(&house, &new, climbs).unwrap();
        let holes: usize = cut.iter().zip(&new).map(|(a, b)| a.len() - b.len()).sum();
        assert_eq!(holes, HOLES.len());
        for hole in cut.iter().flatten().filter(|hole| hole.hash == 0) {
            // Its wall is stone up to there, with the first floor on it.
            assert!(hole.max_y() < 3.0 && hole.min_y() > -0.01);
        }
    }
    let another = plan::load().buildings.into_iter().find(|b| b.id != HOUSE);
    assert!(super::cut(&another.unwrap(), &new, true).is_none());
}

/// How far off a ray meets a mesh. A face that looks away counts only if it has two sides.
fn meets(mesh: &MeshData, from: Vec3, way: Vec3, two_sided: bool) -> Option<f32> {
    let at = |k: u32| Vec3::from(mesh.positions[k as usize]);
    let faces = mesh.indices.chunks_exact(3).filter_map(|face| {
        let [a, b, c] = [at(face[0]), at(face[1]), at(face[2])];
        let across = way.cross(c - a);
        let turn = (b - a).dot(across);
        if turn.abs() < 1e-9 || (turn < 0.0 && !two_sided) {
            return None;
        }
        let u = (from - a).dot(across) / turn;
        let over = (from - a).cross(b - a);
        let v = way.dot(over) / turn;
        let far = (c - a).dot(over) / turn;
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 1e-3).then_some(far)
    });
    faces.reduce(f32::min)
}

/// They were holes with the back of a grey pane in them. From the street there is glass in lead,
/// with a cross of oak and a frame before it, and behind it the room. From the room there is the
/// glass that it always had.
#[test]
fn the_windows_are_glass_from_the_street_and_show_the_room() {
    let terraces = View::terraces();
    for (climbs, pack) in packs() {
        let trial = climbs.then_some(&terraces);
        let up = if climbs { RISE } else { 0.0 };
        let [mut street, mut frames] = [MeshData::default(), MeshData::default()];
        glaze(&mut street, &mut frames, trial);
        assert_eq!(street.positions.len(), 8, "two panes");
        // As the file counts, from the first corner of the house and its floor.
        let lift = trial.map_or(0.0, |view| view.town_lift(HOUSE));
        for at in street.positions.iter_mut().chain(&mut frames.positions) {
            *at = (Vec3::from(*at) - vec3(CORNER.x, lift, CORNER.y)).to_array();
        }
        let mut glass = Vec::new();
        let mut room = Vec::new();
        for Batch { name, mut mesh, .. } in pack.batches {
            if name.starts_with("out ") || name == "flame" {
                continue;
            }
            let within = glass_within(&mut mesh);
            let plain = name.trim_start_matches('+') == "plain";
            assert_eq!(!within.is_empty(), plain, "{name}");
            if plain {
                // Two triangles to a pane, and the rest is lead.
                assert_eq!(within.indices.len() / 3, 32, "{name}");
                glass.push(within);
            }
            if !name.starts_with('+') {
                room.push((mesh, plain || name == "glow"));
            }
        }
        let place = |[along, y, into]: [f32; 3]| {
            let at = ALONG * along + INTO * into;
            vec3(at.x, y + up, at.y)
        };
        let points = || {
            let windows = HOLES.iter().filter(|hole| hole.has_glass());
            windows.flat_map(|hole| {
                (0..63).map(move |k| {
                    let [s, t] = [(k % 9) as f32 + 0.5, (k / 9) as f32 + 0.5];
                    let [from, to] = hole.along;
                    let [low, high] = hole.y;
                    let into = from + (to - from) * s / 9.0;
                    [SIZE.x, low + (high - low) * t / 7.0, into]
                })
            })
        };
        let (mut all, mut clear, mut out_again) = (0, 0, 0);
        for eye in [
            [21.5, 1.7, 24.0],
            [23.0, 1.7, 27.0],
            [26.0, 1.8, 29.0],
            [29.0, 1.8, 23.0],
        ] {
            let eye = place(eye);
            for point in points() {
                let way = (place(point) - eye).normalize();
                let pane = meets(&street, eye, way, true);
                let frame = meets(&frames, eye, way, true);
                let first = pane.into_iter().chain(frame).reduce(f32::min);
                let first = first.unwrap_or_else(|| panic!("a hole at {point:?}"));
                let within = room.iter();
                let behind = within.filter_map(|(mesh, two)| meets(mesh, eye, way, *two));
                let behind = behind.reduce(f32::min);
                assert!(
                    behind.is_none_or(|far| far > first),
                    "the edge of the wall shows at {point:?}"
                );
                for own in &glass {
                    assert_eq!(meets(own, eye, way, false), None, "the back of a pane");
                    // Control: with two sides it hid the room, as it did.
                    assert!(meets(own, eye, way, true).is_some(), "{point:?}");
                }
                all += 1;
                if pane == Some(first) {
                    clear += 1;
                    out_again += usize::from(behind.is_none());
                }
            }
        }
        println!("HUNGRY OX climbs={climbs} rays={all} glass={clear} through={out_again}");
        assert!(clear * 100 > all * 35 && clear * 100 < all * 80, "{clear}");
        // A few go out again by the bay to the lane.
        assert!(out_again * 100 < clear * 12, "{out_again} of {clear}");

        let eye = place([15.0, 1.6, 24.5]);
        for point in points() {
            let way = (place(point) - eye).normalize();
            let own = meets(&glass[0], eye, way, false).unwrap();
            let theirs = [&street, &frames].map(|mesh| meets(mesh, eye, way, true));
            let theirs = theirs.into_iter().flatten().reduce(f32::min);
            assert!(theirs.is_none_or(|far| far > own), "{point:?} from within");
        }
    }
}

#[test]
fn the_room_is_drawn_for_those_who_can_see_it() {
    let seen = |x: f32, y: f32| glimpse(vec2(x, y)) >= LEAST;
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
fn the_room_goes_and_comes_with_the_eye() {
    let mut app = App::new();
    app.add_systems(Update, leave_out_the_room);
    let world = app.world_mut();
    let room = world.spawn((Within, Visibility::default())).id();
    let camera = world.spawn((PlayerCamera, GlobalTransform::default())).id();
    for (at, drawn) in [
        (vec2(14.0, 22.0), true),
        (vec2(-30.0, 20.0), false),
        (vec2(25.0, 22.0), true),
        (vec2(300.0, 150.0), false),
    ] {
        let at = from_own(at);
        let at = GlobalTransform::from_xyz(at.x, 6.0, at.y);
        app.world_mut().entity_mut(camera).insert(at);
        app.update();
        let seen = app.world().get::<Visibility>(room).unwrap();
        assert_eq!(*seen != Visibility::Hidden, drawn, "{at:?}");
    }
}

/// The colour in the doorways goes with the sky: warm and strong at noon, blue and a quarter of
/// that or less in the evening, and never black.
#[test]
fn the_doorways_have_the_colour_of_the_hour() {
    // As `shade_light` in `weather/render.rs` has the shade at noon and at eight in the evening.
    let shade = |r: f32, g: f32, b: f32, much: f32| GlobalAmbientLight {
        color: Color::linear_rgb(r * much, g * much, b * much),
        brightness: 1.0,
        ..default()
    };
    let noon = sky(&shade(1.121, 0.986, 0.762, 9_600.0), 1.0);
    let evening = sky(&shade(0.70, 1.01, 1.66, 8_000.0), 0.0);
    let night = sky(&shade(0.62, 1.02, 1.87, 5_000.0), 0.0);
    assert!(noon.red > noon.blue && evening.blue > 1.5 * evening.red);
    assert!(noon.luminance() > 3.5 * evening.luminance());
    assert!(evening.luminance() > night.luminance() && night.luminance() > 0.1);
}

/// Wherever the room is, so is its shade. The street outside keeps its own.
#[test]
fn the_shade_of_the_room_ends_at_its_doors() {
    for (x, y, inside) in [
        (14.0, 22.0, true),
        (10.0, 9.0, true),
        (19.4, 22.2, true),
        (20.8, 22.2, false),
        (12.3, 28.6, false),
        (10.0, -0.6, false),
        (4.0, 10.0, false),
    ] {
        let at = from_own(vec2(x, y));
        assert_eq!(within(vec3(at.x, 1.5, at.y)), inside, "{x} {y}");
        assert!(!within(vec3(at.x, 9.0, at.y)));
        let covered = point_in_polygon(at, &the_house().polygon) || y > 28.0;
        assert_eq!(super::roof(at.x, at.y).is_some(), covered, "{x} {y}");
    }
}
