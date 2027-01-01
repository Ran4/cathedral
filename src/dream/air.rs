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
use std::f32::consts::FRAC_PI_4;

/// As thick as a roof is to something that flies.
const SHELL_M: f32 = 0.5;
/// Nobody flies out of the picture. So far from the middle of the city, and so high over the
/// cathedral's floor.
const MIDDLE: Vec2 = vec2(-20.0, -40.0);
pub(super) const WORLD_M: f32 = 560.0;
pub(super) const CEILING_M: f32 = 140.0;
/// The feet of the Lanthorn stand under its floor.
const FOOT: f32 = -1.0;

/// How far out the stone of the west front reaches.
const FRONT_Z: f32 = 80.6;

/// The crossing, which the dome stands over.
const DOME: Vec2 = vec2(0.0, -23.0);

/// The buttresses of the nave and the choir, each with two leaps over the roof of the aisle.
const FLYERS: [f32; 11] = [
    56.0, 48.0, 40.0, 32.0, 24.0, 16.0, 8.0, -54.0, -62.0, -70.0, -76.0,
];

/// How high the Lanthorn is over this place, in metres over its floor, without the north tower.
/// What is open under an arch is not told apart from the arch. A test holds it against the church
/// that is drawn.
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
    if x < 25.6 && (63.5..80.6).contains(&z) {
        add(41.6);
    }
    if (15.0..45.2).contains(&x) && FLYERS.iter().any(|flyer| (z - flyer).abs() < 0.6) {
        add(36.2 - 0.37 * (x - 15.0));
        // The pinnacles on the two piers of each.
        for (pier, tip) in [(30.0, 40.0), (44.2, 33.5)] {
            add(tip - 7.0 * (x - pier).abs());
        }
    }
    // The transept, and the gable at either end of it.
    let across = (z - DOME.y).abs();
    if x < 68.3 && across < 17.6 {
        add(39.2 + 15.6 * (1.0 - across / 17.6));
    }
    if (68.0..71.0).contains(&x) && across < 18.6 {
        add(42.0 + 18.0 * (1.0 - across / 18.6));
    }
    // The four stairs in its corners.
    if (15.0..25.6).contains(&x) && (18.5..26.0).contains(&across) {
        add(41.3);
        if (19.6..24.0).contains(&x) && across > 19.0 && across < 24.0 {
            add(56.0);
        }
    }
    // The apse and its ring of chapels.
    let round = at.distance(vec2(0.0, -82.0));
    if z < -82.0 && round < 24.4 {
        add(18.2 + 8.6 * ((24.4 - round) / 9.5).min(1.0));
        if round < 16.9 {
            add(39.2 + (15.6 - round).max(0.0));
        }
    }
    // The west front, from the doors to the gable over the rose.
    if x < 45.0 && (78.0..FRONT_Z).contains(&z) {
        add(30.0);
        add(66.0 - 1.7 * x);
        if (13.0..17.6).contains(&x) {
            add(53.0);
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
    // The drum with its walk and its eight turrets, the dome, and the lantern on top.
    let round = at.distance(DOME);
    if round < 26.6 {
        add(65.2);
        let up = (1.0 - (round / 23.0).powi(2)).max(0.0).sqrt();
        add(63.5 + 27.6 * up.powf(0.8));
        let turret = at - DOME;
        let eighth = (turret.y.atan2(turret.x) / FRAC_PI_4 - 0.5).rem_euclid(1.0);
        let aside = (eighth - (eighth > 0.5) as u32 as f32).abs() * FRAC_PI_4 * round;
        if round > 20.0 && aside < 2.6 {
            add(73.0);
        }
        if round < 4.6 {
            add(103.0);
        }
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

    /// What a thing that falls from here lands on, without the north tower.
    pub fn under(&self, from: Vec3) -> f32 {
        let at = from.xz();
        let street = self.ground(at);
        // Before the glass of the rose it is the stone below it, and not the gable above.
        let own = from - ROSE - Vec3::Y * self.church();
        let wide = ROSE_M + 0.4;
        if (0.0..FRONT_Z - ROSE.z).contains(&own.z) && own.x.abs() < wide && own.y < wide {
            let sill = -(wide * wide - own.x * own.x).sqrt();
            let lies = own.y > sill - 0.6;
            return if lies { from.y - own.y + sill } else { street };
        }
        // The rain takes the church for a box that is as high over the aisles as over the nave.
        if let Some(top) = church(at) {
            return street.max(top + self.church());
        }
        let roof = self.cover.as_deref().map(|cover| cover.sample(at.x, at.y));
        street.max(roof.map_or(street, |cover| cover.impact_y.max(cover.ground_y)))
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
        let church = church(plan);
        let top = church.into_iter().chain(self.tower.top(plan));
        let top = top.reduce(f32::max);
        if over > FOOT && !before_the_glass(own) && top.is_some_and(|top| over < top) {
            return true;
        }
        if church.is_some() && over > FOOT {
            return false;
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

/// The first place on the shortest way from here to there that does not go over the cathedral:
/// there, or a corner of its plot.
pub(super) fn round_the_church(from: Vec2, to: Vec2) -> Vec2 {
    const LOW: Vec2 = vec2(-64.0, -128.0);
    const HIGH: Vec2 = vec2(64.0, 79.5);
    let clear = |a: Vec2, b: Vec2| {
        let way = b - a;
        let [one, other] =
            [LOW, HIGH].map(|edge| (edge - a) / way.map(|x| x.abs().max(1e-4).copysign(x)));
        let (begins, ends) = (one.min(other).max_element(), one.max(other).min_element());
        begins >= ends || ends <= 0.0 || begins >= 1.0
    };
    if clear(from, to) {
        return to;
    }
    let corners = [
        vec2(-76.0, -140.0),
        vec2(-76.0, 94.0),
        vec2(76.0, -140.0),
        vec2(76.0, 94.0),
    ];
    let onwards = |corner: Vec2| {
        if clear(corner, to) {
            return corner.distance(to);
        }
        let more = corners
            .iter()
            .filter(|next| clear(corner, **next) && clear(**next, to));
        more.map(|next| corner.distance(*next) + next.distance(to))
            .fold(f32::INFINITY, f32::min)
    };
    let seen = corners
        .into_iter()
        .filter(|corner| clear(from, *corner) && from.distance(*corner) > 12.0);
    seen.map(|corner| (from.distance(corner) + onwards(corner), corner))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(to, |(_, corner)| corner)
}
