//! The read-only semantic world mirror the ECS queries, and its types.
//!
//! `cathedral_sim` owns the world. This module deliberately contains no
//! mutation helpers for inventory or offers: a complete snapshot is the only
//! way semantic state enters the Bevy application.
//!
//! The reconciliation machinery is gone with the sidecar. Session ids, event
//! sequence gaps, stale revisions and resynchronization existed because a
//! snapshot could be lost, reordered or truncated in a pipe. The engine now
//! hands its snapshots over a typed in-process channel, so the mirror is a
//! projection and nothing more.
//!
//! What survives is [`ValidatedSnapshot`]: the actors' names, appearances and
//! item labels are written by an LLM, and this is where that text is bounded
//! and shape-checked before it reaches the ECS or a UI node.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    error::Error,
    fmt,
};

use bevy::{
    // Bevy's own maps for the id indices, not std's: they default to
    // `FixedHasher` (foldhash) where std hashes every key with SipHash. These
    // maps are rebuilt on world revisions and looked into by a dozen systems
    // every frame, and nothing in them is adversarial — the ids are the sim's
    // own seeded handles, never LLM-authored text.
    platform::collections::{HashMap as IdMap, HashSet as IdSet},
    prelude::{Component, Resource, Vec3},
};
use cathedral_sim::rooms::DoorState;
use serde::{Deserialize, Deserializer, Serialize, de};

/// Maximum id length the projection accepts.
pub const MAX_ID_CHARS: usize = 128;
/// Sanity ceilings on a projection, expressed as *the authored world, plus
/// whatever the crowd knob is allowed to add* — not as round numbers. They
/// exist to refuse a snapshot the sim could not honestly have produced, so
/// each one has to move when the sim's honest maximum does: at
/// `extra_ambient_npcs: 20000` the roster is twenty-odd times the shipped
/// cast, and a fixed 1,024 would reject every snapshot of that world with
/// "malformed snapshot: snapshot contains too many actors" — a city that
/// renders its buildings and none of its people.
const AUTHORED_ACTORS_HEADROOM: usize = 2_048;
const MAX_ACTORS: usize = AUTHORED_ACTORS_HEADROOM + CROWD_MAX;
/// Two stacks a head is generous: the round seeds one purse each, and a
/// citizen may be carrying one thing besides it.
const MAX_ITEMS: usize = 8_192 + 2 * CROWD_MAX;
const MAX_OFFERS: usize = 4_096;
/// The sim's own ceiling on generated citizens
/// (`config.ron: smart_actors.extra_ambient_npcs`), so the two cannot drift.
const CROWD_MAX: usize = cathedral_sim::MAX_EXTRA_AMBIENT_NPCS as usize;

/// The two crowd-sensitive ceilings, for the test that guards them.
#[cfg(test)]
pub(super) fn max_actors() -> usize {
    MAX_ACTORS
}

#[cfg(test)]
pub(super) fn max_items() -> usize {
    MAX_ITEMS
}
/// The second gate on the sim's own `marks::MARKS_MAX`. The sim caps the set
/// already; this is the projection refusing to trust it, exactly as
/// `MAX_ACTORS` does not trust the roster.
const MAX_MARKS: usize = 256;
/// Doors are hand-authored in `assets/world/rooms.json`, a few to a building.
const MAX_DOORS: usize = 256;
const MAX_LABEL_CHARS: usize = 256;
/// A stack's metadata is a handful of short catalog-declared descriptors; a
/// projection carrying more is malformed.
const MAX_METADATA_ENTRIES: usize = 16;
/// The slot model's capacity (`features/extra_pockets.md`): two stack-units per
/// cavity, total. The sim enforces it; the mirror is the gate for every other
/// snapshot source, and the inventory screen lays out against it.
pub(super) const MAX_POCKETED_PER_SLOT: usize = 2;

/// Stable, opaque identity of an actor in the engine's world.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActorId(pub String);

/// Stable, opaque identity of an item in the engine's world.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ItemId(pub String);

/// One mover's latest pose off the engine's hot channel — the host-side twin of
/// `cathedral_sim::ActorMotion`, projected out of [`cathedral_sim::EngineMessage::Movement`]
/// exactly as the clock is projected out of its own message: a plain per-poll
/// value, never a snapshot, never a revision bump (features/implemented/movement/06_engineering.md,
/// the hot/cold split). `seq` bumps on every fresh sample so the interpolator can
/// tell a new 20 Hz tick from a re-read of the same one.
#[derive(Debug, Clone, Copy, Default)]
pub struct MotionSample {
    pub position: Vec3,
    pub facing_yaw: f32,
    pub speed: f32,
    pub gait_phase: f32,
    pub swaddle_lift: Option<f32>,
    pub seq: u64,
}

/// The latest [`MotionSample`] for each mover, written in the `Movement` arm of
/// `process_engine_message` and read by `actors::drive_npc_bodies`. Non-movers
/// never appear here, so the interpolator leaves them entirely to the snapshot
/// reconcile pass.
#[derive(Resource, Default, Debug)]
pub struct MovementInbox(pub HashMap<ActorId, MotionSample>);

/// A protocol position, in metres.
///
/// Deserialization is intentionally stricter than serde_json's default: NaN
/// and infinities never become part of a snapshot, even if another serde input
/// format happens to support them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Position {
    pub fn new(x: f32, y: f32, z: f32) -> Result<Self, InvalidPosition> {
        let position = Self { x, y, z };
        position.validate()?;
        Ok(position)
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn validate(self) -> Result<(), InvalidPosition> {
        if self.is_finite() {
            Ok(())
        } else {
            Err(InvalidPosition)
        }
    }

    pub fn try_from_vec3(value: Vec3) -> Result<Self, InvalidPosition> {
        Self::new(value.x, value.y, value.z)
    }
}

impl<'de> Deserialize<'de> for Position {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct WirePosition {
            x: f32,
            y: f32,
            z: f32,
        }

        let wire = WirePosition::deserialize(deserializer)?;
        Self::new(wire.x, wire.y, wire.z).map_err(de::Error::custom)
    }
}

impl TryFrom<Vec3> for Position {
    type Error = InvalidPosition;

    fn try_from(value: Vec3) -> Result<Self, Self::Error> {
        Self::try_from_vec3(value)
    }
}

