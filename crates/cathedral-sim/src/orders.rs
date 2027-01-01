//! Orders (`M7_orders_enforcement_agreements.md`): what the law is told to do
//! about somebody, kept on the ward notice it rides
//! ([`crate::notices::WardNotice::order`]). An order is the warrant rung.
//!
//! A **cried** order is a summons that went unanswered past its bell. The whole
//! city hears a bell, so every officer holds it.
//!
//! A **finding** order is issued by a full finding of an inquiry that names a
//! subject ([`crate::inquiry::hold_reviews`]), to its reviewer alone. It passes
//! from one officer to the next only by word of mouth, within earshot and
//! through no shut door ([`tick`]), and a later finding that recalls it travels
//! the same way. Having it is what lets an officer carry the word and seize on
//! it; nobody learns where its subject is because it exists.
//!
//! A hold taken on a finding's order is **grounded** ([`grounds`]): it lasts
//! until the review's office rings, and only the order's issuer may free its
//! prisoner sooner, or somebody who has heard it recalled. A hold the world
//! began with runs to its own date instead, and somebody may stand surety for
//! its subject when it runs out: the two are told the terms, and nobody is
//! held again for it.
//!
//! The officer out on an order goes through a locked door as a keyholder
//! does, and leaves it locked ([`may_open`]).
//!
//! An order's state is the last entry of its log, so what happened to it and
//! what it is now cannot disagree.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    HEARING_RADIUS_M,
    character::{Character, IntentTarget, Presence, TravelIntent},
    clock::{Office, WorldTime},
    custody::{Confinement, CustodyRecord},
    ids::ActorId,
    inquiry::Inquiry,
    math::Vec3,
    notices::{WardNotice, is_law},
    perception::{cap_first, identify, identify_ids},
    round::{ROUND_ARRIVE_RADIUS_M, Round, at_post, caught_up},
    world::World,
};

/// The occupations that go out and take an order's subject. Every law officer
/// may carry an order; these are the ones who walk after it.
pub const PURSUING_OCCUPATIONS: &[&str] = &[
    "bailiff_and_gaoler",
    "watchman_and_keeper",
    "militia_and_soldier",
];

/// The most entries an order's log keeps. The first, its issue, always stays.
pub const ORDER_LOG_MAX: usize = 16;

/// Where an order stands (D07): ten states, each a different thing that has
/// happened to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderState {
    Issued,
    Received,
    Assigned,
    Searching,
    Encountered,
    Seized,
    Escorting,
    Committed,
    Suspended,
    Discharged,
}

impl OrderState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Issued => "ISSUED",
            Self::Received => "RECEIVED",
            Self::Assigned => "ASSIGNED",
            Self::Searching => "SEARCHING",
            Self::Encountered => "ENCOUNTERED",
            Self::Seized => "SEIZED",
            Self::Escorting => "ESCORTING",
            Self::Committed => "COMMITTED",
            Self::Suspended => "SUSPENDED",
            Self::Discharged => "DISCHARGED",
        }
    }
}

/// Somewhere the law knows to look for an order's subject.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lead {
    pub label: String,
    pub at: Vec3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    /// The inquiry whose finding gave it, or `None` for a cried order.
    pub inquiry: Option<String>,
    /// A finding order's law who have it, each mapped to whether they have
    /// heard it recalled. A cried order keeps nobody here: every officer holds
    /// it.
    pub received: BTreeMap<ActorId, bool>,
    /// The officer carrying it out.
    pub officer: Option<ActorId>,
    /// Where the law knows to look, front first.
    pub leads: Vec<Lead>,
    /// Engine seconds by which the officer should have reached the front lead.
    pub lead_due: Option<f64>,
    /// Game days before which nobody is sent after the subject again.
    pub retry_at: Option<f64>,
    /// Game days until which the committed subject is held.
    pub held_until: Option<f64>,
    /// Who stands surety for the subject of a hold the world began with once
    /// it runs out, and on what terms, which name nobody.
    pub surety: Option<(ActorId, String)>,
    /// What has happened to it, oldest first: the state, game days, a note.
    pub log: Vec<(OrderState, f64, String)>,
}

impl Order {
    fn new(inquiry: Option<String>, received: BTreeMap<ActorId, bool>) -> Self {
        Self {
            inquiry,
            received,
            officer: None,
            leads: Vec::new(),
            lead_due: None,
            retry_at: None,
            held_until: None,
            surety: None,
            log: Vec::new(),
        }
    }

    /// The order a summons becomes when its bell, `office`, rings on a word
    /// still standing.
    pub(crate) fn cried(office: Office, game_days: f64) -> Self {
        let mut order = Self::new(None, BTreeMap::new());
        order.push(
            OrderState::Issued,
            game_days,
            format!("the summons went unanswered at {}", office.label()),
        );
        order.push(OrderState::Received, game_days, "cried at the bell".into());
        order
    }

    /// The order a held matter's finding gave before the run began
    /// ([`crate::inquiry::install`]): issued at `since` and carried out then,
    /// its subject held at `station` until `until`, the date its grounds set
    /// whatever review may fall then, with `surety` standing for them after.
    /// Only the reviewer has it.
    pub(crate) fn held(
        inquiry: &Inquiry,
        since: WorldTime,
        until: WorldTime,
        station: &str,
        surety: Option<(ActorId, String)>,
    ) -> Self {
        let at = since.game_days();
        let reviewer = BTreeMap::from([(inquiry.reviewer.clone(), false)]);
        let mut order = Self::new(Some(inquiry.id.clone()), reviewer);
        order.push(
            OrderState::Issued,
            at,
            format!("on the finding on {}", inquiry.title),
        );
        order.push(
            OrderState::Committed,
            at,
            format!(
                "held at {station} until {}",
                crate::inquiry::stamp(until.office, until.day)
            ),
        );
        order.held_until = Some(until.game_days());
        order.surety = surety;
        order
    }

