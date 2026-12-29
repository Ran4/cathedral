use super::*;
use crate::city::{
    CHAMBER, WallKind, add_building_walls, add_window_room, cut_margin_profile, door_edges,
    home_doors, plan_facade_openings, polygon_center, spans, terrain_trial::View, wall_kind,
};
use cathedral_sim::terrain::Profile;
use std::{collections::HashMap, sync::LazyLock};

static DOORS: LazyLock<HashMap<String, usize>> = LazyLock::new(door_edges);

/// The drawn openings of a house with its street door.
fn cuts(building: &Building) -> Vec<Vec<FacadeOpening>> {
    let (base, eave) = building_verticals(building);
    let edge = DOORS.get(&building.id).copied();
    plan_facade_openings(building, edge.filter(|_| base <= 0.1), base, eave)
}

fn count(openings: &[Vec<FacadeOpening>]) -> usize {
    openings.iter().map(Vec::len).sum()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.002
}

/// Top and bottom of the stone at a point of a wall, or nothing there.
fn stone_at(stone: &MeshData, at: Vec2) -> Option<[f32; 2]> {
    stone.positions.chunks_exact(4).find_map(|corners| {
        let [from, to, high, _] = [0, 1, 2, 3].map(|i| Vec3::from_array(corners[i]));
        let along = to.xz() - from.xz();
        let t = (at - from.xz()).dot(along) / along.length_squared();
        let near = from.xz().lerp(to.xz(), t).distance(at) < 0.002;
        (near && (0.0..=1.0).contains(&t)).then(|| [high.y, from.y + (to.y - from.y) * t])
    })
}

/// The foot of a wall at a point of it. Without stone that is the shell itself.
fn foot_at(foot: &Foot, stone: &MeshData, edge: usize, along: f32) -> f32 {
    let (start, direction, _) = foot.wall(edge);
    // A point on a joint can be rounded out of both pieces of stone.
    [0.0, 0.003, -0.003]
        .into_iter()
        .find_map(|aside| stone_at(stone, start + direction * (along + aside)))
        .map_or(foot.lift, |[_, low]| low)
}

/// How far the walls go into the ground where they go least. The ground is asked for where
/// the base does, right outside the wall. On its line, where a terrace wall ends at a
/// house, the answer can be the other terrace.
fn least_depth(foot: &Foot, stone: &MeshData) -> f32 {
    let mut least = f32::INFINITY;
    for edge in 0..foot.building.polygon.len() {
        let (.., length) = foot.wall(edge);
        for step in 0..(length / 0.25) as usize {
            let along = 0.125 + step as f32 * 0.25;
            let land = foot.lift + foot.land(edge, along);
            least = least.min(land - foot_at(foot, stone, edge, along));
        }
    }
    least
}

#[test]
fn the_level_city_changes_no_house() {
    let level = |_: Vec2| 0.0;
    let plan = plan::load();
    let margin = cut_margin_profile(&plan);
    for building in &plan.buildings {
        let foot = Foot::new(building, 0.0, &level);
        let mut fitted = cuts(building);
        let drawn = fitted.clone();
        foot.fit(&mut fitted, None, |at| margin.ground_lift(at.x, at.y));
        assert_eq!(format!("{fitted:?}"), format!("{drawn:?}"));
        assert_eq!([foot.depth(), foot.plinth()], [0.0, PLINTH]);
        let mut stone = MeshData::default();
        foot.draw(&mut stone, &fitted, [1.0; 3]);
        assert!(stone.is_empty(), "{}", building.id);
    }
}

