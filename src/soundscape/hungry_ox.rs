//! The first person at the painted door. The room and its two outside
//! drinkers share an instant, even with no sound device or live loop.
use super::*;
use cathedral_sim::round::hungry_ox::{DOOR, OUTWARD_YAW};

#[cfg(test)]
mod tests;

pub(super) fn install(app: &mut App) {
    app.insert_resource(AreaBedGeometry::from_shipped_map())
        .init_resource::<OxHush>()
        .add_systems(Update, notice.in_set(SoundscapeSet::ProjectActivity));
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_systems(Startup, prepare_stool).add_systems(
            Update,
            play.after(notice).before_ignore_deferred(spawn_due_sounds),
        );
    }
}

/// Over the street, as the door is. The stool and the cough come from here, for the room is only
/// struck dumb by whoever stands at the painted door.
fn source() -> Vec3 {
    DOOR.as_vec3().with_y(1.35)
}

/// Where the listener hears the murmur of the room from, over the street: under the ox, at the door
/// to the Cut and at the bays to the lane from there, and in the room from the middle of it.
pub(super) fn murmur(listener: Vec3) -> Vec3 {
    crate::city::hungry_ox::heard_from(listener)
}

fn at_door(position: Vec3) -> bool {
    let delta = position - DOOR.as_vec3();
    if delta.y.abs() > 0.8 || delta.xz().length_squared() > 4.0 * 4.0 {
        return false;
    }
    // A very narrow lane. The tankard's own doorstep (node 821) is
    // inside that circle, as are several metres behind the Ox's wall.
    let outward = Quat::from_rotation_y(OUTWARD_YAW as f32) * Vec3::NEG_Z;
    let tankard = Vec2::new(-235.875, -355.125);
    delta.dot(outward) >= 0.0 && position.xz().distance_squared(tankard) > 1.2 * 1.2
}

/// Tied to presentation seconds, independent of clock speed, camera
/// direction and whether the virtualizer still owns the decoder.
#[derive(Resource, Default)]
pub(crate) struct OxHush(Option<f64>);

impl OxHush {
    pub(crate) fn age(&self, now: f64) -> Option<f64> {
        self.0.map(|start| now - start)
    }

    pub(super) fn gain(&self, now: f64) -> f32 {
        match self.age(now) {
            Some(t) if t < 3.0 => 0.10,
            // Give smooth_gain time to overshoot, then ease the target
            // back to the current (possibly changed) number of voices.
            Some(t) if t < 6.0 => 1.0 + 0.1 * (6.0 - t).min(1.0) as f32,
            _ => 1.0,
        }
    }
}

#[derive(Default)]
struct Visit {
    inside: bool,
    evening: Option<i64>,
}

fn notice(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    player: Query<(&Transform, &PlayerController)>,
    actors: Query<&GlobalTransform, With<ActorView>>,
    beds: Res<AreaBedGeometry>,
    mut loads: MessageReader<WorldLoaded>,
    mut visit: Local<Visit>,
    mut hush: ResMut<OxHush>,
    land: Land,
) {
    let arrival = player
        .single()
        .ok()
        .filter(|(body, controller)| !controller.flying && at_door(land.level(body.translation)));
    if loads.read().count() > 0 {
        *visit = Visit {
            inside: arrival.is_some(),
            evening: None,
        };
        *hush = OxHush::default();
        return;
    }
    let was_here = std::mem::replace(&mut visit.inside, arrival.is_some());
    let Some((body, controller)) = arrival else {
        return;
    };
    if was_here {
        return;
    }
    let Some(clock) =
        clock.filter(|c| c.present && matches!(c.office, Office::Lamplight | Office::Snuffing))
    else {
        return;
    };
    // The Snuffing crosses the civil day boundary at midnight.
    let evening = clock.day - i64::from(clock.fraction < Office::Watch.start_fraction());
    if visit.evening == Some(evening)
        || !actors
            .iter()
            .any(|a| beds.occupied_by("hungry_ox", land.level(a.translation())))
    {
        return;
    }
    visit.evening = Some(evening);
    let now = time.elapsed_secs_f64();
    *hush = OxHush(Some(now));
    debug!(target: "hungry_ox", seconds = now, evening = evening,
        x = body.translation.x, z = body.translation.z,
        speed = controller.horizontal_speed(), "Quiet at the painted door");
}

#[derive(Resource)]
struct Stool(Handle<AudioSource>);

fn prepare_stool(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    commands.insert_resource(Stool(sources.add(AudioSource {
        bytes: Arc::from(stool_wav()),
    })));
}

/// One short wooden drag. Rough floor contact excites the seat and
/// two legs. The low knock as the weight comes down kills the chatter.
/// Bake once on startup, just as for the iron at the common oven.
fn stool_wav() -> Vec<u8> {
    use std::f32::consts::TAU;
    const RATE: u32 = 22_050;
    let mut samples = Vec::with_capacity(RATE as usize);
    let mut seed = 0x78b2_d935_u32;
    let (mut low, mut high) = (0.0, 0.0);
    // Leave room to hear the sudden stop first.
    samples.resize((RATE * 32 / 100) as usize, 0.0);
    for i in 0..RATE * 68 / 100 {
        let t = i as f32 / RATE as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        low += 0.065 * (noise - low);
        high += 0.45 * (noise - high);
        let grit = high - low;
        let slide = (t / 0.025).min((0.42 - t) / 0.08).clamp(0.0, 1.0);
        let slip = 0.58 + 0.42 * (TAU * (27.0 * t - 19.0 * t * t)).sin();
        let wood = |s: f32| {
            (TAU * 162.0 * s).sin()
                + 0.46 * (TAU * 391.0 * s).sin()
                + 0.27 * (TAU * 708.0 * s).sin()
        };
        let hit = (t - 0.42).max(0.0);
        let knock = (hit * 750.0).min(1.0) * (-24.0 * hit).exp();
        samples.push(
            slide * slip * (0.56 * grit + 0.13 * wood(1.11 * t - 0.21 * t * t))
                + knock * (0.32 * wood(hit) + 0.23 * grit * (-80.0 * hit).exp()),
        );
    }
    pcm16_wav(&samples, RATE)
}

fn play(
    mut commands: Commands,
    hush: Res<OxHush>,
    stool: Res<Stool>,
    activity: Option<Res<AudioActivity>>,
    mut scheduled: ResMut<ScheduledSounds>,
    land: Land,
) {
    if !hush.is_changed() {
        return;
    }
    let Some(spawned_at) = hush.0 else { return };
    let base_gain = 0.56;
    let busy_gain = 0.15;
    let current_gain = base_gain
        * if activity.is_some_and(|a| a.busy) {
            busy_gain
        } else {
            1.0
        };
    commands.spawn((
        Name::new("Soundscape: stool at the Hungry Ox"),
        PlayingSoundscapeOneShot {
            spawned_at,
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(stool.0.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(current_gain))
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(24.0)),
        Transform::from_translation(land.over(source())),
    ));
    scheduled.push_shaped(
        spawned_at + 1.25,
        SoundscapeSound::WorkshopCough,
        land.over(source()),
        0.72,
        1.0,
    );
}
