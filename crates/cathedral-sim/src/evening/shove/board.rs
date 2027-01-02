//! The long board of the games room and how a coin glides along it. Nothing here knows who plays.
//!
//! It is the board that is drawn there (`long_board` in `scripts/hungry_ox/rooms/the_games.py`), with its
//! nine beds, its waxed middle and what has been spilt on it. `x` is along the board from its middle, towards
//! whoever shoves, and `z` across it, to the left of them. All is in metres.
//!
//! The same stroke gives the same glide: the game draws [`Glide::of`] the same [`Stroke`] as is scored here.

use serde::{Deserialize, Serialize};

use crate::{
    math::Vec3,
    round::ox_room::HOUSE,
};

/// The middle of the board, along the front of the house and into it, and how high its top is over the floor
/// of the room.
const MIDDLE: [f64; 2] = [2.80, 15.50];
pub const TOP_M: f64 = 0.865;
/// How far the floor of the room lies over that of the street.
const FLOOR_M: f64 = 0.12;
/// Half of its breadth. What slides over the edge lies in the gutter.
pub const HALF_M: f64 = 0.23;
/// Where its far end is, and the middle of the gutters round it.
pub const END_X: f64 = -1.865;
const GUTTER_X: f64 = -1.905;
const GUTTER_Z: f64 = 0.278;
/// The farthest of the ten cuts over it, and how far it is from one to the next. There is a bed between each two.
pub const FAR_LINE_X: f64 = -1.735;
pub const BED_M: f64 = 0.125;
pub const BEDS: u8 = 9;
/// The cut that one shoves from, and where the middle of the coin is then.
pub const LINE_X: f64 = 1.555;
pub const START_X: f64 = LINE_X + RADIUS_M + 0.002;
/// The coin that one shoves with is large, and worn smooth.
pub const RADIUS_M: f64 = 0.019;

/// How much a coin loses of its speed on the waxed middle, in a second.
const SLOWS: f64 = 1.15;
/// A step of the glide.
pub const STEP_S: f64 = 1.0 / 240.0;
/// Nothing glides for longer.
const MOST_STEPS: usize = 1200;
/// So much of their speed two coins keep that meet.
const BOUNCE: f64 = 0.86;

/// What lies on the wood and holds a coin: where, how far about, and how much slower it is there. The first are
/// rings of ale, and the others tallow from the lamp.
const SPILT: [([f64; 2], f64, f64); 9] = [
    ([0.84, 0.17], 0.045, 0.9),
    ([0.20, -0.17], 0.043, 0.9),
    ([-0.72, 0.17], 0.046, 0.9),
    ([-0.69, 0.14], 0.046, 0.9),
    ([1.38, -0.17], 0.043, 0.9),
    ([-0.23, 0.05], 0.022, 2.2),
    ([-0.89, 0.13], 0.026, 2.2),
    ([0.45, -0.10], 0.024, 2.2),
    ([0.47, -0.13], 0.020, 2.2),
];

/// How a coin is sent off, and what lies in its way.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    /// In metres a second.
    pub speed: f64,
    /// Which way, to the left of straight on.
    pub way: f64,
    /// The coin that lies there.
    pub other: Option<[f64; 2]>,
    /// How the wood is tonight, near 1. Ede Rook waxes it every week.
    pub wood: f64,
}

/// Where a coin is, and whether it has gone over the edge.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lies {
    pub at: [f64; 2],
    pub over: bool,
}

/// A stroke from the line until all lies still.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Glide {
    /// The coin that is shoved and the other one, a [`STEP_S`] at a time.
    pub steps: Vec<[Option<Lies>; 2]>,
    /// The steps at which the two meet.
    pub meets: Vec<usize>,
}

#[derive(Clone, Copy)]
struct Coin {
    at: [f64; 2],
    speed: [f64; 2],
    over: bool,
}

impl Coin {
    fn lies(self) -> Lies {
        Lies {
            at: self.at,
            over: self.over,
        }
    }

    fn glides(&self) -> bool {
        !self.over && self.speed != [0.0; 2]
    }

