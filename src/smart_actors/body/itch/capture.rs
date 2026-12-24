//! Half-second shutters can alias all six strokes. Photograph the actual
//! propagated joints without stopping the clock or setting a pose.

use super::*;
use crate::{
    session_log,
    smart_actors::{SmartActorSet, WorldClockState},
};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

pub(in crate::smart_actors) fn install(app: &mut App) {
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && std::env::var_os("CATHEDRAL_DRIVE_ITCH").is_some()
        && ["CATHEDRAL_HEADLESS", "CATHEDRAL_FAKE_BACKEND"]
            .iter()
            .all(|key| std::env::var(key).as_deref() == Ok("1"))
    {
        app.add_systems(
            PostUpdate,
            capture
                .after(TransformSystems::Propagate)
                .before_ignore_deferred(SmartActorSet::DrainBridge),
        );
    }
}

#[derive(Default)]
struct Shutter {
    taken: HashSet<(ActorId, &'static str)>,
    strokes: HashMap<ActorId, f32>,
}

fn capture(
    mut commands: Commands,
    clock: Res<WorldClockState>,
    actors: Query<(&ActorId, &BodyRig, &BodyPoseState)>,
    parts: Query<&GlobalTransform>,
    camera: Single<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    mut shutter: Local<Shutter>,
) {
    let (Some(session), Ok(list)) = (session_log::paths(), std::env::var("CATHEDRAL_DRIVE_ITCH"))
    else {
        return;
    };
    if !clock.present {
        return;
    }
    for (id, rig, state) in &actors {
        if !state.itch.active()
            || !list.split(',').any(|name| name == id.0.as_str())
            || !id.0.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            continue;
        }
        let (Some(beat), Ok(head), Ok(left), Ok(right)) = (
            state.itch.sample(state.last_eval, 0., state.seed),
            parts.get(rig.head),
            parts.get(rig.left_palm),
            parts.get(rig.right_palm),
        ) else {
            continue;
        };
        let at = head.translation();
        if camera.1.translation().distance(at) > 1.8 {
            continue;
        }
        let Ok(pixel) = camera.0.world_to_viewport(camera.1, at) else {
            continue;
        };
        if (pixel.x - 960.).abs() > 140. {
            continue;
        }
        let draw = beat.age - DRAW;
        let lower = draw - if beat.pinch { PINCH } else { 0. };
        let shot = if beat.age < 0.32 {
            "before"
        } else if (0.72..1.07).contains(&beat.age) {
            "lift"
        } else if (CONTACT + 0.08..DRAW - 0.04).contains(&beat.age) {
            match shutter.strokes.get(id) {
                None => {
                    shutter.strokes.insert(id.clone(), beat.stroke);
                    "rub"
                }
                Some(&previous) if (previous - beat.stroke).abs() > 0.95 => "back",
                _ => continue,
            }
        } else if beat.pinch && (0.64..0.91).contains(&draw) {
            "apart"
        } else if beat.pinch && (1.04..1.43).contains(&draw) {
            "pinch"
        } else if (0.22..0.55).contains(&lower) {
            "lower"
        } else {
            continue;
        };
        if !shutter.taken.insert((id.clone(), shot)) {
            continue;
        }
        let gap = left
            .transform_point(fingers::nail(-1.))
            .distance(right.transform_point(fingers::nail(1.)));
        let tip = right.transform_point(fingers::TIP);
        // In the log it says who it was: somebody close by may be the one under the crosshair.
        info!(target: "itch", actor = id.0.as_str(), shot, target = ?beat.target,
            seconds = state.last_eval, age = beat.age, stroke = beat.stroke,
            day = clock.day, fraction = clock.fraction, scale = clock.scale, office = clock.office.label(),
            x = at.x, z = at.z, tip_x = tip.x, tip_y = tip.y, tip_z = tip.z, gap,
            "Standing scratch");
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(
                session.screenshots.join(format!("{}_{shot}.png", id.0)),
            ));
    }
}
