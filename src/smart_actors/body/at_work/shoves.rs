//! Whoever plays against the player at the long board of the Hungry Ox stands at the side of it, by the line, and
//! has the left hand on the coin: they look down the board, draw the coin back, and send it off to their right.
//! When that is so the board says (`src/evening/shove.rs`), so that the hand and the coin are one.

use super::*;

/// How far they draw the coin back before they send it off.
pub(crate) const DRAWN_M: f32 = 0.10;
/// How far to the left of them a coin lies that is at the line.
const LINE_M: f32 = 0.306;

/// What their hand does.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shoving {
    /// How far it is behind the line, or beyond it when it is less than nothing.
    pub back: f32,
    /// How high it is over the coin.
    pub lifted: f32,
    /// How much they look down the board, and not at their hand.
    pub looks: f32,
}

impl Default for Shoving {
    fn default() -> Self {
        Self {
            back: 0.0,
            lifted: 1.0,
            looks: 1.0,
        }
    }
}

impl Shoving {
    pub(crate) fn is_there(&self) -> bool {
        self.lifted < 0.08
    }
}

pub(super) fn hand_it_out(shoving: Res<Shoving>, mut workers: Query<&mut Worker>) {
    for mut worker in &mut workers {
        if worker.place.craft == Craft::Shove && shoving.is_there() && worker.shoves != *shoving {
            worker.shoves = *shoving;
        }
    }
}

pub(super) const AT_THE_LINE: Shoving = Shoving {
    back: 0.02,
    lifted: 0.0,
    looks: 0.0,
};

pub(super) fn moment(Work { ahead, up, .. }: Work, now: Shoving, t: f32) -> Moment {
    let Shoving {
        back,
        lifted,
        looks,
    } = now;
    // The weight goes with the coin.
    let sways = 0.30 * (0.02 - back) + 0.004 * (1.1 * t).sin();
    Moment {
        tools: [NOTHING; 2],
        hands: [
            Hold::Flat {
                at: vec3(-LINE_M - back, up + 0.003 + lifted, -ahead),
                up: Vec3::Y,
                fingers: vec3(0.62, 0.0, -0.78),
            },
            // The other one leans on the rail.
            Hold::Flat {
                at: vec3(0.235, up + 0.018, -0.262),
                up: Vec3::Y,
                fingers: vec3(-0.42, 0.0, -0.90),
            },
        ],
        elbows: [vec3(1.0, -0.15, 0.35), vec3(1.0, -0.5, 0.4)],
        stands: moved(stance(Craft::Shove), [sways, -0.012, 0.0]),
        lean: 0.40,
        twist: 0.16 - 0.34 * looks,
        head: 0.46 - 0.22 * looks,
        look: 0.34 - 1.28 * looks,
    }
}