/// Along every wall in a tilted city the stone starts at the shell, or at the
/// door that goes below it, and ends in the ground.
#[test]
fn every_house_on_a_slope_reaches_the_ground() {
    let plan = plan::load();
    for grade in [Vec2::new(0.03, -0.02), Vec2::new(0.0, -0.06)] {
        let ground = |at: Vec2| grade.dot(at);
        let (mut deepest, mut open) = (0.0_f32, 0);
        for building in &plan.buildings {
            let lift = ground(polygon_center(&building.polygon));
            let foot = Foot::new(building, lift, &ground);
            let mut openings = cuts(building);
            foot.fit(&mut openings, Some(-0.2), |_| 0.0);
            let mut stone = MeshData::default();
            foot.draw(&mut stone, &openings, [1.0; 3]);
            if building_verticals(building).0 > 0.1 {
                assert!(stone.is_empty() && foot.depth() == 0.0, "{}", building.id);
                continue;
            }
            deepest = deepest.min(foot.depth());
            // Wound the other way round it would take its light from inside the house. Where the
            // stone narrows to nothing a triangle has no area.
            for t in stone.indices.chunks_exact(3) {
                let [a, b, c] =
                    [t[0], t[1], t[2]].map(|i| Vec3::from_array(stone.positions[i as usize]));
                let normal = Vec3::from_array(stone.normals[t[0] as usize]);
                assert!((b - a).cross(c - a).dot(normal) >= 0.0, "{}", building.id);
            }
            for (edge, row) in openings.iter().enumerate() {
                let (start, direction, length) = foot.wall(edge);
                let door = row.iter().find(|o| o.kind == OpeningKind::Door);
                for step in 0..(length / 0.5) as usize {
                    let along = 0.25 + step as f32 * 0.5;
                    let at = start + direction * along;
                    let land = ground(at);
                    let in_door = door.is_some_and(|d| (d.along - along).abs() < d.width * 0.5);
                    let shell = lift - if in_door { 0.2 } else { 0.05 };
                    let Some([top, low]) = stone_at(&stone, at) else {
                        assert!(land > shell + 0.3, "{} {edge} {along}", building.id);
                        continue;
                    };
                    open += usize::from(in_door);
                    assert!(close(top, shell), "{} {edge} {along} {top}", building.id);
                    assert!(low < land - 0.3 || low >= top, "{} {low}", building.id);
                    assert!(low >= lift + foot.depth() - 0.002, "{}", building.id);
                }
            }
        }
        assert!(deepest < -1.0 && open > 500, "{deepest} {open}");
    }
}

/// In the city on its terraces, level places included, no wall of any house ends less than
/// 0.10 m into the ground outside it.
#[test]
fn every_house_in_the_city_goes_into_its_ground() {
    let plan = plan::load();
    let margin = cut_margin_profile(&plan);
    let view = View::town(Profile::City, false);
    let ground = |at: Vec2| view.ground(at);
    let (mut depths, mut open) = (Vec::new(), Vec::new());
    let (mut lowered, mut blocked) = (0, Vec::new());
    for building in &plan.buildings {
        // The church has a builder of its own.
        if building.id == "named_lanthorn" || building_verticals(building).0 > 0.1 {
            continue;
        }
        let id = building.id.as_str();
        let foot = Foot::new(building, view.town_lift(id), &ground);
        let mut openings = cuts(building);
        foot.fit(&mut openings, view.town_landing(id), |at| {
            margin.ground_lift(at.x, at.y)
        });
        let mut stone = MeshData::default();
        foot.draw(&mut stone, &openings, [1.0; 3]);
        depths.push((least_depth(&foot, &stone), id));
        for (edge, row) in openings.iter().enumerate() {
            let mut doors = row.iter().filter(|o| o.kind == OpeningKind::Door);
            if let Some(door) = doors.find(|door| door.min_y() < 0.0) {
                lowered += 1;
                if !lets_its_door_through(&foot, &stone, edge, door) {
                    blocked.push(id);
                }
            }
        }
        // The shell alone must fail, or the measure says nothing.
        if least_depth(&foot, &MeshData::default()) < 0.1 {
            open.push(id);
        }
    }
    depths.sort_by(|a, b| a.0.total_cmp(&b.0));
    eprintln!(
        "T2B_FOOT City houses={} without_stone={} least={:?}",
        depths.len(),
        open.len(),
        &depths[..5]
    );
    // The 1 098 houses of the street ground and four gate towers beside it.
    assert_eq!(depths.len(), 1_102);
    for level in ["gate_stone_1", "named_bellstand_tower", "omb_i0027"] {
        assert!(open.contains(&level), "{level} needs no stone");
    }
    let shallow: Vec<_> = depths.iter().filter(|(depth, _)| *depth < 0.1).collect();
    assert!(shallow.is_empty(), "{shallow:?}");
    assert!(lowered > 20, "{lowered} doors go below their shell");
    assert!(blocked.is_empty(), "{blocked:?}");
}

