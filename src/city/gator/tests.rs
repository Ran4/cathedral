//! The look of every house against its neighbours and against the walls as they are built, and the
//! pictures of the streets against the plan. What the two shaders make of it no test sees:
//! `scripts/gator/look.py` draws it.

use super::*;
use crate::city::{
    CollisionWorld, add_building_walls, add_extruded_walls, add_jettied_walls, build_city,
    building_verticals, built_terraces, coswald, create_materials, door_edges, jetty_bands, plan,
    point_in_polygon, reactive_materials, segment_distance_squared, terrain_trial, wall_kind,
};
use crate::materials::{WindowGlassMaterial, rows_over};
use bevy::{
    asset::AssetPlugin,
    image::{CompressedImageFormats, ImageType},
    mesh::VertexAttributeValues,
    render::render_resource::{BindlessResourceType, TextureViewDimension},
};
use cathedral_sim::{NavData, round::wagon_days, terrain};
use std::path::Path;

/// The street seen from a place on a wall, on level ground.
fn level(_: Vec2) -> f32 {
    0.0
}

/// The parts of a wall face two pieces of glass wide, with a door between them.
fn facade() -> Vec<FacadeOpening> {
    let window = |along: f32| FacadeOpening {
        along,
        center_y: 4.0,
        width: 1.0,
        height: 1.4,
        hash: 0,
        kind: OpeningKind::Window { shutters: false },
    };
    let door = FacadeOpening {
        along: 5.0,
        center_y: 1.25,
        width: 1.35,
        height: 2.5,
        hash: 0,
        kind: OpeningKind::Door,
    };
    vec![window(3.0), door, window(7.0)]
}

fn area(mesh: &MeshData) -> f32 {
    let place = |i: u32| Vec3::from_array(mesh.positions[i as usize]);
    let faces = mesh.indices.chunks_exact(3);
    faces
        .map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(place);
            (b - a).cross(c - a).length() * 0.5
        })
        .sum()
}

