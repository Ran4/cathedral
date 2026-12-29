use super::*;
use crate::{
    city::{
        coswald::tests::{away, cities, meets},
        pack::Solid,
    },
    ground::City,
};
use bevy::math::ivec2;
use std::collections::{HashMap, HashSet, VecDeque};

/// How high a step a body takes, and how tall it is.
const STEP_UP_M: f32 = 0.22;
const TALL_M: f32 = 1.8;
/// How deep it falls where it steps off something.
const DROP_M: f32 = 0.3;

/// All that stops a body in the two halls, in the city and as high as it is there.
fn solids(view: Option<&View>) -> Vec<Solid> {
    let mut all = Vec::new();
    for hall in pack::halls(false).into_iter().chain(pack::lofts(false)) {
        if !LOFTS.iter().any(|loft| loft.hall.house == hall.house) {
            continue;
        }
        let floor = view.map_or(0.0, |view| view.town_lift(hall.house));
        for solid in hall.solids {
            if view.is_none() && solid.high <= 0.0 {
                continue;
            }
            let up = view.map_or(0.0, |_| floor + solid.rise);
            let ring = solid.ring.iter();
            let ring = ring.map(|&[x, z]| [hall.place.x + x, hall.place.y + z]);
            all.push(Solid {
                ring: ring.collect(),
                low: solid.low + up,
                high: solid.high + up,
            });
        }
    }
    all
}

/// Where a body can be, on a net over the two halls and the street before them.
struct Net<'a> {
    view: Option<&'a View>,
    cells: HashMap<IVec2, Vec<[f32; 2]>>,
    floors: HashMap<IVec2, Vec<f32>>,
}

/// A cell, and how high the feet are in millimetres.
type Spot = (IVec2, i32);

impl<'a> Net<'a> {
    const CELL_M: f32 = 0.1;

    fn at(cell: IVec2) -> Vec2 {
        (cell.as_vec2() + 0.5) * Self::CELL_M
    }

    fn cell(at: Vec2) -> IVec2 {
        (at / Self::CELL_M).floor().as_ivec2()
    }

    fn of(solids: &[Solid], view: Option<&'a View>) -> Self {
        let mut cells: HashMap<IVec2, Vec<[f32; 2]>> = HashMap::new();
        for solid in solids {
            let corners = || solid.ring.iter().map(|&p| Vec2::from(p));
            let low = Self::cell(corners().fold(Vec2::MAX, Vec2::min) - 0.4);
            let high = Self::cell(corners().fold(Vec2::MIN, Vec2::max) + 0.4);
            for x in low.x..=high.x {
                for z in low.y..=high.y {
                    let cell = ivec2(x, z);
                    if meets(&solid.ring, Self::at(cell)) {
                        let own = cells.entry(cell).or_default();
                        own.push([solid.low, solid.high]);
                    }
                }
            }
        }
        Self {
            view,
            cells,
            floors: HashMap::new(),
        }
    }

    /// The heights on which a body has room there.
    fn floors(&mut self, cell: IVec2) -> Vec<f32> {
        if let Some(floors) = self.floors.get(&cell) {
            return floors.clone();
        }
        let solids = self.cells.get(&cell).map_or(&[][..], Vec::as_slice);
        let street = self.view.map_or(0.0, |view| view.ground(Self::at(cell)));
        let tops = solids.iter().map(|&[_, high]| high);
        let tops = tops.filter(|high| *high > street).chain([street]);
        let free = |top: &f32| {
            let mut over = solids.iter();
            !over.any(|&[low, high]| low < top + TALL_M - 1e-4 && high > top + 1e-3)
        };
        let mut floors: Vec<f32> = tops.filter(free).collect();
        floors.sort_by(f32::total_cmp);
        floors.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        self.floors.insert(cell, floors.clone());
        floors
    }

