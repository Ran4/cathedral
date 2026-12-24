//! The way through a gate, and the leaves of the two that can be shut.

use super::{Gate, Part, SolidFit, SolidId, Xz};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub min: Xz,
    pub max: Xz,
}

impl Rect {
    pub(super) fn valid(self) -> bool {
        (0..2).all(|i| {
            self.min[i].is_finite()
                && self.max[i].is_finite()
                && (self.min[i] as f32).is_finite()
                && (self.max[i] as f32).is_finite()
                && (self.min[i] as f32) < self.max[i] as f32
        })
    }

    pub(super) fn bounds(points: &[Xz]) -> Self {
        let mut r = Self {
            min: [f64::INFINITY; 2],
            max: [f64::NEG_INFINITY; 2],
        };
        for &p in points {
            for (i, v) in p.into_iter().enumerate() {
                r.min[i] = r.min[i].min(v);
                r.max[i] = r.max[i].max(v);
            }
        }
        r
    }

    pub(super) fn touches(self, other: Self) -> bool {
        (0..2).all(|i| self.min[i] <= other.max[i] && self.max[i] >= other.min[i])
    }

    pub fn corners(self) -> [Xz; 4] {
        let [x0, z0] = self.min;
        let [x1, z1] = self.max;
        [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
    }

    pub fn contains(self, point: Xz) -> bool {
        (0..2).all(|i| self.min[i] <= point[i] && point[i] <= self.max[i])
    }
}

/// Straight common strip over the entire approach. The sides can be wall
/// boxes on a neighbouring polygon edge, even where the vault is wider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Opening {
    pub strip: Rect,
    pub sides: [Part; 2],
    pub width_m: f64,
}

/// All heights in the placement are world Y. The bar's animated transform
/// must retain the gate shift on subsequent frames.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Barrier {
    pub solid: SolidId,
    pub x: f32,
    pub z: [f32; 2],
    pub inward: f32,
    pub bottom_y: f32,
    pub bar: Option<Bar>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bar {
    pub x: f32,
    pub locked_y: f32,
    pub raised_y: f32,
}

impl Barrier {
    pub fn center(self) -> [f32; 3] {
        [self.x, self.bottom_y + 3.6, (self.z[0] + self.z[1]) * 0.5]
    }

    pub fn half_size(self) -> [f32; 3] {
        [0.52, 3.6, (self.z[1] - self.z[0]) * 0.5]
    }

    pub fn hinges(self) -> [[f32; 3]; 2] {
        self.z.map(|z| [self.x, self.bottom_y, z])
    }

    pub fn leaf_length(self) -> f64 {
        (self.z[1] - self.z[0]) as f64 * 0.5 - 0.08
    }

    /// The plank tip dominates the sweep radius. Iron and the diagonal
    /// brace stop sufficiently far short on both gates.
    fn radius(self) -> f64 {
        (self.leaf_length() - 0.0125).hypot(0.23)
    }

    /// XZ swept by the feet of both leaves. The moving wood that projects
    /// beyond the flank ends must still have a level seat.
    pub(super) fn floor(self) -> Rect {
        let x = self.x as f64;
        let tip = x + self.inward as f64 * self.radius();
        Rect {
            min: [tip.min(x - 0.23), self.z[0] as f64],
            max: [tip.max(x + 0.23), self.z[1] as f64],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GateFit {
    pub gate: Gate,
    pub datum_y: f32,
    pub store: Option<SolidFit>,
    pub barrier: Option<Barrier>,
    pub opening: Option<Opening>,
    pub blocked_by: Option<Part>,
}
