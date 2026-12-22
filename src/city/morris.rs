//! The unattended game on the first flag behind the east Tallage bollard.

mod games;
mod model;
#[cfg(test)]
mod tests;

use super::{CUT_MARGIN_Y, CUT_STEP_M, CutBank};
use crate::{
    controller::PlayerController,
    smart_actors::{WorldClockState, saving::WorldLoaded},
};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};
use cathedral_sim::Office;

const BOLLARD_Z: f32 = 22.4;
const WATCH_M: f32 = 15.0;

fn centre() -> Vec3 {
    // At the 6 m floor repeat this is pixel (328, 829) of ombreval_paving.
    // Keep the entire outer rank between the kerb and the joint at x ≈ 374.
    Vec3::new(
        CutBank::East.kerb_x() + 0.42,
        CUT_MARGIN_Y + CUT_STEP_M,
        BOLLARD_Z + 0.46,
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Picture {
    game: usize,
    stage: usize,
}

impl Picture {
    fn due(clock: Option<&WorldClockState>) -> Option<Self> {
        // The engine-free city has a fixed afternoon sun. During a normal
        // start, wait for the real clock before setting out any men.
        let Some(c) = clock else {
            return Some(Self { game: 0, stage: 3 });
        };
        if !c.present || !(0.0..1.0).contains(&c.fraction) {
            return None;
        }
        let stage = match c.office {
            Office::Kindling => 0,
            Office::Dayspring => 1,
            Office::HighWick => 2,
            Office::Waning => 3,
            Office::Lamplight => 4,
            Office::Snuffing | Office::Watch => 5,
        };
        // Day 2 is the first score. Snuffing spans midnight, and the Watch
        // still finds last night's game. Reduce before adding for signed days.
        let day = c.day.rem_euclid(games::GAMES.len() as i64) as usize;
        let overnight = stage == 5 && c.fraction < Office::Kindling.start_fraction();
        let game = (day + usize::from(!overnight)) % games::GAMES.len();
        Some(Self { game, stage })
    }
}

#[derive(Component)]
struct Man(usize);

pub(super) fn install(app: &mut App) {
    app.add_message::<WorldLoaded>()
        .add_systems(Startup, spawn)
        .add_systems(Update, play);
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    #[cfg(test)] trial: Option<Res<super::terrain_trial::View>>,
) {
    let flag = centre();
    #[cfg(test)]
    let flag = flag + Vec3::Y * trial.map_or(0., |view| view.ground(flag.xz()));
    let matte = materials.add(StandardMaterial {
        perceptual_roughness: 0.91,
        reflectance: 0.18,
        ..default()
    });
    let range = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 16.0..22.0,
        use_aabb: false,
    };
    commands.spawn((
        Name::new("The Cut · nine men's morris"),
        Mesh3d(meshes.add(model::scratches())),
        MeshMaterial3d(matte.clone()),
        Transform::from_translation(flag),
        NotShadowCaster,
        range.clone(),
    ));
    let shapes = [meshes.add(model::pebble()), meshes.add(model::tile())];
    for i in 0..18 {
        let angle = i as f32 * 2.4;
        let size = 0.96 + 0.09 * angle.cos();
        commands.spawn((
            Name::new(["White pebble", "Red tile chip"][i % 2]),
            Man(i),
            Mesh3d(shapes[i % 2].clone()),
            MeshMaterial3d(matte.clone()),
            Transform::from_rotation(Quat::from_rotation_y(angle)).with_scale(Vec3::new(
                size,
                1.0 + 0.13 * angle.sin(),
                1.0,
            )),
            Visibility::Hidden,
            range.clone(),
        ));
    }
}

fn play(
    clock: Option<Res<WorldClockState>>,
    player: Query<&Transform, (With<PlayerController>, Without<Man>)>,
    mut loads: MessageReader<WorldLoaded>,
    mut shown: Local<Option<Picture>>,
    mut men: Query<(&Man, &mut Transform, &mut Visibility)>,
    #[cfg(test)] trial: Option<Res<super::terrain_trial::View>>,
) {
    let loaded = loads.read().count() > 0;
    let due = Picture::due(clock.as_deref());
    if *shown == due {
        return;
    }
    // A load starts a different game world, even beside the stone. Otherwise
    // wait for positive evidence of departure and take only the latest bell.
    if !loaded
        && shown.is_some()
        && (due.is_none()
            || !player.single().is_ok_and(|p| {
                p.translation.xz().distance_squared(centre().xz()) > WATCH_M * WATCH_M
            }))
    {
        return;
    }
    *shown = due;
    let position = due.map_or([None; 18], |p| games::position(p.game, p.stage));
    let flag = centre();
    #[cfg(test)]
    let flag = flag + Vec3::Y * trial.map_or(0., |view| view.ground(flag.xz()));
    for (man, mut transform, mut visibility) in &mut men {
        if let Some(point) = position[man.0] {
            transform.translation = flag + point.offset();
            *visibility = Visibility::Inherited;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}