#[test]
fn few_neighbours_are_washed_alike_and_the_town_is_darker_than_it_was() {
    let plan = plan::load();
    let washed: Vec<_> = plan
        .buildings
        .iter()
        .filter(|b| {
            matches!(
                b.material.as_str(),
                "plaster" | "half_timber" | "stone_timber"
            )
        })
        .map(|b| {
            let middle = b.polygon.iter().map(|p| Vec2::from_array(*p)).sum::<Vec2>();
            (middle / b.polygon.len() as f32, Look::of(b))
        })
        .collect();
    let (mut pairs, mut alike) = (0, 0);
    for (i, (at, look)) in washed.iter().enumerate() {
        for (beside, other) in &washed[i + 1..] {
            if at.distance(*beside) < 16.0 {
                pairs += 1;
                let same = |k: usize| (look.wash[k] / other.wash[k] - 1.0).abs() < 0.10;
                alike += usize::from((0..3).all(same));
            }
        }
    }
    eprintln!("GATOR_PAIRS {alike} of {pairs} alike");
    assert!(pairs > 500, "{pairs}");
    assert!(alike * 10 < pairs, "{alike} of {pairs}");

    let light = |colour: Colour| {
        let [r, g, b]: Colour = std::array::from_fn(|k| colour[k] * PLASTER[k]);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let mean = washed.iter().map(|(_, look)| light(look.wash)).sum::<f32>() / washed.len() as f32;
    // As it was, the plaster gave back 0.29 of the light on every house.
    assert!((0.13..0.21).contains(&mean), "{mean}");
    for (_, look) in &washed {
        assert!((0.07..0.36).contains(&light(look.wash)));
        assert!((0.02..=1.0).contains(&look.age));
    }
    // Every third house is looked after.
    let kept = washed.iter().filter(|(_, look)| look.age < 0.17).count();
    let share = kept as f32 / washed.len() as f32;
    assert!((share - KEPT).abs() < 0.06, "{share}");
}

#[test]
fn the_rain_runs_from_every_sill_and_leaves_the_wall_whole() {
    let square = [[0.0, 0.0], [10.0, 0.0], [10.0, 8.0], [0.0, 8.0]];
    let openings = [facade(), vec![], vec![], vec![]];
    let mut wall = MeshData::default();
    add_extruded_walls(&mut wall, &square, 0.65, 6.0, 0.0, &openings);
    assert_eq!(wall.uvs_b.len(), wall.positions.len());
    let holes = 2.0 * 1.0 * 1.4 + 1.35 * (2.5 - 0.65);
    let wanted = 36.0 * (6.0 - 0.65) - holes;
    assert!(
        (area(&wall) - wanted).abs() < 0.01,
        "{} {wanted}",
        area(&wall)
    );

    // What the shader gets at a place on the face with the windows, and how it takes it.
    let run = |x: f32, y: f32| {
        let at = Vec2::new(x, y);
        let on_it = wall.indices.chunks_exact(3).find_map(|t| {
            let place = |k: usize| Vec3::from_array(wall.positions[t[k] as usize]);
            let [a, b, c] = [place(0), place(1), place(2)];
            if [a, b, c].iter().any(|p| p.z.abs() > 1e-4) {
                return None;
            }
            let whole = (b - a).truncate().perp_dot((c - a).truncate());
            let part = |p: Vec3, q: Vec3| (p.truncate() - at).perp_dot(q.truncate() - at) / whole;
            let shares = [part(b, c), part(c, a), part(a, b)];
            let wet = |k: usize| wall.uvs_b[t[k] as usize][1] * shares[k];
            let inside = shares.iter().all(|share| *share >= -1e-4);
            inside.then(|| (0..3).map(wet).sum::<f32>())
        });
        on_it.unwrap().clamp(0.0, 0.95)
    };
    let sill = 4.0 - 0.7;
    for middle in [3.0, 7.0] {
        // Under the sill it is as wet as it gets. It is dry beside it and at the end of the run.
        assert!(run(middle, sill - 0.05) > 0.9);
        assert!(run(middle, sill - 0.9) > 0.5);
        assert!(run(middle, sill - SILL_RUN_M + 0.02) < 0.05);
        for beside in [-0.5 - BESIDE_M - 0.02, 0.5 + BESIDE_M + 0.02] {
            assert!(run(middle + beside, sill - 0.05) < 0.01);
        }
    }
    assert_eq!(run(5.0, sill - 0.05), 0.0);
    // Beside a window the wall is dry right to the sill.
    let above = wall.indices.chunks_exact(3).filter(|t| {
        let heights = [t[0], t[1], t[2]].map(|i| wall.positions[i as usize][1]);
        heights.iter().sum::<f32>() / 3.0 > sill
    });
    let mut above = above.flatten().map(|&i| wall.uvs_b[i as usize][1]);
    assert!(above.all(|wet| wet == 0.0));
    // From far away it is the same wall without the runs.
    let far = without_runs(&wall);
    assert!((area(&far) - wanted).abs() < 0.01, "{}", area(&far));
    assert_eq!(far.uvs_b.len(), far.positions.len());
    let [near_faces, far_faces] = [&wall, &far].map(|mesh| mesh.indices.len() / 3);
    eprintln!("GATOR_FAR {far_faces} of {near_faces}");
    assert!(
        far_faces * 6 < near_faces * 5,
        "{far_faces} of {near_faces}"
    );
    assert!(far.uvs_b.iter().all(|wet| wet[1] < 0.5));
    // Nothing drips from a door, and nothing on a wall without windows.
    let elsewhere = wall
        .positions
        .iter()
        .zip(&wall.uvs_b)
        .filter(|(p, _)| p[2] > 0.1);
    assert!(elsewhere.map(|(_, wet)| wet[1]).all(|wet| wet == 0.0));
}

#[test]
fn a_course_of_stone_lies_under_the_plaster_and_stops_at_the_door() {
    let square = [[0.0, 0.0], [10.0, 0.0], [10.0, 8.0], [0.0, 8.0]];
    let mut turned = square;
    turned.reverse();
    for ring in [square, turned] {
        let mut stone = MeshData::default();
        add_course(&mut stone, &ring, 0.65, &[facade(), vec![], vec![], vec![]]);
        for t in stone.indices.chunks_exact(3) {
            let [a, b, c] =
                [t[0], t[1], t[2]].map(|corner| Vec3::from_array(stone.positions[corner as usize]));
            let normal = Vec3::from_array(stone.normals[t[0] as usize]);
            assert!((b - a).cross(c - a).normalize().dot(normal) > 0.99);
        }
        // The first wall of the ring has the door in its middle, two thirds of a metre to
        // either side. Round the corners the pieces meet.
        let door = ring[0][1];
        let mut round = [0, 0];
        for [x, y, z] in &stone.positions {
            let (dx, dz) = (-x.min(10.0 - x), -z.min(8.0 - z));
            assert!(dx.max(dz) > -1e-4 && dx.max(dz) < 0.0451, "{x} {z}");
            assert!((0.56..0.68).contains(y), "{y}");
            assert!(
                (z - door).abs() > 0.05 || (x - 5.0).abs() > 0.674,
                "{x} {z}"
            );
            round[0] += usize::from(dx > 0.04 && dz > 0.04);
            round[1] += usize::from((x - 5.0).abs() < 0.676 && (z - door).abs() < 0.05);
        }
        // Two pieces with two corners and two faces each at every corner of the house, and
        // at each side of the door the three faces and the end.
        assert_eq!(round, [4 * 2 * 4, 2 * (6 + 4)]);
    }
}

#[test]
fn a_house_is_dressed_once_and_its_neighbour_not_at_all() {
    let plan = plan::load();
    let jettied = |b: &&Building| {
        let (base, eave) = building_verticals(b);
        jetty_bands(b, base, eave).is_some()
    };
    let houses: Vec<_> = plan.buildings.iter().filter(jettied).take(2).collect();
    let (mut walls, mut roofs) = (BTreeMap::new(), BTreeMap::new());
    let [mut bases, mut frames, mut framing] = [(); 3].map(|_| MeshData::default());
    let mut first = None;
    for house in houses {
        let before = Before::house(&walls, &roofs, [&bases, &frames, &framing]);
        let from = walls
            .get(&WallKind::Plaster)
            .map_or(0, |m: &MeshData| m.positions.len());
        let (base, eave) = building_verticals(house);
        let bands = jetty_bands(house, base, eave).unwrap();
        let openings = vec![facade(); house.polygon.len()];
        let tint = building_tint(house);
        add_jettied_walls(
            &mut walls,
            &mut frames,
            &mut framing,
            stable_hash(&house.id),
            &bands,
            tint,
            base,
            &openings,
        );
        let undressed = walls[&WallKind::Plaster].colors[from..].to_vec();
        before.dress(
            house,
            eave,
            Batches {
                walls: &mut walls,
                roofs: &mut roofs,
                bases: &mut bases,
                frames: &mut frames,
                framing: &mut framing,
            },
            &level,
        );
        let look = Look::of(house);
        let plaster = &walls[&WallKind::Plaster];
        assert_eq!(plaster.uvs_b.len(), plaster.positions.len());
        for (corner, before) in (from..).zip(&undressed) {
            let (now, [high, run]) = (plaster.colors[corner], plaster.uvs_b[corner]);
            assert_eq!(now[3], look.age);
            assert!((now[1] / before[1] - look.wash[1] / tint[1]).abs() < 1e-3);
            assert_eq!(high, plaster.positions[corner][1]);
            assert!(run.is_finite() && run <= RUN_MOST, "{run}");
        }
        // Rain comes off the eaves, whatever the wall under them has.
        let top = (from..plaster.positions.len())
            .filter(|&i| plaster.normals[i][1] == 0.0 && plaster.positions[i][1] == eave);
        assert!(top.clone().count() > 3);
        assert!(top.clone().all(|i| plaster.uvs_b[i][1] >= 0.75));

        // The second house has not touched the first.
        match &first {
            None => first = Some(plaster.colors.clone()),
            Some(first) => assert_eq!(first[..], plaster.colors[..from]),
        }
    }
    assert!(roofs.is_empty());

    // The grain goes along every beam and every stud.
    let [along, across] = grain(&framing);
    assert!(along > 200, "{along}");
    assert_eq!(across, 0);
}

/// How many of the long faces of these timbers have the grain along them, and how many across.
fn grain(timbers: &MeshData) -> [usize; 2] {
    // A third of a millimetre of wood. The strip under the eaves has a single line of the picture
    // on its underside, and what is left of its width there is rounding.
    const NO_WIDTH: f32 = 1e-4;
    let (mut along, mut across) = (0, 0);
    for t in timbers.indices.chunks_exact(3) {
        let place = |i: usize| Vec3::from_array(timbers.positions[t[i] as usize]);
        let picture = |i: usize| Vec2::from_array(timbers.uvs[t[i] as usize]);
        let sides = [(0, 1), (1, 2), (2, 0)];
        let long = |(a, b): &(usize, usize)| place(*a).distance(place(*b));
        let (a, b) = *sides
            .iter()
            .max_by(|p, q| long(p).total_cmp(&long(q)))
            .unwrap();
        let way = (picture(b) - picture(a)).abs();
        if long(&(a, b)) > 1.0 {
            along += usize::from(way.y > way.x);
            across += usize::from(way.y <= way.x);
            // The longest side is the diagonal. The shortest lies across the grain.
            let (c, d) = *sides
                .iter()
                .min_by(|p, q| long(p).total_cmp(&long(q)))
                .unwrap();
            let over = (picture(d) - picture(c)).abs();
            across += usize::from(over.y > over.x.max(NO_WIDTH));
        }
    }
    [along, across]
}

/// All of them, for which two come first in the plan changes with every street that gets its
/// fronts.
#[test]
fn the_grain_goes_along_the_timbers_of_every_house() {
    let mut houses = [0, 0];
    for house in &plan::load().buildings {
        if wall_kind(&house.material) != WallKind::HalfTimber {
            continue;
        }
        let (mut walls, mut roofs) = (BTreeMap::new(), BTreeMap::new());
        let [mut bases, mut frames, mut framing] = [(); 3].map(|_| MeshData::default());
        let before = Before::house(&walls, &roofs, [&bases, &frames, &framing]);
        let (base, eave) = building_verticals(house);
        let tint = building_tint(house);
        let blind = vec![Vec::new(); house.polygon.len()];
        let bands = jetty_bands(house, base, eave);
        houses[usize::from(bands.is_some())] += 1;
        match bands {
            Some(bands) => add_jettied_walls(
                &mut walls,
                &mut frames,
                &mut framing,
                stable_hash(&house.id),
                &bands,
                tint,
                base,
                &blind,
            ),
            None => add_building_walls(
                &mut walls,
                &mut framing,
                house,
                WallKind::HalfTimber,
                base,
                eave,
                0.65,
                tint,
                &blind,
                &blind,
                &[],
            ),
        }
        before.dress(
            house,
            eave,
            Batches {
                walls: &mut walls,
                roofs: &mut roofs,
                bases: &mut bases,
                frames: &mut frames,
                framing: &mut framing,
            },
            &level,
        );
        let [along, across] = grain(&framing);
        assert!(
            along > 0 && across == 0,
            "{}: {along} along, {across} across",
            house.id
        );
    }
    // Those that do not step out over the street, and those that do. The latter grow fewer with
    // every street that gets its fronts.
    assert!(houses[0] + houses[1] > 600 && houses[1] > 0, "{houses:?}");
}

/// Every wall of the city knows how high over its street it is.
fn walls_know_their_street(mut app: App) -> App {
    app.update();
    let mut named = app.world_mut().query::<(&Name, &Mesh3d)>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let (mut corners, mut low, mut wet) = (0, 0, 0);
    for (name, mesh) in named.iter(world) {
        let house = ["Plastered", "Fieldstone", "Limestone", "Half-timbered"]
            .iter()
            .any(|kind| name.starts_with(&format!("{kind} buildings")));
        if !house && !name.starts_with("House footings") {
            continue;
        }
        let mesh = meshes.get(&mesh.0).unwrap();
        let (
            Some(VertexAttributeValues::Float32x2(seconds)),
            Some(VertexAttributeValues::Float32x4(colours)),
        ) = (
            mesh.attribute(Mesh::ATTRIBUTE_UV_1),
            mesh.attribute(Mesh::ATTRIBUTE_COLOR),
        )
        else {
            panic!("{name} has no height or no age");
        };
        assert_eq!(seconds.len(), mesh.count_vertices(), "{name}");
        for ([high, run], [.., age]) in seconds.iter().zip(colours) {
            assert!((-6.0..40.0).contains(high), "{name}: {high}");
            assert!(run.is_finite() && *run <= RUN_MOST, "{name}: {run}");
            assert!((0.02..=1.0).contains(age), "{name}: {age}");
            corners += 1;
            low += usize::from(high.abs() < 0.6);
            wet += usize::from(*run > 0.9);
        }
    }
    eprintln!("GATOR_WALLS corners={corners} low={low} wet={wet}");
    assert!(corners > 50_000, "{corners}");
    assert!(low > 5_000, "{low}");
    assert!(wet > 5_000, "{wet}");
    app
}

#[test]
fn every_wall_of_the_level_city_knows_how_high_it_is() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city);
    let _ = walls_know_their_street(app);
}

