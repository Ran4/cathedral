use super::*;
use crate::{
    city::{coswald::tests::cities, plan},
    ground::Ground,
};

/// From where to where the leaf of a stair reaches, from its hinge.
pub(in crate::city) fn leaf() -> [Vec3; 2] {
    let parts = parts(true);
    let leaf = parts.iter().find(|part| part.of == Of::Leaf).expect("the leaf");
    corners(leaf).fold([Vec3::MAX, Vec3::MIN], |[low, high], at| [low.min(at), high.max(at)])
}

fn corners(part: &Part) -> impl Iterator<Item = Vec3> {
    let meshes = part.hall.batches.iter();
    meshes.flat_map(|batch| &batch.mesh.positions).map(|&at| Vec3::from(at))
}

#[test]
fn the_measures_are_those_of_the_form() {
    let parts = parts(true);
    let rooms: Vec<u32> = parts
        .iter()
        .filter_map(|part| match part.of {
            Of::Room(number) => Some(number),
            _ => None,
        })
        .collect();
    assert_eq!(rooms, TOWERS);
    for part in &parts {
        for door in &part.doors {
            assert!((door.sill.distance(part.hall.place) - FRONT_M).abs() < 0.001);
            assert!(STRETCH.iter().any(|[side, _]| *side == door.side));
        }
        let flags = part.hall.batches.iter().filter(|batch| batch.name == "paving");
        let high = flags.flat_map(|batch| &batch.mesh.positions).map(|at| at[1]).fold(f32::MIN, f32::max);
        match part.of {
            Of::Walk(_) => assert!((high - DECK_M).abs() < 0.002, "{}: {high}", part.hall.house),
            Of::Room(_) => assert!((high - DECK_M - 0.03).abs() < 0.002, "{}: {high}", part.hall.house),
            Of::Leaf => assert_eq!(high, f32::MIN),
        }
    }
    let sides = parts.iter().filter(|part| matches!(part.of, Of::Walk(_))).count();
    println!("WALL_WALK parts={} walks={sides}", parts.len());
}

/// The stairs end at the height of the walk, where there is a gap in the rail, and no place on the way is without a floor.
#[test]
fn there_is_a_floor_all_the_way() {
    for (which, view, _) in &cities() {
        let masonry = wall_stone::masonry(&plan::load(), view.as_ref());
        let line = Line::of(&masonry);
        let mut world = CollisionWorld::default();
        add_solids(&mut world, &masonry);
        let climbs = works::climbs(view.as_ref());
        assert_eq!(climbs.len(), 2);
        for climb in &climbs {
            let crown = line.along(1, climb.way[4]) + DECK_M;
            assert!((crown - climb.high).abs() < 0.06, "{which:?}: {crown} {}", climb.high);
            for share in [0.0, 0.3, 0.6, 1.0] {
                let at = climb.way[4] + (climb.way[3] - climb.way[4]).normalize() * share * 0.3;
                let down = world.nearest_ray_hit(Vec3::new(at.x, crown + 1.5, at.y), Vec3::NEG_Y, 3.0);
                assert!(down.is_none_or(|down| (down - 1.5).abs() < 0.06), "{which:?}: {down:?}");
            }
        }
        let parts = parts(false);
        let mut asked = 0;
        let mut worst: f32 = 0.0;
        for bay in bays(&masonry) {
            for i in 0..(bay.long / 0.25) as usize {
                let u = (i as f32 + 0.5) * 0.25;
                for v in [-0.6, -0.35, 0.0, 0.35, 0.6] {
                    let at = bay.at(u, v);
                    let room = parts.iter().any(|part| {
                        matches!(part.of, Of::Room(_)) && part.hall.place.distance(at) < FRONT_M
                    });
                    // In a room there can be a bed, and under the roof in the corner panels of boards lie on one side.
                    if room && v.abs() > 0.5 || bay.side == 2 && v > 0.3 {
                        continue;
                    }
                    let deck = bay.line(u) + DECK_M;
                    // Under the lowest vault.
                    let down = world.nearest_ray_hit(Vec3::new(at.x, deck + 1.7, at.y), Vec3::NEG_Y, 4.0);
                    let down = down.unwrap_or(f32::MAX) - 1.7;
                    asked += 1;
                    if !room {
                        worst = worst.max(down.abs());
                    }
                    assert!(down.abs() < if room { 0.4 } else { 0.06 }, "{which:?}: side {}, {u} {v}: {down}", bay.side);
                }
            }
        }
        println!("{which:?}: {asked} places, {worst:.3} at most");
        assert!(asked > 10_000, "{asked}");
    }
}

/// What the walk costs the renderer.
#[test]
fn it_is_few_meshes() {
    let mut meshes = 0;
    let mut faces = 0;
    for part in parts(true) {
        let own = wall_stone::in_one_stone(part.hall.batches);
        meshes += own.len() * if part.of == Of::Leaf { 2 } else { 1 };
        faces += own.iter().map(|batch| batch.mesh.indices.len() / 3).sum::<usize>();
    }
    println!("WALL_WALK meshes={meshes} triangles={faces}");
    assert!(meshes <= 100 && faces < 45_000, "{meshes} {faces}");
}

