//! A return leaves evidence even when the player was elsewhere at the draw.
//! Read the host after its poll, before the hands reconcile. No second route,
//! simulated water item or dependency on hearing the windlass.

mod paving;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use cathedral_sim::{self as sim, ActorId, Office, RoundPhase};

use crate::{
    city::{CityPlan, CobbleRoadNetwork, CutMarginProfile},
    controller::PlayerCamera,
    ground::Land,
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
    smart_actors::{local_engine::LocalEngine, model::vec3_from_sim, saving::WorldLoaded},
};
use paving::Paving;

const WELLS: [&str; 2] = ["Ford Well", "Chain Well"];
const MAX_WALKS: usize = 64;
const MAX_DROPS: usize = 4096;
const DRAW_M: f32 = 38.0;

/// Only a change of carriers should invalidate the hand poses.
#[derive(Resource, Default)]
pub(crate) struct Pails(pub(crate) BTreeSet<ActorId>);

#[derive(Resource)]
pub(crate) struct Drips {
    paving: Paving,
    trails: Trails,
    mesh: Handle<Mesh>,
    scratch: BatchScratch,
    last_draw: Option<(Vec3, f64)>,
}

/// What water spilt on a street looks like when it has sunk in: the same earth or stone,
/// darker and a little smoother. Water that stands in a trough is blue with the sky.
pub(in crate::city) fn wet_ground() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(0.10, 0.08, 0.06, 0.58),
        perceptual_roughness: 0.5,
        reflectance: 0.3,
        alpha_mode: AlphaMode::Blend,
        ..default()
    }
}

pub(in crate::city) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    plan: &CityPlan,
    wet: &Handle<StandardMaterial>,
) {
    let mesh = meshes.add(idle_batch_mesh());
    commands.spawn((
        Name::new("Water from Ford and Chain"),
        Mesh3d(mesh.clone()),
        MeshMaterial3d(wet.clone()),
        NoFrustumCulling,
        NotShadowCaster,
    ));
    commands.insert_resource(Pails::default());
    commands.insert_resource(Drips {
        paving: Paving::new(plan),
        trails: Trails::default(),
        mesh,
        scratch: default(),
        last_draw: None,
    });
}

/// A pending entry is still drawing. Keep only the two working curbs and
/// live returns on the hot path, even with thousands of extra townspeople.
#[derive(Default)]
struct Trails {
    walkers: BTreeMap<ActorId, Option<Walk>>,
    drops: Drops,
    hour: Option<f64>,
}

struct Walk {
    last: Vec2,
    delivery: Vec2,
    metres: f32,
    next: f32,
    from_curb: bool,
    seed: u32,
}

impl Walk {
    fn from_drawer(c: &sim::Character, at_curb: bool) -> Option<Self> {
        let delivery = *c.state.movement.as_ref()?.path.last()?;
        Some(Self::new(
            vec3_from_sim(c.position_m()).xz(),
            vec3_from_sim(delivery).xz(),
            sim::palette_seed_of(c.id()),
            at_curb,
        ))
    }

    fn new(at: Vec2, delivery: Vec2, seed: u32, at_curb: bool) -> Self {
        // A load partway home resumes at the wider spacing. Never fill in
        // the unseen walk between the saved position and the curb.
        Self {
            last: at,
            delivery,
            metres: 0.0,
            next: if at_curb { 0.28 } else { 1.0 },
            from_curb: at_curb,
            seed,
        }
    }

