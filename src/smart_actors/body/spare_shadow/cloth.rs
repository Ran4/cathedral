//! Shared meshes for the child, the veil, the priest's stole and the
//! carrying pose. No inventory props, extra lights or per-family materials.
use super::*;

type Dye = [u8; 3];
// Washed as often as what is carried (`worn` in hands.rs): the light of the game draws colours out.
const MADDER: Dye = [122, 60, 48];
const HEM: Dye = [84, 44, 38];
const FLAX: Dye = [168, 155, 129];
const LINING: Dye = [138, 114, 84];
const SKIN: Dye = [205, 154, 118];
const LID: Dye = [83, 45, 37];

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

pub(super) fn wimple() -> Mesh {
    // Fit the crown over the head and its knot of hair before the cloth
    // falls to the shoulder blades. Shearing from the very top exposes the
    // nape. Each ring gives radius, height over the brow and drop at the back.
    const SECTORS: usize = 32;
    const KNOT: f32 = 1.12;
    let profile = [
        (0.145, 0.048, 0.280),
        (0.138, 0.056, 0.220),
        (0.133, 0.060, 0.120),
        (0.129, 0.064, 0.060),
        (0.125, 0.072, 0.029),
        (0.115, 0.090, 0.012),
        (0.093, 0.117, 0.003),
        (0.054, 0.139, 0.000),
        (0.000, 0.146, 0.000),
    ];
    let mut veil = loft(
        &profile.map(|(r, y, _)| Ring::new(y, r, r)),
        SECTORS,
        Caps::NONE,
        CLOTH_TILE_M,
    );
    let Some(VertexAttributeValues::Float32x3(points)) =
        veil.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!()
    };
    for (ring, (radius, _, drop)) in points.chunks_exact_mut(SECTORS + 1).zip(profile) {
        for [_, y, z] in ring {
            if radius > 0.0 {
                *y -= drop * 0.5 * (1.0 + *z / radius);
            }
            if *z > 0.0 {
                *z *= KNOT;
            }
        }
    }
    veil.with_computed_area_weighted_normals()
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

const WRAP: [Ring; 9] = [
    Ring::new(-0.261, 0.004, 0.004),
    Ring::new(-0.249, 0.048, 0.042),
    Ring::new(-0.215, 0.073, 0.064),
    Ring::new(-0.138, 0.089, 0.079),
    Ring::new(-0.045, 0.101, 0.088),
    Ring::new(0.045, 0.104, 0.091),
    Ring::new(0.100, 0.098, 0.087),
    Ring::new(0.127, 0.081, 0.075),
    Ring::new(0.138, 0.056, 0.052),
];

/// Trace a bias-cut band around the actual changing section of the
/// swaddle. Each edge has a turned hem and each crossing its own depth.
fn band(y: f32, slope: f32, half_width: f32, offset: f32) -> Mesh {
    let (mut positions, mut normals, mut uvs, mut indices) = (vec![], vec![], vec![], vec![]);
    let edges = [(-1.0, 0.0), (-0.84, 0.002), (0.84, 0.002), (1.0, 0.0)];
    for j in 0..=32u32 {
        let angle = std::f32::consts::TAU * j as f32 / 32.0;
        let (sin, cos) = angle.sin_cos();
        let normal = Vec3::new(cos, 0.0, sin);
        for (i, (edge, turn)) in edges.into_iter().enumerate() {
            let at = y + slope * cos + edge * half_width;
            let [a, b] = WRAP
                .windows(2)
                .find(|pair| (pair[0].y..=pair[1].y).contains(&at))
                .unwrap()
            else {
                unreachable!()
            };
            let t = (at - a.y) / (b.y - a.y);
            let p = a.point(angle).lerp(b.point(angle), t) + normal * (offset + turn);
            positions.push(p.to_array());
            normals.push(normal.to_array());
            uvs.push([j as f32 / 32.0, edge]);
            if i < 3 && j < 32 {
                let v = 4 * j + i as u32;
                indices.extend([v, v + 1, v + 4, v + 4, v + 1, v + 5]);
            }
        }
    }
    mesh_from_parts(positions, normals, uvs, indices)
}

pub(super) fn swaddle() -> Mesh {
    let mut pieces = vec![
        (MADDER, loft(&WRAP, 32, Caps::BOTH, 0.3)),
        (HEM, band(-0.209, 0.005, 0.012, 0.001)),
        (LINING, band(-0.151, 0.037, 0.014, 0.002)),
        (FLAX, band(-0.083, -0.068, 0.017, 0.005)),
        (FLAX, band(0.003, 0.067, 0.017, 0.009)),
        (LINING, band(0.078, -0.031, 0.014, 0.013)),
        // Hood, folded rim, face, nose and a sleeping mouth.
        (
            HEM,
            oval(Vec3::new(0.0, 0.171, 0.014), Vec3::new(0.097, 0.102, 0.081)),
        ),
        (
            FLAX,
            oval(
                Vec3::new(0.0, 0.177, -0.015),
                Vec3::new(0.081, 0.091, 0.076),
            ),
        ),
        (
            SKIN,
            oval(
                Vec3::new(0.0, 0.169, -0.047),
                Vec3::new(0.065, 0.067, 0.060),
            ),
        ),
        (
            SKIN,
            oval(
                Vec3::new(0.0, 0.163, -0.105),
                Vec3::new(0.010, 0.008, 0.008),
            ),
        ),
        (
            HEM,
            oval(
                Vec3::new(0.0, 0.144, -0.103),
                Vec3::new(0.012, 0.003, 0.002),
            ),
        ),
    ];
    for side in [-1.0, 1.0] {
        pieces.push((
            LID,
            oval(Vec3::ZERO, Vec3::new(0.011, 0.002, 0.0025))
                .rotated_by(Quat::from_rotation_y(-side * 0.31))
                .translated_by(Vec3::new(0.022 * side, 0.176, -0.103)),
        ));
    }
    painted(pieces)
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
                    let k = hang.iter().rposition(|row| row.0 <= y).unwrap_or(0).min(hang.len() - 2);
                    let t = ((y - hang[k].0) / (hang[k + 1].0 - hang[k].0)).clamp(0.0, 1.0);
                    let [low, high] = [hang[k].1, hang[k + 1].1].map(|[inner, outer]| outer - inner);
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
                    Vec3::new(side * 0.087, 0.063, face * if face < 0.0 { 0.124 } else { 0.115 }),
                    Vec3::new(0.010, 0.025, 0.006),
                ),
            ));
        }
    }
    painted(pieces)
}