    /// Everywhere a body comes to from there, or everywhere it comes from to there.
    fn walk(&mut self, start: Spot, back: bool) -> HashSet<Spot> {
        let mut seen = HashSet::from([start]);
        let mut next = VecDeque::from([start]);
        while let Some((cell, feet)) = next.pop_front() {
            for way in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let to = cell + way;
                let near = |loft: &Loft| {
                    let own = loft.hall.of(Self::at(to));
                    (-2.0..loft.hall.long + 2.0).contains(&own.x)
                        && (loft.back - 0.5..3.0).contains(&own.y)
                };
                if !LOFTS.iter().any(near) {
                    continue;
                }
                for floor in self.floors(to) {
                    let up = floor - feet as f32 / 1000.0;
                    let up = if back { -up } else { up };
                    let spot = (to, (floor * 1000.0).round() as i32);
                    if (-DROP_M..=STEP_UP_M + 2e-3).contains(&up) && seen.insert(spot) {
                        next.push_back(spot);
                    }
                }
            }
        }
        seen
    }
}

/// How many square metres of each loft are among these places.
fn up_there(seen: &HashSet<Spot>, climbs: bool) -> [f32; 2] {
    [0, 1].map(|k| {
        let loft = &LOFTS[k];
        let floor = loft.floor(climbs) + FLOOR_M;
        let own = seen.iter().filter(|(cell, feet)| {
            let at = loft.hall.of(Net::at(*cell));
            let within = (0.0..loft.hall.long).contains(&at.x) && at.y < loft.front;
            within && (*feet as f32 / 1000.0 - floor).abs() < 0.01
        });
        own.count() as f32 * Net::CELL_M * Net::CELL_M
    })
}

/// Up in one hall, over the bridge and down in the other, and out again from every corner. The
/// cloth stops nobody.
#[test]
fn one_can_go_up_over_the_bridge_and_down_again() {
    for (city, view, _) in cities() {
        let climbs = matches!(city, City::Terraces);
        let view = view.as_ref();
        let all = solids(view);
        let start = |net: &mut Net| {
            let cell = Net::cell(LOFTS[0].hall.at(1.0, 1.2));
            (cell, (net.floors(cell)[0] * 1000.0).round() as i32)
        };
        let mut net = Net::of(&all, view);
        let first = start(&mut net);
        let seen = net.walk(first, false);
        let room = up_there(&seen, climbs);
        println!("TENTER LOFT {city:?}: {room:?} m2 to walk on");
        assert!(room[0] > 200.0 && room[1] > 120.0, "{city:?}: {room:?}");
        let back = net.walk(first, true);
        let stuck: Vec<_> = seen.difference(&back).take(5).collect();
        assert!(stuck.is_empty(), "{city:?}: no way out of {stuck:?}");
        // Control: some steps are taken out of the one stair, and then of both.
        let without = |halls: &[Loft]| {
            let kept = |solid: &&Solid| {
                let middle = solid.ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>();
                let middle = middle / solid.ring.len() as f32;
                !halls.iter().any(|loft| {
                    let at = loft.hall.of(middle);
                    let up = solid.high - loft.floor(climbs);
                    let from_the_door = (at.x - loft.door).abs();
                    (2.5..4.2).contains(&from_the_door)
                        && (loft.front - 1.5..loft.front).contains(&at.y)
                        && (1.3..6.4).contains(&up)
                        && solid.low < loft.floor(climbs)
                })
            };
            let left = all.iter().filter(kept).map(|solid| Solid {
                ring: solid.ring.clone(),
                low: solid.low,
                high: solid.high,
            });
            let left: Vec<_> = left.collect();
            assert!(left.len() < all.len());
            let mut net = Net::of(&left, view);
            let first = start(&mut net);
            up_there(&net.walk(first, false), climbs)
        };
        let one = without(&LOFTS[..1]);
        assert!(one[0] > 200.0, "{city:?}: {one:?} by the other stair");
        assert_eq!(without(&LOFTS), [0.0; 2], "{city:?}");
    }
}

