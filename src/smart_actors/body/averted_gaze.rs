//! People who will not look. A fresh pair of positions each frame, so a
//! speaker or a missing puppet releases both heads at once.

use super::{ActorId, BodyPoseState, ReflexState, eye_position};
use bevy::prelude::*;

mod passage;
pub(crate) use passage::Visitors;

#[cfg(test)]
mod tests;

// Where a visitor steps out of the row and into the gap between the rows.
// The X coordinate lets the people at the closed end clear their neighbours
// before turning towards the street. Warin already stands at the open end.
#[derive(Clone, Copy)]
enum Passage {
    End,
    Wall(f32),
    Street(f32),
}

// ID, standing place (XZ), and path through the corner. The two people
// in each of the first two pairs stand about 2 m apart.
const PAIRS: [[(&str, Vec2, Passage); 2]; 4] = [
    // Warin Bluehand and Rohese Skell
    [
        ("e4bln", Vec2::new(-47.82, -5.57), Passage::End),
        ("e2rhs", Vec2::new(-46.94, -3.58), Passage::Street(-47.40)),
    ],
    // Dunstan Pike and Gile Pike
    [
        ("amt4p", Vec2::new(-45.49, -3.55), Passage::Street(-46.60)),
        ("a2gpk", Vec2::new(-45.38, -5.59), Passage::Wall(-45.86)),
    ],
    // Tobin Crake and Rohese Sparr
    [
        ("c5tbo", Vec2::new(-46.21, -3.10), Passage::Street(-46.21)),
        ("c7kbd", Vec2::new(-46.21, -5.59), Passage::Wall(-46.44)),
    ],
    // Dunstan Hobbe and Noll Limeburn
    [
        ("bd7hb", Vec2::new(-45.38, -4.375), Passage::Street(-46.40)),
        ("b0nll", Vec2::new(-47.015, -5.59), Passage::Wall(-47.25)),
    ],
];
pub(super) const RANGE_M: f32 = 6.0;

fn member(id: &ActorId) -> Option<(usize, usize)> {
    PAIRS.iter().enumerate().find_map(|(pair, ids)| {
        let side = ids.iter().position(|&(who, ..)| who == id.0.as_str())?;
        Some((pair, side))
    })
}

// Node 464 is inside both outer walls (x = -45 and z = -6). The approach
// comes from the west. The wall and the occupied row beside it share
// one narrow approach. This gives the path before allowing for other
// people walking through the same gap (see passage).
pub(in crate::smart_actors) const LANTHORN: Vec2 = Vec2::new(-44.375, -6.625);
const LAST_STEPS: f32 = 4.4;
const TURN: f32 = 3.0;

impl Passage {
    // Measure the walk along the real final edge. A straight blend to
    // each stand used to send Hobbe straight through a waiting Limeburn.
    // Both sides of the gap lead back to the same unaltered pavement.
    fn at(self, stand: Vec2, metres: f32) -> Vec2 {
        let (elbow, end, first) = match self {
            Self::End => return stand.lerp(Vec2::new(-48.28, -5.55), metres / TURN),
            Self::Wall(x) => (Vec2::new(x, -4.89), Vec2::new(-48.15, -4.89), 0.9),
            Self::Street(x) => (Vec2::new(x, -4.25), Vec2::new(-47.95, -4.25), 1.1),
        };
        // Round the bend across two ordinary movement ticks. The quadratic
        // matches the incoming and outgoing velocities at either end.
        let reach = 0.10;
        if metres <= first - reach {
            return stand.lerp(elbow, metres / first);
        }
        if metres >= first + reach {
            return elbow.lerp(end, (metres - first) / (TURN - first));
        }
        let a = elbow.lerp(stand, reach / first);
        let b = elbow.lerp(end, reach / (TURN - first));
        let t = (metres - first + reach) / (2. * reach);
        a.lerp(elbow, t).lerp(elbow.lerp(b, t), t)
    }
}