#[test]
fn every_wall_of_the_climbing_city_knows_how_high_it_is() {
    let mut app = walls_know_their_street(built_terraces());

    // And the stones of its terraces know their edges: the left one of a tread is at the back.
    let mut named = app.world_mut().query::<(&Name, &Mesh3d, &Transform)>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let (mut corners, mut half, mut treads) = (0, 0, 0);
    for (name, mesh, place) in named.iter(world) {
        let stairs = name.starts_with("Terrace stairs [");
        if !stairs && !name.starts_with("Terrace coping") {
            continue;
        }
        let mut mesh = meshes.get(&mesh.0).unwrap().clone();
        edges(&mut mesh);
        let [from, to] = [Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1].map(|attribute| {
            let Some(VertexAttributeValues::Float32x2(all)) = mesh.attribute(attribute) else {
                panic!("{name} has no edges");
            };
            all
        });
        corners += from.len();
        half += from.iter().filter(|from| **from == [0.3; 2]).count();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("{name} is nowhere");
        };
        let faces: Vec<usize> = mesh.indices().unwrap().iter().collect();
        for face in faces.chunks_exact(3).filter(|_| stairs) {
            let at = [0, 1, 2].map(|k| Vec3::from_array(positions[face[k]]) + place.translation);
            let upward = (at[1] - at[0]).cross(at[2] - at[0]).normalize_or_zero().y;
            let deep = from[face[0]][0] + to[face[0]][0];
            let middle = (at[0] + at[1] + at[2]) / 3.0;
            let middle = [middle.x, middle.z].map(f64::from);
            if upward <= 0.6 || deep >= 0.62 {
                continue;
            }
            // Where the end of one stair lies on another a tread can be of either.
            let mut all = terrain::stairs().iter().filter(|stair| stair.holds(middle));
            let (Some(stair), None) = (all.next(), all.next()) else {
                continue;
            };
            if stair.steps == 0 {
                continue;
            }
            let up = |k: usize| stair.local([at[k].x, at[k].z].map(f64::from))[0];
            let back = (0..3).filter(|&k| from[face[k]][0] == 0.0).map(up);
            let front = (0..3).filter(|&k| to[face[k]][0] == 0.0).map(up);
            let [back, front] = [
                back.fold(f64::MAX, f64::min),
                front.fold(f64::MIN, f64::max),
            ];
            assert!(back > front, "{name}: {back} {front}");
            treads += 1;
        }
    }
    eprintln!("GATOR_EDGES corners={corners} half={half} treads={treads}");
    assert!(corners > 50_000 && treads > 2_000, "{corners} {treads}");
    assert!(half * 100 < corners, "{half} of {corners}");
}

