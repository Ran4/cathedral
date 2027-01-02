//! What the players of the city play on (`body/at_work/players.rs`, `features/implemented/spelman.md`). Each
//! counts from where it meets the body or the other hand, and has its length straight up. What one
//! sees from before the player is towards +Z. Where a hand goes round it, it is no more than 26 mm
//! thick.
use super::{
    loads::{rounded, swept},
    *,
};
use crate::smart_actors::body::at_work::players::{TABOR, TABOR_LOOKS, WHEEL_REACH_M};

/// The tops of the instruments are of spruce, and the rest is darker with oil.
const TOP: Dye = PINE;
const BODY: Dye = BARK;
/// Pearwood, black with handling, and holes.
const BLACK: Dye = [52, 42, 36];
const GUT: Dye = [226, 206, 166];

/// A belly or a back: how wide it is at each height, and how deep.
fn plate(outline: &[[f32; 2]], deep: f32, at: f32) -> Mesh {
    let ring = |&[y, wide]: &[f32; 2]| Ring::new(y, wide, deep).at(0.0, at);
    solid(&outline.iter().map(ring).collect::<Vec<_>>())
}

/// Strings from here to there, so far apart at either end.
fn strings(from: Vec3, to: Vec3, [low, high]: [f32; 2], count: usize) -> Vec<(Dye, Mesh)> {
    let middle = (count - 1) as f32 / 2.0;
    let string = |k: usize| {
        let off = k as f32 - middle;
        let [a, b] = [from + Vec3::X * off * low, to + Vec3::X * off * high];
        (GUT, rod(a, b, 0.0011))
    };
    (0..count).map(string).collect()
}

/// A fiddle as the tavern players had it: a waist, a flat bridge and four pegs in a round board. Its
/// end, which is at the origin, rests on the collarbone.
pub(super) fn fiddle() -> Mesh {
    const OUTLINE: [[f32; 2]; 10] = [
        [0.000, 0.030],
        [0.012, 0.070],
        [0.055, 0.098],
        [0.105, 0.096],
        [0.145, 0.078],
        [0.175, 0.074],
        [0.215, 0.084],
        [0.265, 0.086],
        [0.305, 0.064],
        [0.322, 0.024],
    ];
    let inner = OUTLINE.map(|[y, wide]| [0.161 + (y - 0.161) * 0.965, wide - 0.006]);
    let mut parts = vec![
        (BODY, plate(&OUTLINE, 0.023, 0.0)),
        (TOP, plate(&inner, 0.007, 0.0205)),
        (BODY, rod(vec3(0.0, 0.31, 0.006), vec3(0.0, 0.49, 0.006), 0.0115)),
        (BLACK, block(vec3(0.030, 0.300, 0.006), vec3(0.0, 0.345, 0.0285))),
        (BLACK, block(vec3(0.028, 0.065, 0.005), vec3(0.0, 0.040, 0.0320))),
        (TOP, block(vec3(0.050, 0.005, 0.017), vec3(0.0, 0.115, 0.0345))),
        (BODY, oval(vec3(0.036, 0.048, 0.011), vec3(0.0, 0.530, 0.006))),
    ];
    for side in [-1.0, 1.0] {
        let hole = block(vec3(0.008, 0.055, 0.002), vec3(side * 0.045, 0.130, 0.0272));
        parts.push((BLACK, hole));
        for y in [0.512, 0.545] {
            let peg = vec3(side * 0.016, y, 0.0);
            parts.push((BLACK, rod(peg + Vec3::Z * 0.010, peg + Vec3::Z * 0.034, 0.0042)));
        }
    }
    let [end, nut] = [vec3(0.0, 0.065, 0.0365), vec3(0.0, 0.500, 0.0335)];
    let top = vec3(0.0, 0.115, 0.0440);
    parts.extend(strings(end, top, [0.006, 0.010], 4));
    parts.extend(strings(top, nut, [0.010, 0.006], 4));
    painted(parts)
}

