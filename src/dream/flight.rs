//! How the raven flies. It has weight, so it gains speed in a dive and pays for a climb. It
//! holds its height only while the wings beat. Nothing here knows of the game around it.

use bevy::{math::vec3, prelude::*};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

const GRAVITY: f32 = 9.8;
/// What the wings push with from a standstill, in m/s², and the speed at which they no longer
/// push at all.
const PUSH: f32 = 9.0;
const PUSH_ENDS: f32 = 20.0;
/// The air against the bird, in 1/m: with the wings out, and with them spread to stop.
const DRAG: f32 = 0.0085;
const BRAKE: f32 = 0.075;
/// Under this speed wings that do not beat carry less and less.
const CARRIES: f32 = 8.5;
/// How fast it sinks when they carry nothing.
const SINKS: f32 = 6.0;
/// Seconds until the way of the flight has come most of the way to where the bird looks.
const TURNS_IN: f32 = 0.28;
const STEEPEST: f32 = FRAC_PI_2 - 0.08;
/// Off the rail, before the first beat.
const LEAP: f32 = 5.5;
/// Out to the sides of the body. The wings fold before they touch.
pub(super) const GIRTH: f32 = 0.34;
/// From the feet to the eyes of a bird that stands.
pub(super) const TALL: f32 = 0.42;
/// It lands on what is no steeper than this, and no faster.
const FLAT: f32 = 0.5;
const LANDS_AT: f32 = 10.0;
/// Wings that beat against a wall carry it up along it, in m/s, or nobody would get out of a
/// narrow yard.
const SCALES: f32 = 2.4;
/// How fast it gets through between two eaves, when it has been stuck there for so long.
const SQUEEZES: f32 = 4.0;
const STUCK_S: f32 = 0.6;
/// What is left of its speed after each step that it scrapes along a wall.
const SCRAPES: f32 = 0.985;
/// No step is longer, for the shell of a roof is no thicker than half a metre.
const STEP_M: f32 = 0.22;

/// What the player asks of the wings in a frame.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Wish {
    /// Radians to turn the head: to the left, and up.
    pub turn: Vec2,
    pub beat: bool,
    pub brake: bool,
}

/// What a raven can fly into and stand on.
pub(super) trait Solid {
    fn is_solid(&self, at: Vec3) -> bool;
    /// How fast the air rises here, in m/s.
    fn rises(&self, _at: Vec3) -> f32 {
        0.0
    }
}

/// What the last step met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Met {
    Nothing,
    /// It sits on something now.
    Perch,
    /// A wall, at so many m/s straight on.
    Wall(f32),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Raven {
    /// The eyes.
    pub at: Vec3,
    /// Where it looks. Yaw 0 is towards -Z, and up is positive, as for the player.
    pub yaw: f32,
    pub pitch: f32,
    /// How far it leans, positive to the left.
    pub roll: f32,
    /// Where it is going, which follows the look.
    course: Vec2,
    pub speed: f32,
    pub sits: bool,
    /// Where the wings are in their beat, in turns.
    pub stroke: f32,
    /// How much they beat, and how far they are out, from 0 to 1.
    pub effort: f32,
    pub spread: f32,
    /// What it carries makes it heavy, from 0 to 1.
    pub load: f32,
    /// Off the wall that it flutters along, in m/s, and soon over.
    shoves: Vec3,
    /// Where it was when it last got on, and for how long it has beaten its wings since.
    was: (Vec3, f32),
    /// Out between two roofs that all but meet.
    squeezes: Option<Vec3>,
    /// Where it comes down just now.
    lands: Option<Perch>,
}

/// A place to come down on, and what there is to look at from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Perch {
    pub feet: Vec3,
    pub looks: Vec3,
}

/// How firmly a bird steers for its perch.
const STEERS: f32 = 3.9;

fn way(yaw: f32, pitch: f32) -> Vec3 {
    let (sin, cos) = pitch.sin_cos();
    vec3(-yaw.sin() * cos, sin, -yaw.cos() * cos)
}

fn toward(from: f32, to: f32, seconds: f32, dt: f32) -> f32 {
    from + (to - from) * (1.0 - (-dt / seconds).exp())
}

impl Raven {
    pub fn on(feet: Vec3, yaw: f32, pitch: f32) -> Self {
        Self {
            at: feet + Vec3::Y * TALL,
            yaw,
            pitch,
            roll: 0.0,
            course: vec2(yaw, pitch),
            speed: 0.0,
            sits: true,
            stroke: 0.0,
            effort: 0.0,
            spread: 0.0,
            load: 0.0,
            shoves: Vec3::ZERO,
            was: (feet, 0.0),
            squeezes: None,
            lands: None,
        }
    }

