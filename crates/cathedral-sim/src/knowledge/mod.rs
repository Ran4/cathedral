//! What this city knows, who holds it, and in whose words.
//!
//! A **fact** is one proposition about the world — authored in
//! `assets/world/facts.json`, minted from an event, or (from M4) coined by a
//! mouth. Its identity is its id: the same fact is the same fact however many
//! mouths it has been through and however wrong it has got. What each person
//! *has* of it is a [`Held`]: how many removes, from whom, when, and what their
//! version says. [`render_line`] is the one place a fact becomes words, because
//! the words depend on who is reading.
//!
//! Two naming conventions bind every caller.
//!
//! 1. **`knowledge::holds` is always written fully qualified and never
//!    `use`d.** It is one letter from [`Character::holds`](crate::character::Character::holds)
//!    (the hands) and [`Custody::holds`](crate::custody::Custody::holds) (the
//!    law), and `notices::carries` already establishes the convention for this
//!    shape of predicate.
//! 2. Nothing in this module is re-exported at the crate root. Every type is
//!    reached as `cathedral_sim::knowledge::…`; only the two dense keys
//!    ([`FactKey`], [`AreaKey`]) join the `ids` line, because they are handles
//!    and not vocabulary.
//!
//! Nothing here enters [`PublicSnapshot`](crate::snapshot::PublicSnapshot) and
//! nothing here calls `touch_public_state`: this is prompt state, like
//! [`crate::notices`], and the snapshot's 160 KiB bound has little headroom
//! left.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::character::Character;
use crate::clock::{Office, WorldTime};
use crate::ids::{ActorId, AreaKey, FactId, FactKey};
use crate::lore::PlanningWard;
use crate::prompt::PromptStrings;
use crate::world::World;

pub mod catalog;
pub mod garble;
pub mod mint;
pub mod pollen;
pub mod salience;
pub mod source;

pub use catalog::{FactCatalog, FactCatalogError, FactSourceSpec, FactSpec};
pub use pollen::{AreaAdjacency, Drift, WardGrid};
pub use salience::{HedgeBand, SalienceError, SalienceTable};
pub use source::FactSource;

// ---------------------------------------------------------------------------
// The constants. Every value's derivation is in
// `features/knowledge_and_rumor/plan/02_numbers.md` §3; the doc comments here
// are copied from it. Only M5's final tuning pass may move a free parameter.
// ---------------------------------------------------------------------------

/// The ward's air halves every half game day. Chosen first, as the legible
/// statement: it sets how long a top-band fact is news
/// (`τ·log₂(1.00/VOLUNTEER_HEAT)` = 36.9 game hours, a game day and a half) and
/// every warm life below it. The bracket for a news life of one to two game days
/// is `τ ∈ [7.7, 15.4]`; 12 is the round number in it.
pub const AIR_HALF_LIFE_GAME_HOURS: f64 = 12.0;

/// The one free parameter, solved from the slow end: the smallest heat at which
/// an off-affinity `Craft` witness stops repeating himself **before the leg that
/// fires at the mint bell carries him over the nearest ward boundary** (82 m from
/// the Wickmarket, 0.26 game hours at walking pace) — so a spoiled batch dies in
/// its own lane. `t_warm(0.12, 0) < d_b / WALK_SPEED_MPS` gives
/// `VH > 0.12 / 2^(0.26/12) = 0.1182`, rounded up to three places. Warm life at
/// salience 0.12 is then 0.145 game hours, about nine game minutes — one poll.
/// Also what a fact must clear to be seated on a sheet on its own.
pub const VOLUNTEER_HEAT: f32 = 0.119;

/// The second free parameter, attached to the fast end: a stir edge every 30
/// game minutes. One roll per person per fact per stir, so the poll gap must stay
/// under `60 / STIRS_PER_GAME_HOUR` or a person could skip a whole window —
/// asserted by `the_poll_gap_cannot_skip_a_stir`, whose failure message says why.
pub const STIRS_PER_GAME_HOUR: f64 = 2.0;

/// A person's own turn at the air, in game minutes, jittered ×0.5..1.5 off their
/// id — six polls a game hour, at most 15 game minutes apart. **Game time, never
/// real seconds**: the `T` key's 60× and `--watch-clock` must give a played run's
/// roll count, or the measured cadence would not be the cadence a played run
/// produces.
pub const POLLEN_POLL_GAME_MINUTES: f64 = 10.0;
/// The jitter's ceiling. Composed with the host step it stays under the 30 game
/// minutes of one stir window at every clock scale this game runs at.
pub const POLLEN_POLL_MAX_GAME_MINUTES: f64 = 15.0;

/// Charged once, at the hop, so heat at hops n is a clean `HOP_LOSS^n × λ^t` and
/// there is no per-carrier cooling pass to write. Bracketed by two inequalities,
/// both asserted: `HOP_LOSS^4 > VOLUNTEER_HEAT` (a fourth-hand top-band story is
/// still repeatable, so the ladder's far rungs are reachable and a chain is
/// walkable) and `HOP_LOSS × 0.12 < VOLUNTEER_HEAT` (an off-affinity trade matter
/// travels one hop and stops, which is what "nothing to anyone but a cooper"
/// means arithmetically).
pub const HOP_LOSS: f32 = 0.85;

/// Where a re-asked cold fact comes back to, and no further — an **absolute**
/// heat, never `VOLUNTEER_HEAT / salience`, because heat and salience are separate
/// axes and dividing one by the other re-heats a dull fact hardest, which inverts
/// the whole point. A revived scandal circulates again; a revived stall quarrel is
/// merely answerable. The 1.10 is one rung above the gate: a re-heated top-band
/// fact stays above it for `12·log₂(1.10)` = 1.65 game hours, about half an office.
pub const REHEAT_TO: f32 = VOLUNTEER_HEAT * 1.10_f32;

/// Never 0.0. Exponential decay underflows to exactly zero and `0.0 < 0.0` is
/// false forever, which makes the row immortal and holds a cap slot nothing can
/// reclaim — the same bug `MarkCatalog::from_json` rejects in as many words.
pub const HEAT_GONE_BELOW: f32 = 0.01;

/// P(a masked field is wrong) per hop. Both readings the spec invites — right two
/// times in three at one hop, wrong four in five at four — land on ⅓; 0.35 is the
/// rounder number just above it, so a chain worth walking is a little more wrong
/// than the coincidence. Right 0.650 / 0.423 / 0.275 / 0.179 at hops 1–4.
pub const GARBLE_CHANCE_PER_HOP: f64 = 0.35;

/// ±1 per garbled hop, clamped here. A **guard, not a shape**: three
/// same-direction day garbles by hops 3 is `(0.35/2)³` ≈ 0.5%, so the clamp almost
/// never binds and exists so a deep chain cannot wander a week and fall off the
/// day phrase's vocabulary.
pub const DAY_OFFSET_MAX: i8 = 3;

/// `AreaMap::nearest_areas`' search radius for the garbled-place pool. Over 71
/// areas in a 727 × 828 m city, 120 m returns two to five neighbours — enough that
/// the swap is not always the same place, small enough that "an adjacent area"
/// stays adjacent.
pub const GARBLE_AREA_RADIUS_M: f64 = 120.0;

/// How many candidates a garbled subject is drawn from, and the reason the walk
/// that gathers them terminates early.
///
/// The smallest lore ward is Wallwright at 33 people (`02_numbers.md` §1), so
/// every subject with a lore ward has at least 32 cohort members and this cap
/// always binds: the walk over `World::roster` stops inside the authored prefix
/// and never reaches the generated tail, whatever the crowd knob says. It is
/// also a design choice and not only a bound — a given subject is confused with
/// a stable handful of people rather than with the whole city, which is what
/// makes a walked chain legible instead of merely wrong.
pub const GARBLE_SUBJECT_POOL_MAX: usize = 24;

/// A person is not a newspaper. Six rows are ~850 B per actor at the cap, so
/// 17.4 MB at `--extra-ambient 20000`. Evicted coldest first, then most hops, then
/// `FactKey` — a total order, so eviction is reproducible.
pub const HOLDINGS_MAX: usize = 6;

/// Smaller than [`crate::notices::NOTICES_SHEET_MAX`] (4), as the spec requires.
/// Three bullets plus the header and the note is ≈ 1.14 KB on a 13.6 KB sheet
/// against a 64 KiB bound.
pub const KNOWN_SHEET_MAX: usize = 3;

/// Eight wards × 24 rows × ~104 B ≈ 20 KB of air in total. Comfortably more than
/// any one ward's ear can hold at once, and a hard bound on an LLM spamming
/// `raise_word`.
pub const AIR_PER_WARD_MAX: usize = 24;

/// 256 × ~700 B ≈ 180 KB — well past the base game's authored handful plus a game
/// day of mints plus a quest pack.
pub const FACTS_MAX_LIVE: usize = 256;

/// A chain is a reconstruction, not a log; this bounds it against a merge bug that
/// points two holdings at each other inside a prompt render. Heat alone caps hops
/// at `⌊ln(VOLUNTEER_HEAT / (s·λ^t)) / ln(HOP_LOSS)⌋` = 13 for a fresh top-band
/// fact; the practical bound is the pickup rate — about one hop per 4.2 stirs at
/// the cast's mean curiosity — so eight is past any chain a game day produces.
pub const CHAIN_MAX_LINKS: usize = 8;

/// The player has no lore sheet, so `attention::curiosity_of` would return
/// `CURIOSITY_WITHOUT_LORE` (1.0) and hand them every fact in the air on their
/// first roll. Roughly three times the cast's measured mean (0.119): an attentive
/// outsider, not a firehose.
pub const PLAYER_CURIOSITY: f64 = 0.35;

/// The same cadence as the cast's, unjittered — there is one player.
pub const PLAYER_POLL_GAME_MINUTES: f64 = 10.0;

/// Below the measured 1.2748 m minimum separation between any two of the 413 baked
/// doors, so a false positive is impossible and door equality fires only for
/// generated citizens sharing one `nav::Door` under the occupancy cap.
pub const HOUSEHOLD_EPSILON_M: f64 = 0.5;

/// Shorter than the shortest office (2 game hours), so an un-offered occasion
/// cannot survive a bell. It is deliberately **not** "longer than any inter-turn
/// gap": under the `T` key's 60× a game hour is 2.5 real seconds, which is why an
/// occasion rendered onto a sheet is `offered` and lives until that exchange's
/// reply lands or fails.
pub const OCCASION_LIFE_GAME_HOURS: f64 = 1.0;

/// A pre-filter, **not** the gate (the gate is a real `holds()` lookup). 24 bytes
/// is past "Aye." and "What of it?" and short of any real assertion.
pub const OCCASION_MIN_ASSERTION_CHARS: usize = 24;

/// One raise per actor per office.
pub const RAISES_PER_OFFICE: u8 = 1;

/// Layer 2's own scan is O(N) (`world.rs`'s `neighbours_by_distance` has no
/// spatial index), so it is gated in **real** seconds — it is a *legibility*
/// cadence for what the player can watch, not a sim cadence — and capped at the
/// nearest few carriers. 0.5 scans/s × 20,000 is 10,000 distance tests a second
/// against a pump already at 179 ms/frame.
pub const STAGE_HOP_SECONDS: f64 = 2.0;
/// The nearest eight carriers, so a busy square hops a handful of times rather
/// than N².
pub const STAGE_HOP_MAX_PAIRS: usize = 8;
/// Layer 2 reaches exactly as far as a voice does.
pub const STAGE_HOP_RADIUS_M: f64 = crate::HEARING_RADIUS_M;

/// The ward grid's cell, in metres. 8 m over the walkable box's 727 × 828 m is
/// 91 × 104 = 9,464 one-byte cells (9.2 KB), of which **5.4% are ambiguous**
/// (measured) and fall through to the exact nearest-mark search — which is what
/// makes the grid an accelerator and not an approximation. At 16 m the ambiguity
/// is 10.7%; at 4 m it is 2.8% for 37 KB and four times the bake. 8 m is the knee.
pub const WARD_CELL_M: f64 = 8.0;

/// Maren Smallvoice's 300 m clip radius. `Knell` has no radius argument, so a
/// host test pins this copy to `SoundscapeSound::SmallvoiceStroke`.
pub const KNELL_CARRY_M: f64 = 300.0;

/// The authored home idle leash is 10 m in `rounds.json`. A smaller reach
/// would shut a householder's door only by luck while they mill at home.
pub const DOOR_SHUT_REACH_M: f64 = 10.0;

/// Whole-percent heat. One cooling step multiplies heat by ~0.944 — twelve orders
/// of magnitude above `f32::EPSILON` — so a raw-`f32` comparison is true on every
/// sweep and churns any change test forever. Every ordering, change test and
/// predicate goes through this, following `marks::published_strength_pct`.
pub fn heat_pct(heat: f32) -> u8 {
    let clamped = if heat.is_nan() {
        0.0
    } else {
        heat.clamp(0.0, 1.0)
    };
    (f64::from(clamped) * 100.0).round() as u8
}

