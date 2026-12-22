//! Fishing the dry paving of Maren's Green from the Eel Bridge.

mod model;
#[cfg(test)]
mod tests;

use super::{CityPlan, building_verticals};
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
    plan: &CityPlan,
    #[cfg(test)] trial: Option<&super::terrain_trial::View>,
) {
    let gallery = plan
        .buildings
        .iter()
        .find(|b| b.id == "named_eel_bridge")
        .expect("Eel Bridge gallery");
    // The middle of this face is buried in the Moorings. Follow the sill
    // back from the exposed corner to its fourth stud. Local +X faces out.
    let corner = Vec2::from_array(gallery.polygon[2]);
    let along = (corner - Vec2::from_array(gallery.polygon[1])).normalize();
    let joint = corner - along * 5.06;
    let sill = building_verticals(gallery).0 + 0.09;
    #[cfg(test)]
    let sill = sill + trial.map_or(0., |view| view.town_lift(&gallery.id));
    let seat = Transform::from_xyz(joint.x, sill, joint.y)
        .with_rotation(Quat::from_rotation_y(along.x.atan2(along.y)));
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