pub(in crate::smart_actors) fn clear_lanthorn(id: &ActorId, raw: Vec3) -> Vec3 {
    let delta = raw.xz() - LANTHORN;
    if delta.length_squared() >= LAST_STEPS * LAST_STEPS
        || (raw.y - cathedral_sim::WALK_Y as f32).abs() > 0.1
    {
        return raw;
    }
    // Node 464 has just one exit, towards 7718. Return to that lane
    // over the last 1.4 m. Widen the blend by a shoulder at the turn
    // so a small sideways crowd push can't reapply the whole sidestep.
    // The extra width tapers to zero on the street. Keep the original
    // clearance for the other face of the corner.
    const SHOULDER_ROOM: f32 = 0.30;
    let out = Vec2::new(-94., 25.).normalize();
    let distance = delta.length();
    let release = ((LAST_STEPS - distance) / (LAST_STEPS - TURN)).min(1.);
    let depth = -5.5 - LANTHORN.y - TURN * out.y;
    let face = (raw.x + 45.5) / depth;
    let aisle = (-5.5 + SHOULDER_ROOM * release - raw.z) / (depth + SHOULDER_ROOM);
    // Taper out inside the stone so points across either wall stay put.
    let outside = (-43.5 - raw.x).min(raw.z + 7.5);
    let weight = release.min(face.max(aisle)).min(outside / 0.875);
    if weight <= 0. {
        return raw;
    }
    let Some((pair, side)) = member(id) else {
        return raw;
    };
    let (_, stand, passage) = PAIRS[pair][side];
    let mut at = passage.at(stand, distance.min(TURN)) + out * (distance - TURN).max(0.);
    if let Passage::Wall(_) = passage {
        // A walker pressed inwards by the crowd has less ground to
        // cover along the street. Preserve that stagger at the mouth
        // of the aisle instead of lining everyone up abreast.
        let inward = (LANTHORN.y + distance * out.y - raw.z).clamp(0., 0.7);
        at += Vec2::new(1., -1.) * inward * ((distance - 2.2) / (TURN - 2.2)).clamp(0., 1.);
    }
    let p = raw.xz().lerp(at, weight);
    Vec3::new(p.x, raw.y, p.y)
}

/// The same on the pavement of the drawn city, which can lie up on a hill.
pub(in crate::smart_actors) fn clear_lanthorn_at(pavement: f32, id: &ActorId, raw: Vec3) -> Vec3 {
    clear_lanthorn(id, raw.with_y(raw.y - pavement)).with_y(raw.y)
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
    clock: Option<Res<'w, crate::smart_actors::WorldClockState>>,
    movement: Option<Res<'w, super::MovementInbox>>,
    mirror: Option<Res<'w, super::WorldMirror>>,
    joints: Query<'w, 's, &'static GlobalTransform>,
    actors: Query<
        'w,
        's,
        (
            &'static ActorId,
            &'static GlobalTransform,
            &'static super::BodyRig,
            &'static BodyPoseState,
        ),
    >,
}

#[cfg(debug_assertions)]
fn private_drive() -> bool {
    std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_GLANCES",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
        .iter()
        .all(|key| std::env::var(key).as_deref() == Ok("1"))
}

#[cfg(debug_assertions)]
impl Shots<'_, '_> {
    pub(super) fn record(&self, now: f64, reflex: &ReflexState) {
        let shot = !self.added.is_empty();
        let steps = std::env::var("CATHEDRAL_DRIVE_LANTHORN").as_deref() == Ok("1");
        if !(shot || steps) || !private_drive() {
            return;
        }
        for (id, root, rig, state) in &self.actors {
            if member(id).is_some() {
                let p = root.translation();
                let f = root.forward();
                // The latest engine sample can lead the rendered step.
                // Check the offset against it only at a settled stand.
                let motion = self.movement.as_ref().and_then(|inbox| inbox.0.get(id));
                let Some(sample) = motion
                    .map(|s| s.position)
                    .or_else(|| self.mirror.as_ref()?.actor(id).map(|a| a.position_m.into()))
                else {
                    continue;
                };
                let talking = reflex.is_talking(id, state.last_eval);
                if steps
                    && let Some(clock) = self.clock.as_deref()
                    && clock.present
                    && let Ok(head) = self.joints.get(rig.head)
                {
                    // Track the actual propagated roots between screenshots.
                    // Include the source sequence separately: two walkers can
                    // receive several ticks between consecutive rendered frames.
                    let look = head.forward();
                    debug!(target: "lanthorn_steps", seconds = now, fraction = clock.fraction,
                        actor = id.0.as_str(), x = p.x, y = p.y, z = p.z, dx = f.x, dz = f.z,
                        sample_x = sample.x, sample_y = sample.y, sample_z = sample.z,
                        seq = motion.map_or(0, |s| s.seq), talking = talking, blend = state.gaze_blend,
                        head_dx = look.x, head_dz = look.z, pitch = look.y.asin().to_degrees(),
                        "Lanthorn step");
                }
                if !shot {
                    continue;
                }
                debug!(target: "averted_gaze", seconds = now, actor = id.0.as_str(),
                    x = p.x, y = p.y, z = p.z, dx = f.x, dz = f.z,
                    sample_x = sample.x, sample_y = sample.y, sample_z = sample.z,
                    talking = talking, blend = state.gaze_blend,
                    yaw = state.gaze_yaw.to_degrees(), "Pair at the Lanthorn");
            }
        }
    }
}
