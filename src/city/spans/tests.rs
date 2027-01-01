use super::{
    SUNK,
    arcades::square_arcades,
    bridges::{doorstep, piers},
    footing,
    galleries::{GallerySpan, HEADROOM, Part, Piece, Walls, junctions, plan_galleries, standing},
    hoists::plan_gantries,
    ropewalk,
    yard_stairs::{Flight, POSTS, POSTS_OUT, RISE, STRINGER, plan_yard_stairs},
};
use crate::city::{
    FacadeOpening, OpeningKind, building_verticals, door_edges, fronts, gator::Look,
    home_doors::tests::NAV, maren, plan, plan_facade_openings, point_in_polygon, polygon_center,
    segment_distance_squared, sluice, stable_hash, terrain_trial::View,
};
use bevy::prelude::*;
use cathedral_sim::terrain::{Profile, walls};
use std::collections::HashMap;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

/// A tilted city. Each house stands at the ground under its middle, up to
/// 0.3 m off it, so neighbours never quite agree.
struct Hill {
    grade: Vec2,
    lifts: HashMap<String, f32>,
}

impl Hill {
    fn new(grade: Vec2) -> Self {
        let lifts = plan::load()
            .buildings
            .iter()
            .map(|building| {
                let off = if grade == Vec2::ZERO {
                    0.0
                } else {
                    (stable_hash(&building.id) % 61) as f32 / 100.0 - 0.3
                };
                let middle = polygon_center(&building.polygon);
                (building.id.clone(), grade.dot(middle) + off)
            })
            .collect();
        Self { grade, lifts }
    }

    fn ground(&self, at: Vec2) -> f32 {
        self.grade.dot(at)
    }

    fn lift(&self, id: &str) -> f32 {
        self.lifts[id]
    }
}

const LEVEL: Vec2 = Vec2::ZERO;
const HILLS: [Vec2; 3] = [
    Vec2::new(0.03, -0.02),
    Vec2::new(-0.02, 0.05),
    Vec2::new(0.0, -0.06),
];

#[test]
fn a_post_starts_below_the_lowest_ground_under_its_foot() {
    let ground = |at: Vec2| at.x * 0.1 - at.y * 0.2;
    let bottom = footing(&ground, Vec2::new(3.0, 4.0), Vec2::X, Vec2::new(0.5, 0.25));
    assert!(close(bottom, 0.25 - 0.85 - SUNK), "{bottom}");
}

/// As they were, but for the ridge board. It used to hang 5 cm over the hood, at 7.03 to 7.17.
#[test]
fn the_level_city_keeps_its_galleries_as_they_were() {
    let plan = plan::load();
    let galleries = plan_galleries(&plan);
    assert_eq!(galleries.len(), 22);
    for gallery in &galleries {
        let pieces = gallery.deck(&|_| 0.0).pieces();
        let [a, b] = [-gallery.span * 0.5, gallery.span * 0.5];
        let shape: Vec<_> = pieces.iter().map(|p| p.part).collect();
        use Part::*;
        assert_eq!(shape, [Floor, Parapet, Parapet, Roof, Ridge]);
        assert!(pieces.iter().all(|piece| piece.climb == 0.0));
        for (piece, [low, high]) in pieces.iter().zip([
            [4.42, 4.68],
            [4.675, 6.525],
            [4.675, 6.525],
            [6.82, 6.98],
            [6.97, 7.11],
        ]) {
            let past = if matches!(piece.part, Roof | Ridge) {
                0.3
            } else {
                0.0
            };
            assert!(
                close(piece.y[0], low) && close(piece.y[1], high),
                "{piece:?}"
            );
            assert!(
                close(piece.along[0], a - past) && close(piece.along[1], b + past),
                "{piece:?}"
            );
        }
    }
}

