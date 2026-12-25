//! Keeps the shadows of all that is only drawn near by.
//!
//! People, dogs, statues and the wares of the stalls are drawn as far as their `VisibilityRange`
//! goes. In the shadow maps of the sun that is reckoned from the camera too, and to find out
//! where the camera is, Bevy 0.19 takes the number that it has in the main world and looks for a
//! view of that number among those of the renderer, which count for themselves
//! (`prepare_view_uniforms`). As a rule there is none, and then the right place is taken. But a
//! shadow view can have got that very number. Then the distances are reckoned from where that
//! one stands, and whoever is too far from it casts no shadow for as long as the game runs.
//!
//! So such a view is made anew. A number that is given out again is another one.

use bevy::{
    pbr::{DirectionalLightViewEntities, PointAndSpotLightViewEntities, prepare_lights},
    prelude::*,
    render::{Render, RenderApp, RenderSystems, sync_world::MainEntity},
};

pub(super) fn install(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        // What is taken away here, `prepare_lights` makes again at once.
        render.add_systems(
            Render,
            part.in_set(RenderSystems::CreateViews)
                .before(prepare_lights),
        );
    }
}

fn part(
    mut commands: Commands,
    names: Query<&MainEntity>,
    mut suns: Query<&mut DirectionalLightViewEntities>,
    mut lamps: Query<&mut PointAndSpotLightViewEntities>,
) {
    // The sun has its views by the camera that they are for.
    let cameras = suns.iter().flat_map(|sun| sun.keys());
    let cameras: Vec<Entity> = cameras
        .filter_map(|camera| Some(names.get(*camera).ok()?.id()))
        .collect();
    let mut taken: Vec<Entity> = Vec::new();
    for mut sun in &mut suns {
        if sun.values().flatten().any(|view| cameras.contains(view)) {
            taken.extend(sun.drain().flat_map(|(_, views)| views));
        }
    }
    for mut lamp in &mut lamps {
        if lamp.iter().any(|view| cameras.contains(view)) {
            taken.append(&mut lamp);
        }
    }
    if taken.is_empty() {
        return;
    }
    info!("[shadows] a shadow view had the number of the camera: {cameras:?} among {taken:?}");
    for view in taken {
        commands.entity(view).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// The camera, the sun and a lamp as the renderer has them, with four views for the one and
    /// six for the other. `number` is what the camera is called in the main world.
    fn renderer(number: impl Fn(&[Entity]) -> Entity) -> (World, [Entity; 2], Vec<Entity>) {
        let mut world = World::new();
        let views: Vec<Entity> = (0..10).map(|_| world.spawn_empty().id()).collect();
        let camera = world.spawn(MainEntity::from(number(&views))).id();
        let mut cascades = DirectionalLightViewEntities::default();
        cascades.insert(camera, views[..4].to_vec());
        let mut sides = PointAndSpotLightViewEntities::default();
        sides.extend(&views[4..]);
        let lights = [world.spawn(cascades).id(), world.spawn(sides).id()];
        (world, lights, views)
    }

    fn alive(world: &World, views: &[Entity]) -> Vec<bool> {
        let there = views.iter().map(|view| world.get_entity(*view).is_ok());
        there.collect()
    }

    #[test]
    fn no_shadow_view_keeps_the_number_of_the_camera() {
        for (which, gone) in [(3, 0..4), (7, 4..10)] {
            let (mut world, [sun, lamp], views) = renderer(|views| views[which]);
            assert!(alive(&world, &views)[which], "or there is nothing to part");
            world.run_system_once(part).unwrap();
            // All the views of that light are gone and will be made again, and the other light
            // keeps its own.
            let kept: Vec<bool> = (0..10).map(|view| !gone.contains(&view)).collect();
            assert_eq!(alive(&world, &views), kept);
            let cascades = world.get::<DirectionalLightViewEntities>(sun).unwrap();
            let sides = world.get::<PointAndSpotLightViewEntities>(lamp).unwrap();
            let empty = [cascades.is_empty(), sides.is_empty()];
            assert_eq!(empty, [which == 3, which == 7]);
            // The numbers are given out again, but never the same.
            for _ in 0..40 {
                assert_ne!(world.spawn_empty().id(), views[which]);
            }
        }
    }

    #[test]
    fn other_views_are_left_alone() {
        let stranger = Entity::from_raw_u32(4_000).unwrap();
        let (mut world, [sun, lamp], views) = renderer(|_| stranger);
        world.run_system_once(part).unwrap();
        assert_eq!(alive(&world, &views), [true; 10]);
        let cascades = world.get::<DirectionalLightViewEntities>(sun).unwrap();
        assert_eq!(cascades.values().flatten().count(), 4);
        let sides = world.get::<PointAndSpotLightViewEntities>(lamp).unwrap();
        assert_eq!(sides.len(), 6);
    }
}
