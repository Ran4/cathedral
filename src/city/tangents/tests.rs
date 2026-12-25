use super::*;
use crate::city::built_terraces;
use bevy::{asset::AssetPlugin, ecs::system::RunSystemOnce};
use std::collections::BTreeMap;

/// A carved board, a piece of iron, a cloth, and a mesh that a carved thing and a cloth share.
#[test]
fn only_what_has_a_relief_keeps_its_tangents() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>();
    install(&mut app);
    let world = app.world_mut();
    let two_sided = StandardMaterial {
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let carved = materials.add(StandardMaterial {
        normal_map_texture: Some(Handle::default()),
        ..two_sided.clone()
    });
    let iron = materials.add(StandardMaterial::default());
    let cloth = materials.add(two_sided);
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let [board, bar, sheet, shared] = std::array::from_fn(|_| {
        let mesh = Mesh::from(Cuboid::new(1.0, 1.0, 1.0)).with_generated_tangents();
        meshes.add(mesh.unwrap())
    });
    let things = [
        (&board, &carved),
        (&bar, &iron),
        (&sheet, &cloth),
        (&shared, &carved),
        (&shared, &cloth),
    ]
    .map(|(mesh, material)| {
        let thing = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
        world.spawn(thing).id()
    });
    app.update();

    let world = app.world();
    let told = [&board, &bar, &sheet, &shared].map(|mesh| {
        let mesh = world.resource::<Assets<Mesh>>().get(mesh).unwrap();
        mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT)
    });
    assert_eq!(told, [true, false, false, true]);
    let worn = things.map(|thing| {
        let material = world.get::<MeshMaterial3d<StandardMaterial>>(thing);
        material.unwrap().0.clone()
    });
    let [board, bar, sheet, one, other] = &worn;
    assert_eq!([board, bar, one, other], [&carved, &iron, &carved, &cloth]);
    assert_ne!(sheet, &cloth);

    // It rains on the cloth.
    let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
    materials.get_mut(&cloth).unwrap().perceptual_roughness = 0.2;
    app.update();
    app.update();
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    let copy = materials.get(sheet).unwrap();
    assert_eq!(copy.perceptual_roughness, 0.2);
    assert!(!copy.double_sided && copy.cull_mode.is_none());
    assert!(materials.get(&cloth).unwrap().double_sided);
}

/// All that is drawn with tangents, and whether its material has a relief.
fn told(app: &mut App) -> BTreeMap<Entity, bool> {
    let mut drawn = app
        .world_mut()
        .query::<(Entity, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    drawn
        .iter(world)
        .filter(|(_, mesh, _)| {
            let mesh = meshes.get(&mesh.0).unwrap();
            mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT)
        })
        .map(|(thing, _, material)| (thing, has_relief(materials.get(&material.0).unwrap())))
        .collect()
}

#[test]
fn the_reliefs_of_the_city_keep_their_tangents_and_nothing_else_does() {
    let mut app = built_terraces();
    app.update();
    let before = told(&mut app);
    app.world_mut().run_system_once(forget).unwrap();
    let after = told(&mut app);
    let carved: BTreeMap<_, _> = before
        .iter()
        .filter(|(_, relief)| **relief)
        .map(|(thing, relief)| (*thing, *relief))
        .collect();
    assert_eq!(after, carved);
    eprintln!("TANGENTS before={} after={}", before.len(), after.len());
    assert!(after.len() > 20 && before.len() - after.len() > 20);
    // No back that is seen turns its light round, which it did not do before either.
    let world = app.world();
    let materials = world.resource::<Assets<StandardMaterial>>();
    for thing in before.keys().filter(|thing| !after.contains_key(*thing)) {
        let material = world.get::<MeshMaterial3d<StandardMaterial>>(*thing);
        assert!(!turns(materials.get(&material.unwrap().0).unwrap()));
    }
}