/// Whoever of the city walks up there has the floor under their soles all the way, in the street, on the stairs, along the
/// wall and through the towers, and nothing stands where they go.
#[test]
fn the_guard_has_a_floor_and_room_all_the_way() {
    use cathedral_sim::{
        WALK_Y,
        rooms::{ROOMS_JSON, Rooms},
    };
    let rooms = Rooms::parse(ROOMS_JSON).unwrap();
    for (which, view, _) in &cities() {
        let masonry = wall_stone::masonry(&plan::load(), view.as_ref());
        let mut world = CollisionWorld::default();
        add_solids(&mut world, &masonry);
        works::stand(&mut world, view.as_ref());
        let ground = view.as_ref().map_or_else(Ground::default, |view| {
            Ground::on(view.feet()).with_slopes(slopes(view, &masonry))
        });
        let mut asked = 0;
        let mut worst = [0.0_f32; 2];
        for &(a, b) in &rooms.edges {
            let [from, to] = [a, b].map(|node| &rooms.nodes[node]);
            if !from.is_on_the_wall() {
                continue;
            }
            assert!(to.is_on_the_wall() && from.at.distance(to.at) < 12.0, "{} - {}", from.id, to.id);
            let count = (from.at.distance(to.at) / 0.2).ceil() as i32;
            for i in 0..=count {
                let level = from.at + (to.at - from.at) * (f64::from(i) / f64::from(count));
                let body = ground.raise(level).as_vec3();
                let soles = body.y - WALK_Y as f32;
                let down = world.nearest_ray_hit(body + Vec3::Y * 0.5, Vec3::NEG_Y, 3.0);
                let floor = down.map_or(f32::MIN, |down| body.y + 0.5 - down).max(ground.y(body.xz()));
                let of_stairs = from.id.contains("stone") || from.id.contains("sleeper");
                let off = soles - floor;
                worst[usize::from(of_stairs)] = worst[usize::from(of_stairs)].max(off.abs());
                let most = if of_stairs { 0.2 } else { 0.08 };
                assert!(off.abs() < most, "{which:?}: {} - {} at {body}: {off}", from.id, to.id);
                for turn in 0..8 {
                    let way = Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4);
                    for high in [0.35, 0.9, 1.6] {
                        let eye = Vec3::new(body.x, soles + high, body.z);
                        let near = world.nearest_ray_hit(eye, Vec3::new(way.x, 0.0, way.y), 0.27);
                        // The treads before one's feet.
                        let tread = of_stairs && high < 0.5;
                        assert!(near.is_none() || tread, "{which:?}: {} - {} at {eye}, {way}", from.id, to.id);
                    }
                }
                let back = ground.lower(ground.raise(level));
                assert!((back.y - level.y).abs() < 0.01, "{which:?}: {level:?} {back:?}");
                asked += 1;
            }
        }
        println!("{which:?}: {asked} places, {worst:?} off at most");
        assert!(asked > 4_000, "{asked}");
    }
}

/// The rain ends on the walk, and who is in a tower, in its porch or under the roof in the corner is dry.
#[test]
fn it_rains_on_the_walk_and_not_in_the_towers() {
    use crate::weather::{CoverMaterial, PrecipitationOcclusionMap};
    for (which, view, _) in &cities() {
        let masonry = wall_stone::masonry(&plan::load(), view.as_ref());
        let ground = view.as_ref().map_or_else(Ground::default, |view| {
            Ground::on(view.feet()).with_slopes(slopes(view, &masonry))
        });
        let map = PrecipitationOcclusionMap::of(*which, ground.clone());
        let parts = parts(false);
        let corners: Vec<Vec2> = plan::load().wall_polygon_xz.into_iter().map(Vec2::from).collect();
        let [mut wet, mut dry, mut shade] = [0; 3];
        for bay in bays(&masonry) {
            for i in 0..(bay.long * 2.0) as usize {
                let u = (i as f32 + 0.5) * 0.5;
                for v in [-1.1, 0.0, 1.1] {
                    let at = bay.at(u, v);
                    let deck = bay.line(u) + DECK_M;
                    let eye = Vec3::new(at.x, deck + 1.6, at.y);
                    let sample = map.sample(at.x, at.y);
                    let rooms = parts.iter().filter(|part| matches!(part.of, Of::Room(_)));
                    let far = rooms.map(|part| part.hall.place.distance(at)).fold(f32::MAX, f32::min);
                    // Not right at a door.
                    if (far - FRONT_M).abs() < 0.3 {
                        continue;
                    }
                    let tower = far < FRONT_M;
                    let roof = bay.side == 2 && (11.0..80.0).contains(&corners[2].distance(at));
                    if tower {
                        assert!(map.is_sheltered(eye) && map.is_in_deep_shade(eye), "{which:?}: {eye} {sample:?}");
                        assert!(!map.is_indoors(eye));
                        shade += 1;
                    } else if bay.side != 2 {
                        assert!(!map.is_sheltered(eye) && !map.is_in_deep_shade(eye), "{which:?}: {eye} {sample:?}");
                        assert_eq!(sample.material, CoverMaterial::Stone, "{which:?}: {eye}");
                        assert!((sample.impact_y - deck).abs() < 0.06, "{which:?}: {eye} {sample:?}");
                        assert!(rain::in_the_wind(ground.level(eye)), "{which:?}: {eye}");
                        wet += 1;
                    } else if roof {
                        assert!(map.is_sheltered(eye), "{which:?}: {eye} {sample:?}");
                        dry += 1;
                    }
                    // Down in the street beside it, it rains as before.
                    let street = bay.at(u, if v < 0.0 { -2.6 } else { 2.6 });
                    if far > 12.0 && bay.side != 2 && corners.iter().all(|corner| corner.distance(at) > 12.0) {
                        assert!(map.sample(street.x, street.y).material != CoverMaterial::Stone, "{which:?}: {street}");
                    }
                }
            }
        }
        println!("{which:?}: wet {wet}, under the roof {dry}, in the towers {shade}");
        assert!(wet > 3_000 && dry > 200 && shade > 500, "{wet} {dry} {shade}");
    }
}
