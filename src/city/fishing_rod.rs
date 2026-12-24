//! Fishing the dry paving of Maren's Green from the Eel Bridge.

mod model;
#[cfg(test)]
mod tests;

use super::alder;
use crate::smart_actors::WorldClockState;
use bevy::{camera::visibility::VisibilitySystems, prelude::*};

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Catch {
    Shoe,
    Key,
    Bottle,
    Pail,
    Glove,
}

impl Catch {
    const ALL: [Self; 5] = [Self::Shoe, Self::Key, Self::Bottle, Self::Pail, Self::Glove];

    fn visibility(self, today: Self) -> Visibility {
        if self == today {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<StandardMaterial>,
    trial: Option<&super::terrain_trial::View>,
) {
    // Local +X faces out over the Green.
    let lift = trial.map_or(0., |view| view.town_lift(alder::BRIDGE));
    let seat = Transform::from_translation(alder::rod_seat() + Vec3::Y * lift);
    commands.spawn((
        Name::new("Eel Bridge fishing rod"),
        Mesh3d(meshes.add(model::rig())),
        MeshMaterial3d(material.clone()),
        seat,
    ));
    for catch in Catch::ALL {
        commands.spawn((
            Name::new(format!("Eel Bridge catch — {catch:?}")),
            catch,
            Mesh3d(meshes.add(model::catch(catch))),
            MeshMaterial3d(material.clone()),
            seat * Transform::from_translation(model::BEND),
            catch.visibility(Catch::Shoe),
        ));
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        change_catch.before(VisibilitySystems::VisibilityPropagate),
    );
}

fn change_catch(
    clock: Option<Res<WorldClockState>>,
    mut catches: Query<(&Catch, &mut Visibility)>,
    mut last: Local<Option<Catch>>,
) {
    // Keep something on the hook even before the first poll or during a load.
    let Some(clock) = clock.filter(|c| c.present) else {
        return;
    };
    let today = Catch::ALL[clock.day.rem_euclid(Catch::ALL.len() as i64) as usize];
    if *last != Some(today) {
        *last = Some(today);
        for (&catch, mut visibility) in &mut catches {
            visibility.set_if_neq(catch.visibility(today));
        }
    }
}
