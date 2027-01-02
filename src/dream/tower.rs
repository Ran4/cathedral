//! The cracked tower. In the dream the west wall of the open storey has come loose from the two
//! beside it and leans out over the square, with the scaffold that stands before it. Five shores
//! hold it. Each has a rope about its foot and a wedge behind it, and hangs by so little that one
//! peck anywhere near it shakes both off. The wall leans a little more for each that goes. When four are gone the last one breaks, the
//! wall tips over its own foot, and the walls beside it follow along the crack.
//!
//! Everything is over the floor of the cathedral, and nothing here knows of the game.

use bevy::{math::vec3, platform::collections::HashMap, prelude::*};

const MIDDLE: Vec3 = vec3(34.0, 0.0, 72.0);
/// The wall turns about the outer edge of its foot, and the scaffold where the beams lie.
const FOOT: Vec3 = vec3(0.0, 31.5, 79.1);
const PLANKS: Vec3 = vec3(0.0, 30.7, 80.75);
/// How far it leans, in degrees, with so many of the shores gone.
const LEANS: [f32; 6] = [1.5, 2.0, 2.7, 3.6, 4.7, 5.6];
/// A wall as thick and as high as this one stands by itself up to here. Beyond it, it falls.
const TIPS: f32 = 0.086;
const LEVER: f32 = 1.28;
const GRAVITY: f32 = 9.8;
/// It comes apart between these two, in radians.
const PARTS: [f32; 2] = [0.20, 0.33];
/// Seconds from the peck, when the rope drops, until the wedge is out.
const WEDGE_S: f32 = 0.45;
/// Until the last shore gives way by itself.
const LAST_S: f32 = 4.0;
/// From one creak of the wall to the next, and a little more or less each time. The first comes
/// soon after the sleeper has opened their eyes.
const CREAKS_S: f32 = 15.0;
const FIRST_S: f32 = CREAKS_S - 5.0;
/// For so long grit runs out of the crack.
const GRIT_S: f32 = 5.0;
/// So near a shore, anywhere along it, a peck is enough, also from a bird that flies by.
const NEAR_M: f32 = 3.8;
const LIFTS: [f32; 5] = [30.6, 36.3, 41.8, 47.4, 52.8];
const RAIL: f32 = 53.9;
/// How high what is left of the tower is, before and after.
const WHOLE: f32 = 43.0;
const SHAFT: f32 = 31.5;

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Stands,
    /// With the west wall, or with the scaffold before it.
    Leans {
        wood: bool,
    },
    /// It falls so many seconds after the wall has begun to come apart.
    Follows(f32),
    Flies {
        velocity: Vec3,
        spin: Vec3,
    },
    Lies,
}

/// A stone, a pole or a board.
#[derive(Clone, Debug)]
pub(super) struct Body {
    rest: (Vec3, Quat),
    half: Vec3,
    state: State,
    pub at: Vec3,
    pub turn: Quat,
    /// How often it has met something on its way down.
    hits: u16,
    /// Whether it has moved since it was last drawn.
    pub moved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Heard {
    /// The rope is off, or the wedge is out.
    Loose(Vec3),
    /// A shore slides off its beam.
    Slips(Vec3),
    /// The wall moves and comes to rest again.
    Groans(Vec3),
    /// Nobody has touched it, and still it gives a little.
    Creaks(Vec3),
    /// The last shore breaks.
    Snaps(Vec3),
    /// The wall comes apart.
    Falls(Vec3),
    /// Something heavy lands, and how hard, in m/s times its size.
    Lands(Vec3, f32),
}

#[derive(Clone, Debug)]
struct Shore {
    perch: Vec3,
    knot: Vec3,
    wedge: Vec3,
    /// Seconds since a raven pecked at it.
    struck: Option<f32>,
    /// The pole, the rope and the wedge.
    bodies: [usize; 3],
}

impl Shore {
    fn is_gone(&self) -> bool {
        self.struck.is_some_and(|since| since >= WEDGE_S)
    }
}

/// What the bill has hold of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tug {
    pub at: Vec3,
    /// How much of it is done, from 0 to 1.
    pub done: f32,
}

