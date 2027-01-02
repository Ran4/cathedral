//! What lies on the table, in the pocket and on the counter. In the measure of real things, level,
//! with the palm just under them: a cup is a cup wide, and a coin no bigger than a thumb.
use super::*;

const CLAY: Dye = [197, 117, 51];
const LEATHER: Dye = [118, 74, 46];
const PARCHMENT: Dye = [224, 202, 158];
const INK: Dye = [74, 62, 52];
const SEAL: Dye = [150, 48, 38];
const WAX: Dye = [218, 174, 96];
const COPPER: Dye = [204, 112, 58];
/// Brass that is handled, and so has kept some of its colour.
const GILT: Dye = [230, 160, 40];
/// Where a thing is cut, scored or hollow.
const DARK: Dye = [88, 62, 44];

/// From standing on end to lying across the hand.
fn lying() -> Quat {
    Quat::from_rotation_z(-FRAC_PI_2)
}

/// The forms that Bevy cuts have their pictures from 0 to 1 over each face. Here every face shows a
/// piece of its own size.
fn planar(mut mesh: Mesh) -> Mesh {
    let (Some(VertexAttributeValues::Float32x3(at)), Some(VertexAttributeValues::Float32x3(out))) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
    ) else {
        panic!("a form without points")
    };
    // From one corner of it, for a picture turns back at nought.
    let corner = at.iter().fold(Vec3::MAX, |low, &p| low.min(Vec3::from(p)));
    let faces = at.iter().zip(out).map(|(&at, &out)| {
        let [x, y, z] = (Vec3::from(at) - corner).to_array();
        let out = Vec3::from(out).abs();
        if out.max_element() == out.x {
            [y, z]
        } else if out.max_element() == out.y {
            [x, z]
        } else {
            [x, y]
        }
    });
    let picture: Vec<_> = faces.collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, picture);
    mesh
}

fn chain(points: &[Vec3], radius: f32, dye: Dye) -> Vec<(Dye, Mesh)> {
    let links = points.windows(2);
    links.map(|p| (dye, rod(p[0], p[1], radius))).collect()
}

/// The half ring of a handle, its crown in the fingers and its ends that far out from the middle.
fn bail(out: f32, down: f32) -> Mesh {
    Torus::new(0.139, 0.161)
        .mesh()
        .major_resolution(12)
        .minor_resolution(6)
        .angle_range(0.0..=PI)
        .build()
        .rotated_by(Quat::from_rotation_x(-FRAC_PI_2))
        .scaled_by(vec3(out / 0.150, down / 0.150, 1.0))
        .translated_by(Vec3::NEG_Y * down)
}

pub(super) fn cup() -> Mesh {
    let clay = [168, 128, 92];
    let mut parts = vec![
        (
            clay,
            solid(&[
                Ring::new(0.012, 0.033, 0.033),
                Ring::new(0.017, 0.037, 0.037),
                Ring::new(0.060, 0.041, 0.041),
                Ring::new(0.098, 0.038, 0.038),
                Ring::new(0.103, 0.038, 0.038),
                Ring::new(0.103, 0.034, 0.034),
                Ring::new(0.092, 0.033, 0.033),
                Ring::new(0.030, 0.030, 0.030),
            ]),
        ),
        (DARK, hoop(0.040, 0.002).translated_by(Vec3::Y * 0.080)),
    ];
    let handle = Torus::new(0.0205, 0.0310)
        .mesh()
        .major_resolution(10)
        .minor_resolution(6)
        .angle_range(-FRAC_PI_2..=FRAC_PI_2)
        .build()
        .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
        .translated_by(vec3(0.036, 0.060, 0.0));
    parts.push((clay, handle));
    painted(parts)
}

/// It stands clear of the ball of the thumb.
const DISH: Vec3 = vec3(0.004, 0.010, -0.014);

fn dish() -> Mesh {
    solid(&[
        Ring::new(0.012, 0.034, 0.034),
        Ring::new(0.020, 0.038, 0.038),
        Ring::new(0.030, 0.056, 0.056),
        Ring::new(0.048, 0.071, 0.071),
        Ring::new(0.066, 0.079, 0.079),
        Ring::new(0.071, 0.079, 0.079),
        Ring::new(0.071, 0.073, 0.073),
        Ring::new(0.058, 0.068, 0.068),
        Ring::new(0.040, 0.056, 0.056),
        Ring::new(0.028, 0.034, 0.034),
    ])
}

pub(super) fn bowl() -> Mesh {
    painted([
        ([184, 132, 84], dish()),
        (DARK, hoop(0.0755, 0.0014).translated_by(Vec3::Y * 0.057)),
    ])
    .translated_by(DISH)
}

/// Barley and roots, and the spoon that goes with it.
pub(super) fn stew() -> Mesh {
    let broth = solid(&[
        Ring::new(0.046, 0.058, 0.058),
        Ring::new(0.057, 0.066, 0.066),
        Ring::new(0.059, 0.052, 0.052),
        Ring::new(0.060, 0.006, 0.006),
    ]);
    let mut parts = vec![(CLAY, dish()), ([136, 88, 48], broth)];
    let pieces: [(Dye, Vec3, [f32; 2]); 7] = [
        ([206, 120, 52], vec3(0.011, 0.006, 0.008), [0.022, -0.020]),
        ([206, 120, 52], vec3(0.008, 0.006, 0.010), [-0.036, -0.018]),
        ([222, 204, 160], vec3(0.012, 0.007, 0.009), [-0.022, 0.012]),
        ([222, 204, 160], vec3(0.008, 0.006, 0.008), [0.004, 0.038]),
        ([120, 72, 52], vec3(0.014, 0.008, 0.010), [-0.004, -0.040]),
        ([120, 72, 52], vec3(0.010, 0.007, 0.012), [0.044, -0.002]),
        ([96, 116, 62], vec3(0.012, 0.003, 0.004), [-0.002, -0.008]),
    ];
    for (dye, size, [x, z]) in pieces {
        parts.push((dye, oval(size, vec3(x, 0.060, z))));
    }
    let (inside, end) = (vec3(0.012, 0.058, 0.016), vec3(0.094, 0.104, 0.050));
    parts.push((PINE, rod(inside, end, 0.0042)));
    parts.push((PINE, oval(vec3(0.005, 0.006, 0.005), end)));
    painted(parts).translated_by(DISH)
}

