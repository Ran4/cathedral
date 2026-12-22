//! One disputed heap at Three-Curb. The last move is visible in the dirt,
//! even when the player was elsewhere or the game just loaded.

mod model;
#[cfg(test)]
mod tests;

use super::CobbleRoadNetwork;
use crate::smart_actors::WorldClockState;
use bevy::{light::NotShadowCaster, math::vec2, prelude::*};

const YARD: f32 = -0.035;

struct Court {
    at: Vec2,
    yaw: f32,
    // Control points of the drag from the previous door, skirting the
    // raised apron. Only the flat streaks cross Cinder Row.
    via: [Vec2; 2],
}

const COURTS: [Court; 3] = [
    Court {
        // omb_f0173, at the end of the storehouse away from its barrel.
        at: vec2(-98.83, 119.72),
        yaw: 1.406,
        via: [vec2(-92.2, 125.8), vec2(-97.6, 126.1)],
    },
    Court {
        // omb_f0146, beside Petronel of the Row's step.
        at: vec2(-103.77, 129.87),
        yaw: -3.009,
        via: [vec2(-97.1, 122.4), vec2(-91.4, 125.7)],
    },
    Court {
        // omb_i0320, outside the sacks, off the diagonal walk to the well.
        at: vec2(-84.75, 128.60),
        yaw: -1.084,
        via: [vec2(-98.7, 125.9), vec2(-91.0, 129.8)],
    },
];

fn court(clock: Option<&WorldClockState>) -> Option<usize> {
    let c = clock.filter(|c| c.present && (0.0..1.0).contains(&c.fraction))?;
    // Day 2 opens at the storehouse. Before 03:00 it is still yesterday's
    // heap. Reduce first so negative dates and jumps have the same cycle.
    let day = c.day.rem_euclid(COURTS.len() as i64) as usize;
    Some((day + usize::from(c.fraction >= 3.0 / 24.0)) % COURTS.len())
}

pub(crate) fn fly_position(clock: Option<&WorldClockState>) -> Option<Vec3> {
    let at = COURTS[court(clock)?].at;
    Some(Vec3::new(at.x, 0.90, at.y))
}

#[derive(Component)]
struct Heap;

#[derive(Component)]
struct Smear(usize);

pub(super) fn install(app: &mut App) {
    app.add_systems(PostStartup, spawn)
        .add_systems(Update, place);
}

fn spawn(
    mut commands: Commands,
    roads: Res<CobbleRoadNetwork>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    #[cfg(test)] trial: Option<Res<super::terrain_trial::View>>,
) {
    commands.spawn((
        Name::new("Three-Curb dung heap and shovel"),
        Heap,
        Mesh3d(meshes.add(model::heap())),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.86,
            ..default()
        })),
        Visibility::Hidden,
    ));
    let dirt = materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        ..default()
    });
    for i in 0..COURTS.len() {
        commands.spawn((
            Name::new("Three-Curb shovel marks"),
            Smear(i),
            Mesh3d(meshes.add(model::smear(
                i,
                &roads,
                #[cfg(test)]
                trial.as_deref(),
            ))),
            MeshMaterial3d(dirt.clone()),
            NotShadowCaster,
            Visibility::Hidden,
        ));
    }
}

fn place(
    clock: Option<Res<WorldClockState>>,
    mut pile: Query<(&mut Transform, &mut Visibility), With<Heap>>,
    mut marks: Query<(&Smear, &mut Visibility), Without<Heap>>,
    mut last: Local<Option<usize>>,
    #[cfg(test)] trial: Option<Res<super::terrain_trial::View>>,
) {
    let now = court(clock.as_deref());
    if now == *last {
        return;
    }
    *last = now;
    for (mut transform, mut visibility) in &mut pile {
        if let Some(i) = now {
            let Court { at, yaw, .. } = COURTS[i];
            let floor = YARD;
            #[cfg(test)]
            let floor = floor + trial.as_ref().map_or(0., |view| view.ground(at));
            *transform =
                Transform::from_xyz(at.x, floor, at.y).with_rotation(Quat::from_rotation_y(yaw));
            *visibility = Visibility::Inherited;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
    for (trail, mut visibility) in &mut marks {
        *visibility = if Some(trail.0) == now {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
