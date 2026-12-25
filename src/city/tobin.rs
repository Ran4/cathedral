//! A single light tells the story on the scaffold. Tobin's puppet keeps
//! his ordinary round down in the city.

#[cfg(test)]
mod tests;

use super::{MeshData, add_oriented_box, north_tower::ladders, painted};
use crate::smart_actors::WorldClockState;
use bevy::{light::NotShadowCaster, math::vec3, prelude::*};
use cathedral_sim::{Office, Weekday};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, spawn).add_systems(Update, animate);
}

// Hold the light out on the street side (+X), clear of the stiles.
const WICK: Vec3 = vec3(0.36, 1.0, 0.);
const BLOW_OUT: f64 = 25. * 60.;

/// Game seconds from the Kindling and the corresponding world positions.
/// Build the path once from the very same rungs that go into the timber.
#[derive(Component)]
struct Climb(Vec<(f64, Vec3)>);

impl Climb {
    fn new() -> Self {
        // Half a second on the first flight, nearly nine on the last
        // at the usual 3600 s day. At 05:15 he is stuck on the fifth.
        let pauses = [12., 30., 54., 84., 144., 210.];
        let mut path = Vec::new();
        let mut elapsed = 0.;
        let mut step = |seconds: f64, feet: Vec3| {
            elapsed += seconds;
            path.push((elapsed, feet + WICK));
        };
        let mut previous: Option<Vec3> = None;
        for (i, ladder) in ladders().enumerate() {
            if let Some(head) = previous {
                // The projecting platform only covers the outgoing half
                // of the bay. Stay on the narrow board to the middle post.
                step(18., head.with_z((head.z + ladder.head.z) * 0.5));
                step(24., ladder.foot);
            } else {
                step(0., ladder.foot - Vec3::Z * 2.3);
                step(18., ladder.foot);
            }
            let halfway = ladder.rungs().count().div_ceil(2);
            for (n, rung) in ladder.rungs().enumerate() {
                step(6., rung);
                if n + 1 == halfway {
                    step(pauses[i], rung);
                }
            }
            step(6., ladder.head);
            previous = Some(ladder.head);
        }
        Self(path)
    }

    fn position(&self, clock: &WorldClockState) -> Option<Vec3> {
        if !clock.present || clock.weekday == Weekday::Bellday {
            return None;
        }
        // Recover exact boundaries after the sim subtracts the whole day.
        let t = (clock.fraction - Office::Kindling.start_fraction()) * 86_400. + 1e-6;
        if !(0.0..BLOW_OUT).contains(&t) {
            return None;
        }
        let next = self.0.partition_point(|&(at, _)| at <= t);
        let (start, a) = self.0[next - 1];
        let Some(&(end, b)) = self.0.get(next) else {
            return Some(a); // Wait on the highest boards before blowing it out.
        };
        // Ease the weight onto each foot. Repeated positions are real stops.
        let u = ((t - start) / (end - start)) as f32;
        Some(a + (b - a) * (u * u * (3. - 2. * u)))
    }
}

// From the lane the horn reads as one point. Up close, a pitched lid
// and four thin corner posts leave the middle of every pane open.
fn ironwork() -> Mesh {
    let mut frame = MeshData::default();
    for y in [-0.15, 0.15] {
        add_oriented_box(&mut frame, Vec3::Y * y, vec3(0.13, 0.01, 0.13), Vec2::X);
    }
    for x in [-0.11, 0.11] {
        for z in [-0.11, 0.11] {
            add_oriented_box(&mut frame, vec3(x, 0., z), vec3(0.01, 0.14, 0.01), Vec2::X);
        }
    }
    let mut mesh = frame.into_mesh();
    let lid = Cone::new(0.185, 0.09)
        .mesh()
        .resolution(4)
        .build()
        .rotated_by(Quat::from_rotation_y(FRAC_PI_4))
        .translated_by(Vec3::Y * 0.205);
    let ring = Torus::new(0.045, 0.06)
        .mesh()
        .major_resolution(16)
        .minor_resolution(6)
        .build()
        .rotated_by(Quat::from_rotation_z(FRAC_PI_2))
        .translated_by(Vec3::Y * 0.295);
    // They are joined corner by corner, so all have to tell the same of them.
    for part in [lid, ring] {
        mesh.merge(&painted(part)).unwrap();
    }
    mesh
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    trial: Option<Res<super::terrain_trial::View>>,
) {
    let climb = Climb::new();
    let climb = {
        let lift = Vec3::Y * trial.map_or(0., |view| view.church());
        Climb(climb.0.into_iter().map(|(t, at)| (t, at + lift)).collect())
    };
    commands
        .spawn((
            Name::new("Tobin's scaffold lantern"),
            climb,
            Visibility::Hidden,
            PointLight {
                color: Color::srgb(1., 0.76, 0.24),
                intensity: 125_000.,
                range: 2.5,
                radius: 0.1,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
        ))
        .with_children(|lamp| {
            lamp.spawn((
                Mesh3d(meshes.add(ironwork())),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.21, 0.15, 0.09),
                    metallic: 0.65,
                    perceptual_roughness: 0.7,
                    ..default()
                })),
                NotShadowCaster,
            ));
            lamp.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.22, 0.28, 0.22))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(1., 0.78, 0.18),
                    emissive: LinearRgba::rgb(5.5, 2.65, 0.12),
                    ..default()
                })),
                NotShadowCaster,
            ));
        });
}

fn animate(
    clock: Option<Res<WorldClockState>>,
    lamp: Single<(&Climb, &mut Transform, &mut Visibility)>,
) {
    let (climb, mut pose, mut visibility) = lamp.into_inner();
    if let Some(at) = clock.as_deref().and_then(|c| climb.position(c)) {
        pose.set_if_neq(Transform::from_translation(at));
        visibility.set_if_neq(Visibility::Inherited);
    } else {
        visibility.set_if_neq(Visibility::Hidden);
    }
}