/// A bow like that of a hunter, with its tip at the origin and the hair towards -Z.
pub(super) fn bow() -> Mesh {
    let stick = [
        (vec3(0.0, 0.000, 0.000), 0.0035, 0.0035),
        (vec3(0.0, 0.120, 0.030), 0.0042, 0.0042),
        (vec3(0.0, 0.290, 0.046), 0.0050, 0.0050),
        (vec3(0.0, 0.450, 0.034), 0.0058, 0.0058),
        (vec3(0.0, 0.545, 0.010), 0.0070, 0.0070),
        (vec3(0.0, 0.650, 0.000), 0.0078, 0.0078),
    ];
    painted([
        (BODY, swept(&rounded(&stick), Vec3::X)),
        (
            BONE,
            block(vec3(0.0075, 0.565, 0.0016), vec3(0.0, 0.283, 0.0)),
        ),
        (BONE, oval(Vec3::splat(0.0095), Vec3::Y * 0.652)),
    ])
}

/// A pipe of boxwood for one hand, with its mouth at the origin, and a small drum with two skins that
/// hangs from the wrist of that hand.
pub(super) fn pipe_and_tabor() -> Mesh {
    const DEEP: f32 = 0.060;
    const WIDE: f32 = 0.122;
    let hangs = Quat::from_rotation_arc(Vec3::Y, TABOR_LOOKS.normalize());
    let drum = |mesh: Mesh| mesh.rotated_by(hangs).translated_by(TABOR);
    let mut parts = vec![
        (
            TOP,
            solid(&[
                Ring::new(0.000, 0.0045, 0.0030),
                Ring::new(0.022, 0.0090, 0.0080),
                Ring::new(0.040, 0.0095, 0.0095),
                Ring::new(0.300, 0.0095, 0.0095),
            ]),
        ),
        (BONE, disc(0.036, 0.042, 0.0108)),
        (BONE, disc(0.290, 0.300, 0.0112)),
        (BLACK, block(vec3(0.009, 0.008, 0.002), vec3(0.0, 0.052, 0.0092))),
        (BODY, drum(disc(-DEEP, DEEP, WIDE))),
        (LINEN, drum(disc(-DEEP - 0.003, -DEEP + 0.004, WIDE - 0.004))),
        (LINEN, drum(disc(DEEP - 0.004, DEEP + 0.003, WIDE - 0.004))),
    ];
    for y in [0.245, 0.268] {
        parts.push((BLACK, rod(vec3(0.0, y, 0.0085), vec3(0.0, y, 0.0102), 0.0036)));
    }
    for end in [-DEEP, DEEP] {
        let rim = hoop(WIDE + 0.001, 0.0055).translated_by(Vec3::Y * end);
        parts.push((OAK, drum(rim)));
    }
    // The cords that keep the skins tight go to and fro between the rims, and a snare over one skin.
    const CORDS: usize = 10;
    for k in 0..CORDS {
        let on = |k: usize, y: f32| {
            let (sin, cos) = (k as f32 * TAU / CORDS as f32).sin_cos();
            vec3(sin * (WIDE + 0.005), y, cos * (WIDE + 0.005))
        };
        let (a, b) = if k % 2 == 0 { (-DEEP, DEEP) } else { (DEEP, -DEEP) };
        parts.push((HEMP, drum(rod(on(k, a), on(k + 1, b), 0.0022))));
    }
    let snare = [-1.0, 1.0].map(|end| vec3(end * (WIDE - 0.006), DEEP + 0.005, 0.0));
    parts.push((GUT, drum(rod(snare[0], snare[1], 0.0016))));
    // From the wrist to the upper rim.
    let rim = TABOR - vec3(0.0, 0.86, 0.35).normalize() * WIDE;
    parts.push((HEMP, rod(vec3(-0.018, 0.215, -0.022), rim, 0.0036)));
    painted(parts)
}

/// The stick for the drum, with its knob at the origin.
pub(super) fn stick() -> Mesh {
    painted([
        (BONE, oval(vec3(0.0105, 0.0125, 0.0105), Vec3::ZERO)),
        (OAK, rod(Vec3::ZERO, Vec3::Y * 0.300, 0.0058)),
    ])
}

