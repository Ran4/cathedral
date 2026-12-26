//! A clock on the shadow maps.
//!
//! Bevy puts one on every pass but these, though the shadows draw more corners than the picture. So
//! while the game is measured its two systems for them are changed for the ones below, which draw the
//! same in the same place of the order, and tell of each map by its name. The sun has four, and a
//! lamp six.

use std::any::TypeId;

use bevy::{
    core_pipeline::Core3d,
    ecs::schedule::{Schedule, Schedules, SystemWithAccess},
    ecs::system::ScheduleSystem,
    pbr::{
        EARLY_SHADOW_PASS, Shadow, ShadowView, ViewLightEntities, per_view_shadow_pass,
        shared_shadow_pass,
    },
    prelude::*,
    render::{
        RenderApp,
        diagnostic::RecordDiagnostics,
        render_phase::ViewBinnedRenderPhases,
        render_resource::{RenderPassDescriptor, StoreOp},
        renderer::{RenderContext, ViewQuery},
        view::ExtractedView,
    },
};

/// The renderer has to be here still: it goes to a thread of its own when the plugins clean up.
pub(super) fn time(app: &mut App) {
    let Some(renderer) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    let mut schedules = renderer.world_mut().resource_mut::<Schedules>();
    let changed = schedules.get_mut(Core3d).map_or(0, change);
    if changed == 2 {
        info!("[perf] the shadow maps have a clock");
    } else {
        warn!(
            "[perf] {changed} of the 2 systems for shadow maps were found: their time is missing"
        );
    }
}

/// How many of the two were found. A schedule that has run knows its systems already, and is left
/// alone.
fn change(schedule: &mut Schedule) -> usize {
    if schedule.systems().is_ok() {
        return 0;
    }
    let [sun, lamps] = [
        kind(per_view_shadow_pass::<EARLY_SHADOW_PASS>),
        kind(shared_shadow_pass::<EARLY_SHADOW_PASS>),
    ];
    let systems = &mut schedule.graph_mut().systems;
    let keys: Vec<_> = systems.iter().map(|(key, ..)| key).collect();
    let mut changed = 0;
    for key in keys {
        let Some(slot) = systems.get_mut(key) else {
            continue;
        };
        let timed = if slot.system_type() == sun {
            boxed(of_the_sun)
        } else if slot.system_type() == lamps {
            boxed(of_the_lamps)
        } else {
            continue;
        };
        *slot = SystemWithAccess::new(timed);
        changed += 1;
    }
    changed
}

fn kind<M>(system: impl IntoSystem<(), (), M>) -> TypeId {
    IntoSystem::into_system(system).system_type()
}

fn boxed<M>(system: impl IntoSystem<(), (), M>) -> ScheduleSystem {
    Box::new(IntoSystem::into_system(system))
}

fn of_the_sun(
    world: &World,
    view: ViewQuery<&ViewLightEntities>,
    maps: Query<(&ShadowView, &ExtractedView)>,
    phases: Res<ViewBinnedRenderPhases<Shadow>>,
    mut context: RenderContext,
) {
    for &map in &view.into_inner().lights {
        if let Ok((shadow, view)) = maps.get(map) {
            draw(world, (map, shadow, view), &phases, &mut context);
        }
    }
}

fn of_the_lamps(
    world: &World,
    map: ViewQuery<(Entity, &ShadowView, &ExtractedView)>,
    phases: Res<ViewBinnedRenderPhases<Shadow>>,
    mut context: RenderContext,
) {
    draw(world, map.into_inner(), &phases, &mut context);
}

/// `view_shadow_pass` of bevy_pbr 0.19.0 (`src/render/light.rs`, lines 2811 to 2849), and the clock.
fn draw(
    world: &World,
    (map, shadow, view): (Entity, &ShadowView, &ExtractedView),
    phases: &ViewBinnedRenderPhases<Shadow>,
    context: &mut RenderContext,
) {
    let Some(phase) = phases.get(&view.retained_view_entity) else {
        return;
    };
    let diagnostics = context.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let depth_stencil_attachment = Some(shadow.depth_attachment.get_attachment(StoreOp::Store));
    let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some(&shadow.pass_name),
        color_attachments: &[],
        depth_stencil_attachment,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let clock = diagnostics.pass_span(&mut pass, shadow.pass_name.clone());
    if let Err(error) = phase.render(&mut pass, world, map) {
        error!("Error encountered while rendering the shadow phase {error:?}");
    }
    clock.end(&mut pass);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_systems_get_a_clock_and_the_others_are_left_alone() {
        fn another() {}

        let mut schedule = Schedule::new(Core3d);
        schedule.add_systems((
            per_view_shadow_pass::<EARLY_SHADOW_PASS>.before(another),
            another,
            shared_shadow_pass::<EARLY_SHADOW_PASS>.before(another),
        ));
        assert_eq!(change(&mut schedule), 2);
        let systems = &schedule.graph().systems;
        let mut found: Vec<_> = systems
            .iter()
            .map(|(_, system, _)| system.system_type())
            .collect();
        let mut wanted = [kind(of_the_sun), kind(another), kind(of_the_lamps)];
        found.sort();
        wanted.sort();
        assert_eq!(found, wanted);
        // There are none of Bevy's own left to change.
        assert_eq!(change(&mut schedule), 0);
    }

    /// When this fails, read `view_shadow_pass` and the two that call it again, and see that they
    /// still do what is done here.
    #[test]
    fn bevy_is_still_the_one_that_was_read() {
        let lock = include_str!("../../Cargo.lock");
        assert!(lock.contains("name = \"bevy_pbr\"\nversion = \"0.19.0\""));
    }
}
