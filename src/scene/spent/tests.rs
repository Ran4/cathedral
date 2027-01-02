use super::*;
use bevy::{
    ecs::system::RunSystemOnce,
    render::{sync_world::MainEntity, view::RetainedViewEntity},
};

/// A lamp as the renderer has it when it was shown with its shadows: the light, one view for each
/// side, and what is seen from each.
fn lit(world: &mut World, sides: u32) -> (Entity, Vec<Entity>) {
    let views: Vec<Entity> = (0..sides).map(|_| world.spawn_empty().id()).collect();
    let mut own = PointAndSpotLightViewEntities::default();
    own.extend(&views);
    let lamp = world.spawn((light(), own)).id();
    let mut seen = RenderExtractedShadowMapVisibleEntities::default();
    for side in 0..sides {
        let view = RetainedViewEntity::new(MainEntity::from(lamp), None, side);
        seen.subviews.insert(view, default());
    }
    let world = &mut world.entity_mut(lamp);
    world.insert((seen, RenderShadowMapVisibleEntities::default()));
    (lamp, views)
}

fn light() -> ExtractedPointLight {
    ExtractedPointLight {
        color: LinearRgba::WHITE,
        intensity: 1.0,
        range: 17.0,
        radius: 0.05,
        transform: GlobalTransform::IDENTITY,
        shadow_maps_enabled: true,
        contact_shadows_enabled: false,
        shadow_depth_bias: 0.0,
        shadow_normal_bias: 0.0,
        shadow_map_near_z: 0.02,
        spot_light_angles: None,
        volumetric: false,
        soft_shadows_enabled: false,
        affects_lightmapped_mesh_diffuse: true,
    }
}

fn there(world: &World, views: &[Entity]) -> usize {
    let there = views.iter().filter(|view| world.get_entity(**view).is_ok());
    there.count()
}

/// The lantern behind the opening picture, and a spot, which has one view. When either goes out
/// nothing of it is left, and whatever still burns keeps its own.
#[test]
fn a_lamp_that_goes_out_takes_its_shadow_views_with_it() {
    let mut world = World::new();
    let lamps = [6, 1, 6].map(|sides| lit(&mut world, sides));
    world.run_system_once(clear).unwrap();
    for (_, views) in &lamps {
        assert_eq!(there(&world, views), views.len(), "it burns");
    }

    // All that `extract_lights` does when a lamp is hidden.
    for (lamp, _) in &lamps[..2] {
        world.entity_mut(*lamp).remove::<ExtractedPointLight>();
    }
    world.run_system_once(clear).unwrap();
    for (lamp, views) in &lamps[..2] {
        assert_eq!(there(&world, views), 0, "it is out");
        let lamp = world.entity(*lamp);
        // `prepare_lights` gives new ones to a lamp whose list is empty.
        assert!(lamp.get::<PointAndSpotLightViewEntities>().unwrap().is_empty());
        assert!(!lamp.contains::<RenderExtractedShadowMapVisibleEntities>());
        assert!(!lamp.contains::<RenderShadowMapVisibleEntities>());
    }
    let (lamp, views) = &lamps[2];
    assert_eq!(there(&world, views), 6);
    assert!(world.entity(*lamp).contains::<RenderShadowMapVisibleEntities>());
}

/// A newer Bevy may take them away by itself. Then `extract_lights` and `camera_driver` are to be
/// read again, and perhaps none of this is needed any more.
#[test]
fn bevy_is_still_the_one_that_was_read() {
    let lock = include_str!("../../../Cargo.lock");
    assert!(lock.contains("name = \"bevy_pbr\"\nversion = \"0.19.0\""));
}