    /// The last state logged.
    pub fn state(&self) -> OrderState {
        self.log
            .last()
            .map_or(OrderState::Issued, |(state, ..)| *state)
    }

    /// Whether anybody holding it has heard it recalled.
    pub fn recalled(&self) -> bool {
        self.received.values().any(|recalled| *recalled)
    }

    /// Log `state` with `note`, unless that is exactly the last entry. Past
    /// [`ORDER_LOG_MAX`] the oldest entry after the issue makes room. Returns
    /// whether anything was logged.
    pub fn push(&mut self, state: OrderState, game_days: f64, note: String) -> bool {
        if self
            .log
            .last()
            .is_some_and(|(last, _, said)| *last == state && *said == note)
        {
            return false;
        }
        if self.log.len() >= ORDER_LOG_MAX {
            self.log.remove(1);
        }
        self.log.push((state, game_days, note));
        true
    }
}

/// Whether `actor` holds `notice`'s order: somebody present who serves the
/// law and is not its subject, and who has it unrecalled. Everybody of the law
/// holds a cried order.
pub fn holds(world: &World, notice: &WardNotice, actor: &ActorId) -> bool {
    let Some(order) = &notice.order else {
        return false;
    };
    notice.accused.as_ref() != Some(actor)
        && world.is_present(actor)
        && world.characters.get(actor).is_some_and(is_law)
        && (order.inquiry.is_none() || order.received.get(actor) == Some(&false))
}

/// Whether this character goes out after an order's subject.
pub fn is_pursuer(character: &Character) -> bool {
    character
        .lore()
        .and_then(|profile| profile.occupation_id.as_deref())
        .is_some_and(|occupation| PURSUING_OCCUPATIONS.contains(&occupation))
}

/// The issuer of `notice`'s finding order and the office of its review: the
/// inquiry's reviewer and review office, read from the inquiry and copied
/// nowhere. `None` for any other notice.
pub fn grounds_of(world: &World, notice: &WardNotice) -> Option<(ActorId, Office)> {
    let inquiry_id = notice.order.as_ref()?.inquiry.as_ref()?;
    let inquiry = world
        .inquiries
        .iter()
        .find(|inquiry| inquiry.id == *inquiry_id)?;
    Some((inquiry.reviewer.clone(), inquiry.review_office))
}

/// [`grounds_of`] the notice a hold was taken on. A hold with grounds runs to
/// the review's office, and only its issuer frees it sooner.
pub fn grounds(world: &World, record: &CustodyRecord) -> Option<(ActorId, Office)> {
    grounds_of(world, world.notices.get(record.notice_id?)?)
}

/// What `prisoner` is told of a hold on a finding: "held on a finding until
/// <office>; only <issuer> may let you go sooner", naming the issuer only to
/// somebody who knows them, and the review's day when it is not today
/// ([`review_at`]).
pub(crate) fn held_on_a_finding(
    world: &World,
    prisoner: &ActorId,
    issuer: &ActorId,
    office: Office,
    due: Option<f64>,
) -> String {
    let known = world
        .characters
        .get(prisoner)
        .is_some_and(|prisoner| prisoner.knows().contains(issuer));
    let who = world
        .characters
        .get(issuer)
        .filter(|_| known)
        .map_or("the one whose finding it is", Character::name);
    format!(
        "held on a finding until {}; only {who} may let you go sooner",
        review_at(world, office, due)
    )
}

/// When the review a hold on a finding waits for comes, as it is said now
/// ([`crate::inquiry::ringing`]): at `due`, the game days stamped on its
/// record at commitment, or before then at the next ringing of `office`.
pub(crate) fn review_at(world: &World, office: Office, due: Option<f64>) -> String {
    let now = world.current_time;
    match due.or_else(|| now.map(|time| time.next_ringing(office))) {
        Some(due) => crate::inquiry::ringing(office, due, now),
        None => office.label().to_string(),
    }
}

/// The line every logged step prints.
fn logged(notice_id: u64, state: OrderState, note: &str) -> String {
    format!("[orders] notice {notice_id} {} — {note}", state.label())
}

/// A full finding of `world.inquiries[index]` gives its order, unless a notice
/// already carries one for that inquiry, or a full finding already recalls it:
/// a correction reviewed first, or in the same poll, is not lost. The order is
/// raised as a ward notice by the reviewer against the subject, however many
/// warrants the ward already carries, and only the reviewer has it. Returns
/// the line to log.
pub fn issue(world: &mut World, index: usize, game_days: f64) -> Option<String> {
    let inquiry = &world.inquiries[index];
    let wanted = inquiry.order.clone()?;
    let ordered = world.notices.live().iter().any(|notice| {
        notice
            .order
            .as_ref()
            .is_some_and(|order| order.inquiry.as_ref() == Some(&inquiry.id))
    });
    if ordered {
        return None;
    }
    if let Some(recalling) = world.inquiries.iter().find(|other| {
        other.recalls.as_ref() == Some(&inquiry.id)
            && other
                .finding
                .as_ref()
                .is_some_and(|finding| finding.missing.is_empty())
    }) {
        return Some(format!(
            "[orders] the finding on '{}' gives no order: the finding on {} recalls it",
            inquiry.id, recalling.title
        ));
    }
    let (id, title, reviewer) = (
        inquiry.id.clone(),
        inquiry.title.clone(),
        inquiry.reviewer.clone(),
    );
    let since = world
        .current_time
        .map(|time| format!("{}'s {}", time.weekday.label(), time.office.label()));
    let note = format!("on the finding on {title}");
    let mut order = Order::new(Some(id), BTreeMap::from([(reviewer.clone(), false)]));
    order.push(OrderState::Issued, game_days, note.clone());
    let notice_id = world.notices.raise_order(
        wanted.about.clone(),
        wanted.deed.clone(),
        since,
        Some(game_days),
        reviewer.clone(),
        wanted.subject,
        order,
    );
    if let Some(character) = world.characters.get_mut(&reviewer) {
        character.notify_percept(format!(
            "your finding orders it: {} is to be found and taken to the Stone House — {}",
            wanted.about, wanted.deed
        ));
    }
    Some(logged(notice_id, OrderState::Issued, &note))
}

