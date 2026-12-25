//! Whole-engine checkpoints (D06): the value a save slot carries, and the two
//! serde adapters the real runtime types need in order to carry it.
//!
//! There are no save DTOs. The saved state is the engine's own types with
//! `Serialize`/`Deserialize` derived on them; [`crate::Engine::checkpoint`]
//! captures it and [`crate::Engine::restore`] installs it, and both are
//! exhaustive over the engine's fields, so a new field does not compile until
//! somebody decides whether it is saved. Immutable assets and services are
//! `#[serde(skip)]` and rebound by the restore.

use std::{collections::BTreeMap, fmt, sync::Arc};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    areas::AreaMap, clock::Office, engine::EngineState, nav::NavData, terrain, weather::ShelterMap,
};

/// The save format's version. Bumped whenever a saved type changes shape;
/// there are no migrations, so a save of any other version is refused.
pub const CHECKPOINT_VERSION: u32 = 8;

/// The [`geometry_fingerprint`] of the level city and of the one that climbs, as their streets
/// were from 2026-12-23 until they were baked anew. A save with one of them is taken in, and
/// [`crate::Round::stand_on_new_ground`] makes it fit. When the streets are baked again the two
/// of that time go in here as well. Until the first of those bakes they are the city of today.
pub(crate) const EARLIER: [(bool, u64); 2] = [
    (false, 1_941_529_049_057_589_207),
    (true, 12_185_805_165_568_703_594),
];

/// One captured simulation: everything a restored engine needs to continue
/// exactly where this one was.
#[derive(Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub version: u32,
    /// [`geometry_fingerprint`] of the map the state's indices point into
    /// (nav nodes, resident spots, shelters, areas). A save made against other
    /// geometry is refused rather than replayed onto the wrong streets, unless
    /// it is one of [`EARLIER`].
    pub geometry: u64,
    /// Made in the terraced city. A save from the level one leaves the word out, as
    /// all of them did while it was the only one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub terraced: bool,
    /// The simulation `now` of the capture. The host continues its clock from
    /// here; time with the game closed does not pass (D06).
    pub now: f64,
    pub label: CheckpointLabel,
    pub(crate) state: EngineState,
}

/// What a slot list shows for a save, without decoding the state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckpointLabel {
    pub day: i64,
    pub office: Office,
    /// The named area the player stood in, if any.
    pub area: Option<String>,
}

impl fmt::Display for CheckpointLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "day {}, {}", self.day, self.office.label())?;
        if let Some(area) = &self.area {
            write!(f, ", {area}")?;
        }
        Ok(())
    }
}

/// Why a checkpoint was not installed. The caller keeps whatever engine it
/// already had.
#[derive(Debug, Clone, PartialEq)]
pub enum RestoreError {
    Version {
        found: u32,
    },
    /// The save is from the other of the two cities.
    City {
        terraced: bool,
    },
    Geometry,
    Invalid(String),
}

impl fmt::Display for RestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version { found } => write!(
                f,
                "the save is from another build of the game (save format {found}; this one reads \
                 {CHECKPOINT_VERSION})"
            ),
            Self::City { terraced: true } => write!(
                f,
                "it was saved in the city that climbs to the cathedral, and this is the level one"
            ),
            Self::City { terraced: false } => write!(
                f,
                "it was saved in the level city, and this is the one that climbs to the cathedral"
            ),
            Self::Geometry => write!(f, "the city has been rebuilt since this save was made"),
            Self::Invalid(reason) => write!(f, "the saved world is not valid: {reason}"),
        }
    }
}

impl std::error::Error for RestoreError {}

