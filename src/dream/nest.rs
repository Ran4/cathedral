//! Three things glimmer in the fog over the town, and a raven cannot leave them alone. It takes
//! one in its bill and carries it to the nest on the scaffold. What lies there lies there also
//! the next time that the sleeper is a raven.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::{
    math::{vec2, vec3},
    prelude::*,
};

use cathedral_backends::save::Dreams;

use super::{flight::Perch, tower::Tug};
use crate::city::north_tower::ROOST;

/// A coin, a piece of blue glass, a spoon, a ring, a thimble and a key.
pub(super) const KINDS: usize = 6;
/// What lies out there first: the coin that one has paid with, and the key to one's own room.
const ORDER: [usize; KINDS] = [0, 5, 1, 2, 3, 4];
/// So many of them lie in the town in one dream.
pub(super) const TONIGHT: usize = 3;
/// One of them lies near by, one over the roofs, and one far off.
const NEAR: [Vec2; 3] = [vec2(-22.0, 122.0), vec2(20.0, 118.0), vec2(-40.0, 150.0)];
const OVER_THE_ROOFS: [Vec2; 3] = [vec2(-4.0, 250.0), vec2(229.7, 91.6), vec2(-209.0, 39.8)];
const FAR: [Vec2; 4] = [
    vec2(-294.0, 219.65),
    vec2(-24.5, 340.0),
    vec2(-217.8, -255.6),
    vec2(10.5, -440.0),
];
/// As far as the bill reaches from the eyes of a bird that stands, and of one that flies by.
const REACH_M: f32 = 1.0;
const SWOOPS_M: f32 = 1.35;
/// Seconds to get hold of it, and to lay it down.
const TAKES_S: f32 = 0.4;
const LAYS_S: f32 = 0.9;
/// How heavy it flies with one of them, beside what the wings could carry.
pub(super) const LOAD: f32 = 0.12;