/// Carts and whoever carries something on the head go through the lane as before.
#[test]
fn the_bridge_is_high_over_the_lane() {
    for (city, view, _) in cities() {
        let view = view.as_ref();
        let [_, _, long] = on_the_bridge(Vec2::ZERO);
        let ring = |solid: &&Solid| {
            let middle = solid.ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>();
            let [along, aside, _] = on_the_bridge(middle / solid.ring.len() as f32);
            (0.3..long - 0.3).contains(&along) && aside.abs() < BRIDGE_HALF_M
        };
        let all = solids(view);
        let over: Vec<_> = all.iter().filter(ring).collect();
        assert!(over.len() >= 4, "{city:?}: {}", over.len());
        for solid in over {
            for &corner in &solid.ring {
                let street = view.map_or(0.0, |view| view.ground(corner.into()));
                let free = solid.low - street;
                assert!(free > 5.5, "{city:?}: {free} over the lane at {corner:?}");
            }
        }
    }
}

/// It is there for whoever goes up, and not for those in the street.
#[test]
fn the_loft_is_drawn_for_whoever_can_see_it() {
    for climbs in [false, true] {
        for loft in &LOFTS {
            let eye = |along: f32, out: f32, up: f32| {
                let at = loft.hall.at(along, out);
                vec3(at.x, loft.floor(climbs) + up, at.y)
            };
            let inwards = if loft.door < 10.0 { 1.0 } else { -1.0 };
            for (name, eye) in [
                ("the landing", eye(loft.door, loft.front + 0.6, 2.8)),
                (
                    "the stair",
                    eye(loft.door + 3.0 * inwards, loft.front - 0.8, 5.0),
                ),
                ("the middle", eye(12.0, -9.0, 8.1)),
                ("a corner", eye(0.8, loft.back + 0.8, 8.1)),
            ] {
                assert!(seen_from(eye, climbs), "{}: {name}", loft.hall.house);
            }
            for (name, eye) in [
                ("the gallery", eye(loft.door + 6.0 * inwards, -1.0, 1.6)),
                ("the street", eye(loft.door, 6.0, 1.6)),
                ("over the roofs", eye(12.0, -9.0, 20.0)),
            ] {
                assert!(!seen_from(eye, climbs), "{}: {name}", loft.hall.house);
            }
        }
        let [from, to] = [
            LOFTS[0].hall.at(27.0, BRIDGE[0]),
            LOFTS[1].hall.at(0.0, BRIDGE[1]),
        ];
        let bridge = from.midpoint(to);
        let floor = LOFTS[1].floor(climbs);
        assert!(seen_from(vec3(bridge.x, floor + 8.1, bridge.y), climbs));
        // Whoever walks through the lane below has only the bridge over them.
        assert!(!seen_from(vec3(bridge.x, floor + 1.6, bridge.y), climbs));
    }
}

/// How high the tiles of a hall lie over a place in the plan, seen from the sky.
fn tiles_over(tiles: &Batch, place: Vec2, at: Vec2) -> Option<f32> {
    let faces = tiles.mesh.indices.chunks_exact(3).filter_map(|face| {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(tiles.mesh.positions[face[k] as usize]));
        let [p, q, r] = [a, b, c].map(|corner| corner.xz() + place - at);
        let whole = (q - p).perp_dot(r - p);
        let [u, v, w] = [q.perp_dot(r), r.perp_dot(p), p.perp_dot(q)].map(|part| part / whole);
        let under = whole.abs() > 1e-6 && u.min(v).min(w) >= -1e-4;
        under.then(|| a.y * u + b.y * v + c.y * w)
    });
    faces.reduce(f32::max)
}