fn read(path: &str, colour: bool) -> Image {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let bytes = std::fs::read(assets.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    Image::from_buffer(
        &bytes,
        ImageType::Extension("ktx2"),
        CompressedImageFormats::NONE,
        colour,
        default(),
        default(),
    )
    .unwrap_or_else(|e| panic!("{path}: {e} (git lfs pull?)"))
}

#[test]
fn the_stones_are_three_layers_with_all_their_sizes() {
    for (path, colour, layers) in [
        ("textures/street_stone.ktx2", true, 3),
        ("textures/street_relief.ktx2", false, 3),
        ("textures/wall_weather.ktx2", false, 1),
        (RUBBLE, true, 1),
        ("city/streets_level.ktx2", false, 2),
        ("city/streets_terraces.ktx2", false, 2),
    ] {
        let image = read(path, colour);
        let picture = &image.texture_descriptor;
        assert_eq!(picture.format.is_srgb(), colour, "{path}");
        assert_eq!(picture.size.depth_or_array_layers, layers, "{path}");
        assert_eq!(
            picture.mip_level_count,
            picture.size.width.ilog2() + 1,
            "{path}"
        );
        let view = image
            .texture_view_descriptor
            .as_ref()
            .and_then(|view| view.dimension);
        let wanted = (layers > 1).then_some(TextureViewDimension::D2Array);
        assert_eq!(view, wanted, "{path}");
    }
}

/// What the picture of the streets says at a place, as the shader reads it.
struct Said {
    wall: f32,
    street: f32,
    stone: f32,
    /// Another place has its own ground there.
    theirs: bool,
    flags: f32,
    /// How far it is to the middle of the way of a wagon, and how worn that is.
    way: f32,
    worn: f32,
    trodden: f32,
    /// How far it is to Tanners' Slip.
    slip: f32,
}

fn said(picture: &Image, at: Vec2) -> Said {
    let size = picture.size().as_vec2();
    let pixel = ((at - STREETS_FROM) / STREETS_M * size).as_uvec2();
    let bytes = picture.pixel_bytes(pixel.extend(0)).unwrap();
    let share = |k: usize| f32::from(bytes[k]) / 255.0;
    let traffic = picture.pixel_bytes(pixel.extend(1)).unwrap();
    let of_traffic = |k: usize| f32::from(traffic[k]) / 255.0;
    Said {
        wall: share(0) * 4.0,
        street: share(1) * 8.0 - 4.0,
        stone: ((share(2) - 0.2) / 0.8).clamp(0.0, 1.0),
        theirs: share(2) < 0.04,
        flags: share(3) * 4.0 - 2.0,
        way: of_traffic(0) * 4.0,
        worn: of_traffic(1),
        trodden: of_traffic(2),
        slip: of_traffic(3) * 4.0 - 2.0,
    }
}

#[test]
fn the_pictures_of_the_streets_fit_the_plan() {
    let plan = plan::load();
    let doors = door_edges();
    let inside = |at: Vec2| {
        plan.buildings
            .iter()
            .any(|b| point_in_polygon(at, &b.polygon))
    };
    for (path, terraced) in [
        ("city/streets_level.ktx2", false),
        ("city/streets_terraces.ktx2", true),
    ] {
        let picture = read(path, false);
        assert_eq!(picture.size().as_vec2() * 0.5, STREETS_M, "{path}");

        // Every street is in it, but for the cobbles that the terraces leave out.
        let mut missing = 0;
        let streets = crate::city::paving::laid(&plan.roads);
        for road in streets.iter().filter(|road| road.tier != "cut") {
            for pair in road.points.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(Vec2::from_array);
                missing += usize::from(said(&picture, a.midpoint(b)).street > 0.0);
            }
        }
        assert!(missing <= if terraced { 3 } else { 0 }, "{path}: {missing}");

        // Before every door lie flags, or its street.
        let (mut stepped, mut bare) = (0, Vec::new());
        for house in &plan.buildings {
            let Some(&edge) = doors.get(&house.id) else {
                continue;
            };
            let [a, b] = [edge, (edge + 1) % house.polygon.len()]
                .map(|corner| Vec2::from_array(house.polygon[corner]));
            let along = (b - a).normalize();
            let out = Vec2::new(along.y, -along.x) * plan::signed_area(&house.polygon).signum();
            let step = a.midpoint(b) + out * 0.75;
            if inside(step) {
                continue;
            }
            stepped += 1;
            let there = said(&picture, step);
            if there.flags > 0.0 && there.street > 0.0 {
                bare.push(&house.id);
            }
        }
        assert!(stepped > 1_000, "{path}: {stepped}");
        assert!(bare.len() < 12, "{path}: {bare:?}");

        // A wall is where the houses are, the streets have stone all the way to them, and
        // there is earth in the yards.
        for house in plan
            .buildings
            .iter()
            .filter(|house| house.polygon.len() == 4)
        {
            let middle = house
                .polygon
                .iter()
                .map(|p| Vec2::from_array(*p))
                .sum::<Vec2>()
                / 4.0;
            let passable = house.use_name == "bridge" || house.id == "named_malt_house";
            assert!(
                passable || said(&picture, middle).wall == 0.0,
                "{path}: {}",
                house.id
            );
        }
        // Two places have their own ground over this one: Ilvane Chapel its flags and Coswald's
        // Yard its mud. The land outside the walls is bare but belongs to nobody, or the
        // street out of the Wool Gate is swept clean.
        for at in [Vec2::new(147.0, -60.0), Vec2::new(147.3, -68.0)] {
            assert!(said(&picture, at).theirs, "{path}: {at}");
        }
        for z in [345.0, 350.0, 355.0] {
            let there = said(&picture, Vec2::new(-24.0, z));
            assert!(!there.theirs && there.street < 0.0, "{path}: {z}");
        }
        let own_ground = |at: Vec2| {
            at.distance(Vec2::new(145.0, -60.0)) < 25.0
                || at.distance(Vec2::new(200.0, 125.0)) < 45.0
        };
        let (mut stone, mut earth) = (0, 0);
        for x in (-300..300).step_by(3) {
            for z in (-400..320).step_by(3) {
                let at = Vec2::new(x as f32, z as f32);
                if point_in_polygon(at, &plan.wall_polygon_xz) && !inside(at) {
                    let there = said(&picture, at);
                    stone += usize::from(there.stone > 0.9);
                    earth += usize::from(there.stone < 0.1);
                    assert!(!there.theirs || own_ground(at), "{path}: {at}");
                    let laid = there.street > -0.5 || there.stone > 0.5 || own_ground(at);
                    assert!(laid, "{path}: {at}");
                }
            }
        }
        let share = stone as f32 / (stone + earth) as f32;
        eprintln!(
            "GATOR_STREETS {path} stone={stone} earth={earth} bare={}",
            bare.len()
        );
        assert!((0.35..0.92).contains(&share), "{path}: {share}");
    }
}

/// In gardens and yards beside the streets there is what `scripts/gator/plots.tsv` says: the stone, the gutter and
/// the ruts end at them, and nowhere else does the picture tell of such ground.
#[test]
fn the_stone_ends_at_open_ground() {
    let rows = include_str!("../../../scripts/gator/plots.tsv")
        .lines()
        .skip(1);
    let rows = rows.filter(|row| !row.is_empty() && !row.starts_with('#'));
    let plots: Vec<(&str, &str, &str, Vec<[f32; 2]>)> = rows
        .map(|row| {
            let cells: Vec<&str> = row.split('\t').collect();
            let [name, _, city, ground, corners] = cells[..] else {
                panic!("{row}");
            };
            let corner = |corner: &str| {
                let (x, z) = corner.split_once(',').unwrap();
                [x, z].map(|number| number.parse().unwrap())
            };
            (
                name,
                city,
                ground,
                corners.split_whitespace().map(corner).collect(),
            )
        })
        .collect();
    assert!(!plots.is_empty());
    for (path, other) in [
        ("city/streets_level.ktx2", "terraces"),
        ("city/streets_terraces.ktx2", "level"),
    ] {
        let picture = read(path, false);
        let here: Vec<_> = plots
            .iter()
            .filter(|(_, city, ..)| *city != other)
            .collect();
        // How far from the line of a plot a place is.
        let line = |ring: &[[f32; 2]], at: Vec2| {
            let sides = ring.iter().zip(ring.iter().cycle().skip(1));
            let far = sides.map(|(&a, &b)| segment_distance_squared(at, a.into(), b.into()));
            far.fold(f32::MAX, f32::min).sqrt()
        };
        // Its edge is soft, and a pixel is half a metre.
        const EDGE_M: f32 = 0.8;
        let mut told = 0;
        for (name, _, ground, ring) in &here {
            let corners = || ring.iter().map(|&corner| Vec2::from_array(corner));
            let low = corners().reduce(Vec2::min).unwrap();
            let steps = ((corners().reduce(Vec2::max).unwrap() - low) * 2.0).as_ivec2();
            for (x, z) in (0..=steps.x).flat_map(|x| (0..=steps.y).map(move |z| (x, z))) {
                let at = low + Vec2::new(x as f32, z as f32) * 0.5;
                if !point_in_polygon(at, ring) || line(ring, at) < EDGE_M {
                    continue;
                }
                told += 1;
                let there = said(&picture, at);
                assert!(there.street > 3.9 && there.way > 3.9, "{path}: {name} {at}");
                let dug = if *ground == "garden" { 1.0 } else { 0.5 };
                assert!((there.worn - dug).abs() < 0.01, "{path}: {name} {at}");
                assert_eq!(
                    there.trodden > 0.9,
                    *ground == "trodden",
                    "{path}: {name} {at}"
                );
                // Only the flags before a door stay.
                let right = match *ground {
                    "stone" => there.stone > 0.98,
                    _ => there.stone < 0.02 || there.flags < 0.0,
                };
                assert!(right, "{path}: {name} {at} {}", there.stone);
            }
        }
        assert!(told > 0, "{path}");
        for (x, z) in (-320..320).flat_map(|x| (-410..350).map(move |z| (x, z))) {
            let at = Vec2::new(x as f32, z as f32);
            let there = said(&picture, at);
            let near = |(_, _, _, ring): &&(&str, &str, &str, Vec<[f32; 2]>)| {
                point_in_polygon(at, ring) || line(ring, at) < EDGE_M
            };
            assert!(
                there.way < 3.75 || there.worn == 0.0 || here.iter().any(near),
                "{path}: {at} is told to be open ground"
            );
        }
    }
}

