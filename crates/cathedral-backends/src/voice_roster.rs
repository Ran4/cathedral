//! Who speaks with which cloud voice (`assets/world/voices.json`).
//!
//! The file has two parts: the `pool` of voices, and the `cast`, which gives
//! every authored person one of them and a reserve. Whoever is not in the cast
//! (the generated residents of `extra_ambient_npcs`, somebody written after the
//! casting) is given a voice of their own sex and age out of the pool by a hash
//! of their id, so the same person sounds the same in every run and in every
//! save.
//!
//! `features/implemented/elevenlabs_roster/cast_voices.py` writes the file.

use std::{cmp::Reverse, collections::BTreeMap, sync::LazyLock};

use cathedral_sim::TtsSpeaker;
use serde::Deserialize;

const VOICES_JSON: &str = include_str!("../../../assets/world/voices.json");
const SCHEMA_VERSION: u32 = 1;
/// A correction larger than this is a typing error, and it would be heard.
const MAX_GAIN_DB: f32 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum Sex {
    #[serde(rename = "f")]
    Female,
    #[serde(rename = "m")]
    Male,
}

/// The letter `ages` is written with: `c` under 15, `y` 15–29, `m` 30–54,
/// `o` from 55.
fn age_letter(age: u16) -> char {
    match age {
        0..15 => 'c',
        15..30 => 'y',
        30..55 => 'm',
        _ => 'o',
    }
}

/// One voice of the pool. The file also has a name, an accent and whether the
/// voice is permanent, for whoever reads it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PoolVoice {
    pub voice_id: String,
    sex: Sex,
    ages: String,
    /// The voices are recorded up to 12 dB apart; this evens them out.
    pub gain_db: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct CastEntry {
    voice: String,
    reserve: String,
}

/// A voice and the short name it goes by in the file and in the log.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CastVoice<'a> {
    pub key: &'a str,
    pub voice: &'a PoolVoice,
}

/// What one person speaks with, and what they speak with if the provider has
/// taken that voice away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Casting<'a> {
    pub voice: CastVoice<'a>,
    pub reserve: CastVoice<'a>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct VoiceRoster {
    schema_version: u32,
    pool: BTreeMap<String, PoolVoice>,
    cast: BTreeMap<String, CastEntry>,
}

impl VoiceRoster {
    /// The roster the game ships with.
    pub fn shipped() -> &'static Self {
        static SHIPPED: LazyLock<VoiceRoster> = LazyLock::new(|| {
            VoiceRoster::from_json_str(VOICES_JSON).expect("assets/world/voices.json is valid")
        });
        &SHIPPED
    }

    pub fn from_json_str(source: &str) -> Result<Self, String> {
        let roster: Self = serde_json::from_str(source).map_err(|error| error.to_string())?;
        roster.validate()?;
        Ok(roster)
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(format!("unknown schema_version {}", self.schema_version));
        }
        for (key, voice) in &self.pool {
            let id = &voice.voice_id;
            if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return Err(format!("voice '{key}' has an impossible voice_id"));
            }
            if voice.ages.is_empty() || !voice.ages.chars().all(|age| "cymo".contains(age)) {
                return Err(format!("voice '{key}' has unknown ages '{}'", voice.ages));
            }
            if !(-MAX_GAIN_DB..=MAX_GAIN_DB).contains(&voice.gain_db) {
                return Err(format!("voice '{key}' has gain_db {}", voice.gain_db));
            }
        }
        // Somebody outside the cast needs a voice and a reserve of either sex.
        for sex in [Sex::Female, Sex::Male] {
            if self.pool.values().filter(|voice| voice.sex == sex).count() < 2 {
                return Err(format!("the pool needs two voices or more of {sex:?}"));
            }
        }
        for (actor, entry) in &self.cast {
            for key in [&entry.voice, &entry.reserve] {
                if !self.pool.contains_key(key) {
                    return Err(format!("'{actor}' is cast with the unknown voice '{key}'"));
                }
            }
            if entry.voice == entry.reserve {
                return Err(format!("'{actor}' has their own voice as the reserve"));
            }
        }
        Ok(())
    }

    /// The voice of `speaker`. `logical_voice` (`sven`, `conny`, `ilse`) tells
    /// the sex of somebody without a lore sheet, as it does for the local voices.
    pub fn casting(&self, speaker: &TtsSpeaker, logical_voice: &str) -> Casting<'_> {
        if let Some(entry) = self.cast.get(speaker.actor_id.as_str()) {
            return Casting {
                voice: self.pooled(&entry.voice),
                reserve: self.pooled(&entry.reserve),
            };
        }
        let female = match &speaker.gender {
            Some(gender) => gender.eq_ignore_ascii_case("f"),
            None => logical_voice.eq_ignore_ascii_case("ilse"),
        };
        let sex = if female { Sex::Female } else { Sex::Male };
        // Nobody's age is unknown in the city; a fixture is a grown person.
        let age = speaker.age.map_or('m', age_letter);

        // Whoever fits the age comes first, and among them the highest hash of
        // person and voice together. A voice that is added or removed later
        // changes nobody but those it was given to.
        let mut ranked: Vec<CastVoice<'_>> = self
            .pool
            .iter()
            .filter(|(_, voice)| voice.sex == sex)
            .map(|(key, voice)| CastVoice { key, voice })
            .collect();
        ranked.sort_by_key(|candidate| {
            Reverse((
                candidate.voice.ages.contains(age),
                stable_hash(speaker.actor_id.as_str(), candidate.key),
            ))
        });
        Casting {
            voice: ranked[0],
            reserve: ranked[1],
        }
    }

    fn pooled(&self, key: &str) -> CastVoice<'_> {
        let (key, voice) = self.pool.get_key_value(key).expect("validated on load");
        CastVoice { key, voice }
    }
}

