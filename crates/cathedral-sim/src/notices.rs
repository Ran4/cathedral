//! Ward notices (`features/implemented/law_and_order.md` M3): the gossip network the sim
//! already implies, made a world fact with a decay clock.
//!
//! A notice is a wrong on the ward's tongues — "an outland stranger took a
//! boy's spark at the tenter-frames" — raised by a law-cast actor with the
//! `raise_notice` verb after hearing a report or witnessing the deed. The
//! prose carries *descriptions and places, never ids* (the "unknown people"
//! rule; strangers have no names), while the record privately keeps the
//! accused/wronged ids the raiser supplied so a settlement can find its notice.
//!
//! **Settling is an act, not plumbing** (M3.5). A word comes off the ward's
//! tongues because somebody with standing — the law cast, or the wronged party
//! themselves — chose to end it with `settle_notice`. Handing over a purse
//! never settles anything by itself: it earns the acceptor a percept saying
//! this may be what the word wants, and the turn in which to judge it. That is
//! what lets a bench sergeant take a bribe and keep the word alive, and what
//! keeps a loaf bought from an accused baker from quietly laundering a theft.
//! Only two transfers settle on their own, because no verb could reach them:
//! the accused handing back *the very thing the notice names* ([`WardNotice::taken`]),
//! and the player as the wronged party, who has no verbs at all.
//!
//! Who carries the word: the law cast always; ordinary citizens are diluted
//! through the same deterministic-hash idiom as the curiosity gate
//! (`attention::curiosity_of` — the sim contains no RNG anywhere, so which
//! gossips repeat a story is a pure function of the notice and the person).
//! Carriers see the standing `word_in_the_ward` sheet section and get one
//! arrival percept — the percept is load-bearing, not decoration: a non-empty
//! inbox is what admits an idle turn (`attention::Novelty`), and the sheet
//! section alone would be invisible to the news gate.
//!
//! Confrontation is proximity, not procedure: when a law-cast carrier first
//! shares hearing range with the accused while the notice is live, they get a
//! face-to-face percept (`confront`, ticked by the engine) and act as their
//! character. No accuse verb exists — speech plus the percept is enough.
//!
//! **Refusal has a floor** (M4). A word that nobody answers used to decay and
//! nothing else; now it climbs. An officer out of patience calls the accused to
//! answer by a named office bell (`summon`), and a summons still live when that
//! bell rings becomes a **warrant** on the clock edge — a cried order
//! ([`crate::orders`]), after which any law-cast actor may take the accused
//! anywhere in the city ([`crate::custody`]). Both rungs clear
//! [`WardNotice::served`], because every rung above the second assumes the
//! officer keeps being told the accused is standing in front of them, and a
//! once-ever percept would stall the ladder after one encounter. A warranted
//! notice is also exempt from oldest-out eviction: a warrant ends because
//! somebody ended it, never because the ward changed the subject.
//!
//! Hearsay (M7) climbs no higher than the summons: a word had at second hand
//! never becomes a warrant ([`Notices::issue_warrants`]).
//!
//! A finding's order (M7) rides a notice too, but it is no gossip: only the law
//! who have had it carry it ([`carries`]), and once it is discharged nobody
//! does.
//!
//! Settlement is what discharges every rung — there is no separate "presented
//! myself" state. Going and dealing with it *is* restitution, or it is talking
//! the officer round until they call `settle_notice`.

use std::{
    collections::BTreeSet,
    hash::{DefaultHasher, Hash, Hasher},
};

use crate::{
    HEARING_RADIUS_M,
    attention::curiosity_of,
    character::{Character, Control, Presence},
    clock::Office,
    ids::{ActorId, ItemId},
    marks::{MarkAnchor, MarkKind},
    orders::{self, Order, OrderState},
    world::World,
};

/// The occupations that serve the city's law: they may `raise_notice` and
/// `settle_notice`, and they always carry the word.
/// Deliberately narrower than `attention::RESERVED_TRADES` — a scribe is
/// reserved company, not a law officer — and deliberately including the
/// toll-house's revenue men, who share Odo Trask's counter at the Tallage.
pub const LAW_OCCUPATIONS: &[&str] = &[
    "bailiff_and_gaoler",
    "court_officer",
    "civic_officer",
    "custody_clerk",
    "watchman_and_keeper",
    "militia_and_soldier",
    "revenue_worker",
];

/// How long the ward talks before the word dies down on its own: twenty game
/// days (at the shipped clock, twenty real hours) — a small wrong is worth
/// most of a season of cold shoulders, and the only quick way out is
/// restitution. Still finite, so an unsettled wrong does not brand a stranger
/// forever.
pub const NOTICE_LIFE_GAME_DAYS: f64 = 20.0;

/// The most live notices the ward holds at once: raising past the cap drops
/// the oldest *unwarranted* one. Guards the prompt budget (the sheet renders at
/// most [`NOTICES_SHEET_MAX`] anyway) and bounds an LLM that spams the verb.
pub const NOTICES_MAX_LIVE: usize = 8;

/// How recently an officer must have raised a notice themselves for it to
/// stand in for the lore's *breach of the peace the watchman witnessed* — one
/// game hour ([`Notices::fresh_own_notice`]). You saw it, it was just now, you
/// may take them without waiting for a bench.
pub const WITNESSED_BREACH_GAME_DAYS: f64 = 1.0 / 24.0;

/// The most notices one sheet renders — newest first, like `recent_history`.
pub const NOTICES_SHEET_MAX: usize = 4;