pub(super) struct Tower {
    pub bodies: Vec<Body>,
    shores: Vec<Shore>,
    lean: f32,
    tips: f32,
    /// Seconds since the last but one of the shores went, and since the wall began to part.
    alone: Option<f32>,
    parted: Option<f32>,
    /// Seconds that the wall has been still, and how often it has creaked by itself.
    still: f32,
    creaks: usize,
    /// How high the rubble lies, by the metre.
    rubble: HashMap<IVec2, f32>,
}

/// The same for the same number, and even over 0 to 1.
fn chance(n: usize, of: f32) -> f32 {
    ((n as f32 * 12.9898 + of * 78.233).sin() * 43_758.547).rem_euclid(1.0)
}

/// What is over this falls in the end. It follows the crack, from the foot of the west wall up
/// to the far corners.
fn crack(at: Vec3) -> bool {
    at.y > SHAFT + 0.1 + (FOOT.z - at.z).max(0.0) * 0.85
}

/// `at`, when what it belongs to has turned so far about a line along x.
fn leaned(at: Vec3, foot: Vec3, angle: f32) -> Vec3 {
    let foot = foot.with_x(at.x);
    foot + Quat::from_rotation_x(angle) * (at - foot)
}

/// A body at rest: its middle, how it lies, half its size, and whether it is wood.
pub(super) type Rest = (Vec3, Quat, Vec3, bool);

impl Tower {
    /// Of these parts, and these shores: the perch beside each, and its pole, rope and wedge.
    pub fn new(parts: &[Rest], shores: &[(Vec3, [Rest; 3])]) -> Self {
        let own = |n: usize, &(at, turn, half, wood): &Rest| {
            let before = at.z > MIDDLE.z + if wood { 6.9 } else { 5.9 };
            let state = if before && at.y > PLANKS.y {
                State::Leans { wood }
            } else if wood && at.z > 82.0 || crack(at) {
                let far = (78.0 - at.z).max(0.0) * 0.17;
                let low = (47.0 - at.y).max(0.0) * 0.03;
                State::Follows(0.35 + far + low + 0.45 * chance(n, 1.0))
            } else {
                State::Stands
            };
            Body {
                rest: (at, turn),
                half,
                state,
                at,
                turn,
                hits: 0,
                moved: true,
            }
        };
        let mut bodies: Vec<Body> = (0..).zip(parts).map(|(n, part)| own(n, part)).collect();
        let shores = shores.iter().map(|(perch, parts)| {
            let first = bodies.len();
            bodies.extend(parts.iter().map(|&(at, turn, half, _)| Body {
                rest: (at, turn),
                half,
                state: State::Stands,
                at,
                turn,
                hits: 0,
                moved: true,
            }));
            let [_, knot, wedge] = parts.map(|(at, ..)| at);
            Shore {
                perch: *perch,
                knot: knot.with_z(knot.z.max(wedge.z - 0.1)),
                wedge,
                struck: None,
                bodies: [first, first + 1, first + 2],
            }
        });
        let shores = shores.collect();
        let mut tower = Self {
            bodies,
            shores,
            lean: LEANS[0].to_radians(),
            tips: 0.0,
            alone: None,
            parted: None,
            still: FIRST_S,
            creaks: 0,
            rubble: HashMap::default(),
        };
        tower.lean_over();
        tower
    }

    /// Whether this one stands where it is to the end, whatever the raven does.
    pub fn stands(&self, n: usize) -> bool {
        n < self.bodies.len() - 3 * self.shores.len() && self.bodies[n].state == State::Stands
    }

    pub fn has_fallen(&self) -> bool {
        self.parted.is_some()
    }

    /// How many of the shores still hold.
    pub fn shores_left(&self) -> usize {
        self.shores.iter().filter(|shore| !shore.is_gone()).count()
    }

    /// Where a bird can stand beside a shore that still holds, and what it looks at from there.
    pub fn perches(&self) -> impl Iterator<Item = (Vec3, Vec3)> {
        let holds = self.shores.iter().filter(|shore| !shore.is_gone());
        let holds = holds.filter(|_| !self.has_fallen());
        holds.map(|shore| (shore.perch, shore.knot))
    }

    /// A place on the scaffold before the west wall, as it leans now.
    pub fn on_the_scaffold(&self, at: Vec3) -> Vec3 {
        leaned(at, PLANKS, self.lean)
    }

