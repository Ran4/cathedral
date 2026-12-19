//! Horizontal sections. A strip may shear along Z, so the two ends of the
//! bridge meet the straight galleries without a wedge, gap or overlap.

use crate::{controller::CollisionWorld, weather::CoverMaterial};
use CoverMaterial::{Stone, Timber};
use bevy::math::{Vec2, Vec3, vec2, vec3};

#[derive(Clone, Copy, Debug)]
pub(super) struct Strip {
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
    pub skew: f32,
}

impl Strip {
    pub const fn rect(x0: f32, x1: f32, z0: f32, z1: f32) -> Self {
        Self {
            x0,
            x1,
            z0,
            z1,
            skew: 0.,
        }
    }

    pub fn corners(self) -> [Vec2; 4] {
        let Self {
            x0,
            x1,
            z0,
            z1,
            skew,
        } = self;
        [
            vec2(x0, z0),
            vec2(x1, z0 + skew),
            vec2(x1, z1 + skew),
            vec2(x0, z1),
        ]
    }

    pub fn contains(self, x: f32, z: f32) -> bool {
        if x < self.x0 || x > self.x1 {
            return false;
        }
        let offset = self.skew * ((x - self.x0) / (self.x1 - self.x0));
        z >= self.z0 + offset && z <= self.z1 + offset
    }

