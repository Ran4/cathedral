//! Only a relief has to know which way its picture lies on a face. The files of `assets/places` tell
//! that of every corner, also of cloth, iron and wax without a relief. The renderer draws in one set
//! only what tells the same of its corners, so those had sets of their own beside the plain meshes
//! of the city. Here they forget it, in one place for all.
//!
//! It looks the same. One thing the shader of Bevy does only for a mesh without tangents: on the
//! back of a face of a `double_sided` material it turns the normal round (`prepare_world_normal` in
//! `bevy_pbr/src/render/pbr_functions.wgsl`). It must not begin to do that here, so what is drawn
//! from both sides gets the same material without that word. It is still drawn from both sides,
//! which is what `cull_mode` says.

#[cfg(test)]
mod tests;

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    render::render_resource::Face,
};

pub(super) fn install(app: &mut App) {
    // For measuring only: with this every mesh keeps its tangents, as before.
    if std::env::var_os("CATHEDRAL_ALL_TANGENTS").is_none() {
        app.add_systems(PostStartup, forget).add_systems(
            Update,
            follow_the_weather.run_if(resource_exists::<OneSided>),
        );
    }
}

/// The materials that are `double_sided`, and what stands in for each where the tangents are gone.
#[derive(Resource, Default)]
struct OneSided(HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>);

/// Whether the shader asks for the tangents.
fn has_relief(material: &StandardMaterial) -> bool {
    material.normal_map_texture.is_some()
        || material.depth_map.is_some()
        || material.anisotropy_strength != 0.0
        || material.clearcoat != 0.0
}

/// Whether a back that is seen would get its light from the other side.
fn turns(material: &StandardMaterial) -> bool {
    material.double_sided && material.cull_mode != Some(Face::Back)
}

fn one_sided(material: &StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        double_sided: false,
        ..material.clone()
    }
}

#[allow(clippy::type_complexity)]
fn forget(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    drawn: Query<(Entity, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    others: Query<&Mesh3d, Without<MeshMaterial3d<StandardMaterial>>>,
) {
    // What another kind of material asks for nobody knows here.
    let mut asked: HashSet<_> = others.iter().map(|mesh| mesh.0.id()).collect();
    for (_, mesh, material) in &drawn {
        if materials.get(&material.0).is_none_or(has_relief) {
            asked.insert(mesh.0.id());
        }
    }
    let idle: HashSet<_> = drawn
        .iter()
        .map(|(_, mesh, _)| mesh.0.id())
        .filter(|id| !asked.contains(id))
        .filter(|id| {
            let mesh = meshes.get(*id);
            mesh.is_some_and(|mesh| {
                mesh.try_contains_attribute(Mesh::ATTRIBUTE_TANGENT)
                    .is_ok_and(|told| told)
            })
        })
        .collect();
    let mut own = OneSided::default();
    for (thing, mesh, material) in &drawn {
        if !idle.contains(&mesh.0.id()) {
            continue;
        }
        let two_sided = materials
            .get(&material.0)
            .filter(|material| turns(material));
        if let Some(copy) = two_sided.map(one_sided) {
            let copy = own
                .0
                .entry(material.0.id())
                .or_insert_with(|| materials.add(copy));
            commands.entity(thing).insert(MeshMaterial3d(copy.clone()));
        }
    }
    for id in &idle {
        if let Some(mut mesh) = meshes.get_mut(*id) {
            mesh.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
        }
    }
    info!(
        "[tangents] {} meshes without a relief forget them, and {} materials have a copy for it",
        idle.len(),
        own.0.len()
    );
    commands.insert_resource(own);
}

/// Rain, and whatever else changes a material of the city, goes for its copy too.
fn follow_the_weather(
    mut changes: MessageReader<AssetEvent<StandardMaterial>>,
    own: Res<OneSided>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for change in changes.read() {
        if let AssetEvent::Modified { id } = change
            && let Some(copy) = own.0.get(id)
            && let Some(now) = materials.get(*id).map(one_sided)
            && let Some(mut copy) = materials.get_mut(copy)
        {
            *copy = now;
        }
    }
}