    /// How high it is here, if this is over its walls.
    pub fn top(&self, at: Vec2) -> Option<f32> {
        if (at - MIDDLE.xz()).abs().max_element() > 7.3 {
            return None;
        }
        Some(if self.has_fallen() {
            SHAFT + ((FOOT.z - at.y) * 0.85).clamp(0.0, WHOLE - SHAFT)
        } else {
            WHOLE
        })
    }

    /// Whether the scaffold or one of the beams is here. Its poles stop nobody.
    pub fn is_solid(&self, at: Vec3) -> bool {
        if !(18.0..60.0).contains(&at.y) {
            return false;
        }
        let fallen = self.has_fallen();
        let on_a_beam = |shore: &Shore| {
            let top = shore.perch.y;
            (at.x - shore.perch.x).abs() < 0.24
                && (79.2..86.2).contains(&at.z)
                && (top - 0.3..top).contains(&at.y)
        };
        if !fallen && self.shores.iter().any(on_a_beam) {
            return true;
        }
        let at = if at.z > 78.9 && at.y > PLANKS.y && !fallen {
            leaned(at, PLANKS, -self.lean)
        } else if fallen && crack(at) {
            return false;
        } else {
            at
        };
        let out = (at - MIDDLE).xz().abs().max_element();
        let before = at.z - MIDDLE.z >= out - 0.01;
        if before && at.y < 29.0 {
            return false;
        }
        let rail = if before { [8.74, 9.16] } else { [8.6, 8.9] };
        if (rail[0]..rail[1]).contains(&out) && (RAIL - 0.2..RAIL + 0.11).contains(&at.y) {
            return true;
        }
        let on_boards = |lift: &f32| (lift - 0.3..*lift).contains(&at.y);
        (7.35..9.2).contains(&out) && LIFTS.iter().any(on_boards)
    }

    /// Whether something that falls goes through a bird at this place. What the bird itself
    /// has pulled loose only brushes past it.
    pub fn strikes(&self, at: Vec3) -> bool {
        let of_the_tower = self.bodies.len() - 3 * self.shores.len();
        self.bodies[..of_the_tower].iter().any(|body| {
            matches!(body.state, State::Flies { velocity, .. } if velocity.length() > 3.0)
                && (body.turn.inverse() * (at - body.at))
                    .abs()
                    .cmplt(body.half + 0.22)
                    .all()
        })
    }

    /// Where the thickest of the dust is: what comes down the front, and what lies on the square.
    pub fn dust(&self) -> Option<(Vec3, f32)> {
        let parted = self.parted?;
        let lying = |body: &&Body| body.state == State::Lies && body.at.z > 81.0;
        let (mut sum, mut count) = (Vec3::ZERO, 0.0);
        for body in self.bodies.iter().filter(lying) {
            sum += body.at;
            count += 1.0;
        }
        (count > 0.0).then(|| (sum / count, parted))
    }

    /// The bill strikes. Gives what it has met, which is the nearest shore if one is near.
    pub fn peck(&mut self, eyes: Vec3, look: Vec3) -> Option<Vec3> {
        if self.has_fallen() {
            return None;
        }
        let bodies = &self.bodies;
        let near = |(n, shore): (usize, &Shore)| {
            let pole = &bodies[shore.bodies[0]];
            let along = pole.turn * Vec3::Y * pole.half.y;
            let share = (eyes - pole.at).dot(along) / along.length_squared();
            let at = pole.at + along * share.clamp(-1.0, 1.0);
            let at = [at, shore.wedge]
                .into_iter()
                .min_by(|a, b| a.distance(eyes).total_cmp(&b.distance(eyes)))?;
            let to = at - eyes;
            // What lies behind the bird it does not peck at, unless it all but sits on it.
            let before = to.length() < 1.2 || to.normalize().dot(look) > 0.1;
            let meets = shore.struck.is_none() && to.length() < NEAR_M && before;
            meets.then_some((n, at, to.length()))
        };
        let all = self.shores.iter().enumerate().filter_map(near);
        let (n, at, _) = all.min_by(|a, b| a.2.total_cmp(&b.2))?;
        self.shores[n].struck = Some(0.0);
        Some(at)
    }