    pub fn solid(self, world: &mut CollisionWorld, bottom: f32, top: f32) {
        debug_assert!(self.x0 < self.x1 && self.z0 < self.z1 && bottom < top);
        if self.skew == 0. {
            world.add_box(vec3(self.x0, bottom, self.z0), vec3(self.x1, top, self.z1));
        } else {
            world.add_convex_prism(&self.corners().map(|p| p.to_array()), bottom, top);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Floor {
    pub plan: Strip,
    pub bottom: f32,
    pub y: f32,
    pub material: CoverMaterial,
}

impl Floor {
    const fn new(plan: Strip, bottom: f32, y: f32, material: CoverMaterial) -> Self {
        Self {
            plan,
            bottom,
            y,
            material,
        }
    }

    pub fn solid(self, world: &mut CollisionWorld) {
        self.plan.solid(world, self.bottom, self.y);
    }

    /// Clip the finite eye-to-anchor segment to the slab, including its
    /// vertical sides. A mere touch at either endpoint is not an obstruction.
    pub fn occludes(&self, eye: Vec3, target: Vec3) -> bool {
        if eye.y.max(target.y) <= self.bottom || eye.y.min(target.y) >= self.y {
            return false;
        }
        let p = self.plan;
        // Undo the shear of the plan before clipping to its three intervals.
        let z = |v: Vec3| {
            if p.skew == 0. {
                v.z
            } else {
                v.z - p.skew * ((v.x - p.x0) / (p.x1 - p.x0))
            }
        };
        let (mut enter, mut exit) = (0_f32, 1_f32);
        for (a, b, lo, hi) in [
            (eye.x, target.x, p.x0, p.x1),
            (z(eye), z(target), p.z0, p.z1),
            (eye.y, target.y, self.bottom, self.y),
        ] {
            if a == b {
                // Include shared seams between adjacent flags.
                if a < lo || a > hi {
                    return false;
                }
                continue;
            }
            let t0 = (lo - a) / (b - a);
            let t1 = (hi - a) / (b - a);
            enter = enter.max(t0.min(t1));
            exit = exit.min(t0.max(t1));
            if enter >= exit {
                return false;
            }
        }
        eye != target
    }
}

const fn rect(x0: f32, x1: f32, z0: f32, z1: f32) -> Strip {
    Strip::rect(x0, x1, z0, z1)
}

pub(super) const MID: f32 = 4.20;
pub(super) const WATCH: f32 = 8.71;
pub(super) const GALLERY: f32 = 4.14;
pub(super) const BELL: [Floor; 3] = [
    Floor::new(rect(32.15, 42.05, -168., -166.), 3.95, MID, Timber),
    Floor::new(rect(32.15, 41.55, -176.5, -174.72), 8.41, WATCH, Stone),
    // Keep the sill at X=42.25 entirely clear, including its stone returns.
    Floor::new(rect(41.55, 42.05, -176.25, -174.72), 8.41, WATCH, Stone),
];

// Old west bay, low east spandrel, planked soffit, rib and the re-seated
// portal header. The old 8.2 m rain rectangle crossed two open streets.
pub(super) const PORCH: [Floor; 8] = [
    // The host computes its walls from centres and half-thickness. Rounded
    // endpoints differ by one f32 ulp from the ordered street export.
    Floor::new(
        rect(34.8 - 0.35, 34.8 + 0.35, -176.5, -163.5),
        0.,
        3.95,
        Stone,
    ),
    Floor::new(
        rect(40.3 - 0.35, 40.3 + 0.35, -176.5, -163.5),
        0.,
        2.45,
        Stone,
    ),
    Floor::new(rect(35.15, 38.50, -176.5, -163.5), 3.15, 3.24, Timber),
    Floor::new(rect(38.45, 38.72, -176.5, -163.5), 3.09, 3.49, Stone),
    Floor::new(rect(34.45, 38.72, -163.70, -163.32), 3.80, 4.50, Stone),
    Floor::new(rect(38.45, 38.72, -166., -163.5), 3.49, 3.80, Timber),
    Floor::new(rect(35.05, 40.05, -166.75, -166.45), 2.88, 3.14, Timber),
    Floor::new(rect(35.05, 40.05, -171.55, -171.25), 2.88, 3.14, Timber),
];

pub(super) const GRADINE: [Floor; 4] = [
    Floor::new(rect(-19.76, -17.36, 154.30, 158.50), 3.70, GALLERY, Stone),
    Floor::new(rect(-25.50, -17.36, 158.50, 160.90), 3.70, GALLERY, Timber),
    Floor::new(
        Strip {
            skew: 158.50 - 161.18,
            ..rect(-37.25, -25.50, 161.18, 163.58)
        },
        3.70,
        GALLERY,
        Timber,
    ),
    Floor::new(rect(-44., -37.25, 161.18, 163.58), 3.70, GALLERY, Timber),
];

/// Indexed uphill. The Bellfoot landings themselves are risers 20 and 42.
/// The last step on the shop side of the Gradine is the actual gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Run {
    Porch,
    Tower,
    Outside,
    Market,
    Shop,
}

impl Run {
    pub const BELL: [Self; 3] = [Self::Porch, Self::Tower, Self::Outside];
    pub const GRADINE: [Self; 2] = [Self::Market, Self::Shop];

    pub const fn count(self) -> usize {
        match self {
            Self::Porch => 20,
            Self::Tower | Self::Outside => 21,
            Self::Market => 23,
            Self::Shop => 22,
        }
    }

    pub const fn bounds(self) -> Strip {
        match self {
            Self::Porch => rect(38.95, 42.05, -166., -157.97),
            Self::Tower => rect(38.95, 42.05, -174.72, -168.),
            Self::Outside => rect(32.15, 34.45, -174.72, -168.),
            Self::Market => rect(-17.36, -10., 154.30, 156.70),
            Self::Shop => rect(-42.20, -39.80, 154.14, 161.18),
        }
    }

    pub fn treads(self) -> impl DoubleEndedIterator<Item = Floor> {
        (0..self.count()).map(move |i| self.tread(i))
    }

    pub fn tread(self, index: usize) -> Floor {
        debug_assert!(index < self.count());
        let i = index as f32;
        let mut plan = self.bounds();
        match self {
            Self::Porch => {
                let top = 0.10 + 0.205 * i;
                if index < 16 {
                    // Preserve the original calculation *and* its order of
                    // operations. The first ten boxes are baked verbatim.
                    let front = -158.0 - 0.42 * i;
                    plan.z0 = front - 0.42 - 0.03;
                    plan.z1 = front + 0.03;
                } else {
                    plan.z0 = -164.72 - 0.32 * (i - 15.);
                    plan.z1 = -164.72 - 0.32 * (i - 16.);
                }
                let bottom = match index {
                    0..=9 => 0.,
                    // This is the first step someone can pass beneath.
                    10 => top - 0.23,
                    _ => top - 0.30,
                };
                Floor::new(plan, bottom, top, Stone)
            }
            Self::Tower | Self::Outside => {
                plan.z0 = -168. - 0.32 * (i + 1.);
                plan.z1 = -168. - 0.32 * i;
                let top = MID + 0.205 * (i + 1.);
                let material = if self == Self::Tower { Stone } else { Timber };
                Floor::new(plan, top - 0.30, top, material)
            }
            Self::Market | Self::Shop => {
                if self == Self::Market {
                    plan.x0 = -10. - 0.32 * (i + 1.);
                    plan.x1 = -10. - 0.32 * i;
                } else {
                    plan.z0 = 154.14 + 0.32 * i;
                    plan.z1 = 154.14 + 0.32 * (i + 1.);
                }
                let top = 0.18 * (i + 1.);
                if self == Self::Shop && index >= 14 {
                    Floor::new(plan, top - 0.30, top, Timber)
                } else {
                    Floor::new(plan, 0., top, Stone)
                }
            }
        }
    }
}
