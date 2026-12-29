//! The one stray hen. Only the player can startle her. All state, including
//! the day's choice of hiding place, lives on a single presentation entity.

mod model;
#[cfg(test)]
mod tests;

use bevy::{
    camera::{
        primitives::{Frustum, Sphere as ViewSphere},
        visibility::{NoFrustumCulling, VisibilitySystems},
    },
    ecs::system::SystemParam,
    prelude::*,
};
use cathedral_sim::{NavData, Office};

use super::{
    CityPlan, CobbleRoadNetwork, CutMarginProfile, MeshData, add_barrel, point_in_polygon,
};
use crate::{
    controller::{CollisionWorld, PlayerCamera},
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
    nav_overlay::Navigation,
    smart_actors::{WorldClockState, saving::WorldLoaded},
};

const GAUNT_BASE: Vec3 = Vec3::new(-158.375, -0.035, 13.625);
const LID: f32 = 0.84;
const STAGE: f32 = 0.80;
const DRAW_M: f32 = 60.0;
const STARTLE: f32 = 2.0;
const REARM: f32 = 2.6;
const FLIGHT_S: f32 = 0.88;
/// The people of the city go round every cask by a door, so the ground is shut to them as far as
/// this from the middle of it, at the most (`door_props`).
const ROUND_CASK_M: f32 = 1.2;

// Single casks beside doors with room to get down and run. Use the actual
// prop positions so the lids follow any street lift.
const DOORS: [&str; 27] = [
    "omb_i0315",
    "omb_i0400",
    "omb_f0328",
    "omb_i0075",
    "omb_f0171",
    "omb_f0104",
    "omb_f0051",
    "omb_f0415",
    "omb_i0433",
    "omb_i0175",
    "omb_i0171",
    "omb_i0452",
    "omb_f0176",
    "omb_i0237",
    "omb_f0283",
    "omb_f0090",
    "omb_i0232",
    "omb_f0259",
    "omb_f0356",
    "omb_f0173",
    "named_masons_lodge",
    "omb_f0033",
    "omb_f0424",
    "omb_i0459",
    "omb_i0367",
    "omb_i0298",
    "omb_f0230",
];

#[derive(Clone, Copy)]
struct Perch {
    feet: Vec3,
    facing: Vec2,
}

#[derive(Resource)]
pub(super) struct Perches {
    spots: Vec<Perch>,
    platform: Rect,
    /// The top of its boards.
    stage: f32,
    clutter: Vec<Vec2>,
    paving: Vec<Vec<[f32; 2]>>,
}

impl Perches {
    pub(super) fn new(
        plan: &CityPlan,
        timber: &mut MeshData,
        iron: &mut MeshData,
        trial: Option<&super::terrain_trial::View>,
    ) -> Self {
        // Gaunt House's door is outside the passage. Give the recess its
        // own barrel in the existing static batches, tight to the long wall.
        let cask = GAUNT_BASE;
        let cask = cask + Vec3::Y * trial.map_or(0., |view| view.ground(cask.xz()));
        add_barrel(timber, iron, cask);
        let stage = plan
            .fixtures
            .iter()
            .find(|f| f.id == "bellstand_platform")
            .expect("the Bellstand has a crier's platform");
        let platform = Rect::from_center_size(
            Vec2::from_array(stage.position),
            Vec2::from_array(stage.size),
        );
        let boards = Vec3::new(platform.min.x + 0.6, STAGE, platform.max.y - 0.6);
        let boards = boards + Vec3::Y * trial.map_or(0., |view| view.ground(stage.position.into()));
        Self {
            spots: vec![
                Perch {
                    feet: cask + Vec3::Y * LID,
                    facing: Vec2::new(-0.8, 0.6),
                },
                Perch {
                    feet: boards,
                    facing: Vec2::new(-0.8, 0.6),
                },
            ],
            platform,
            stage: boards.y,
            clutter: vec![cask.xz()],
            paving: plan.sites.iter().map(|s| s.polygon.clone()).collect(),
        }
    }

    pub(super) fn record_cluster(&mut self, building: &str, base: Vec3, out: Vec2, barrel: bool) {
        // Like other street props, even the tall stacks have no collider.
        self.clutter.push(base.xz());
        if barrel && DOORS.contains(&building) {
            self.spots.push(Perch {
                feet: base + Vec3::Y * LID,
                facing: out,
            });
        }
    }
}

#[derive(SystemParam)]
struct Street<'w> {
    perches: Res<'w, Perches>,
    nav: Option<Res<'w, Navigation>>,
    collision: Res<'w, CollisionWorld>,
    roads: Res<'w, CobbleRoadNetwork>,
    margin: Res<'w, CutMarginProfile>,
    trial: Option<Res<'w, super::terrain_trial::View>>,
}

