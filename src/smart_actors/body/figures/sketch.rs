//! Figures as the game has posed them, written down for `scripts/figures/look.py`, which draws them
//! without a graphics card. A file has parts one after another: a line of JSON, and then the numbers
//! that it speaks of.

use super::*;
use bevy::{asset::AssetPath, mesh::skinning::SkinnedMeshInverseBindposes};
use std::io::Write;

/// What can be drawn of an entity and everything that hangs on it, each thing at its finest.
/// It is seen from `here`.
pub(in crate::smart_actors::body) fn draw(
    world: &World,
    root: Entity,
    here: Affine3A,
    out: &mut impl Write,
) {
    if let Some(mesh) = world.get::<Mesh3d>(root)
        && world.get::<Visibility>(root) != Some(&Visibility::Hidden)
    {
        part(world, root, finest(world, root, mesh), here, out);
    }
    for &child in world.get::<Children>(root).into_iter().flatten() {
        draw(world, child, here, out);
    }
}

fn finest(world: &World, entity: Entity, mesh: &Mesh3d) -> Handle<Mesh> {
    let Some(assets) = world.get_resource::<BodyAssets>() else {
        return mesh.0.clone();
    };
    let detail = heads::Detail::Near;
    if let Some(&form) = world.get::<BodyForm>(entity) {
        assets.figures.mesh(BodyForm { detail, ..form })
    } else if let Some(&form) = world.get::<heads::HeadForm>(entity) {
        assets.heads.mesh(heads::HeadForm { detail, ..form })
    } else {
        mesh.0.clone()
    }
}

/// What a material is painted with, and its one colour.
fn paint(world: &World, entity: Entity) -> (Option<AssetPath<'static>>, LinearRgba) {
    let of = |material: &StandardMaterial| {
        let picture = material
            .base_color_texture
            .as_ref()
            .and_then(|picture| picture.path());
        (picture.cloned(), material.base_color.to_linear())
    };
    if let Some(material) = world.get::<MeshMaterial3d<StandardMaterial>>(entity) {
        let materials = world.resource::<Assets<StandardMaterial>>();
        return materials
            .get(material)
            .map_or((None, LinearRgba::WHITE), of);
    }
    let clothes = world.get::<MeshMaterial3d<ClothesMaterial>>(entity);
    let all = world.get_resource::<Assets<ClothesMaterial>>();
    let material = clothes
        .zip(all)
        .and_then(|(material, all)| all.get(material));
    material.map_or((None, LinearRgba::WHITE), |material| of(&material.base))
}

fn part(world: &World, entity: Entity, mesh: Handle<Mesh>, here: Affine3A, out: &mut impl Write) {
    let Some(mesh) = world.resource::<Assets<Mesh>>().get(&mesh) else {
        return;
    };
    let threes = |which| match mesh.attribute(which) {
        Some(VertexAttributeValues::Float32x3(v)) => v.iter().copied().map(Vec3::from).collect(),
        _ => Vec::new(),
    };
    let twos = |which| match mesh.attribute(which) {
        Some(VertexAttributeValues::Float32x2(v)) => v.clone(),
        _ => Vec::new(),
    };
    let (at, normals): (Vec<Vec3>, Vec<Vec3>) = (
        threes(Mesh::ATTRIBUTE_POSITION),
        threes(Mesh::ATTRIBUTE_NORMAL),
    );
    let (uv, dye) = (twos(Mesh::ATTRIBUTE_UV_0), twos(Mesh::ATTRIBUTE_UV_1));
    let own = here * world.get::<GlobalTransform>(entity).unwrap().affine();
    let skinned = world.get::<SkinnedMesh>(entity).map(|skin| {
        let bind = world.resource::<Assets<SkinnedMeshInverseBindposes>>();
        let bind = bind.get(&skin.inverse_bindposes).unwrap();
        let joints = skin.joints.iter().zip(bind.iter()).map(|(&joint, bind)| {
            here * world.get::<GlobalTransform>(joint).unwrap().affine()
                * Affine3A::from_mat4(*bind)
        });
        joints.collect::<Vec<_>>()
    });
    let moved = |k: usize| match (
        &skinned,
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX),
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT),
    ) {
        (
            Some(joints),
            Some(VertexAttributeValues::Uint16x4(which)),
            Some(VertexAttributeValues::Float32x4(weights)),
        ) => (0..4).fold(Mat4::ZERO, |sum, n| {
            sum + Mat4::from(joints[usize::from(which[k][n])]) * weights[k][n]
        }),
        _ => Mat4::from(own),
    };
    let (picture, colour) = paint(world, entity);
    let tag = world.get::<MeshTag>(entity).map_or(0, |tag| tag.0);
    let dyes = Palette::default().colours;
    let triangles: Vec<u32> = match mesh.indices() {
        Some(indices) => indices.iter().map(|k| k as u32).collect(),
        None => (0..at.len() as u32).collect(),
    };
    let head = serde_json::json!({
        "name": world.get::<Name>(entity).map_or("", |name| name.as_str()),
        "picture": picture.map(|path| path.path().to_string_lossy().into_owned()).unwrap_or_default(),
        "points": at.len(),
        "triangles": triangles.len() / 3,
    });
    writeln!(out, "{head}").unwrap();
    let mut put = |numbers: &[f32]| {
        for number in numbers {
            out.write_all(&number.to_le_bytes()).unwrap();
        }
    };
    for (k, &p) in at.iter().enumerate() {
        put(&moved(k).transform_point3(p).to_array());
    }
    for k in 0..at.len() {
        let normal = normals.get(k).copied().unwrap_or(Vec3::Y);
        put(&moved(k)
            .transform_vector3(normal)
            .normalize_or(Vec3::Y)
            .to_array());
    }
    for k in 0..at.len() {
        put(&uv.get(k).copied().unwrap_or_default());
    }
    for k in 0..at.len() {
        let painted = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(all)) => Vec4::from(all[k]),
            _ => Vec4::ONE,
        };
        // As `clothes.wgsl` does it.
        let over = match dye.get(k).map_or(0, |which| which[0] as usize) {
            0 => Vec4::ONE,
            5 => dyes[(tag >> 16 & 255) as usize + FIRST_NAPE - FIRST_SKIN],
            which => dyes[(tag >> (8 * (which - 1)) & 255) as usize],
        };
        let colour = painted * over * Vec4::from(colour.to_f32_array());
        put(&colour.truncate().to_array());
    }
    for k in triangles {
        out.write_all(&k.to_le_bytes()).unwrap();
    }
}