/// The two frozen salience inputs, computed once wherever a [`Fact`] is born.
///
/// Called by `FactCatalog::seed` (the authored path) and by
/// `mint::install_fact` (both coded mints), and by nothing else — a second
/// caller is a second answer, and `quiet_among` is frozen precisely because
/// there is one.
///
/// `household_doors` is walked once per subject, and a fact has one or two
/// subjects and is born once: at 20,000 housed bodies that is ~40,000 distance
/// tests **per mint**, never per poll. Stated so nobody moves it into the hot
/// path.
pub(crate) fn frozen_ears(
    world: &World,
    subject: &[ActorId],
) -> (BTreeSet<ActorId>, Option<String>) {
    let mut quiet: BTreeSet<ActorId> = subject.iter().cloned().collect();
    for who in subject {
        if let Some(lore) = world.characters.get(who).and_then(Character::lore) {
            quiet.extend(lore.father.iter().cloned());
            quiet.extend(lore.mother.iter().cloned());
            quiet.extend(lore.children.iter().cloned());
        }
        // Anyone behind the same door. `HOUSEHOLD_EPSILON_M` is below the measured
        // 1.2748 m minimum separation between any two of the 413 baked doors, so
        // this can only ever fire for a generated citizen sharing one `nav::Door`
        // under the occupancy cap — never for two of the cast.
        if let Some(door) = world.household_doors.get(who) {
            for (other, at) in world.household_doors.iter() {
                if at.distance(*door) <= HOUSEHOLD_EPSILON_M {
                    quiet.insert(other.clone());
                }
            }
        }
    }
    let craft_ear = subject
        .first()
        .and_then(|who| world.characters.get(who))
        .and_then(Character::lore)
        .and_then(|lore| lore.occupation_id.clone());
    (quiet, craft_ear)
}

/// `λ = 0.5^(1/AIR_HALF_LIFE_GAME_HOURS)` — the per-game-hour cooling factor.
fn cooling_lambda() -> f64 {
    0.5_f64.powf(1.0 / AIR_HALF_LIFE_GAME_HOURS)
}

/// `heat_at_learn × λ^t`, `t` in game hours since learning — the one formula
/// behind [`Held::heat`] and the store's eviction ranking, so the sheet and the
/// store cannot disagree about what "coldest" means. `heat_at_learn` comes back
/// untouched when either side is `None`.
fn cooled(heat_at_learn: f32, learned_on: Option<f64>, game_days: Option<f64>) -> f32 {
    let (Some(now), Some(then)) = (game_days, learned_on) else {
        return heat_at_learn;
    };
    let hours = ((now - then) * 24.0).max(0.0);
    (f64::from(heat_at_learn) * cooling_lambda().powf(hours)) as f32
}

// ---------------------------------------------------------------------------
// The types
// ---------------------------------------------------------------------------

/// What a fact is *about* — and therefore how far it travels, how its hedges
/// erode, and whose ear it catches.
///
/// A property of the proposition, so it is invariant across every mouth: garbling
/// moves the subject, the place and the day, and never moves this. The authored
/// spelling of [`Topic::Talk`] is `"talk"`, **never `"word"`**: `word` is the
/// city's prose register (`word_in_the_ward`, `raise_word`) and must not double as
/// a machine tag.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    Bed,
    Blood,
    Law,
    Omen,
    Stranger,
    Coin,
    Bread,
    Craft,
    Talk,
}

impl Topic {
    /// Declaration order, which is the order `salience.json` is validated in and
    /// the order `--trace-pollen` prints.
    pub const ALL: [Topic; 9] = [
        Topic::Bed,
        Topic::Blood,
        Topic::Law,
        Topic::Omen,
        Topic::Stranger,
        Topic::Coin,
        Topic::Bread,
        Topic::Craft,
        Topic::Talk,
    ];

    /// The nine authored spellings, for a loader error that names them all.
    pub const AUTHORED_LIST: &'static str =
        "bed, blood, law, omen, stranger, coin, bread, craft, talk";

    pub fn as_str(self) -> &'static str {
        match self {
            Topic::Bed => "bed",
            Topic::Blood => "blood",
            Topic::Law => "law",
            Topic::Omen => "omen",
            Topic::Stranger => "stranger",
            Topic::Coin => "coin",
            Topic::Bread => "bread",
            Topic::Craft => "craft",
            Topic::Talk => "talk",
        }
    }

    /// The authored tag, or `None`. The loader wants the `None` so it can name the
    /// nine legal spellings in its error.
    pub fn parse(value: &str) -> Option<Self> {
        Topic::ALL.into_iter().find(|topic| topic.as_str() == value)
    }

    /// An unrecognised tag lands on `Talk`, the dullest band: a mis-tagged fact
    /// that under-spreads is a shrug, and one that becomes a citywide scandal is
    /// the bug that would make `raise_word` unshippable. The failure direction is
    /// downward on purpose.
    pub fn parse_or_talk(value: &str) -> Self {
        Topic::parse(value).unwrap_or(Topic::Talk)
    }
}

/// Which fields a hop may move. The rest is load-bearing truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct GarbleMask {
    pub subject: bool,
    pub place: bool,
    pub day: bool,
}

impl GarbleMask {
    pub const NONE: Self = Self {
        subject: false,
        place: false,
        day: false,
    };

    pub const ALL: Self = Self {
        subject: true,
        place: true,
        day: true,
    };

    /// `"none"` | `"place,day"` | `"subject,place,day"` — any order. An unknown
    /// token is a load error naming the three legal ones, because a silently
    /// ignored token is a mask that does not do what it says — and so is `none`
    /// beside a field, or an empty string: both read as one thing and mean
    /// another.
    pub fn parse(value: &str) -> Result<Self, FactCatalogError> {
        if value.trim() == "none" {
            return Ok(Self::NONE);
        }
        let mut mask = Self::NONE;
        for token in value.split(',') {
            match token.trim() {
                "subject" => mask.subject = true,
                "place" => mask.place = true,
                "day" => mask.day = true,
                "none" => {
                    return Err(FactCatalogError {
                        message: format!(
                            "garble '{value}' that mixes none with a field — none means nothing \
                             may move, so it cannot sit beside a field that may"
                        ),
                    });
                }
                other => {
                    return Err(FactCatalogError {
                        message: format!(
                            "unknown garble field '{other}'; expected none, subject, place or day"
                        ),
                    });
                }
            }
        }
        Ok(mask)
    }

    /// Always `subject,place,day` order, so a round trip is byte-stable.
    pub fn as_authored(self) -> String {
        let mut parts = Vec::new();
        if self.subject {
            parts.push("subject");
        }
        if self.place {
            parts.push("place");
        }
        if self.day {
            parts.push("day");
        }
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(",")
        }
    }

    /// What a raised word gives a claim of this topic before the template rule
    /// narrows it: [`Self::ALL`], for every one of the nine. A claim cannot seal
    /// itself against drift, and what it can garble is whatever its sentence
    /// names — M4's `mint_claim` keeps `subject` only when it put a `{subject}`
    /// in, and `place`/`day` are never in a free-text claim. One line, no table.
    pub fn default_for(_topic: Topic) -> Self {
        Self::ALL
    }

    pub fn any(self) -> bool {
        self.subject || self.place || self.day
    }

    pub fn is_none(self) -> bool {
        !self.any()
    }
}

/// One proposition about the world. Authored, minted from an event, or coined by a
/// mouth. Its identity is the id: the same fact is the same fact however many
/// mouths it has been through and however wrong it has got.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fact {
    pub id: FactId,
    /// Dense handle. Never authored or rendered; only a checkpoint serialises it.
    pub key: FactKey,
    /// Mint order, and the garble seed's first term — so a chain is
    /// reconstructible from [`Held::from`] rather than logged.
    pub sequence: i64,
    pub subject: Vec<ActorId>,
    pub place: Option<AreaKey>,
    pub day: Option<i64>,
    /// A **template**, never a sentence: `{subject}`, `{place}`, `{day}`.
    /// [`render_line`] is the only thing that turns it into words, because the
    /// words depend on who is reading.
    pub said: String,
    /// First-person templates for the people who did it or were there. The same
    /// fact, in their own mouth — which is what stops a ward of holders saying one
    /// sentence.
    pub own: BTreeMap<ActorId, String>,
    /// hops-0 holders: authored, or everyone within earshot at mint.
    pub seeded: BTreeSet<ActorId>,
    pub garble: GarbleMask,
    /// Authored standing facts do not cool. Event-minted news does, and so does
    /// everything a mouth coins.
    pub decays: bool,
    pub topic: Topic,
    pub minted_game_days: Option<f64>,
    /// The subject, their kin, and anyone behind the subject's own door.
    ///
    /// Frozen at mint, which is safe because **both inputs are seed-time facts in
    /// this crate**: `LoreProfile::{father, mother, children}` is never written at
    /// runtime (the only kin assignment in the tree is a test fixture in
    /// `prompt/mod.rs`), and `Townsperson::home` is written once inside
    /// `Round::seed` with no later `.home =` anywhere. Read off
    /// [`World::household_doors`](crate::world::World::household_doors), which
    /// `Round::seed` publishes once. **If a feature ever moves somebody house,
    /// this field must be recomputed on that move** —
    /// `the_household_doors_are_written_once` is the test that will fail first.
    ///
    /// One `BTreeSet::contains` in the innermost roll, instead of a per-listener
    /// kin-and-door scan at 20,000 bodies.
    pub quiet_among: BTreeSet<ActorId>,
    /// The subject's own `occupation_id` at mint — `Craft`'s ×2.0 ear, and the
    /// ×0.6 everybody else gets. `None` when the fact has no subject, when the
    /// subject has no lore, or when they are of the no-trade quarter, in which
    /// case every listener is `craft_other`.
    pub craft_ear: Option<String>,
    #[serde(with = "crate::knowledge::source::save")]
    source: FactSource,
}

impl Fact {
    /// The one reader of provenance outside `source.rs` is
    /// [`invalidate_stale`]; everything else goes through
    /// [`is_claimed`](Self::is_claimed) and [`claimant`](Self::claimant).
    pub(crate) fn source(&self) -> &FactSource {
        &self.source
    }

    /// Whether an LLM made it. Safe to log; the payload is not.
    pub fn is_claimed(&self) -> bool {
        self.source.is_claimed()
    }

    /// The mouth to walk back to, for the chain and for invalidation.
    pub fn claimant(&self) -> Option<&ActorId> {
        self.source.claimant()
    }

    /// Whether this proposition is about this person. The subject is never told
    /// about themselves in the third person, and never carries it as news.
    pub fn is_about(&self, actor: &ActorId) -> bool {
        self.subject.contains(actor)
    }
}

/// A carrier's version, as **deltas from the fact, never as text**.
///
/// At 20,000 people a rendered `String` per holding is a megabyte of garbled
/// sentences the renderer would rebuild anyway — and deltas are what make the
/// chain reconstructible instead of merely logged. Deliberately carries no
/// `topic`, so "topic is invariant under garbling" is *unrepresentable* rather
/// than merely asserted.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct FactView {
    pub subject: Option<ActorId>,
    pub place: Option<AreaKey>,
    pub day_offset: i8,
}

impl FactView {
    /// Whether this version is the fact itself, undrifted.
    pub fn is_pristine(&self) -> bool {
        self.subject.is_none() && self.place.is_none() && self.day_offset == 0
    }
}

/// What one person currently has of it. `heat` is **derived**, not stored, so it
/// cannot drift with the poll rate and a clock-less world does not age.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub hops: u8,
    /// Who they had it from. `None` for a seeded holder — they had it from being
    /// there. This is the walk-the-chain link.
    pub from: Option<ActorId>,
    pub learned_on: Option<f64>,
    /// The fact as *this* person has it, after per-hop garbling.
    pub view: FactView,
    heat_at_learn: f32,
}

impl Held {
    /// `heat_at_learn × λ^t`, `t` in game hours since learning, with
    /// `λ = 0.5^(1/AIR_HALF_LIFE_GAME_HOURS)`.
    ///
    /// `heat_at_learn` is returned untouched when either side is `None` — the same
    /// "no clock means nothing ages" tolerance `notices::expire` takes, which is
    /// what keeps the clock-less golden world stable. The hop loss is charged
    /// once, at the hop, so it is already inside `heat_at_learn`.
    pub fn heat(&self, game_days: Option<f64>) -> f32 {
        cooled(self.heat_at_learn, self.learned_on, game_days)
    }

    pub fn is_first_hand(&self) -> bool {
        self.hops == 0
    }

    /// A hops-0 holder who was there: heat 1.0, no chain link and no drift.
    ///
    /// **A witness's clock is the fact's own mint stamp** — they were there when it
    /// happened, so that is when their telling starts cooling. An **authored
    /// standing fact** (`decays: false`) has no stamp and its seeded rows never
    /// cool: they stay answerable forever, and [`volunteers`] never says one
    /// unasked, so `1.00 × 0.15 > VOLUNTEER_HEAT` keeps a promise's three holders
    /// answerable and nothing about it loud.
    ///
    /// Left unstamped for news — which is what M1 shipped — a witness sits at heat
    /// 1.0 for the whole run, deposits forever, and the slow end of the cadence band
    /// is unreachable at any choice of constants. Only the clock fixes that.
    fn seeded(fact: &Fact) -> Self {
        Self {
            hops: 0,
            from: None,
            learned_on: if fact.decays {
                fact.minted_game_days
            } else {
                None
            },
            view: FactView::default(),
            heat_at_learn: 1.0,
        }
    }