/// Is the base open from jamb to jamb of a street door that goes below the shell, and closed
/// right beside them, where the stone before the door ends?
fn lets_its_door_through(foot: &Foot, stone: &MeshData, edge: usize, door: &FacadeOpening) -> bool {
    let (start, direction, _) = foot.wall(edge);
    let top = |across: f32| {
        let at = start + direction * (door.along + across);
        stone_at(stone, at).map(|[top, _]| top - foot.lift)
    };
    let jamb = door.width * 0.5;
    let open = [0.02 - jamb, -0.3, 0.0, 0.3, jamb - 0.02].map(top);
    let shut = [-0.025 - jamb, jamb + 0.025].map(top);
    open.iter()
        .all(|top| top.is_none_or(|y| y < door.min_y() + 0.002))
        && shut
            .iter()
            .all(|top| top.is_some_and(|y| close(y, -WALL_BELOW_FOOT_M)))
}

#[test]
fn a_base_across_a_lowered_door_or_missing_beside_it_is_found() {
    let plan = plan::load();
    let building = plan.buildings.iter().find(|b| b.id == "omb_f0082").unwrap();
    let ground = |_: Vec2| 4.8;
    let foot = Foot::new(building, 5.0, &ground);
    let mut openings = cuts(building);
    foot.fit(&mut openings, Some(-0.2), |_| 0.0);
    let edge = DOORS["omb_f0082"];
    let row = &openings[edge];
    let at = row
        .iter()
        .position(|o| o.kind == OpeningKind::Door)
        .unwrap();
    let door = row[at];
    let drawn = |change: &dyn Fn(&mut Vec<FacadeOpening>)| {
        let mut openings = openings.clone();
        change(&mut openings[edge]);
        let mut stone = MeshData::default();
        foot.draw(&mut stone, &openings, [1.0; 3]);
        lets_its_door_through(&foot, &stone, edge, &door)
    };
    assert!(drawn(&|_| ()));
    assert!(!drawn(&|row| {
        row.remove(at);
    }));
    assert!(!drawn(&|row| row[at].width += 0.1));
}

/// Six cats sit on window sills, by the windows of the plan. Neither the ground nor a gallery
/// may wall one of them up, or the cat sits on a bare wall.
#[test]
fn every_window_with_a_cat_on_its_sill_stays_open_in_the_city() {
    let plan = plan::load();
    let margin = cut_margin_profile(&plan);
    let view = View::town(Profile::City, false);
    let junctions = spans::junctions(&plan, &|at| view.ground(at), &|id| view.town_lift(id));
    for (id, edge, index) in [
        ("omb_f0170", 2, 1),
        ("omb_f0136", 0, 0),
        ("omb_i0396", 2, 1),
        ("omb_f0164", 0, 1),
        ("omb_f0220", 2, 1),
        ("named_gaunt_house", 2, 2),
    ] {
        let building = plan.buildings.iter().find(|b| b.id == id).unwrap();
        let planned = cuts(building);
        let low = planned[edge].iter().filter(|o| {
            o.min_y() < GROUND_FLOOR && o.kind == OpeningKind::Window { shutters: false }
        });
        let sill = low.clone().nth(index).unwrap();
        let open = |higher: f32| {
            let ground = |at: Vec2| view.ground(at) + higher;
            let mut openings = planned.clone();
            let foot = Foot::new(building, view.town_lift(id), &ground);
            foot.fit(&mut openings, view.town_landing(id), |at| {
                margin.ground_lift(at.x, at.y)
            });
            for junction in junctions.iter().filter(|j| j.house == id) {
                junction.clear(&mut openings);
            }
            openings[edge].iter().any(|o| o.hash == sill.hash)
        };
        assert!(open(0.0), "{id}");
        // Control: with the street three metres higher it is gone.
        assert!(!open(3.0), "{id}");
    }
}