impl From<Position> for Vec3 {
    fn from(value: Position) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

impl From<&Position> for Vec3 {
    fn from(value: &Position) -> Self {
        (*value).into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidPosition;

impl fmt::Display for InvalidPosition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("position coordinates must all be finite")
    }
}

impl Error for InvalidPosition {}

/// Which side controls an actor's decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorControl {
    Llm,
    Player,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActorSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resident: Option<cathedral_sim::round::residents::ResidentStatus>,
    pub id: ActorId,
    pub name_for_player: String,
    pub control: ActorControl,
    pub position_m: Position,
    /// Static seeded NPC orientation, radians (yaw 0 faces -Z). The render is
    /// the only place the player can read the sound witness rule from, so the
    /// actor view must rotate to exactly this.
    #[serde(default)]
    pub facing_yaw: f32,
    /// The sim-composed body appearance (`features/npc_bodies.md` §2). The
    /// enums are the sim's own renderer-facing vocabulary — mirroring them
    /// here would only be drift risk, so the type crosses as-is.
    #[serde(default)]
    pub appearance: cathedral_sim::AppearanceSnapshot,
    pub holds: Vec<ItemId>,
    /// The looping gesture the actor is holding, or `None`
    /// (`features/npc_bodies.md` §7). Only `dance` loops; the host drives the
    /// dance pose from this field, so a player who arrives mid-loop still sees
    /// it. The sim enum crosses as-is for the same reason `appearance` does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_gesture: Option<cathedral_sim::GestureKind>,
    /// Publicly-visible carriage axes (`features/npc_bodies.md` §8): drunkenness,
    /// weariness, each a finite `0..=1`. `body.rs` reads them to dress the walk
    /// (sway, stoop) without moving the actor. The sim enums cross as-is like
    /// `appearance`; skipped when empty — the universal case — so the mirror is
    /// byte-identical to before M5 for every actor no debug hook touched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<(cathedral_sim::StatusKind, f32)>,
    /// Pocketed stack-units (`features/extra_pockets.md`): one entry per unit
    /// riding a body cavity, naming the slot and the held stack it came out of.
    /// The unit stays in `holds` — a pocket entry is a reservation, not a move —
    /// so the host reads this to know a carry prop must *not* render and to
    /// build the inventory screen's body sections. The sim enum crosses as-is
    /// like `statuses`; skipped when empty, which is the universal case.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pockets: Vec<(cathedral_sim::BodySlot, ItemId)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSnapshot {
    pub id: ItemId,
    /// The catalog kind ("spark", "loaf"); the display name below is derived
    /// from it sim-side so the host never needs the catalog.
    pub kind: String,
    /// The catalog-derived display name shown to the player.
    pub name: String,
    /// The catalog-derived plural noun phrase, so the host can pluralize counts
    /// (including irregulars like "loaves") without the catalog.
    pub display_plural: String,
    pub visual_key: String,
    /// How many units in this stack (always ≥ 1).
    pub quantity: u32,
    /// The catalog-declared descriptors that are part of stack identity.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfferSnapshot {
    pub item_id: ItemId,
    pub giver_id: ActorId,
    pub target_id: Option<ActorId>,
    pub created_seq: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadCartSnapshot {
    pub party_id: String,
    pub leader_id: ActorId,
    pub load: Vec<cathedral_sim::CartLoadKind>,
    /// Where the merchant has walked, the newest point first.
    #[serde(default)]
    pub walk: Vec<Position>,
}

/// One chalk mark, as the renderer reads it (`features/implemented/chalking_the_walls.md`
/// M3). The sim's quantized wire record, in Bevy's units.
///
/// Deliberately no orientation: the sim does not know which way a door faces
/// (a place entry is a walkable point and nothing more), so the *host* — which
/// owns the collision world and the city plan — works out which surface a mark
/// lies on and which way it points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkSnapshot {
    pub id: u64,
    pub kind: cathedral_sim::marks::MarkKind,
    pub point: Position,
    /// `strength * 100` — the opacity ramp, and what decides "half-washed".
    pub strength_pct: u8,
    pub strokes: u8,
}

/// Complete public semantic state, as the engine last published it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldSnapshot {
    pub world_revision: u64,
    pub player_id: ActorId,
    pub actors: Vec<ActorSnapshot>,
    pub items: Vec<ItemSnapshot>,
    pub offers: Vec<OfferSnapshot>,
    #[serde(default)]
    pub road_carts: Vec<RoadCartSnapshot>,
    #[serde(default)]
    pub marks: Vec<MarkSnapshot>,
    /// The rooms layer's doors, by threshold id.
    #[serde(default)]
    pub doors: Vec<(String, DoorState)>,
}

// ------------------------------------------------- the sim → renderer boundary
//
// The sim is f64 and its ids and sequences are its own types (D1). This is the
// one place those become the f32, Bevy-shaped values the ECS and the UI read.
// The conversion is lossy by design and deliberately *not* validating: what it
// produces is fed straight into [`WorldMirror::replace_snapshot`], which is the
// gate.

/// Metres, f64 → f32.
pub fn position_from_sim(position: cathedral_sim::Vec3) -> Position {
    Position {
        x: position.x as f32,
        y: position.y as f32,
        z: position.z as f32,
    }
}

/// Metres, f64 → the renderer's own vector.
pub fn vec3_from_sim(position: cathedral_sim::Vec3) -> Vec3 {
    Vec3::new(position.x as f32, position.y as f32, position.z as f32)
}

pub fn actor_id_from_sim(id: &cathedral_sim::ActorId) -> ActorId {
    ActorId(id.as_str().to_owned())
}

