//! Read-only measurements of the two freight gates. Office time, presence
//! and the switch on the host's DynamicBarrier are independent inputs.

use super::{Gate, Part, SolidFit, SolidId, SupportId, WallFault, Xz};
use std::f64::consts::FRAC_PI_2;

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
    pub headroom_m: f64,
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

/// Values already observed on the host. A missing clock, an initial snap
/// and an interrupted movement need no second schedule here.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drive {
    pub openness: f64,
    pub bar_lift: f64,
    pub active: bool,
}

impl Drive {
    pub(super) fn valid(self) -> bool {
        (0.0..=1.0).contains(&self.openness) && (0.0..=1.0).contains(&self.bar_lift)
    }
}

/// A straight, axis-aligned sweep through River or Stone. Include skin and
/// side walkers in the envelope. Distances are measured from the leader.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Envelope {
    pub z: f64,
    pub half_width: f64,
    pub front: f64,
    pub rear: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Travel {
    IntoCity,
    OutOfCity,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Crossing {
    /// Worst signed margins for the whole straight corridor in the given pose
    /// or angular interval. The barrier switch is reported separately.
    pub side_m: f64,
    pub leaf_m: f64,
    pub overhead_m: f64,
    pub barrier_active: bool,
    /// World X occupied at some point in a complete open/close cycle, at
    /// the specified Z band. Includes the independent host barrier.
    pub sweep_x: [f64; 2],
    /// Leading reference at first contact and last release, in travel order.
    /// Strictly beyond the second value the *rear* is clear too.
    pub leader_x: [f64; 2],
    direction: f64,
    load: Envelope,
}

impl Crossing {
    /// A snapshot of geometry. This is deliberately separate from a decision
    /// to begin a journey, the timetable and the host's active barrier.
    pub fn fits_pose(&self) -> bool {
        self.side_m > 0.0 && self.leaf_m > 0.0 && self.overhead_m > 0.0
    }

    pub fn tail_clear(&self, leader_x: f64) -> bool {
        leader_x.is_finite() && (leader_x - self.leader_x[1]) * self.direction > 0.0
    }

    /// A stop, or the whole retreat back from it, before entering the swing.
    pub fn before_swing(&self, leader_x: f64) -> bool {
        leader_x.is_finite() && (leader_x - self.leader_x[0]) * self.direction < 0.0
    }

    pub fn footprint(&self, from: f64, to: f64) -> Result<Rect, WallFault> {
        if !from.is_finite() || !to.is_finite() {
            return Err(WallFault::InvalidMotion);
        }
        let load = self.load;
        let (lo, hi) = if self.direction > 0.0 {
            (load.rear, load.front)
        } else {
            (load.front, load.rear)
        };
        let r = Rect {
            min: [from.min(to) - lo, load.z - load.half_width],
            max: [from.max(to) + hi, load.z + load.half_width],
        };
        r.valid().then_some(r).ok_or(WallFault::InvalidMotion)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GateFit {
    pub gate: Gate,
    pub support: SupportId,
    pub datum_y: f32,
    pub store: Option<SolidFit>,
    pub barrier: Option<Barrier>,
    pub opening: Option<Opening>,
    pub blocked_by: Option<Part>,
}

impl GateFit {
    /// No time integration. Compare an actual snapshot with the full swept
    /// reserve as two different measurements. This is a gate-local query,
    /// never a replacement for the host's route or body solver.
    pub fn crossing(
        &self,
        load: Envelope,
        travel: Travel,
        drive: Drive,
    ) -> Result<Crossing, WallFault> {
        self.sweep(load, travel, drive, drive)
    }

    /// Conservative clearance throughout a monotone stroke of the leaves
    /// and beam. Split at reversals and barrier changes. No speed, arrival
    /// time or entitlement to enter is inferred from this measurement.
    pub fn sweep(
        &self,
        load: Envelope,
        travel: Travel,
        start: Drive,
        end: Drive,
    ) -> Result<Crossing, WallFault> {
        let Some((gate, opening)) = self.barrier.zip(self.opening) else {
            return Err(WallFault::InvalidGate(self.gate));
        };
        if !load.z.is_finite()
            || ![load.half_width, load.front, load.rear, load.height]
                .into_iter()
                .all(|n| n.is_finite() && n > 0.0)
            || !start.valid()
            || !end.valid()
        {
            return Err(WallFault::InvalidMotion);
        }
        let left = load.z - load.half_width;
        let right = load.z + load.half_width;
        if ![left, right, load.front, load.rear, load.height]
            .into_iter()
            .all(|v| (v as f32).is_finite())
            || left as f32 >= right as f32
        {
            return Err(WallFault::InvalidMotion);
        }
        let side_m = (left - opening.strip.min[1]).min(opening.strip.max[1] - right);
        let hinge = (left - gate.z[0] as f64).min(gate.z[1] as f64 - right);
        let low = start.openness.min(end.openness) * FRAC_PI_2;
        let high = start.openness.max(end.openness) * FRAC_PI_2;
        let leaf_m = hinge - gate.reach(low, high);
        let head = if let Some(bar) = gate.bar {
            opening
                .headroom_m
                .min(bar.center_y(start.bar_lift.min(end.bar_lift)) - gate.bottom_y as f64 - 0.24)
        } else {
            opening.headroom_m
        };

        // Intersect the circumscribed sweep with the travel band in Z.
        // On the outside the 0.52 m barrier covers even the iron straps.
        let r = gate.radius();
        let reach = (r * r - hinge.max(0.0).powi(2)).max(0.0).sqrt();
        let inner = reach.max(if gate.bar.is_some() {
            0.58 + 0.31
        } else {
            0.52
        });
        let x = gate.x as f64;
        let sign = gate.inward as f64;
        let a = x - sign * 0.52;
        let b = x + sign * inner;
        let (enter, leave, direction) = match travel {
            Travel::IntoCity => (a, b, sign),
            Travel::OutOfCity => (b, a, -sign),
        };
        Ok(Crossing {
            side_m,
            leaf_m,
            overhead_m: head - load.height,
            barrier_active: start.active || end.active,
            sweep_x: [a.min(b), a.max(b)],
            leader_x: [
                enter - direction * load.front,
                leave + direction * load.rear,
            ],
            direction,
            load,
        })
    }
}