/// A full finding of `world.inquiries[index]` that recalls another inquiry's
/// order: its reviewer now has that order recalled, and the word travels from
/// them as the order did. Returns the line to log.
pub fn recall(world: &mut World, index: usize, game_days: f64) -> Option<String> {
    let inquiry = &world.inquiries[index];
    let target = inquiry.recalls.clone()?;
    let (title, reviewer) = (inquiry.title.clone(), inquiry.reviewer.clone());
    let live = world
        .notices
        .live()
        .iter()
        .find(|notice| {
            notice.order.as_ref().is_some_and(|order| {
                order.inquiry.as_deref() == Some(target.as_str())
                    && order.state() != OrderState::Discharged
            })
        })
        .map(|notice| notice.id);
    let Some(notice_id) = live else {
        return Some(format!(
            "[orders] the finding on {title} recalls '{target}', which has no live order"
        ));
    };
    let about = world
        .notices
        .get(notice_id)
        .expect("just found")
        .about
        .clone();
    let line = recall_on(
        world,
        notice_id,
        &reviewer,
        format!("recalled by the finding on {title}"),
        game_days,
    );
    if let Some(character) = world.characters.get_mut(&reviewer) {
        character.notify_percept(format!("your finding recalls the order against {about}"));
    }
    line
}

/// `by` now has `notice_id`'s order recalled, and the word travels from them
/// as the order did. Returns the line to log, when anything was logged.
pub(crate) fn recall_on(
    world: &mut World,
    notice_id: u64,
    by: &ActorId,
    note: String,
    game_days: f64,
) -> Option<String> {
    let order = world.notices.get_mut(notice_id)?.order.as_mut()?;
    order.received.insert(by.clone(), true);
    let state = order.state();
    order
        .push(state, game_days, note.clone())
        .then(|| logged(notice_id, state, &note))
}

/// The `release` verb let go of somebody held on `notice_id`. Their issuer
/// letting go of a finding's subject recalls its order, and a cried order is
/// discharged by whoever lets its subject go, so nobody goes after again a
/// person the law chose to free. Only the order's own log records it.
pub(crate) fn released(world: &mut World, notice_id: u64, by: &ActorId, game_days: f64) {
    let Some(order) = world
        .notices
        .get_mut(notice_id)
        .and_then(|notice| notice.order.as_mut())
    else {
        return;
    };
    if order.inquiry.is_none() {
        order.push(OrderState::Discharged, game_days, "let go".into());
    } else {
        recall_on(
            world,
            notice_id,
            by,
            "recalled by its issuer, who let them go".into(),
            game_days,
        );
    }
}

/// The orders' share of a poll: word of mouth first ([`relay`]), then the
/// pursuit of every order not yet discharged ([`pursue`]). `now` is engine
/// seconds. Returns the lines to log and the officers owed a turn for what
/// they were just told.
pub fn tick(world: &mut World, round: &Round, now: f64) -> (Vec<String>, Vec<ActorId>) {
    let live: Vec<u64> = world
        .notices
        .live()
        .iter()
        .filter(|notice| {
            notice
                .order
                .as_ref()
                .is_some_and(|order| order.state() != OrderState::Discharged)
        })
        .map(|notice| notice.id)
        .collect();
    let mut out = Pursuit::default();
    let Some(time) = world.current_time.filter(|_| !live.is_empty()) else {
        return (out.lines, out.nudges);
    };
    out.lines = relay(world, time.game_days());
    for notice_id in live {
        let Some(about) = world
            .notices
            .get(notice_id)
            .map(|notice| notice.about.clone())
        else {
            continue;
        };
        let chase = Chase {
            notice_id,
            about,
            time,
            now,
            out: &mut out,
        };
        pursue(world, round, chase);
    }
    (out.lines, out.nudges)
}

/// What an officer says to an order's subject as they take them: nobody is
/// taken in silence.
pub const SEIZING_WORDS: &str = "Stand where you are. By the city's order you are coming with me.";

/// The lead an encounter keeps at the front, where the subject was last
/// sensed.
const WHERE_SEEN: &str = "where they were seen";

/// The lead a busy holder's sighting puts at the front.
const REPORTED: &str = "reported near";

/// What a poll's pursuit says: the lines to log, and the officers owed a turn.
#[derive(Default)]
struct Pursuit {
    lines: Vec<String>,
    nudges: Vec<ActorId>,
}

/// One order's pursuit in one poll.
struct Chase<'p> {
    notice_id: u64,
    /// How the order speaks of its subject.
    about: String,
    time: WorldTime,
    /// Engine seconds, which a lead's walk is due by.
    now: f64,
    out: &'p mut Pursuit,
}

/// Searching or about to: an officer on an order's business.
fn pursuing(state: OrderState) -> bool {
    matches!(
        state,
        OrderState::Assigned | OrderState::Searching | OrderState::Encountered
    )
}

/// Where an officer sent after an order's subject is to walk: the front lead
/// of the order they were sent on, while it is assigned or searching
/// ([`crate::round`]'s rung 8⅛).
pub fn lead_point(world: &World, id: &ActorId) -> Option<Vec3> {
    world
        .notices
        .live()
        .iter()
        .filter_map(|notice| notice.order.as_ref())
        .find(|order| {
            order.officer.as_ref() == Some(id)
                && matches!(order.state(), OrderState::Assigned | OrderState::Searching)
        })
        .and_then(|order| order.leads.first())
        .map(|lead| lead.at)
}

