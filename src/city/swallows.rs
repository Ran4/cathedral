//! A weather sign over the three summer courts. Sound and geometry use
//! the same poses, including birds outside the camera's field of view.

mod model;
#[cfg(test)]
pub(crate) mod tests;

use std::f32::consts::TAU;

use bevy::{
    camera::{
        primitives::{Frustum, Sphere as ViewSphere},
        visibility::{NoFrustumCulling, VisibilitySystems},
    },
    math::{vec2, vec3},
    prelude::*,
};
use cathedral_sim::{Office, WeatherTimeline};

use crate::{
    controller::PlayerCamera,
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
    smart_actors::{
        WorldClockState, actors::ActorView, local_engine::LocalEngine, targeting::ActorTarget,
    },
    soundscape::wildlife_suppressed,
    weather::WorldWeatherState,
};

const COUNT: usize = 20;
const HAT: f32 = 1.5;
const ROOFS: f32 = 20.;
// The courts are more than 250 m apart. Only one can be this close,
// even allowing for the full carry and hysteresis of a departing loop.
const NEAR: f32 = 110.;

pub(crate) struct Court {
    pub(crate) sky: Vec3,
    lane: Vec2,
    along: Vec2,
    radii: Vec2,
}

pub(crate) const COURTS: [Court; 3] = [
    // Burnt Court, just west of the Needle.
    Court {
        sky: vec3(-123.4, ROOFS, 166.4),
        lane: vec2(-125.4, 166.4),
        along: Vec2::Y,
        radii: vec2(9.4, 3.9),
    },
    // The diagonal of Tenterhook Lane, short of the work troughs.
    Court {
        sky: vec3(135., ROOFS, 188.),
        lane: vec2(124.5, 196.),
        along: vec2(0.8, -0.6),
        radii: vec2(7.7, 2.8),
    },
    // From Step Cistern's vault head past the Stone House to the Bellstand.
    Court {
        sky: vec3(35.8, ROOFS, -219.),
        lane: vec2(31.7, -208.3),
        along: Vec2::Y,
        radii: vec2(5.5, 2.35),
    },
];