impl Street<'_> {
    fn clear(&self, from: Vec3, to: Vec3) -> bool {
        self.collision
            .nearest_ray_hit(from, to - from, from.distance(to))
            .is_none()
    }

    fn hidden(&self, eye: Vec3, view: &Frustum, feet: Vec3) -> bool {
        let centre = feet + Vec3::Y * 0.26;
        let body = ViewSphere {
            center: centre.into(),
            radius: 0.52,
        };
        if eye.distance_squared(feet) > DRAW_M * DRAW_M || !view.intersects_sphere(&body, true) {
            return true;
        }
        // A corner can hide her middle but leave the head or tail in view.
        let across = (feet - eye).cross(Vec3::Y).normalize_or_zero() * 0.33;
        !self.clear(eye, centre)
            && !self.clear(eye, centre + across)
            && !self.clear(eye, centre - across)
            && !self.clear(eye, feet + Vec3::Y * 0.54)
    }

    fn ground(&self, at: Vec2) -> f32 {
        let trial = self.trial.as_deref();
        let street = trial.map_or(0., |view| view.ground(at));
        let lift = self.margin.ground_lift(at.x, at.y) + trial.map_or(0., |view| view.bank(at));
        let paving = if lift > 0.0 {
            lift
        } else if self.roads.contains(at) {
            0.024
        } else if self
            .perches
            .paving
            .iter()
            .any(|polygon| point_in_polygon(at, polygon))
        {
            0.012
        } else {
            -0.035
        };
        street + paving
    }

    fn landing(&self, from: Vec3, at: Vec2) -> Option<Vec3> {
        let to = if self.perches.platform.contains(from.xz()) {
            // The whole platform is excluded from street navigation. Its
            // inset is convex, so both feet stay over stone at either end.
            if !self.perches.platform.inflate(-0.38).contains(at) {
                return None;
            }
            Vec3::new(at.x, self.perches.stage, at.y)
        } else {
            let to = Vec3::new(at.x, self.ground(at), at.y);
            let nav = &self.nav.as_ref()?.0;
            if !nav.segment_walkable_exact(past_the_cask(nav, from, to).as_dvec3(), to.as_dvec3()) {
                return None;
            }
            let step = at - from.xz();
            if self.perches.clutter.iter().any(|&prop| {
                let offset = prop - from.xz();
                let t = (offset.dot(step) / step.length_squared()).clamp(0.0, 1.0);
                // Exempt the lid we're leaving, never one we're returning to.
                offset != Vec2::ZERO && offset.distance_squared(step * t) < 0.80 * 0.80
            }) {
                return None;
            }
            to
        };
        // Sweep the body up and down the arch too. A walkable destination
        // alone says nothing about a low beam above the middle of the jump.
        let mut last = from;
        for i in 1..=4 {
            let next = arc(from, to, i as f32 * 0.25);
            for h in [0.06, 0.28, 0.55] {
                if !self.clear(last + Vec3::Y * h, next + Vec3::Y * h) {
                    return None;
                }
            }
            last = next;
        }
        Some(to)
    }

    fn escape(&self, from: Vec3, away: Vec2) -> Option<Vec3> {
        // Try straight away first. When approached squarely against a wall
        // she may need 15 degrees beyond sideways to clear a projecting door.
        for length in [3.0, 2.5] {
            for step in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6, 7, -7] {
                let turn = (15.0 * step as f32).to_radians();
                let at = from.xz() + Vec2::from_angle(turn).rotate(away) * length;
                if let Some(to) = self.landing(from, at) {
                    return Some(to);
                }
            }
        }
        None
    }
}

/// Where a hop from here is over ground that is open to people. From a lid that is some way on.
fn past_the_cask(nav: &NavData, from: Vec3, to: Vec3) -> Vec3 {
    if nav.is_walkable(from.x.into(), from.z.into()) {
        return from;
    }
    from + (to - from).with_y(0.0).normalize() * ROUND_CASK_M
}

fn arc(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    from.lerp(to, t) + Vec3::Y * (3.4 * t * (1.0 - t))
}

#[derive(Component, Default)]
struct MissingHen {
    previous: Option<(i64, usize)>,
    visit: Option<Visit>,
}

struct Visit {
    day: i64,
    perch: usize,
    feet: Vec3,
    facing: Vec2,
    flight: Option<Flight>,
    armed: bool,
    watch: f32,
}

struct Flight {
    from: Vec3,
    to: Vec3,
    elapsed: f32,
}

