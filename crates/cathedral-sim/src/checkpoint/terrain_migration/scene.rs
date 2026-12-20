//! Read-only questions for the frozen and final scenes. The caller supplies
//! stable SupportId and LinkId types as S and L. Triangle slots are transient.

use super::{Bindings, Field, LegacyMap, LocalIndex, MigrationError, Mode, Model, Track};
use crate::{RoadCart, Round, Vec3, World, rooms::DoorState};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Frozen,
    Target,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layer {
    Street,
    Room,
    Stair,
    Deck,
    Roof,
    Ramp,
    Gate,
    Fixed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Surface<S> {
    pub id: S,
    pub layer: Layer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Binding<S> {
    On(Surface<S>),
    /// Free non-flying pose in an identified interval above this surface.
    Air(Surface<S>),
    Flying,
    Dormant,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Via<L> {
    Street,
    Local,
    Link(L),
}

/// Directed permission returned by a whole-leg check. Only a link can
/// authorize crossing between different supports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Passage<S, L> {
    Street,
    Local,
    Link { id: L, from: S, to: S },
}

/// Facts at the actual XZ, in world metres. Body bounds are produced by the
/// controller's f32 footprint and contact rule, never by a centre ray.
/// Anchor references need not be at walking height (lamps, clues, etc).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Height {
    Walk {
        floor: f64,
    },
    Anchor {
        reference: f64,
    },
    Contact {
        rest: f32,
        min: f32,
        max: f32,
    },
    /// Open interval for the body centre, with a known continuation down to
    /// the named support. The scene must certify the entire free interval.
    Air {
        rest: f32,
        above: f32,
        below: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample<S> {
    pub surface: Surface<S>,
    pub height: Height,
}

impl<S: Copy + Eq> Sample<S> {
    /// Collapse identical hits on a triangulation seam only. Candidates must
    /// already satisfy the named footprint/interval and volume tests.
    pub fn unique(candidates: impl IntoIterator<Item = Self>) -> Result<Self, Fault> {
        let mut hits = candidates.into_iter();
        let first = hits.next().ok_or(Fault::MissingSupport)?;
        if hits.any(|hit| hit != first) {
            return Err(Fault::AmbiguousSupport);
        }
        Ok(first)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lookup<T> {
    /// Resolve from the frozen source, with no hint about phase or support.
    Frozen,
    /// Map a proven origin through the named old-to-new correspondence.
    Map(T),
    /// Recheck a marked pose against the identical final model.
    Stored(T),
}

#[derive(Clone, Copy, Debug)]
pub struct Point<'a> {
    pub field: &'a Field,
    pub waypoint: Option<usize>,
    pub at: Vec3,
    /// Door state from this checkpoint, even during a warm restore.
    pub doors: &'a BTreeMap<String, DoorState>,
}

#[derive(Clone, Copy, Debug)]
pub struct Supported<S> {
    pub at: Vec3,
    pub surface: Surface<S>,
}

#[derive(Clone, Copy, Debug)]
pub struct Leg<'a, S, L> {
    pub side: Side,
    pub end: Point<'a>,
    pub from: Supported<S>,
    pub to: Supported<S>,
    pub exact_local: bool,
    /// For an upgrade, the proven old passage being mapped. For a marked
    /// save, the exact recorded passage. No hint on a frozen-source probe.
    pub prior: Lookup<Via<L>>,
}

/// One actually visible team. The leader's future walk is not its trail.
/// Version 8 contains neither axle history nor wheel or horse phase.
pub struct Cart<'a, S, L> {
    pub side: Side,
    pub mode: Mode,
    pub team: &'a RoadCart,
    pub world: &'a World,
    pub round: &'a Round,
    /// Available for the final model, including a marked reread.
    pub leader: Option<&'a Track<S, L>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Fault {
    MissingSupport,
    AmbiguousSupport,
    InvalidSample,
    WrongHeight,
    BlockedInterval,
    MissingVolume,
    AmbiguousVolume,
    BlockedVolume { obstacle: String },
    MissingPassage,
    AmbiguousPassage,
    BlockedLeg { obstacle: String },
    MissingCartHistory { possible_obstacle: Option<String> },
    AmbiguousCartHistory { possible_obstacle: Option<String> },
    WrongDirection,
    MissingIndex,
    AmbiguousIndex,
    StaleBinding,
}

/// A unique, checked match in each model. Same stable key, possibly different
/// array positions. A key can include a containing patch or an owning actor.
pub struct IndexPair {
    pub source: LocalIndex,
    pub target: LocalIndex,
}

/// One namespace, e.g. the ordered spots of a named patch. Resolve the
/// enclosing patch first. Equal lengths do not imply equal slot order.
pub struct IndexTable<'a> {
    source: Vec<&'a str>,
    target: Vec<&'a str>,
    slots: BTreeMap<&'a str, usize>,
}

impl<'a> IndexTable<'a> {
    pub fn new(
        source: impl IntoIterator<Item = &'a str>,
        target: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, Fault> {
        let source: Vec<_> = source.into_iter().collect();
        let target: Vec<_> = target.into_iter().collect();
        let mut slots = BTreeMap::new();
        for list in [&source, &target] {
            slots.clear();
            for (slot, &id) in list.iter().enumerate() {
                if id.is_empty() {
                    return Err(Fault::MissingIndex);
                }
                if slots.insert(id, slot).is_some() {
                    return Err(Fault::AmbiguousIndex);
                }
            }
        }
        Ok(Self {
            source,
            target,
            slots,
        })
    }

    pub fn resolve(&self, side: Side, slot: usize) -> Result<IndexPair, Fault> {
        let list = match side {
            Side::Frozen => &self.source,
            Side::Target => &self.target,
        };
        let &id = list.get(slot).ok_or(Fault::MissingIndex)?;
        let &mapped = self.slots.get(id).ok_or(Fault::MissingIndex)?;
        Ok(IndexPair {
            source: LocalIndex {
                stable_id: id.into(),
                slot,
            },
            target: LocalIndex {
                stable_id: id.into(),
                slot: mapped,
            },
        })
    }
}

pub trait Scene<S, L> {
    fn model(&self) -> Model;

    /// Canonical df0dfb0 map bound to this scene's old contact rules and
    /// solids, independent of the slot's origin proof. None disables upgrades.
    fn frozen_map(&self) -> Option<LegacyMap<'_>>;

    /// Include non-positional invariants (reservation owners, loaded door
    /// set, area membership, road parties and load clearance). On the target,
    /// check the complete field inventory against the resulting bindings.
    fn audit(
        &self,
        side: Side,
        world: &World,
        round: &Round,
        bindings: Option<&Bindings<S, L>>,
    ) -> Result<(), MigrationError>;

    /// Require a verified footprint for this trip and load from this world.
    /// Never extend the leader's heading backwards or reuse a live trail.
    /// Use MissingCartHistory if no trail can be established and
    /// AmbiguousCartHistory for competing trails. Keep possible obstacles
    /// separate from proven hits.
    fn cart(&self, _cart: Cart<'_, S, L>) -> Result<(), Fault> {
        Err(Fault::MissingCartHistory {
            possible_obstacle: None,
        })
    }

    /// Return the unique eligible sample, or MissingSupport, AmbiguousSupport
    /// or the actual obstruction. Do not select the nearest point or highest
    /// roof. Map uses source XYZ, not a tentative destination Y.
    fn sample(&self, point: Point<'_>, lookup: Lookup<Binding<S>>) -> Result<Sample<S>, Fault>;

    /// Check the exact proposed pose, including real body volume, active
    /// barriers and headroom. For Air also prove free continuation. For
    /// non-body anchors check the named attachment and local interval.
    /// Return MissingVolume for absent coverage, AmbiguousVolume for competing
    /// volumes and BlockedVolume for an actual obstruction. This also applies
    /// to Flying, which has no support sample.
    fn check(&self, side: Side, point: Point<'_>, binding: Binding<S>) -> Result<(), Fault>;

    /// Check the full swept leg, including mask and permitted direction.
    /// The height of the endpoints never exempts a leg from this call.
    /// Return MissingPassage or AmbiguousPassage for absent or competing
    /// ordered crossings. Preserve WrongDirection and BlockedLeg separately.
    fn passage(&self, leg: Leg<'_, S, L>) -> Result<Passage<S, L>, Fault>;

    /// Resolve the saved slot in its own model, then look up its stable key
    /// in the target. For Side::Target verify both against that same model.
    fn index(&self, side: Side, field: &Field, slot: usize) -> Result<IndexPair, Fault>;
}