/// A cheap, build-independent hash of the geometry a saved world indexes into:
/// the nav nodes, places, doors and resident spots, the rooms layer and its
/// furniture, the named areas and the shelters. FNV-1a rather than
/// `DefaultHasher`, whose algorithm may change between compilers — a rebuild
/// must not invalidate every save.
pub fn geometry_fingerprint(nav: Option<&NavData>, areas: &AreaMap, shelters: &ShelterMap) -> u64 {
    let mut hash = Fnv::new();
    if let Some(nav) = nav {
        hash.write(&(nav.node_count() as u64).to_le_bytes());
        for node in 0..nav.node_count() {
            for value in nav.node_xz(node) {
                hash.write(&value.to_bits().to_le_bytes());
            }
        }
        for place in nav.places() {
            hash.write(place.name.as_bytes());
            hash.write(&(place.node as u64).to_le_bytes());
        }
        for door in nav.doors() {
            hash.write(door.building.as_bytes());
            hash.write(&(door.node as u64).to_le_bytes());
        }
        let resident = nav.resident_places();
        for patch in &resident.patches {
            hash.write(patch.id.as_bytes());
            hash.write(&(patch.spots.len() as u64).to_le_bytes());
        }
        hash.write(&(resident.shelter_spots.len() as u64).to_le_bytes());
        // The rooms layer: its nodes' XZ are already in the node loop above.
        for node in nav.baked_node_count()..nav.node_count() {
            hash.write(&nav.node_point(node).y.to_bits().to_le_bytes());
        }
        for threshold in &nav.rooms().thresholds {
            hash.write(threshold.id.as_bytes());
            hash.write(&(threshold.node as u64).to_le_bytes());
        }
        // What lies in furniture is saved under the piece's id.
        for piece in &nav.rooms().furniture {
            hash.write_str(&piece.id);
        }
        // The terraced city is still changing. No saved walk may lead through a wall
        // that has come since, or along a street that is gone.
        if nav.is_terraced() {
            for value in terrain::walls().iter().flatten().flatten() {
                hash.write(&value.to_bits().to_le_bytes());
            }
            for (node, edges) in nav.adjacency().iter().enumerate() {
                for edge in edges {
                    hash.write(&(node as u64).to_le_bytes());
                    hash.write(&(edge.to as u64).to_le_bytes());
                }
            }
        }
    }
    hash.write(&serde_json::to_vec(areas).unwrap_or_default());
    for shelter in shelters.shelters() {
        hash.write(&serde_json::to_vec(shelter).unwrap_or_default());
    }
    hash.0
}

/// FNV-1a's construction: the one hash whose values a save may carry. Fed
/// bytes, never `Hash` impls, so nothing in std can change what it returns.
/// Its multiplier is not FNV's published prime (`0x100_0000_01B3`); saves
/// already carry fingerprints made with this one, so it stays as it is.
pub(crate) struct Fnv(u64);

impl Fnv {
    pub(crate) fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }

    pub(crate) fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x1_0000_0000_01B3);
        }
    }

    /// A string and a terminator, so `("ab", "c")` and `("a", "bc")` differ.
    pub(crate) fn write_str(&mut self, text: &str) {
        self.write(text.as_bytes());
        self.write(&[0xFF]);
    }

    pub(crate) fn finish(&self) -> u64 {
        self.0
    }
}

/// `#[serde(with)]` for an `f64` whose `NEG_INFINITY` means "never happened":
/// JSON has no infinities, so that one value travels as `null`.
pub(crate) mod never {
    use super::*;

    pub fn serialize<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
        if *value == f64::NEG_INFINITY {
            serializer.serialize_none()
        } else {
            serializer.serialize_some(value)
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        Ok(Option::<f64>::deserialize(deserializer)?.unwrap_or(f64::NEG_INFINITY))
    }
}

/// `#[serde(with)]` for a map whose keys are not strings (tuples, enums with
/// data): JSON object keys must be, so it travels as `[[key, value], …]`.
pub(crate) mod pairs {
    use super::*;

    pub fn serialize<K: Serialize, V: Serialize, S: Serializer>(
        map: &BTreeMap<K, V>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(map)
    }

    pub fn deserialize<'de, K, V, D>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
    where
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        Ok(Vec::<(K, V)>::deserialize(deserializer)?
            .into_iter()
            .collect())
    }
}

/// [`pairs`] for a map shared copy-on-write behind an [`Arc`].
pub(crate) mod shared_pairs {
    use super::*;

    pub fn serialize<K: Serialize, V: Serialize, S: Serializer>(
        map: &Arc<BTreeMap<K, V>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(map.as_ref())
    }

    pub fn deserialize<'de, K, V, D>(deserializer: D) -> Result<Arc<BTreeMap<K, V>>, D::Error>
    where
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        pairs::deserialize(deserializer).map(Arc::new)
    }
}
