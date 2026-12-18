//! Five alley cats. The city owns the ledges and the soundscape owns the
//! voices. A cat is one persistent entity with three already posed meshes.

mod model;
mod perches;
#[cfg(test)]
mod tests;

use bevy::{
    camera::{
        primitives::{Frustum, Sphere as ViewSphere},
        visibility::{VisibilityRange, VisibilitySystems},
    },
    prelude::*,
};
use cathedral_sim::Office;

use super::MeshData;
use crate::{
    controller::PlayerCamera,
    smart_actors::{WorldClockState, saving::WorldLoaded},
    soundscape::CAT_ROOF_ANCHORS,
    weather::WorldWeatherState,
};
pub(super) use perches::{build_perches, shelters};

const DRAW_M: f32 = 75.0;
const CENTRE: Vec3 = Vec3::new(0.0, 0.18, 0.0);
const RADIUS: f32 = 0.43;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Morning,
    Noon,
    Evening,
    Shelter,
    Roof,
}

impl Place {
    fn due(clock: Option<&WorldClockState>, weather: Option<&WorldWeatherState>) -> Option<Self> {
        // The no-engine city has the fixed 17:00 sun. With an engine, wait
        // for its first sample instead of briefly showing the wrong round.
        let office = match clock {
            Some(c) if !c.present => return None,
            Some(c) => c.office,
            None => Office::Waning,
        };
        Some(match office {
            // These are the three calling offices, even in a storm.
            Office::Lamplight | Office::Snuffing | Office::Watch => Self::Roof,
            _ if weather.is_some_and(|w| w.current.kind.is_wet()) => Self::Shelter,
            Office::Kindling | Office::Dayspring => Self::Morning,
            Office::HighWick => Self::Noon,
            Office::Waning => Self::Evening,
        })
    }

    fn pose(self) -> model::Pose {
        match self {
            Self::Morning | Self::Evening => model::Pose::Loaf,
            Self::Noon => model::Pose::Curl,
            Self::Shelter | Self::Roof => model::Pose::Sit,
        }
    }
}

#[derive(Resource)]
pub(super) struct Perches([[Transform; 5]; CAT_ROOF_ANCHORS.len()]);

#[derive(Component)]
struct Cat {
    round: usize,
    current: Option<Place>,
    poses: [Handle<Mesh>; 3],
}

pub(super) fn install(app: &mut App) {
    app.add_message::<WorldLoaded>()
        .add_systems(Startup, spawn)
        // Use the camera *after* this frame's mouse turn or teleport.
        .add_systems(
            PostUpdate,
            settle
                .after(VisibilitySystems::UpdateFrusta)
                .before(VisibilitySystems::CalculateBounds)
                .before(VisibilitySystems::VisibilityPropagate),
        );
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let fur = materials.add(StandardMaterial {
        perceptual_roughness: 0.96,
        reflectance: 0.19,
        ..default()
    });
    for (round, circuit) in perches::ROUNDS.iter().enumerate() {
        let poses =
            model::Pose::ALL.map(|pose| meshes.add(model::cat(circuit.coat, pose).into_mesh()));
        commands.spawn((
            Name::new(circuit.name),
            Mesh3d(poses[0].clone()),
            MeshMaterial3d(fur.clone()),
            Cat {
                round,
                current: None,
                poses,
            },
            Visibility::Hidden,
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 60.0..DRAW_M,
                use_aabb: false,
            },
        ));
    }
}

fn watched(eye: Vec3, view: &Frustum, feet: Vec3) -> bool {
    // Same origin as the distance fade. Be conservative even behind a
    // window or corner, where the head or just the tail could still show.
    eye.distance_squared(feet) <= DRAW_M * DRAW_M
        && view.intersects_sphere(
            &ViewSphere {
                center: (feet + CENTRE).into(),
                radius: RADIUS,
            },
            true,
        )
}

fn settle(
    clock: Option<Res<WorldClockState>>,
    weather: Option<Res<WorldWeatherState>>,
    mut loads: MessageReader<WorldLoaded>,
    perches: Res<Perches>,
    camera: Single<(&GlobalTransform, &Frustum), (With<PlayerCamera>, Without<Cat>)>,
    mut cats: Query<(
        &mut Cat,
        &mut Mesh3d,
        &mut Transform,
        &mut GlobalTransform,
        &mut Visibility,
    )>,
) {
    let loaded = loads.read().count() > 0;
    let due = Place::due(clock.as_deref(), weather.as_deref());
    let (eye, view) = *camera;
    for (mut cat, mut mesh, mut local, mut world, mut visibility) in &mut cats {
        if loaded {
            cat.current = None;
            *visibility = Visibility::Hidden;
        }
        let Some(next) = due else { continue };
        if cat.current == Some(next) {
            continue;
        }
        let destination = perches.0[cat.round][next as usize];
        if cat.current.is_some()
            && (watched(eye.translation(), view, local.translation)
                || watched(eye.translation(), view, destination.translation))
        {
            // Re-evaluate the live office and rain next frame. There is no
            // queued move that can fire after its patch of sun has gone.
            continue;
        }
        cat.current = Some(next);
        mesh.0 = cat.poses[next.pose() as usize].clone();
        *local = destination;
        // These are unparented. Propagation has already run, so publish
        // the new pose and its world position together before culling.
        *world = GlobalTransform::from(destination);
        *visibility = Visibility::Inherited;
    }
}
