use super::*;
use crate::{
    city::{
        BATCH_TILE_M, add_moulding, add_oriented_box, built_terraces, gator,
        split_batch_into_tiles, terrain_trial::View,
    },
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
    let mut places: Vec<Vec3> = form.corners.iter().map(|k| points[k[1] as usize]).collect();
    for (corner, at) in form.moved {
        places[corner as usize] = at;
    }
    let place = |corner: u32| places[corner as usize];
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

/// A stone in a wall is a face with worn edges round it and nothing behind. From far away it is as
/// wide as it was, and as far out.
#[test]
fn a_stone_in_a_wall_is_its_face() {
    let foot = [[0.0, 0.0], [0.7, 0.0], [0.7, 0.4], [0.0, 0.4]];
    let stone = |out: f32| {
        let mut mesh = MeshData::default();
        let front = foot.map(|[x, y]| {
            let inward =
                |at: f32, wide: f32| if at > 0.0 { at - 0.05 } else { at + 0.05 }.min(wide);
            [inward(x, 0.7), inward(y, 0.4), out]
        });
        let mut quad = |corners: [[f32; 3]; 4], normal: Vec3| {
            let first = mesh.positions.len() as u32;
            for corner in corners {
                mesh.vertex(Vec3::from(corner), normal, Vec2::ZERO);
            }
            let told = [0, 1, 2, 0, 2, 3].map(|k| first + k);
            mesh.indices.extend_from_slice(&told);
        };
        quad(front, Vec3::Z);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let [a, b] = [i, j].map(|k: usize| [foot[k][0], foot[k][1], 0.0]);
            let side = Vec3::new(b[1] - a[1], a[0] - b[0], 0.0).normalize();
            quad([a, b, front[j], front[i]], (side + Vec3::Z).normalize());
        }
        mesh.into_mesh()
    };
    for turn in [Quat::IDENTITY, Quat::from_rotation_y(0.7)] {
        let faces = formed(&stone(0.03).rotated_by(turn));
        assert_eq!(faces.len(), 2, "{turn}");
        assert!((area(&faces) - 0.28).abs() < 1e-3, "{}", area(&faces));
        for corner in faces.iter().flatten() {
            let out = corner.dot(turn * Vec3::Z);
            assert!((out - 0.03).abs() < 1e-4, "{out}");
        }
    }
    // One that stands out by a hand is a block.
    assert!(formed(&stone(0.12)).len() > 2);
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
    wall.merge(&strip([1.08, 2.9])).unwrap();
    let front = |faces: &[[Vec3; 3]]| {
        let ahead = |[a, b, c]: &&[Vec3; 3]| (b - a).cross(c - a).z > 0.0;
        area(&faces.iter().filter(ahead).copied().collect::<Vec<_>>())
    };
    let left = front(&formed(&wall));
    assert!((left - 11.6).abs() < 1e-3, "{left}");

    // Broad both ways, it is not touched at all.
    wall.merge(&strip([2.9, 5.0])).unwrap();
    let faces = formed(&wall);
    assert_eq!(faces.len(), 16);
    assert!((front(&faces) - 20.0).abs() < 1e-3);
}

fn at(place: Vec3) -> GlobalTransform {
    GlobalTransform::from_translation(place)
}