/// Where the walls of a gallery are made with the fronts beside it, they fill the same boxes as
/// those of the city: as long, as thick, and between the same heights at every place.
#[test]
fn a_gallery_between_two_fronts_has_walls_of_the_same_size() {
    let plan = plan::load();
    for view in [None, Some(View::terraces())] {
        let lift = |id: &str| view.as_ref().map_or(0.0, |view| view.town_lift(id));
        let ground = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
        let galleries = standing(&plan, &ground, &lift);
        let dressed = galleries.iter().filter(|g| fronts::walls_the_way(g.homes));
        assert_eq!(dressed.count(), 11);
        let ways = fronts::ways(view.as_ref());
        assert_eq!(ways.len(), 11);
        for (homes, corners) in ways {
            let mut between = galleries.iter();
            let gallery = between.find(|g| g.homes.iter().all(|home| homes.contains(home)));
            let gallery = gallery.expect("a gallery between them");
            let pieces = gallery.deck(&lift).pieces();
            let limits = |piece: &Piece, at: f32| {
                let [from, to] = piece.along;
                piece.y.map(|y| y + piece.climb * (at - from) / (to - from))
            };
            let hood = pieces
                .iter()
                .find(|piece| piece.part == Part::Roof)
                .unwrap();
            let walls: Vec<_> = pieces.iter().filter(|p| p.part == Part::Parapet).collect();
            assert_eq!(walls.len(), 2);
            // What is left between a box and what fills it: at the foot, at the head, and on the
            // side of the street.
            for wall in walls {
                let mut left = [f32::MAX; 3];
                for at in &corners {
                    let from = at.xz() - gallery.shifted;
                    let along = from.dot(gallery.across);
                    let out = from.dot(gallery.street_dir) - wall.out;
                    if out.abs() > 1.0 {
                        continue;
                    }
                    assert!(out.abs() < wall.depth * 0.5 + 0.01, "{homes:?} {out}");
                    assert!(
                        (wall.along[0]..=wall.along[1]).contains(&along),
                        "{homes:?}"
                    );
                    let [low, high] = limits(wall, along);
                    let [under, _] = limits(hood, along);
                    // The posts go on up to the hood.
                    assert!((low - 0.01..under + 0.01).contains(&at.y), "{homes:?} {at}");
                    left[0] = left[0].min((at.y - low).abs());
                    left[1] = left[1].min((at.y - high).abs());
                    left[2] = left[2].min(wall.depth * 0.5 - out * wall.out.signum());
                }
                assert!(
                    left.iter().all(|left| left.abs() < 0.02),
                    "{homes:?} {left:?}"
                );
            }
        }
    }
}

/// The walls of a gallery used to be a box with one picture of half-timber drawn out over it, as
/// long as it was. They are framed now, within the same box but for the posts that carry the hood,
/// and no picture on them is drawn out.
#[test]
fn a_gallery_has_framed_walls_and_no_picture_drawn_out_over_them() {
    let plan = plan::load();
    for grade in [LEVEL, HILLS[0]] {
        let hill = Hill::new(grade);
        let ground = |at: Vec2| hill.ground(at);
        let lift = |id: &str| hill.lift(id);
        let (mut all, mut framed) = (0, 0);
        for gallery in standing(&plan, &ground, &lift) {
            let near = plan.buildings.iter().find(|b| b.id == gallery.homes[1]);
            let look = Look::of(near.unwrap());
            for wall in gallery.deck(&lift).pieces() {
                if wall.part != Part::Parapet {
                    continue;
                }
                let mut walls = Walls::default();
                walls.frame(&gallery, &wall, &look);
                framed += 1;
                for (mesh, over) in [(&walls.plaster, 0.0), (&walls.oak, 0.295)] {
                    all += mesh.triangles();
                    let places: Vec<_> = mesh.positions.iter().copied().map(Vec3::from).collect();
                    for at in &places {
                        let from = at.xz() - gallery.shifted;
                        let along = from.dot(gallery.across);
                        let share = (along - wall.along[0]) / (wall.along[1] - wall.along[0]);
                        let y = at.y - wall.climb * share;
                        let out = from.dot(gallery.street_dir) - wall.out;
                        assert!((-0.02..1.02).contains(&share), "{along}");
                        assert!(out.abs() < wall.depth * 0.5 + 0.001, "{out}");
                        assert!(
                            (wall.y[0] - 0.001..wall.y[1] + over + 0.001).contains(&y),
                            "{y} {:?}",
                            wall.y
                        );
                    }
                    // As much of the picture to a metre in every direction.
                    for corner in mesh.indices.chunks_exact(3) {
                        let [a, b, c] = [0, 1, 2].map(|k| corner[k] as usize);
                        for (one, other) in [(a, b), (b, c), (c, a)] {
                            let metres = places[one].distance(places[other]);
                            let picture = [one, other].map(|k| Vec2::from(mesh.uvs[k]));
                            let picture = picture[0].distance(picture[1]) * 3.5;
                            assert!(
                                (picture - metres).abs() < metres * 0.01 + 0.002,
                                "{picture} on {metres} m"
                            );
                        }
                        let [a, b, c] = [a, b, c].map(|k| places[k]);
                        let normal = Vec3::from(mesh.normals[corner[0] as usize]);
                        assert!((b - a).cross(c - a).dot(normal) >= 0.0);
                    }
                }
            }
        }
        println!("TODO_GALLERIES walls={framed} triangles={all}");
        assert!(framed > 30 && all < 10_000, "{framed} {all}");
    }
}

