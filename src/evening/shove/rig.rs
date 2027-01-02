//! The forms of what is played with at the long board: the coins, the player's arm over it, the shade under all
//! of that, and the chalk on the rails. They count as the board does (`super`).

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use cathedral_sim::evening::shove::board::{HALF_M, RADIUS_M};

use crate::map::rig as hands;

const HAND: &[u8] = include_bytes!("../../../assets/figures/shove_hand.bin");
/// Where the coin is under the two fingers, from the wrist.
const UNDER_THE_FINGERS: Vec3 = Vec3::new(0.0155, -0.1382, -0.0530);
/// The arm comes in over the rail from the right, a little down towards the coin.
pub(super) const ARM_YAW: f32 = 0.52;
const ARM_TILT: f32 = 0.31;
const ARM_ROLL: f32 = -0.14;
const ELBOW: Vec3 = Vec3::new(2.05, 0.10, -0.42);
/// The sleeve goes on out of the picture, where an arm that is stretched out has its elbow.
pub(super) const LONG_SLEEVE: f32 = 1.6;

/// The player's coin is a worn groat, and the other one is of copper.
pub(super) const SILVER: Color = Color::srgb(0.70, 0.67, 0.60);
pub(super) const COPPER: Color = Color::srgb(0.50, 0.33, 0.24);
const THICK_M: f32 = 0.0022;

pub(super) fn metal(colour: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: colour,
        metallic: 0.45,
        perceptual_roughness: 0.42,
        reflectance: 0.5,
        ..hands::painted_material(false)
    }
}

/// A picture of a single point, for how much of the light from all around comes to a surface.
pub(super) fn so_much(light: f32) -> Image {
    let light = (light.clamp(0.0, 1.0) * 255.0).round() as u8;
    Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[light, light, light, 255],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub(super) fn hand_mesh() -> Mesh {
    hands::hand_of(HAND, 8)
}

/// The hand with the coin at `at` under its two fingers, and the sleeve from its wrist to the elbow.
pub(super) fn arm(at: Vec3) -> [Transform; 2] {
    let (sin, cos) = ARM_YAW.sin_cos();
    let (down, level) = ARM_TILT.sin_cos();
    let fingers = vec3(-cos * level, -down, sin * level);
    let turned = |back: Vec3, up: Vec3| {
        let across = back.cross(up).normalize();
        Quat::from_mat3(&Mat3::from_cols(across, back, across.cross(back)))
    };
    let rotation = turned(-fingers, Vec3::Y) * Quat::from_rotation_y(ARM_ROLL);
    let wrist = at + Vec3::Y * THICK_M - rotation * UNDER_THE_FINGERS;
    let sleeve = turned((ELBOW - wrist).normalize(), rotation * Vec3::Z);
    let put = |rotation| Transform::from_translation(wrist).with_rotation(rotation);
    [put(rotation), put(sleeve)]
}

fn mesh(corners: Vec<(Vec3, Vec3, Vec2, [f32; 4])>, indices: Vec<u32>) -> Mesh {
    let all = corners.iter();
    let at: Vec<[f32; 3]> = all.clone().map(|corner| corner.0.to_array()).collect();
    let out: Vec<[f32; 3]> = all.clone().map(|corner| corner.1.to_array()).collect();
    let uvs: Vec<[f32; 2]> = all.clone().map(|corner| corner.2.to_array()).collect();
    let colours: Vec<[f32; 4]> = all.map(|corner| corner.3).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, out)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

/// How high the stamp stands out at a place on the coin, whose edge is at 1: a long cross with a pellet in each
/// corner, in a ring, with worn letters round that, and the rim.
fn stamp(at: Vec2) -> f32 {
    let (far, round) = (at.length(), at.y.atan2(at.x));
    let mut high = 0.0_f32;
    if at.x.abs().min(at.y.abs()) < 0.075 && far < 0.86 {
        high = 0.5;
    }
    if (far - 0.60).abs() < 0.035 || (at.abs() - 0.27).length() < 0.12 {
        high = high.max(0.45);
    }
    if (0.68..0.87).contains(&far) && (17.0 * round + 0.6 * (5.0 * round).sin()).sin() > 0.1 {
        high = high.max(0.30);
    }
    if far > 0.93 { 0.75 } else { high }
}

pub(super) fn coin_mesh() -> Mesh {
    const AROUND: u32 = 48;
    const RINGS: [f32; 15] = [
        0.0, 0.12, 0.24, 0.36, 0.48, 0.555, 0.60, 0.66, 0.72, 0.78, 0.84, 0.89, 0.93, 0.965, 1.0,
    ];
    /// How deep the stamp is, and how much the worn hollows of it have blackened.
    const DEEP_M: f32 = 0.0005;
    let radius = RADIUS_M as f32;
    let round = |step: u32| Vec2::from_angle(TAU * step as f32 / AROUND as f32);
    let high = |at: Vec2| (stamp(at) / 0.75 - 1.0) * DEEP_M;
    let mut corners = Vec::new();
    for far in RINGS {
        for step in 0..AROUND {
            let at = round(step) * far;
            const E: f32 = 0.03;
            let slope = |by: Vec2| (high(at + by * E) - high(at - by * E)) / (2.0 * E * radius);
            let out = vec3(-slope(Vec2::X), 1.0, -slope(Vec2::Y)).normalize();
            let dark = 0.58 + 0.56 * stamp(at);
            let place = vec3(at.x * radius, THICK_M + high(at), at.y * radius);
            corners.push((place, out, at * 0.5 + 0.5, [dark, dark, dark, 1.0]));
        }
    }
    let mut indices = Vec::new();
    let mut strip = |from: u32| {
        for step in 0..AROUND {
            let (a, b) = (from + step, from + (step + 1) % AROUND);
            let (c, d) = (a + AROUND, b + AROUND);
            indices.extend([a, b, d, a, d, c]);
        }
    };
    (0..RINGS.len() as u32 - 1).for_each(|ring| strip(ring * AROUND));
    strip(corners.len() as u32);
    for (up, dark) in [(THICK_M, 0.85), (0.0, 0.35)] {
        for step in 0..AROUND {
            let way = round(step);
            let place = (way * radius).extend(up).xzy();
            let out = vec3(way.x, 0.2, way.y).normalize();
            corners.push((place, out, way * 0.5 + 0.5, [dark, dark, dark, 1.0]));
        }
    }
    mesh(corners, indices)
}

/// A soft dark spot on the wood: where, how long and broad from its middle, how it is turned, and how dark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shade {
    pub at: Vec2,
    pub half: Vec2,
    pub turn: f32,
    pub dark: f32,
}

