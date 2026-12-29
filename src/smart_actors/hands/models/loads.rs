//! What is borne to the works (`body/loads.rs`). A sack and a yoke are modelled as they are worn, and
//! count from the waist as the chest does. What has been put down stands on the ground at the origin.
use super::*;
use crate::smart_actors::body::loads::{BEAM_DOWN_M, NECK, PAIL_M, ROPE, YOKE_LEAN_RAD};

/// Slaked lime, for the mortar.
const LIME: Dye = [212, 205, 190];

/// A thing along a bent line, so wide and so deep at each corner of that. `side` is the way of its
/// breadth.
pub(super) fn swept(line: &[(Vec3, f32, f32)], side: Vec3) -> Mesh {
    let last = line.len() - 1;
    let mut reach = vec![0.0_f32];
    for leg in line.windows(2) {
        reach.push(reach[reach.len() - 1] + leg[0].0.distance(leg[1].0));
    }
    let rings = line.iter().zip(&reach);
    let rings: Vec<Ring> = rings
        .map(|((_, wide, deep), y)| Ring::new(*y, *wide, *deep))
        .collect();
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
    for (attribute, is_place) in [
        (Mesh::ATTRIBUTE_POSITION, true),
        (Mesh::ATTRIBUTE_NORMAL, false),
    ] {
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

/// The same line with a corner between every two, on the curve through them.
pub(super) fn rounded(line: &[(Vec3, f32, f32)]) -> Vec<(Vec3, f32, f32)> {
    let last = line.len() - 1;
    let mut round = vec![line[0]];
    for i in 0..last {
        let near = [i.saturating_sub(1), i, i + 1, (i + 2).min(last)].map(|k| line[k]);
        let [before, a, b, after] = near;
        let mid = |of: [f32; 4]| (9.0 * (of[1] + of[2]) - of[0] - of[3]) / 16.0;
        round.push((
            ((a.0 + b.0) * 9.0 - before.0 - after.0) / 16.0,
            mid([before.1, a.1, b.1, after.1]),
            mid([before.2, a.2, b.2, after.2]),
        ));
        round.push(b);
    }
    round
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
            Ring::new(-0.4 * long, wide * 1.02, thick)
                .at(0.004, 0.0015)
                .boxy(7.0),
            Ring::new(0.4 * long, wide, thick)
                .at(-0.003, 0.0010)
                .boxy(7.0),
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
        (vec3(0.020, -0.125, 0.172), 0.085, 0.050),
        (vec3(0.020, -0.085, 0.204), 0.165, 0.105),
        (vec3(0.012, 0.040, 0.252), 0.205, 0.148),
        (vec3(0.000, 0.170, 0.266), 0.200, 0.148),
        (vec3(-0.020, 0.280, 0.234), 0.162, 0.122),
        (vec3(-0.055, 0.365, 0.172), 0.108, 0.084),
        (vec3(-0.090, 0.422, 0.095), 0.066, 0.055),
        (vec3(-0.115, 0.440, 0.015), 0.047, 0.041),
        (vec3(-0.126, 0.415, -0.066), 0.036, 0.032),
        // Squeezed in the hands, and not between them.
        (high, 0.015, 0.015),
        (high.lerp(low, 0.5), 0.021, 0.021),
        (low, 0.015, 0.015),
        (low + vec3(0.002, -0.045, -0.018), 0.026, 0.022),
        (low + vec3(0.004, -0.068, -0.024), 0.033, 0.024),
    ];
    let cord = hoop(0.036, 0.007)
        .rotated_by(Quat::from_rotation_arc(
            Vec3::Y,
            vec3(0.05, 0.31, 0.95).normalize(),
        ))
        .translated_by(vec3(-0.124, 0.424, -0.044));
    painted([(SACKING, swept(&rounded(&line), Vec3::X)), (HEMP, cord)])
}

/// The same sack on the ground, sunk a little together.
pub(super) fn sack_down() -> Mesh {
    painted([
        (
            SACKING,
            solid(&[
                Ring::new(0.000, 0.150, 0.110).boxy(3.0),
                Ring::new(0.014, 0.182, 0.138).boxy(3.0),
                Ring::new(0.050, 0.200, 0.154).boxy(2.7),
                Ring::new(0.120, 0.208, 0.161),
                Ring::new(0.210, 0.205, 0.159),
                Ring::new(0.310, 0.186, 0.146),
                Ring::new(0.385, 0.148, 0.120).at(0.007, 0.0),
                Ring::new(0.440, 0.092, 0.080).at(0.015, 0.0),
                Ring::new(0.470, 0.036, 0.034).at(0.022, 0.0),
                Ring::new(0.500, 0.044, 0.038).at(0.029, 0.002),
                Ring::new(0.522, 0.050, 0.036).at(0.036, 0.004).boxy(3.0),
            ]),
        ),
        (
            HEMP,
            hoop(0.036, 0.007).translated_by(vec3(0.022, 0.470, 0.0)),
        ),
    ])
}

/// A beam cut to go round the neck.
fn beam() -> Mesh {
    let half = [
        (vec3(0.625, 0.402, 0.045), 0.014, 0.014),
        (vec3(0.600, 0.404, 0.045), 0.021, 0.019),
        (vec3(0.555, 0.406, 0.045), 0.018, 0.017),
        (vec3(0.360, 0.413, 0.050), 0.023, 0.020),
        (vec3(0.170, 0.405, 0.072), 0.045, 0.023),
        (vec3(0.085, 0.400, 0.110), 0.038, 0.022),
    ];
    let mirrored = half.map(|(at, wide, deep)| (at * vec3(-1.0, 1.0, 1.0), wide, deep));
    let mut line = mirrored.to_vec();
    line.push((vec3(0.0, 0.397, 0.128), 0.034, 0.022));
    line.extend(half.iter().rev());
    swept(&line, Vec3::Z)
}

/// Two pails of lime on the ground, as far apart as they hang. The bails stand across, for the beam
/// goes under them.
fn two_pails() -> Vec<(Dye, Mesh)> {
    let across = Quat::from_rotation_y(FRAC_PI_2);
    let mut parts = Vec::new();
    for side in [-1.0, 1.0] {
        let stands = vec3(side * ROPE[1].x, PAIL_M, 0.0);
        let pail = pail_parts(Some(LIME), false).into_iter();
        parts.extend(pail.map(|(dye, part)| (dye, part.rotated_by(across).translated_by(stands))));
    }
    parts
}

pub(super) fn pails() -> Mesh {
    painted(two_pails())
}

/// Where the ropes are knotted round the beam.
fn knots() -> [(Dye, Mesh); 2] {
    [-1.0, 1.0].map(|side| {
        let knot = hoop(0.026, 0.006).rotated_by(Quat::from_rotation_z(FRAC_PI_2));
        (HEMP, knot.translated_by(ROPE[0] * vec3(side, 1.0, 1.0)))
    })
}

pub(super) fn yoke() -> Mesh {
    // The pails hang straight down from somebody who leans a little forwards.
    let hangs = Quat::from_rotation_x(YOKE_LEAN_RAD);
    let crown = ROPE[1].with_x(0.0);
    let pails = two_pails().into_iter().map(|(dye, part)| {
        let part = part.translated_by(Vec3::NEG_Y * PAIL_M).rotated_by(hangs);
        (dye, part.translated_by(crown))
    });
    let mut parts: Vec<_> = pails.collect();
    parts.push((PINE, beam()));
    parts.extend(knots());
    for side in [-1.0, 1.0] {
        let [top, crown] = ROPE.map(|at| at * vec3(side, 1.0, 1.0));
        parts.push((HEMP, rod(crown, top, 0.007)));
    }
    painted(parts)
}

/// The beam as it lies across the pails, with the ropes loose. It is still as high as on the
/// shoulders.
pub(super) fn beam_down() -> Mesh {
    let mut parts = vec![(PINE, beam())];
    parts.extend(knots());
    for side in [-1.0, 1.0] {
        // Down beside the pail and along the ground.
        let rope = [
            vec3(0.610, 0.280, 0.050),
            vec3(0.700, 0.120, 0.080),
            vec3(0.745, 0.007, 0.130),
            vec3(0.725, 0.007, 0.235),
            vec3(0.610, 0.007, 0.290),
            vec3(0.470, 0.007, 0.250),
        ]
        .map(|at| (at + Vec3::Y * BEAM_DOWN_M) * vec3(side, 1.0, 1.0));
        parts.extend(rope.windows(2).map(|p| (HEMP, rod(p[0], p[1], 0.007))));
    }
    painted(parts)
}
