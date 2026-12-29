use super::*;
use crate::{
    city::{plan, point_in_polygon},
    controller::{WALK_BAND_HI, WALK_BAND_LO},
    ground::City,
};
use cathedral_sim::{Office, WorldClock};
use std::collections::VecDeque;

/// Under this nothing may pass the old line of the wall but the grain of the stone. A node of
/// the walking net lies 0.375 m before it, and a body needs 0.352.
const HEAD_M: f32 = 2.5;
const GRAIN_M: f32 = 0.05;
/// Half the breadth of whoever plays.
const BODY_M: f32 = 0.35;
/// How far an officer reaches (`custody::CUSTODY_REACH_M`).
const REACH_M: f32 = 3.0;

fn view(city: City) -> Option<View> {
    (city == City::Terraces).then(View::terraces)
}

fn built(city: City) -> CollisionWorld {
    let mut world = CollisionWorld::default();
    stand(&mut world, view(city).as_ref());
    world
}

#[test]
fn the_pack_is_whole_and_every_face_looks_the_way_it_is_lit() {
    let pack = pack();
    let names: Vec<_> = pack.batches.iter().map(|batch| batch.name).collect();
    let wanted = [
        "rough", "cut", "wood", "plaster", "tile", "slate", "iron", "cloth", "soot", "lime",
        "glow", "flakes",
    ];
    assert_eq!(names, wanted);
    let mut faces = 0;
    for Batch { name, mesh, runs } in &pack.batches {
        let count = mesh.positions.len();
        assert!(count > 0, "{name}");
        for &[first, last, on] in runs {
            assert!(
                first < last && last <= count && on < pack.places.len(),
                "{name}"
            );
        }
        assert_eq!(
            [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()],
            [count; 3]
        );
        let all = mesh
            .positions
            .iter()
            .flatten()
            .chain(mesh.uvs.iter().flatten());
        assert!(
            all.chain(mesh.colors.iter().flatten())
                .all(|v| v.is_finite())
        );
        for face in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let lit: Vec3 = face
                .iter()
                .map(|&k| Vec3::from(mesh.normals[k as usize]))
                .sum();
            let turn = (b - a).cross(c - a);
            assert!(turn.dot(lit) > 0.0, "{name}: a face at {a} looks away");
        }
        faces += mesh.indices.len() / 3;
    }
    // The place may cost a fifth of a millisecond.
    assert!((40_000..110_000).contains(&faces), "{faces} triangles");
}

/// In the lane one sees where the front ends and the back begins, half a metre lower in the city
/// that climbs. The picture of the stone keeps its height over the street, so no course breaks off.
#[test]
fn the_courses_run_on_from_the_front_to_the_back() {
    let Pack {
        mut batches,
        places,
        ..
    } = pack();
    let rough = batches.iter_mut().find(|batch| batch.name == "rough");
    let Batch { name, mesh, runs } = rough.unwrap();
    let run = *runs.iter().find(|run| run[2] == BACK).expect("a back");
    // An upright wall shows the same height of the picture at the same height over the street.
    let course = |mesh: &MeshData| -> Vec<f32> {
        (run[0]..run[1])
            .filter(|&k| mesh.normals[k][1].abs() < 0.05)
            .map(|k| mesh.uvs[k][1] + mesh.positions[k][1] / WALL_M)
            .collect()
    };
    let before = course(mesh);
    assert!(before.len() > 500, "{}", before.len());
    let mut levels = vec![4.0; places.len()];
    levels[BACK] = 3.3;
    lift(name, mesh, runs, &levels);
    let most = |mesh: &MeshData| {
        let after = course(mesh);
        let apart = before.iter().zip(&after).map(|(a, b)| (a - b).abs());
        apart.fold(0.0, f32::max)
    };
    assert!(most(mesh) < 1e-4, "{}", most(mesh));
    // Lifted alone, as it was, it breaks every course by as much as the back stands lower.
    for corner in &mut mesh.positions[run[0]..run[1]] {
        corner[1] += 0.7;
    }
    assert!(most(mesh) > 0.09);
}