/// A carriage status value forced to a finite `0..=1` (`features/npc_bodies.md`
/// §8). Non-finite reads as 0 — no carriage rather than an undefined pose.
fn clamp_status(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn item_id_from_sim(id: &cathedral_sim::ItemId) -> ItemId {
    ItemId(id.as_str().to_owned())
}

impl From<cathedral_sim::Control> for ActorControl {
    fn from(value: cathedral_sim::Control) -> Self {
        match value {
            cathedral_sim::Control::Llm => Self::Llm,
            cathedral_sim::Control::Player => Self::Player,
        }
    }
}

impl From<&cathedral_sim::PublicSnapshot> for WorldSnapshot {
    fn from(snapshot: &cathedral_sim::PublicSnapshot) -> Self {
        Self {
            // The sim's revisions and sequences count up from zero and never
            // go back; the saturating cast is a formality.
            world_revision: snapshot.world_revision.max(0) as u64,
            player_id: actor_id_from_sim(&snapshot.player_id),
            actors: snapshot
                .actors
                .iter()
                .map(|actor| ActorSnapshot {
                    resident: actor.resident.clone(),
                    id: actor_id_from_sim(&actor.id),
                    name_for_player: actor.name_for_player.clone(),
                    control: actor.control.into(),
                    position_m: position_from_sim(actor.position_m),
                    facing_yaw: actor.facing_yaw as f32,
                    appearance: actor.appearance.clone(),
                    holds: actor.holds.iter().map(item_id_from_sim).collect(),
                    active_gesture: actor.active_gesture,
                    // Re-clamp on the way in: the sim already bounds these, but
                    // the mirror is the gate for every snapshot source, so a
                    // stray value never reaches the pose math.
                    statuses: actor
                        .statuses
                        .iter()
                        .map(|&(kind, value)| (kind, clamp_status(value)))
                        .collect(),
                    pockets: actor
                        .pockets
                        .iter()
                        .map(|(slot, item_id)| (*slot, item_id_from_sim(item_id)))
                        .collect(),
                })
                .collect(),
            items: snapshot
                .items
                .iter()
                .map(|item| ItemSnapshot {
                    id: item_id_from_sim(&item.id),
                    kind: item.kind.as_str().to_owned(),
                    name: item.display_name.clone(),
                    display_plural: item.display_plural.clone(),
                    visual_key: item.visual_key.clone(),
                    quantity: item.quantity,
                    metadata: item.metadata.clone(),
                })
                .collect(),
            offers: snapshot
                .offers
                .iter()
                .map(|offer| OfferSnapshot {
                    item_id: item_id_from_sim(&offer.item_id),
                    giver_id: actor_id_from_sim(&offer.giver_id),
                    target_id: offer.target_id.as_ref().map(actor_id_from_sim),
                    created_seq: offer.created_seq.max(0) as u64,
                })
                .collect(),
            road_carts: snapshot
                .road_carts
                .iter()
                .map(|cart| RoadCartSnapshot {
                    party_id: cart.party_id.as_str().to_owned(),
                    leader_id: actor_id_from_sim(&cart.leader_id),
                    load: cart.load.clone(),
                    walk: cart.walk.iter().copied().map(position_from_sim).collect(),
                })
                .collect(),
            marks: snapshot
                .marks
                .iter()
                .map(|mark| MarkSnapshot {
                    id: mark.id.0,
                    kind: mark.kind,
                    point: Position {
                        x: mark.point[0] as f32,
                        y: mark.point[1] as f32,
                        z: mark.point[2] as f32,
                    },
                    strength_pct: mark.strength_pct,
                    strokes: mark.strokes,
                })
                .collect(),
            doors: snapshot.doors.clone(),
        }
    }
}

/// A detailed invariant failure inside an otherwise decoded snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotError {
    LimitExceeded(&'static str),
    InvalidText {
        field: &'static str,
        owner_id: String,
    },
    InvalidActorId(ActorId),
    InvalidItemId(ItemId),
    DuplicateActor(ActorId),
    DuplicateItem(ItemId),
    /// A stack with quantity 0 — unrepresentable; the sim removes such stacks.
    NonPositiveQuantity(ItemId),
    NonFinitePosition(ActorId),
    /// A carriage status outside a finite `0..=1` (`features/npc_bodies.md` §8).
    InvalidStatus(ActorId),
    UnknownHeldItem {
        actor_id: ActorId,
        item_id: ItemId,
    },
    DuplicateHeldItem {
        actor_id: ActorId,
        item_id: ItemId,
    },
    /// A pocket entry naming a stack the actor does not hold
    /// (`features/extra_pockets.md`: a pocketed unit never leaves `holds`).
    PocketedItemNotHeld {
        actor_id: ActorId,
        item_id: ItemId,
    },
    /// More units in one cavity than the slot model allows (two, total).
    PocketOverfull {
        actor_id: ActorId,
        slot: cathedral_sim::BodySlot,
    },
    MultipleOwners {
        item_id: ItemId,
        first_owner: ActorId,
        second_owner: ActorId,
    },
    UnownedItem(ItemId),
    UnknownPlayer(ActorId),
    PlayerHasWrongControl(ActorId),
    MultiplePlayerActors {
        declared: ActorId,
        additional: ActorId,
    },
    DuplicateOffer(ItemId),
    UnknownOfferedItem(ItemId),
    UnknownOfferGiver(ActorId),
    UnknownOfferTarget(ActorId),
    OfferGiverDoesNotOwnItem {
        item_id: ItemId,
        giver_id: ActorId,
    },
    OfferTargetsGiver {
        item_id: ItemId,
        giver_id: ActorId,
    },
    InvalidOfferSequence(ItemId),
    InvalidRoadPartyId(String),
    DuplicateRoadCart(String),
    /// Two marks with the same id in one snapshot.
    DuplicateMark(u64),
    /// A mark whose anchor point is not a finite position.
    InvalidMarkPosition(u64),
    UnknownRoadCartLeader(ActorId),
    InvalidDoorId(String),
    /// Two states for one door in one snapshot.
    DuplicateDoor(String),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitExceeded(kind) => write!(formatter, "snapshot contains too many {kind}"),
            Self::InvalidText { field, owner_id } => {
                write!(formatter, "{field} for {owner_id:?} is invalid")
            }
            Self::InvalidActorId(id) => write!(formatter, "invalid actor id {:?}", id.0),
            Self::InvalidItemId(id) => write!(formatter, "invalid item id {:?}", id.0),
            Self::DuplicateActor(id) => write!(formatter, "duplicate actor id {:?}", id.0),
            Self::DuplicateItem(id) => write!(formatter, "duplicate item id {:?}", id.0),
            Self::NonPositiveQuantity(id) => {
                write!(formatter, "item {:?} has a non-positive quantity", id.0)
            }
            Self::NonFinitePosition(id) => {
                write!(formatter, "actor {:?} has a non-finite position", id.0)
            }
            Self::InvalidStatus(id) => {
                write!(formatter, "actor {:?} has a status outside 0..=1", id.0)
            }
            Self::UnknownHeldItem { actor_id, item_id } => write!(
                formatter,
                "actor {:?} holds unknown item {:?}",
                actor_id.0, item_id.0
            ),
            Self::PocketedItemNotHeld { actor_id, item_id } => write!(
                formatter,
                "actor {:?} pockets item {:?} it does not hold",
                actor_id.0, item_id.0
            ),
            Self::PocketOverfull { actor_id, slot } => write!(
                formatter,
                "actor {:?} has more than {MAX_POCKETED_PER_SLOT} units in its {} slot",
                actor_id.0,
                slot.as_str()
            ),
            Self::DuplicateHeldItem { actor_id, item_id } => write!(
                formatter,
                "actor {:?} holds item {:?} more than once",
                actor_id.0, item_id.0
            ),
            Self::MultipleOwners {
                item_id,
                first_owner,
                second_owner,
            } => write!(
                formatter,
                "item {:?} is held by both {:?} and {:?}",
                item_id.0, first_owner.0, second_owner.0
            ),
            Self::UnownedItem(item_id) => {
                write!(formatter, "item {:?} has no owner", item_id.0)
            }
            Self::UnknownPlayer(id) => {
                write!(formatter, "declared player {:?} is not an actor", id.0)
            }
            Self::PlayerHasWrongControl(id) => write!(
                formatter,
                "declared player {:?} is not player-controlled",
                id.0
            ),
            Self::MultiplePlayerActors {
                declared,
                additional,
            } => write!(
                formatter,
                "snapshot declares player {:?} but actor {:?} is also player-controlled",
                declared.0, additional.0
            ),
            Self::DuplicateOffer(id) => {
                write!(formatter, "item {:?} has more than one offer", id.0)
            }
            Self::UnknownOfferedItem(id) => {
                write!(formatter, "offer refers to unknown item {:?}", id.0)
            }
            Self::UnknownOfferGiver(id) => {
                write!(formatter, "offer refers to unknown giver {:?}", id.0)
            }
            Self::UnknownOfferTarget(id) => {
                write!(formatter, "offer refers to unknown target {:?}", id.0)
            }
            Self::OfferGiverDoesNotOwnItem { item_id, giver_id } => write!(
                formatter,
                "offer giver {:?} does not hold item {:?}",
                giver_id.0, item_id.0
            ),
            Self::OfferTargetsGiver { item_id, giver_id } => write!(
                formatter,
                "offer for item {:?} targets its giver {:?}",
                item_id.0, giver_id.0
            ),
            Self::InvalidOfferSequence(id) => {
                write!(formatter, "offer for item {:?} has sequence zero", id.0)
            }
            Self::InvalidRoadPartyId(id) => write!(formatter, "invalid road party id {id:?}"),
            Self::DuplicateRoadCart(id) => write!(formatter, "duplicate road cart {id:?}"),
            Self::DuplicateMark(id) => write!(formatter, "duplicate mark {id}"),
            Self::InvalidMarkPosition(id) => {
                write!(formatter, "mark {id} has a non-finite position")
            }
            Self::UnknownRoadCartLeader(id) => {
                write!(formatter, "road cart leader {:?} is not present", id.0)
            }
            Self::InvalidDoorId(id) => write!(formatter, "invalid door id {id:?}"),
            Self::DuplicateDoor(id) => write!(formatter, "duplicate door {id:?}"),
        }
    }
}

