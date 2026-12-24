//! The Scold hangs in the open stage of the watch-bell tower (`bell_square`), just inside the arch
//! of its −X face, which overlooks the square. The axle spans the bay from pier to pier. At full
//! throw her mouth swings out through the arch.

use super::{CityMaterials, CityMeshes, MeshData, add_oriented_box, spawn_mesh_named};
use crate::soundscape::CivicBellState;
use bevy::{math::vec2, prelude::*, transform::TransformSystems};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[cfg(test)]
pub(super) mod tests;

const AXLE: Vec3 = Vec3::new(36.4, 29.55, -183.375);
// Reach out over the paving. Even at full throw the wick is beyond
// the plane of the mouth, so it lights the underside and the clapper.
const LANTERN: Vec3 = Vec3::new(34.00, 25.20, -186.00);
const THROW: f32 = 47_f32.to_radians();
const HINGE: f32 = 0.62;
const ARM: f32 = 2.25;
const BALL: f32 = 0.24;
const SOUND_BOW: f32 = 1.10;

#[derive(Component)]
enum Swing {
    Headstock,
    Clapper,
}

pub(super) fn install(app: &mut App) {
    // Both playback and silent hosts have scheduled this frame's peal in
    // Update. Move the two pivots before their children are propagated.
    app.add_systems(PostUpdate, animate.before(TransformSystems::Propagate));
}

/// +1 opens towards the square. Each half cycle runs from one actual
/// contact to the next. Take a quarter cycle to pull up and to brake.
fn swing(strokes: &[f64], now: f64) -> f32 {
    let n = strokes.len();
    if n < 2 {
        return 0.;
    }
    let end = |i: usize| if i.is_multiple_of(2) { 1. } else { -1. };
    let ease = |dt: f64, interval: f64| {
        if dt >= interval * 0.5 {
            0.
        } else {
            0.5 + 0.5 * (TAU * (dt / interval) as f32).cos()
        }
    };
    match strokes.partition_point(|&at| at < now) {
        0 => ease(strokes[0] - now, strokes[1] - strokes[0]),
        i if i == n => end(n - 1) * ease(now - strokes[n - 1], strokes[n - 1] - strokes[n - 2]),
        i => {
            let t = (now - strokes[i - 1]) / (strokes[i] - strokes[i - 1]);
            end(i - 1) * (PI * t as f32).cos()
        }
    }
}