/// Every wagon goes in the ruts of its own city, on each of its days, and in the other city some
/// of them lie elsewhere. Before the great doors the ground is trodden to earth.
#[test]
fn the_wagons_have_worn_the_streets_where_they_go() {
    let cities = [
        ("city/streets_level.ktx2", terrain_trial::navigation()),
        ("city/streets_terraces.ktx2", NavData::terraced().unwrap()),
    ];
    let pictures = cities.each_ref().map(|(path, _)| read(path, false));
    for (own, (path, nav)) in cities.iter().enumerate() {
        let (mut metres, mut beside) = (0, 0);
        for walk in wagon_days(nav).expect("both gates and every stand") {
            for leg in walk.windows(2) {
                let steps = leg[0].distance(leg[1]).ceil() as usize;
                for step in 0..steps {
                    let at = leg[0].lerp(leg[1], step as f64 / steps as f64);
                    let at = Vec2::new(at.x as f32, at.z as f32);
                    let there = said(&pictures[own], at);
                    assert!(there.way < 0.5, "{path}: {at} is {} m off", there.way);
                    assert!(there.worn > 0.35, "{path}: {at}: {}", there.worn);
                    metres += 1;
                    beside += usize::from(said(&pictures[1 - own], at).way > 1.0);
                }
            }
        }
        eprintln!("GATOR_WAYS {path} metres={metres} beside={beside}");
        assert!(metres > 1_500 && beside > 200, "{path}: {metres} {beside}");
        let door = |x: f32, z: f32| said(&pictures[own], Vec2::new(x, z)).trodden;
        assert!(door(-203.0, -137.6) > 0.9 && door(-224.0, -68.4) > 0.9);
        assert!(door(-207.0, -137.6) == 0.0 && door(-203.0, 100.0) == 0.0);
        // Two great doors in the east, and the middle of the street before one of them.
        assert!(door(166.3, 24.05) > 0.9 && door(-34.12, -208.5) > 0.9);
        assert!(door(163.5, 25.0) == 0.0);
    }
}

/// Tanners' Slip is laid with slabs from wall to wall, round its corner too, and nothing else is.
#[test]
fn the_slabs_of_the_tanners_lie_in_their_slip_alone() {
    for path in ["city/streets_level.ktx2", "city/streets_terraces.ktx2"] {
        let picture = read(path, false);
        let slip = |x: f32, z: f32| said(&picture, Vec2::new(x, z)).slip;
        for (x, z) in [
            (-257.0, -190.0),
            (-276.0, -201.0),
            (-293.0, -213.0),
            (-299.0, -230.0),
        ] {
            assert!(slip(x, z) < -1.0, "{path}: {x} {z}: {}", slip(x, z));
        }
        for (x, z) in [
            (-250.0, -192.0),
            (-276.0, -212.0),
            (-306.0, -220.0),
            (0.0, 0.0),
        ] {
            assert!(slip(x, z) > 1.0, "{path}: {x} {z}: {}", slip(x, z));
        }
        let size = picture.size();
        let pixels = (0..size.x).flat_map(|x| (0..size.y).map(move |y| UVec3::new(x, y, 1)));
        let laid = pixels.filter(|&at| picture.pixel_bytes(at).unwrap()[3] < 128);
        let square_metres = laid.count() as f32 * 0.25;
        assert!(
            (640.0..700.0).contains(&square_metres),
            "{path}: {square_metres}"
        );
    }
}

/// Lays a small city: one street, one wall, and a thing of plaster that is no house.
fn laid() -> (App, [Entity; 13], CityMaterials) {
    laid_by(false, as_played)
}

fn as_played(app: &mut App) {
    app.init_asset::<Ground>()
        .init_asset::<Walls>()
        .add_systems(PostStartup, lay)
        .add_systems(Update, follow_the_weather);
}

fn laid_by(apart: bool, install: impl FnOnce(&mut App)) -> (App, [Entity; 13], CityMaterials) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>();
    install(&mut app);
    let world = app.world_mut();
    let city = world.resource_scope(|world, mut materials: Mut<Assets<StandardMaterial>>| {
        let server = world.resource::<AssetServer>();
        let city = create_materials(server, &mut materials, &mut Assets::default());
        let masonry = coswald::Stuff::new(server, &mut materials);
        let bridge = crate::city::tally::Stuff::new(server, &mut materials);
        let bells = crate::city::bell_square::Stuff::new(server, &mut materials, &masonry);
        let chandlery = crate::city::wickmarket::Stuff::new(server, &mut materials);
        let reactive = reactive_materials(&city, &masonry, &bridge, &bells, &chandlery, &materials);
        world.insert_resource(reactive);
        city
    });
    world.insert_resource(Sources {
        apart,
        ..Sources::of(&city)
    });
    let things = [
        ("The forty-eight streets of Ombreval [0,0]", &city.cobbles),
        ("Plastered buildings [0,0]", &city.plaster),
        ("A thing of plaster", &city.plaster),
        ("Ombreval ground [0,0]", &city.ground),
        ("The dry Cut [0,0]", &city.dry_cut),
        ("Country wheel tracks [0,0]", &city.dry_cut),
        ("Clay-tiled roofs [0,0]", &city.terracotta),
        ("Named paved places [0,0]", &city.paving),
        ("Stone House floor", &city.paving),
        ("Terrace coping [0,0]", &city.paving),
        ("Terrace wall [0,0]", &city.rubble),
        ("Reed Cistern raised apron", &city.paving),
        ("House footings [0,0]", &city.rubble),
    ]
    .map(|(name, material)| {
        let shape = Cuboid::new(2.0, 1.0, 0.4);
        let shape = world.resource_mut::<Assets<Mesh>>().add(shape);
        world
            .spawn((
                Name::new(name),
                Mesh3d(shape),
                Transform::from_xyz(1.0, 2.0, 3.0),
                MeshMaterial3d(material.clone()),
            ))
            .id()
    });
    app.update();
    (app, things, city)
}

/// A run that measures has the same shapes, and does without the kinds themselves.
#[test]
fn a_plain_city_keeps_its_materials_and_has_the_same_shapes() {
    let (played, things, _) = laid();
    let (plain, others, _) = laid_by(false, |app| install_as(app, OwnKinds::Unknown));
    assert!(plain.world().get_resource::<Assets<Ground>>().is_none());
    assert!(plain.world().get_resource::<Assets<Walls>>().is_none());
    let shape = |app: &App, thing| {
        let mesh = app.world().get::<Mesh3d>(thing).unwrap();
        let mesh = app.world().resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
        [
            Mesh::ATTRIBUTE_UV_0,
            Mesh::ATTRIBUTE_UV_1,
            Mesh::ATTRIBUTE_COLOR,
        ]
        .map(|attribute| mesh.attribute(attribute).cloned())
    };
    let mut made_ready = 0;
    for (thing, other) in things.into_iter().zip(others) {
        let own = plain.world().get::<MeshMaterial3d<StandardMaterial>>(other);
        assert!(own.is_some());
        let [here, there] = [shape(&played, thing), shape(&plain, other)];
        assert!(here == there);
        made_ready += usize::from(there[1].is_some() && there[2].is_some());
    }
    // All but the thing of plaster and the tracks, which are neither walls nor ground.
    assert_eq!(made_ready, 11);
}

