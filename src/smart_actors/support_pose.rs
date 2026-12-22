//! Visible support for an already selected actor pose. No ECS queries, clocks,
//! movement decisions, grip targets, or saved state live here.
//!
//! Resolve the root after the last visible XZ adjustment. Use that exact result
//! to plan both feet together, with the phase chosen by the body system. Read
//! the allowable pelvis drop *before* fixing grips. Only the three leg rotations
//! per side are written later. The same plan survives the two operations.

use bevy::math::{DQuat, DVec2, DVec3};

mod footprint;
mod leg;
mod shoe;
mod surface;
#[cfg(test)]
mod tests;

pub(crate) use leg::{DropRange, Leg, Rotations};
pub(crate) use surface::{Contacts, Crossing, Edge, Face, Hit, JoinKind, Slot};

/// The actor's point above its floor, independent of player skin, stature,
/// clearance under a swept body and the current position of either shoe.
const ACTOR_HEIGHT: f64 = 0.91;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    Door,
    Seat,
    Wall,
    Stocks,
    Treadwheel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Binding<S, L> {
    /// The side occupied at the actual display sample, also on an exact tie.
    Street {
        support: S,
        crossing: Option<Crossing<S, L>>,
    },
    /// A complete placement from the named pose owner, including its floor.
    Anchored {
        owner: Owner,
        support: S,
        world_y: f64,
    },
    /// Also used for a dormant traveller outside the street map.
    Free { world_y: f64 },
}

/// Independently measured support under the whole body. Never a root offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bearing<S> {
    pub support: S,
    pub world_y: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RootInput<S, L> {
    pub sim: DVec3,
    /// The final displayed coordinates (widen the renderer's f32 values).
    pub xz: [f64; 2],
    pub yaw: f64,
    pub binding: Binding<S, L>,
    pub bearing: Option<Bearing<S>>,
}

/// A hit on a named layer, with the XZ of the query retained for measurements.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point<S> {
    pub support: S,
    pub triangle: u32,
    pub world: DVec3,
    pub normal: DVec3,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RootPose<S, L> {
    input: RootInput<S, L>,
    revision: u64,
    world: DVec3,
    floor: Option<Point<S>>,
    join: Option<surface::Join<S, L>>,
}

impl<S: Copy, L: Copy> RootPose<S, L> {
    pub(crate) fn world(&self) -> DVec3 {
        self.world
    }

    pub(crate) fn input(&self) -> &RootInput<S, L> {
        &self.input
    }

    pub(crate) fn floor(&self) -> Option<Point<S>> {
        self.floor
    }

