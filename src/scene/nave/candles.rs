//! A single set of meshes for all five chandeliers. Leave the bronze and
//! the ivory wax visible against the next crown when the fire goes out.

use super::Group;
use crate::scene::Fabric;
use crate::scene::{CathedralMaterials, CathedralMeshes, spawn_cylinder};
use bevy::{light::NotShadowCaster, mesh::VertexAttributeValues, prelude::*};
use std::f32::consts::TAU;

#[derive(Clone)]
pub(in crate::scene) struct CrownMeshes {
    bronze: Handle<Mesh>,
    tapers: Handle<Mesh>,
    flames: Handle<Mesh>,
    single_flame: Handle<Mesh>,
}

/// A broad foot around the wick, narrowing to a slightly bent tip.
fn flame() -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().uv(12, 10);
    if let Some(VertexAttributeValues::Float32x3(vertices)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for [x, y, z] in vertices {
            let width = 0.85 - *y * 0.67;
            *x = *x * width + 0.22 * (*y).max(0.0).powi(2);
            *z *= width;
        }
    }
    mesh
}

impl CrownMeshes {
    pub(in crate::scene) fn new(meshes: &mut Assets<Mesh>) -> Self {
        const RADIUS: f32 = 2.15;
        let mut bronze = Torus::new(RADIUS - 0.085, RADIUS + 0.085)
            .mesh()
            .major_resolution(48)
            .minor_resolution(8)
            .build()
            .scaled_by(Vec3::new(1.0, 1.65, 1.0));
        let single = flame();
        let taper = Cylinder::new(0.08, 0.42)
            .mesh()
            .resolution(10)
            .build()
            .translated_by(Vec3::Y * 0.33);
        let fire = single
            .clone()
            .scaled_by(Vec3::new(0.075, 0.14, 0.075))
            .translated_by(Vec3::Y * 0.68);
        let mut tapers = taper.clone().translated_by(Vec3::X * RADIUS);
        let mut flames = fire.clone().translated_by(Vec3::X * RADIUS);
        for i in 0..12 {
            let radial = Quat::from_rotation_y(i as f32 * TAU / 12.0) * Vec3::X;
            if i > 0 {
                tapers
                    .merge(&taper.clone().translated_by(radial * RADIUS))
                    .unwrap();
                flames
                    .merge(&fire.clone().translated_by(radial * RADIUS))
                    .unwrap();
            }
            if i % 3 == 0 {
                // Four stays meet the existing central hanger above the wicks.
                let foot = radial * (RADIUS - 0.07);
                let top = Vec3::Y * 2.8;
                let stay = Cylinder::new(0.034, foot.distance(top))
                    .mesh()
                    .resolution(8)
                    .build()
                    .rotated_by(Quat::from_rotation_arc(Vec3::Y, (top - foot).normalize()))
                    .translated_by((foot + top) * 0.5);
                bronze.merge(&stay).unwrap();
            }
        }
        Self {
            bronze: meshes.add(bronze),
            tapers: meshes.add(tapers),
            flames: meshes.add(flames),
            single_flame: meshes.add(single),
        }
    }

    pub(in crate::scene) fn hang(
        &self,
        commands: &mut Commands,
        material: &CathedralMaterials,
        group: Group,
        z: f32,
    ) {
        let at = Transform::from_xyz(0.0, 17.5, z);
        for (mesh, surface) in [
            (&self.bronze, &material.bronze),
            (&self.tapers, &material.wax),
        ] {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(surface.clone()),
                at,
                NotShadowCaster,
                Fabric,
            ));
        }
        commands.spawn((
            group,
            Mesh3d(self.flames.clone()),
            MeshMaterial3d(material.candle.clone()),
            at,
            NotShadowCaster,
            Fabric,
        ));
    }
}

/// A bowl of oil with its flame, on a chain from the vault.
pub(in crate::scene) struct Lamp {
    pub(super) at: Vec3,
    /// Where the chain ends in the vault.
    pub(super) vault: f32,
    pub(super) lumens: f32,
    range: f32,
}

impl Lamp {
    const fn sanctuary(x: f32, y: f32, z: f32) -> Self {
        Self {
            at: Vec3::new(x, y, z),
            vault: 41.0,
            lumens: 8_000_000.0,
            range: 56.0,
        }
    }

    /// Along the nave and the choir, across the crossing and out in the arms. None of it may
    /// reach the street through the walls.
    const fn way(x: f32, y: f32, z: f32, vault: f32, lumens: f32, range: f32) -> Self {
        Self {
            at: Vec3::new(x, y, z),
            vault,
            lumens,
            range,
        }
    }

    const fn pier(x: f32, z: f32) -> Self {
        Self::way(x, 6.5, z, 37.9, 4_200_000.0, 21.0)
    }