/// The renderer draws in one set only what tells the same of its corners.
#[test]
fn all_of_the_ground_and_the_walls_is_in_one_layout() {
    let mut app = built_terraces();
    as_played(&mut app);
    app.update();
    let world = app.world_mut();
    let mut ground = world.query_filtered::<(&Name, &Mesh3d), With<MeshMaterial3d<Ground>>>();
    let mut walls = world.query_filtered::<(&Name, &Mesh3d), With<MeshMaterial3d<Walls>>>();
    let mut stones = world.query::<(&Name, Option<&MeshMaterial3d<Walls>>)>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut counts = [0, 0];
    let all = ground.iter(world).map(|thing| (0, thing));
    for (kind, (name, mesh)) in all.chain(walls.iter(world).map(|thing| (1, thing))) {
        let mesh = meshes.get(&mesh.0).unwrap();
        let told: Vec<_> = [
            Mesh::ATTRIBUTE_POSITION,
            Mesh::ATTRIBUTE_NORMAL,
            Mesh::ATTRIBUTE_UV_0,
            Mesh::ATTRIBUTE_UV_1,
            Mesh::ATTRIBUTE_COLOR,
            Mesh::ATTRIBUTE_TANGENT,
        ]
        .into_iter()
        .map(|attribute| mesh.contains_attribute(attribute))
        .collect();
        assert_eq!(told, [true, true, true, true, true, false], "{name}");
        counts[kind] += 1;
    }
    eprintln!("GATOR_LAYOUT ground={} walls={}", counts[0], counts[1]);
    assert!(counts.iter().all(|count| *count > 50), "{counts:?}");

    // The walls of the terraces and the sides of their stairs are of one material with the feet of the houses.
    // Built of another stone than `Sources` has for them, they would stay without the weather and the dirt.
    let mut one = HashSet::new();
    for part in ["House footings", "Terrace wall", "Terrace stair sides"] {
        let mut found = 0;
        for (name, own) in stones.iter(world) {
            if name.starts_with(part) {
                let own = own.unwrap_or_else(|| panic!("{name} is left as it was built"));
                one.insert(own.0.id());
                found += 1;
            }
        }
        assert!(found > 0, "no {part}");
        assert_eq!(one.len(), 1, "{part} is of another stone");
    }

    // What a corner is told without need is what the shaders take it for when it tells nothing.
    let shader = include_str!("../../../assets/shaders/walls.wgsl");
    for line in ["var high = 3.0;", "var run = 0.0;", "var age = 0.5;"] {
        assert!(shader.contains(line), "{line}");
    }
    let shader = include_str!("../../../assets/shaders/street_ground.wgsl");
    assert!(shader.contains("var edges = vec4(1.0);"));
}

/// The boxes of the city are one mesh, and most of them are no ground.
#[test]
fn a_shape_that_others_have_too_stays_as_it_is_for_them() {
    let mut meshes = Assets::<Mesh>::default();
    let shape = Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0)));
    let place = Transform::from_xyz(1.0, 2.0, 3.0);
    let paving = Paving {
        source: Handle::default(),
        only: &[],
        laid: Laid::Dressed,
        colour: [1.0; 3],
        dirt: 1.0,
        under: 0.0,
        alike: false,
        response: WetResponse::PAVING,
    };
    let mut shapes = Shapes::of(Some(&mut meshes), [&shape, &shape].into_iter());
    let [first, second] = [(); 2].map(|()| {
        let own = shapes.make_ready((&shape, &place), Part::Ground(&paving), &level);
        own.expect("a copy")
    });
    assert_eq!(first, second);
    let told = |mesh: &Mesh3d| {
        let mesh = meshes.get(&mesh.0).unwrap();
        mesh.contains_attribute(Mesh::ATTRIBUTE_UV_1)
    };
    assert!(told(&first) && !told(&shape));
}

#[test]
fn the_streets_and_the_walls_get_their_own_materials_and_nothing_else_does() {
    let (app, things, _) = laid();
    let [
        street,
        house,
        thing,
        soil,
        cut,
        tracks,
        roof,
        square,
        floor,
        coping,
        terrace,
        plinth,
        footing,
    ] = things;
    let world = app.world();
    let old = |entity| {
        world
            .get::<MeshMaterial3d<StandardMaterial>>(entity)
            .is_some()
    };
    let kind = |entity| {
        let own = world.get::<MeshMaterial3d<Ground>>(entity)?;
        let material = world.resource::<Assets<Ground>>().get(&own.0)?;
        assert!(material.base.base_color_texture.is_none());
        let kind = world.get::<MeshTag>(entity)?.0 as usize;
        Some(material.extension.kinds[kind].now.x)
    };
    assert_eq!(kind(street), Some(Laid::Cobbles as u8 as f32));
    assert_eq!(kind(soil), Some(Laid::Asked as u8 as f32));
    assert_eq!(kind(cut), Some(Laid::Cut as u8 as f32));
    assert_eq!(kind(square), Some(Laid::Flags as u8 as f32));
    // No grass in the gaol, and no more light than its lamps give.
    assert_eq!(kind(floor), Some(Laid::Indoors as u8 as f32));
    assert_eq!(kind(plinth), Some(Laid::Dressed as u8 as f32));
    assert_eq!(kind(coping), Some(Laid::Worked as u8 as f32));
    assert!(old(tracks) && kind(tracks).is_none());
    let washed = |entity| {
        let own = world.get::<MeshMaterial3d<Walls>>(entity).unwrap();
        world
            .resource::<Assets<Walls>>()
            .get(&own.0)
            .unwrap()
            .extension
            .washed
    };
    // The wash comes off a wall and moss grows on a roof.
    assert_eq!(washed(house), Vec4::new(1.0, 0.0, 0.0, 1.0));
    assert_eq!(washed(roof), Vec4::new(0.0, 1.0, 0.0, 1.0));
    assert_eq!(washed(terrace), Vec4::new(0.0, 0.0, 0.0, 0.66));
    assert_eq!(washed(footing), washed(terrace));
    assert!(!old(street) && !old(house) && !old(soil));
    assert!(old(thing) && world.get::<MeshMaterial3d<Walls>>(thing).is_none());
}

#[test]
fn the_streets_take_the_rain_and_the_night_from_the_materials_of_the_city() {
    let (mut app, [street, house, ..], city) = laid();
    let now = |app: &App| {
        let own = app.world().get::<MeshMaterial3d<Ground>>(street).unwrap();
        let material = app
            .world()
            .resource::<Assets<Ground>>()
            .get(&own.0)
            .unwrap();
        // The shader has the colour of the kind alone.
        assert_eq!(material.base.base_color, Color::WHITE);
        let kind = app.world().get::<MeshTag>(street).unwrap().0 as usize;
        let GroundKind {
            colour,
            now,
            mirrors,
        } = material.extension.kinds[kind];
        // Dry they are white here. What the rain takes of that the shader gives back in the dark.
        assert_eq!(mirrors.w, colour.y);
        (colour.y, colour.w, mirrors.x, now.y)
    };
    let dry = now(&app);
    assert_eq!(dry.3, 0.0);
    let shader = include_str!("../../../assets/shaders/street_ground.wgsl");
    assert!(shader.contains(&format!("const DRY_MIRROR = {};", dry.2)));
    // As `weather/materials.rs` leaves the cobbles in a downpour at night.
    let response = WetResponse::GROUND;
    let mirrors = response.mirrors.unwrap().by_night;
    {
        let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let mut cobbles = materials.get_mut(&city.cobbles).unwrap();
        let colour = cobbles.base_color.to_linear();
        cobbles.base_color =
            Color::linear_rgb(colour.red * 0.6, colour.green * 0.6, colour.blue * 0.6);
        cobbles.perceptual_roughness = response.smooth_to;
        cobbles.reflectance = mirrors;
    }
    app.update();
    app.update();
    let wet = now(&app);
    let own = app.world().get::<MeshMaterial3d<Walls>>(house).unwrap();
    let walls = app.world().resource::<Assets<Walls>>().get(&own.0).unwrap();
    assert_eq!(walls.extension.washed, Vec4::new(1.0, 0.0, 1.0, 1.0));
    assert!((wet.0 / dry.0 - 0.6).abs() < 0.01, "{wet:?} {dry:?}");
    assert_eq!((wet.1, wet.2, wet.3), (response.smooth_to, mirrors, 1.0));
}