/// The notice whose order `walker` is out on: one they hold and are the
/// officer of, from being sent after its subject to bringing them in.
fn carried_out_by(world: &World, walker: &ActorId) -> Option<u64> {
    world
        .notices
        .live()
        .iter()
        .find(|notice| {
            notice.order.as_ref().is_some_and(|order| {
                order.officer.as_ref() == Some(walker)
                    && matches!(
                        order.state(),
                        OrderState::Assigned
                            | OrderState::Searching
                            | OrderState::Encountered
                            | OrderState::Seized
                            | OrderState::Escorting
                    )
            }) && holds(world, notice, walker)
        })
        .map(|notice| notice.id)
}

/// Whether `walker` may go through a locked door with no key (D07): they are
/// out on an order they hold. It is opened for them and locked again behind
/// them, as a keyholder's is ([`crate::world::World::step_movement`]).
pub fn may_open(world: &World, walker: &ActorId) -> bool {
    carried_out_by(world, walker).is_some()
}

/// `walker` went through `door` (its name) on an order's business: the
/// order's log says so.
pub(crate) fn note_entry(world: &mut World, walker: &ActorId, door: &str) {
    let Some(notice_id) = carried_out_by(world, walker) else {
        return;
    };
    let game_days = world.current_time.map_or(0.0, |time| time.game_days());
    let order = world
        .notices
        .get_mut(notice_id)
        .and_then(|notice| notice.order.as_mut())
        .expect("found by its order");
    let state = order.state();
    order.push(state, game_days, format!("through {door}, under the order"));
}

/// Whether `actor` may go after `notice_id`'s subject: present, nobody's
/// prisoner and nobody's escort, and not out after another order.
fn is_free(world: &World, actor: &ActorId, notice_id: u64) -> bool {
    world.is_present(actor)
        && !world.custody.holds(actor)
        && !world.custody.is_escorting(actor)
        && !world.notices.live().iter().any(|notice| {
            notice.id != notice_id
                && notice.order.as_ref().is_some_and(|order| {
                    order.officer.as_ref() == Some(actor) && pursuing(order.state())
                })
        })
}

/// Whether `officer` is walking after `subject`: the chase an encounter lays,
/// until it catches up, reaches where they were last seen, or runs out of
/// time.
fn follows(world: &World, officer: &ActorId, subject: &ActorId) -> bool {
    world
        .characters
        .get(officer)
        .and_then(|character| character.state.intent.as_ref())
        .is_some_and(|intent| {
            matches!(
                &intent.target,
                IntentTarget::Person { actor_id, .. } if actor_id == subject
            )
        })
}

/// `officer`, taken off an order, stops walking after its subject: the chase
/// an encounter laid ends with his part in it. His walk halts on the round's
/// next pass, as for any intent ended outside it.
fn call_off(world: &mut World, officer: &ActorId, subject: &ActorId) {
    if follows(world, officer, subject)
        && let Some(character) = world.characters.get_mut(officer)
    {
        character.state.intent = None;
    }
}

/// The hold on `subject` ran out on its own date, and `sponsor` stands surety
/// for them on `terms`: each is told, naming the other as they know them.
/// Only the two of them hear of it, and it holds nobody again.
fn stand_surety(world: &mut World, subject: &ActorId, sponsor: &ActorId, terms: &str) {
    let (Some(them), Some(it)) = (world.characters.get(subject), world.characters.get(sponsor))
    else {
        return;
    };
    let told = [
        (
            subject,
            format!(
                "the hold has run out, and {} stands surety for you: {terms}",
                identify(them, it)
            ),
        ),
        (
            sponsor,
            format!(
                "the hold on {} has run out, and you stand surety for them: {terms}",
                identify(it, them)
            ),
        ),
    ];
    for (who, percept) in told {
        if let Some(character) = world.characters.get_mut(who) {
            character.notify_percept(percept);
        }
    }
}

/// The named area somebody at `at` is in: a note names places, never people.
fn near(world: &World, at: Vec3) -> String {
    world
        .area_map
        .containing_area(at)
        .map_or_else(|| "the streets".to_string(), |area| area.label.clone())
}