/// The first pictures from the game had the relief as a colour. The walls got no sun at noon,
/// and only the upper edge of each stone was lit.
#[test]
fn the_relief_is_read_as_numbers() {
    let mut settings = ImageLoaderSettings::default();
    assert!(settings.is_srgb, "nobody has to say it any more");
    relief(&mut settings);
    assert!(!settings.is_srgb);
}

#[test]
fn the_lantern_is_dark_by_day_and_burns_all_night() {
    let clock = WorldClock::new(86_400.0, Office::HighWick, 2, 0.05);
    let at = |hour: f64| {
        let now = (hour - 12.0) * 3_600.0;
        flame(Some(&WorldClockState {
            present: true,
            fraction: clock.at(now).fraction,
            brightness: clock.brightness(now),
            ..default()
        }))
    };
    for hour in [12.0, 17.0, 17.9, 30.25] {
        assert_eq!(at(hour), 0.0, "{hour}");
    }
    for hour in [19.6, 21.0, 24.0, 28.9] {
        assert_eq!(at(hour), 1.0, "{hour}");
    }
    assert_eq!(flame(None), 0.0);
}

#[test]
fn nothing_low_passes_the_old_line_of_the_wall() {
    let house = plan::load().buildings.into_iter().find(|b| b.id == HOUSE);
    let block = house.expect("the Old Sluice").polygon;
    let low = block
        .iter()
        .fold(Vec2::INFINITY, |low, &p| low.min(p.into()));
    let high = block
        .iter()
        .fold(Vec2::NEG_INFINITY, |high, &p| high.max(p.into()));
    assert_eq!(high.y, PLACE.y);
    let pack = pack();
    for solid in &pack.solids {
        for &[x, z] in &solid.ring {
            let p = PLACE + vec2(x, z);
            assert!(p.cmpge(low).all() && p.cmple(high).all(), "a solid at {p}");
        }
    }
    for Batch { name, mesh, .. } in &pack.batches {
        // No foot stops at a slab that lies so flat on the street.
        let thin = |y: f32| *name == "flakes" && y < 0.065;
        for &[x, y, z] in mesh
            .positions
            .iter()
            .filter(|p| p[1] < HEAD_M && !thin(p[1]))
        {
            let p = PLACE + vec2(x, z);
            let inside = p.cmpge(low - 0.07).all() && p.cmple(high + vec2(0.07, GRAIN_M)).all();
            assert!(inside, "{name} at {p}, {y} m up");
        }
    }
}

/// The low corners of the front that no solid stops anybody at.
fn loose(pack: &Pack) -> Vec<(&'static str, Vec3)> {
    const SKIN_M: f32 = 0.12;
    let near = |ring: &[[f32; 2]], at: Vec2| {
        point_in_polygon(at, ring)
            || ring
                .iter()
                .zip(ring.iter().cycle().skip(1))
                .any(|(&a, &b)| {
                    let (a, b) = (Vec2::from(a), Vec2::from(b));
                    let share = ((at - a).dot(b - a) / a.distance_squared(b)).clamp(0.0, 1.0);
                    at.distance(a.lerp(b, share)) < SKIN_M
                })
    };
    let mut loose = Vec::new();
    for Batch { name, mesh, .. } in &pack.batches {
        for &corner in &mesh.positions {
            let at = Vec3::from(corner);
            if (0.35..HEAD_M - 0.1).contains(&at.y)
                && at.z > -3.2
                && !pack
                    .solids
                    .iter()
                    .any(|solid| at.y < solid.high + SKIN_M && near(&solid.ring, at.xz()))
            {
                loose.push((*name, at));
            }
        }
    }
    loose
}

