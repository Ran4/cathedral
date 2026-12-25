use super::*;
use crate::{
    city::{
        CHAMBER, WallKind, add_building_roof, building_verticals, cut_margin_profile, door_edges,
        footings::Foot, gator, jetty_bands, plan, plan_facade_openings, shop_signs, wall_kind,
    },
    controller::WALK_BAND_HI,
};
use std::collections::BTreeSet;

/// What people have over their heads on the banks, and the carts under a load on the street.
const CLEAR_M: f32 = 2.6;
const LOAD_M: f32 = 3.5;
/// The bridge over the way of the carts, and over the banks.
const OVER_CARTS_M: f32 = 5.5;
const OVER_BANKS_M: f32 = 5.0;
/// What lies this near a wall stands in nobody's way.
const FLAT_M: f32 = 0.165;
/// From the middle of the street to the walls, to where the banks begin, and to where the fronts
/// end.
const WALLS_M: f32 = 11.7;
const CARTS_M: f32 = 5.0;
const FRONTS_M: f32 = 8.3;

/// Two roofs can touch.
const HAIR_M: f32 = 0.005;

fn cities() -> [(&'static str, Option<View>); 2] {
    [("level", None), ("terraces", Some(View::terraces()))]
}

/// The corners of a piece in the city, over the floor of the house.
fn corners(front: &Front) -> impl Iterator<Item = Vec3> {
    let all = front.batches.iter().flat_map(|batch| &batch.mesh.positions);
    all.map(|&[x, y, z]| vec3(MIDDLE_X + x, y, z))
}

/// Does the piece go from house to house?
fn crosses(front: &Front) -> bool {
    corners(front).any(|at| front.along_and_out(at.xz())[1] > WALLS_M)
}

fn house<'a>(plan: &'a CityPlan, front: &Front) -> &'a Building {
    let mut houses = plan.buildings.iter();
    houses.find(|house| house.id == front.house).unwrap()
}

/// The least that is free under the fronts of a city, over the ground that somebody stands on: by
/// the walls, under the loads, and under the bridge over the carts and over the banks.
fn free(trial: Option<&View>, ground: &dyn Fn(Vec2) -> f32) -> [f32; 4] {
    let mut free = [f32::MAX; 4];
    for front in pack::fronts(PACK) {
        if front.cities & city(trial) == 0 {
            continue;
        }
        let lift = trial.map_or(0.0, |view| view.town_lift(front.house));
        let crosses = crosses(&front);
        for at in corners(&front) {
            let from_the_middle = (at.x - MIDDLE_X).abs();
            if from_the_middle > WALLS_M - FLAT_M {
                continue;
            }
            let kind = match (crosses, from_the_middle) {
                (true, away) if away < CARTS_M => 2,
                (true, away) if away < FRONTS_M => 3,
                (false, away) if away < FRONTS_M => 1,
                _ => 0,
            };
            free[kind] = free[kind].min(at.y + lift - ground(at.xz()));
        }
    }
    free
}

#[test]
fn nothing_hangs_where_anybody_walks_or_drives() {
    const LEAST: [f32; 4] = [CLEAR_M, LOAD_M, OVER_CARTS_M, OVER_BANKS_M];
    const { assert!(CLEAR_M > WALK_BAND_HI) };
    let margin = cut_margin_profile(&plan::load());
    for (city, view) in cities() {
        let ground = |at: Vec2| match &view {
            Some(view) => view.ground(at) + view.bank(at),
            None => margin.ground_lift(at.x, at.y),
        };
        let found = free(view.as_ref(), &ground);
        println!("CUT_FRONTS {city} free={found:?}");
        for (least, found) in LEAST.into_iter().zip(found) {
            assert!(found > least - 0.02, "{city}: {found} and not {least}");
        }
        // Control: with the street half a metre higher all of it hangs too low.
        let raised = free(view.as_ref(), &|at| ground(at) + 0.5);
        // On the level street the bridge has metres to spare.
        assert!(raised[0] < CLEAR_M, "{city}: {raised:?}");
        assert!(view.is_none() || raised[2] < OVER_CARTS_M, "{raised:?}");
    }
}

