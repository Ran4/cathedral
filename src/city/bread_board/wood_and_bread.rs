//! Metres in the board's frame, looking from the queue towards the baker.

use super::CAPACITY;
use crate::city::{MeshData, add_disc_surface, add_oriented_box};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) const TOP: f32 = 0.95;
const PLANK: f32 = 0.155;
const RISE: f32 = 0.098;

// Each upper loaf bridges four below. The base empties from scattered
// places so even the last six don't look like the tail of a regiment.
pub(super) fn place(i: usize) -> Transform {
    const SLOTS: [(i8, i8, i8); CAPACITY] = [
        (1, 2, 0),
        (-3, 2, 0),
        (3, -2, 0),
        (-1, 0, 0),
        (-3, -2, 0),
        (1, -2, 0),
        (3, 0, 0),
        (-1, 2, 0),
        (-3, 0, 0),
        (1, 0, 0),
        (3, 2, 0),
        (-1, -2, 0),
        (0, -1, 1),
        (-2, 1, 1),
        (2, 1, 1),
        (0, 1, 1),
        (-2, -1, 1),
        (2, -1, 1),
        (-1, 0, 2),
        (1, 0, 2),
    ];
    let (x, z, level) = SLOTS[i];
    let yaw = ((i * 7 % 13) as f32 - 6.0) * 0.017;
    Transform::from_xyz(
        x as f32 * 0.138,
        TOP + level as f32 * RISE,
        z as f32 * 0.098,
    )
    .with_rotation(Quat::from_rotation_y(yaw))
}

pub(super) fn trestle() -> MeshData {
    let mut wood = MeshData::default();
    wood.set_brush([2.4, 2.1, 1.8]);
    for x in [-0.46, 0.46] {
        for side in [-1.0, 1.0] {
            let foot = Vec3::new(x, 0.0, side * 0.257);
            let shoulder = Vec3::new(x, TOP - 0.1, side * 0.13);
            let axis = shoulder - foot;
            let rotation = Quat::from_rotation_arc(Vec3::Y, axis.normalize());
            let start = wood.positions.len();
            add_oriented_box(
                &mut wood,
                Vec3::ZERO,
                Vec3::new(0.038, axis.length() * 0.5, 0.038),
                Vec2::X,
            );
            for v in &mut wood.positions[start..] {
                *v = (foot + axis * 0.5 + rotation * Vec3::from_array(*v)).to_array();
            }
            for n in &mut wood.normals[start..] {
                *n = (rotation * Vec3::from_array(*n)).to_array();
            }
        }
        // A cap directly under the planks and a tie between the feet.
        for (height, half) in [
            (TOP - 0.10, Vec3::new(0.055, 0.045, 0.29)),
            (0.28, Vec3::new(0.032, 0.035, 0.255)),
        ] {
            add_oriented_box(&mut wood, Vec3::new(x, height, 0.0), half, Vec2::X);
        }
    }
    add_oriented_box(
        &mut wood,
        Vec3::new(0.0, 0.35, 0.0),
        Vec3::new(0.53, 0.035, 0.037),
        Vec2::X,
    );
    for (i, tint) in [4.8, 4.2, 5.0, 4.55].into_iter().enumerate() {
        wood.set_brush([tint, tint * 0.90, tint * 0.76]);
        let start = wood.uvs.len();
        let z = (i as f32 - 1.5) * PLANK;
        add_oriented_box(
            &mut wood,
            Vec3::new(0.0, TOP - 0.0275, z),
            Vec3::new(0.67, 0.0275, (PLANK - 0.005) * 0.5),
            Vec2::X,
        );
        for uv in &mut wood.uvs[start..] {
            uv[1] += 0.18 * i as f32;
        }
    }
    wood
}