    /// Four on the arches of the crossing, which light the wide floor between them.
    const fn crossing(x: f32, z: f32) -> Self {
        Self::way(x, 6.5, z, 38.0, 9_000_000.0, 32.0)
    }
}

/// Three before the high altar, for two alone would be a scandal here, one over those who
/// come in and a pair under the organ behind them, one at every pier along the way to the
/// altar, and two in either arm. Nobody puts these out: after the last stroke they and the
/// altar candle are all the light in the church, enough to find the way by. The aisles stay
/// dark.
pub(in crate::scene) const LAMPS: [Lamp; 24] = [
    Lamp::sanctuary(-6.2, 7.4, -74.0),
    Lamp::sanctuary(0.0, 8.8, -70.4),
    Lamp::sanctuary(6.2, 7.4, -74.0),
    Lamp::way(0.0, 8.0, 68.0, 40.9, 5_000_000.0, 15.0),
    Lamp::way(-8.6, 4.9, 74.4, 15.1, 1_600_000.0, 8.5),
    Lamp::way(8.6, 4.9, 74.4, 15.1, 1_600_000.0, 8.5),
    Lamp::pier(-8.0, 56.0),
    Lamp::pier(8.0, 56.0),
    Lamp::pier(-8.0, 40.0),
    Lamp::pier(8.0, 40.0),
    Lamp::pier(-8.0, 24.0),
    Lamp::pier(8.0, 24.0),
    Lamp::pier(-8.0, 8.0),
    Lamp::pier(8.0, 8.0),
    Lamp::crossing(-8.0, -7.4),
    Lamp::crossing(8.0, -7.4),
    Lamp::crossing(-8.0, -38.6),
    Lamp::crossing(8.0, -38.6),
    Lamp::pier(-8.0, -54.0),
    Lamp::pier(8.0, -54.0),
    Lamp::way(-32.8, 8.0, -23.0, 40.6, 9_000_000.0, 22.0),
    Lamp::way(32.8, 8.0, -23.0, 40.6, 9_000_000.0, 22.0),
    Lamp::way(-50.4, 8.0, -23.0, 40.6, 7_000_000.0, 17.0),
    Lamp::way(50.4, 8.0, -23.0, 40.6, 7_000_000.0, 17.0),
];

pub(in crate::scene) fn hang_lamp(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    lamp: &Lamp,
) {
    let at = lamp.at;
    let chain = lamp.vault - at.y - 0.35;
    for (surface, y, radius, height) in [
        (&material.gold, -0.30, 0.42, 0.10),
        (&material.gold, -0.42, 0.26, 0.16),
        (&material.bronze, 0.35 + chain * 0.5, 0.03, chain),
    ] {
        spawn_cylinder(commands, mesh, surface, at + Vec3::Y * y, radius, height);
    }
    commands.spawn((
        Name::new("Lamp flame"),
        Mesh3d(mesh.crown.single_flame.clone()),
        MeshMaterial3d(material.candle.clone()),
        Transform::from_translation(at).with_scale(Vec3::new(0.13, 0.24, 0.13)),
        NotShadowCaster,
        Fabric,
    ));
    commands.spawn((
        Name::new("Lamp"),
        PointLight {
            color: Color::srgb(1.0, 0.76, 0.50),
            intensity: lamp.lumens,
            range: lamp.range,
            radius: 0.2,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
        Fabric,
    ));
}

pub(in crate::scene) fn altar_candle(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    base: Vec3,
) {
    // The socket stands directly on the tabernacle. This candle has no
    // stroke number. It burns all day, and after the seventh stroke with nothing
    // but the lamps on their chains.
    for (surface, y, radius, height) in [
        (&material.bronze, 0.045, 0.31, 0.09),
        (&material.gold, 0.10, 0.24, 0.08),
        (&material.wax, 0.54, 0.155, 0.82),
        (&material.wood, 0.98, 0.019, 0.07),
    ] {
        spawn_cylinder(commands, mesh, surface, base + Vec3::Y * y, radius, height);
    }
    let at = base + Vec3::Y * 1.18;
    commands.spawn((
        Name::new("High altar flame"),
        Mesh3d(mesh.crown.single_flame.clone()),
        MeshMaterial3d(material.candle.clone()),
        Transform::from_translation(at).with_scale(Vec3::new(0.115, 0.19, 0.115)),
        NotShadowCaster,
        Fabric,
    ));
    commands.spawn((
        Name::new("High altar candle"),
        PointLight {
            color: Color::srgb(1.0, 0.55, 0.20),
            intensity: 18_000.0,
            range: 6.0,
            radius: 0.12,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
        Fabric,
    ));
}
