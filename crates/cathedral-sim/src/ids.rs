//! Entity ids, as they key the world maps and arrive in untrusted JSON args.
//!
//! Validity (one rule for the whole workspace): non-empty, at most
//! [`MAX_ID_CHARS`] Unicode scalar values, no control characters.

use std::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    sync::Arc,
};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::MAX_ID_CHARS;

/// An id that is empty, too long, or carries control characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidId;

impl fmt::Display for InvalidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "an id must be 1..={MAX_ID_CHARS} characters and free of control characters"
        )
    }
}

impl std::error::Error for InvalidId {}

/// Whether `value` is a well-formed entity id.
pub fn is_valid_id(value: &str) -> bool {
    let mut count = 0usize;
    for character in value.chars() {
        if character.is_control() {
            return false;
        }
        count += 1;
        if count > MAX_ID_CHARS {
            return false;
        }
    }
    count > 0
}

/// So much of an id is kept as a number beside it.
pub(crate) const HEAD_BYTES: usize = 8;

/// The first bytes of an id as one number, the very first the most of it. Ids stand in the order
/// of these numbers, and two that differ later on have the same one.
pub(crate) fn head(text: &str) -> u64 {
    let text = text.as_bytes();
    let mut bytes = [0; HEAD_BYTES];
    let len = text.len().min(HEAD_BYTES);
    bytes[..len].copy_from_slice(&text[..len]);
    u64::from_be_bytes(bytes)
}

macro_rules! id_newtype {
    ($name:ident, $what:literal) => {
        #[doc = concat!("Stable, opaque identity of ", $what, ".")]
        ///
        /// It is a text, and hashes, orders, prints and is saved as one. The maps of the world
        /// are looked up by it hundreds of thousands of times a second, and most of a tick went
        /// to comparing such texts, each in a place of its own in the memory
        /// (`features/implemented/jamnare_bildrutor.md`). So it carries its beginning as a number, and
        /// nearly every id is no longer than that.
        #[derive(Clone)]
        pub struct $name {
            // A `String` would make it a third larger, and the city holds a great many. Whoever
            // takes a copy shares the text: a tick takes some thousands.
            text: Arc<str>,
            head: u64,
        }

        impl Ord for $name {
            #[inline]
            fn cmp(&self, other: &Self) -> Ordering {
                self.head.cmp(&other.head).then_with(|| {
                    let lengths = [self.text.len(), other.text.len()];
                    if lengths.iter().all(|&length| length <= HEAD_BYTES) {
                        lengths[0].cmp(&lengths[1])
                    } else {
                        self.text.cmp(&other.text)
                    }
                })
            }
        }

        impl PartialOrd for $name {
            #[inline]
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        impl PartialEq for $name {
            #[inline]
            fn eq(&self, other: &Self) -> bool {
                self.cmp(other).is_eq()
            }
        }

        impl Eq for $name {}

        impl Hash for $name {
            fn hash<H: Hasher>(&self, state: &mut H) {
                self.text.hash(state);
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_tuple(stringify!($name)).field(&self.text).finish()
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.text.serialize(serializer)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer).map(Self::from_raw)
            }
        }

        impl $name {
            /// Validating constructor — the only way untrusted input becomes an id.
            pub fn new(value: impl Into<String>) -> Result<Self, InvalidId> {
                let value: String = value.into();
                if is_valid_id(&value) {
                    Ok(Self::from_raw(value))
                } else {
                    Err(InvalidId)
                }
            }

            /// Build an id without validating. For seed data and tests only.
            pub fn from_raw(value: impl Into<String>) -> Self {
                let text: String = value.into();
                Self {
                    head: head(&text),
                    text: text.into(),
                }
            }

            pub fn as_str(&self) -> &str {
                &self.text
            }

            pub fn into_string(self) -> String {
                self.text.as_ref().into()
            }

            /// Whether this id (which may have come from serde, which is
            /// transparent and does not validate) is well-formed.
            pub fn is_valid(&self) -> bool {
                is_valid_id(&self.text)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.text)
            }
        }

        impl crate::by_id::IdText for $name {
            #[inline]
            fn text(&self) -> &str {
                &self.text
            }
            #[inline]
            fn head(&self) -> u64 {
                self.head
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.text
            }
        }

        // A map may be asked for the bare text, which orders and hashes in the same way.
        impl std::borrow::Borrow<str> for $name {
            fn borrow(&self) -> &str {
                &self.text
            }
        }
    };
}