    /// Already in the air.
    pub fn aloft(eyes: Vec3, yaw: f32, pitch: f32) -> Self {
        Self {
            at: eyes,
            sits: false,
            speed: 11.0,
            spread: 1.0,
            ..Self::on(eyes, yaw, pitch)
        }
    }

    /// Comes down on a perch nearby, by itself from here on.
    pub fn alight(&mut self, perch: Perch) {
        if !self.sits {
            self.lands = Some(perch);
        }
    }

    pub fn is_landing(&self) -> bool {
        self.lands.is_some()
    }

    /// What it sat on is gone.
    pub fn drop_off(&mut self) {
        if self.sits {
            self.sits = false;
            self.speed = 1.0;
            self.course = vec2(self.yaw, -0.6);
        }
        self.lands = None;
    }

    fn come_down(&mut self, perch: Perch, dt: f32) -> Met {
        let goal = perch.feet + Vec3::Y * TALL;
        let going = self.velocity();
        let pull = (goal - self.at) * STEERS * STEERS - going * 2.0 * STEERS;
        let going = going + pull * dt;
        self.at += going * dt;
        self.speed = going.length();
        if self.speed > 0.01 {
            let up = (going.y / self.speed).clamp(-1.0, 1.0).asin();
            self.course = vec2((-going.x).atan2(-going.z), up);
        }
        let to = perch.looks - goal;
        let aside = ((-to.x).atan2(-to.z) - self.yaw + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
        let up = (to.y / to.xz().length().max(0.05)).atan();
        let share = 1.0 - (-dt * 3.2).exp();
        self.yaw = (self.yaw + aside * share).rem_euclid(TAU);
        self.pitch += (up - self.pitch) * share;
        self.roll = toward(self.roll, 0.0, 0.2, dt);
        self.effort = toward(self.effort, 0.9, 0.1, dt);
        self.stroke = (self.stroke + dt * 3.6).fract();
        if self.at.distance(goal) > 0.05 || self.speed > 0.5 {
            return Met::Nothing;
        }
        self.at = goal;
        self.sits = true;
        self.speed = 0.0;
        self.lands = None;
        self.course = vec2(self.yaw, self.pitch);
        Met::Perch
    }

    pub fn feet(&self) -> Vec3 {
        self.at - Vec3::Y * TALL
    }

    pub fn looks(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, self.roll)
    }

    /// Where it is going, and how fast.
    pub fn velocity(&self) -> Vec3 {
        way(self.course.x, self.course.y) * self.speed
    }

