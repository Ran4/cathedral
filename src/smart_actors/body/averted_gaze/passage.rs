//! Make room for simultaneous steps around the Lanthorn corner. The two
//! rows have an aisle, but two visitors can reach the same part of it in
//! the same tick. This is local to the eight roots in the presentation.

use super::{ActorId, LANTHORN, LAST_STEPS, PAIRS, clear_lanthorn, member};
use crate::smart_actors::model::WorldMirror;
use bevy::prelude::*;

const COUNT: usize = PAIRS.len() * 2;

#[derive(Clone, Copy)]
struct Step {
    entity: Entity,
    raw: Vec3,
    path: Vec3,
    shown: Vec2,
    walking: bool,
}

type Frame = [Option<Step>; COUNT];

#[derive(Default)]
pub(crate) struct Visitors {
    last: Frame,
    here: Frame,
    trace: bool,
}

impl Visitors {
    pub(in crate::smart_actors) fn begin(&mut self, _now: f64, snap: bool) {
        #[cfg(debug_assertions)]
        {
            self.trace = std::env::var("CATHEDRAL_DRIVE_LANTHORN").as_deref() == Ok("1")
                && super::private_drive();
            // GlobalTransform and joints at the screenshot are from the
            // previous animation pass. Compare them to that same sweep
            // without either corner correction, never to the newest tick.
            if self.trace {
                for (i, entry) in self.here.iter().enumerate() {
                    if let Some(s) = entry {
                        debug!(target: "lanthorn_motion", seconds = _now, actor = PAIRS[i/2][i%2].0,
                            x = s.shown.x, y = s.path.y, z = s.shown.y,
                            raw_x = s.raw.x, raw_y = s.raw.y, raw_z = s.raw.z, "Lanthorn interpolation");
                    }
                }
            }
        }
        self.last = std::mem::take(&mut self.here);
        if snap {
            self.last = default();
        }
    }

    fn slot(&self, id: &ActorId, position: Vec3) -> Option<usize> {
        // Leave the ordinary walk alone. Include a stationary neighbour
        // just beyond the end of the correction when testing clearance.
        if !self.trace && position.xz().distance_squared(LANTHORN) > (LAST_STEPS + 2.).powi(2) {
            return None;
        }
        member(id).map(|(pair, side)| pair * 2 + side)
    }

    pub(in crate::smart_actors) fn standing(
        &mut self,
        entity: Entity,
        id: &ActorId,
        path: Vec3,
        mirror: Option<&WorldMirror>,
    ) -> Vec3 {
        let Some(i) = self.slot(id, path) else {
            return path;
        };
        let raw = mirror
            .and_then(|m| m.actor(id))
            .map_or(path, |a| a.position_m.into());
        self.here[i] = Some(Step {
            entity,
            raw,
            path,
            shown: path.xz(),
            walking: false,
        });
        raw
    }

    pub(in crate::smart_actors) fn walking(
        &mut self,
        entity: Entity,
        id: &ActorId,
        from: Vec3,
        to: Vec3,
        t: f32,
    ) -> Vec3 {
        let raw = from.lerp(to, t);
        let Some(i) = self.slot(id, raw) else {
            return raw;
        };
        let path = clear_lanthorn(id, from).lerp(clear_lanthorn(id, to), t);
        self.here[i] = Some(Step {
            entity,
            raw,
            path,
            shown: path.xz(),
            walking: true,
        });
        path
    }

    pub(in crate::smart_actors) fn make_room(&mut self) -> impl Iterator<Item = (Entity, Vec2)> {
        separate(&self.last, &mut self.here);
        self.here
            .iter()
            .flatten()
            .filter_map(|s| (s.shown != s.path.xz()).then_some((s.entity, s.shown)))
    }
}

#[derive(Default, Clone, Copy)]
struct Foot {
    raw: Vec2,
    path: Vec2,
    shown: Vec2,
    room: f32,
}

impl Foot {
    fn limit(&mut self) {
        // Keep clear of the masonry. At the handoff the engine lane
        // can already run closer to the wall. Allow a return to that
        // lane, but never push someone farther into the stone.
        self.shown.x = self.shown.x.min(self.path.x.max(-45.36));
        let edge = self
            .raw
            .y
            .clamp(-5.64 - (-47.75 - self.raw.x).clamp(0., 0.26), -5.64);
        self.shown.y = self.shown.y.max(self.path.y.min(edge));
        self.shown = self.path.move_towards(self.shown, self.room);
    }

