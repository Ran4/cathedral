//! What is borne to the works (`body/loads.rs`). A sack and a yoke are modelled as they are worn, and
//! count from the waist as the chest does. What has been put down stands on the ground at the origin.
use super::*;
use crate::smart_actors::body::loads::{NECK, ROPE, YOKE_LEAN_RAD};

/// Slaked lime, for the mortar.
const LIME: Dye = [212, 205, 190];
/// From the crown of the bail to the bottom of a pail.
const PAIL_M: f32 = 0.404;

/// A thing along a bent line, so wide and so deep at each corner of that. `side` is the way of its
/// breadth.
fn swept(line: &[(Vec3, f32, f32)], side: Vec3) -> Mesh {
    let last = line.len() - 1;
    let mut reach = vec![0.0_f32];
    for leg in line.windows(2) {
        reach.push(reach[reach.len() - 1] + leg[0].0.distance(leg[1].0));
    }
    let rings = line.iter().zip(&reach);
    let rings: Vec<Ring> = rings.map(|((_, wide, deep), y)| Ring::new(*y, *wide, *deep)).collect();
    let turns: Vec<Quat> = (0..=last)
        .map(|i| {
            let along = (line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0).normalize();
            let wide = side.reject_from_normalized(along).normalize();
            Quat::from_mat3(&Mat3::from_cols(wide, along, wide.cross(along)))
        })
        .collect();
    let mut mesh = solid(&rings);
    // It stands straight up, and every corner of it is on one of the rings.
    let ring = |[_, y, _]: &[f32; 3]| reach.partition_point(|at| *at < y - 1e-4).min(last);
    let of: Vec<usize> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(places)) => places.iter().map(ring).collect(),
        _ => panic!("a sweep without points"),
    };
    for (attribute, is_place) in [(Mesh::ATTRIBUTE_POSITION, true), (Mesh::ATTRIBUTE_NORMAL, false)] {
        if let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute_mut(attribute) {
            for (value, &i) in values.iter_mut().zip(&of) {
                let [x, y, z] = *value;
                let turned = if is_place {
                    line[i].0 + turns[i] * vec3(x, 0.0, z)
                } else {
                    turns[i] * vec3(x, y, z)
                };
                *value = turned.to_array();
            }
        }
    }
    mesh
}

/// Two planks, sawn and not planed, one on the other. They lie along Z, and the middle of the lower
/// one is at the origin.
pub(super) fn planks() -> Mesh {
    let mut parts = Vec::new();
    for (dye, long, wide, thick, at, turn) in [
        (PINE, 1.16, 0.095, 0.0150, Vec3::ZERO, 0.0),
        (OAK, 1.02, 0.080, 0.0125, vec3(0.020, 0.0285, 0.05), 0.012),
    ] {
        let board = solid(&[
            Ring::new(-long, wide, thick).boxy(7.0),
            Ring::new(-0.4 * long, wide * 1.02, thick).at(0.004, 0.0015).boxy(7.0),
            Ring::new(0.4 * long, wide, thick).at(-0.003, 0.0010).boxy(7.0),
            Ring::new(long, wide * 0.98, thick).boxy(7.0),
        ]);
        let lie = |mesh: Mesh| {
            mesh.rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                .rotated_by(Quat::from_rotation_y(turn))
                .translated_by(at)
        };
        parts.push((dye, lie(board)));
        // The ends are fresh from the saw.
        for end in [-1.0, 1.0] {
            let cut = solid(&[
                Ring::new(end * long - 0.0015, wide * 0.95, thick * 0.90).boxy(7.0),
                Ring::new(end * long + 0.0015, wide * 0.95, thick * 0.90).boxy(7.0),
            ]);
            parts.push((HEARTWOOD, lie(cut)));
        }
    }
    painted(parts)
}

/// A sack on the back, with its neck over the left shoulder and into both hands.
pub(super) fn sack() -> Mesh {
    let [high, low] = NECK;
    let line = [
        (vec3(0.020, -0.125, 0.225), 0.085, 0.050),
        (vec3(0.020, -0.085, 0.250), 0.165, 0.105),
        (vec3(0.012, 0.040, 0.282), 0.205, 0.148),
        (vec3(0.000, 0.170, 0.284), 0.200, 0.148),
        (vec3(-0.020, 0.285, 0.250), 0.162, 0.122),
        (vec3(-0.055, 0.375, 0.185), 0.108, 0.084),
        (vec3(-0.090, 0.438, 0.105), 0.066, 0.055),
        (vec3(-0.115, 0.458, 0.022), 0.047, 0.041),
        (vec3(-0.126, 0.430, -0.062), 0.036, 0.032),
        // Squeezed in the hands, and not between them.
        (high, 0.015, 0.015),
        (high.lerp(low, 0.5), 0.021, 0.021),
        (low, 0.015, 0.015),
        (low + vec3(0.002, -0.045, -0.018), 0.030, 0.026),
        (low + vec3(0.004, -0.085, -0.028), 0.052, 0.038),
    ];
    let cord = hoop(0.036, 0.007)
        .rotated_by(Quat::from_rotation_arc(Vec3::Y, vec3(0.05, 0.31, 0.95).normalize()))
        .translated_by(vec3(-0.124, 0.440, -0.040));
    painted([(SACKING, swept(&line, Vec3::X)), (HEMP, cord)])
}

