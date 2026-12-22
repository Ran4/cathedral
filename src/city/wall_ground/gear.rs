//! Read-only world volumes for a recorded pose. The leaves, working clock,
//! beam and active player barrier are still owned by the original systems.

use super::{Bar, Barrier, Drive, Rect, WallFault, Xz, ring};
use std::f64::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MovingPart {
    Plank(u8),
    Ledger(u8),
    Strap(u8),
    Brace,
    Pin(u8),
    Beam,
}

/// The tilted brace and round pins use conservative local boxes. Each oak
/// plank has its own footprint, preserving the meeting and plank gaps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Volume {
    /// Index in Barrier::hinges. The translating beam has none.
    pub hinge: Option<u8>,
    pub part: MovingPart,
    pub footprint: [Xz; 4],
    pub y: [f64; 2],
}

impl Volume {
    /// Positive separation on any axis suffices. This is a measurement of a
    /// pose, not a continuous test for an independently turning wagon.
    pub fn margin(&self, area: Rect, [low, high]: [f64; 2]) -> Result<f64, WallFault> {
        if !low.is_finite() || !high.is_finite() || high <= low {
            return Err(WallFault::InvalidMotion);
        }
        Ok(ring::margin(self.footprint, area)?
            .max(low - self.y[1])
            .max(self.y[0] - high))
    }
}

impl Bar {
    pub(super) fn center_y(self, lift: f64) -> f64 {
        let a = self.locked_y as f64;
        a + (self.raised_y as f64 - a) * lift
    }
}

impl Barrier {
    /// Local transverse thickness and along-leaf distances in the hinge frame.
    /// These are the dimensions of spawn_leaf_woodwork in the host.
    fn shapes(self) -> [Rect; 5] {
        let l = self.leaf_length();
        let tilt = 0.15 * 5.5 / (l - 1.2).hypot(5.5);
        [
            Rect {
                min: [-0.23, 0.0125],
                max: [0.23, l - 0.0125],
            },
            Rect {
                min: [0.18, 0.175],
                max: [0.40, l - 0.175],
            },
            Rect {
                min: [0.3875, 0.01 * l],
                max: [0.4425, 0.55 * l],
            },
            Rect {
                min: [0.19, 0.6 - tilt],
                max: [0.43, l - 0.6 + tilt],
            },
            Rect {
                min: [-0.17, -0.05],
                max: [0.17, 0.29],
            },
        ]
    }

    /// Maximum penetration towards the centre of the passage, including
    /// the straps facing the carriageway at Stone. A corner can protrude
    /// further between two observations, even on a monotonic swing.
    pub(super) fn reach(self, low: f64, high: f64) -> f64 {
        self.shapes()
            .into_iter()
            .map(|shape| {
                let length = shape.max[1];
                let across = if self.inward > 0. {
                    -shape.min[0]
                } else {
                    shape.max[0]
                };
                let angle = across.atan2(length).clamp(low, high);
                let (sin, cos) = angle.sin_cos();
                length * cos + across * sin
            })
            .fold(0., f64::max)
    }

    /// Supply measured parts to the host without allocating, resolving
    /// collisions or changing a pose. The independent DynamicBarrier is not
    /// an extra moving plank. Its extents are center() and half_size().
    pub fn visit_motion(self, drive: Drive, mut emit: impl FnMut(Volume)) -> Result<(), WallFault> {
        if !drive.valid() {
            return Err(WallFault::InvalidMotion);
        }
        let [wood, ledger, strap, brace, pin] = self.shapes();
        let l = self.leaf_length();
        let count = (l / 1.15).ceil() as u8;
        let pitch = l / count as f64;
        let dy = 0.15 * (l - 1.2) / (l - 1.2).hypot(5.5);
        let (sin, cos) = (drive.openness * FRAC_PI_2).sin_cos();
        let sin = sin * self.inward as f64;
        for (i, [x, y, z]) in self.hinges().into_iter().enumerate() {
            let side = if i == 0 { 1. } else { -1. };
            let mut add = |part, local: Rect, heights: [f64; 2]| {
                let mut footprint = local.corners().map(|[a, b]| {
                    [
                        x as f64 + a * cos + b * sin,
                        z as f64 + side * (b * cos - a * sin),
                    ]
                });
                if i == 1 {
                    footprint.reverse();
                }
                emit(Volume {
                    hinge: Some(i as u8),
                    part,
                    footprint,
                    y: heights.map(|h| y as f64 + h),
                });
            };
            for n in 0..count {
                let mut board = wood;
                board.min[1] = n as f64 * pitch + 0.0125;
                board.max[1] = (n + 1) as f64 * pitch - 0.0125;
                add(MovingPart::Plank(n), board, [0., 7.2]);
            }
            for (j, h) in [0.75, 3.6, 6.45].into_iter().enumerate() {
                add(MovingPart::Ledger(j as u8), ledger, [h - 0.17, h + 0.17]);
                add(MovingPart::Strap(j as u8), strap, [h - 0.07, h + 0.07]);
            }
            add(MovingPart::Brace, brace, [0.85 - dy, 6.35 + dy]);
            for (j, h) in [1.05, 6.15].into_iter().enumerate() {
                add(MovingPart::Pin(j as u8), pin, [h - 0.29, h + 0.29]);
            }
        }
        if let Some(bar) = self.bar {
            let h = bar.center_y(drive.bar_lift);
            let footprint = Rect {
                min: [bar.x as f64 - 0.31, self.z[0] as f64 - 0.9],
                max: [bar.x as f64 + 0.31, self.z[1] as f64 + 0.9],
            }
            .corners();
            emit(Volume {
                hinge: None,
                part: MovingPart::Beam,
                footprint,
                y: [h - 0.24, h + 0.24],
            });
        }
        Ok(())
    }
}
