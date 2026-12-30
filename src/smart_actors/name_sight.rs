//! Who the player sees, for the names over their heads.
//!
//! A name is drawn on the screen, and so over every wall between. Here it is asked whether
//! the player sees anything of the one it belongs to, past the same solids that stop the
//! crosshair. Who has just talked with the player keeps the name behind a wall, for their
//! words come over it too.

use std::collections::HashMap;

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    model::ActorId,
    targeting::{SIGHT_SLACK_M, ray_aabb_distance},
};
use crate::controller::{CollisionWorld, DynamicBarrier, SeeThrough};

#[cfg(test)]
mod tests;

/// So many people are looked for in one frame, first those who have waited longest. With
/// more of them near, each is looked for every few frames.
const LOOKS_A_FRAME: usize = 8;
/// A name takes so long to come or to go.
const FADE_S: f32 = 0.2;
/// So long after the last word between the two somebody still talks with the player.
const TALK_S: f32 = 10.0;
/// More names than this in the picture lie on top of each other. Then only so many of the
/// nearest keep theirs, and whoever the player looks at or talks with, until there are no
/// more than so few.
const CROWD: usize = 12;
const NEAREST_IN_A_CROWD: usize = 3;
const CROWD_IS_OVER: usize = 9;
/// Two names must be so many pixels apart before the one behind comes back, and may lie so far
/// over each other before it goes. In between it stays as it is, or a breath would make it blink.
const ROOM_PX: f32 = 6.0;
const TOUCH_PX: f32 = 3.0;
/// Of two who stand side by side the one with the name keeps it until the other is so much nearer.
const HEAD_START_M: f32 = 0.5;
/// A stranger's name fades with the distance. Weaker than the first of these it no longer takes
/// room from a name behind it, and it has to be stronger than the second to take it.
const FAINT: [f32; 2] = [0.4, 0.6];

/// The eyes and the chest, so far below the name.
const EYES_M: f32 = 0.3;
const CHEST_M: f32 = 0.6;
/// Either side of the chest from its middle.
const SIDE_M: f32 = 0.2;

/// What can stand between the player and somebody else: all that is solid, and the doors
/// and gates that are shut.
#[derive(SystemParam)]
pub(crate) struct Between<'w, 's> {
    solids: Option<Res<'w, CollisionWorld>>,
    barriers: Query<'w, 's, (&'static DynamicBarrier, &'static Transform), Without<SeeThrough>>,
}

impl Between<'_, '_> {
    /// Does it hide from `eye` all of the one whose name is at `name`? Who looks over a
    /// parapet or out from behind a post is not hidden.
    pub(super) fn hides(&self, eye: Vec3, name: Vec3) -> bool {
        let chest = name - Vec3::Y * CHEST_M;
        let side = (chest - eye).cross(Vec3::Y).normalize_or_zero() * SIDE_M;
        let body = [name - Vec3::Y * EYES_M, chest - side, chest + side];
        body.into_iter().all(|part| self.stops(eye, part))
    }

    /// Not counting what they lean on or stand in.
    fn stops(&self, eye: Vec3, part: Vec3) -> bool {
        let way = part - eye;
        let distance = way.length() - SIGHT_SLACK_M;
        let Some(along) = way.try_normalize().filter(|_| distance > 0.0) else {
            return false;
        };
        let wall = self.solids.as_ref();
        wall.is_some_and(|solids| solids.nearest_ray_hit(eye, along, distance).is_some())
            || self.barriers.iter().any(|(barrier, at)| {
                barrier.active
                    && ray_aabb_distance(eye, along, at.translation, barrier.half_size)
                        .is_some_and(|hit| hit < distance)
            })
    }
}

/// What the player last saw of everybody who is near enough to have a name.
#[derive(Default)]
pub(crate) struct NameSight {
    frame: u64,
    people: HashMap<ActorId, Person>,
    crowd: bool,
}

#[derive(Default)]
struct Person {
    /// The last frame in which they were near, and the last in which they were looked for.
    near: u64,
    looked: u64,
    seen: bool,
    /// How long they still count as talking with the player.
    talk_s: f32,
    /// From 0 to 1.
    shown: f32,
    /// How much of that there is room for in a crowd, while they are in the picture.
    room: Option<f32>,
    /// How much of it is left when it makes way for a nearer one, while it is in the picture, and
    /// whether it does.
    clear: Option<f32>,
    behind: bool,
}

/// A name on the screen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sign {
    /// In the pixels of the interface.
    pub(super) place: Rect,
    pub(super) distance_m: f32,
    /// From 0 to 1, by the distance alone.
    pub(super) strength: f32,
}

impl Sign {
    /// How many pixels are free between this and another, or how many they share if it is less
    /// than none.
    fn gap(&self, other: &Self) -> f32 {
        let apart = (self.place.center() - other.place.center()).abs();
        (apart - self.place.half_size() - other.place.half_size()).max_element()
    }
}