fn ease(u: f32) -> f32 {
    let u = u.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

// A sample also calculates days of drying and a semantic revision. Look
// ahead only near a court, and interpolate between game-minute boundaries.
// The live timeline is small and comparable, so even an override or load
// inside the same minute invalidates both ends of the interval.
struct Forecast {
    sky: WeatherTimeline,
    minute: f64,
    rain: [f32; 2],
}

impl Forecast {
    fn descent(cache: &mut Option<Self>, sky: &WeatherTimeline, days: f64, now: f64) -> f32 {
        let minutes = days * 1440.;
        let minute = minutes.floor();
        if cache
            .as_ref()
            .is_none_or(|f| f.minute != minute || &f.sky != sky)
        {
            let rain = [minute, minute + 1.].map(|m| {
                // Catch the shortest summer showers between now and the
                // hour mark. Allow a quarter hour to rise after the tail.
                [60., 30., -15.]
                    .map(|offset| sky.sample((m + offset) / 1440.).precipitation as f32)
                    .into_iter()
                    .fold(0., f32::max)
            });
            *cache = Some(Self {
                sky: sky.clone(),
                minute,
                rain,
            });
        }
        let [a, b] = cache.as_ref().unwrap().rain;
        let rain = a + (b - a) * (minutes - minute) as f32;
        // Even the lightest scheduled drizzle brings the insects down.
        ease(rain.max(now as f32) / 0.10)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Bird {
    pub(crate) at: Vec3,
    pub(crate) rotation: Quat,
    beat: f32,
}

impl Court {
    /// What lifts the whole flight: the ground halfway down the low circuits.
    #[cfg(test)]
    fn ground(&self, trial: Option<&super::terrain_trial::View>) -> f32 {
        trial.map_or(0., |view| view.ground(self.lane))
    }

    fn pose(&self, i: usize, seconds: f32, low: f32, heads: &[Vec3]) -> Bird {
        // Four loose strings of five. Opposite turns on neighbouring
        // circuits give two-way traffic through the same narrow street.
        let string = i % 4;
        let rank = (i / 4) as f32;
        let turn = if string.is_multiple_of(2) { 1. } else { -1. };
        let seed = i as f32 * 2.399_96;
        let (offset, lag) = seed.sin_cos();
        // Stagger the descent slightly without changing either endpoint.
        let low = low + 0.18 * lag * low * (1. - low);
        let omega = [0.97, 1.11, 1.24, 1.06][string] * 8. / self.radii.x;
        let phase = turn * seconds * omega + TAU * rank / 5. + string as f32 * 1.92 + 0.19 * offset;
        // Move off the catch roofs before descending through their height.
        let street = ease(low / 0.66);
        let centre = self.sky.xz().lerp(self.lane, street);
        let size = vec2(10.2, 7.6).lerp(self.radii, street);
        let spread = string as f32 / 3.;
        let a = size.x * (1. - 0.21 * spread);
        let b = size.y * (1. - 0.48 * spread);
        // Compress the time spent at each tight end of the ellipse.
        let bend = 0.06 + 0.12 * street;
        let (s, c) = (phase - bend * (2. * phase).sin()).sin_cos();
        let side = self.along.perp();
        let xz = centre + self.along * (a * s) + side * (b * c);
        let tangent = (self.along * (a * c) - side * (b * s)) * turn;
        let rate = omega * (1. - 2. * bend * (2. * phase).cos());
        let bank = -turn
            * (a * b * rate * rate / (9.81 * tangent.length()))
                .atan()
                .min(1.12);

        let (dip, climb) = (seconds * 1.81 + seed).sin_cos();
        let high_y = ROOFS + 1.5 * dip + 0.92 * lag;
        let skim = HAT + 0.12 * dip + 0.48 * s * s + 0.08 * offset;
        let skim_speed = 0.12 * 1.81 * climb + 0.96 * s * c * rate * turn;
        let mut rise = 1.5 * 1.81 * climb * (1. - low) + skim_speed * low;
        let mut y = high_y * (1. - low) + skim * low;
        // Pitch into the climb over a hat and drop the bill on the far
        // side. Only the highest obstacle at this point sets the slope.
        for head in heads {
            let away = xz - head.xz();
            let u = ((2.1 - away.length()) / 1.55).clamp(0., 1.);
            let lift = head.y + 0.43 - skim;
            let over = ease(u);
            if skim + lift * over > y {
                y = skim + lift * over;
                let speed = away.normalize_or_zero().dot(tangent) * rate;
                rise = skim_speed * (1. - over) - lift * 6. * u * (1. - u) * speed / 1.55;
            }
        }
        let pitch = rise.atan2(tangent.length() * rate).clamp(-0.65, 0.65);
        let rotation = Quat::from_rotation_y(-tangent.to_angle())
            * Quat::from_rotation_z(pitch)
            * Quat::from_rotation_x(bank);
        let glide = ease(((seconds * 3.3 + seed).sin() - 0.12) / 0.53);
        let stroke = (seconds * TAU * (5.7 + 0.52 * offset) + seed).sin();
        Bird {
            at: vec3(xz.x, y, xz.y),
            rotation,
            beat: 0.12 + 0.90 * stroke * (1. - glide),
        }
    }
}

pub(crate) struct Flock {
    pub(crate) court: usize,
    pub(crate) birds: [Bird; COUNT],
}

impl Flock {
    fn new(court: usize, seconds: f32, low: f32, heads: &[Vec3]) -> Self {
        Self {
            court,
            birds: std::array::from_fn(|i| COURTS[court].pose(i, seconds, low, heads)),
        }
    }

    #[cfg(test)]
    fn raised(mut self, lift: f32) -> Self {
        for bird in &mut self.birds {
            bird.at.y += lift;
        }
        self
    }

    pub(crate) fn centre(&self) -> Vec3 {
        self.birds.iter().map(|bird| bird.at).sum::<Vec3>() / COUNT as f32
    }
}

#[derive(Resource, Default)]
pub(crate) struct Swallows(pub(crate) Option<Flock>);

#[derive(Component)]
struct SwallowBatch;

pub(super) fn install(app: &mut App) {
    app.init_resource::<Swallows>()
        .add_systems(Startup, spawn)
        // Read one completed PostUpdate bridge poll before the Update
        // soundscape. Drawing after the next poll still uses these poses.
        .add_systems(PreUpdate, project)
        .add_systems(PostUpdate, draw.after(VisibilitySystems::UpdateFrusta));
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        SwallowBatch,
        Name::new("Court swallows"),
        Mesh3d(meshes.add(idle_batch_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.63,
            reflectance: 0.23,
            ..default()
        })),
        NoFrustumCulling,
    ));
}