/// One order's pursuit for one poll (`M7_orders_enforcement_agreements.md`,
/// design §4, steps a to i). An officer who holds the order searches the
/// places the law knows to look for its subject, never where they stand: the
/// subject is found only by somebody who senses them, within earshot and
/// through no wall. Found, they are closed on, spoken to and taken, and the
/// custody record carries the order to its end. A recall stops it wherever
/// the word of it reaches.
fn pursue(world: &mut World, round: &Round, mut chase: Chase<'_>) {
    let game_days = chase.time.game_days();
    let notice = world.notices.get(chase.notice_id).expect("a live order");
    let Some(subject) = notice.accused.clone() else {
        return;
    };
    let order = chase.order(world);

    // a. Whoever holds the subject on this order is its officer, and the
    //    custody record says how far it has gone.
    // b. Unless somebody who has heard the order recalled is in earshot of
    //    them: they let them go.
    if let Some(record) = world
        .custody
        .get(&subject)
        .filter(|record| record.notice_id == Some(chase.notice_id))
        .cloned()
    {
        if !chase.recall_frees(world, &subject, &record) {
            chase.sync(world, &record);
        }
        return;
    }
    // Carried out: an order executed is never pursued again. A hold taken in
    // this run lasts until its review's office; one the world began with
    // ([`Order::held`], never seized here) runs to its own date, and no
    // review comes with that, but its surety does.
    if order.state() == OrderState::Committed {
        let served = order.held_until.is_some_and(|until| game_days >= until);
        let taken_here = order
            .log
            .iter()
            .any(|(state, ..)| *state == OrderState::Seized);
        let note = match (served, order.inquiry.is_some(), taken_here) {
            (true, true, true) => "the review came",
            (true, true, false) => "the hold ran out",
            (true, false, _) => "their time is served",
            (false, ..) => "no longer held",
        };
        chase.log(world, OrderState::Discharged, note, None);
        if served
            && order.inquiry.is_some()
            && !taken_here
            && let Some((sponsor, terms)) = &order.surety
        {
            stand_surety(world, &subject, sponsor, terms);
        }
        return;
    }

    // d. Recalled: an officer who has heard it is stood down and nobody is
    //    sent in their place, but one who has not may still come upon the
    //    subject. Once no officer here has it unrecalled, it is over.
    if order.recalled() {
        if let Some(officer) = order
            .officer
            .clone()
            .filter(|officer| order.received.get(officer) == Some(&true))
        {
            let unassigned = chase.order_mut(world);
            unassigned.officer = None;
            unassigned.lead_due = None;
            call_off(world, &officer, &subject);
            let told = format!(
                "you are stood down: the order against {} is recalled",
                chase.about
            );
            let note = "stood down: the order is recalled";
            chase.log(world, OrderState::Suspended, note, Some((&officer, told)));
        }
        let notice = world.notices.get(chase.notice_id).expect("a live order");
        if !order
            .received
            .keys()
            .any(|holder| holds(world, notice, holder))
        {
            chase.log(world, OrderState::Discharged, "recalled", None);
            return;
        }
    }

    // The escort came apart: the order waits for the next bell, and then
    // looks again from where it did. Whoever broke free, or was let go, is
    // not taken again before it, as after a search that found nothing:
    // otherwise the officer still at their side would take them on the very
    // next poll, and nobody could struggle free. He is stood down meanwhile,
    // so that he neither searches nor sends anybody to a place where they may
    // well still be standing.
    let order = chase.order(world);
    if matches!(order.state(), OrderState::Seized | OrderState::Escorting) {
        let officer = order
            .officer
            .clone()
            .filter(|officer| world.is_present(officer));
        let mut leads: Vec<Lead> = officer
            .iter()
            .map(|officer| Lead {
                label: "where they parted".into(),
                at: world.characters[officer].position_m(),
            })
            .collect();
        leads.extend(round.leads_of(&subject, chase.time));
        let (bell, due) = chase.time.next_bell();
        let parted = chase.order_mut(world);
        parted.leads = leads;
        parted.officer = None;
        parted.lead_due = None;
        parted.retry_at = Some(due);
        if let Some(officer) = &officer {
            call_off(world, officer, &subject);
        }
        let note = format!("the escort came apart; again at {}", bell.label());
        let told = officer.as_ref().map(|officer| {
            let told = format!(
                "the order against {} waits for {}; then the search starts again where you \
                 parted",
                chase.about,
                bell.label()
            );
            (officer, told)
        });
        chase.log(world, OrderState::Suspended, note, told);
    }

    // c. Held on another matter, they are nobody's to take until it ends.
    if let Some(record) = world.custody.get(&subject) {
        let station = record.station.name.clone();
        let order = chase.order_mut(world);
        let officer = order.officer.take();
        order.lead_due = None;
        if let Some(officer) = &officer {
            call_off(world, officer, &subject);
        }
        let told = format!(
            "you are stood down: {} is already held at {station} for another matter",
            chase.about
        );
        let note = format!("already held at {station} for another matter");
        let told = officer.as_ref().map(|officer| (officer, told));
        chase.log(world, OrderState::Suspended, note, told);
        return;
    }

    let notice = world.notices.get(chase.notice_id).expect("a live order");
    let pursuers: Vec<ActorId> = world
        .characters
        .values()
        .filter(|character| is_pursuer(character) && holds(world, notice, character.id()))
        .map(|character| character.id().clone())
        .collect();
    let order = chase.order(world);
    if pursuers.is_empty() && order.officer.is_none() {
        // Nobody who goes out after anybody has it yet.
        return;
    }
    // Nobody keeping a cell at their post, or due there now, goes after them, by
    // sending or by sight: the cell would go unkept, and its fee and its door
    // with it. They say where they saw them instead. An officer already on the
    // order is not kept from it by passing such a post.
    let free: Vec<ActorId> = pursuers
        .iter()
        .filter(|pursuer| {
            is_free(world, pursuer, chase.notice_id)
                && (order.officer.as_ref() == Some(*pursuer)
                    || !crate::custody::keeps_a_post(world, pursuer)
                        && !round.is_due_at_a_cell(world, pursuer, chase.time))
        })
        .cloned()
        .collect();
    let retry_due = order.retry_at.is_none_or(|at| game_days >= at);
    let room = world.custody.has_room();
    let subject_at = world
        .is_present(&subject)
        .then(|| world.characters[&subject].position_m());
    // Everybody who senses the subject, nearest first.
    let sensing: Vec<ActorId> = subject_at
        .map(|at| world.characters_within(at, HEARING_RADIUS_M, Some(&subject)))
        .unwrap_or_default();
    // An officer still walking after them keeps the chase out of his sense:
    // nobody else who sees them takes it from him meanwhile.
    let finder = match order
        .officer
        .as_ref()
        .filter(|officer| free.contains(officer))
    {
        _ if !room || !retry_due => None,
        Some(officer) if sensing.contains(officer) => Some(officer.clone()),
        Some(officer) if follows(world, officer, &subject) => None,
        _ => sensing.iter().find(|id| free.contains(id)).cloned(),
    };

    // e. The places the law knows to look.
    if order.leads.is_empty() && retry_due {
        let leads = round.leads_of(&subject, chase.time);
        if !leads.is_empty() {
            let order = chase.order_mut(world);
            order.leads = leads;
            order.retry_at = None;
        } else if finder.is_none() {
            chase.log(world, OrderState::Suspended, "no known place to look", None);
        }
    }

    // f. Found, by somebody free who senses them.
    if let Some(finder) = finder {
        let at = subject_at.expect("sensed, so present");
        chase.encounter(world, &finder, &subject, at);
        return;
    }
    // Out of their sense, an officer still after them keeps the encounter:
    // the chase ends only when his walk after them does, at the spot he last
    // saw them, or out of time. A subject at the edge of earshot is one chase,
    // not a run of sightings.
    let order = chase.order(world);
    if order.state() == OrderState::Encountered
        && let Some(officer) = order.officer.clone()
        && !follows(world, &officer, &subject)
    {
        let label = order
            .leads
            .first()
            .map_or(WHERE_SEEN, |lead| lead.label.as_str());
        let lost = format!("you have lost sight of {}; you look {label}", chase.about);
        chase.search(world, order.leads.clone(), Some(&officer));
        chase.log(world, OrderState::Searching, label, Some((&officer, lost)));
    }
    // A holder who senses them but cannot go after them tells the officer on
    // the order where they are, when he is in earshot to be told: word of a
    // sighting goes by mouth, as the order does. One free to go after them,
    // kept from it only by the bell, says nothing: he would send himself to
    // the very spot, and find them "not at" it.
    let order = chase.order(world);
    if let Some(at) = subject_at
        && let Some(officer) = order
            .officer
            .as_ref()
            .filter(|officer| free.contains(officer))
        && let Some(officer_at) = world.characters.get(officer).map(Character::position_m)
        && sensing.iter().any(|id| {
            !free.contains(id)
                && world
                    .notices
                    .get(chase.notice_id)
                    .is_some_and(|notice| holds(world, notice, id))
                && world.characters.get(id).is_some_and(|reporter| {
                    let from = reporter.position_m();
                    from.distance(officer_at) <= HEARING_RADIUS_M
                        && world.hears_between(from, officer_at)
                })
        })
    {
        chase.report(world, at);
    }

    // g. An officer with other business, or with nowhere to take anybody, is
    //    taken off it.
    let order = chase.order(world);
    if let Some(officer) = order.officer.clone()
        && pursuing(order.state())
        && (!room || !free.contains(&officer))
    {
        chase.order_mut(world).officer = None;
        call_off(world, &officer, &subject);
        if room {
            let told = format!("you are called away from the order against {}", chase.about);
            chase.log(
                world,
                OrderState::Suspended,
                "called away",
                Some((&officer, told)),
            );
        } else {
            let told = format!(
                "you are stood down from the order against {}: the law holds as many as it can",
                chase.about
            );
            let note = "the law holds as many as it can";
            chase.log(world, OrderState::Suspended, note, Some((&officer, told)));
        }
    }

    // h. Somebody is sent after them: the nearest free pursuer to where the
    //    law will look first.
    let order = chase.order(world);
    if order.officer.is_none()
        && !order.recalled()
        && retry_due
        && let Some(front) = order.leads.first()
    {
        let planar = |id: &ActorId| {
            let at = world.characters[id].position_m();
            f64::hypot(at.x - front.at.x, at.z - front.at.z)
        };
        let nearest = free
            .iter()
            .min_by(|a, b| planar(a).total_cmp(&planar(b)).then_with(|| a.cmp(b)))
            .cloned();
        match nearest {
            _ if !room => chase.log(
                world,
                OrderState::Suspended,
                "the law holds as many as it can",
                None,
            ),
            Some(officer) => {
                chase.search(world, order.leads.clone(), Some(&officer));
                chase.order_mut(world).officer = Some(officer.clone());
                chase.log(world, OrderState::Assigned, "sent after them", None);
                chase.sent(world, &officer, &front.label);
            }
            None if !pursuers.is_empty() => chase.log(
                world,
                OrderState::Suspended,
                "every officer who has it is busy",
                None,
            ),
            None => {}
        }
    }

    // i. At the place, or out of time getting there: the next place, or the
    //    next bell.
    let order = chase.order(world);
    let Some(officer) = order
        .officer
        .clone()
        .filter(|_| matches!(order.state(), OrderState::Assigned | OrderState::Searching))
    else {
        return;
    };
    let mut leads = order.leads.clone();
    if let Some(front) = leads.first().cloned() {
        let officer_at = world.characters[&officer].position_m();
        let reached = world
            .nav
            .as_deref()
            .is_some_and(|nav| at_post(nav, officer_at, front.at, ROUND_ARRIVE_RADIUS_M));
        if !reached && order.lead_due.is_none_or(|due| chase.now <= due) {
            return;
        }
        leads.remove(0);
        let (note, told) = if reached {
            (
                format!("not at {}", front.label),
                format!("{} is not at {}", chase.about, front.label),
            )
        } else {
            (
                format!("never reached {}", front.label),
                format!("you never reached {}", front.label),
            )
        };
        chase.search(world, leads.clone(), Some(&officer));
        chase.log(world, OrderState::Searching, note, Some((&officer, told)));
    }
    if let Some(next) = leads.first() {
        chase.sent(world, &officer, &next.label);
        return;
    }
    let (bell, due) = chase.time.next_bell();
    let order = chase.order_mut(world);
    order.officer = None;
    order.lead_due = None;
    order.retry_at = Some(due);
    let note = format!(
        "not found where the law knows to look; again at {}",
        bell.label()
    );
    let told = format!(
        "you are stood down: {} is not found where the law knows to look; the search starts \
         again at {}",
        chase.about,
        bell.label()
    );
    chase.log(world, OrderState::Suspended, note, Some((&officer, told)));
}