/// How far up the ladder one word has climbed (M4). Rungs 1–2 of the design's
/// six are both [`Self::Word`] — a demand is speech, not state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rung {
    /// Declared first: derived Ord makes hearsay lower than every other word.
    Hearsay,
    /// The live notice; carriers cool toward the accused.
    Word,
    /// An officer has called them to answer by a named bell.
    Summoned,
    /// The bell rang and the word still stood. Any law-cast actor may take them.
    Warranted,
}

/// An officer out of patience, calling the accused to answer by a named office
/// bell. Nothing but settling the notice discharges it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Summons {
    /// Who called them, so the sheet and the HUD can name the door.
    pub by: ActorId,
    /// The bell named — the deadline as the city itself states it.
    pub office: Office,
    /// Absolute game-days at which that bell rings. `None` in clock-less worlds,
    /// where the summons never comes due (the hermetic tests have no time to
    /// pass), exactly as an undated notice never decays.
    pub due_game_days: Option<f64>,
}

/// One wrong on the ward's tongues.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WardNotice {
    /// Monotonic per-world; the salt that decides which gossips carry it.
    pub id: u64,
    /// The accused as prose — a description, never a bare id.
    pub about: String,
    /// What they did.
    pub deed: String,
    /// Where, as prose ("the tenter-frames"), when the raiser gave one.
    pub place: Option<String>,
    /// "Highmarket's Dayspring" — stamped from the world clock at raise, so
    /// the word ages in speech the way the sheet's `the_day` reads. `None` in
    /// clock-less worlds.
    pub since: Option<String>,
    /// Absolute game-days at raise; `None` in clock-less worlds, where the
    /// notice never decays (the tests' hermetic worlds have no time to pass).
    pub raised_game_days: Option<f64>,
    pub raised_by: ActorId,
    /// Private settlement linkage, never rendered: who the raiser meant.
    /// Without it the notice can only expire.
    pub accused: Option<ActorId>,
    /// Who was wronged. They may settle their own word whether or not they
    /// serve the law, and they always carry it ([`carries`]) — the sheet is
    /// where they read the number `settle_notice` names.
    pub wronged: Option<ActorId>,
    /// The thing taken, when the raiser knew it (M3.5). The one transfer that
    /// needs no verb: the accused handing *this* back to the wronged is not a
    /// judgement call, so it settles the word on its own.
    pub taken: Option<ItemId>,
    /// Rung 3 (M4): the bell the accused was told to answer by, and who told
    /// them. `None` while the word is only a word.
    pub summons: Option<Summons>,
    /// Rung 4: an order. A summons that went unanswered past its own bell
    /// carries a cried one, and any law-cast actor may `seize` the accused
    /// anywhere in the city; a finding's order only those who have had it.
    pub order: Option<Order>,
    /// The raiser was told; they did not witness the deed.
    pub hearsay: bool,
    /// Law-cast carriers already served the face-to-face percept, once each.
    /// Cleared on every rung change ([`Notices::summon`],
    /// [`Notices::issue_warrants`]): the officer must be told again exactly when
    /// there is something new to say.
    served: BTreeSet<ActorId>,
}

impl WardNotice {
    /// The one prose line everything renders — the sheet bullet, and the body
    /// of the arrival/confrontation/settlement percepts. The rung rides it
    /// (M4), so an officer confronted again after an escalation reads the new
    /// standing in the same sentence they read the wrong.
    pub fn line(&self) -> String {
        let mut line = format!("{} — {}", self.about, self.deed);
        if let Some(place) = &self.place {
            line.push_str(&format!(", at {place}"));
        }
        if let Some(since) = &self.since {
            line.push_str(&format!("; the word since {since}"));
        }
        let committed = self
            .order
            .as_ref()
            .is_some_and(|order| order.state() == OrderState::Committed);
        if self.from_finding() && committed {
            line.push_str("; held on a finding");
        } else if self.from_finding() {
            line.push_str("; a finding orders them taken to the Stone House");
        } else if self.answered() {
            line.push_str("; its warrant is discharged");
        } else if self.order.is_some() {
            line.push_str("; a warrant stands, and any who serve the law may take them");
        } else if let Some(summons) = &self.summons {
            line.push_str(&format!(
                "; summoned to answer by {}",
                summons.office.label()
            ));
            if self.hearsay {
                line.push_str(", but had at second hand, so no warrant can follow");
            }
        } else if self.hearsay {
            line.push_str("; had at second hand, and nobody saw it");
        }
        line
    }

    /// How far up the ladder this word has climbed. A discharged order no
    /// longer warrants anything.
    pub fn rung(&self) -> Rung {
        if self.order.is_some() && !self.answered() {
            Rung::Warranted
        } else if self.summons.is_some() {
            Rung::Summoned
        } else if self.hearsay {
            Rung::Hearsay
        } else {
            Rung::Word
        }
    }

    /// Whether this word carries a finding's order.
    pub fn from_finding(&self) -> bool {
        self.order
            .as_ref()
            .is_some_and(|order| order.inquiry.is_some())
    }

    /// Whether its order has been discharged. An order carried out, or let go,
    /// is never a warrant to take its subject again. A finding's word then
    /// asks nothing of anybody; a cried word still stands against its subject
    /// until it dies down, and giving back what was taken still answers it.
    pub fn answered(&self) -> bool {
        self.order
            .as_ref()
            .is_some_and(|order| order.state() == OrderState::Discharged)
    }
}

/// The ward's live notices. A field of [`World`] — the prompt renders them and
/// actions branch on them, so they are world state, not engine bookkeeping —
/// but the decay clock is driven from outside (`Engine::poll`), because the
/// sim is clock-free by design.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Notices {
    live: Vec<WardNotice>,
    next_id: u64,
}