    fn carried(
        hops: u8,
        from: Option<ActorId>,
        heat: f32,
        on: Option<f64>,
        view: FactView,
    ) -> Self {
        Self {
            hops,
            from,
            learned_on: on,
            view,
            heat_at_learn: heat,
        }
    }
}

/// What arrives, before the merge decides what to do with it.
///
/// Named `Telling` and not `Arrival` because [`crate::round::Arrival`] already
/// exists and is already re-exported at the crate root — the second `Arrival`
/// could not be re-exported beside it. It reads better anyway.
#[derive(Debug, Clone, PartialEq)]
pub struct Telling {
    pub hops: u8,
    pub from: Option<ActorId>,
    pub heat: f32,
    pub view: FactView,
}

/// What the merge did. Returned so a test asserts the rule directly instead of
/// inferring it from state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Learned {
    Fresh,
    Corrected,
    Warmed,
    Unchanged,
    Refused,
}

/// The stored row. Interned and flattened to 88 bytes (4 + 1 + 4 + 16 + 24 + 32 =
/// 81, and the 8-aligned `learned_on`/`from`/`view` round it up), so six of them
/// are ~530 B rather than ~1.6 KB.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Holding {
    key: FactKey,
    hops: u8,
    heat_at_learn: f32,
    learned_on: Option<f64>,
    from: Option<ActorId>,
    view: FactView,
}

impl Holding {
    /// The row's current heat, the same derivation [`Held::heat`] makes — what
    /// the eviction ranks on, so "coldest" means coldest *now* and not coldest
    /// at the moment it was learned.
    fn heat(&self, game_days: Option<f64>) -> f32 {
        cooled(self.heat_at_learn, self.learned_on, game_days)
    }

    fn held(&self) -> Held {
        Held {
            hops: self.hops,
            from: self.from.clone(),
            learned_on: self.learned_on,
            view: self.view.clone(),
            heat_at_learn: self.heat_at_learn,
        }
    }

    fn of(key: FactKey, held: Held) -> Self {
        Self {
            key,
            hops: held.hops,
            heat_at_learn: held.heat_at_learn,
            learned_on: held.learned_on,
            from: held.from,
            view: held.view,
        }
    }
}

/// Two full wards of receipts fit comfortably; oldest `(at, FactId)` leaves first.
pub const PLAYER_RECEIPTS_MAX: usize = 64;
/// At three lines per entry this is already more than a screenful.
pub const JOURNAL_ENTRIES_MAX: usize = 24;
/// Real seconds, like STAGE_HOP_SECONDS: a legibility cadence, never a roll clock.
pub const JOURNAL_PUBLISH_SECONDS: f64 = 1.0;
/// Beyond the garble's three-day range, dates stop counting.
pub const WHEN_DAYS_MAX: i64 = 7;

/// One permission to coin a word. An offered permission survives its exchange.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Occasion {
    pub subject: Option<ActorId>,
    pub from: Option<ActorId>,
    pub at_game_days: f64,
    pub offered: bool,
}

/// What one person told the player, to their face, of a matter under inquiry
/// ([`crate::inquiry`]): their own version, as they held it when they said it.
/// [`recount`] is its only writer.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Account {
    pub speaker: ActorId,
    /// Whose eyes it rests on, as far as the speaker can say: their own when
    /// they were there, whoever told them at one remove, and nobody's beyond.
    pub origin: Option<ActorId>,
    /// The speaker's version, which is what differs when two accounts disagree.
    pub view: FactView,
    /// That version in words. Its day is a date ("on day 3") and not a count
    /// back from the telling, so accounts taken on different days read alike
    /// exactly when they name the same day.
    pub word: String,
    pub told: Option<WorldTime>,
    pub place: Option<AreaKey>,
}

/// The player's remembered telling, kept even after its holding leaves the store.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LearnedHow {
    pub word: String,
    pub at: Option<f64>,
    pub place: Option<AreaKey>,
    pub from: Option<ActorId>,
    pub hops: u8,
    pub tellings: u16,
    pub wards: u8,
    /// One per speaker, in the order they first gave one; asking somebody again
    /// replaces theirs in place. A receipt with accounts is never evicted, and
    /// like `mouths_seen` it stops at [`PLAYER_RECEIPTS_MAX`] people.
    pub accounts: Vec<Account>,
    wards_seen: u8,
    /// Distinct mouths, retained across stirs. The receipt cap also bounds each
    /// receipt's attribution set; once full, its displayed count saturates.
    mouths_seen: BTreeSet<ActorId>,
    unattributed_seen: bool,
}

// ---------------------------------------------------------------------------
// The store
// ---------------------------------------------------------------------------

/// What this city knows and who holds it.
///
/// Lives on [`World`] beside `notices` and `marks`, and like them it is **prompt
/// state, never carriage state**: it never calls `touch_public_state` and never
/// enters `PublicSnapshot`, whose 160 KiB bound has little headroom left.
/// `holdings` is behind an [`Arc`] because `World::market_sale` does
/// `let mut staged = self.clone()` on **every** catalog sale, so a bare map would
/// deep-copy the whole store per transaction. Write through `Arc::make_mut`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Knowledge {
    live: BTreeMap<FactKey, Fact>,
    by_id: BTreeMap<FactId, FactKey>,
    next_key: u32,
    next_sequence: i64,
    holdings: Arc<BTreeMap<ActorId, Vec<Holding>>>,
    /// What each ward is saying. Behind an [`Arc`] for the same reason `holdings`
    /// is: `World::market_sale` does `let mut staged = self.clone()` on **every**
    /// catalog sale, and a bare map would deep-copy the city's whole gossip per
    /// transaction. Write through `Arc::make_mut`.
    ///
    /// The key is `(PlanningWard, FactKey)` and both halves are `Copy + Ord`, so
    /// one ward's air is a `BTreeMap::range` and not a filter.
    #[serde(with = "crate::checkpoint::shared_pairs")]
    air: Arc<BTreeMap<(PlanningWard, FactKey), Drift>>,
    /// `f64::NEG_INFINITY` at [`Default`], so the first stir beat always fires.
    #[serde(with = "crate::checkpoint::never")]
    last_sweep_game_days: f64,
    occasions: BTreeMap<ActorId, Occasion>,
    raises: BTreeMap<ActorId, (i64, Office, u8)>,
    /// One player in the seed: multiple players would require an ActorId key.
    pub player_learned: BTreeMap<FactId, LearnedHow>,
    receipts_revision: u64,
    seated: Option<(ActorId, Vec<FactKey>)>,
    /// The successful player-facing pairs on the current game stir. Bounded
    /// to the live-fact cap times the stage cap; a full set admits no more
    /// receipts until the next stir, rather than replaying an evicted pair.
    player_stage_stir: Option<u32>,
    player_stage_tellings: BTreeSet<(FactKey, ActorId)>,
    #[serde(with = "crate::checkpoint::never")]
    last_hearsay_beat_game_days: f64,
    /// At most one entry per effective subject per live fact. Removed with
    /// the fact, so a long-running city's daily notices cannot grow this forever.
    hearsay_raised: BTreeSet<(FactKey, ActorId)>,
}

impl Default for Knowledge {
    fn default() -> Self {
        Self {
            live: BTreeMap::new(),
            by_id: BTreeMap::new(),
            next_key: 0,
            next_sequence: 0,
            holdings: Arc::new(BTreeMap::new()),
            air: Arc::new(BTreeMap::new()),
            last_sweep_game_days: f64::NEG_INFINITY,
            occasions: BTreeMap::new(),
            raises: BTreeMap::new(),
            player_learned: BTreeMap::new(),
            receipts_revision: 0,
            seated: None,
            player_stage_stir: None,
            player_stage_tellings: BTreeSet::new(),
            last_hearsay_beat_game_days: f64::NEG_INFINITY,
            hearsay_raised: BTreeSet::new(),
        }
    }
}

impl Knowledge {
    /// An independent daily beat: sharing the chalk beat would starve whichever
    /// pass ran second. Deadlines are game time, including under the T key.
    pub fn take_hearsay_beat(&mut self, game_days: f64) -> bool {
        if !game_days.is_finite()
            || (self.last_hearsay_beat_game_days.is_finite()
                && game_days.floor() <= self.last_hearsay_beat_game_days.floor())
        {
            return false;
        }
        self.last_hearsay_beat_game_days = game_days;
        true
    }

    #[doc(hidden)]
    pub fn rewind_hearsay_beat(&mut self, game_days: f64) {
        self.last_hearsay_beat_game_days = game_days;
    }

    pub fn occasion(&self, actor: &ActorId) -> Option<&Occasion> {
        self.occasions.get(actor)
    }
    /// The latest event overwrites an unoffered slot. Once a sheet is in flight
    /// its subject and source remain that exchange's until it lands or fails.
    pub fn note_occasion(
        &mut self,
        actor: &ActorId,
        subject: Option<ActorId>,
        from: Option<ActorId>,
        game_days: f64,
    ) {
        if self.occasions.get(actor).is_some_and(|o| o.offered) {
            return;
        }
        self.occasions.insert(
            actor.clone(),
            Occasion {
                subject,
                from,
                at_game_days: game_days,
                offered: false,
            },
        );
    }
    pub fn spend_occasion(&mut self, actor: &ActorId) -> bool {
        self.occasions.remove(actor).is_some()
    }
    pub fn expire_occasions(&mut self, game_days: f64) {
        self.occasions.retain(|_, o| {
            o.offered || o.at_game_days + OCCASION_LIFE_GAME_HOURS / 24.0 >= game_days
        });
    }
    pub fn offer_occasion(&mut self, actor: &ActorId) {
        if let Some(o) = self.occasions.get_mut(actor) {
            o.offered = true;
        }
    }
    pub fn withdraw_offer(&mut self, actor: &ActorId) {
        if let Some(o) = self.occasions.get_mut(actor) {
            o.offered = false;
        }
    }
    pub fn note_raise(&mut self, actor: &ActorId, day: i64, office: Office) {
        let entry = self.raises.entry(actor.clone()).or_insert((day, office, 0));
        if (entry.0, entry.1) != (day, office) {
            *entry = (day, office, 0);
        }
        entry.2 = entry.2.saturating_add(1);
    }
    pub fn raises_left(&self, actor: &ActorId, day: i64, office: Office) -> u8 {
        match self.raises.get(actor) {
            Some((d, o, n)) if (*d, *o) == (day, office) => RAISES_PER_OFFICE.saturating_sub(*n),
            _ => RAISES_PER_OFFICE,
        }
    }
    pub fn receipts_revision(&self) -> u64 {
        self.receipts_revision
    }
    fn bump_receipts_revision(&mut self) {
        self.receipts_revision = self.receipts_revision.wrapping_add(1);
    }
    pub fn note_seated(&mut self, actor: &ActorId, mut keys: Vec<FactKey>) {
        keys.truncate(KNOWN_SHEET_MAX);
        self.seated = Some((actor.clone(), keys));
    }
    /// What [`Self::note_seated`] kept for `actor`, left where it is: the
    /// `recount` verb reads it while the reply that will take it is applied.
    pub fn seated_for(&self, actor: &ActorId) -> &[FactKey] {
        match &self.seated {
            Some((who, keys)) if who == actor => keys,
            _ => &[],
        }
    }
    pub fn take_seated(&mut self, actor: &ActorId) -> Vec<FactKey> {
        if self.seated.as_ref().is_some_and(|(who, _)| who == actor) {
            self.seated.take().map_or_else(Vec::new, |(_, keys)| keys)
        } else {
            Vec::new()
        }
    }
    /// A witness's stored override remains first hand and pristine.
    pub fn set_heat_at(&mut self, actor: &ActorId, key: FactKey, heat: f32, on: Option<f64>) {
        let Some(fact) = self.fact(key) else { return };
        let Some(mut held) = self
            .stored(actor, key)
            .or_else(|| fact.seeded.contains(actor).then(|| Held::seeded(fact)))
        else {
            return;
        };
        held.heat_at_learn = heat.clamp(0.0, 1.0);
        held.learned_on = on;
        self.replace_holding(actor, key, held, on);
    }
    /// Only the actual claimant can install this first-hand chain link.
    pub fn seat_claimant(
        &mut self,
        speaker: &ActorId,
        key: FactKey,
        from: Option<ActorId>,
        game_days: Option<f64>,
    ) {
        let Some(fact) = self
            .fact(key)
            .filter(|f| f.claimant() == Some(speaker) && f.seeded.contains(speaker))
        else {
            return;
        };
        let mut held = Held::seeded(fact);
        held.from = from;
        self.replace_holding(speaker, key, held, game_days);
    }
    fn replace_holding(
        &mut self,
        actor: &ActorId,
        key: FactKey,
        held: Held,
        game_days: Option<f64>,
    ) {
        if let Some(row) = Arc::make_mut(&mut self.holdings)
            .get_mut(actor)
            .and_then(|rows| rows.iter_mut().find(|r| r.key == key))
        {
            *row = Holding::of(key, held);
        } else {
            insert_holding(self, actor, Holding::of(key, held), game_days);
        }
    }
    pub(crate) fn player_stage_telling_seen(
        &self,
        key: FactKey,
        mouth: &ActorId,
        stir: u32,
    ) -> bool {
        self.player_stage_stir == Some(stir)
            && (self.player_stage_tellings.contains(&(key, mouth.clone()))
                || self.player_stage_tellings.len() >= FACTS_MAX_LIVE * STAGE_HOP_MAX_PAIRS)
    }
    pub(crate) fn note_player_stage_telling(
        &mut self,
        key: FactKey,
        mouth: ActorId,
        stir: u32,
    ) -> bool {
        if self.player_stage_stir != Some(stir) {
            self.player_stage_tellings.clear();
            self.player_stage_stir = Some(stir);
        }
        if self.player_stage_tellings.len() >= FACTS_MAX_LIVE * STAGE_HOP_MAX_PAIRS {
            return false;
        }
        self.player_stage_tellings.insert((key, mouth))
    }