#[test]
fn whatever_stands_in_the_corners_is_solid() {
    let mut pack = pack();
    let found = loose(&pack);
    assert!(found.is_empty(), "{found:?}");
    // Without its solid the cart would be only a picture of one.
    let cart = vec2(-8.05, -0.8);
    pack.solids
        .retain(|solid| !point_in_polygon(cart, &solid.ring));
    assert!(loose(&pack).iter().any(|(name, _)| *name == "cloth"));
}

/// Where a body has room in the corners and right before them, and which of it can be walked
/// to from the Cut.
struct Room {
    free: Vec<bool>,
    reached: Vec<bool>,
}

impl Room {
    const STEP_M: f32 = 0.1;
    const SIZE: [usize; 2] = [520, 55];

    fn at(i: usize, j: usize) -> Vec2 {
        PLACE + vec2(-26.0, -4.0) + vec2(i as f32, j as f32) * Self::STEP_M
    }

    fn new(world: &CollisionWorld, floor: impl Fn(Vec2) -> f32) -> Self {
        let solids = world.solids();
        let blocked = |at: Vec2| {
            let foot = floor(at);
            solids.iter().any(|(ring, low, high)| {
                *high > foot + WALK_BAND_LO + 0.22 && *low < foot + WALK_BAND_HI && meets(ring, at)
            })
        };
        let [wide, deep] = Self::SIZE;
        let cells = (0..wide).flat_map(|i| (0..deep).map(move |j| Self::at(i, j)));
        let free: Vec<bool> = cells.map(|at| !blocked(at)).collect();
        // From the middle of the street, a step before the gate.
        let start = 260 * deep + 52;
        assert!(free[start]);
        let mut reached = vec![false; free.len()];
        reached[start] = true;
        let mut next = VecDeque::from([start]);
        while let Some(cell) = next.pop_front() {
            let (i, j) = (cell / deep, cell % deep);
            let beside = [
                (i > 0).then(|| cell - deep),
                (i + 1 < wide).then(|| cell + deep),
                (j > 0).then(|| cell - 1),
                (j + 1 < deep).then(|| cell + 1),
            ];
            for cell in beside.into_iter().flatten() {
                if free[cell] && !reached[cell] {
                    reached[cell] = true;
                    next.push_back(cell);
                }
            }
        }
        Self { free, reached }
    }

    /// The places behind the old line of the wall.
    fn inside(&self) -> impl Iterator<Item = (Vec2, bool)> {
        let deep = Self::SIZE[1];
        let cells = self.free.iter().zip(&self.reached).enumerate();
        cells
            .filter(|(_, (free, _))| **free)
            .map(move |(cell, (_, reached))| (Self::at(cell / deep, cell % deep), *reached))
            .filter(|(at, _)| at.y < PLACE.y - BODY_M - 0.01 && (at.x - PLACE.x).abs() < 25.0)
    }
}

/// Does a body at a place meet a convex solid? It does unless some side keeps them apart.
fn meets(ring: &[Vec2], at: Vec2) -> bool {
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let across = sides.map(|(a, b)| (*b - *a).perp().normalize());
    across.chain([Vec2::X, Vec2::Y]).all(|way| {
        let reach = BODY_M * (way.x.abs() + way.y.abs());
        let along = ring.iter().map(|p| p.dot(way));
        let (low, high) = along.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
        let middle = at.dot(way);
        middle + reach > low + 1e-4 && middle - reach < high - 1e-4
    })
}