#[test]
fn the_shapes_change_places_where_no_part_is_near() {
    let tile = Aabb::from_min_max(Vec3::new(-64.0, 0.0, -64.0), Vec3::new(64.0, 20.0, 64.0));
    let [near, far] = change(&at(Vec3::X * 300.0), &tile, None, Cut::Things).unwrap();
    assert_eq!(near.end_margin, far.start_margin);
    assert!(!near.use_aabb && !far.use_aabb);
    let corner = Vec3::new(64.0, 20.0, 64.0).length();
    assert!((NEAR_M..NEAR_M + 5.0).contains(&(near.end_margin.start - corner)));
    assert!(far.is_visible_at_all(1.0e6) && !far.is_abrupt());

    // One that stands far from its middle changes at once, and goes by the middle.
    let aside = Aabb::from_min_max(Vec3::new(200.0, 0.0, 0.0), Vec3::new(210.0, 5.0, 10.0));
    let [near, far] = change(&at(Vec3::ZERO), &aside, None, Cut::Things).unwrap();
    assert!(near.use_aabb && far.use_aabb && near.is_abrupt() && far.is_abrupt());
    assert_eq!(near.end_margin, far.start_margin);

    // But one that fades out later goes by its place, as those dots do: so does the woodwork
    // of a tile that has houses in one corner only.
    let corner = Aabb::from_min_max(Vec3::new(20.0, 0.0, 20.0), Vec3::new(64.0, 20.0, 64.0));
    let fading = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 430.0..490.0,
        use_aabb: true,
    };
    let [near, far] = change(&at(Vec3::ZERO), &corner, Some(&fading), Cut::Things).unwrap();
    assert!(!near.use_aabb && !far.use_aabb && !near.is_abrupt());
    assert_eq!(near.end_margin, far.start_margin);
    assert_eq!(far.end_margin, 430.0..490.0);
    let reach = Vec3::new(64.0, 20.0, 64.0).length();
    assert!((NEAR_M..NEAR_M + 5.0).contains(&(near.end_margin.start - reach)));
    let [near, _] = change(&at(Vec3::ZERO), &corner, None, Cut::Things).unwrap();
    assert!(near.use_aabb && near.is_abrupt());

    // What is seen up to somewhere is seen as far as before, and what has a shape of its own for
    // far away or is gone by then is left alone.
    let until = |start: f32| VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: start..start + 60.0,
        use_aabb: true,
    };
    let [_, far] = change(&at(Vec3::ZERO), &tile, Some(&until(330.0)), Cut::Things).unwrap();
    assert_eq!(far.end_margin, 330.0..390.0);
    assert!(change(&at(Vec3::ZERO), &tile, Some(&until(100.0)), Cut::Things).is_none());
    assert!(change(&at(Vec3::ZERO), &aside, Some(&until(330.0)), Cut::Things).is_none());
    let own = VisibilityRange::abrupt(60.0, f32::INFINITY);
    assert!(change(&at(Vec3::ZERO), &tile, Some(&own), Cut::Things).is_none());
    let large = at(Vec3::ZERO).mul_transform(Transform::from_scale(Vec3::splat(3.0)));
    assert!(change(&large, &tile, None, Cut::Things).is_none());

    // The ground changes at once, wherever it stands.
    let [near, far] = change(&at(Vec3::ZERO), &tile, None, Cut::Ground).unwrap();
    assert!(near.is_abrupt() && far.is_abrupt());
    assert_eq!(near.end_margin, far.start_margin);
}

