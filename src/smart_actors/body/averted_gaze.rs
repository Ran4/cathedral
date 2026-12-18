//! People who will not look. A fresh pair of positions each frame, so a
//! speaker or a missing puppet releases both heads at once.

use super::{ActorId, BodyPoseState, ReflexState, eye_position};
use bevy::prelude::*;

#[cfg(test)]
mod tests;

const PAIRS: [[&str; 2]; 4] = [
    ["e4bln", "e2rhs"], // Warin Bluehand and Rohese Skell
    ["amt4p", "a2gpk"], // Dunstan Pike and Gile Pike
    ["c5tbo", "c7kbd"], // Tobin Crake and Rohese Sparr
    ["bd7hb", "b0nll"], // Dunstan Hobbe and Noll Limeburn
];
pub(super) const RANGE_M: f32 = 6.0;

fn member(id: &ActorId) -> Option<(usize, usize)> {
    PAIRS.iter().enumerate().find_map(|(pair, ids)| {
        let side = ids.iter().position(|&who| who == id.0.as_str())?;
        Some((pair, side))
    })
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
                debug!(target: "averted_gaze", seconds = now, actor = id.0.as_str(),
                    x = p.x, y = p.y, z = p.z, dx = f.x, dz = f.z,
                    talking = reflex.is_talking(id, state.last_eval), blend = state.gaze_blend,
                    yaw = state.gaze_yaw.to_degrees(), "Pair at the Lanthorn");
            }
        }
    }
}