    pub fn fact(&self, key: FactKey) -> Option<&Fact> {
        self.live.get(&key)
    }

    pub fn fact_by_id(&self, id: &FactId) -> Option<&Fact> {
        self.by_id.get(id).and_then(|key| self.live.get(key))
    }

    pub fn key_of(&self, id: &FactId) -> Option<FactKey> {
        self.by_id.get(id).copied()
    }

    /// Ascending [`FactKey`], i.e. mint order — stable for every prompt and
    /// golden.
    pub fn facts(&self) -> impl Iterator<Item = (FactKey, &Fact)> {
        self.live.iter().map(|(key, fact)| (*key, fact))
    }

    pub fn is_empty(&self) -> bool {
        self.live.is_empty()
    }

    pub fn len(&self) -> usize {
        self.live.len()
    }

    pub fn holdings_len(&self, actor: &ActorId) -> usize {
        self.holdings.get(actor).map_or(0, Vec::len)
    }

    /// What one ward is saying about one fact, if anything.
    pub fn drift(&self, ward: PlanningWard, key: FactKey) -> Option<&Drift> {
        self.air.get(&(ward, key))
    }

    /// One ward's air, ascending [`FactKey`] — a range, which is the whole reason
    /// the key is `Copy`.
    pub fn ward_air(&self, ward: PlanningWard) -> impl Iterator<Item = (FactKey, &Drift)> {
        self.air
            .range((ward, FactKey(u32::MIN))..=(ward, FactKey(u32::MAX)))
            .map(|((_, key), drift)| (*key, drift))
    }

    pub fn air_entries(&self) -> usize {
        self.air.len()
    }

    pub fn air_is_empty(&self) -> bool {
        self.air.is_empty()
    }

    /// `pollen::sweep` reads this to charge the right number of game hours of
    /// cooling — before it takes the beat, which is what overwrites it.
    pub(crate) fn last_sweep_game_days(&self) -> f64 {
        self.last_sweep_game_days
    }

    /// The stored row for this actor, if any — the private-map read
    /// [`holds_key`] performs, named so the store-before-seeded order reads as
    /// one lookup.
    fn stored(&self, actor: &ActorId, key: FactKey) -> Option<Held> {
        self.holdings
            .get(actor)?
            .iter()
            .find(|row| row.key == key)
            .map(Holding::held)
    }

    /// One actor's stored rows, ascending [`FactKey`] — **one** map lookup for
    /// the callers that walk every live fact against them ([`holdings_of`], the
    /// pickup arm, the census), where a `holdings.get` per live fact was 256
    /// probes of a 20,520-key map per poll at the cap. Empty when they hold
    /// nothing; seeded rows are not here (they are derived from `Fact::seeded`).
    pub(crate) fn rows_of(&self, actor: &ActorId) -> &[Holding] {
        self.holdings.get(actor).map_or(&[], Vec::as_slice)
    }

    /// What the store actually costs, for the `--extra-ambient 20000` bound. An
    /// estimate of the heap, not a `size_of`: the point is the order of magnitude
    /// a cost guard asserts against.
    pub fn footprint_bytes(&self) -> usize {
        let fact_bytes: usize = self
            .live
            .values()
            .map(|fact| {
                std::mem::size_of::<Fact>()
                    + fact.id.as_str().len()
                    + fact.said.capacity()
                    + fact.source.heap_bytes()
                    + fact
                        .own
                        .iter()
                        .map(|(who, line)| who.as_str().len() + line.capacity() + 48)
                        .sum::<usize>()
                    + fact
                        .seeded
                        .iter()
                        .map(|who| who.as_str().len() + 48)
                        .sum::<usize>()
                    + fact
                        .subject
                        .iter()
                        .map(|who| who.as_str().len() + 24)
                        .sum::<usize>()
                    + fact
                        .quiet_among
                        .iter()
                        .map(|who| who.as_str().len() + 48)
                        .sum::<usize>()
                    + fact.craft_ear.as_ref().map_or(0, |ear| ear.capacity())
                    + 48
            })
            .sum();
        let holding_bytes: usize = self
            .holdings
            .iter()
            .map(|(actor, rows)| {
                actor.as_str().len()
                    + 48
                    + std::mem::size_of::<Vec<Holding>>()
                    + rows.capacity() * std::mem::size_of::<Holding>()
                    + rows
                        .iter()
                        .map(|row| {
                            // The row, plus the heap behind its two `String`-backed
                            // ids: `from` (every carried row has one) and a garbled
                            // `view.subject` (M3) — the same `len + 24` the air's
                            // `via` is counted at below.
                            row.from.as_ref().map_or(0, |from| from.as_str().len() + 24)
                                + row
                                    .view
                                    .subject
                                    .as_ref()
                                    .map_or(0, |who| who.as_str().len() + 24)
                        })
                        .sum::<usize>()
            })
            .sum();
        // One `Drift` plus its key and the node's share of the map, and the `via`
        // id's heap where a mouth put it there.
        let air_bytes: usize = self
            .air
            .values()
            .map(|drift| {
                std::mem::size_of::<(PlanningWard, FactKey)>()
                    + std::mem::size_of::<Drift>()
                    + 48
                    + drift.via.as_ref().map_or(0, |via| via.as_str().len() + 24)
            })
            .sum();
        std::mem::size_of::<Self>()
            + fact_bytes
            + holding_bytes
            + air_bytes
            + self
                .occasions
                .iter()
                .map(|(who, o)| {
                    std::mem::size_of::<Occasion>()
                        + 48
                        + who.as_str().len()
                        + o.subject.as_ref().map_or(0, |id| id.as_str().len())
                        + o.from.as_ref().map_or(0, |id| id.as_str().len())
                })
                .sum::<usize>()
            + self
                .raises
                .keys()
                .map(|who| who.as_str().len() + 48 + std::mem::size_of::<(i64, Office, u8)>())
                .sum::<usize>()
            + self
                .player_learned
                .iter()
                .map(|(id, r)| {
                    id.as_str().len()
                        + r.word.capacity()
                        + r.from.as_ref().map_or(0, |id| id.as_str().len())
                        + r.mouths_seen
                            .iter()
                            .map(|id| id.as_str().len() + 48)
                            .sum::<usize>()
                        + r.accounts
                            .iter()
                            .map(|account| {
                                std::mem::size_of::<Account>()
                                    + account.speaker.as_str().len()
                                    + account.word.capacity()
                                    + account.origin.as_ref().map_or(0, |id| id.as_str().len())
                                    + account
                                        .view
                                        .subject
                                        .as_ref()
                                        .map_or(0, |id| id.as_str().len())
                            })
                            .sum::<usize>()
                        + 48
                        + std::mem::size_of::<LearnedHow>()
                })
                .sum::<usize>()
            + self.seated.as_ref().map_or(0, |(who, keys)| {
                who.as_str().len() + keys.capacity() * std::mem::size_of::<FactKey>()
            })
            + self
                .player_stage_tellings
                .iter()
                .map(|(_, id)| 48 + std::mem::size_of::<(FactKey, ActorId)>() + id.as_str().len())
                .sum::<usize>()
            + self
                .hearsay_raised
                .iter()
                .map(|(_, id)| 48 + std::mem::size_of::<(FactKey, ActorId)>() + id.as_str().len())
                .sum::<usize>()
            + self
                .by_id
                .keys()
                .map(|id| id.as_str().len() + 48)
                .sum::<usize>()
    }

    /// The only way a fact enters the world. `None` on a duplicate id, on a
    /// duplicate key (a `Fact` built without [`Self::next_handles`] and installed
    /// under a handle already live would otherwise overwrite that fact while
    /// `by_id` kept pointing the old id at it), and `None` when the store is full
    /// at [`FACTS_MAX_LIVE`].
    ///
    /// At [`FACTS_MAX_LIVE`] it evicts the fact the city has most nearly finished
    /// with: the lowest peak air heat (quantised through [`heat_pct`], so a
    /// hundredth of a degree cannot decide it), then the lowest `sequence` — a
    /// total order, because `sequence` is unique and monotone, so eviction is
    /// reproducible run to run. A `decays: false` standing fact is **never** the
    /// victim: it is authored truth, not news, and `None` comes back when every
    /// live fact is one.
    pub fn install(&mut self, fact: Fact) -> Option<FactKey> {
        if self.by_id.contains_key(&fact.id) || self.live.contains_key(&fact.key) {
            return None;
        }
        if self.live.len() >= FACTS_MAX_LIVE {
            let victim = self.coldest_decaying()?;
            self.invalidate(victim);
        }
        let key = fact.key;
        self.by_id.insert(fact.id.clone(), key);
        self.live.insert(key, fact);
        Some(key)
    }

    /// Drops it from `live`, from `by_id`, from every holding and from every ward's
    /// air — a fact the world stopped bearing out is not still being said.
    pub fn invalidate(&mut self, key: FactKey) -> Option<Fact> {
        let fact = self.live.remove(&key)?;
        self.by_id.remove(&fact.id);
        self.hearsay_raised.retain(|(row, _)| *row != key);
        self.player_stage_tellings.retain(|(row, _)| *row != key);
        if self.air.keys().any(|(_, row)| *row == key) {
            Arc::make_mut(&mut self.air).retain(|(_, row), _| *row != key);
        }
        let holdings = Arc::make_mut(&mut self.holdings);
        holdings.retain(|_, rows| {
            rows.retain(|row| row.key != key);
            !rows.is_empty()
        });
        Some(fact)
    }

    /// The fact the city is most nearly finished with, among the ones that are
    /// news at all. `None` when every live fact is a standing one.
    fn coldest_decaying(&self) -> Option<FactKey> {
        self.live
            .values()
            .filter(|fact| fact.decays)
            .min_by(|left, right| {
                self.peak_heat_pct(left.key)
                    .cmp(&self.peak_heat_pct(right.key))
                    .then_with(|| left.sequence.cmp(&right.sequence))
            })
            .map(|fact| fact.key)
    }

    /// The loudest any ward is about this fact, quantised. `0` for a fact no
    /// ward's air carries at all — which is exactly the fact to evict first.
    fn peak_heat_pct(&self, key: FactKey) -> u8 {
        self.air
            .iter()
            .filter(|((_, row), _)| *row == key)
            .map(|(_, drift)| heat_pct(drift.heat))
            .max()
            .unwrap_or(0)
    }

    /// One mouth's telling into one ward's air: raise the heat, lower the hops, and
    /// take the `via` if this mouth is closer to the source than the air was —
    /// which is what keeps walk-the-chain walkable.
    ///
    /// **Never bumps `stir`**, whatever heat it carries: `heat = max(heat,
    /// held.heat)`, `hops = min`, `via` on a lowered `hops`, and nothing else, so
    /// the roll rate stays exactly [`STIRS_PER_GAME_HOUR`] and the closed forms the
    /// cadence band is solved from stay solvable. A row this creates takes
    /// `stir = stage_stir(game_days)`, never 0, so a row evicted and later
    /// re-deposited does not replay the same coins for everyone who was present the
    /// first time. [`Self::stir_up`] is the one genuine re-heat.
    ///
    /// Returns whether the ward's air changed by a whole percent of heat, a hop, or
    /// a row.
    pub fn deposit(
        &mut self,
        ward: PlanningWard,
        key: FactKey,
        hops: u8,
        heat: f32,
        via: &ActorId,
        game_days: f64,
    ) -> bool {
        if !self.live.contains_key(&key) {
            return false;
        }
        let air = Arc::make_mut(&mut self.air);
        match air.get_mut(&(ward, key)) {
            Some(drift) => {
                let before = (heat_pct(drift.heat), drift.hops);
                // The write is the spec's `max(heat, held.heat)`, unquantised; only
                // the *change test* below goes through `heat_pct` (D30). A NaN never
                // wins a comparison, so a garbage heat leaves the row alone.
                if heat > drift.heat {
                    drift.heat = heat;
                }
                if hops < drift.hops {
                    drift.hops = hops;
                    drift.via = Some(via.clone());
                }
                (heat_pct(drift.heat), drift.hops) != before
            }
            None => {
                air.insert(
                    (ward, key),
                    Drift {
                        heat,
                        hops,
                        via: Some(via.clone()),
                        stir: pollen::stage_stir(game_days),
                    },
                );
                self.trim_air_to_cap();
                true
            }
        }
    }