pub(super) fn apple() -> Mesh {
    let green = [194, 128, 66];
    painted([
        (
            [178, 62, 40],
            solid(&[
                Ring::new(0.011, 0.010, 0.010),
                Ring::new(0.014, 0.021, 0.021),
                Ring::new(0.026, 0.033, 0.033),
                Ring::new(0.043, 0.0375, 0.0375),
                Ring::new(0.060, 0.035, 0.035),
                Ring::new(0.071, 0.025, 0.025),
                Ring::new(0.0735, 0.014, 0.014),
                Ring::new(0.069, 0.005, 0.005),
            ]),
        ),
        // The side that was in the shade.
        (green, oval(vec3(0.0365, 0.030, 0.0365), vec3(0.004, 0.040, 0.003))),
        (BARK, rod(vec3(0.0, 0.066, 0.0), vec3(0.006, 0.087, 0.002), 0.0018)),
    ])
}

/// A tallow dip across the palm, thicker at the end that hung down.
pub(super) fn candle() -> Mesh {
    let at = Vec3::Y * 0.027;
    painted([
        (
            BONE,
            solid(&[
                Ring::new(-0.094, 0.011, 0.011),
                Ring::new(-0.088, 0.015, 0.015),
                Ring::new(-0.030, 0.0138, 0.0142),
                Ring::new(0.040, 0.0122, 0.0126),
                Ring::new(0.082, 0.0100, 0.0100),
                Ring::new(0.094, 0.0040, 0.0040),
            ])
            .rotated_by(lying())
            .translated_by(at),
        ),
        (BONE, oval(vec3(0.016, 0.004, 0.005), vec3(-0.058, 0.040, 0.004))),
        (HEMP, rod(vec3(0.092, 0.027, 0.0), vec3(0.106, 0.029, 0.002), 0.0017)),
        (DARK, rod(vec3(0.105, 0.029, 0.002), vec3(0.113, 0.034, 0.003), 0.0018)),
    ])
}

/// What a candle stands in when nobody holds it, with its foot at the bottom.
pub(in crate::smart_actors) fn candle_dish() -> Mesh {
    painted([
        (
            CLAY,
            solid(&[
                Ring::new(0.000, 0.036, 0.036),
                Ring::new(0.006, 0.046, 0.046),
                Ring::new(0.016, 0.052, 0.052),
                Ring::new(0.018, 0.049, 0.049),
                Ring::new(0.009, 0.042, 0.042),
                Ring::new(0.007, 0.021, 0.021),
                Ring::new(0.024, 0.019, 0.019),
                Ring::new(0.024, 0.014, 0.014),
            ]),
        ),
        (
            BONE,
            oval(vec3(0.019, 0.004, 0.017), vec3(0.004, 0.0245, 0.003)),
        ),
    ])
}

/// The flame of a candle, from the tip of its wick up.
pub(in crate::smart_actors) fn flame() -> Mesh {
    solid(&[
        Ring::new(-0.006, 0.0020, 0.0020),
        Ring::new(0.002, 0.0062, 0.0062),
        Ring::new(0.010, 0.0080, 0.0080),
        Ring::new(0.022, 0.0058, 0.0058),
        Ring::new(0.036, 0.0022, 0.0022),
        Ring::new(0.044, 0.0004, 0.0004),
    ])
}

/// Folded in three and shut with wax. It is held up by its edge, in the frame of the hand, and lies
/// flat under the hand of whoever writes with it before them.
pub(super) fn letter() -> Mesh {
    let mut parts = vec![(
        PARCHMENT,
        solid(&[
            Ring::new(-0.0030, 0.064, 0.043).boxy(9.0),
            Ring::new(-0.0018, 0.067, 0.046).boxy(9.0),
            Ring::new(0.0018, 0.067, 0.046).boxy(9.0),
            Ring::new(0.0030, 0.064, 0.043).boxy(9.0),
        ])
        .translated_by(Vec3::NEG_Z * 0.030),
    )];
    let middle = vec3(0.0, -0.0032, -0.026);
    for x in [-0.060, 0.060] {
        for z in [-0.070, 0.010] {
            parts.push((DARK, rod(vec3(x, -0.0028, z), middle, 0.0006)));
        }
    }
    parts.push((
        SEAL,
        solid(&[
            Ring::new(-0.0070, 0.008, 0.008),
            Ring::new(-0.0062, 0.012, 0.012),
            Ring::new(-0.0024, 0.0135, 0.0125),
        ])
        .translated_by(Vec3::NEG_Z * 0.026),
    ));
    for (i, long) in [0.062, 0.074, 0.040].into_iter().enumerate() {
        let z = -0.044 + 0.013 * i as f32;
        parts.push((INK, block(vec3(long, 0.0006, 0.0028), vec3(-0.004, 0.0032, z))));
    }
    painted(parts)
}

/// A written sheet that curls a little, held up by its foot as a letter is.
pub(super) fn page() -> Mesh {
    let on = |t: f32| vec3(0.0, 0.014 * (2.0 * t - 1.0).powi(2), 0.045 - 0.235 * t);
    let along = |t: f32| (on(t + 0.05) - on(t - 0.05)).normalize();
    let laid = |size: Vec3, t: f32, out: f32| {
        block(size, vec3(0.0, out, 0.0))
            .rotated_by(Quat::from_rotation_arc(Vec3::NEG_Z, along(t)))
            .translated_by(on(t))
    };
    let mut parts = Vec::new();
    for i in 0..7 {
        let t = (i as f32 + 0.5) / 7.0;
        parts.push((PARCHMENT, laid(vec3(0.165, 0.0014, 0.0352), t, 0.0)));
    }
    for i in 0..11 {
        let t = 0.14 + 0.066 * i as f32;
        let long = [0.128, 0.120, 0.131, 0.096][i * 3 % 4];
        for out in [-0.0010, 0.0010] {
            parts.push((INK, laid(vec3(long, 0.0006, 0.0034), t, out)));
        }
    }
    let foot = on(0.05);
    parts.push((SEAL, oval(vec3(0.012, 0.0035, 0.012), foot + vec3(0.048, 0.0, 0.0))));
    painted(parts)
}