impl NameSight {
    /// How much there is to show of the names of these people, from 0 to 1. The nearest
    /// come first, with the place of the name of each. `seconds` have passed since the
    /// last frame. `talks` tells whether somebody talks with the player now, and is told
    /// whether they already did.
    pub(super) fn look(
        &mut self,
        people: &[(&ActorId, Vec3)],
        seconds: f32,
        hides: impl Fn(Vec3) -> bool,
        talks: impl Fn(&ActorId, bool) -> bool,
    ) -> Vec<f32> {
        self.frame += 1;
        let frame = self.frame;
        for &(id, _) in people {
            if let Some(person) = self.people.get_mut(id) {
                person.near = frame;
            } else {
                let near = Person {
                    near: frame,
                    ..default()
                };
                self.people.insert(id.clone(), near);
            }
        }
        self.people.retain(|_, person| person.near == frame);

        let mut waiting: Vec<_> = people.iter().collect();
        waiting.sort_by_key(|(id, _)| self.people[*id].looked);
        for &&(id, name) in waiting.iter().take(LOOKS_A_FRAME) {
            let Some(person) = self.people.get_mut(id) else {
                continue;
            };
            person.seen = !hides(name);
            // Whoever comes near in plain sight has their name at once.
            if person.looked == 0 && person.seen {
                person.shown = 1.0;
            }
            person.looked = frame;
        }

        let step = seconds / FADE_S;
        let shown = people.iter().map(|&(id, _)| {
            let Some(person) = self.people.get_mut(id) else {
                return 0.0;
            };
            person.talk_s = if talks(id, person.talk_s > 0.0) {
                TALK_S
            } else {
                (person.talk_s - seconds).max(0.0)
            };
            let whole = f32::from(person.seen || person.talk_s > 0.0);
            person.shown += (whole - person.shown).clamp(-step, step);
            person.shown
        });
        shown.collect()
    }

    /// Leaves of the names that `look` has just `shown` those that there is room for.
    /// `aimed` is who the player looks at. Those who are not `in_view` take none of it.
    pub(super) fn thin_out(
        &mut self,
        people: &[(&ActorId, Vec3)],
        shown: &mut [f32],
        seconds: f32,
        aimed: Option<&ActorId>,
        in_view: impl Fn(Vec3) -> bool,
    ) {
        let named = people.iter().zip(shown.iter());
        let named: Vec<bool> = named
            .map(|(&(_, name), shown)| *shown > 0.0 && in_view(name))
            .collect();
        let many = named.iter().filter(|named| **named).count();
        self.crowd = many > if self.crowd { CROWD_IS_OVER } else { CROWD };
        let step = seconds / FADE_S;
        let mut nearer = 0;
        for ((&(id, _), shown), named) in people.iter().zip(shown).zip(named) {
            let Some(person) = self.people.get_mut(id) else {
                continue;
            };
            let near = named && nearer < NEAREST_IN_A_CROWD;
            nearer += usize::from(near);
            let keeps = !self.crowd || near || aimed == Some(id) || person.talk_s > 0.0;
            let whole = f32::from(keeps);
            // Whoever comes into the picture has the name at once, or not at all.
            let before = person.room.unwrap_or(whole);
            let room = before + (whole - before).clamp(-step, step);
            person.room = named.then_some(room);
            *shown *= room;
        }
    }

    /// Of names that lie on top of each other the nearest stays, or that of whoever talks with the
    /// player, and those behind it fade. None moves: a name is over its own head, or it is not there. `signs` are where the names of
    /// these people would be, and none for those that nobody sees.
    pub(super) fn make_way(
        &mut self,
        people: &[(&ActorId, Vec3)],
        signs: &[Option<Sign>],
        shown: &mut [f32],
        seconds: f32,
    ) {
        let mut names: Vec<(f32, usize, Sign)> = Vec::new();
        for (i, (&(id, _), sign)) in people.iter().zip(signs).enumerate() {
            let Some(person) = self.people.get_mut(id) else {
                continue;
            };
            let Some(sign) = sign.filter(|_| shown[i] > 0.0) else {
                (person.clear, person.behind) = (None, false);
                continue;
            };
            // Whoever comes into the picture has no head start on those who are in it.
            let stands = person.clear.is_some() && !person.behind;
            let faint = sign.strength < FAINT[usize::from(!stands)];
            let mut turn = sign.distance_m;
            turn -= if stands { HEAD_START_M } else { 0.0 };
            turn += if faint { 1000.0 } else { 0.0 };
            // It is their words that the player reads.
            turn -= if person.talk_s > 0.0 { 2000.0 } else { 0.0 };
            names.push((turn, i, sign));
        }
        names.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));

        let step = seconds / FADE_S;
        let mut stay: Vec<Sign> = Vec::with_capacity(names.len());
        for (_, i, sign) in names {
            let Some(person) = self.people.get_mut(people[i].0) else {
                continue;
            };
            let stands = person.clear.is_some() && !person.behind;
            let free = if stands { -TOUCH_PX } else { ROOM_PX };
            person.behind = stay.iter().any(|nearer| sign.gap(nearer) < free);
            if !person.behind {
                stay.push(sign);
            }
            let whole = f32::from(!person.behind);
            // As in a crowd: at once, or not at all.
            let before = person.clear.unwrap_or(whole);
            let clear = before + (whole - before).clamp(-step, step);
            person.clear = Some(clear);
            shown[i] *= clear;
        }
    }
}