/// The nest, over the floor of the level church: a heap of sticks on the topmost boards of the
/// scaffold, beside the seats and under the rail.
pub(super) const NEST: Vec3 = vec3(ROOST.x - 2.9, ROOST.y - 1.05, ROOST.z - 0.72);
pub(super) const WIDE: f32 = 0.46;
const HIGH: f32 = 0.19;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Place {
    /// Out in the town.
    Lies,
    Bill,
    Nest,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Thing {
    pub kind: usize,
    /// Where it lay when the dream began.
    pub at: Vec3,
    pub place: Place,
}

/// The dreams that the sleeper has had: what lies in the nest, and when the next one comes. It
/// is saved with the town.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Brought(pub Dreams);

impl Brought {
    /// Somebody falls asleep on this night, and dreams or not. On the first always, then after one
    /// to three nights without, so never on two in a row and on every third or so. Whoever wakes
    /// and falls asleep again on the same night does not dream once more.
    pub(super) fn falls_asleep(&mut self, night: i64) -> bool {
        let Dreams { had, nights, last, .. } = &mut self.0;
        if last.replace(night) == Some(night) {
            return false;
        }
        let dreams = *had == 0 || *nights > (*had * 7 + *had / 3) % 3;
        if !dreams {
            *nights += 1;
        }
        dreams
    }

    /// One is over, and this lies in the nest.
    pub(super) fn woke(&mut self, nest: u8) {
        self.0 = Dreams {
            nest,
            had: self.0.had + 1,
            nights: 0,
            ..self.0
        };
    }
}

#[derive(Clone, Debug)]
pub(super) struct Hoard {
    pub things: [Thing; TONIGHT],
    /// What lay in the nest already.
    pub before: u8,
    /// Seconds that the bill has been at it.
    busy: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Heard {
    Takes(Vec3),
    /// Laid down in the nest.
    Lays(Vec3),
}

impl Hoard {
    /// What lies in the town in this dream. `under` is how high it is there.
    pub fn of(brought: Brought, under: impl Fn(Vec2) -> f32) -> Self {
        let n = brought.0.had as usize;
        let spots = [
            NEAR[n % NEAR.len()],
            OVER_THE_ROOFS[n % OVER_THE_ROOFS.len()],
            FAR[n % FAR.len()],
        ];
        // Before anything else what the nest does not have yet.
        let has = |kind: &usize| brought.0.nest & (1 << kind) != 0;
        let (old, new): (Vec<_>, Vec<_>) = ORDER.into_iter().partition(has);
        let mut kinds = new.into_iter().chain(old);
        let things = spots.map(|at| Thing {
            kind: kinds.next().expect("more kinds than places"),
            at: at.extend(under(at)).xzy(),
            place: Place::Lies,
        });
        Self {
            things,
            before: brought.0.nest,
            busy: 0.0,
        }
    }

    pub fn carries(&self) -> Option<usize> {
        self.things
            .iter()
            .position(|thing| thing.place == Place::Bill)
    }

    pub fn lying(&self) -> impl Iterator<Item = &Thing> {
        self.things
            .iter()
            .filter(|thing| thing.place == Place::Lies)
    }

    /// Everything that lies in the nest by now.
    pub fn kinds(&self) -> u8 {
        let laid = self
            .things
            .iter()
            .filter(|thing| thing.place == Place::Nest);
        laid.fold(self.before, |all, thing| all | 1 << thing.kind)
    }

    /// Where a bird that comes from here stands to take one of them.
    pub fn perches(&self, from: Vec3, under: impl Fn(Vec2) -> f32) -> impl Iterator<Item = Perch> {
        let free = self.carries().is_none();
        self.lying().filter(move |_| free).map(move |thing| {
            let back = (from - thing.at).with_y(0.0).normalize_or(Vec3::Z) * 0.5;
            let feet = thing.at + back;
            // Beside a step or a kerb it stands where the thing is.
            let floor = under(feet.xz());
            let even = (floor - thing.at.y).abs() < 0.2;
            Perch {
                feet: if even {
                    feet.with_y(floor)
                } else {
                    thing.at + back * 0.2
                },
                looks: thing.at,
            }
        })
    }

    /// The bill is open, and may get hold of something.
    pub fn take(
        &mut self,
        eyes: Vec3,
        look: Vec3,
        sits: bool,
        dt: f32,
        mut heard: impl FnMut(Heard),
    ) -> Option<Tug> {
        if self.carries().is_some() {
            return None;
        }
        let reach = if sits { REACH_M } else { SWOOPS_M };
        let near = |thing: &&mut Thing| {
            let to = thing.at - eyes;
            let seen = !sits || to.normalize_or_zero().dot(look) > 0.45;
            thing.place == Place::Lies && to.length() < reach && seen
        };
        let Some(thing) = self.things.iter_mut().find(near) else {
            self.busy = 0.0;
            return None;
        };
        self.busy += dt;
        // One that flies by has it at once, or not at all.
        let done = if sits { self.busy / TAKES_S } else { 1.0 };
        let at = thing.at;
        if done >= 1.0 {
            thing.place = Place::Bill;
            self.busy = 0.0;
            heard(Heard::Takes(at));
        }
        Some(Tug { at, done })
    }

    /// The bird stands by the nest with something, and lays it down.
    pub fn lay(&mut self, nest: Vec3, dt: f32, mut heard: impl FnMut(Heard)) -> Option<Tug> {
        let carried = self.carries()?;
        self.busy += dt;
        let done = (self.busy / LAYS_S).min(1.0);
        if done >= 1.0 {
            self.things[carried].place = Place::Nest;
            self.busy = 0.0;
            heard(Heard::Lays(nest));
        }
        Some(Tug { at: nest, done })
    }
}

/// How a thing of this kind lies in the nest, from the middle of it.
pub(super) fn in_the_nest(kind: usize) -> Transform {
    let way = Vec2::from_angle(kind as f32 * TAU / KINDS as f32 + 0.4) * 0.15;
    Transform::from_translation(vec3(way.x, -0.045, way.y)).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        kind as f32 * 2.1,
        0.3,
        -0.2,
    ))
}

fn even(n: usize, of: usize) -> f32 {
    ((n as f32 * 12.9898 + of as f32 * 78.233).sin() * 43_758.547).rem_euclid(1.0)
}

