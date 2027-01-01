//! Inquiries: a matter somebody can look into, the accounts lodged with its
//! reviewer, and the finding a dated review gives
//! (`M4_accounts_inquiries_findings.md`).
//!
//! An inquiry reaches a world in a **case pack**: fact rows in the `facts.json`
//! shape, the retellings already abroad when the world begins, and the
//! inquiries about them. [`install`] is the only way in, and it is the strict
//! counterpart of [`FactCatalog::seed`]: a row naming somebody, somewhere or
//! something this world lacks is refused with the field and the id, where
//! `seed` would skip it with a diagnostic.
//!
//! A pack is fresh-world content (D02). Its rules are copied into the saved
//! [`Inquiry`], so a restored world carries its inquiries and reads no pack.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::HEARING_RADIUS_M;
use crate::MEMORY_MAX_CHARS;
use crate::actions::{self, within_hands_reach};
use crate::agreements::{Agreement, AgreementState, Owning};
use crate::clock::{Office, WorldTime};
use crate::custody::{Station, station_named};
use crate::error::{ActionError, ActionErrorCode};
use crate::event::DomainEvent;
use crate::ids::{ActorId, FactId, FactKey, ItemId, PlaceId};
use crate::inventory::StockSpec;
use crate::item::{DISPLAY_METADATA_KEY, ItemKind};
use crate::knowledge::catalog::{FactSourceSpec, RawFact, parse_fact};
use crate::knowledge::{
    self, DAY_OFFSET_MAX, FactCatalog, FactSource, FactSpec, FactView, GarbleMask, HOP_LOSS,
    KNOWN_SHEET_MAX, Learned, Telling, Topic,
};
use crate::math::Vec3;
use crate::nav::off_plane;
use crate::orders::Order;
use crate::perception::{cap_first, identify};
use crate::places::PlaceEntry;
use crate::round::ROUND_ARRIVE_RADIUS_M;
use crate::things::{self, Errand, Grant, How, Method, Owned, Text, Warned, Watched};
use crate::world::World;

/// How many different facts the world's inquiries may list between them. An
/// account of one is kept on the player's receipt for good, and the receipts
/// are capped at [`knowledge::PLAYER_RECEIPTS_MAX`], so the kept ones must
/// leave much of that room to ordinary hearsay. Half of it, because the
/// shipped case laid over every development pack lists 26: the case alone
/// lists 11, and the dev packs are there for the developer to lay over it.
pub const INQUIRY_FACTS_MAX: usize = 32;

/// One matter under inquiry. Everything down to `search` is the pack's rule,
/// copied into the save; the rest is what play has done with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Inquiry {
    pub id: String,
    pub title: String,
    /// Who takes the accounts and holds the review.
    pub reviewer: ActorId,
    /// The office at whose ringing a lodged bundle is reviewed.
    pub review_office: Office,
    /// The facts an account must be about to bear on this matter.
    pub facts: Vec<FactId>,
    /// How many people who were there a full finding must trace back to.
    pub sources_needed: u8,
    /// A full finding needs an account of each of `facts` that traces back to
    /// somebody who was there, not of any one of them.
    pub every_fact: bool,
    /// What the reviewer finds when the bundle lacks nothing.
    pub full_finding: String,
    /// Whom a full finding orders taken, and for what.
    pub order: Option<Wanted>,
    /// The inquiry whose order a full finding recalls.
    pub recalls: Option<String>,
    /// What a full finding gives the player leave to search.
    pub search: Option<Search>,
    /// What the first full finding puts about ([`hold_reviews`]).
    pub word: Option<Word>,
    pub lodged: Vec<Lodged>,
    /// Game days at which the next review falls, while a bundle awaits one.
    pub review_due: Option<f64>,
    pub finding: Option<Finding>,
}

/// Who a full finding orders found and taken to the Stone House: `about` and
/// `deed` are the words the order goes about in ([`crate::orders`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wanted {
    pub subject: ActorId,
    pub about: String,
    pub deed: String,
}

/// The word a matter's first full finding puts about, as the fact
/// `<inquiry id>.word`: news of the law that `said` tells. Its subject is
/// whom the finding orders taken, or else whom the order it recalls was
/// against, and `own` is how that subject tells it, given exactly when there
/// is one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub said: String,
    pub own: Option<String>,
}

/// The search a full finding gives the player leave to make, for `hours` game
/// hours from the review that found it ([`things::leave_on_finding`]). It
/// passes an owner's refusal and opens no lock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Search {
    pub scope: Scope,
    pub hours: f64,
}

/// What a search covers: a piece of furniture, by its id, or one thing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scope {
    Piece(String),
    Thing(ItemId),
}

/// One account as it was lodged: a copy, so a review reads the bundle and
/// nothing its speaker has heard since.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lodged {
    pub fact: FactId,
    pub speaker: ActorId,
    /// Whose eyes the account rests on, when the speaker could say.
    pub origin: Option<ActorId>,
    pub view: FactView,
}

/// What a review made of the bundle. Full when nothing is `missing`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub held: WorldTime,
    pub accounts: u8,
    pub sources: u8,
    pub missing: Vec<Support>,
}

/// A kind of support a bundle can lack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Support {
    /// Fewer people who were there stand behind the bundle than the matter
    /// needs.
    IndependentSource,
    /// Accounts of one fact disagree, and none is from somebody who was there.
    SettlingWord,
    /// This many of the facts of a matter that turns on every one of them
    /// have no account that traces back to somebody who was there.
    Unaccounted(u8),
}

impl Support {
    /// What a bundle lacking this is still wanting, when `sources` people who
    /// were there stand behind it and the matter needs `needed`. The words come
    /// from the kind and the counts alone, so they cannot name a person or
    /// anything the reviewer was not given (D04).
    pub fn wanting(self, sources: u8, needed: u8) -> String {
        match self {
            Support::IndependentSource => match (sources, needed.saturating_sub(sources).max(1)) {
                (0, 1) => "an account that traces back to someone who was there".to_string(),
                (0, short) => format!(
                    "{short} accounts, each tracing back to a different person who was there"
                ),
                (1, 1) => {
                    "a further account that does not trace back to the same person".to_string()
                }
                (_, 1) => {
                    "a further account that does not trace back to the same people".to_string()
                }
                (_, short) => format!(
                    "{short} further accounts, each tracing back to a different person who \
                         was there"
                ),
            },
            Support::SettlingWord => {
                "the word of someone who was there, to settle accounts that disagree".to_string()
            }
            Support::Unaccounted(1) => {
                "an account of 1 more of the points it turns on, tracing back to someone who \
                 was there"
                    .to_string()
            }
            Support::Unaccounted(points) => format!(
                "accounts of {points} more of the points it turns on, each tracing back to \
                 someone who was there"
            ),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPack {
    schema_version: u32,
    #[serde(default, rename = "_doc")]
    _doc: Option<String>,
    /// The days of the fact rows and of held matters count from the day the
    /// world opens, day 0 of the pack's own history, instead of the
    /// calendar's day 0.
    #[serde(default)]
    days_from_opening: bool,
    facts: Vec<RawFact>,
    #[serde(default)]
    retold: Vec<RawRetold>,
    #[serde(default)]
    inquiries: Vec<RawInquiry>,
    #[serde(default)]
    posts: Vec<RawPost>,
    #[serde(default)]
    keys: Vec<RawKey>,
    #[serde(default)]
    sparks: Vec<RawSparks>,
    #[serde(default)]
    owners: Vec<RawOwner>,
    #[serde(default)]
    things: Vec<RawThing>,
    #[serde(default)]
    errands: Vec<RawErrand>,
    #[serde(default)]
    examinations: Vec<RawExamination>,
    #[serde(default)]
    agreements: Vec<RawAgreement>,
    #[serde(default)]
    memories: Vec<RawMemory>,
    #[serde(default)]
    grants: Vec<RawGrant>,
}

/// Something `actor` remembers of their own: private, and never a fact.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMemory {
    actor: String,
    text: String,
}

/// Leave the owner of `furniture`, a piece of furniture or (spelled `door`)
/// a door, has already given `to` to search it or pass it, which lasts
/// `hours` game hours from the opening.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGrant {
    to: String,
    #[serde(alias = "door")]
    furniture: String,
    hours: f64,
}

/// An agreement to be taken up ([`crate::agreements`]): `payer` pays `payee`
/// `sparks` at the next ringing of `office` after it is taken up, or then and
/// there if `upfront`, for `purpose`, as `terms` tell it. With
/// `offered_when`, it is offered only once the payer holds one of those
/// facts. With `withhold`, the payee is to lodge nothing more with those
/// inquiries, nor tell anybody but the payer what they turn on, before then.
/// With `admits`, agreeing, the payer holds that fact as one who was there,
/// and with `owns`, owns to what they did in words of their own, unless they
/// were told the admitted fact first.
/// `if_broken` is what the wronged party says the one who breaks it did. With
/// `carry`, a piece of furniture, it is a favour: no sparks, and the payer
/// carries one thing the player holds out to them there, once.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAgreement {
    id: String,
    payer: String,
    payee: String,
    sparks: u32,
    purpose: String,
    terms: String,
    office: String,
    #[serde(default)]
    offered_when: Vec<String>,
    #[serde(default)]
    upfront: bool,
    #[serde(default)]
    withhold: Vec<String>,
    #[serde(default)]
    admits: Option<String>,
    #[serde(default)]
    owns: Option<RawOwned>,
    #[serde(default)]
    if_broken: Option<String>,
    #[serde(default)]
    carry: Option<String>,
}

/// What an agreement's payer owns to doing: the standing fact `fact`, about
/// them, in the words `said` as a fact row's and `own` as they tell it, which
/// nobody holds until they own to it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOwned {
    fact: String,
    said: String,
    own: String,
}

/// A way `examiner` examines, one of two: a comparison over `game_minutes`,
/// of a thing of each of `kinds` or of the two pack `things` it names, or a
/// `walk` while the hoist lifts. What they find is the standing fact `fact`,
/// in the words `said`, which nobody holds until an examination is done.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawExamination {
    examiner: String,
    kinds: Option<[String; 2]>,
    things: Option<[String; 2]>,
    game_minutes: Option<f64>,
    walk: Option<RawWalk>,
    fact: String,
    said: String,
}

/// What a walk is called, "the upper way to the comparison room and back",
/// and its stops: ids of the rooms layer's nodes, the last where it starts
/// and ends.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWalk {
    what: String,
    stops: Vec<String>,
}

/// A post for somebody: a place registered under `id` and `name` at `at`, and
/// their round's `leg` (numbered from 1, as their sheet numbers it) sent there.
/// A person posted on several legs has a row for each, all naming one place.
/// `leash_m`, when given, is their round's leash from then on: 0 stands them
/// on the post itself. Every row of one person's names the same.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPost {
    actor: String,
    leg: usize,
    id: String,
    name: String,
    at: [f64; 3],
    #[serde(default)]
    leash_m: Option<f64>,
}

/// A key cut to `pattern`, in `holder`'s hands.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawKey {
    holder: String,
    pattern: String,
}

/// `quantity` sparks more in `holder`'s purse.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSparks {
    holder: String,
    quantity: u32,
}

/// Whose a piece of furniture, or (spelled `door`) a door, is, and for how
/// many game hours their leave to search it or pass it lasts; `null` for an
/// owner who gives none. Once the owner holds any fact of `withdraw_when`,
/// they withdraw the player's leave for good.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOwner {
    #[serde(alias = "door")]
    furniture: String,
    owner: String,
    leave_hours: Option<f64>,
    #[serde(default)]
    withdraw_when: Vec<String>,
}

/// One thing, named `display`, lying in the piece of furniture `in` or in
/// `held_by`'s hands. `id` is the pack's own handle for it. A document carries
/// a `title` and a `text`. A thing with a `keeper` is theirs to have back.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawThing {
    id: String,
    #[serde(rename = "in")]
    furniture: Option<String>,
    held_by: Option<String>,
    keeper: Option<String>,
    kind: String,
    display: String,
    title: Option<String>,
    text: Option<String>,
}

/// `actor`'s errand at the next ringing of `office`: carry the pack's
/// `thing` out of the piece it lies in and put it in `to`, or in the
/// `warned` piece once they hold the warning. `watched` is what the player
/// sees, having watched it from the take to the put in `to`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawErrand {
    actor: String,
    office: String,
    thing: String,
    to: String,
    warned: Option<RawWarned>,
    watched: Option<RawWatched>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWarned {
    fact: String,
    put_in: String,
}

/// The standing fact `fact`, about the errand's actor, in the words `said`
/// as a fact row's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWatched {
    fact: String,
    said: String,
}

/// Somebody who was not there and holds the fact because `from` told them,
/// `day_offset` days out if the telling moved the day.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRetold {
    fact: String,
    by: String,
    from: String,
    day_offset: i8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawInquiry {
    id: String,
    title: String,
    reviewer: String,
    review_office: String,
    facts: Vec<String>,
    sources_needed: u8,
    finding: String,
    #[serde(default)]
    order: Option<Wanted>,
    #[serde(default)]
    recalls: Option<String>,
    /// Accounts lodged with the reviewer before the world began.
    #[serde(default)]
    lodged: Vec<RawLodged>,
    /// Review what was lodged at the first ringing of `review_office` after
    /// this office next rings, instead of at its next ringing.
    #[serde(default)]
    review_after: Option<String>,
    #[serde(default)]
    held: Option<RawHeld>,
    /// A full finding needs an account of each of `facts`.
    #[serde(default)]
    every_fact: bool,
    #[serde(default)]
    search: Option<RawSearch>,
    #[serde(default)]
    word: Option<RawWord>,
}

/// What a matter's first full finding puts about: `said` as a fact row's,
/// and `own` as its subject tells it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWord {
    said: String,
    #[serde(default)]
    own: Option<String>,
}

/// What a full finding lets the player search for `hours` game hours: an
/// owned piece of furniture, or one of the pack's things; one of them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSearch {
    piece: Option<String>,
    thing: Option<String>,
    hours: f64,
}

/// `speaker`'s own account of `fact`, which they were seeded with.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLodged {
    fact: String,
    speaker: String,
}

/// A matter found before the world began, whose order has held its subject
/// at the station `at` since `since`, until its review at `until`, and who
/// stands `surety` for them when the hold runs out, if anybody does.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHeld {
    at: String,
    since: RawDate,
    until: RawDate,
    #[serde(default)]
    surety: Option<RawSurety>,
}

/// `by` answers for a held matter's subject once the hold runs out, on
/// `terms`, which name nobody: each of the two hears them with the other
/// named as they know them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSurety {
    by: String,
    terms: String,
}

/// The ringing of `office` on `day`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDate {
    day: i64,
    office: String,
}

/// Where a pack's thing is laid.
enum Lying<'p> {
    In(&'p str),
    HeldBy(ActorId),
}

/// What an examination row teaches, with the two things a named comparison
/// sets side by side as rows of the pack's things: their ids are known only
/// once they are laid.
enum Way {
    How(How),
    These { things: [usize; 2], minutes: f64 },
}

/// What a search covers, its thing as a row of the pack's things.
enum Sought<'p> {
    Piece(&'p str),
    Thing(usize),
}