    fn step(&mut self, to: Vec2, carrying: bool, mut spill: impl FnMut(Vec2, Vec2, f32)) {
        // The round resolves an arrival in the same poll that walked
        // the final step. Include that step only at this trip's goal.
        if !carrying && to.distance_squared(self.delivery) > 0.25 * 0.25 {
            return;
        }
        let from = std::mem::replace(&mut self.last, to);
        let length = from.distance(to);
        // The mover catches up at most eight 50 ms slices (0.84 m plus
        // separation). A discontinuity must never stripe a whole block.
        if !(0.0 < length && length <= 1.5) {
            return;
        }
        let along = (to - from) / length;
        let end = self.metres + length;
        while self.next <= end {
            let centre = from + along * (self.next - self.metres);
            self.seed = self
                .seed
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let unit = |shift: u32| ((self.seed >> shift) & 255_u32) as f32 / 255.0;
            // The pail hangs from the left hand. Keep the scatter within
            // a hand's breadth of its line, including on an offset lane.
            let at = centre - along.perp() * (0.23 + unit(8) * 0.13);
            let progress = if self.from_curb {
                ((self.next - 1.6) / 17.0).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let radius = 0.106 + 0.045 * unit(16) - 0.025 * progress;
            spill(at, along, radius);
            self.next += (0.34 + 1.16 * progress) * (0.92 + 0.16 * unit(24));
        }
        self.metres = end;
    }
}

#[derive(Clone, Copy)]
struct Drop {
    at: Vec3,
    /// The rise of the street along X and along Z.
    lean: Vec2,
    along: Vec2,
    radius: f32,
    born: f64,
}

impl Drop {
    fn strength(&self, hour: f64) -> f32 {
        (1.0 - (hour - self.born)).clamp(0.0, 1.0) as f32
    }
}

#[derive(Default)]
struct Drops {
    marks: VecDeque<Drop>,
    dirty: bool,
}

impl Drops {
    fn push(&mut self, drop: Drop) {
        if self.marks.len() == MAX_DROPS {
            self.marks.pop_front();
        }
        self.marks.push_back(drop);
        self.dirty = true;
    }

    fn clear(&mut self) {
        self.dirty |= !self.marks.is_empty();
        self.marks.clear();
    }

    fn dry_out(&mut self, hour: f64) {
        while self.marks.front().is_some_and(|d| d.strength(hour) == 0.0) {
            self.marks.pop_front();
            self.dirty = true;
        }
    }
}

fn dry(weather: sim::WeatherSample) -> bool {
    // The host's own damp band and the renderer's puddle threshold.
    weather.wetness_band() == "dry"
        && weather.precipitation <= 0.0
        && !weather.kind.is_wet()
        && weather.standing_water <= 0.015
}

impl Trails {
    fn clear(&mut self) {
        self.walkers.clear();
        self.hour = None;
        self.drops.clear();
    }