/// A ledger in boards and calf, shut with two clasps.
pub(super) fn book() -> Mesh {
    let board = block(vec3(0.172, 0.005, 0.232), Vec3::ZERO);
    let mut parts = vec![
        (LEATHER, planar(board.clone().translated_by(Vec3::Y * 0.0165))),
        (LEATHER, planar(board.translated_by(Vec3::Y * 0.0535))),
        (PARCHMENT, block(vec3(0.160, 0.034, 0.220), vec3(0.002, 0.035, 0.0))),
        (
            LEATHER,
            solid(&[
                Ring::new(-0.115, 0.010, 0.0205),
                Ring::new(-0.112, 0.012, 0.0212),
                Ring::new(0.112, 0.012, 0.0212),
                Ring::new(0.115, 0.010, 0.0205),
            ])
            .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
            .translated_by(vec3(-0.082, 0.035, 0.0)),
        ),
    ];
    for z in [-0.070, 0.0, 0.070] {
        let band = hoop(0.0215, 0.0022)
            .scaled_by(vec3(0.60, 1.0, 1.0))
            .rotated_by(Quat::from_rotation_x(FRAC_PI_2));
        parts.push((LEATHER, band.translated_by(vec3(-0.082, 0.035, z))));
    }
    for z in [-0.062, 0.062] {
        parts.push((GILT, block(vec3(0.004, 0.046, 0.013), vec3(0.087, 0.035, z))));
        parts.push((GILT, block(vec3(0.026, 0.002, 0.013), vec3(0.075, 0.0568, z))));
    }
    // Clear of the cuff.
    painted(parts).translated_by(Vec3::NEG_Z * 0.062)
}

/// Three sparks in the palm, none quite flat on another.
pub(super) fn coins() -> Mesh {
    let mut parts = Vec::new();
    for (x, y, z, tilt) in [
        (-0.012, 0.0135, 0.006, 0.05),
        (0.013, 0.0145, 0.010, -0.10),
        (0.002, 0.0175, -0.008, 0.16),
    ] {
        let lie = |mesh: Mesh| {
            mesh.rotated_by(Quat::from_rotation_z(tilt))
                .translated_by(vec3(x, y, z))
        };
        parts.push((
            COPPER,
            lie(solid(&[
                Ring::new(-0.0012, 0.0125, 0.0125),
                Ring::new(-0.0007, 0.0135, 0.0135),
                Ring::new(0.0007, 0.0135, 0.0135),
                Ring::new(0.0012, 0.0125, 0.0125),
            ])),
        ));
        parts.push((COPPER, lie(hoop(0.0116, 0.0008).translated_by(Vec3::Y * 0.0012))));
        // Worn faces and worn letters.
        parts.push(([232, 142, 84], lie(oval(vec3(0.006, 0.0010, 0.0036), Vec3::Y * 0.0012))));
    }
    painted(parts)
}

/// A pilgrim's rose in pewter, leaning against the fingers.
pub(super) fn badge() -> Mesh {
    let mut parts = vec![
        (
            STEEL,
            solid(&[
                Ring::new(-0.0020, 0.026, 0.026),
                Ring::new(-0.0010, 0.028, 0.028),
                Ring::new(0.0010, 0.028, 0.028),
                Ring::new(0.0020, 0.026, 0.026),
            ]),
        ),
        (STEEL, hoop(0.026, 0.0022).translated_by(Vec3::Y * 0.0014)),
        (GILT, oval(vec3(0.0060, 0.0034, 0.0060), Vec3::Y * 0.0026)),
        (IRON, hoop(0.0055, 0.0014).translated_by(Vec3::Z * 0.032)),
    ];
    for i in 0..5 {
        let turn = Quat::from_rotation_y(i as f32 * TAU / 5.0);
        let petal = oval(vec3(0.0062, 0.0022, 0.0085), vec3(0.0, 0.0022, -0.0140));
        parts.push((STEEL, petal.rotated_by(turn)));
    }
    painted(parts)
        .rotated_by(Quat::from_rotation_x(-0.62))
        .translated_by(vec3(0.006, 0.032, -0.006))
}

/// A piece out of a wheel, with its rind on.
pub(super) fn cheese() -> Mesh {
    let (paste, rind) = ([240, 204, 118], [204, 158, 100]);
    let edge = |a: f32| Vec2::new(0.166 * a.cos() - 0.086, 0.166 * a.sin());
    let mut parts = Vec::new();
    for i in 0..4 {
        let a = -0.48 + 0.24 * i as f32;
        let slice = Triangle2d::new(Vec2::new(-0.086, 0.0), edge(a), edge(a + 0.24));
        for (dye, thick, high) in [(paste, 0.070, 0.053), (rind, 0.004, 0.090), (rind, 0.004, 0.016)] {
            let piece = planar(Mesh::from(Extrusion::new(slice, thick)));
            parts.push((
                dye,
                piece
                    .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                    .translated_by(Vec3::Y * high),
            ));
        }
        let back = edge(a + 0.12);
        parts.push((
            rind,
            block(vec3(0.007, 0.078, 0.0405), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_y(-(a + 0.12)))
                .translated_by(vec3(back.x, 0.053, back.y)),
        ));
    }
    // The eyes in the cut.
    for (t, high, size) in [(0.45, 0.044, 0.0070), (0.70, 0.066, 0.0055), (0.86, 0.040, 0.0048)] {
        for side in [-1.0, 1.0] {
            let at = Vec2::new(-0.086, 0.0).lerp(edge(side * 0.48), t);
            let eye = oval(vec3(size, size * 0.8, 0.0012), Vec3::ZERO);
            parts.push((
                [186, 144, 78],
                eye.rotated_by(Quat::from_rotation_y(-side * 0.48))
                    .translated_by(vec3(at.x, high, at.y)),
            ));
        }
    }
    painted(parts).translated_by(vec3(0.0, 0.003, -0.030))
}