#[test]
fn a_body_walks_into_both_corners_and_out_again_and_no_further() {
    let nav = crate::city::terrain_trial::navigation();
    for city in [City::Level, City::Terraces] {
        let view = view(city);
        let floor = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
        let mut world = built(city);
        let room = Room::new(&world, floor);
        let mut found = [0, 0];
        for (at, reached) in room.inside() {
            assert!(reached, "{city:?}: a pocket without a way out at {at}");
            let corner = OPEN.iter().position(|&[x0, z0, x1, z1]| {
                (x0..=x1).contains(&at.x) && (z0..=z1).contains(&at.y)
            });
            found[corner.unwrap_or_else(|| panic!("{city:?}: {at} is behind the walls"))] += 1;
            // Whoever is wanted is within reach from the street.
            let near = |i: i32, j: i32| {
                let step = vec2(i as f32, j as f32) * 0.25;
                let cell = at + step;
                step.length() <= REACH_M && nav.is_walkable(cell.x.into(), cell.y.into())
            };
            let within = (-12..=12).any(|i| (0..=12).any(|j| near(i, j)));
            assert!(within, "{city:?}: nobody reaches {at} from the street");
        }
        // Some square metres of each.
        let square = 1.0 / (Room::STEP_M * Room::STEP_M);
        assert!(
            found.iter().all(|&cells| cells as f32 > 4.0 * square),
            "{found:?}"
        );

        // A box without a door in the way of the right corner shuts it in.
        world.add_box(
            vec3(PLACE.x + 5.3, -2.0, PLACE.y - 0.3),
            vec3(PLACE.x + 25.0, 6.0, PLACE.y),
        );
        let shut = Room::new(&world, floor);
        assert!(shut.inside().any(|(_, reached)| !reached));
    }
}

#[test]
fn the_floor_of_the_corners_goes_on_from_the_street() {
    let view = View::terraces();
    let ground = |at: Vec2| view.ground(at);
    let slabs = slabs(&ground);
    let mut area = 0.0;
    for ([from, to], top) in &slabs {
        area += (*to - *from).element_product();
        // No corner of a slab is a step that stops a foot, or a hole that catches one.
        for share in [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE] {
            let at = *from + (*to - *from) * share;
            assert!((ground(at) - top).abs() < 0.12, "{top} at {at}");
        }
        for ([other, end], height) in &slabs {
            let touch = from.cmple(*end + 0.01).all() && other.cmple(*to + 0.01).all();
            assert!(
                !touch || (height - top).abs() < 0.2,
                "{top} beside {height}"
            );
        }
    }
    let whole: f32 = OPEN
        .iter()
        .map(|[x0, z0, x1, z1]| (x1 - x0) * (z1 - z0))
        .sum();
    assert!((area - whole).abs() < 0.01);
}

#[test]
fn the_door_stands_in_the_gap_that_the_wall_has_for_it() {
    let house = plan::load().buildings.into_iter().find(|b| b.id == HOUSE);
    let house = house.expect("the Old Sluice");
    let (base, eave) = crate::city::building_verticals(&house);
    let edge = crate::city::door_edges()[HOUSE];
    let mut openings = crate::city::plan_facade_openings(&house, Some(edge), base, eave);
    keep_door(&mut openings);
    let left: Vec<_> = openings.iter().flatten().collect();
    let [door] = left[..] else {
        panic!("{} openings", left.len())
    };
    let [a, b] = [edge, edge + 1].map(|k| Vec2::from(house.polygon[k % 4]));
    let middle = a + (b - a).normalize() * door.along - PLACE;
    let (low, high) = (middle.x - door.width * 0.5, middle.x + door.width * 0.5);
    let pack = pack();
    let walls = &pack.batches[0];
    assert_eq!(walls.name, "rough");
    // No wall lies across it, and there is one right beside it and over it.
    let covers = |x: f32, y: f32| {
        walls.mesh.indices.chunks_exact(3).any(|face| {
            let ring = [0, 1, 2].map(|k| walls.mesh.positions[face[k] as usize]);
            ring.iter().all(|p| (p[2] - middle.y).abs() < 0.06)
                && point_in_polygon(vec2(x, y), &ring.map(|p| [p[0], p[1]]))
        })
    };
    for i in 1..8 {
        let x = low + (high - low) * i as f32 / 8.0;
        assert!(
            (1..12).all(|k| !covers(x, 0.203 * k as f32)),
            "a wall at {x}"
        );
        assert!(covers(x, door.max_y() + 0.31));
    }
    assert!(covers(low - 0.31, 1.21) && covers(high + 0.29, 1.21));
}