    fn step(&mut self, wood: f64) {
        if !self.glides() {
            return;
        }
        let speed = self.speed[0].hypot(self.speed[1]);
        let left = speed - slows(self.at, wood) * STEP_S;
        if left <= 0.0 {
            self.speed = [0.0; 2];
            return;
        }
        for (at, speed_) in self.at.iter_mut().zip(&mut self.speed) {
            *speed_ *= left / speed;
            *at += *speed_ * STEP_S;
        }
        let [x, z] = self.at;
        if x < END_X {
            (self.at, self.over) = ([GUTTER_X, z], true);
        } else if z.abs() > HALF_M {
            (self.at, self.over) = ([x, GUTTER_Z.copysign(z)], true);
        }
    }
}

/// How much a coin loses of its speed there in a second. The middle is waxed by all the coins that have gone
/// there, and nobody's hand keeps to the edges.
fn slows([x, z]: [f64; 2], wood: f64) -> f64 {
    let edge = ((z.abs() - 0.09) / 0.12).clamp(0.0, 1.0);
    let edge = 0.22 * edge * edge * (3.0 - 2.0 * edge);
    let grain = 0.05 * (7.3 * x + 1.1).sin() + 0.03 * (19.0 * x + 31.0 * z).sin();
    let spilt: f64 = SPILT
        .iter()
        .filter(|([a, b], about, _)| (x - a).hypot(z - b) < about + 0.5 * RADIUS_M)
        .map(|(.., holds)| holds)
        .fold(0.0, |most, holds| holds.max(most));
    SLOWS * wood * (1.0 + edge + grain + spilt)
}

impl Glide {
    pub fn of(stroke: &Stroke) -> Self {
        let (sin, cos) = stroke.way.sin_cos();
        let mut coin = Coin {
            at: [START_X, 0.0],
            speed: [-stroke.speed * cos, stroke.speed * sin],
            over: false,
        };
        let mut other = stroke.other.map(|at| Coin {
            at,
            speed: [0.0; 2],
            over: false,
        });
        let mut glide = Self::default();
        for step in 0..MOST_STEPS {
            let other_lies = other.map(Coin::lies);
            glide.steps.push([Some(coin.lies()), other_lies]);
            if !coin.glides() && !other.is_some_and(|other| other.glides()) {
                break;
            }
            coin.step(stroke.wood);
            if let Some(other) = &mut other {
                other.step(stroke.wood);
                if meet(&mut coin, other) {
                    glide.meets.push(step + 1);
                }
            }
        }
        glide
    }

    /// Where both are so long after the coin has left the line.
    pub fn at(&self, seconds: f64) -> [Option<Lies>; 2] {
        let last = self.steps.len().saturating_sub(1);
        let step = ((seconds / STEP_S).max(0.0) as usize).min(last);
        self.steps.get(step).copied().unwrap_or_default()
    }

    pub fn seconds(&self) -> f64 {
        self.steps.len().saturating_sub(1) as f64 * STEP_S
    }

    /// Where both are in the end.
    pub fn ends(&self) -> [Option<Lies>; 2] {
        self.steps.last().copied().unwrap_or_default()
    }
}

/// Two coins that touch push each other away.
fn meet(a: &mut Coin, b: &mut Coin) -> bool {
    if a.over || b.over {
        return false;
    }
    let way = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
    let far = way[0].hypot(way[1]);
    if far >= 2.0 * RADIUS_M || far < 1e-9 {
        return false;
    }
    let way = way.map(|d| d / far);
    let nears = (a.speed[0] - b.speed[0]) * way[0] + (a.speed[1] - b.speed[1]) * way[1];
    if nears <= 0.0 {
        return false;
    }
    let push = 0.5 * (1.0 + BOUNCE) * nears;
    for k in 0..2 {
        a.speed[k] -= push * way[k];
        b.speed[k] += push * way[k];
        // And neither lies on the other.
        b.at[k] += (2.0 * RADIUS_M - far) * way[k];
    }
    true
}

/// What a coin that lies still is worth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Worth {
    /// It has not come to the beds.
    Short,
    /// The nearest bed is 1 and the farthest 9.
    Bed(u8),
    OnALine,
    /// Behind the last bed, or in the gutter.
    Over,
}

pub fn worth(coin: Lies) -> Worth {
    let beyond = (FAR_LINE_X + BED_M * f64::from(BEDS) - coin.at[0]) / BED_M;
    // A hair's breadth is on nobody's line.
    let touches = (RADIUS_M - 0.0012) / BED_M;
    if coin.over || beyond > f64::from(BEDS) + touches {
        Worth::Over
    } else if beyond < -touches {
        Worth::Short
    } else if (beyond - beyond.round()).abs() < touches {
        Worth::OnALine
    } else {
        Worth::Bed(beyond.ceil() as u8)
    }
}

