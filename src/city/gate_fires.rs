//! The five gates of the city. Light and crackle both read this frame's
//! office in Update. Only the short-lived motion uses elapsed seconds.

use super::{CityMaterials, MeshData, add_log, add_oriented_box};
use crate::{
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
    smart_actors::WorldClockState,
};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use cathedral_sim::Office;
use std::f32::consts::TAU;

#[cfg(test)]
mod tests;

const GROUND: f32 = -0.035;
const HEARTH: f32 = GROUND + 0.90;
const TOP_LOG_ANGLE: f32 = 0.54;

/// Sound and light originate among the logs. Wool's other wall carries the
/// route map. Stone and River have leaves that swing inwards, and are shut
/// from the Snuffing while the fire still burns, so the watch has it within
/// them (`cathedral_sim::gate_leaves`). Open they cover both walls of the
/// passage, to beyond the towers. At Stone everybody who comes along the
/// wall brushes the foot of the towers, so the fire stands free between them
/// under the sky, clear of the arc of a leaf and of the road, where the
/// soldiers wait. At Harne the soldiers of the gate have their places about
/// the middle of the passage, and the fire stands clear of them where it
/// opens to the city. At River it stands against the tower. At Reed people walk
/// close along the whole face of it, so the fire stands on the far side of
/// them, in the street, and beside the mouth of the passage.
pub(crate) const BASKETS: [(&str, Vec3); 5] = [
    ("Wool Gate", Vec3::new(-30.65, HEARTH, 355.40)),
    ("Stone Gate", Vec3::new(336.20, HEARTH, 90.20)),
    ("Harne Gate", Vec3::new(16.75, HEARTH, -461.60)),
    ("River Gate", Vec3::new(-340.84, HEARTH, -113.80)),
    ("Reed Postern", Vec3::new(-305.05, HEARTH, -379.20)),
];

/// None for cold iron, zero for live coals, one for open flame.
pub(crate) fn flame(clock: Option<&WorldClockState>) -> Option<f32> {
    let c = clock.filter(|c| c.present && (0.0..1.0).contains(&c.fraction))?;
    match c.office {
        Office::Lamplight => Some(1.0),
        Office::Snuffing => {
            let left = (Office::Watch.start_fraction() - c.fraction).rem_euclid(1.0);
            Some((left / Office::Snuffing.span_days()).min(1.0) as f32)
        }
        Office::Watch => Some(0.0),
        _ => None,
    }
}

#[derive(Component)]
pub(super) struct Fire(f32);

