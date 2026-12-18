//! A boatman's pole comes back from the churchyard to hang over the door.
//! Local X runs right as seen from the street, Z out from the masonry.

use super::{MeshData, add_oriented_box};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

#[cfg(test)]
mod tests;

const FIRST: f32 = 2.835;
const PITCH: f32 = 0.21;
const RADIUS: f32 = 0.064;
const DEPTH: f32 = 0.28;

// Linear multipliers on the street batches' nearly black iron and dark
// oak. The newest pole is pale, the oldest black with a raw split below.
const RUST: [f32; 3] = [32.0, 8.5, 3.5];
const WORN: [f32; 3] = [48.0, 21.0, 9.0];
const BLACK: [f32; 3] = [0.18, 0.22, 0.28];
// Butt, socket and wood, bottom to top. Each ends in a fork beyond the socket.
const POLES: [(f32, f32, [f32; 3]); 5] = [
    (-2.52, 2.16, [11.0, 12.0, 12.0]),
    (-2.24, 2.04, [7.0, 4.5, 2.7]),
    (-2.46, 2.28, [2.4, 1.8, 1.4]),
    (-2.33, 2.12, [1.1, 0.9, 0.8]),
    (-2.58, 2.23, BLACK),
];

pub(super) fn hang(id: &str, door: Vec2, out: Vec2, timber: &mut MeshData, iron: &mut MeshData) {
    // Choose the shafts as well as the number, so each family has a
    // different spread of ages. Only the Moorings keeps a split pole.
    let ages: &[usize] = match id {
        "named_moorings_2" => &[0, 1, 2, 3, 4], // Green side, facing Maren's Slip
        "omb_f0128" => &[],                     // Averil Skell, whose family sold the boat
        "omb_f0369" => &[0, 1, 3],              // Gile Tarn
        "omb_i0389" => &[1, 2, 3],              // Idonea Tarn
        "omb_i0135" => &[0, 1, 2],              // Wyn Alder
        "omb_f0169" => &[1],                    // Tobin Alder
        "omb_i0209" => &[0],                    // Ewart Alder
        "omb_i0575" => &[2],                    // Renn Hobbe
        _ => return,
    };

    let wood_start = timber.positions.len();
    let iron_start = iron.positions.len();
    let hooks = if ages.is_empty() { 3 } else { ages.len() };
    for x in [-1.34, 1.34] {
        bracket(iron, x, hooks);
    }
    for (row, &age) in ages.iter().enumerate() {
        let (butt, socket, tint) = POLES[age];
        let y = FIRST + row as f32 * PITCH;
        timber.set_brush(tint);
        shaft(timber, y, butt, socket, RADIUS, age == 4);
        iron.set_brush(RUST);
        shaft(iron, y, socket - 0.18, socket + 0.035, 0.07, false);
        iron.set_brush(WORN);
        shaft(iron, y, socket - 0.188, socket - 0.155, 0.076, false);
        for side in [-1.0, 1.0] {
            let tip = |x: f32, rise: f32| Vec3::new(socket + x, y + side * rise, DEPTH);
            bent_iron(
                iron,
                &[
                    tip(0.01, 0.014),
                    tip(0.09, 0.055),
                    tip(0.18, 0.077),
                    tip(0.29, 0.073),
                ],
                Vec3::Z * 0.018,
            );
        }
    }

    // The street loop has already found the same door and outward normal
    // as the façade builder, including on parcels wound the other way.
    let rotation = Quat::from_rotation_y(out.x.atan2(out.y));
    for (mesh, start) in [(timber, wood_start), (iron, iron_start)] {
        for p in &mut mesh.positions[start..] {
            *p = (rotation * Vec3::from_array(*p) + Vec3::new(door.x, 0.0, door.y)).to_array();
        }
        for n in &mut mesh.normals[start..] {
            *n = (rotation * Vec3::from_array(*n)).to_array();
        }
        mesh.reset_brush();
    }
}

