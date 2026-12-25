//! The lantern of the streets, as the lamps of the squares and the posts of the great stairs
//! have it: four panes of horn, wider at the top, in an iron frame under a hood with a knob.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{
    asset::RenderAssetUsages,
    math::{vec2, vec3},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::MeshData;
use crate::materials::with_smaller_copies;

/// Half the width of the glass at its foot and at its top, and how high it is.
const FOOT_M: f32 = 0.105;
const TOP_M: f32 = 0.165;
const HIGH_M: f32 = 0.36;

/// What the panes shine with beside the flame. [`flame`] says how much less elsewhere.
pub(crate) const GLOW: LinearRgba = LinearRgba::rgb(11.0, 5.6, 1.9);

/// Half the width of a piece of the ironwork, measured across its flats, and its height.
pub(crate) type Ring = [f32; 2];

/// The four panes, round the middle of the glass.
pub(crate) fn panes() -> Mesh {
    // A picture on a pane that is wider at the top bends where its two triangles meet. In
    // rows as low as these nobody sees it.
    const ROWS: usize = 6;
    let mut mesh = MeshData::default();
    for side in 0..4 {
        let turn = Quat::from_rotation_y(FRAC_PI_2 * side as f32);
        let corner = |across: f32, up: f32| {
            let half = FOOT_M + (TOP_M - FOOT_M) * up;
            turn * vec3(across * half, (up - 0.5) * HIGH_M, half)
        };
        let normal = turn * vec3(0.0, FOOT_M - TOP_M, HIGH_M);
        for row in 0..ROWS {
            let [low, high] = [row, row + 1].map(|k| k as f32 / ROWS as f32);
            mesh.quad(
                [
                    corner(-1.0, low),
                    corner(1.0, low),
                    corner(1.0, high),
                    corner(-1.0, high),
                ],
                normal,
                [
                    vec2(0.0, 1.0 - low),
                    vec2(1.0, 1.0 - low),
                    vec2(1.0, 1.0 - high),
                    vec2(0.0, 1.0 - high),
                ],
            );
        }
    }
    mesh.into_mesh()
}

/// A post with eight sides, from its foot up, and the frame of the lantern on it. The middle
/// of the glass is at `middle`.
pub(crate) fn iron(post: &[Ring], middle: f32) -> Mesh {
    let foot = middle - 0.5 * HIGH_M;
    let mut mesh = MeshData::default();
    turned(&mut mesh, 8, 0.0, post);
    // The plate that the glass stands on. It goes in over the top of the post, or one sees into
    // the lantern past its corners.
    let plate = [
        [0.03, -0.055],
        [0.045, -0.055],
        [0.125, -0.02],
        [0.125, 0.0],
        [0.09, 0.0],
    ];
    turned(&mut mesh, 4, foot, &plate);
    for side in 0..4 {
        bar(&mut mesh, FRAC_PI_2 * side as f32, foot);
    }
    // The hood stands out over the glass and has a chimney for the smoke.
    let hood = [
        [0.145, 0.0],
        [0.21, 0.0],
        [0.21, 0.02],
        [0.085, 0.115],
        [0.085, 0.15],
        [0.11, 0.15],
        [0.11, 0.17],
        [0.022, 0.215],
    ];
    turned(&mut mesh, 4, foot + HIGH_M, &hood);
    let knob = [[0.02, 0.2], [0.034, 0.235], [0.034, 0.255], [0.0, 0.29]];
    turned(&mut mesh, 8, foot + HIGH_M, &knob);
    mesh.into_mesh()
}

/// A piece that goes up from ring to ring round the axis of the lantern.
fn turned(mesh: &mut MeshData, sides: usize, lift: f32, rings: &[Ring]) {
    let flat = PI / sides as f32;
    let corner = |k: usize, [half, y]: Ring| {
        let turn = flat * (2 * k + 1) as f32;
        let away = half / flat.cos();
        vec3(away * turn.cos(), lift + y, away * turn.sin())
    };
    for pair in rings.windows(2) {
        let [low, high] = [pair[0], pair[1]];
        for k in 0..sides {
            let turn = flat * (2 * k + 2) as f32;
            let out = vec3(turn.cos(), 0.0, turn.sin());
            let normal = out * (high[1] - low[1]) - Vec3::Y * (high[0] - low[0]);
            let corners = [
                corner(k, low),
                corner(k + 1, low),
                corner(k + 1, high),
                corner(k, high),
            ];
            mesh.facing_quad(corners, normal, [Vec2::ZERO; 4]);
        }
    }
}