    pub fn step(&mut self, wish: Wish, world: &impl Solid, dt: f32) -> Met {
        self.yaw = (self.yaw + wish.turn.x).rem_euclid(TAU);
        self.pitch = (self.pitch + wish.turn.y).clamp(-STEEPEST, STEEPEST);
        let out = if self.sits { 0.0 } else { 1.0 };
        self.spread = toward(self.spread, out, 0.12, dt);
        if let Some(perch) = self.lands {
            return self.come_down(perch, dt);
        }
        if let Some(goal) = self.squeezes {
            self.at = self.at.move_towards(goal, SQUEEZES * dt);
            if self.at == goal {
                self.squeezes = None;
            }
            return Met::Nothing;
        }
        if self.sits {
            self.roll = toward(self.roll, 0.0, 0.15, dt);
            self.effort = toward(self.effort, 0.0, 0.1, dt);
            if !wish.beat {
                return Met::Nothing;
            }
            self.leap();
        }
        // The short way round.
        let aside = (self.yaw - self.course.x + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
        let share = 1.0 - (-dt / TURNS_IN).exp();
        self.course += vec2(aside, self.pitch - self.course.y) * share;
        let lean = (aside * 1.35).clamp(-0.75, 0.75);
        self.roll = toward(self.roll, lean, 0.22, dt);

        self.effort = toward(self.effort, if wish.beat { 1.0 } else { 0.0 }, 0.14, dt);
        self.stroke = (self.stroke + dt * (1.1 + 2.4 * self.effort)).fract();
        let push = if wish.beat {
            PUSH * (1.0 - 0.45 * self.load) * (1.0 - self.speed / PUSH_ENDS).max(0.0)
        } else {
            0.0
        };
        let drag = DRAG + if wish.brake { BRAKE } else { 0.0 };
        let along = push - GRAVITY * self.course.y.sin() - drag * self.speed * self.speed;
        self.speed = (self.speed + along * dt).max(0.0);

        // Wings that beat carry it also when it hardly moves.
        let carries = (self.speed / CARRIES).powi(2).min(1.0);
        let carries = carries.max(self.effort * (1.0 - 0.5 * self.load));
        let sinks = SINKS * (1.0 - carries) + 1.3 * self.load * (1.0 - self.effort);
        self.shoves *= (-dt / 0.45).exp();
        let air = Vec3::Y * (world.rises(self.at) - sinks) + self.shoves;
        let met = self.glide((self.velocity() + air) * dt, world);
        let scales = matches!(met, Met::Wall(_)) && wish.beat && self.pitch > 0.0;
        if scales {
            let higher = self.at + Vec3::Y * SCALES * dt;
            if let Some(out) = touches(world, higher) {
                // Out from under the eaves.
                let out = out.with_y(0.0).normalize_or(-way(self.yaw, 0.0));
                self.shoves = (out + Vec3::Y) * SCALES;
            } else {
                self.at = higher;
            }
        }
        if !wish.beat || self.at.distance(self.was.0) > 0.5 {
            self.was = (self.at, 0.0);
        }
        self.was.1 += dt;
        if self.was.1 > STUCK_S {
            self.was.1 = 0.0;
            self.squeezes = way_out(world, self.at);
        }
        met
    }

    /// Off whatever it sits on, upwards and out.
    fn leap(&mut self) {
        self.sits = false;
        self.speed = self.speed.max(LEAP);
        self.course = vec2(self.yaw, self.pitch.max(0.25));
        self.at.y += 0.12;
    }

    /// Goes so far, or as far as it gets.
    fn glide(&mut self, far: Vec3, world: &impl Solid) -> Met {
        let steps = (far.length() / STEP_M).ceil().max(1.0);
        let mut step = far / steps;
        let mut met = Met::Nothing;
        for _ in 0..steps as u32 {
            let next = self.at + step;
            let Some(out) = touches(world, next) else {
                self.at = next;
                continue;
            };
            let going = self.velocity();
            if out.y > FLAT && going.y <= 0.5 && self.speed <= LANDS_AT {
                self.settle(next, world);
                return Met::Perch;
            }
            // Along the wall, and slower.
            let into = -step.dot(out);
            if into > 0.0 {
                let straight = (-going.dot(out)).max(0.0);
                met = Met::Wall(straight.max(if let Met::Wall(before) = met {
                    before
                } else {
                    0.0
                }));
                step += out * into * 1.02;
                let left = going + out * straight * 1.05;
                self.speed = left.length() * SCRAPES;
                if left.length_squared() > 0.25 {
                    self.course = vec2(
                        (-left.x).atan2(-left.z),
                        (left.y / left.length()).clamp(-1.0, 1.0).asin(),
                    );
                }
            }
            if touches(world, self.at + step).is_none() {
                self.at += step;
            } else if touches(world, self.at).is_some() {
                // Already in it, as in a corner. Out the way that is free.
                self.at += out * STEP_M;
            } else {
                // At an edge, where no way out is quite right. As far as it gets each way.
                self.speed *= 0.9;
                for axis in [Vec3::Y, Vec3::X, Vec3::Z] {
                    let next = self.at + step * axis;
                    if touches(world, next).is_none() {
                        self.at = next;
                    }
                }
            }
        }
        met
    }

    /// Stands on what is under it here.
    fn settle(&mut self, near: Vec3, world: &impl Solid) {
        let mut feet = near + Vec3::Y * GIRTH;
        // A beam is narrower than a bird, so the feet may have to go a little to the side.
        let sides = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
        let sides = sides.map(|way| feet + way * GIRTH * 0.8);
        let under = |from: &Vec3| (0..30).any(|n| world.is_solid(*from - Vec3::Y * 0.05 * n as f32));
        feet = sides.into_iter().find(under).unwrap_or(feet);
        for _ in 0..60 {
            let lower = feet - Vec3::Y * 0.04;
            if world.is_solid(lower) {
                break;
            }
            feet = lower;
        }
        self.at = feet + Vec3::Y * TALL;
        self.sits = true;
        self.speed = 0.0;
        self.course = vec2(self.yaw, self.pitch);
    }
}

/// The nearest place above with nothing over it, for a bird that is stuck under something thin.
fn way_out(world: &impl Solid, at: Vec3) -> Option<Vec3> {
    let free = |at: Vec3| (0..4).all(|n| touches(world, at + Vec3::Y * 0.6 * n as f32).is_none());
    let places = (1..=8).flat_map(|up| {
        (0..17_usize).map(move |n| {
            let far = [0.0, 0.5, 1.0][n.div_ceil(8)];
            let way = Vec2::from_angle(n as f32 * FRAC_PI_4) * far;
            at + vec3(way.x, up as f32 * 0.3, way.y)
        })
    });
    let places = places.filter(|place| free(*place));
    places.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
}

/// The way out of what a bird at this place is in, if it is in anything.
fn touches(world: &impl Solid, at: Vec3) -> Option<Vec3> {
    const WAYS: [Vec3; 14] = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
        vec3(0.577, 0.577, 0.577),
        vec3(-0.577, 0.577, 0.577),
        vec3(0.577, 0.577, -0.577),
        vec3(-0.577, 0.577, -0.577),
        vec3(0.577, -0.577, 0.577),
        vec3(-0.577, -0.577, 0.577),
        vec3(0.577, -0.577, -0.577),
        vec3(-0.577, -0.577, -0.577),
    ];
    let mut free = Vec3::ZERO;
    let mut blocked = world.is_solid(at);
    for way in WAYS {
        if world.is_solid(at + way * GIRTH) {
            blocked = true;
        } else {
            free += way;
        }
    }
    blocked.then(|| free.normalize_or(Vec3::Y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const BEAT: Wish = Wish {
        turn: Vec2::ZERO,
        beat: true,
        brake: false,
    };
    const GLIDE: Wish = Wish {
        beat: false,
        ..BEAT
    };

    /// Nothing anywhere, or whatever the closure says.
    struct Place<F>(F);
    impl<F: Fn(Vec3) -> bool> Solid for Place<F> {
        fn is_solid(&self, at: Vec3) -> bool {
            (self.0)(at)
        }
    }

    fn aloft(pitch: f32, speed: f32) -> Raven {
        Raven {
            sits: false,
            speed,
            ..Raven::on(Vec3::Y * 200.0, 0.0, pitch)
        }
    }

    fn fly(bird: &mut Raven, wish: Wish, seconds: f32) {
        let empty = Place(|_: Vec3| false);
        for _ in 0..(seconds / DT) as u32 {
            bird.step(wish, &empty, DT);
        }
    }

    #[test]
    fn it_rows_at_fifteen_dives_at_thirty_and_climbs_slowly() {
        let mut level = aloft(0.0, 8.0);
        fly(&mut level, BEAT, 12.0);
        assert!((14.0..17.0).contains(&level.speed), "{}", level.speed);

        let mut dive = aloft(-1.0, 12.0);
        fly(&mut dive, GLIDE, 6.0);
        assert!((25.0..33.0).contains(&dive.speed), "{}", dive.speed);

        let mut climb = aloft(0.40, 12.0);
        fly(&mut climb, BEAT, 4.0);
        let from = climb.at.y;
        fly(&mut climb, BEAT, 10.0);
        let rises = (climb.at.y - from) / 10.0;
        assert!((2.5..4.5).contains(&rises), "{rises} m/s");
    }

    /// From the rail, 46 m over the square, to the far wall and not for ever.
    #[test]
    fn a_glide_carries_it_six_to_nine_times_as_far_as_it_falls() {
        let mut bird = aloft(-0.14, 13.0);
        fly(&mut bird, GLIDE, 5.0);
        let from = bird.at;
        fly(&mut bird, GLIDE, 10.0);
        let way = bird.at - from;
        let ratio = way.xz().length() / -way.y;
        assert!((6.0..9.0).contains(&ratio), "{ratio}");
    }

    /// A yard three metres wide, an alley of five under eaves that reach half a metre out, and
    /// one of two with the eaves a foot from each other. All are fourteen deep and shut at the
    /// ends, and the bird does nothing but look up and beat.
    #[test]
    fn it_gets_out_of_a_yard_and_from_under_the_eaves() {
        let yard = |at: Vec3| at.y < 0.0 || (at.y < 14.0 && at.xz().abs().max_element() > 1.5);
        let alley = |at: Vec3, wide: f32, open: f32| {
            let wall = if at.y > 13.6 { open } else { wide };
            at.y < 0.0 || (at.y < 14.0 && (at.x.abs() > wall || at.z.abs() > 6.0))
        };
        for yaw in [0.0, 0.7, 1.4, 2.5, 4.4] {
            for kind in 0..3 {
                let place = Place(|at: Vec3| match kind {
                    0 => yard(at),
                    1 => alley(at, 2.5, 2.0),
                    _ => alley(at, 1.0, 0.15),
                });
                let mut bird = Raven::on(Vec3::ZERO, yaw, 0.6);
                let mut seconds = 0.0;
                while bird.at.y < 15.0 {
                    bird.step(BEAT, &place, DT);
                    seconds += DT;
                    assert!(seconds < 12.0, "{yaw} {kind}: {}", bird.at);
                }
            }
        }
    }

    #[test]
    fn without_speed_and_beats_it_falls() {
        let mut bird = aloft(0.3, 2.0);
        fly(&mut bird, GLIDE, 2.0);
        assert!(bird.at.y < 195.0, "{}", bird.at.y);
    }

    #[test]
    fn a_load_makes_the_climb_hard_but_not_impossible() {
        let climb = |load| {
            let mut bird = Raven {
                load,
                ..aloft(0.3, 11.0)
            };
            fly(&mut bird, BEAT, 15.0);
            bird.at.y - 200.0
        };
        let (free, heavy) = (climb(0.0), climb(1.0));
        assert!(heavy > 8.0 && heavy < free * 0.7, "{heavy} of {free}");
    }

    #[test]
    fn it_lands_on_a_roof_and_leaves_it_again() {
        // A roof that rises towards -Z, as steep as those of the town.
        let roof = |at: Vec3| at.y < 190.0 - at.z * 0.9 && at.y > 180.0 - at.z * 0.9;
        let world = Place(roof);
        let mut bird = aloft(-0.5, 8.0);
        bird.at = vec3(0.0, 195.0, 6.0);
        let brake = Wish {
            brake: true,
            ..GLIDE
        };
        let landed = (0..600).any(|_| bird.step(brake, &world, DT) == Met::Perch);
        assert!(landed && bird.sits, "{bird:?}");
        let over = bird.feet().y - (190.0 - bird.at.z * 0.9);
        assert!((0.0..0.6).contains(&over), "{over} m over the tiles");
        let sat = bird.at;
        for _ in 0..30 {
            assert_eq!(bird.step(GLIDE, &world, DT), Met::Nothing);
        }
        assert_eq!(bird.at, sat);
        bird.yaw = std::f32::consts::PI;
        for _ in 0..60 {
            bird.step(BEAT, &world, DT);
        }
        assert!(!bird.sits && bird.at.distance(sat) > 4.0, "{bird:?}");
    }

    #[test]
    fn no_dive_goes_through_a_wall_or_a_thin_roof() {
        let shell = |at: Vec3| (100.0..100.5).contains(&at.y);
        let world = Place(shell);
        for pitch in [-1.4, -0.9, -0.4] {
            let mut bird = aloft(pitch, 30.0);
            bird.at.y = 130.0;
            for _ in 0..600 {
                bird.step(GLIDE, &world, DT);
                assert!(bird.at.y > 100.0, "{pitch}: {bird:?}");
            }
        }
        let wall = Place(|at: Vec3| at.z < -40.0);
        let mut bird = aloft(0.0, 15.0);
        let mut hit = 0.0_f32;
        for _ in 0..600 {
            if let Met::Wall(hard) = bird.step(BEAT, &wall, DT) {
                hit = hit.max(hard);
            }
            assert!(bird.at.z > -40.0 && bird.at.is_finite());
        }
        assert!(hit > 10.0, "{hit}");
    }

    #[test]
    fn a_slow_machine_flies_the_same_way() {
        let fly = |dt: f32| {
            let mut bird = aloft(-0.1, 12.0);
            let empty = Place(|_: Vec3| false);
            for _ in 0..(8.0 / dt).round() as u32 {
                bird.step(BEAT, &empty, dt);
            }
            bird.at
        };
        let (fast, slow) = (fly(1.0 / 144.0), fly(1.0 / 30.0));
        assert!(fast.distance(slow) < 2.0, "{fast} {slow}");
    }

    /// From five metres off, and at any pace that a bird comes at, it is down within two seconds.
    #[test]
    fn it_comes_down_on_a_perch_and_looks_at_what_is_there() {
        for speed in [4.0, 9.0, 16.0] {
            let mut bird = aloft(-0.2, speed);
            let feet = bird.at + vec3(1.5, -2.0, -4.0);
            let looks = feet + vec3(-3.0, 0.0, 0.0);
            bird.alight(Perch { feet, looks });
            let empty = Place(|_: Vec3| false);
            let mut seconds = 0.0;
            while !bird.sits {
                bird.step(BEAT, &empty, DT);
                seconds += DT;
                assert!(seconds < 2.6, "not down yet at {speed} m/s");
            }
            assert!(bird.feet().distance(feet) < 0.02);
            // Yaw is a quarter of a turn towards -X.
            assert!((bird.yaw - FRAC_PI_2).abs() < 0.1, "{}", bird.yaw);
        }
    }
}
