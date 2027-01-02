//! The forms of what is played with at the long board: the coins, the player's arm over it, the shade under all
//! of that, and the chalk on the rails. They count as the board does (`super`).

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use cathedral_sim::evening::shove::board::{
    BED_M, BEDS, FAR_LINE_X, HALF_M, LINE_X, RADIUS_M, middle_of,
};

use crate::map::rig as hands;

const HAND: &[u8] = include_bytes!("../../../assets/figures/shove_hand.bin");
/// Where the coin is under the two fingers, from the wrist.
const UNDER_THE_FINGERS: Vec3 = Vec3::new(0.0206, -0.1649, -0.0287);
/// The arm comes in over the rail from the right, low, so that the hand is behind the coin also as one sees it.
pub(super) const ARM_YAW: f32 = 0.454;
const ARM_TILT: f32 = 0.157;
const ARM_ROLL: f32 = -0.105;
const ELBOW: Vec3 = Vec3::new(2.0, 0.105, -0.42);
/// The sleeve goes on out of the picture, where an arm that is stretched out has its elbow.
pub(super) const LONG_SLEEVE: f32 = 1.6;

/// The player's coin is a worn groat, and the other one is of copper.
pub(super) const SILVER: Color = Color::srgb(0.66, 0.63, 0.57);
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
            let dark = if far > 0.98 {
                0.4
            } else {
                0.42 + 0.74 * stamp(at)
            };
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
    for (up, dark) in [(THICK_M, 0.5), (0.0, 0.2)] {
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

/// What is cut into the wood: the line that one shoves from, those of the beds, and what each bed is worth, in
/// Roman numbers to be read from the head of the board. From where, to where, and how wide.
fn cuts() -> Vec<(Vec2, Vec2, f32)> {
    /// How high the numbers are, how broad a V is, and how far apart the letters are. They stand on the left.
    const HIGH_M: f32 = 0.078;
    const V_M: f32 = 0.030;
    const APART_M: f32 = 0.013;
    const LEFT_M: f32 = 0.170;
    let edge = HALF_M as f32 - 0.012;
    let across = |x: f64, wide: f32| (vec2(x as f32, edge), vec2(x as f32, -edge), wide);
    let mut all = vec![across(LINE_X, 0.011)];
    all.extend((0..=BEDS).map(|n| across(FAR_LINE_X + BED_M * f64::from(n), 0.011)));
    for bed in 1..=BEDS {
        let number =
            ["I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX"][usize::from(bed) - 1];
        let broad = |letter| if letter == 'I' { 0.0 } else { V_M };
        let whole: f32 = number
            .chars()
            .map(|letter| broad(letter) + APART_M)
            .sum::<f32>()
            - APART_M;
        let (x, mut z) = (middle_of(bed) as f32, LEFT_M + 0.5 * whole);
        for letter in number.chars() {
            let [top, foot] = [x - 0.5 * HIGH_M, x + 0.5 * HIGH_M];
            let (left, right) = (z, z - broad(letter));
            let middle = 0.5 * (left + right);
            match letter {
                'V' => all.extend([
                    (vec2(top, left), vec2(foot, middle), 0.010),
                    (vec2(top, right), vec2(foot, middle), 0.008),
                ]),
                'X' => all.extend([
                    (vec2(top, left), vec2(foot, right), 0.010),
                    (vec2(top, right), vec2(foot, left), 0.008),
                ]),
                _ => all.push((vec2(top, z), vec2(foot, z), 0.009)),
            }
            z = right - APART_M;
        }
    }
    all
}

/// All shades on the board, and the cuts in it, for [`hands::blot_image`]. What would hang out over the edge is
/// cut off there.
pub(super) fn shades_mesh(shades: &[Shade]) -> Mesh {
    /// Over the grain and under the coins.
    const OVER_M: f32 = 0.0017;
    /// How much of the wood there still is in a cut.
    const CUT: f32 = 0.86;
    const CORNERS: [Vec2; 4] = [
        Vec2::NEG_ONE,
        Vec2::new(1.0, -1.0),
        Vec2::ONE,
        Vec2::new(-1.0, 1.0),
    ];
    let edge = HALF_M as f32;
    let mut corners = Vec::new();
    for (from, to, wide) in cuts() {
        let aside = (to - from).perp().normalize() * wide * 0.5;
        // Soft on both sides, and blunt at the ends.
        for (at, u) in [
            (from - aside, 0.0),
            (from + aside, 1.0),
            (to + aside, 1.0),
            (to - aside, 0.0),
        ] {
            corners.push((
                at.extend(OVER_M).xzy(),
                Vec3::Y,
                vec2(u, 0.5),
                [1.0, 1.0, 1.0, CUT],
            ));
        }
    }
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
    /// Beyond the hand, and on this side of what somebody else has written there.
    const FIRST_X: f32 = 1.62;
    const WIDE_M: f32 = 0.0036;
    let mut corners = Vec::new();
    let mut stroke = |from: Vec2, to: Vec2| {
        let aside = (to - from).perp().normalize() * WIDE_M * 0.5;
        // Chalk jumps over the grain: no stroke is as broad or as white all along.
        let lot = |n: f32| (from.x * 911.0 + n * 2.3).sin();
        let wide = |n: f32| aside * (0.85 + 0.4 * lot(n));
        for part in [0.0_f32, 1.0, 2.0] {
            let [a, b] = [part, part + 0.9 + 0.1 * lot(part + 5.0)].map(|t| from.lerp(to, t / 3.0));
            let white = 0.82 + 0.18 * lot(part + 9.0);
            for at in [
                a - wide(part),
                b - wide(part + 1.0),
                b + wide(part + 1.0),
                a + wide(part),
            ] {
                corners.push((
                    at.extend(OVER_M).xzy(),
                    Vec3::Y,
                    at * 8.0,
                    [white, white, white, 1.0],
                ));
            }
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
