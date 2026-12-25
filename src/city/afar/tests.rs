use super::*;
use crate::{
    city::{built_terraces, gator, terrain_trial::View},
    controller::EYE_OFFSET,
};
use bevy::{
    asset::AssetPlugin, ecs::system::RunSystemOnce, math::primitives::ViewFrustum,
    transform::TransformPlugin,
};
use std::collections::BTreeMap;

/// The places of the corners of a mesh, and its triangles.
fn read(mesh: &Mesh) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("a mesh without places");
    };
    let points = points.iter().copied().map(Vec3::from).collect();
    let corners: Vec<usize> = mesh.indices().unwrap().iter().collect();
    let triangles = corners.chunks_exact(3).map(|t| [t[0], t[1], t[2]]);
    (points, triangles.collect())
}

/// What the form of a mesh covers, as triangles of places.
fn formed(mesh: &Mesh) -> Vec<[Vec3; 3]> {
    let (points, triangles) = read(mesh);
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("a mesh without sides");
    };
    let normals: Vec<Vec3> = normals.iter().copied().map(Vec3::from).collect();
    let triangles: Vec<_> = triangles.iter().map(|t| t.map(|k| k as u32)).collect();
    let form = form::simple(&points, &normals, &triangles);
    let place = |corner: u32| points[form.corners[corner as usize][1] as usize];
    let triangles = form.triangles.iter();
    triangles.map(|t| t.map(place)).collect()
}

fn area(faces: &[[Vec3; 3]]) -> f32 {
    let twice = |[a, b, c]: &[Vec3; 3]| (b - a).cross(c - a).length();
    faces.iter().map(twice).sum::<f32>() * 0.5
}

fn block(size: Vec3) -> Mesh {
    Cuboid::from_size(size).mesh().build()
}

#[test]
fn a_board_keeps_its_two_sides_and_a_rod_is_gone() {
    let board = Vec3::new(2.0, 0.3, 0.05);
    for turn in [0.0, 0.6] {
        let leaning = Quat::from_rotation_z(turn) * Quat::from_rotation_y(turn);
        let faces = formed(&block(board).rotated_by(leaning));
        assert_eq!(faces.len(), 4, "{turn}");
        assert!(
            (area(&faces) - 2.0 * board.x * board.y).abs() < 1e-3,
            "{turn}"
        );
        // Each side lies where it lay.
        let out = leaning * Vec3::Z;
        for corner in faces.iter().flatten() {
            assert!((corner.dot(out).abs() - board.z * 0.5).abs() < 1e-4);
        }
    }
    assert!(formed(&block(Vec3::new(4.0, 0.08, 0.08))).is_empty());
    assert!(formed(&block(Vec3::splat(0.1))).is_empty());
}

/// The posts of the timber framing are 11 cm wide and deeper than that.
#[test]
fn a_post_keeps_the_side_that_one_sees() {
    let faces = formed(&block(Vec3::new(0.11, 3.0, 0.16)));
    for side in [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X] {
        let seen = |[a, b, c]: &&[Vec3; 3]| (b - a).cross(c - a).normalize().dot(side) > 0.9;
        assert_eq!(faces.iter().filter(seen).count(), 2, "{side}");
    }
    let post = Cylinder::new(0.15, 3.0).mesh().resolution(16).build();
    let left = holds(&formed(&post)) / (std::f32::consts::PI * 0.15 * 0.15 * 3.0);
    assert!((0.5..1.0).contains(&left), "{left}");
}

/// Each board is too narrow to be seen alone.
#[test]
fn boards_side_by_side_are_a_wall() {
    let boards = |step: f32| {
        let mut all = block(Vec3::new(0.08, 2.0, 0.025));
        for k in 1..20 {
            let board = block(Vec3::new(0.08, 2.0, 0.025));
            let aside = Vec3::X * step * k as f32;
            all.merge(&board.translated_by(aside)).unwrap();
        }
        let faces = formed(&all);
        let ahead = |[a, b, c]: &&[Vec3; 3]| (b - a).cross(c - a).normalize().z > 0.9;
        area(&faces.iter().filter(ahead).copied().collect::<Vec<_>>())
    };
    let whole = 20.0 * 0.08 * 2.0;
    assert!(boards(0.085) > 0.85 * whole, "{}", boards(0.085));
    assert_eq!(boards(0.6), 0.0);
}