/// FNV-1a over both, then mixed so that the last letters reach every bit.
/// `std`'s hashers promise nothing between versions, and a person must not
/// change voice with the compiler.
fn stable_hash(actor: &str, voice: &str) -> u64 {
    let bytes = actor.bytes().chain([0xFF]).chain(voice.bytes());
    let mut hash = bytes.fold(0xCBF2_9CE4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3)
    });
    hash = (hash ^ (hash >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    hash = (hash ^ (hash >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    hash ^ (hash >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_data::character_sources;
    use cathedral_sim::{ActorId, LoreCharacterSheet};
    use std::{collections::BTreeSet, path::Path};

    fn speaker(id: &str, gender: &str, age: u16) -> TtsSpeaker {
        TtsSpeaker {
            actor_id: ActorId::from_raw(id),
            gender: Some(gender.to_string()),
            age: Some(age),
        }
    }

    fn fits(voice: CastVoice<'_>, gender: &str, age: u16) -> bool {
        (voice.voice.sex == Sex::Female) == (gender == "f")
            && voice.voice.ages.contains(age_letter(age))
    }

    #[test]
    fn ages_are_read_as_the_roster_was_cast() {
        let letters = [0, 14, 15, 29, 30, 54, 55, 90].map(age_letter);
        assert_eq!(letters, ['c', 'c', 'y', 'y', 'm', 'm', 'o', 'o']);
    }

    /// Everybody in the city has a voice of their own sex and age, whether the
    /// casting knew of them or not.
    #[test]
    fn every_authored_person_has_a_voice_that_fits_them() {
        let lore = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lore");
        let roster = VoiceRoster::shipped();
        let mut heard = BTreeSet::new();
        for (path, source) in character_sources(&lore).expect("the lore cast is readable") {
            let sheet = LoreCharacterSheet::from_json_str(&source).expect("a valid sheet");
            let who = speaker(sheet.id.as_str(), &sheet.gender, sheet.age);
            let casting = roster.casting(&who, "sven");
            for voice in [casting.voice, casting.reserve] {
                assert!(
                    fits(voice, &sheet.gender, sheet.age),
                    "{path}: {}",
                    voice.key
                );
            }
            assert_ne!(casting.voice.key, casting.reserve.key, "{path}");
            heard.insert(casting.voice.key);
        }
        assert!(heard.len() > 50, "only {} voices in the city", heard.len());
    }

    #[test]
    fn three_people_the_player_meets_have_three_voices() {
        let roster = VoiceRoster::shipped();
        let voices: BTreeSet<&str> = [("gr8tp", "f"), ("hewsk", "m"), ("he3nd", "f")]
            .into_iter()
            .map(|(id, gender)| roster.casting(&speaker(id, gender, 40), "sven"))
            .map(|casting| casting.voice.voice.voice_id.as_str())
            .collect();
        assert_eq!(voices.len(), 3);
    }

    /// The residents of `extra_ambient_npcs` are not in the cast.
    #[test]
    fn a_generated_resident_keeps_one_voice_that_fits_and_the_crowd_shares_the_pool() {
        let roster = VoiceRoster::shipped();
        let mut uses: BTreeMap<&str, usize> = BTreeMap::new();
        for index in 0..1_000u16 {
            let id = format!("x{index:05}");
            let (gender, age) = (["f", "m"][usize::from(index % 2)], 5 + index % 70);
            let casting = roster.casting(&speaker(&id, gender, age), "sven");
            assert!(
                fits(casting.voice, gender, age),
                "{id}: {}",
                casting.voice.key
            );
            assert!(fits(casting.reserve, gender, age), "{id}");
            assert_ne!(casting.voice.key, casting.reserve.key, "{id}");
            assert_eq!(casting, roster.casting(&speaker(&id, gender, age), "ilse"));
            *uses.entry(casting.voice.key).or_default() += 1;
        }
        assert!(uses.len() > 55, "only {} voices in use", uses.len());
        assert!(uses.values().all(|count| *count < 60), "{uses:?}");
    }

    #[test]
    fn the_hash_tells_people_and_voices_apart() {
        assert_ne!(stable_hash("x00001", "tess"), stable_hash("x00010", "tess"));
        assert_ne!(stable_hash("ab", "c"), stable_hash("a", "bc"));
    }

    #[test]
    fn somebody_without_a_sheet_is_cast_by_their_logical_voice() {
        let roster = VoiceRoster::shipped();
        let nobody = TtsSpeaker {
            actor_id: ActorId::from_raw("dummy"),
            gender: None,
            age: None,
        };
        assert!(fits(roster.casting(&nobody, "ilse").voice, "f", 40));
        assert!(fits(roster.casting(&nobody, "conny").voice, "m", 40));
    }

    #[test]
    fn a_roster_that_cannot_be_right_is_refused() {
        let with = |old: &str, new: &str| {
            assert!(VOICES_JSON.contains(old), "{old}");
            VoiceRoster::from_json_str(&VOICES_JSON.replacen(old, new, 1))
        };
        assert!(with("\"schema_version\": 1", "\"schema_version\": 2").is_err());
        assert!(with("BFd5oBc2DDna33pSi4Gf", "../../v1/user").is_err());
        assert!(with("\"ages\": \"ym\"", "\"ages\": \"yx\"").is_err());
        assert!(with("\"gain_db\": 0", "\"gain_db\": 40").is_err());
        assert!(with("\"voice\": \"poppy\"", "\"voice\": \"nobody\"").is_err());
    }
}
