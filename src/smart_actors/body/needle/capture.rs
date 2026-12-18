//! A drive's ordinary shot interval can miss the whole half-second of
//! contact. Photograph the already propagated bend once per variant.
//! Never stop the walk, move the camera or set a pose for the picture.

use super::*;
use crate::{session_log, smart_actors::WorldClockState};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

#[derive(SystemParam)]
pub(super) struct Shots<'w, 's> {
    commands: Commands<'w, 's>,
    clock: Option<Res<'w, WorldClockState>>,
    parts: Query<'w, 's, &'static GlobalTransform>,
    done: Local<'s, [bool; 2]>,
}

impl Shots<'_, '_> {
    pub(super) fn at_bend(&mut self, id: &ActorId, rig: &BodyRig, mason: bool, now: f64) {
        let index = usize::from(mason);
        if self.done[index]
            || std::env::var_os("CATHEDRAL_DRIVE").is_none()
            || !std::env::var("CATHEDRAL_DRIVE_NEEDLE")
                .is_ok_and(|ids| ids.split(',').any(|name| name == id.0.as_str()))
            || !["CATHEDRAL_HEADLESS", "CATHEDRAL_FAKE_BACKEND"]
                .iter()
                .all(|key| std::env::var(key).as_deref() == Ok("1"))
        {
            return;
        }
        let (Some(clock), Some(session), Ok(head), Ok(hips)) = (
            self.clock.as_deref(),
            session_log::paths(),
            self.parts.get(rig.head),
            self.parts.get(rig.pelvis),
        ) else {
            return;
        };
        let at = hips.translation();
        let along = (at.xz() - PINCH).dot(ALONG);
        if !clock.present || head.forward().y > -0.27 || along.abs() > 0.30 {
            return;
        }
        self.done[index] = true;
        let name = if mason { "palm" } else { "two_fingers" };
        debug!(target: "needle", actor = id.0.as_str(), shot = name, seconds = now,
            day = clock.day, fraction = clock.fraction, scale = clock.scale,
            x = at.x, z = at.z, pitch = head.forward().y.asin().to_degrees(), "Needle crossing");
        self.commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(
                session.screenshots.join(format!("{name}.png")),
            ));
    }
}