fn animate(
    time: Res<Time>,
    bell: Option<Res<CivicBellState>>,
    mut pivots: Query<(&Swing, &mut Transform)>,
) {
    let amount = bell.map_or(0., |bell| {
        swing(&bell.curfew_strokes, time.elapsed_secs_f64())
    });
    for (part, mut pose) in &mut pivots {
        let angle = match part {
            Swing::Headstock => -THROW,
            // The iron hangs back inside the turning shell. The ball just
            // reaches the inner face of the thickened lip at either limit.
            Swing::Clapper => ((SOUND_BOW - BALL) / ARM).asin(),
        };
        let rotation = Quat::from_rotation_z(angle * amount);
        if pose.rotation != rotation {
            pose.rotation = rotation;
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    shapes: &CityMeshes,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    palette: &mut Assets<StandardMaterial>,
    trial: Option<&super::terrain_trial::View>,
) {
    let lift = trial.map_or(0., |view| view.town_lift("named_bellstand_tower"));
    frame(commands, meshes, materials, lift);
    lantern(commands, shapes, meshes, materials, lift);
    let axle = AXLE;
    let axle = axle + Vec3::Y * lift;

    // She is old and dark: as light as the stone round her she was a bell of clay in the evening.
    // The ball is of worn iron, only so much paler than the hollow behind it that one finds it from
    // the street. When it was nearly white it looked like a lamp. Both take their light from the scene.
    let bronze = palette.add(StandardMaterial {
        base_color: Color::srgb(0.37, 0.32, 0.215),
        metallic: 0.40,
        perceptual_roughness: 0.62,
        ..default()
    });
    let iron = palette.add(StandardMaterial {
        base_color: Color::srgb(0.34, 0.31, 0.27),
        metallic: 0.40,
        perceptual_roughness: 0.60,
        ..default()
    });

    commands
        .spawn((
            Name::new("The Scold headstock"),
            Swing::Headstock,
            Transform::from_translation(axle),
            Visibility::Inherited,
        ))
        .with_children(|stock| {
            stock.spawn((
                Name::new("The Scold axle"),
                Mesh3d(shapes.cylinder.clone()),
                MeshMaterial3d(materials.iron.clone()),
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(0.16, 4.12, 0.16)),
            ));
            stock.spawn((
                Name::new("The Scold oak yoke"),
                Mesh3d(shapes.cube.clone()),
                MeshMaterial3d(materials.timber.clone()),
                Transform::from_scale(Vec3::new(0.82, 0.66, 3.64)),
            ));
            stock.spawn((
                Name::new("The Bellstand watch-bell"),
                Mesh3d(meshes.add(casting().into_mesh())),
                MeshMaterial3d(bronze),
            ));
            stock
                .spawn((
                    Name::new("The Scold clapper"),
                    Swing::Clapper,
                    Transform::from_xyz(0., -HINGE, 0.),
                    Visibility::Inherited,
                ))
                .with_children(|clapper| {
                    clapper.spawn((
                        Mesh3d(shapes.cylinder.clone()),
                        MeshMaterial3d(materials.iron.clone()),
                        Transform::from_xyz(0., -ARM * 0.5, 0.)
                            .with_scale(Vec3::new(0.075, ARM, 0.075)),
                    ));
                    clapper.spawn((
                        Name::new("The Scold clapper ball"),
                        Mesh3d(shapes.sphere.clone()),
                        MeshMaterial3d(iron),
                        Transform::from_xyz(0., -ARM, 0.).with_scale(Vec3::splat(BALL)),
                    ));
                });
        });
}

/// Turn the section down the shoulder, over the lip and back up the
/// inside. A solid bottom would hide the clapper from the paving.
fn casting() -> MeshData {
    // Radius, drop from axle, polish on the band below this point.
    let profile = [
        (0.32, 0.20, 0.65),
        (0.32, 0.41, 1.25),
        (0.73, 0.53, 1.00),
        (0.88, 0.73, 1.45),
        (0.92, 0.77, 1.25),
        (0.92, 0.86, 0.65),
        (0.89, 0.89, 0.92),
        (0.92, 1.50, 1.00),
        (1.01, 2.03, 1.55),
        (1.07, 2.07, 1.30),
        (1.08, 2.14, 0.72),
        (1.06, 2.17, 1.00),
        (1.20, 2.47, 1.18),
        (1.43, 2.69, 1.50),
        (1.46, 2.80, 1.35),
        (1.40, 2.85, 1.55),
        (1.20, 2.85, 0.95),
        (SOUND_BOW, 2.76, 0.24),
        (SOUND_BOW, 2.46, 0.17),
        (0.79, 1.60, 0.12),
        (0.72, 0.85, 0.10),
        (0.08, HINGE, 0.10),
    ];
    let mut shell = MeshData::default();
    let radial = |i: usize| {
        let (s, c) = (TAU * i as f32 / 32.).sin_cos();
        Vec3::new(c, 0., s)
    };
    for &[(r, y, shine), (s, z, _)] in profile.array_windows() {
        // The rubbed lip catches the lantern around the dark hollow.
        for i in 0..32 {
            shell.set_brush(weathered(shine, i, y));
            let (a, b) = (radial(i), radial(i + 1));
            let normal = (a + b).normalize() * (z - y) + Vec3::Y * (s - r);
            shell.quad(
                [
                    a * r - Vec3::Y * y,
                    b * r - Vec3::Y * y,
                    b * s - Vec3::Y * z,
                    a * s - Vec3::Y * z,
                ],
                normal,
                [Vec2::ZERO; 4],
            );
        }
    }
    shell
}

/// Old bronze: green where the rain has run down it and lain, and brown between and where it is
/// rubbed.
fn weathered(shine: f32, side: usize, drop: f32) -> [f32; 3] {
    let a = side as f32 * TAU / 32.;
    let run = 0.5 + 0.25 * (3. * a + 0.7).sin() + 0.25 * (7. * a + 2. * drop).sin();
    let green = (1.7 - shine).clamp(0., 1.) * 0.95 * run;
    let [r, g, b] = [1. - 0.48 * green, 1. + 0.08 * green, 1. + 0.28 * green];
    // The rubbed bands are lighter, but not by half.
    let shine = shine.min(1. + 0.6 * (shine - 1.));
    [r, g, b].map(|v| v * shine * (0.86 + 0.22 * run))
}

/// The timbers that carry her, from the ends of the yoke into the piers. The walls of the stage are
/// 3.9 m from the middle on their inside.
fn frame(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &CityMaterials, lift: f32) {
    const YOKE: f32 = 1.85;
    const SEAT: f32 = 4.35;
    let cheek = Cuboid::new(0.68, 0.55, SEAT - YOKE).mesh().build();
    let middle = Vec3::Z * ((SEAT + YOKE) * 0.5);
    let mut beams = cheek.clone().translated_by(middle);
    beams.merge(&cheek.translated_by(-middle)).unwrap();
    // A strut under each, from the wall to where the axle bears.
    let [head, foot] = [vec2(2.35, -0.20), vec2(4.05, -1.75)];
    let slope = foot - head;
    for side in [-1., 1.] {
        let brace = Cuboid::new(0.40, 0.31, slope.length())
            .mesh()
            .build()
            .rotated_by(Quat::from_rotation_x(side * (-slope.y).atan2(slope.x)))
            .translated_by(Vec3::new(
                0.,
                (head.y + foot.y) * 0.5,
                side * (head.x + foot.x) * 0.5,
            ));
        beams.merge(&brace).unwrap();
    }
    spawn_mesh_named(
        commands,
        &meshes.add(beams),
        &materials.timber,
        Transform::from_translation(AXLE + Vec3::Y * lift),
        "The Scold bearing timbers",
    );
}

fn lantern(
    commands: &mut Commands,
    shapes: &CityMeshes,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    lift: f32,
) {
    let wick = LANTERN;
    let wick = wick + Vec3::Y * lift;
    let mut iron = MeshData::default();
    let mut bar = |at, half| add_oriented_box(&mut iron, at, half, Vec2::X);
    // Fit the hook between the left bearing timber and the hood.
    let reach = AXLE - LANTERN;
    bar(
        Vec3::new(reach.x * 0.5, reach.y, 0.),
        Vec3::new(reach.x * 0.5 + 0.06, 0.085, 0.085),
    );
    bar(
        Vec3::Y * ((reach.y + 0.55) * 0.5),
        Vec3::new(0.035, (reach.y - 0.55) * 0.5, 0.035),
    );
    for side in [-1., 1.] {
        bar(Vec3::Y * side * 0.37, Vec3::new(0.32, 0.045, 0.32));
        for other in [-1., 1.] {
            bar(
                Vec3::new(side * 0.24, 0., other * 0.24),
                Vec3::new(0.035, 0.37, 0.035),
            );
        }
    }
    spawn_mesh_named(
        commands,
        &meshes.add(iron.into_mesh()),
        &materials.iron,
        Transform::from_translation(wick),
        "The Scold lantern cage",
    );
    spawn_mesh_named(
        commands,
        &shapes.pyramid,
        &materials.iron,
        Transform::from_translation(wick + Vec3::Y * 0.54).with_scale(Vec3::new(0.46, 0.30, 0.46)),
        "The Scold lantern hood",
    );
    commands.spawn((
        Name::new("The Scold lantern"),
        Mesh3d(shapes.cube.clone()),
        MeshMaterial3d(materials.lantern_glass.clone()),
        PointLight {
            // Fixed daylight exposure (EV100 12.8). The far side of the
            // swinging skirt is over five metres from this one wick.
            color: Color::srgb(1.0, 0.78, 0.48),
            intensity: 2_400_000.,
            range: 7.5,
            radius: 0.24,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(wick).with_scale(Vec3::new(0.48, 0.70, 0.48)),
    ));
}
