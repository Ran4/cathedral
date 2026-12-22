//! Geometry for existing behaviours. The host still chooses participants,
//! clock, visibility, inventory, animation and whether to emit a cue.

use super::geometry::{add, dot, sub, unit, valid};
use super::{Hit, Problem, SampleKey, WorldPoint, Xyz, Xz};

mod flock;
pub use flock::*;

/// Reference at the exact XZ of an actor, grip, head or bird. A grip's
/// point is already in world space. Its floor is the reachable layer at
/// the grip, not a second translation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Located<S> {
    pub at: WorldPoint,
    pub floor: Hit<S>,
}

impl<S> Located<S> {
    fn check(&self) -> Result<(), Problem> {
        if !self.at.valid() || !self.floor.at.valid() || self.at.xz != self.floor.at.xz {
            return Err(Problem::InvalidValue);
        }
        super::geometry::normal(self.floor.normal)
    }

    pub fn height_m(&self) -> f64 {
        self.at.world_y - self.floor.at.world_y
    }

    // Compare in world coordinates with the same addition on both sides.
    // E.g. (17.1 + 1.1) - 17.1 need not reproduce the exclusive bound.
    fn between(&self, min: f64, max: f64) -> bool {
        let y = self.floor.at.world_y;
        (y + min..y + max).contains(&self.at.world_y)
    }
}

/// Evidence supplied for the particular pair by the host. A shared
/// support still requires the ordinary clear segment. A named passage
/// must have been checked in this direction, including any return links.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Passage<S> {
    Closed,
    Shared,
    Checked { from: S, to: S },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Relation<S> {
    pub a: Located<S>,
    pub b: Located<S>,
    pub plan_m: f64,
    pub spatial_m: f64,
    pub connected: bool,
}

fn plan2(a: Xz, b: Xz) -> f64 {
    let v = sub(a, b);
    dot(v, v)
}

fn spatial2(a: WorldPoint, b: WorldPoint) -> f64 {
    plan2(a.xz, b.xz) + (a.world_y - b.world_y).powi(2)
}

pub fn relation<S: Copy + Eq>(
    a: Located<S>,
    b: Located<S>,
    passage: Passage<S>,
) -> Result<Relation<S>, Problem> {
    a.check()?;
    b.check()?;
    let ends = (a.floor.support, b.floor.support);
    let connected = match passage {
        Passage::Closed => false,
        Passage::Shared => ends.0 == ends.1,
        Passage::Checked { from, to } => (from, to) == ends,
    };
    Ok(Relation {
        a,
        b,
        plan_m: plan2(a.at.xz, b.at.xz).sqrt(),
        spatial_m: spatial2(a.at, b.at).sqrt(),
        connected,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodRange {
    pub direction: Xz,
    pub gap_m: f64,
    pub goal: Xz,
    /// An existing follower can watch at the edge. A fresh approach
    /// beyond the leash is rejected before getting a FoodRange.
    pub outside: bool,
    pub goal_in_leash: bool,
}

impl FoodRange {
    /// Backing away goes beyond the clear dog-to-carrier segment, so
    /// the host must also verify the separate stretch behind the dog.
    pub fn can_step(self, behind_clear: bool) -> bool {
        !self.outside
            && self.gap_m.abs() > 0.01
            && (self.gap_m > 0. || (self.goal_in_leash && behind_clear))
    }
}

impl<S> Relation<S> {
    /// A is the dog, B the physical carrier. The host already selected
    /// Pip or Bracken, the office and a valid portion. The saved base
    /// contributes XZ to these rules only, never a new Y for the dog.
    pub fn dog_food(
        &self,
        base: Xz,
        leash_m: f64,
        fresh: bool,
    ) -> Result<Option<FoodRange>, Problem> {
        if !valid(base) || !valid([leash_m]) || leash_m < 0. {
            return Err(Problem::InvalidValue);
        }
        let walk = self.b.floor.at.world_y + crate::nav::WALK_Y;
        let (dog, carrier) = (self.a.at.xz, self.b.at.xz);
        let outside = plan2(carrier, base) > leash_m * leash_m;
        let limit = if fresh { 6. } else { 12. };
        if !self.connected
            || !(walk - 1. ..=walk + 1.).contains(&self.b.at.world_y)
            || plan2(dog, carrier) > limit * limit
            || plan2(dog, base) > leash_m * leash_m
            || (fresh && outside)
        {
            return Ok(None);
        }
        let direction = if carrier == dog {
            [0., -1.]
        } else {
            unit(sub(carrier, dog))?
        };
        let goal = add(carrier, direction, -3.);
        Ok(Some(FoodRange {
            direction,
            goal,
            gap_m: self.plan_m - 3.,
            outside,
            goal_in_leash: plan2(goal, base) <= leash_m * leash_m,
        }))
    }

    /// A is the individual rat, B the actor or player. Visibility, colony
    /// timing and which mover makes the first footfall stay with the host.
    pub fn rat_near(&self, walking: bool) -> bool {
        self.connected
            && walking
            && self.b.at.world_y <= self.b.floor.at.world_y + 2.5
            && self.plan_m <= 2.5
    }
}

/// Use the hen's current feet, including on a lid or platform. The host
/// checks sight to the chest and retains the existing armed/watch state.
pub fn hen_near(feet: WorldPoint, eye: WorldPoint) -> Result<bool, Problem> {
    if !feet.valid() || !eye.valid() {
        return Err(Problem::InvalidValue);
    }
    Ok(plan2(feet.xz, eye.xz) < 4.
        && (feet.world_y + 0.35..feet.world_y + 2.2).contains(&eye.world_y))
}

/// World mean of actual participants. Pass only the departing pigeons
/// and +0.25 at flush, or the prepared swallows and zero for the call.
pub fn sound_origin(points: &[WorldPoint], raise_m: f64) -> Result<WorldPoint, Problem> {
    if points.is_empty() || !valid([raise_m]) {
        return Err(Problem::InvalidValue);
    }
    let mut total = [0.; 3];
    for &p in points {
        if !p.valid() {
            return Err(Problem::InvalidValue);
        }
        for (sum, value) in total.iter_mut().zip(p.xyz()) {
            *sum += value;
        }
    }
    let mut at = WorldPoint::from_xyz(total.map(|v| v / points.len() as f64));
    at.world_y += raise_m;
    if !at.valid() {
        return Err(Problem::InvalidValue);
    }
    Ok(at)
}