/// The stone of the common houses has a picture of its own, and is the fieldstone in all else. The walls of the
/// terraces are of the same stone as the houses that stand on them.
#[test]
fn the_stone_of_a_house_is_the_fieldstone_with_another_picture() {
    let (app, [.., terrace, _, footing], city) = laid();
    let base = |wall: Entity| {
        let own = app.world().get::<MeshMaterial3d<Walls>>(wall).unwrap();
        let walls = app.world().resource::<Assets<Walls>>();
        &walls.get(&own.0).unwrap().base
    };
    let picture = |wall: &StandardMaterial| {
        let picture = wall.base_color_texture.as_ref().unwrap();
        picture.path().unwrap().path().to_owned()
    };
    // The quays and the bridges have the fieldstone itself, which none of these walls has.
    let sources = app.world().resource::<Assets<StandardMaterial>>();
    let beside = sources.get(&city.fieldstone).unwrap();
    assert_eq!(beside.uv_transform, Affine2::IDENTITY);
    for wall in [footing, terrace].map(base) {
        assert_eq!(picture(wall), Path::new(RUBBLE));
        assert_eq!(wall.uv_transform.matrix2.x_axis.x, RUBBLE_TIMES);
        assert_ne!(picture(beside), picture(wall));
        let light = |stone: &StandardMaterial| stone.base_color.to_linear();
        assert_eq!(light(beside), light(wall));
        assert_eq!(beside.perceptual_roughness, wall.perceptual_roughness);
    }
}

/// A wall of a terrace has a street on either side of it, one of them two metres down.
#[test]
fn a_wall_between_two_streets_knows_how_high_it_is_over_each() {
    let ground = |at: Vec2| if at.x > 5.0 { 1.0 } else { 3.0 };
    let mut faces = MeshData::default();
    faces.set_brush([3.5; 3]);
    for (x, way) in [(5.1, Vec3::X), (4.9, Vec3::NEG_X)] {
        let ring = [(0.5, 0.0), (4.0, 0.0), (4.0, 2.0), (0.5, 2.0)];
        let ring = ring.map(|(y, z)| Vec3::new(x - 5.0, y, z));
        faces.quad(ring, way, [Vec2::ZERO; 4]);
    }
    let mut mesh = faces.into_mesh();
    over_the_street(&mut mesh, Vec3::new(5.0, 0.0, 0.0), &ground);
    let (
        Some(VertexAttributeValues::Float32x2(high)),
        Some(VertexAttributeValues::Float32x4(colours)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_UV_1),
        mesh.attribute(Mesh::ATTRIBUTE_COLOR),
    )
    else {
        panic!("no height or no age");
    };
    let wanted = [-0.5, 3.0, 3.0, -0.5, -2.5, 1.0, 1.0, -2.5].map(|high| [high, 0.0]);
    assert_eq!(high[..], wanted);
    assert!(colours.iter().all(|colour| *colour == [3.5, 3.5, 3.5, 0.5]));
}

/// Two stones on a parapet and one in the street, each with a top and a side, and then the head
/// of a post. The street before the parapet is three metres down.
#[test]
fn every_stone_of_a_coping_has_a_shade_of_its_own() {
    let mut stones = MeshData::default();
    for (number, height) in [1.2, 1.2, 0.08, 1.4].into_iter().enumerate() {
        let from = number as f32;
        let part = if number == 3 {
            Vec2::splat(2.0)
        } else {
            Vec2::new(0.35, 0.85) * (from + 1.0)
        };
        let corner = |x: f32, z: f32, up: f32| Vec3::new(from + x, height + up, z);
        let top = [
            corner(0.0, 0.4, 0.0),
            corner(0.9, 0.4, 0.0),
            corner(0.9, 0.0, 0.0),
            corner(0.0, 0.0, 0.0),
        ];
        let side = [
            corner(0.0, 0.4, 0.0),
            corner(0.0, 0.4, 0.05),
            corner(0.9, 0.4, 0.05),
            corner(0.9, 0.4, 0.0),
        ];
        for (ring, way) in [(top, Vec3::Y), (side, Vec3::Z)] {
            // As `terrace_wall::flat` does it: the picture goes on from the first corner.
            let uvs = ring.map(|at| (Vec2::new(at.distance(ring[0]), 0.0) + part) / 2.0);
            stones.facing_quad(ring, way, uvs);
        }
    }
    let mut mesh = stones.into_mesh();
    let plain = mesh.attribute(Mesh::ATTRIBUTE_COLOR);
    let Some(VertexAttributeValues::Float32x4(plain)) = plain else {
        panic!("not painted");
    };
    assert!(plain.iter().all(|colour| *colour == [1.0; 4]));
    let ground = |at: Vec2| if at.x < 41.95 { 2.0 } else { 5.0 };
    stone_by_stone(&mut mesh, Vec3::new(40.0, 5.0, 7.0), &ground);
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("no shade");
    };
    let shades: Vec<_> = colours.chunks_exact(8).collect();
    for shade in &shades {
        // One stone, one shade, but for the edge that is a little higher.
        assert!(
            shade.iter().all(|c| (c[0] - shade[0][0]).abs() < 0.02),
            "{shade:?}"
        );
    }
    let [first, second, kerb, head] = [0, 1, 2, 3].map(|stone| shades[stone][0][0]);
    assert!((first - second).abs() > 0.01, "{first} {second}");
    assert!(
        [first, second]
            .iter()
            .all(|shade| (0.84..=1.14).contains(shade))
    );
    assert!((0.50..0.69).contains(&kerb), "{kerb}");
    assert_eq!(head, 1.0);
}

/// The side of a post, that of a coping on a street that falls, and a tread, each drawn from
/// another corner. Of the last stone a tile has only one half.
#[test]
fn a_worked_stone_knows_its_edges() {
    let mut stones = MeshData::default();
    let post = [(0.0, 0.0), (0.6, 0.0), (0.6, 2.0), (0.0, 2.0)];
    let post = post.map(|(x, y)| Vec3::new(x, y, 0.0));
    let coping = [(1.2, 0.1), (1.2, 0.3), (0.0, 0.8), (0.0, 0.6)];
    let coping = coping.map(|(x, y)| Vec3::new(x, y, 5.0));
    let tread = [(0.4, 0.0), (0.0, 0.0), (0.0, 1.0), (0.4, 1.0)];
    let tread = tread.map(|(x, z)| Vec3::new(x, 1.0, z));
    let ways = [Vec3::Z, Vec3::Z, Vec3::Y, Vec3::Z];
    for (ring, way) in [post, coping, tread, post].into_iter().zip(ways) {
        stones.quad(ring, way, [Vec2::ZERO; 4]);
    }
    stones.indices.truncate(21);
    let mut mesh = stones.into_mesh();
    edges(&mut mesh);
    let [from, to] = [Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1].map(|attribute| {
        let Some(VertexAttributeValues::Float32x2(all)) = mesh.attribute(attribute) else {
            panic!("no edges");
        };
        all.clone()
    });
    let long = 1.2_f32.hypot(0.5);
    // Where each begins, and how long and how high it is.
    for (first, begins, size) in [(0, 0, [0.6, 2.0]), (4, 3, [long, 0.2]), (8, 0, [0.4, 1.0])] {
        for k in 0..4 {
            let corner = first + (begins + k) % 4;
            let wanted = [(0, 0), (1, 0), (1, 1), (0, 1)][k];
            for (axis, there) in [wanted.0, wanted.1].into_iter().enumerate() {
                let share = there as f32;
                let near = from[corner][axis] - size[axis] * share;
                let far = to[corner][axis] - size[axis] * (1.0 - share);
                assert!(
                    near.abs().max(far.abs()) < 1e-5,
                    "{first} {k} {axis}: {near} {far}"
                );
            }
        }
    }
    assert!(
        from[12..]
            .iter()
            .chain(&to[12..])
            .all(|edge| *edge == [0.3; 2])
    );
}

