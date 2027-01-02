//! The other ravens. They wheel over their tower until the sleeper has seen them, and then lead
//! off over the roofs, faster and faster, round to the front of the cathedral. By night a bird
//! flies at a lit window, and the rose is the largest one in the city. They fly into it one
//! after the other and fall dead on the square. Whoever follows them to the end does so too.

use super::flight::{Raven, Wish};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

pub(super) const BIRDS: usize = 9;
/// Seconds until they leave the rail.
const SITS_S: f32 = 7.0;
/// They wheel over the square before whoever still sits there: the radius of the ring, how far
/// out the first of it is, how high over the floor of the cathedral, and how often.
const RING_M: f32 = 24.0;
const OUT_M: f32 = 30.0;
const RING_Y: f32 = 57.0;
const ROUNDS: u32 = 1;
/// In m/s, as they leave and as they meet the glass.
const SLOW: f32 = 13.0;
const FAST: f32 = 16.5;
/// They wait for a bird that is behind them, unless it is as far behind as this.
const LOST_M: f32 = 110.0;
/// From one bird to the next as they come at the glass, in metres.
const STRUNG_M: f32 = 9.5;
/// A dead bird weighs little.
pub(super) const FALLS: f32 = 7.5;

/// Where they fly, as x and z and how high. Over the town that is over the street below, and
/// over the cathedral over its floor. The tower comes before the first and the rose after the last.
const WAY: [(f32, f32, f32); 10] = [
    (20.0, 150.0, 34.0),
    (-6.0, 222.0, 25.0),
    (-88.0, 232.0, 22.0),
    (-152.0, 170.0, 21.0),
    (-150.0, 78.0, 23.0),
    (-84.0, 22.0, 32.0),
    (0.0, 30.0, CHURCH + 65.0),
    (88.0, 74.0, 34.0),
    (112.0, 170.0, 28.0),
    (66.0, 254.0, 42.0),
];
/// Added to the height where it is over the floor of the cathedral.
const CHURCH: f32 = 1000.0;
/// The last turn ends here, straight before the rose, and above it.
const BEFORE: Vec3 = vec3(0.0, 52.0, 272.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Bird {
    Sits,
    /// Where it is, and how it moves.
    Flies(Vec3, Vec3),
    /// Seconds since the glass, and how it turns over as it falls.
    Falls(Vec3, Vec3, f32),
    Lies(Vec3),
}

/// What happened among them in a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Heard {
    /// The wings of the first as it takes off.
    Leaves(Vec3),
    Glass(Vec3),
    Ground(Vec3),
}

#[derive(Clone, Debug)]
pub(super) struct Flock {
    /// Points every two metres or so, and how far each is along the way.
    line: Vec<Vec3>,
    far: Vec<f32>,
    /// How far the first of them has come, and how long they have been about.
    gone: f32,
    pace: f32,
    time: f32,
    seats: [Vec3; BIRDS],
    pub birds: [Bird; BIRDS],
    rose: Vec3,
}

/// Evenly over a disc of this radius.
fn scattered(i: usize, radius: f32) -> Vec2 {
    let share = ((i as f32 + 0.5) / BIRDS as f32).sqrt();
    Vec2::from_angle(i as f32 * 2.399_963) * radius * share
}

/// Through all the points, and straight on at both ends.
fn through(points: &[Vec3]) -> Vec<Vec3> {
    let mut line = Vec::new();
    for i in 0..points.len() - 1 {
        let (a, b) = (points[i], points[i + 1]);
        let before = if i == 0 { a * 2.0 - b } else { points[i - 1] };
        let after = points.get(i + 2).copied().unwrap_or(b * 2.0 - a);
        // Centripetal, so that it has no loops where the points lie unevenly.
        let knot = |p: Vec3, q: Vec3| p.distance(q).sqrt().max(1e-3);
        let (da, db, dc) = (knot(before, a), knot(a, b), knot(b, after));
        let leave = ((a - before) / da - (b - before) / (da + db) + (b - a) / db) * db;
        let reach = ((b - a) / db - (after - a) / (db + dc) + (after - b) / dc) * db;
        let steps = (a.distance(b) / 2.0).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            line.push(
                a * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + leave * (t3 - 2.0 * t2 + t)
                    + b * (3.0 * t2 - 2.0 * t3)
                    + reach * (t3 - t2),
            );
        }
    }
    line.extend(points.last());
    line
}