/// The counter-case for the measure above. A base that only goes as deep as the terrace
/// under its house hangs over a street that is lower. On the line of the wall it looks
/// deep enough.
#[test]
fn a_base_that_follows_its_own_terrace_hangs_over_the_street_below() {
    const EDGE: usize = 2;
    let plan = plan::load();
    let building = plan.buildings.iter().find(|b| b.id == "omb_f0186").unwrap();
    let terrace = |_: Vec2| 5.0;
    let own = Foot::new(building, 5.0, &terrace);
    let (start, direction, _) = own.wall(EDGE);
    let out = own.outward(direction);
    let street = |at: Vec2| {
        let below = (at - start).dot(out) > 0.01;
        if below { 2.0 } else { 5.0 }
    };
    let foot = Foot::new(building, 5.0, &street);
    let drawn = |foot: &Foot| {
        let mut stone = MeshData::default();
        foot.draw(&mut stone, &cuts(building), [1.0; 3]);
        stone
    };
    assert!(least_depth(&foot, &drawn(&foot)) >= 0.1);
    let stone = drawn(&own);
    let on_the_line = street(start + direction) - foot_at(&foot, &stone, EDGE, 1.0);
    let short = least_depth(&foot, &stone);
    assert!(on_the_line >= 0.1, "{on_the_line}");
    assert!(short < -2.0, "{short}");
}

/// Every house that stands on the ground, with its longest wall.
fn standing(plan: &plan::CityPlan) -> impl Iterator<Item = (&Building, usize)> {
    let houses = plan.buildings.iter();
    houses
        .filter(|building| building_verticals(building).0 <= 0.1)
        .map(|building| {
            let level = |_: Vec2| 0.0;
            let foot = Foot::new(building, 0.0, &level);
            let edges = 0..building.polygon.len();
            let longest = edges.max_by(|&a, &b| foot.wall(a).2.total_cmp(&foot.wall(b).2));
            (building, longest.unwrap())
        })
}

/// The ground falls three metres at once where a terrace wall meets a house,
/// and between two of them only a narrow yard can be low. The base goes down to
/// the low ground all the way to the edge, and so does the solid.
#[test]
fn a_base_goes_down_right_beside_a_terrace_wall() {
    const LOW: f32 = -3.0;
    let plan = plan::load();
    let (mut asked, mut open) = (0, Vec::new());
    for (building, edge) in standing(&plan) {
        let level = |_: Vec2| 0.0;
        let (start, direction, length) = Foot::new(building, 0.0, &level).wall(edge);
        if length < 4.0 {
            continue;
        }
        let cut = length * 0.37;
        for low in [cut..f32::MAX, f32::MIN..cut, cut..cut + 1.0] {
            let ground = |at: Vec2| {
                let below = low.contains(&(at - start).dot(direction));
                if below { LOW } else { 0.0 }
            };
            let foot = Foot::new(building, 0.0, &ground);
            let mut stone = MeshData::default();
            foot.draw(&mut stone, &cuts(building), [1.0; 3]);
            let least = |stone: &MeshData| {
                (1..(length / 0.1) as usize)
                    .map(|step| step as f32 * 0.1)
                    .chain([cut - 0.02, cut + 0.02])
                    .filter(|along| {
                        [low.start, low.end]
                            .iter()
                            .all(|e| (e - along).abs() > 0.01)
                    })
                    .map(|along| {
                        let land = ground(start + direction * along);
                        land - foot_at(&foot, stone, edge, along)
                    })
                    .fold(f32::INFINITY, f32::min)
            };
            // Control: with the base of the upper terrace alone it is all open.
            assert_eq!(least(&MeshData::default()), LOW);
            asked += 1;
            let depths = [least(&stone), foot.depth()];
            if depths[0] < 0.1 || !close(depths[1], LOW - BURIED) {
                open.push((building.id.as_str(), low.start, depths));
            }
        }
    }
    let worst = open.iter().map(|o| o.2[0]).fold(f32::INFINITY, f32::min);
    eprintln!(
        "T2B_TERRACE asked={asked} open={} worst={worst}",
        open.len()
    );
    assert!(asked > 3_000, "{asked}");
    assert!(open.is_empty(), "{worst} {:?}", &open[..open.len().min(8)]);
}