/// What differs in numbers alone is one material, and so is what does not differ at all. A run that
/// measures can have them apart, and each mesh is still of the same kind.
#[test]
fn one_material_does_for_all_that_differ_in_numbers_alone() {
    let kinds = [false, true].map(|apart| {
        let (app, things, _) = laid_by(apart, as_played);
        let world = app.world();
        let (grounds, walls) = (
            world.resource::<Assets<Ground>>(),
            world.resource::<Assets<Walls>>(),
        );
        // Of the thirteen kinds of wall four are of the stone of the houses, and two of worn limestone.
        let wanted = if apart { [KINDS, 13] } else { [1, 9] };
        assert_eq!([grounds.len(), walls.len()], wanted);
        let own = |wall: Entity| world.get::<MeshMaterial3d<Walls>>(wall).unwrap().0.id();
        let [_, plaster, .., terrace, _, footing] = things;
        assert_eq!(own(terrace) == own(footing), !apart);
        assert_ne!(own(plaster), own(footing));
        things.map(|thing| {
            let own = world.get::<MeshMaterial3d<Ground>>(thing)?;
            let kind = world.get::<MeshTag>(thing)?.0 as usize;
            Some(grounds.get(&own.0)?.extension.kinds[kind])
        })
    });
    assert_eq!(kinds[0], kinds[1]);
    assert_eq!(kinds[0].iter().flatten().count(), 7);
}

/// The meshes of the houses are most of the city. The renderer goes over all of them again
/// when a material of theirs is written, so the slow steps of the light must not do that.
#[test]
fn a_step_of_the_light_writes_only_what_is_seen_of_it() {
    fn written<M: Asset>(app: &mut App) -> usize {
        let mut events = app.world_mut().resource_mut::<Messages<AssetEvent<M>>>();
        let modified = |event: &AssetEvent<M>| matches!(event, AssetEvent::Modified { .. });
        events.drain().filter(modified).count()
    }
    let (mut app, ..) = laid();
    app.update();
    let puddle = app.world().resource::<Streets>().puddle.clone();
    let streets = app.world().resource::<Assets<Ground>>().len();
    // One small step of the sky, then a sky that is really darker, then a small one again.
    for (mirrors, wanted) in [(0.199, 0), (0.15, streets), (0.151, 0)] {
        written::<Ground>(&mut app);
        written::<Walls>(&mut app);
        let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        materials.get_mut(&puddle).unwrap().reflectance = mirrors;
        app.update();
        app.update();
        assert_eq!(written::<Ground>(&mut app), wanted, "{mirrors}");
        assert_eq!(written::<Walls>(&mut app), 0, "{mirrors}");
    }
}

/// Every kind of ground lies in one group, and so does every kind of wall. The rows of their
/// tables are those of the shaders.
#[test]
fn the_rows_of_the_tables_are_those_of_the_shaders() {
    use BindlessResourceType::{DataBuffer, SamplerFiltering, Texture2d, Texture2dArray};
    let ground = include_str!("../../../assets/shaders/street_ground.wgsl");
    assert!(ground.contains(&format!("kinds: array<GroundKind, {KINDS}>")));
    let walls = include_str!("../../../assets/shaders/walls.wgsl");
    for (shader, name, rows, kinds) in [
        (
            ground,
            "GroundRow",
            &[
                "ground",
                "streets",
                "streets_sampler",
                "stone",
                "stone_sampler",
                "relief",
                "relief_sampler",
            ][..],
            vec![
                DataBuffer,
                Texture2dArray,
                SamplerFiltering,
                Texture2dArray,
                SamplerFiltering,
                Texture2dArray,
                SamplerFiltering,
            ],
        ),
        (
            walls,
            "WallRow",
            &["walls", "weather", "weather_sampler"][..],
            vec![DataBuffer, Texture2d, SamplerFiltering],
        ),
    ] {
        let found = match name {
            "GroundRow" => rows_over::<GroundExtension>(),
            _ => rows_over::<WallExtension>(),
        };
        assert!(found == kinds, "{name}: {found:?}");
        let rows: String = rows
            .iter()
            .map(|row| format!("    {row}: u32,\n"))
            .collect();
        assert!(
            shader.contains(&format!("struct {name} {{\n{rows}}}\n")),
            "{rows}"
        );
        for binding in ["@binding(110) var<storage>", "@binding(111) var<storage>"] {
            assert_eq!(shader.matches(binding).count(), 1, "{name}: {binding}");
        }
    }
}

/// The lime on the ground lies from tower to tower of the Stone Gate.
#[test]
fn the_lime_lies_under_the_stone_gate() {
    let plan = plan::load();
    let [south, north] = ["gate_stone_1", "gate_stone_2"].map(|id| {
        let tower = plan.buildings.iter().find(|b| b.id == id).unwrap();
        let corners = || tower.polygon.iter().map(|p| Vec2::from_array(*p));
        let low = corners().reduce(Vec2::min).unwrap();
        (low, corners().reduce(Vec2::max).unwrap())
    });
    assert_eq!([south.0.x, south.1.x], [north.0.x, north.1.x]);
    let (from, to) = (south.1.y, north.0.y);
    let line = format!(
        "const LIME_GATE = vec4<f32>({:.1}, {:.1}, {:.1}, {:.1});",
        south.0.x,
        south.1.x,
        (from + to) / 2.0,
        (to - from) / 2.0
    );
    let shader = include_str!("../../../assets/shaders/street_ground.wgsl");
    assert!(shader.contains(&line), "{line}");
}

/// The shader counts the kinds of ground as [`Laid`] does.
#[test]
fn the_shader_has_the_same_numbers() {
    let shader = include_str!("../../../assets/shaders/street_ground.wgsl");
    for (name, kind) in [
        ("COBBLES", Laid::Cobbles),
        ("FLAGS", Laid::Flags),
        ("CUT", Laid::Cut),
        ("DRESSED", Laid::Dressed),
        ("WORKED", Laid::Worked),
        ("INDOORS", Laid::Indoors),
    ] {
        let line = format!("const {name} = {}u;", kind as u8);
        assert!(shader.contains(&line), "{line}");
    }
    // What `said` counts with.
    let mask = include_str!("../../../scripts/gator/mask.py");
    assert!(shader.contains("const EARTH = 0.2;") && mask.contains("\nEARTH = 0.2\n"));
    assert!(shader.contains("const WAY = 4.0;") && mask.contains("\nWAY_M = 4.0\n"));
    assert!(shader.contains("const SLIP = 2.0;") && mask.contains("\nSLIP_M = 2.0\n"));
    assert!(shader.contains("const PIXELS = 2.0;") && mask.contains(", (1600, 1792), 0.5\n"));
    // The picture on the edge of a street says how far out on it a place is, and so how deep.
    let span = crate::materials::FLOOR_TEXTURE_SPAN_METERS;
    let steep = terrain_trial::land::HEM_DEEP_M / terrain_trial::land::HEM_M as f32;
    assert_eq!(terrain_trial::land::HEM_PATTERN, 2.0);
    for line in [
        format!("const PICTURE = {span:.1};"),
        format!("const EDGE = {steep:.1};"),
    ] {
        assert!(shader.contains(&line), "{line}");
    }
    // The ruts are as far apart as the wheels.
    let team = include_str!("../../smart_actors/road_carts/team.rs");
    assert!(shader.contains("const TRACK = 1.10;") && team.contains("const TRACK: f32 = 1.10;"));
    assert_eq!(Laid::Asked as u8, 0);
}