/// Every gallery over a street is kept. One inside a house that the hill has
/// risen round is left out, with the corner that would stick out of the wall.
#[test]
fn only_a_gallery_inside_its_own_house_is_left_out() {
    let plan = plan::load();
    let galleries = plan_galleries(&plan);
    for gallery in &galleries {
        assert!(gallery.headroom(&|_| 0.0, &|_| 0.0) > 4.4);
    }
    for grade in HILLS {
        let hill = Hill::new(grade);
        for gallery in galleries.iter().filter(|g| g.homes[0] != g.homes[1]) {
            let room = gallery.headroom(&|at| hill.ground(at), &|id| hill.lift(id));
            assert!(room >= HEADROOM, "{:?} {room}", gallery.homes);
        }
    }
    // The ground stands 3 m up the wall of Saint Maren's where they are.
    let inside: Vec<_> = galleries
        .iter()
        .filter(|gallery| gallery.homes == ["named_saint_marens"; 2])
        .collect();
    assert_eq!(inside.len(), 2);
    for gallery in inside {
        assert!(gallery.headroom(&|_| 3.0, &|_| 0.0) < HEADROOM);
    }
}

/// They used to lie unseen inside the solid blocks of the Old Sluice and Saint Maren's. All
/// the others are built as before.
#[test]
fn no_gallery_lies_across_the_gate_at_the_end_of_the_cut_or_over_the_graves() {
    let plan = plan::load();
    let within = |galleries: &[GallerySpan], house: &str| {
        let inside = |gallery: &&GallerySpan| gallery.homes == [house; 2];
        galleries.iter().filter(inside).count()
    };
    let planned = plan_galleries(&plan);
    let built = standing(&plan, &|_| 0.0, &|_| 0.0);
    let mut left = 0;
    for house in [sluice::HOUSE, maren::CHURCH] {
        let out = within(&planned, house);
        assert!(out > 0, "the plan has none in {house} any more");
        assert_eq!(within(&built, house), 0);
        left += out;
    }
    assert_eq!(built.len(), planned.len() - left);
}