impl MissingHen {
    fn settle(&mut self, street: &Street, eye: Vec3, view: &Frustum, day: i64, daylight: bool) {
        if let Some(bird) = &self.visit {
            if (bird.day == day && daylight) || !street.hidden(eye, view, bird.feet) {
                return;
            }
            self.previous = Some((bird.day, bird.perch));
            self.visit = None;
        }
        if !daylight {
            return;
        }
        let nearest = street
            .perches
            .spots
            .iter()
            .enumerate()
            .filter(|(index, spot)| {
                Some((day.saturating_sub(1), *index)) != self.previous
                    && (REARM..18.0).contains(&spot.feet.xz().distance(eye.xz()))
                    && (eye.y - spot.feet.y).abs() < 4.0
                    && street.hidden(eye, view, spot.feet)
            })
            .min_by(|(_, a), (_, b)| {
                a.feet
                    .distance_squared(eye)
                    .total_cmp(&b.feet.distance_squared(eye))
            });
        if let Some((perch, &Perch { feet, facing })) = nearest {
            info!("[missing hen] day {day} perched at {feet:?}");
            self.visit = Some(Visit {
                day,
                perch,
                feet,
                facing,
                flight: None,
                armed: true,
                watch: 0.0,
            });
        }
    }
}

impl Visit {
    fn advance(&mut self, street: &Street, eye: Vec3, dt: f32) {
        if let Some(flight) = &mut self.flight {
            flight.elapsed += dt;
            let t = (flight.elapsed / FLIGHT_S).min(1.0);
            let direction = (flight.to - flight.from).xz().normalize();
            self.facing = self.facing.rotate_towards(direction, 20.0 * dt);
            self.feet = arc(flight.from, flight.to, t);
            if t >= 1.0 {
                self.feet = flight.to;
                self.flight = None;
                self.watch = 3.5;
                self.armed = self.feet.xz().distance(eye.xz()) > REARM;
                info!("[missing hen] landed at {:?}", self.feet);
            }
            return;
        }
        let toward = eye.xz() - self.feet.xz();
        let distance = toward.length();
        let direction = toward.normalize_or(self.facing);
        if self.watch > 0.0 {
            self.facing = self.facing.rotate_towards(direction, 9.0 * dt);
            self.watch = (self.watch - dt).max(0.0);
        }
        if distance > REARM {
            self.armed = true;
        }
        if self.armed
            && distance < STARTLE
            && (0.35..2.2).contains(&(eye.y - self.feet.y))
            && street.clear(eye, self.feet + Vec3::Y * 0.30)
        {
            self.armed = false;
            if let Some(to) = street.escape(self.feet, -direction) {
                info!("[missing hen] flight from {:?} to {to:?}", self.feet);
                self.flight = Some(Flight {
                    from: self.feet,
                    to,
                    elapsed: 0.0,
                });
            } else {
                // Cornered. Keep an eye on the player until they move away.
                self.watch = 3.5;
            }
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.add_message::<WorldLoaded>()
        .add_systems(Startup, spawn)
        // Use the eyes and frustum of this frame, including a fast turn or
        // a teleport. The batch writes world vertices at the identity pose.
        .add_systems(PostUpdate, animate.after(VisibilitySystems::UpdateFrusta));
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new("The missing hen"),
        MissingHen::default(),
        Mesh3d(meshes.add(idle_batch_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.92,
            reflectance: 0.18,
            ..default()
        })),
        NoFrustumCulling,
    ));
}

fn animate(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    mut loads: MessageReader<WorldLoaded>,
    street: Street,
    camera: Single<(&GlobalTransform, &Frustum), With<PlayerCamera>>,
    hen: Single<(&mut MissingHen, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scratch: Local<BatchScratch>,
) {
    let (mut hen, mesh) = hen.into_inner();
    if loads.read().count() > 0 {
        *hen = MissingHen::default();
    }
    let (camera, view) = *camera;
    let eye = camera.translation();
    let daylight = clock.as_deref().is_none_or(|c| {
        c.present
            && matches!(
                c.office,
                Office::Dayspring | Office::HighWick | Office::Waning
            )
    });
    hen.settle(
        &street,
        eye,
        view,
        clock.as_deref().map_or(0, |c| c.day),
        daylight,
    );
    if let Some(bird) = &mut hen.visit {
        bird.advance(&street, eye, time.delta_secs());
        if bird.feet.distance_squared(eye) <= DRAW_M * DRAW_M {
            model::draw(&mut scratch, bird, time.elapsed_secs());
        }
    }
    write_batch_mesh_reusing(&mut meshes, &mesh.0, &mut scratch);
}
