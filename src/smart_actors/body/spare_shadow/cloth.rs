//! Shared meshes for the child, the priest's stole and the
//! carrying pose. No inventory props, extra lights or per-family materials.
use super::*;

type Dye = [u8; 3];
// Washed as often as what is carried: the light of the game draws colours out.
const FLAX: Dye = [168, 155, 129];

fn painted(pieces: impl IntoIterator<Item = (Dye, Mesh)>) -> Mesh {
    let mut colours = Vec::new();
    let mesh = merge_meshes(pieces.into_iter().map(|([r, g, b], piece)| {
        let shade = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
        colours.resize(colours.len() + piece.count_vertices(), shade);
        piece
    }));
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

fn oval(at: Vec3, radii: Vec3) -> Mesh {
    Sphere::new(1.0)
        .mesh()
        .uv(16, 10)
        .scaled_by(radii)
        .translated_by(at)
}

/// A hand that lies flat along the cloth.
pub(super) fn palm(side: f32) -> Mesh {
    let side = if side < 0.0 {
        BodySide::Left
    } else {
        BodySide::Right
    };
    figures::busy_hand(figures::Doing::Holding, side)
}

/// The child, wound in linen and asleep. `scripts/animals/child.py` makes it.
pub(super) fn swaddle() -> Mesh {
    static PACK: &[u8] = include_bytes!("../../../../assets/figures/child.bin");
    forms::Form::of(PACK, b"CHILD001", 0).mesh()
}

/// Two long ochre-edged panels over Renna's mantle. A small pale wick
/// is worked into each end. The matching back makes her office legible
/// from behind the group as well as from the west doors.
pub(super) fn stole() -> Mesh {
    // Height over the waist, then how far out her cape stands before and behind, by the inner edge
    // of a panel and by the outer. The panels hang straight where it ends.
    const DRAPE: [(f32, [f32; 2], [f32; 2]); 10] = [
        (0.020, [0.120, 0.104], [0.116, 0.096]),
        (0.125, [0.127, 0.115], [0.126, 0.099]),
        (0.195, [0.132, 0.121], [0.132, 0.104]),
        (0.248, [0.134, 0.123], [0.135, 0.115]),
        (0.300, [0.115, 0.103], [0.127, 0.116]),
        (0.345, [0.084, 0.075], [0.115, 0.107]),
        (0.385, [0.064, 0.058], [0.096, 0.089]),
        (0.404, [0.044, 0.046], [0.082, 0.072]),
        (0.414, [0.022, 0.026], [0.058, 0.050]),
        (0.421, [-0.024, -0.024], [0.018, 0.018]),
    ];
    let mut pieces = vec![];
    for side in [-1.0, 1.0] {
        for face in [-1.0, 1.0] {
            let strip = |width: f32, offset: f32| {
                let hang = DRAPE.map(|(y, front, back)| (y, if face < 0.0 { front } else { back }));
                let rings = hang.map(|(y, [inner, outer])| {
                    Ring::new(y, width, 0.005)
                        .boxy(5.0)
                        .at(side * 0.087, face * ((inner + outer) / 2.0 + offset))
                });
                let mut strip = loft(&rings, 12, Caps::BOTH, 0.2);
                let lean = |y: f32| {
                    let k = hang
                        .iter()
                        .rposition(|row| row.0 <= y)
                        .unwrap_or(0)
                        .min(hang.len() - 2);
                    let t = ((y - hang[k].0) / (hang[k + 1].0 - hang[k].0)).clamp(0.0, 1.0);
                    let [low, high] =
                        [hang[k].1, hang[k + 1].1].map(|[inner, outer]| outer - inner);
                    low + (high - low) * t
                };
                // It leans as the cape does, and slopes across the shoulder.
                let Some(VertexAttributeValues::Float32x3(points)) =
                    strip.attribute_mut(Mesh::ATTRIBUTE_POSITION)
                else {
                    unreachable!()
                };
                for [x, y, z] in points {
                    let across = x.abs() - 0.087;
                    *z += face * lean(*y) * across / 0.064;
                    *y -= 0.4 * across * smoothstep(0.25, 0.40, *y);
                }
                strip.with_computed_area_weighted_normals()
            };
            pieces.push(([148, 113, 62], strip(0.037, 0.0)));
            pieces.push(([47, 66, 68], strip(0.026, 0.003)));
            pieces.push((
                FLAX,
                oval(
                    Vec3::new(
                        side * 0.087,
                        0.063,
                        face * if face < 0.0 { 0.124 } else { 0.115 },
                    ),
                    Vec3::new(0.010, 0.025, 0.006),
                ),
            ));
        }
    }
    painted(pieces)
}