/// All shades on the board, for [`hands::blot_image`]. What would hang out over the edge is cut off there.
pub(super) fn shades_mesh(shades: &[Shade]) -> Mesh {
    /// Over the grain and under the coins.
    const OVER_M: f32 = 0.0017;
    const CORNERS: [Vec2; 4] = [
        Vec2::NEG_ONE,
        Vec2::new(1.0, -1.0),
        Vec2::ONE,
        Vec2::new(-1.0, 1.0),
    ];
    let edge = HALF_M as f32;
    let mut corners = Vec::new();
    for shade in shades {
        let way = Vec2::from_angle(shade.turn);
        let dark = shade.dark.clamp(0.0, 1.0);
        for corner in CORNERS {
            let at = shade.at + way.rotate(corner * shade.half);
            // Where the edge cuts it, it is as dark as it would have been there.
            let cut = vec2(at.x, at.y.clamp(-edge, edge));
            let uv = Vec2::from_angle(-shade.turn).rotate(cut - shade.at) / shade.half * 0.5 + 0.5;
            corners.push((cut.extend(OVER_M).xzy(), Vec3::Y, uv, [1.0, 1.0, 1.0, dark]));
        }
    }
    if corners.is_empty() {
        // A mesh without a corner is none.
        corners = vec![(Vec3::ZERO, Vec3::Y, Vec2::ZERO, [1.0, 1.0, 1.0, 0.0]); 4];
    }
    let quads = 0..corners.len() as u32 / 4;
    let indices = quads.flat_map(|quad| [0, 2, 1, 0, 3, 2].map(|k| quad * 4 + k));
    mesh(corners, indices.collect())
}

/// The points of both as strokes of chalk on the rails, every fifth across the four before it: the player's on
/// the left one. They begin at the head of the board and go on towards the beds.
pub(super) fn chalk_mesh(points: [u8; 2]) -> Mesh {
    /// On the top of a rail, in the middle of it, and where the first one is.
    const OVER_M: f32 = 0.0130;
    const RAIL_Z: f32 = 0.327;
    const FIRST_X: f32 = 1.88;
    const WIDE_M: f32 = 0.0026;
    let mut corners = Vec::new();
    let mut stroke = |from: Vec2, to: Vec2| {
        let aside = (to - from).perp().normalize() * WIDE_M * 0.5;
        // Chalk runs out a little at the end of a stroke.
        for (at, white) in [
            (from - aside, 1.0),
            (to - aside * 0.7, 0.8),
            (to + aside * 0.7, 0.8),
            (from + aside, 1.0),
        ] {
            corners.push((
                at.extend(OVER_M).xzy(),
                Vec3::Y,
                at * 8.0,
                [white, white, white, 1.0],
            ));
        }
    };
    for (side, points) in [1.0, -1.0].into_iter().zip(points) {
        for k in 0..points {
            let (five, one) = (f32::from(k / 5), f32::from(k % 5));
            // No two strokes of a hand are the same.
            let shakes = |n: f32| 0.0011 * (f32::from(k) * 12.9 + n * 4.1 + side * 7.7).sin();
            let x = FIRST_X - 0.060 * five;
            let on =
                |x: f32, z: f32, n: f32| vec2(x + shakes(n), side * RAIL_Z + z + shakes(n + 1.0));
            if one < 4.0 {
                let x = x - 0.0105 * one;
                stroke(on(x, -0.0105, 0.0), on(x - 0.001, 0.0105, 2.0));
            } else {
                stroke(on(x + 0.008, 0.007, 0.0), on(x - 0.040, -0.006, 2.0));
            }
        }
    }
    if corners.is_empty() {
        corners = vec![(Vec3::ZERO, Vec3::Y, Vec2::ZERO, [1.0; 4]); 4];
    }
    let quads = 0..corners.len() as u32 / 4;
    let indices = quads.flat_map(|quad| [0, 2, 1, 0, 3, 2].map(|k| quad * 4 + k));
    mesh(corners, indices.collect())
}
