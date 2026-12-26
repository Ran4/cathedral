//! The tools of those who work in the open houses (`body/at_work.rs`). Each stands on its tip, which
//! is at the origin, and has its shaft straight up. Where a hand goes round it, it is no more than
//! 26 mm thick.
use super::*;

/// Iron that has just come out of the coals.
const HOT: Dye = [236, 112, 50];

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
