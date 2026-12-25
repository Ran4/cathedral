//! Keeps the shadows of all that is only drawn near by.
//!
//! People, dogs, statues, the wares of the stalls and the timber of the fronts are drawn as far
//! as their `VisibilityRange` goes. In the shadow maps of the sun that is reckoned from the
//! camera too, and to find out where the camera is, Bevy 0.19 takes the number that it has in the
//! main world and looks for a view of that number among those of the renderer, which count for
//! themselves (`prepare_view_uniforms`). As a rule there is none, and then the right place is
//! taken. But a shadow view can have got that very number. Then the distances are reckoned from
//! where that one stands, and whoever is too far from it casts no shadow for as long as the game
//! runs.
//!
//! So such a view is made anew. A number that is given out again is another one.

use bevy::{
    pbr::{DirectionalLightViewEntities, PointAndSpotLightViewEntities, prepare_lights},
    prelude::*,
    render::{Render, RenderApp, RenderSystems, sync_world::MainEntity},
};

#[cfg(test)]
mod tests;

/// For proving it, what `CATHEDRAL_NAMESAKE` makes certain that chance does once in a while: the
/// outermost shadow view of the sun gets the number of the camera.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Clash {
    Never,
    /// With 1. The view is made anew and all keep their shadows.
    Parted,
    /// With `stay`. It is left there, and one sees what Bevy does by itself.
    Left,
}

impl Clash {
    fn of(asked: Option<&str>) -> Self {
        match asked {
            None => Self::Never,
            Some("stay") => Self::Left,
            Some(_) => Self::Parted,
        }
    }
}

/// So many numbers are given out in the main world before the camera gets one, if the two are to
/// clash. The renderer has not come that far then.
const AHEAD: usize = 30_000;

pub(super) fn install(app: &mut App) {
    let clash = Clash::of(std::env::var("CATHEDRAL_NAMESAKE").ok().as_deref());
    if clash != Clash::Never {
        info!(
            "[shadows] CATHEDRAL_NAMESAKE: a shadow view gets the number of the camera ({clash:?})"
        );
        app.world_mut().spawn_batch((0..AHEAD).map(|_| ()));
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    if clash != Clash::Never {
        let force = force.in_set(RenderSystems::CreateViews);
        render.add_systems(Render, force.before(part).before(prepare_lights));
    }
    if clash != Clash::Left {
        // What is taken away here, `prepare_lights` makes again at once.
        let part = part.in_set(RenderSystems::CreateViews);
        render.add_systems(Render, part.before(prepare_lights));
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

fn force(world: &mut World, mut done: Local<bool>) {
    if *done {
        return;
    }
    match clash(world) {
        None => return,
        Some(true) => info!("[shadows] the outermost shadow view has the number of the camera"),
        Some(false) => error!("[shadows] no shadow view could be given the number of the camera"),
    }
    *done = true;
}

/// Puts an entity with the number of the camera in the place of the outermost shadow view of the
/// sun. None if the sun has no views yet, and false if that number is not to be had.
fn clash(world: &mut World) -> Option<bool> {
    let mut suns = world.query::<(Entity, &DirectionalLightViewEntities)>();
    let (sun, camera, outermost) = suns.iter(world).find_map(|(sun, views)| {
        let (camera, views) = views.iter().next()?;
        Some((sun, *camera, *views.last()?))
    })?;
    let number = world.get::<MainEntity>(camera)?.id();
    // They are given out one after another, so in the end that one is too.
    let mut others = Vec::new();
    let found = loop {
        let next = world.spawn_empty().id();
        if next == number {
            break true;
        }
        others.push(next);
        if others.len() > 4 * AHEAD {
            break false;
        }
    };
    for other in others {
        world.despawn(other);
    }
    if found {
        world.despawn(outermost);
        let mut views = world.get_mut::<DirectionalLightViewEntities>(sun)?;
        *views.get_mut(&camera)?.last_mut()? = number;
    }
    Some(found)
}