    /// Positive where an edge carries the whole body above the centre.
    pub(crate) fn bearing_above_point(&self) -> Option<f64> {
        Some(self.input.bearing?.world_y - self.floor?.world.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Root,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fault {
    InvalidInput,
    WrongRevision,
    MissingSurface,
    WrongSupport,
    BadTriangle(u32),
    BlockedCrossing,
    StaleLock,
    /// Includes outer boundaries and interior holes, even with four good corners.
    Uncovered {
        area_m2: f64,
    },
    Overlap {
        area_m2: f64,
    },
    /// The named plant would put the shoe through the adjoining higher step.
    Riser {
        penetration_m: f64,
    },
    OutOfReach {
        across_m: f64,
        maximum_m: f64,
    },
    IncompatibleLegs {
        left: DropRange,
        right: DropRange,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PoseFault<S, L> {
    pub part: Part,
    pub xz: [f64; 2],
    pub support: Option<S>,
    pub link: Option<L>,
    pub reason: Fault,
}

impl<S: Copy, L: Copy> RootInput<S, L> {
    fn fault(&self, reason: Fault) -> PoseFault<S, L> {
        let (support, link) = match self.binding {
            Binding::Street { support, crossing } => (Some(support), crossing.map(|c| c.link)),
            Binding::Anchored { support, .. } => (Some(support), None),
            Binding::Free { .. } => (None, None),
        };
        PoseFault {
            part: Part::Root,
            xz: self.xz,
            support,
            link,
            reason,
        }
    }
}

fn xz(v: DVec3) -> DVec2 {
    DVec2::new(v.x, v.z)
}

fn at(point: DVec2, y: f64) -> DVec3 {
    DVec3::new(point.x, y, point.y)
}

/// No sampling by proximity, no interpolation of end heights, no second lift
/// for work floors, Cut, seats or thresholds already owned by another pose.
pub(crate) fn resolve<S: Copy + Eq, L: Copy + Eq>(
    input: &RootInput<S, L>,
    contacts: &impl Contacts<S, L>,
) -> Result<RootPose<S, L>, PoseFault<S, L>> {
    let pos = DVec2::from_array(input.xz);
    if !input.sim.is_finite()
        || !pos.is_finite()
        || !input.yaw.is_finite()
        || input.bearing.is_some_and(|b| !b.world_y.is_finite())
    {
        return Err(input.fault(Fault::InvalidInput));
    }
    let (y, floor, join) = match input.binding {
        Binding::Street { support, crossing } => {
            let join = crossing
                .map(|c| surface::validate(c, support, contacts))
                .transpose()
                .map_err(|why| input.fault(why))?;
            let point = surface::sample(support, pos, contacts).map_err(|why| input.fault(why))?;
            (point.world.y + ACTOR_HEIGHT, Some(point), join)
        }
        Binding::Anchored { world_y, .. } | Binding::Free { world_y } => (world_y, None, None),
    };
    if !y.is_finite() {
        return Err(input.fault(Fault::InvalidInput));
    }
    Ok(RootPose {
        input: *input,
        revision: contacts.revision(),
        world: at(pos, y),
        floor,
        join,
    })
}

/// Turnshoe envelope in unscaled boot metres about the ankle. Heel and toe
/// are both positive distances. Local -Z points towards the toe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sole {
    Boot {
        height: f64,
        heel: f64,
        toe: f64,
        half_width: f64,
    },
    /// The end of the wooden leg already includes the missing boot height.
    Tip,
}

impl Sole {
    /// Dimensions of the current turnshoe. Height comes from the rig's own
    /// rest geometry. Body proportions are applied later by the pelvis.
    pub(crate) fn turnshoe(height: f64) -> Self {
        Self::Boot {
            height,
            heel: 0.058,
            toe: 0.168,
            half_width: 0.045,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Load {
    /// Keep a unique id per actor, side and uninterrupted plant, also at rest.
    /// Positive pitch rolls on the heel, negative on the toe. Radians measured
    /// from the actual support plane. Zero engages the whole sole.
    Plant { id: u64, pitch: f64 },
    /// Preserve the sampled animation unless the shoe needs to clear the floor.
    Swing { clearance: f64 },
}

/// The only history needed between visible samples. Drop it on a cold load,
/// a teleport or a change of pose owner. No dependency on render frame count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FootLock<S> {
    id: u64,
    part: Part,
    support: S,
    revision: u64,
    centre: DVec2,
    back: DVec2,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FootInput<S> {
    pub support: S,
    pub load: Load,
    pub previous: Option<FootLock<S>>,
    /// Optional planned XZ of the loaded heel, sole, toe or tip in actor-root
    /// metres, including stature. Used only on a fresh plant. None plants at
    /// the animated material point. An existing lock always wins.
    pub plant_xz: Option<[f64; 2]>,
    pub sole: Sole,
    pub leg: Leg,
    /// Current ankle (tip for a peg) and boot rotation, both relative to the
    /// unscaled pelvis. Include the authored thigh rotation in the chain.
    pub ankle: DVec3,
    pub rotation: DQuat,
}

/// Actual pelvis transform in the unscaled actor root. Supply the written
/// translation including the rest offset and stature, and the full build scale.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stance<S> {
    pub translation: DVec3,
    pub rotation: DQuat,
    pub scale: DVec3,
    pub feet: [FootInput<S>; 2],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PoseInput<'a, S, L> {
    pub root: &'a RootPose<S, L>,
    /// Already blended, scaled and modified by the actor's current walk.
    pub phase: f64,
    /// Required on a street. Ignored for a pose with its own leg writer.
    pub stance: Option<&'a Stance<S>>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FootTarget<S> {
    /// Ground at the selected material point, before swing clearance.
    pub ground: Point<S>,
    /// Actual limiting point of the tested envelope. Can differ from ground
    /// where a ridge lifts the middle of a boot or a swing clears a nosing.
    pub limiting: Point<S>,
    /// Corrected material point and ground normal in unscaled actor-root axes.
    pub local: DVec3,
    pub ankle_local: DVec3,
    pub normal: DVec3,
    pub lock: Option<FootLock<S>>,
    /// Signed vertical gaps, positive up. The flat reference is at the
    /// centre's floor. Terrain is measured at the requested (possibly locked)
    /// XZ. The two add to the incoming gap there, before correction.
    pub flat_gap: f64,
    pub terrain_delta: f64,
    pub original_xz: [f64; 2],
    /// After correction, relative to the ground at the reference point.
    pub gap: f64,
    pub min_gap: f64,
    /// Largest gap over the tested sole envelope, e.g. a heel over a step.
    pub max_gap: f64,
    pub reach: DropRange,
    fit: leg::Fit,
}

impl<S> FootTarget<S> {
    /// No new sampling or change to the root, pelvis, hands or other leg.
    pub(crate) fn rotations(&self, drop_m: f64) -> Option<Rotations> {
        self.fit.rotations(drop_m, self.reach)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Feet<S> {
    pub targets: [FootTarget<S>; 2],
    pub drop: DropRange,
}

impl<S> Feet<S> {
    /// Commit one common, already agreed pelvis drop to both leg solves.
    pub(crate) fn rotations(&self, drop_m: f64) -> Option<[Rotations; 2]> {
        Some([
            self.targets[0].rotations(drop_m)?,
            self.targets[1].rotations(drop_m)?,
        ])
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct DisplayPose<S> {
    pub world: DVec3,
    pub phase: f64,
    /// None means that the existing pose explicitly owns both feet.
    pub feet: Option<Feet<S>>,
}

/// Plan once. Use the overlap of the two reach intervals before the hand pass.
/// Applying the later rotation targets is independent of the surface lookup.
pub(crate) fn place<S: Copy + Eq, L: Copy + Eq>(
    input: &PoseInput<'_, S, L>,
    contacts: &impl Contacts<S, L>,
) -> Result<DisplayPose<S>, PoseFault<S, L>> {
    let root = input.root;
    if root.revision != contacts.revision() {
        return Err(root.input.fault(Fault::WrongRevision));
    }
    if !input.phase.is_finite() {
        return Err(root.input.fault(Fault::InvalidInput));
    }
    let mut display = DisplayPose {
        world: root.world,
        phase: input.phase,
        feet: None,
    };
    let Some(floor) = root.floor else {
        return Ok(display);
    };
    let stance = input
        .stance
        .ok_or_else(|| root.input.fault(Fault::InvalidInput))?;
    let frame = leg::Frame::new(root.world, root.input.yaw, stance)
        .ok_or_else(|| root.input.fault(Fault::InvalidInput))?;
    let left = shoe::plan(root, floor, &frame, Part::Left, &stance.feet[0], contacts)?;
    let right = shoe::plan(root, floor, &frame, Part::Right, &stance.feet[1], contacts)?;
    let drop = left.reach.intersection(right.reach).ok_or_else(|| {
        root.input.fault(Fault::IncompatibleLegs {
            left: left.reach,
            right: right.reach,
        })
    })?;
    display.feet = Some(Feet {
        targets: [left, right],
        drop,
    });
    Ok(display)
}