    /// Bring one ward's air back up to `to` and bump `stir` — the one path that is
    /// a genuine re-heat, for `pollen::amplify` and `knowledge::reheat`. Creates the
    /// row (`hops: 0`, `via: None`, `stir` from the grid) when the ward's air does
    /// not hold it, which is how a standing fact enters the air at all.
    ///
    /// Returns whether the heat moved a whole percent or the row is new; the `stir`
    /// bump is a coin, not a state anything reads back.
    pub fn stir_up(&mut self, ward: PlanningWard, key: FactKey, to: f32, game_days: f64) -> bool {
        if !self.live.contains_key(&key) {
            return false;
        }
        let air = Arc::make_mut(&mut self.air);
        match air.get_mut(&(ward, key)) {
            Some(drift) => {
                let before = heat_pct(drift.heat);
                if heat_pct(to) > before {
                    drift.heat = to;
                }
                drift.stir = drift.stir.wrapping_add(1);
                heat_pct(drift.heat) != before
            }
            None => {
                air.insert(
                    (ward, key),
                    Drift {
                        heat: to,
                        hops: 0,
                        via: None,
                        stir: pollen::stage_stir(game_days),
                    },
                );
                self.trim_air_to_cap();
                true
            }
        }
    }

    /// A fresh row at `heat`, hops 0, no `via`, `stir` from the grid — nobody told
    /// the ward, it saw. Replaces nothing if the row already exists.
    /// [`mint::install_fact`](crate::knowledge::mint::install_fact) is the
    /// production caller: fresh news is in the air of the ward it happened in.
    pub(crate) fn seed_air(&mut self, ward: PlanningWard, key: FactKey, heat: f32, game_days: f64) {
        if !self.live.contains_key(&key) || self.air.contains_key(&(ward, key)) {
            return;
        }
        Arc::make_mut(&mut self.air).insert(
            (ward, key),
            Drift {
                heat,
                hops: 0,
                via: None,
                stir: pollen::stage_stir(game_days),
            },
        );
        self.trim_air_to_cap();
    }

    /// One `Arc::make_mut` for a whole pass, not one per row: a per-row `get_mut`
    /// would deep-copy the map on every call while any staged `World` clone is
    /// alive. [`pollen::sweep`] is the production caller.
    pub(crate) fn air_mut(&mut self) -> &mut BTreeMap<(PlanningWard, FactKey), Drift> {
        Arc::make_mut(&mut self.air)
    }

    /// Hold every ward to [`AIR_PER_WARD_MAX`], coldest out: `heat_pct` ascending,
    /// then most hops, then highest [`FactKey`] — the same total order the holdings
    /// cap evicts by, so there is one eviction rule in the feature and it is
    /// reproducible.
    pub(crate) fn trim_air_to_cap(&mut self) -> bool {
        let mut over: Vec<PlanningWard> = Vec::new();
        for ward in PlanningWard::ALL {
            if self.ward_air(ward).count() > AIR_PER_WARD_MAX {
                over.push(ward);
            }
        }
        if over.is_empty() {
            return false;
        }
        let air = Arc::make_mut(&mut self.air);
        for ward in over {
            loop {
                let rows: Vec<(FactKey, u8, u8)> = air
                    .range((ward, FactKey(u32::MIN))..=(ward, FactKey(u32::MAX)))
                    .map(|((_, key), drift)| (*key, heat_pct(drift.heat), drift.hops))
                    .collect();
                if rows.len() <= AIR_PER_WARD_MAX {
                    break;
                }
                let victim = rows
                    .iter()
                    .min_by(|left, right| {
                        left.1
                            .cmp(&right.1)
                            .then_with(|| right.2.cmp(&left.2))
                            .then_with(|| right.0.cmp(&left.0))
                    })
                    .map(|(key, _, _)| *key);
                match victim {
                    Some(key) => {
                        air.remove(&(ward, key));
                    }
                    None => break,
                }
            }
        }
        true
    }

    /// `marks::sweep`'s self-gate, on the stir grid: `true` at most once per
    /// `1/STIRS_PER_GAME_HOUR` game hours. **Keeps the clock current on the empty
    /// early-out**, so the first fact deposited into a long-running world is not
    /// charged for the whole run.
    pub fn take_stir_beat(&mut self, game_days: f64) -> bool {
        if self.air.is_empty() {
            self.last_sweep_game_days = game_days;
            return false;
        }
        let previous = self.last_sweep_game_days;
        let beats = STIRS_PER_GAME_HOUR * 24.0;
        if previous.is_finite() && (game_days * beats).floor() <= (previous * beats).floor() {
            return false;
        }
        self.last_sweep_game_days = game_days;
        true
    }

    #[doc(hidden)]
    pub fn rewind_sweep_clock(&mut self, game_days: f64) {
        self.last_sweep_game_days = game_days;
    }

    /// Allocates the next `(FactKey, sequence)` pair. The sequence is the garble
    /// seed's first term, so it is monotone and never reused.
    pub(crate) fn next_handles(&mut self) -> (FactKey, i64) {
        let key = FactKey(self.next_key);
        self.next_key = self.next_key.saturating_add(1);
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        (key, sequence)
    }
}

// ---------------------------------------------------------------------------
// The free functions
// ---------------------------------------------------------------------------

/// **`None` means they have never heard of it at all.**
///
/// A stored first-hand override precedes the seeded default, so a claimant keeps
/// the mouth behind them and a re-asked witness keeps their renewed heat.
/// `learn` refuses every arrival to a first-hand holder.
///
/// Always call it fully qualified, `knowledge::holds`, and never `use` it: it is
/// one letter from [`Character::holds`](crate::character::Character::holds) (the
/// hands) and [`Custody::holds`](crate::custody::Custody::holds) (the law).
pub fn holds(world: &World, actor: &ActorId, fact: &FactId) -> Option<Held> {
    let key = world.knowledge.key_of(fact)?;
    holds_key(world, actor, key)
}

/// [`holds`], by dense handle.
pub fn holds_key(world: &World, actor: &ActorId, key: FactKey) -> Option<Held> {
    if !world.knowledge_enabled {
        return None;
    }
    let fact = world.knowledge.fact(key)?;
    world
        .knowledge
        .stored(actor, key)
        .or_else(|| fact.seeded.contains(actor).then(|| Held::seeded(fact)))
}

/// Stored overrides take precedence over seeded defaults, as in `holds_key`.
pub fn holdings_of(world: &World, actor: &ActorId) -> Vec<(FactKey, Held)> {
    if !world.knowledge_enabled {
        return Vec::new();
    }
    let rows = world.knowledge.rows_of(actor);
    world
        .knowledge
        .facts()
        .filter_map(|(key, fact)| {
            let held = rows
                .binary_search_by(|row| row.key.cmp(&key))
                .ok()
                .map(|at| rows[at].held())
                .or_else(|| fact.seeded.contains(actor).then(|| Held::seeded(fact)));
            held.map(|held| (key, held))
        })
        .collect()
}

/// The merge rule, all four rows, in one place — and the store's only writer of a
/// carried holding:
///
/// | arrival | effect |
/// |---|---|
/// | fewer hops than held | **replaces** `view`, `from`, `hops`; heat takes the max → [`Learned::Corrected`] |
/// | equal hops | keeps the held `view`; heat takes the max → `Warmed`, or `Unchanged` if the max did not move a whole percent |
/// | more hops | heat takes the max and nothing else changes → `Warmed` / `Unchanged` |
/// | held at hops 0 | ignored entirely → `Refused`. A witness cannot be talked out of what they saw |
///
/// Nothing held: `Fresh`. Heat comparisons go through [`heat_pct`], so an arrival
/// that is warmer only in the seventh decimal is `Unchanged`. Over
/// [`HOLDINGS_MAX`] it evicts coldest first, then most hops, then highest
/// `FactKey` — a total order, so eviction is reproducible.
///
/// One consequence of that order, stated because a caller counting pickups will
/// meet it: an arrival colder than everything already held at a full store is
/// **its own** eviction victim, so `Fresh` names the merge's decision and not the
/// row's survival. `knowledge::holds` afterwards is the only authority on whether
/// they have it (`a_cold_arrival_at_a_full_store_is_its_own_victim`).
///
/// **Nothing in production calls this in M1.** M2's pickup does. It ships here
/// because a store nobody can write is a store nobody can test, and because the
/// four rows are the definition of [`Held`]'s invariants.
pub fn learn(
    world: &mut World,
    actor: &ActorId,
    key: FactKey,
    telling: Telling,
    game_days: Option<f64>,
) -> Learned {
    if !world.knowledge_enabled || world.knowledge.fact(key).is_none() {
        return Learned::Refused;
    }
    let outcome = merge_telling(world, actor, key, &telling, game_days);
    if world.is_player(actor) {
        record_player_receipt(world, actor, key, &telling, game_days);
    }
    outcome
}

fn merge_telling(
    world: &mut World,
    actor: &ActorId,
    key: FactKey,
    telling: &Telling,
    game_days: Option<f64>,
) -> Learned {
    // An unknown key is nothing to learn — never a silent insert of a row whose
    // fact does not exist, which `holdings_of` would then skip forever.
    if world.knowledge.fact(key).is_none() {
        return Learned::Refused;
    }
    let existing = holds_key(world, actor, key);

    let Some(held) = existing else {
        let fresh = Held::carried(
            telling.hops,
            telling.from.clone(),
            telling.heat,
            game_days,
            telling.view.clone(),
        );
        insert_holding(
            &mut world.knowledge,
            actor,
            Holding::of(key, fresh),
            game_days,
        );
        return Learned::Fresh;
    };

    // Row four, and it wins over the other three: a hops-0 holder was there.
    if held.hops == 0 {
        return Learned::Refused;
    }

    let held_heat = held.heat(game_days);
    let warmer = heat_pct(telling.heat) > heat_pct(held_heat);
    let closer = telling.hops < held.hops;

    let holdings = Arc::make_mut(&mut world.knowledge.holdings);
    let Some(row) = holdings
        .get_mut(actor)
        .and_then(|rows| rows.iter_mut().find(|row| row.key == key))
    else {
        // `holds_key` answered from `seeded`, which the hops-0 arm already
        // refused, so this is unreachable; treat it as nothing to change.
        return Learned::Unchanged;
    };

    // Heat always takes the maximum, and nothing else about the row moves unless
    // the arrival is closer — so `Unchanged` really changes nothing.
    if warmer {
        row.heat_at_learn = telling.heat;
        row.learned_on = game_days;
    }

    if closer {
        row.hops = telling.hops;
        row.from = telling.from.clone();
        row.view = telling.view.clone();
        return Learned::Corrected;
    }

    if warmer {
        Learned::Warmed
    } else {
        Learned::Unchanged
    }
}

/// Insert a fresh row, keeping the vector ascending by key and honouring
/// [`HOLDINGS_MAX`].
///
/// The eviction ranks on the **derived** heat at `game_days`, never on
/// `heat_at_learn`: a row learned hot a game day ago has cooled past one learned
/// lukewarm this minute, and ranking on the stored number would keep six dead
/// rows and throw out the only warm arrival — a carrier who once caught six hot
/// stories could then never take anything cooler than their historical maximum.
fn insert_holding(
    knowledge: &mut Knowledge,
    actor: &ActorId,
    row: Holding,
    game_days: Option<f64>,
) {
    let holdings = Arc::make_mut(&mut knowledge.holdings);
    let rows = holdings.entry(actor.clone()).or_default();
    let at = rows
        .binary_search_by(|existing| existing.key.cmp(&row.key))
        .unwrap_or_else(|position| position);
    rows.insert(at, row);
    if rows.len() > HOLDINGS_MAX {
        // Coldest first, then most hops, then highest key — a total order, so the
        // eviction is reproducible run to run.
        let victim = rows
            .iter()
            .enumerate()
            .min_by(|(_, left), (_, right)| {
                heat_pct(left.heat(game_days))
                    .cmp(&heat_pct(right.heat(game_days)))
                    .then_with(|| right.hops.cmp(&left.hops))
                    .then_with(|| right.key.cmp(&left.key))
            })
            .map(|(index, _)| index);
        if let Some(index) = victim {
            rows.remove(index);
        }
    }
}

/// Drop every fact the world no longer bears out, and every holding of it.
/// Returns what died, for a diagnostic.
///
/// M5 calls it from `pollen::sweep` on every stir beat (half a game hour); in M1
/// only tests do. A dropped fact leaves every sheet on the next turn with no
/// `forget`, no LLM cooperation and no drift.
pub fn invalidate_stale(world: &mut World) -> Vec<FactId> {
    let doomed: Vec<FactKey> = {
        let reading: &World = world;
        reading
            .knowledge
            .facts()
            .filter(|(_, fact)| !fact.source().still_true(reading))
            .map(|(key, _)| key)
            .collect()
    };
    let mut dead = Vec::new();
    for key in doomed {
        if let Some(fact) = world.knowledge.invalidate(key) {
            dead.push(fact.id);
        }
    }
    dead
}