/// The same sack on the ground, sunk a little together.
pub(super) fn sack_down() -> Mesh {
    painted([
        (
            SACKING,
            solid(&[
                Ring::new(0.000, 0.150, 0.110).boxy(3.0),
                Ring::new(0.035, 0.196, 0.150).boxy(3.0),
                Ring::new(0.160, 0.207, 0.160),
                Ring::new(0.320, 0.184, 0.144),
                Ring::new(0.425, 0.115, 0.096).at(0.012, 0.0),
                Ring::new(0.470, 0.036, 0.034).at(0.022, 0.0),
                Ring::new(0.530, 0.060, 0.046).at(0.036, 0.004).boxy(3.0),
            ]),
        ),
        (HEMP, hoop(0.036, 0.007).translated_by(vec3(0.022, 0.470, 0.0))),
    ])
}

/// A beam cut to go round the neck, and a pail of lime on a rope from each end of it.
pub(super) fn yoke() -> Mesh {
    let half = [
        (vec3(0.625, 0.430, 0.045), 0.014, 0.014),
        (vec3(0.600, 0.432, 0.045), 0.021, 0.019),
        (vec3(0.555, 0.434, 0.045), 0.018, 0.017),
        (vec3(0.360, 0.440, 0.048), 0.023, 0.020),
        (vec3(0.170, 0.432, 0.066), 0.045, 0.023),
        (vec3(0.085, 0.426, 0.098), 0.040, 0.022),
    ];
    let mirrored = half.map(|(at, wide, deep)| (at * vec3(-1.0, 1.0, 1.0), wide, deep));
    let mut line = mirrored.to_vec();
    line.push((vec3(0.0, 0.422, 0.112), 0.036, 0.022));
    line.extend(half.iter().rev());
    let mut parts = vec![(PINE, swept(&line, Vec3::Z))];
    for side in [-1.0, 1.0] {
        let [top, crown] = ROPE.map(|at| at * vec3(side, 1.0, 1.0));
        parts.push((HEMP, rod(crown, top, 0.007)));
        let noose = hoop(0.026, 0.006).rotated_by(Quat::from_rotation_z(FRAC_PI_2));
        parts.push((HEMP, noose.translated_by(top)));
        // It hangs straight down from somebody who leans a little forwards.
        let hangs = Quat::from_rotation_x(YOKE_LEAN_RAD);
        let pail = pail_parts(Some(LIME), false).into_iter();
        parts.extend(pail.map(|(dye, part)| (dye, part.rotated_by(hangs).translated_by(crown))));
    }
    painted(parts)
}

/// The pails side by side on the ground, with the beam across them and the ropes loose.
pub(super) fn yoke_down() -> Mesh {
    const OUT_M: f32 = 0.30;
    const HIGH_M: f32 = 0.278;
    let beam: Vec<_> = [
        (0.625, 0.014),
        (0.555, 0.018),
        (0.360, 0.021),
        (0.170, 0.030),
        (0.0, 0.028),
    ]
    .map(|(out, thick)| (vec3(out, HIGH_M, 0.0), thick, 0.020))
    .to_vec();
    let mirrored = beam.iter().map(|&(at, wide, deep)| (at * vec3(-1.0, 1.0, 1.0), wide, deep));
    let mut line: Vec<_> = mirrored.collect();
    line.extend(beam.iter().rev().skip(1));
    let mut parts = vec![(PINE, swept(&line, Vec3::Z))];
    for side in [-1.0, 1.0] {
        let rope = [
            vec3(0.585, HIGH_M, 0.022),
            vec3(0.560, 0.050, 0.070),
            vec3(0.520, 0.007, 0.150),
            vec3(0.440, 0.060, 0.170),
            vec3(OUT_M + 0.010, PAIL_M, 0.012),
        ]
        .map(|at| at * vec3(side, 1.0, 1.0));
        parts.extend(rope.windows(2).map(|p| (HEMP, rod(p[0], p[1], 0.007))));
        // The bail stands over the beam.
        let across = Quat::from_rotation_y(FRAC_PI_2);
        let stands = vec3(side * OUT_M, PAIL_M, 0.0);
        let pail = pail_parts(Some(LIME), false).into_iter();
        parts.extend(pail.map(|(dye, part)| (dye, part.rotated_by(across).translated_by(stands))));
    }
    painted(parts)
}
