use super::*;
use crate::city::{add_door_module, building_verticals, door_edges, plan_facade_openings};
use std::sync::LazyLock;

pub(crate) static NAV: LazyLock<NavData> = LazyLock::new(|| {
    NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap()
    .with_rooms(cathedral_sim::rooms::ROOMS_JSON)
    .unwrap()
});

fn register() -> Builder {
    let plan = plan::load();
    let profile = super::super::cut_margin_profile(&plan);
    let edges = door_edges();
    let mut homes = Builder::new(Some(&NAV));
    for building in &plan.buildings {
        let (base, eave) = building_verticals(building);
        let edge = edges.get(&building.id).copied().filter(|_| base <= 0.1);
        let mut cuts = plan_facade_openings(building, edge, base, eave);
        let expected = homes.eligible.contains_key(&building.id);
        homes.mark(building, &mut cuts, &profile);
        let moving = cuts
            .iter()
            .flatten()
            .filter(|c| c.kind == OpeningKind::HomeDoor)
            .count();
        assert_eq!(moving, usize::from(expected), "{}", building.id);
    }
    homes
}

pub(crate) fn threshold(node: usize) -> Threshold {
    static DOORS: LazyLock<HashMap<usize, Threshold>> = LazyLock::new(|| {
        register()
            .ready
            .into_iter()
            .map(|(_, d)| (d.node, d))
            .collect()
    });
    DOORS[&node]
}

#[test]
fn the_actual_house_cuts_yield_one_leaf_per_door_and_no_leaf_at_the_six_exceptions() {
    let mut app = App::new();
    let mut meshes = Assets::default();
    register().spawn(&mut app.world_mut().commands(), &mut meshes, &default());
    app.world_mut().flush();
    let world = app.world();
    let thresholds = world.resource::<Thresholds>();
    assert_eq!(meshes.len(), 1);
    assert_eq!(thresholds.0.len(), 987);
    for node in [3497, 721, 642, 639, 635, 636, 679] {
        assert!(thresholds.get(NAV.node_point(node)).is_none(), "{node}");
    }
    let register: Register =
        serde_json::from_str(include_str!("../../../assets/world/homes.json")).unwrap();
    assert_eq!(register.homes.len(), 413);
    for (id, home) in register.homes {
        let entry = thresholds.get(NAV.node_point(home.door_node));
        if id == "danqn" {
            assert!(entry.is_none());
            continue;
        }
        let (leaf, door) = entry.unwrap();
        assert_eq!(door.node, home.door_node, "{id}");
        assert_eq!(world.get::<Transform>(leaf), Some(&door.pose(0.)));
        assert!(world.get::<HomeLeaf>(leaf).is_some());
    }
    let patches = &NAV.resident_places().patches;
    let nodes: HashSet<_> = patches
        .iter()
        .filter_map(|p| {
            let node = NAV.door(p.home_building.as_deref()?)?.node;
            thresholds.get(NAV.node_point(node)).map(|(_, d)| d.node)
        })
        .collect();
    assert_eq!(nodes.len(), 930);
    assert!(thresholds.0.values().any(|(_, d)| d.sill.y > STEP + 0.1));
    for (_, door) in thresholds.0.values() {
        let closed = door.pose(0.);
        let open = door.pose(1.);
        assert_eq!(open.translation, closed.translation);
        let tip = Vec3::X * (HINGE * 2.);
        let right = Vec3::Y.cross(door.out);
        assert!(((closed.transform_point(tip) - door.sill).dot(right) - HINGE).abs() < 0.001);
        assert!((open.transform_point(tip) - door.sill).dot(door.out) < -1.4);
        assert!((open.transform_point(tip) - door.sill).dot(right) < -0.6);
        assert!((closed.transform_point(Vec3::Y * HEIGHT).y - 2.5).abs() < 0.001);
    }
}

#[test]
fn only_the_six_plank_fronts_take_the_bounce_across_their_grain() {
    let data = plank_door();
    assert_eq!(data.positions.len(), data.uvs_b.len());
    let mut fronts = 0;
    for i in 0..data.positions.len() {
        let [x, y, z] = data.positions[i];
        let [u, v] = data.uvs_b[i];
        if (z - 0.034).abs() < 1e-5 && data.normals[i] == Vec3::Z.to_array() {
            fronts += 1;
            assert!((u - 0.5 - (x - HINGE) / WIDTH).abs() < 1e-5);
            assert!((v * HEIGHT - y).abs() < 1e-5);
            // The city texture still tiles at its original scale on UV0.
            assert!(data.uvs[i][0] <= 0.032 && data.uvs[i][1] <= 0.345);
        } else {
            // Including the latch ring, rivets, narrow sides and dark backing.
            assert_eq!([u, v], [0., 0.]);
        }
    }
    assert_eq!(fronts, 6 * 4);
}

#[test]
fn one_dark_recess_instead_of_a_solid_panel_with_the_same_lintel_and_step() {
    let door = threshold(939);
    assert!(door.sill.xz().distance(Vec2::new(300.482, 103.123)) < 0.002);
    let module = |kind| {
        let mut wood = MeshData::default();
        let mut frames = MeshData::default();
        add_door_module(
            &mut wood,
            &mut frames,
            Vec2::ZERO,
            &FacadeOpening {
                along: 0.,
                center_y: 1.25,
                width: WIDTH,
                height: 2.5,
                hash: 0,
                kind,
            },
            0.25,
            Vec2::X,
            Vec2::Y,
        );
        (wood, frames)
    };
    let (old, stone) = module(OpeningKind::Door);
    let (new, frame) = module(OpeningKind::HomeDoor);
    assert_eq!(stone.positions, frame.positions);
    assert_eq!(old.positions.len(), 4);
    assert_eq!(new.positions.len(), 20);
    assert!(new.positions[..4].iter().all(|p| p[2] < -1.75));
    assert!(new.colors[..4].iter().all(|c| c[0] < 0.025));
    for i in (0..20).step_by(4) {
        let a = Vec3::from_array(new.positions[i]);
        let b = Vec3::from_array(new.positions[i + 1]);
        let c = Vec3::from_array(new.positions[i + 2]);
        assert!((b - a).cross(c - a).dot(Vec3::from_array(new.normals[i])) > 0.);
    }
}