/// A word warm enough to repeat is warm enough to act on. The effective
/// subject decides whom it affects: a wrong name can close the wrong counter.
/// Lowest `(hops, FactKey)` wins. A caller without a clock argument still uses
/// the world's current clock, so a cooled word cannot become a permanent ban.
pub fn holds_about(
    world: &World,
    holder: &ActorId,
    about: &ActorId,
    topic: Option<Topic>,
    game_days: Option<f64>,
) -> Option<(FactKey, Held)> {
    if !world.knowledge_enabled {
        return None;
    }
    let game_days = game_days.or_else(|| world.current_time.map(|time| time.game_days()));
    holdings_of(world, holder)
        .into_iter()
        .filter(|(key, held)| {
            world.knowledge.fact(*key).is_some_and(|fact| {
                topic.is_none_or(|topic| fact.topic == topic)
                    && effective_is_about(fact, held, about)
                    && volunteers(world, fact, holder, held, game_days)
            })
        })
        .min_by_key(|(key, held)| (held.hops, *key))
}

/// Whether `holder` was told anything bearing on `about` since `since`, which
/// makes a word they put to the ward against `about` hearsay (M7). Read only
/// off what the sim records, never off the model's words, and any of these
/// counts:
///
/// - their occasion's `from` is another mouth: an assertion made to them,
///   whatever it named, since an occasion keeps only one placeable name and a
///   description names nobody;
/// - a hops-0 holding with a `from` that is another mouth: a claim they coined
///   on somebody's say-so, whatever it is about;
/// - a holding about `about` at hops 1 or more, warm or cold;
/// - a ward word about `about` raised by somebody else, whether or not it is
///   still on the ward.
///
/// Another mouth is anybody but `holder` and `about`: their own ward words,
/// what they saw with no teller, authored seeds and the accused's own words
/// count neither way, and a first-hand holding never cancels a telling. A
/// record with no date, or a `since` of `None` (no clock), always counts.
/// Speech they only overheard, an assertion the occasion gate refused, and an
/// occasion overwritten before the prompt was built leave no record, so they
/// cannot count.
pub fn told_lately_about(
    world: &World,
    holder: &ActorId,
    about: &ActorId,
    since: Option<f64>,
) -> bool {
    if !world.knowledge_enabled {
        return false;
    }
    let fresh = |on: Option<f64>| match (on, since) {
        (Some(on), Some(since)) => on >= since,
        _ => true,
    };
    let other = |who: &ActorId| who != holder && who != about;
    world.knowledge.occasion(holder).is_some_and(|occasion| {
        occasion.from.as_ref().is_some_and(other) && fresh(Some(occasion.at_game_days))
    }) || holdings_of(world, holder).into_iter().any(|(key, held)| {
        fresh(held.learned_on)
            && world.knowledge.fact(key).is_some_and(|fact| {
                (held.hops == 0 && held.from.as_ref().is_some_and(other))
                    || (effective_is_about(fact, &held, about)
                        && (held.hops >= 1 || mint::ward_word_raised_by_other(&fact.id, holder)))
            })
    })
}

fn effective_is_about(fact: &Fact, held: &Held, who: &ActorId) -> bool {
    held.view
        .subject
        .as_ref()
        .map_or_else(|| fact.subject.contains(who), |subject| subject == who)
}

/// Both people are within the authored idle leash of this householder's door.
/// An inbox line is a knock and always opens it. The engine calls this only
/// for the stage's idle lane, independently of the novelty cost knob.
pub fn door_is_shut(world: &World, householder: &ActorId, caller: &ActorId) -> bool {
    if !world.knowledge_enabled {
        return false;
    }
    let Some(resident) = world.characters.get(householder) else {
        return false;
    };
    if !resident.inbox().is_empty() {
        return false;
    }
    let Some(door) = world.places.home_of(householder).map(|entry| entry.point) else {
        return false;
    };
    let Some(visitor) = world.characters.get(caller) else {
        return false;
    };
    resident.position_m().distance(door) <= DOOR_SHUT_REACH_M
        && visitor.position_m().distance(door) <= DOOR_SHUT_REACH_M
        && crate::knowledge::holds_about(world, householder, caller, None, None).is_some()
}

/// One law officer per game day may raise a word on a warm, wrong-name telling.
/// The notice is explicitly hearsay, summonable and settleable by the law's
/// existing path. Calls `Notices::raise_hearsay` directly: going through the
/// `raise_notice` action would mint a second fact, then garble and raise again
/// forever. This pass never mints or emits an event that could arm that loop.
pub fn raise_hearsay_words(world: &mut World, game_days: f64) -> Vec<String> {
    if !world.knowledge_enabled
        || world.knowledge.is_empty()
        || !world.knowledge.take_hearsay_beat(game_days)
    {
        return Vec::new();
    }
    let candidate = world
        .characters
        .iter()
        .filter(|(id, character)| {
            world.is_present(id)
                && character.control().is_llm()
                && crate::notices::is_law(character)
        })
        .flat_map(|(officer, _)| {
            holdings_of(world, officer)
                .into_iter()
                .map(move |(key, held)| (officer.clone(), key, held))
        })
        .filter(|(_, _, held)| held.hops >= 1 && held.view.subject.is_some())
        .filter(|(officer, key, held)| {
            world.knowledge.fact(*key).is_some_and(|fact| {
                fact.topic == Topic::Law
                    && held.view.subject.as_ref().is_some_and(|subject| {
                        world.is_present(subject)
                            && subject != officer
                            && !fact.subject.contains(subject)
                            && !world
                                .knowledge
                                .hearsay_raised
                                .contains(&(*key, subject.clone()))
                    })
                    && volunteers(world, fact, officer, held, Some(game_days))
            })
        })
        .min_by(|(lo, lk, lh), (ro, rk, rh)| (lh.hops, lo, lk).cmp(&(rh.hops, ro, rk)));
    let Some((officer, key, held)) = candidate else {
        return Vec::new();
    };
    let subject = held
        .view
        .subject
        .as_ref()
        .expect("candidate has a wrong name")
        .clone();
    let Some(deed) = render_plain(world, &officer, key, &held, Some(game_days)) else {
        return Vec::new();
    };
    let about = if world.characters[&officer].knows().contains(&subject) {
        world.characters[&subject].name().to_string()
    } else {
        "a stranger".to_string()
    };
    let since = when_phrase(
        world
            .knowledge
            .fact(key)
            .and_then(|fact| fact.day)
            .map(|day| day.saturating_add(i64::from(held.view.day_offset)) as f64),
        Some(game_days),
    );
    if world
        .notices
        .raise_hearsay(
            about,
            deed,
            None,
            Some(since),
            Some(game_days),
            officer.clone(),
            Some(subject.clone()),
            None,
            None,
        )
        .is_none()
    {
        return Vec::new();
    }
    world
        .knowledge
        .hearsay_raised
        .insert((key, subject.clone()));
    vec![format!(
        "[knowledge] {officer} raises a hearsay word against {subject} on something they were told"
    )]
}

/// Whether this person can ever carry this fact as news: the subject cannot —
/// they hold it at hops 0 because they were there, or not at all.
///
/// A **rule and not a number**, so it sits outside the salience product and
/// neither measurement lever (`--pollen-flat`, `--pollen-no-salience`) can remove
/// it. M2's `pickup_chance` returns 0.0 on it; [`volunteers`] returns false on it;
/// M3's `hop_on_stage` skips a listener on it.
pub(crate) fn may_carry(fact: &Fact, who: &ActorId) -> bool {
    !fact.subject.contains(who)
}

/// Whether this holding is warm enough to be said unasked — and therefore whether
/// it may take a heat seat on the sheet, and which register it renders in.
///
/// `heat × salience`, exactly the product that drives pickup in M2, so a person
/// repeats a thing on the same terms they caught it. Never for the subject
/// ([`may_carry`]), and **never for a standing fact** (`!fact.decays`): authored
/// truth is answerable through relevance, never volunteered — with the M2 model
/// as first written a `decays: false` holder sat at heat 1.0 forever and deposited
/// on every poll, which is the opposite of "travels almost nowhere".
///
/// One function, one home, three callers by M3 (Layer 1's deposit, Layer 2's
/// carrier test, [`render_line`]'s cold row). The salience factor is the whole
/// table through [`salience::salience_for`] — the ear, the craft rows, `no_trade`,
/// `household` and the `--pollen-no-salience` lever — so a person's own reason for
/// repeating a thing is the same number that decides who catches it from them.
pub(crate) fn volunteers(
    world: &World,
    fact: &Fact,
    holder: &ActorId,
    held: &Held,
    game_days: Option<f64>,
) -> bool {
    if !fact.decays || !may_carry(fact, holder) {
        return false;
    }
    volunteers_with(
        fact,
        holder,
        held.heat(game_days),
        salience::salience_for(world, fact, holder),
    )
}

/// The deposit gate itself — `heat × salience > VOLUNTEER_HEAT`, behind the two
/// rules — on inputs the caller already has. [`volunteers`] is this with the
/// salience looked up per call; `pollen::poll_person` resolves its listener once
/// per poll and hands the salience in, so the gate has **one** expression and
/// two ways of reaching it, never two expressions.
pub(crate) fn volunteers_with(fact: &Fact, holder: &ActorId, heat: f32, salience: f64) -> bool {
    if !fact.decays || !may_carry(fact, holder) {
        return false;
    }
    f64::from(heat) * salience > f64::from(VOLUNTEER_HEAT)
}

/// The relevance limb of sheet selection, on its own: the facts whose id segments,
/// subject name or place label appear in `since` or `recent`, in ascending
/// [`FactKey`], with the self-subject filter already applied.
///
/// **The** definition — the sheet calls it, and (M4) the re-heat calls it with the
/// same two vectors, so the thing that gets warmed is exactly the thing that got
/// seated. Two implementations of "relevant" would drift.
///
/// "The hottest thing this actor carries" is a gossip rule and the wrong rule for
/// an interrogation: ask about the bale while the ward is loud about an arrest and
/// the one fact you came for is off the sheet.
#[cfg(test)]
pub(crate) fn relevance_seated(
    world: &World,
    actor: &Character,
    since: &[&str],
    recent: &[&str],
) -> Vec<FactKey> {
    relevance_seated_with_present(world, actor, since, recent, &[])
}

/// Presence is relevance too: a fourth-hand story about the person in front of
/// you keeps its ordinary hedge. No greeting prose or extra neighbour scan.
pub(crate) fn relevance_seated_with_present(
    world: &World,
    actor: &Character,
    since: &[&str],
    recent: &[&str],
    present: &[ActorId],
) -> Vec<FactKey> {
    if !world.knowledge_enabled {
        return Vec::new();
    }
    let reader = actor.id();
    let haystack: String = since
        .iter()
        .chain(recent.iter())
        .map(|line| line.to_lowercase())
        .collect::<Vec<_>>()
        .join("\n");

    let mut seated = Vec::new();
    for (key, held) in holdings_of(world, reader) {
        let Some(fact) = world.knowledge.fact(key) else {
            continue;
        };
        // The self-subject filter, before relevance and before heat. A subject who
        // *does* hold an `own` line keeps it: if they hold it, they hold their own
        // line or nothing.
        if (fact.is_about(reader) || effective_is_about(fact, &held, reader))
            && !fact.own.contains_key(reader)
        {
            continue;
        }
        if present
            .iter()
            .any(|who| effective_is_about(fact, &held, who))
            || relevance_tokens(world, fact)
                .iter()
                .any(|token| haystack.contains(token.as_str()))
        {
            seated.push((held.hops, key));
        }
    }
    seated.sort_unstable();
    seated.into_iter().map(|(_, key)| key).collect()
}

/// The words an asker will use for this fact: its id's own segments, its
/// subjects' names, and its place's label.
///
/// The id's dot-separated segments are the load-bearing half — `ashe.salt.short`
/// answers "who holds the salt contract now?", which is the adjacent-ask dead end
/// M0 measured, moved from prose into selection. Always the **canonical**
/// `fact.subject`, never a garbled view: matching on a swapped subject would seat
/// the wrong fact.
fn relevance_tokens(world: &World, fact: &Fact) -> Vec<String> {
    let mut tokens = Vec::new();
    for segment in fact.id.as_str().split('.') {
        if segment.chars().count() >= 4 {
            tokens.push(segment.to_lowercase());
        }
    }
    for subject in &fact.subject {
        // `get`, never `[]`: `FactCatalog::seed` drops ids this world lacks, and
        // an index would panic on a quest pack naming somebody absent.
        if let Some(character) = world.characters.get(subject) {
            for word in character.name().split_whitespace() {
                if word.chars().count() >= 4 {
                    tokens.push(word.to_lowercase());
                }
            }
        }
    }
    if let Some(label) = fact
        .place
        .and_then(|place| world.area_map.label_of_key(place))
    {
        for word in label.split_whitespace() {
            // The length rule drops "The" without a stop list.
            if word.chars().count() >= 5 {
                tokens.push(word.to_lowercase());
            }
        }
    }
    tokens
}

/// Which rung of the frozen ladder a telling sits on. Seven per band, all
/// measured (`m0_evidence/strings_draft.toml`); M3 adds none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rung {
    Own,
    Cold,
    Hops0,
    Hops1,
    Hops2,
    Hops3,
    Hops4,
}

