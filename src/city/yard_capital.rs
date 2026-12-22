//! A week's work on one block beside the tracing floor in Coswald's Yard.

mod model;
#[cfg(test)]
mod tests;

use super::Fixture;
use crate::smart_actors::WorldClockState;
use bevy::{camera::visibility::VisibilitySystems, prelude::*};
use cathedral_sim::Weekday;

const STACK: &str = "coswald_fixture_03";
const TOP: f32 = 1.30;
const PAVING: f32 = 0.012;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Cut {
    Block,
    Drum,
    Bell,
    Blanks,
    Lobes,
    Capital,
}

impl Cut {
    fn on(day: Weekday) -> Self {
        match day {
            Weekday::Second => Self::Block,
            Weekday::Highmarket => Self::Drum,
            Weekday::Fourth => Self::Bell,
            Weekday::Fifth => Self::Blanks,
            Weekday::Lowmarket => Self::Lobes,
            Weekday::Seventh | Weekday::Bellday => Self::Capital,
        }
    }
}

struct Site {
    stand: Transform,
    half: Vec2,
    tracing: Rect,
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    limestone: &Handle<StandardMaterial>,
    fixtures: &[Fixture],
    #[cfg(test)] trial: Option<&super::terrain_trial::View>,
) {
    let Some(stack) = fixtures
        .iter()
        .find(|f| f.id == STACK && f.kind == "stone_stack")
    else {
        return;
    };
    let Some(floor) = fixtures.iter().find(|f| f.id == "coswald_tracing") else {
        return;
    };
    let [x, z] = stack.position;
    let top = TOP;
    #[cfg(test)]
    let top = top + trial.map_or(0., |view| view.ground(Vec2::new(x, z)));
    let site = Site {
        stand: Transform::from_xyz(x, top, z)
            .with_rotation(Quat::from_rotation_y(stack.angle_deg.to_radians())),
        half: Vec2::from_array(stack.size) * 0.5,
        tracing: Rect::from_center_size(
            Vec2::from_array(floor.position),
            Vec2::from_array(floor.size),
        ),
    };
    // One batch per day includes the sweepings. Bellday keeps Seventh's
    // actual mesh, down to the last chip.
    for day in &Weekday::ALL[1..] {
        let cut = Cut::on(*day);
        commands.spawn((
            Name::new(format!("Coswald's limestone — {}", day.label())),
            cut,
            site.stand,
            Mesh3d(meshes.add(model::carve(cut, &site))),
            MeshMaterial3d(limestone.clone()),
            Visibility::Hidden,
        ));
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        show_today.before(VisibilitySystems::VisibilityPropagate),
    );
}

fn show_today(
    clock: Option<Res<WorldClockState>>,
    mut cuts: Query<(&Cut, &mut Visibility)>,
    mut last: Local<Option<Cut>>,
) {
    let today = clock.filter(|c| c.present).map(|c| Cut::on(c.weekday));
    if today != *last {
        *last = today;
        for (&cut, mut visibility) in &mut cuts {
            *visibility = if Some(cut) == today {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
}
