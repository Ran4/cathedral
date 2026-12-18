//! One shared look into the wind at the Wickmarket. The changing light is
//! measured in town minutes. The people take their time in ordinary seconds.

use super::{
    ActorId, ActorView, BodyPoseState, PoseTier, ReflexState, eye_position, gaze_aim, hash01,
};
use crate::{
    controller::{CollisionWorld, PlayerCamera},
    smart_actors::{
        SmartActorSet, WorldClockState, local_engine::LocalEngine, saving::WorldLoaded,
    },
    weather::{SmoothedWeather, WorldWeatherState},
};
use bevy::{
    camera::primitives::MeshAabb,
    ecs::system::SystemParam,
    math::{Affine3A, bounding::Aabb3d},
    picking::mesh_picking::ray_cast::ray_aabb_intersection_3d,
    prelude::*,
};
use cathedral_sim::{Office, SETTLED_SPEED_MPS};
use std::collections::{HashMap, VecDeque};

#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    // Update has just smoothed the last published weather. Read it with
    // its own clock and cast, before the bridge publishes another sample.
    app.add_systems(PostStartup, collect_awnings).add_systems(
        PostUpdate,
        watch
            .after(TransformSystems::Propagate)
            .before_ignore_deferred(SmartActorSet::DrainBridge),
    );
    #[cfg(debug_assertions)]
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_GLANCES",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
        .iter()
        .all(|key| std::env::var(key).as_deref() == Ok("1"))
    {
        app.add_systems(
            PostUpdate,
            capture.after(TransformSystems::Propagate).before(watch),
        );
    }
}

const WINDOW_MIN: f64 = 10.0;
const CLOUD_CHANGE: f32 = 0.10;
const VIEW_M: f32 = 120.0;

#[derive(Debug)]
struct Glance {
    at: Vec3,
    start: f64,
    end: f64,
}

#[derive(Debug, Default)]
pub(super) struct Glances {
    samples: VecDeque<(f64, f32)>,
    last_minute: Option<f64>,
    peak: Option<f32>,
    looks: HashMap<Entity, Glance>,
}

impl Glances {
    fn observe(
        &mut self,
        clock: &WorldClockState,
        sky: Option<&SmoothedWeather>,
        loaded: bool,
        now: f64,
    ) -> Option<Dir3> {
        let open = clock.present
            && matches!(
                clock.office,
                Office::Dayspring | Office::HighWick | Office::Waning
            );
        let minute = (clock.day as f64 + clock.fraction) * 1440.0;
        if self.last_minute.is_some_and(|t| {
            loaded || !open || sky.is_none() || !(0.0..=WINDOW_MIN).contains(&(minute - t))
        }) {
            *self = default();
        }
        let sky = sky.filter(|_| open)?;
        self.looks.retain(|_, glance| now < glance.end);
        if self.last_minute.replace(minute) == Some(minute) {
            return None;
        }

        // Expiring the original low mid-front must not restart the wave.
        // Wait for the sky to lighten by as much as it darkened to start it.
        let cloud = sky.cloud_cover;
        if let Some(peak) = &mut self.peak {
            *peak = peak.max(cloud);
            if cloud > *peak - CLOUD_CHANGE {
                return None;
            }
            self.peak = None;
        }

        // Rolling minimum. A newer, equally low reading always outlasts
        // the older one. Keep the exact time even for a very brief dip.
        while self
            .samples
            .front()
            .is_some_and(|(t, _)| minute - t > WINDOW_MIN)
        {
            self.samples.pop_front();
        }
        while self.samples.back().is_some_and(|&(_, c)| c >= cloud) {
            self.samples.pop_back();
        }
        if self
            .samples
            .front()
            .is_none_or(|&(_, low)| cloud <= low + CLOUD_CHANGE)
        {
            self.samples.push_back((minute, cloud));
            return None;
        }
        self.samples.clear();
        self.looks.clear();
        self.peak = Some(cloud);
        let wind = sky.wind.try_normalize()?;
        Dir3::new(Vec3::new(-wind.x, 25.0_f32.to_radians().tan(), -wind.y)).ok()
    }

    fn start(&mut self, mut crowd: Vec<Observer>, now: f64) {
        crowd.sort_by(|a, b| {
            a.distance_sq
                .total_cmp(&b.distance_sq)
                .then(a.seed.cmp(&b.seed))
        });
        let first = crowd.iter().position(|o| !o.chandler);
        let chandler = crowd.iter().position(|o| o.chandler);
        for (i, person) in crowd.into_iter().enumerate() {
            // A short ripple leaves time for the heads to be up together.
            let delay = f64::from(hash01(person.seed, 58));
            let delay = if Some(i) == first {
                0.25 * delay
            } else if Some(i) == chandler {
                0.9 + 0.35 * delay
            } else {
                1.65 + 0.9 * delay
            };
            let start = now + delay;
            let end = start + 2.0 + 2.0 * f64::from(hash01(person.seed, 59));
            self.looks.insert(
                person.entity,
                Glance {
                    at: person.at,
                    start,
                    end,
                },
            );
        }
    }

    pub(super) fn target(
        &mut self,
        entity: Entity,
        state: &BodyPoseState,
        speed: f32,
        now: f64,
        occupied: bool,
    ) -> Option<Vec3> {
        let look = self.looks.get(&entity)?;
        if now < look.start {
            return None;
        }
        // A brief interruption must not make the head go up twice.
        if occupied || speed >= SETTLED_SPEED_MPS as f32 || !free(state, now) {
            self.looks.remove(&entity);
            return None;
        }
        (now < look.end).then_some(look.at)
    }
}