impl Chase<'_> {
    /// The order as it stands now.
    fn order(&self, world: &World) -> Order {
        world
            .notices
            .get(self.notice_id)
            .and_then(|notice| notice.order.clone())
            .expect("a live order")
    }

    fn order_mut<'w>(&self, world: &'w mut World) -> &'w mut Order {
        world
            .notices
            .get_mut(self.notice_id)
            .and_then(|notice| notice.order.as_mut())
            .expect("a live order")
    }

    /// Log `state` with `note`, and tell an officer `told` when anything was
    /// logged. Only finding the subject, or letting them go on a recall, buys
    /// the officer a turn there and then: the search itself walks in code, and
    /// he reads where it sent him on his next ordinary turn, so an order nobody
    /// can find does not spend a provider call on every place at every bell.
    fn log(
        &mut self,
        world: &mut World,
        state: OrderState,
        note: impl Into<String>,
        told: Option<(&ActorId, String)>,
    ) {
        let note = note.into();
        let game_days = self.time.game_days();
        if !self.order_mut(world).push(state, game_days, note.clone()) {
            return;
        }
        self.out.lines.push(logged(self.notice_id, state, &note));
        if let Some((officer, percept)) = told
            && let Some(character) = world.characters.get_mut(officer)
        {
            character.notify_percept(percept);
            if matches!(state, OrderState::Encountered | OrderState::Discharged) {
                self.out.nudges.push(officer.clone());
            }
        }
    }

    /// Put `leads` on the order, and give `officer`, when there is one, until
    /// their walk to the front one is due.
    fn search(&self, world: &mut World, leads: Vec<Lead>, officer: Option<&ActorId>) {
        let due = officer.zip(leads.first()).map(|(officer, front)| {
            self.now + crate::actions::route_budget_for(world, officer, front.at)
        });
        let order = self.order_mut(world);
        order.leads = leads;
        order.lead_due = due;
    }

    /// `officer` is to look at `label` next.
    fn sent(&mut self, world: &mut World, officer: &ActorId, label: &str) {
        let told = format!("you are sent to look for {} at {label}", self.about);
        self.log(world, OrderState::Searching, label, Some((officer, told)));
    }

    /// Step a: the custody record of a subject taken on this order is the
    /// order's state from here on.
    fn sync(&mut self, world: &mut World, record: &CustodyRecord) {
        let order = self.order_mut(world);
        order.officer = record.officer.clone();
        let state = order.state();
        match record.state {
            Confinement::InCharge
                if !matches!(state, OrderState::Seized | OrderState::Escorting) =>
            {
                order.leads.clear();
                order.lead_due = None;
                order.retry_at = None;
                self.log(world, OrderState::Seized, "taken in charge", None);
                let to = format!("to {}", record.station.name);
                self.log(world, OrderState::Escorting, to, None);
            }
            Confinement::Committed if state != OrderState::Committed => {
                order.held_until = record.sentence_due_game_days;
                let held = match (record.sentence_office, record.sentence_due_game_days) {
                    (Some(office), Some(due)) => format!(
                        "held at {} until {}",
                        record.station.name,
                        crate::inquiry::stamp(office, due.floor() as i64)
                    ),
                    _ => format!("held at {}", record.station.name),
                };
                self.log(world, OrderState::Committed, held, None);
            }
            _ => {}
        }
    }

    /// Step b: somebody present who has heard the order recalled, within
    /// earshot of the subject it holds (the officer who has them first), lets
    /// them go, and the order is over. Returns whether they did.
    fn recall_frees(
        &mut self,
        world: &mut World,
        subject: &ActorId,
        record: &CustodyRecord,
    ) -> bool {
        let Some(at) = world.characters.get(subject).map(Character::position_m) else {
            return false;
        };
        let order = self.order(world);
        let releaser = record
            .officer
            .iter()
            .chain(order.received.keys())
            .find(|id| {
                order.received.get(*id) == Some(&true)
                    && world.is_present(id)
                    && world.characters.get(*id).is_some_and(|character| {
                        let from = character.position_m();
                        from.distance(at) <= HEARING_RADIUS_M && world.hears_between(from, at)
                    })
            })
            .cloned();
        let Some(releaser) = releaser else {
            return false;
        };
        world.custody.release(subject);
        for holder in &record.holders {
            crate::actions::announce_grip(world, holder, subject, false);
        }
        if let Some(officer) = &record.officer {
            call_off(world, officer, subject);
        }
        let who = cap_first(&identify_ids(world, subject, &releaser));
        let whom = identify_ids(world, &releaser, subject);
        if let Some(prisoner) = world.characters.get_mut(subject) {
            prisoner.notify_percept(format!(
                "{who} lets you go: the order against you is recalled"
            ));
        }
        if let Some(officer) = record
            .officer
            .as_ref()
            .filter(|officer| **officer != releaser)
            && let Some(character) = world.characters.get_mut(officer)
        {
            character.notify_percept(format!(
                "the one you had in charge for {}: the order is recalled",
                record.station.name
            ));
            self.out.nudges.push(officer.clone());
        }
        world.touch_public_state();
        let told = format!("you let {whom} go: the order against them is recalled");
        self.log(
            world,
            OrderState::Discharged,
            "recalled",
            Some((&releaser, told)),
        );
        true
    }

    /// Step f: `officer` senses the subject at `at`. They close on them, and
    /// within reach they say so and take them.
    fn encounter(&mut self, world: &mut World, officer: &ActorId, subject: &ActorId, at: Vec3) {
        let area = near(world, at);
        let order = self.order_mut(world);
        let replaced = order
            .officer
            .replace(officer.clone())
            .filter(|prev| prev != officer);
        order.lead_due = None;
        // One sighting at the front, the latest: seeing them for himself
        // overtakes any report of where they were.
        order
            .leads
            .retain(|lead| lead.label != WHERE_SEEN && !lead.label.starts_with(REPORTED));
        let seen = Lead {
            label: WHERE_SEEN.into(),
            at,
        };
        order.leads.insert(0, seen);
        let state = order.state();
        // One chase: whoever had it before stops walking after them.
        if let Some(replaced) = &replaced {
            call_off(world, replaced, subject);
        }
        if state != OrderState::Encountered {
            let told = format!("you have found {}, near {area}", self.about);
            let note = format!("seen near {area}");
            self.log(world, OrderState::Encountered, note, Some((officer, told)));
        }
        let officer_at = world.characters[officer].position_m();
        if crate::actions::within_hands_reach(world, officer_at, at) {
            let words = serde_json::json!({"text": SEIZING_WORDS, "target": subject.as_str()});
            if crate::actions::apply_action(world, officer, "say", &words).is_err() {
                return;
            }
            let line = world
                .notices
                .get(self.notice_id)
                .map(WardNotice::line)
                .unwrap_or_default();
            let taken = crate::actions::take_into_charge(
                world,
                officer,
                subject,
                Some(self.notice_id),
                &line,
            );
            match taken {
                Ok(_) => {
                    if let Some(record) = world.custody.get(subject).cloned() {
                        self.sync(world, &record);
                    }
                }
                Err(refused) => {
                    let order = self.order_mut(world);
                    order.officer = None;
                    order.retry_at = Some(self.time.next_bell().1);
                    call_off(world, officer, subject);
                    let told = refused.message.clone();
                    self.log(
                        world,
                        OrderState::Suspended,
                        refused.message,
                        Some((officer, told)),
                    );
                }
            }
            return;
        }
        // The chase: after them on foot, as an escort closes on a strayed
        // prisoner.
        if !follows(world, officer, subject) && !caught_up(world, officer_at, at) {
            let budget_seconds = crate::actions::route_budget_for(world, officer, at);
            if let Some(character) = world.characters.get_mut(officer) {
                character.state.intent = Some(TravelIntent {
                    target: IntentTarget::Person {
                        actor_id: subject.clone(),
                        last_seen: at,
                        visible: true,
                    },
                    budget_seconds,
                    deadline: None,
                });
            }
        }
    }

    /// A holder who senses the subject but cannot go after them tells the
    /// officer on the order where they are: that place goes to the front of
    /// the leads as it was when he said so, and an officer searching is sent
    /// there. Said again of the same place, it is the same report: the spot
    /// stays where it was first said, and does not follow them about.
    fn report(&mut self, world: &mut World, at: Vec3) {
        let label = format!("{REPORTED} {}", near(world, at));
        let mut order = self.order(world);
        if order.leads.first().is_some_and(|lead| lead.label == label) {
            return;
        }
        let lead = Lead {
            label: label.clone(),
            at,
        };
        // One report at the front, the latest.
        order.leads.retain(|old| !old.label.starts_with(REPORTED));
        order.leads.insert(0, lead);
        let officer = order
            .officer
            .clone()
            .filter(|_| matches!(order.state(), OrderState::Assigned | OrderState::Searching));
        match officer {
            Some(officer) => {
                self.search(world, order.leads, Some(&officer));
                self.sent(world, &officer, &label);
            }
            None => self.order_mut(world).leads = order.leads,
        }
    }
}

