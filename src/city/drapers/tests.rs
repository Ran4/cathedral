use super::*;
use crate::{
    city::{
        carved::{Footprints, within},
        coswald::tests::{BODY_M, away, beside, cities, meets},
        pack::Solid,
        plan,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
};
use cathedral_sim::NavData;
use std::{
    collections::{HashMap, VecDeque},
    f32::consts::FRAC_PI_4,
};

/// The heads of the tallest people.
const HEAD_M: f32 = 1.9;
/// Whoever trades here stands and wanders this far from the stand of the wool carts.
const WANDER_M: f32 = 6.0;
/// The one post within that. Nobody has their place by it: `THINGS` in
/// `crates/cathedral-sim/src/round/standing.rs` has the same numbers.
const CORNER_POST: Vec2 = vec2(97.973, 217.445);

fn polygon(house: &str) -> Vec<[f32; 2]> {
    let houses = plan::load().buildings.into_iter();
    let mut own = houses.filter(|building| building.id == house);
    own.next().expect("a house of the plan").polygon
}

/// Every solid with its plan in the city, and with how high it is over the street there. The stone
/// under the floors stops nobody.
fn solids(trial: Option<&View>) -> Vec<Solid> {
    let mut all = Vec::new();
    for hall in pack::halls(false) {
        let floor = trial.map_or(0.0, |view| view.town_lift(hall.house));
        for solid in hall.solids.into_iter().filter(|s| s.high > 0.0) {
            let ring = solid.ring.iter();
            let ring: Vec<[f32; 2]> = ring
                .map(|&[x, z]| [hall.place.x + x, hall.place.y + z])
                .collect();
            let middle = ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / ring.len() as f32;
            let up = trial.map_or(0.0, |view| floor + solid.rise - view.ground(middle));
            all.push(Solid {
                ring,
                low: solid.low + up,
                high: solid.high + up,
            });
        }
    }
    all
}

fn meets_a_body(solid: &Solid) -> bool {
    solid.high >= WALK_BAND_LO && solid.low <= WALK_BAND_HI
}

/// What stops somebody who walks along the halls at this place.
pub(in crate::city) fn stands_at(x: f32, z: f32) -> bool {
    thread_local! {
        static STANDING: Vec<Solid> = solids(None).into_iter().filter(meets_a_body).collect();
    }
    STANDING.with(|all| all.iter().any(|s| away(&s.ring, vec2(x, z)) < 0.001))
}

/// The solids of the level city without those that came after the bake and are not within the
/// old walls, which `carved` has whole again. Every one of them must be there, once. When the
/// streets are baked anew the file has them, and nothing is taken.
pub(in crate::city) fn before_the_work(mut built: Footprints, baked: &Footprints) -> Footprints {
    let houses = HALLS.map(|hall| polygon(hall.house));
    let mut taken = 0;
    for solid in solids(None).into_iter().filter(meets_a_body) {
        let own = houses.iter().any(|house| within(&solid.ring, house));
        if own || baked.contains(&solid.ring) {
            continue;
        }
        let at = built.iter().position(|ring| *ring == solid.ring);
        built.remove(at.unwrap_or_else(|| panic!("{:?} stops nobody", solid.ring)));
        taken += 1;
    }
    assert!(
        baked.len() > 1_000 && taken < 60,
        "{taken} before the walls"
    );
    built
}

#[test]
fn the_halls_stand_where_the_plan_has_them() {
    let halls = pack::halls(false);
    assert_eq!(halls.len(), HALLS.len());
    for (hall, place) in halls.iter().zip(&HALLS) {
        assert_eq!(hall.house, place.house);
        let ring = polygon(place.house);
        let corners = [place.at(0.0, 0.0), place.at(place.long, 0.0)];
        for (corner, wanted) in corners.into_iter().zip(&ring) {
            assert!(corner.distance((*wanted).into()) < 0.002, "{}", hall.house);
        }
        let middle = ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / 4.0;
        assert!(middle.distance(hall.place) < 0.002, "{}", hall.house);
        // Out is where the street is, and the house is the other way.
        assert!(place.of(middle).y < -6.0);
        assert!(place.of(place.at(3.0, 2.0)).distance(vec2(3.0, 2.0)) < 0.001);
    }
}

/// From afar there is only the plain form, and nothing else throws a shadow near either.
#[test]
fn the_halls_are_whole_and_plain_from_afar() {
    let (mut all, mut afar, mut shadows, mut corners) = (0, 0, 0, 0);
    for hall in pack::halls(true) {
        for Batch {
            name,
            mesh,
            tangents,
            rise,
        } in &hall.batches
        {
            let count = mesh.positions.len();
            let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
            assert!(count > 0 && others == [count; 3], "{} {name}", hall.house);
            assert!([tangents.len(), rise.len()] == [count; 2]);
            for (normal, tangent) in mesh.normals.iter().zip(tangents) {
                let along = Vec4::from(*tangent);
                assert!(along.w.abs() == 1.0 && along.xyz().dot((*normal).into()).abs() < 0.05);
            }
            let turned = mesh.indices.chunks_exact(3).filter(|face| {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
                let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
                (b - a).cross(c - a).dot(normals.sum()) <= 0.0
            });
            let (turned, faces) = (turned.count(), mesh.indices.len() / 3);
            assert!(turned * 100 <= faces, "{}: {turned} turned", hall.house);
            all += faces;
            corners += count;
            if PLAIN.contains(name) || *name == "veil" {
                afar += faces;
            }
            if ["core", "plaster", "rubble", "tile"].contains(name) {
                shadows += faces;
            }
        }
    }
    println!("DRAPERS triangles={all} corners={corners} afar={afar} shadows={shadows}");
    assert!((100_000..230_000).contains(&all), "{all} triangles");
    assert!((10_000..=25_000).contains(&afar), "{afar} from afar");
    assert!(shadows < afar, "{shadows} in the shadow map");
}

/// The links of the street net along the Reach, with how far from its middle a body walks on
/// each (`NavData::offset_route`), and its own half breadth.
fn ways(nav: &NavData) -> Vec<([Vec2; 2], f32)> {
    let at = |node: usize| {
        let [x, z] = nav.node_xz(node);
        vec2(x as f32, z as f32)
    };
    let mut ways = Vec::new();
    for (node, links) in nav.adjacency().iter().enumerate() {
        if at(node).distance(vec2(105.0, 218.0)) > 115.0 {
            continue;
        }
        for link in links.iter().filter(|link| link.to > node) {
            let lane = 0.7 * (link.half_width_m as f32 - BODY_M).max(0.0);
            ways.push(([at(node), at(link.to)], lane + 0.25));
        }
    }
    ways
}

/// The waggons are held to the same against the whole city by `wagon_ways`.
#[test]
fn everybody_walks_and_stands_where_they_did() {
    let houses = HALLS.map(|hall| polygon(hall.house));
    for (city, view, nav) in cities() {
        let mut standing = solids(view.as_ref());
        standing.retain(|s| s.low < HEAD_M && !houses.iter().any(|house| within(&s.ring, house)));
        assert!((20..60).contains(&standing.len()), "{}", standing.len());
        let ways = ways(&nav);
        assert!(ways.len() > 150, "{city:?}: {} ways", ways.len());
        let blocks = |ring: &[[f32; 2]]| {
            let mut found = ways.iter().filter(|(way, room)| beside(ring, *way) < *room);
            found.next().copied()
        };
        let near = |at: Vec2| {
            let far = |s: &Solid| away(&s.ring, at);
            standing.iter().map(far).fold(f32::MAX, f32::min)
        };
        for solid in &standing {
            let found = blocks(&solid.ring);
            assert!(found.is_none(), "{city:?}: {:?} in {found:?}", solid.ring);
        }
        for spot in nav.resident_places().patches.iter().flat_map(|p| &p.spots) {
            let at = vec2(spot.xz[0] as f32, spot.xz[1] as f32);
            assert!(near(at) > 0.4, "{city:?}: {} at {at}", near(at));
        }
        // Control: a post in the middle of the street before the second hall.
        let post = |at: Vec2| {
            [[-0.2, -0.2], [0.2, -0.2], [0.2, 0.2], [-0.2, 0.2]].map(|[x, z]| [at.x + x, at.y + z])
        };
        assert!(blocks(&post(HALLS[1].at(8.4, 5.1))).is_some(), "{city:?}");

        let middle = nav.node_xz(nav.place("The Draper's Reach").unwrap().node);
        let middle = vec2(middle[0] as f32, middle[1] as f32);
        let corner = |s: &&Solid| away(&s.ring, CORNER_POST) == 0.0;
        assert!(standing.iter().any(|s| corner(&s)), "{city:?}");
        for solid in standing.iter().filter(|s| !corner(s)) {
            let off = away(&solid.ring, middle);
            assert!(
                off > WANDER_M + 0.3,
                "{city:?}: {:?}, {off} off",
                solid.ring
            );
        }
    }
}

/// The floors lie on the street of either city, and within the old wall on their own stone. What
/// stands on them has its foot there.
#[test]
fn the_halls_stand_on_the_ground_of_both_cities() {
    for (city, view, _) in cities() {
        let ground = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
        for (hall, place) in pack::halls(true).iter().zip(&HALLS) {
            let floor = view.as_ref().map_or(0.0, |view| view.town_lift(hall.house));
            let climb = |rise: f32| if view.is_some() { floor + rise } else { 0.0 };
            let slabs = hall.solids.iter().filter(|s| s.high <= 0.0);
            let slabs: Vec<_> = slabs.collect();
            let [[x0, z0, x1, z1]] =
                ROOMS[HALLS.iter().position(|h| h.house == hall.house).unwrap()];
            assert!(slabs.len() as f32 >= (x1 - x0) * (z1 - z0) * 0.6);
            let flags = hall.batches.iter().find(|batch| batch.name == "flags");
            let flags = flags.unwrap();
            let corners = flags.mesh.positions.iter().zip(&flags.rise);
            // Its sides go down into the ground.
            let above = corners
                .zip(&flags.mesh.normals)
                .filter(|(_, way)| way[1] > 0.7);
            for ((corner, rise), _) in above {
                let own = vec2(corner[0], corner[2]);
                let at = hall.place + own;
                let top = climb(*rise) + corner[1];
                let local = place.of(at);
                if local.y > 0.0 || !(0.0..place.long).contains(&local.x) {
                    let over = top - ground(at);
                    assert!((-0.01..0.08).contains(&over), "{city:?}: {over} at {at}");
                    continue;
                }
                let near = slabs.iter().map(|s| (away(&s.ring, own), climb(s.rise)));
                let near = near.fold((f32::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a });
                assert!(near.0 < 0.06, "{city:?}: no stone under {at}");
                let over = top - near.1;
                assert!((-0.06..0.12).contains(&over), "{city:?}: {over} at {at}");
            }
        }
    }
    // On its floor or its part of the street, each thing stands as it does in the level city.
    for solid in solids(None).iter().filter(|s| s.low < 1.0) {
        // Some bolts lie on two bearers.
        assert!(solid.low < 0.12, "{:?} hangs {}", solid.ring, solid.low);
    }
}

/// The streets of the city that climbs end at the walls of its houses. Where a hall is open within
/// them something has to be under every foot: the stone of the floor, or what stands on it.
#[test]
fn there_is_a_floor_everywhere_within_the_old_walls() {
    const STEP_M: f32 = 0.1;
    let holes = |solids: &[&pack::Solid], place: &Place, middle: Vec2, room: [f32; 4]| {
        let [x0, z0, x1, z1] = room;
        let count = (vec2(x1 - x0, z1 - z0) / STEP_M).as_uvec2();
        let spots = (0..count.x).flat_map(|i| (0..count.y).map(move |j| uvec2(i, j)));
        let spots = spots.map(|cell| (cell.as_vec2() + 0.5) * STEP_M + vec2(x0, z0));
        let open = spots.filter(|spot| {
            let at = place.at(spot.x, spot.y.min(-0.01)) - middle;
            !solids.iter().any(|s| away(&s.ring, at) < 0.005)
        });
        open.collect::<Vec<_>>()
    };
    for ((hall, place), [room]) in pack::halls(false).iter().zip(&HALLS).zip(ROOMS) {
        // What goes down into the ground, as high as a floor at least.
        let under = hall.solids.iter().filter(|s| s.low < -0.4 && s.high >= 0.0);
        let under: Vec<_> = under.collect();
        let found = holes(&under, place, hall.place, room);
        let first = found.first();
        assert!(
            found.is_empty(),
            "{}: {} holes, {first:?}",
            hall.house,
            found.len()
        );
        // Control: without the last stone of the room one falls through. The house may end in a wall
        // past it.
        let end = place.at(room[2] - 0.5, room[1] + 0.5) - hall.place;
        let short = under.into_iter().filter(|s| away(&s.ring, end) > 0.0);
        let short: Vec<_> = short.collect();
        let found = holes(&short, place, hall.place, room);
        assert!(found.len() > 20, "{}: {}", hall.house, found.len());
    }
}

/// Whether the front of a face lies on the way.
fn stops(&[a, b, c]: &[Vec3; 3], from: Vec3, way: Vec3) -> bool {
    let out = (b - a).cross(c - a);
    let toward = way.dot(out);
    if toward >= 0.0 {
        return false;
    }
    let share = (a - from).dot(out) / toward;
    let at = from + way * share;
    let least = -1e-4 * out.length_squared();
    let within = |p: Vec3, q: Vec3| (q - p).cross(at - p).dot(out) >= least;
    (0.0..=1.0).contains(&share) && within(a, b) && within(b, c) && within(c, a)
}

/// The edges of a floor, where no other piece of it goes on. The floor is on the left.
fn edges(floor: &[[Vec3; 3]]) -> Vec<[Vec3; 2]> {
    let mark = |at: Vec3| (at * 1000.0).round().as_ivec3().to_array();
    let mut all: HashMap<[[i32; 3]; 2], Vec<[Vec3; 2]>> = HashMap::new();
    for &[a, b, c] in floor {
        for edge in [[a, b], [b, c], [c, a]] {
            let mut key = edge.map(mark);
            key.sort();
            all.entry(key).or_default().push(edge);
        }
    }
    let once = all.into_values().filter(|same| same.len() == 1);
    once.flatten().collect()
}

/// Where one sees in under the floor of a hall. Looks go close by its edges, a centimetre apart,
/// from half a metre before them to a hand below. `faces` is what is drawn there.
fn seen_under(
    (hall, place, room): (&pack::Hall, &Place, [f32; 4]),
    view: Option<&View>,
    faces: &[[Vec3; 3]],
    edges: &[[Vec3; 2]],
) -> Vec<Vec3> {
    const CELL_M: f32 = 0.5;
    let own = |at: Vec3| place.of(hall.place + at.xz());
    let indoors = |at: Vec2| (0.0..place.long).contains(&at.x) && at.y < 0.0;
    let open = Rect::from_corners(vec2(room[0], room[1]), vec2(room[2], room[3]));
    let floor = view.map_or(0.0, |view| view.town_lift(hall.house));
    let street = |at: Vec2| view.map_or(0.0, |view| view.ground(at) - floor);
    let ways = (0..8).flat_map(|turn| [9.0_f32, 22.0, 50.0].map(|down| (turn, down)));
    let ways = ways.map(|(turn, down)| {
        let (down, turn) = (down.to_radians(), turn as f32 * FRAC_PI_4 + 0.2);
        vec3(
            turn.cos() * down.cos(),
            -down.sin(),
            turn.sin() * down.cos(),
        )
    });
    let ways: Vec<_> = ways.collect();
    let mut cells: HashMap<IVec2, Vec<Vec3>> = HashMap::new();
    for &[a, b] in edges {
        let off = (b - a).cross(Vec3::Y).normalize() * 0.015;
        let count = (a.distance(b) / 0.01).ceil();
        for k in 0..count as usize {
            let at = a.lerp(b, (k as f32 + 0.5) / count);
            for spot in [at + off, at - Vec3::Y * 0.015] {
                let cell = (spot.xz() / CELL_M).floor().as_ivec2();
                cells.entry(cell).or_default().push(spot);
            }
        }
    }
    let mut found = Vec::new();
    for (cell, spots) in cells {
        // No look goes further than this from its spot.
        let around = Rect::from_corners(cell.as_vec2() * CELL_M, (cell + 1).as_vec2() * CELL_M);
        let around = around.inflate(0.65);
        let near = faces.iter().filter(|[a, b, c]| {
            let low = a.min(*b).min(*c).xz();
            let high = a.max(*b).max(*c).xz();
            low.cmple(around.max).all() && high.cmpge(around.min).all()
        });
        let near: Vec<_> = near.collect();
        for (spot, way) in spots
            .iter()
            .flat_map(|spot| ways.iter().map(move |way| (*spot, *way)))
        {
            let from = spot - way * 0.5;
            let way = way * (0.5 - 0.1 / way.y);
            let first = own(from);
            let from_a_room = !indoors(first) || open.contains(first);
            if !from_a_room || !indoors(own(from + way)) {
                continue;
            }
            if near.iter().any(|face| stops(face, from, way)) {
                continue;
            }
            // The street ends at the wall of the house.
            let mut on_the_way = (0..=40).map(|k| from + way * (k as f32 / 40.0));
            if on_the_way.any(|at| !indoors(own(at)) && at.y <= street(hall.place + at.xz())) {
                continue;
            }
            // Nobody has their eyes in a post. The roofs are solid as well, and one is below them.
            let within = hall.solids.iter().any(|solid| {
                let up = view.map_or(0.0, |_| solid.rise);
                let tall = solid.low + up..solid.high + up;
                solid.high > 0.0 && tall.contains(&from.y) && away(&solid.ring, from.xz()) == 0.0
            });
            if !within {
                found.push(spot);
            }
        }
    }
    found
}

/// A floor is a sheet. Where the street lies lower one looked in under it past the kerb, and in the
/// city that climbs there is nothing but the sky under a house.
#[test]
fn nobody_looks_in_under_the_floors() {
    for (city, view, _) in cities() {
        let mut bare = 0;
        for ((hall, place), [room]) in pack::halls(true).iter().zip(&HALLS).zip(ROOMS) {
            let up = view.as_ref().map_or(0.0, |_| 1.0);
            let (mut floor, mut others) = (Vec::new(), Vec::new());
            for Batch {
                name, mesh, rise, ..
            } in &hall.batches
            {
                let corner = |k: u32| {
                    let k = k as usize;
                    Vec3::from(mesh.positions[k]) + Vec3::Y * rise[k] * up
                };
                let faces = mesh.indices.chunks_exact(3);
                let faces = faces.map(|face| [face[0], face[1], face[2]].map(corner));
                match *name {
                    "flags" => floor.extend(faces),
                    // One is drawn from afar only, and one sees through the others.
                    "veil" | "pane" | "lit" => {}
                    _ => others.extend(faces.filter(|face| face.iter().any(|at| at.y < 1.5))),
                }
            }
            let flat = |&[a, b, c]: &[Vec3; 3]| (b - a).cross(c - a).normalize().y > 0.7;
            let (floor, sides): (Vec<_>, Vec<_>) = floor.into_iter().partition(flat);
            let edges = edges(&floor);
            let long: f32 = edges.iter().map(|[a, b]| a.distance(*b)).sum();
            assert!(long > 50.0, "{}: {long} m of edges", hall.house);
            let own = (hall, place, room);
            // Control: without the sides of the floors one sees in under some of them.
            let less: Vec<_> = floor.iter().chain(&others).copied().collect();
            bare += seen_under(own, view.as_ref(), &less, &edges).len();
            let all: Vec<_> = less.into_iter().chain(sides).collect();
            let found = seen_under(own, view.as_ref(), &all, &edges);
            let some = found
                .iter()
                .take(5)
                .map(|at| place.of(hall.place + at.xz()));
            let some: Vec<_> = some.collect();
            assert!(
                found.is_empty(),
                "{city:?}, {}: {} looks under the floor, at {some:?}",
                hall.house,
                found.len()
            );
        }
        assert!(bare > 500, "{city:?}: {bare} without the sides");
    }
}

/// The tiles are as high as the house stands, and the street before it is not.
#[test]
fn the_rain_ends_at_the_tiles_where_the_street_climbs() {
    let view = View::terraces();
    for hall in &HALLS {
        let floor = view.town_lift(hall.house);
        assert!((hall.floor - floor).abs() < 0.001, "{}", hall.house);
        let Some(over) = &hall.roof else {
            continue;
        };
        let at = hall.at(12.0, over.far - 1.0);
        let [level, climbs] = [false, true].map(|climbs| roof(at.x, at.y, climbs).unwrap());
        assert!((climbs - level - floor).abs() < 0.001, "{}", hall.house);
    }
}

/// The places along the halls where a body has room, those of them that cannot be walked to
/// from the street, and how many under the roofs can.
fn pockets(all: &[Solid]) -> (Vec<Vec2>, usize) {
    const STEP_M: f32 = 0.15;
    const SIZE: [usize; 2] = [1_280, 760];
    let at = |i: usize, j: usize| vec2(8.0, 160.0) + vec2(i as f32, j as f32) * STEP_M;
    let mut free = vec![true; SIZE[0] * SIZE[1]];
    for solid in all.iter().filter(|s| meets_a_body(s)) {
        let corners = || solid.ring.iter().map(|&p| Vec2::from(p));
        let low = corners().fold(Vec2::MAX, Vec2::min) - BODY_M - at(0, 0);
        let high = corners().fold(Vec2::MIN, Vec2::max) + BODY_M - at(0, 0);
        let [low, high] = [low, high].map(|p| (p / STEP_M).max(Vec2::ZERO).as_uvec2());
        for i in low.x as usize..(high.x as usize + 2).min(SIZE[0]) {
            for j in low.y as usize..(high.y as usize + 2).min(SIZE[1]) {
                free[i * SIZE[1] + j] &= !meets(&solid.ring, at(i, j));
            }
        }
    }
    let street = (HALLS[1].at(8.4, 5.1) - at(0, 0)) / STEP_M;
    let start = street.x as usize * SIZE[1] + street.y as usize;
    assert!(free[start]);
    let mut reached = vec![false; free.len()];
    reached[start] = true;
    let mut next = VecDeque::from([start]);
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
    // Along the fronts. The yards behind the houses are shut for other reasons.
    let along = |p: Vec2| {
        HALLS.iter().zip(&ROOMS).any(|(hall, [deep])| {
            let own = hall.of(p);
            (-0.5..hall.long + 0.5).contains(&own.x) && (deep[1]..5.5).contains(&own.y)
        })
    };
    let (mut shut, mut under) = (Vec::new(), 0);
    for cell in (0..free.len()).filter(|&cell| free[cell]) {
        let p = at(cell / SIZE[1], cell % SIZE[1]);
        if !reached[cell] && along(p) {
            shut.push(p);
        }
        under += usize::from(reached[cell] && roof(p.x, p.y, false).is_some());
    }
    (shut, under)
}

/// One can walk in along the wares and round them, and always out again.
#[test]
fn a_body_finds_its_way_out_from_everywhere() {
    for (city, view, _) in cities() {
        let mut all = solids(view.as_ref());
        let houses = plan::load().buildings.into_iter();
        let others = houses.filter(|house| !carves(&house.id));
        all.extend(others.map(|house| Solid {
            ring: house.polygon,
            low: 0.0,
            high: 6.0,
        }));
        let (shut, under) = pockets(&all);
        // A cell or two between corners is no room.
        let first = shut.first();
        assert!(shut.len() < 12, "{city:?}: {} shut, {first:?}", shut.len());
        assert!(under > 6_000, "{city:?}: {under} open places under roofs");
        // Control: boards across the open side and both ends of the fifth hall.
        let hall = &HALLS[4];
        let board = |a: [f32; 2], b: [f32; 2]| {
            let ring = [[a[0], a[1]], [b[0], a[1]], [b[0], b[1]], [a[0], b[1]]];
            Solid {
                ring: ring.map(|[s, d]| hall.at(s, d).to_array()).to_vec(),
                low: 0.0,
                high: 1.5,
            }
        };
        all.push(board([-0.6, 5.0], [27.6, 5.1]));
        all.push(board([-0.6, -3.2], [-0.5, 5.1]));
        all.push(board([27.5, -3.2], [27.6, 5.1]));
        assert!(pockets(&all).0.len() > 1_000, "{city:?}");
    }
}

/// Whatever is drawn where a body would go has a solid, or is thinner than a hand.
#[test]
fn nothing_low_is_only_a_picture() {
    const SKIN_M: f32 = 0.25;
    let all = solids(None);
    let loose = |solids: &[Solid]| {
        let mut loose = Vec::new();
        for hall in pack::halls(true) {
            for Batch { name, mesh, .. } in &hall.batches {
                if ["small", "veil"].contains(name) {
                    continue;
                }
                for &[x, y, z] in &mesh.positions {
                    let at = hall.place + vec2(x, z);
                    let stopped = |solid: &Solid| {
                        solid.low < y + SKIN_M
                            && y < solid.high + SKIN_M
                            && away(&solid.ring, at) < SKIN_M
                    };
                    if (0.4..HEAD_M).contains(&y) && !solids.iter().any(stopped) {
                        loose.push((hall.house, *name, at, y));
                    }
                }
            }
        }
        loose
    };
    let found = loose(&all);
    let first = &found[..found.len().min(12)];
    assert!(found.is_empty(), "{} loose, as {first:?}", found.len());
    // Without its solid the corner post would be only a picture of one.
    let without = all.into_iter().filter(|s| away(&s.ring, CORNER_POST) > 0.0);
    assert!(!loose(&without.collect::<Vec<_>>()).is_empty());
}

#[test]
fn the_rain_ends_on_the_roofs() {
    for (hall, place) in pack::halls(true).iter().zip(&HALLS) {
        let Some(over) = &place.roof else {
            continue;
        };
        let tiles = hall.batches.iter().find(|batch| batch.name == "tile");
        let corners = tiles.unwrap().mesh.positions.iter();
        // Those of the roof before the house, and not of the louvres on it.
        let corners = corners.map(|&[x, y, z]| (hall.place + vec2(x, z), y));
        let own = corners.filter(|&(at, y)| {
            let near = place.of(at).y > over.near + 0.4;
            near && y < over.foot + 3.2
        });
        let (mut dry, mut all) = (0, 0);
        for (at, y) in own {
            all += 1;
            dry += usize::from(roof(at.x, at.y, false).is_some_and(|top| (y - top).abs() < 0.8));
        }
        assert!(dry * 100 > all * 70, "{}: {dry} of {all}", hall.house);
        // It rains on the street before it.
        for along in [2.0, 12.0, 20.0] {
            let [wet, dry] = [over.far + 1.5, over.far - 1.0].map(|out| place.at(along, out));
            assert!(roof(wet.x, wet.y, false).is_none(), "{wet}");
            assert!(
                roof(dry.x, dry.y, false).is_some_and(|top| top > 3.5),
                "{dry}"
            );
        }
    }
    // Between the second hall and the third there is a yard.
    let yard = HALLS[2].at(-2.5, 1.0);
    assert!(roof(yard.x, yard.y, false).is_none());
}

/// The lanterns that give light hang where the light comes from.
#[test]
fn every_light_has_its_lantern() {
    let mut count = 0;
    for hall in pack::halls(true) {
        assert_eq!(hall.flues.len(), 1, "{}", hall.house);
        let glass = hall.batches.iter().find(|batch| batch.name == "lit");
        let glass = &glass.unwrap().mesh.positions;
        for lamp in &hall.lamps {
            let near = glass.iter().map(|&p| lamp.at.distance(p.into()));
            let near = near.fold(f32::MAX, f32::min);
            assert!(near < 0.35, "{}: {near} off", hall.house);
            assert!((4.0..=12.0).contains(&lamp.reach) && lamp.strong > 0.0);
            count += 1;
        }
    }
    assert_eq!(count, 12);
}