/// Broken traces around the flat heels, revealed as the bottom layer goes.
pub(super) fn flour() -> MeshData {
    let mut dust = MeshData::default();
    dust.set_brush([0.81, 0.69, 0.45]);
    for i in 0..12 {
        let center = place(i).translation.xz();
        for j in 0..18 {
            let t = (i * 18 + j) as f32;
            let angle = TAU * j as f32 / 18.0 + i as f32;
            let radius = 1.0 + 0.13 * (t * 13.7).sin();
            let at = center + Vec2::from_angle(angle) * Vec2::new(0.109, 0.077) * radius;
            // Don't bridge a crack in the planks.
            if (at.y.abs() - PLANK).abs() > 0.011 && at.y.abs() > 0.011 {
                let grain = 0.004 + 0.0025 * (t * 7.9).cos();
                add_disc_surface(&mut dust, at, grain, TOP + 0.001, 4);
            }
        }
    }
    dust.set_brush([0.085, 0.043, 0.018]);
    for x in [-0.46, 0.46] {
        for i in 0..4 {
            let z = (i as f32 - 1.5) * PLANK;
            add_disc_surface(&mut dust, Vec2::new(x, z), 0.008, TOP + 0.001, 8);
        }
    }
    dust
}

/// A flattened heel, oven-browned sides and an elliptical crown. Rotate the
/// meridians before stretching the dough so the three cuts run diagonally.
/// The cuts are in the surface itself, opening to a pale lip on one side.
pub(super) fn loaf() -> MeshData {
    const ACROSS: i32 = 18;
    const ALONG: i32 = 8;
    const RX: f32 = 0.129;
    const RZ: f32 = 0.092;
    const RIM: f32 = 0.034;
    const DOME: f32 = 0.096;
    let mut mesh = MeshData::default();
    let cut = Vec2::from_angle(0.30);
    let mut edge = Vec::new();
    let mut previous = Vec::new();
    for j in -ALONG..=ALONG {
        let (v, width) = (FRAC_PI_2 * j as f32 / ALONG as f32).sin_cos();
        let mut row = Vec::new();
        for i in -ACROSS..=ACROSS {
            if j.abs() == ALONG && i != -ACROSS {
                row.push(row[0]);
                continue;
            }
            let (s, c) = (FRAC_PI_2 * i as f32 / ACROSS as f32).sin_cos();
            let p = cut.rotate(Vec2::new(width * s, v));
            let h = width * c;
            let crust = Vec3::new(0.24, 0.065, 0.014).lerp(Vec3::new(0.54, 0.222, 0.057), h);
            let (relief, color) = match i {
                -5 | 0 | 5 => (-0.006, Vec3::new(0.12, 0.029, 0.007)),
                -4 | 1 | 6 => (0.003, Vec3::new(0.87, 0.52, 0.19)),
                _ => (0.0, crust),
            };
            let score = (4.5 - j.abs() as f32).clamp(0.0, 1.0);
            let position = Vec3::new(p.x * RX, RIM + DOME * h + score * relief, p.y * RZ);
            let normal = Vec3::new(p.x / RX, h / DOME, p.y / RZ);
            mesh.set_brush(crust.lerp(color, score).to_array());
            row.push(mesh.vertex(position, normal, Vec2::ZERO));
        }
        edge.push(row[0]);
        if j.abs() < ALONG {
            edge.insert(0, *row.last().unwrap());
        }
        if !previous.is_empty() {
            for (a, b) in previous.windows(2).zip(row.windows(2)) {
                if a[0] != a[1] {
                    mesh.indices.extend([a[0], b[0], a[1]]);
                }
                if b[0] != b[1] {
                    mesh.indices.extend([a[1], b[0], b[1]]);
                }
            }
        }
        previous = row;
    }
    mesh.set_brush([0.18, 0.051, 0.012]);
    let origin = mesh.vertex(Vec3::ZERO, Vec3::NEG_Y, Vec2::ZERO);
    for (r, y) in [(0.91, 0.012), (0.74, 0.0)] {
        let first = mesh.positions.len() as u32;
        for &id in &edge {
            let rim = Vec3::from_array(mesh.positions[id as usize]).with_y(0.0);
            let normal = Vec3::new(rim.x / (RX * RX), -12.0, rim.z / (RZ * RZ));
            mesh.vertex(rim * r + Vec3::Y * y, normal, Vec2::ZERO);
        }
        for i in 0..edge.len() {
            let j = (i + 1) % edge.len();
            let (a, b) = (first + i as u32, first + j as u32);
            mesh.indices.extend([edge[i], a, b, edge[i], b, edge[j]]);
            if y == 0.0 {
                mesh.indices.extend([origin, b, a]);
            }
        }
        edge = (first..first + edge.len() as u32).collect();
    }
    mesh
}