/// The floor is walked from one house to the other: no gap, no step higher
/// than a stair's, each end at the height of its own house, and headroom all
/// the way. From the street the gallery is one straight piece, and no step
/// comes out under it.
#[test]
fn every_gallery_joins_its_two_houses_with_steps_and_headroom() {
    let plan = plan::load();
    let mut stepped = 0;
    let mut hidden = f32::INFINITY;
    for grade in HILLS {
        let hill = Hill::new(grade);
        for gallery in plan_galleries(&plan) {
            let id = gallery.homes;
            let pieces = gallery.deck(&|id| hill.lift(id)).pieces();
            let mut walk: Vec<_> = pieces
                .iter()
                .filter(|piece| matches!(piece.part, Part::Floor | Part::Step))
                .filter(|piece| piece.climb == 0.0)
                .collect();
            walk.sort_by(|a, b| a.along[0].total_cmp(&b.along[0]));
            let half = gallery.span * 0.5;
            assert!(close(walk[0].along[0], -half), "{id:?}");
            assert!(close(walk[walk.len() - 1].along[1], half), "{id:?}");
            for pair in walk.windows(2) {
                assert!(close(pair[0].along[1], pair[1].along[0]), "{id:?}");
                let rise = (pair[1].y[1] - pair[0].y[1]).abs();
                assert!((0.05..=0.181).contains(&rise), "{id:?} {rise}");
            }
            let [far, near] = id.map(|id| hill.lift(id) + 4.68);
            let ends = [walk[walk.len() - 1], walk[0]].map(|piece| piece.y[1]);
            let off = if walk.len() == 1 { 0.126 } else { 0.001 };
            for (end, house) in ends.into_iter().zip([far, near]) {
                assert!((end - house).abs() < off, "{id:?} {end} {house}");
            }
            stepped += usize::from(walk.len() > 1);

            // The height of a piece at a place along it, over its lower limit there.
            let limits = |piece: &Piece, at: f32| {
                let [from, to] = piece.along;
                piece.y.map(|y| y + piece.climb * (at - from) / (to - from))
            };
            for piece in pieces.iter().filter(|piece| piece.part != Part::Step) {
                assert!(piece.along[0] <= -half && piece.along[1] >= half, "{id:?}");
                let slope = piece.climb / (piece.along[1] - piece.along[0]);
                let wanted = if walk.len() == 1 {
                    0.0
                } else {
                    (far - near) / gallery.span
                };
                assert!(close(slope, wanted), "{id:?} {piece:?}");
            }
            for floor in pieces.iter().filter(|piece| piece.part == Part::Floor) {
                for step in pieces.iter().filter(|piece| piece.part == Part::Step) {
                    for at in step.along {
                        let [under, top] = limits(floor, at);
                        hidden = hidden.min(step.y[0] - under);
                        assert!(top < step.y[1], "{id:?} the floor covers {step:?}");
                    }
                }
            }

            for step in 0..200 {
                let at = -half + gallery.span * (step as f32 + 0.5) / 200.0;
                let covers = |along: [f32; 2]| along[0] < at && at < along[1];
                let top = walk
                    .iter()
                    .filter(|piece| covers(piece.along))
                    .map(|piece| piece.y[1])
                    .fold(f32::NEG_INFINITY, f32::max);
                let under = pieces
                    .iter()
                    .filter(|piece| piece.part == Part::Roof && covers(piece.along))
                    .map(|piece| limits(piece, at)[0])
                    .fold(f32::INFINITY, f32::min);
                assert!((2.05..4.5).contains(&(under - top)), "{id:?} at {at}");
            }
        }
    }
    assert!(stepped > 12, "only {stepped} galleries needed steps");
    // The floor hides the lowest corner of every step, and by so little that a
    // step one riser lower would show.
    assert!((0.0..0.18).contains(&hidden), "{hidden}");
}

