//! The tools of those who work in the open houses (`body/at_work.rs`). Each stands on its tip, which
//! is at the origin, and has its shaft straight up. Where a hand goes round it, it is no more than
//! 26 mm thick.
use super::{
    loads::{rounded, swept},
    *,
};
use crate::smart_actors::body::at_work::CLOTH_M;

/// Iron that has just come out of the coals.
const HOT: Dye = [236, 112, 50];
const CLAY: Dye = [88, 67, 48];

/// A bar as long as an arm and a half, beaten flat at the end that lies in the fire.
pub(super) fn iron() -> Mesh {
    painted([
        (IRON, rod(Vec3::Y * 0.10, Vec3::Y * 0.98, 0.0105)),
        (HOT, rod(Vec3::Y * 0.045, Vec3::Y * 0.105, 0.0100)),
        (HOT, block(vec3(0.028, 0.060, 0.008), Vec3::Y * 0.030)),
    ])
}

/// An iron point in a handle of wood, which scores glass and opens lead.
pub(super) fn cutter() -> Mesh {
    painted([
        (
            STEEL,
            solid(&[
                Ring::new(0.000, 0.001, 0.001),
                Ring::new(0.022, 0.007, 0.003),
                Ring::new(0.105, 0.005, 0.005),
            ]),
        ),
        (BRASS, rod(Vec3::Y * 0.098, Vec3::Y * 0.112, 0.0105)),
        (
            OAK,
            solid(&[
                Ring::new(0.110, 0.009, 0.009),
                Ring::new(0.150, 0.0125, 0.0125),
                Ring::new(0.210, 0.0125, 0.0125),
                Ring::new(0.245, 0.008, 0.008),
            ]),
        ),
    ])
}

/// Shears of one piece of steel: two blades, and a bow that springs between them.
pub(super) fn shears() -> Mesh {
    let mut pieces = Vec::new();
    for side in [-1.0, 1.0] {
        let blade = solid(&[
            Ring::new(0.000, 0.001, 0.001).at(side * 0.004, side * 0.0015),
            Ring::new(0.020, 0.005, 0.0012).at(side * 0.006, side * 0.0015),
            Ring::new(0.120, 0.011, 0.0018).at(side * 0.010, side * 0.0015),
            Ring::new(0.138, 0.004, 0.0030).at(side * 0.010, 0.0),
        ]);
        pieces.push((STEEL, blade));
        let shank = rod(
            vec3(side * 0.010, 0.134, 0.0),
            vec3(side * 0.009, 0.232, 0.0),
            0.004,
        );
        pieces.push((IRON, shank));
    }
    // The bow is a little wider than the shanks are apart.
    let bow = [
        vec3(-0.009, 0.230, 0.0),
        vec3(-0.014, 0.246, 0.0),
        vec3(-0.008, 0.261, 0.0),
        vec3(0.008, 0.261, 0.0),
        vec3(0.014, 0.246, 0.0),
        vec3(0.009, 0.230, 0.0),
    ];
    pieces.extend(bow.windows(2).map(|p| (IRON, rod(p[0], p[1], 0.004))));
    painted(pieces)
}

/// A spade as long as a gravedigger's chest is high, with a blade of iron. Its upper side is
/// towards +Z.
pub(super) fn spade() -> Mesh {
    painted([
        (
            IRON,
            solid(&[
                Ring::new(0.000, 0.060, 0.002),
                Ring::new(0.030, 0.088, 0.005),
                Ring::new(0.250, 0.096, 0.008),
                Ring::new(0.268, 0.030, 0.014),
            ]),
        ),
        (IRON, rod(Vec3::Y * 0.225, Vec3::Y * 0.40, 0.019)),
        (OAK, rod(Vec3::Y * 0.39, Vec3::Y * 1.385, 0.0145)),
        (OAK, rod(Vec3::Y * 1.375, Vec3::Y * 1.405, 0.0185)),
    ])
}

/// What a brewer stirs the mash with: a long shaft of ash, and a blade like a small ladder that the malt goes
/// through. Its flat side is towards Z.
pub(super) fn paddle() -> Mesh {
    let bar = |y: f32| (OAK, block(vec3(0.150, 0.020, 0.018), Vec3::Y * y));
    let post = |x: f32| (OAK, block(vec3(0.020, 0.300, 0.020), vec3(x, 0.150, 0.0)));
    painted([
        post(-0.066),
        post(0.066),
        bar(0.012),
        bar(0.084),
        bar(0.156),
        bar(0.228),
        (OAK, block(vec3(0.150, 0.034, 0.024), Vec3::Y * 0.290)),
        (OAK, rod(Vec3::Y * 0.27, Vec3::Y * 1.30, 0.0150)),
    ])
}

/// A broad kitchen knife, ground hollow by the years. Its edge is towards -X.
pub(super) fn chopper() -> Mesh {
    painted([
        (STEEL, block(vec3(0.030, 0.050, 0.0022), Vec3::Y * 0.028)),
        (STEEL, block(vec3(0.042, 0.130, 0.0028), Vec3::Y * 0.115)),
        (IRON, rod(Vec3::Y * 0.175, Vec3::Y * 0.205, 0.0060)),
        (
            OAK,
            solid(&[
                Ring::new(0.198, 0.009, 0.008),
                Ring::new(0.215, 0.0125, 0.010),
                Ring::new(0.285, 0.0125, 0.0105),
                Ring::new(0.305, 0.010, 0.009),
            ]),
        ),
    ])
}