pub(super) fn chalk() -> Mesh {
    painted([(
        BONE,
        solid(&[
            Ring::new(-0.043, 0.0060, 0.0062),
            Ring::new(-0.039, 0.0076, 0.0074),
            Ring::new(0.026, 0.0072, 0.0074),
            Ring::new(0.038, 0.0054, 0.0060),
            Ring::new(0.042, 0.0022, 0.0030),
        ])
        .rotated_by(lying())
        .translated_by(Vec3::Y * 0.021),
    )])
}

/// Half of a split hazel stick, cut across for each thing that is owed.
pub(super) fn tally_stick() -> Mesh {
    let half = |thick: f32| {
        solid(&[
            Ring::new(-0.086, thick * 0.8, 0.0078).boxy(3.0),
            Ring::new(-0.083, thick, 0.0090).boxy(3.0),
            Ring::new(0.083, thick, 0.0086).boxy(3.0),
            Ring::new(0.086, thick * 0.8, 0.0074).boxy(3.0),
        ])
        .rotated_by(lying())
    };
    let mut parts = vec![
        (BARK, half(0.0050).translated_by(Vec3::Y * 0.0180)),
        (PINE, half(0.0042).translated_by(Vec3::Y * 0.0212)),
    ];
    for x in [-0.066, -0.058, -0.050, -0.042, -0.020, -0.012, 0.014, 0.040, 0.048, 0.056] {
        parts.push((DARK, block(vec3(0.0024, 0.0020, 0.0150), vec3(x, 0.0250, 0.0))));
    }
    painted(parts)
}

/// A flat roll with its loose end on top, tied twice.
pub(super) fn cloth_bolt() -> Mesh {
    let middle = Vec3::Y * 0.053;
    let mut parts = vec![
        (
            BLUE,
            solid(&[
                Ring::new(-0.186, 0.032, 0.054),
                Ring::new(-0.182, 0.037, 0.060),
                Ring::new(0.182, 0.037, 0.060),
                Ring::new(0.186, 0.032, 0.054),
            ])
            .rotated_by(lying())
            .translated_by(middle),
        ),
        (
            BLUE,
            block(vec3(0.366, 0.003, 0.074), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_x(0.30))
                .translated_by(vec3(0.0, 0.0850, 0.030)),
        ),
        (
            LINEN,
            block(vec3(0.367, 0.0034, 0.005), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_x(0.30))
                .translated_by(vec3(0.0, 0.0755, 0.062)),
        ),
    ];
    // The turns of the cloth show at the ends.
    for x in [-0.1855, 0.1855] {
        for wide in [0.018, 0.031, 0.044] {
            let turn = hoop(wide, 0.0014)
                .scaled_by(vec3(0.60, 1.0, 1.0))
                .rotated_by(lying());
            parts.push(([38, 62, 78], turn.translated_by(middle + Vec3::X * x)));
        }
    }
    for x in [-0.095, 0.095] {
        let tie = hoop(0.063, 0.0032)
            .scaled_by(vec3(0.66, 1.0, 1.0))
            .rotated_by(lying());
        parts.push((HEMP, tie.translated_by(middle + Vec3::X * x)));
    }
    painted(parts)
}

/// A raw hide folded small, the hair outwards, and a cord about it.
pub(super) fn hide() -> Mesh {
    let mut parts = Vec::new();
    for i in 0..5 {
        let low = 0.013 + 0.0145 * i as f32;
        let [wide, deep] = [[0.112, 0.080], [0.106, 0.083], [0.111, 0.078], [0.104, 0.082]][i % 4];
        parts.push((
            if i % 2 == 0 { [150, 106, 72] } else { [178, 142, 106] },
            solid(&[
                Ring::new(low, wide - 0.008, deep - 0.008).boxy(4.0),
                Ring::new(low + 0.005, wide, deep).boxy(4.0),
                Ring::new(low + 0.010, wide, deep).boxy(4.0),
                Ring::new(low + 0.0155, wide - 0.008, deep - 0.008).boxy(4.0),
            ]),
        ));
    }
    for (long, turn) in [(0.114, 0.0), (0.084, FRAC_PI_2)] {
        let cord = hoop(0.040, 0.0036)
            .scaled_by(vec3(long / 0.040, 1.0, 1.0))
            .rotated_by(Quat::from_rotation_y(turn) * Quat::from_rotation_x(FRAC_PI_2));
        parts.push((HEMP, cord.translated_by(Vec3::Y * 0.050)));
    }
    parts.push((HEMP, oval(vec3(0.011, 0.007, 0.008), Vec3::Y * 0.092)));
    painted(parts)
}

/// Tanned leather, rolled with the smooth side out, in two straps.
pub(super) fn leather() -> Mesh {
    let middle = Vec3::Y * 0.064;
    let mut parts = vec![
        (
            [142, 86, 50],
            solid(&[
                Ring::new(-0.184, 0.044, 0.044),
                Ring::new(-0.181, 0.050, 0.050),
                Ring::new(0.181, 0.050, 0.050),
                Ring::new(0.184, 0.044, 0.044),
            ])
            .rotated_by(lying())
            .translated_by(middle),
        ),
        (
            [142, 86, 50],
            block(vec3(0.360, 0.004, 0.036), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_x(0.50))
                .translated_by(vec3(0.0, 0.1080, 0.026)),
        ),
    ];
    for x in [-0.1835, 0.1835] {
        for wide in [0.012, 0.024, 0.036] {
            let turn = hoop(wide, 0.0016).rotated_by(lying());
            parts.push((DARK, turn.translated_by(middle + Vec3::X * x)));
        }
    }
    for x in [-0.100, 0.100] {
        let strap = hoop(0.0515, 0.0030)
            .scaled_by(vec3(1.0, 3.0, 1.0))
            .rotated_by(lying());
        parts.push((LEATHER, strap.translated_by(middle + Vec3::X * x)));
        parts.push((GILT, block(vec3(0.022, 0.018, 0.004), vec3(x, 0.066, -0.0555))));
    }
    painted(parts)
}