/// Sticks laid round and round, and hay within them. Its middle is the top of the hay.
pub(super) fn nest() -> Mesh {
    let mut all: Option<Mesh> = None;
    let mut add = |mesh: Mesh| match &mut all {
        Some(all) => all.merge(&mesh).expect("sticks are all alike"),
        None => all = Some(mesh),
    };
    for n in 0..84 {
        let [along, out, up, tilt, long] = [0, 1, 2, 3, 4].map(|of| even(n, of));
        let level = n as f32 / 84.0;
        let angle = along * TAU;
        let out = WIDE * (0.72 + 0.16 * level) + 0.07 * (out - 0.5);
        let long = 0.34 + 0.34 * long;
        let stick = Cylinder::new(0.0055 + 0.005 * up, long)
            .mesh()
            .resolution(5)
            .build();
        let lies = Quat::from_rotation_y(-angle)
            * Quat::from_euler(EulerRot::YXZ, 0.5 * (tilt - 0.5), 0.0, 0.34 * (up - 0.5))
            * Quat::from_rotation_x(FRAC_PI_2);
        let at = vec3(
            angle.cos() * out,
            -HIGH + level * (HIGH + 0.05),
            angle.sin() * out,
        );
        add(stick.transformed_by(Transform::from_translation(at).with_rotation(lies)));
    }
    let hay = ConicalFrustum {
        radius_top: WIDE * 0.66,
        radius_bottom: WIDE * 0.5,
        height: 0.1,
    };
    let hay = hay.mesh().resolution(14).build();
    add(hay.translated_by(Vec3::NEG_Y * 0.12));
    all.expect("a nest of sticks")
}

/// Its shape, its colour, and the light that is thrown back from it.
pub(super) fn shape(kind: usize) -> (Mesh, Color, Color) {
    let gold = Color::linear_rgb(0.83, 0.55, 0.16);
    let silver = Color::linear_rgb(0.72, 0.74, 0.78);
    let bar = |from: Vec3, to: Vec3, radius: f32| {
        let bar = Cylinder::new(radius, from.distance(to))
            .mesh()
            .resolution(8)
            .build();
        bar.transformed_by(
            Transform::from_translation(from.midpoint(to))
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, (to - from).normalize())),
        )
    };
    let join = |mut whole: Mesh, more: Vec<Mesh>| {
        for part in more {
            whole.merge(&part).expect("parts of one thing are alike");
        }
        whole
    };
    let ring = |within: f32, thick: f32| {
        let ring = Torus {
            minor_radius: thick,
            major_radius: within + thick,
        };
        ring.mesh().minor_resolution(8).major_resolution(20).build()
    };
    let (mesh, colour) = match kind {
        0 => (
            Cylinder::new(0.016, 0.0028).mesh().resolution(20).build(),
            gold,
        ),
        1 => {
            // Three-sided, and thin at one end.
            let glass = ConicalFrustum {
                radius_top: 0.006,
                radius_bottom: 0.023,
                height: 0.052,
            };
            let glass = glass.mesh().resolution(3).build();
            let lies = Transform::from_rotation(Quat::from_rotation_z(1.35))
                .with_scale(vec3(0.5, 1.0, 1.0));
            (
                glass.transformed_by(lies),
                Color::linear_rgb(0.08, 0.22, 0.78),
            )
        }
        2 => {
            let bowl = Sphere::new(0.017).mesh().uv(14, 8);
            let bowl = bowl.transformed_by(
                Transform::from_xyz(0.045, 0.002, 0.0).with_scale(vec3(1.35, 0.35, 1.0)),
            );
            let stem = bar(vec3(-0.06, 0.006, 0.0), vec3(0.025, 0.002, 0.0), 0.0026);
            let end = Sphere::new(0.005).mesh().uv(8, 6);
            (
                join(
                    bowl,
                    vec![stem, end.translated_by(vec3(-0.062, 0.006, 0.0))],
                ),
                silver,
            )
        }
        3 => (ring(0.0085, 0.0017), gold),
        4 => {
            let cap = ConicalFrustum {
                radius_top: 0.0075,
                radius_bottom: 0.0105,
                height: 0.021,
            };
            let cap = cap.mesh().resolution(14);
            let rim = ring(0.0095, 0.0013).translated_by(Vec3::NEG_Y * 0.0105);
            (join(cap.build(), vec![rim]), silver)
        }
        _ => {
            let bow = ring(0.011, 0.0028).translated_by(vec3(-0.044, 0.0, 0.0));
            let stem = bar(vec3(-0.03, 0.0, 0.0), vec3(0.046, 0.0, 0.0), 0.0032);
            let bits = [0.030, 0.041].map(|x| {
                let bit = Cuboid::new(0.006, 0.0035, 0.016).mesh().build();
                bit.translated_by(vec3(x, 0.0, 0.009))
            });
            let [one, other] = bits;
            (
                join(bow, vec![stem, one, other]),
                Color::linear_rgb(0.62, 0.45, 0.20),
            )
        }
    };
    // There is nothing for the metal to mirror in a dream, so it has a little light of its own.
    let own = colour.to_linear() * 0.55;
    (mesh, colour, Color::LinearRgba(own.with_alpha(1.0)))
}

