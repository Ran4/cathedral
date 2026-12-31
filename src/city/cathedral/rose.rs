//! The wheel of the Great Rose. Its stone is cut along the broad dark bands of its own glass
//! by `scripts/trace_rose_tracery.py`, a little narrower, so that every light keeps a dark
//! edge of lead.

use super::{
    carve::*,
    crossing::{arm_roses, drum_eyes},
};
use bevy::{math::vec2, prelude::*};
use serde::Deserialize;
use std::sync::LazyLock;

/// Where the wheel of the front stands: middle, radius of the glass, depth of the glass.
pub(super) const GREAT_ROSE: (Vec2, f32, f32) = (vec2(0., 32.5), 6.97, 77.98);
/// The small one in the gable is the same drawing.
pub(super) const GABLE_ROSE: (Vec2, f32, f32) = (vec2(0., 48.2), 2.5, 79.63);

/// The drawing, in units of the radius of the glass.
#[derive(Deserialize)]
struct Drawing {
    /// Half the width of the picture, and where its middle lies.
    picture_radius: f32,
    picture_centre: [f32; 2],
    points: Vec<[f32; 2]>,
    /// Where each outline ends among the points. The stone lies to the left of them all.
    outlines: Vec<usize>,
    faces: Vec<usize>,
    far: Face,
}

/// Its flat face in fewer corners, for far away. The largest is drawn within 6 cm.
#[derive(Deserialize)]
struct Face {
    points: Vec<[f32; 2]>,
    faces: Vec<usize>,
}

fn drawing() -> &'static Drawing {
    static DRAWING: LazyLock<Drawing> = LazyLock::new(|| {
        serde_json::from_str(include_str!("rose_tracery.json")).expect("the drawing of the rose")
    });
    &DRAWING
}

/// How the unit disc with the picture of the glass has to lie behind the stone, once for
/// each round window.
pub(super) fn panes() -> Vec<Transform> {
    let front = Wall::new(Vec3::ZERO, Vec3::Z);
    let west = [GREAT_ROSE, GABLE_ROSE].map(|(at, radius, d)| (front, at, radius, d));
    west.into_iter()
        .chain(arm_roses())
        .chain(drum_eyes())
        .map(|(wall, at, radius, d)| pane(&wall, at, radius, d))
        .collect()
}

/// The disc behind a wheel of this radius at `at` on a wall.
pub(super) fn pane(w: &Wall, at: Vec2, radius: f32, d: f32) -> Transform {
    let drawing = drawing();
    let middle = at + Vec2::from_array(drawing.picture_centre) * radius;
    // Upright, whichever way the wall faces.
    let turned = Mat3::from_cols(w.along, Vec3::Y, w.out);
    Transform {
        translation: w.at(middle.x, middle.y, d),
        rotation: Quat::from_mat3(&turned),
        scale: Vec3::splat(drawing.picture_radius * radius),
    }
}

/// The stone, from `d[0]` at the glass to its flat face at `d[1]`. If they are the same it is
/// the face alone, and so it is from far away.
pub(super) fn wheel(m: &mut Carving, w: &Wall, at: Vec2, radius: f32, d: Span) {
    let drawing = drawing();
    let (points, faces) = if m.is_coarse() {
        (&drawing.far.points, &drawing.far.faces)
    } else {
        (&drawing.points, &drawing.faces)
    };
    let points: Vec<Vec2> = points
        .iter()
        .map(|p| at + Vec2::from_array(*p) * radius)
        .collect();
    for face in faces.chunks_exact(3) {
        m.flat(w, [points[face[0]], points[face[1]], points[face[2]]], d[1]);
    }
    if d[0] == d[1] || m.is_coarse() {
        return;
    }
    let mut start = 0;
    for &end in &drawing.outlines {
        let outline = &points[start..end];
        for (i, &a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            let out = -(b - a).perp();
            m.face(
                [
                    w.at(a.x, a.y, d[0]),
                    w.at(b.x, b.y, d[0]),
                    w.at(b.x, b.y, d[1]),
                    w.at(a.x, a.y, d[1]),
                ],
                w.along * out.x + Vec3::Y * out.y,
                [
                    vec2(a.x, 0.),
                    vec2(b.x, 0.),
                    vec2(b.x, d[0] - d[1]),
                    vec2(a.x, d[0] - d[1]),
                ],
            );
        }
        start = end;
    }
}