/// Install one case pack into a fresh world: its facts, then its retellings,
/// the agreements it offers, its posts, its keys, the sparks it puts in
/// people's purses, the owners of furniture, the things lying in it or in
/// people's hands, the errands that move them, the ways people compare them
/// and its inquiries, which may name them, the leave already given, what
/// people remember, and last the holds its history has already taken.
///
/// A pack can carry a history. With `days_from_opening` its days count from
/// the day the world opens, so yesterday is day -1 whatever the calendar says.
/// An inquiry's `lodged` rows are accounts its reviewer already has, each as
/// its speaker holds it, and their review is dated here. A `held` inquiry was
/// found before the world began: its finding is read at `since` from what was
/// lodged, its order was carried out then, and its subject is kept at a
/// station until `until`, its review. With `every_fact` a matter is found in
/// full only on an account of each of its facts.
///
/// Every check runs before the world is touched, and a refusal says which
/// field of the pack and which id. The fact, actor and place checks apply to
/// every row. Only a fact an inquiry lists must also be standing and authored,
/// so a pack with no inquiries is a plain fact pack and may carry news. An
/// inquiry may also list the result of one of the pack's examinations, a
/// comparison or a walk, a fact installed only when an examination is done,
/// so it has no row, and its one witness is its examiner. What an examination
/// finds may bear on several matters, and each of them may list it.
///
/// An inquiry may list what an errand of this pack or of the world says the
/// player sees, having watched it from its take to its put, a fact installed
/// only then, whose one witness is the player.
///
/// A matter may carry the word its first full finding puts about. The word
/// is a fact too, `<inquiry id>.word`, installed only then: no fact row or
/// result may take its id, and no matter may list it, since it is news.
/// What the comparisons find, what a watch sees and the words are the facts
/// installed only in play, and an agreement's `offered_when` or an owner's
/// `withdraw_when` may wait on any of them as on any fact of the pack or the
/// world.
///
/// An owner's row, and a grant of leave, names a piece of furniture or a
/// door. A thing lies in a piece of furniture or in somebody's hands, and may
/// have a keeper, who takes it back when it is offered to them. A comparison may
/// name the two things it sets side by side, and a matter may name the piece
/// or the thing a full finding lets the player search, so neither is resolved
/// to its item until the things are laid.
///
/// A post moves its legs the way `set_round` moves one, so the edit lands at
/// the round's first tick, where the person's trade can still refuse it. An
/// errand is dated here, by the world's clock: it falls due at the next
/// ringing of its office and ends when that office does.
///
/// An agreement that waits on facts is offered only once its payer holds one
/// of them. One whose payer admits a fact on agreeing makes them a witness of
/// it to every matter that lists it, as if they had been seeded with it.
///
/// The fact store can still turn a checked row away, when it is full of
/// standing facts. That is an error too, from a world part-installed and not
/// to be run.
pub fn install(world: &mut World, json: &str) -> Result<(), String> {
    let pack: RawPack =
        serde_json::from_str(json).map_err(|error| format!("does not parse: {error}"))?;
    if pack.schema_version != 1 {
        return Err(format!(
            "schema_version {} is not supported; expected 1",
            pack.schema_version
        ));
    }

    // The day a history counted from the opening counts from. Otherwise its
    // days are the calendar's own.
    let opening = match (pack.days_from_opening, world.current_time) {
        (false, _) => 0,
        (true, Some(time)) => time.day,
        (true, None) => {
            return Err("days_from_opening needs a clock to count from".to_string());
        }
    };

    // What the pack's comparisons find. Their own checks follow the
    // inquiries, which must list each of them.
    let results: Vec<FactId> = pack
        .examinations
        .iter()
        .map(|raw| FactId::from_raw(raw.fact.as_str()))
        .collect();
    // The word each worded matter of this pack and of the world will put
    // about on its first full finding.
    let words: BTreeSet<FactId> = world
        .inquiries
        .iter()
        .filter(|inquiry| inquiry.word.is_some())
        .map(|inquiry| word_of(&inquiry.id))
        .chain(
            pack.inquiries
                .iter()
                .filter(|raw| raw.word.is_some())
                .map(|raw| word_of(&raw.id)),
        )
        .collect();
    // What the player sees watching an errand of this pack or of the world.
    // This pack's own are checked with its errands.
    let watched: BTreeSet<FactId> = world
        .things
        .errands
        .iter()
        .filter_map(|errand| errand.watched.as_ref())
        .map(|watched| watched.fact.clone())
        .chain(
            pack.errands
                .iter()
                .filter_map(|raw| raw.watched.as_ref())
                .map(|watched| FactId::from_raw(watched.fact.as_str())),
        )
        .collect();
    // What the payers of this pack's and the world's agreements own to on
    // agreeing, and who each is. A pack's payers are checked with its
    // agreements; a row naming nobody is refused there.
    let owning: Vec<(FactId, ActorId)> = world
        .agreements
        .iter()
        .filter_map(|agreement| {
            let fact = agreement.owns.as_ref()?.fact.clone();
            Some((fact, agreement.payer.clone()))
        })
        .chain(pack.agreements.iter().filter_map(|raw| {
            let fact = FactId::from_raw(raw.owns.as_ref()?.fact.as_str());
            Some((fact, ActorId::from_raw(raw.payer.as_str())))
        }))
        .collect();
    let owned: BTreeSet<FactId> = owning.iter().map(|(fact, _)| fact.clone()).collect();
    // The facts installed only in play, which no row backs: what this pack's
    // and the world's comparisons find, what watches see, what payers own to,
    // and the words. An agreement or an owner may wait on any of them.
    let late: BTreeSet<FactId> = world
        .things
        .methods
        .iter()
        .map(|method| method.fact.clone())
        .chain(results.iter().cloned())
        .chain(watched.iter().cloned())
        .chain(owned.iter().cloned())
        .chain(words.iter().cloned())
        .collect();

    let mut specs: Vec<FactSpec> = Vec::with_capacity(pack.facts.len());
    for (index, raw) in pack.facts.iter().enumerate() {
        let mut spec = parse_fact(raw).map_err(|error| format!("facts[{index}]: {error}"))?;
        if pack.days_from_opening
            && let Some(day) = spec.day
        {
            if day > 0 {
                return Err(format!(
                    "facts[{index}].day {day} is after the opening: a history counted from the \
                     opening ends at day 0"
                ));
            }
            spec.day = Some(opening + day);
        }
        let id = &spec.id;
        // An earlier pack's comparison result is installed only once a
        // comparison is held, what a watch sees only once it is held, and a
        // word only once a matter is found, and each must then find no fact
        // of its id.
        if world.knowledge.key_of(id).is_some()
            || specs.iter().any(|earlier| earlier.id == *id)
            || world.things.methods.iter().any(|method| method.fact == *id)
            || watched.contains(id)
            || owned.contains(id)
            || words.contains(id)
        {
            return Err(format!(
                "facts[{index}].id '{id}' is already taken by another fact"
            ));
        }
        if spec.seeded.is_empty() {
            return Err(format!(
                "facts[{index}].seeded of '{id}' is empty: a fact nobody was there for cannot be \
                 told"
            ));
        }
        // `own` needs no pass of its own: `parse_fact` keeps it inside `seeded`.
        for actor in &spec.seeded {
            person(world, format_args!("facts[{index}].seeded"), actor.as_str())?;
        }
        for actor in &spec.subject {
            person(
                world,
                format_args!("facts[{index}].subject"),
                actor.as_str(),
            )?;
        }
        // The other bindings need no pass here: an item nobody holds comes
        // back from `seed` below, and a quest phase names nobody.
        if let FactSourceSpec::Custody(who) = &spec.source {
            person(
                world,
                format_args!("facts[{index}].source.custody"),
                who.as_str(),
            )?;
        }
        if let Some(place) = &spec.place
            && world.area_map.key_of_id(place.as_str()).is_none()
        {
            return Err(format!(
                "facts[{index}].place '{place}' is not an area of this world"
            ));
        }
        specs.push(spec);
    }

    // Who holds each fact once the pack is in, and at how many removes.
    let mut holders: BTreeMap<(usize, ActorId), u8> = specs
        .iter()
        .enumerate()
        .flat_map(|(fact, spec)| {
            spec.seeded
                .iter()
                .map(move |actor| ((fact, actor.clone()), 0))
        })
        .collect();
    let mut retellings: Vec<(usize, ActorId, Telling)> = Vec::with_capacity(pack.retold.len());
    for (index, row) in pack.retold.iter().enumerate() {
        let Some(fact) = specs
            .iter()
            .position(|spec| spec.id.as_str() == row.fact.as_str())
        else {
            return Err(format!(
                "retold[{index}].fact '{}' is not a fact of this pack",
                row.fact
            ));
        };
        let spec = &specs[fact];
        let by = person(world, format_args!("retold[{index}].by"), &row.by)?;
        let from = person(world, format_args!("retold[{index}].from"), &row.from)?;
        let Some(&from_hops) = holders.get(&(fact, from.clone())) else {
            return Err(format!(
                "retold[{index}].from '{from}' does not hold '{}': seed them, or put the row that \
                 tells them first",
                spec.id
            ));
        };
        if holders.contains_key(&(fact, by.clone())) {
            return Err(format!(
                "retold[{index}].by '{by}' already holds '{}'",
                spec.id
            ));
        }
        if row.day_offset != 0 {
            if !(-DAY_OFFSET_MAX..=DAY_OFFSET_MAX).contains(&row.day_offset) {
                return Err(format!(
                    "retold[{index}].day_offset {} is outside -{DAY_OFFSET_MAX}..={DAY_OFFSET_MAX}",
                    row.day_offset
                ));
            }
            if spec.day.is_none() || !spec.said.contains("{day}") {
                return Err(format!(
                    "retold[{index}].day_offset {} needs '{}' to carry a day and name {{day}} in \
                     its said text",
                    row.day_offset, spec.id
                ));
            }
        }
        let hops = from_hops.saturating_add(1);
        holders.insert((fact, by.clone()), hops);
        retellings.push((
            fact,
            by,
            Telling {
                hops,
                from: Some(from),
                heat: 1.0,
                view: FactView {
                    day_offset: row.day_offset,
                    ..FactView::default()
                },
            },
        ));
    }

    // Who will have been there for a fact once they admit it on agreeing, so
    // they count among its witnesses. The agreements' own checks follow the
    // inquiries, which they may withhold.
    let mut admitting: Vec<(&str, ActorId)> = Vec::new();
    for (index, raw) in pack.agreements.iter().enumerate() {
        if let Some(fact) = &raw.admits {
            let payer = person(world, format_args!("agreements[{index}].payer"), &raw.payer)?;
            admitting.push((fact.as_str(), payer));
        }
    }
    let mut inquiries: Vec<Inquiry> = Vec::with_capacity(pack.inquiries.len());
    // Each held matter's subject, inquiry, station, since, until and surety.
    let mut holds: Vec<Held> = Vec::new();
    let mut listed: BTreeSet<FactId> = world
        .inquiries
        .iter()
        .flat_map(|inquiry| inquiry.facts.iter().cloned())
        .collect();
    for (index, raw) in pack.inquiries.iter().enumerate() {
        let id = &raw.id;
        if world
            .inquiries
            .iter()
            .chain(&inquiries)
            .any(|inquiry| inquiry.id == *id)
        {
            return Err(format!(
                "inquiries[{index}].id '{id}' is already an inquiry"
            ));
        }
        let reviewer = person(
            world,
            format_args!("inquiries[{index}].reviewer"),
            &raw.reviewer,
        )?;
        let review_office = office(
            format_args!("inquiries[{index}].review_office"),
            &raw.review_office,
        )?;
        if raw.facts.is_empty() {
            return Err(format!(
                "inquiries[{index}].facts of '{id}' is empty: an inquiry is about something"
            ));
        }
        let mut facts = Vec::with_capacity(raw.facts.len());
        let mut witnesses: BTreeSet<ActorId> = BTreeSet::new();
        for fact in &raw.facts {
            let Some(spec) = specs.iter().find(|spec| spec.id.as_str() == fact.as_str()) else {
                // A comparison's result is standing and authored when it is
                // installed, seeded to its examiner alone, and nobody was
                // there for it before then. Whether the examiner is somebody
                // is checked with the examinations.
                if let Some(at) = results
                    .iter()
                    .position(|result| result.as_str() == fact.as_str())
                {
                    facts.push(results[at].clone());
                    witnesses.insert(ActorId::from_raw(pack.examinations[at].examiner.as_str()));
                    continue;
                }
                // So is what a watch sees, seeded to the player alone.
                if let Some(seen) = watched.get(&FactId::from_raw(fact.as_str())) {
                    facts.push(seen.clone());
                    witnesses.extend(world.player_id().cloned());
                    continue;
                }
                // And what a payer owns to, seeded to them once they do.
                if let Some(own) = owned.get(&FactId::from_raw(fact.as_str())) {
                    facts.push(own.clone());
                    witnesses.extend(
                        owning
                            .iter()
                            .filter(|(owned, _)| owned == own)
                            .map(|(_, payer)| payer.clone()),
                    );
                    continue;
                }
                return Err(format!(
                    "inquiries[{index}].facts '{fact}' is not a fact of this pack"
                ));
            };
            // An account of it is kept for good, so the fact must be one the
            // store never evicts and the world never stops bearing out.
            if spec.decays || !spec.is_authored() {
                return Err(format!(
                    "inquiries[{index}].facts '{fact}' must be a standing authored fact: \
                     \"decays\": false and no source binding"
                ));
            }
            witnesses.extend(spec.seeded.iter().cloned());
            witnesses.extend(
                admitting
                    .iter()
                    .filter(|(admits, _)| *admits == fact.as_str())
                    .map(|(_, payer)| payer.clone()),
            );
            facts.push(spec.id.clone());
        }
        if raw.sources_needed == 0 || usize::from(raw.sources_needed) > witnesses.len() {
            return Err(format!(
                "inquiries[{index}].sources_needed {} must be between 1 and {}, the number of \
                 people seeded with the facts of '{id}'",
                raw.sources_needed,
                witnesses.len()
            ));
        }
        if raw.finding.trim().is_empty() {
            return Err(format!("inquiries[{index}].finding of '{id}' is empty"));
        }
        if (raw.order.is_some() || raw.recalls.is_some())
            && !crate::notices::is_law(&world.characters[&reviewer])
        {
            return Err(format!(
                "inquiries[{index}].reviewer '{reviewer}' of '{id}' does not serve the law, and \
                 only the law gives an order or recalls one"
            ));
        }
        if let Some(wanted) = &raw.order {
            let subject = person(
                world,
                format_args!("inquiries[{index}].order.subject"),
                wanted.subject.as_str(),
            )?;
            if subject == reviewer {
                return Err(format!(
                    "inquiries[{index}].order.subject '{subject}' is the reviewer of '{id}'"
                ));
            }
            if wanted.about.trim().is_empty() || wanted.deed.trim().is_empty() {
                return Err(format!(
                    "inquiries[{index}].order of '{id}' needs an about and a deed: they are the \
                     words it goes about in"
                ));
            }
        }
        if let Some(target) = &raw.recalls {
            if target == id {
                return Err(format!("inquiries[{index}].recalls of '{id}' names itself"));
            }
            let ordered = pack
                .inquiries
                .iter()
                .any(|other| other.id == *target && other.order.is_some())
                || world
                    .inquiries
                    .iter()
                    .any(|other| other.id == *target && other.order.is_some());
            if !ordered {
                return Err(format!(
                    "inquiries[{index}].recalls '{target}' is no inquiry of this pack or this \
                     world that gives an order"
                ));
            }
        }
        let word = match &raw.word {
            None => None,
            Some(word) => Some(worded(world, &pack.inquiries, index, word)?),
        };
        listed.extend(facts.iter().cloned());
        if listed.len() > INQUIRY_FACTS_MAX {
            return Err(format!(
                "inquiries[{index}].facts of '{id}' brings the world to {} facts under inquiry; \
                 the limit is {INQUIRY_FACTS_MAX}",
                listed.len()
            ));
        }

        // Only somebody who was there lodged before the opening: their own
        // account, on their own eyes.
        let mut lodged: Vec<Lodged> = Vec::with_capacity(raw.lodged.len());
        for (row, account) in raw.lodged.iter().enumerate() {
            let field = format!("inquiries[{index}].lodged[{row}]");
            let Some(fact) = specs
                .iter()
                .position(|spec| spec.id.as_str() == account.fact)
                .filter(|_| raw.facts.contains(&account.fact))
            else {
                return Err(format!(
                    "{field}.fact '{}' is not a fact of this pack that '{id}' is about",
                    account.fact
                ));
            };
            let speaker = person(world, format_args!("{field}.speaker"), &account.speaker)?;
            let Some(&hops) = holders.get(&(fact, speaker.clone())) else {
                return Err(format!(
                    "{field}.speaker '{speaker}' does not hold '{}'",
                    account.fact
                ));
            };
            if hops > 0 {
                return Err(format!(
                    "{field}.speaker '{speaker}' had '{}' from somebody else: an account lodged \
                     before the opening is a witness's own",
                    account.fact
                ));
            }
            let fact = specs[fact].id.clone();
            if lodged
                .iter()
                .any(|earlier| earlier.fact == fact && earlier.speaker == speaker)
            {
                return Err(format!(
                    "{field} lodges the account '{speaker}' gave of '{fact}' a second time"
                ));
            }
            lodged.push(Lodged {
                fact,
                origin: Some(speaker.clone()),
                speaker,
                view: FactView::default(),
            });
        }
        let review_after = match &raw.review_after {
            None => None,
            Some(name) => {
                let after = office(format_args!("inquiries[{index}].review_after"), name)?;
                if lodged.is_empty() {
                    return Err(format!(
                        "inquiries[{index}].review_after of '{id}' dates the review of what was \
                         lodged before the opening, and nothing was"
                    ));
                }
                if raw.held.is_some() {
                    return Err(format!(
                        "inquiries[{index}].review_after of '{id}' dates a review, and a held \
                         matter's was held at its since"
                    ));
                }
                Some(after)
            }
        };
        let review_due = if lodged.is_empty() || raw.held.is_some() {
            None
        } else {
            let Some(time) = world.current_time else {
                return Err(format!(
                    "inquiries[{index}].lodged of '{id}' needs a clock to date its review by"
                ));
            };
            Some(match review_after {
                None => time.next_ringing(review_office),
                Some(after) => {
                    let day = time.next_ringing(after).floor() as i64;
                    WorldTime::at_office(day, after).next_ringing(review_office)
                }
            })
        };

        let mut inquiry = Inquiry {
            id: id.clone(),
            title: raw.title.clone(),
            reviewer,
            review_office,
            facts,
            sources_needed: raw.sources_needed,
            every_fact: raw.every_fact,
            full_finding: raw.finding.clone(),
            order: raw.order.clone(),
            recalls: raw.recalls.clone(),
            search: None,
            word,
            lodged,
            review_due,
            finding: None,
        };
        if let Some(held) = &raw.held {
            let field = format!("inquiries[{index}].held");
            let Some(wanted) = &inquiry.order else {
                return Err(format!(
                    "{field} of '{id}' needs an order: a hold is taken on one"
                ));
            };
            let subject = &world.characters[&wanted.subject];
            if !subject.control().is_llm() {
                return Err(format!(
                    "{field} of '{id}' would hold '{}', and the player's feet are their own",
                    wanted.subject
                ));
            }
            let date = |which: &str, when: &RawDate| {
                let office = office(format_args!("{field}.{which}.office"), &when.office)?;
                Ok::<_, String>(WorldTime::at_office(opening + when.day, office))
            };
            let (since, until) = (date("since", &held.since)?, date("until", &held.until)?);
            if until.office != review_office {
                return Err(format!(
                    "{field}.until of '{id}' falls at {}, and a hold on a finding lasts until \
                     its review at {}",
                    until.office.label(),
                    review_office.label()
                ));
            }
            let Some(now) = world.current_time else {
                return Err(format!("{field} of '{id}' needs a clock to date it by"));
            };
            if !(since.game_days() <= now.game_days() && now.game_days() < until.game_days()) {
                return Err(format!(
                    "{field} of '{id}' runs from {} to {}, and the world opens at {}: a hold the \
                     world begins with has begun and not yet ended",
                    stamp(since.office, since.day),
                    stamp(until.office, until.day),
                    stamp(now.office, now.day)
                ));
            }
            let Some(station) = station_named(&world.places, &held.at) else {
                return Err(format!(
                    "{field}.at '{}' is not a station of this world",
                    held.at
                ));
            };
            if world.custody.holds(&wanted.subject)
                || holds.iter().any(|(earlier, ..)| *earlier == wanted.subject)
            {
                return Err(format!(
                    "{field} of '{id}' would hold '{}', who is held already",
                    wanted.subject
                ));
            }
            let finding = evaluate(&inquiry, since);
            if !finding.missing.is_empty() {
                return Err(format!(
                    "{field} of '{id}' is held on a finding, and what was lodged finds: {}",
                    finding_text(&inquiry, &finding)
                ));
            }
            let surety = match &held.surety {
                None => None,
                Some(surety) => {
                    let by = person(world, format_args!("{field}.surety.by"), &surety.by)?;
                    if by == wanted.subject {
                        return Err(format!(
                            "{field}.surety.by '{by}' of '{id}' is the one held: a surety \
                             answers for somebody else"
                        ));
                    }
                    let terms = surety.terms.trim();
                    if terms.is_empty() {
                        return Err(format!(
                            "{field}.surety.terms of '{id}' is empty: a surety stands on terms"
                        ));
                    }
                    if let Some(named) = named_in(world, terms) {
                        return Err(format!(
                            "{field}.surety.terms of '{id}' names {named}: each of the two \
                             hears them with the other named as they know them"
                        ));
                    }
                    Some((by, terms.to_string()))
                }
            };
            holds.push((
                wanted.subject.clone(),
                inquiry.id.clone(),
                station,
                since,
                until,
                surety,
            ));
            inquiry.finding = Some(finding);
        }
        inquiries.push(inquiry);
    }

    // Only the player lodges and tells accounts, so only an agreement that
    // pays the player can ask them to withhold a matter. Two of the cast may
    // also agree between themselves, and the player brings them to it.
    let mut agreements: Vec<Agreement> = Vec::with_capacity(pack.agreements.len());
    for (index, raw) in pack.agreements.iter().enumerate() {
        let id = &raw.id;
        if world
            .agreements
            .iter()
            .chain(&agreements)
            .any(|agreement| agreement.id == *id)
        {
            return Err(format!(
                "agreements[{index}].id '{id}' is already an agreement"
            ));
        }
        let payer = person(world, format_args!("agreements[{index}].payer"), &raw.payer)?;
        let payee = person(world, format_args!("agreements[{index}].payee"), &raw.payee)?;
        if payer == payee {
            return Err(format!(
                "agreements[{index}] of '{id}' has '{payer}' pay themself"
            ));
        }
        if raw.sparks == 0 && raw.carry.is_none() {
            return Err(format!(
                "agreements[{index}].sparks of '{id}' is 0: an agreement pays something"
            ));
        }
        let office = office(format_args!("agreements[{index}].office"), &raw.office)?;
        let is_fact = |fact: &FactId| {
            world.knowledge.key_of(fact).is_some() || specs.iter().any(|spec| spec.id == *fact)
        };
        let mut offered_when = Vec::with_capacity(raw.offered_when.len());
        for fact in &raw.offered_when {
            let fact = FactId::from_raw(fact.as_str());
            if !is_fact(&fact) && !late.contains(&fact) {
                return Err(format!(
                    "agreements[{index}].offered_when '{fact}' is not a fact of this pack or this \
                     world"
                ));
            }
            offered_when.push(fact);
        }
        for matter in &raw.withhold {
            if !world
                .inquiries
                .iter()
                .chain(&inquiries)
                .any(|inquiry| inquiry.id == *matter)
            {
                return Err(format!(
                    "agreements[{index}].withhold '{matter}' is no inquiry of this pack or this \
                     world"
                ));
            }
        }
        if !raw.withhold.is_empty() && world.player_id() != Some(&payee) {
            return Err(format!(
                "agreements[{index}].withhold of '{id}' needs the player as its payee: only the \
                 player lodges accounts"
            ));
        }
        if raw.upfront && world.player_id() != Some(&payee) {
            return Err(format!(
                "agreements[{index}].upfront of '{id}' needs the player as its payee: only the \
                 player is paid on agreeing"
            ));
        }
        let admits = match &raw.admits {
            None => None,
            Some(fact) => {
                let fact = FactId::from_raw(fact.as_str());
                let field = format!("agreements[{index}].admits '{fact}' of '{id}'");
                if world.is_player(&payer) {
                    return Err(format!(
                        "{field} needs one of the cast to pay: an admission is an account given \
                         to the player"
                    ));
                }
                let seeded = match specs.iter().find(|spec| spec.id == fact) {
                    Some(spec) => &spec.seeded,
                    None => match world.knowledge.fact_by_id(&fact) {
                        Some(installed) => &installed.seeded,
                        None => {
                            return Err(format!(
                                "{field} is not a fact of this pack or this world"
                            ));
                        }
                    },
                };
                // A matter lists only standing authored facts, so this is one.
                if !world
                    .inquiries
                    .iter()
                    .chain(&inquiries)
                    .any(|inquiry| inquiry.facts.contains(&fact))
                {
                    return Err(format!(
                        "{field} is listed by no inquiry: what is admitted is an account a matter \
                         turns on"
                    ));
                }
                if seeded.contains(&payer) {
                    return Err(format!(
                        "{field} is seeded to '{payer}', who was there already and has nothing to \
                         admit"
                    ));
                }
                Some(fact)
            }
        };
        let owns = match &raw.owns {
            None => None,
            Some(owning_row) => {
                let fact = FactId::from_raw(owning_row.fact.as_str());
                let field = format!("agreements[{index}].owns '{fact}' of '{id}'");
                if world.is_player(&payer) {
                    return Err(format!(
                        "{field} needs one of the cast to pay: what is owned to is an account \
                         given to the player"
                    ));
                }
                if world.knowledge.key_of(&fact).is_some()
                    || specs.iter().any(|spec| spec.id == fact)
                    || world
                        .things
                        .methods
                        .iter()
                        .any(|method| method.fact == fact)
                    || results.contains(&fact)
                    || watched.contains(&fact)
                    || words.contains(&fact)
                    || owning.iter().filter(|(owned, _)| *owned == fact).count() > 1
                {
                    return Err(format!("{field} is already taken by another fact"));
                }
                if !world
                    .inquiries
                    .iter()
                    .chain(&inquiries)
                    .any(|inquiry| inquiry.facts.contains(&fact))
                {
                    return Err(format!(
                        "{field} is listed by no inquiry: what is owned to is an account a \
                         matter turns on"
                    ));
                }
                // Checked as the fact row it is installed as.
                let own = [(payer.to_string(), Value::from(owning_row.own.as_str()))];
                let row = serde_json::json!({"id": fact.as_str(), "topic": "law",
                    "said": owning_row.said, "subject": [payer.as_str()],
                    "seeded": [payer.as_str()], "own": serde_json::Map::from_iter(own),
                    "decays": false});
                let row: RawFact = serde_json::from_value(row)
                    .map_err(|error| format!("{field} does not parse: {error}"))?;
                parse_fact(&row).map_err(|error| format!("{field}: {error}"))?;
                if owning_row.own.trim().is_empty() {
                    return Err(format!(
                        "{field} has an empty own line: its payer owns to it in their own words"
                    ));
                }
                Some(Owning {
                    fact,
                    said: owning_row.said.clone(),
                    own: owning_row.own.clone(),
                })
            }
        };
        if raw
            .if_broken
            .as_ref()
            .is_some_and(|said| said.trim().is_empty())
        {
            return Err(format!(
                "agreements[{index}].if_broken of '{id}' is empty: a broken agreement is talked \
                 of, or leave it out and only the wronged party is told"
            ));
        }
        // A favour is carried on an errand, which the round walks and the
        // payer's own hand ends in the piece; its owners are known only once
        // this pack's rows are, so they are read raw here.
        if let Some(carry) = &raw.carry {
            if raw.sparks != 0 {
                return Err(format!(
                    "agreements[{index}].sparks of '{id}' is {}: a favour carries something and \
                     pays nothing",
                    raw.sparks
                ));
            }
            if world.player_id() != Some(&payee) {
                return Err(format!(
                    "agreements[{index}].carry of '{id}' needs the player as its payee: a favour \
                     carries what the player holds out"
                ));
            }
            if raw.upfront || !raw.withhold.is_empty() || admits.is_some() || owns.is_some() {
                return Err(format!(
                    "agreements[{index}].carry of '{id}' makes it a favour, which pays nothing \
                     upfront, withholds nothing and admits nothing"
                ));
            }
            piece(world, format_args!("agreements[{index}].carry"), carry)?;
            let owner = world
                .things
                .owners
                .get(carry)
                .map(|owned| owned.owner.clone())
                .or_else(|| {
                    pack.owners
                        .iter()
                        .find(|row| row.furniture == *carry)
                        .map(|row| ActorId::from_raw(row.owner.as_str()))
                });
            if let Some(owner) = owner.filter(|owner| *owner != payer) {
                return Err(format!(
                    "agreements[{index}].carry '{carry}' of '{id}' is {owner}'s: a favour \
                     carries to a piece that is nobody's or its payer's"
                ));
            }
            let character = &world.characters[&payer];
            if !character.control().is_llm() || character.state.daily_round.is_empty() {
                return Err(format!(
                    "agreements[{index}].payer '{payer}' of '{id}' is nobody whose round the city \
                     walks: a favour is carried on an errand"
                ));
            }
        }
        agreements.push(Agreement {
            id: id.clone(),
            payer,
            payee,
            sparks: raw.sparks,
            purpose: raw.purpose.clone(),
            terms: raw.terms.clone(),
            office,
            state: if offered_when.is_empty() {
                AgreementState::Offered
            } else {
                AgreementState::Unoffered
            },
            offered_when,
            upfront: raw.upfront,
            withhold: raw.withhold.clone(),
            admits,
            owns,
            if_broken: raw.if_broken.clone(),
            carry: raw.carry.clone(),
            due: None,
            reserved: Vec::new(),
            breached: None,
            carried: None,
            ended: None,
        });
    }

    let mut posts: Vec<(ActorId, Vec<usize>, PlaceEntry, Option<f64>)> =
        Vec::with_capacity(pack.posts.len());
    for (index, raw) in pack.posts.iter().enumerate() {
        let actor = person(world, format_args!("posts[{index}].actor"), &raw.actor)?;
        let legs = world.characters[&actor].state.daily_round.len();
        if !(1..=legs).contains(&raw.leg) {
            return Err(format!(
                "posts[{index}].leg {} is not a leg of {actor}'s round, which has {legs}",
                raw.leg
            ));
        }
        // One recorded edit per person, which points one place: a person
        // posted again is posted there again, on another leg.
        if let Some((_, posted, entry, leash)) =
            posts.iter_mut().find(|(earlier, ..)| *earlier == actor)
        {
            if entry.id.as_str() != raw.id
                || entry.name != raw.name
                || entry.point != Vec3::from_array(raw.at)
            {
                return Err(format!(
                    "posts[{index}].actor '{actor}' already has a post in this pack, '{}', \
                     and every leg of theirs it posts goes there",
                    entry.id
                ));
            }
            if *leash != raw.leash_m {
                return Err(format!(
                    "posts[{index}].leash_m differs from the leash of the earlier post for \
                     '{actor}'"
                ));
            }
            if posted.contains(&raw.leg) {
                return Err(format!("posts[{index}].leg {} is posted twice", raw.leg));
            }
            posted.push(raw.leg);
            continue;
        }
        let Ok(id) = PlaceId::new(raw.id.as_str()) else {
            return Err(format!("posts[{index}].id '{}' is not a place id", raw.id));
        };
        if let Some(leash) = raw
            .leash_m
            .filter(|leash| !(leash.is_finite() && *leash >= 0.0))
        {
            return Err(format!(
                "posts[{index}].leash_m {leash} is not a leash: metres, 0 or more"
            ));
        }
        if world.places.get(&id).is_some() || posts.iter().any(|(_, _, entry, _)| entry.id == id) {
            return Err(format!("posts[{index}].id '{id}' is already a place"));
        }
        let Some(nav) = world.nav.as_deref() else {
            return Err(format!(
                "posts[{index}] needs a street graph, and this world has none"
            ));
        };
        let at = Vec3::from_array(raw.at);
        if nav.on_layer(at).is_none() && (off_plane(at) || !nav.is_walkable(at.x, at.z)) {
            return Err(format!(
                "posts[{index}].at {:?} is neither on the rooms layer nor walkable street",
                raw.at
            ));
        }
        // A round walks to the node its leg's point snaps to, and is there
        // only within the arrival radius of the point itself.
        let walked_to = nav
            .on_layer(at)
            .or_else(|| nav.nearest_node(at.x, at.z))
            .map(|node| nav.node_point(node));
        if walked_to.is_none_or(|point| point.distance(at) > ROUND_ARRIVE_RADIUS_M) {
            return Err(format!(
                "posts[{index}].at {:?} is more than {ROUND_ARRIVE_RADIUS_M} m from the nearest \
                 node a round walks to",
                raw.at
            ));
        }
        posts.push((
            actor,
            vec![raw.leg],
            PlaceEntry {
                id,
                name: raw.name.clone(),
                point: at,
                ward: None,
                coarse: false,
            },
            raw.leash_m,
        ));
    }

    let mut keys: Vec<(ActorId, &str)> = Vec::with_capacity(pack.keys.len());
    for (index, raw) in pack.keys.iter().enumerate() {
        let holder = person(world, format_args!("keys[{index}].holder"), &raw.holder)?;
        if raw.pattern.trim().is_empty() {
            return Err(format!(
                "keys[{index}].pattern is empty: a key is cut to fit a lock"
            ));
        }
        keys.push((holder, raw.pattern.as_str()));
    }
    let mut purses: Vec<(ActorId, u32)> = Vec::with_capacity(pack.sparks.len());
    for (index, raw) in pack.sparks.iter().enumerate() {
        let holder = person(world, format_args!("sparks[{index}].holder"), &raw.holder)?;
        if raw.quantity == 0 {
            return Err(format!(
                "sparks[{index}].quantity is 0: a purse row puts sparks in somebody's purse"
            ));
        }
        purses.push((holder, raw.quantity));
    }

    let mut owners: Vec<(&str, Owned)> = Vec::with_capacity(pack.owners.len());
    for (index, raw) in pack.owners.iter().enumerate() {
        let furniture = raw.furniture.as_str();
        piece_or_door(world, format_args!("owners[{index}].furniture"), furniture)?;
        if world.things.owners.contains_key(furniture)
            || owners.iter().any(|(earlier, _)| *earlier == furniture)
        {
            return Err(format!(
                "owners[{index}].furniture '{furniture}' already has an owner"
            ));
        }
        let owner = person(world, format_args!("owners[{index}].owner"), &raw.owner)?;
        if let Some(hours) = raw.leave_hours
            && !(hours.is_finite() && hours > 0.0)
        {
            return Err(format!(
                "owners[{index}].leave_hours {hours} must be a positive number of hours, or null \
                 for an owner who will not have '{furniture}' searched"
            ));
        }
        let mut withdraw_when = Vec::with_capacity(raw.withdraw_when.len());
        for fact in &raw.withdraw_when {
            let fact = FactId::from_raw(fact.as_str());
            if world.knowledge.key_of(&fact).is_none()
                && !specs.iter().any(|spec| spec.id == fact)
                && !late.contains(&fact)
            {
                return Err(format!(
                    "owners[{index}].withdraw_when '{fact}' is not a fact of this pack or this \
                     world"
                ));
            }
            withdraw_when.push(fact);
        }
        owners.push((
            furniture,
            Owned {
                owner,
                leave_hours: raw.leave_hours,
                withdraw_when,
            },
        ));
    }

    // Leave already given stands as leave asked for does, and runs from the
    // opening. It is its piece's owner's to give, whether this world or this
    // pack says whose the piece is.
    let mut grants: Vec<Grant> = Vec::with_capacity(pack.grants.len());
    for (index, raw) in pack.grants.iter().enumerate() {
        let to = person(world, format_args!("grants[{index}].to"), &raw.to)?;
        let furniture = raw.furniture.as_str();
        piece_or_door(world, format_args!("grants[{index}].furniture"), furniture)?;
        let owner = world
            .things
            .owners
            .get(furniture)
            .or_else(|| {
                owners
                    .iter()
                    .find(|(piece, _)| *piece == furniture)
                    .map(|(_, owned)| owned)
            })
            .map(|owned| &owned.owner);
        match owner {
            None => {
                return Err(format!(
                    "grants[{index}].furniture '{furniture}' is nobody's: leave is an owner's to \
                     give"
                ));
            }
            Some(owner) if *owner == to => {
                return Err(format!(
                    "grants[{index}].to '{to}' owns '{furniture}' and needs nobody's leave"
                ));
            }
            Some(_) => {}
        }
        if !(raw.hours.is_finite() && raw.hours > 0.0) {
            return Err(format!(
                "grants[{index}].hours {} must be a positive number of hours",
                raw.hours
            ));
        }
        let Some(time) = world.current_time else {
            return Err(format!("grants[{index}] needs a clock to date it by"));
        };
        grants.push(Grant {
            to,
            scope: furniture.to_string(),
            until: time.game_days() + raw.hours / 24.0,
            withdrawn: false,
        });
    }

    let mut memories: Vec<(ActorId, &str)> = Vec::with_capacity(pack.memories.len());
    for (index, raw) in pack.memories.iter().enumerate() {
        let actor = person(world, format_args!("memories[{index}].actor"), &raw.actor)?;
        let text = raw.text.trim();
        if text.is_empty() {
            return Err(format!("memories[{index}].text is empty"));
        }
        if text.chars().count() > MEMORY_MAX_CHARS {
            return Err(format!(
                "memories[{index}].text is longer than {MEMORY_MAX_CHARS} characters"
            ));
        }
        memories.push((actor, text));
    }

    let mut things: Vec<(Lying<'_>, StockSpec, Option<Text>, Option<ActorId>)> =
        Vec::with_capacity(pack.things.len());
    for (index, raw) in pack.things.iter().enumerate() {
        if pack.things[..index]
            .iter()
            .any(|earlier| earlier.id == raw.id)
        {
            return Err(format!(
                "things[{index}].id '{}' is already a thing of this pack",
                raw.id
            ));
        }
        let lying = match (&raw.furniture, &raw.held_by) {
            (Some(furniture), None) => {
                piece(world, format_args!("things[{index}].in"), furniture)?;
                Lying::In(furniture)
            }
            (None, Some(holder)) => Lying::HeldBy(person(
                world,
                format_args!("things[{index}].held_by"),
                holder,
            )?),
            _ => {
                return Err(format!(
                    "things[{index}] of '{}' lies in a piece of furniture or in somebody's \
                     hands: give `in` or `held_by`, and not both",
                    raw.id
                ));
            }
        };
        let kind = ItemKind::from_raw(raw.kind.as_str());
        let Some(def) = world.item_catalog.get(&kind) else {
            return Err(format!(
                "things[{index}].kind '{kind}' is not a kind of the item catalog"
            ));
        };
        let text = match (&raw.title, &raw.text) {
            (None, None) => None,
            (Some(title), Some(body)) if !def.stackable => Some(Text {
                title: title.clone(),
                body: body.clone(),
            }),
            (Some(_), Some(_)) => {
                return Err(format!(
                    "things[{index}].text is on '{kind}', a kind that stacks: the words of a \
                     document belong to one thing"
                ));
            }
            _ => {
                return Err(format!(
                    "things[{index}] needs a title and a text together, or neither"
                ));
            }
        };
        // Taken back in code, so never by the player, whose hands are their
        // own, and one thing, which no stack it merges into can swallow.
        let keeper = match &raw.keeper {
            None => None,
            Some(keeper) => {
                let keeper = person(world, format_args!("things[{index}].keeper"), keeper)?;
                if world.is_player(&keeper) {
                    return Err(format!(
                        "things[{index}].keeper of '{}' is the player, who takes nothing back \
                         but by their own hand",
                        raw.id
                    ));
                }
                if def.stackable {
                    return Err(format!(
                        "things[{index}].keeper of '{}' keeps a kind that stacks: a kept thing \
                         is one thing",
                        raw.id
                    ));
                }
                Some(keeper)
            }
        };
        let stock = StockSpec {
            kind,
            metadata: BTreeMap::from([(DISPLAY_METADATA_KEY.to_string(), raw.display.clone())]),
            quantity: 1,
        };
        things.push((lying, stock, text, keeper));
    }

    // Each errand with the index of its thing, whose id is known only once it
    // is laid, and the piece it lies in.
    let mut errands: Vec<(usize, &str, ActorId, &RawErrand, Option<Warned>, f64, f64)> =
        Vec::with_capacity(pack.errands.len());
    for (index, raw) in pack.errands.iter().enumerate() {
        let actor = person(world, format_args!("errands[{index}].actor"), &raw.actor)?;
        let character = &world.characters[&actor];
        if !character.control().is_llm() || character.state.daily_round.is_empty() {
            return Err(format!(
                "errands[{index}].actor '{actor}' is nobody whose round the city walks"
            ));
        }
        if world
            .things
            .errands
            .iter()
            .any(|errand| errand.actor == actor)
            || errands.iter().any(|(_, _, earlier, ..)| *earlier == actor)
        {
            return Err(format!(
                "errands[{index}].actor '{actor}' already has an errand"
            ));
        }
        let office = office(format_args!("errands[{index}].office"), &raw.office)?;
        let Some(thing) = pack.things.iter().position(|thing| thing.id == raw.thing) else {
            return Err(format!(
                "errands[{index}].thing '{}' is not a thing of this pack",
                raw.thing
            ));
        };
        let lying = &pack.things[thing];
        let Some(from) = lying.furniture.as_deref() else {
            return Err(format!(
                "errands[{index}].thing '{}' is in somebody's hands: an errand carries a thing \
                 out of a piece of furniture",
                raw.thing
            ));
        };
        // A stack taken out merges into one in hand under that stack's id,
        // and the errand would lose it.
        if world
            .item_catalog
            .get(&ItemKind::from_raw(lying.kind.as_str()))
            .is_some_and(|def| def.stackable)
        {
            return Err(format!(
                "errands[{index}].thing '{}' is of a kind that stacks: an errand carries one thing",
                raw.thing
            ));
        }
        piece(world, format_args!("errands[{index}].to"), &raw.to)?;
        let warned = match &raw.warned {
            None => None,
            Some(warned) => {
                piece(
                    world,
                    format_args!("errands[{index}].warned.put_in"),
                    &warned.put_in,
                )?;
                let fact = FactId::from_raw(warned.fact.as_str());
                if world.knowledge.key_of(&fact).is_none()
                    && !specs.iter().any(|spec| spec.id == fact)
                {
                    return Err(format!(
                        "errands[{index}].warned.fact '{fact}' is not a fact of this pack or this \
                         world"
                    ));
                }
                Some(Warned {
                    fact,
                    put_in: warned.put_in.clone(),
                })
            }
        };
        if let Some(seen) = &raw.watched {
            let fact = FactId::from_raw(seen.fact.as_str());
            let field = format!("errands[{index}].watched");
            let Some(player) = world.player_id() else {
                return Err(format!(
                    "{field} of '{fact}' is what the player sees, and this world has no player"
                ));
            };
            if world.knowledge.key_of(&fact).is_some()
                || specs.iter().any(|spec| spec.id == fact)
                || world
                    .things
                    .methods
                    .iter()
                    .any(|method| method.fact == fact)
                || results.contains(&fact)
                || words.contains(&fact)
                || owned.contains(&fact)
                || world
                    .things
                    .errands
                    .iter()
                    .filter_map(|errand| errand.watched.as_ref())
                    .any(|other| other.fact == fact)
                || pack.errands[..index]
                    .iter()
                    .filter_map(|earlier| earlier.watched.as_ref())
                    .any(|earlier| earlier.fact == seen.fact)
            {
                return Err(format!(
                    "{field}.fact '{fact}' is already taken by another fact"
                ));
            }
            // Checked as the fact row it is installed as.
            let row = serde_json::json!({"id": fact.as_str(), "topic": "law", "said": seen.said,
                "subject": [actor.as_str()], "seeded": [player.as_str()], "decays": false});
            let row: RawFact = serde_json::from_value(row)
                .map_err(|error| format!("{field} does not parse: {error}"))?;
            parse_fact(&row).map_err(|error| format!("{field}: {error}"))?;
        }
        let Some(time) = world.current_time else {
            return Err(format!("errands[{index}] needs a clock to date it by"));
        };
        let due = time.next_ringing(office);
        errands.push((
            thing,
            from,
            actor,
            raw,
            warned,
            due,
            due + office.span_days(),
        ));
    }

    let mut methods: Vec<(ActorId, Way, FactId, String)> =
        Vec::with_capacity(pack.examinations.len());
    for (index, (raw, fact)) in pack.examinations.iter().zip(&results).enumerate() {
        let examiner = person(
            world,
            format_args!("examinations[{index}].examiner"),
            &raw.examiner,
        )?;
        // The ladder is what holds an examiner where they stand.
        let character = &world.characters[&examiner];
        if !character.control().is_llm() || character.state.daily_round.is_empty() {
            return Err(format!(
                "examinations[{index}].examiner '{examiner}' is nobody whose round the city walks"
            ));
        }
        let timed = |minutes: f64| {
            if minutes.is_finite() && minutes > 0.0 {
                Ok(minutes)
            } else {
                Err(format!(
                    "examinations[{index}].game_minutes {minutes} must be a positive number of \
                     game minutes"
                ))
            }
        };
        let way = match (&raw.kinds, &raw.things, raw.game_minutes, &raw.walk) {
            (Some(kinds), None, Some(minutes), None) => {
                let kinds = kinds
                    .each_ref()
                    .map(|kind| ItemKind::from_raw(kind.as_str()));
                let unknown = kinds
                    .iter()
                    .find(|kind| world.item_catalog.get(*kind).is_none());
                if let Some(kind) = unknown {
                    return Err(format!(
                        "examinations[{index}].kinds '{kind}' is not a kind of the item catalog"
                    ));
                }
                Way::How(How::Compare {
                    kinds,
                    minutes: timed(minutes)?,
                })
            }
            (None, Some([first, second]), Some(minutes), None) => {
                let field = format!("examinations[{index}].things");
                let first = one_thing(world, &pack.things, &field, first)?;
                let second = one_thing(world, &pack.things, &field, second)?;
                if first == second {
                    return Err(format!(
                        "{field} names '{}' twice: a comparison sets two things side by side",
                        pack.things[first].id
                    ));
                }
                Way::These {
                    things: [first, second],
                    minutes: timed(minutes)?,
                }
            }
            (None, None, None, Some(walk)) => {
                if walk.what.trim().is_empty() {
                    return Err(format!("examinations[{index}].walk.what is empty"));
                }
                if walk.stops.len() < 2 {
                    return Err(format!(
                        "examinations[{index}].walk.stops has {} stops; a walk goes to one at \
                         least and comes back to its last, where it starts",
                        walk.stops.len()
                    ));
                }
                let Some(nav) = world.nav.as_deref() else {
                    return Err(format!(
                        "examinations[{index}].walk needs a street graph, and this world has none"
                    ));
                };
                let stops = walk
                    .stops
                    .iter()
                    .map(|stop| {
                        let node = nav.rooms().nodes.iter().find(|node| node.id == *stop);
                        node.map(|node| node.at).ok_or_else(|| {
                            format!(
                                "examinations[{index}].walk.stops '{stop}' is not a node of the \
                                 rooms layer"
                            )
                        })
                    })
                    .collect::<Result<Vec<Vec3>, String>>()?;
                Way::How(How::Walk {
                    what: walk.what.clone(),
                    stops,
                })
            }
            _ => {
                return Err(format!(
                    "examinations[{index}] needs kinds or things, with game_minutes, to compare, \
                     or a walk, and only one of these"
                ));
            }
        };
        if raw.said.trim().is_empty() {
            return Err(format!("examinations[{index}].said of '{fact}' is empty"));
        }
        if world.knowledge.key_of(fact).is_some()
            || world
                .things
                .methods
                .iter()
                .any(|method| method.fact == *fact)
            || specs.iter().any(|spec| spec.id == *fact)
            || results[..index].contains(fact)
            || watched.contains(fact)
            || words.contains(fact)
        {
            return Err(format!(
                "examinations[{index}].fact '{fact}' is already taken by another fact"
            ));
        }
        // Its result reaches the player's record only through an inquiry.
        if !inquiries.iter().any(|inquiry| inquiry.facts.contains(fact)) {
            return Err(format!(
                "examinations[{index}].fact '{fact}' is listed by no inquiry of this pack; a \
                 comparison's result bears on a matter"
            ));
        }
        methods.push((examiner, way, fact.clone(), raw.said.clone()));
    }

    // What each matter's full finding lets the player search. A piece must be
    // somebody's, in this world or this pack: leave on a finding passes its
    // owner, and anybody may open a piece nobody owns.
    let mut searches: Vec<(usize, Sought<'_>, f64)> = Vec::new();
    for (index, raw) in pack.inquiries.iter().enumerate() {
        let Some(search) = &raw.search else {
            continue;
        };
        let field = format!("inquiries[{index}].search");
        let sought = match (&search.piece, &search.thing) {
            (Some(furniture), None) => {
                piece(world, format_args!("{field}.piece"), furniture)?;
                if !world.things.owners.contains_key(furniture)
                    && !owners.iter().any(|(owned, _)| owned == furniture)
                {
                    return Err(format!(
                        "{field}.piece '{furniture}' is nobody's: anybody may open it already"
                    ));
                }
                Sought::Piece(furniture)
            }
            (None, Some(thing)) => Sought::Thing(one_thing(
                world,
                &pack.things,
                &format!("{field}.thing"),
                thing,
            )?),
            _ => {
                return Err(format!(
                    "{field} of '{}' names a piece or a thing to search, and one of them",
                    raw.id
                ));
            }
        };
        if !(search.hours.is_finite() && search.hours > 0.0) {
            return Err(format!(
                "{field}.hours {} must be a positive number of hours",
                search.hours
            ));
        }
        searches.push((index, sought, search.hours));
    }

    let catalog = FactCatalog::from_specs(specs);
    // Everything `seed` would skip was refused above, so a diagnostic here is
    // the store being full or an item source in nobody's hands, and both are
    // refusals.
    if let Some(line) = catalog.seed(world).into_iter().next() {
        return Err(line);
    }
    for (fact, by, telling) in retellings {
        let id = &catalog.specs()[fact].id;
        let key = world
            .knowledge
            .key_of(id)
            .ok_or_else(|| format!("fact '{id}' was not installed"))?;
        // The telling takes its witnesses' clock. A standing fact has none, so
        // its retelling never cools and is the last thing ordinary gossip
        // crowds out of its holder. News cools from the fact's mint stamp;
        // without it the holder would repeat it at full heat for the whole run.
        let learned_on = world
            .knowledge
            .fact(key)
            .filter(|fact| fact.decays)
            .and_then(|fact| fact.minted_game_days);
        knowledge::learn(world, &by, key, telling, learned_on);
    }
    world.agreements.extend(agreements);

    // A post is in nobody's `places_you_know`: the person walks there because
    // their round says so, and nobody is handed a way to it.
    for (actor, legs, entry, leash_m) in posts {
        let id = entry.id.clone();
        world.places.insert(entry).map_err(|error| error.message)?;
        actions::set_round_leg(world, &actor, &Value::from(legs[0]), &id)
            .map_err(|error| error.message)?;
        if let Some(edit) = world
            .characters
            .get_mut(&actor)
            .and_then(|character| character.state.round_edit.as_mut())
        {
            edit.also = legs[1..].iter().map(|leg| leg - 1).collect();
            edit.leash_m = leash_m;
        }
    }
    for (index, (holder, pattern)) in keys.iter().enumerate() {
        let stock = StockSpec {
            kind: ItemKind::from_raw("key"),
            metadata: BTreeMap::from([("pattern".to_string(), pattern.to_string())]),
            quantity: 1,
        };
        world
            .add_stock(holder, &stock, &format!("case_key:{index}"))
            .map_err(|error| format!("keys[{index}]: {error}"))?;
    }
    for (index, (holder, quantity)) in purses.iter().enumerate() {
        world
            .credit_sparks(holder, *quantity, &format!("case_sparks:{index}"))
            .map_err(|error| format!("sparks[{index}]: {error}"))?;
    }
    for (furniture, owned) in owners {
        world.things.owners.insert(furniture.to_string(), owned);
    }
    let mut laid = Vec::with_capacity(things.len());
    for (index, (lying, stock, text, keeper)) in things.into_iter().enumerate() {
        let operation = format!("case_thing:{index}");
        let id = match lying {
            Lying::In(furniture) => world.place_new(furniture, &stock, &operation),
            Lying::HeldBy(holder) => world.add_stock(&holder, &stock, &operation),
        }
        .map_err(|error| format!("things[{index}]: {error}"))?;
        if let Some(text) = text {
            world.things.texts.insert(id.clone(), text);
        }
        if let Some(keeper) = keeper {
            world.things.keepers.insert(id.clone(), keeper);
        }
        laid.push(id);
    }
    for (thing, from, actor, raw, warned, due, ends) in errands {
        world.things.errands.push(Errand {
            actor,
            item: laid[thing].clone(),
            from: from.to_string(),
            to: raw.to.clone(),
            warned,
            watched: raw.watched.as_ref().map(|seen| Watched {
                fact: FactId::from_raw(seen.fact.as_str()),
                said: seen.said.clone(),
            }),
            due,
            ends,
        });
    }
    world
        .things
        .methods
        .extend(methods.into_iter().map(|(examiner, way, fact, said)| {
            let how = match way {
                Way::How(how) => how,
                Way::These { things, minutes } => How::CompareThese {
                    items: things.map(|thing| laid[thing].clone()),
                    minutes,
                },
            };
            Method {
                examiner,
                how,
                fact,
                said,
            }
        }));
    for (index, sought, hours) in searches {
        let scope = match sought {
            Sought::Piece(furniture) => Scope::Piece(furniture.to_string()),
            Sought::Thing(thing) => Scope::Thing(laid[thing].clone()),
        };
        inquiries[index].search = Some(Search { scope, hours });
    }
    world.inquiries.extend(inquiries);
    for grant in grants {
        let given = &mut world.things.grants;
        given.retain(|other| !(other.to == grant.to && other.scope == grant.scope));
        given.push(grant);
    }
    for (actor, text) in memories {
        let remembered = &mut world
            .characters
            .get_mut(&actor)
            .expect("a person checked above")
            .state
            .memories;
        if !remembered.iter().any(|memory| memory == text) {
            remembered.push(text.to_string());
        }
    }
    // A held matter's order was given and carried out before the world
    // began: the word of it is about, and its subject stands where they are
    // kept, with nothing walking them anywhere.
    let seated = !holds.is_empty();
    for (subject, inquiry_id, station, since, until, surety) in holds {
        let inquiry = world
            .inquiries
            .iter()
            .find(|inquiry| inquiry.id == inquiry_id)
            .expect("installed above");
        let wanted = inquiry.order.clone().expect("a held matter has an order");
        let reviewer = inquiry.reviewer.clone();
        let order = Order::held(inquiry, since, until, &station.name, surety);
        let notice_id = world.notices.raise_order(
            wanted.about,
            wanted.deed,
            Some(format!(
                "{}'s {}",
                since.weekday.label(),
                since.office.label()
            )),
            Some(since.game_days()),
            reviewer,
            subject.clone(),
            order,
        );
        let state = &mut world
            .characters
            .get_mut(&subject)
            .expect("a person checked above")
            .state;
        state.position_m = station.point;
        state.movement = None;
        state.intent = None;
        world
            .custody
            .seed_held(subject, station, notice_id, until.office, until.game_days());
    }
    // A key or a purse is in somebody's hands, which the snapshot shows, as
    // it shows where the held stand.
    if !keys.is_empty() || !purses.is_empty() || !laid.is_empty() || seated {
        world.touch_public_state();
    }
    Ok(())
}

/// Whether `id` is a piece of furniture in this world's rooms layer, or the
/// refusal naming the pack's `field`.
fn piece(world: &World, field: std::fmt::Arguments<'_>, id: &str) -> Result<(), String> {
    let Some(nav) = world.nav.as_deref() else {
        return Err(format!(
            "{field} '{id}' needs the rooms layer, and this world has no street graph"
        ));
    };
    if nav.rooms().furniture(id).is_none() {
        return Err(format!(
            "{field} '{id}' is not a piece of furniture in this world"
        ));
    }
    Ok(())
}

/// Whether `id` is a piece of furniture or a door in this world's rooms
/// layer, and not both, or the refusal naming the pack's `field`.
fn piece_or_door(world: &World, field: std::fmt::Arguments<'_>, id: &str) -> Result<(), String> {
    let Some(nav) = world.nav.as_deref() else {
        return Err(format!(
            "{field} '{id}' needs the rooms layer, and this world has no street graph"
        ));
    };
    let rooms = nav.rooms();
    match (
        rooms.furniture(id).is_some(),
        rooms.thresholds.iter().any(|door| door.id == id),
    ) {
        (true, true) => Err(format!(
            "{field} '{id}' names both a piece of furniture and a door"
        )),
        (false, false) => Err(format!(
            "{field} '{id}' is not a piece of furniture or a door in this world"
        )),
        _ => Ok(()),
    }
}

/// The fact a matter's word goes about as: `<inquiry id>.word`.
pub(crate) fn word_of(inquiry_id: &str) -> FactId {
    FactId::from_raw(format!("{inquiry_id}.word"))
}

/// The word of `inquiries[index]`, checked as a fact row about its subject
/// would be: whom its order names, else whom the order it recalls names.
/// `own` comes exactly with a subject. Its order and recall are checked
/// already.
fn worded(
    world: &World,
    inquiries: &[RawInquiry],
    index: usize,
    word: &RawWord,
) -> Result<Word, String> {
    let raw = &inquiries[index];
    let field = format!("inquiries[{index}].word of '{}'", raw.id);
    let ordered = |id: &str| {
        let this_pack = inquiries.iter().find(|other| other.id == id);
        let earlier = world.inquiries.iter().find(|other| other.id == id);
        let order = this_pack
            .map(|other| &other.order)
            .or(earlier.map(|other| &other.order));
        order?.as_ref().map(|wanted| wanted.subject.clone())
    };
    let subject = raw
        .order
        .as_ref()
        .map(|wanted| wanted.subject.clone())
        .or_else(|| raw.recalls.as_deref().and_then(ordered));
    let id = word_of(&raw.id);
    let mut row = serde_json::json!({"id": id.as_str(), "topic": "law", "said": word.said});
    match (&subject, &word.own) {
        (Some(subject), Some(own)) => {
            row["subject"] = serde_json::json!([subject.as_str()]);
            row["seeded"] = serde_json::json!([subject.as_str()]);
            let own = [(subject.to_string(), Value::from(own.as_str()))];
            row["own"] = serde_json::Map::from_iter(own).into();
        }
        (Some(subject), None) => {
            return Err(format!(
                "{field} needs an own line: it is about '{subject}', who tells it in their own \
                 words"
            ));
        }
        (None, Some(_)) => {
            return Err(format!(
                "{field} has an own line, and the finding orders nobody and recalls no order: \
                 an own line is its subject's"
            ));
        }
        (None, None) => {}
    }
    if world.knowledge.key_of(&id).is_some()
        || world.things.methods.iter().any(|method| method.fact == id)
        || world
            .things
            .errands
            .iter()
            .filter_map(|errand| errand.watched.as_ref())
            .any(|watched| watched.fact == id)
    {
        return Err(format!(
            "{field} goes about as '{id}', which is already taken by another fact"
        ));
    }
    let row: RawFact =
        serde_json::from_value(row).map_err(|error| format!("{field} does not parse: {error}"))?;
    parse_fact(&row).map_err(|error| format!("{field}: {error}"))?;
    Ok(Word {
        said: word.said.clone(),
        own: word.own.clone(),
    })
}

/// The row of the pack's thing `handle`, of a kind that keeps its id from
/// hand to hand, or the refusal naming the pack's `field`: a stack merges
/// into the same stuff in hand and is gone under its own id.
fn one_thing(
    world: &World,
    things: &[RawThing],
    field: &str,
    handle: &str,
) -> Result<usize, String> {
    let Some(index) = things.iter().position(|thing| thing.id == handle) else {
        return Err(format!("{field} '{handle}' is not a thing of this pack"));
    };
    if world
        .item_catalog
        .get(&ItemKind::from_raw(things[index].kind.as_str()))
        .is_some_and(|def| def.stackable)
    {
        return Err(format!(
            "{field} '{handle}' is of a kind that stacks: it names one thing"
        ));
    }
    Ok(index)
}

/// The office `name` names, or the refusal naming the pack's `field`.
fn office(field: std::fmt::Arguments<'_>, name: &str) -> Result<Office, String> {
    Office::from_config_name(name).ok_or_else(|| {
        format!(
            "{field} '{name}' is not an office: try watch, kindling, dayspring, high_wick, \
             waning, lamplight or snuffing"
        )
    })
}

/// A held matter's subject, its inquiry, the station it holds them at, its
/// since and until, and who stands surety for them on what terms.
type Held = (
    ActorId,
    String,
    Station,
    WorldTime,
    WorldTime,
    Option<(ActorId, String)>,
);

/// The name of somebody of this world that `text` says in so many words, if
/// it says one.
fn named_in<'w>(world: &'w World, text: &str) -> Option<&'w str> {
    fn words(text: &str) -> Vec<&str> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect()
    }
    let said = words(text);
    world
        .characters
        .values()
        .map(|character| character.name())
        .find(|name| {
            let name = words(name);
            !name.is_empty()
                && said
                    .windows(name.len())
                    .any(|window| window == name.as_slice())
        })
}