#[derive(Component)]
pub(super) struct Flames;

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    materials: &CityMaterials,
    trial: Option<&super::terrain_trial::View>,
) {
    let iron = meshes.add(basket());
    let wood = meshes.add(billets());
    let coals = meshes.add(embers());
    let glow = palette.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    for (i, (gate, at)) in BASKETS.into_iter().enumerate() {
        let base = Transform::from_xyz(at.x, GROUND, at.z);
        let (base, at) = if let Some(view) = trial {
            let lift = Vec3::Y * view.ground(at.xz());
            (
                Transform::from_translation(base.translation + lift),
                at + lift,
            )
        } else {
            (base, at)
        };
        commands.spawn((
            Name::new(format!("{gate} iron fire basket")),
            Mesh3d(iron.clone()),
            MeshMaterial3d(materials.iron.clone()),
            base,
        ));
        commands.spawn((
            Name::new(format!("{gate} firewood")),
            Mesh3d(wood.clone()),
            MeshMaterial3d(materials.timber.clone()),
            base,
        ));
        commands
            .spawn((
                Name::new(format!("{gate} fire")),
                Fire(i as f32 * 2.37),
                PointLight {
                    intensity: 0.0,
                    radius: 0.15,
                    shadow_maps_enabled: false,
                    contact_shadows_enabled: false,
                    ..default()
                },
                Transform::from_translation(at),
                Visibility::Hidden,
            ))
            .with_children(|fire| {
                fire.spawn((
                    Mesh3d(coals.clone()),
                    MeshMaterial3d(glow.clone()),
                    Transform::from_xyz(0.0, GROUND - HEARTH, 0.0),
                    NotShadowCaster,
                ));
            });
    }
    // Crossed ribbons and all the sparks use one additive draw. The idle
    // triangle has no meaningful bounding box.
    commands.spawn((
        Name::new("Gate flames and sparks"),
        Flames,
        Mesh3d(meshes.add(idle_batch_mesh())),
        MeshMaterial3d(palette.add(StandardMaterial {
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

fn basket() -> Mesh {
    let hoop = |height: f32, radius: f32, bar: f32| {
        Torus::new(radius - bar, radius + bar)
            .mesh()
            .major_resolution(24)
            .minor_resolution(6)
            .build()
            .translated_by(Vec3::Y * height)
    };
    let mut grate = hoop(0.98, 0.404, 0.026);
    for ring in [hoop(0.79, 0.34, 0.015), hoop(0.60, 0.23, 0.023)] {
        grate.merge(&ring).unwrap();
    }
    let mut bar = |a: Vec3, b: Vec3, radius| {
        let rod = Cylinder::new(radius, a.distance(b))
            .mesh()
            .resolution(8)
            .build()
            .rotated_by(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()))
            .translated_by((a + b) * 0.5);
        grate.merge(&rod).unwrap();
    };
    // Three splayed feet, tied together, then twelve ribs that flare at
    // the belly and turn up to meet the lip.
    for i in 0..12 {
        let radial = |j| Quat::from_rotation_y(j as f32 * TAU / 12.0) * Vec3::X;
        let at = |r: f32, y: f32| radial(i) * r + Vec3::Y * y;
        if i % 4 == 0 {
            bar(at(0.35, 0.005), at(0.21, 0.61), 0.026);
            bar(
                at(0.302, 0.21),
                radial(i + 4) * 0.302 + Vec3::Y * 0.21,
                0.015,
            );
        }
        bar(at(0.0, 0.60), at(0.23, 0.60), 0.014);
        bar(at(0.23, 0.60), at(0.335, 0.79), 0.016);
        bar(at(0.335, 0.79), at(0.40, 0.98), 0.016);
    }
    grate
}

fn billets() -> Mesh {
    let mut wood = MeshData::default();
    for (level, angle) in [0.20, 1.66, TOP_LOG_ANGLE].into_iter().enumerate() {
        let axis = Vec2::from_angle(angle);
        for side in [-0.09, 0.09] {
            let offset = axis.perp() * side;
            let center = Vec3::new(offset.x, 0.69 + 0.14 * level as f32, offset.y);
            add_log(&mut wood, center, 0.073, 0.41 + 0.13 * level as f32, axis);
        }
    }
    wood.into_mesh()
}

fn embers() -> Mesh {
    let mut bed = MeshData::default();
    for i in 0..19 {
        let axis = Vec2::from_angle(i as f32 * 2.4);
        let radius = if i < 12 { 0.229 } else { 0.273 };
        let p = axis * radius;
        let heat = 0.40 + (i * 7 % 13) as f32 * 0.095;
        bed.set_brush([heat, 0.022 * heat * heat, 0.002]);
        add_oriented_box(
            &mut bed,
            Vec3::new(p.x, if i < 12 { 0.69 } else { 0.82 }, p.y),
            Vec3::new(0.036, 0.021 + heat * 0.016, 0.049),
            axis,
        );
    }
    // Narrow seams in the upper billets stay visible when looking down
    // into the grate, where the lower bed is hidden behind the logs.
    let axis = Vec2::from_angle(TOP_LOG_ANGLE);
    for side in [-0.09, 0.09] {
        for (along, width, heat) in [
            (-0.19, 0.045, 0.73),
            (-0.06, 0.067, 1.22),
            (0.13, 0.08, 0.92),
        ] {
            let p = axis * (along + side * 0.42) + axis.perp() * side;
            bed.set_brush([heat, 0.026, 0.002]);
            add_oriented_box(
                &mut bed,
                Vec3::new(p.x, 1.026, p.y),
                Vec3::new(width, 0.016, 0.011),
                axis,
            );
        }
    }
    bed.into_mesh()
}

pub(super) fn animate(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    mut fires: Query<(&Fire, &Transform, &mut PointLight, &mut Visibility)>,
    flames: Query<&Mesh3d, With<Flames>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut batch: Local<BatchScratch>,
) {
    let Ok(handle) = flames.single() else { return };
    let burn = flame(clock.as_deref());
    let eye = camera.single().ok().map(GlobalTransform::translation);
    for (fire, pose, mut light, mut visibility) in &mut fires {
        let Some(f) = burn else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
                light.intensity = 0.0;
            }
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let t = time.elapsed_secs() + fire.0;
        let flicker =
            1.0 + 0.085 * (t * 8.3).sin() + 0.049 * (t * 19.7).sin() + 0.027 * (t * 31.3).sin();
        let intensity = 12_000.0 + 338_000.0 * f * flicker;
        if light.intensity != intensity {
            light.intensity = intensity;
            light.color = Color::srgb(1.0, 0.17 + 0.41 * f, 0.035 + 0.15 * f);
            light.range = 2.2 + 6.8 * f;
        }
        // Most views are hundreds of metres from every gate. Avoid
        // rebuilding and uploading invisible ribbons beyond the fog.
        let distance = eye.map_or(0.0, |p| p.distance(pose.translation));
        if f > 0.0 && distance < 180.0 {
            let fade = ((180.0 - distance) / 40.0).min(1.0);
            dancing_fire(&mut batch, pose.translation, t, f * fade);
        }
    }
    write_batch_mesh_reusing(&mut meshes, &handle.0, &mut batch);
}

fn vertex(batch: &mut BatchScratch, at: Vec3, color: [f32; 4]) {
    batch.positions.push(at.to_array());
    batch.normals.push(Vec3::Y.to_array());
    batch.uvs.push([0.0; 2]);
    batch.colors.push(color);
}

fn dancing_fire(batch: &mut BatchScratch, at: Vec3, t: f32, f: f32) {
    // Each tongue has a bright spine and two transparent edges. Send the
    // bend up the ribbon, keeping the root fixed among the billets.
    for i in 0..7 {
        let axis = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X;
        let phase = t * (7.2 + i as f32 * 0.53) + i as f32 * 3.7;
        let (offset, height, width) = if i == 0 {
            (0.0, 0.98, 0.29)
        } else {
            (0.20, 0.49 + 0.14 * (phase * 0.58).sin(), 0.18)
        };
        let height = f * (height + 0.11 * phase.sin() + 0.045 * (phase * 2.3).sin());
        let root = at + axis * offset + Vec3::Y * 0.025;
        for across in [axis, axis.cross(Vec3::Y)] {
            for row in 0..=7 {
                let u = row as f32 / 7.0;
                let sway = (phase - u * 6.0).sin() * 0.11 * u;
                let center = root + Vec3::Y * (height * u) + axis * (sway - u * offset * 0.43);
                let half = across * (width * (1.0 - u * u) * (0.70 + 0.30 * (u * 6.0).sin()));
                let n = batch.positions.len() as u32;
                let edge = [1.0, 0.038, 0.002, 0.0];
                vertex(batch, center - half, edge);
                vertex(
                    batch,
                    center,
                    [
                        2.65,
                        0.25 + 1.28 * (1.0 - u).powi(2),
                        0.16 * (1.0 - u).powi(3),
                        f.sqrt() * (1.0 - u.powi(4)),
                    ],
                );
                vertex(batch, center + half, edge);
                if row > 0 {
                    for a in [n - 3, n - 2] {
                        batch
                            .indices
                            .extend_from_slice(&[a, a + 1, a + 4, a, a + 4, a + 3]);
                    }
                }
            }
        }
    }

    // Hot fragments lift fast, curl out of the plume and cool in flight.
    // Stagger the short arcs, with fewer fragments as the fire sinks.
    for i in 0..(16.0 * f) as usize {
        let seed = i as f32 * 2.4;
        let age = (t * (0.83 + 0.24 * seed.sin()) + i as f32 * 0.618).fract();
        let radius = 0.11 + 0.31 * age + 0.07 * (t * 6.0 + seed).sin();
        let rise = f * (2.1 + 0.49 * seed.cos()) * age * (1.0 - 0.29 * age);
        let center =
            at + Quat::from_rotation_y(seed + age) * Vec3::X * radius + Vec3::Y * (0.15 + rise);
        let color = [3.0, 1.4 - age, 0.11, (1.0 - age * age) * f];
        let up = Vec3::Y * (0.027 - 0.019 * age);
        for side in [Vec3::X, Vec3::Z] {
            let half = side * 0.009;
            let n = batch.positions.len() as u32;
            for v in [-up, half, up, -half] {
                vertex(batch, center + v, color);
            }
            batch
                .indices
                .extend_from_slice(&[n, n + 1, n + 2, n, n + 2, n + 3]);
        }
    }
}