/// The bar where two panes meet.
fn bar(mesh: &mut MeshData, turn: f32, foot: f32) {
    const IN_M: f32 = 0.016;
    const OUT_M: f32 = 0.007;
    let section = [
        vec2(-IN_M, OUT_M),
        vec2(OUT_M, OUT_M),
        vec2(OUT_M, -IN_M),
        vec2(-IN_M, -IN_M),
    ];
    let middle = Vec2::splat(0.5 * (OUT_M - IN_M));
    let turn = Quat::from_rotation_y(turn);
    let place = |at: Vec2, half: f32, y: f32| turn * vec3(half + at.x, y, half + at.y);
    for k in 0..4 {
        let [a, b] = [section[k], section[(k + 1) % 4]];
        let out = 0.5 * (a + b) - middle;
        // The panes lean out, and the bars with them.
        let lean = (out.x + out.y) * (FOOT_M - TOP_M) / HIGH_M;
        let corners = [
            place(a, FOOT_M, foot),
            place(b, FOOT_M, foot),
            place(b, TOP_M, foot + HIGH_M),
            place(a, TOP_M, foot + HIGH_M),
        ];
        mesh.facing_quad(corners, turn * vec3(out.x, lean, out.y), [Vec2::ZERO; 4]);
    }
}

/// Old horn, with the soot of the wick at its top and in its corners.
pub(crate) fn horn() -> Image {
    pane(old_horn)
}

/// The same with a closed eye on it in grey wax. The Custody of the Eye has it on its seals,
/// and it is on the lamp that is left dark for Saint Belwyn.
pub(crate) fn horn_with_an_eye() -> Image {
    // In metres, from the middle of the foot of the pane.
    const HALF_STROKE_M: f32 = 0.0095;
    const SOFT_M: f32 = 0.004;
    let lid = |k: f32| vec2(0.088 * k, 0.155 + 0.05 * k * k);
    let mut strokes: Vec<[Vec2; 2]> = (-6..6)
        .map(|k| [k, k + 1].map(|k| lid(k as f32 / 6.0)))
        .collect();
    for k in [-0.8, -0.4, 0.0, 0.4, 0.8] {
        let lash = vec2(0.7 * k, -1.0).normalize() * 0.036;
        strokes.push([lid(k), lid(k) + lash]);
    }
    pane(|across, up| {
        let at = vec2(across * 0.5 * (FOOT_M + TOP_M), up * HIGH_M);
        let away = |&[a, b]: &[Vec2; 2]| {
            let along = (at - a).dot(b - a) / (b - a).length_squared();
            at.distance(a + (b - a) * along.clamp(0.0, 1.0))
        };
        let nearest = strokes.iter().map(away).fold(f32::INFINITY, f32::min);
        let wax = ((HALF_STROKE_M - nearest) / SOFT_M).clamp(0.0, 1.0);
        old_horn(across, up).mix(&LinearRgba::rgb(0.40, 0.39, 0.36), wax)
    })
}

/// The light of the wick on the horn, for the emissive picture beside [`GLOW`].
pub(crate) fn flame() -> Image {
    pane(|across, up| {
        let over = up - 0.36;
        let reach = if over > 0.0 { 0.09 } else { 0.05 };
        let light = 0.2 + 0.8 * (-across * across / 0.16 - over * over / reach).exp();
        // It is yellow at the wick and brown at the rim.
        LinearRgba::rgb(
            light,
            light * (0.7 + 0.3 * light),
            light * (0.4 + 0.6 * light),
        )
    })
}

fn old_horn(across: f32, up: f32) -> LinearRgba {
    let clean = (1.0 - 0.45 * up * up) * (1.0 - 0.4 * across.powi(4));
    LinearRgba::rgb(0.135, 0.11, 0.072) * clean
}