    /// What has been pecked at comes off by itself: the rope at once and then the wedge.
    fn come_off(&mut self, dt: f32, heard: &mut impl FnMut(Heard)) {
        for n in 0..self.shores.len() {
            let shore = &mut self.shores[n];
            let (bodies, knot, wedge) = (shore.bodies, shore.knot, shore.wedge);
            let Some(since) = &mut shore.struck else {
                continue;
            };
            let before = *since;
            *since += dt;
            let now = *since;
            if before == 0.0 {
                heard(Heard::Loose(knot));
                self.throw(bodies[1], vec3(0.3, 0.2, 1.4), vec3(1.0, 0.4, 0.6));
            }
            if before < WEDGE_S && now >= WEDGE_S {
                heard(Heard::Loose(wedge));
                self.throw(bodies[2], vec3(1.6, 1.0, 1.2), vec3(3.0, 2.0, 5.0));
                self.lose(bodies[0], &mut *heard);
            }
        }
    }

    /// The foot of a shore slides out over the end of its beam.
    fn lose(&mut self, pole: usize, mut heard: impl FnMut(Heard)) {
        heard(Heard::Slips(self.bodies[pole].at));
        self.throw(pole, vec3(0.25, -0.5, 1.9), vec3(0.55, 0.0, 0.12));
        if self.shores_left() == 1 {
            self.alone = Some(0.0);
        }
        self.still = 0.0;
        self.creaks += 1;
        heard(Heard::Groans(FOOT.with_x(MIDDLE.x) + Vec3::Y * 8.0));
    }

    /// Where grit runs out of the crack, and for how long it has.
    pub fn grit(&self) -> Option<(Vec3, f32)> {
        let runs = self.parted.is_none() && self.creaks > 0 && self.still < GRIT_S;
        let along = 11.0 * (chance(self.creaks, 3.0) - 0.5);
        let at = FOOT + vec3(MIDDLE.x + along, 9.5, 0.6);
        runs.then_some((at, self.still))
    }

    fn throw(&mut self, body: usize, velocity: Vec3, spin: Vec3) {
        let body = &mut self.bodies[body];
        if !matches!(body.state, State::Flies { .. } | State::Lies) {
            body.state = State::Flies { velocity, spin };
        }
    }

    /// Lays what leans where it is now.
    fn lean_over(&mut self) {
        let turn = Quat::from_rotation_x(self.lean);
        for body in &mut self.bodies {
            if let State::Leans { wood } = body.state {
                let foot = if wood { PLANKS } else { FOOT };
                body.at = leaned(body.rest.0, foot, self.lean);
                body.turn = turn * body.rest.1;
                body.moved = true;
            }
        }
    }

    /// One step on. `under` is how high the ground or the roof is here, without the tower.
    pub fn step(&mut self, dt: f32, under: impl Fn(Vec2) -> f32, mut heard: impl FnMut(Heard)) {
        self.come_off(dt, &mut heard);
        if let Some(alone) = &mut self.alone {
            *alone += dt;
            if *alone > LAST_S
                && let Some(last) = self.shores.iter_mut().find(|shore| !shore.is_gone())
            {
                last.struck = Some(f32::INFINITY);
                let [pole, rope, wedge] = last.bodies;
                let at = self.bodies[pole].at;
                heard(Heard::Snaps(at));
                self.throw(pole, vec3(0.5, 0.0, 2.8), vec3(1.6, 0.3, 0.4));
                self.throw(rope, vec3(-0.4, 0.5, 1.5), Vec3::X);
                self.throw(wedge, vec3(-1.5, 1.2, 1.4), vec3(4.0, 1.0, 2.0));
            }
        }
        if let Some(parted) = &mut self.parted {
            *parted += dt;
        }
        self.still += dt;
        let wait = CREAKS_S * (0.75 + 0.6 * chance(self.creaks, 4.0));
        if self.parted.is_none() && self.still > wait {
            self.still = 0.0;
            self.creaks += 1;
            heard(Heard::Creaks(FOOT.with_x(MIDDLE.x) + Vec3::Y * 9.0));
        }
        self.tip(dt, &mut heard);
        self.fall(dt, under, heard);
    }