#[allow(clippy::too_many_arguments)]
fn project(
    mut swallows: ResMut<Swallows>,
    clock: Option<Res<WorldClockState>>,
    weather: Option<Res<WorldWeatherState>>,
    engine: Option<NonSend<LocalEngine>>,
    time: Res<Time>,
    eye: Single<&GlobalTransform, With<PlayerCamera>>,
    actors: Query<(&GlobalTransform, &ActorTarget, &InheritedVisibility), With<ActorView>>,
    mut heads: Local<Vec<Vec3>>,
    mut forecast: Local<Option<Forecast>>,
    #[cfg(test)] trial: Option<Res<super::terrain_trial::View>>,
) {
    swallows.0 = None;
    let eye = eye.translation();
    let Some(court) = COURTS.iter().position(|site| {
        let sky = site.sky;
        #[cfg(test)]
        let sky = sky + Vec3::Y * site.ground(trial.as_deref());
        eye.distance_squared(sky) < NEAR * NEAR
    }) else {
        return;
    };
    let Some((seconds, low)) = flight(
        &mut forecast,
        clock.as_deref(),
        weather.as_deref(),
        engine.as_ref().and_then(|engine| engine.weather_timeline()),
        time.elapsed_secs(),
    ) else {
        return;
    };
    let site = &COURTS[court];
    // The flight is worked out over level ground at zero.
    #[cfg(test)]
    let lift = site.ground(trial.as_deref());
    #[cfg(test)]
    let eye = eye - Vec3::Y * lift;
    heads.clear();
    if low > 0.9 {
        if eye.y < 3. {
            heads.push(eye + Vec3::Y * 0.22);
        }
        heads.extend(actors.iter().filter_map(|(root, target, visible)| {
            let at = root.translation();
            #[cfg(test)]
            let at = at - Vec3::Y * lift;
            (visible.get() && at.y < 2. && at.xz().distance_squared(site.lane) < 13. * 13.)
                .then(|| at + target.center + Vec3::Y * target.half_extents.y)
        }));
    }
    let flock = Flock::new(court, seconds, low, &heads);
    #[cfg(test)]
    let flock = flock.raised(lift);
    swallows.0 = Some(flock);
}

fn flight(
    forecast: &mut Option<Forecast>,
    clock: Option<&WorldClockState>,
    weather: Option<&WorldWeatherState>,
    sky: Option<&WeatherTimeline>,
    elapsed: f32,
) -> Option<(f32, f32)> {
    if wildlife_suppressed(weather) {
        return None;
    }
    let Some(clock) = clock else {
        // The no-engine city has clear, fixed afternoon light.
        return Some((elapsed, 0.));
    };
    if !clock.present
        || !matches!(
            clock.office,
            Office::Dayspring | Office::HighWick | Office::Waning
        )
    {
        return None;
    }
    let now = weather.filter(|w| w.present)?.current.precipitation;
    let low = Forecast::descent(forecast, sky?, clock.day as f64 + clock.fraction, now);
    Some(((clock.fraction * clock.seconds_per_day) as f32, low))
}

fn draw(
    swallows: Res<Swallows>,
    camera: Single<(&GlobalTransform, &Frustum), With<PlayerCamera>>,
    batch: Single<&Mesh3d, With<SwallowBatch>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scratch: Local<BatchScratch>,
) {
    if let Some(flock) = &swallows.0 {
        let (eye, view) = *camera;
        for bird in flock.birds {
            if view.intersects_sphere(
                &ViewSphere {
                    center: bird.at.into(),
                    radius: 0.34,
                },
                true,
            ) {
                let close = eye.translation().distance_squared(bird.at) < 35. * 35.;
                model::draw(&mut scratch, bird, close);
            }
        }
    }
    write_batch_mesh_reusing(&mut meshes, &batch.0, &mut scratch);
}