/// The middle of a bed.
pub fn middle_of(bed: u8) -> f64 {
    FAR_LINE_X + BED_M * (f64::from(BEDS - bed.clamp(1, BEDS)) + 0.5)
}

/// How fast a coin has to leave the line to lie still at `x`, if it goes that way and nothing is before it.
pub fn speed_to(x: f64, way: f64, wood: f64) -> f64 {
    let (mut slow, mut fast) = (0.2, 4.0);
    for _ in 0..22 {
        let speed = 0.5 * (slow + fast);
        let stroke = Stroke {
            speed,
            way,
            other: None,
            wood,
        };
        let [Some(end), _] = Glide::of(&stroke).ends() else {
            break;
        };
        if end.over || end.at[0] < x {
            fast = speed;
        } else {
            slow = speed;
        }
    }
    0.5 * (slow + fast)
}

/// The hand has so many strengths.
pub const STRENGTHS: u8 = 48;

/// How fast the coin leaves the line with a strength. Each goes some four centimetres further than the one before
/// it, a third of a bed.
pub fn speed_of(strength: u8) -> f64 {
    let far = 1.70 + 0.042 * f64::from(strength.min(STRENGTHS - 1));
    (2.0 * SLOWS * far).sqrt()
}

/// How far behind the line the hand draws the coin back for it.
pub fn drawn_back_m(strength: u8) -> f64 {
    0.030 + 0.0028 * f64::from(strength.min(STRENGTHS - 1))
}

/// A place on the board in the city, as the plan of the level one has it. Its height is that of the wood.
pub fn in_the_city([x, z]: [f64; 2]) -> Vec3 {
    let [corner, along, into] = HOUSE;
    let (u, v) = (MIDDLE[0] + x, MIDDLE[1] + z);
    Vec3::new(
        corner[0] + along[0] * u + into[0] * v,
        FLOOR_M + TOP_M,
        corner[1] + along[1] * u + into[1] * v,
    )
}

/// A place in the city as the board has it.
pub fn on_the_board(at: Vec3) -> [f64; 2] {
    let [corner, along, into] = HOUSE;
    let (x, z) = (at.x - corner[0], at.z - corner[1]);
    [
        x * along[0] + z * along[1] - MIDDLE[0],
        x * into[0] + z * into[1] - MIDDLE[1],
    ]
}

/// Which way a body looks, as the board has it.
fn looks([x, z]: [f64; 2]) -> [f64; 2] {
    let [_, along, into] = HOUSE;
    [x * along[0] + z * along[1], x * into[0] + z * into[1]]
}

/// Whoever shoves looks at the beds, and the coin goes to where their look crosses this line over the middle
/// of them.
const LOOKS_AT_X: f64 = FAR_LINE_X + 0.5 * BED_M * BEDS as f64;
/// Where the head of the board is, and how near it one stands to have a hand on the coin.
const HEAD_X: f64 = 1.975;
const AT_THE_HEAD_M: f64 = 1.05;
const BESIDE_IT_M: f64 = 0.62;

/// How far somebody is from where one stands to shove.
pub fn from_the_head(at: Vec3) -> f64 {
    let [x, z] = on_the_board(at);
    (x - HEAD_X - 0.35).hypot(z)
}

/// Whether somebody stands at the head of the board and looks along it.
pub fn is_at_the_head(at: Vec3, yaw: f64) -> bool {
    let [x, z] = on_the_board(at);
    let [along, across] = looks([-yaw.sin(), -yaw.cos()]);
    (HEAD_X..HEAD_X + AT_THE_HEAD_M).contains(&x)
        && z.abs() < BESIDE_IT_M
        && -along > across.abs() * 1.2
}

/// Which way the coin has to go from the line to where somebody at `at` looks, to the left of straight on.
pub fn aim(at: Vec3, yaw: f64) -> f64 {
    let [x, z] = on_the_board(at);
    let [along, across] = looks([-yaw.sin(), -yaw.cos()]);
    let far = (LOOKS_AT_X - x) / along.min(-0.1);
    (z + far * across).atan2(START_X - LOOKS_AT_X)
}