/// The one precedence rule for the whole feature.
///
/// The own line wins whatever the heat — a cold subject-witness rendered in the
/// `cold` register would be told `said` about themselves — and that is the one
/// departure from the measured rig, which checked cold first even over
/// `hops0_own`. After it, cold beats every hop count including 0: a hops-0 holder
/// of a decaying fact does go cold, and the measured rig rendered them faded.
///
/// `band` is deliberately not an input: the precedence rule is the same in every
/// column, and the band only chooses which of the three strings a rung renders.
pub(crate) fn rung_for(hops: u8, cold: bool, has_own: bool) -> Rung {
    if has_own {
        return Rung::Own;
    }
    if cold {
        return Rung::Cold;
    }
    match hops {
        0 => Rung::Hops0,
        1 => Rung::Hops1,
        2 => Rung::Hops2,
        3 => Rung::Hops3,
        _ => Rung::Hops4,
    }
}

/// The 21-cell lookup, by key name. **No band-shift**: `top`/hops 2 is
/// `know_hedge_top_hops2` ("They say:"), never `default`/hops 1 — a band-shifted
/// layout would put a one-remove claim in front of a top-band telling at four
/// removes, which is a provenance lie the prompt itself would be making.
pub(crate) fn hedge_of(strings: &PromptStrings, band: HedgeBand, rung: Rung) -> &str {
    match (band, rung) {
        (HedgeBand::Default, Rung::Own) => &strings.know_hedge_default_hops0_own,
        (HedgeBand::Default, Rung::Hops0) => &strings.know_hedge_default_hops0,
        (HedgeBand::Default, Rung::Hops1) => &strings.know_hedge_default_hops1,
        (HedgeBand::Default, Rung::Hops2) => &strings.know_hedge_default_hops2,
        (HedgeBand::Default, Rung::Hops3) => &strings.know_hedge_default_hops3,
        (HedgeBand::Default, Rung::Hops4) => &strings.know_hedge_default_hops4,
        (HedgeBand::Default, Rung::Cold) => &strings.know_hedge_default_cold,
        (HedgeBand::Top, Rung::Own) => &strings.know_hedge_top_hops0_own,
        (HedgeBand::Top, Rung::Hops0) => &strings.know_hedge_top_hops0,
        (HedgeBand::Top, Rung::Hops1) => &strings.know_hedge_top_hops1,
        (HedgeBand::Top, Rung::Hops2) => &strings.know_hedge_top_hops2,
        (HedgeBand::Top, Rung::Hops3) => &strings.know_hedge_top_hops3,
        (HedgeBand::Top, Rung::Hops4) => &strings.know_hedge_top_hops4,
        (HedgeBand::Top, Rung::Cold) => &strings.know_hedge_top_cold,
        (HedgeBand::Low, Rung::Own) => &strings.know_hedge_low_hops0_own,
        (HedgeBand::Low, Rung::Hops0) => &strings.know_hedge_low_hops0,
        (HedgeBand::Low, Rung::Hops1) => &strings.know_hedge_low_hops1,
        (HedgeBand::Low, Rung::Hops2) => &strings.know_hedge_low_hops2,
        (HedgeBand::Low, Rung::Hops3) => &strings.know_hedge_low_hops3,
        (HedgeBand::Low, Rung::Hops4) => &strings.know_hedge_low_hops4,
        (HedgeBand::Low, Rung::Cold) => &strings.know_hedge_low_cold,
    }
}

/// Two to seven, in words. A digit never reaches a sheet: a number in front of a
/// model is a number it says back.
const DAYS_IN_WORDS: [&str; 6] = ["two", "three", "four", "five", "six", "seven"];

/// Turn one holding into the sentence **this reader** would say.
///
/// The only place in the crate that turns a fact into words, which is what makes
/// the unknown-people rule a property of the type rather than a promise: there is
/// no baked name to leak, garbling has something to move, and the role hint
/// answers the real bite of the rule (no NPC ever learns a name at runtime, so
/// without it essentially every third-party subject would render as one
/// undifferentiated stranger).
///
/// `None` when the fact is about the reader and they have no `own` line — nobody
/// is told about themselves in the third person.
pub fn render_line(
    world: &World,
    reader: &ActorId,
    key: FactKey,
    held: &Held,
    strings: &PromptStrings,
    game_days: Option<f64>,
) -> Option<String> {
    let fact = world.knowledge.fact(key)?;
    // The **fact's** band, never the reader's affinity: a topic is a property of
    // the proposition.
    let band = world.salience.hedge_band(fact.topic);
    let has_own = fact.own.contains_key(reader);
    let cold = !volunteers(world, fact, reader, held, game_days);
    let rung = rung_for(held.hops, cold, has_own);

    // The effective subject: this reader's version if a hop moved it, else the
    // fact's own. Resolved before the self test, because a swapped subject that
    // lands on the reader would otherwise render their own name to them in the
    // third person. M3's `view_for` must never pick the holder; this is the
    // renderer's own guard, so the rule does not depend on it.
    let effective_subject = held.view.subject.as_ref().or_else(|| fact.subject.first());

    let template = if rung == Rung::Own {
        // `own` keys are validated as a subset of `seeded` and `holds` answers
        // `seeded` first, so an `own` holder is always hops 0. The own template
        // renders alone inside `*_hops0_own`'s `%s`, with no other wrapper: a
        // narrator in front of a witness's own first-person words swaps person
        // mid-sentence, and that wrapper was rejected in all three M0 variants.
        fact.own.get(reader)?.clone()
    } else if fact.is_about(reader) || effective_subject == Some(reader) {
        return None;
    } else {
        fact.said.clone()
    };

    let subject_word = effective_subject.map(|who| person_word(world, reader, who, strings));
    let place_word = held
        .view
        .place
        .or(fact.place)
        .and_then(|place| world.area_map.label_of_key(place).map(str::to_string))
        .unwrap_or_else(|| strings.place_unknown.clone());
    let day_word = day_word(world, fact, held, strings);

    let sentence = substitute(&template, subject_word.as_deref(), &place_word, &day_word);

    // The rung is substituted last and exactly once, which is why the loader
    // refuses a template naming `%s`.
    let mut line = hedge_of(strings, band, rung).replacen("%s", &sentence, 1);

    // The immediate mouth — "who told you that?" answered off the sheet instead
    // of invented. Suppressed on the top band's one-remove rung ("Flatly, as a
    // thing that happened"), where citing a source is the one thing the rung
    // means not to do. The default and low one-remove rungs already say the
    // teller was there and this names them; every deeper rung says the *origin*
    // is unknown, which is a different claim and does not contradict knowing who
    // spoke to you. A `Cold` bullet keeps the clause on purpose: a name is the
    // last thing to go, and off a dead story it is the only lead the asker gets.
    if held.hops > 0
        && !(band == HedgeBand::Top && rung == Rung::Hops1)
        && let Some(teller) = held.from.as_ref()
    {
        line.push_str(&strings.known_from.replacen(
            "%s",
            &person_word(world, reader, teller, strings),
            1,
        ));
    }
    Some(line)
}

/// Walk `Held::from` back, newest mouth first, and stop honestly.
///
/// A **reconstruction**, not a log: nothing about a link is stored beyond
/// `(from, hops)`, and [`garble::view_for`] recomputes what that link had from the
/// fact's own sequence. That is what makes "who told you that?" answerable for the
/// player, for a sergeant and for a test, and it is why garbling had to be a pure
/// function of the seed.
///
/// The reader is not in the list; these are the mouths behind them. The walk ends
/// at a first-hand holder (`from: None`), at a mouth that no longer holds it —
/// evicted or invalidated, so the chain is *genuinely* broken there and saying so
/// beats guessing — at a repeat, and at [`CHAIN_MAX_LINKS`], which is what keeps a
/// merge bug that points two holdings at each other from becoming an infinite
/// loop inside a prompt render.
///
/// `Drift::via` is deliberately not read here. A pickup records the air's `via`
/// as its own `from` at the moment it picks up (`pollen::poll_person`), so the
/// store already holds the chain; reading a ward's *current* `via` during a walk
/// would answer with whoever last deposited, who is not who told this person.
pub fn chain(world: &World, actor: &ActorId, key: FactKey) -> Vec<ActorId> {
    let mut links: Vec<ActorId> = Vec::new();
    let mut here = actor.clone();
    while links.len() < CHAIN_MAX_LINKS {
        let Some(held) = holds_key(world, &here, key) else {
            break;
        };
        let Some(teller) = held.from else { break };
        if teller == *actor || links.contains(&teller) {
            break;
        }
        links.push(teller.clone());
        here = teller;
    }
    links
}

/// The one way an [`ActorId`] becomes a word on a sheet.
///
/// The observer-aware ladder, and the whole of the unknown-people rule: their own
/// name, the real name if the reader has been told it, else the trade-and-ward
/// role, else the nameless fallback. M3's `known_from` and M4's journal resolve a
/// teller through this same function; nothing else may turn an id into a word.
pub(crate) fn person_word(
    world: &World,
    reader: &ActorId,
    who: &ActorId,
    strings: &PromptStrings,
) -> String {
    person_word_with(
        world,
        reader,
        who,
        &strings.unknown_person_role,
        &strings.unknown_person_name,
    )
}

fn person_word_with(
    world: &World,
    reader: &ActorId,
    who: &ActorId,
    unknown_role: &str,
    unknown_name: &str,
) -> String {
    let subject = world.characters.get(who);
    let told = who == reader
        || world
            .characters
            .get(reader)
            .is_some_and(|character| character.knows().contains(who));
    if let Some(character) = subject.filter(|_| told) {
        return character.name().to_string();
    }
    if let Some((profile, display)) = subject.and_then(Character::lore).and_then(|profile| {
        profile
            .occupation_display
            .as_deref()
            .map(|display| (profile, display))
    }) {
        let trade = lower_first(display);
        let role = unknown_role.replacen("%s", &trade, 1).replacen(
            "%s",
            &crate::prompt::ward_label(profile.planning_ward),
            1,
        );
        // Five of the 65 occupation displays begin with a vowel ("Anchoress",
        // "Instrument maker", "Executioner", "Animal worker", "Entertainer"), so
        // "a anchoress" would otherwise reach a sheet.
        return match role.strip_prefix("a ") {
            Some(rest) if starts_with_vowel(&trade) => format!("an {rest}"),
            _ => role,
        };
    }
    // No profile, no `occupation_display` (the no-trade quarter), or an actor this
    // world does not have.
    unknown_name.to_string()
}

