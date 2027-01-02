//! Takes away the shadow views of a lamp that has gone out.
//!
//! A lamp with shadows has six views in the renderer, one for each side, and a spot has one. Bevy
//! 0.19 goes through all that it does for a picture once for each of them in every frame, also when
//! nothing is to be drawn there (`camera_driver`). It takes them away when the shadows of the lamp are
//! turned off, but not when the lamp is hidden: `extract_lights` only forgets the light, and then
//! `prepare_lights` does not come by it any more.
//!
//! The lantern of the player burns behind the opening picture, so that its programs are built, and is
//! hidden after that (`crate::lantern`). Its six views were gone through for as long as the game ran:
//! some 0.8 ms of every frame, wherever the player stood.
//!
//! So they are taken away here. A lamp that is seen again gets new ones, as it did the first time.

use bevy::{
    pbr::{ExtractedPointLight, PointAndSpotLightViewEntities, prepare_lights},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        view::{RenderExtractedShadowMapVisibleEntities, RenderShadowMapVisibleEntities},
    },
};

#[cfg(test)]
mod tests;

/// For measuring: with `CATHEDRAL_SPENT_VIEWS=1` they stay, as Bevy leaves them.
pub(super) fn install(app: &mut App) {
    if std::env::var_os("CATHEDRAL_SPENT_VIEWS").is_some() {
        info!("[shadows] CATHEDRAL_SPENT_VIEWS: a lamp that has gone out keeps its shadow views");
        return;
    }
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        let clear = clear.in_set(RenderSystems::CreateViews);
        render.add_systems(Render, clear.before(prepare_lights));
    }
}

/// It leaves a lamp as Bevy leaves one whose shadows are turned off.
fn clear(
    mut commands: Commands,
    mut lamps: Query<(Entity, &mut PointAndSpotLightViewEntities), Without<ExtractedPointLight>>,
) {
    for (lamp, mut views) in &mut lamps {
        if views.is_empty() {
            continue;
        }
        for view in views.drain(..) {
            commands.entity(view).despawn();
        }
        commands.entity(lamp).remove::<(
            RenderExtractedShadowMapVisibleEntities,
            RenderShadowMapVisibleEntities,
        )>();
    }
}