/// A house can be the edge of a terrace itself, with the ground below it on one
/// level and the street along its wall on another. The street decides about the
/// base, the plaster and the windows.
#[test]
fn a_wall_on_a_terrace_edge_follows_the_ground_outside_it() {
    let plan = plan::load();
    let (mut asked, mut closed, mut wrong) = (0, 0, Vec::new());
    for (building, edge) in standing(&plan) {
        for outside in [-3.0, 1.0] {
            let level = |_: Vec2| 0.0;
            let (start, direction, length) = Foot::new(building, 0.0, &level).wall(edge);
            let out = Foot::new(building, 0.0, &level).outward(direction);
            let ground = |at: Vec2| {
                let street = (at - start).dot(out) > 0.01;
                if street { outside } else { 0.0 }
            };
            let foot = Foot::new(building, 0.0, &ground);
            let mut openings = cuts(building);
            let all = openings[edge].len();
            foot.fit(&mut openings, None, |_| 0.0);
            let mut stone = MeshData::default();
            foot.draw(&mut stone, &openings, [1.0; 3]);

            asked += 1;
            closed += all - openings[edge].len();
            let buried = (1..(length / 0.5) as usize)
                .all(|step| foot_at(&foot, &stone, edge, step as f32 * 0.5) < outside - 0.3);
            let clear = openings[edge]
                .iter()
                .filter(|o| matches!(o.kind, OpeningKind::Window { .. }))
                .all(|window| window.min_y() - outside >= UNDER_WINDOW);
            let right = if outside < 0.0 {
                buried && close(foot.depth(), outside - BURIED)
            } else {
                clear && foot.plinth() >= outside + UNDER_PLASTER
            };
            if !right {
                wrong.push((building.id.as_str(), outside));
            }
        }
    }
    eprintln!(
        "T2B_EDGE asked={asked} closed={closed} wrong={}",
        wrong.len()
    );
    assert!(asked > 2_000, "{asked}");
    assert!(wrong.is_empty(), "{:?}", &wrong[..wrong.len().min(8)]);
    assert!(closed > 1_000, "{closed}");
}

/// The head of a street door stays where it is drawn. The foot takes the
/// landing, whether or not the door builder adds the Cut's paving.
#[test]
fn a_door_moves_its_foot_and_still_gets_its_leaf() {
    let level = |_: Vec2| 5.0;
    let plan = plan::load();
    let margin = cut_margin_profile(&plan);
    for landing in [-0.55, -0.25, 0.0, 0.25] {
        let mut homes = home_doors::Builder::new(Some(&home_doors::tests::NAV));
        let mut leaves = 0;
        for building in &plan.buildings {
            let foot = Foot::new(building, 5.0, &level);
            let mut openings = cuts(building);
            let paved = |at: Vec2| margin.ground_lift(at.x, at.y);
            foot.fit(&mut openings, Some(landing), paved);
            for (edge, row) in openings.iter().enumerate() {
                for door in row.iter().filter(|o| o.kind == OpeningKind::Door) {
                    let (start, direction, _) = foot.wall(edge);
                    let step = start + direction * door.along + foot.outward(direction) * 0.3;
                    let sill = door.min_y() + paved(step);
                    assert!(close(sill, landing), "{} {sill}", building.id);
                    assert!(close(door.max_y(), 2.5), "{}", building.id);
                }
            }
            homes.mark(building, &mut openings, &margin);
            let moving = openings.iter().flatten();
            leaves += moving.filter(|o| o.kind == OpeningKind::HomeDoor).count();
        }
        assert_eq!(leaves, 988, "{landing}");
    }
}