/// A strip of clean linen, rolled up, with its end loose.
pub(super) fn bandage() -> Mesh {
    let middle = Vec3::Y * 0.040;
    let mut parts = vec![
        (
            LINEN,
            solid(&[
                Ring::new(-0.036, 0.024, 0.024),
                Ring::new(-0.034, 0.027, 0.027),
                Ring::new(0.034, 0.027, 0.027),
                Ring::new(0.036, 0.024, 0.024),
            ])
            .rotated_by(lying())
            .translated_by(middle),
        ),
        (
            LINEN,
            block(vec3(0.068, 0.0022, 0.040), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_x(0.55))
                .translated_by(vec3(0.0, 0.0560, -0.026)),
        ),
    ];
    for x in [-0.0355, 0.0355] {
        for wide in [0.007, 0.014, 0.020] {
            let turn = hoop(wide, 0.0010).rotated_by(lying());
            parts.push(([188, 168, 134], turn.translated_by(middle + Vec3::X * x)));
        }
    }
    painted(parts)
}

/// Risen and scored, with flour on it.
pub(super) fn dough() -> Mesh {
    let mut parts = vec![(
        [232, 206, 162],
        solid(&[
            Ring::new(0.012, 0.056, 0.054),
            Ring::new(0.018, 0.076, 0.073),
            Ring::new(0.036, 0.086, 0.082),
            Ring::new(0.056, 0.078, 0.075),
            Ring::new(0.070, 0.054, 0.052),
            Ring::new(0.076, 0.022, 0.021),
        ]),
    )];
    parts.push((BONE, oval(vec3(0.046, 0.006, 0.044), vec3(0.004, 0.073, 0.002))));
    for turn in [0.6, 2.17] {
        let score = oval(vec3(0.036, 0.0022, 0.0030), Vec3::Y * 0.0780);
        parts.push(([198, 166, 120], score.rotated_by(Quat::from_rotation_y(turn))));
    }
    painted(parts)
}

/// A shank, with its fat and the bone it was hewn through.
pub(super) fn meat_cut() -> Mesh {
    painted([
        ([146, 62, 52], oval(vec3(0.086, 0.042, 0.058), vec3(-0.012, 0.056, 0.0))),
        ([124, 50, 44], oval(vec3(0.052, 0.036, 0.046), vec3(0.042, 0.052, 0.010))),
        ([214, 176, 146], oval(vec3(0.078, 0.030, 0.050), vec3(-0.016, 0.0715, 0.006))),
        (BONE, rod(vec3(0.060, 0.054, 0.012), vec3(0.126, 0.060, 0.018), 0.0098)),
        (BONE, oval(vec3(0.012, 0.014, 0.013), vec3(0.128, 0.064, 0.012))),
        (BONE, oval(vec3(0.011, 0.012, 0.012), vec3(0.128, 0.057, 0.027))),
        (BONE, oval(vec3(0.006, 0.017, 0.017), vec3(-0.0935, 0.058, 0.0))),
        (SEAL, oval(vec3(0.004, 0.009, 0.009), vec3(-0.0975, 0.058, 0.0))),
    ])
}

pub(super) fn egg() -> Mesh {
    painted([(
        [226, 194, 154],
        solid(&[
            Ring::new(0.0125, 0.006, 0.006),
            Ring::new(0.0155, 0.0140, 0.0140),
            Ring::new(0.0240, 0.0205, 0.0205),
            Ring::new(0.0360, 0.0225, 0.0225),
            Ring::new(0.0490, 0.0195, 0.0195),
            Ring::new(0.0600, 0.0130, 0.0130),
            Ring::new(0.0660, 0.0050, 0.0050),
        ]),
    )])
}

pub(super) fn honeycomb() -> Mesh {
    let honey = [212, 134, 42];
    let mut parts = vec![(
        [232, 190, 110],
        solid(&[
            Ring::new(0.012, 0.062, 0.046).boxy(3.2),
            Ring::new(0.016, 0.068, 0.052).boxy(3.2),
            Ring::new(0.034, 0.068, 0.052).boxy(3.2),
            Ring::new(0.037, 0.064, 0.048).boxy(3.2),
        ]),
    )];
    for row in -2..=2 {
        for cell in -3..=3 {
            let x = 0.0186 * (cell as f32 + if row % 2 == 0 { 0.0 } else { 0.5 });
            let z = 0.0161 * row as f32;
            if (x / 0.060).powi(4) + (z / 0.044).powi(4) > 0.9 {
                continue;
            }
            let filled = planar(Cylinder::new(0.0085, 0.004).mesh().resolution(6).build());
            parts.push((honey, filled.translated_by(vec3(x, 0.0365, z))));
        }
    }
    parts.push((honey, oval(vec3(0.006, 0.013, 0.008), vec3(0.062, 0.024, 0.022))));
    parts.push((honey, oval(vec3(0.012, 0.003, 0.016), vec3(0.058, 0.0375, 0.014))));
    painted(parts)
}