/// What the light of it does in the fog: how strong it is, and in which colour.
pub(super) fn glint(kind: usize, seconds: f32) -> (f32, Vec3) {
    let hue = match kind {
        1 => vec3(0.45, 0.72, 1.0),
        2 | 4 => vec3(0.90, 0.95, 1.0),
        _ => vec3(1.0, 0.86, 0.50),
    };
    // It catches the light now and then, and each in its own time.
    let turns = (seconds * (1.9 + 0.23 * kind as f32) + kind as f32 * 1.7).sin();
    (0.16 + 0.34 * turns.max(0.0).powi(6), hue)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn what_is_laid_in_the_nest_lies_there_in_the_next_dream() {
        let mut brought = Brought::default();
        for dream in 1..=4_u32 {
            let mut hoard = Hoard::of(brought, |_| 3.0);
            let kinds = hoard.things.map(|thing| thing.kind);
            assert!(kinds[0] != kinds[1] && kinds[1] != kinds[2] && kinds[0] != kinds[2]);
            if dream <= 2 {
                // Nothing twice, as long as there is something new.
                assert!(kinds.iter().all(|kind| brought.0.nest & (1 << kind) == 0));
            }
            for n in 0..TONIGHT {
                let at = hoard.things[n].at;
                let perch = hoard
                    .perches(at + vec3(0.0, 5.0, 9.0), |_| 3.0)
                    .next()
                    .unwrap();
                let eyes = perch.feet + Vec3::Y * 0.42;
                let look = (at - eyes).normalize();
                let mut heard = None;
                let mut seconds = 0.0;
                while hoard.carries().is_none() {
                    assert!(
                        hoard
                            .take(eyes, look, true, DT, |one| heard = Some(one))
                            .is_some()
                    );
                    seconds += DT;
                    assert!(seconds < 1.0);
                }
                assert_eq!(heard, Some(Heard::Takes(at)));
                // The bill is full.
                assert!(hoard.take(eyes, look, true, DT, |_| ()).is_none());
                assert_eq!(hoard.perches(at, |_| 3.0).count(), 0);
                while hoard.lay(NEST, DT, |one| heard = Some(one)).is_some() {}
                assert_eq!(heard, Some(Heard::Lays(NEST)));
            }
            brought.woke(hoard.kinds());
            assert_eq!(brought.0.had, dream);
            assert_eq!(brought.0.nest.count_ones(), (dream * 3).min(KINDS as u32));
        }
    }

    #[test]
    fn the_first_night_has_a_dream_and_then_about_every_third() {
        let mut brought = Brought::default();
        let nights: Vec<bool> = (0..90)
            .map(|night| {
                let dreams = brought.falls_asleep(night);
                if dreams {
                    brought.woke(0);
                }
                // Up once in the night, and to bed again.
                assert!(!brought.falls_asleep(night));
                dreams
            })
            .collect();
        assert!(nights[0]);
        assert!(nights.windows(2).all(|two| two != [true, true]));
        assert!(nights.windows(4).all(|four| four.contains(&true)));
        let all = nights.iter().filter(|dreams| **dreams).count();
        assert!((26..=34).contains(&all), "{all}");
    }

    #[test]
    fn a_bird_that_swoops_by_has_it_at_once() {
        let mut hoard = Hoard::of(Brought::default(), |_| 0.0);
        let at = hoard.things[1].at;
        let past = at + vec3(0.6, 0.9, 0.0);
        assert!(
            hoard
                .take(past + Vec3::X, Vec3::X, false, DT, |_| ())
                .is_none()
        );
        assert!(hoard.take(past, Vec3::X, false, DT, |_| ()).is_some());
        assert_eq!(hoard.carries(), Some(1));
    }
}