/// `id` as somebody of this world, or the refusal naming the pack's `field`.
fn person(world: &World, field: std::fmt::Arguments<'_>, id: &str) -> Result<ActorId, String> {
    let actor = ActorId::from_raw(id);
    if world.characters.contains_key(&actor) {
        Ok(actor)
    } else {
        Err(format!("{field} '{id}' is not a person in this world"))
    }
}

/// Which of the facts seated on `speaker`'s sheet they could give the player
/// an account of: those an inquiry is about, while the player is in earshot.
///
/// `seated` is cut to [`KNOWN_SHEET_MAX`] before the filter, as
/// [`knowledge::Knowledge::note_seated`] cuts what it keeps. The prompt asks
/// with the whole relevance list and the `recount` verb with the kept one, so
/// the sheet offers the verb for exactly the facts the verb will find.
pub fn recountable(world: &World, speaker: &ActorId, seated: &[FactKey]) -> Vec<FactKey> {
    if world.inquiries.is_empty() || knowledge::player_in_earshot(world, speaker).is_none() {
        return Vec::new();
    }
    let under_inquiry = |fact: &FactId| world.inquiries.iter().any(|i| i.facts.contains(fact));
    seated
        .iter()
        .take(KNOWN_SHEET_MAX)
        .copied()
        .filter(|key| {
            world
                .knowledge
                .fact(*key)
                .is_some_and(|fact| under_inquiry(&fact.id))
        })
        .collect()
}