/// The walls and the floor of a gallery used to cover windows, whose frames and shutters came
/// out through them. One right above the hood is half hidden from the street.
#[test]
fn no_window_opens_into_a_gallery() {
    let plan = plan::load();
    let doors = door_edges();
    let mut hooded = Vec::new();
    for grade in [LEVEL, HILLS[0], HILLS[1], HILLS[2]] {
        let hill = Hill::new(grade);
        let ground = |at: Vec2| hill.ground(at);
        let lift = |id: &str| hill.lift(id);
        let junctions = junctions(&plan, &ground, &lift);
        let (mut before, mut after) = ([0; 2], [0; 2]);
        for gallery in plan_galleries(&plan) {
            let [far, near] = gallery.homes;
            let pieces = gallery.deck(&lift).pieces();
            // Is a place in the wall of a house inside the gallery, or less than 30 cm
            // over its hood?
            let covered = |at: Vec2, y: f32| {
                let along = (at - gallery.shifted).dot(gallery.across);
                let out = (at - gallery.shifted).dot(gallery.street_dir).abs();
                let (mut low, mut high, mut hood) = (f32::INFINITY, f32::NEG_INFINITY, 0.0);
                for piece in &pieces {
                    let [from, to] = piece.along;
                    let climb = piece.climb * (along - from) / (to - from);
                    let [under, top] = piece.y.map(|y| y + climb);
                    match piece.part {
                        Part::Floor | Part::Parapet => {
                            (low, high) = (low.min(under), high.max(top))
                        }
                        Part::Ridge => hood = top,
                        Part::Step | Part::Roof => {}
                    }
                }
                let beside = along.abs() < gallery.span * 0.5;
                [
                    beside && out < 1.25 && low < y && y < high,
                    beside && out < 1.55 && high < y && y < hood + 0.29,
                ]
            };
            for id in [far, near] {
                let house = plan.buildings.iter().find(|b| b.id == id).unwrap();
                let (base, eave) = building_verticals(house);
                let mut openings = plan_facade_openings(house, doors.get(id).copied(), base, eave);
                let hidden = |openings: &[Vec<FacadeOpening>], count: &mut [i32; 2]| {
                    for (edge, row) in openings.iter().enumerate() {
                        let ring = &house.polygon;
                        let ends = [ring[edge], ring[(edge + 1) % ring.len()]];
                        let [a, b] = ends.map(Vec2::from_array);
                        let way = (b - a).normalize();
                        for window in row {
                            let OpeningKind::Window { shutters } = window.kind else {
                                continue;
                            };
                            let half = window.width * if shutters { 1.0 } else { 0.5 };
                            let corner = |x: f32, y: f32| {
                                covered(a + way * (window.along + x), y + hill.lift(id))
                            };
                            let jambs = [-half, half];
                            let feet = jambs.map(|x| corner(x, window.min_y()));
                            let heads = jambs.map(|x| corner(x, window.max_y()));
                            let inside = feet.iter().chain(&heads).any(|[inside, _]| *inside);
                            count[0] += i32::from(inside);
                            count[1] += i32::from(feet.iter().any(|[_, above]| *above));
                        }
                    }
                };
                hidden(&openings, &mut before);
                for junction in junctions.iter().filter(|j| j.house == id) {
                    junction.clear(&mut openings);
                }
                hidden(&openings, &mut after);
            }
        }
        assert!(before[0] > 10, "{grade}: {before:?}");
        assert_eq!(after, [0; 2], "{grade}");
        hooded.push(before[1]);
    }
    // Only a gallery that climbs comes so near the storey above it.
    assert!(
        hooded[0] == 0 && hooded[1..].iter().sum::<i32>() > 0,
        "{hooded:?}"
    );
}

#[test]
fn every_yard_stair_climbs_from_its_own_ground() {
    let plan = plan::load();
    let doors = door_edges();
    let stairs = plan_yard_stairs(&plan, &doors);
    assert_eq!(stairs.len(), 66);
    let level = Flight {
        treads: 11,
        run: 0.36,
        shift: 0.0,
    };
    for stair in &stairs {
        assert_eq!(stair.flight(&|_| 0.0, 0.0), level, "{}", stair.building.id);
    }
    for grade in HILLS {
        let hill = Hill::new(grade);
        for stair in &stairs {
            let id = &stair.building.id;
            let lift = hill.lift(id);
            let flight = stair.flight(&|at| hill.ground(at), lift);
            let (along, y) = flight.tread(flight.treads - 1);
            let first = lift + y - hill.ground(stair.at(along, 0.8));
            assert!((-0.05..=0.2701).contains(&first), "{id} {first}");
            assert!(flight.run > 0.25, "{id} {flight:?}");
            assert!((0.0..=stair.room).contains(&flight.shift), "{id}");
            assert!(along > 0.5, "{id} starts past the corner of its house");
            // The handrail does not end in the air.
            let [low, high] = flight.stringers().0.map(|end| end.x);
            let posts: Vec<f32> = flight.rail_posts().collect();
            assert!(posts[0] - low < 0.11, "{id} {posts:?}");
            assert!(high - posts[posts.len() - 1] < 0.11, "{id} {posts:?}");
            let gaps = posts.windows(2).map(|pair| pair[1] - pair[0]);
            assert!(gaps.fold(0.0, f32::max) < 1.21, "{id} {posts:?}");
        }
    }
}

