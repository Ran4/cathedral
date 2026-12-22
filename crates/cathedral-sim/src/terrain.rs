//! Regional terrain of Ombreval on the existing XZ plan (T1A-445c05e41450).
//!
//! A single C² tensor-product cubic B-spline spans the districts. Its
//! derivatives come from the same 16 controls as its height. The field is
//! the input to street construction. Decks, water, floors, stairs and
//! local paving have their own geometry. A sample conveys no permission
//! to walk or switch supports.

use std::fmt;

mod city;
mod controls;
#[cfg(test)]
mod tests;

pub use city::{Shoulder, Stair, shoulders, stairs, stone, walls};

const X: [f64; 2] = [-402.5, 385.0];
const Z: [f64; 2] = [-500.0, 390.0];
const ORIGIN: [f64; 2] = [-425.0, -520.0];
const SPACING: f64 = 5.0;
const NX: usize = 168;
const NZ: usize = 187;
type Grid = [[i16; NZ]; NX];

/// Explicit choice of the city's regional ground. All profiles
/// share the same closed domain. No choice is implicit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    /// Level reference at Y = 0.
    Flat,
    /// Kyrkåsen. Broad cathedral ridge.
    A,
    /// Två ryggar. Higher cathedral and a second north-east crest.
    B,
    /// The terraced city: the cathedral at 30 m, with walls between the terraces.
    City,
}

/// The embedded net must extend far enough to evaluate the full stencil.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerrainError {
    InsufficientCoverage(Profile),
}

impl fmt::Display for TerrainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsufficientCoverage(profile) => {
                write!(
                    f,
                    "terrain {profile:?} lacks controls at the domain boundary"
                )
            }
        }
    }
}

impl std::error::Error for TerrainError {}

/// Immutable, allocation-free selector for the shared control nets.
#[derive(Clone, Copy, Debug)]
pub struct Terrain {
    profile: Profile,
}

impl Terrain {
    /// Construct a profile. Its outermost samples also need the controls
    /// on the far side of the domain boundary.
    pub fn new(profile: Profile) -> Result<Self, TerrainError> {
        let (origin, spacing, [nx, nz]) = match profile {
            Profile::Flat => return Ok(Self { profile }),
            Profile::A | Profile::B => (ORIGIN, SPACING, [NX, NZ]),
            Profile::City => (city::ORIGIN, city::SPACING, [city::NX, city::NZ]),
        };
        if covers(X, origin[0], spacing, nx) && covers(Z, origin[1], spacing, nz) {
            Ok(Self { profile })
        } else {
            Err(TerrainError::InsufficientCoverage(profile))
        }
    }

    /// Return `[y, dy_dx, dy_dz]` at `[x, z]`. Coordinates are world metres,
    /// derivatives are signed m/m. +X points north and +Z west. For a unit
    /// travel tangent `[tx, tz]` the player's right is `[-tz, tx]`.
    ///
    /// The inclusive limits are X in `[-402.5, 385]` and Z in `[-500, 390]`.
    /// Non-finite or out-of-domain coordinates have no terrain sample,
    /// including when the selected profile is flat.
    pub fn sample(&self, [x, z]: [f64; 2]) -> Option<[f64; 3]> {
        if !(X[0]..=X[1]).contains(&x) || !(Z[0]..=Z[1]).contains(&z) {
            return None;
        }
        let grid = match self.profile {
            Profile::Flat => return Some([0.0; 3]),
            Profile::A => &controls::A,
            Profile::B => &controls::B,
            Profile::City => return Some(city::sample([x, z])),
        };
        Some(evaluate(grid, ORIGIN, SPACING, [x, z]))
    }
}

// The stencil at u uses indices floor(u) - 1 through floor(u) + 2.
// Monotonicity of the affine map lets the two endpoints certify all queries.
fn covers([lo, hi]: [f64; 2], origin: f64, spacing: f64, count: usize) -> bool {
    (lo - origin) / spacing >= 1.0 && (hi - origin) / spacing < count as f64 - 2.0
}

// First index, four basis weights and their derivatives in grid units.
fn stencil(coord: f64, origin: f64, spacing: f64) -> (usize, [f64; 4], [f64; 4]) {
    let u = (coord - origin) / spacing;
    let knot = u.floor();
    let t = u - knot;
    let r = 1.0 - t;
    let t2 = t * t;
    let t3 = t2 * t;
    let weights = [
        r * r * r / 6.0,
        (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0,
        (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0,
        t3 / 6.0,
    ];
    let derivatives = [
        -0.5 * r * r,
        (9.0 * t2 - 12.0 * t) / 6.0,
        (-9.0 * t2 + 6.0 * t + 3.0) / 6.0,
        0.5 * t2,
    ];
    (knot as usize - 1, weights, derivatives)
}

fn evaluate<const C: usize>(
    mm: &[[i16; C]],
    origin: [f64; 2],
    spacing: f64,
    [x, z]: [f64; 2],
) -> [f64; 3] {
    let (i, wx, dx) = stencil(x, origin[0], spacing);
    let (j, wz, dz) = stencil(z, origin[1], spacing);

    // The basis sums to one and its derivative to zero. Subtract the
    // central control first so a level pad gives exactly zero gradient
    // and one height even off the knots. Do the subtraction in f64.
    let base = f64::from(mm[i + 1][j + 1]);
    let (mut h, mut gx, mut gz) = (0.0, 0.0, 0.0);
    for a in 0..4 {
        let row = &mm[i + a][j..j + 4];
        let (mut value, mut slope) = (0.0, 0.0);
        for b in 0..4 {
            let delta = f64::from(row[b]) - base;
            value += delta * wz[b];
            slope += delta * dz[b];
        }
        h += wx[a] * value;
        gx += dx[a] * value;
        gz += wx[a] * slope;
    }
    [
        (base + h) / 1000.0,
        gx / (1000.0 * spacing),
        gz / (1000.0 * spacing),
    ]
}