/// [`knowledge::recount`] for each of `keys`: the words of every account
/// recorded, or the first refusal when none was. A refusal has therefore
/// recorded nothing, whichever key it came from.
pub(crate) fn recount_all(
    world: &mut World,
    speaker: &ActorId,
    keys: &[FactKey],
) -> Result<Vec<String>, &'static str> {
    let mut words = Vec::new();
    let mut refusal = None;
    for key in keys {
        match knowledge::recount(world, speaker, *key) {
            Ok(word) => words.push(word),
            Err(reason) => refusal = refusal.or(Some(reason)),
        }
    }
    match refusal {
        Some(reason) if words.is_empty() => Err(reason),
        _ => Ok(words),
    }
}

/// The player's ask control: `target` gives their account of every fact of one
/// inquiry that they hold, and nothing is said aloud. Within arm's reach they
/// also hand over, or lend, what the matter asks of them ([`handed_over`]).
///
/// It records through [`knowledge::recount`], exactly as the `recount` verb
/// does after a spoken answer, so asking by the control and asking in words
/// leave the same account. The target is told they were asked. Each thing
/// handed over goes whole from their hands to the player's, everyone in
/// earshot sees it taken, and the target is told why; a lent one comes with
/// how to give it back. Nothing is held out again by itself: the player asks
/// each time. A refusal, when there is neither an account to give nor
/// anything to hand over, names its own reason, a leave on the finding that
/// ran out among them, and leaves the world as it was.
pub fn ask(world: &mut World, target: &ActorId, inquiry_id: &str) -> Result<String, ActionError> {
    let Some(inquiry) = world.inquiries.iter().find(|i| i.id == inquiry_id) else {
        return Err(ActionError::new(
            ActionErrorCode::InvalidAction,
            "nobody is looking into any such matter",
        ));
    };
    let (Some(player), Some(them)) = (world.player_id(), world.characters.get(target)) else {
        return Err(ActionError::new(
            ActionErrorCode::UnknownTarget,
            "there is nobody by that id to ask",
        ));
    };
    let player = player.clone();
    let you = &world.characters[&player];
    let name = cap_first(&identify(you, them));
    if knowledge::player_in_earshot(world, target).is_none() {
        return Err(ActionError::new(
            ActionErrorCode::OutOfRange,
            format!("{name} is too far to ask"),
        ));
    }
    let keys: Vec<FactKey> = inquiry
        .facts
        .iter()
        .filter_map(|fact| world.knowledge.key_of(fact))
        .filter(|key| knowledge::holds_key(world, target, *key).is_some())
        .collect();
    let (wanted, withheld) = handed_over(world, target, inquiry);
    let (handed, unreached) = if within_hands_reach(world, you.position_m(), them.position_m()) {
        (wanted, None)
    } else {
        let first = wanted
            .first()
            .map(|(item, _)| things::object_name(world, item));
        (Vec::new(), first)
    };
    // What follows "but" after an account, and the refusal without one.
    let withheld = withheld.map(|withheld| match withheld {
        Withheld::Kept(piece) => (
            format!("will not give up the key to {piece} until done with it"),
            format!("{name} will not give up the key to {piece} until done with it"),
        ),
        Withheld::Lapsed(why) => (why.clone(), why),
    });
    if keys.is_empty() && handed.is_empty() {
        return Err(match (unreached, withheld) {
            (Some(thing), _) => ActionError::new(
                ActionErrorCode::OutOfRange,
                format!("{name} is out of reach to hand you the {thing}"),
            ),
            (None, Some((_, refusal))) => ActionError::new(ActionErrorCode::InvalidAction, refusal),
            (None, None) => ActionError::new(
                ActionErrorCode::InvalidAction,
                format!("{name} has nothing to tell you about that"),
            ),
        });
    }
    let title = inquiry.title.clone();
    let asker = identify(them, you);
    let from = identify(you, them);
    let at = you.position_m();

    let (mut given, mut lent_out) = (Vec::new(), Vec::new());
    for (item, lent) in handed {
        let stack = &world.items[&item];
        let quantity = stack.quantity;
        let noun = actions::counted_noun(world, stack, quantity);
        let operation = format!("ask_hand:{}:{item}", world.event_sequence + 1);
        world
            .transfer_item_quantity(target, &player, &item, quantity, &operation)
            .map_err(actions::inventory_action_error)?;
        let recipients = world.characters_within(at, HEARING_RADIUS_M, Some(&player));
        let mut event = DomainEvent::world_event(
            "take_thing",
            player.clone(),
            Some(target.clone()),
            Some(item),
            quantity,
            at,
            recipients,
        );
        event.text = Some(format!("the {noun} from {from}"));
        world.emit(event);
        let told = if lent {
            format!(
                "You lent {asker} the {noun}, which they need for \"{title}\". It is yours, and is \
                 to come back to you."
            )
        } else {
            format!(
                "{} took the {noun} from your hands, as the finding on \"{title}\" gives them \
                 leave to.",
                cap_first(&asker)
            )
        };
        world
            .characters
            .get_mut(target)
            .expect("the target was found above")
            .notify_percept(told);
        if lent {
            lent_out.push(format!("the {noun}"));
        } else {
            given.push(format!("the {noun}"));
        }
    }
    let handing = handing(&given, &lent_out);
    if handing.is_some() {
        world.touch_public_state();
        world.assert_invariants();
    }

    // What was handed over stands whether or not an account follows it.
    let words = match recount_all(world, target, &keys) {
        Ok(words) => words,
        Err(reason) if handing.is_none() => {
            return Err(ActionError::new(ActionErrorCode::InvalidAction, reason));
        }
        Err(_) => Vec::new(),
    };
    if words.is_empty() {
        let handing = handing.expect("nothing to tell and nothing handed is refused above");
        return Ok(format!("{name} {handing}"));
    }
    world
        .characters
        .get_mut(target)
        .expect("the target was found above")
        .notify_percept(format!(
            "{} asked you about \"{title}\", and you told them what you know of it.",
            cap_first(&asker)
        ));
    let told = format!("{name} tells you: \"{}\"", words.join("\" and \""));
    Ok(if let Some(handing) = handing {
        format!("{told}, and {handing}")
    } else if let Some(thing) = unreached {
        format!("{told}, but is out of reach to hand you the {thing}")
    } else if let Some((but, _)) = withheld {
        format!("{told}, but {but}")
    } else {
        told
    })
}

/// "hands you the key", "lends you the docket; hold it out to them when you
/// are done", or both, for what was given and what was lent. `None` for
/// nothing.
fn handing(given: &[String], lent: &[String]) -> Option<String> {
    let hands = (!given.is_empty()).then(|| format!("hands you {}", given.join(" and ")));
    let lends = (!lent.is_empty()).then(|| {
        let it = if lent.len() == 1 { "it" } else { "each" };
        format!(
            "lends you {}; hold {it} out to them when you are done",
            lent.join(" and ")
        )
    });
    match (hands, lends) {
        (Some(hands), Some(lends)) => Some(format!("{hands}, and {lends}")),
        (hands, lends) => hands.or(lends),
    }
}

/// Why the leave on a matter's finding hands over nothing that it would: the
/// key to a piece is kept until the errand's thing is put in it (the piece's
/// name), or the leave ran out (the refusal in [`things::may_open`]'s words).
enum Withheld {
    Kept(String),
    Lapsed(String),
}

/// What `target` hands the player, asked about `inquiry`, each with whether
/// it is lent. Under the matter's live leave on its finding: the thing it lets
/// the player search for, whole and free in their hands, or, for a locked
/// piece of theirs it lets the player search, the key to it in their hands,
/// unless they are carrying their errand's thing to that piece: then why they
/// keep it until it is put there comes back instead, as it does when the leave
/// has run out. And each thing they keep, whole and free in their hands, that
/// a comparison of two named things needs whose finding the matter lists,
/// unless they are to make that comparison themselves.
fn handed_over(
    world: &World,
    target: &ActorId,
    inquiry: &Inquiry,
) -> (Vec<(ItemId, bool)>, Option<Withheld>) {
    if world.is_player(target) {
        return (Vec::new(), None);
    }
    let mut handed: Vec<(ItemId, bool)> = Vec::new();
    let mut withheld = None;
    if let (Some(search), Some(until)) = (&inquiry.search, things::leave_of(inquiry)) {
        let (item, name, carrying) = match &search.scope {
            Scope::Thing(item) => (
                Some(item.clone()).filter(|item| things::in_hand(world, target, item)),
                format!("the {}", things::object_name(world, item)),
                false,
            ),
            Scope::Piece(furniture) => {
                let key = world
                    .things
                    .owners
                    .get(furniture)
                    .filter(|owned| owned.owner == *target)
                    .and_then(|_| {
                        world
                            .nav
                            .as_deref()?
                            .rooms()
                            .furniture(furniture)?
                            .lock
                            .as_deref()
                    })
                    .and_then(|pattern| world.usable_key(target, pattern));
                (
                    key,
                    things::piece_name(world, furniture),
                    things::carrying_to(world, target, furniture),
                )
            }
        };
        match item {
            None => {}
            Some(_) if !things::live(world, until) => {
                withheld = Some(Withheld::Lapsed(format!(
                    "your leave on the finding to search {name} ran out at {}",
                    things::clock_stamp(until)
                )));
            }
            Some(_) if carrying => withheld = Some(Withheld::Kept(name)),
            Some(item) => handed.push((item, false)),
        }
    }
    for method in &world.things.methods {
        let How::CompareThese { items, .. } = &method.how else {
            continue;
        };
        if method.examiner == *target || !inquiry.facts.contains(&method.fact) {
            continue;
        }
        for item in items {
            if world.things.keepers.get(item) == Some(target)
                && things::in_hand(world, target, item)
                && !handed.iter().any(|(already, _)| already == item)
            {
                handed.push((item.clone(), true));
            }
        }
    }
    (handed, withheld)
}

/// The player's lodge control: hand accounts out of their notes to the
/// reviewer of one inquiry, to be read at the next ringing of the reviewer's
/// office.
///
/// Each of `picks` names an account by its fact and its speaker. It is copied
/// as it stands, so the review reads what was handed over and nothing its
/// speaker says afterwards. Everything is checked before anything is lodged: a
/// refusal names its own reason and leaves the world as it was. An account the
/// reviewer already has is passed over, and a bundle with nothing new in it is
/// refused.
///
/// A bundle already awaiting its review keeps its date. Lodging after a
/// finding sets a new date, and the whole bundle is read again. Lodging with
/// a matter an agreement withholds breaches it ([`crate::agreements::breach`]),
/// and the reply says whose agreement that breaks.
pub fn lodge(
    world: &mut World,
    inquiry_id: &str,
    picks: &[(FactId, ActorId)],
) -> Result<String, ActionError> {
    let refuse = |code, message: &str| Err(ActionError::new(code, message));
    let Some(index) = world.inquiries.iter().position(|i| i.id == inquiry_id) else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "nobody is looking into any such matter",
        );
    };
    let inquiry = &world.inquiries[index];
    if picks.is_empty() {
        return refuse(
            ActionErrorCode::InvalidArguments,
            "pick at least one account to lodge",
        );
    }
    let (Some(player), Some(them)) = (world.player_id(), world.characters.get(&inquiry.reviewer))
    else {
        return refuse(ActionErrorCode::UnknownTarget, "there is nobody to take it");
    };
    let reviewer = cap_first(&identify(&world.characters[player], them));
    if knowledge::player_in_earshot(world, &inquiry.reviewer).is_none() {
        return refuse(
            ActionErrorCode::OutOfRange,
            &format!("{reviewer} is not here to take it"),
        );
    }
    let mut new: Vec<Lodged> = Vec::new();
    for (fact, speaker) in picks {
        if !inquiry.facts.contains(fact) {
            return refuse(
                ActionErrorCode::InvalidAction,
                "that account is about another matter",
            );
        }
        let Some(account) = world
            .knowledge
            .player_learned
            .get(fact)
            .and_then(|receipt| receipt.accounts.iter().find(|a| a.speaker == *speaker))
        else {
            return refuse(
                ActionErrorCode::InvalidArguments,
                "there is no such account in your notes",
            );
        };
        let same = |lodged: &Lodged| lodged.fact == *fact && lodged.speaker == *speaker;
        if !inquiry.lodged.iter().chain(&new).any(same) {
            new.push(Lodged {
                fact: fact.clone(),
                speaker: speaker.clone(),
                origin: account.origin.clone(),
                view: account.view.clone(),
            });
        }
    }
    if new.is_empty() {
        return refuse(
            ActionErrorCode::InvalidAction,
            &format!("{reviewer} already has those"),
        );
    }
    let Some(time) = world.current_time else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there is no clock to set a review by",
        );
    };
    let taken = counted(new.len(), "account");
    // A bundle already awaiting its review keeps its date, which a pack's
    // pre-lodged matter may have set days ahead: say which day it falls on.
    let due = inquiry
        .review_due
        .unwrap_or_else(|| time.next_ringing(inquiry.review_office));
    let when = ringing(inquiry.review_office, due, Some(time));
    let lodged = format!(
        "{} lodged {taken} with you about \"{}\". You will review what you have been given at \
         {when}.",
        cap_first(&identify(them, &world.characters[player])),
        inquiry.title
    );

    let inquiry = &mut world.inquiries[index];
    inquiry.lodged.extend(new);
    inquiry.review_due = Some(due);
    world
        .characters
        .get_mut(&inquiry.reviewer)
        .expect("the reviewer was found above")
        .notify_percept(lodged);
    let breaks = crate::agreements::breach(
        world,
        &[inquiry_id.to_string()],
        None,
        "an account of a withheld matter was lodged",
    );
    Ok(format!(
        "{reviewer} takes {taken}; the review is at {when}{breaks}"
    ))
}

/// The player's tell control: hand accounts out of their notes to `target`,
/// who is in earshot, and who holds each fact from then on as the player told
/// it.
///
/// Each of `picks` names an account by its fact and its speaker, and every
/// one is checked before anybody is told. The target learns it one remove
/// beyond the player's own receipt, from the player, in the account's version
/// and at a heat that never cools, the shape of a pack's retold row: an
/// inquiry's facts are standing, so nothing told is news, and the telling is
/// the last thing ordinary gossip crowds out of its holder. A telling that
/// changes nothing for anybody, as to a witness or to somebody already told,
/// is refused. Telling what a matter an agreement withholds turns on, to
/// anybody but that agreement's payer, breaches it, and the reply says so.
pub fn tell(
    world: &mut World,
    target: &ActorId,
    picks: &[(FactId, ActorId)],
) -> Result<String, ActionError> {
    let refuse = |code, message: &str| Err(ActionError::new(code, message));
    if picks.is_empty() {
        return refuse(
            ActionErrorCode::InvalidArguments,
            "pick at least one account to tell",
        );
    }
    let them = world
        .characters
        .get(target)
        .filter(|_| !world.is_player(target));
    let (Some(player), Some(them)) = (world.player_id(), them) else {
        return refuse(
            ActionErrorCode::UnknownTarget,
            "there is nobody by that id to tell",
        );
    };
    let player = player.clone();
    let named = identify(&world.characters[&player], them);
    let name = cap_first(&named);
    let teller = cap_first(&identify(them, &world.characters[&player]));
    if knowledge::player_in_earshot(world, target).is_none() {
        return refuse(
            ActionErrorCode::OutOfRange,
            &format!("{name} is too far to tell"),
        );
    }
    let mut tellings = Vec::with_capacity(picks.len());
    for (fact, speaker) in picks {
        let Some((key, receipt, account)) = world.knowledge.key_of(fact).and_then(|key| {
            let receipt = world.knowledge.player_learned.get(fact)?;
            let account = receipt.accounts.iter().find(|a| a.speaker == *speaker)?;
            Some((key, receipt, account))
        }) else {
            return refuse(
                ActionErrorCode::InvalidArguments,
                "there is no such account in your notes",
            );
        };
        let telling = Telling {
            hops: receipt.hops.saturating_add(1),
            from: Some(player.clone()),
            heat: 1.0,
            view: account.view.clone(),
        };
        tellings.push((fact, key, telling, account.word.clone()));
    }

    let mut told = Vec::new();
    let mut words = Vec::new();
    for (fact, key, telling, word) in tellings {
        let learned = knowledge::learn(world, target, key, telling, None);
        if !matches!(learned, Learned::Refused | Learned::Unchanged) {
            told.push(fact);
            words.push(word);
        }
    }
    if words.is_empty() {
        return refuse(
            ActionErrorCode::InvalidAction,
            &format!("{name} knows that already"),
        );
    }
    let matters: Vec<String> = world
        .inquiries
        .iter()
        .filter(|inquiry| inquiry.facts.iter().any(|fact| told.contains(&fact)))
        .map(|inquiry| inquiry.id.clone())
        .collect();
    let breaks = crate::agreements::breach(
        world,
        &matters,
        Some(target),
        "an account of a withheld matter was told",
    );
    let said = words.join("\" and \"");
    world
        .characters
        .get_mut(target)
        .expect("the target was found above")
        .notify_percept(format!("{teller} told you: \"{said}\"."));
    Ok(format!("You tell {named}: \"{said}\"{breaks}"))
}

/// What a review held at `held` makes of an inquiry's bundle. It reads the
/// lodged copies and the inquiry's own rule and nothing else, so an account
/// still in the player's notes, or anything its speaker has heard since, has
/// no bearing on it.
///
/// A source is somebody who was there and whom a lodged account traces to: its
/// speaker, or the one person they had it from. Two people repeating one
/// witness are one source, and an account nobody can trace is none. Accounts
/// of one fact that tell it differently want settling by a first-hand one. A
/// matter that turns on every one of its facts wants an account that traces
/// to somebody of each, and still as many sources as it needs.
pub fn evaluate(inquiry: &Inquiry, held: WorldTime) -> Finding {
    let sources: BTreeSet<&ActorId> = inquiry
        .lodged
        .iter()
        .filter_map(|lodged| lodged.origin.as_ref())
        .collect();
    let unaccounted = if inquiry.every_fact {
        inquiry
            .facts
            .iter()
            .filter(|fact| {
                !inquiry
                    .lodged
                    .iter()
                    .any(|lodged| lodged.fact == **fact && lodged.origin.is_some())
            })
            .count()
    } else {
        0
    };
    let unsettled = inquiry.facts.iter().any(|fact| {
        let of_fact: Vec<&Lodged> = inquiry
            .lodged
            .iter()
            .filter(|lodged| lodged.fact == *fact)
            .collect();
        let disagree = of_fact.iter().any(|lodged| lodged.view != of_fact[0].view);
        let first_hand = of_fact
            .iter()
            .any(|lodged| lodged.origin.as_ref() == Some(&lodged.speaker));
        disagree && !first_hand
    });
    let count = |n: usize| u8::try_from(n).unwrap_or(u8::MAX);
    let mut missing = Vec::new();
    if sources.len() < usize::from(inquiry.sources_needed) {
        missing.push(Support::IndependentSource);
    }
    if unaccounted > 0 {
        missing.push(Support::Unaccounted(count(unaccounted)));
    }
    if unsettled {
        missing.push(Support::SettlingWord);
    }
    Finding {
        held,
        accounts: count(inquiry.lodged.len()),
        sources: count(sources.len()),
        missing,
    }
}

/// Hold every review that has come due: read the bundle, record the finding
/// and tell the reviewer. A matter's first full finding then gives its order
/// or recalls one ([`crate::orders`]), and puts its word about
/// ([`put_word_about`]). Returns one diagnostic line for each review held,
/// one for what became of each order, and one for each word put about.
///
/// The engine calls this on every poll. A review's date is a position on the
/// calendar, saved with its inquiry and cleared here, and that is the whole of
/// the once-only guard: neither a change of clock rate nor a restore can hold
/// a review twice or pass one by. Nobody has to be anywhere for it to happen.
pub fn hold_reviews(world: &mut World) -> Vec<String> {
    if world.inquiries.is_empty() {
        return Vec::new();
    }
    let Some(time) = world.current_time else {
        return Vec::new();
    };
    let now = time.game_days();
    let mut lines = Vec::new();
    let mut full: Vec<usize> = Vec::new();
    for (index, inquiry) in world.inquiries.iter_mut().enumerate() {
        if !inquiry.review_due.is_some_and(|due| due <= now) {
            continue;
        }
        let finding = evaluate(inquiry, time);
        let text = finding_text(inquiry, &finding);
        // A matter gives its order, or its recall, once: a review of more
        // accounts lodged after a full finding finds it again and orders
        // nothing new, however long ago the order was carried out and its
        // word died down.
        let was_full = inquiry
            .finding
            .as_ref()
            .is_some_and(|finding| finding.missing.is_empty());
        if finding.missing.is_empty() && !was_full {
            full.push(index);
        }
        inquiry.review_due = None;
        inquiry.finding = Some(finding);
        lines.push(format!(
            "[inquiry] review of '{}' held at {}: {text}",
            inquiry.id,
            stamp(time.office, time.day)
        ));
        if let Some(reviewer) = world.characters.get_mut(&inquiry.reviewer) {
            reviewer.notify_percept(format!(
                "You have reviewed the accounts lodged with you about \"{}\". Your finding: \
                 {text}",
                inquiry.title
            ));
        }
    }
    for index in full {
        lines.extend(crate::orders::issue(world, index, now));
        lines.extend(crate::orders::recall(world, index, now));
        lines.extend(put_word_about(world, index, now));
    }
    lines
}

