//! The flame in the player's lantern, and how the lantern hangs (`features/implemented/egen_lykta.md`).
//! Nothing but numbers that follow time. What they move is in [`super`].

use bevy::prelude::*;

/// How long a flame stands a run, or the worst of a storm, before it goes out.
const STANDS_SECONDS: f32 = 5.0;
/// And how long it takes to right itself.
const RIGHTS_SECONDS: f32 = 2.5;
/// Less wind than this only makes it uneasy.
const HARMLESS: f32 = 0.35;
/// From the first spark until it burns as it will.
const KINDLES_SECONDS: f32 = 1.9;
const DIES_SECONDS: f32 = 0.35;
/// So long the wick glows after it.
const EMBER_SECONDS: f32 = 1.4;

/// A smooth wander between -1 and 1 that never repeats itself to the eye.
fn wander(t: f32, seed: u32) -> f32 {
    let at = |k: i64| {
        let mut h = (k as u32).wrapping_mul(0x9e37_79b1) ^ seed.wrapping_mul(0x85eb_ca77);
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
        h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
        (h ^ (h >> 15)) as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let whole = t.floor();
    let (k, f) = (whole as i64, t - whole);
    let soft = f * f * (3.0 - 2.0 * f);
    at(k) + (at(k + 1) - at(k)) * soft
}

fn smoothstep(from: f32, to: f32, t: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flame {
    lit: bool,
    /// Seconds since it was lit or went out.
    since: f32,
    /// How near it is to going out, from 0 to 1.
    danger: f32,
    /// How hard the wind lies on it now. It follows the wind, but not at once.
    pressed: f32,
    clock: f32,
}

impl Default for Flame {
    fn default() -> Self {
        Self {
            lit: false,
            since: 60.0,
            danger: 0.0,
            pressed: 0.0,
            clock: 0.0,
        }
    }
}

impl Flame {
    pub fn is_lit(&self) -> bool {
        self.lit
    }

    /// Light it or put it out, as one sees it happen.
    pub fn set(&mut self, lit: bool) {
        if self.lit != lit {
            (self.lit, self.since) = (lit, 0.0);
            self.danger = 0.0;
        }
    }

    /// The same where nobody saw it: a city that was loaded.
    pub fn be(&mut self, lit: bool) {
        self.set(lit);
        self.since = 60.0;
    }

    /// Lets so many seconds pass in so much wind, from 0 to 1, and tells whether the flame went out.
    pub fn step(&mut self, dt: f32, wind: f32) -> bool {
        let wind = wind.clamp(0.0, 1.0);
        self.clock += dt;
        self.since += dt;
        self.pressed += (wind - self.pressed) * (1.0 - (-dt * 5.0).exp());
        if !self.lit {
            return false;
        }
        if wind > HARMLESS {
            self.danger += dt * wind / STANDS_SECONDS;
        } else {
            self.danger = (self.danger - dt / RIGHTS_SECONDS).max(0.0);
        }
        let out = self.danger >= 1.0;
        if out {
            self.set(false);
        }
        out
    }

    /// How strongly it shines, about 1 when it is left in peace.
    pub fn power(&self) -> f32 {
        let t = self.clock;
        if !self.lit {
            let left = 1.0 - smoothstep(0.0, DIES_SECONDS, self.since);
            return 0.5 * left * left;
        }
        // Long breaths, a tremble on them, and now and then a dip.
        let dip =
            smoothstep(0.55, 1.0, wander(t * 0.43, 7)) * smoothstep(-0.2, 0.9, wander(t * 3.1, 8));
        let calm = 1.0
            + 0.055 * wander(t * 0.9, 1)
            + 0.045 * wander(t * 4.3, 2)
            + 0.022 * wander(t * 11.0, 3)
            - 0.16 * dip;
        // Wind presses it down to the wick and lets go again. The nearer it is to going out, the
        // longer it stays down.
        let hold = self.pressed.max(self.danger);
        let beaten = 0.5 + 0.5 * wander(t * 6.7, 4);
        let low = hold * (0.18 + 0.34 * beaten) + 0.52 * self.danger * self.danger;
        calm * (1.0 - low.min(0.90)) * self.kindled()
    }

    /// A spark, a small flame that hardly takes, and then it grows.
    fn kindled(&self) -> f32 {
        let t = self.since;
        if t >= KINDLES_SECONDS {
            return 1.0;
        }
        let spark = 0.30 * (1.0 - smoothstep(0.05, 0.28, t));
        let takes = 0.08 * smoothstep(0.08, 0.30, t);
        let grows = 1.02 * smoothstep(0.45, 1.45, t);
        let over = 0.05 * smoothstep(1.0, 1.4, t) * (1.0 - smoothstep(1.4, KINDLES_SECONDS, t));
        (spark + takes * (1.0 - smoothstep(0.45, 1.0, t)) + grows + over).min(1.08)
    }

    /// What is left of the red in the wick.
    pub fn ember(&self) -> f32 {
        if self.lit {
            return 0.0;
        }
        (-self.since / EMBER_SECONDS).exp()
    }

    /// The colour of its light, of luminance about one. A low flame is a red one.
    pub fn colour(&self) -> Color {
        let full = self.power().clamp(0.0, 1.0).sqrt();
        let low = LinearRgba::rgb(1.0, 0.22, 0.030);
        let high = LinearRgba::rgb(1.0, 0.50, 0.155);
        low.mix(&high, full).into()
    }

    /// Where the middle of the light is, from where it is at rest, in metres.
    pub fn shift(&self) -> Vec3 {
        let (t, free) = (self.clock, 1.0 + 2.0 * self.pressed);
        Vec3::new(
            0.0035 * free * wander(t * 2.9, 5),
            0.0040 * wander(t * 5.3, 9) - 0.012 * self.pressed.max(self.danger),
            0.0035 * free * wander(t * 3.3, 6),
        )
    }
}

/// From the fingers to the middle of the weight of it.
const HANGS_M: f32 = 0.235;
const DAMPING: f32 = 2.3;
/// No jerk of the hand counts for more than this.
const JERK: f32 = 7.0;
const MAX_LEAN: f32 = 0.55;

/// The lantern under the fingers: a pendulum, and a slow one to settle. `lean` is how far its foot
/// is from under the ring, along X and Z of the world, as an angle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Swing {
    pub lean: Vec2,
    rate: Vec2,
    /// How the hand moved in the last step.
    speed: Option<Vec2>,
}

impl Swing {
    /// The hand moves at `speed` over the ground.
    pub fn step(&mut self, dt: f32, speed: Vec2) {
        if dt <= 0.0 {
            return;
        }
        let was = self.speed.replace(speed).unwrap_or(speed);
        let jerk = ((speed - was) / dt).clamp_length_max(JERK);
        let steps = (dt * 240.0).ceil().clamp(1.0, 60.0);
        let h = dt.min(0.25) / steps;
        for _ in 0..steps as u32 {
            let pull = -9.81 / HANGS_M * self.lean - jerk / HANGS_M - DAMPING * self.rate;
            self.rate += pull * h;
            self.lean += self.rate * h;
        }
        let over = self.lean.length() / MAX_LEAN;
        if over > 1.0 {
            self.lean /= over;
            self.rate *= 0.5;
        }
    }

    pub fn still(&mut self) {
        *self = Self::default();
    }

    /// How it is turned, seen in the world.
    pub fn turn(&self) -> Quat {
        let down = Vec3::new(self.lean.x.sin(), -1.0, self.lean.y.sin()).normalize();
        Quat::from_rotation_arc(Vec3::NEG_Y, down)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn burning() -> Flame {
        let mut flame = Flame::default();
        flame.be(true);
        flame
    }

    #[test]
    fn a_flame_left_in_peace_lives_but_never_blinks() {
        let mut flame = burning();
        let (mut low, mut high, mut sum) = (f32::MAX, f32::MIN, 0.0);
        let mut was = flame.power();
        for _ in 0..60 * 120 {
            assert!(!flame.step(DT, 0.0));
            let power = flame.power();
            assert!((power - was).abs() < 0.03, "{was} to {power} in one frame");
            (low, high, sum, was) = (low.min(power), high.max(power), sum + power, power);
        }
        assert!(low > 0.72 && high < 1.15, "{low} to {high}");
        assert!(high - low > 0.12, "{low} to {high}: as still as a lamp");
        let mean = sum / (60.0 * 120.0);
        assert!((0.93..1.03).contains(&mean), "{mean}");
    }

    #[test]
    fn a_run_puts_it_out_and_a_walk_in_time_saves_it() {
        let mut flame = burning();
        let seconds = (0..).find(|_| flame.step(DT, 1.0)).unwrap() as f32 * DT;
        assert!((4.0..6.0).contains(&seconds), "{seconds}");
        assert!(!flame.is_lit());

        let mut flame = burning();
        for _ in 0..60 * 4 {
            assert!(!flame.step(DT, 1.0));
        }
        // One sees that it is nearly gone.
        assert!(flame.power() < 0.45, "{}", flame.power());
        for _ in 0..60 * 4 {
            assert!(!flame.step(DT, 0.0));
        }
        assert!(flame.power() > 0.7, "{}", flame.power());
    }

    #[test]
    fn an_ordinary_breeze_never_puts_it_out() {
        let mut flame = burning();
        assert!((0..60 * 600).all(|_| !flame.step(DT, HARMLESS)));
    }

    #[test]
    fn it_takes_a_while_to_light_and_the_wick_glows_when_it_goes_out() {
        let mut flame = Flame::default();
        assert_eq!(flame.power(), 0.0);
        flame.set(true);
        let mut seen = Vec::new();
        for _ in 0..180 {
            flame.step(DT, 0.0);
            seen.push(flame.power());
        }
        assert!(seen[2] > 0.15, "the spark: {}", seen[2]);
        assert!(seen[24] < 0.2, "the small flame: {}", seen[24]);
        assert!(seen[120] > 0.8, "{}", seen[120]);

        flame.set(false);
        flame.step(DT, 0.0);
        assert!(flame.power() > 0.0 && flame.ember() > 0.9);
        for _ in 0..30 {
            flame.step(DT, 0.0);
        }
        assert_eq!(flame.power(), 0.0);
        assert!(flame.ember() > 0.4);
        for _ in 0..600 {
            flame.step(DT, 0.0);
        }
        assert!(flame.ember() < 0.01);
    }

    #[test]
    fn it_swings_back_when_the_hand_sets_off_and_comes_to_rest() {
        let mut swing = Swing::default();
        swing.step(DT, Vec2::ZERO);
        let mut most: f32 = 0.0;
        for _ in 0..30 {
            swing.step(DT, Vec2::new(1.5, 0.0));
            most = most.min(swing.lean.x);
        }
        assert!(most < -0.05, "{most}");
        for _ in 0..60 * 6 {
            swing.step(DT, Vec2::new(1.5, 0.0));
        }
        assert!(swing.lean.length() < 0.002, "{:?}", swing.lean);
    }

    #[test]
    fn no_jerk_and_no_slow_frame_throws_it_over() {
        let mut swing = Swing::default();
        for k in 0..400 {
            let dt = [DT, 0.3, 0.001][k % 3];
            swing.step(dt, Vec2::new((k % 2) as f32 * 40.0, -12.0 * (k % 5) as f32));
            assert!(swing.lean.is_finite() && swing.lean.length() <= MAX_LEAN + 1e-4);
        }
    }

    #[test]
    fn the_foot_goes_where_the_lean_says() {
        let swing = Swing {
            lean: Vec2::new(0.2, 0.0),
            ..default()
        };
        let foot = swing.turn() * Vec3::NEG_Y;
        assert!(foot.x > 0.15 && foot.y < -0.9, "{foot}");
    }
}