    /// The wall, for as long as it is one.
    fn tip(&mut self, dt: f32, heard: &mut impl FnMut(Heard)) {
        if self.lean > PARTS[1] {
            return;
        }
        let gone = self.shores.len() - self.shores_left();
        let holds = LEANS[gone.min(5)].to_radians();
        if gone < 5 {
            // In jerks, as stone moves on stone.
            let left = holds - self.lean;
            if left < 1e-4 {
                return;
            }
            self.lean += left * (dt / 0.9).min(1.0);
        } else {
            self.tips += (LEVER * (self.lean.sin() - TIPS) + 0.022).max(0.02) * dt;
            self.lean += self.tips * dt;
        }
        self.lean_over();
        if self.lean <= PARTS[0] {
            return;
        }
        if self.parted.is_none() {
            self.parted = Some(0.0);
            heard(Heard::Falls(FOOT.with_x(MIDDLE.x) + Vec3::Y * 7.0));
        }
        let share = (self.lean - PARTS[0]) / (PARTS[1] - PARTS[0]);
        for (n, body) in self.bodies.iter_mut().enumerate() {
            let State::Leans { wood } = body.state else {
                continue;
            };
            if chance(n, 2.0) > share {
                continue;
            }
            // With the speed that it has, and a little of its own.
            let foot = if wood { PLANKS } else { FOOT };
            let arm = (body.at - foot).with_x(0.0);
            let loose = vec3(chance(n, 3.0), chance(n, 4.0), chance(n, 5.0)) - 0.5;
            let own = if wood { 1.6 } else { 0.55 };
            body.state = State::Flies {
                velocity: Vec3::X.cross(arm) * self.tips + loose * own,
                spin: Vec3::X * self.tips + loose.yzx() * own * 1.3,
            };
        }
    }

    fn fall(&mut self, dt: f32, under: impl Fn(Vec2) -> f32, mut heard: impl FnMut(Heard)) {
        let parted = self.parted;
        for (n, body) in self.bodies.iter_mut().enumerate() {
            if let State::Follows(after) = body.state
                && parted.is_some_and(|parted| parted >= after)
            {
                let loose = vec3(chance(n, 3.0), chance(n, 4.0), chance(n, 5.0)) - 0.5;
                // Out the way that the wall went, and a little in over the open storey.
                let inward = (MIDDLE.x - body.at.x).clamp(-1.0, 1.0) * 0.35;
                body.state = State::Flies {
                    velocity: vec3(inward, 0.0, 1.5) + loose * 1.3,
                    spin: vec3(0.5, 0.0, 0.0) + loose.zxy() * 1.5,
                };
            }
            let State::Flies { velocity, spin } = &mut body.state else {
                continue;
            };
            body.moved = true;
            velocity.y -= GRAVITY * dt;
            let next = body.at + *velocity * dt;
            let cell = next.xz().floor().as_ivec2();
            let heap = |cell: IVec2| self.rubble.get(&cell).copied().unwrap_or(0.0);
            let rubble = heap(cell);
            let floor = under(next.xz()) + rubble;
            let turn = Mat3::from_quat(body.turn);
            let low = (0..3)
                .map(|i| turn.col(i).y.abs() * body.half[i])
                .sum::<f32>();
            if next.y - low > floor {
                body.at = next;
                body.turn = (Quat::from_scaled_axis(*spin * dt) * body.turn).normalize();
                continue;
            }
            body.hits += 1;
            let here = under(body.at.xz()) + heap(body.at.xz().floor().as_ivec2());
            if body.at.y < floor && here + 1.0 < floor && next.y - low > here {
                // Into a wall, and back from it.
                velocity.x *= -0.3;
                velocity.z *= -0.3;
                body.at.y = next.y;
                continue;
            }
            let hard = -velocity.y;
            let size = body.half.element_product() * 8.0;
            if hard > 6.0 {
                heard(Heard::Lands(next, hard * size.cbrt()));
            }
            // Off a ledge or the edge of a roof, if it is as near as the stone is wide.
            let ways = [Vec2::Y, Vec2::X, Vec2::NEG_X, Vec2::NEG_Y];
            let edge = ways
                .into_iter()
                .find(|way| under(next.xz() + way * 0.95) + rubble < floor - 2.5);
            let rolls = body.hits < 30;
            if let Some(way) = edge
                && chance(n, 8.0) < 0.85
                && rolls
            {
                body.at = next.with_y(floor + low);
                let out = way * (1.5 + 0.1 * hard);
                *velocity = vec3(velocity.x * 0.5 + out.x, 0.6, velocity.z * 0.5 + out.y);
                *spin = vec3(velocity.z, 0.0, -velocity.x) * 1.1;
                continue;
            }
            if hard > 3.0 && rolls {
                body.at = next.with_y(floor + low);
                velocity.y = hard * 0.16;
                velocity.x = velocity.x * 0.6 + (chance(n, hard) - 0.5) * hard * 0.16;
                velocity.z = velocity.z * 0.6 + (chance(n, hard + 1.0) - 0.4) * hard * 0.16;
                *spin = vec3(velocity.z, 0.0, -velocity.x) * 0.9;
                continue;
            }
            // On the side that is nearly down already, and on top of what lies there.
            let flat = |i: usize| turn.col(i).y.abs() / (0.15 + body.half[i]);
            let side = (0..3).max_by(|&a, &b| flat(a).total_cmp(&flat(b))).unwrap();
            let up = turn.col(side) * turn.col(side).y.signum();
            let tilt = vec3(chance(n, 6.0) - 0.5, 2.6, chance(n, 7.0) - 0.5).normalize();
            body.turn = Quat::from_rotation_arc(up, tilt) * body.turn;
            body.at = next.with_y(floor + body.half[side] * 0.8);
            body.state = State::Lies;
            let heap = self.rubble.entry(cell).or_default();
            *heap = (*heap + size * 0.8).min(4.5);
        }
    }