impl Error for SnapshotError {}

/// Validated projection of the engine's current world.
///
/// A projection, not a reconciler: the engine publishes a complete snapshot on
/// every revision increase and the channel delivers each one exactly once, in
/// order. The only thing that can still go wrong is the *content* — actor
/// labels and item names are LLM-authored — so the replacement is atomic and
/// validated, and a snapshot that fails leaves the previous one standing.
#[derive(Resource, Debug, Default)]
pub struct WorldMirror {
    revision: Option<u64>,
    player_id: Option<ActorId>,
    actors: Vec<ActorSnapshot>,
    actor_indices: IdMap<ActorId, usize>,
    items: Vec<ItemSnapshot>,
    item_indices: IdMap<ItemId, usize>,
    offers: Vec<OfferSnapshot>,
    road_carts: Vec<RoadCartSnapshot>,
    marks: Vec<MarkSnapshot>,
    doors: BTreeMap<String, DoorState>,
}

impl WorldMirror {
    /// The revision the ECS is currently projecting. `interaction.rs` carries it
    /// on every command so a result that lands after the world moved on can be
    /// recognized as stale.
    pub fn revision(&self) -> Option<u64> {
        self.revision
    }

    pub fn player_id(&self) -> Option<&ActorId> {
        self.player_id.as_ref()
    }

    pub fn actors(&self) -> impl ExactSizeIterator<Item = &ActorSnapshot> {
        self.actors.iter()
    }

    pub fn offers(&self) -> impl ExactSizeIterator<Item = &OfferSnapshot> {
        self.offers.iter()
    }

    pub fn road_carts(&self) -> impl ExactSizeIterator<Item = &RoadCartSnapshot> {
        self.road_carts.iter()
    }

    /// Test seam: plant marks without a whole snapshot round trip.
    #[cfg(test)]
    pub fn debug_set_marks(&mut self, marks: Vec<MarkSnapshot>) {
        self.marks = marks;
    }

    /// The chalk on the walls (`features/implemented/chalking_the_walls.md` M3).
    pub fn marks(&self) -> impl ExactSizeIterator<Item = &MarkSnapshot> {
        self.marks.iter()
    }

    /// Test seam: hang doors without a whole snapshot round trip.
    #[cfg(test)]
    pub fn debug_set_doors(&mut self, doors: BTreeMap<String, DoorState>) {
        self.doors = doors;
    }

    /// The state of the rooms layer's door `id` (M5), as the sim last
    /// published it. A door the snapshot does not name is shut.
    pub fn door(&self, id: &str) -> DoorState {
        self.doors.get(id).copied().unwrap_or(DoorState::Closed)
    }

    /// Every door the sim has published a state for, by threshold id: what
    /// [`cathedral_sim::rooms::Rooms::hands_meet`] reads, which shuts the rest.
    pub fn doors(&self) -> &BTreeMap<String, DoorState> {
        &self.doors
    }

    pub fn actor(&self, id: &ActorId) -> Option<&ActorSnapshot> {
        self.actor_indices
            .get(id)
            .and_then(|index| self.actors.get(*index))
    }

    /// A local routine transition changes no actor identity, inventory or pose.
    /// Ignore already-removed actors; the next full snapshot remains complete.
    pub fn update_resident(
        &mut self,
        id: &ActorId,
        status: cathedral_sim::round::residents::ResidentStatus,
    ) {
        if let Some(&index) = self.actor_indices.get(id) {
            self.actors[index].resident = Some(status);
        }
    }

    pub fn item(&self, id: &ItemId) -> Option<&ItemSnapshot> {
        self.item_indices
            .get(id)
            .and_then(|index| self.items.get(*index))
    }

    /// Offers are few; a linear scan beats a second index.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "queried by tests and future consumers")
    )]
    pub fn offer(&self, id: &ItemId) -> Option<&OfferSnapshot> {
        self.offers.iter().find(|offer| &offer.item_id == id)
    }

    /// Atomically validates and replaces the entire semantic projection.
    pub fn replace_snapshot(&mut self, snapshot: WorldSnapshot) -> Result<u64, SnapshotError> {
        let validated = ValidatedSnapshot::new(
            snapshot,
            PreviousIndices {
                actors: &self.actors,
                actor_indices: &self.actor_indices,
                items: &self.items,
                item_indices: &self.item_indices,
            },
        )?;

        let revision = validated.snapshot.world_revision;
        self.revision = Some(revision);
        self.player_id = Some(validated.snapshot.player_id);
        self.actors = validated.snapshot.actors;
        // A `None` here means the incoming ids were the ones already indexed,
        // in the same order, so the map standing in the mirror is exactly the
        // map this snapshot would have rebuilt — see [`PreviousIndices`].
        if let Some(actor_indices) = validated.actor_indices {
            self.actor_indices = actor_indices;
        }
        self.items = validated.snapshot.items;
        if let Some(item_indices) = validated.item_indices {
            self.item_indices = item_indices;
        }
        self.offers = validated.snapshot.offers;
        self.road_carts = validated.snapshot.road_carts;
        self.marks = validated.snapshot.marks;
        self.doors = validated.snapshot.doors.into_iter().collect();
        Ok(revision)
    }
}