impl Flock {
    /// From these seats on the rail of the tower to the glass at `rose`. `church` is the height of the cathedral's floor, and `ground` that of a street.
    pub fn new(
        seats: [Vec3; BIRDS],
        rose: Vec3,
        church: f32,
        ground: impl Fn(Vec2) -> f32,
    ) -> Self {
        let start = seats[0];
        let middle = start + vec3(-RING_M, 0.0, OUT_M);
        let mut points = vec![start];
        for k in 0..=8 * ROUNDS {
            let out = Vec2::from_angle(k as f32 * TAU / 8.0) * RING_M;
            let up = RING_Y + 1.5 * (k as f32 * 1.3).sin();
            points.push(vec3(middle.x + out.x, church + up, middle.z + out.y));
        }
        for (x, z, over) in WAY {
            let y = if over >= CHURCH {
                church + over - CHURCH
            } else {
                // The roofs on a slope reach higher than the street in the middle of them.
                let around = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
                let streets = around.map(|way| ground(vec2(x, z) + way * 25.0));
                over + streets.into_iter().reduce(f32::max).unwrap()
            };
            points.push(vec3(x, y, z));
        }
        points.push(BEFORE + Vec3::Y * church);
        for share in [0.3, 0.6, 1.0] {
            points.push((BEFORE + Vec3::Y * church).lerp(rose, share));
        }
        let line = through(&points);
        let mut far = vec![0.0];
        for pair in line.windows(2) {
            far.push(far.last().unwrap() + pair[0].distance(pair[1]));
        }
        Self {
            line,
            far,
            gone: 0.0,
            pace: 4.0,
            time: 0.0,
            seats,
            birds: [Bird::Sits; BIRDS],
            rose,
        }
    }

    /// Where this one sat before they left.
    pub fn seat(&self, n: usize) -> Vec3 {
        self.seats[n]
    }

    /// How far the first of them has flown.
    pub fn has_left(&self) -> f32 {
        self.gone
    }

    pub fn length(&self) -> f32 {
        *self.far.last().unwrap()
    }

    /// The place so far along the way, and the way on from there.
    pub fn along(&self, far: f32) -> (Vec3, Vec3) {
        let last = self.line.len() - 1;
        let i = self
            .far
            .partition_point(|&there| there <= far)
            .clamp(1, last);
        let (a, b) = (self.line[i - 1], self.line[i]);
        let share = (far - self.far[i - 1]) / (self.far[i] - self.far[i - 1]).max(1e-4);
        // The way turns evenly from point to point, or those who fly beside it would jump.
        let on = |i: usize| self.line[(i + 1).min(last)] - self.line[i.saturating_sub(1)];
        let way = on(i - 1).normalize_or(Vec3::Z);
        let way = way.lerp(on(i).normalize_or(Vec3::Z), share.clamp(0.0, 1.0));
        (a + (b - a) * share, way.normalize_or(Vec3::Z))
    }

    /// How far into the last, straight part of the way a bird is, from 0 to 1.
    fn closes(&self, far: f32) -> f32 {
        let left = self.length() - far;
        (1.0 - (left - 30.0) / 160.0).clamp(0.0, 1.0)
    }

    /// How far bird number `n` is behind the first. They leave the rail one after another, and
    /// string out again before the glass.
    fn lags(&self, n: f32) -> f32 {
        n * (4.2 + self.closes(self.gone) * (STRUNG_M - 4.2))
    }

    /// How far along the way the last of them is.
    pub fn tail(&self) -> f32 {
        self.gone - self.lags(BIRDS as f32 - 1.0)
    }

    /// How hard this one turns where it is now, in m/s², to the left.
    pub fn turns(&self, n: usize) -> f32 {
        let far = self.gone - self.lags(n as f32);
        let [before, after] = [-6.0, 6.0].map(|on| self.along(far + on).1.xz());
        let bend = after.angle_to(before);
        if bend.is_finite() {
            bend / 12.0 * self.pace * self.pace
        } else {
            0.0
        }
    }

