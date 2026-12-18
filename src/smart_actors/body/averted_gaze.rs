//! People who will not look. A fresh pair of positions each frame, so a
//! speaker or a missing puppet releases both heads at once.

use super::{ActorId, BodyPoseState, ReflexState, eye_position};
use bevy::prelude::*;

#[cfg(test)]
mod tests;

// ID and the nearest free places around the built Lanthorn corner (XZ).
// The two people in each of the first two pairs stand about 2 m apart.
const PAIRS: [[(&str, Vec2); 2]; 4] = [
    // Warin Bluehand and Rohese Skell
    [
        ("e4bln", Vec2::new(-47.55, -5.20)),
        ("e2rhs", Vec2::new(-46.55, -3.40)),
    ],
    // Dunstan Pike and Gile Pike
    [
        ("amt4p", Vec2::new(-45.56, -5.44)),
        ("a2gpk", Vec2::new(-45.67, -3.47)),
    ],
    // Tobin Crake and Rohese Sparr
    [
        ("c5tbo", Vec2::new(-46.53, -5.45)),
        ("c7kbd", Vec2::new(-47.42, -4.26)),
    ],
    // Dunstan Hobbe and Noll Limeburn
    [
        ("bd7hb", Vec2::new(-45.52, -4.38)),
        ("b0nll", Vec2::new(-46.55, -4.56)),
    ],
];
pub(super) const RANGE_M: f32 = 6.0;

fn member(id: &ActorId) -> Option<(usize, usize)> {
    PAIRS.iter().enumerate().find_map(|(pair, ids)| {
        let side = ids.iter().position(|&(who, _)| who == id.0.as_str())?;
        Some((pair, side))
    })
}

// Node 464 is inside both outer walls (x = -45 and z = -6). The approach
// comes from the west. Only displace a visitor whose body reaches the
// masonry in these last few metres. The same point on the way out gives
// exactly the same result, even if a snapshot replaces the movement stream.
const LANTHORN: Vec2 = Vec2::new(-44.375, -6.625);
const LAST_STEPS: f32 = 4.4;

pub(in crate::smart_actors) fn clear_lanthorn(id: &ActorId, raw: Vec3) -> Vec3 {
    let delta = raw.xz() - LANTHORN;
    if delta.length_squared() >= LAST_STEPS * LAST_STEPS
        || (raw.y - cathedral_sim::WALK_Y as f32).abs() > 0.1
    {
        return raw;
    }
    // Leave half a metre for the arms and coat against either face.
    // Taper out inside the stone so even nearby points across the
    // transept or aisle wall stay exactly where the engine put them.
    let contact = (raw.x + 45.5).max(-5.5 - raw.z);
    let outside = (-43.5 - raw.x).min(raw.z + 7.5);
    if contact <= 0.0 || outside <= 0.0 {
        return raw;
    }
    let Some((pair, side)) = member(id) else {
        return raw;
    };
    // Measure progress along the approach, so a sideways nudge from the
    // crowd doesn't restart the step. The blend caps the slope at 1.25:
    // even the longest offset still lets the walker move forward.
    let t = (1.0 - delta.length() / LAST_STEPS)
        .min(contact)
        .min(outside / 0.875);
    let weight = 0.5 * (t + super::smoothstep(0.0, 1.0, t));
    let shift = (PAIRS[pair][side].1 - LANTHORN) * weight;
    raw + Vec3::new(shift.x, 0.0, shift.y)
}

#[derive(Default)]
pub(super) struct Encounters([[Option<Vec3>; 2]; PAIRS.len()]);

impl Encounters {
    pub(super) fn observe(&mut self, id: &ActorId, at: Vec3, reflex: &ReflexState, now: f64) {
        if let Some((pair, side)) = member(id)
            && !reflex.is_talking(id, now)
        {
            self.0[pair][side] = Some(at);
        }
    }

    pub(super) fn target(
        &self,
        id: &ActorId,
        root: &Transform,
        state: &BodyPoseState,
    ) -> Option<Vec3> {
        let (pair, side) = member(id)?;
        let here = self.0[pair][side]?;
        let apart = here - self.0[pair][1 - side]?;
        if apart.length_squared() >= RANGE_M * RANGE_M {
            return None;
        }
        let mut away = apart.with_y(0.0).try_normalize()?;
        // Face to face, looking directly away would put the target behind
        // the neck and gaze_aim would give up. Aim to the side instead and
        // let the normal clamp do the rest. Keep the last side through a
        // few degrees of head-on drift to avoid flipping at every step.
        if root.forward().dot(away) < 0.0 {
            let right = *root.right();
            let lateral = right.dot(away);
            let turn_right = if lateral.abs() < 0.05 {
                state.gaze_yaw < 0.0
            } else {
                lateral > 0.0
            };
            away = if turn_right { right } else { -right };
        }
        let eye = eye_position(here, state.rest.pelvis.scale.y);
        Some(eye + away + Vec3::Y * 14_f32.to_radians().tan())
    }
}

// At the same private shots as hammer_weather's screen positions and head
// vectors, record the eight propagated roots and the speech behind that
// frame. Read before the next lines are applied, including off-screen mates.
#[cfg(debug_assertions)]
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Shots<'w, 's> {
    added: Query<'w, 's, (), Added<bevy::render::view::screenshot::Screenshot>>,
    movement: Option<Res<'w, super::MovementInbox>>,
    mirror: Option<Res<'w, super::WorldMirror>>,
    actors: Query<
        'w,
        's,
        (
            &'static ActorId,
            &'static GlobalTransform,
            &'static BodyPoseState,
        ),
    >,
}

#[cfg(debug_assertions)]
impl Shots<'_, '_> {
    pub(super) fn record(&self, now: f64, reflex: &ReflexState) {
        if self.added.is_empty()
            || std::env::var_os("CATHEDRAL_DRIVE").is_none()
            || [
                "CATHEDRAL_DRIVE_GLANCES",
                "CATHEDRAL_HEADLESS",
                "CATHEDRAL_FAKE_BACKEND",
            ]
            .iter()
            .any(|key| std::env::var(key).as_deref() != Ok("1"))
        {
            return;
        }
        for (id, root, state) in &self.actors {
            if member(id).is_some() {
                let p = root.translation();
                let f = root.forward();
                // The latest engine sample can lead the rendered step.
                // Check the offset against it only at a settled stand.
                let Some(sample) = self
                    .movement
                    .as_ref()
                    .and_then(|inbox| inbox.0.get(id).map(|s| s.position))
                    .or_else(|| self.mirror.as_ref()?.actor(id).map(|a| a.position_m.into()))
                else {
                    continue;
                };
                debug!(target: "averted_gaze", seconds = now, actor = id.0.as_str(),
                    x = p.x, y = p.y, z = p.z, dx = f.x, dz = f.z,
                    sample_x = sample.x, sample_y = sample.y, sample_z = sample.z,
                    talking = reflex.is_talking(id, state.last_eval), blend = state.gaze_blend,
                    yaw = state.gaze_yaw.to_degrees(), "Pair at the Lanthorn");
            }
        }
    }
}