#[test]
fn every_front_hangs_on_its_house_and_is_no_higher() {
    let plan = plan::load();
    let mut fronted_houses = BTreeSet::new();
    for front in pack::fronts(PACK) {
        let house = house(&plan, &front);
        fronted_houses.insert(front.house);
        let walls = (0..house.polygon.len()).filter(|&edge| on_street(house, edge));
        let walls: Vec<_> = walls.collect();
        assert_eq!(walls.len(), 1, "{}", front.house);
        let [a, b] = [0, 1].map(|k| house.polygon[(walls[0] + k) % house.polygon.len()]);
        assert!(((a[1] + b[1]) * 0.5 - front.middle).abs() < 0.001);
        assert!(((front.face - MIDDLE_X).abs() - WALLS_M).abs() < 0.001);
        let (base, eave) = building_verticals(house);
        assert!(jetty_bands(house, base, eave).is_none());
        if front.cities != LEVEL | TERRACES {
            continue;
        }
        let [mut roof, mut gable] = [MeshData::default(), MeshData::default()];
        let (rise, _) = add_building_roof(&mut roof, &mut gable, &house.polygon, eave);
        // A beam with its load can reach higher, but no wall and no roof.
        let walls = front.batches.iter();
        let walls = walls.filter(|batch| matches!(batch.name, "plaster" | "tile"));
        let high = walls.flat_map(|batch| batch.mesh.positions.iter().map(|at| at[1]));
        let top = high.fold(0.0, f32::max);
        assert!(top < eave + rise + 0.35, "{} is {top} high", front.house);
    }
    assert_eq!(fronted_houses.len(), 26);
    // They stand in two rows.
    let rows = rows();
    assert_eq!([rows[0].len(), rows[1].len()], [12, 14]);
    let all: BTreeSet<_> = rows.into_iter().flatten().collect();
    assert_eq!(all, fronted_houses);
    // A house broader than this on the street has two gables (`scripts/tally/cut.py`).
    const BROAD_M: f32 = 10.3;
    let broad = |id: &str| {
        let house = plan.buildings.iter().find(|house| house.id == id).unwrap();
        let edge = wall(house).unwrap().0;
        let [a, b] = [edge, edge + 1].map(|k| house.polygon[k % house.polygon.len()]);
        Vec2::from_array(a).distance(Vec2::from_array(b)) > BROAD_M
    };
    for id in &all {
        assert_eq!(gables(id), 1 + usize::from(broad(id)), "{id}");
    }
    assert_eq!(all.iter().filter(|id| broad(id)).count(), 13);
}

/// No front goes into the one beside it, on either side of the street.
#[test]
fn neighbours_keep_their_roofs_apart() {
    let plan = plan::load();
    let fronts: Vec<_> = pack::fronts(PACK)
        .into_iter()
        .filter(|front| !crosses(front))
        .collect();
    let mut near = 0;
    for front in &fronts {
        let along = corners(front).map(|at| at.z);
        let (from, to) = along.fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
        for other in fronts.iter().filter(|other| other.house != front.house) {
            if other.face != front.face {
                continue;
            }
            let house = house(&plan, other);
            let ends = house.polygon.iter().map(|corner| corner[1]);
            let (a, b) = ends.fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
            assert!(
                to < a + HAIR_M || b < from + HAIR_M,
                "{} in {}",
                front.house,
                other.house
            );
            let theirs = corners(other).map(|at| at.z);
            let (a, b) = theirs.fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
            assert!(
                to < a + HAIR_M || b < from + HAIR_M,
                "{} meets {}",
                front.house,
                other.house
            );
            near += usize::from((a - to).max(from - b) < 0.5);
        }
    }
    assert!(near > 10, "{near} neighbours");
}

/// How many faces of the walls of a front, or of what is dark in it, lie over a place near a depth.
fn covers(front: &Front, [along, high, out]: [f32; 3]) -> usize {
    let mut count = 0;
    let solid = |batch: &&Batch| matches!(batch.name, "plaster" | "dark");
    for Batch { mesh, .. } in front.batches.iter().filter(solid) {
        for face in mesh.indices.chunks_exact(3) {
            let ring = [0, 1, 2].map(|k| {
                let [x, y, z] = mesh.positions[face[k] as usize];
                let [u, d] = front.along_and_out(vec2(MIDDLE_X + x, z));
                (vec2(u, y), d)
            });
            if ring.iter().any(|(_, d)| (d - out).abs() > 0.3) {
                continue;
            }
            let at = vec2(along, high);
            let side = |k: usize| {
                let (a, b) = (ring[k].0, ring[(k + 1) % 3].0);
                (b - a).perp_dot(at - a)
            };
            let sides = [side(0), side(1), side(2)];
            count += usize::from(sides.iter().all(|s| *s > 0.0) || sides.iter().all(|s| *s < 0.0));
        }
    }
    count
}