impl Notices {
    /// Record a raised notice, oldest-out past [`NOTICES_MAX_LIVE`]. Returns
    /// the assigned id, or `None` when the ward is full of warrants.
    ///
    /// Oldest-out **skips warranted notices** (M4). Without that a talkative
    /// ward could evict a warrant with gossip — and M4d's escape notice could
    /// evict the very notice it escalated from — so a warrant would end because
    /// the subject changed rather than because anybody decided anything. When
    /// all [`NOTICES_MAX_LIVE`] carry warrants there is nothing evictable left
    /// and the raise is refused instead.
    #[allow(clippy::too_many_arguments)]
    pub fn raise(
        &mut self,
        about: String,
        deed: String,
        place: Option<String>,
        since: Option<String>,
        raised_game_days: Option<f64>,
        raised_by: ActorId,
        accused: Option<ActorId>,
        wronged: Option<ActorId>,
        taken: Option<ItemId>,
    ) -> Option<u64> {
        self.push(
            false,
            about,
            deed,
            place,
            since,
            raised_game_days,
            raised_by,
            accused,
            wronged,
            taken,
        )
    }

    /// The same settlement path, with an explicit second-hand origin.
    #[allow(clippy::too_many_arguments)]
    pub fn raise_hearsay(
        &mut self,
        about: String,
        deed: String,
        place: Option<String>,
        since: Option<String>,
        raised_game_days: Option<f64>,
        raised_by: ActorId,
        accused: Option<ActorId>,
        wronged: Option<ActorId>,
        taken: Option<ItemId>,
    ) -> Option<u64> {
        self.push(
            true,
            about,
            deed,
            place,
            since,
            raised_game_days,
            raised_by,
            accused,
            wronged,
            taken,
        )
    }

