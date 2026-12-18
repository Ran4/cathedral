use std::f32::consts::{PI, TAU};

use super::*;

const STEP_ASIDE: f32 = 1.2;
const RUN_MPS: f32 = 9.; // Between the controller's walk (8) and sprint (12).
pub(super) const AIR_S: f32 = 3.45;
pub(super) const STAGGER_S: f32 = 0.018;
const SPOTS: [Vec2; 12] = [
    vec2(0.65, 1.38),
    vec2(-0.49, 1.09),
    vec2(-1.68, 0.83),
    vec2(1.62, 0.61),
    vec2(0.28, 0.38),
    vec2(-0.91, 0.12),
    vec2(0.93, -0.26),
    vec2(-1.84, -0.46),
    vec2(-0.22, -0.63),
    vec2(1.85, -0.97),
    vec2(-1.20, -1.32),
    vec2(0.34, -1.57),
];

/// Sweep the last rendered step. The controller can take several physics
/// ticks in one frame, up to 100 ms at 12 m/s. Never sweep a teleport.
#[derive(Clone, Copy)]
pub(super) struct Feet {
    at: Vec2,
    from: Vec2,
    velocity: Vec2,
}

impl Feet {
    pub(super) fn new(previous: Option<Vec2>, at: Vec2, velocity: Vec2) -> Self {
        let from = previous
            .filter(|p| p.distance_squared(at) <= 1.4 * 1.4)
            .unwrap_or(at);
        Self { at, from, velocity }
    }

    fn near(self, bird: Vec2, reach: f32) -> bool {
        let step = self.at - self.from;
        let t = (bird - self.from).dot(step) / step.length_squared().max(1e-6);
        bird.distance_squared(self.from + step * t.clamp(0., 1.)) <= reach * reach
    }

