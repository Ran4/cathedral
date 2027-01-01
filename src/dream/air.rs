//! What a raven can fly into. A body that walks is stopped by boxes, and the box of a house goes
//! up to its ridge. The rain knows how the roofs really fall, and here the raven asks it.
//! Over the aisles of the Lanthorn there was never anything to walk into, so its towers, its
//! high roofs and its dome are listed here.

use super::{flight::Solid, tower::Tower};
use crate::{
    city::terrain_trial::View,
    controller::CollisionWorld,
    weather::{CoverMaterial, PrecipitationOcclusionMap},
};
use bevy::{
    ecs::system::SystemParam,
    math::{vec2, vec3},
    prelude::*,
};

/// As thick as a roof is to something that flies.
const SHELL_M: f32 = 0.5;
/// Nobody flies out of the picture. So far from the middle of the city, and so high over the
/// cathedral's floor.
const MIDDLE: Vec2 = vec2(-20.0, -40.0);
pub(super) const WORLD_M: f32 = 560.0;
pub(super) const CEILING_M: f32 = 140.0;
/// The feet of the Lanthorn stand under its floor.
const FOOT: f32 = -1.0;

/// The crossing, which the dome stands over.
const DOME: Vec2 = vec2(0.0, -23.0);

/// How high the Lanthorn is over this place, in metres over its floor, without the north tower.
pub(super) fn church(at: Vec2) -> Option<f32> {
    let (x, z) = (at.x.abs(), at.y);
    let mut top: Option<f32> = None;
    let mut add = |y: f32| top = Some(top.map_or(y, |top: f32| top.max(y)));
    // The nave and the choir, and their aisles under a leaning roof.
    if x < 15.6 && (-82.0..78.75).contains(&z) {
        add(39.2 + 15.6 - x);
    }
    if x < 45.3 && (-96.0..78.6).contains(&z) {
        add(18.2 + 8.6 * ((45.3 - x) / 30.4).min(1.0));
    }
    if x < 24.4 && (65.0..78.6).contains(&z) {
        add(40.6);
    }
    // The transept.
    let across = (z - DOME.y).abs();
    if x < 68.3 && across < 17.6 {
        add(39.2 + 15.6 * (1.0 - across / 17.6));
    }
    // The apse and its ring of chapels.
    let round = at.distance(vec2(0.0, -82.0));
    if z < -82.0 && round < 23.8 {
        add(18.2);
        if round < 15.6 {
            add(39.2 + 15.6 - round);
        }
    }
    // The west front, from the doors to the gable over the rose.
    if x < 45.0 && (78.0..80.6).contains(&z) {
        add(30.0);
        if x < 15.0 {
            add(41.5 + 1.02 * (15.0 - x));
        }
    }
    // The finished tower, its spire, and its twin.
    let finished = (at - vec2(-34.0, 72.0)).abs().max_element();
    if finished < 7.5 {
        add(67.8);
    }
    if (at - vec2(34.0, 72.0)).abs().max_element() < 7.3 {
        add(31.5);
    }
    // The drum and the dome, and the lantern on top.
    let round = at.distance(DOME);
    if round < 24.2 {
        add(63.5);
        let up = (1.0 - (round / 23.0).powi(2)).max(0.0).sqrt();
        add(63.5 + 27.6 * up.powf(0.8));
    }
    top
}

/// Everything there is to fly into.
#[derive(SystemParam)]
pub(super) struct Air<'w> {
    world: Option<Res<'w, CollisionWorld>>,
    cover: Option<Res<'w, PrecipitationOcclusionMap>>,
    view: Option<Res<'w, View>>,
}

impl Air<'_> {
    /// How far the floor of the cathedral is up, over that of the level city.
    pub fn church(&self) -> f32 {
        self.view.as_deref().map_or(0.0, View::church)
    }

    /// The street or the square under this place.
    pub fn ground(&self, at: Vec2) -> f32 {
        self.view.as_deref().map_or(0.0, |view| view.ground(at))
    }

    /// What a thing that falls here lands on, without the north tower.
    pub fn under(&self, at: Vec2) -> f32 {
        let church = church(at).map_or(f32::NEG_INFINITY, |top| top + self.church());
        let street = self.ground(at);
        let roof = self.cover.as_deref().map(|cover| cover.sample(at.x, at.y));
        let roof = roof.map_or(street, |cover| cover.impact_y.max(cover.ground_y));
        street.max(roof).max(church)
    }

    /// As it is with this tower, and with a draught of smoke where it rises.
    pub fn with<'a, F: Fn(Vec3) -> f32>(&'a self, tower: &'a Tower, draught: F) -> Sky<'a, F> {
        Sky {
            air: self,
            tower,
            draught,
        }
    }
}

/// The air as it is in this moment of the dream.
pub(super) struct Sky<'a, F> {
    air: &'a Air<'a>,
    tower: &'a Tower,
    draught: F,
}

impl<F: Fn(Vec3) -> f32> Solid for Sky<'_, F> {
    fn is_solid(&self, at: Vec3) -> bool {
        let plan = at.xz();
        let floor = self.air.church();
        if plan.distance(MIDDLE) > WORLD_M || at.y > floor + CEILING_M {
            return true;
        }
        let over = at.y - floor;
        let own = at - Vec3::Y * floor;
        if self.tower.is_solid(own) {
            return true;
        }
        let top = church(plan).into_iter().chain(self.tower.top(plan));
        let top = top.reduce(f32::max);
        if over > FOOT && !before_the_glass(own) && top.is_some_and(|top| over < top) {
            return true;
        }
        if let Some(cover) = self.air.cover.as_deref() {
            let under = cover.sample(plan.x, plan.y);
            if at.y < under.ground_y {
                return true;
            }
            if under.material != CoverMaterial::Open {
                if at.y > under.impact_y {
                    return false;
                }
                if at.y > under.impact_y - SHELL_M {
                    return true;
                }
            }
        } else if at.y < self.air.ground(plan) {
            return true;
        }
        let world = self.air.world.as_deref();
        world.is_some_and(|world| world.contains_point(at))
    }

    fn rises(&self, at: Vec3) -> f32 {
        (self.draught)(at)
    }
}

/// The middle of the glass of the Great Rose, over the floor of the cathedral, and how wide the
/// hole in the stone before it is.
pub(super) const ROSE: Vec3 = vec3(0.0, 32.5, 78.2);
pub(super) const ROSE_M: f32 = 6.9;
/// From the eyes to the tip of the beak, and a little for the stone between the panes.
const REACH_M: f32 = 0.45;

fn before_the_glass(at: Vec3) -> bool {
    at.z > ROSE.z && at.z < 82.0 && at.xy().distance(ROSE.xy()) < ROSE_M + 0.4
}

/// Whether a bird on its way from one place to another goes into the glass of the rose.
pub(super) fn into_the_rose(from: Vec3, to: Vec3, church: f32) -> bool {
    let middle = ROSE + Vec3::Y * church;
    let glass = middle.z + REACH_M;
    if from.z < glass || to.z > glass {
        return false;
    }
    let share = (from.z - glass) / (from.z - to.z).max(1e-4);
    from.lerp(to, share).xy().distance(middle.xy()) < ROSE_M
}
