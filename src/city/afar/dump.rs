//! Writes the whole city as the renderer gets it, so that what it costs can be reckoned, and pictures
//! drawn of it, without a graphics card. `scripts/afar/README.md` tells how it is used.

use super::*;
use crate::city::{WindowGlassMaterial, built_terraces, gator};
use bevy::{ecs::system::RunSystemOnce, transform::TransformPlugin};
use std::{fs::File, io::BufWriter, io::Write, path::PathBuf};

/// Whether it or something that it hangs on is hidden when the city stands.
fn is_hidden(world: &World, mut thing: Entity) -> bool {
    loop {
        if world.get::<Visibility>(thing) == Some(&Visibility::Hidden) {
            return true;
        }
        let Some(of) = world.get::<ChildOf>(thing) else {
            return false;
        };
        thing = of.parent();
    }
}

/// `AFAR_OUT` is a directory that is there. `meshes.bin` gets every mesh once and `things.jsonl` a line
/// for everything that is drawn.
#[test]
#[ignore = "writes a gigabyte where AFAR_OUT says"]
fn write_the_city() {
    let out = PathBuf::from(std::env::var_os("AFAR_OUT").expect("AFAR_OUT says where"));
    let mut app = built_terraces();
    app.add_plugins(TransformPlugin);
    gator::lay_in(&mut app);
    app.update();
    app.world_mut().run_system_once(stand_in).unwrap();
    app.update();

    let mut drawn = app.world_mut().query::<(
        (Entity, &Name, &Mesh3d, &GlobalTransform),
        (
            Option<&VisibilityRange>,
            Option<&Aabb>,
            Has<NotShadowCaster>,
        ),
        (
            Option<&MeshMaterial3d<StandardMaterial>>,
            Option<&MeshMaterial3d<Walls>>,
            Option<&MeshMaterial3d<Ground>>,
            Has<MeshMaterial3d<WindowGlassMaterial>>,
        ),
    )>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let pictures = world.resource::<AssetServer>();
    let mut known = HashMap::new();
    let mut shapes = BufWriter::new(File::create(out.join("meshes.bin")).unwrap());
    let mut things = BufWriter::new(File::create(out.join("things.jsonl")).unwrap());
    let mut at = 0_usize;
    for ((thing, name, mesh, place), (range, bounds, no_shadow), (plain, walls, ground, glass)) in
        drawn.iter(world)
    {
        let Some(shape) = meshes.get(&mesh.0) else {
            continue;
        };
        let Some(bounds) = bounds.copied().or_else(|| shape.compute_aabb()) else {
            continue;
        };
        let place_of = *known.entry(mesh.0.id()).or_insert_with(|| {
            let corners = shape.count_vertices();
            let mut told: Vec<[f32; 9]> =
                vec![[0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0]; corners];
            for (attribute, values) in shape.attributes() {
                let first = match attribute.id {
                    id if id == Mesh::ATTRIBUTE_POSITION.id => 0,
                    id if id == Mesh::ATTRIBUTE_NORMAL.id => 3,
                    id if id == Mesh::ATTRIBUTE_COLOR.id => 6,
                    _ => continue,
                };
                match values {
                    VertexAttributeValues::Float32x3(all) => {
                        for (told, own) in told.iter_mut().zip(all) {
                            told[first..first + 3].copy_from_slice(own);
                        }
                    }
                    VertexAttributeValues::Float32x4(all) => {
                        for (told, own) in told.iter_mut().zip(all) {
                            told[first..first + 3].copy_from_slice(&own[..3]);
                        }
                    }
                    _ => {}
                }
            }
            let faces: Vec<u32> = shape.indices().map_or_else(
                || (0..corners as u32).collect(),
                |all| all.iter().map(|k| k as u32).collect(),
            );
            let bytes: Vec<u8> = told
                .iter()
                .flatten()
                .flat_map(|x| x.to_le_bytes())
                .chain(faces.iter().flat_map(|k| k.to_le_bytes()))
                .collect();
            shapes.write_all(&bytes).unwrap();
            let own = [at, corners, faces.len()];
            at += bytes.len();
            own
        });
        let (kind, material) = if let Some(plain) = plain {
            (
                "plain",
                world.resource::<Assets<StandardMaterial>>().get(&plain.0),
            )
        } else if let Some(walls) = walls {
            let all = world.resource::<Assets<Walls>>();
            ("walls", all.get(&walls.0).map(|walls| &walls.0.base))
        } else if let Some(ground) = ground {
            let all = world.resource::<Assets<Ground>>();
            ("ground", all.get(&ground.0).map(|ground| &ground.0.base))
        } else {
            (if glass { "glass" } else { "other" }, None)
        };
        let id = format!(
            "{:?}",
            plain
                .map(|plain| plain.0.id().untyped())
                .or_else(|| walls.map(|walls| walls.0.id().untyped()))
                .or_else(|| ground.map(|ground| ground.0.id().untyped()))
        );
        let look = material.map(|material| {
            let picture = material.base_color_texture.as_ref();
            let picture = picture.and_then(|picture| pictures.get_path(picture.id()));
            serde_json::json!({
                "colour": material.base_color.to_linear().to_f32_array(),
                "glow": material.emissive.to_f32_array(),
                "picture": picture.map(|path| path.to_string()),
                "opaque": material.alpha_mode == AlphaMode::Opaque,
                "both_sides": material.cull_mode.is_none(),
            })
        });
        let range = range.map(|range| {
            let ([a, b], [c, d]) = (
                [range.start_margin.start, range.start_margin.end],
                [range.end_margin.start, range.end_margin.end],
            );
            serde_json::json!({"margins": [a, b, c.min(1e9), d.min(1e9)], "by_middle": range.use_aabb})
        });
        let line = serde_json::json!({
            "name": name.as_str(),
            "mesh": place_of,
            "kind": kind,
            "material": id,
            "look": look,
            "place": place.to_matrix().to_cols_array(),
            "low": Vec3::from(bounds.min()).to_array(),
            "high": Vec3::from(bounds.max()).to_array(),
            "range": range,
            "shadow": !no_shadow,
            "hidden": is_hidden(world, thing),
        });
        writeln!(things, "{line}").unwrap();
    }
    shapes.flush().unwrap();
    things.flush().unwrap();
}
