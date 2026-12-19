//! All lengths are relative to the fingers at the crown of the bow.
use super::*;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};

const WILLOW: Dye = [226, 172, 91];
const RIM: f32 = -0.205;
const BASE: f32 = -0.385;

pub(super) fn basket() -> Mesh {
    let mut parts = vec![(
        [154, 91, 40],
        solid(&[
            Ring::new(BASE, 0.212, 0.127),
            Ring::new(BASE + 0.02, 0.231, 0.138),
            Ring::new(RIM, 0.274, 0.17),
            Ring::new(RIM, 0.258, 0.154),
            Ring::new(RIM - 0.06, 0.232, 0.135),
        ]),
    )];
    // Tapered stakes, lighter withies, and the bound upper and lower edges.
    for i in 0..24 {
        let (s, c) = (i as f32 * PI / 12.).sin_cos();
        parts.push((
            WILLOW,
            rod(
                vec3(c * 0.228, BASE + 0.014, s * 0.137),
                vec3(c * 0.275, RIM, s * 0.172),
                0.006,
            ),
        ));
    }
    for i in 0..=9 {
        let t = i as f32 / 9.;
        let r = 0.233 + 0.043 * t;
        let edge = i == 0 || i == 9;
        let band = hoop(r, if edge { 0.012 } else { 0.006 })
            .scaled_by(vec3(1., 1., 0.62))
            .translated_by(Vec3::Y * (BASE + 0.015 + 0.165 * t));
        parts.push((if edge { WILLOW } else { HEMP }, band));
    }
    let bow = |i: usize| {
        let (s, c) = (i as f32 * PI / 20.).sin_cos();
        vec3(c * 0.267, RIM * (1. - s), 0.)
    };
    for i in 0..20 {
        let bound = !(2..18).contains(&i);
        parts.push((
            if bound { BARK } else { WILLOW },
            rod(bow(i), bow(i + 1), if bound { 0.019 } else { 0.014 }),
        ));
    }
    painted(parts)
}

pub(super) fn pies() -> Mesh {
    let mut parts = Vec::new();
    for i in 0..6 {
        let at = vec3(
            (i % 3) as f32 * 0.134 - 0.134,
            RIM,
            if i < 3 { -0.066 } else { 0.066 },
        );
        let crust = [[248, 168, 52], [239, 144, 39], [255, 190, 75]][(i * 5 + i / 3) % 3];
        let pie = solid(&[
            Ring::new(-0.063, 0.045, 0.045),
            Ring::new(0.026, 0.064, 0.064),
            Ring::new(0.045, 0.061, 0.061),
            Ring::new(0.063, 0.045, 0.045),
            Ring::new(0.071, 0.021, 0.021),
        ]);
        parts.push((crust, pie.translated_by(at)));
        parts.push((
            [184, 82, 23],
            hoop(0.061, 0.005).translated_by(at + Vec3::Y * 0.032),
        ));
        // Three scored vents across each domed lid.
        for j in -1..=1 {
            let x = j as f32 * 0.02;
            let vent = oval(vec3(0.0035, 0.003, 0.019), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_y(0.52))
                .translated_by(vec3(x, 0.071 - x.abs() * 0.16, 0.));
            parts.push(([111, 46, 19], vent.translated_by(at)));
        }
    }
    painted(parts)
}

// A short sequence of shared folds. Gather over the back rim, pull the
// edge under the handle, then let the striped hem fall down the front.
// No new meshes or vertex uploads during an encounter.
pub(in crate::smart_actors::hands) fn linen(meshes: &mut Assets<Mesh>) -> Vec<Handle<Mesh>> {
    (0..=16)
        .map(|i| meshes.add(drape(i as f32 / 16.)))
        .collect()
}

fn drape(amount: f32) -> Mesh {
    const ACROSS: u32 = 25;
    let draw = (amount / 0.8).min(1.);
    let drop = ((amount - 0.8) * 5.).max(0.);
    let mut points = Vec::new();
    let mut colours = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    // The last six sections keep a waved selvedge and two hard colour
    // boundaries even where the cloth hangs over the ends of the rim.
    let hem = [0.30, 0.57, 0.60, 0.73, 0.76, 1.0];
    for row in 0..=16 {
        for col in 0..ACROSS {
            let u = col as f32 / (ACROSS - 1) as f32;
            let x = 2. * u - 1.;
            let wave = (u * 8. * PI).cos();
            let radius = 0.194 * (1. - 0.66 * x * x).sqrt();
            let roll = row.min(10) as f32 / 10.;
            let fall = if row <= 10 { 0. } else { hem[row - 11] };
            let across = 1. - (0.12 + 1.88 * draw) * roll;
            let z = across * radius - fall * (0.008 + drop * (0.020 + wave * 0.010));
            let y = if row == 0 {
                RIM - 0.023
            } else {
                -0.092 - 0.049 * across.powi(6) - 0.051 * x.powi(6)
                    + wave * 0.006
                    + (roll * 6. * PI).sin() * 0.011 * (1. - draw)
                    - fall * (0.014 + drop * (0.15 + 0.021 * wave))
            };
            let dye = match row {
                13 | 14 => [255, 222, 151],
                16 => [133, 31, 25],
                _ => [193, 46, 36],
            };
            let [r, g, b] = dye;
            colours.push(Color::srgb_u8(r, g, b).to_linear().to_f32_array());
            points.push([x * (0.266 + fall * 0.021), y, z]);
            uvs.push([u, row as f32 / 16.]);
            if col + 1 < ACROSS && row < 16 {
                let i = row as u32 * ACROSS + col;
                let n = i + ACROSS;
                indices.extend([i, i + 1, n, i + 1, n + 1, n]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
    .with_computed_area_weighted_normals()
}