/// Word of mouth: every present officer of the law but the subject who is
/// within earshot of a present holder of a live finding order, with no wall or
/// shut door between them, takes in what that holder has. Somebody who had
/// nothing takes the holder's word as it is, and the order once had is
/// recalled when any holder in earshot has heard it recalled. A recall is
/// never unheard. Word of an order already carried out is that its subject is
/// held on it, not that they are to be found.
///
/// What each listener hears is read before anybody's changes, so the word goes
/// one mouth further a poll.
pub fn relay(world: &mut World, game_days: f64) -> Vec<String> {
    let radius_squared = HEARING_RADIUS_M * HEARING_RADIUS_M;
    let mut heard: Vec<(u64, ActorId, bool)> = Vec::new();
    for notice in world.notices.live() {
        let Some(order) = notice
            .order
            .as_ref()
            .filter(|order| order.inquiry.is_some() && order.state() != OrderState::Discharged)
        else {
            continue;
        };
        let holders: Vec<(Vec3, bool)> = order
            .received
            .iter()
            .filter(|(holder, _)| world.is_present(holder))
            .map(|(holder, recalled)| (world.characters[holder].position_m(), *recalled))
            .collect();
        for listener in world.characters.values() {
            if listener.state.presence != Presence::InCity
                || notice.accused.as_ref() == Some(listener.id())
            {
                continue;
            }
            let at = listener.position_m();
            // Distance first: it rules out nearly everybody, and is the
            // cheapest of the three tests.
            let mut word: Option<bool> = None;
            let mut law: Option<bool> = None;
            for (from, recalled) in &holders {
                if from.distance_squared(at) > radius_squared {
                    continue;
                }
                if !*law.get_or_insert_with(|| is_law(listener)) {
                    break;
                }
                if world.hears_between(*from, at) {
                    word = Some(word.unwrap_or(false) || *recalled);
                }
            }
            let Some(recalled) = word else {
                continue;
            };
            let news = match order.received.get(listener.id()) {
                None => true,
                Some(false) => recalled,
                Some(true) => false,
            };
            if news {
                heard.push((notice.id, listener.id().clone(), recalled));
            }
        }
    }

    let mut lines = Vec::new();
    for (notice_id, listener, recalled) in heard {
        let notice = world.notices.get_mut(notice_id).expect("collected above");
        let order = notice.order.as_mut().expect("collected by its order");
        order.received.insert(listener.clone(), recalled);
        let percept = if recalled {
            format!(
                "word reaches you that the order against {} is recalled",
                notice.about
            )
        } else if order.state() == OrderState::Committed {
            format!(
                "word reaches you: {} is held on a finding — {}",
                notice.about, notice.deed
            )
        } else {
            format!(
                "an order reaches you: {} is to be found and taken to the Stone House — {}",
                notice.about, notice.deed
            )
        };
        let pursuer = world.characters.get(&listener).is_some_and(is_pursuer);
        if !recalled && pursuer && order.state() == OrderState::Issued {
            let note = "by word of mouth";
            if order.push(OrderState::Received, game_days, note.into()) {
                lines.push(logged(notice_id, OrderState::Received, note));
            }
        }
        if let Some(character) = world.characters.get_mut(&listener) {
            character.notify_percept(percept);
        }
    }
    lines
}