/// A yard stair keeps off the door of its own house, but its neighbour's can be round the
/// corner. Nothing of it or of an arcade stands where somebody comes out.
#[test]
fn no_post_or_tread_stands_before_a_street_door_of_the_city() {
    /// Half a body and half a tread, with a hand between them.
    const CLEAR_M: f32 = 0.352 + 0.19 + 0.10;
    let (plan, doors) = (plan::load(), door_edges());
    let town = View::town(Profile::City, false);
    let ground = |at: Vec2| town.ground(at);
    let lift = |id: &str| town.town_lift(id);
    let stops: Vec<Vec2> = NAV
        .doors()
        .iter()
        .map(|door| NAV.node_xz(door.node).map(|v| v as f32).into())
        .collect();
    let nearest = |at: Vec2| {
        let far = stops.iter().map(|stop| (at - stop).abs().max_element());
        far.fold(f32::INFINITY, f32::min)
    };
    let mut least = [f32::INFINITY; 2];
    for stair in plan_yard_stairs(&plan, &doors) {
        let flight = stair.flight(&ground, lift(&stair.building.id));
        let treads = (0..flight.treads).flat_map(|down| {
            let (along, _) = flight.tread(down);
            [0.1, 0.8, 1.5].map(|out| stair.at(along, out))
        });
        let feet = treads.chain(stair.posts(&ground, flight.shift));
        least[0] = feet.map(nearest).fold(least[0], f32::min);
    }
    for [foot, _] in square_arcades(&plan, &doors, &ground, &lift).posts {
        least[1] = least[1].min(nearest(foot.xz()));
    }
    eprintln!(
        "T2B_DOORS stairs and posts {:.3}, arcades {:.3}",
        least[0], least[1]
    );
    assert!(least.iter().all(|&far| far > CLEAR_M), "{least:?}");
    // The measure sees them: neither is far off.
    assert!(least.iter().all(|&far| far < 4.0), "{least:?}");
}

/// Under the three bridges and the malt house people walk on the street. The fascia boards
/// hang below the shell there, and the lanterns lower still.
#[test]
fn everybody_walks_upright_under_the_bridges_of_the_city() {
    const BODY_M: f32 = 1.804;
    /// The iron under a lantern, from the shell.
    const LANTERN_M: f32 = 0.78 + 0.13 + 0.025;
    let plan = plan::load();
    let town = View::town(Profile::City, false);
    let over_a_street =
        |b: &&plan::Building| building_verticals(b).0 > 0.1 && b.id != "named_copp_shop";
    let mut rooms = Vec::new();
    for bridge in plan.buildings.iter().filter(over_a_street) {
        let shell = town.town_lift(&bridge.id) + building_verticals(bridge).0;
        let corners = bridge.polygon.iter().map(|&p| Vec2::from_array(p));
        let low = corners.clone().fold(Vec2::INFINITY, Vec2::min);
        let size = corners.fold(Vec2::NEG_INFINITY, Vec2::max) - low;
        let (mut asked, mut least) = (0, f32::INFINITY);
        for i in 0..=(size.x * 2.0) as usize {
            for j in 0..=(size.y * 2.0) as usize {
                let at = low + Vec2::new(i as f32, j as f32) * 0.5;
                if !point_in_polygon(at, &bridge.polygon) {
                    continue;
                }
                if let Some(street) = town.height(at) {
                    asked += 1;
                    least = least.min(shell - LANTERN_M - street);
                }
            }
        }
        assert!(asked > 500, "{} {asked}", bridge.id);
        rooms.push((least, bridge.id.as_str()));
    }
    eprintln!("T2B_BRIDGES {rooms:.3?}");
    assert_eq!(rooms.len(), 4);
    assert!(rooms.iter().all(|&(least, _)| least > BODY_M), "{rooms:?}");
}

