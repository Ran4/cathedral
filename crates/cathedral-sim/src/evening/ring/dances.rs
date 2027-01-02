//! The steps of the three tunes that people dance to: when each foot comes down, and where.
//!
//! They hold each other by the hand with their faces to the middle, and go to the left. So a step has
//! a length to the left and a length into the ring. It is a function of the time in the tune and of
//! nothing else, and both the simulation and the game ask it: the one moves the bodies, and the other
//! has their feet on the floor.
use std::sync::LazyLock;

use crate::music::Tune;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Foot {
    Left,
    Right,
}

use Foot::{Left, Right};

/// One foot comes down, so many beats into the figure. How far to the left and into the ring is from
/// where the foot was when the figure began.
#[derive(Debug, Clone, Copy)]
struct Step {
    beat: f64,
    foot: Foot,
    side: f64,
    inward: f64,
    /// How high the foot is lifted on the way.
    high: f64,
    stamps: bool,
}

const fn step(beat: f64, foot: Foot, side: f64, inward: f64, high: f64) -> Step {
    Step {
        beat,
        foot,
        side,
        inward,
        high,
        stamps: false,
    }
}

const fn stamp(beat: f64, foot: Foot, side: f64, inward: f64) -> Step {
    Step {
        beat,
        foot,
        side,
        inward,
        high: 0.17,
        stamps: true,
    }
}

/// Steps that belong together and come again.
#[derive(Debug)]
struct Figure {
    bars: usize,
    /// So far to the left the whole figure goes.
    goes: f64,
    /// How much they bob.
    bobs: f64,
    steps: &'static [Step],
}

/// Three steps to the left, with the right foot after, and two stamps where the tune has its two
/// heavy notes.
const OX: Figure = Figure {
    bars: 2,
    goes: 1.2,
    bobs: 0.018,
    steps: &[
        step(0.0, Left, 0.4, 0.0, 0.08),
        step(1.0, Right, 0.4, 0.0, 0.06),
        step(2.0, Left, 0.8, 0.0, 0.08),
        step(3.0, Right, 0.8, 0.0, 0.06),
        step(4.0, Left, 1.2, 0.0, 0.08),
        step(5.0, Right, 1.2, 0.0, 0.06),
        stamp(6.0, Left, 1.2, 0.0),
        stamp(7.0, Right, 1.2, 0.0),
    ],
};

/// Hops to the left and a stamp, into the middle, and out again with two.
const RACE: Figure = Figure {
    bars: 8,
    goes: 2.05,
    bobs: 0.045,
    steps: &[
        step(0.0, Left, 0.55, 0.0, 0.13),
        step(1.0, Right, 0.55, 0.0, 0.11),
        step(2.0, Left, 1.1, 0.0, 0.13),
        step(3.0, Right, 1.1, 0.0, 0.11),
        step(4.0, Left, 1.65, 0.0, 0.13),
        step(5.0, Right, 1.65, 0.0, 0.11),
        step(6.0, Left, 2.05, 0.0, 0.13),
        stamp(7.0, Right, 2.05, 0.0),
        step(8.0, Left, 2.05, 0.3, 0.13),
        step(9.0, Right, 2.05, 0.58, 0.13),
        step(10.0, Left, 2.05, 0.58, 0.13),
        step(11.0, Right, 2.05, 0.58, 0.16),
        step(12.0, Left, 2.05, 0.28, 0.1),
        step(13.0, Right, 2.05, 0.0, 0.1),
        stamp(14.0, Left, 2.05, 0.0),
        stamp(15.0, Right, 2.05, 0.0),
    ],
};

/// The verse, which one of them sings: slowly to the left.
const VERSE: Figure = Figure {
    bars: 4,
    goes: 1.4,
    bobs: 0.012,
    steps: &[
        step(0.0, Left, 0.38, 0.0, 0.05),
        step(1.0, Right, 0.38, 0.0, 0.04),
        step(2.0, Left, 0.76, 0.0, 0.05),
        step(3.0, Right, 0.76, 0.0, 0.04),
        step(4.0, Left, 1.14, 0.0, 0.05),
        step(5.0, Right, 1.14, 0.0, 0.04),
        step(6.0, Left, 1.4, 0.0, 0.05),
        stamp(7.0, Right, 1.4, 0.0),
    ],
};

/// The refrain, which all of them sing: into the middle and out.
const REFRAIN: Figure = Figure {
    bars: 4,
    goes: 0.0,
    bobs: 0.016,
    steps: &[
        step(0.0, Left, 0.0, 0.28, 0.06),
        step(1.0, Right, 0.0, 0.54, 0.06),
        step(2.0, Left, 0.0, 0.54, 0.05),
        step(3.0, Right, 0.0, 0.54, 0.03),
        step(4.0, Left, 0.0, 0.27, 0.05),
        step(5.0, Right, 0.0, 0.0, 0.05),
        step(6.0, Left, 0.0, 0.0, 0.05),
        stamp(7.0, Right, 0.0, 0.0),
    ],
};