/// A small lute with a flat back and a pegbox like a sickle. Its lower end is at the origin.
pub(super) fn gittern() -> Mesh {
    const OUTLINE: [[f32; 3]; 9] = [
        [0.000, 0.020, 0.010],
        [0.012, 0.062, 0.022],
        [0.045, 0.100, 0.034],
        [0.095, 0.116, 0.042],
        [0.150, 0.108, 0.040],
        [0.215, 0.080, 0.033],
        [0.285, 0.046, 0.024],
        [0.345, 0.024, 0.016],
        [0.380, 0.016, 0.012],
    ];
    let back = OUTLINE.map(|[y, wide, deep]| Ring::new(y, wide, deep).at(0.0, -deep));
    let top = OUTLINE.map(|[y, wide, _]| [0.006 + y * 0.97, (wide - 0.004).max(0.006)]);
    let pegbox = [
        (vec3(0.0, 0.545, -0.010), 0.0150, 0.0110),
        (vec3(0.0, 0.590, -0.016), 0.0145, 0.0115),
        (vec3(0.0, 0.625, -0.038), 0.0135, 0.0110),
        (vec3(0.0, 0.638, -0.070), 0.0120, 0.0100),
        (vec3(0.0, 0.630, -0.100), 0.0140, 0.0140),
    ];
    let mut parts = vec![
        (BODY, solid(&back)),
        (TOP, plate(&top, 0.0035, 0.001)),
        (BODY, rod(vec3(0.0, 0.34, -0.011), vec3(0.0, 0.56, -0.011), 0.0120)),
        (BLACK, block(vec3(0.026, 0.215, 0.004), vec3(0.0, 0.445, 0.0025))),
        (BODY, swept(&rounded(&pegbox), Vec3::X)),
        (BLACK, block(vec3(0.060, 0.009, 0.008), vec3(0.0, 0.062, 0.0065))),
    ];
    let rose = disc(0.0035, 0.0055, 0.027).rotated_by(Quat::from_rotation_x(FRAC_PI_2));
    parts.push((BLACK, rose.translated_by(vec3(0.0, 0.195, 0.0))));
    for (k, at) in [[0.595, -0.018], [0.622, -0.036], [0.636, -0.060]].into_iter().enumerate() {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let peg = vec3(0.0, at[0], at[1]);
        parts.push((BLACK, rod(peg, peg + Vec3::X * side * 0.036, 0.0036)));
        parts.push((BLACK, rod(peg, peg - Vec3::X * side * 0.030, 0.0036)));
    }
    for y in [0.400, 0.435, 0.468, 0.498] {
        parts.push((GUT, block(vec3(0.0275, 0.0022, 0.0055), vec3(0.0, y, 0.0025))));
    }
    let [bridge, nut] = [vec3(0.0, 0.062, 0.0110), vec3(0.0, 0.552, 0.0060)];
    parts.extend(strings(bridge, nut, [0.0125, 0.0060], 4));
    painted(parts)
}

/// The quill of a goose that plucks the strings, with its tip at the origin.
pub(super) fn quill() -> Mesh {
    painted([
        (
            GUT,
            solid(&[
                Ring::new(0.000, 0.0022, 0.0006),
                Ring::new(0.030, 0.0030, 0.0020),
                Ring::new(0.115, 0.0026, 0.0026),
            ]),
        ),
        (
            BONE,
            solid(&[
                Ring::new(0.080, 0.0020, 0.0008),
                Ring::new(0.105, 0.0120, 0.0008),
                Ring::new(0.165, 0.0100, 0.0008),
                Ring::new(0.190, 0.0010, 0.0006),
            ]),
        ),
    ])
}

/// A frame with one skin and five pairs of jingles. It counts from the middle of the rim where the
/// hand has it, with the skin towards +Z and the middle of it at +X.
pub(super) fn timbrel() -> Mesh {
    const WIDE: f32 = 0.118;
    const DEEP: f32 = 0.040;
    const STAVES: usize = 20;
    let round = |angle: f32| Quat::from_rotation_z(angle);
    let middle = Vec3::X * WIDE;
    let mut parts = vec![(
        LINEN,
        disc(DEEP / 2.0 - 0.002, DEEP / 2.0 + 0.0015, WIDE + 0.002)
            .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
            .translated_by(middle),
    )];
    let long = 2.0 * (WIDE + 0.004) * (PI / STAVES as f32).tan() + 0.001;
    for k in 0..STAVES {
        let turn = round(PI + k as f32 * TAU / STAVES as f32);
        // Opposite the hand and to either side of that there are slits with brass in them.
        let slit = k % 3 == 1 && (3..=16).contains(&k);
        let staves: &[[f32; 2]] = if slit {
            &[[0.009, 0.0155], [0.009, -0.0155]]
        } else {
            &[[DEEP, 0.0]]
        };
        for &[deep, off] in staves {
            let stave = block(vec3(0.0070, long, deep), vec3(WIDE, 0.0, off));
            parts.push((OAK, stave.rotated_by(turn).translated_by(middle)));
        }
        if slit {
            for off in [-0.0040, 0.0040] {
                let brass = disc(off - 0.0008, off + 0.0008, 0.0140)
                    .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                    .translated_by(Vec3::X * WIDE);
                parts.push((BRASS, brass.rotated_by(turn).translated_by(middle)));
            }
        }
    }
    painted(parts)
}