/// What the projection standing in the mirror lends the next one.
///
/// The cast is fixed and hand-authored, and the sim sorts both vectors by id, so
/// consecutive revisions almost always carry the same actors — and usually the
/// same items — in the same order. Rebuilding the index maps then clones every
/// id `String` a second time only to arrive at the map already held, which at
/// ~514 actors is the single largest cost of a revision bump. So validation
/// compares the incoming ids against these first and, when they match index for
/// index, hands back `None` and the mirror keeps the map it has.
///
/// The `actor_indices.len() == actors.len()` half of that comparison is what
/// makes skipping the duplicate-id check sound: a map shorter than the vector it
/// indexes is the only way a duplicate could have survived, and the previous
/// snapshot was validated the same way this one is.
struct PreviousIndices<'a> {
    actors: &'a [ActorSnapshot],
    actor_indices: &'a IdMap<ActorId, usize>,
    items: &'a [ItemSnapshot],
    item_indices: &'a IdMap<ItemId, usize>,
}

/// The index maps a validation pass hands back: the actors' and then the items',
/// each `None` where the map already in the mirror survived.
type RebuiltIndices = (Option<IdMap<ActorId, usize>>, Option<IdMap<ItemId, usize>>);

struct ValidatedSnapshot {
    snapshot: WorldSnapshot,
    /// `None` when the mirror's existing map is still exactly right.
    actor_indices: Option<IdMap<ActorId, usize>>,
    item_indices: Option<IdMap<ItemId, usize>>,
}

impl ValidatedSnapshot {
    fn new(snapshot: WorldSnapshot, previous: PreviousIndices<'_>) -> Result<Self, SnapshotError> {
        // Validation *borrows* the snapshot rather than taking it apart: the
        // sets and maps it builds hold `&ActorId`/`&ItemId` into it instead of
        // cloned ids, one entry per held stack across the whole cast. That is
        // why it is a separate function — every one of those borrows has to be
        // dead before the snapshot can be moved into `Self`.
        let (actor_indices, item_indices) = Self::validate(&snapshot, previous)?;
        Ok(Self {
            snapshot,
            actor_indices,
            item_indices,
        })
    }