    /// Whether everything that has come loose lies still.
    #[cfg(test)]
    fn is_still(&self) -> bool {
        !(self.bodies.iter()).any(|body| matches!(body.state, State::Flies { .. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::vec2;

    const DT: f32 = 1.0 / 60.0;
    const SHORES: [f32; 5] = [-4.9, -2.5, 0.0, 2.9, 6.4];

    /// A wall of stones on each side, and the boards and the rail before the west one.
    fn built() -> Tower {
        let mut parts = Vec::new();
        for row in 0..8 {
            for along in 0..10 {
                let (u, y) = (-6.4 + along as f32 * 1.42, 32.2 + row as f32 * 1.4);
                for (x, z, half) in [
                    (u, 6.55, vec3(0.7, 0.7, 0.55)),
                    (u, -6.55, vec3(0.7, 0.7, 0.55)),
                    (6.55, u, vec3(0.55, 0.7, 0.7)),
                    (-6.55, u, vec3(0.55, 0.7, 0.7)),
                ] {
                    parts.push((MIDDLE + vec3(x, y, z), Quat::IDENTITY, half, false));
                }
            }
        }
        for lift in LIFTS {
            let at = MIDDLE + vec3(0.0, lift - 0.05, 8.3);
            parts.push((at, Quat::IDENTITY, vec3(4.0, 0.05, 0.2), true));
        }
        let shores = SHORES.map(|x| {
            let at = |y: f32, z: f32| vec3(34.0 + x, y, z);
            let rest = |at: Vec3, half: Vec3| (at, Quat::IDENTITY, half, true);
            let pole = rest(at(35.5, 82.0), vec3(0.14, 5.0, 0.14));
            let rope = rest(at(31.1, 84.6), Vec3::splat(0.2));
            let wedge = rest(at(31.0, 84.8), vec3(0.3, 0.1, 0.13));
            (at(30.9, 85.68), [pole, rope, wedge])
        });
        Tower::new(&parts, &shores)
    }

    fn square(at: Vec2) -> f32 {
        if at.y < 80.6 { 30.0 } else { 0.0 }
    }

    /// Pecks at a shore from the beam beside it.
    fn undo(tower: &mut Tower, seconds: &mut f32) -> Vec<Heard> {
        let mut all = Vec::new();
        let (perch, looks) = tower.perches().next().expect("a shore that holds");
        let eyes = perch + Vec3::Y * 0.42;
        let left = tower.shores_left();
        assert!(tower.peck(eyes, (looks - eyes).normalize()).is_some());
        while tower.shores_left() == left {
            tower.step(DT, square, |one| all.push(one));
            *seconds += DT;
            assert!(*seconds < 10.0);
        }
        all
    }

    /// Straight along before all of them with the bill at work, three metres out.
    #[test]
    fn a_bird_that_flies_by_has_them_off_with_one_peck_each() {
        let mut tower = built();
        let mut eyes = vec3(26.0, 33.0, 86.5);
        let mut met = 0;
        for n in 0..90 {
            eyes.x += 12.0 * DT;
            if n % 20 == 0 {
                met += usize::from(tower.peck(eyes, Vec3::X).is_some());
            }
            tower.step(DT, square, |_| ());
        }
        for _ in 0..40 {
            tower.step(DT, square, |_| ());
        }
        assert!(met >= 3 && tower.shores_left() == 5 - met, "{met}");
        // And not from the far side of the square, nor at what is behind it.
        let mut tower = built();
        assert_eq!(tower.peck(vec3(34.0, 33.0, 92.0), Vec3::NEG_Z), None);
        assert_eq!(tower.peck(vec3(34.0, 33.0, 86.5), Vec3::Z), None);
        assert!(tower.peck(vec3(34.0, 33.0, 86.5), Vec3::NEG_Z).is_some());
    }

    #[test]
    fn it_stands_for_as_long_as_two_of_the_shores_do() {
        let mut tower = built();
        let mut seconds = 0.0;
        for left in [4, 3, 2] {
            undo(&mut tower, &mut seconds);
            assert_eq!(tower.shores_left(), left);
        }
        for _ in 0..60 * 200 {
            tower.step(DT, square, |one| assert!(!matches!(one, Heard::Falls(_))));
        }
        assert!(!tower.has_fallen());
        assert!(tower.lean < 4.0_f32.to_radians());
        // And so does everything else but the three shores and what held them.
        assert!(tower.is_still());
        let lying = tower.bodies.iter().filter(|body| body.state == State::Lies);
        assert_eq!(lying.count(), 9);
    }

    #[test]
    fn the_fourth_wedge_brings_the_west_wall_down_on_the_square() {
        let mut tower = built();
        let mut seconds = 0.0;
        for _ in 0..4 {
            undo(&mut tower, &mut seconds);
        }
        assert!(seconds < 3.0, "{seconds}");
        let (mut waited, mut heard) = (0.0, Vec::new());
        while !tower.has_fallen() {
            tower.step(DT, square, |one| heard.push(one));
            waited += DT;
            assert!(waited < 12.0, "it never falls, at {}", tower.lean);
        }
        // Long enough to fly off and see it.
        assert!(waited > 4.0, "{waited}");
        let snaps = heard.iter().position(|one| matches!(one, Heard::Snaps(_)));
        let falls = heard.iter().position(|one| matches!(one, Heard::Falls(_)));
        assert!(snaps.unwrap() < falls.unwrap());

        let mut landed = 0;
        let mut still = 0.0;
        while !tower.is_still() || still < 4.0 {
            let mut last = None;
            tower.step(DT, square, |one| {
                if matches!(one, Heard::Lands(..)) {
                    last = Some(one);
                }
            });
            landed += usize::from(last.is_some());
            still += DT;
            assert!(still < 20.0, "stones still fall after {still} s");
        }
        assert!(landed > 20, "{landed}");
        println!("waits {waited:.1} s, all still after {still:.1} s, {landed} thuds");

        let west = |body: &&Body| body.rest.0.z > 78.0 && body.half.x > 0.69;
        let wall: Vec<&Body> = tower.bodies.iter().filter(west).collect();
        let down = wall.iter().filter(|body| body.at.y < 12.0).count();
        assert!(down * 10 > wall.len() * 7, "{down} of {}", wall.len());
        for body in &wall {
            assert!(body.at.is_finite() && body.at.z < 130.0, "{}", body.at);
        }
        // The far wall keeps its foot, and the near one is open down to the shaft.
        let far = tower.top(vec2(34.0, 65.5)).unwrap();
        let near = tower.top(vec2(34.0, 78.5)).unwrap();
        assert!(far > 41.0 && near < 33.0, "{far} {near}");
        let stays = |body: &&Body| body.state == State::Stands && body.rest.0.z < 66.0;
        assert!(tower.bodies.iter().filter(stays).count() > 40);
    }

    #[test]
    fn a_bird_can_stand_on_the_beams_and_on_the_rail_of_the_leaning_scaffold() {
        let tower = built();
        for (perch, looks) in tower.perches() {
            assert!(tower.is_solid(perch - Vec3::Y * 0.05), "{perch}");
            assert!(!tower.is_solid(perch + Vec3::Y * 0.05));
            assert!(looks.distance(perch) < 1.3);
        }
        let rail = tower.on_the_scaffold(vec3(33.0, 54.01, 80.95));
        assert!(rail.z > 81.4, "{rail}");
        assert!(tower.is_solid(rail - Vec3::Y * 0.05));
        assert!(!tower.is_solid(rail + Vec3::Y * 0.05));
    }
}