/// A flight on a wall with no room to spare gets shorter treads, and one on
/// high ground loses its lowest ones.
#[test]
fn a_flight_fits_the_fall_of_its_yard() {
    let low = Flight::fit(|_| -1.0, 1.8);
    assert_eq!((low.treads, low.run), (15, 0.36));
    assert!(close(low.shift, 1.44));
    let tight = Flight::fit(|_| -1.0, 0.0);
    assert_eq!((tight.treads, tight.shift), (15, 0.0));
    assert!(close(tight.run, 3.6 / 14.0));
    let high = Flight::fit(|_| 0.8, 1.8);
    assert_eq!((high.treads, high.run, high.shift), (8, 0.36, 0.0));
}

/// The stringers hide every tread from below, on level ground too, and they end in the ground
/// even where the first step is high.
#[test]
fn the_stringers_hide_every_tread_from_below() {
    for fall in -20..=12 {
        for room in [0.0, 0.9, 1.8] {
            let flight = Flight::fit(|_| fall as f32 * 0.1, room);
            let (ends, _) = flight.stringers();
            let out = flight.sticks_out(ends);
            assert!(out <= 0.0, "{flight:?} {out}");
            let [foot, _] = ends;
            let (_, first) = flight.tread(flight.treads - 1);
            assert!(foot.y - STRINGER < first - RISE, "{flight:?} {foot}");
        }
    }
    // Control: the level city used to have stringers that climbed less steeply than the treads.
    let level = Flight::fit(|_| 0.0, 1.8);
    let gentle = [Vec2::new(0.40, 0.12), Vec2::new(4.60, 3.11)];
    assert!(level.sticks_out(gentle) > 0.1);
}