#[test]
fn the_lever_takes_back_all_or_what_came_last() {
    assert_eq!(Fine::of(None), Fine::Nothing);
    assert_eq!(Fine::of(Some("1")), Fine::Everything);
    assert_eq!(Fine::of(Some("2")), Fine::GroundAndHouses);
    assert_eq!(Fine::of(Some("3")), Fine::Church);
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

/// Ground in squares of two metres, as high as it is told to be.
fn ground(high: impl Fn(Vec2) -> f32) -> (Vec<thin::Told>, Vec<[u32; 3]>) {
    const SIDE: u32 = 33;
    let corner = |x: u32, z: u32| {
        let at = Vec2::new(x as f32, z as f32) * 2.0;
        let slope = |step: Vec2| (high(at + step * 0.01) - high(at - step * 0.01)) / 0.02;
        let normal = Vec3::new(-slope(Vec2::X), 1.0, -slope(Vec2::Y)).normalize();
        let mut told = [1.0; 14];
        told[..3].copy_from_slice(&[at.x, high(at), at.y]);
        told[3..6].copy_from_slice(&normal.to_array());
        told[6..10].copy_from_slice(&[at.x / 7.0, at.y / 7.0, 0.0, 0.0]);
        told
    };
    let all = (0..SIDE * SIDE).map(|k| corner(k / SIDE, k % SIDE));
    let squares = (0..SIDE * SIDE).filter(|k| k / SIDE < SIDE - 1 && k % SIDE < SIDE - 1);
    let faces = squares.flat_map(|k| [[k, k + 1, k + SIDE + 1], [k, k + SIDE + 1, k + SIDE]]);
    (all.collect(), faces.collect())
}

/// How large the faces are in the plan, whichever way they are turned. It is the same as before if
/// there is no gap and nothing lies double.
fn plan_area(told: &[thin::Told], form: &Form) -> f32 {
    let place = |corner: u32| {
        let told = told[form.corners[corner as usize][1] as usize];
        Vec3::new(told[0], told[1], told[2])
    };
    let faces = form.triangles.iter().map(|face| face.map(place));
    faces
        .map(|[a, b, c]| (b - a).cross(c - a).y.abs() * 0.5)
        .sum()
}

#[test]
fn even_ground_is_drawn_in_large_pieces_and_its_edge_stays() {
    type High = fn(Vec2) -> f32;
    let level: High = |_| 3.0;
    let slope: High = |at| at.x * 0.08 + at.y * 0.02;
    let hill: High = |at| 6.0 * (-at.distance_squared(Vec2::splat(32.0)) / 400.0).exp();
    for (high, most) in [(level, 200), (slope, 200), (hill, 1800)] {
        let (told, faces) = ground(high);
        let form = thin::form(&told, &faces);
        assert!(form.triangles.len() < most, "{}", form.triangles.len());
        assert!((plan_area(&told, &form) - 64.0 * 64.0).abs() < 0.5);
        // The next piece of the city goes on from every corner of the edge.
        let edge = |told: &thin::Told| {
            [told[0], told[2]]
                .iter()
                .any(|at| *at == 0.0 || *at == 64.0)
        };
        let kept = form.corners.iter().filter(|k| edge(&told[k[1] as usize]));
        assert_eq!(kept.count(), 128);
        // And between them it is as high as it was.
        for face in &form.triangles {
            let [a, b, c] = face.map(|k| told[form.corners[k as usize][1] as usize]);
            let [x, y, z] = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
            let off = (high(Vec2::new(x, z)) - y).abs();
            assert!(off < 0.04, "{off}");
        }
    }
}

/// Two fields of another colour meet in corners of their own, as streets and yards do.
#[test]
fn the_line_between_two_kinds_of_ground_stays() {
    let (mut told, mut faces) = ground(|_| 0.0);
    let (other, more) = ground(|_| 0.0);
    let first = told.len() as u32;
    told.extend(other.into_iter().map(|mut told| {
        told[0] += 64.0;
        told[10] = 0.5;
        told
    }));
    faces.extend(
        more.into_iter()
            .map(|face| face.map(|corner| corner + first)),
    );
    let form = thin::form(&told, &faces);
    let line = form
        .corners
        .iter()
        .filter(|k| told[k[1] as usize][0] == 64.0);
    assert_eq!(line.count(), 2 * 33);
    assert!((plan_area(&told, &form) - 2.0 * 64.0 * 64.0).abs() < 0.5);
}

/// A window, a post on the wall and a wall: what the builders say is small is left out, tile by
/// tile, and nothing else.
#[test]
fn what_is_built_finely_is_gone_far_away() {
    let mut mesh = MeshData::default();
    assert!(mesh.from_afar().is_none());
    let along = Vec2::X;
    add_oriented_box(&mut mesh, Vec3::ZERO, Vec3::ONE, along);
    add_moulding(&mut mesh, Vec3::X * 5.0, Vec3::ONE, along, Vec3::Z);
    mesh.finely(|mesh| {
        add_moulding(mesh, Vec3::X * 9.0, Vec3::ONE, along, Vec3::Z);
    });
    add_moulding(&mut mesh, Vec3::X * 200.0, Vec3::ONE, along, Vec3::NEG_Z);
    let far = mesh.from_afar().unwrap();
    // A box of twelve, and the front of each of the two others.
    assert_eq!(far.indices.len(), 3 * (12 + 2 + 2));
    assert_eq!(far.positions.len(), 24 + 4 + 4);
    assert!(
        far.normals[24..28]
            .iter()
            .all(|out| *out == [0.0, 0.0, 1.0])
    );
    assert!(far.normals[28..].iter().all(|out| *out == [0.0, 0.0, -1.0]));
    let tiles = split_batch_into_tiles(mesh, BATCH_TILE_M);
    let left = tiles.iter().map(|(.., tile)| {
        let far = tile.from_afar().map_or(0, |far| far.triangles());
        (tile.triangles(), far)
    });
    // The first box stands on both sides of the line between two tiles.
    let left = left.fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    assert_eq!(left.0, 48);
    assert!((4..=16).contains(&left.1));
}

/// Where the frame time was measured (`features/implemented/farten_tillbaka.md`): the feet, the way the camera
/// looks in degrees, and how many triangles of the city it may have to draw there.
///
/// That is a little over what it was when this was written. It is the cost that counts and not how
/// much the rule takes away: every new place that is light from afar makes that a smaller part.
/// Does it fail, look in the rows for what is new and give it a simple shape for far away.
const MEASURED: [(&str, Vec2, [f32; 2], usize); 2] = [
    (
        "Wickmarket",
        Vec2::new(-17.4, 262.0),
        [0.0, -4.0],
        3_230_000,
    ),
    (
        "The Cut",
        Vec2::new(-215.5, -166.0),
        [180.0, 7.0],
        2_320_000,
    ),
];

/// The triangles of the city that the eye has to draw, by the name of the thing. People, and what
/// is hidden at the moment, are not there.
fn in_sight(
    app: &mut App,
    (_, feet, [yaw, pitch], _): (&str, Vec2, [f32; 2], usize),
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
        Option<&Visibility>,
    )>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut rows = BTreeMap::new();
    for (name, mesh, place, range, bounds, shown) in drawn.iter(world) {
        // The rooms of the Hungry Ox, which are there only for whoever looks into them.
        if shown == Some(&Visibility::Hidden) {
            continue;
        }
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

/// The whole city, as it is built and laid. Prints what every thing costs where it was measured,
/// and tells all that is wrong at once, for it takes long to build.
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
    let mut wrong = Vec::new();
    for ((name, .., most), (before, after)) in MEASURED.iter().zip(before.iter().zip(&after)) {
        let mut rows: Vec<_> = before.iter().collect();
        rows.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        for (thing, count) in rows.into_iter().take(40) {
            let left = after.get(thing).unwrap_or(&0);
            eprintln!("AFAR_ROW {name}\t{thing}\t{count}\t{left}");
        }
        let [before, after] = [before, after].map(|rows| rows.values().sum::<usize>());
        eprintln!("AFAR_SIGHT {name} before={before} after={after}");
        if after > *most {
            wrong.push(format!("{name}: {after} triangles, and {most} are allowed"));
        }
    }

    // Every simple shape begins where the fine one ends, and no part of it is nearer than it may.
    let mut pairs = app.world_mut().query::<(
        Entity,
        &Name,
        &ChildOf,
        &Aabb,
        &GlobalTransform,
        &VisibilityRange,
    )>();
    let world = app.world();
    let [mut count, mut fields] = [0; 2];
    for (thing, name, of, bounds, place, far) in pairs.iter(world) {
        if !name.ends_with(" from afar") {
            continue;
        }
        let near = world.get::<VisibilityRange>(of.parent()).unwrap();
        if (&near.end_margin, near.use_aabb) != (&far.start_margin, far.use_aabb) {
            let [ends, begins] = [&near.end_margin, &far.start_margin];
            wrong.push(format!("{name} begins at {begins:?} and not at {ends:?}"));
        }
        let from = if far.use_aabb {
            place.transform_point(bounds.center.into())
        } else {
            place.translation()
        };
        let furthest = (0..8).map(|corner| {
            let side = BVec3::new(corner & 1 != 0, corner & 2 != 0, corner & 4 != 0);
            let [low, high] = [bounds.min(), bounds.max()].map(Vec3::from);
            let corner = place.transform_point(Vec3::select(side, high, low));
            corner.distance(from)
        });
        let nearest = far.start_margin.start - furthest.fold(0.0, f32::max);
        if nearest < NEAR_M - 0.1 {
            wrong.push(format!("{name} is seen from {nearest} m"));
        }
        count += 1;
        // The ground covers what it did, without a gap.
        if world.get::<MeshMaterial3d<Ground>>(of.parent()).is_some() {
            let [fine, simple] = [of.parent(), thing].map(|thing| {
                let mesh = world.get::<Mesh3d>(thing).unwrap();
                let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
                let (points, faces) = read(mesh);
                let corners = faces.iter().map(|face| face.map(|k| points[k]));
                let up = corners.map(|[a, b, c]| (b - a).cross(c - a).y.abs() * 0.5);
                up.map(f64::from).sum::<f64>()
            });
            if (fine - simple).abs() >= 1.0 {
                wrong.push(format!("{name} covers {simple} m² and not {fine}"));
            }
            fields += 1;
        }
    }
    eprintln!("AFAR_FIELDS {fields}");
    eprintln!("AFAR_PAIRS {count}");
    if fields <= 20 || count <= 100 {
        wrong.push(format!(
            "only {count} simple shapes, {fields} of the ground"
        ));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