    /// Record the word a finding's `order` goes about in, raised by its
    /// reviewer against `accused`, and return its id. Never refused for room:
    /// when every live notice carries a warrant this one is the ward's one
    /// too many, and a finding gives at most one.
    #[allow(clippy::too_many_arguments)]
    pub fn raise_order(
        &mut self,
        about: String,
        deed: String,
        since: Option<String>,
        raised_game_days: Option<f64>,
        raised_by: ActorId,
        accused: ActorId,
        order: Order,
    ) -> u64 {
        self.make_room();
        self.append(WardNotice {
            id: 0,
            about,
            deed,
            place: None,
            since,
            raised_game_days,
            raised_by,
            accused: Some(accused),
            wronged: None,
            taken: None,
            summons: None,
            order: Some(order),
            hearsay: false,
            served: BTreeSet::new(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        hearsay: bool,
        about: String,
        deed: String,
        place: Option<String>,
        since: Option<String>,
        raised_game_days: Option<f64>,
        raised_by: ActorId,
        accused: Option<ActorId>,
        wronged: Option<ActorId>,
        taken: Option<ItemId>,
    ) -> Option<u64> {
        if !self.make_room() {
            return None;
        }
        Some(self.append(WardNotice {
            id: 0,
            about,
            deed,
            place,
            since,
            raised_game_days,
            raised_by,
            accused,
            wronged,
            taken,
            summons: None,
            order: None,
            hearsay,
            served: BTreeSet::new(),
        }))
    }

    /// Drop the oldest unwarranted notice when the ward is at its cap.
    /// Returns whether there is room under it now.
    fn make_room(&mut self) -> bool {
        if self.live.len() < NOTICES_MAX_LIVE {
            return true;
        }
        let Some(oldest) = self
            .live
            .iter()
            .position(|notice| notice.rung() != Rung::Warranted)
        else {
            return false;
        };
        self.live.remove(oldest);
        true
    }

    /// Give `notice` the next id and put it on the ward's tongues.
    fn append(&mut self, mut notice: WardNotice) -> u64 {
        self.next_id += 1;
        notice.id = self.next_id;
        self.live.push(notice);
        self.next_id
    }

    pub fn live(&self) -> &[WardNotice] {
        &self.live
    }

    /// The notice with this id, while the ward is still saying it.
    pub fn get(&self, id: u64) -> Option<&WardNotice> {
        self.live.iter().find(|notice| notice.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut WardNotice> {
        self.live.iter_mut().find(|notice| notice.id == id)
    }

    /// Rung 3 (M4): call the accused to answer by `office`, which rings at
    /// `due_game_days`. Clears `served`, so every law carrier is confronted
    /// afresh — that is precisely the moment they should look at the accused
    /// again. Returns `false` for an unknown notice or one already summoned or
    /// carrying an order; there is no un-summoning.
    pub fn summon(
        &mut self,
        id: u64,
        by: ActorId,
        office: Office,
        due_game_days: Option<f64>,
    ) -> bool {
        let Some(notice) = self.live.iter_mut().find(|notice| notice.id == id) else {
            return false;
        };
        if notice.summons.is_some() || notice.order.is_some() {
            return false;
        }
        notice.summons = Some(Summons {
            by,
            office,
            due_game_days,
        });
        notice.served.clear();
        true
    }

    /// Rung 4, on the clock edge: every summons whose named bell has now rung
    /// while its word still stands becomes a warrant, carrying a cried order.
    /// Returns the ids that just changed, so the caller can tell the ward.
    /// Driven from `Engine::poll` beside [`Self::expire`], because the sim
    /// itself is clock-free.
    ///
    /// A notice that already carries an order, in whatever state, never gets
    /// another, and hearsay never hardens (M7): a word had at second hand may
    /// bring a summons, never a warrant. An undated summons (a clock-less
    /// world) never comes due, exactly as an undated notice never decays.
    pub fn issue_warrants(&mut self, game_days: f64) -> Vec<u64> {
        let mut issued = Vec::new();
        for notice in &mut self.live {
            if notice.order.is_some() || notice.hearsay {
                continue;
            }
            let Some(summons) = &notice.summons else {
                continue;
            };
            if summons.due_game_days.is_some_and(|due| game_days >= due) {
                notice.order = Some(Order::cried(summons.office, game_days));
                notice.served.clear();
                issued.push(notice.id);
            }
        }
        issued
    }

    /// `seize`'s **second door**: the lore's *immediate breach of the peace the
    /// watchman witnessed*, expressed in fields that already exist.
    ///
    /// The sim has no structured record that says "this officer saw that
    /// happen" — percepts are prose — so written literally the precondition is
    /// untestable. But witnessing is already modelled under another name:
    /// `actions::raise_ward_notice_for` raises exactly a breach an officer saw
    /// with their own eyes. So the door is *a notice whose `raised_by` is this
    /// officer and whose `raised_game_days` is within the last game hour*. One
    /// somebody else raised, or one this officer raised yesterday, needs the
    /// warrant like everything else.
    ///
    /// Undated notices (clock-less worlds) count as fresh: there is no time in
    /// such a world for one to go stale in.
    pub fn fresh_own_notice(
        &self,
        officer: &ActorId,
        accused: &ActorId,
        game_days: Option<f64>,
    ) -> Option<&WardNotice> {
        self.live.iter().find(|notice| {
            notice.accused.as_ref() == Some(accused)
                && !notice.hearsay
                && &notice.raised_by == officer
                && match (notice.raised_game_days, game_days) {
                    (Some(raised), Some(now)) => now - raised <= WITNESSED_BREACH_GAME_DAYS,
                    _ => true,
                }
        })
    }

    /// The live notices naming this person, worst rung first then newest — what
    /// the HUD's standing line reads off, and what an officer's own judgement
    /// starts from.
    pub fn against(&self, accused: &ActorId) -> Vec<&WardNotice> {
        let mut against: Vec<&WardNotice> = self
            .live
            .iter()
            .filter(|notice| {
                notice.accused.as_ref() == Some(accused)
                    && !(notice.from_finding() && notice.answered())
            })
            .collect();
        against.sort_by(|left, right| {
            right
                .rung()
                .cmp(&left.rung())
                .then_with(|| right.id.cmp(&left.id))
        });
        against
    }

    /// Take one word off the ward's tongues. Per-notice by design: a settlement
    /// answers *a* wrong, never every wrong its subject is named in.
    pub fn settle(&mut self, id: u64) -> Option<WardNotice> {
        let index = self.live.iter().position(|notice| notice.id == id)?;
        Some(self.live.remove(index))
    }

    pub fn is_empty(&self) -> bool {
        self.live.is_empty()
    }

    /// Drop every notice whose life has run out. Undated notices never decay,
    /// and a finding's order stands until it is discharged: it ends because
    /// somebody ended it, and its record with it, never because the ward
    /// stopped talking.
    pub fn expire(&mut self, game_days: f64) {
        self.live.retain(|notice| {
            (notice.from_finding() && !notice.answered())
                || notice
                    .raised_game_days
                    .is_none_or(|raised| game_days - raised < NOTICE_LIFE_GAME_DAYS)
        });
    }
}

/// Whether this character serves the city's law (by lore occupation).
pub fn is_law(character: &Character) -> bool {
    character
        .lore()
        .and_then(|profile| profile.occupation_id.as_deref())
        .is_some_and(|occupation| LAW_OCCUPATIONS.contains(&occupation))
}

/// Whether the word reaches this person at all: the law always, and the
/// wronged party always — they are the one person who cannot need telling, and
/// since M3.5 the sheet is where they read the number `settle_notice` names.
/// Everyone else comes through a deterministic roll against their talkativeness
/// — the same "hash, never a fresh draw" idiom as `attention::opens_first`, so
/// which gossips repeat a story is reproducible in tests and drive scripts.
///
/// A finding's order is the exception: it is carried by exactly those who hold
/// it ([`orders::holds`], the one notion of having it), and by nobody once it
/// is discharged.
pub fn carries(world: &World, actor_id: &ActorId, notice_id: u64) -> bool {
    let Some(character) = world.characters.get(actor_id) else {
        return false;
    };
    let notice = world.notices.get(notice_id);
    if let Some(notice) = notice.filter(|notice| notice.from_finding()) {
        return !notice.answered() && orders::holds(world, notice, actor_id);
    }
    if is_law(character) {
        return true;
    }
    if notice.is_some_and(|notice| notice.wronged.as_ref() == Some(actor_id)) {
        return true;
    }
    let mut hasher = DefaultHasher::new();
    "ward_notice_carry".hash(&mut hasher);
    actor_id.hash(&mut hasher);
    notice_id.hash(&mut hasher);
    let roll = (hasher.finish() >> 11) as f64 / (1u64 << 53) as f64;
    roll < curiosity_of(world, actor_id)
}

/// The carrier ids for a notice, in roster order, minus `except`. LLM actors
/// only: the player cannot carry gossip — they experience the word from the
/// outside, as the city cooling toward them.
pub fn carrier_ids(world: &World, notice_id: u64, except: &ActorId) -> Vec<ActorId> {
    world
        .roster
        .iter()
        .filter(|id| {
            *id != except
                && world
                    .characters
                    .get(*id)
                    .is_some_and(|character| character.control().is_llm())
                && carries(world, id, notice_id)
        })
        .cloned()
        .collect()
}

/// Whether a live warrant names `accused` that `seizer` holds — the first of
/// `seize`'s two doors (M4). Any of the law holds a cried order; a finding's
/// order only those who have had it ([`orders::holds`]).
pub fn warrant_against<'w>(
    world: &'w World,
    accused: &ActorId,
    seizer: &ActorId,
) -> Option<&'w WardNotice> {
    world.notices.live.iter().find(|notice| {
        notice.rung() == Rung::Warranted
            && notice.accused.as_ref() == Some(accused)
            && orders::holds(world, notice, seizer)
    })
}

/// Who may end this word: the law cast, exactly as they may raise one — and
/// the wronged party named on it, whether or not they serve the law. It is the
/// boy's own spark; forgiving it is his to do. A finding's order is its
/// issuer's alone to end.
pub fn may_settle(world: &World, actor_id: &ActorId, notice: &WardNotice) -> bool {
    if notice.from_finding() {
        return orders::grounds_of(world, notice).is_some_and(|(issuer, _)| issuer == *actor_id);
    }
    notice.wronged.as_ref() == Some(actor_id) || world.characters.get(actor_id).is_some_and(is_law)
}

/// The live notices a transfer from `giver` to `acceptor` *might* be answering:
/// the giver is the accused, and the acceptor is the wronged party or any law
/// officer. It settles nothing — whether a crust answers a stolen spark is the
/// acceptor's judgement, and M3.5 exists to leave it there — but it is what
/// earns them the restitution percept and the turn to make it
/// (`actions::accept_offered_item`, `Engine::nudge_restitution_acceptor`).
pub fn restitution_candidates(world: &World, giver: &ActorId, acceptor: &ActorId) -> Vec<u64> {
    let acceptor_is_law = world.characters.get(acceptor).is_some_and(is_law);
    world
        .notices
        .live
        .iter()
        .filter(|notice| notice.accused.as_ref() == Some(giver) && !notice.from_finding())
        .filter(|notice| acceptor_is_law || notice.wronged.as_ref() == Some(acceptor))
        .map(|notice| notice.id)
        .collect()
}

/// The settlements no verb can reach, and the only transfers that still clear a
/// word by themselves (M3.5):
///
/// 1. the accused handing the wronged **the very thing the notice names** — not
///    a judgement call, so it needs no judge;
/// 2. the accused handing anything to the **player** as the wronged party — the
///    player has no verbs, so nothing else would ever end it.
///
/// Returns the settled notices so the caller can tell the carriers the word is
/// dead.
pub fn settle_on_return(
    world: &mut World,
    giver: &ActorId,
    acceptor: &ActorId,
    item_id: &ItemId,
) -> Vec<WardNotice> {
    let acceptor_is_player = world
        .characters
        .get(acceptor)
        .is_some_and(|character| character.control() == Control::Player);
    let mut settled = Vec::new();
    let live = std::mem::take(&mut world.notices.live);
    for notice in live {
        let answers = !notice.from_finding()
            && notice.accused.as_ref() == Some(giver)
            && notice.wronged.as_ref() == Some(acceptor)
            && (acceptor_is_player || notice.taken.as_ref() == Some(item_id));
        if answers {
            settled.push(notice);
        } else {
            world.notices.live.push(notice);
        }
    }
    settled
}

/// The face-to-face percept: when a law-cast carrier is within hearing of the
/// accused while the word is live, they are told — once per (notice, officer)
/// pair — and their now non-empty inbox admits the idle turn the confrontation
/// needs. Ticked by the engine every poll; costs nothing while no notice
/// names a present accused.
pub fn confront(world: &mut World) {
    if world.notices.live.is_empty() {
        return;
    }
    // (notice index, officer, line) triples collected first: the mutation
    // below needs the world's characters, and the served-set the notices.
    let mut due: Vec<(usize, ActorId, String)> = Vec::new();
    // The neighbourhood scan, with the law filter applied *inside* it rather
    // than after. `characters_within` allocates a vector, sorts it and clones
    // an id per neighbour — for the whole crowd around the accused — and this
    // runs every poll for as long as a word stands, which can be the rest of
    // the session. Only law-cast carriers can ever be served, and there are a
    // couple of dozen of them in the whole city, so testing that inside the
    // scan leaves a list that is empty on almost every poll and never
    // allocates. The tests are ordered cheapest first — the distance before
    // the served-set probe and `is_law`, both of which compare strings, and
    // the walls after them — so the pass over the cast costs no more than the
    // one it replaces. All five are pure filters, so the order cannot change
    // the set. What comes out is ordered the way `characters_within` would
    // have ordered that same subset: distance, then id.
    let radius_squared = HEARING_RADIUS_M * HEARING_RADIUS_M;
    for (index, notice) in world.notices.live.iter().enumerate() {
        let Some(accused) = &notice.accused else {
            continue;
        };
        let Some(accused_character) = world.characters.get(accused) else {
            continue;
        };
        if !world.is_present(accused) {
            continue;
        }
        let position = accused_character.position_m();
        // Empty on almost every poll, so it never allocates at all.
        let mut in_range: Vec<(f64, &ActorId)> = Vec::new();
        for officer in world.characters.values() {
            if officer.state.presence != Presence::InCity {
                continue;
            }
            let distance_squared = position.distance_squared(officer.position_m());
            if distance_squared > radius_squared {
                continue;
            }
            if officer.id() == accused {
                continue;
            }
            if notice.served.contains(officer.id())
                || !is_law(officer)
                || !carries(world, officer.id(), notice.id)
            {
                continue;
            }
            // The walls `characters_within` keeps, last because it is the
            // dearest test and the fewest ever reach it.
            if !world.hears_between(position, officer.position_m()) {
                continue;
            }
            in_range.push((distance_squared, officer.id()));
        }
        // No NaN can be stored, so the partial order is total here.
        in_range.sort_by(|left, right| {
            left.0
                .partial_cmp(&right.0)
                .expect("positions are finite")
                .then_with(|| left.1.cmp(right.1))
        });
        for (_, officer_id) in &in_range {
            due.push((
                index,
                (*officer_id).clone(),
                format!(
                    "the one the ward's word names is within reach of you right now: {}",
                    notice.line()
                ),
            ));
        }
    }
    for (index, officer_id, line) in due {
        if let Some(officer) = world.characters.get_mut(&officer_id) {
            officer.notify_percept(line);
        }
        world.notices.live[index].served.insert(officer_id);
    }
}

/// How long a restitution notice stands before the ward chalks the door
/// (`features/implemented/chalking_the_walls.md` M1). Two game days: long enough that a
/// wrong settled promptly never reaches the wall at all, short enough that an
/// ignored one does.
pub const CROSS_AFTER_GAME_DAYS: f64 = 2.0;

/// The ward's own hand: a cross on the door of anyone who owes and has not
/// paid (`features/implemented/chalking_the_walls.md` M1).
///
/// Diegetically this is the sergeant's beat, and mechanically it is one
/// idempotent call a game day — which is exactly what makes scrubbing a cross
/// *buy a day* rather than an amnesty. Ticked by the engine every poll beside
/// [`confront`]; the beat gate inside makes all but one of those polls free.
///
/// Three things it deliberately does **not** do:
///
/// * It needs no inventory. A system writer chalks with the ward's authority,
///   exactly as `raise_notice` needs no parchment; only the player's
///   `draw_mark` verb wants a pen.
/// * It never erases. Settling a notice removes it from
///   [`Notices::live`](Notices::live), so the beat simply stops finding it and
///   the chalk weathers off on its own schedule. A settled debt whose mark is
///   still up for two dry days is correct, and is the "the database heals
///   slowly" texture the feature is for.
/// * It writes to nobody's inbox. Being chalked is not a percept — the debtor
///   finds out when a stall turns them away, which is a scene, not a
///   notification.
pub fn chalk_the_debtors(world: &mut World, game_days: f64) -> Vec<String> {
    let mut diagnostics = Vec::new();
    if world.notices.live.is_empty() || !world.mark_kind_enabled(MarkKind::ChalkCross) {
        return diagnostics;
    }
    if !world.marks.take_daily_beat(game_days) {
        return diagnostics;
    }
    // Collected first: drawing needs `&mut World` and the scan borrows the
    // notices out of it. A `BTreeSet` because two live notices can name the
    // same accused, and one debtor's door wants one cross.
    let debtors: BTreeSet<ActorId> = world
        .notices
        .live
        .iter()
        .filter(|notice| {
            !(notice.from_finding() && notice.answered())
                && notice
                    .raised_game_days
                    .is_some_and(|raised| game_days - raised > CROSS_AFTER_GAME_DAYS)
        })
        .filter_map(|notice| notice.accused.clone())
        .collect();

    for accused in debtors {
        // `draw_or_refresh` is idempotent by (kind, anchor), so this is both
        // the first chalking and every re-chalk after it: one live cross per
        // debtor, never a second, and a scrubbed or half-washed one comes back
        // to full strength on the next beat.
        let Some(drawn) = crate::marks::draw_or_refresh(
            world,
            MarkKind::ChalkCross,
            MarkAnchor::Household(accused.clone()),
            // The ward's own hand. Note that no reader may ever branch on
            // this — a forged cross refuses a stall exactly as hard.
            None,
            game_days,
        ) else {
            // Unhoused, or the home no longer resolves. Not a fault — there is
            // simply no door to chalk — but say so, because "the cross never
            // appeared" and "the cross appeared and washed off" look identical
            // from outside and have completely different causes.
            diagnostics.push(format!(
                "[marks] {accused} owes, but has no door to chalk (no home in the \
                 wayfinding registry)"
            ));
            continue;
        };
        if drawn.fresh {
            diagnostics.push(format!(
                "[marks] the ward chalks a cross on {accused}'s door"
            ));
        }
        if let Some(evicted) = drawn.evicted {
            diagnostics.push(format!(
                "[marks] the walls are full ({} marks): mark {evicted} made way for the \
                 ward's cross on {accused}",
                crate::marks::MARKS_MAX,
            ));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        GOAL_NONE, Significance,
        character::{Character, CharacterSheet, Control},
        lore::{LoreProfile, PlanningWard},
        math::Vec3,
    };
    use std::collections::BTreeSet;

    fn person(id: &str, x: f64, occupation: Option<&str>) -> Character {
        let lore = occupation.map(|occupation_id| LoreProfile {
            significance: Significance::Ambient,
            planning_ward: PlanningWard::Fabric,
            age: 30,
            gender: "m".into(),
            occupation_id: Some(occupation_id.into()),
            occupation_display: None,
            title: None,
            rank: None,
            faction_role: None,
            illegal_activity: None,
            district: "Fabric".into(),
            father: None,
            mother: None,
            children: Vec::new(),
            circumstances: Vec::new(),
            conditions: Vec::new(),
            home: None,
            home_point_m: None,
            core_character_description: String::new(),
            extended_character_description: String::new(),
            curiosity: None,
            generated: false,
            generated_routine: None,
        });
        Character::from_sheet(CharacterSheet {
            pockets: Vec::new(),
            frontbutt: None,
            id: ActorId::from_raw(id),
            name: id.to_uppercase(),
            control: Control::Llm,
            back_story: "test".into(),
            location_description: "test".into(),
            appearance: Default::default(),
            voice_key: None,
            position_m: Vec3::new(x, 0.0, 0.0),
            facing_yaw: 0.0,
            holds: Vec::new(),
            goal: GOAL_NONE.into(),
            memories: Vec::new(),
            knows: BTreeSet::new(),
            lore,
            presence: crate::Presence::InCity,
            presence_epoch: 0,
            economic_class: crate::EconomicClass::Resident,
        })
    }

    fn raise(notices: &mut Notices, raised_game_days: Option<f64>, accused: Option<&str>) -> u64 {
        notices
            .raise(
                "a stranger".into(),
                "a wrong".into(),
                None,
                None,
                raised_game_days,
                ActorId::from_raw("srgnt"),
                accused.map(ActorId::from_raw),
                None,
                None,
            )
            .expect("the ward has room")
    }

    #[test]
    fn notices_decay_on_the_game_clock_and_undated_ones_never_do() {
        let mut notices = Notices::default();
        raise(&mut notices, Some(10.0), None);
        raise(&mut notices, None, None);

        notices.expire(10.0 + NOTICE_LIFE_GAME_DAYS - 0.1);
        assert_eq!(notices.live().len(), 2, "still inside its life");
        notices.expire(10.0 + NOTICE_LIFE_GAME_DAYS);
        assert_eq!(notices.live().len(), 1, "the dated word has died down");
        notices.expire(1000.0);
        assert_eq!(notices.live().len(), 1, "an undated notice never decays");
    }

    #[test]
    fn the_ward_holds_a_bounded_number_of_notices_oldest_out() {
        let mut notices = Notices::default();
        for _ in 0..(NOTICES_MAX_LIVE + 1) {
            raise(&mut notices, None, None);
        }
        assert_eq!(notices.live().len(), NOTICES_MAX_LIVE);
        assert_eq!(notices.live()[0].id, 2, "the oldest was dropped");
    }

    /// M4: a warrant ends because somebody ended it, never because the ward
    /// changed the subject. Oldest-out steps over warranted notices — and when
    /// every slot carries one, the raise is refused rather than silently
    /// evicting a warrant.
    #[test]
    fn oldest_out_never_evicts_a_warrant_and_refuses_when_all_are_warranted() {
        let mut notices = Notices::default();
        let oldest = raise(&mut notices, None, Some("thief"));
        let second = raise(&mut notices, None, Some("thief"));
        notices.summon(
            oldest,
            ActorId::from_raw("srgnt"),
            Office::Waning,
            Some(1.0),
        );
        assert_eq!(notices.issue_warrants(1.0), [oldest]);

        for _ in 0..(NOTICES_MAX_LIVE - 1) {
            raise(&mut notices, None, None);
        }
        assert_eq!(notices.live().len(), NOTICES_MAX_LIVE);
        assert!(notices.get(oldest).is_some(), "the warrant survived");
        assert!(
            notices.get(second).is_none(),
            "the oldest word went instead"
        );

        // Warrant every live notice, and there is nothing left to evict.
        let ids: Vec<u64> = notices.live().iter().map(|notice| notice.id).collect();
        for id in ids {
            notices.summon(id, ActorId::from_raw("srgnt"), Office::Waning, Some(2.0));
        }
        notices.issue_warrants(2.0);
        assert_eq!(
            notices.raise(
                "a stranger".into(),
                "a wrong".into(),
                None,
                None,
                None,
                ActorId::from_raw("srgnt"),
                None,
                None,
                None,
            ),
            None,
            "a ward of eight warrants takes no more gossip"
        );
    }

    /// An order raised as a word (M9) is never refused for room: it takes the
    /// oldest unwarranted word's place, and a ward of nothing but warrants
    /// takes it as one too many.
    #[test]
    fn an_order_is_raised_past_a_ward_of_warrants() {
        let raise_order = |notices: &mut Notices| {
            notices.raise_order(
                "a carter in a red hood".into(),
                "took a cart from the ford".into(),
                None,
                Some(1.0),
                ActorId::from_raw("rev"),
                ActorId::from_raw("subj"),
                Order::cried(Office::Waning, 1.0),
            )
        };
        let mut notices = Notices::default();
        let word = raise(&mut notices, None, None);
        for _ in 1..NOTICES_MAX_LIVE {
            raise_order(&mut notices);
        }
        let id = raise_order(&mut notices);
        assert_eq!(notices.live().len(), NOTICES_MAX_LIVE);
        assert!(notices.get(word).is_none(), "the word made room");
        let notice = notices.get(id).expect("raised");
        assert_eq!(
            (notice.rung(), notice.accused.as_ref().map(ActorId::as_str)),
            (Rung::Warranted, Some("subj"))
        );

        let past = raise_order(&mut notices);
        assert_eq!(notices.live().len(), NOTICES_MAX_LIVE + 1, "one too many");
        assert!(notices.get(past).is_some());
    }

    /// M4a: the deadline has exactly one thing that clears it — the notice
    /// being settled — so a summons still live when its bell rings raises the
    /// warrant on the clock edge, and only once.
    #[test]
    fn a_summons_becomes_a_warrant_on_its_own_bell() {
        let mut notices = Notices::default();
        let id = raise(&mut notices, Some(3.0), Some("thief"));
        assert_eq!(notices.get(id).unwrap().rung(), Rung::Word);

        assert!(notices.summon(
            id,
            ActorId::from_raw("srgnt"),
            Office::Lamplight,
            Some(3.75)
        ));
        assert_eq!(notices.get(id).unwrap().rung(), Rung::Summoned);
        assert!(
            !notices.summon(id, ActorId::from_raw("other"), Office::Snuffing, Some(3.9)),
            "there is no re-summoning, and no un-summoning"
        );

        assert!(
            notices.issue_warrants(3.74).is_empty(),
            "the bell is not yet"
        );
        assert_eq!(notices.issue_warrants(3.75), [id]);
        assert_eq!(notices.get(id).unwrap().rung(), Rung::Warranted);
        assert!(
            notices.issue_warrants(4.0).is_empty(),
            "a warrant issues once"
        );
        assert_eq!(
            notices.against(&ActorId::from_raw("thief"))[0].rung(),
            Rung::Warranted
        );

        // Settling is the one discharge, and it takes the warrant with it.
        notices.settle(id);
        assert!(notices.against(&ActorId::from_raw("thief")).is_empty());
    }

    /// Every rung change re-arms the face-to-face percept: an officer already
    /// confronted about a word is confronted again once it carries a summons,
    /// and again on the warrant. Without this the ladder stops dead after one
    /// encounter — `served` is written once and cleared nowhere.
    #[test]
    fn every_rung_change_confronts_the_officer_afresh() {
        let mut world = World::new();
        world.add_character(person("thief", 0.0, None));
        world.add_character(person("srgnt", 10.0, Some("bailiff_and_gaoler")));
        let id = raise(&mut world.notices, Some(1.0), Some("thief"));

        let inbox_len = |world: &World| world.characters[&ActorId::from_raw("srgnt")].inbox().len();
        confront(&mut world);
        confront(&mut world);
        assert_eq!(inbox_len(&world), 1, "served once while nothing changes");

        world
            .notices
            .summon(id, ActorId::from_raw("srgnt"), Office::Waning, Some(1.5));
        confront(&mut world);
        assert_eq!(inbox_len(&world), 2, "the summons is news");
        assert!(
            world.characters[&ActorId::from_raw("srgnt")].inbox()[1]
                .contains("summoned to answer by the Waning"),
            "and the percept says what changed"
        );

        world.notices.issue_warrants(1.5);
        confront(&mut world);
        assert_eq!(inbox_len(&world), 3, "so is the warrant");
        assert!(
            world.characters[&ActorId::from_raw("srgnt")].inbox()[2].contains("a warrant stands")
        );
    }

    /// The second door: what an officer saw with their own eyes, minutes ago.
    #[test]
    fn a_fresh_notice_of_your_own_is_the_witnessed_breach() {
        let mut notices = Notices::default();
        let (srgnt, other) = (ActorId::from_raw("srgnt"), ActorId::from_raw("other"));
        let thief = ActorId::from_raw("thief");
        notices.raise(
            "a stranger".into(),
            "a wrong".into(),
            None,
            None,
            Some(5.0),
            srgnt.clone(),
            Some(thief.clone()),
            None,
            None,
        );

        let minutes_later = 5.0 + WITNESSED_BREACH_GAME_DAYS / 2.0;
        assert!(
            notices
                .fresh_own_notice(&srgnt, &thief, Some(minutes_later))
                .is_some()
        );
        assert!(
            notices
                .fresh_own_notice(&other, &thief, Some(minutes_later))
                .is_none(),
            "somebody else's word is not your own eyes"
        );
        assert!(
            notices
                .fresh_own_notice(&srgnt, &thief, Some(6.0))
                .is_none(),
            "yesterday's word needs the warrant like everything else"
        );
    }

    /// M3.5: the wronged party carries their own word however taciturn they
    /// are. They cannot need telling — and since the verb names a notice by
    /// number, the sheet section is the only place they could read it off.
    #[test]
    fn the_wronged_carry_their_own_word_whatever_the_roll_says() {
        let taciturn = |id: &str| {
            let mut character = person(id, 0.0, Some("baker"));
            character.sheet.lore.as_mut().unwrap().curiosity = Some(0.0);
            character
        };
        let mut world = World::new();
        world.add_character(taciturn("wrngd"));
        world.add_character(taciturn("quiet"));
        let notice_id = world
            .notices
            .raise(
                "a stranger".into(),
                "a wrong".into(),
                None,
                None,
                None,
                ActorId::from_raw("srgnt"),
                None,
                Some(ActorId::from_raw("wrngd")),
                None,
            )
            .expect("the ward has room");

        assert!(carries(&world, &ActorId::from_raw("wrngd"), notice_id));
        assert!(
            !carries(&world, &ActorId::from_raw("quiet"), notice_id),
            "the ward's other silent bakers are spared it"
        );
    }

    /// The face-to-face percept: a law officer within hearing of the accused
    /// is told once — not again on the next poll, and never when out of range.
    #[test]
    fn confront_serves_each_officer_once_within_hearing() {
        let mut world = World::new();
        world.add_character(person("thief", 0.0, None));
        world.add_character(person("srgnt", 10.0, Some("bailiff_and_gaoler")));
        world.add_character(person("baker", 10.0, Some("baker")));
        world.add_character(person("faroff", 30.0, Some("bailiff_and_gaoler")));
        raise(&mut world.notices, None, Some("thief"));

        confront(&mut world);
        let inbox_of =
            |world: &World, id: &str| world.characters[&ActorId::from_raw(id)].inbox().to_vec();
        assert_eq!(
            inbox_of(&world, "srgnt"),
            [
                "the one the ward's word names is within reach of you right now: a stranger — a wrong"
            ]
        );
        assert!(inbox_of(&world, "baker").is_empty(), "not law, not told");
        assert!(inbox_of(&world, "faroff").is_empty(), "out of hearing");

        // The next poll adds nothing; a settled inbox stays settled.
        confront(&mut world);
        assert_eq!(inbox_of(&world, "srgnt").len(), 1);
    }
}