    fn passing(self, bird: Vec2) -> Vec2 {
        if self.velocity.length_squared() < 0.1 {
            return self.at + (bird - self.at).try_normalize().unwrap_or(Vec2::X) * 1.34;
        }
        let across = self.velocity.normalize().perp();
        let side = (bird - self.at).dot(across);
        bird + across * (1.34_f32.copysign(side) - side)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Bird {
    pub at: Vec2,
    pub facing: Vec2,
    pub bold: bool,
    pub shade: f32,
    pub phase: f32,
    pub stride: f32,
    pub walking: f32,
    pub peck: f32,
    pub looking_up: bool,
    pub height: f32,
    pub spread: f32,
    pub beat: f32,
    pub bank: f32,
    pub pitch: f32,
    feeding_spot: Vec2,
    aside: Option<Vec2>,
}

fn ease(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

impl Bird {
    /// Walk to the food and wait just short of the holder's shoes. The
    /// short, uneven stride drives the bob of the one sound leg.
    fn walk(&mut self, feet: Option<Feet>, loaf: Option<Vec2>, dt: f32) {
        let home = self.feeding_spot;
        let t = self.phase;
        let mut look = None;
        let (goal, speed) = if let Some(hand) = loaf.filter(|_| self.bold) {
            self.aside = None;
            let to = hand - self.at;
            let toward = to.try_normalize().unwrap_or(self.facing);
            look = Some(toward);
            (hand - toward * 0.72, 0.82)
        } else {
            if let Some(p) = feet.filter(|p| p.near(self.at, STEP_ASIDE)) {
                self.aside = Some(p.passing(self.at));
            }
            if let Some(goal) = self.aside {
                (goal, 1.25)
            } else {
                // Short foraging trips separated by still spells of pecking.
                let bout = t.rem_euclid(5.4);
                let out = ease((bout - 1.2) / 0.8) - ease((bout - 3.6) / 0.8);
                (
                    home + Vec2::from_angle((t / 5.4).floor() * 2.4) * out * 0.25,
                    0.44,
                )
            }
        };
        let delta = goal - self.at;
        let speed = if self.bold {
            speed * (0.74 + 0.26 * self.stride.cos())
        } else {
            speed
        };
        let step = delta.clamp_length_max(speed * dt);
        let distance = step.length();
        self.at += step;
        // A stopped walker can stand on our feeding spot indefinitely.
        // Wait there instead of edging in and kicking out each second.
        if delta.length() <= distance + 0.001 && feet.is_none_or(|p| !p.near(home, 1.55)) {
            self.aside = None;
        }
        if let Some(facing) = look.or_else(|| step.try_normalize()) {
            self.facing = self.facing.rotate_towards(facing, 8. * dt).normalize();
        }
        self.stride = (self.stride + distance * TAU / 0.235).rem_euclid(TAU);
        self.walking = (distance / (0.27 * dt)).min(1.);
        self.looking_up = look.is_some();
        let dip = (t.rem_euclid(2.7) - 0.68).abs();
        self.peck = if self.looking_up {
            0.
        } else {
            (1. - self.walking) * (1. - ease(dip.min((dip - 0.46).abs()) / 0.21))
        };
    }
}

struct Flight {
    elapsed: f32,
    starts: [Vec2; 12],
    forward: Vec2,
    // Depth along the runner's line. Follow their progress only until
    // the flock has climbed clear, so turning to watch can't tow it.
    rear: f32,
}

impl Flight {
    fn landing(&self, centre: Vec2, i: usize) -> Vec2 {
        let spot = SPOTS[i];
        centre
            + (self.forward * (self.rear + spot.y * 0.78) + self.forward.perp() * spot.x)
                .clamp_length_max(4.65)
    }

    fn fly(&self, bird: &mut Bird, centre: Vec2, i: usize, dt: f32) {
        let u = (self.elapsed - STAGGER_S * i as f32) / AIR_S;
        if u <= 0. {
            return;
        }
        let end = self.landing(centre, i);
        if u >= 1. {
            // Peck where we landed. Marching back to the original spots
            // would send everyone through each other at the same moment.
            bird.feeding_spot = end;
            bird.at = end;
            bird.height = 0.;
            bird.spread = 0.;
            bird.pitch = 0.;
            bird.bank = 0.;
            return;
        }
        // One circuit between the climb and the flare. Use different
        // tracks and heights so wings don't all occupy the same plane.
        let orbit = ((u - 0.16) / 0.68).clamp(0., 1.);
        let angle = orbit * TAU + SPOTS[i].x * 0.54;
        let radius = 2.85 + SPOTS[i].y * 0.54;
        let radial = Vec2::from_angle(angle).rotate(self.forward);
        let ring = centre + radial * radius;
        let edge = u.min(1. - u);
        let at = if u < 0.5 { self.starts[i] } else { end }.lerp(ring, ease(edge / 0.16));
        if let Some(heading) = (at - bird.at).try_normalize() {
            bird.facing = bird.facing.rotate_towards(heading, 12. * dt).normalize();
        }
        bird.at = at;
        bird.height =
            (2.65 + 0.29 * SPOTS[i].y + 0.18 * (i as f32 * 4.1).sin()) * (PI * u).sin().powf(0.76);
        bird.spread = ease(edge / 0.054);
        bird.bank = ease((edge - 0.12) / 0.09) * 0.46;
        bird.pitch = (0.38 - 0.65 * ease(u * 1.25) + 0.61 * ease((u - 0.84) / 0.14)) * bird.spread;
        bird.beat = (bird.phase * 35. + i as f32).sin() * ease(edge / 0.1);
        bird.peck = 0.;
        bird.walking = 0.;
        bird.aside = None;
    }
}

#[derive(Component)]
pub(super) struct Flock {
    pub centre: Vec2,
    pub day: Option<i64>,
    pub birds: [Bird; 12],
    flight: Option<Flight>,
    rest: f32,
}

impl Flock {
    pub(super) fn new(centre: Vec2) -> Self {
        Self {
            centre,
            birds: std::array::from_fn(|i| Bird {
                at: centre + SPOTS[i],
                feeding_spot: centre + SPOTS[i],
                facing: Vec2::from_angle(2.4 * i as f32 + 2.88),
                bold: centre == BELLSTAND && i == 0,
                shade: 0.72 + (i * 3 % 7) as f32 * 0.09,
                phase: 1.37 * i as f32,
                ..default()
            }),
            day: None,
            flight: None,
            rest: 0.,
        }
    }

    pub(super) fn site(&self) -> &'static str {
        if self.centre == BELLSTAND {
            "Bellstand"
        } else {
            "Gradine"
        }
    }

    pub(super) fn airborne(&self) -> bool {
        self.flight.is_some()
    }

    /// The rising edge alone returns a sound origin. The bold bird stays
    /// in the ground loop even while its neighbours are in the air.
    pub(super) fn step(&mut self, feet: Option<Feet>, loaf: Option<Vec2>, dt: f32) -> Option<Vec3> {
        let mut cue = None;
        self.rest = (self.rest - dt).max(0.);
        if let Some(p) = feet
            && self.flight.is_none()
            && self.rest == 0.
            && p.velocity.length_squared() > RUN_MPS * RUN_MPS
            && self
                .birds
                .iter()
                .any(|b| !b.bold && p.near(b.at, 1.7) && p.velocity.dot(b.at - p.from) >= 0.)
        {
            let flying = self.birds.iter().filter(|b| !b.bold);
            let origin = flying.clone().map(|b| b.at).sum::<Vec2>() / flying.count() as f32;
            cue = Some(vec3(origin.x, 0.25, origin.y));
            self.flight = Some(Flight {
                elapsed: 0.,
                starts: self.birds.map(|b| b.at),
                forward: p.velocity.normalize(),
                rear: 0.,
            });
        }
        if let Some(flight) = &mut self.flight {
            flight.elapsed += dt;
            if flight.elapsed < 0.85
                && let Some(p) = feet
            {
                flight.rear = ((p.at - self.centre).dot(flight.forward) - 2.).clamp(-3.55, 0.);
            }
        }
        for (i, bird) in self.birds.iter_mut().enumerate() {
            bird.phase += dt * (0.92 + 0.017 * i as f32);
            if let Some(flight) = &self.flight
                && !bird.bold
            {
                flight.fly(bird, self.centre, i, dt);
            } else {
                bird.walk(feet, loaf, dt);
                if bird.at.distance_squared(self.centre) > 4.8 * 4.8 {
                    bird.at = self.centre + (bird.at - self.centre).clamp_length_max(4.8);
                    bird.aside = None;
                }
            }
        }
        if self
            .flight
            .as_ref()
            .is_some_and(|f| f.elapsed >= AIR_S + (SPOTS.len() - 1) as f32 * STAGGER_S)
        {
            self.flight = None;
            self.rest = 1.7;
        }
        cue
    }

    pub(super) fn parting(&self) -> bool {
        self.birds.iter().any(|b| b.aside.is_some())
    }
}