/// A hurdy-gurdy, with the end where the crank goes in at the origin and the keys on the side of +X.
pub(super) fn hurdy_gurdy() -> Mesh {
    const OUTLINE: [[f32; 2]; 10] = [
        [0.000, 0.055],
        [0.010, 0.080],
        [0.060, 0.108],
        [0.120, 0.110],
        [0.175, 0.090],
        [0.215, 0.084],
        [0.270, 0.096],
        [0.330, 0.098],
        [0.385, 0.076],
        [0.400, 0.040],
    ];
    let inner = OUTLINE.map(|[y, wide]| [0.200 + (y - 0.200) * 0.97, wide - 0.006]);
    let mut parts = vec![
        (BODY, plate(&OUTLINE, 0.048, -0.040)),
        (TOP, plate(&inner, 0.008, 0.004)),
        // The box over the keys, with its lid, and the head with the pegs.
        (BODY, block(vec3(0.058, 0.235, 0.036), vec3(0.0, 0.305, 0.028))),
        (TOP, block(vec3(0.066, 0.243, 0.006), vec3(0.0, 0.305, 0.048))),
        (BODY, block(vec3(0.050, 0.105, 0.034), vec3(0.0, 0.470, 0.012))),
        (BODY, oval(vec3(0.030, 0.034, 0.022), vec3(0.0, 0.530, 0.012))),
        (TOP, block(vec3(0.050, 0.006, 0.020), vec3(0.0, 0.050, 0.020))),
        (BLACK, block(vec3(0.034, 0.030, 0.012), vec3(0.0, 0.020, 0.016))),
    ];
    // The cover of the wheel is an arch over the strings.
    const STAVES: usize = 7;
    for k in 0..STAVES {
        let turn = Quat::from_rotation_y((k as f32 / (STAVES - 1) as f32 - 0.5) * 2.5);
        let stave = block(vec3(0.030, 0.034, 0.0035), vec3(0.0, 0.118, 0.050));
        parts.push((OAK, stave.rotated_by(turn).translated_by(Vec3::Z * 0.004)));
    }
    for k in 0..11 {
        let y = 0.205 + 0.0195 * k as f32;
        let (dye, z) = if k % 3 == 1 { (BLACK, 0.036) } else { (BONE, 0.026) };
        parts.push((dye, block(vec3(0.020, 0.0105, 0.009), vec3(0.037, y, z))));
    }
    for side in [-1.0, 1.0] {
        for y in [0.445, 0.475, 0.505] {
            let peg = vec3(side * 0.024, y, 0.016);
            parts.push((BLACK, rod(peg, peg + vec3(side * 0.030, 0.0, 0.004), 0.0042)));
        }
        // The strap over the hips of the player.
        let strap = [
            (vec3(side * 0.010, 0.0, -0.040), 0.013, 0.0022),
            (vec3(-0.060, -0.030, -0.110), 0.013, 0.0022),
        ];
        if side < 0.0 {
            parts.push((BARK, swept(&strap, Vec3::Z)));
        }
    }
    parts.extend(strings(
        vec3(0.0, 0.052, 0.0300),
        vec3(0.0, 0.190, 0.0300),
        [0.010, 0.007],
        4,
    ));
    painted(parts)
}

/// Its crank. The knob stands in the hand from the origin up, and the axle is so far from there at
/// +X.
pub(super) fn crank() -> Mesh {
    painted([
        (
            TOP,
            solid(&[
                Ring::new(0.000, 0.0080, 0.0080),
                Ring::new(0.006, 0.0120, 0.0120),
                Ring::new(0.030, 0.0105, 0.0105),
                Ring::new(0.054, 0.0125, 0.0125),
                Ring::new(0.060, 0.0090, 0.0090),
            ]),
        ),
        (
            IRON,
            block(
                vec3(WHEEL_REACH_M + 0.014, 0.006, 0.013),
                vec3(WHEEL_REACH_M / 2.0, 0.064, 0.0),
            ),
        ),
        (
            IRON,
            rod(
                vec3(WHEEL_REACH_M, 0.062, 0.0),
                vec3(WHEEL_REACH_M, 0.125, 0.0),
                0.0060,
            ),
        ),
    ])
}