/// How much is within, seen from the middle of a mesh.
fn holds(faces: &[[Vec3; 3]]) -> f32 {
    let six = |[a, b, c]: &[Vec3; 3]| a.dot(b.cross(*c));
    faces.iter().map(six).sum::<f32>() / 6.0
}

#[test]
fn a_round_jar_stays_whole() {
    let jar = Sphere::new(0.5).mesh().uv(32, 18);
    let faces = formed(&jar);
    assert!((40..300).contains(&faces.len()), "{}", faces.len());
    let (points, triangles) = read(&jar);
    let before: Vec<_> = triangles.iter().map(|t| t.map(|k| points[k])).collect();
    let left = holds(&faces) / holds(&before);
    assert!((0.6..1.05).contains(&left), "{left}");
}

/// A wall in three strips, the middle one narrower than what is left out by itself.
#[test]
fn a_narrow_strip_of_a_wall_is_no_gap() {
    let strip = |[low, high]: [f32; 2]| {
        let middle = Vec3::new(0.0, (low + high) * 0.5, 0.0);
        block(Vec3::new(4.0, high - low, 0.0)).translated_by(middle)
    };
    let mut wall = strip([0.0, 1.0]);
    wall.merge(&strip([1.0, 1.08])).unwrap();
    wall.merge(&strip([1.08, 3.0])).unwrap();
    let front = |faces: &[[Vec3; 3]]| {
        let ahead = |[a, b, c]: &&[Vec3; 3]| (b - a).cross(c - a).z > 0.0;
        area(&faces.iter().filter(ahead).copied().collect::<Vec<_>>())
    };
    let left = front(&formed(&wall));
    assert!((left - 12.0).abs() < 1e-3, "{left}");
}

fn at(place: Vec3) -> GlobalTransform {
    GlobalTransform::from_translation(place)
}

#[test]
fn the_shapes_change_places_where_no_part_is_near() {
    let tile = Aabb::from_min_max(Vec3::new(-64.0, 0.0, -64.0), Vec3::new(64.0, 20.0, 64.0));
    let [near, far] = change(&at(Vec3::X * 300.0), &tile, None).unwrap();
    assert_eq!(near.end_margin, far.start_margin);
    assert!(!near.use_aabb && !far.use_aabb);
    let corner = Vec3::new(64.0, 20.0, 64.0).length();
    assert!((NEAR_M..NEAR_M + 5.0).contains(&(near.end_margin.start - corner)));
    assert!(far.is_visible_at_all(1.0e6) && !far.is_abrupt());

    // One that stands far from its middle changes at once, and goes by the middle.
    let aside = Aabb::from_min_max(Vec3::new(200.0, 0.0, 0.0), Vec3::new(210.0, 5.0, 10.0));
    let [near, far] = change(&at(Vec3::ZERO), &aside, None).unwrap();
    assert!(near.use_aabb && far.use_aabb && near.is_abrupt() && far.is_abrupt());
    assert_eq!(near.end_margin, far.start_margin);

    // What is seen up to somewhere is seen as far as before, and what has a shape of its own for
    // far away or is gone by then is left alone.
    let until = |start: f32| VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: start..start + 60.0,
        use_aabb: true,
    };
    let [_, far] = change(&at(Vec3::ZERO), &tile, Some(&until(330.0))).unwrap();
    assert_eq!(far.end_margin, 330.0..390.0);
    assert!(change(&at(Vec3::ZERO), &tile, Some(&until(100.0))).is_none());
    assert!(change(&at(Vec3::ZERO), &aside, Some(&until(330.0))).is_none());
    let own = VisibilityRange::abrupt(60.0, f32::INFINITY);
    assert!(change(&at(Vec3::ZERO), &tile, Some(&own)).is_none());
    let large = at(Vec3::ZERO).mul_transform(Transform::from_scale(Vec3::splat(3.0)));
    assert!(change(&large, &tile, None).is_none());
}