/// A picture of a pane. It asks for the colour at a place from -1 to 1 across it, and from
/// 0 to 1 up it.
fn pane(colour: impl Fn(f32, f32) -> LinearRgba) -> Image {
    const PIXELS: usize = 64;
    let middle = |k: usize| (k as f32 + 0.5) / PIXELS as f32;
    let mut pixels = Vec::with_capacity(4 * PIXELS * PIXELS);
    for y in 0..PIXELS {
        for x in 0..PIXELS {
            let colour = colour(2.0 * middle(x) - 1.0, 1.0 - middle(y));
            pixels.extend(Srgba::from(colour.with_alpha(1.0)).to_u8_array());
        }
    }
    with_smaller_copies(Image::new(
        Extent3d {
            width: PIXELS as u32,
            height: PIXELS as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::{Indices, VertexAttributeValues};

    const POST: [Ring; 3] = [[0.10, -0.3], [0.05, 0.4], [0.045, 3.045]];

    fn corners(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        at.iter().copied().map(Vec3::from).collect()
    }

    /// The game leaves out what is seen from behind, and lights a face by its normal.
    #[test]
    fn every_face_is_wound_to_its_normal() {
        for mesh in [panes(), iron(&POST, 3.28)] {
            let at = corners(&mesh);
            let Some(VertexAttributeValues::Float32x3(normals)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("normals");
            };
            let Some(Indices::U32(indices)) = mesh.indices() else {
                panic!("indices");
            };
            let mut seen = 0;
            for face in indices.chunks_exact(3) {
                let [a, b, c] = [face[0], face[1], face[2]].map(|i| at[i as usize]);
                let wound = (b - a).cross(c - a);
                // Two corners of a quad are one where a piece ends in a point.
                if wound.length() > 1e-9 {
                    let normal = Vec3::from(normals[face[0] as usize]);
                    assert!(wound.normalize().dot(normal) > 0.99, "{a} {b} {c}");
                    seen += 1;
                }
            }
            assert!((48..=500).contains(&seen), "{seen}");
        }
    }

    #[test]
    fn the_glass_stands_in_its_frame() {
        let (glass, iron) = (corners(&panes()), corners(&iron(&POST, 0.0)));
        let widest = |at: &[Vec3], y: std::ops::Range<f32>| {
            let there = at.iter().filter(|at| y.contains(&at.y));
            there
                .map(|at| at.x.abs().max(at.z.abs()))
                .fold(0.0, f32::max)
        };
        let half = 0.5 * HIGH_M;
        assert!(glass.iter().all(|at| at.y.abs() < half + 1e-5));
        assert!(widest(&glass, -1.0..1.0) < widest(&iron, half - 0.001..half + 0.05));
        assert!(FOOT_M < widest(&iron, -half - 0.03..-half + 0.001));
    }

    #[test]
    fn the_eye_is_shut_and_on_the_middle_of_the_pane() {
        let (plain, sealed) = (horn(), horn_with_an_eye());
        let wax = |x: usize, y: usize| {
            let [there, bare] = [&sealed, &plain].map(|image| {
                let at = 4 * (64 * y + x);
                image.data.as_ref().unwrap()[at]
            });
            there > bare + 40
        };
        let rows = |x: usize| (0..64).filter(|&y| wax(x, y)).count();
        // The lid hangs, and a lash goes down from its middle. Over it there is nothing.
        assert!((5..16).contains(&rows(32)), "{}", rows(32));
        assert!(wax(32, 36) && !wax(32, 28) && !wax(32, 50));
        assert!(rows(2) == 0 && rows(61) == 0);
        let all: usize = (0..64).map(rows).sum();
        assert!((200..700).contains(&all), "{all}");
    }

    #[test]
    fn the_flame_is_brightest_at_its_wick() {
        let flame = flame();
        let red = |x: usize, y: usize| flame.data.as_ref().unwrap()[4 * (64 * y + x)];
        let wick = red(32, 40);
        assert!(wick > 250, "{wick}");
        for (x, y) in [(1, 1), (62, 1), (1, 62), (32, 1)] {
            assert!((80..190).contains(&red(x, y)), "{x} {y}: {}", red(x, y));
        }
        assert_eq!(flame.texture_descriptor.mip_level_count, 7);
    }
}