/// No rain falls on the cloth. The tiles are where it ends.
#[test]
fn the_rain_ends_over_the_loft() {
    let halls = pack::halls(true);
    for loft in &LOFTS {
        for along in [0.5, 7.0, 15.0, loft.hall.long - 0.5] {
            for out in [loft.front - 0.4, loft.front - 5.0, loft.back + 0.4] {
                let at = loft.hall.at(along, out);
                for climbs in [false, true] {
                    let top = super::super::roof(at.x, at.y, climbs).unwrap();
                    let over = top - loft.floor(climbs) - FLOOR_M;
                    assert!(over > EAVE_M - FLOOR_M, "{over} at {along}, {out}");
                }
            }
        }
        // The roof as a drop meets it, and not by the corners of its mesh: most of these are in the
        // ridge, in the dormers and on the tiles past the gables.
        let hall = halls.iter().find(|hall| hall.house == loft.hall.house);
        let hall = hall.unwrap();
        let tiles = hall.batches.iter().find(|batch| batch.name == "tile");
        let tiles = tiles.unwrap();
        let [mut all, mut close] = [0, 0];
        for i in 0..40_u8 {
            for j in 0..20_u8 {
                let [i, j] = [i, j].map(|k| f32::from(k) + 0.5);
                let along = loft.hall.long * i / 40.0;
                let out = loft.back + (loft.front - loft.back) * j / 20.0;
                let at = loft.hall.at(along, out);
                let end = roof(at, false).unwrap();
                let tile = tiles_over(tiles, hall.place, at);
                let tile = tile.unwrap_or_else(|| panic!("no tiles over {along}, {out}"));
                // A dormer stands out of the slope, and there the rain ends in it. It never ends
                // in the air over the tiles.
                assert!(end < tile + 0.2, "{end} over {tile} at {along}, {out}");
                all += 1;
                close += usize::from(tile - end < 0.2);
            }
        }
        assert!(close * 100 > all * 95, "{close} of {all}");
    }
    // It rains into the lane beside the bridge.
    let open = LOFTS[1].hall.at(-2.0, -1.5);
    assert!(roof(open, false).is_none());
}

/// Every lantern gives its light from its own glass.
#[test]
fn the_lanterns_hang_where_their_light_is() {
    let lofts = pack::lofts(true);
    let count: Vec<_> = lofts.iter().map(|loft| loft.lamps.len()).collect();
    assert_eq!(count, [2, 3]);
    let mut faces = 0;
    for loft in &lofts {
        let glass = loft.batches.iter().find(|batch| batch.name == "lit");
        let glass = &glass.unwrap().mesh.positions;
        for lamp in &loft.lamps {
            let near = glass.iter().map(|&at| lamp.at.distance(at.into()));
            assert!(near.fold(f32::MAX, f32::min) < 0.35, "{}", lamp.at);
        }
        for batch in &loft.batches {
            faces += batch.mesh.indices.len() / 3;
        }
    }
    println!("TENTER LOFT triangles={faces}");
    assert!((30_000..60_000).contains(&faces), "{faces} triangles");
}

/// The rays of the eye against what is drawn: one side of a face, but both of the cloth.
struct Drawn {
    faces: Vec<([Vec3; 3], bool)>,
    cells: HashMap<IVec2, Vec<usize>>,
}

impl Drawn {
    const CELL_M: f32 = 0.5;