/// Before the first verse and after the last refrain: from one foot to the other.
const SWAY: Figure = Figure {
    bars: 2,
    goes: 0.0,
    bobs: 0.01,
    steps: &[
        step(0.0, Left, 0.12, 0.0, 0.03),
        step(1.0, Right, 0.12, 0.0, 0.03),
        step(2.0, Right, 0.0, 0.0, 0.03),
        step(3.0, Left, 0.0, 0.0, 0.03),
    ],
};

/// How the bars lie in time: when the first begins, and then so many at a time of one length. The
/// tunes are in `crates/cathedral-music`, and a test holds these to them.
#[derive(Debug)]
struct Bars {
    from: f64,
    beats: usize,
    runs: &'static [(usize, f64)],
}

const OX_BAR_S: f64 = 8.0 * 60.0 / 208.0;
const RACE_BAR_S: f64 = 6.0 * 60.0 / 384.0;
const WATER_BAR_S: f64 = 6.0 * 60.0 / 246.0;

const OX_BARS: Bars = Bars {
    from: 0.25,
    beats: 4,
    runs: &[
        (8, OX_BAR_S),
        (4, OX_BAR_S / 1.02),
        (4, OX_BAR_S / 1.04),
        (4, OX_BAR_S / 1.08),
        (4, OX_BAR_S / 1.12),
        (4, OX_BAR_S / 1.18),
        (4, OX_BAR_S / 1.24),
    ],
};
const RACE_BARS: Bars = Bars {
    from: 0.25,
    beats: 2,
    runs: &[
        (48, RACE_BAR_S),
        (8, RACE_BAR_S / 1.06),
        (8, RACE_BAR_S / 1.1),
    ],
};
const WATER_BARS: Bars = Bars {
    // One eighth comes before the first bar.
    from: 0.25 + 60.0 / 246.0,
    beats: 2,
    runs: &[(52, WATER_BAR_S)],
};

impl Bars {
    /// When each of them begins, and the last ends.
    fn begin(&self) -> Vec<f64> {
        let mut at = self.from;
        let mut all = vec![at];
        for &(count, long) in self.runs {
            for _ in 0..count {
                at += long;
                all.push(at);
            }
        }
        all
    }
}

/// A foot comes down, in the seconds of the tune and the metres of the whole dance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landing {
    /// When it is lifted for this, and when it comes down.
    pub from: f64,
    pub at: f64,
    pub side: f64,
    pub inward: f64,
    pub high: f64,
    pub stamps: bool,
}

/// Where the middle of the body is when a foot comes down.
#[derive(Debug, Clone, Copy)]
struct Body {
    at: f64,
    place: [f64; 2],
    bobs: f64,
}

/// A whole dance, from the first note to the last.
#[derive(Debug)]
pub struct Dance {
    feet: [Vec<Landing>; 2],
    body: Vec<Body>,
    stamps: Vec<f64>,
}

