//! How a hand takes a pot, lifts it, and puts it down again, whoever's it is.

use cathedral_sim::evening::drinks::Pot;

/// From the lap to the handle, from the table to the mouth, and to somebody else's pot.
const GRASP_S: f32 = 0.38;
const LIFT_S: f32 = 0.62;
const HOLD_OUT_S: f32 = 0.45;
/// So long it is held out to somebody, and so long one drinks.
const OUT_S: f32 = 0.55;
const DRINKS_S: f32 = 1.15;
const TIP_S: f32 = 0.45;
/// What goes down in that time is seen to, and a pot is never filled slowly.
const SINKS_PER_S: f32 = 1.0;

/// Where a hand and its pot are. All of them go from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Pull {
    /// How much the hand has the pot.
    pub grasp: f32,
    /// From where the pot is otherwise to the lips.
    pub up: f32,
    pub tip: f32,
    /// Held out to somebody.
    pub out: f32,
    /// How many pulls are left in it, as it is seen.
    pub full: f32,
    /// What its owner has done as often as the engine says, and how often here.
    seen: Option<[u32; 2]>,
    /// So many pulls they still have to take, and whether the next is to somebody.
    owed: u32,
    to_somebody: bool,
    /// Since when it is held out, or at the lips.
    since: f32,
}

fn towards(at: f32, to: f32, step: f32) -> f32 {
    if at < to { (at + step).min(to) } else { (at - step).max(to) }
}

impl Pull {
    /// Whether anything of it moves.
    pub(crate) fn is_on(&self) -> bool {
        self.owed > 0 || self.grasp > 0.0 || self.up > 0.0 || self.out > 0.0
    }

    /// A step further on. The first that is heard of somebody's pot is no news, and what they drank
    /// before that they do not drink now.
    pub(crate) fn step(&mut self, pot: &Pot, seconds: f32) {
        let now = [pot.sips, pot.toasts];
        let [sips, toasts] = self.seen.replace(now).unwrap_or(now);
        // After a load they may be fewer.
        self.owed = (self.owed + pot.sips.saturating_sub(sips)).min(2);
        self.to_somebody |= pot.toasts > toasts;

        let left = f32::from(pot.left);
        if self.owed == 0 && self.up <= 0.0 {
            self.to_somebody = false;
        }
        // It sinks while they drink, and a new one is full from the first.
        let seen = (left + self.owed.saturating_sub(u32::from(self.tip >= 1.0)) as f32).min(f32::from(u8::MAX));
        self.full = if self.full < seen { seen } else { towards(self.full, seen, SINKS_PER_S * seconds) };

        if self.owed > 0 {
            self.grasp = towards(self.grasp, 1.0, seconds / GRASP_S);
            if self.grasp < 1.0 {
                return;
            }
            if self.to_somebody {
                self.out = towards(self.out, 1.0, seconds / HOLD_OUT_S);
                if self.out >= 1.0 {
                    self.since += seconds;
                    if self.since >= OUT_S {
                        (self.to_somebody, self.since) = (false, 0.0);
                    }
                }
                return;
            }
            self.up = towards(self.up, 1.0, seconds / LIFT_S);
            self.out = towards(self.out, 0.0, seconds / LIFT_S);
            if self.up >= 1.0 {
                self.tip = towards(self.tip, 1.0, seconds / TIP_S);
            }
            if self.tip >= 1.0 {
                self.since += seconds;
                if self.since >= DRINKS_S {
                    self.since = 0.0;
                    self.owed -= 1;
                }
            }
            return;
        }
        self.since = 0.0;
        self.tip = towards(self.tip, 0.0, seconds / TIP_S);
        if self.tip <= 0.4 {
            self.up = towards(self.up, 0.0, seconds / LIFT_S);
        }
        self.out = towards(self.out, 0.0, seconds / HOLD_OUT_S);
        if self.up <= 0.0 && self.out <= 0.0 {
            self.grasp = towards(self.grasp, 0.0, seconds / GRASP_S);
        }
    }
}