#[test]
fn the_street_has_its_windows_in_the_fronts_and_not_behind_them() {
    let plan = plan::load();
    let doors = door_edges();
    let (mut gone, mut set, mut panes, mut walls) = (0, 0, 0, 0);
    for (name, view) in cities() {
        for house in &plan.buildings {
            let (base, eave) = building_verticals(house);
            let before = plan_facade_openings(house, doors.get(&house.id).copied(), base, eave);
            let mut after = before.clone();
            wall_up(house, &mut after, view.as_ref());
            for (edge, (before, after)) in before.iter().zip(&after).enumerate() {
                if !on_street(house, edge) {
                    let whole = before.len() == after.len();
                    assert!(whole, "{name}: {} lost a window", house.id);
                    continue;
                }
                let door = |row: &[FacadeOpening]| {
                    let doors = row.iter().filter(|o| matches!(o.kind, OpeningKind::Door));
                    doors.count()
                };
                assert_eq!(door(before), door(after), "{}", house.id);
                let own = |o: &&FacadeOpening| o.max_y() <= UPSTAIRS_M;
                let kept = after.iter().filter(own).count();
                let mine = of(&house.id).flat_map(|front| &front.panes);
                let mine = mine.filter(|pane| pane[4] == 0.0).count();
                assert_eq!(after.len() - kept, mine, "{}", house.id);
                gone += before.len() - kept;
                set += mine;
            }
        }
    }
    println!("CUT_FRONTS gone={gone} set={set}");
    assert!(gone > 120 && set > 8);
    for front in pack::fronts(PACK) {
        for &[along, foot, width, height, out, _] in &front.panes {
            assert!(foot > 3.0 && width > 0.4 && height > 0.5);
            let middle = [along, foot + height * 0.5, out];
            if out > 0.0 {
                panes += 1;
                assert_eq!(covers(&front, middle), 0, "{} {along}", front.house);
                // Control: beside the window there is a wall.
                let beside = [along + width * 0.5 + 0.1, middle[1], out];
                walls += usize::from(covers(&front, beside) > 0);
            }
        }
    }
    println!("CUT_FRONTS panes={panes} walls={walls}");
    assert!(panes > 150 && walls * 3 > panes * 2, "{panes} {walls}");
}

/// The course of stone under the plaster of a house ends at the frames of its gates and stalls.
#[test]
fn the_course_of_stone_crosses_no_gate_and_no_stall() {
    let plan = plan::load();
    let doors = door_edges();
    let mut found = 0;
    for (name, view) in cities() {
        let view = view.as_ref();
        let ground = |at: Vec2| view.map_or(0.0, |view| view.ground(at));
        for house in &plan.buildings {
            if !fronted(&house.id) || wall_kind(&house.material) != WallKind::Plaster {
                continue;
            }
            let (base, eave) = building_verticals(house);
            let mut openings =
                plan_facade_openings(house, doors.get(&house.id).copied(), base, eave);
            wall_up(house, &mut openings, view);
            let lift = view.map_or(0.0, |view| view.town_lift(&house.id));
            let top = Foot::new(house, lift, &ground).plinth();
            let laid = [&openings, &stops(house, &openings, view)].map(|stops| {
                let mut stone = MeshData::default();
                gator::add_course(&mut stone, &house.polygon, top, stops);
                stone
            });
            for front in of(&house.id).filter(|front| front.cities & city(view) != 0) {
                for &[from, to, low, high] in &front.covered {
                    assert!(low < top - 0.1 && top + 0.1 < high, "{name}: {}", house.id);
                    // The faces on this wall that go on inside the frame.
                    let inside = |stone: &MeshData| {
                        let faces = stone.positions.chunks_exact(4).filter(|face| {
                            let at = face
                                .iter()
                                .map(|&[x, _, z]| front.along_and_out(vec2(x, z)));
                            let at: Vec<_> = at.collect();
                            at.iter().all(|at| at[1] > -0.001)
                                && at.iter().any(|at| at[0] < to - COURSE_IN_M - 0.01)
                                && at.iter().any(|at| at[0] > from + COURSE_IN_M + 0.01)
                        });
                        faces.count()
                    };
                    let [before, after] = laid.each_ref().map(inside);
                    assert_eq!(after, 0, "{name}: {} at {from}", house.id);
                    // Control: when it only ended at the openings of the house it went across.
                    assert!(before > 0, "{name}: {} at {from}", house.id);
                    found += 1;
                }
            }
        }
    }
    // Two before each of six houses, in both cities.
    assert_eq!(found, 24);
}

