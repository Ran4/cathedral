//! How many sets of meshes the renderer has to prepare. It draws meshes of one kind of material, one
//! vertex layout and one group of materials together, and has work to do on the processor for each
//! such set in every frame, once for each view and pass that sees any of it. The shadows are many
//! views: the sun has four and a lantern six. There the group does not matter, but the kind does.
//!
//! A lamp with shadows costs besides, whether its views see anything or not: the renderer goes through
//! all that it does for a picture once for each of them.
//!
//! Every fifth second a line in the log tells how many there are where the player stands.

use std::time::{Duration, Instant};

use bevy::{
    core_pipeline::{
        core_3d::{AlphaMask3d, Opaque3d},
        prepass::{AlphaMask3dPrepass, Opaque3dPrepass},
        schedule::RootNonCameraView,
    },
    pbr::Shadow,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_phase::{BinnedPhaseItem, ViewBinnedRenderPhases},
    },
};

const EVERY: Duration = Duration::from_secs(5);

/// The renderer has to be here still: it goes to a thread of its own when the plugins clean up.
pub(super) fn count(app: &mut App) {
    if let Some(renderer) = app.get_sub_app_mut(RenderApp) {
        renderer.add_systems(Render, tell.in_set(RenderSystems::Cleanup));
    }
}

type Phases<'w, P> = Option<Res<'w, ViewBinnedRenderPhases<P>>>;

/// The views of a pass that draw anything, and the sets in all of them.
fn sets<P: BinnedPhaseItem>(phases: &Phases<P>) -> [usize; 2] {
    let views = phases.iter().flat_map(|phases| phases.values());
    let sets = views.map(|view| {
        view.multidrawable_meshes.len()
            + view.batchable_meshes.len()
            + view.unbatchable_meshes.len()
    });
    sets.filter(|sets| *sets > 0)
        .fold([0, 0], |[views, all], sets| [views + 1, all + sets])
}

fn tell(
    mut last: Local<Option<Instant>>,
    before: (Phases<Opaque3dPrepass>, Phases<AlphaMask3dPrepass>),
    main: (Phases<Opaque3d>, Phases<AlphaMask3d>),
    shadows: Phases<Shadow>,
    lamps: Query<(), With<RootNonCameraView>>,
) {
    if last.is_some_and(|last| last.elapsed() < EVERY) {
        return;
    }
    *last = Some(Instant::now());
    let [before, main] = [
        sets(&before.0)[1] + sets(&before.1)[1],
        sets(&main.0)[1] + sets(&main.1)[1],
    ];
    let [views, shadows] = sets(&shadows);
    info!(
        "[sets] {} in all: {before} in the prepass, {main} in the main pass and {shadows} in \
         {views} views of shadows, and {} views of lamps to go through",
        before + main + shadows,
        lamps.iter().count()
    );
}