/// What Nan leaves on the stool: a sheet, a towel and a shirt, folded, with the folds to the front,
/// and a sprig on top. Its foot is at 0.
pub(in crate::smart_actors) fn linen() -> Mesh {
    let mut parts = Vec::new();
    let mut up = 0.0;
    for (dye, [wide, deep], high, folds) in [
        (LINEN, [0.30, 0.25], 0.046, 3),
        (BLUE, [0.27, 0.22], 0.022, 2),
        (LINEN, [0.26, 0.23], 0.034, 2),
        (RED, [0.20, 0.17], 0.012, 1),
    ] {
        let fold = high / folds as f32;
        for k in 0..folds {
            let y = up + (k as f32 + 0.5) * fold;
            // Nobody folds them to the same line.
            let shy = 0.004 * ((k * 2) % 3) as f32;
            let size = vec3(wide, fold * 0.94, deep - fold);
            parts.push((dye, block(size, vec3(shy, y, 0.0))));
            let edge = (deep - fold) * 0.5;
            let [a, b] = [-0.5, 0.5].map(|end| vec3(shy + wide * end, y, edge));
            parts.push((dye, rod(a, b, fold * 0.47)));
        }
        up += high;
    }
    let sprig = herbs();
    let mut linen = painted(parts);
    let low = lowest(&sprig);
    let sprig = sprig
        .translated_by(Vec3::Y * (up - low))
        .rotated_by(Quat::from_rotation_y(0.5));
    // `merge_meshes` would lose the dyes.
    linen.merge(&sprig).expect("both are painted");
    linen
}

fn lowest(mesh: &Mesh) -> f32 {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return 0.0;
    };
    at.iter().map(|at| at[1]).fold(f32::MAX, f32::min)
}

/// Betony, tansy and what else grows by the wall, tied by the stalks and laid across the palm.
pub(super) fn herbs() -> Mesh {
    let greens = [[92, 116, 66], [112, 130, 80], [78, 100, 62]];
    let tie = vec3(-0.036, 0.030, 0.0);
    let mut parts = Vec::new();
    for i in 0..9 {
        let fan = (i as f32 - 4.0) / 4.0;
        let lift = [0.0, 0.016, 0.030][i % 3];
        let long = [0.150, 0.128, 0.142, 0.118][i * 3 % 4];
        let way = vec3(long, lift, fan * 0.056);
        let green = greens[i % 3];
        parts.push((green, rod(tie - way * 0.42, tie + way, 0.0019)));
        for leaf in 0..4 {
            let t = 0.36 + 0.17 * leaf as f32;
            let side = if (leaf + i) % 2 == 0 { 1.0 } else { -1.0 };
            let blade = block(vec3(0.0170, 0.0012, 0.0170), vec3(0.0110, 0.0, side * 0.0110))
                .rotated_by(Quat::from_rotation_x(side * -0.5 + fan * 0.4))
                .translated_by(tie + way * t);
            parts.push((greens[(leaf + i) % 3], blade));
        }
        if i % 3 != 1 {
            let head = oval(vec3(0.0070, 0.0060, 0.0070), tie + way * 1.02);
            parts.push((if i % 2 == 0 { [214, 180, 82] } else { [138, 112, 138] }, head));
        }
    }
    let cord = hoop(0.0105, 0.0026).rotated_by(lying());
    parts.push((HEMP, cord.clone().translated_by(tie)));
    parts.push((HEMP, cord.translated_by(tie + Vec3::X * 0.005)));
    painted(parts)
}

/// A brass button on a bit of blue cord. Somebody has kept it.
pub(super) fn keepsake() -> Mesh {
    let mut parts = vec![
        (
            GILT,
            solid(&[
                Ring::new(-0.0022, 0.0110, 0.0110),
                Ring::new(-0.0008, 0.0128, 0.0128),
                Ring::new(0.0010, 0.0122, 0.0122),
                Ring::new(0.0026, 0.0060, 0.0060),
            ])
            .translated_by(Vec3::Y * 0.0160),
        ),
        (GILT, hoop(0.0108, 0.0011).translated_by(Vec3::Y * 0.0172)),
    ];
    let cord = [
        vec3(0.010, 0.0145, 0.004),
        vec3(0.028, 0.0150, 0.016),
        vec3(0.034, 0.0150, 0.034),
        vec3(0.014, 0.0145, 0.046),
        vec3(-0.012, 0.0150, 0.038),
        vec3(-0.026, 0.0145, 0.020),
        vec3(-0.010, 0.0145, 0.005),
    ];
    parts.extend(chain(&cord, 0.0017, BLUE));
    painted(parts)
}

/// A saucer lamp of red clay, its wick in the lip.
pub(super) fn lamp() -> Mesh {
    painted([
        (
            CLAY,
            solid(&[
                Ring::new(0.013, 0.030, 0.030),
                Ring::new(0.018, 0.036, 0.036),
                Ring::new(0.030, 0.050, 0.050),
                Ring::new(0.042, 0.053, 0.053),
                Ring::new(0.052, 0.044, 0.044),
                Ring::new(0.057, 0.024, 0.024),
                Ring::new(0.057, 0.017, 0.017),
                Ring::new(0.050, 0.015, 0.015),
            ]),
        ),
        (
            CLAY,
            solid(&[
                Ring::new(0.0, 0.017, 0.022),
                Ring::new(0.034, 0.012, 0.014),
                Ring::new(0.052, 0.011, 0.012),
                Ring::new(0.052, 0.008, 0.009),
                Ring::new(0.046, 0.007, 0.008),
            ])
            .rotated_by(Quat::from_rotation_z(1.30))
            .translated_by(vec3(-0.036, 0.038, 0.0)),
        ),
        (DARK, oval(vec3(0.0150, 0.0030, 0.0150), Vec3::Y * 0.0510)),
        (LINEN, rod(vec3(-0.080, 0.050, 0.0), vec3(-0.093, 0.060, 0.0), 0.0036)),
        (DARK, rod(vec3(-0.092, 0.059, 0.0), vec3(-0.096, 0.064, 0.0), 0.0038)),
        (
            CLAY,
            hoop(0.0180, 0.0048)
                .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                .translated_by(vec3(0.0640, 0.0400, 0.0)),
        ),
    ])
}