    fn advance(&mut self, start: Self, end: &Step, t: f32) {
        let path = start.path.lerp(end.path.xz(), t);
        let raw = start.raw.lerp(end.raw.xz(), t);
        let travel = raw.distance(self.raw);
        // Use the walker's progress, not the number of frames. A fast
        // turn leaves less of this step for returning to the path.
        let regain = (1.65 * travel - path.distance(self.path)).clamp(0., 0.65 * travel);
        let offset = (self.shown - self.path).move_towards(Vec2::ZERO, regain);
        let d = raw.distance(LANTHORN);
        // Zero at the stand and on unaltered pavement. Follow the
        // remaining offset through the final interpolated step, even
        // when only the first endpoint was beside the wall.
        let room = if end.walking {
            d.min(1.25 * raw.distance(path)).min(0.90)
        } else {
            0.
        };
        *self = Self {
            raw,
            path,
            shown: path + offset,
            room,
        };
        self.limit();
    }

    fn share(&mut self, other: &mut Self, width: f32) -> bool {
        let room = self.room + other.room;
        if room == 0. {
            return false;
        }
        let raw = self.raw - other.raw;
        // Keep a little spare space for the chord between rendered
        // positions. Fade it as we rejoin the ordinary crowd.
        let gap = width.min((raw.length() + 0.06_f32.min(0.25 * room)).max(room));
        let apart = self.shown - other.shown;
        let need = gap - apart.length();
        if need <= 1e-4 {
            return false;
        }
        let mut n = apart.normalize_or(raw.normalize_or(Vec2::X));
        // Someone overtaking in the same row needs to slip round the
        // leading shoulder before the two paths merge.
        if n.dot(raw) < -0.10 {
            n += n.perp() * (0.65 * n.perp_dot(raw).signum());
        }
        self.shown += n * (need * self.room / room);
        other.shown -= n * (need * other.room / room);
        self.limit();
        other.limit();
        true
    }
}

fn separate(last: &Frame, here: &mut Frame) {
    // Slots are in PAIRS order, independent of how ECS visits the roots.
    // Keep the side acquired on the preceding step, including when both
    // uncorrected centres coincide. No history survives a replacement.
    let mut before = [Foot::default(); COUNT];
    let mut stride = 0.0_f32;
    for (i, entry) in here.iter().enumerate() {
        let Some(s) = entry else { continue };
        let from = last[i]
            .as_ref()
            .filter(|p| s.walking && p.entity == s.entity && p.raw.distance(s.raw) < 1.)
            .unwrap_or(s);
        before[i] = Foot {
            raw: from.raw.xz(),
            path: from.path.xz(),
            shown: from.shown,
            room: 0.,
        };
        if s.path != s.raw || from.path != from.raw {
            stride = stride
                .max(s.raw.distance(from.raw))
                .max(s.path.distance(from.path));
        }
    }
    if stride == 0. {
        for (i, s) in here.iter_mut().enumerate() {
            if let Some(s) = s
                && s.path != s.raw
            {
                s.shown = before[i].shown;
            }
        }
        return;
    }

    // One slow render frame can span several engine ticks. Take small
    // steps rather than finding a new side from two crossed endpoints.
    let count = (stride / 0.04).ceil() as usize;
    let mut feet = before;
    for k in 1..=count {
        let t = k as f32 / count as f32;
        for (i, s) in here.iter().enumerate() {
            let Some(s) = s else { continue };
            feet[i].advance(before[i], s, t);
        }
        // A step to the side can bring a third person into reach. Bound
        // the work even if several visitors enter the gap at once.
        for _ in 0..12 {
            let mut changed = false;
            for i in 0..COUNT {
                let Some(me) = here[i] else { continue };
                let (others, tail) = feet.split_at_mut(i);
                for (j, b) in others.iter_mut().enumerate() {
                    let Some(other) = here[j] else { continue };
                    if (me.raw.y - other.raw.y).abs() > 0.1 {
                        continue;
                    }
                    // Allow for the wider pass between Hobbe and Limeburn.
                    let width = if (i, j) == (7, 6) { 0.87 } else { 0.66 };
                    changed |= tail[0].share(b, width);
                }
            }
            if !changed {
                break;
            }
        }
    }
    for (i, s) in here.iter_mut().enumerate() {
        if let Some(s) = s
            && feet[i].room > 0.
        {
            s.shown = feet[i].shown;
        }
    }
}