#[test]
fn shapes_made_by_hand_change_places_at_once() {
    let [near, far] = ranges(40.0, 150.0, false).map(Option::unwrap);
    for distance in [0.0, 39.9, 40.0, 90.0, 149.9, 150.0, 400.0] {
        let seen = [&near, &far].map(|range| range.is_visible_at_all(distance));
        assert_eq!(seen, [distance < 40.0, (40.0..150.0).contains(&distance)]);
    }
    let [near, far] = ranges(40.0, f32::INFINITY, true);
    assert!(near.unwrap().is_visible_at_all(1.0e6) && far.is_none());
    assert!(ranges(150.0, 100.0, false)[1].is_none());
}

#[test]
fn a_stack_of_boards_gets_a_simple_shape_and_a_lamp_and_the_church_do_not() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>();
    let world = app.world_mut();
    let mut stack = block(Vec3::new(2.0, 0.05, 0.3));
    for k in 1..50 {
        let board = block(Vec3::new(2.0, 0.05, 0.3));
        let up = Vec3::Y * 0.3 * k as f32;
        stack.merge(&board.translated_by(up)).unwrap();
    }
    let stack = world.resource_mut::<Assets<Mesh>>().add(stack);
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let oak = materials.add(StandardMaterial::default());
    let flame = materials.add(StandardMaterial {
        emissive: LinearRgba::rgb(5.0, 2.0, 0.3),
        ..default()
    });
    let [boards, lamp, church] = [
        ("Boards", &oak),
        ("Lamp", &flame),
        ("Lanthorn stalls", &oak),
    ]
    .map(|(name, material)| {
        let place = Transform::from_xyz(50.0, 1.0, 0.0);
        let mesh = Mesh3d(stack.clone());
        let material = MeshMaterial3d(material.clone());
        let thing = (Name::new(name), mesh, material, place, NotShadowCaster);
        world.spawn(thing).id()
    });
    world.run_system_once(stand_in).unwrap();
    app.update();

    let world = app.world();
    for alone in [lamp, church] {
        assert!(world.get::<Children>(alone).is_none());
        assert!(world.get::<VisibilityRange>(alone).is_none());
    }
    let [simple] = world.get::<Children>(boards).unwrap()[..] else {
        panic!("one simple shape");
    };
    let [near, far] = [boards, simple].map(|thing| world.get::<VisibilityRange>(thing).unwrap());
    assert_eq!(near.end_margin, far.start_margin);
    assert_eq!(
        world.get::<Name>(simple).unwrap().as_str(),
        "Boards from afar"
    );
    assert!(world.get::<NotShadowCaster>(simple).is_some());
    let place = world.get::<GlobalTransform>(simple).unwrap().translation();
    assert_eq!(place, Vec3::new(50.0, 1.0, 0.0));
    let worn = [boards, simple].map(|thing| {
        let material = world.get::<MeshMaterial3d<StandardMaterial>>(thing);
        material.unwrap().0.id()
    });
    assert_eq!(worn, [oak.id(); 2]);
    let shape = world.get::<Mesh3d>(simple).unwrap();
    let shape = world.resource::<Assets<Mesh>>().get(&shape.0).unwrap();
    assert_eq!(triangles(shape), 200);
    let before = world.resource::<Assets<Mesh>>().get(&stack).unwrap();
    let told = |mesh: &Mesh| mesh.attributes().map(|(a, _)| a.id).collect::<Vec<_>>();
    assert_eq!(told(shape), told(before));
}

/// Where the frame time was measured (`features/farten_tillbaka.md`): the feet, and the way the
/// camera looks in degrees.
const MEASURED: [(&str, Vec2, [f32; 2]); 2] = [
    ("Wickmarket", Vec2::new(-17.4, 262.0), [0.0, -4.0]),
    ("The Cut", Vec2::new(-215.5, -166.0), [180.0, 7.0]),
];