/// A stave can with a lid, for the round with the milk.
pub(super) fn milk_can() -> Mesh {
    let mut parts = vec![
        (
            PINE,
            solid(&[
                Ring::new(-0.363, 0.106, 0.106),
                Ring::new(-0.360, 0.109, 0.109),
                Ring::new(-0.158, 0.091, 0.091),
                Ring::new(-0.150, 0.091, 0.091),
            ]),
        ),
        (
            OAK,
            solid(&[
                Ring::new(-0.152, 0.080, 0.080),
                Ring::new(-0.148, 0.086, 0.086),
                Ring::new(-0.137, 0.086, 0.086),
                Ring::new(-0.133, 0.080, 0.080),
            ]),
        ),
        (OAK, block(vec3(0.090, 0.014, 0.018), Vec3::NEG_Y * 0.127)),
        (IRON, bail(0.093, 0.158)),
    ];
    for (high, wide) in [(-0.340, 0.1080), (-0.255, 0.1000), (-0.172, 0.0930)] {
        parts.push((IRON, hoop(wide, 0.0045).scaled_by(vec3(1.0, 1.8, 1.0)).translated_by(Vec3::Y * high)));
    }
    for i in 0..14 {
        let (sin, cos) = (i as f32 * TAU / 14.0).sin_cos();
        let out = vec3(cos, 0.0, sin);
        let (low, high) = (out * 0.1088 - Vec3::Y * 0.358, out * 0.0912 - Vec3::Y * 0.158);
        parts.push((BARK, rod(low, high, 0.0014)));
    }
    painted(parts)
}

/// Black iron on three feet, open, with nothing in it yet.
pub(super) fn cook_pot() -> Mesh {
    let mut parts = vec![
        (
            IRON,
            solid(&[
                Ring::new(-0.322, 0.050, 0.050),
                Ring::new(-0.310, 0.092, 0.092),
                Ring::new(-0.270, 0.134, 0.134),
                Ring::new(-0.220, 0.148, 0.148),
                Ring::new(-0.172, 0.137, 0.137),
                Ring::new(-0.150, 0.120, 0.120),
                Ring::new(-0.134, 0.126, 0.126),
                Ring::new(-0.130, 0.126, 0.126),
                Ring::new(-0.130, 0.114, 0.114),
                Ring::new(-0.150, 0.109, 0.109),
                Ring::new(-0.220, 0.132, 0.132),
                Ring::new(-0.290, 0.080, 0.080),
            ]),
        ),
        ([92, 90, 88], hoop(0.1205, 0.0060).translated_by(Vec3::NEG_Y * 0.130)),
        (IRON, bail(0.124, 0.136)),
    ];
    for i in 0..3 {
        let (sin, cos) = (i as f32 * TAU / 3.0 + 0.5).sin_cos();
        let out = vec3(cos, 0.0, sin);
        let (hip, foot) = (out * 0.094 - Vec3::Y * 0.292, out * 0.112 - Vec3::Y * 0.350);
        parts.push((IRON, rod(hip, foot, 0.0095)));
    }
    painted(parts)
}

/// Folded parchment under cord and wax.
pub(super) fn packet() -> Mesh {
    let mut parts = vec![(
        PARCHMENT,
        solid(&[
            Ring::new(0.014, 0.093, 0.057).boxy(8.0),
            Ring::new(0.019, 0.100, 0.064).boxy(8.0),
            Ring::new(0.036, 0.099, 0.063).boxy(8.0),
            Ring::new(0.042, 0.091, 0.056).boxy(8.0),
        ]),
    )];
    for x in [-0.052, 0.052] {
        parts.push((DARK, block(vec3(0.0012, 0.0012, 0.112), vec3(x, 0.0420, 0.0))));
    }
    for (size, turn) in [(0.1005, 0.0), (0.0645, FRAC_PI_2)] {
        let cord = hoop(0.0160, 0.0018)
            .scaled_by(vec3(size / 0.0160, 1.0, 1.0))
            .rotated_by(Quat::from_rotation_y(turn) * Quat::from_rotation_x(FRAC_PI_2));
        parts.push((HEMP, cord.translated_by(Vec3::Y * 0.0280)));
    }
    parts.push((
        SEAL,
        solid(&[
            Ring::new(0.0405, 0.0190, 0.0180),
            Ring::new(0.0470, 0.0170, 0.0165),
            Ring::new(0.0485, 0.0110, 0.0110),
        ]),
    ));
    painted(parts)
}

/// A raised pie, its lid crimped on and cut for the steam.
pub(super) fn pie() -> Mesh {
    let (crust, brown) = ([230, 168, 92], [186, 112, 52]);
    let mut parts = vec![(
        crust,
        solid(&[
            Ring::new(0.013, 0.086, 0.086),
            Ring::new(0.020, 0.092, 0.092),
            Ring::new(0.058, 0.105, 0.105),
            Ring::new(0.066, 0.104, 0.104),
            Ring::new(0.074, 0.090, 0.090),
            Ring::new(0.084, 0.056, 0.056),
            Ring::new(0.088, 0.016, 0.016),
        ]),
    )];
    parts.push((crust, hoop(0.1005, 0.0080).translated_by(Vec3::Y * 0.066)));
    for i in 0..26 {
        // Pressed down with a thumb all the way round.
        let crimp = block(vec3(0.0150, 0.0040, 0.0034), vec3(0.1005, 0.0068, 0.0))
            .rotated_by(Quat::from_rotation_y(i as f32 * TAU / 26.0))
            .translated_by(Vec3::Y * 0.066);
        parts.push((brown, crimp));
    }
    for i in 0..4 {
        let vent = oval(vec3(0.0036, 0.0022, 0.0170), vec3(0.0, 0.0, -0.0330))
            .rotated_by(Quat::from_rotation_y(i as f32 * FRAC_PI_2 + 0.4))
            .translated_by(Vec3::Y * 0.0862);
        parts.push(([116, 60, 32], vent));
    }
    parts.push((brown, oval(vec3(0.0120, 0.0055, 0.0120), Vec3::Y * 0.0885)));
    painted(parts)
        .scaled_by(Vec3::splat(0.74))
        .translated_by(vec3(0.0, 0.010, -0.022))
}