#[test]
fn a_window_closes_when_the_ground_leaves_too_little_wall() {
    let plan = plan::load();
    let house = |id: &str| plan.buildings.iter().find(|b| b.id == id).unwrap();
    let building = house("omb_f0082");
    let all = count(&cuts(building));
    let left = |land: f32| {
        let ground = move |_: Vec2| 3.0 + land;
        let mut openings = cuts(building);
        Foot::new(building, 3.0, &ground).fit(&mut openings, None, |_| 0.0);
        openings
    };
    // A street window starts 1.54 m up.
    assert_eq!(count(&left(0.93)), all);
    let closed = left(0.95);
    assert!(count(&closed) < all);
    assert!(
        closed
            .iter()
            .flatten()
            .all(|o| o.min_y() > 3.0 || o.kind == OpeningKind::Door)
    );
}

/// The ground inside a shell never shows in the room behind a window, and the
/// room keeps its floor well below the sill.
#[test]
fn no_ground_comes_up_through_the_floor_of_a_room() {
    let plan = plan::load();
    let mut raised = 0;
    for grade in [Vec2::ZERO, Vec2::new(0.03, -0.02), Vec2::new(0.0, -0.06)] {
        let ground = |at: Vec2| grade.dot(at);
        for building in &plan.buildings {
            let lift = ground(polygon_center(&building.polygon));
            let foot = Foot::new(building, lift, &ground);
            let mut openings = cuts(building);
            foot.fit(&mut openings, None, |_| 0.0);
            let mut rooms = MeshData::default();
            let mut sills = Vec::new();
            for (edge, row) in openings.iter().enumerate() {
                let (start, direction, _) = foot.wall(edge);
                for window in row
                    .iter()
                    .filter(|o| matches!(o.kind, OpeningKind::Window { .. }))
                {
                    add_window_room(
                        &mut rooms,
                        start + direction * window.along,
                        window.center_y,
                        direction,
                        foot.outward(direction),
                        window.width,
                        window.height,
                        window.hash,
                        1.0,
                        CHAMBER,
                    );
                    sills.push(window.min_y());
                }
            }
            assert_eq!(rooms.positions.len(), sills.len() * ROOM);
            let drawn = rooms.positions.clone();
            foot.settle_rooms(&mut rooms, 0);
            if grade == Vec2::ZERO {
                assert_eq!(rooms.positions, drawn, "{}", building.id);
                continue;
            }
            for (index, sill) in sills.into_iter().enumerate() {
                let room = index * ROOM..(index + 1) * ROOM;
                let moved = &rooms.positions[room.clone()];
                raised += usize::from(moved != &drawn[room]);
                let floor = moved.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
                assert!(floor < sill - 0.3, "{} {floor} {sill}", building.id);
                for [x, _, z] in moved {
                    let land = ground(Vec2::new(*x, *z)) - lift;
                    assert!(floor > land + 0.07, "{} {floor} {land}", building.id);
                }
            }
        }
    }
    assert!(raised > 10, "{raised}");
}