/// Only the first character lowered — all 65 occupation displays in
/// `lore/core_lore/occupations.json` are common-noun phrases, so this is
/// mechanical case-folding and not prose.
fn lower_first(display: &str) -> String {
    let mut characters = display.chars();
    match characters.next() {
        Some(first) => first.to_lowercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

fn starts_with_vowel(word: &str) -> bool {
    matches!(
        word.chars().next(),
        Some('a') | Some('e') | Some('i') | Some('o') | Some('u')
    )
}

/// `{day}`, relative to the world clock and never as a raw number.
///
/// `day_long_ago` covers the clock-less case (every golden fixture, every hermetic
/// world), the undated fact and eight days and beyond; a future-dated delta clamps
/// to `day_today`. Saturating arithmetic, because `day` is authored data reachable
/// from a `--facts` pack and an absurd value must render a phrase, never panic a
/// sheet.
fn day_word(world: &World, fact: &Fact, held: &Held, strings: &PromptStrings) -> String {
    match (world.current_time, fact.day) {
        (Some(now), Some(day)) => match now
            .day
            .saturating_sub(day.saturating_add(i64::from(held.view.day_offset)))
        {
            days if days <= 0 => strings.day_today.clone(),
            1 => strings.day_yesterday.clone(),
            days @ 2..=7 => {
                strings
                    .day_days_past
                    .replacen("%s", DAYS_IN_WORDS[(days - 2) as usize], 1)
            }
            _ => strings.day_long_ago.clone(),
        },
        _ => strings.day_long_ago.clone(),
    }
}

fn substitute(template: &str, subject: Option<&str>, place: &str, day: &str) -> String {
    let sentence = subject.map_or_else(
        || template.to_string(),
        |word| template.replace("{subject}", word),
    );
    // Area labels are locative phrases ("In …", "Next to …"). A template's
    // leading "at" must not produce "at In" or "at Next to". Keep labels and
    // measured hedges intact; only compose the two fragments grammatically.
    let lowered = lower_first(place);
    let has_preposition = [
        "in ", "inside ", "at ", "next to ", "near ", "on ", "beside ", "outside ",
    ]
    .iter()
    .any(|prefix| lowered.starts_with(prefix));
    let sentence = if has_preposition {
        sentence
            .replace("at {place}", &lowered)
            .replace("At {place}", place)
    } else {
        sentence
    };
    sentence.replace("{place}", place).replace("{day}", day)
}

/// The same observer-aware substitution as the sheet, without its hedge wrapper.
/// A receipt holds this sentence even when the carrier row is evicted.
pub fn render_plain(
    world: &World,
    reader: &ActorId,
    key: FactKey,
    held: &Held,
    game_days: Option<f64>,
) -> Option<String> {
    render_dated(world, reader, key, held, |named| {
        when_phrase(named.map(|day| day as f64), game_days)
    })
}

/// [`render_plain`] with `{day}` left to the caller, who is handed the day
/// this version names when the fact carries one.
fn render_dated(
    world: &World,
    reader: &ActorId,
    key: FactKey,
    held: &Held,
    day: impl FnOnce(Option<i64>) -> String,
) -> Option<String> {
    if !world.knowledge_enabled {
        return None;
    }
    let fact = world.knowledge.fact(key)?;
    let effective = held.view.subject.as_ref().or_else(|| fact.subject.first());
    let template = if let Some(own) = fact.own.get(reader) {
        own.as_str()
    } else if fact.is_about(reader) || effective == Some(reader) {
        return None;
    } else {
        &fact.said
    };
    let subject = effective.map(|who| {
        person_word_with(
            world,
            reader,
            who,
            "a %s of %s (you don't know their name)",
            "a stranger",
        )
    });
    let place = held
        .view
        .place
        .or(fact.place)
        .and_then(|p| world.area_map.label_of_key(p))
        .unwrap_or("somewhere in the city");
    let day = day(fact
        .day
        .map(|d| d.saturating_add(i64::from(held.view.day_offset))));
    Some(substitute(template, subject.as_deref(), place, &day))
}

/// The calendar age, in words; an undated receipt makes no claim about a day.
pub fn when_phrase(at: Option<f64>, now: Option<f64>) -> String {
    match (at, now) {
        (Some(at), Some(now)) => match (now.floor() as i64).saturating_sub(at.floor() as i64) {
            d if d <= 0 => "today".into(),
            1 => "yesterday".into(),
            d if d <= WHEN_DAYS_MAX => format!(
                "{} days past",
                ["two", "three", "four", "five", "six", "seven"][(d - 2) as usize]
            ),
            _ => "a long while back".into(),
        },
        _ => "at some point".into(),
    }
}

fn record_player_receipt(
    world: &mut World,
    player: &ActorId,
    key: FactKey,
    telling: &Telling,
    game_days: Option<f64>,
) {
    record_player_receipt_inner(world, player, key, telling, game_days, false);
}

/// Only the fixed player-deed mint calls this. It records "You chalked …" in
/// the journal without giving a self-subject fact a sheet or deposit exception.
pub(super) fn record_player_deed(
    world: &mut World,
    player: &ActorId,
    key: FactKey,
    game_days: Option<f64>,
) {
    record_player_receipt_inner(
        world,
        player,
        key,
        &Telling {
            hops: 0,
            from: None,
            heat: 1.0,
            view: FactView::default(),
        },
        game_days,
        true,
    );
}

fn record_player_receipt_inner(
    world: &mut World,
    player: &ActorId,
    key: FactKey,
    telling: &Telling,
    game_days: Option<f64>,
    own_deed: bool,
) {
    let Some(fact) = world.knowledge.fact(key) else {
        return;
    };
    // The self-subject rule still holds on the player's side (M5 owns the
    // deliberate STRANGER exception). A refused self-subject arrival is no receipt.
    if !own_deed && !may_carry(fact, player) && !fact.own.contains_key(player) {
        return;
    }
    let id = fact.id.clone();
    let place = world
        .characters
        .get(player)
        .and_then(|c| mint::area_key_at(world, c.position_m()));
    let ward = world
        .characters
        .get(player)
        .and_then(|c| world.ward_at(c.position_m()));
    // Fresh can be its own eviction victim. It was still heard, and that
    // sentence must survive even when the merge could not keep its holding.
    let held = holds_key(world, player, key).unwrap_or_else(|| {
        Held::carried(
            telling.hops,
            telling.from.clone(),
            telling.heat,
            game_days,
            telling.view.clone(),
        )
    });
    let word = if own_deed {
        Some(substitute(
            &fact.said,
            Some("You"),
            fact.place
                .and_then(|p| world.area_map.label_of_key(p))
                .unwrap_or("somewhere in the city"),
            &when_phrase(fact.day.map(|day| day as f64), game_days),
        ))
    } else {
        render_plain(world, player, key, &held, game_days)
    };
    let Some(word) = word else {
        return;
    };
    let bit = ward.map_or(0, |ward| {
        1u8 << PlanningWard::ALL
            .iter()
            .position(|w| *w == ward)
            .unwrap_or(0)
    });
    let entry = world
        .knowledge
        .player_learned
        .entry(id)
        .or_insert_with(|| LearnedHow {
            word: word.clone(),
            at: game_days,
            place,
            from: held.from.clone(),
            hops: held.hops,
            tellings: 0,
            wards: 0,
            accounts: Vec::new(),
            wards_seen: 0,
            mouths_seen: BTreeSet::new(),
            unattributed_seen: false,
        });
    let before = entry.clone();
    // Count who arrived, not the closer stored teller retained by the merge.
    // An unattributed witnessing/air arrival is one receipt, never a new mouth
    // on every stir. A -> B -> A is two mouths, including across ward moves.
    match telling.from.as_ref() {
        Some(mouth) if entry.mouths_seen.len() < PLAYER_RECEIPTS_MAX => {
            entry.mouths_seen.insert(mouth.clone());
        }
        None => entry.unattributed_seen = true,
        _ => {}
    }
    entry.tellings = (entry.mouths_seen.len() + usize::from(entry.unattributed_seen)) as u16;
    entry.wards_seen |= bit;
    entry.wards = entry.wards_seen.count_ones() as u8;
    if held.hops < entry.hops {
        entry.hops = held.hops;
        entry.from = held.from;
        entry.at = game_days;
        entry.place = place;
        entry.word = word;
    }
    if *entry != before {
        world.knowledge.bump_receipts_revision();
    }
    while world.knowledge.player_learned.len() > PLAYER_RECEIPTS_MAX {
        // A receipt somebody gave an account on is kept for good, so only the
        // others can make room, and when there are none the log stays over.
        let victim = world
            .knowledge
            .player_learned
            .iter()
            .filter(|(_, receipt)| receipt.accounts.is_empty())
            .min_by(|(li, l), (ri, r)| {
                l.at.unwrap_or(f64::NEG_INFINITY)
                    .total_cmp(&r.at.unwrap_or(f64::NEG_INFINITY))
                    .then_with(|| li.cmp(ri))
            })
            .map(|(id, _)| id.clone());
        let Some(id) = victim else { break };
        world.knowledge.player_learned.remove(&id);
    }
}

/// The player, when `speaker` is somebody else standing within earshot of
/// them, with no floor or shut door between. An account is given to the
/// player's face, so everything that offers or records one asks this first.
pub(crate) fn player_in_earshot<'a>(world: &'a World, speaker: &ActorId) -> Option<&'a ActorId> {
    let player = world.player_id().filter(|player| *player != speaker)?;
    if !world.is_present(speaker) || !world.is_present(player) {
        return None;
    }
    let (said, heard) = (
        world.characters[speaker].position_m(),
        world.characters[player].position_m(),
    );
    (said.distance(heard) <= crate::HEARING_RADIUS_M && world.hears_between(said, heard))
        .then_some(player)
}

/// Put what `speaker` holds of a fact on the player's record, as their account
/// of it. Returns their version in words.
///
/// The single writer of an [`Account`]: the `recount` verb an asked person
/// answers with and the player's ask control both end here, so a question put
/// by typing, by voice or by the control records the same thing. What is
/// recorded is the speaker's own holding, so nobody can be made to recount
/// what they do not hold, and no model's wording is part of it.
///
/// The player learns the fact by the ordinary path, one remove beyond the
/// speaker, which is what writes the receipt and the journal. `origin` is read
/// off the speaker's holding alone and no chain is walked: they vouch for
/// themselves when they were there, for whoever told them at one remove, and
/// for nobody beyond that.
///
/// The player may be the speaker too, of what they saw themselves (a watch
/// held, [`crate::things`]): there is nobody to be in earshot of, and they
/// learn it as a witness does, from nobody, so their account rests on their
/// own eyes. This is still the only writer of an [`Account`].
///
/// A refusal records nothing.
pub fn recount(world: &mut World, speaker: &ActorId, key: FactKey) -> Result<String, &'static str> {
    let (Some(held), Some(fact)) = (holds_key(world, speaker, key), world.knowledge.fact(key))
    else {
        return Err("you have nothing to recount about that");
    };
    let id = fact.id.clone();
    let own = world.is_player(speaker);
    let player = if own {
        speaker.clone()
    } else {
        let Some(player) = player_in_earshot(world, speaker).cloned() else {
            return Err("there is nobody within earshot to give your account to");
        };
        player
    };
    let days = world.current_time.map(|time| time.game_days());
    // The speaker's version, in the words the player would read it in, with
    // the day it names as a date. A day counted back from the telling is read
    // on the record days later, beside accounts taken on other days, where two
    // that agree would differ and two that differ could match. None when the
    // fact is about the player, who is never told about themselves.
    let word = render_dated(world, &player, key, &held, |named| match named {
        Some(day) => format!("on day {day}"),
        None => when_phrase(None, None),
    });
    let Some(word) = word else {
        return Err("there is no account to give of that");
    };
    if let Some(receipt) = world.knowledge.player_learned.get(&id)
        && receipt.accounts.len() >= PLAYER_RECEIPTS_MAX
        && !receipt.accounts.iter().any(|a| a.speaker == *speaker)
    {
        return Err("your notes on this matter are full");
    }

    let telling = if own {
        Telling {
            hops: 0,
            from: None,
            heat: 1.0,
            view: held.view.clone(),
        }
    } else {
        Telling {
            hops: held.hops.saturating_add(1),
            from: Some(speaker.clone()),
            heat: held.heat(days) * HOP_LOSS,
            view: held.view.clone(),
        }
    };
    learn(world, &player, key, telling, days);
    let account = Account {
        speaker: speaker.clone(),
        origin: match held.hops {
            0 => Some(speaker.clone()),
            1 => held.from,
            _ => None,
        },
        view: held.view,
        word: word.clone(),
        told: world.current_time,
        place: world
            .characters
            .get(&player)
            .and_then(|c| mint::area_key_at(world, c.position_m())),
    };
    // `learn` wrote the receipt in every case play reaches. Otherwise the log
    // declined the entry, and the player has only learned what they were told.
    let Some(receipt) = world.knowledge.player_learned.get_mut(&id) else {
        return Err("there is no account to give of that");
    };
    match receipt
        .accounts
        .iter_mut()
        .find(|existing| existing.speaker == account.speaker)
    {
        Some(existing) => *existing = account,
        None => receipt.accounts.push(account),
    }
    Ok(word)
}

/// Being asked brings back a cold telling at one absolute heat. Standing
/// knowledge has no deposit path, so an ask puts just that ward's air in motion.
pub fn reheat(world: &mut World, actor: &ActorId, key: FactKey, game_days: Option<f64>) {
    if !world.knowledge_enabled {
        return;
    }
    let Some(held) = holds_key(world, actor, key) else {
        return;
    };
    let Some(fact) = world.knowledge.fact(key) else {
        return;
    };
    if !fact.decays {
        if let (Some(position), Some(now)) = (
            world.characters.get(actor).map(Character::position_m),
            game_days,
        ) && let Some(ward) = world.ward_at(position)
            && world
                .knowledge
                .drift(ward, key)
                .is_none_or(|air| heat_pct(air.heat) < heat_pct(REHEAT_TO))
        {
            world.knowledge.stir_up(ward, key, REHEAT_TO, now);
        }
        return;
    }
    if held.heat(game_days) < REHEAT_TO {
        world
            .knowledge
            .set_heat_at(actor, key, REHEAT_TO, game_days);
    }
}

/// The live stake the player caused. This Vec is also the future quest clock
/// slot; no quest state or invented deadline belongs in the journal itself.
pub fn standing_lines(world: &World, player: &ActorId) -> Vec<String> {
    if !world.knowledge_enabled {
        return Vec::new();
    }
    // One stake slot, newest live word first. Count the city only for the
    // selected word, never once per claim. The other slot belongs to a clock.
    let Some((key, fact)) = world
        .knowledge
        .facts()
        .filter(|(key, fact)| {
            fact.claimant().is_some_and(|claimant| {
                claimant == player || chain(world, claimant, *key).contains(player)
            }) && PlanningWard::ALL
                .into_iter()
                .any(|ward| world.knowledge.drift(ward, *key).is_some())
        })
        .max_by_key(|(_, fact)| fact.sequence)
    else {
        return Vec::new();
    };
    let wards: Vec<_> = PlanningWard::ALL
        .into_iter()
        .filter(|ward| world.knowledge.drift(*ward, key).is_some())
        .collect();
    let mouths = world
        .characters
        .keys()
        .filter(|who| holds_key(world, who, key).is_some())
        .count();
    let held = Held::seeded(fact);
    let Some(word) = render_plain(
        world,
        player,
        key,
        &held,
        world.current_time.map(|t| t.game_days()),
    ) else {
        return Vec::new();
    };
    let places = wards
        .iter()
        .map(|ward| crate::prompt::ward_label(*ward))
        .collect::<Vec<_>>()
        .join(", ");
    let mouth = if mouths == 1 { "mouth" } else { "mouths" };
    let ward = if wards.len() == 1 { "ward" } else { "wards" };
    let have = if mouths == 1 { "has" } else { "have" };
    vec![format!(
        "A WORD OF YOURS IS GOING ROUND\n{mouths} {mouth} in {} {ward} {have} it: \"{word}\".\nIn {places}. Say it straight to somebody there and yours is the version they keep.",
        wards.len()
    )]
}

#[cfg(test)]
mod tests;