/// The triangles of the city that the eye has to draw, by the name of the thing. People, and what
/// is hidden at the moment, are not there.
fn in_sight(
    app: &mut App,
    (_, feet, [yaw, pitch]): (&str, Vec2, [f32; 2]),
) -> BTreeMap<String, usize> {
    let ground = app.world().resource::<View>().ground(feet);
    let turn = Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(pitch.to_radians());
    let eye = Transform::from_xyz(feet.x, ground + 1.0 + EYE_OFFSET, feet.y).with_rotation(turn);
    let lens = Mat4::perspective_infinite_reverse_rh(70_f32.to_radians(), 16.0 / 9.0, 0.05);
    let view = ViewFrustum::from_clip_from_world(&(lens * eye.to_matrix().inverse()));
    let mut drawn = app.world_mut().query::<(
        &Name,
        &Mesh3d,
        &GlobalTransform,
        Option<&VisibilityRange>,
        Option<&Aabb>,
    )>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut rows = BTreeMap::new();
    for (name, mesh, place, range, bounds) in drawn.iter(world) {
        let Some(mesh) = meshes.get(&mesh.0) else {
            continue;
        };
        let Some(bounds) = bounds.copied().or_else(|| mesh.compute_aabb()) else {
            continue;
        };
        let from = match range {
            Some(range) if range.use_aabb => place.transform_point(bounds.center.into()),
            _ => place.translation(),
        };
        let away = from.distance(eye.translation);
        let seen = range.is_none_or(|range| range.is_visible_at_all(away));
        let affine = place.affine();
        let within = view.half_spaces.iter().take(4).all(|side| {
            let middle = affine.transform_point3a(bounds.center);
            let normal = side.normal();
            let reach = (affine.matrix3.transpose() * normal)
                .abs()
                .dot(bounds.half_extents);
            normal.dot(middle) + side.d() + reach > 0.0
        });
        if seen && within {
            let name = name.split(" [").next().unwrap_or_default();
            let name = name.trim_end_matches(" from afar").to_owned();
            *rows.entry(name).or_insert(0) += triangles(mesh);
        }
    }
    rows
}

/// The whole city, as it is built and laid. Prints what every thing costs where it was measured.
#[test]
fn the_city_is_drawn_in_fewer_corners_from_where_it_was_measured() {
    let mut app = built_terraces();
    app.add_plugins(TransformPlugin);
    gator::lay_in(&mut app);
    app.update();
    let before = MEASURED.map(|place| in_sight(&mut app, place));
    app.world_mut().run_system_once(stand_in).unwrap();
    app.update();
    let after = MEASURED.map(|place| in_sight(&mut app, place));
    for ((name, ..), (before, after)) in MEASURED.iter().zip(before.iter().zip(&after)) {
        let mut rows: Vec<_> = before.iter().collect();
        rows.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        for (thing, count) in rows.into_iter().take(40) {
            let left = after.get(thing).unwrap_or(&0);
            eprintln!("AFAR_ROW {name}\t{thing}\t{count}\t{left}");
        }
        let [before, after] = [before, after].map(|rows| rows.values().sum::<usize>());
        eprintln!("AFAR_SIGHT {name} before={before} after={after}");
        // The church and the walls stay, and are half of it.
        assert!(after * 100 < before * 85, "{name}: {before} {after}");
    }

    // Every simple shape begins where the fine one ends, and no part of it is nearer than it may.
    let mut pairs = app
        .world_mut()
        .query::<(&Name, &ChildOf, &Aabb, &GlobalTransform, &VisibilityRange)>();
    let world = app.world();
    let mut count = 0;
    for (name, of, bounds, place, far) in pairs.iter(world) {
        if !name.ends_with(" from afar") {
            continue;
        }
        let near = world.get::<VisibilityRange>(of.parent()).unwrap();
        assert_eq!(near.end_margin, far.start_margin, "{name}");
        assert_eq!(near.use_aabb, far.use_aabb, "{name}");
        let from = if far.use_aabb {
            place.transform_point(bounds.center.into())
        } else {
            place.translation()
        };
        for corner in 0..8 {
            let side = BVec3::new(corner & 1 != 0, corner & 2 != 0, corner & 4 != 0);
            let [low, high] = [bounds.min(), bounds.max()].map(Vec3::from);
            let corner = place.transform_point(Vec3::select(side, high, low));
            let nearest = far.start_margin.start - corner.distance(from);
            assert!(nearest >= NEAR_M - 0.1, "{name}: {nearest}");
        }
        count += 1;
    }
    eprintln!("AFAR_PAIRS {count}");
    assert!(count > 100, "{count}");
}
