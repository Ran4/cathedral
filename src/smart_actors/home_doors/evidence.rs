//! Private debug drive. The normal screenshot writer can take longer
//! than a stride. Release the shutter on the propagated threshold pose.
use super::*;
use crate::smart_actors::{SmartActorSet, WorldClockState, actors::ActorNameLabel};
use bevy::{
    pbr::Lightmap,
    render::view::screenshot::{Capturing, Screenshot, save_to_disk},
};

#[derive(Resource)]
struct Housemates(Vec<String>);

pub(super) fn install(app: &mut App) {
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_HOME_DOORS",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
        .iter()
        .all(|k| std::env::var(k).as_deref() == Ok("1"))
    {
        let pair = std::env::var("CATHEDRAL_DRIVE_HOUSEMATES").unwrap_or_default();
        app.insert_resource(Housemates(
            pair.split_whitespace().map(str::to_owned).collect(),
        ))
        .add_systems(
            PostUpdate,
            capture
                .after(TransformSystems::Propagate)
                .before(SmartActorSet::DrainBridge),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn capture(
    mut commands: Commands,
    shots: Query<(), (Added<Screenshot>, Without<Capturing>)>,
    time: Res<Time<Virtual>>,
    clock: Res<WorldClockState>,
    pair: Res<Housemates>,
    engine: NonSend<LocalEngine>,
    homes: Res<HomeDoors>,
    thresholds: Option<Res<Thresholds>>,
    eyes: Query<&GlobalTransform, With<PlayerCamera>>,
    actors: Query<(&ActorId, &GlobalTransform, &Visibility), With<ActorView>>,
    leaves: Query<
        (
            &GlobalTransform,
            &MeshMaterial3d<StandardMaterial>,
            Has<Lightmap>,
        ),
        With<HomeLeaf>,
    >,
    materials: Res<Assets<StandardMaterial>>,
    spill: Query<(&light::Spill, &SpotLight)>,
    labels: Query<(&ActorNameLabel, &Visibility)>,
    mut taken: Local<HashSet<&'static str>>,
) {
    let (Some(world), Some(thresholds), Ok(eye)) = (engine.world(), thresholds, eyes.single())
    else {
        return;
    };
    if !clock.present {
        return;
    }
    for (id, body, visibility) in &actors {
        if !matches!(id.0.as_str(), "p000v" | "danqn" | "g4ewt" | "g8rnn")
            && !pair.0.contains(&id.0)
        {
            continue;
        }
        let at = body.translation();
        let Some((actor, person)) = world.characters.get_key_value(id.0.as_str()) else {
            continue;
        };
        let Some(place) = world.places.home_of(actor) else {
            continue;
        };
        if eye.translation().distance(at) > 16.
            && eye.translation().distance(place.point.as_vec3()) > 10.
        {
            continue;
        }
        let entry = thresholds.get(place.point);
        let stage = homes.visits.get(id).map(|v| v.walk.stage);
        let (angle, bounce) = entry
            .and_then(|(leaf, d)| {
                let (wood, surface, lit) = leaves.get(leaf).ok()?;
                let angle = wood
                    .rotation()
                    .angle_between(d.pose(0.).rotation)
                    .to_degrees();
                let bounce = if lit {
                    materials.get(&surface.0)?.lightmap_exposure
                } else {
                    0.
                };
                Some((angle, bounce))
            })
            .unwrap_or_default();
        let mut frame = "drive";
        // A previous shutter can still be Added here. Permit consecutive
        // rendered poses, but always give a manual drive shot priority.
        if shots.is_empty() {
            let Some((_, door)) = entry else { continue };
            let front = (at - door.sill).dot(door.out);
            let crossing = (-0.2..0.32).contains(&front) && *visibility != Visibility::Hidden;
            frame = match (id.0.as_str(), stage) {
                ("p000v", None)
                    if person.is_walking()
                        && clock.day == 2
                        && (1.35..2.6).contains(&at.xz().distance(door.sill.xz())) =>
                {
                    "approach11"
                }
                ("p000v", Some(Stage::Enter)) if crossing && clock.day == 2 => "enter11",
                ("p000v", Some(Stage::Enter))
                    if clock.day == 2 && (12.0..45.0).contains(&angle) =>
                {
                    "swing11"
                }
                ("p000v", Some(Stage::Enter))
                    if clock.day == 2 && (49.0..75.0).contains(&angle) =>
                {
                    "wide11"
                }
                ("p000v", Some(Stage::Inside))
                    if clock.day == 2 && taken.contains("enter11") && angle > 80. =>
                {
                    "clear11"
                }
                ("p000v", Some(Stage::Inside))
                    if clock.day == 2
                        && taken.contains("enter11")
                        && (35.0..63.0).contains(&angle) =>
                {
                    "closing11"
                }
                ("p000v", Some(Stage::Inside))
                    if clock.day == 2
                        && taken.contains("enter11")
                        && (7.0..33.0).contains(&angle) =>
                {
                    "last11"
                }
                ("p000v", Some(Stage::Exit)) if crossing && clock.day == 3 => "out11",
                (_, Some(Stage::Exit)) if crossing && pair.0.first() == Some(&id.0) => "resident11",
                _ => continue,
            };
            if !taken.insert(frame) {
                continue;
            }
            let Some(session) = crate::session_log::paths() else {
                return;
            };
            let path = session.screenshots.join(format!("{frame}.png"));
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        }
        let label = labels
            .iter()
            .any(|(l, vis)| l.0 == *id && *vis != Visibility::Hidden);
        let lumens = entry
            .and_then(|(leaf, _)| spill.iter().find(|(mark, _)| mark.0 == leaf))
            .map_or(0., |(_, light)| light.intensity);
        debug!(target: "home_doors", seconds = time.elapsed_secs_f64(), frame = frame,
            day = clock.day, fraction = clock.fraction, office = clock.office.label(),
            scale = clock.scale, actor = id.0.as_str(), x = at.x, y = at.y, z = at.z,
            node = entry.map_or(0, |(_, d)| d.node), degrees = angle,
            spill_lm = lumens, door_lights = spill.iter().count(), brightness = clock.brightness,
            timber_gain = bounce,
            stage = ?stage, hidden = *visibility == Visibility::Hidden, label = label,
            "Household at screenshot");
    }
}
