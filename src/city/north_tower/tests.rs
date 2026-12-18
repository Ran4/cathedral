use super::*;
use crate::{
    city::{CobbleRoadNetwork, build_city},
    controller::{CollisionWorld, EYE_OFFSET},
    materials::WindowGlassMaterial,
    scene::CathedralPlugin,
};
use bevy::{
    asset::AssetPlugin,
    light::atmosphere::ScatteringMedium,
    math::Affine3A,
    mesh::Indices,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
};

fn hit(mesh: &MeshData, eye: Vec3, direction: Dir3) -> Option<f32> {
    ray_mesh_intersection(
        Ray3d::new(eye, direction),
        &Affine3A::IDENTITY,
        &mesh.positions,
        None,
        Some(&mesh.indices),
        None,
        Backfaces::Cull,
    )
    .map(|h| h.distance)
}

#[test]
fn open_lancets_broken_courses_and_a_cage_above_the_north_aisle() {
    let stone = masonry();
    let wood = scaffold();
    for (mesh, top) in [(&stone, 47.1), (&wood, 55.04)] {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(mesh.positions[i as usize]));
            let normal = Vec3::from_array(mesh.normals[a as usize]);
            assert!(
                (q - p).cross(r - p).dot(normal) > 0.,
                "inverted or degenerate face at {p}"
            );
            lo = lo.min(p).min(q).min(r);
            hi = hi.max(p).max(q).max(r);
        }
        assert!(
            lo.x > 24. && hi.x < 45. && lo.z > 62. && hi.z < 82.,
            "{lo}..{hi}"
        );
        assert!(
            (lo.y - ROOF).abs() < 0.001 && (hi.y - top).abs() < 0.001,
            "{lo}..{hi}"
        );
    }
    // See all the way through at shoulder height, then hit the pointed
    // head and the central mullion. The top has no lid or complete parapet.
    for face in [Vec3::X, Vec3::Z] {
        let through = |x, y| {
            hit(
                &stone,
                CENTRE.with_y(y) + face * 10. + Vec3::Y.cross(face) * x,
                Dir3::new(-face).unwrap(),
            )
        };
        assert!(through(1., 38.).is_none());
        assert!(through(1., 40.8).is_some());
        assert!(through(0., 34.).is_some());
    }
    let height = |x, z| 60. - hit(&stone, CENTRE + vec3(x, 60., z), Dir3::NEG_Y).unwrap();
    assert!(height(0., 0.) < 32.);
    assert!(height(3.55, 6.45) - height(-1., 6.45) > 3.);
}

#[test]
fn every_climb_uses_the_rendered_rungs_and_boarded_landings() {
    let wood = scaffold();
    let mut last = None;
    for flight in ladders() {
        assert!(flight.foot.x > 43. && flight.foot.x < 45.);
        if let Some(y) = last {
            assert_eq!(flight.foot.y, y);
            let distance = hit(&wood, flight.foot + Vec3::Y * 0.18, Dir3::NEG_Y).unwrap();
            assert!((distance - 0.18).abs() < 0.001);
        } else {
            assert_eq!(flight.foot.y, 18.);
        }
        let mut previous = flight.foot;
        for p in flight.rungs() {
            assert!((0.27..0.36).contains(&p.distance(previous)));
            let distance = hit(&wood, p + vec3(0.006, 0.13, 0.), Dir3::NEG_Y).unwrap();
            assert!((0.079..0.087).contains(&distance), "{p} {distance}");
            previous = p;
        }
        assert!((0.27..0.36).contains(&flight.head.distance(previous)));
        let distance = hit(&wood, flight.head + Vec3::Y * 0.18, Dir3::NEG_Y).unwrap();
        assert!(
            (distance - 0.18).abs() < 0.001,
            "no landing at {}",
            flight.head
        );
        last = Some(flight.head.y);
    }
    assert_eq!(last, Some(52.8));
}

#[test]
fn the_yard_loses_the_shaft_and_fabric_way_hides_then_reveals_the_crown() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), CathedralPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<ScatteringMedium>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city);
    app.update();
    let world = app.world_mut();
    let mut surfaces = world.query_filtered::<&Transform, With<Mesh3d>>();
    let roof = surfaces
        .iter(world)
        .find(|pose| pose.translation == vec3(28.3, 17.5, 32.) && pose.scale.x > 29.)
        .expect("north nave aisle roof");
    let edge = roof.translation + roof.scale * 0.5;
    assert!((edge.y - ROOF).abs() < 0.001);
    assert!(CENTRE.x + POSTS < edge.x && CENTRE.z < edge.z);
    let mut query = world.query::<(&Name, &Mesh3d, &Transform)>();
    let city = world.resource::<CollisionWorld>();
    let roads = world.resource::<CobbleRoadNetwork>();
    let meshes = world.resource::<Assets<Mesh>>();
    let tower: Vec<_> = query
        .iter(world)
        .filter(|(name, ..)| {
            name.starts_with("Lanthorn north tower [") || name.starts_with("Lanthorn scaffold [")
        })
        .collect();
    assert_eq!(tower.len(), 2);
    // Ground geometry is unchanged. Probe the two original load-bearing
    // walls and the still-open nave beneath the new, purely visual work.
    let first = ladders().next().unwrap().foot;
    for foot in [first, vec3(34., 30., 80.75)] {
        assert!(city.contains_point(foot - Vec3::Y * 0.01));
        assert!(!city.contains_point(foot + Vec3::Y * 0.01));
    }
    assert!(!city.contains_point(CENTRE.with_y(24.)));
    assert!(
        city.nearest_ray_hit(vec3(0., 1.56, 100.), Vec3::NEG_Z, 49.)
            .is_none()
    );

    // Cast to real wood or stone, then ask what street geometry stands in
    // front of the hit. Include the raised tracing floor in the first eye.
    let visible = |eye: Vec3, aim: Vec3| {
        assert!(!city.contains_point(eye));
        let ray = Ray3d::new(eye, Dir3::new(aim - eye).unwrap());
        let distance = tower
            .iter()
            .filter_map(|(_, handle, transform)| {
                let mesh = meshes.get(&handle.0)?;
                let Indices::U32(ids) = mesh.indices()? else {
                    return None;
                };
                ray_mesh_intersection(
                    ray,
                    &transform.compute_affine(),
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?,
                    None,
                    Some(ids),
                    None,
                    Backfaces::Cull,
                )
                .map(|hit| hit.distance)
            })
            .min_by(f32::total_cmp)
            .unwrap_or_else(|| panic!("missed tower from {eye} to {aim}"));
        city.nearest_ray_hit(eye, aim - eye, distance).is_none()
    };
    let y = cathedral_sim::WALK_Y as f32 + EYE_OFFSET;
    let yard = vec3(238., y + 0.105, 122.);
    let house = vec3(193., y, 88.4);
    let bend = vec3(110., y, 68.4);
    let turn = vec3(77.4, y, 78.);
    for eye in [house, bend, turn] {
        assert!(roads.contains(eye.xz()));
    }
    let shaft = vec3(41.1, 23., 72.);
    assert!(!visible(yard, shaft));
    assert!(visible(bend, shaft));
    for z in [64., 72., 80.] {
        let rail = vec3(42.75, RAIL, z);
        assert!(visible(yard, rail));
        assert!(!visible(house, rail));
        assert!(visible(bend, rail));
        assert!(visible(turn, rail));
    }
    let gradine = vec3(8., y, 129.);
    assert!(visible(gradine, ROOST - Vec3::Y * 0.11));
    assert!(visible(gradine, vec3(37.5, 45., 79.)));
}