/// The boards under a window of a front that are seen from the bank: the lowest of them, straight
/// under a place, no farther down than a storey.
fn boards_under(front: &Front, [along, high, out]: [f32; 3]) -> Option<f32> {
    let oak = front.batches.iter().filter(|batch| batch.name == "oak");
    let mut lowest = None::<f32>;
    for Batch { mesh, .. } in oak {
        for face in mesh.indices.chunks_exact(3) {
            let corners = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let y = corners[0].y;
            // They lie level, and look down.
            let level = corners.iter().all(|corner| (corner.y - y).abs() < 0.001);
            let down = mesh.normals[face[0] as usize][1] < -0.99;
            if !(level && down && (high - 1.2..high).contains(&y)) {
                continue;
            }
            let ring = corners
                .map(|corner| Vec2::from(front.along_and_out(vec2(MIDDLE_X + corner.x, corner.z))));
            // The joists are narrow, and between them one sees the boards.
            let wide = ring.iter().map(|at| at.x).fold(f32::MIN, f32::max)
                - ring.iter().map(|at| at.x).fold(f32::MAX, f32::min);
            let at = vec2(along, out);
            let side = |k: usize| (ring[(k + 1) % 3] - ring[k]).perp_dot(at - ring[k]);
            let sides = [side(0), side(1), side(2)];
            let over = sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0);
            if over && wide > 0.5 {
                lowest = Some(lowest.map_or(y, |low| low.min(y)));
            }
        }
    }
    lowest
}

#[test]
fn nobody_sees_a_room_from_under_it() {
    let plan = plan::load();
    let (mut found, mut old) = (0, 0);
    for front in pack::fronts(PACK) {
        if front.panes.is_empty() {
            continue;
        }
        let [mut windows, mut rooms] = [MeshData::default(), MeshData::default()];
        glaze(&mut windows, &mut rooms, house(&plan, &front));
        let panes = front.panes.iter().filter(|pane| pane[4] > 0.0);
        for (&[along, foot, _, _, out, _], room) in panes.zip(rooms.positions.chunks_exact(20)) {
            let floor = room.iter().map(|at| at[1]).fold(f32::MAX, f32::min);
            let Some(boards) = boards_under(&front, [along, foot, out - 0.15]) else {
                continue;
            };
            found += 1;
            assert!(floor > boards, "{}: {floor} under {boards}", front.house);
            // Control: as deep as the rooms of the houses some of them came out below.
            old += usize::from(foot - CHAMBER.below < boards);
        }
    }
    println!("CUT_FRONTS boards={found} old={old}");
    assert!(found > 100 && old > 50, "{found} {old}");
}