fn bracket(iron: &mut MeshData, x: f32, hooks: usize) {
    // Stand clear of the 13 cm rail above the fieldstone. Two long dogs
    // pass through the strap into the wall, even on a bare plaster face.
    let low = FIRST - 0.15;
    let high = FIRST + (hooks - 1) as f32 * PITCH + 0.08;
    iron.set_brush(RUST);
    add_oriented_box(
        iron,
        Vec3::new(x, (low + high) * 0.5, 0.163),
        Vec3::new(0.052, (high - low) * 0.5, 0.021),
        Vec2::X,
    );
    iron.set_brush(WORN);
    for y in [low + 0.029, high - 0.034] {
        add_oriented_box(
            iron,
            Vec3::new(x, y, 0.09),
            Vec3::new(0.023, 0.023, 0.12),
            Vec2::X,
        );
    }
    iron.set_brush(RUST);
    for i in 0..hooks {
        let y = FIRST + i as f32 * PITCH;
        let seat = y - RADIUS - 0.025;
        bent_iron(
            iron,
            &[
                Vec3::new(x, seat, 0.16),
                Vec3::new(x, seat, DEPTH),
                Vec3::new(x, seat, 0.33),
                Vec3::new(x, y - 0.073, 0.372),
                Vec3::new(x, y - 0.032, 0.392),
                Vec3::new(x, y + 0.049, 0.402),
            ],
            Vec3::X * 0.025,
        );
    }
}

/// Square bar bent in one plane. The first end is buried in the strap
/// or socket. Carry the section through the bend and cap the free end.
fn bent_iron(mesh: &mut MeshData, path: &[Vec3], across: Vec3) {
    let last = path.len() - 1;
    let ring = |i: usize| {
        let p = path[i];
        let axis = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize();
        let b = axis.cross(across);
        [
            p - across - b,
            p + across - b,
            p + across + b,
            p - across + b,
        ]
    };
    let mut previous = ring(0);
    for i in 1..=last {
        let current = ring(i);
        for j in 0..4 {
            let next = (j + 1) % 4;
            let face = [previous[j], previous[next], current[next], current[j]];
            let normal = (face[1] - face[0]).cross(face[3] - face[0]);
            mesh.quad(face, normal, [Vec2::ZERO; 4]);
        }
        previous = current;
    }
    mesh.quad(previous, path[last] - path[last - 1], [Vec2::ZERO; 4]);
}

/// An octagonal shaft with the grain running lengthwise down one plank
/// of the timber texture. The shoe and its binding use the same section.
fn shaft(mesh: &mut MeshData, y: f32, left: f32, right: f32, radius: f32, split: bool) {
    let a = Vec3::new(left, y, DEPTH);
    let b = Vec3::new(right, y, DEPTH);
    let rim = |i: usize| {
        let (s, c) = (i as f32 * FRAC_PI_4).sin_cos();
        Vec3::new(0.0, s, c) * radius
    };
    for i in 0..8 {
        let lo = rim(i);
        let hi = rim(i + 1);
        mesh.triangle([a, a + lo, a + hi], [Vec2::splat(0.27); 3], false);
        mesh.triangle([b, b + hi, b + lo], [Vec2::splat(0.27); 3], false);
        if split && i == 7 {
            split_face(mesh, a, b, lo, hi);
        } else {
            let face = [a + lo, b + lo, b + hi, a + hi];
            mesh.quad(face, lo + hi, face.map(grain));
        }
    }
}

fn grain(p: Vec3) -> Vec2 {
    Vec2::new(0.27 + (p.z - DEPTH) * 0.27, p.x * 0.3 + p.y)
}

/// Replace the lower street-facing facet. A wandering V cut exposes a
/// pale lip above a dark recess, visible to someone looking up from below.
fn split_face(mesh: &mut MeshData, a: Vec3, b: Vec3, lo: Vec3, hi: Vec3) {
    let inward = -(lo + hi).normalize();
    let section = |x, middle: f32, half: f32| {
        let at = Vec3::new(x, a.y, a.z);
        [
            at + lo,
            at + lo.lerp(hi, middle - half),
            at + lo.lerp(hi, middle) + inward * (half * 0.08),
            at + lo.lerp(hi, middle + half),
            at + hi,
        ]
    };
    let mut prev = section(a.x, 0.70, 0.01);
    for (x, middle, half) in [
        (-1.92, 0.31, 0.12),
        (-1.74, 0.58, 0.07),
        (-0.78, 0.71, 0.06),
        (-0.24, 0.26, 0.17),
        (-0.11, 0.59, 0.23),
        (0.32, 0.44, 0.26),
        (0.93, 0.85, 0.06),
        (1.76, 0.32, 0.12),
        (b.x, 0.54, 0.01),
    ] {
        let next = section(x, middle, half);
        for (i, tint) in [BLACK, [0.02; 3], [6.0, 5.2, 4.1], BLACK]
            .into_iter()
            .enumerate()
        {
            let face = [prev[i], next[i], next[i + 1], prev[i + 1]];
            mesh.set_brush(tint);
            mesh.quad(face, Vec3::X.cross(face[3] - face[0]), face.map(grain));
        }
        prev = next;
    }
}