/// Where somebody is in the dance at a moment. All lengths are from where they stood when it began,
/// to the left and into the ring.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pose {
    pub side: f64,
    pub inward: f64,
    /// How fast they go to the left, in metres a second.
    pub goes: f64,
    /// How much higher the body is than in the last moment before a foot comes down.
    pub up: f64,
    /// The left foot, and the right.
    pub feet: [Sole; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sole {
    pub side: f64,
    pub inward: f64,
    pub up: f64,
}

/// So much of a beat a foot is in the air, and so much for a stamp.
const IN_THE_AIR: f64 = 0.72;
const UP_TO_STAMP: f64 = 0.62;

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Dance {
    fn new(bars: &Bars, figures: impl Iterator<Item = &'static Figure>) -> Self {
        let begin = bars.begin();
        let mut dance = Self {
            feet: [Vec::new(), Vec::new()],
            body: vec![Body {
                at: 0.0,
                place: [0.0; 2],
                bobs: 0.0,
            }],
            stamps: Vec::new(),
        };
        let (mut bar, mut gone) = (0, 0.0);
        for figure in figures {
            for step in figure.steps {
                let beat = step.beat as usize;
                let within = bar + beat / bars.beats;
                let long = (begin[within + 1] - begin[within]) / bars.beats as f64;
                let at = begin[within] + (beat % bars.beats) as f64 * long;
                let air = if step.stamps { UP_TO_STAMP } else { IN_THE_AIR };
                let foot = &mut dance.feet[step.foot as usize];
                let before = foot.last().map_or(0.0, |last: &Landing| last.at);
                foot.push(Landing {
                    from: (at - air * long).max(before),
                    at,
                    side: gone + step.side,
                    inward: step.inward,
                    high: step.high,
                    stamps: step.stamps,
                });
                if step.stamps {
                    dance.stamps.push(at);
                }
                let at_rest = [0.0; 2];
                let feet = [0, 1].map(|foot| {
                    let last = dance.feet[foot].last();
                    last.map_or(at_rest, |last| [last.side, last.inward])
                });
                dance.body.push(Body {
                    at,
                    place: [0, 1].map(|way| (feet[0][way] + feet[1][way]) / 2.0),
                    bobs: figure.bobs,
                });
            }
            bar += figure.bars;
            gone += figure.goes;
        }
        debug_assert_eq!(bar + 1, begin.len());
        dance
    }

    /// When everybody stamps, in the seconds of the tune.
    pub fn stamps(&self) -> &[f64] {
        &self.stamps
    }

    /// When the feet come down, the left or the right.
    pub fn landings(&self, foot: Foot) -> &[Landing] {
        &self.feet[foot as usize]
    }

    /// The middle of the body: where it is and how fast it goes, both ways. Between two steps it goes
    /// on without a jerk, and it stands where both feet do.
    fn body_at(&self, t: f64) -> ([f64; 2], f64) {
        let after = self.body.partition_point(|key| key.at <= t);
        let Some(b) = self.body.get(after) else {
            return (self.body.last().map_or([0.0; 2], |key| key.place), 0.0);
        };
        let Some(before) = after.checked_sub(1) else {
            return ([0.0; 2], 0.0);
        };
        let a = self.body[before];
        let slope = |i: usize, way: usize| {
            let (Some(from), Some(to)) = (i.checked_sub(1), self.body.get(i + 1)) else {
                return 0.0;
            };
            let (from, here) = (self.body[from], self.body[i]);
            let back = (here.place[way] - from.place[way]) / (here.at - from.at);
            let on = (to.place[way] - here.place[way]) / (to.at - here.at);
            // It never goes past where it turns.
            if back * on <= 0.0 {
                0.0
            } else {
                2.0 * back * on / (back + on)
            }
        };
        let long = b.at - a.at;
        let u = (t - a.at) / long;
        let along = |way: usize| {
            let (p, q) = (a.place[way], b.place[way]);
            let (m, n) = (slope(before, way) * long, slope(after, way) * long);
            let at = (2.0 * u * u * u - 3.0 * u * u + 1.0) * p
                + (u * u * u - 2.0 * u * u + u) * m
                + (3.0 * u * u - 2.0 * u * u * u) * q
                + (u * u * u - u * u) * n;
            let goes = (6.0 * u * u - 6.0 * u) * (p - q)
                + (3.0 * u * u - 4.0 * u + 1.0) * m
                + (3.0 * u * u - 2.0 * u) * n;
            (at, goes / long)
        };
        let ((side, goes), (inward, _)) = (along(0), along(1));
        ([side, inward], goes)
    }

    fn sole(&self, foot: usize, t: f64) -> Sole {
        let all = &self.feet[foot];
        let next = all.partition_point(|landing| landing.at <= t);
        let was = next.checked_sub(1).map(|k| all[k]);
        let [side, inward] = was.map_or([0.0; 2], |was| [was.side, was.inward]);
        let Some(to) = all.get(next).filter(|to| t > to.from) else {
            return Sole {
                side,
                inward,
                up: 0.0,
            };
        };
        let u = (t - to.from) / (to.at - to.from);
        let over = smooth(u / 0.9);
        // A stamp goes up slowly and comes down at once.
        let up = if to.stamps {
            smooth(u / 0.7) * (1.0 - smooth((u - 0.74) / 0.26))
        } else {
            (std::f64::consts::PI * u).sin()
        };
        Sole {
            side: side + (to.side - side) * over,
            inward: inward + (to.inward - inward) * over,
            up: to.high * up,
        }
    }

    /// Where somebody is so many seconds after the first note of the tune.
    pub fn at(&self, t: f64) -> Pose {
        let ([side, inward], goes) = self.body_at(t);
        let next = self.body.partition_point(|key| key.at <= t);
        let bob = match (next.checked_sub(1), self.body.get(next)) {
            (Some(was), Some(to)) => {
                let was = self.body[was];
                let u = (t - was.at) / (to.at - was.at);
                to.bobs * (std::f64::consts::PI * u).sin()
            }
            _ => 0.0,
        };
        Pose {
            side,
            inward,
            goes,
            up: bob,
            feet: [0, 1].map(|foot| self.sole(foot, t)),
        }
    }

    /// The stamp that is nearest in time, and how long after it `t` is.
    pub fn nearest_stamp(&self, t: f64) -> Option<(usize, f64)> {
        let all = self.stamps.iter().enumerate();
        all.map(|(k, at)| (k, t - at))
            .min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
    }
}

/// The tunes that are for the feet, and how one dances to each.
pub const TUNES: [Tune; 3] = [
    Tune::TheWaterKnowsOne,
    Tune::TheButchersOx,
    Tune::TheDryRace,
];

static DANCES: LazyLock<[Dance; 3]> = LazyLock::new(|| {
    let again = |figure: &'static Figure, times| std::iter::repeat_n(figure, times);
    let sung = (0..3).flat_map(|_| [&VERSE, &VERSE, &REFRAIN, &REFRAIN]);
    let water = [&SWAY].into_iter().chain(sung).chain([&SWAY]);
    [
        Dance::new(&WATER_BARS, water),
        Dance::new(&OX_BARS, again(&OX, 16)),
        Dance::new(&RACE_BARS, again(&RACE, 8)),
    ]
});

/// How one dances to a tune, if one does.
pub fn of(tune: Tune) -> Option<&'static Dance> {
    let k = TUNES.iter().position(|one| *one == tune)?;
    Some(&DANCES[k])
}