    /// Every invariant the mirror refuses to take the snapshot's word for.
    ///
    /// Returns the index maps to install, each `None` when the previous
    /// projection's map is still correct (see [`PreviousIndices`]).
    fn validate(
        snapshot: &WorldSnapshot,
        previous: PreviousIndices<'_>,
    ) -> Result<RebuiltIndices, SnapshotError> {
        if snapshot.actors.len() > MAX_ACTORS {
            return Err(SnapshotError::LimitExceeded("actors"));
        }
        if snapshot.items.len() > MAX_ITEMS {
            return Err(SnapshotError::LimitExceeded("items"));
        }
        if snapshot.offers.len() > MAX_OFFERS {
            return Err(SnapshotError::LimitExceeded("offers"));
        }
        if !valid_id(&snapshot.player_id.0) {
            return Err(SnapshotError::InvalidActorId(snapshot.player_id.clone()));
        }

        // A map is reusable only if the ids it was built from are the ids
        // arriving now, in the same order (see [`PreviousIndices`]).
        let reuse_actor_indices = previous.actor_indices.len() == previous.actors.len()
            && previous.actors.len() == snapshot.actors.len()
            && std::iter::zip(previous.actors, &snapshot.actors)
                .all(|(indexed, arriving)| indexed.id == arriving.id);
        let mut rebuilt_actor_indices: Option<IdMap<ActorId, usize>> =
            (!reuse_actor_indices).then(|| IdMap::with_capacity(snapshot.actors.len()));

        for (index, actor) in snapshot.actors.iter().enumerate() {
            if !valid_id(&actor.id.0) {
                return Err(SnapshotError::InvalidActorId(actor.id.clone()));
            }
            if !actor.position_m.is_finite() {
                return Err(SnapshotError::NonFinitePosition(actor.id.clone()));
            }
            // JSON has no NaN literal, but serde_json parses overflowing
            // numbers to infinity; a non-finite yaw must not reach a Quat.
            if !actor.facing_yaw.is_finite() {
                return Err(SnapshotError::NonFinitePosition(actor.id.clone()));
            }
            if !valid_projection_text(&actor.name_for_player, MAX_LABEL_CHARS) {
                return Err(SnapshotError::InvalidText {
                    field: "actor label",
                    owner_id: actor.id.0.clone(),
                });
            }
            // The structured appearance is closed enums plus a numeric seed;
            // only the optional bespoke tag is free text worth bounding.
            if let Some(bespoke) = &actor.appearance.bespoke
                && !valid_projection_text(bespoke, MAX_ID_CHARS)
            {
                return Err(SnapshotError::InvalidText {
                    field: "bespoke appearance",
                    owner_id: actor.id.0.clone(),
                });
            }
            if actor.holds.len() > MAX_ITEMS {
                return Err(SnapshotError::LimitExceeded("held-item records"));
            }
            // Carriage statuses (§8) drive the pose math, so a non-finite or
            // out-of-range value must never reach it. The sim and the `From`
            // clamp already; this is the gate for any other snapshot source.
            if actor
                .statuses
                .iter()
                .any(|&(_, value)| !value.is_finite() || !(0.0..=1.0).contains(&value))
            {
                return Err(SnapshotError::InvalidStatus(actor.id.clone()));
            }
            // Only the rebuild can meet a duplicate: reuse is granted only
            // against a list that was itself indexed without one.
            if let Some(indices) = rebuilt_actor_indices.as_mut()
                && indices.insert(actor.id.clone(), index).is_some()
            {
                return Err(SnapshotError::DuplicateActor(actor.id.clone()));
            }
        }
        let actor_indices = rebuilt_actor_indices
            .as_ref()
            .unwrap_or(previous.actor_indices);

        let reuse_item_indices = previous.item_indices.len() == previous.items.len()
            && previous.items.len() == snapshot.items.len()
            && std::iter::zip(previous.items, &snapshot.items)
                .all(|(indexed, arriving)| indexed.id == arriving.id);
        let mut rebuilt_item_indices: Option<IdMap<ItemId, usize>> =
            (!reuse_item_indices).then(|| IdMap::with_capacity(snapshot.items.len()));

        for (index, item) in snapshot.items.iter().enumerate() {
            if !valid_id(&item.id.0) {
                return Err(SnapshotError::InvalidItemId(item.id.clone()));
            }
            if let Some(indices) = rebuilt_item_indices.as_mut()
                && indices.insert(item.id.clone(), index).is_some()
            {
                return Err(SnapshotError::DuplicateItem(item.id.clone()));
            }
            if item.quantity < 1 {
                return Err(SnapshotError::NonPositiveQuantity(item.id.clone()));
            }
            if !valid_projection_text(&item.name, MAX_LABEL_CHARS) {
                return Err(SnapshotError::InvalidText {
                    field: "item name",
                    owner_id: item.id.0.clone(),
                });
            }
            if !valid_projection_text(&item.display_plural, MAX_LABEL_CHARS) {
                return Err(SnapshotError::InvalidText {
                    field: "item plural",
                    owner_id: item.id.0.clone(),
                });
            }
            if !valid_projection_text(&item.visual_key, MAX_ID_CHARS) {
                return Err(SnapshotError::InvalidText {
                    field: "item visual key",
                    owner_id: item.id.0.clone(),
                });
            }
            if !item.kind.is_empty() && !valid_projection_text(&item.kind, MAX_ID_CHARS) {
                return Err(SnapshotError::InvalidText {
                    field: "item kind",
                    owner_id: item.id.0.clone(),
                });
            }
            if item.metadata.len() > MAX_METADATA_ENTRIES {
                return Err(SnapshotError::LimitExceeded("item metadata entries"));
            }
            for (key, value) in &item.metadata {
                if !valid_projection_text(key, MAX_LABEL_CHARS)
                    || !valid_projection_text(value, MAX_LABEL_CHARS)
                {
                    return Err(SnapshotError::InvalidText {
                        field: "item metadata",
                        owner_id: item.id.0.clone(),
                    });
                }
            }
        }
        let item_indices = rebuilt_item_indices
            .as_ref()
            .unwrap_or(previous.item_indices);

        if snapshot.marks.len() > MAX_MARKS {
            return Err(SnapshotError::LimitExceeded("marks"));
        }
        let mut mark_ids = BTreeSet::new();
        for mark in &snapshot.marks {
            if !mark.point.is_finite() {
                return Err(SnapshotError::InvalidMarkPosition(mark.id));
            }
            if !mark_ids.insert(mark.id) {
                return Err(SnapshotError::DuplicateMark(mark.id));
            }
        }

        if snapshot.doors.len() > MAX_DOORS {
            return Err(SnapshotError::LimitExceeded("doors"));
        }
        let mut door_ids = BTreeSet::new();
        for (id, _) in &snapshot.doors {
            if !valid_id(id) {
                return Err(SnapshotError::InvalidDoorId(id.clone()));
            }
            if !door_ids.insert(id.as_str()) {
                return Err(SnapshotError::DuplicateDoor(id.clone()));
            }
        }

        let Some(player_index) = actor_indices.get(&snapshot.player_id).copied() else {
            return Err(SnapshotError::UnknownPlayer(snapshot.player_id.clone()));
        };
        let mut cart_parties = BTreeSet::new();
        for cart in &snapshot.road_carts {
            if !valid_id(&cart.party_id) {
                return Err(SnapshotError::InvalidRoadPartyId(cart.party_id.clone()));
            }
            if !cart_parties.insert(cart.party_id.as_str()) {
                return Err(SnapshotError::DuplicateRoadCart(cart.party_id.clone()));
            }
            if !actor_indices.contains_key(&cart.leader_id) {
                return Err(SnapshotError::UnknownRoadCartLeader(cart.leader_id.clone()));
            }
        }
        if snapshot.actors[player_index].control != ActorControl::Player {
            return Err(SnapshotError::PlayerHasWrongControl(
                snapshot.player_id.clone(),
            ));
        }
        if let Some(additional) = snapshot
            .actors
            .iter()
            .find(|actor| actor.control == ActorControl::Player && actor.id != snapshot.player_id)
        {
            return Err(SnapshotError::MultiplePlayerActors {
                declared: snapshot.player_id.clone(),
                additional: additional.id.clone(),
            });
        }

        // Every held stack in the city lands in `owners`, and every id it would
        // otherwise copy is already sitting in the snapshot being validated —
        // so it borrows. The two per-actor scratch collections are hoisted and
        // cleared for the same reason: a fresh table per actor is ~500
        // allocations a revision for checks that are a handful of entries wide.
        let mut owners: IdMap<&ItemId, &ActorId> = IdMap::with_capacity(snapshot.items.len());
        let mut held_by_actor: IdSet<&ItemId> = IdSet::default();
        let mut per_slot: HashMap<cathedral_sim::BodySlot, usize> = HashMap::new();
        for actor in &snapshot.actors {
            held_by_actor.clear();
            for item_id in &actor.holds {
                if !valid_id(&item_id.0) {
                    return Err(SnapshotError::InvalidItemId(item_id.clone()));
                }
                if !item_indices.contains_key(item_id) {
                    return Err(SnapshotError::UnknownHeldItem {
                        actor_id: actor.id.clone(),
                        item_id: item_id.clone(),
                    });
                }
                if !held_by_actor.insert(item_id) {
                    return Err(SnapshotError::DuplicateHeldItem {
                        actor_id: actor.id.clone(),
                        item_id: item_id.clone(),
                    });
                }
                if let Some(first_owner) = owners.insert(item_id, &actor.id) {
                    return Err(SnapshotError::MultipleOwners {
                        item_id: item_id.clone(),
                        first_owner: first_owner.clone(),
                        second_owner: actor.id.clone(),
                    });
                }
            }
            // A pocketed unit is a *reservation* against a stack the actor
            // still holds (`features/extra_pockets.md`), so every entry must
            // name one of the ids just collected — and no cavity may carry
            // more than the slot model's two units.
            per_slot.clear();
            for (slot, item_id) in &actor.pockets {
                if !held_by_actor.contains(item_id) {
                    return Err(SnapshotError::PocketedItemNotHeld {
                        actor_id: actor.id.clone(),
                        item_id: item_id.clone(),
                    });
                }
                let count = per_slot.entry(*slot).or_default();
                *count += 1;
                if *count > MAX_POCKETED_PER_SLOT {
                    return Err(SnapshotError::PocketOverfull {
                        actor_id: actor.id.clone(),
                        slot: *slot,
                    });
                }
            }
        }

        if let Some(item) = snapshot
            .items
            .iter()
            .find(|item| !owners.contains_key(&item.id))
        {
            return Err(SnapshotError::UnownedItem(item.id.clone()));
        }

        let mut offered_items: IdSet<&ItemId> = IdSet::with_capacity(snapshot.offers.len());
        for offer in &snapshot.offers {
            if !valid_id(&offer.item_id.0) {
                return Err(SnapshotError::InvalidItemId(offer.item_id.clone()));
            }
            if !valid_id(&offer.giver_id.0) {
                return Err(SnapshotError::InvalidActorId(offer.giver_id.clone()));
            }
            if let Some(target_id) = &offer.target_id
                && !valid_id(&target_id.0)
            {
                return Err(SnapshotError::InvalidActorId(target_id.clone()));
            }
            if !offered_items.insert(&offer.item_id) {
                return Err(SnapshotError::DuplicateOffer(offer.item_id.clone()));
            }
            if !item_indices.contains_key(&offer.item_id) {
                return Err(SnapshotError::UnknownOfferedItem(offer.item_id.clone()));
            }
            if !actor_indices.contains_key(&offer.giver_id) {
                return Err(SnapshotError::UnknownOfferGiver(offer.giver_id.clone()));
            }
            if let Some(target_id) = &offer.target_id {
                if !actor_indices.contains_key(target_id) {
                    return Err(SnapshotError::UnknownOfferTarget(target_id.clone()));
                }
                if target_id == &offer.giver_id {
                    return Err(SnapshotError::OfferTargetsGiver {
                        item_id: offer.item_id.clone(),
                        giver_id: offer.giver_id.clone(),
                    });
                }
            }
            if owners.get(&offer.item_id).copied() != Some(&offer.giver_id) {
                return Err(SnapshotError::OfferGiverDoesNotOwnItem {
                    item_id: offer.item_id.clone(),
                    giver_id: offer.giver_id.clone(),
                });
            }
            if offer.created_seq == 0 {
                return Err(SnapshotError::InvalidOfferSequence(offer.item_id.clone()));
            }
        }

        Ok((rebuilt_actor_indices, rebuilt_item_indices))
    }
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.chars().count() <= MAX_ID_CHARS
        && !value.chars().any(char::is_control)
}