fn free(state: &BodyPoseState, now: f64) -> bool {
    state.tier == PoseTier::A
        && state.walk_blend < 0.01
        && state.right_arm_target(now).is_none()
        && state.offer_blend < 0.01
        && state.talk_blend < 0.01
        && state.gesture.is_none()
        && !state.dance
        && state.dance_blend < 0.01
}

// Stall colliders stop at counter height. The rain grid's canvas marks
// trading pitches, not the actual 45 sheets. Take the oriented bounds of
// the rendered cloth once, including Osanne's and the shortened stands.
#[derive(Resource, Default)]
pub(super) struct Awnings(Vec<(Aabb3d, Affine3A)>);

impl Awnings {
    pub(super) fn blocks(&self, ray: Ray3d) -> bool {
        self.0
            .iter()
            .any(|(bounds, pose)| ray_aabb_intersection_3d(ray, bounds, pose).is_some())
    }
}

pub(super) fn collect_awnings(
    mut commands: Commands,
    meshes: Res<Assets<Mesh>>,
    scenery: Query<(&Name, &Mesh3d, &Transform)>,
) {
    let cloth = scenery.iter().filter_map(|(name, handle, pose)| {
        if name.as_str() != "Stall awning" {
            return None;
        }
        let bounds = meshes.get(&handle.0)?.compute_aabb()?;
        Some((bounds.into(), pose.compute_affine()))
    });
    commands.insert_resource(Awnings(cloth.collect()));
}

struct Observer {
    entity: Entity,
    seed: u32,
    distance_sq: f32,
    chandler: bool,
    at: Vec3,
}

#[derive(SystemParam)]
struct Market<'w, 's> {
    solids: Res<'w, CollisionWorld>,
    awnings: Res<'w, Awnings>,
    camera: Query<'w, 's, &'static GlobalTransform, With<PlayerCamera>>,
    actors: Query<
        'w,
        's,
        (
            Entity,
            &'static ActorId,
            &'static Transform,
            &'static BodyPoseState,
        ),
        With<ActorView>,
    >,
}

impl Market<'_, '_> {
    // Only at the crossing. No per-frame city scan, ray casts or summons
    // for a newcomer walking into the market after the light changed.
    fn observers(&self, world: &cathedral_sim::World, direction: Dir3, now: f64) -> Vec<Observer> {
        let Ok(camera) = self.camera.single() else {
            return Vec::new();
        };
        let mut crowd = Vec::new();
        for (entity, id, root, state) in &self.actors {
            if !free(state, now)
                || state.gaze_blend > 0.01
                || !world
                    .area_map
                    .containing_area(root.translation.as_dvec3())
                    .is_some_and(|a| a.id == "wickmarket")
            {
                continue;
            }
            let Some(actor) = world
                .characters
                .get(&cathedral_sim::ActorId::from_raw(&id.0))
            else {
                continue;
            };
            if !actor.is_settled() || actor.is_walking() {
                continue;
            }
            let stature = state.rest.pelvis.scale.y;
            let eye = eye_position(root.translation, stature);
            let at = eye + *direction * VIEW_M;
            let ray = Ray3d::new(eye, direction);
            if gaze_aim(root, stature, at).is_none()
                || self.awnings.blocks(ray)
                || self
                    .solids
                    .nearest_ray_hit(eye, *direction, VIEW_M)
                    .is_some()
            {
                continue;
            }
            crowd.push(Observer {
                entity,
                seed: state.seed,
                chandler: actor.lore().and_then(|lore| lore.occupation_id.as_deref())
                    == Some("chandler"),
                distance_sq: camera.translation().distance_squared(root.translation),
                at,
            });
        }
        crowd
    }
}

#[allow(clippy::too_many_arguments)]
fn watch(
    time: Res<Time>,
    clock: Res<WorldClockState>,
    weather: Option<Res<WorldWeatherState>>,
    visual: Option<Res<SmoothedWeather>>,
    mut loads: MessageReader<WorldLoaded>,
    mut reflex: ResMut<ReflexState>,
    engine: NonSend<LocalEngine>,
    market: Market,
) {
    let now = time.elapsed_secs_f64();
    let sky = visual
        .as_deref()
        .filter(|_| weather.is_some_and(|w| w.present));
    if let Some(direction) = reflex
        .sky
        .observe(&clock, sky, loads.read().count() > 0, now)
        && let Some(world) = engine.world()
    {
        reflex
            .sky
            .start(market.observers(world, direction, now), now);
    }
}

// At a private drive shot, measure the heads already propagated for this
// frame. Include neutral heads so the same actor can be compared on return.
#[cfg(debug_assertions)]
fn capture(
    shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
    time: Res<Time<Virtual>>,
    sky: Res<SmoothedWeather>,
    reflex: Res<ReflexState>,
    actors: Query<(Entity, &ActorId, &super::BodyRig, &BodyPoseState)>,
    parts: Query<&GlobalTransform>,
    camera: Single<(&Camera, &GlobalTransform), With<PlayerCamera>>,
) {
    if shots.is_empty() {
        return;
    }
    for (entity, id, rig, state) in &actors {
        if state.tier != PoseTier::A {
            continue;
        }
        let head = parts.get(rig.head).unwrap();
        let Ok(pixel) = camera.0.world_to_viewport(camera.1, head.translation()) else {
            continue;
        };
        let look = reflex.sky.looks.get(&entity);
        let facing = head.forward();
        debug!(target: "hammer_weather", seconds = time.elapsed_secs_f64(), actor = id.0.as_str(),
            x = pixel.x, y = pixel.y, pitch = facing.y.asin().to_degrees(),
            dx = facing.x, dz = facing.z, cloud = sky.cloud_cover,
            start = look.map_or(0.0, |g| g.start), end = look.map_or(0.0, |g| g.end), "Market head");
    }
}
