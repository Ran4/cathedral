//! Shared meshes for the child, the veil, the priest's stole and the
//! carrying pose. No inventory props, extra lights or per-family materials.
use super::*;

type Dye = [u8; 3];
const MADDER: Dye = [178, 57, 40];
const HEM: Dye = [126, 40, 35];
const FLAX: Dye = [248, 219, 167];
const LINING: Dye = [224, 172, 110];
const SKIN: Dye = [230, 170, 127];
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

// The carrying pose exposes the outsides of both bent joints. Round
// the ends about the actual pivots and trace the lofts from low to high
// so back-face culling keeps the side closest to the viewer.
fn rounded_limb(rings: &[Ring]) -> Mesh {
    let mut mesh = loft(rings, LIMB_SECTORS, Caps::NONE, CLOTH_TILE_M);
    // At a closed end the ring has no tangent. The upper end already
    // gets loft's +Y fallback, the lower one must face down.
    if let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    {
        normals[..=LIMB_SECTORS].fill(Vec3::NEG_Y.to_array());
    }
    mesh
}

pub(super) fn sleeve() -> Mesh {
    rounded_limb(&[
        Ring::new(ELBOW_Y - 0.042, 0.0, 0.0),
        Ring::new(ELBOW_Y - 0.030, 0.030, 0.029),
        Ring::new(ELBOW_Y, 0.042, 0.041),
        Ring::new(-0.190, 0.047, 0.046),
        Ring::new(-0.080, 0.053, 0.052),
        Ring::new(-0.005, 0.055, 0.054),
        Ring::new(0.030, 0.036, 0.036),
        Ring::new(0.044, 0.0, 0.0),
    ])
}

pub(super) fn forearm() -> Mesh {
    rounded_limb(&[
        Ring::new(WRIST_Y - 0.027, 0.0, 0.0),
        Ring::new(WRIST_Y - 0.019, 0.021, 0.019),
        Ring::new(WRIST_Y, 0.029, 0.026),
        Ring::new(-0.150, 0.037, 0.036),
        Ring::new(-0.055, 0.047, 0.045),
        Ring::new(0.000, 0.043, 0.042),
        Ring::new(0.030, 0.030, 0.029),
        Ring::new(0.042, 0.0, 0.0),
    ])
}

pub(super) fn palm(side: f32) -> Mesh {
    // Local +Z is the back of the hand. Keep the curl shallow because
    // the lower hand runs lengthwise along the cloth half-way up.
    let hand = rounded_limb(&[
        Ring::new(-0.162, 0.0, 0.0).at(0.0, -0.012),
        Ring::new(-0.151, 0.025, 0.013).at(0.0, -0.008),
        Ring::new(-0.120, 0.037, 0.020).boxy(3.0).at(0.0, -0.003),
        Ring::new(-0.075, 0.040, 0.023).boxy(3.2),
        Ring::new(-0.030, 0.036, 0.025).boxy(3.0),
        Ring::new(0.000, 0.029, 0.025).boxy(2.6),
        Ring::new(0.018, 0.021, 0.018),
        Ring::new(0.026, 0.0, 0.0),
    ]);
    let thumb = oval(Vec3::ZERO, Vec3::new(0.015, 0.034, 0.014))
        .rotated_by(Quat::from_rotation_z(side * 0.62) * Quat::from_rotation_x(-0.30))
        .translated_by(Vec3::new(side * 0.042, -0.049, -0.005));
    merge_meshes([hand, thumb])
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
    let mut pieces = vec![];
    for side in [-1.0, 1.0] {
        for face in [-1.0, 1.0] {
            let strip = |width: f32, offset: f32| {
                let section = |y, x: f32, z: f32| {
                    Ring::new(y, width, 0.005)
                        .boxy(5.0)
                        .at(side * x, face * (z + offset))
                };
                loft(
                    &[
                        section(0.020, 0.085, 0.178),
                        section(0.125, 0.092, 0.154),
                        section(0.248, 0.094, 0.151),
                        section(0.345, 0.090, 0.124),
                        section(0.395, 0.085, 0.073),
                        section(0.404, 0.085, 0.000),
                    ],
                    12,
                    Caps::BOTH,
                    0.2,
                )
            };
            pieces.push(([220, 158, 66], strip(0.037, 0.0)));
            pieces.push(([44, 77, 82], strip(0.026, 0.003)));
            pieces.push((
                FLAX,
                oval(
                    Vec3::new(side * 0.087, 0.063, face * 0.177),
                    Vec3::new(0.010, 0.025, 0.006),
                ),
            ));
        }
    }
    painted(pieces)
}
