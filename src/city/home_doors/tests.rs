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
    assert_eq!(thresholds.0.len(), 989);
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
    assert_eq!(nodes.len(), 932);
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

/// The lit room has the shape of the dark one and lies just within it, whichever way the door faces and however
/// high the street is before it. The open leaf leaves the better part of it to be seen.
#[test]
fn the_firelight_lies_on_the_walls_of_the_recess() {
    let room = firelit_room();
    let rows = |id| room.attribute(id).unwrap().as_float3().unwrap();
    let (points, normals) = (rows(Mesh::ATTRIBUTE_POSITION), rows(Mesh::ATTRIBUTE_NORMAL));
    let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
        room.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("no colours")
    };
    for (out, height) in [(Vec3::Z, HEIGHT), (Vec3::new(0.6, 0.0, -0.8), 2.155)] {
        let foot = Vec3::new(40.0, 7.0, -30.0);
        let door = Threshold {
            node: 0,
            sill: foot + Vec3::Y * STEP,
            out,
            height,
        };
        let mut dark = MeshData::default();
        let seat = foot - out * RECESS;
        recess(&mut dark, seat.xz(), foot.y, out, WIDTH, height + STEP);
        let pose = door.room();
        let mut on = [0; 5];
        for (&at, &normal) in points.iter().zip(normals) {
            let at = pose.transform_point(at.into());
            let normal = pose.rotation * Vec3::from(normal);
            // Of each panel the normal, and how far from it the corner is.
            let panels = dark.positions.chunks(4).zip(dark.normals.chunks(4));
            for (k, (corners, normals)) in panels.enumerate() {
                let way = Vec3::from(normals[0]);
                let from = (at - Vec3::from(corners[0])).dot(way);
                assert!(from > 0.005, "{at} is {from} m before panel {k}");
                if way.dot(normal) > 0.999 {
                    assert!(from < 0.015, "{at} is {from} m before its own panel {k}");
                    on[k] += 1;
                }
            }
            assert!((at - door.sill).dot(out) < -0.09, "{at} is under the sky");
        }
        assert!(on.iter().all(|&corners| corners > 50), "{on:?}");
    }
    // Every face looks into the room.
    let ids: Vec<usize> = room.indices().unwrap().iter().collect();
    for corners in ids.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(points[corners[k]]));
        assert!((b - a).cross(c - a).dot(Vec3::from(normals[corners[0]])) > 0.0);
    }
    assert!(ids.len() / 3 < 1_500, "{}", ids.len() / 3);
    // Warm everywhere, nowhere black and nowhere as bright as a pane, and brighter on the side of the latch.
    let back = |side: f32| {
        let on = points
            .iter()
            .zip(colors)
            .filter(|(at, color)| at[2] < -1.78 && at[0] * side > 0.2 && color[0] > 0.1);
        let on: Vec<f32> = on.map(|(_, color)| color[0]).collect();
        on.iter().sum::<f32>() / on.len() as f32
    };
    let [hinge, latch] = [back(-1.0), back(1.0)];
    println!("plaster on the side of the hinge {hinge:.3}, of the latch {latch:.3}");
    assert!(hinge > 0.1 && latch > 1.8 * hinge);
    for [red, green, blue, _] in colors {
        assert!((0.01..1.2).contains(red) && red > green && green > blue);
    }
}