/// Every window of a front has its glass where the frame is, and its room ends before the house.
#[test]
fn the_glass_is_in_the_frames() {
    let plan = plan::load();
    for front in FRONTS.iter().filter(|front| !front.panes.is_empty()) {
        let [mut windows, mut rooms] = [MeshData::default(), MeshData::default()];
        glaze(&mut windows, &mut rooms, house(&plan, front));
        let panes: Vec<_> = front.panes.iter().filter(|pane| pane[4] > 0.0).collect();
        assert_eq!(windows.positions.len(), 4 * panes.len());
        assert_eq!(rooms.positions.len(), 20 * panes.len());
        for (k, &&[along, foot, _, height, out, _]) in panes.iter().enumerate() {
            let corners = windows.positions[4 * k..4 * k + 4].iter();
            let middle = corners.map(|&p| Vec3::from(p)).sum::<Vec3>() / 4.0;
            let wanted = front.place(along, out);
            assert!(middle.xz().distance(wanted) < 0.001);
            assert!((middle.y - foot - height * 0.5).abs() < 0.001);
            assert!(windows.normals[4 * k][0] * front.way() > 0.99);
        }
        for &[x, _, z] in &rooms.positions {
            let [_, out] = front.along_and_out(vec2(x, z));
            // The frame of a house of timber stands 0.13 m out of its wall.
            assert!(out > 0.13, "{} has a room in its wall", front.house);
        }
    }
}

#[test]
fn only_one_sign_hung_in_a_front() {
    let doors = door_edges();
    for house in &plan::load().buildings {
        if !fronted(&house.id) || shop_signs::picture_for(house).is_none() {
            continue;
        }
        assert!(
            !on_street(house, doors[&house.id]),
            "{} has a sign",
            house.id
        );
    }
}

#[test]
fn the_rain_ends_on_the_fronts() {
    let view = View::terraces();
    for terraced in [false, true] {
        let roofs = roofs(terraced);
        let top = |x, z| {
            let over = roofs.iter().filter_map(|roof| roof.over(x, z));
            over.reduce(f32::max)
        };
        let (mut met, mut all) = (0, 0);
        for front in pack::fronts(PACK) {
            if front.cities != LEVEL | TERRACES {
                continue;
            }
            let lift = if terraced {
                view.town_lift(front.house)
            } else {
                0.0
            };
            let tiles = front.batches.iter().filter(|batch| batch.name == "tile");
            for &[x, y, z] in tiles.flat_map(|batch| &batch.mesh.positions) {
                // The tiles hang a hair beyond the edges.
                let Some(top) = top(MIDDLE_X + x, z) else {
                    continue;
                };
                all += 1;
                assert!(y + lift < top + 0.6, "{} at {y}, {top}", front.house);
                met += usize::from((y + lift - top).abs() < 0.6);
            }
        }
        println!("CUT_FRONTS terraced={terraced} rain={met} of {all}");
        assert!(all > 5_000 && met * 10 > all * 7, "{met} of {all}");
        // The street itself lies in the rain.
        // But for the deck of the bridge.
        let dry = |z: &i32| top(MIDDLE_X, *z as f32).is_some();
        assert_eq!(
            (-170..0).filter(dry).collect::<Vec<_>>(),
            [-120, -119, -118]
        );
    }
}

#[test]
fn both_cities_have_the_same_whole_meshes() {
    let plan = plan::load();
    let [level, terraces] = cities().map(|(_, view)| meshes(&plan, view.as_ref()));
    let names = |all: &[(i32, &'static str, MeshData, Vec<[f32; 4]>)]| {
        let names = all.iter().map(|(stretch, name, ..)| (*stretch, *name));
        names.collect::<Vec<_>>()
    };
    assert_eq!(names(&level), names(&terraces));
    for all in [level, terraces] {
        let (mut faces, mut shadows) = (0, 0);
        for (_, name, mesh, tangents) in &all {
            let count = mesh.positions.len();
            let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
            assert!(count > 0 && others == [count; 3] && tangents.len() == count);
            assert!(mesh.indices.iter().all(|k| (*k as usize) < count));
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            let mut turned = 0;
            for face in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
                let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
                turned += usize::from((b - a).cross(c - a).dot(normals.sum()) <= 0.0);
            }
            assert!(
                turned * 500 <= mesh.indices.len() / 3,
                "{name}: {turned} turned"
            );
            faces += mesh.indices.len() / 3;
            if matches!(*name, "oak" | "plaster" | "tile" | "cloth" | "sack") {
                shadows += mesh.indices.len() / 3;
            }
        }
        println!(
            "CUT_FRONTS meshes={} triangles={faces} shadows={shadows}",
            all.len()
        );
        assert!((60_000..110_000).contains(&faces), "{faces} triangles");
        assert!(shadows < 95_000, "{shadows} in the shadow map");
        assert!(all.len() <= 45, "{} meshes", all.len());
    }
}