/// A hammer for the anvil. The middle of its head is at the origin, and it strikes along Z.
pub(super) fn hammer() -> Mesh {
    painted([
        (IRON, block(vec3(0.044, 0.044, 0.110), Vec3::ZERO)),
        (STEEL, block(vec3(0.038, 0.038, 0.012), Vec3::Z * 0.058)),
        (STEEL, block(vec3(0.038, 0.038, 0.012), Vec3::NEG_Z * 0.058)),
        (OAK, rod(Vec3::Y * 0.015, Vec3::Y * 0.400, 0.0120)),
    ])
}

/// Clay, as much as goes on a spade.
pub(super) fn clod() -> Mesh {
    painted([
        (CLAY, oval(vec3(0.074, 0.095, 0.042), Vec3::ZERO)),
        (
            CLAY,
            oval(vec3(0.045, 0.050, 0.036), vec3(0.028, 0.030, 0.022)),
        ),
        (
            CLAY,
            oval(vec3(0.040, 0.046, 0.030), vec3(-0.032, -0.028, 0.024)),
        ),
    ])
}

/// Cloth, unrolled over the front of a table. The origin is on the table under the middle of it, and
/// it hangs down 15 cm before the origin, towards +Z.
pub(super) fn cloth() -> Mesh {
    let lies = CLOTH_M / 2.0;
    let line = |wide: f32, thick: f32, from: usize| {
        let way = [
            (vec3(0.0, 0.003, -0.148), 0.92 * wide, 0.4 * thick),
            (vec3(0.0, lies, -0.120), 0.98 * wide, thick),
            (vec3(0.0, lies, 0.000), wide, thick),
            (vec3(0.0, lies, 0.110), 0.99 * wide, thick),
            (vec3(0.0, -0.006, 0.152), 0.98 * wide, thick),
            (vec3(0.0, -0.060, 0.163), 0.95 * wide, thick),
            (vec3(0.0, -0.110, 0.160), 0.97 * wide, thick),
            (vec3(0.0, -0.128, 0.166), 0.97 * wide, thick),
            (vec3(0.0, -0.150, 0.170), 0.96 * wide, 0.5 * thick),
        ];
        swept(&rounded(&way[from..]), Vec3::X)
    };
    // The hem is a little thicker than the rest, and undyed.
    painted([
        (BLUE, line(0.280, lies, 0)),
        (LINEN, line(0.282, 0.0065, 7)),
    ])
}

/// Glass with a leaf on it in dark lines, not yet fired. Its middle is at the origin and the side
/// with the paint is towards +Z.
pub(super) fn pane() -> Mesh {
    const GLASS: Dye = [148, 214, 188];
    const TRACED: Dye = [44, 34, 28];
    let line = |[ax, ay]: [f32; 2], [bx, by]: [f32; 2], wide: f32| {
        let way = vec2(bx - ax, by - ay);
        block(vec3(way.length() + wide, wide, 0.0012), Vec3::ZERO)
            .rotated_by(Quat::from_rotation_z(way.y.atan2(way.x)))
            .translated_by(vec3((ax + bx) / 2.0, (ay + by) / 2.0, 0.0030))
    };
    let mut parts = vec![(GLASS, block(vec3(0.150, 0.190, 0.005), Vec3::ZERO))];
    let stem = [
        [-0.030, -0.085],
        [-0.012, -0.040],
        [-0.004, 0.010],
        [0.012, 0.062],
    ];
    parts.extend(stem.windows(2).map(|p| (TRACED, line(p[0], p[1], 0.0050))));
    // Three leaves on either side.
    for (root, side, long) in [
        ([-0.020, -0.060], -1.0, 0.040),
        ([-0.016, -0.050], 1.0, 0.056),
        ([-0.009, -0.018], -1.0, 0.050),
        ([-0.007, -0.006], 1.0, 0.060),
        ([-0.003, 0.018], -1.0, 0.046),
        ([0.003, 0.034], 1.0, 0.048),
    ] {
        let [x, y] = root;
        let tip = [x + side * long, y + 0.45 * long];
        let bow = [x + side * 0.45 * long, y + 0.52 * long];
        let under = [x + side * 0.60 * long, y + 0.10 * long];
        for (a, b, wide) in [
            (root, bow, 0.0036),
            (bow, tip, 0.0036),
            (root, under, 0.0024),
            (under, tip, 0.0024),
        ] {
            parts.push((TRACED, line(a, b, wide)));
        }
    }
    painted(parts)
}

/// Hair of a badger in a quill, on a handle of wood.
pub(super) fn brush() -> Mesh {
    const HAIR: Dye = [58, 46, 38];
    painted([
        (
            HAIR,
            solid(&[
                Ring::new(0.000, 0.0006, 0.0006),
                Ring::new(0.014, 0.0040, 0.0040),
                Ring::new(0.030, 0.0056, 0.0056),
                Ring::new(0.038, 0.0044, 0.0044),
            ]),
        ),
        (BONE, rod(Vec3::Y * 0.034, Vec3::Y * 0.058, 0.0054)),
        (PINE, rod(Vec3::Y * 0.056, Vec3::Y * 0.225, 0.0044)),
    ])
}
