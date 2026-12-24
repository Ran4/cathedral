//! Only the private screenshot drive requests these propagated joints.
use super::*;

pub(super) fn install(app: &mut App) {
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_WALL_REST",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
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

// Before the next engine poll, measure the frame being photographed.
// The resident sidecar has the corresponding unposed position and clock.
fn capture(
    shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
    time: Res<Time<Virtual>>,
    map: Option<Res<Frontages>>,
    mirror: Res<WorldMirror>,
    actors: Query<(&ActorId, &GlobalTransform, &BodyRig, &BodyPoseState, &Idler)>,
    parts: Query<&GlobalTransform>,
    camera: Single<(&Camera, &GlobalTransform), With<PlayerCamera>>,
) {
    if shots.is_empty() {
        return;
    }
    for (id, root, rig, state, idler) in &actors {
        if state.tier != PoseTier::A {
            continue;
        }
        let Some(at) = parts.get(rig.head).ok().and_then(|head| {
            camera
                .0
                .world_to_viewport(camera.1, head.translation())
                .ok()
        }) else {
            continue;
        };
        let point = |part, local| parts.get(part).unwrap().transform_point(local);
        let pelvis = point(rig.pelvis, Vec3::ZERO);
        let body = root.translation();
        let frame = idler.pose();
        let lane = mirror
            .actor(id)
            .and_then(|a| a.resident.as_ref()?.spot.as_ref())
            .and_then(|s| map.as_ref()?.0.get(s))
            .map_or(-1, |s| s.lane as i32);
        let [shoulder, heel, toe, plant] = frame.map_or([-1.; 4], |f| {
            let [up, down] = if f.right { [1, 0] } else { [0, 1] };
            let gap = |p: Vec3| (p.xz() - f.wall.point).dot(f.wall.out);
            let sole = |i: usize, z| point(rig.feet[i], vec3(0., -FOOT_HEIGHT, z));
            [
                gap(point(rig.torso, f.shoulder.extend(0.).zxy())),
                gap(sole(up, 0.058)),
                gap(sole(up, -0.168)),
                sole(down, 0.).y - f.wall.ground,
            ]
        });
        debug!(target: "wall_rest", seconds = time.elapsed_secs_f64(), actor = id.0.as_str(),
            x = at.x, y = at.y, lane, root_x = body.x, root_z = body.z,
            phase = frame.map_or(0., |f| f.progress), shift = pelvis.xz().distance(body.xz()),
            fold = frame.filter(|_| state.idle_arms.active()).map_or(0., |f| f.fold()),
            watch = frame.is_some_and(|f| f.passerby.is_some()),
            yaw = state.gaze_yaw, walk = state.walk_blend, shoulder, heel, toe, plant, "Wall rest");
    }
}
