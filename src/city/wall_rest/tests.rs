use super::*;
use crate::city::home_doors::tests::NAV;
use bevy::asset::AssetPlugin;
use std::sync::LazyLock;

// The same catalogue for the mesh, street census and live route checks.
pub(crate) static STREET: LazyLock<(Frontages, CollisionWorld)> = LazyLock::new(|| {
    let plan = plan::load();
    let doors = door_edges();
    let collision = crate::city::tests::built_collision_world();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let world = app.world_mut();
    let materials = create_materials(
        world.resource::<AssetServer>(),
        &mut Assets::default(),
        &mut Assets::default(),
    );
    let props = build_street_props(
        &mut world.commands(),
        &mut Assets::default(),
        &materials,
        &plan,
        &doors,
    );
    world.flush();
    let level = (|_: Vec2| 0.0_f32, |_: &str| 0.0_f32);
    let map = Frontages::new(&plan, &NAV, &doors, &collision, &props, &level.0, &level.1);
    (map, collision)
});

#[test]
fn actual_ground_floors_at_boot_and_shoulder_height_clear_the_moving_shutters_and_doors() {
    let (map, collision) = &*STREET;
    let plan = plan::load();
    let doors = door_edges();
    let mut counts = [0; 4];
    let (mut shifted, mut plaster, mut jetty, mut rejected, mut signs) = (0, 0, 0, 0, 0);
    for (id, spot) in &map.0 {
        let Some(wall) = spot.wall else {
            rejected += 1;
            continue;
        };
        counts[spot.lane] += 1;
        let patch = NAV.resident_places().patch_for_spot(id).unwrap();
        let house = plan
            .buildings
            .iter()
            .find(|h| h.id == patch.building)
            .unwrap();
        let (base, top) = building_verticals(house);
        if shop_signs::picture_for(house).is_some() {
            let (a, b) = edges(&house.polygon).nth(doors[&house.id]).unwrap();
            let bracket = a.midpoint(b);
            assert!(
                segment_distance_squared(bracket, spot.at, wall.point) > 1.0,
                "{id}"
            );
            signs += 1;
        }
        plaster += usize::from(house.material == "plaster");
        jetty += usize::from(jetty_bands(house, base, top).is_some());
        let (i, (a, b)) = edges(&house.polygon)
            .enumerate()
            .find(|&(_, (a, b))| segment_distance_squared(wall.point, a, b) < 1e-7)
            .unwrap_or_else(|| panic!("{id} misses its own frontage"));
        let along = (b - a).normalize();
        let s = (wall.point - a).dot(along);
        let side = (spot.at - wall.point).dot(along).abs();
        assert!(side < 0.401);
        shifted += usize::from(side > 0.05);
        assert!((1.07..1.43).contains(&(spot.at - wall.point).dot(wall.out)));
        assert!(!point_in_polygon(
            wall.point + wall.out * 0.01,
            &house.polygon
        ));
        let cuts = plan_facade_openings(house, doors.get(&house.id).copied(), base, top);
        for cut in cuts[i].iter().filter(|c| c.min_y() < 1.95) {
            let extent = match cut.kind {
                OpeningKind::Window { shutters: true } => cut.width + 0.30,
                OpeningKind::Window { shutters: false } => cut.width * 0.5 + 0.36,
                OpeningKind::Door | OpeningKind::HomeDoor => 1.65,
            };
            assert!((cut.along - s).abs() >= extent - 1e-4, "{id}");
        }
        let outward = vec3(wall.out.x, 0., wall.out.y);
        for y in [0.35, 1.32] {
            let contact = vec3(wall.point.x, y, wall.point.y);
            let hit = collision
                .nearest_ray_hit(contact + outward * 0.8, -outward, 1.)
                .unwrap_or_else(|| panic!("{id} faces air at {y}"));
            assert!((hit - 0.8).abs() < 0.001, "{id} {hit}");
        }
    }
    assert!(counts.iter().all(|n| *n > 0), "{counts:?}");
    assert!(plaster > 0 && jetty > 0 && shifted > 0 && rejected > 0 && signs > 0);
    assert!(map.0.len() > 300 && map.0.len() < NAV.resident_places().capacity() / 4);
    eprintln!(
        "Clear by street {counts:?}, {plaster} plaster, {jetty} jettied, {shifted} sidesteps, {rejected} upright"
    );
}

#[test]
fn an_oblique_front_rejects_the_wrong_bearing_a_return_and_a_stack_of_goods() {
    let plan = plan::load();
    let (id, spot, wall) = STREET
        .0
        .0
        .iter()
        .find_map(|(id, spot)| {
            let wall = spot.wall?;
            (wall.out.x.abs().min(wall.out.y.abs()) > 0.05).then_some((id, spot, wall))
        })
        .unwrap();
    let patch = NAV.resident_places().patch_for_spot(id).unwrap();
    let house = plan
        .buildings
        .iter()
        .find(|b| b.id == patch.building)
        .unwrap();
    let (base, top) = building_verticals(house);
    let cuts = plan_facade_openings(house, door_edges().get(&house.id).copied(), base, top);
    let original = NAV.resident_places().spot(id).unwrap();
    assert!(support(house, original, &cuts, 0.0, &[], &[]).is_some());
    let mut wrong = original.clone();
    wrong.facing_yaw += 0.2;
    assert!(support(house, &wrong, &cuts, 0.0, &[], &[]).is_none());
    let mid = spot.at.midpoint(wall.point);
    assert!(support(house, original, &cuts, 0.0, &[], &[mid]).is_none());
    let obstacle = vec![mid, mid + wall.out * 0.25, mid + wall.out.perp() * 0.25];
    let solids = [obstacle.as_slice()];
    assert!(support(house, original, &cuts, 0.0, &solids, &[]).is_none());
}

/// The streets off the yard climb, and there is still a wall behind every back and a
/// street under every shoe. Asked at the heights of the level city, the same places would
/// put every shoe at the height of the river.
#[test]
fn the_walls_of_the_terraced_city_are_there_to_lean_on() {
    let mut app = crate::city::built_terraces();
    app.update();
    let world = app.world();
    let (view, solids) = (
        world.resource::<crate::city::terrain_trial::View>(),
        world.resource::<CollisionWorld>(),
    );
    let (plan, doors) = (plan::load(), door_edges());
    let street = |at: Vec2| view.ground(at) + view.bank(at);
    let lift = |id: &str| view.town_lift(id);
    let map = Frontages::new(&plan, &NAV, &doors, solids, &[], &street, &lift);
    let (mut found, mut faults) = (0, Vec::new());
    for (id, spot) in &map.0 {
        let Some(wall) = spot.wall else { continue };
        found += 1;
        let foot = street(wall.point + wall.out * 0.41);
        if (wall.ground - foot).abs() > 0.04 {
            faults.push(format!("{id} shoe {} by {foot}", wall.ground));
        }
        let outward = vec3(wall.out.x, 0., wall.out.y);
        for y in [0.35, 1.32] {
            let contact = vec3(wall.point.x, wall.ground + y, wall.point.y);
            let hit = solids.nearest_ray_hit(contact + outward * 0.8, -outward, 1.);
            if hit.is_none_or(|hit| (hit - 0.8).abs() > 0.001) {
                faults.push(format!("{id} at {y}: {hit:?}"));
            }
        }
    }
    let level = STREET.0.0.values().filter(|spot| spot.wall.is_some());
    let level = level.count();
    eprintln!(
        "WALL_REST terraces={found} level={level} faults={}",
        faults.len()
    );
    assert!(faults.is_empty(), "{faults:#?}");
    assert!(found * 4 > level, "{found} of {level}");
}
