//! Make room for simultaneous steps around the Lanthorn corner. The two
//! rows have an aisle, but two visitors can reach the same part of it in
//! the same tick. This is local to the eight roots in the presentation.

use super::{ActorId, LANTHORN, LAST_STEPS, PAIRS, Passage, TURN, clear_lanthorn_at, member};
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
    trace: Option<f64>,
    /// The height of the pavement at the corner.
    pub(in crate::smart_actors) pavement: f32,
}

impl Visitors {
    pub(in crate::smart_actors) fn begin(&mut self, _now: f64, snap: bool) {
        #[cfg(debug_assertions)]
        {
            self.trace = (std::env::var("CATHEDRAL_DRIVE_LANTHORN").as_deref() == Ok("1")
                && super::private_drive())
            .then_some(_now);
            // GlobalTransform and joints at the screenshot are from the
            // previous animation pass. Compare them to that same sweep
            // without either corner correction, never to the newest tick.
            if self.trace.is_some() {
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
        if self.trace.is_none()
            && position.xz().distance_squared(LANTHORN) > (LAST_STEPS + 2.).powi(2)
        {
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
        let clear = |raw| clear_lanthorn_at(self.pavement, id, raw);
        let path = clear(from).lerp(clear(to), t);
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
        separate(&self.last, &mut self.here, self.trace);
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
    distance: f32,
    inward: f32,
    offset: f32,
}

impl Foot {
    fn limit(&mut self) {
        // The narrow end of the aisle keeps a shoulder clear of the
        // masonry. Where the engine lane already hugs the wall, leave
        // at most 5 cm of lateral play on that side of the lane.
        self.shown.x = self.shown.x.min(self.path.x.max(-45.36));
        let edge = (self.raw.y - 0.05).clamp(-5.64 - (-47.75 - self.raw.x).clamp(0., 0.20), -5.64);
        self.shown.y = self.shown.y.max(self.path.y.min(edge));
        self.shown = self.path.move_towards(self.shown, self.room);
    }

    fn advance(&mut self, start: Self, end: &Step, t: f32, passage: Passage) {
        let path = start.path.lerp(end.path.xz(), t);
        let raw = start.raw.lerp(end.raw.xz(), t);
        let distance = raw.distance(LANTHORN);
        let offset = raw.distance(path);
        // Give back the sidestep before we run out of pavement. When
        // half the wall correction remains, keep a quarter of the sway.
        let keep = (offset / self.offset.max(1e-5)).min(1.);
        let side = (self.shown - self.path).move_towards(Vec2::ZERO, 0.35 * raw.distance(self.raw));
        // The wall row has to cross the mouth of the other row. Let it
        // yield sooner. Both budgets vanish at the stand and on the street.
        let reach = match passage {
            Passage::Wall(_) | Passage::End => 4.,
            Passage::Street(_) => 1.5,
        };
        let room = if end.walking {
            distance.min(reach * offset).min(0.90)
        } else {
            0.
        };
        *self = Self {
            raw,
            path,
            shown: path + keep * keep * side,
            room,
            distance,
            inward: self.distance - distance,
            offset,
        };
        self.limit();
    }

    fn share(&mut self, other: &mut Self, width: f32, stands: Vec2, turn_step: f32) -> bool {
        let room = self.room + other.room;
        if room == 0. {
            return false;
        }
        let raw = self.raw - other.raw;
        let nearer = self.distance.min(other.distance);
        // Release the gap gradually as the ordinary crowd takes over.
        // Retain a little space for the chord between visible steps.
        let reserve = room.min(0.60 * (LAST_STEPS - nearer).max(0.));
        let gap = width.min((raw.length() + 0.06_f32.min(0.25 * room)).max(reserve));
        let apart = self.shown - other.shown;
        let mut need = gap - apart.length();
        let mut n = apart.normalize_or(raw.normalize_or(Vec2::X));
        // If two close walkers rejoin the street facing across one
        // another, their interpolated chord can cut inside both ends.
        // Restore the component along their true separation in time
        // for the last uncorrected step.
        if nearer > TURN && raw.length_squared() < 1. {
            let axis = raw.normalize_or(n);
            let left = self.offset.max(other.offset);
            // Start turning into street order a full body spacing out.
            // A change of bearing must not swap sides in one pass. Only
            // the turn is gradual. The clearance above still applies now.
            let along = width.min(raw.length()) - 0.40 * (left - width).max(0.);
            let missing = (along - apart.dot(axis)).min(turn_step);
            if missing > need {
                need = missing;
                n = axis;
            }
        }
        if need <= 1e-4 {
            return false;
        }
        // Turn round the nearer shoulder towards the order at the
        // destination. The incoming order can be reversed at the stands.
        let inward = self.inward + other.inward;
        let guide = if nearer < TURN && inward > 0. {
            stands
        } else if nearer > TURN * 0.5 {
            raw
        } else {
            self.path - other.path
        }
        .normalize_or(n);
        let turn = n.perp_dot(guide);
        if nearer > TURN && inward < 0. {
            // Follow the street bearing continuously as the sidestep
            // runs out. A fixed turn can leave both shoulders crossed.
            n += n.perp() * turn;
        } else if n.dot(guide) < 0.90 {
            n += n.perp() * (0.40 * turn.signum());
        }
        self.shown += n * (need * self.room / room);
        other.shown -= n * (need * other.room / room);
        self.limit();
        other.limit();
        true
    }
}

fn separate(last: &Frame, here: &mut Frame, _from_seconds: Option<f64>) {
    // Slots are in PAIRS order, independent of how ECS visits the roots.
    // Keep the side acquired on the preceding step, including when both
    // uncorrected centres coincide. No history survives a replacement.
    let mut before = [Foot::default(); COUNT];
    let mut stride = 0.0_f32;
    let mut active = false;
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
            distance: from.raw.xz().distance(LANTHORN),
            offset: from.raw.xz().distance(from.path.xz()),
            ..default()
        };
        active |= s.path != s.raw || from.path != from.raw;
        // A visitor on the ordinary pavement can step towards another
        // who is still turning, even when only the former gets a tick.
        // Use the same neighbourhood when recording distant roots.
        if s.raw.xz().distance_squared(LANTHORN) < (LAST_STEPS + 1.).powi(2) {
            stride = stride
                .max(s.raw.distance(from.raw))
                .max(s.path.distance(from.path));
        }
    }
    if !active || stride == 0. {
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
    let turn_step = 0.20 * stride / count as f32;
    let mut feet = before;
    for k in 1..=count {
        let t = k as f32 / count as f32;
        for (i, s) in here.iter().enumerate() {
            let Some(s) = s else { continue };
            feet[i].advance(before[i], s, t, PAIRS[i / 2][i % 2].2);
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
                    let (_, a, lane_a) = PAIRS[i / 2][i % 2];
                    let (_, b_stand, lane_b) = PAIRS[j / 2][j % 2];
                    let mut stands = a - b_stand;
                    if matches!((lane_a, lane_b), (Passage::Wall(_), Passage::Wall(_))) {
                        // The deeper visitor must pass on the open side
                        // of the one turning into a place by the wall.
                        stands += stands.perp();
                    }
                    changed |= tail[0].share(b, width, stands, turn_step);
                }
            }
            if !changed {
                break;
            }
        }
        // The substeps are internal, not extra renders. The last part
        // becomes the next propagated sample after `from_seconds`.
        #[cfg(debug_assertions)]
        if let Some(from_seconds) = _from_seconds {
            for (i, foot) in feet.iter().enumerate() {
                if here[i].is_some() {
                    debug!(target: "lanthorn_path", from_seconds = from_seconds, part = k, total = count,
                        actor = PAIRS[i/2][i%2].0, raw_x = foot.raw.x, raw_z = foot.raw.y,
                        x = foot.shown.x, z = foot.shown.y, "Lanthorn substep");
                }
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