    /// `under` tells the height and the lean of the stone at a point.
    fn observe(
        &mut self,
        world: &sim::World,
        round: &sim::Round,
        under: impl Fn(Vec2) -> (f32, Vec2),
    ) {
        let Some(time) = world.current_time else {
            self.clear();
            return;
        };
        let now = time.game_days() * 24.0;
        if self.hour.is_some_and(|last| now < last) {
            self.clear();
        }
        let fresh = self.hour.replace(now).is_none();
        let leave_drops = dry(world.current_weather.unwrap_or_default());
        if leave_drops {
            self.drops.dry_out(now);
        } else {
            self.drops.clear();
        }

        if matches!(time.office, Office::Dayspring | Office::HighWick) {
            // A running save can open with full pails already in the street.
            // This is the only full-cast pass. Even on that first frame the
            // well belongs to the actual trip (chalk can change the choice).
            if fresh {
                for c in world.characters.values().filter(|c| c.is_walking()) {
                    if self.walkers.len() == MAX_WALKS {
                        break;
                    }
                    if let Some(errand) = round.errand_debug(c.id())
                        && errand.phase == RoundPhase::Returning
                        && let Some(s) = round.sources().iter().find(|s| {
                            WELLS.contains(&s.name.as_str())
                                && errand.well.as_ref() == Some(&s.name)
                        })
                    {
                        let at_curb =
                            c.position_m().distance(s.draw_point) <= sim::WELL_ARRIVE_RADIUS_M;
                        self.walkers
                            .insert(c.id().clone(), Walk::from_drawer(c, at_curb));
                    }
                }
            }
            for name in WELLS {
                // A household can join ahead of the trade vessel already
                // being filled. The drawer need not be first in the queue.
                for id in round.queue_at(name).unwrap_or_default() {
                    if self.walkers.len() < MAX_WALKS
                        && !self.walkers.contains_key(id)
                        && round
                            .errand_debug(id)
                            .is_some_and(|e| e.phase == RoundPhase::Drawing)
                    {
                        self.walkers.insert(id.clone(), None);
                    }
                }
            }
        }
        self.walkers.retain(|id, walk| {
            let Some(c) = world.characters.get(id).filter(|_| world.is_present(id)) else {
                return false;
            };
            let Some(errand) = round.errand_debug(id) else {
                return false;
            };
            if errand.phase == RoundPhase::Drawing {
                return walk.is_none();
            }
            let carrying = errand.phase == RoundPhase::Returning && c.is_walking();
            if carrying && walk.is_none() {
                *walk = Walk::from_drawer(c, true);
            }
            let Some(walk) = walk else { return false };
            let at = vec3_from_sim(c.position_m()).xz();
            // Keep measuring through rain so a clearing sky cannot connect
            // the two ends of a wet stretch or restart the close spacing.
            walk.step(at, carrying, |xz, along, radius| {
                if leave_drops && !sim::off_plane(c.position_m()) {
                    let (height, lean) = under(xz);
                    self.drops.push(Drop {
                        at: Vec3::new(xz.x, height + 0.004, xz.y),
                        lean,
                        along,
                        radius,
                        born: now,
                    });
                }
            });
            carrying
        });
    }

    fn carriers(&self) -> impl Iterator<Item = &ActorId> {
        self.walkers
            .iter()
            .filter_map(|(id, walk)| walk.as_ref().map(|_| id))
    }
}

impl Drips {
    fn draw(&mut self, camera: Vec3, meshes: &mut Assets<Mesh>) {
        let now = self.trails.hour.unwrap_or_default();
        // Positions and sizes are fixed. Between spills, only a new view
        // or another half game minute of drying needs an upload.
        if !self.trails.drops.dirty
            && (self.trails.drops.marks.is_empty()
                || self.last_draw.is_some_and(|(eye, hour)| {
                    eye.distance_squared(camera) < 1.0 && now - hour < 1.0 / 120.0
                }))
        {
            return;
        }
        self.last_draw = Some((camera, now));
        self.trails.drops.dirty = false;
        for drop in &self.trails.drops.marks {
            let distance = drop.at.distance_squared(camera);
            if distance < DRAW_M * DRAW_M {
                let fade = ((DRAW_M - distance.sqrt()) / 8.0).min(1.0);
                paving::blot(&mut self.scratch, drop, drop.strength(now) * fade);
            }
        }
        write_batch_mesh_reusing(meshes, &self.mesh, &mut self.scratch);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn follow(
    engine: NonSend<LocalEngine>,
    mut loaded: MessageReader<WorldLoaded>,
    mut drips: ResMut<Drips>,
    mut pails: ResMut<Pails>,
    roads: Res<CobbleRoadNetwork>,
    margin: Res<CutMarginProfile>,
    land: Land,
    camera: Single<&GlobalTransform, With<PlayerCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let drips = &mut *drips;
    if loaded.read().count() > 0 {
        drips.trails.clear();
    }
    if let Some((world, round)) = engine.world().zip(engine.round()) {
        drips.trails.observe(world, round, |at| {
            drips.paving.under(at, &roads, &margin, &land)
        });
    } else {
        drips.trails.clear();
    }
    if !pails.0.iter().eq(drips.trails.carriers()) {
        pails.0 = drips.trails.carriers().cloned().collect();
    }
    drips.draw(camera.translation(), &mut meshes);
}