    /// All of one house and its loft in the level city, along the hall, up, and out.
    fn of(loft: &Loft, left_out: &[&str]) -> Self {
        let own = |hall: &pack::Hall| hall.house == loft.hall.house;
        let halls = pack::halls(true).into_iter().filter(own);
        let lofts = pack::lofts(true).into_iter().filter(own);
        let mut faces = Vec::new();
        for (hall, within) in halls.zip([false]).chain(lofts.zip([true])) {
            for batch in &hall.batches {
                let out = within && left_out.contains(&batch.name);
                // The dark panes look out, and the plain lengths hang only afar.
                if out || ["pane", "veil"].contains(&batch.name) {
                    continue;
                }
                let corner = |k: u32| {
                    let [x, y, z] = batch.mesh.positions[k as usize];
                    let at = loft.hall.of(hall.place + vec2(x, z));
                    vec3(at.x, y, at.y)
                };
                let all = batch.mesh.indices.chunks_exact(3);
                let all = all.map(|face| [corner(face[0]), corner(face[1]), corner(face[2])]);
                faces.extend(all.map(|face| (face, batch.name == "wool")));
            }
        }
        let mut cells: HashMap<IVec2, Vec<usize>> = HashMap::new();
        for (k, ([a, b, c], _)) in faces.iter().enumerate() {
            let low = (a.min(*b).min(*c).xz() - 0.12) / Self::CELL_M;
            let high = (a.max(*b).max(*c).xz() + 0.12) / Self::CELL_M;
            let (low, high) = (low.floor().as_ivec2(), high.floor().as_ivec2());
            for x in low.x..=high.x {
                for z in low.y..=high.y {
                    cells.entry(ivec2(x, z)).or_default().push(k);
                }
            }
        }
        Self { faces, cells }
    }

    fn stops(&self, from: Vec3, way: Vec3, most: f32) -> bool {
        let steps = (most * way.xz().length() / 0.1).ceil().max(1.0);
        let mut last = None;
        (0..=steps as i32).any(|k| {
            let at = from + way * (most * k as f32 / steps);
            let cell = (at.xz() / Self::CELL_M).floor().as_ivec2();
            if last.replace(cell) == Some(cell) {
                return false;
            }
            let there = self.cells.get(&cell).into_iter().flatten();
            there.map(|&k| self.faces[k]).any(|([a, b, c], two_sided)| {
                // Along the hall, up and out is a left-handed frame, so the fronts are turned.
                let out = -(b - a).cross(c - a);
                let toward = way.dot(out);
                if toward.abs() < 1e-9 || (toward > 0.0 && !two_sided) {
                    return false;
                }
                let far = (a - from).dot(out) / toward;
                let at = from + way * far;
                let least = -1e-5 * out.length_squared();
                let within = |p: Vec3, q: Vec3| -(q - p).cross(at - p).dot(out) >= least;
                (1e-4..most).contains(&far) && within(a, b) && within(b, c) && within(c, a)
            })
        })
    }
}

/// Where one looks out: the louvres in the long walls, those in the gables, the door to the bridge
/// and the stair.
fn is_open(loft: &Loft, at: Vec3) -> bool {
    let long = loft.hall.long;
    let bays = (long / 2.6).round();
    let bay = |along: f32| {
        let own = along / long * bays;
        // A hair at the very edge is nothing.
        let edge = 0.20 / long * bays;
        (edge..1.0 - edge).contains(&own.fract())
    };
    let up = at.y - FLOOR_M;
    // In the back wall every other bay has them.
    let behind = (at.x / long * bays) as i32 % 2 == 1 && (at.z - loft.back).abs() < 0.3;
    let louvres =
        (0.72..2.58).contains(&up) && bay(at.x) && (behind || (at.z - loft.front).abs() < 0.3);
    let [first, last] = [at.x < 0.3, at.x > long - 0.3];
    let end = first || last;
    let middle = (loft.front + loft.back) * 0.5;
    let peak = end && (at.z - middle).abs() < 0.68 && (0.68..2.07).contains(&(at.y - EAVE_M));
    let (bridge, there) = if loft.door < 10.0 {
        (BRIDGE[0], last)
    } else {
        (BRIDGE[1], first)
    };
    let bridge = there && (at.z - bridge).abs() < 0.65 && up < 2.1;
    let stair = up < 0.05 && at.z > loft.front - 1.45 && (at.x - loft.door).abs() < 7.0;
    louvres || peak || bridge || stair
}