id_newtype!(ActorId, "an actor");
id_newtype!(ItemId, "an item");
id_newtype!(PlaceId, "a place the wayfinding registry names");
id_newtype!(PartyId, "a road party");
id_newtype!(DogId, "a street dog");
id_newtype!(FactId, "a proposition the city repeats");
id_newtype!(AreaId, "a named area");

/// Correlates a cognition submission with its completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RequestId(pub u64);

/// One chalk mark ([`crate::marks`]). Counter-allocated like a ward notice's
/// id rather than made by `id_newtype!`, which mints *string* handles: nobody
/// authors a mark, so there is no name to spell. `transparent` keeps it a bare
/// number on the wire, which is 100 marks' worth of snapshot headroom.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
#[serde(transparent)]
pub struct MarkId(pub u64);

/// A dense handle for one live fact ([`crate::knowledge`]). Counter-allocated
/// like [`MarkId`] rather than made by `id_newtype!`: nobody authors it, it is
/// never rendered, and only a checkpoint serialises it. `Copy`, so a `BTreeMap`
/// keyed on `(PlanningWard, FactKey)` can be `range`d instead of filtered.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct FactKey(pub u32);

/// A dense handle for one entry of [`crate::areas::AreaMap::areas`], by index.
/// Interned so a [`crate::knowledge::FactView`] costs two bytes for a place
/// instead of a `String`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct AreaKey(pub u16);

impl fmt::Display for MarkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A speech event's id (`speech-{sequence}`), typed to stop string-parsing drift.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SpeechEventId(pub String);

impl fmt::Display for SpeechEventId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_reject_empty_control_chars_and_overlong() {
        assert!(ActorId::new("k0fb1").is_ok());
        assert_eq!(ActorId::new(""), Err(InvalidId));
        assert_eq!(ActorId::new("a\u{0}b"), Err(InvalidId));
        assert_eq!(ActorId::new("a\nb"), Err(InvalidId));
        assert!(ItemId::new("a".repeat(MAX_ID_CHARS)).is_ok());
        assert_eq!(ItemId::new("a".repeat(MAX_ID_CHARS + 1)), Err(InvalidId));
        // Length counts Unicode scalar values, not bytes (D11).
        assert!(ItemId::new("é".repeat(MAX_ID_CHARS)).is_ok());
    }

    /// The city goes through its maps in the order of the ids, throws its dice by their hashes
    /// and saves some of them printed. All of that is as it is for the bare texts.
    #[test]
    fn an_id_orders_hashes_prints_and_is_saved_as_its_text() {
        fn hash(of: impl Hash) -> u64 {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            of.hash(&mut hasher);
            hasher.finish()
        }
        let texts = [
            "",
            "a",
            "a\0",
            "a\0b",
            "a\0\0\0\0\0\0\0",
            "a\0\0\0\0\0\0\0\0",
            "b",
            "k0fb1",
            "p0011",
            "p001",
            "p00110",
            "rbrde",
            "player",
            "abcdefg",
            "abcdefgh",
            "abcdefghi",
            "abcdefghj",
            "abcdefgi",
            "abcdefgh\0",
            "speech-12",
            "speech-9",
            "ö",
            "öst",
            "é",
            "z\u{ffff}",
        ];
        assert_eq!(size_of::<ActorId>(), size_of::<String>());
        for one in texts {
            let id = ActorId::from_raw(one);
            assert_eq!(format!("{id:?} {id}"), format!("ActorId({one:?}) {one}"));
            assert_eq!(hash(&id), hash(one));
            assert_eq!(id.clone().into_string(), one);
            let saved = serde_json::to_string(&id).unwrap();
            assert_eq!(saved, serde_json::to_string(one).unwrap());
            assert_eq!(serde_json::from_str::<ActorId>(&saved).unwrap(), id);
            for other in texts {
                let than = ActorId::from_raw(other);
                assert_eq!(id.cmp(&than), one.cmp(other), "{one:?} {other:?}");
                assert_eq!(id == than, one == other, "{one:?} {other:?}");
            }
        }
        let map: std::collections::BTreeMap<ActorId, usize> = (0..)
            .zip(texts)
            .map(|(n, text)| (ActorId::from_raw(text), n))
            .collect();
        for (n, text) in texts.into_iter().enumerate() {
            assert_eq!(
                (map.get(text), map[&ActorId::from_raw(text)]),
                (Some(&n), n)
            );
        }
    }
}
