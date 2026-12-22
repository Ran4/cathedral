//! Detached terrain preparation. No slot I/O, engine installation, tick or
//! fallback. The host owns transport checks and still owes the ordinary target
//! verification before it can consume a result.
//!
//! The reserved version and bindings here describe an in-memory candidate.
//! Nothing in this module changes the checkpoint codec or its accepted versions.

mod fields;
mod plan;
mod scene;

#[cfg(test)]
mod tests;

use crate::{ActorId, AreaMap, Checkpoint, EngineState, NavData, Round, ShelterMap, World};
use std::collections::BTreeMap;

pub(crate) use fields::PrivateFields;
pub use fields::{Field, Fields, IndexKind, Role};
pub use scene::*;

const V8: u32 = 8;
const RESERVED_V9: u32 = 9;
const CITY_V8: u64 = 0x1af1_b262_2a2d_f7d7;

/// The host's saved values. Position and yaw belong to the player character.
/// Version 8 has no authoritative velocity, jump phase or support id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostPose {
    pub pitch: f32,
    pub flying: bool,
}

/// Identity of the *finished* supporting geometry, including the walk mask,
/// stable indices, directed links, contact rules and solids. The host supplies
/// the identity. A profile name or a build id does not identify this model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    pub geometry: u64,
    pub terrain: [u8; 32],
}

/// The legacy data available to the host. NavData equality includes the walk
/// mask, edges and individual resident slots missing from the old fingerprint.
#[derive(Clone, Copy)]
pub struct LegacyMap<'a> {
    pub nav: &'a NavData,
    pub areas: &'a AreaMap,
    pub shelters: &'a ShelterMap,
}

impl LegacyMap<'_> {
    fn matches(self, reference: LegacyMap<'_>) -> bool {
        (std::ptr::eq(self.nav, reference.nav) || self.nav == reference.nav)
            && self.areas == reference.areas
            && self.shelters.shelters() == reference.shelters.shelters()
    }
}

/// Evidence about the actual source of a slot, independent of its header.
/// Only use Frozen when the host can identify the old df0dfb0 support model
/// uniquely. In particular, street Y isn't in geometry_fingerprint.
#[derive(Clone, Copy)]
pub enum Origin<'a, S, L> {
    Unknown,
    Ambiguous,
    Frozen(LegacyMap<'a>),
    Marked(&'a Bindings<S, L>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    UpgradeV8,
    VerifyOnly,
}

/// The target side of each checked field. Each leg goes from the preceding
/// pose to the corresponding saved path element, including zero-length legs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bindings<S, L> {
    pub model: Model,
    pub tracks: BTreeMap<Field, Track<S, L>>,
    pub indices: BTreeMap<Field, LocalIndex>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Track<S, L> {
    pub start: Binding<S>,
    pub steps: Vec<Step<S, L>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Step<S, L> {
    pub to: Surface<S>,
    pub via: Via<L>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalIndex {
    pub stable_id: String,
    pub slot: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MigrationError {
    VersionMismatch {
        header: u32,
        body: u32,
    },
    UnsupportedVersion(u32),
    UnknownOrigin,
    AmbiguousOrigin,
    UnexpectedMark,
    MissingMark,
    WrongModel,
    InvalidState(String),
    IncompleteFields,
    At {
        side: Side,
        field: Field,
        waypoint: Option<usize>,
        fault: Fault,
    },
}

/// The only adapter with access to private simulation state. Constructed
/// inside cathedral-sim, never by the outer host. No method installs a world.
/// See Fields for the contract of the private-field visitor.
#[derive(Clone, Copy)]
pub struct Access {
    pub(crate) whole: fn(&Checkpoint, &ActorId) -> Result<(), String>,
    pub(crate) parts: fn(&mut EngineState) -> (&mut World, &mut Round),
    pub(crate) fields: PrivateFields,
}

pub struct MigrationContext<'a, S, L> {
    pub header: u32,
    pub origin: Origin<'a, S, L>,
    pub player: &'a ActorId,
    pub scene: &'a dyn Scene<S, L>,
    pub access: Access,
}

pub struct Prepared<S, L> {
    pub checkpoint: Checkpoint,
    pub pose: HostPose,
    pub bindings: Bindings<S, L>,
    pub report: Report,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Report {
    pub mode: Mode,
    pub points: usize,
    pub legs: usize,
    pub dormant: usize,
    pub changed_heights: usize,
    pub changed_indices: usize,
}

/// Check the envelope before any state access. Existing direct restores
/// against unchanged maps (including nav-less worlds) are outside this route.
pub fn classify<S, L>(
    header: u32,
    body: u32,
    geometry: u64,
    origin: Origin<'_, S, L>,
    scene: &dyn Scene<S, L>,
) -> Result<Mode, MigrationError> {
    use MigrationError::*;
    if header != body {
        return Err(VersionMismatch { header, body });
    }
    if !matches!(body, V8 | RESERVED_V9) {
        return Err(UnsupportedVersion(body));
    }
    let target = scene.model();
    if target.terrain == [0; 32] {
        return Err(WrongModel);
    }
    match (body, origin) {
        (_, Origin::Ambiguous) => Err(AmbiguousOrigin),
        (V8, Origin::Marked(_)) => Err(UnexpectedMark),
        (V8, Origin::Frozen(map)) => {
            let reference = scene.frozen_map().ok_or(UnknownOrigin)?;
            if geometry != CITY_V8
                || !map.matches(reference)
                || super::geometry_fingerprint(Some(map.nav), map.areas, map.shelters) != CITY_V8
            {
                return Err(UnknownOrigin);
            }
            Ok(Mode::UpgradeV8)
        }
        (RESERVED_V9, Origin::Marked(saved)) => {
            if saved.model != target || geometry != target.geometry {
                return Err(WrongModel);
            }
            Ok(Mode::VerifyOnly)
        }
        (RESERVED_V9, _) => Err(MissingMark),
        _ => Err(UnknownOrigin),
    }
}

/// Consume an isolated checkpoint. A failure returns no partial state.
/// The caller keeps its original, including any running engine, untouched.
pub fn prepare<S: Copy + Eq, L: Copy + Eq>(
    mut checkpoint: Checkpoint,
    pose: HostPose,
    ctx: &MigrationContext<'_, S, L>,
) -> Result<Prepared<S, L>, MigrationError> {
    let model = ctx.scene.model();
    let mode = classify(
        ctx.header,
        checkpoint.version,
        checkpoint.geometry,
        ctx.origin,
        ctx.scene,
    )?;
    let whole = |value: &Checkpoint| {
        (ctx.access.whole)(value, ctx.player).map_err(MigrationError::InvalidState)
    };
    whole(&checkpoint)?;
    let (world, round) = (ctx.access.parts)(&mut checkpoint.state);
    let (bindings, report) = plan::convert(world, round, pose, ctx, mode, model)?;
    if mode == Mode::UpgradeV8 {
        checkpoint.geometry = model.geometry;
        checkpoint.version = RESERVED_V9;
        whole(&checkpoint)?;
    }
    Ok(Prepared {
        checkpoint,
        pose,
        bindings,
        report,
    })
}
