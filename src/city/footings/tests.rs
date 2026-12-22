use super::*;
use crate::city::{
    WallKind, add_window_room, cut_margin_profile, door_edges, home_doors, plan_facade_openings,
    polygon_center, terrain_trial::View, wall_kind,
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

/// How far the walls go into the ground where they go least. Without stone the
/// shell itself is the foot.
fn least_depth(foot: &Foot, stone: &MeshData) -> f32 {
    let mut least = f32::INFINITY;
    for edge in 0..foot.building.polygon.len() {
        let (start, direction, length) = foot.wall(edge);
        for step in 0..(length / 0.25) as usize {
            let at = start + direction * (0.125 + step as f32 * 0.25);
            // A point on a joint can be rounded out of both pieces of stone.
            let low = [0.0, 0.003, -0.003]
                .into_iter()
                .find_map(|aside| stone_at(stone, at + direction * aside))
                .map_or(foot.lift, |[_, low]| low);
            least = least.min((foot.ground)(at) - low);
        }
    }
    least
}

/// The same for one house as the city draws it on this ground, with its landing
/// this much above its shell. It is taken every quarter metre, so where the
/// ground bends the least depth can be a centimetre or two smaller.
pub(in crate::city) fn drawn_depth(
    building: &Building,
    lift: f32,
    landing: f32,
    ground: &dyn Fn(Vec2) -> f32,
) -> f32 {
    let margin = cut_margin_profile(&plan::load());
    let foot = Foot::new(building, lift, ground);
    let mut openings = cuts(building);
    foot.fit(&mut openings, Some(landing), |at| {
        margin.ground_lift(at.x, at.y)
    });
    let mut stone = MeshData::default();
    foot.draw(&mut stone, &openings, [1.0; 3]);
    least_depth(&foot, &stone)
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
            for (edge, row) in openings.iter().enumerate() {
                let (start, direction, length) = foot.wall(edge);
                let door = row.iter().find(|o| o.kind == OpeningKind::Door);
                for step in 0..(length / 0.5) as usize {
                    let along = 0.25 + step as f32 * 0.5;
                    let at = start + direction * along;
                    let land = ground(at);
                    let in_door = door.is_some_and(|d| (d.along - along).abs() < d.width * 0.5);
                    let shell = lift - if in_door { 0.2 } else { 0.0 };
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

/// On the ground of both proposals, level places included, no wall of any house
/// ends less than 0.10 m into the ground outside it.
#[test]
fn every_house_in_the_city_goes_into_its_ground() {
    let plan = plan::load();
    let margin = cut_margin_profile(&plan);
    for profile in [Profile::A, Profile::B] {
        let view = View::town(profile, false);
        let ground = |at: Vec2| view.ground(at);
        let (mut depths, mut open) = (Vec::new(), Vec::new());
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
            // The shell alone must fail, or the measure says nothing.
            if least_depth(&foot, &MeshData::default()) < 0.1 {
                open.push(id);
            }
        }
        depths.sort_by(|a, b| a.0.total_cmp(&b.0));
        eprintln!(
            "T2B_FOOT {profile:?} houses={} without_stone={} least={:?}",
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
        assert!(shallow.is_empty(), "{profile:?} {shallow:?}");
    }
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