fn valid_projection_text(value: &str, maximum_chars: usize) -> bool {
    !value.is_empty()
        && value.chars().count() <= maximum_chars
        && value
            .chars()
            .all(|character| !character.is_control() || matches!(character, '\n' | '\t'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor(id: &str, control: ActorControl, holds: &[&str]) -> ActorSnapshot {
        ActorSnapshot {
            resident: None,
            id: ActorId(id.into()),
            name_for_player: id.into(),
            control,
            position_m: Position::new(1.0, 2.0, 3.0).unwrap(),
            facing_yaw: 0.0,
            appearance: Default::default(),
            holds: holds.iter().map(|id| ItemId((*id).into())).collect(),
            active_gesture: None,
            statuses: Vec::new(),
            pockets: Vec::new(),
        }
    }

    fn item(id: &str) -> ItemSnapshot {
        ItemSnapshot {
            id: ItemId(id.into()),
            kind: "generic".into(),
            name: id.into(),
            display_plural: format!("{id}s"),
            visual_key: id.into(),
            quantity: 1,
            metadata: BTreeMap::new(),
        }
    }

    fn snapshot(revision: u64) -> WorldSnapshot {
        WorldSnapshot {
            world_revision: revision,
            player_id: ActorId("player".into()),
            actors: vec![
                actor("npc", ActorControl::Llm, &["fish"]),
                actor("player", ActorControl::Player, &[]),
            ],
            items: vec![item("fish")],
            offers: vec![OfferSnapshot {
                item_id: ItemId("fish".into()),
                giver_id: ActorId("npc".into()),
                target_id: Some(ActorId("player".into())),
                created_seq: 4,
            }],
            road_carts: Vec::new(),
            marks: Vec::new(),
            doors: Vec::new(),
        }
    }

    #[test]
    fn typed_ids_serialize_as_bare_strings() {
        assert_eq!(
            serde_json::to_string(&ActorId("npc".into())).unwrap(),
            r#""npc""#
        );
        assert_eq!(
            serde_json::from_str::<ItemId>(r#""fish""#).unwrap(),
            ItemId("fish".into())
        );
    }

    #[test]
    fn sparse_resident_state_keeps_inventory_pose_and_revision_and_ignores_removal() {
        use cathedral_sim::round::{
            motion::MotionCause,
            residents::{ResidentPhase, ResidentStatus},
        };
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(7)).unwrap();
        let id = ActorId("npc".into());
        let before = mirror.actor(&id).unwrap().clone();
        let status = ResidentStatus {
            phase: ResidentPhase::Resting,
            patch: "frontage".into(),
            patch_description: "beside the court".into(),
            spot: Some("spot".into()),
            destination_spot: None,
            dwell_remaining_seconds: 90.0,
            resting_at_household_frontage: true,
            resting_without_home: false,
            optional_walk: false,
            movement_cause: MotionCause::Domestic,
            sheltered: false,
        };
        mirror.update_resident(&id, status.clone());
        let current = mirror.actor(&id).unwrap();
        assert_eq!(current.resident.as_ref(), Some(&status));
        assert_eq!(current.position_m, before.position_m);
        assert_eq!(current.holds, before.holds);
        assert_eq!(mirror.revision(), Some(7));
        mirror.update_resident(&ActorId("removed".into()), status);
        assert_eq!(mirror.actors().len(), 2);
        // A later cold snapshot is still complete and authoritative.
        mirror.replace_snapshot(snapshot(8)).unwrap();
        assert!(mirror.actor(&id).unwrap().resident.is_none());
    }

    #[test]
    fn position_rejects_non_finite_values_and_converts_to_bevy() {
        assert!(Position::new(f32::INFINITY, 0.0, 0.0).is_err());
        assert!(Position::try_from(Vec3::new(0.0, f32::NAN, 0.0)).is_err());
        assert!(serde_json::from_str::<Position>(r#"{"x":1.0,"y":1e40,"z":3.0}"#).is_err());
        let bevy: Vec3 = Position::new(1.0, 2.0, 3.0).unwrap().into();
        assert_eq!(bevy, Vec3::new(1.0, 2.0, 3.0));
    }

    /// The projection is replaced whole or not at all. There is no resync any
    /// more — a rejected snapshot simply does not land, and the next one (the
    /// engine publishes one per revision) supersedes it.
    #[test]
    fn a_rejected_snapshot_leaves_the_previous_projection_standing() {
        let mut mirror = WorldMirror::default();
        assert_eq!(mirror.replace_snapshot(snapshot(7)).unwrap(), 7);

        let mut broken = snapshot(8);
        broken.actors[1].holds.push(ItemId("fish".into()));
        assert!(matches!(
            mirror.replace_snapshot(broken).unwrap_err(),
            SnapshotError::MultipleOwners { .. }
        ));
        assert_eq!(mirror.revision(), Some(7));
        assert_eq!(mirror.actor(&ActorId("npc".into())).unwrap().holds.len(), 1);

        assert_eq!(mirror.replace_snapshot(snapshot(8)).unwrap(), 8);
    }

    #[test]
    fn malformed_offer_does_not_replace_the_good_projection() {
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1)).unwrap();
        let mut invalid = snapshot(2);
        invalid.offers[0].giver_id = ActorId("player".into());
        invalid.offers[0].target_id = Some(ActorId("npc".into()));
        assert!(matches!(
            mirror.replace_snapshot(invalid),
            Err(SnapshotError::OfferGiverDoesNotOwnItem { .. })
        ));
        assert_eq!(
            mirror.offers().next().unwrap().giver_id,
            ActorId("npc".into())
        );
    }

    #[test]
    fn projection_text_is_bounded_before_reaching_ecs_or_ui() {
        let mut mirror = WorldMirror::default();
        let mut invalid = snapshot(1);
        invalid.actors[0].name_for_player = "x".repeat(MAX_LABEL_CHARS + 1);
        assert!(matches!(
            mirror.replace_snapshot(invalid),
            Err(SnapshotError::InvalidText { .. })
        ));
        assert_eq!(mirror.revision(), None);
    }

    /// Definition of done (host side): an item nobody holds is rejected wholesale
    /// — the mirror never carries a ground item.
    #[test]
    fn an_unowned_item_is_rejected_by_the_projection() {
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1)).unwrap();
        let mut invalid = snapshot(2);
        // Nobody holds the item, and there is no offer keeping it live.
        invalid.actors[0].holds.clear();
        invalid.offers.clear();
        assert!(matches!(
            mirror.replace_snapshot(invalid),
            Err(SnapshotError::UnownedItem(_))
        ));
        // The good projection stands.
        assert_eq!(mirror.revision(), Some(1));
    }

    /// The index maps are kept across a revision whose ids did not move, which
    /// is the common case and the whole point of `PreviousIndices`. What must
    /// survive that is the *lookup*: `actor()` has to answer with the new
    /// snapshot's contents, not the ones the map was first built beside.
    #[test]
    fn a_kept_index_map_still_resolves_to_the_new_snapshots_contents() {
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1)).unwrap();

        let mut moved = snapshot(2);
        moved.actors[0].position_m = Position::new(9.0, 8.0, 7.0).unwrap();
        moved.items[0].quantity = 3;
        mirror.replace_snapshot(moved).unwrap();

        assert_eq!(
            mirror.actor(&ActorId("npc".into())).unwrap().position_m,
            Position::new(9.0, 8.0, 7.0).unwrap()
        );
        assert_eq!(mirror.item(&ItemId("fish".into())).unwrap().quantity, 3);
        assert!(mirror.actor(&ActorId("player".into())).is_some());
    }

    /// …and when the roster *does* move, the map is rebuilt rather than kept:
    /// a stale index would point `actor()` at somebody else entirely. The sim
    /// sorts its snapshot by id, so an arrival shifts everyone after it.
    #[test]
    fn a_changed_roster_reindexes_instead_of_keeping_a_stale_map() {
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1)).unwrap();

        let mut arrived = snapshot(2);
        // Sorted by id, "carter" lands ahead of both "npc" and "player".
        arrived
            .actors
            .insert(0, actor("carter", ActorControl::Llm, &["cart"]));
        arrived.items.insert(0, item("cart"));
        mirror.replace_snapshot(arrived).unwrap();

        let carter = mirror.actor(&ActorId("carter".into())).unwrap();
        assert_eq!(carter.holds, vec![ItemId("cart".into())]);
        assert_eq!(
            mirror.actor(&ActorId("npc".into())).unwrap().holds[0],
            ItemId("fish".into())
        );
        assert_eq!(mirror.item(&ItemId("fish".into())).unwrap().name, "fish");
        assert_eq!(mirror.item(&ItemId("cart".into())).unwrap().name, "cart");
    }

    /// The sharpest case the reuse check has to refuse, and the one a length
    /// comparison alone would wave through: the same cast and the same stacks,
    /// same count, in a different order. The sim publishes both vectors out of
    /// a `BTreeMap`, so a bare reorder should never arrive — which is precisely
    /// why nothing downstream would notice if one did, and `actor()` would
    /// quietly hand back somebody else's body.
    #[test]
    fn a_reordered_roster_of_the_same_length_is_reindexed() {
        let mut mirror = WorldMirror::default();
        let mut first = snapshot(1);
        first
            .actors
            .insert(0, actor("carter", ActorControl::Llm, &["cart"]));
        first.items.insert(0, item("cart"));
        mirror.replace_snapshot(first).unwrap();

        let mut swapped = snapshot(2);
        swapped
            .actors
            .insert(0, actor("carter", ActorControl::Llm, &["cart"]));
        // Carter and the fishmonger trade places, and so do their stacks.
        swapped.actors.swap(0, 1);
        swapped.items.insert(0, item("cart"));
        swapped.items.swap(0, 1);
        mirror.replace_snapshot(swapped).unwrap();

        assert_eq!(
            mirror.actor(&ActorId("carter".into())).unwrap().holds,
            vec![ItemId("cart".into())]
        );
        assert_eq!(
            mirror.actor(&ActorId("npc".into())).unwrap().holds,
            vec![ItemId("fish".into())]
        );
        assert_eq!(mirror.item(&ItemId("cart".into())).unwrap().name, "cart");
        assert_eq!(mirror.item(&ItemId("fish".into())).unwrap().name, "fish");
    }

    /// The reuse itself, which no observable behaviour can show: an unchanged
    /// roster must hand back `None` for both maps. Without this the whole
    /// change could silently become churn — a full rebuild every revision plus
    /// the comparison that failed to avoid it — and every other test would
    /// still pass.
    #[test]
    fn an_unchanged_roster_hands_back_no_rebuilt_maps() {
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1)).unwrap();

        let (actor_indices, item_indices) = ValidatedSnapshot::validate(
            &snapshot(2),
            PreviousIndices {
                actors: &mirror.actors,
                actor_indices: &mirror.actor_indices,
                items: &mirror.items,
                item_indices: &mirror.item_indices,
            },
        )
        .expect("the second snapshot is the first one's twin");
        assert!(actor_indices.is_none());
        assert!(item_indices.is_none());
    }

    /// A duplicate id is still caught on the pass that indexes it. (Reuse is
    /// only ever granted against a list that was itself indexed without one, so
    /// this is the only pass where a duplicate can exist.)
    #[test]
    fn duplicate_ids_are_still_rejected_when_the_roster_changes() {
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1)).unwrap();

        let mut twice = snapshot(2);
        twice.actors.push(actor("npc", ActorControl::Llm, &[]));
        assert!(matches!(
            mirror.replace_snapshot(twice),
            Err(SnapshotError::DuplicateActor(_))
        ));

        let mut same_item_twice = snapshot(3);
        same_item_twice.items.push(item("fish"));
        assert!(matches!(
            mirror.replace_snapshot(same_item_twice),
            Err(SnapshotError::DuplicateItem(_))
        ));
        assert_eq!(mirror.revision(), Some(1));
    }

    /// Definition of done (host side): quantity 0 is unrepresentable — the
    /// projection rejects it, the twin of the unowned-item rejection.
    #[test]
    fn a_zero_quantity_stack_is_rejected_by_the_projection() {
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1)).unwrap();
        let mut invalid = snapshot(2);
        invalid.items[0].quantity = 0;
        assert!(matches!(
            mirror.replace_snapshot(invalid),
            Err(SnapshotError::NonPositiveQuantity(_))
        ));
        assert_eq!(mirror.revision(), Some(1));
    }
}