/// The word of `world.inquiries[index]`'s first full finding, if it has one,
/// goes about from its reviewer as `<id>.word`: news of the law, minted where
/// the reviewer stands, so it is in that ward's air for anybody to pick up.
/// It is told to the people the finding concerns: the speakers of the lodged
/// accounts, the player aside, and the subject of the order it recalls. The
/// reviewer holds it as one who was there, and so does its subject when they
/// are one of those people, in their own words; each of the rest has it from
/// the reviewer at one remove. A word already about mints nothing. Returns the
/// line to log.
fn put_word_about(world: &mut World, index: usize, now: f64) -> Option<String> {
    let inquiry = &world.inquiries[index];
    let word = inquiry.word.clone()?;
    let reviewer = inquiry.reviewer.clone();
    let at = world.characters.get(&reviewer)?.position_m();
    let recalled = inquiry.recalls.as_deref().and_then(|target| {
        let order = world.inquiries.iter().find(|other| other.id == target)?;
        order.order.as_ref().map(|wanted| wanted.subject.clone())
    });
    let subject = inquiry
        .order
        .as_ref()
        .map(|wanted| wanted.subject.clone())
        .or_else(|| recalled.clone());
    let mut told: BTreeSet<ActorId> = inquiry
        .lodged
        .iter()
        .map(|lodged| lodged.speaker.clone())
        .filter(|speaker| !world.is_player(speaker))
        .chain(recalled)
        .collect();
    told.remove(&reviewer);
    let id = word_of(&inquiry.id);
    let mut seeded = BTreeSet::from([reviewer.clone()]);
    let mut own = BTreeMap::new();
    if let Some(subject) = &subject
        && told.remove(subject)
    {
        seeded.insert(subject.clone());
        own.extend(word.own.map(|line| (subject.clone(), line)));
    }
    let key = knowledge::mint::install_fact(
        world,
        id.clone(),
        Topic::Law,
        word.said,
        own,
        subject.into_iter().collect(),
        seeded.clone(),
        at,
        GarbleMask::NONE,
        true,
        FactSource::authored(),
        Some(now),
    )?;
    for actor in &told {
        let telling = Telling {
            hops: 1,
            from: Some(reviewer.clone()),
            heat: HOP_LOSS,
            view: FactView::default(),
        };
        knowledge::learn(world, actor, key, telling, Some(now));
    }
    let names = |people: &BTreeSet<ActorId>| {
        people
            .iter()
            .map(ActorId::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    };
    Some(format!(
        "[inquiry] {id} goes about: held by {}, told to {}",
        names(&seeded),
        if told.is_empty() {
            "nobody".to_string()
        } else {
            names(&told)
        }
    ))
}

/// A finding in words: the inquiry's authored one when the bundle lacked
/// nothing, and otherwise what was read and which kinds of support are still
/// wanting. Both the player's record and the reviewer's own memory of the
/// review say it this way.
pub fn finding_text(inquiry: &Inquiry, finding: &Finding) -> String {
    if finding.missing.is_empty() {
        return inquiry.full_finding.clone();
    }
    let wanting: Vec<String> = finding
        .missing
        .iter()
        .map(|support| support.wanting(finding.sources, inquiry.sources_needed))
        .collect();
    format!(
        "Not established. {} read, from {}. Still wanting: {}.",
        counted(finding.accounts.into(), "account"),
        counted(finding.sources.into(), "source"),
        wanting.join("; ")
    )
}

/// A date as the city says it, for anything the player reads: "High Wick,
/// day 3".
pub(crate) fn stamp(office: Office, day: i64) -> String {
    format!("{}, day {day}", office.label())
}

/// When `office` rings at `due` game days, as it is said at `now`: the office
/// alone on the day it rings, and with its day before then, "the Waning, day
/// 3".
pub(crate) fn ringing(office: Office, due: f64, now: Option<WorldTime>) -> String {
    let day = due.floor() as i64;
    match now {
        Some(now) if day > now.day => stamp(office, day),
        _ => office.label().to_string(),
    }
}

/// "no sources", "1 account", "2 accounts".
pub(crate) fn counted(n: usize, noun: &str) -> String {
    match n {
        0 => format!("no {noun}s"),
        1 => format!("1 {noun}"),
        _ => format!("{n} {noun}s"),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use serde_json::{Value, json};

    use super::*;
    use crate::character::{Character, CharacterSheet, Control, EconomicClass, Presence};
    use crate::clock::WorldClock;
    use crate::nav::NavData;

    fn actor(id: &str) -> ActorId {
        ActorId::from_raw(id)
    }

    fn body(id: &str, control: Control) -> Character {
        Character::from_sheet(CharacterSheet {
            pockets: Vec::new(),
            frontbutt: None,
            id: actor(id),
            name: id.to_string(),
            control,
            back_story: String::new(),
            location_description: String::new(),
            appearance: Default::default(),
            voice_key: None,
            position_m: Vec3::new(0.0, 0.91, 0.0),
            facing_yaw: 0.0,
            holds: Vec::new(),
            goal: crate::GOAL_NONE.into(),
            memories: Vec::new(),
            knows: BTreeSet::new(),
            lore: None,
            presence: Presence::InCity,
            presence_epoch: 0,
            economic_class: EconomicClass::Resident,
        })
    }

    /// A hermetic world of four: two witnesses, a listener and a reviewer.
    fn world() -> World {
        let mut world = World::new();
        for id in ["ada", "bem", "cob", "rev"] {
            world.add_character(body(id, Control::Llm));
        }
        world
    }

    /// [`world`] with the pack in it and a player standing among the four.
    fn asked_world() -> World {
        let mut world = world();
        world.add_character(body("player", Control::Player));
        install(&mut world, &pack().to_string()).expect("the pack installs");
        world
    }

    fn step_away(world: &mut World, id: &str) {
        world
            .characters
            .get_mut(&actor(id))
            .expect("they are in the world")
            .state
            .position_m
            .x = crate::HEARING_RADIUS_M + 0.5;
    }

    fn pack() -> Value {
        json!({
            "schema_version": 1,
            "facts": [{
                "id": "test.cart",
                "topic": "talk",
                "said": "the cart went over at the ford {day} with nobody on the box",
                "seeded": ["ada", "bem"],
                "day": 0,
                "decays": false
            }],
            "retold": [{"fact": "test.cart", "by": "cob", "from": "ada", "day_offset": -1}],
            "inquiries": [{
                "id": "test_cart",
                "title": "The cart at the ford",
                "reviewer": "rev",
                "review_office": "high_wick",
                "facts": ["test.cart"],
                "sources_needed": 2,
                "finding": "The cart went over by itself."
            }]
        })
    }

    /// The refusal of [`pack`] after `edit`, having checked that the world,
    /// its fact store and inquiries included, is exactly as it was.
    fn refused(edit: impl FnOnce(&mut Value)) -> String {
        let mut world = world();
        let before = world.clone();
        let mut pack = pack();
        edit(&mut pack);
        let error = install(&mut world, &pack.to_string()).expect_err("the pack is refused");
        assert_eq!(world, before, "a refused pack leaves the world alone");
        error
    }

    #[test]
    fn a_good_pack_installs_its_facts_retellings_and_inquiries() {
        let mut world = world();
        install(&mut world, &pack().to_string()).expect("the pack installs");

        let fact = FactId::from_raw("test.cart");
        let witness = knowledge::holds(&world, &actor("ada"), &fact).expect("seeded");
        assert!(witness.is_first_hand());
        let told = knowledge::holds(&world, &actor("cob"), &fact).expect("retold");
        assert_eq!(
            (told.hops, told.from, told.view.day_offset),
            (1, Some(actor("ada")), -1)
        );
        assert!(knowledge::holds(&world, &actor("rev"), &fact).is_none());
        assert_eq!(
            world.inquiries,
            vec![Inquiry {
                id: "test_cart".to_string(),
                title: "The cart at the ford".to_string(),
                reviewer: actor("rev"),
                review_office: Office::HighWick,
                facts: vec![fact],
                sources_needed: 2,
                every_fact: false,
                full_finding: "The cart went over by itself.".to_string(),
                order: None,
                recalls: None,
                search: None,
                word: None,
                lodged: Vec::new(),
                review_due: None,
                finding: None,
            }]
        );
    }

    #[test]
    fn a_pack_with_no_inquiries_may_carry_a_decaying_fact() {
        let mut world = world();
        let pack = json!({
            "schema_version": 1,
            "facts": [{
                "id": "test.ford",
                "topic": "talk",
                "said": "the ford is running high",
                "seeded": ["ada"]
            }]
        });
        install(&mut world, &pack.to_string()).expect("a plain fact pack installs");
        let fact = world
            .knowledge
            .fact_by_id(&FactId::from_raw("test.ford"))
            .expect("installed");
        assert!(fact.decays);
        assert!(world.inquiries.is_empty());
    }

    #[test]
    fn a_pack_already_in_the_world_is_refused() {
        let mut world = world();
        install(&mut world, &pack().to_string()).expect("the first time");
        let before = world.clone();
        let error = install(&mut world, &pack().to_string()).expect_err("not twice");
        assert_eq!(
            error,
            "facts[0].id 'test.cart' is already taken by another fact"
        );
        assert_eq!(world, before);
    }

    #[test]
    fn an_unknown_reviewer_is_refused() {
        let error = refused(|pack| pack["inquiries"][0]["reviewer"] = "zz999".into());
        assert_eq!(
            error,
            "inquiries[0].reviewer 'zz999' is not a person in this world"
        );
    }

    #[test]
    fn an_unknown_seeded_actor_is_refused() {
        let error = refused(|pack| pack["facts"][0]["seeded"][1] = "zz999".into());
        assert_eq!(
            error,
            "facts[0].seeded 'zz999' is not a person in this world"
        );
    }

    #[test]
    fn an_unknown_place_is_refused() {
        let error = refused(|pack| pack["facts"][0]["place"] = "nowhere".into());
        assert_eq!(
            error,
            "facts[0].place 'nowhere' is not an area of this world"
        );
    }

    /// A custody binding is a reference like the others. Bound to the keeping
    /// of nobody, the fact would install and then be dropped as no longer so.
    #[test]
    fn a_custody_source_naming_nobody_is_refused() {
        let error = refused(|pack| pack["facts"][0]["source"] = json!({"custody": "zz999"}));
        assert_eq!(
            error,
            "facts[0].source.custody 'zz999' is not a person in this world"
        );
    }

    /// News somebody was told cools as it does for the one who was there. With
    /// no clock on the retelling its holder would repeat it at full heat for
    /// the whole run.
    #[test]
    fn a_retelling_of_news_cools_with_its_witness() {
        let mut world = world();
        world.current_time = Some(clock().at(0.0));
        let pack = json!({
            "schema_version": 1,
            "facts": [{
                "id": "test.ford",
                "topic": "talk",
                "said": "the ford is running high",
                "seeded": ["ada"]
            }],
            "retold": [{"fact": "test.ford", "by": "cob", "from": "ada", "day_offset": 0}]
        });
        install(&mut world, &pack.to_string()).expect("a plain fact pack installs");

        let fact = FactId::from_raw("test.ford");
        let heat = |who: &str, game_days: f64| {
            knowledge::holds(&world, &actor(who), &fact)
                .expect("they hold the news")
                .heat(Some(game_days))
        };
        let minted = world.current_time.expect("clocked above").game_days();
        assert_eq!(heat("cob", minted), 1.0);
        let next_day = minted + 1.0;
        assert!(heat("cob", next_day) < 1.0, "the retelling cools");
        assert_eq!(heat("cob", next_day), heat("ada", next_day));
    }

    #[test]
    fn a_retelling_from_somebody_who_does_not_hold_the_fact_is_refused() {
        let error = refused(|pack| pack["retold"][0]["from"] = "rev".into());
        assert_eq!(
            error,
            "retold[0].from 'rev' does not hold 'test.cart': seed them, or put the row that tells \
             them first"
        );
        let error = refused(|pack| pack["retold"][0]["by"] = "bem".into());
        assert_eq!(error, "retold[0].by 'bem' already holds 'test.cart'");
    }

    #[test]
    fn a_day_offset_needs_a_dated_fact_that_says_its_day() {
        let error = refused(|pack| {
            pack["facts"][0]["said"] = "the cart went over at the ford".into();
        });
        assert_eq!(
            error,
            "retold[0].day_offset -1 needs 'test.cart' to carry a day and name {day} in its said \
             text"
        );
        let error = refused(|pack| pack["retold"][0]["day_offset"] = 4.into());
        assert_eq!(error, "retold[0].day_offset 4 is outside -3..=3");
    }

    #[test]
    fn an_inquiry_about_a_fact_outside_the_pack_is_refused() {
        let error = refused(|pack| pack["inquiries"][0]["facts"] = json!(["test.other"]));
        assert_eq!(
            error,
            "inquiries[0].facts 'test.other' is not a fact of this pack"
        );
    }

    #[test]
    fn an_inquiry_about_a_decaying_fact_is_refused() {
        let error = refused(|pack| pack["facts"][0]["decays"] = true.into());
        assert_eq!(
            error,
            "inquiries[0].facts 'test.cart' must be a standing authored fact: \"decays\": false \
             and no source binding"
        );
    }

    #[test]
    fn a_duplicate_id_is_refused() {
        let error = refused(|pack| {
            let again = pack["facts"][0].clone();
            pack["facts"].as_array_mut().expect("rows").push(again);
        });
        assert_eq!(
            error,
            "facts[1].id 'test.cart' is already taken by another fact"
        );
        let error = refused(|pack| {
            let again = pack["inquiries"][0].clone();
            pack["inquiries"].as_array_mut().expect("rows").push(again);
        });
        assert_eq!(error, "inquiries[1].id 'test_cart' is already an inquiry");
    }

    #[test]
    fn a_review_office_that_is_no_office_is_refused() {
        let error = refused(|pack| pack["inquiries"][0]["review_office"] = "noon".into());
        assert_eq!(
            error,
            "inquiries[0].review_office 'noon' is not an office: try watch, kindling, dayspring, \
             high_wick, waning, lamplight or snuffing"
        );
    }

    #[test]
    fn sources_needed_is_bounded_by_the_seeded_witnesses() {
        for asked in [0, 3] {
            let error = refused(|pack| pack["inquiries"][0]["sources_needed"] = asked.into());
            assert_eq!(
                error,
                format!(
                    "inquiries[0].sources_needed {asked} must be between 1 and 2, the number of \
                     people seeded with the facts of 'test_cart'"
                )
            );
        }
    }

    #[test]
    fn the_facts_under_inquiry_are_capped() {
        let ids: Vec<String> = (0..=INQUIRY_FACTS_MAX)
            .map(|n| format!("test.fact{n}"))
            .collect();
        let error = refused(|pack| {
            pack["facts"] = ids
                .iter()
                .map(|id| {
                    json!({
                        "id": id,
                        "topic": "talk",
                        "said": "x",
                        "seeded": ["ada"],
                        "decays": false
                    })
                })
                .collect();
            pack["retold"] = json!([]);
            pack["inquiries"][0]["facts"] = json!(ids);
            pack["inquiries"][0]["sources_needed"] = 1.into();
        });
        assert_eq!(
            error,
            "inquiries[0].facts of 'test_cart' brings the world to 33 facts under inquiry; the \
             limit is 32"
        );
    }

    /// The sheet keeps three seats, so a matter seated fourth is one the
    /// speaker was never shown, and neither the row nor the verb may reach it.
    #[test]
    fn only_a_kept_seat_under_inquiry_in_earshot_is_recountable() {
        let mut world = asked_world();
        let cart = world
            .knowledge
            .key_of(&FactId::from_raw("test.cart"))
            .expect("the pack installed it");
        let other = |n: u32| FactKey(cart.0 + 1 + n);
        let ada = actor("ada");

        assert_eq!(
            recountable(&world, &ada, &[other(0), other(1), cart]),
            vec![cart]
        );
        assert!(recountable(&world, &ada, &[other(0), other(1), other(2), cart]).is_empty());

        step_away(&mut world, "ada");
        assert!(recountable(&world, &ada, &[cart]).is_empty());
    }

    /// The ask control records what the target holds, as they hold it, tells
    /// them they were asked, and reports what they told.
    #[test]
    fn asking_records_the_targets_account_and_tells_them_so() {
        let mut world = asked_world();
        let told = ask(&mut world, &actor("cob"), "test_cart").expect("cob holds it");
        let word = "the cart went over at the ford on day -1 with nobody on the box";
        assert_eq!(told, format!("A stranger (id cob) tells you: \"{word}\""));

        let accounts = &world.knowledge.player_learned[&FactId::from_raw("test.cart")].accounts;
        assert_eq!(accounts.len(), 1);
        assert_eq!(
            (
                accounts[0].speaker.as_str(),
                accounts[0].origin.as_ref().map(ActorId::as_str),
                accounts[0].view.day_offset,
                accounts[0].word.as_str()
            ),
            ("cob", Some("ada"), -1, word)
        );
        let asked = "A stranger (id player) asked you about \"The cart at the ford\", and you told \
                     them what you know of it.";
        assert_eq!(world.characters[&actor("cob")].inbox(), [asked]);
    }

    /// Each refusal has its own sentence and leaves the world as it was.
    #[test]
    fn a_refused_ask_says_why_and_changes_nothing() {
        let mut world = asked_world();
        step_away(&mut world, "bem");
        let before = world.clone();
        let mut refused = |target: &str, inquiry: &str| {
            let error = ask(&mut world, &actor(target), inquiry).expect_err("the ask is refused");
            (error.code, error.message)
        };

        assert_eq!(
            refused("ada", "test_wheel"),
            (
                ActionErrorCode::InvalidAction,
                "nobody is looking into any such matter".to_string()
            )
        );
        assert_eq!(
            refused("zz999", "test_cart"),
            (
                ActionErrorCode::UnknownTarget,
                "there is nobody by that id to ask".to_string()
            )
        );
        assert_eq!(
            refused("bem", "test_cart"),
            (
                ActionErrorCode::OutOfRange,
                "A stranger (id bem) is too far to ask".to_string()
            )
        );
        assert_eq!(
            refused("rev", "test_cart"),
            (
                ActionErrorCode::InvalidAction,
                "A stranger (id rev) has nothing to tell you about that".to_string()
            )
        );
        assert_eq!(world, before);
    }

    /// 07:00 on day 0, with a game day to the real hour.
    fn clock() -> WorldClock {
        WorldClock::new(3_600.0, Office::Dayspring, 0, 0.05)
    }

    /// A clocked world to lodge in: [`asked_world`]'s people, with `dan`, who
    /// also had the cart from `ada` and has the day right, and a second matter
    /// before the same reviewer.
    fn lodging_world() -> World {
        lodging_world_with(|_| {})
    }

    /// [`lodging_world`], its pack edited by `edit` before it is installed.
    fn lodging_world_with(edit: impl FnOnce(&mut Value)) -> World {
        let mut world = world();
        world.add_character(body("dan", Control::Llm));
        world.add_character(body("player", Control::Player));
        let mut pack = pack();
        let mut add = |section: &str, row: Value| {
            pack[section].as_array_mut().expect("rows").push(row);
        };
        add(
            "facts",
            json!({
                "id": "test.wheel",
                "topic": "talk",
                "said": "the off wheel was cracked before the cart set out",
                "seeded": ["bem"],
                "decays": false
            }),
        );
        add(
            "retold",
            json!({"fact": "test.cart", "by": "dan", "from": "ada", "day_offset": 0}),
        );
        add(
            "inquiries",
            json!({
                "id": "test_wheel",
                "title": "The cracked wheel",
                "reviewer": "rev",
                "review_office": "high_wick",
                "facts": ["test.wheel"],
                "sources_needed": 1,
                "finding": "The wheel was cracked when it left the yard."
            }),
        );
        edit(&mut pack);
        install(&mut world, &pack.to_string()).expect("the pack installs");
        world.current_time = Some(clock().at(0.0));
        world
    }

    /// The handle of `speaker`'s account of the cart.
    fn cart(speaker: &str) -> (FactId, ActorId) {
        (FactId::from_raw("test.cart"), actor(speaker))
    }

    /// Ask each of `speakers` about the cart, then lodge those accounts.
    fn lodge_cart(world: &mut World, speakers: &[&str]) -> String {
        let picks: Vec<(FactId, ActorId)> = speakers
            .iter()
            .map(|speaker| {
                ask(world, &actor(speaker), "test_cart").expect("they hold it");
                cart(speaker)
            })
            .collect();
        lodge(world, "test_cart", &picks).expect("the reviewer is here to take them")
    }

    /// What a review of the cart held this instant would find.
    fn reviewed(world: &World) -> Finding {
        evaluate(
            &world.inquiries[0],
            world.current_time.expect("a clocked world"),
        )
    }

    /// Acceptance 2, in full. The reviewer is told, the review is dated to the
    /// next ringing of their office, and the bundle lacks nothing.
    #[test]
    fn both_witnesses_lodged_get_the_authored_finding() {
        let mut world = lodging_world();
        let taken = lodge_cart(&mut world, &["ada", "bem"]);
        assert_eq!(
            taken,
            "A stranger (id rev) takes 2 accounts; the review is at High Wick"
        );
        assert_eq!(world.inquiries[0].review_due, Some(0.5));
        assert_eq!(world.inquiries[0].finding, None);
        let told = "A stranger (id player) lodged 2 accounts with you about \"The cart at the \
                    ford\". You will review what you have been given at High Wick.";
        assert_eq!(world.characters[&actor("rev")].inbox(), [told]);

        let finding = reviewed(&world);
        assert_eq!((finding.accounts, finding.sources), (2, 2));
        assert!(finding.missing.is_empty());
        assert_eq!(
            finding_text(&world.inquiries[0], &finding),
            "The cart went over by itself."
        );
    }

    /// Acceptance 2, in part. The review reads the bundle: the second witness
    /// has given an account too, but it was left in the notes, so it does not
    /// count and the finding names the one kind of support that is wanting.
    #[test]
    fn one_witness_lodged_wants_another_source_whatever_else_is_in_the_notes() {
        let mut world = lodging_world();
        ask(&mut world, &actor("bem"), "test_cart").expect("bem holds it");
        let taken = lodge_cart(&mut world, &["ada"]);
        assert_eq!(
            taken,
            "A stranger (id rev) takes 1 account; the review is at High Wick"
        );
        let notes = &world.knowledge.player_learned[&FactId::from_raw("test.cart")];
        assert_eq!(notes.accounts.len(), 2);

        let finding = reviewed(&world);
        assert_eq!((finding.accounts, finding.sources), (1, 1));
        assert_eq!(finding.missing, [Support::IndependentSource]);
        assert_eq!(
            finding_text(&world.inquiries[0], &finding),
            "Not established. 1 account read, from 1 source. Still wanting: a further account \
             that does not trace back to the same person."
        );
    }

    /// A bundle whose review is already dated on a later day, as a pack's
    /// pre-lodged matter's may be, keeps that date when more is lodged, and
    /// the player and the reviewer are told which day it falls on.
    #[test]
    fn lodging_into_a_review_dated_ahead_names_its_day() {
        let mut world = lodging_world();
        world.inquiries[0].review_due = Some(1.5);
        let taken = lodge_cart(&mut world, &["ada"]);
        assert_eq!(
            taken,
            "A stranger (id rev) takes 1 account; the review is at High Wick, day 1"
        );
        assert_eq!(world.inquiries[0].review_due, Some(1.5));
        let told = "A stranger (id player) lodged 1 account with you about \"The cart at the \
                    ford\". You will review what you have been given at High Wick, day 1.";
        assert_eq!(world.characters[&actor("rev")].inbox(), [told]);
    }

    /// Acceptance 3 and the trap. Two people who both had it from one witness
    /// are one source, and as they tell the day differently with nobody who
    /// was there among them, their accounts want settling too. The witness's
    /// own account settles the day and is no new source; the second witness
    /// completes the bundle.
    #[test]
    fn two_retellings_of_one_witness_are_one_source_and_want_settling_where_they_disagree() {
        let mut world = lodging_world();
        lodge_cart(&mut world, &["cob", "dan"]);
        let finding = reviewed(&world);
        assert_eq!((finding.accounts, finding.sources), (2, 1));
        assert_eq!(
            finding.missing,
            [Support::IndependentSource, Support::SettlingWord]
        );
        assert_eq!(
            finding_text(&world.inquiries[0], &finding),
            "Not established. 2 accounts read, from 1 source. Still wanting: a further account \
             that does not trace back to the same person; the word of someone who was there, to \
             settle accounts that disagree."
        );

        lodge_cart(&mut world, &["ada"]);
        let finding = reviewed(&world);
        assert_eq!((finding.accounts, finding.sources), (3, 1));
        assert_eq!(finding.missing, [Support::IndependentSource]);

        lodge_cart(&mut world, &["bem"]);
        let finding = reviewed(&world);
        assert_eq!((finding.accounts, finding.sources), (4, 2));
        assert!(finding.missing.is_empty());
    }

    /// Two rules of the count that no pack-built bundle above reaches. An
    /// account nobody can trace is read and is no source, not even its own
    /// speaker. And two people repeating one witness want another source, but
    /// while they tell it alike there is nothing between them to settle.
    #[test]
    fn an_untraceable_account_is_no_source_and_agreeing_retellings_want_no_settling() {
        let mut world = lodging_world();
        let held = world.current_time.expect("a clocked world");
        let lodged = |speaker: &str, origin: Option<&str>| Lodged {
            fact: FactId::from_raw("test.cart"),
            speaker: actor(speaker),
            origin: origin.map(actor),
            view: FactView::default(),
        };
        let inquiry = &mut world.inquiries[0];
        inquiry.lodged = vec![lodged("cob", None), lodged("dan", None)];
        let finding = evaluate(inquiry, held);
        assert_eq!((finding.accounts, finding.sources), (2, 0));
        assert_eq!(finding.missing, [Support::IndependentSource]);
        assert_eq!(
            finding_text(inquiry, &finding),
            "Not established. 2 accounts read, from no sources. Still wanting: 2 accounts, each \
             tracing back to a different person who was there."
        );

        inquiry.lodged = vec![lodged("cob", Some("ada")), lodged("dan", Some("ada"))];
        let finding = evaluate(inquiry, held);
        assert_eq!((finding.accounts, finding.sources), (2, 1));
        assert_eq!(finding.missing, [Support::IndependentSource]);
        assert_eq!(
            finding_text(inquiry, &finding),
            "Not established. 2 accounts read, from 1 source. Still wanting: a further account \
             that does not trace back to the same person."
        );
    }

    /// The source a partial finding asks for is the one the bundle is short
    /// of: somebody who was there when it traces back to nobody, and the
    /// number still wanted when that is more than one.
    #[test]
    fn a_partial_finding_asks_for_as_many_sources_as_the_bundle_is_short() {
        let mut world = lodging_world();
        let held = world.current_time.expect("a clocked world");
        let wanting = |inquiry: &mut Inquiry, needed: u8, origins: &[Option<&str>]| {
            inquiry.sources_needed = needed;
            inquiry.lodged = origins
                .iter()
                .zip(["cob", "dan", "bem"])
                .map(|(origin, speaker)| Lodged {
                    fact: FactId::from_raw("test.cart"),
                    speaker: actor(speaker),
                    origin: origin.map(actor),
                    view: FactView::default(),
                })
                .collect();
            let finding = evaluate(inquiry, held);
            assert_eq!(finding.missing, [Support::IndependentSource]);
            let text = finding_text(inquiry, &finding);
            text.split_once(" Still wanting: ")
                .map(|(_, wanting)| wanting.to_string())
                .expect("a partial finding says what it wants")
        };
        let inquiry = &mut world.inquiries[0];
        assert_eq!(
            wanting(&mut *inquiry, 1, &[None]),
            "an account that traces back to someone who was there."
        );
        assert_eq!(
            wanting(&mut *inquiry, 3, &[None, Some("ada")]),
            "2 further accounts, each tracing back to a different person who was there."
        );
        assert_eq!(
            wanting(&mut *inquiry, 3, &[Some("ada"), Some("bem")]),
            "a further account that does not trace back to the same people."
        );
    }

    /// A matter that turns on every one of its points is found only on an
    /// account of each that traces back to somebody who was there. The two
    /// witnesses of the cart are the two sources it needs, and the wheel is
    /// still unaccounted for; an account of the wheel that traces to nobody
    /// accounts for nothing, and the one witness's own does.
    #[test]
    fn every_fact_wants_an_account_of_each_point() {
        let mut world = lodging_world_with(|pack| {
            pack["inquiries"].as_array_mut().expect("rows").push(json!({
                "id": "test_both",
                "title": "The cart and its wheel",
                "reviewer": "rev",
                "review_office": "high_wick",
                "facts": ["test.cart", "test.wheel"],
                "sources_needed": 2,
                "every_fact": true,
                "finding": "The cracked wheel gave way at the ford, and the cart went over."
            }));
        });
        let held = world.current_time.expect("a clocked world");
        let both = |world: &World| world.inquiries[2].clone();
        assert_eq!(both(&world).id, "test_both");
        assert!(both(&world).every_fact);
        assert!(!world.inquiries[0].every_fact, "only when its row says so");

        let nothing = evaluate(&both(&world), held);
        assert_eq!(
            nothing.missing,
            [Support::IndependentSource, Support::Unaccounted(2)]
        );
        assert_eq!(
            finding_text(&both(&world), &nothing),
            "Not established. no accounts read, from no sources. Still wanting: 2 accounts, each \
             tracing back to a different person who was there; accounts of 2 more of the points \
             it turns on, each tracing back to someone who was there."
        );

        for speaker in ["ada", "bem"] {
            ask(&mut world, &actor(speaker), "test_both").expect("they hold the cart");
        }
        lodge(&mut world, "test_both", &[cart("ada"), cart("bem")]).expect("lodged");
        let the_cart = evaluate(&both(&world), held);
        assert_eq!((the_cart.accounts, the_cart.sources), (2, 2));
        assert_eq!(the_cart.missing, [Support::Unaccounted(1)]);
        assert_eq!(
            finding_text(&both(&world), &the_cart),
            "Not established. 2 accounts read, from 2 sources. Still wanting: an account of 1 \
             more of the points it turns on, tracing back to someone who was there."
        );
        let mut any_one = both(&world);
        any_one.every_fact = false;
        assert!(
            evaluate(&any_one, held).missing.is_empty(),
            "enough without the rule"
        );

        let wheel = FactId::from_raw("test.wheel");
        let mut untraced = both(&world);
        untraced.lodged.push(Lodged {
            fact: wheel.clone(),
            speaker: actor("cob"),
            origin: None,
            view: FactView::default(),
        });
        assert_eq!(evaluate(&untraced, held).missing, [Support::Unaccounted(1)]);

        lodge(&mut world, "test_both", &[(wheel, actor("bem"))]).expect("told when asked");
        let full = evaluate(&both(&world), held);
        assert_eq!((full.accounts, full.sources), (3, 2));
        assert!(full.missing.is_empty());

        let error = refused(|pack| pack["inquiries"][0]["every_fact"] = "yes".into());
        assert!(error.starts_with("does not parse: invalid type"), "{error}");
    }

    /// An account at one remove accounts for a point as a first-hand one
    /// does, but it is no new source: two people repeating one witness
    /// account for both points and are still one source.
    #[test]
    fn two_retellings_of_one_witness_are_still_one_source() {
        let mut world = lodging_world();
        let held = world.current_time.expect("a clocked world");
        let lodged = |fact: &str, speaker: &str, origin: &str| Lodged {
            fact: FactId::from_raw(fact),
            speaker: actor(speaker),
            origin: Some(actor(origin)),
            view: FactView::default(),
        };
        let inquiry = &mut world.inquiries[0];
        inquiry.facts.push(FactId::from_raw("test.wheel"));
        inquiry.every_fact = true;
        inquiry.lodged = vec![
            lodged("test.cart", "cob", "bem"),
            lodged("test.wheel", "dan", "bem"),
        ];
        let finding = evaluate(inquiry, held);
        assert_eq!((finding.accounts, finding.sources), (2, 1));
        assert_eq!(finding.missing, [Support::IndependentSource]);
        assert_eq!(
            finding_text(inquiry, &finding),
            "Not established. 2 accounts read, from 1 source. Still wanting: a further account \
             that does not trace back to the same person."
        );

        inquiry.lodged.push(lodged("test.cart", "ada", "ada"));
        let finding = evaluate(inquiry, held);
        assert_eq!((finding.accounts, finding.sources), (3, 2));
        assert!(finding.missing.is_empty());
    }

    /// Each refusal has its own sentence, and one bad pick refuses the good
    /// ones beside it: nothing is lodged and no review is set.
    #[test]
    fn a_refused_lodging_says_why_and_lodges_nothing() {
        let mut world = lodging_world();
        ask(&mut world, &actor("ada"), "test_cart").expect("ada holds the cart");
        ask(&mut world, &actor("bem"), "test_wheel").expect("bem holds the wheel");
        let wheel = (FactId::from_raw("test.wheel"), actor("bem"));
        let refused = |world: &mut World, inquiry: &str, picks: &[(FactId, ActorId)]| {
            let before = world.clone();
            let error = lodge(world, inquiry, picks).expect_err("the lodging is refused");
            assert_eq!(*world, before, "a refused lodging leaves the world alone");
            (error.code, error.message)
        };

        assert_eq!(
            refused(&mut world, "test_axle", &[cart("ada")]),
            (
                ActionErrorCode::InvalidAction,
                "nobody is looking into any such matter".to_string()
            )
        );
        assert_eq!(
            refused(&mut world, "test_cart", &[]),
            (
                ActionErrorCode::InvalidArguments,
                "pick at least one account to lodge".to_string()
            )
        );
        assert_eq!(
            refused(&mut world, "test_cart", &[cart("ada"), wheel]),
            (
                ActionErrorCode::InvalidAction,
                "that account is about another matter".to_string()
            )
        );
        // `cob` holds the cart and was never asked, so there is no account.
        assert_eq!(
            refused(&mut world, "test_cart", &[cart("ada"), cart("cob")]),
            (
                ActionErrorCode::InvalidArguments,
                "there is no such account in your notes".to_string()
            )
        );

        step_away(&mut world, "rev");
        assert_eq!(
            refused(&mut world, "test_cart", &[cart("ada")]),
            (
                ActionErrorCode::OutOfRange,
                "A stranger (id rev) is not here to take it".to_string()
            )
        );
        world
            .characters
            .get_mut(&actor("rev"))
            .expect("the reviewer")
            .state
            .position_m
            .x = 0.0;

        let clock = world.current_time.take();
        assert_eq!(
            refused(&mut world, "test_cart", &[cart("ada")]),
            (
                ActionErrorCode::InvalidAction,
                "there is no clock to set a review by".to_string()
            )
        );
        world.current_time = clock;

        lodge(&mut world, "test_cart", &[cart("ada")]).expect("now it is taken");
        assert_eq!(
            refused(&mut world, "test_cart", &[cart("ada")]),
            (
                ActionErrorCode::InvalidAction,
                "A stranger (id rev) already has those".to_string()
            )
        );
    }

    /// Acceptance 7's guard, without the save. The review's date is a place on
    /// the calendar, so the T key changing the clock's rate on the way there
    /// neither loses it nor holds it twice, and once held it is not held again
    /// on any later day until something new is lodged.
    #[test]
    fn a_review_is_held_once_across_a_change_of_rate_and_again_only_after_a_new_lodging() {
        /// `polls` engine polls `step` real seconds apart: the clock is read
        /// onto the world, then the reviews are held.
        fn polled(
            world: &mut World,
            clock: WorldClock,
            now: &mut f64,
            step: f64,
            polls: usize,
        ) -> Vec<String> {
            let mut held = Vec::new();
            for _ in 0..polls {
                *now += step;
                world.current_time = Some(clock.at(*now));
                held.extend(hold_reviews(world));
            }
            held
        }
        let partial = "Not established. 1 account read, from 1 source. Still wanting: a further \
                       account that does not trace back to the same person.";

        let mut world = lodging_world();
        lodge_cart(&mut world, &["ada"]);
        let mut now = 0.0;

        // A game hour at the ordinary rate, to 08:00: not yet.
        let slow = clock();
        assert!(polled(&mut world, slow, &mut now, 1.0, 150).is_empty());
        assert_eq!(world.inquiries[0].finding, None);

        // Sixty times faster, through noon to 12:48.
        let fast = slow.with_scale(now, 60.0);
        assert_eq!(
            polled(&mut world, fast, &mut now, 0.05, 240),
            [format!(
                "[inquiry] review of 'test_cart' held at High Wick, day 0: {partial}"
            )]
        );
        let inquiry = &world.inquiries[0];
        assert_eq!(inquiry.review_due, None);
        let finding = inquiry.finding.as_ref().expect("the review was held");
        assert_eq!(
            (
                finding.held.day,
                finding.held.office,
                finding.missing.as_slice()
            ),
            (0, Office::HighWick, [Support::IndependentSource].as_slice())
        );
        assert_eq!(
            world.characters[&actor("rev")].inbox().last(),
            Some(&format!(
                "You have reviewed the accounts lodged with you about \"The cart at the ford\". \
                 Your finding: {partial}"
            ))
        );

        // On through the next day's noon, to 14:48 on day 1: nothing is due.
        assert!(polled(&mut world, fast, &mut now, 0.05, 1_300).is_empty());

        // The second witness is lodged, and the whole bundle is read again at
        // the next ringing, which is the day after's.
        lodge_cart(&mut world, &["bem"]);
        assert_eq!(world.inquiries[0].review_due, Some(2.5));
        let full = "[inquiry] review of 'test_cart' held at High Wick, day 2: The cart went over \
                    by itself.";
        assert_eq!(polled(&mut world, fast, &mut now, 0.05, 1_300), [full]);
        let finding = world.inquiries[0].finding.as_ref().expect("held again");
        assert_eq!((finding.accounts, finding.sources), (2, 2));
        assert!(finding.missing.is_empty());
    }

    /// [`world`] and a player on the committed streets with the rooms layer,
    /// where `ada` keeps a round of two legs.
    fn posting_world() -> World {
        static NAV: OnceLock<Arc<NavData>> = OnceLock::new();
        let nav = NAV.get_or_init(|| {
            let nav = NavData::from_parts(
                include_str!("../../../assets/world/navigation.json"),
                include_bytes!("../../../assets/world/navigation.bin"),
            )
            .and_then(|nav| nav.with_rooms(crate::rooms::ROOMS_JSON))
            .expect("the committed nav and its rooms layer load");
            Arc::new(nav)
        });
        let mut world = world();
        world.add_character(body("player", Control::Player));
        world.nav = Some(Arc::clone(nav));
        world
            .characters
            .get_mut(&actor("ada"))
            .expect("ada is in the world")
            .state
            .daily_round = vec![
            "at Dayspring: work at the kiln".to_string(),
            "at Lamplight: home to sleep".to_string(),
        ];
        world
    }

    /// `ada` posted to the dev building's hall, and a key for the player.
    fn posting_pack() -> Value {
        json!({
            "schema_version": 1,
            "facts": [],
            "posts": [{"actor": "ada", "leg": 1, "id": "test_hall", "name": "the hall",
                       "at": [180.5, 4.06, -456.0]}],
            "keys": [{"holder": "player", "pattern": "hall"}]
        })
    }

    #[test]
    fn a_pack_posts_its_people_and_hands_out_its_keys() {
        let mut world = posting_world();
        let revision = world.world_revision;
        install(&mut world, &posting_pack().to_string()).expect("the pack installs");

        let post = PlaceId::from_raw("test_hall");
        assert_eq!(
            world.places.get(&post),
            Some(&PlaceEntry {
                id: post.clone(),
                name: "the hall".to_string(),
                point: Vec3::new(180.5, 4.06, -456.0),
                ward: None,
                coarse: false,
            })
        );
        let ada = &world.characters[&actor("ada")].state;
        assert_eq!(
            ada.round_edit,
            Some(crate::character::RoundEdit {
                leg: 0,
                place_id: post.clone(),
                also: Vec::new(),
                leash_m: None,
            }),
            "the round moves the leg at its next tick"
        );
        assert!(
            !ada.places_known.contains(&post),
            "nobody is handed the way"
        );

        let keys: Vec<&crate::item::Item> = world.characters[&actor("player")]
            .holds()
            .iter()
            .map(|id| &world.items[id])
            .filter(|item| item.kind.as_str() == "key")
            .collect();
        assert_eq!(keys.len(), 1);
        assert_eq!(
            keys[0].metadata.get("pattern").map(String::as_str),
            Some("hall")
        );
        assert_eq!(keys[0].quantity, 1);
        assert!(
            world.world_revision > revision,
            "the key is on the snapshot"
        );

        // Posted again on her other leg, to the same place: one edit moves both,
        // and a leash on her posts goes with it.
        let mut world = posting_world();
        let mut pack = posting_pack();
        pack["posts"][0]["leash_m"] = 0.0.into();
        let mut again = pack["posts"][0].clone();
        again["leg"] = 2.into();
        pack["posts"].as_array_mut().expect("posts").push(again);
        install(&mut world, &pack.to_string()).expect("the pack installs");
        assert_eq!(
            world.characters[&actor("ada")].state.round_edit,
            Some(crate::character::RoundEdit {
                leg: 0,
                place_id: post,
                also: vec![1],
                leash_m: Some(0.0),
            })
        );
    }

    #[test]
    fn a_post_or_key_the_world_cannot_honour_is_refused_and_changes_nothing() {
        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut world = posting_world();
            let before = world.clone();
            let mut pack = posting_pack();
            edit(&mut pack);
            let error = install(&mut world, &pack.to_string()).expect_err("the pack is refused");
            assert!(world == before, "a refused pack leaves the world alone");
            error
        };
        assert_eq!(
            refused(&|pack| pack["posts"][0]["leg"] = 3.into()),
            "posts[0].leg 3 is not a leg of ada's round, which has 2"
        );
        assert_eq!(
            refused(&|pack| pack["posts"][0]["actor"] = "zz999".into()),
            "posts[0].actor 'zz999' is not a person in this world"
        );
        // In the air over the forecourt, and on the ground off the map.
        assert_eq!(
            refused(&|pack| pack["posts"][0]["at"] = json!([0.0, 4.06, 95.0])),
            "posts[0].at [0.0, 4.06, 95.0] is neither on the rooms layer nor walkable street"
        );
        assert_eq!(
            refused(&|pack| pack["posts"][0]["at"] = json!([-400.0, 0.91, 0.0])),
            "posts[0].at [-400.0, 0.91, 0.0] is neither on the rooms layer nor walkable street"
        );
        // In the inner room, 7.65 m from its one node: a round would stop there.
        assert_eq!(
            refused(&|pack| pack["posts"][0]["at"] = json!([173.0, 4.06, -461.5])),
            "posts[0].at [173.0, 4.06, -461.5] is more than 6 m from the nearest node a round \
             walks to"
        );
        // One person is posted to one place, each leg once.
        let posted_again = |pack: &mut Value, id: &str, leg: u64| {
            let mut again = pack["posts"][0].clone();
            again["id"] = id.into();
            again["leg"] = leg.into();
            pack["posts"].as_array_mut().expect("posts").push(again);
        };
        assert_eq!(
            refused(&|pack| posted_again(pack, "test_gallery", 2)),
            "posts[1].actor 'ada' already has a post in this pack, 'test_hall', and every leg of \
             theirs it posts goes there"
        );
        assert_eq!(
            refused(&|pack| posted_again(pack, "test_hall", 1)),
            "posts[1].leg 1 is posted twice"
        );
        // A leash is metres, and one person's posts give them one.
        assert_eq!(
            refused(&|pack| pack["posts"][0]["leash_m"] = (-1.0).into()),
            "posts[0].leash_m -1 is not a leash: metres, 0 or more"
        );
        assert_eq!(
            refused(&|pack| {
                posted_again(pack, "test_hall", 2);
                pack["posts"][1]["leash_m"] = 0.0.into();
            }),
            "posts[1].leash_m differs from the leash of the earlier post for 'ada'"
        );
        assert_eq!(
            refused(&|pack| pack["keys"][0]["holder"] = "zz999".into()),
            "keys[0].holder 'zz999' is not a person in this world"
        );
        assert_eq!(
            refused(&|pack| pack["keys"][0]["pattern"] = " ".into()),
            "keys[0].pattern is empty: a key is cut to fit a lock"
        );
    }

    /// The chest `ada` owns and leaves searched for an hour, a sealed packet
    /// and a letter on the shelf, and a deed in the chest.
    fn furnishing_pack() -> Value {
        json!({
            "schema_version": 1,
            "facts": [],
            "owners": [{"furniture": "dev_chest", "owner": "ada", "leave_hours": 1}],
            "things": [
                {"id": "packet", "in": "dev_shelf", "kind": "sealed_packet",
                 "display": "packet sealed with a red cross"},
                {"id": "letter", "in": "dev_shelf", "kind": "letter", "display": "letter to the hall",
                 "title": "To the hall", "text": "Keep the packet dry."},
                {"id": "deed", "in": "dev_chest", "kind": "deed", "display": "deed of the yard"}
            ]
        })
    }

    #[test]
    fn a_pack_furnishes_the_rooms_and_says_whose_each_piece_is() {
        let mut world = posting_world();
        let revision = world.world_revision;
        install(&mut world, &furnishing_pack().to_string()).expect("the pack installs");

        assert_eq!(
            world.things.owners,
            BTreeMap::from([(
                "dev_chest".to_string(),
                Owned {
                    owner: actor("ada"),
                    leave_hours: Some(1.0),
                    withdraw_when: Vec::new(),
                }
            )])
        );
        let mut lying: Vec<(String, &str, u32)> = world
            .things
            .placed
            .iter()
            .map(|(id, within)| {
                let item = &world.items[id];
                (
                    world.item_catalog.display_name(item),
                    within.as_str(),
                    item.quantity,
                )
            })
            .collect();
        lying.sort();
        assert_eq!(
            lying,
            [
                ("deed of the yard".to_string(), "dev_chest", 1),
                ("letter to the hall".to_string(), "dev_shelf", 1),
                ("packet sealed with a red cross".to_string(), "dev_shelf", 1),
            ]
        );
        let texts: Vec<(String, &Text)> = world
            .things
            .texts
            .iter()
            .map(|(id, text)| (world.items[id].kind.to_string(), text))
            .collect();
        assert_eq!(
            texts,
            [(
                "letter".to_string(),
                &Text {
                    title: "To the hall".to_string(),
                    body: "Keep the packet dry.".to_string(),
                }
            )]
        );
        assert!(world.things.grants.is_empty());
        assert!(world.world_revision > revision);
        world.assert_invariants();
    }

    #[test]
    fn an_owner_or_thing_the_world_cannot_honour_is_refused_and_changes_nothing() {
        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut world = posting_world();
            let before = world.clone();
            let mut pack = furnishing_pack();
            edit(&mut pack);
            let error = install(&mut world, &pack.to_string()).expect_err("the pack is refused");
            assert!(world == before, "a refused pack leaves the world alone");
            error
        };
        assert_eq!(
            refused(&|pack| pack["owners"][0]["furniture"] = "dev_sofa".into()),
            "owners[0].furniture 'dev_sofa' is not a piece of furniture or a door in this world"
        );
        assert_eq!(
            refused(&|pack| pack["owners"][0]["owner"] = "zz999".into()),
            "owners[0].owner 'zz999' is not a person in this world"
        );
        for hours in [0.0, -1.0] {
            assert_eq!(
                refused(&|pack| pack["owners"][0]["leave_hours"] = hours.into()),
                format!(
                    "owners[0].leave_hours {hours} must be a positive number of hours, or null \
                     for an owner who will not have 'dev_chest' searched"
                )
            );
        }
        assert_eq!(
            refused(&|pack| {
                let again = json!({"furniture": "dev_chest", "owner": "bem", "leave_hours": null});
                pack["owners"].as_array_mut().expect("rows").push(again);
            }),
            "owners[1].furniture 'dev_chest' already has an owner"
        );
        let error = refused(&|pack| pack["owners"][0]["by"] = "ada".into());
        assert!(
            error.starts_with("does not parse: unknown field `by`"),
            "{error}"
        );

        assert_eq!(
            refused(&|pack| pack["things"][2]["id"] = "packet".into()),
            "things[2].id 'packet' is already a thing of this pack"
        );
        assert_eq!(
            refused(&|pack| pack["things"][0]["in"] = "dev_sofa".into()),
            "things[0].in 'dev_sofa' is not a piece of furniture in this world"
        );
        assert_eq!(
            refused(&|pack| pack["things"][0]["kind"] = "parcel".into()),
            "things[0].kind 'parcel' is not a kind of the item catalog"
        );
        assert_eq!(
            refused(&|pack| pack["things"][1]["kind"] = "edict_sheet".into()),
            "things[1].text is on 'edict_sheet', a kind that stacks: the words of a document \
             belong to one thing"
        );
        assert_eq!(
            refused(&|pack| {
                pack["things"][1]
                    .as_object_mut()
                    .expect("a row")
                    .remove("title");
            }),
            "things[1] needs a title and a text together, or neither"
        );
        let error = refused(&|pack| pack["things"][0]["quantity"] = 2.into());
        assert!(
            error.starts_with("does not parse: unknown field `quantity`"),
            "{error}"
        );

        // With no street graph there are no rooms to own or furnish.
        let mut world = world();
        let before = world.clone();
        let error = install(&mut world, &furnishing_pack().to_string()).expect_err("refused");
        assert_eq!(
            error,
            "owners[0].furniture 'dev_chest' needs the rooms layer, and this world has no street \
             graph"
        );
        assert!(world == before);
    }

    /// [`furnishing_pack`] with `ada`'s errand: the packet off the shelf at
    /// Lamplight and into the desk, or into the chest once she holds the
    /// warning `bem` saw, and what the player sees watching it to the desk.
    fn errand_pack() -> Value {
        let mut pack = furnishing_pack();
        pack["facts"] = json!([{"id": "test.watched", "topic": "talk",
            "said": "somebody watches the shelf", "seeded": ["bem"], "decays": false}]);
        pack["errands"] = json!([{"actor": "ada", "office": "lamplight", "thing": "packet",
            "to": "dev_desk",
            "warned": {"fact": "test.watched", "put_in": "dev_chest"},
            "watched": {"fact": "test.carried",
                "said": "{subject} carried the packet off the shelf and into the desk {day}"}}]);
        pack
    }

    /// [`posting_world`] in the Waning of day 2.
    fn errand_world() -> World {
        let mut world = posting_world();
        world.current_time = Some(WorldClock::new(3600.0, Office::Waning, 2, 0.0).at(0.0));
        world
    }

    #[test]
    fn a_pack_sets_an_errand_for_the_next_ringing_of_its_office() {
        let mut world = errand_world();
        install(&mut world, &errand_pack().to_string()).expect("the pack installs");
        let packet = world
            .things
            .placed
            .keys()
            .find(|id| world.items[*id].kind.as_str() == "sealed_packet")
            .expect("the packet is on the shelf")
            .clone();
        let lamplight = 2.0 + Office::Lamplight.start_fraction();
        assert_eq!(
            world.things.errands,
            [Errand {
                actor: actor("ada"),
                item: packet,
                from: "dev_shelf".into(),
                to: "dev_desk".into(),
                warned: Some(Warned {
                    fact: FactId::from_raw("test.watched"),
                    put_in: "dev_chest".into(),
                }),
                watched: Some(Watched {
                    fact: FactId::from_raw("test.carried"),
                    said: "{subject} carried the packet off the shelf and into the desk {day}"
                        .into(),
                }),
                due: lamplight,
                ends: lamplight + Office::Lamplight.span_days(),
            }]
        );
        assert_eq!(
            world.knowledge.key_of(&FactId::from_raw("test.carried")),
            None,
            "what a watch sees is installed only when one is held"
        );
        world.assert_invariants();

        // Set during the Lamplight, an errand falls due at the next one.
        let mut world = posting_world();
        world.current_time = Some(WorldClock::new(3600.0, Office::Lamplight, 2, 0.0).at(1.0));
        install(&mut world, &errand_pack().to_string()).expect("the pack installs");
        assert_eq!(world.things.errands[0].due, lamplight + 1.0);
    }

    #[test]
    fn an_errand_the_world_cannot_run_is_refused_and_changes_nothing() {
        let refused = |world: World, edit: &dyn Fn(&mut Value)| {
            let mut world = world;
            let before = world.clone();
            let mut pack = errand_pack();
            edit(&mut pack);
            let error = install(&mut world, &pack.to_string()).expect_err("the pack is refused");
            assert!(world == before, "a refused pack leaves the world alone");
            error
        };
        let errand = |field: &'static str, value: Value| {
            move |pack: &mut Value| pack["errands"][0][field] = value.clone()
        };
        assert_eq!(
            refused(errand_world(), &errand("actor", "bem".into())),
            "errands[0].actor 'bem' is nobody whose round the city walks"
        );
        assert_eq!(
            refused(errand_world(), &errand("actor", "player".into())),
            "errands[0].actor 'player' is nobody whose round the city walks"
        );
        assert_eq!(
            refused(errand_world(), &|pack| {
                let again = pack["errands"][0].clone();
                pack["errands"].as_array_mut().expect("rows").push(again);
            }),
            "errands[1].actor 'ada' already has an errand"
        );
        assert_eq!(
            refused(errand_world(), &errand("office", "dusk".into())),
            "errands[0].office 'dusk' is not an office: try watch, kindling, dayspring, high_wick, \
             waning, lamplight or snuffing"
        );
        assert_eq!(
            refused(errand_world(), &errand("thing", "parcel".into())),
            "errands[0].thing 'parcel' is not a thing of this pack"
        );
        assert_eq!(
            refused(errand_world(), &|pack| {
                pack["things"][0]["kind"] = "apple".into();
            }),
            "errands[0].thing 'packet' is of a kind that stacks: an errand carries one thing"
        );
        assert_eq!(
            refused(errand_world(), &errand("to", "dev_sofa".into())),
            "errands[0].to 'dev_sofa' is not a piece of furniture in this world"
        );
        assert_eq!(
            refused(errand_world(), &|pack| {
                pack["errands"][0]["warned"]["put_in"] = "dev_sofa".into();
            }),
            "errands[0].warned.put_in 'dev_sofa' is not a piece of furniture in this world"
        );
        assert_eq!(
            refused(errand_world(), &|pack| {
                pack["errands"][0]["warned"]["fact"] = "test.unseen".into();
            }),
            "errands[0].warned.fact 'test.unseen' is not a fact of this pack or this world"
        );
        assert_eq!(
            refused(errand_world(), &|pack| {
                let packet = pack["things"][0].as_object_mut().expect("a row");
                packet.remove("in");
                packet.insert("held_by".into(), "bem".into());
            }),
            "errands[0].thing 'packet' is in somebody's hands: an errand carries a thing out of a \
             piece of furniture"
        );
        let error = refused(errand_world(), &errand("when", "dusk".into()));
        assert!(
            error.starts_with("does not parse: unknown field `when`"),
            "{error}"
        );
        assert_eq!(
            refused(posting_world(), &|_| {}),
            "errands[0] needs a clock to date it by"
        );

        // What a watch sees is a fact row's said about the errand's actor,
        // and no other fact's id.
        let watched = |field: &'static str, value: &'static str| {
            move |pack: &mut Value| pack["errands"][0]["watched"][field] = value.into()
        };
        let error = refused(errand_world(), &watched("said", "{subject}'s packet went"));
        let possessive = "errands[0].watched: fact test.carried puts {subject} in the possessive";
        assert!(error.starts_with(possessive), "{error}");
        assert_eq!(
            refused(
                errand_world(),
                &watched("said", "the packet went to {where}")
            ),
            "errands[0].watched: fact test.carried uses unknown placeholder 'where'; only \
             {subject}, {place} and {day} are substituted"
        );
        assert_eq!(
            refused(errand_world(), &watched("fact", "test.watched")),
            "facts[0].id 'test.watched' is already taken by another fact"
        );
        assert_eq!(
            refused(errand_world(), &|pack| {
                pack["inquiries"] = json!([{"id": "test_desk", "title": "The desk",
                    "reviewer": "bem", "review_office": "snuffing", "facts": ["test.watched"],
                    "sources_needed": 1, "finding": "Watched.", "word": {"said": "news"}}]);
                pack["errands"][0]["watched"]["fact"] = "test_desk.word".into();
            }),
            "errands[0].watched.fact 'test_desk.word' is already taken by another fact"
        );
        let mut world = errand_world();
        install(&mut world, &errand_pack().to_string()).expect("the pack installs");
        world
            .characters
            .get_mut(&actor("rev"))
            .expect("rev is in the world")
            .state
            .daily_round = vec!["at Lamplight: keep the hall".to_string()];
        let again = json!({"schema_version": 1, "facts": [],
            "things": [{"id": "parcel", "in": "dev_shelf", "kind": "sealed_packet",
                "display": "parcel"}],
            "errands": [{"actor": "rev", "office": "lamplight", "thing": "parcel",
                "to": "dev_desk",
                "watched": {"fact": "test.carried", "said": "{subject} carried the parcel"}}]});
        assert_eq!(
            refused(world, &|pack| *pack = again.clone()),
            "errands[0].watched.fact 'test.carried' is already taken by another fact",
            "another pack's errand sees it already"
        );
    }

    /// What a watch sees is installed only in play and has one witness, the
    /// player: a matter may list it, of the pack's own errand or of one
    /// already in the world, and needs no more than one source for it.
    #[test]
    fn a_matter_may_list_what_a_watch_sees() {
        let matter = |id: &str, sources: u8| {
            json!({"id": id, "title": "The packet", "reviewer": "bem",
                "review_office": "snuffing", "facts": ["test.carried"],
                "sources_needed": sources, "finding": "The packet went into the desk."})
        };
        let mut pack = errand_pack();
        pack["inquiries"] = json!([matter("test_twice", 2)]);
        let mut world = errand_world();
        assert_eq!(
            install(&mut world, &pack.to_string()),
            Err(
                "inquiries[0].sources_needed 2 must be between 1 and 1, the number of people \
                 seeded with the facts of 'test_twice'"
                    .to_string()
            )
        );

        pack["inquiries"] = json!([matter("test_handled", 1)]);
        let mut world = errand_world();
        install(&mut world, &pack.to_string()).expect("the pack installs");
        let carried = FactId::from_raw("test.carried");
        assert_eq!(world.inquiries[0].facts, [carried.clone()]);
        assert_eq!(world.knowledge.key_of(&carried), None);

        let later = json!({"schema_version": 1, "facts": [],
            "inquiries": [matter("test_again", 1)]});
        install(&mut world, &later.to_string()).expect("a later pack lists it too");
        assert_eq!(world.inquiries[1].facts, [carried]);
    }

    /// [`world`] with a round for `rev`, who was not there for the cart.
    fn comparing_world() -> World {
        let mut world = world();
        world
            .characters
            .get_mut(&actor("rev"))
            .expect("rev is in the world")
            .state
            .daily_round = vec!["at Dayspring: work at the counting house".to_string()];
        world
    }

    /// [`pack`] with the way `rev` compares a letter and a deed, whose result
    /// the cart's inquiry lists beside the cart.
    fn comparing_pack() -> Value {
        let mut pack = pack();
        pack["inquiries"][0]["facts"] = json!(["test.cart", "test.hands"]);
        pack["examinations"] = json!([{"examiner": "rev", "kinds": ["letter", "deed"],
            "game_minutes": 20, "fact": "test.hands",
            "said": "the letter and the deed are written in one hand"}]);
        pack
    }

    /// The method is installed, and its result is listed under the inquiry
    /// with no fact behind it yet. Its examiner is the one witness it adds:
    /// the matter may need the two who saw the cart and the one who compares.
    #[test]
    fn a_pack_teaches_a_comparison_whose_result_nobody_holds_yet() {
        let mut world = comparing_world();
        install(&mut world, &comparing_pack().to_string()).expect("the pack installs");
        let hands = FactId::from_raw("test.hands");
        assert_eq!(
            world.things.methods,
            [Method {
                examiner: actor("rev"),
                how: How::Compare {
                    kinds: [ItemKind::from_raw("letter"), ItemKind::from_raw("deed")],
                    minutes: 20.0,
                },
                fact: hands.clone(),
                said: "the letter and the deed are written in one hand".to_string(),
            }]
        );
        assert_eq!(
            world.inquiries[0].facts,
            [FactId::from_raw("test.cart"), hands.clone()]
        );
        assert!(
            world.knowledge.key_of(&hands).is_none(),
            "nobody holds it yet"
        );

        let mut pack = comparing_pack();
        pack["inquiries"][0]["sources_needed"] = 3.into();
        install(&mut comparing_world(), &pack.to_string()).expect("two witnesses and the examiner");
        pack["inquiries"][0]["sources_needed"] = 4.into();
        let error = install(&mut comparing_world(), &pack.to_string()).expect_err("refused");
        assert_eq!(
            error,
            "inquiries[0].sources_needed 4 must be between 1 and 3, the number of people seeded \
             with the facts of 'test_cart'"
        );
    }

    /// What a comparison finds may bear on several matters, and each may list
    /// it: one method, its result under both, and its examiner a witness of
    /// each, so a matter that turns on the result alone may need one source.
    #[test]
    fn a_result_may_bear_on_several_matters() {
        let mut world = comparing_world();
        let mut pack = comparing_pack();
        pack["inquiries"].as_array_mut().expect("rows").push(json!({
            "id": "test_deed",
            "title": "Whose hand the deed is in",
            "reviewer": "rev",
            "review_office": "lamplight",
            "facts": ["test.hands"],
            "sources_needed": 1,
            "finding": "The deed of the yard is in the hand of the letter."
        }));
        install(&mut world, &pack.to_string()).expect("the pack installs");
        let hands = FactId::from_raw("test.hands");
        let listing: Vec<&str> = world
            .inquiries
            .iter()
            .filter(|inquiry| inquiry.facts.contains(&hands))
            .map(|inquiry| inquiry.id.as_str())
            .collect();
        assert_eq!(listing, ["test_cart", "test_deed"]);
        assert_eq!(world.things.methods.len(), 1);
        assert!(
            world.knowledge.key_of(&hands).is_none(),
            "nobody holds it yet"
        );
    }

    #[test]
    fn a_comparison_the_world_cannot_make_is_refused_and_changes_nothing() {
        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut world = comparing_world();
            let before = world.clone();
            let mut pack = comparing_pack();
            edit(&mut pack);
            let error = install(&mut world, &pack.to_string()).expect_err("the pack is refused");
            assert!(world == before, "a refused pack leaves the world alone");
            error
        };
        let row = |field: &'static str, value: Value| {
            move |pack: &mut Value| pack["examinations"][0][field] = value.clone()
        };
        assert_eq!(
            refused(&row("examiner", "bem".into())),
            "examinations[0].examiner 'bem' is nobody whose round the city walks"
        );
        assert_eq!(
            refused(&row("examiner", "zz999".into())),
            "examinations[0].examiner 'zz999' is not a person in this world"
        );
        assert_eq!(
            refused(&row("kinds", json!(["letter", "parcel"]))),
            "examinations[0].kinds 'parcel' is not a kind of the item catalog"
        );
        for minutes in [0.0, -5.0] {
            assert_eq!(
                refused(&row("game_minutes", minutes.into())),
                format!(
                    "examinations[0].game_minutes {minutes} must be a positive number of game \
                     minutes"
                )
            );
        }
        assert_eq!(
            refused(&row("said", " ".into())),
            "examinations[0].said of 'test.hands' is empty"
        );
        assert_eq!(
            refused(&|pack| {
                pack["examinations"][0]["fact"] = "test.cart".into();
                pack["inquiries"][0]["facts"] = json!(["test.cart"]);
            }),
            "examinations[0].fact 'test.cart' is already taken by another fact"
        );
        assert_eq!(
            refused(&|pack| pack["inquiries"][0]["facts"] = json!(["test.cart"])),
            "examinations[0].fact 'test.hands' is listed by no inquiry of this pack; a \
             comparison's result bears on a matter"
        );
        // Without the row, the listed result is no fact at all.
        assert_eq!(
            refused(&|pack| pack["examinations"] = json!([])),
            "inquiries[0].facts 'test.hands' is not a fact of this pack"
        );
        let error = refused(&row("kinds", json!(["letter"])));
        assert!(
            error.starts_with("does not parse: invalid length 1"),
            "{error}"
        );

        // Nor may a later pack claim the result, which no fact backs until a
        // comparison is held, as a fact row of its own.
        let mut world = comparing_world();
        install(&mut world, &comparing_pack().to_string()).expect("the pack installs");
        let before = world.clone();
        let later = json!({"schema_version": 1, "facts": [{"id": "test.hands", "topic": "talk",
            "said": "the letter and the deed are in two hands", "seeded": ["bem"],
            "decays": false}]});
        let error = install(&mut world, &later.to_string()).expect_err("the pack is refused");
        assert_eq!(
            error,
            "facts[0].id 'test.hands' is already taken by another fact"
        );
        assert!(world == before, "a refused pack leaves the world alone");
    }

    /// [`posting_world`], which has the rooms layer, with a round for `rev`.
    fn walking_world() -> World {
        let mut world = posting_world();
        world
            .characters
            .get_mut(&actor("rev"))
            .expect("rev is in the world")
            .state
            .daily_round = vec!["at Dayspring: work at the counting house".to_string()];
        world
    }

    /// [`pack`] with the walk `rev` knows, up to the Tallage's comparison
    /// room and back to the counter, whose result the cart's inquiry lists.
    fn walking_pack() -> Value {
        let mut pack = pack();
        pack["inquiries"][0]["facts"] = json!(["test.cart", "test.walked"]);
        pack["examinations"] = json!([{"examiner": "rev",
            "walk": {"what": "the upper way and back",
                "stops": ["the comparison room", "the counter's end"]},
            "fact": "test.walked", "said": "the upper way and back is walked inside a lift"}]);
        pack
    }

    /// A walk's stops are the rooms layer's own points, the last of them
    /// where it starts and ends; the walk adds no witness, as a comparison
    /// adds none.
    #[test]
    fn a_pack_teaches_a_walk_between_rooms_nodes() {
        let mut world = walking_world();
        install(&mut world, &walking_pack().to_string()).expect("the pack installs");
        let rooms = world.nav.as_deref().expect("a street graph").rooms();
        let point = |id: &str| {
            rooms
                .nodes
                .iter()
                .find(|node| node.id == id)
                .expect("a node of rooms.json")
                .at
        };
        assert_eq!(
            world.things.methods,
            [Method {
                examiner: actor("rev"),
                how: How::Walk {
                    what: "the upper way and back".into(),
                    stops: vec![point("the comparison room"), point("the counter's end")],
                },
                fact: FactId::from_raw("test.walked"),
                said: "the upper way and back is walked inside a lift".to_string(),
            }]
        );
        assert!(
            world
                .knowledge
                .key_of(&FactId::from_raw("test.walked"))
                .is_none()
        );
    }

    /// An examination row is one form or the other, a walk names somewhere
    /// to go and back, by the rooms layer's node ids, and needs that layer.
    #[test]
    fn a_walk_the_world_cannot_make_is_refused_and_changes_nothing() {
        let refused = |mut world: World, edit: &dyn Fn(&mut Value)| {
            let before = world.clone();
            let mut pack = walking_pack();
            edit(&mut pack);
            let error = install(&mut world, &pack.to_string()).expect_err("the pack is refused");
            assert!(world == before, "a refused pack leaves the world alone");
            error
        };
        let both = "examinations[0] needs kinds or things, with game_minutes, to compare, or a \
                    walk, and only one of these";
        assert_eq!(
            refused(walking_world(), &|pack| {
                pack["examinations"][0]["kinds"] = json!(["letter", "deed"]);
                pack["examinations"][0]["game_minutes"] = 20.into();
            }),
            both
        );
        assert_eq!(
            refused(walking_world(), &|pack| {
                pack["examinations"][0]["kinds"] = json!(["letter", "deed"]);
                pack["examinations"][0]
                    .as_object_mut()
                    .expect("a row")
                    .remove("walk");
            }),
            both,
            "a comparison without its minutes"
        );
        assert_eq!(
            refused(walking_world(), &|pack| {
                pack["examinations"][0]
                    .as_object_mut()
                    .expect("a row")
                    .remove("walk");
            }),
            both,
            "neither"
        );
        assert_eq!(
            refused(walking_world(), &|pack| {
                pack["examinations"][0]["walk"]["what"] = " ".into();
            }),
            "examinations[0].walk.what is empty"
        );
        assert_eq!(
            refused(walking_world(), &|pack| {
                pack["examinations"][0]["walk"]["stops"] = json!(["the counter's end"]);
            }),
            "examinations[0].walk.stops has 1 stops; a walk goes to one at least and comes \
             back to its last, where it starts"
        );
        assert_eq!(
            refused(walking_world(), &|pack| {
                pack["examinations"][0]["walk"]["stops"][0] = "The Tallage".into();
            }),
            "examinations[0].walk.stops 'The Tallage' is not a node of the rooms layer"
        );
        let mut streetless = walking_world();
        streetless.nav = None;
        assert_eq!(
            refused(streetless, &|_| {}),
            "examinations[0].walk needs a street graph, and this world has none"
        );
        let error = refused(walking_world(), &|pack| {
            pack["examinations"][0]["walk"]["speed"] = 2.into();
        });
        assert!(
            error.starts_with("does not parse: unknown field `speed`"),
            "{error}"
        );
    }

    /// [`world`] with a clock that opens at Dayspring on `day`.
    fn opened_on(day: i64) -> World {
        let mut world = world();
        world.current_time = Some(WorldClock::new(3_600.0, Office::Dayspring, day, 0.05).at(0.0));
        world
    }

    /// The refusal of `pack` by `world`, having checked that the world is
    /// exactly as it was.
    fn refused_by(mut world: World, pack: &Value) -> String {
        let before = world.clone();
        let error = install(&mut world, &pack.to_string()).expect_err("the pack is refused");
        assert!(world == before, "a refused pack leaves the world alone");
        error
    }

    /// A pack's history counts from the day the world opens: the cart that
    /// went over the day before is dated the day before the opening, whatever
    /// day that is, and a pack that does not say so keeps the calendar's
    /// days. Nothing in a history happens after the opening, and a history
    /// needs a clock to count from.
    #[test]
    fn a_pack_history_is_dated_from_the_opening_day() {
        let cart = FactId::from_raw("test.cart");
        let mut dated = pack();
        dated["days_from_opening"] = true.into();
        dated["facts"][0]["day"] = (-1).into();
        for opening in [0, 5] {
            let mut world = opened_on(opening);
            install(&mut world, &dated.to_string()).expect("the pack installs");
            let fact = world.knowledge.fact_by_id(&cart).expect("installed");
            assert_eq!(fact.day, Some(opening - 1));
        }
        let mut calendar = opened_on(5);
        install(&mut calendar, &pack().to_string()).expect("the pack installs");
        let fact = calendar.knowledge.fact_by_id(&cart).expect("installed");
        assert_eq!(fact.day, Some(0), "the calendar's own day");

        let mut later = dated.clone();
        later["facts"][0]["day"] = 1.into();
        assert_eq!(
            refused_by(opened_on(5), &later),
            "facts[0].day 1 is after the opening: a history counted from the opening ends at day 0"
        );
        assert_eq!(
            refused_by(world(), &dated),
            "days_from_opening needs a clock to count from"
        );
    }

    /// [`pack`] with the accounts its reviewer had before the world began,
    /// from the two who saw the cart go over: `ada`'s and `bem`'s.
    fn lodged_pack() -> Value {
        let mut pack = pack();
        pack["inquiries"][0]["lodged"] = json!([
            {"fact": "test.cart", "speaker": "ada"},
            {"fact": "test.cart", "speaker": "bem"}
        ]);
        pack
    }

    /// An account lodged before the opening is a witness's own, and rests on
    /// their own eyes. Its review is dated as the player's lodging would be,
    /// and reads it as it reads theirs: two mouths and two pairs of eyes.
    /// Nothing is put in the player's notes. Somebody who had it from a
    /// witness lodges nothing before the opening.
    #[test]
    fn pre_lodged_accounts_keep_their_witness_as_origin() {
        let mut opened = opened_on(0);
        install(&mut opened, &lodged_pack().to_string()).expect("the pack installs");
        let cart = FactId::from_raw("test.cart");
        let inquiry = &opened.inquiries[0];
        let own = |speaker: &str| Lodged {
            fact: cart.clone(),
            speaker: actor(speaker),
            origin: Some(actor(speaker)),
            view: FactView::default(),
        };
        assert_eq!(inquiry.lodged, [own("ada"), own("bem")]);
        assert_eq!(
            inquiry.review_due,
            Some(0.5),
            "at the reviewer's next High Wick"
        );
        assert_eq!(inquiry.finding, None);
        let finding = reviewed(&opened);
        assert_eq!((finding.accounts, finding.sources), (2, 2));
        assert!(finding.missing.is_empty(), "{finding:?}");
        assert!(opened.knowledge.player_learned.is_empty());

        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut pack = lodged_pack();
            edit(&mut pack);
            refused_by(opened_on(0), &pack)
        };
        let second = |field: &'static str, value: &'static str| {
            move |pack: &mut Value| pack["inquiries"][0]["lodged"][1][field] = value.into()
        };
        assert_eq!(
            refused(&second("fact", "test.wheel")),
            "inquiries[0].lodged[1].fact 'test.wheel' is not a fact of this pack that 'test_cart' \
             is about"
        );
        assert_eq!(
            refused(&|pack| {
                let wheel = json!({"id": "test.wheel", "topic": "talk",
                    "said": "the off wheel was cracked", "seeded": ["bem"], "decays": false});
                pack["facts"].as_array_mut().expect("rows").push(wheel);
                pack["inquiries"][0]["lodged"][1] = json!({"fact": "test.wheel", "speaker": "bem"});
            }),
            "inquiries[0].lodged[1].fact 'test.wheel' is not a fact of this pack that 'test_cart' \
             is about"
        );
        assert_eq!(
            refused(&second("speaker", "zz999")),
            "inquiries[0].lodged[1].speaker 'zz999' is not a person in this world"
        );
        assert_eq!(
            refused(&second("speaker", "rev")),
            "inquiries[0].lodged[1].speaker 'rev' does not hold 'test.cart'"
        );
        assert_eq!(
            refused(&second("speaker", "ada")),
            "inquiries[0].lodged[1] lodges the account 'ada' gave of 'test.cart' a second time"
        );
        // `cob` had it from `ada`.
        assert_eq!(
            refused(&second("speaker", "cob")),
            "inquiries[0].lodged[1].speaker 'cob' had 'test.cart' from somebody else: an account \
             lodged before the opening is a witness's own"
        );
        let error = refused(&second("origin", "ada"));
        assert!(
            error.starts_with("does not parse: unknown field `origin`"),
            "{error}"
        );
        assert_eq!(
            refused_by(world(), &lodged_pack()),
            "inquiries[0].lodged of 'test_cart' needs a clock to date its review by"
        );
    }

    /// `review_after` dates a pre-lodged bundle's review at the first ringing
    /// of the review office strictly after the next ringing of that other
    /// office: High Wick after Lamplight is the next day's from Dayspring,
    /// and the day after's from inside a Lamplight that has already rung.
    #[test]
    fn review_after_is_the_first_ringing_after_that_office() {
        let due = |start: Office, now: f64, after: Option<&str>| {
            let mut world = world();
            world.current_time = Some(WorldClock::new(3_600.0, start, 0, 0.05).at(now));
            let mut pack = lodged_pack();
            if let Some(after) = after {
                pack["inquiries"][0]["review_after"] = after.into();
            }
            install(&mut world, &pack.to_string()).expect("the pack installs");
            world.inquiries[0].review_due.expect("a dated review")
        };
        assert_eq!(due(Office::Dayspring, 0.0, None), 0.5);
        assert_eq!(due(Office::Dayspring, 0.0, Some("lamplight")), 1.5);
        assert_eq!(due(Office::Lamplight, 0.0, None), 1.5);
        assert_eq!(due(Office::Lamplight, 0.0, Some("lamplight")), 2.5);
        assert_eq!(due(Office::Lamplight, 600.0, Some("lamplight")), 2.5);
        // After its own office, never the ringing it would otherwise have.
        assert_eq!(due(Office::Dayspring, 0.0, Some("high_wick")), 1.5);

        let mut dusk = lodged_pack();
        dusk["inquiries"][0]["review_after"] = "dusk".into();
        assert_eq!(
            refused_by(opened_on(0), &dusk),
            "inquiries[0].review_after 'dusk' is not an office: try watch, kindling, dayspring, \
             high_wick, waning, lamplight or snuffing"
        );
        let mut unlodged = pack();
        unlodged["inquiries"][0]["review_after"] = "lamplight".into();
        assert_eq!(
            refused_by(opened_on(0), &unlodged),
            "inquiries[0].review_after of 'test_cart' dates the review of what was lodged before \
             the opening, and nothing was"
        );
    }

    /// [`furnishing_pack`] with a week's leave for `bem` to search `ada`'s
    /// chest, and something `bem` remembers.
    fn granting_pack() -> Value {
        let mut pack = furnishing_pack();
        pack["grants"] = json!([{"to": "bem", "furniture": "dev_chest", "hours": 168}]);
        pack["memories"] =
            json!([{"actor": "bem", "text": " I saw the chest opened at the lamps. "}]);
        pack
    }

    /// [`posting_world`] at Dayspring on day 0.
    fn granting_world() -> World {
        let mut world = posting_world();
        world.current_time = Some(clock().at(0.0));
        world
    }

    /// Leave a pack says is already given stands as leave asked for does and
    /// runs from the opening, whether the piece's owner is this pack's or an
    /// earlier one's. A memory is private: it is the person's, once, and no
    /// fact. Each row the world cannot honour refuses the pack.
    #[test]
    fn a_pack_gives_standing_leave_and_private_memories() {
        let mut world = granting_world();
        let facts = world.knowledge.clone();
        install(&mut world, &granting_pack().to_string()).expect("the pack installs");
        let opening = Office::Dayspring.start_fraction();
        assert_eq!(
            world.things.grants,
            [Grant {
                to: actor("bem"),
                scope: "dev_chest".into(),
                until: opening + 7.0,
                withdrawn: false,
            }]
        );
        assert_eq!(
            world.characters[&actor("bem")].memories(),
            ["I saw the chest opened at the lamps."]
        );
        assert!(world.knowledge == facts, "a memory is no fact");

        let later = json!({
            "schema_version": 1,
            "facts": [],
            "grants": [{"to": "cob", "furniture": "dev_chest", "hours": 1}],
            "memories": [{"actor": "bem", "text": "I saw the chest opened at the lamps."}]
        });
        install(&mut world, &later.to_string()).expect("the later pack installs");
        assert_eq!(
            world.things.grants[1],
            Grant {
                to: actor("cob"),
                scope: "dev_chest".into(),
                until: opening + 1.0 / 24.0,
                withdrawn: false,
            }
        );
        assert_eq!(world.characters[&actor("bem")].memories().len(), 1);

        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut pack = granting_pack();
            edit(&mut pack);
            refused_by(granting_world(), &pack)
        };
        let grant = |field: &'static str, value: Value| {
            move |pack: &mut Value| pack["grants"][0][field] = value.clone()
        };
        assert_eq!(
            refused(&grant("to", "zz999".into())),
            "grants[0].to 'zz999' is not a person in this world"
        );
        assert_eq!(
            refused(&grant("furniture", "dev_sofa".into())),
            "grants[0].furniture 'dev_sofa' is not a piece of furniture or a door in this world"
        );
        assert_eq!(
            refused(&grant("furniture", "dev_shelf".into())),
            "grants[0].furniture 'dev_shelf' is nobody's: leave is an owner's to give"
        );
        assert_eq!(
            refused(&grant("to", "ada".into())),
            "grants[0].to 'ada' owns 'dev_chest' and needs nobody's leave"
        );
        for hours in [0.0, -24.0] {
            assert_eq!(
                refused(&grant("hours", hours.into())),
                format!("grants[0].hours {hours} must be a positive number of hours")
            );
        }
        let error = refused(&grant("scope", "dev_chest".into()));
        assert!(
            error.starts_with("does not parse: unknown field `scope`"),
            "{error}"
        );
        let memory = |field: &'static str, value: Value| {
            move |pack: &mut Value| pack["memories"][0][field] = value.clone()
        };
        assert_eq!(
            refused(&memory("actor", "zz999".into())),
            "memories[0].actor 'zz999' is not a person in this world"
        );
        assert_eq!(
            refused(&memory("text", " ".into())),
            "memories[0].text is empty"
        );
        assert_eq!(
            refused(&memory("text", "x".repeat(MEMORY_MAX_CHARS + 1).into())),
            format!("memories[0].text is longer than {MEMORY_MAX_CHARS} characters")
        );
        assert_eq!(
            refused_by(posting_world(), &granting_pack()),
            "grants[0] needs a clock to date it by"
        );
    }

    /// [`pack`] with a tally `rev` holds and a carter's docket `cob` holds and
    /// keeps. `rev` compares the two, the cart's inquiry lists what he finds,
    /// and its full finding lets the player take the tally.
    fn naming_pack() -> Value {
        let mut pack = pack();
        pack["inquiries"][0]["facts"] = json!(["test.cart", "test.tallied"]);
        pack["inquiries"][0]["search"] = json!({"thing": "tally", "hours": 72});
        pack["things"] = json!([
            {"id": "tally", "held_by": "rev", "kind": "ledger", "display": "tally of the ford",
             "title": "The ford", "text": "Carts over, this day: one."},
            {"id": "docket", "held_by": "cob", "keeper": "cob", "kind": "letter",
             "display": "carter's docket"}
        ]);
        pack["examinations"] = json!([{"examiner": "rev", "things": ["tally", "docket"],
            "game_minutes": 20, "fact": "test.tallied",
            "said": "the tally and the docket count the same carts"}]);
        pack
    }

    /// A thing may be laid in somebody's hands, a document with its words,
    /// and a kept one is its keeper's to have back. A comparison may name the
    /// two things it sets side by side, and a matter the thing its finding lets
    /// the player take: each is the very item laid.
    #[test]
    fn a_held_by_thing_is_in_hands_with_its_text() {
        let mut world = comparing_world();
        install(&mut world, &naming_pack().to_string()).expect("the pack installs");
        let held = |who: &str| world.characters[&actor(who)].holds().to_vec();
        let (tally, docket) = (held("rev")[0].clone(), held("cob")[0].clone());
        assert_eq!((held("rev").len(), held("cob").len()), (1, 1));
        assert_eq!(
            world.item_catalog.display_name(&world.items[&tally]),
            "tally of the ford"
        );
        assert!(world.things.placed.is_empty(), "nothing lies in furniture");
        assert_eq!(
            world.things.texts,
            BTreeMap::from([(
                tally.clone(),
                Text {
                    title: "The ford".to_string(),
                    body: "Carts over, this day: one.".to_string(),
                }
            )])
        );
        assert_eq!(
            world.things.keepers,
            BTreeMap::from([(docket.clone(), actor("cob"))])
        );
        assert_eq!(
            world.things.methods[0].how,
            How::CompareThese {
                items: [tally.clone(), docket],
                minutes: 20.0,
            }
        );
        assert_eq!(
            world.inquiries[0].search,
            Some(Search {
                scope: Scope::Thing(tally),
                hours: 72.0,
            })
        );
        world.assert_invariants();
    }

    #[test]
    fn a_thing_in_hands_or_kept_the_world_cannot_honour_is_refused_and_changes_nothing() {
        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut pack = naming_pack();
            edit(&mut pack);
            refused_by(comparing_world(), &pack)
        };
        let thing = |row: usize, field: &'static str, value: Value| {
            move |pack: &mut Value| pack["things"][row][field] = value.clone()
        };
        let one_place = "things[0] of 'tally' lies in a piece of furniture or in somebody's \
                         hands: give `in` or `held_by`, and not both";
        assert_eq!(refused(&thing(0, "in", "dev_shelf".into())), one_place);
        assert_eq!(
            refused(&|pack| {
                pack["things"][0]
                    .as_object_mut()
                    .expect("a row")
                    .remove("held_by");
            }),
            one_place
        );
        assert_eq!(
            refused(&thing(0, "held_by", "zz999".into())),
            "things[0].held_by 'zz999' is not a person in this world"
        );
        assert_eq!(
            refused(&thing(1, "keeper", "zz999".into())),
            "things[1].keeper 'zz999' is not a person in this world"
        );
        assert_eq!(
            refused(&thing(1, "kind", "apple".into())),
            "things[1].keeper of 'docket' keeps a kind that stacks: a kept thing is one thing"
        );
        let mut with_player = comparing_world();
        with_player.add_character(body("player", Control::Player));
        let mut pack = naming_pack();
        pack["things"][1]["keeper"] = "player".into();
        assert_eq!(
            refused_by(with_player, &pack),
            "things[1].keeper of 'docket' is the player, who takes nothing back but by their own \
             hand"
        );
    }

    /// A search names a piece somebody owns, in this world or this pack, or a
    /// thing of the pack, and how long the leave lasts.
    #[test]
    fn a_search_names_an_owned_piece_or_a_thing_of_the_pack() {
        let mut desk = pack();
        desk["owners"] = json!([{"furniture": "dev_desk", "owner": "ada", "leave_hours": null}]);
        desk["inquiries"][0]["search"] = json!({"piece": "dev_desk", "hours": 72});
        let mut world = posting_world();
        install(&mut world, &desk.to_string()).expect("the pack installs");
        assert_eq!(
            world.inquiries[0].search,
            Some(Search {
                scope: Scope::Piece("dev_desk".to_string()),
                hours: 72.0,
            })
        );
        desk["inquiries"][0]["search"]["piece"] = "dev_shelf".into();
        assert_eq!(
            refused_by(posting_world(), &desk),
            "inquiries[0].search.piece 'dev_shelf' is nobody's: anybody may open it already"
        );
    }

    #[test]
    fn a_named_comparison_or_search_the_world_cannot_honour_is_refused_and_changes_nothing() {
        let refused = |edit: &dyn Fn(&mut Value)| {
            let mut pack = naming_pack();
            edit(&mut pack);
            refused_by(comparing_world(), &pack)
        };
        assert_eq!(
            refused(&|pack| pack["examinations"][0]["things"][1] = "wheel".into()),
            "examinations[0].things 'wheel' is not a thing of this pack"
        );
        assert_eq!(
            refused(&|pack| pack["examinations"][0]["things"][1] = "tally".into()),
            "examinations[0].things names 'tally' twice: a comparison sets two things side by side"
        );
        assert_eq!(
            refused(&|pack| {
                let docket = pack["things"][1].as_object_mut().expect("a row");
                docket.insert("kind".into(), "apple".into());
                docket.remove("keeper");
            }),
            "examinations[0].things 'docket' is of a kind that stacks: it names one thing"
        );
        let one_way = "examinations[0] needs kinds or things, with game_minutes, to compare, or a \
                       walk, and only one of these";
        assert_eq!(
            refused(&|pack| pack["examinations"][0]["kinds"] = json!(["ledger", "letter"])),
            one_way
        );
        assert_eq!(
            refused(&|pack| {
                pack["examinations"][0]
                    .as_object_mut()
                    .expect("a row")
                    .remove("game_minutes");
            }),
            one_way
        );
        assert_eq!(
            refused(&|pack| pack["examinations"][0]["game_minutes"] = 0.into()),
            "examinations[0].game_minutes 0 must be a positive number of game minutes"
        );

        assert_eq!(
            refused(&|pack| pack["inquiries"][0]["search"]["thing"] = "wheel".into()),
            "inquiries[0].search.thing 'wheel' is not a thing of this pack"
        );
        assert_eq!(
            refused(&|pack| pack["inquiries"][0]["search"]["piece"] = "dev_desk".into()),
            "inquiries[0].search of 'test_cart' names a piece or a thing to search, and one of them"
        );
        for hours in [0.0, -1.0] {
            assert_eq!(
                refused(&|pack| pack["inquiries"][0]["search"]["hours"] = hours.into()),
                format!("inquiries[0].search.hours {hours} must be a positive number of hours")
            );
        }
        assert_eq!(
            refused(&|pack| {
                pack["inquiries"][0]["search"] = json!({"piece": "dev_desk", "hours": 72});
            }),
            "inquiries[0].search.piece 'dev_desk' needs the rooms layer, and this world has no \
             street graph"
        );
        let error = refused(&|pack| pack["inquiries"][0]["search"]["until"] = 3.into());
        assert!(
            error.starts_with("does not parse: unknown field `until`"),
            "{error}"
        );
    }

    /// `id` as somebody who serves the city's law, which is whom a matter's
    /// order or recall needs as its reviewer.
    fn sworn(world: &mut World, id: &str) {
        world
            .characters
            .get_mut(&actor(id))
            .expect("in the world")
            .sheet
            .lore = Some(
            serde_json::from_value(json!({
                "significance": "minor",
                "planning_ward": "bell_and_sluice",
                "age": 40,
                "gender": "f",
                "occupation_id": "civic_officer",
                "district": "Bell-and-Sluice streets",
                "children": [],
                "circumstances": [],
                "conditions": [],
                "core_character_description": "",
                "extended_character_description": ""
            }))
            .expect("a law profile"),
        );
    }

    /// The cart's matter as a word: its full finding orders `ada` taken,
    /// whom it is about, and puts about what it found, which she tells as
    /// her own.
    fn worded_pack() -> Value {
        let mut pack = pack();
        let matter = &mut pack["inquiries"][0];
        matter["order"] = json!({"subject": "ada", "about": "the drover in the brown hood",
            "deed": "left the cart standing in the ford"});
        matter["word"] = json!({
            "said": "the reeve's clerk has found that {subject} left the cart standing in the ford",
            "own": "the reeve's clerk has found that I left the cart standing in the ford"
        });
        pack
    }

    /// [`world`], with `dan`, the player and `rev` sworn, [`worded_pack`] in
    /// it and the clock at 07:00 on day 0.
    fn worded_world() -> World {
        let mut world = world();
        world.add_character(body("dan", Control::Llm));
        world.add_character(body("player", Control::Player));
        sworn(&mut world, "rev");
        install(&mut world, &worded_pack().to_string()).expect("the pack installs");
        world.current_time = Some(clock().at(0.0));
        world
    }

    /// Hold the cart's review at the ringing it is due at.
    fn review_when_due(world: &mut World) -> Vec<String> {
        let due = world.inquiries[0].review_due.expect("a review is due");
        let opening = clock().at(0.0).game_days();
        world.current_time = Some(clock().at((due - opening) * 3_600.0 + 1.0));
        hold_reviews(world)
    }

    /// The shipped prompt strings, as a sheet renders a holding.
    fn strings() -> crate::prompt::PromptStrings {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |name: &str| {
            std::fs::read_to_string(root.join("assets/prompts").join(name))
                .unwrap_or_else(|error| panic!("read {name}: {error}"))
        };
        crate::prompt::PromptEnv::new(&read("turn.j2"), &read("night.j2"), &read("strings.toml"))
            .expect("the shipped prompt assets load")
            .strings()
            .clone()
    }

    /// M10: a matter's first full finding puts its word about, and no other
    /// review does. A short finding says nothing. The full one is news of the
    /// law in the reviewer's ward's air: the reviewer holds it as one who was
    /// there, and so does its subject, whose account was lodged, in her own
    /// words; the other witness lodged has it from the reviewer, and nobody
    /// else is told. A later full review, of more accounts, mints nothing.
    #[test]
    fn a_first_full_finding_puts_its_word_about_once() {
        let mut world = worded_world();
        let word = FactId::from_raw("test_cart.word");
        lodge_cart(&mut world, &["ada"]);
        let lines = review_when_due(&mut world);
        assert_eq!(lines.len(), 1, "the short review alone: {lines:?}");
        assert!(
            world.knowledge.key_of(&word).is_none(),
            "a short finding says nothing"
        );

        lodge_cart(&mut world, &["bem"]);
        let lines = review_when_due(&mut world);
        let about = "[inquiry] test_cart.word goes about: held by ada, rev, told to bem";
        assert!(lines.iter().any(|line| line == about), "{lines:?}");
        let key = world.knowledge.key_of(&word).expect("the word");
        let fact = world.knowledge.fact(key).expect("installed").clone();
        assert!(fact.decays);
        assert_eq!(fact.topic, Topic::Law);
        assert_eq!(fact.subject, [actor("ada")]);
        assert_eq!(fact.seeded, BTreeSet::from([actor("ada"), actor("rev")]));
        let held = |world: &World, who: &str| knowledge::holds(world, &actor(who), &word);
        assert_eq!(held(&world, "rev").map(|held| held.hops), Some(0));
        assert_eq!(held(&world, "ada").map(|held| held.hops), Some(0));
        let told = held(&world, "bem").expect("bem, whose account was lodged");
        assert_eq!((told.hops, told.from.clone()), (1, Some(actor("rev"))));
        for nobody in ["cob", "dan", "player"] {
            assert!(held(&world, nobody).is_none(), "{nobody} was told nothing");
        }
        let at = world.characters[&actor("rev")].position_m();
        let ward = world.ward_at(at).expect("the reviewer stands in a ward");
        assert!(
            world.knowledge.drift(ward, key).is_some(),
            "in the ward's air"
        );

        let now = world.current_time.map(|time| time.game_days());
        let strings = strings();
        let ada = held(&world, "ada").expect("seeded");
        let hers = knowledge::render_line(&world, &actor("ada"), key, &ada, &strings, now)
            .expect("the subject tells it as her own");
        assert!(
            hers.contains("has found that I left the cart standing in the ford"),
            "{hers}"
        );
        let his = knowledge::render_line(&world, &actor("bem"), key, &told, &strings, now)
            .expect("bem can say it");
        assert!(his.contains("left the cart standing in the ford"), "{his}");
        assert!(!his.contains(" I left"), "{his}");

        let sequence = fact.sequence;
        lodge_cart(&mut world, &["cob"]);
        let lines = review_when_due(&mut world);
        let finding = world.inquiries[0].finding.as_ref().expect("reviewed again");
        assert!(finding.missing.is_empty(), "full again: {lines:?}");
        assert!(
            lines.iter().all(|line| !line.contains(".word")),
            "{lines:?}"
        );
        let again = world.knowledge.fact(key).expect("still about");
        assert_eq!(again.sequence, sequence, "minted once");
        assert!(held(&world, "cob").is_none());
    }

    /// The words and the comparisons' results are the facts installed only in
    /// play. No fact row, of this pack or a later one, takes a word's id, nor
    /// may a matter list a word, which is news; a word's id that a fact
    /// already has is refused. An agreement or an owner may wait on a word,
    /// and only on what is a fact or will be one. A word's own line comes
    /// exactly with its subject, and its said text is a fact's.
    #[test]
    fn the_late_minted_ids_are_nobody_elses() {
        /// [`pack`] with a word on the cart's matter, then `edit`.
        fn word(edit: impl Fn(&mut Value)) -> impl Fn(&mut Value) {
            move |pack: &mut Value| {
                let said = "the cart was found to go over by itself";
                pack["inquiries"][0]["word"] = json!({ "said": said });
                edit(pack);
            }
        }
        let row = json!({"id": "test_cart.word", "topic": "talk", "said": "the cart is talked of",
            "seeded": ["ada"]});
        assert_eq!(
            refused(word(|pack| pack["facts"]
                .as_array_mut()
                .expect("rows")
                .push(row.clone()))),
            "facts[1].id 'test_cart.word' is already taken by another fact"
        );
        assert_eq!(
            refused(word(
                |pack| pack["inquiries"][0]["facts"] = json!(["test_cart.word"])
            )),
            "inquiries[0].facts 'test_cart.word' is not a fact of this pack"
        );
        assert_eq!(
            refused(word(
                |pack| pack["inquiries"][0]["word"]["own"] = "I saw it go".into()
            )),
            "inquiries[0].word of 'test_cart' has an own line, and the finding orders nobody and \
             recalls no order: an own line is its subject's"
        );
        assert_eq!(
            refused(word(|pack| {
                pack["inquiries"][0]["word"]["said"] = "{subject} let the cart go".into();
            })),
            "inquiries[0].word of 'test_cart': fact test_cart.word names a {subject} placeholder \
             but has no subject to put in it"
        );
        let error = refused(word(|pack| {
            pack["inquiries"][0]["word"]["said"] = "the {cart".into()
        }));
        assert!(error.contains("has an unclosed '{'"), "{error}");
        let error = refused(word(|pack| {
            pack["inquiries"][0]["word"]["heard"] = "x".into()
        }));
        assert!(
            error.starts_with("does not parse: unknown field `heard`"),
            "{error}"
        );
        let mut earlier = world();
        let named = json!({"schema_version": 1, "facts": [row.clone()]});
        install(&mut earlier, &named.to_string()).expect("a plain fact pack");
        let mut worded = pack();
        word(|_| {})(&mut worded);
        assert_eq!(
            install(&mut earlier, &worded.to_string()),
            Err(
                "inquiries[0].word of 'test_cart' goes about as 'test_cart.word', which is \
                 already taken by another fact"
                    .to_string()
            )
        );

        // A word's subject is the finding's order's, or the recalled order's.
        let mut lawful = world();
        sworn(&mut lawful, "rev");
        let mut unowned = worded_pack();
        unowned["inquiries"][0]["word"]
            .as_object_mut()
            .expect("a word")
            .remove("own");
        assert_eq!(
            install(&mut lawful.clone(), &unowned.to_string()),
            Err(
                "inquiries[0].word of 'test_cart' needs an own line: it is about 'ada', who tells \
                 it in their own words"
                    .to_string()
            )
        );
        install(&mut lawful, &worded_pack().to_string()).expect("the worded pack installs");
        let later = json!({"schema_version": 1, "facts": [{"id": "test.found", "topic": "talk",
            "said": "the cart was found mended", "seeded": ["cob"], "decays": false}],
            "inquiries": [{"id": "test_found", "title": "The cart mended", "reviewer": "rev",
            "review_office": "waning", "facts": ["test.found"], "sources_needed": 1,
            "finding": "The cart was mended.", "recalls": "test_cart",
            "word": {"said": "{subject} is no longer wanted for the cart"}}]});
        assert_eq!(
            install(&mut lawful.clone(), &later.to_string()),
            Err("inquiries[0].word of 'test_found' needs an own line: it is about 'ada', who tells \
                 it in their own words"
                .to_string())
        );
        let mut later = later;
        later["inquiries"][0]["word"]["own"] = "I am no longer wanted for the cart".into();
        let before = lawful.clone();
        let taken = json!({"schema_version": 1, "facts": [{"id": "test_found.word",
            "topic": "talk", "said": "x", "seeded": ["cob"]}]});
        let mut both = later.clone();
        both["facts"]
            .as_array_mut()
            .expect("rows")
            .push(taken["facts"][0].clone());
        assert_eq!(
            install(&mut lawful, &both.to_string()),
            Err("facts[1].id 'test_found.word' is already taken by another fact".to_string())
        );
        assert!(lawful == before);
        install(&mut lawful, &later.to_string()).expect("the recall's word installs");
        assert_eq!(
            install(&mut lawful, &taken.to_string()),
            Err("facts[0].id 'test_found.word' is already taken by another fact".to_string()),
            "nor by a later pack"
        );

        // Waiting on a word, or on what is no fact.
        let waiting = |when: &str| {
            let mut furnished = furnishing_pack();
            furnished["facts"] = pack()["facts"].clone();
            furnished["inquiries"] = pack()["inquiries"].clone();
            word(|_| {})(&mut furnished);
            furnished["owners"][0]["withdraw_when"] = json!([when]);
            furnished["agreements"] = json!([{"id": "test_quiet", "payer": "ada", "payee": "bem",
                "sparks": 1, "purpose": "quiet", "terms": "say nothing", "office": "waning",
                "offered_when": [when]}]);
            furnished
        };
        let mut world = granting_world();
        install(&mut world, &waiting("test_cart.word").to_string()).expect("waits on the word");
        assert_eq!(
            world.things.owners["dev_chest"].withdraw_when,
            [FactId::from_raw("test_cart.word")]
        );
        assert_eq!(
            world.agreements[0].offered_when,
            [FactId::from_raw("test_cart.word")]
        );
        let mut pack = waiting("test.nothing");
        assert_eq!(
            refused_by(granting_world(), &pack),
            "agreements[0].offered_when 'test.nothing' is not a fact of this pack or this world"
        );
        pack["agreements"] = json!([]);
        assert_eq!(
            refused_by(granting_world(), &pack),
            "owners[0].withdraw_when 'test.nothing' is not a fact of this pack or this world"
        );
    }

    /// An owner's row and a standing grant may name a door, spelled `door`,
    /// and an id that names a piece of furniture and a door at once is
    /// refused.
    #[test]
    fn an_owner_and_a_grant_may_name_a_door() {
        let doors = json!({"schema_version": 1, "facts": [],
            "owners": [{"door": "dev_door_b", "owner": "ada", "leave_hours": 2}],
            "grants": [{"to": "player", "door": "dev_door_b", "hours": 168}]});
        let mut world = granting_world();
        install(&mut world, &doors.to_string()).expect("the doors pack installs");
        assert_eq!(world.things.owners["dev_door_b"].owner, actor("ada"));
        assert_eq!(world.things.grants[0].scope, "dev_door_b");

        let mut rooms: Value =
            serde_json::from_str(crate::rooms::ROOMS_JSON).expect("rooms.json parses");
        rooms["furniture"][0]["id"] = "dev_door_b".into();
        let nav = NavData::from_parts(
            include_str!("../../../assets/world/navigation.json"),
            include_bytes!("../../../assets/world/navigation.bin"),
        )
        .and_then(|nav| nav.with_rooms(&rooms.to_string()))
        .expect("a shelf with a door's id still parses");
        let mut world = granting_world();
        world.nav = Some(Arc::new(nav));
        assert_eq!(
            refused_by(world, &doors),
            "owners[0].furniture 'dev_door_b' names both a piece of furniture and a door"
        );
    }

    #[test]
    fn an_unknown_field_or_schema_is_refused() {
        let error = refused(|pack| pack["verdict"] = "guilty".into());
        assert!(
            error.starts_with("does not parse: unknown field `verdict`"),
            "{error}"
        );
        let error = refused(|pack| pack["schema_version"] = 2.into());
        assert_eq!(error, "schema_version 2 is not supported; expected 1");
    }
}