/// A terrace wall can run under the edge of a landing. Its posts then stand on this side.
#[test]
fn no_post_of_a_landing_stands_in_a_terrace_wall() {
    /// Half a wall and half a post.
    const CLEAR_M: f32 = 0.25 + 0.07;
    let town = View::town(Profile::City, false);
    let ground = |at: Vec2| town.ground(at);
    let ways = walls().iter().flat_map(|line| line.windows(2));
    let ways: Vec<[Vec2; 2]> = ways
        .map(|way| [way[0], way[1]].map(|[x, z]| Vec2::new(x as f32, z as f32)))
        .collect();
    let in_a_wall = |foot: Vec2| {
        let mut ways = ways.iter();
        ways.any(|&[a, b]| segment_distance_squared(foot, a, b) < CLEAR_M * CLEAR_M)
    };
    let (mut before, mut wrong) = (0, Vec::new());
    for stair in plan_yard_stairs(&plan::load(), &door_edges()) {
        let id = stair.building.id.clone();
        let shift = stair.flight(&ground, town.town_lift(&id)).shift;
        let usual = POSTS.map(|along| stair.at(along + shift, POSTS_OUT));
        before += usual.into_iter().filter(|&foot| in_a_wall(foot)).count();
        let posts = stair.posts(&ground, shift).into_iter();
        wrong.extend(
            posts
                .filter(|&foot| in_a_wall(foot))
                .map(|foot| (id.clone(), foot)),
        );
    }
    eprintln!("T2B_POSTS before={before} wrong={}", wrong.len());
    assert!(before > 0, "no post meets a wall");
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn every_arcade_post_reaches_from_the_ground_to_a_level_beam() {
    let plan = plan::load();
    let doors = door_edges();
    let level = square_arcades(&plan, &doors, &|_| 0.0, &|_| 0.0).posts;
    assert!(level.iter().all(|[foot, head]| {
        close(foot.y, -SUNK) && close(head.y, 3.24) && foot.xz() == head.xz()
    }));
    for grade in HILLS {
        let hill = Hill::new(grade);
        let posts = square_arcades(&plan, &doors, &|at| hill.ground(at), &|id| hill.lift(id)).posts;
        assert_eq!(posts.len(), level.len());
        let heads: std::collections::BTreeSet<_> =
            posts.iter().map(|[_, head]| head.y.to_bits()).collect();
        assert!(heads.len() <= 7, "one height for each house on a square");
        for [foot, head] in posts {
            assert!(foot.y <= hill.ground(foot.xz()) - SUNK);
            assert!(head.y > foot.y);
        }
    }
}

#[test]
fn every_load_hangs_clear_of_the_street_under_it() {
    let plan = plan::load();
    let doors = door_edges();
    let level = plan_gantries(&plan, &doors, &|_| 0.0, &|_| 0.0);
    assert!(level.iter().all(|gantry| gantry.bottom_y > 3.59));
    for grade in HILLS {
        let hill = Hill::new(grade);
        let gantries = plan_gantries(&plan, &doors, &|at| hill.ground(at), &|id| hill.lift(id));
        assert_eq!(gantries.len(), level.len());
        for (gantry, was) in gantries.iter().zip(&level) {
            assert_eq!(gantry.hang, was.hang);
            let clear = gantry.bottom_y - hill.ground(gantry.hang);
            let rope = gantry.beam_y - gantry.bottom_y;
            assert!(rope > 1.699, "{rope}");
            // As high over the street as before, unless the beam is too low
            // for it. Then the rope is as short as a load allows.
            assert!(close(clear, was.bottom_y) || close(rope, 1.7), "{clear}");
        }
    }
}

#[test]
fn every_bridge_pier_stands_on_the_ground_and_carries_its_shell() {
    let plan = plan::load();
    for pier in piers(&plan, &|_| 0.0, &|_| 0.0) {
        assert!(close(pier.center.y + pier.size.y * 0.5, 4.2));
        assert!(close(pier.center.y - pier.size.y * 0.5, -SUNK));
    }
    for grade in HILLS {
        let hill = Hill::new(grade);
        let piers = piers(&plan, &|at| hill.ground(at), &|id| hill.lift(id));
        assert_eq!(piers.len(), 8);
        for pier in piers {
            assert!(pier.center.y - pier.size.y * 0.5 < hill.ground(pier.center.xz()));
        }
    }
}

#[test]
fn a_doorstep_follows_the_ground_across_its_mouth() {
    let end = Vec2::new(5.0, 7.0);
    let level = doorstep(end, Vec2::X, 6.0, &|_| 0.0);
    assert_eq!(level, [(end, 0.09, 6.0)]);
    let ground = |at: Vec2| at.x * 0.03;
    let slabs = doorstep(end, Vec2::X, 12.9, &ground);
    assert_eq!(slabs.len(), 20);
    assert!(close(slabs[0].0.x - slabs[0].2, -7.9));
    assert!(close(slabs[19].0.x + slabs[19].2, 17.9));
    for (middle, top, half) in &slabs {
        assert!(close(top - ground(*middle), 0.09) && *half <= 0.65);
    }
    for pair in slabs.windows(2) {
        assert!(close(pair[0].0.x + pair[0].2, pair[1].0.x - pair[1].2));
    }
}

#[test]
fn the_ropewalk_lines_run_from_post_to_post() {
    for grade in [LEVEL, HILLS[0], HILLS[2]] {
        let ground = |at: Vec2| grade.dot(at);
        let posts = ropewalk::posts(&ground);
        assert_eq!(posts.len(), 6);
        let line = ropewalk::line(-182.25, &posts);
        for (pair, post) in line.windows(2).zip(&posts[1..]) {
            assert!(pair[0][1].distance(pair[1][0]) < 0.001);
            assert!(close(pair[0][1].y, post.y + 1.9));
        }
        let ends = [line[0][0], line[4][1]];
        if grade == LEVEL {
            assert!(close(ends[0].z, 161.7) && close(ends[1].z, 202.3));
            assert!(ends.iter().all(|end| close(end.y, 1.9)));
        }
    }
}