    /// Whether the rose has been flown into by all of them.
    pub fn is_over(&self) -> bool {
        let dead = |bird: &Bird| matches!(bird, Bird::Falls(..) | Bird::Lies(_));
        self.birds.iter().all(dead)
    }

    /// One step on. `sleeper` is where the sleeper's own raven is, and `ground` how high
    /// that is which lies under a place.
    pub fn step(
        &mut self,
        dt: f32,
        sleeper: Vec3,
        ground: impl Fn(Vec3) -> f32,
        mut heard: impl FnMut(Heard),
    ) {
        self.time += dt;
        if self.time < SITS_S {
            return;
        }
        if self.gone == 0.0 {
            heard(Heard::Leaves(self.seats[0]));
        }
        let share = (self.gone / self.length()).min(1.0);
        let own = SLOW + (FAST - SLOW) * share * share;
        // A climb costs them too.
        let own = own * (1.0 - 0.75 * self.along(self.gone).1.y.max(0.0));
        // A bird that nearly keeps up is waited for. One that does something else is not.
        let (last, way) = self.along(self.tail());
        let behind = (last - sleeper).dot(way);
        let waits = if last.distance(sleeper) < LOST_M && behind > 0.0 {
            1.0 - 0.55 * ((behind - 10.0) / 35.0).clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.pace += (own * waits - self.pace) * (dt / 0.8).min(1.0);
        self.gone += self.pace * dt;

        for i in 0..BIRDS {
            self.birds[i] = match self.birds[i] {
                Bird::Lies(at) => Bird::Lies(at),
                Bird::Falls(at, way, turned) => {
                    let way = way - Vec3::Y * FALLS * dt;
                    let at = at + way * dt;
                    let floor = ground(at);
                    if at.y <= floor + 0.06 {
                        heard(Heard::Ground(at));
                        Bird::Lies(at.with_y(floor))
                    } else {
                        Bird::Falls(at, way, turned + dt)
                    }
                }
                before => self.flown(i, before, dt, &mut heard),
            };
        }
    }

    fn flown(&self, i: usize, before: Bird, dt: f32, heard: &mut impl FnMut(Heard)) -> Bird {
        let n = i as f32;
        let far = self.gone - self.lags(n);
        if far <= 0.0 {
            return Bird::Sits;
        }
        let closes = self.closes(self.gone);
        let (at, way) = self.along(far);
        let across = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = across.cross(way);
        // From its seat into a loose cloud that never stands still in itself.
        let loose = ((far - 4.0) / 45.0).clamp(0.0, 1.0);
        let swirl = self.time * (0.34 + 0.05 * n) + n * 2.1;
        let out = scattered(i, 5.5) + vec2(swirl.sin(), (swirl * 1.37).cos()) * 1.4;
        let own = across * out.x + up * out.y * 0.6;
        let aim = scattered(i, 4.6);
        let glass = self.rose + vec3(aim.x, aim.y, 0.0);
        let seat = self.seats[i] - self.seats[0];
        let place = at
            + seat * (1.0 - loose)
            + (own * loose).lerp((glass - self.rose) * loose, closes * closes);
        if far >= self.length() - 0.3 || place.z <= self.rose.z && closes >= 1.0 {
            heard(Heard::Glass(glass));
            let aside = (n * 1.9).sin() * 0.8;
            return Bird::Falls(glass, vec3(aside, 0.6, 2.1 + 0.25 * (n * 2.7).sin()), 0.0);
        }
        let moves = match before {
            Bird::Flies(then, _) if dt > 0.0 => (place - then) / dt,
            _ => way * self.pace,
        };
        Bird::Flies(place, moves)
    }
}

/// How somebody who knows the way would fly: after this place, and no faster than needed.
pub(super) fn after(bird: &Raven, goal: Vec3, dt: f32) -> Wish {
    let to = goal - bird.at;
    let flat = to.xz().length().max(0.1);
    let yaw = (-to.x).atan2(-to.z);
    let aside = (yaw - bird.yaw + PI).rem_euclid(TAU) - PI;
    // No steeper than its wings have the strength for.
    let most = ((bird.speed - 5.0) * 0.09).clamp(0.08, 0.5);
    // And it draws up out of a dive before it is down.
    let least = -1.4 + 1.1 * ((bird.speed - 14.0) / 6.0).clamp(0.0, 1.0);
    let sinks = bird.velocity().y.min(0.0) * 0.8;
    let pitch = ((to.y - sinks) / flat).atan().clamp(least, most);
    let quick = (dt * 4.0).min(1.0);
    Wish {
        turn: vec2(aside, pitch - bird.pitch) * quick,
        beat: bird.pitch > -0.35 || bird.speed < 12.0,
        brake: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dream::flight::Solid;

    const DT: f32 = 1.0 / 60.0;
    const ROSE: Vec3 = vec3(0.0, 62.5, 78.6);

    struct Empty;
    impl Solid for Empty {
        fn is_solid(&self, _at: Vec3) -> bool {
            false
        }
    }

    fn flock() -> Flock {
        let seats = std::array::from_fn(|i| vec3(28.0 + 1.3 * i as f32, 84.0, 80.95));
        Flock::new(seats, ROSE, 30.0, |_| 12.0)
    }

    /// Without anybody to wait for. How long it takes until they all lie there.
    fn alone(flock: &mut Flock) -> (f32, Vec<Heard>) {
        let mut heard = Vec::new();
        let mut time = 0.0;
        while !flock.birds.iter().all(|bird| matches!(bird, Bird::Lies(_))) {
            flock.step(DT, Vec3::ZERO, |_| 30.0, |what| heard.push(what));
            time += DT;
            assert!(time < 200.0, "they never come to the rose");
        }
        (time, heard)
    }

    #[test]
    fn they_all_die_at_the_rose_one_after_the_other() {
        let mut flock = flock();
        let (time, heard) = alone(&mut flock);
        println!("{time} s, {} m", flock.length());
        assert!((80.0..135.0).contains(&time), "{time}");
        let glass = heard.iter().filter(|h| matches!(h, Heard::Glass(_)));
        assert_eq!(glass.count(), BIRDS);
        for bird in flock.birds {
            let Bird::Lies(at) = bird else { panic!() };
            assert_eq!(at.y, 30.0);
            // On the square, clear of the doors.
            assert!((83.0..90.0).contains(&at.z), "{at}");
        }
    }

    #[test]
    fn they_fly_as_birds_do() {
        let mut flock = flock();
        let mut last = flock.birds;
        for _ in 0..60 * 100 {
            flock.step(DT, Vec3::ZERO, |_| 30.0, |_| ());
            for (now, then) in flock.birds.iter().zip(last) {
                if let (Bird::Flies(a, _), Bird::Flies(b, _)) = (*now, then) {
                    let speed = a.distance(b) / DT;
                    assert!((2.0..27.0).contains(&speed), "{speed} m/s at {a}");
                }
            }
            last = flock.birds;
        }
    }

    /// The whole way at their heels, and into the glass with the last of them gone before.
    #[test]
    fn a_raven_can_follow_them_to_the_end() {
        let mut flock = flock();
        let mut own = Raven::on(vec3(33.0, 84.0, 80.95), PI, 0.0);
        let mut time = 0.0;
        let mut most = 0.0_f32;
        loop {
            flock.step(DT, own.at, |_| 30.0, |_| ());
            time += DT;
            assert!(time < 175.0, "{own:?}");
            if flock.gone < 45.0 {
                continue;
            }
            let goal = flock.along((flock.tail() - 12.0).max(8.0)).0;
            let goal = if flock.is_over() { ROSE } else { goal };
            let gap = own.at.distance(flock.along(flock.tail()).0);
            if flock.gone < flock.length() - 20.0 && flock.gone > 150.0 {
                most = most.max(gap);
            }
            own.step(after(&own, goal, DT), &Empty, DT);
            if own.at.z < ROSE.z + 0.5 && own.at.distance(ROSE) < 6.0 && time > 60.0 {
                break;
            }
        }
        println!("{time} s, never more than {most} m behind");
        assert!(flock.is_over(), "it comes last");
        assert!(most < 80.0, "{most}");
    }
}