/// Nobody sees the sky between two boards of the roof, or into the empty house.
#[test]
fn the_loft_has_no_holes() {
    let ways: Vec<Vec3> = (0..1_500)
        .map(|k| {
            let up = 1.0 - (2.0 * k as f32 + 1.0) / 1_500.0;
            let turn = (k as f32 + 0.5) * 2.399_963_2;
            let flat = (1.0 - up * up).sqrt();
            vec3(flat * turn.cos(), up, flat * turn.sin())
        })
        .collect();
    let look = |loft: &Loft, drawn: &Drawn| {
        let mut leaks = Vec::new();
        let half = (loft.front - loft.back) * 0.5;
        for along in [1.5, 6.0, 11.0, 16.0, loft.hall.long - 1.5] {
            for out in [loft.front - 2.9, loft.back + half, loft.back + 2.0] {
                let eye = vec3(along, FLOOR_M + 1.55, out);
                for &way in &ways {
                    // As far as the walls of the house and the tiles.
                    let mut most = f32::MAX;
                    for (at, way, low, high) in [
                        (eye.x, way.x, 0.0, loft.hall.long),
                        (eye.y, way.y, FLOOR_M - 0.05, f32::MAX),
                        (eye.z, way.z, loft.back, loft.front),
                    ] {
                        let side = if way > 0.0 { high } else { low };
                        most = most.min((side - at) / way);
                    }
                    let slope = loft.rise / half;
                    for side in [-1.0, 1.0] {
                        let rate = way.y + side * way.z * slope;
                        let top = EAVE_M + loft.rise + 0.10;
                        let from = eye.y + side * (eye.z - loft.back - half) * slope;
                        if rate > 1e-6 {
                            most = most.min((top - from) / rate);
                        }
                    }
                    let at = eye + way * most;
                    if !is_open(loft, at) && !drawn.stops(eye, way, most) {
                        leaks.push((eye, at));
                    }
                }
            }
        }
        leaks
    };
    for loft in &LOFTS {
        let leaks = look(loft, &Drawn::of(loft, &[]));
        let some = &leaks[..leaks.len().min(10)];
        let house = loft.hall.house;
        assert!(leaks.is_empty(), "{house}: {} holes, {some:?}", leaks.len());
        // Control: without the limewash there are.
        let bare = look(loft, &Drawn::of(loft, &["plaster"]));
        assert!(bare.len() > 100, "{house}: {}", bare.len());
    }
}

/// The table in the first bay of the fifth hall gave its place to the stair. Those who work there
/// have theirs in the middle of the hall, and nothing of the stair is within their reach.
#[test]
fn nobody_who_works_in_the_fifth_hall_loses_their_table() {
    let halls = pack::halls(true);
    let hall = &halls[4];
    let place = &HALLS[4];
    for (who, at) in [
        ("p006d", vec2(142.625, 202.125)),
        ("p006l", vec2(141.625, 203.625)),
    ] {
        let wares = hall
            .batches
            .iter()
            .filter(|b| ["ware", "wool"].contains(&b.name));
        let corners = wares.flat_map(|batch| &batch.mesh.positions);
        let near = corners.filter(|&&[x, y, z]| {
            let off = (hall.place + vec2(x, z)).distance(at);
            off < 0.75 && (0.75..1.2).contains(&y)
        });
        assert!(near.count() > 40, "{who} has no table");
        let stair = hall.solids.iter().filter(|solid| {
            let ring = solid.ring.iter().map(|&p| hall.place + Vec2::from(p));
            let mut ring = ring.map(|p| place.of(p));
            ring.all(|p| p.x < 3.7 && (-3.1..-1.6).contains(&p.y))
        });
        let stair: Vec<_> = stair.collect();
        assert!(stair.len() >= 6, "{} steps", stair.len());
        for solid in stair {
            let off = away(&solid.ring, at - hall.place);
            assert!(off > 1.5, "{who}: a step {off} m off");
        }
    }
}