pub(super) fn turd() -> Mesh {
    let brown = [86, 62, 42];
    painted([
        (brown, oval(vec3(0.030, 0.015, 0.016), vec3(-0.018, 0.026, 0.004))),
        (brown, oval(vec3(0.026, 0.014, 0.015), vec3(0.014, 0.026, -0.004))),
        (brown, oval(vec3(0.017, 0.010, 0.011), vec3(0.036, 0.024, 0.003))),
    ])
}

/// Turned shoes, sewn inside out as they are here, side by side on their soles.
pub(super) fn shoes() -> Mesh {
    let mut parts = Vec::new();
    for x in [-0.046, 0.046] {
        let at = Vec3::X * x;
        parts.push((
            DARK,
            solid(&[
                Ring::new(0.012, 0.035, 0.122).boxy(2.6),
                Ring::new(0.018, 0.037, 0.125).boxy(2.6),
            ])
            .translated_by(at),
        ));
        parts.push((
            LEATHER,
            solid(&[
                Ring::new(0.018, 0.037, 0.122).boxy(2.6),
                Ring::new(0.030, 0.040, 0.120).boxy(2.4),
                Ring::new(0.046, 0.037, 0.098).at(0.0, 0.020),
                Ring::new(0.064, 0.031, 0.066).at(0.0, 0.050),
                Ring::new(0.086, 0.029, 0.050).at(0.0, 0.064),
                Ring::new(0.090, 0.029, 0.050).at(0.0, 0.064),
                Ring::new(0.090, 0.025, 0.045).at(0.0, 0.064),
                Ring::new(0.050, 0.025, 0.046).at(0.0, 0.062),
            ])
            .translated_by(at),
        ));
        let lace = hoop(0.032, 0.0022)
            .scaled_by(vec3(0.98, 1.0, 1.72))
            .rotated_by(Quat::from_rotation_x(0.10));
        parts.push((HEMP, lace.translated_by(at + vec3(0.0, 0.074, 0.060))));
    }
    painted(parts)
}

/// A pen case of leather, the inkhorn that hangs on it, and a goose quill under the strap.
pub(super) fn writing_kit() -> Mesh {
    let strap = hoop(0.0225, 0.0020)
        .scaled_by(vec3(0.84, 2.0, 1.04))
        .rotated_by(lying());
    painted([
        (
            LEATHER,
            solid(&[
                Ring::new(-0.097, 0.014, 0.019).boxy(3.0),
                Ring::new(-0.093, 0.018, 0.023).boxy(3.0),
                Ring::new(0.093, 0.018, 0.023).boxy(3.0),
                Ring::new(0.097, 0.014, 0.019).boxy(3.0),
            ])
            .rotated_by(lying())
            .translated_by(Vec3::Y * 0.031),
        ),
        (DARK, strap.clone().translated_by(vec3(0.034, 0.031, 0.0))),
        (DARK, strap.translated_by(vec3(-0.040, 0.031, 0.0))),
        (
            [84, 66, 52],
            solid(&[
                Ring::new(-0.040, 0.004, 0.004),
                Ring::new(-0.020, 0.009, 0.009),
                Ring::new(0.014, 0.0145, 0.0145),
                Ring::new(0.020, 0.0145, 0.0145),
            ])
            .rotated_by(Quat::from_rotation_z(-1.25))
            .translated_by(vec3(-0.010, 0.030, -0.040)),
        ),
        (GILT, oval(vec3(0.0060, 0.0138, 0.0138), vec3(0.0095, 0.0365, -0.040))),
        (HEMP, rod(vec3(-0.016, 0.040, -0.033), vec3(-0.040, 0.047, -0.016), 0.0016)),
        (BONE, rod(vec3(-0.090, 0.0520, 0.010), vec3(0.112, 0.0560, -0.006), 0.0019)),
        (
            [218, 210, 196],
            block(vec3(0.098, 0.0010, 0.0220), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_y(0.08) * Quat::from_rotation_x(0.35))
                .translated_by(vec3(0.066, 0.0555, -0.0030)),
        ),
    ])
}

/// Run into a dish, and turned out of it.
pub(super) fn wax_block() -> Mesh {
    painted([
        (
            WAX,
            solid(&[
                Ring::new(0.013, 0.052, 0.052),
                Ring::new(0.018, 0.057, 0.057),
                Ring::new(0.052, 0.068, 0.068),
                Ring::new(0.058, 0.066, 0.066),
                Ring::new(0.057, 0.030, 0.030),
            ]),
        ),
        ([196, 150, 78], hoop(0.0560, 0.0020).translated_by(Vec3::Y * 0.0575)),
    ])
}

/// Cut from a bigger one with a wire.
pub(super) fn tallow_block() -> Mesh {
    painted([
        (
            BONE,
            solid(&[
                Ring::new(0.013, 0.058, 0.041).boxy(6.0),
                Ring::new(0.019, 0.064, 0.046).boxy(6.0),
                Ring::new(0.066, 0.063, 0.045).boxy(6.0),
                Ring::new(0.072, 0.057, 0.040).boxy(6.0),
            ]),
        ),
        // What stuck to the wire.
        (BONE, oval(vec3(0.030, 0.0030, 0.012), vec3(0.018, 0.0725, -0.014))),
    ])
}

/// Half a brass catch, no bigger than a thumbnail, bright where it broke.
pub(super) fn catch_half() -> Mesh {
    painted([
        (GILT, block(vec3(0.0150, 0.0026, 0.0120), Vec3::Y * 0.0150)),
        (GILT, hoop(0.0050, 0.0013).translated_by(vec3(0.0110, 0.0156, 0.0))),
        (IRON, oval(vec3(0.0016, 0.0012, 0.0016), vec3(0.0036, 0.0166, 0.0032))),
        (IRON, oval(vec3(0.0016, 0.0012, 0.0016), vec3(0.0036, 0.0166, -0.0032))),
        (
            [238, 206, 138],
            block(vec3(0.0016, 0.0022, 0.0104), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_y(0.22))
                .translated_by(vec3(-0.0078, 0.0150, 0.0)),
        ),
    ])
}