#[test]
fn plaster_stays_above_the_highest_ground() {
    let plan = plan::load();
    let mut raised = 0;
    for building in &plan.buildings {
        if wall_kind(&building.material) != WallKind::Plaster {
            continue;
        }
        let ground = |at: Vec2| at.x * 0.08;
        let lift = ground(polygon_center(&building.polygon));
        let top = Foot::new(building, lift, &ground).plinth();
        for corner in &building.polygon {
            let land = ground(Vec2::from_array(*corner)) - lift;
            assert!(top >= land + UNDER_PLASTER - 0.001, "{}", building.id);
        }
        raised += usize::from(top > PLINTH);
    }
    assert!(raised > 10, "{raised}");
}

/// The lane beside omb_f0137 is a terrace lower than its street, so the wall there shows a
/// whole cellar storey. No other wall does, and no other house has the lights.
#[test]
fn a_cellar_storey_has_a_barred_light_under_each_window() {
    let plan = plan::load();
    // The dark mouths of the lights, each a box of six sides, by their lowest and highest
    // points under the floor.
    let lights = |id: &str, low: f32| {
        let building = plan.buildings.iter().find(|b| b.id == id).unwrap();
        let level = |_: Vec2| 0.0;
        let (start, direction, _) = Foot::new(building, 0.0, &level).wall(0);
        let out = Foot::new(building, 0.0, &level).outward(direction);
        let ground = |at: Vec2| {
            if (at - start).dot(out) > 0.01 {
                low
            } else {
                0.0
            }
        };
        let mut stone = MeshData::default();
        Foot::new(building, 0.0, &ground).draw(&mut stone, &cuts(building), [1.0; 3]);
        let points = stone.positions.iter().zip(&stone.colors);
        let mouths = points.filter(|(_, color)| color[0] < 0.1);
        let heights: Vec<f32> = mouths.map(|(at, _)| at[1]).collect();
        let range = heights
            .iter()
            .fold([f32::MAX, f32::MIN], |[a, b], &y| [a.min(y), b.max(y)]);
        (heights.len() / 24, range)
    };
    let (count, [low, high]) = lights("omb_f0137", -3.0);
    assert_eq!(count, 2);
    assert!(-1.5 < low && high < -0.5, "{low} {high}");
    assert_eq!(lights("omb_f0137", -1.0).0, 0);
    assert_eq!(lights("omb_f0136", -3.0).0, 0);
}

/// The lowest beam of a timber frame goes 1 cm down over the edge of the stone. The level city
/// used to show 1.5 cm of pale plaster between the two, a bright line on the dark stone.
#[test]
fn the_lowest_beam_of_a_house_covers_the_edge_of_its_stone() {
    let plan = plan::load();
    let building = plan.buildings.iter().find(|b| b.id == "omb_f0089").unwrap();
    let gap = |lift: f32| {
        let ground = |_: Vec2| lift;
        let foot = Foot::new(building, lift, &ground);
        let (base, eave) = building_verticals(building);
        let (mut walls, mut timber) = (std::collections::BTreeMap::new(), MeshData::default());
        add_building_walls(
            &mut walls,
            &mut timber,
            building,
            wall_kind(&building.material),
            base,
            eave,
            foot.plinth(),
            [1.0; 3],
            &cuts(building),
            &cuts(building),
            &[],
        );
        let lowest = |points: &mut dyn Iterator<Item = &[f32; 3]>| {
            points.map(|p| p[1]).fold(f32::INFINITY, f32::min)
        };
        let plaster = lowest(&mut walls[&WallKind::Plaster].positions.iter());
        // The corner posts begin with the plaster. The front of a rail ends farther from
        // the corner than they reach.
        let rail = |p: &&[f32; 3]| {
            let corners = building.polygon.iter();
            let mut away = corners.map(|&[x, z]| Vec2::new(x, z).distance(Vec2::new(p[0], p[2])));
            away.all(|away| away > 0.158)
        };
        lowest(&mut timber.positions.iter().filter(rail)) - plaster
    };
    for lift in [0.0, 5.0] {
        assert!((-0.02..0.0).contains(&gap(lift)), "{}", gap(lift));
    }
}
