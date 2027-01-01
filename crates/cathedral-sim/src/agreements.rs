//! Agreements (`M7_orders_enforcement_agreements.md`, M10): one person pays
//! another so many sparks for something said in words. A case pack offers
//! them ([`crate::inquiry::install`]), some only once their payer knows one of
//! a few facts ([`tick`]).
//!
//! The player takes one up with its other party in earshot, or brings two of
//! the cast to one with its payer in earshot ([`accept`]). From then on the
//! payer's sparks are put by, a commitment like an offer
//! ([`World::agreed_quantity`]), so no purchase, offer, fee or second
//! agreement can spend them; an `upfront` agreement, which only ever pays
//! the player, pays them over there and then instead. When the office rings
//! it is decided once ([`tick`]). Kept, the put-by sparks are paid over.
//! Broken, they are free again and the wronged party is told, and where the
//! agreement says what they will say of it, their word goes round the ward as
//! a notice against the one who broke it.
//!
//! An agreement may withhold matters under inquiry from the player, its
//! payee: nothing more is to be lodged with them, nor what they turn on told
//! to anybody but the payer, before the office rings, and it rings no sooner
//! than their pending reviews. Doing either breaches it ([`breach`]), and the
//! breach breaks it when it falls due. An agreement may also carry its
//! payer's admission of a fact a matter turns on, and what they own to doing,
//! in words of their own: agreeing, they hold both as one who was there, and
//! give the player their account of each. Told the fact first, they give it
//! back as told and own to nothing.
//!
//! A favour pays nothing: its payer owes the player the carrying of one
//! thing to a piece of furniture. Called in, they take the thing the player
//! holds out to them and carry it there on an errand the round walks, by the
//! end of its office ([`accept`]). It is decided once that errand is over:
//! kept if the thing lies in the piece, broken by its payer if not ([`tick`]).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    actions::{self, counted_noun, within_hands_reach},
    clock::{Office, WorldTime},
    error::{ActionError, ActionErrorCode},
    ids::{ActorId, FactId, ItemId},
    inquiry::{counted, ringing},
    inventory::InventoryError,
    knowledge::{self, FactSource, FactView, GarbleMask, Telling, Topic},
    notices::carrier_ids,
    offer::Offer,
    perception::{cap_first, identify, identify_ids},
    things::{self, Errand},
    world::World,
};

/// Where an agreement stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgreementState {
    /// Not yet offered: it waits for its payer to know one of its facts.
    Unoffered,
    /// Offered, and nobody has taken it up.
    Offered,
    /// Taken up: the payer's sparks are put by, or paid, until it falls due.
    Accepted,
    /// Paid, and held to, when it fell due.
    Kept,
    /// Broken by one party, and the other told of it.
    Broken,
}

/// One agreement. Everything down to `carry` is the pack's; the rest is what
/// play has done with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Agreement {
    pub id: String,
    pub payer: ActorId,
    pub payee: ActorId,
    pub sparks: u32,
    /// What the sparks are for: "the sack carried up from the river gate".
    pub purpose: String,
    /// The whole bargain in words, as either party would tell it.
    pub terms: String,
    /// It falls due at the first ringing of this office after it is taken up,
    /// and no sooner than the pending reviews of the matters it withholds.
    pub office: Office,
    /// It is offered once its payer holds any of these; none, from the start.
    pub offered_when: Vec<FactId>,
    /// The sparks are paid when it is taken up, not when it falls due.
    pub upfront: bool,
    /// The inquiries the player, its payee, is to lodge nothing more with,
    /// and tell nobody but the payer about, until then.
    pub withhold: Vec<String>,
    /// What its payer admits on agreeing: a fact a matter turns on, which
    /// they then hold as one who was there.
    pub admits: Option<FactId>,
    /// What its payer owns to on agreeing, in words of their own.
    pub owns: Option<Owning>,
    /// What the wronged party says the one who broke it did; without it,
    /// only they are told.
    pub if_broken: Option<String>,
    /// The piece of furniture a favour's payer carries one thing to for the
    /// player, its payee. A favour pays no sparks.
    pub carry: Option<String>,
    pub state: AgreementState,
    /// Game days at which it falls due, once taken up.
    pub due: Option<f64>,
    /// The payer's stacks, and how much of each is put by, while accepted and
    /// not yet paid.
    pub reserved: Vec<(ItemId, u32)>,
    /// How its payee broke the withholding while it stood, if they did.
    pub breached: Option<String>,
    /// The thing a favour called in has its payer carry.
    pub carried: Option<ItemId>,
    /// How it ended, in a few words.
    pub ended: Option<String>,
}

/// What a payer owns to doing on agreeing: the standing fact `fact`, about
/// them, in the words `said` as a fact row's and `own` as they tell it. Nobody
/// holds it until they own to it, when it is installed seeded to them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Owning {
    pub fact: FactId,
    pub said: String,
    pub own: String,
}

/// The player takes up the agreement `id`. A party to it, they take it up
/// with the other party, who must be in earshot; between two of the cast,
/// its payer must be, whose sparks they are. The payer's sparks are put by
/// from this moment, or paid over if it is `upfront`, and it falls due at the
/// next ringing of its office that no pending review of a matter it
/// withholds comes after. A payer who `admits` a fact or `owns` to a deed
/// then gives the player their account of each ([`admit`]). A favour is called
/// in instead ([`call_in`]), once. A refusal says why and leaves the world as
/// it was.
pub fn accept(world: &mut World, id: &str) -> Result<String, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let Some(index) = world
        .agreements
        .iter()
        .position(|agreement| agreement.id == id && agreement.state != AgreementState::Unoffered)
    else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there is no such agreement".into(),
        );
    };
    let agreement = &world.agreements[index];
    if agreement.state != AgreementState::Offered {
        let made = if agreement.carry.is_some() {
            "that favour has been called in already"
        } else {
            "that agreement has already been made"
        };
        return refuse(ActionErrorCode::InvalidAction, made.into());
    }
    let Some(player) = world.player_id().cloned() else {
        return refuse(
            ActionErrorCode::UnknownActor,
            "there is nobody to take it up".into(),
        );
    };
    // Whoever agrees with the player: their other party, or the payer of an
    // agreement between two of the cast.
    let other = if agreement.payer == player {
        agreement.payee.clone()
    } else {
        agreement.payer.clone()
    };
    let Some(them) = world.characters.get(&other) else {
        return refuse(
            ActionErrorCode::UnknownTarget,
            "there is nobody to agree with".into(),
        );
    };
    let name = cap_first(&identify(&world.characters[&player], them));
    if knowledge::player_in_earshot(world, &other).is_none() {
        return refuse(
            ActionErrorCode::OutOfRange,
            format!("{name} is not here to agree with"),
        );
    }
    let Some(time) = world.current_time else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there is no clock to set a day by".into(),
        );
    };
    if let Some(carry) = agreement.carry.clone() {
        return call_in(world, index, &player, &carry, &name, time);
    }
    let owed = counted(agreement.sparks as usize, "spark");
    if world.spendable_sparks(&agreement.payer) < agreement.sparks {
        let who = if agreement.payer == player {
            "you have".to_string()
        } else {
            format!("{name} has")
        };
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{who} not got {owed} to put by"),
        );
    }
    let due = falls_due(world, agreement, time);
    let when = ringing(agreement.office, due, Some(time));
    let (payer, payee, terms, purpose, upfront, admits, owns) = (
        agreement.payer.clone(),
        agreement.payee.clone(),
        agreement.terms.clone(),
        agreement.purpose.clone(),
        agreement.upfront,
        agreement.admits.clone(),
        agreement.owns.clone(),
    );
    let mut left = agreement.sparks;
    let mut reserved = Vec::new();
    for stack in world.spark_stacks(&payer) {
        let take = left.min(world.uncommitted_quantity(stack));
        if take > 0 {
            reserved.push((stack.clone(), take));
            left -= take;
        }
    }
    // Paid while the row is still only offered, so nothing it puts by stands
    // in the way of its own payment.
    if upfront {
        world
            .all_or_nothing(&[&payer, &payee], |world| {
                transfer(world, id, &payer, &payee, &reserved)
            })
            .map_err(actions::inventory_action_error)?;
    }

    let agreement = &mut world.agreements[index];
    agreement.state = AgreementState::Accepted;
    agreement.due = Some(due);
    agreement.reserved = if upfront { Vec::new() } else { reserved };
    // Only the player is paid on agreeing (`inquiry::install`), so an
    // upfront row's other party is its payer.
    let mut reply = if payer == player || payee == player {
        let who = cap_first(&identify_ids(world, &other, &player));
        let done = match (upfront, other == payer) {
            (true, _) => format!("you have paid them {owed} for it, and it stands"),
            (false, true) => format!("you have {owed} put by for it"),
            (false, false) => format!("they have {owed} put by for you"),
        };
        notify(
            world,
            &other,
            format!("{who} agrees with you: {terms}; {done} until {when}"),
        );
        if upfront {
            format!("{name} agrees and pays you {owed}; it stands until {when}")
        } else {
            format!("{name} agrees; {owed} put by until {when}")
        }
    } else {
        let (to, from) = (
            identify_ids(world, &payer, &payee),
            cap_first(&identify_ids(world, &payee, &payer)),
        );
        let before = identify_ids(world, &payer, &player);
        let payee_name = identify_ids(world, &player, &payee);
        notify(
            world,
            &payer,
            format!("you agree before {before} to pay {to} {owed} at {when}: {terms}"),
        );
        notify(
            world,
            &payee,
            format!("{from} agrees to pay you {owed} at {when}, for {purpose}"),
        );
        format!("{name} agrees to pay {payee_name} {owed} at {when}")
    };
    let words = admit(world, &payer, admits.as_ref(), owns.as_ref(), time);
    if !words.is_empty() {
        reply = format!("{reply}; {name} tells you: \"{}\"", words.join("\" and \""));
    }
    Ok(reply)
}

/// The player calls in the favour `world.agreements[index]`, its payer,
/// `name`, in earshot. The payer must be free to carry, not held and on no
/// other errand, and within reach to take what the player holds out to them:
/// one whole thing of a kind that does not stack, so that it keeps its id
/// from hand to piece, and nobody's to have back. They take it as any offer
/// is taken, and are to put it in `carry` by the end of the next ringing of
/// the favour's office, on an errand the round walks from now.
fn call_in(
    world: &mut World,
    index: usize,
    player: &ActorId,
    carry: &str,
    name: &str,
    time: WorldTime,
) -> Result<String, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let payer = world.agreements[index].payer.clone();
    if world.custody.holds(&payer) {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{name} is held, and can carry nothing anywhere"),
        );
    }
    if world
        .things
        .errands
        .iter()
        .any(|errand| errand.actor == payer)
    {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{name} is on another errand"),
        );
    }
    let (here, there) = (
        world.characters[player].position_m(),
        world.characters[&payer].position_m(),
    );
    if !within_hands_reach(world, here, there) {
        return refuse(
            ActionErrorCode::OutOfRange,
            format!("{name} is not within reach to take anything from you"),
        );
    }
    let holds = world.characters[player].holds();
    let held_out: Vec<&Offer> = world
        .offers
        .values()
        .filter(|offer| {
            offer.giver_id == *player
                && offer.target_id.as_ref() == Some(&payer)
                && holds.contains(&offer.item_id)
        })
        .collect();
    // A thing a favour can carry before anything else held out to them, and
    // the first of the rest to say why it cannot.
    let carried = held_out.iter().find(|offer| carriable(world, offer));
    let Some(offer) = carried.or(held_out.first()) else {
        let them = identify_ids(world, player, &payer);
        return refuse(
            ActionErrorCode::NoOffer,
            format!("hold out to {them} the thing to carry first"),
        );
    };
    let item = offer.item_id.clone();
    let stack = &world.items[&item];
    let noun = counted_noun(world, stack, offer.quantity);
    if world.item_catalog.stackable(stack) || offer.quantity != stack.quantity {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("a favour carries one whole thing that does not stack, not the {noun}"),
        );
    }
    if let Some(keeper) = world.things.keepers.get(&item) {
        let keeper = identify_ids(world, player, keeper);
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("the {noun} is not yours to send: it goes back to {keeper}"),
        );
    }
    let args = json!({"item_id": item.as_str()});
    // Called in, the thing is no longer held for a favour on offer, so the
    // payer's hand may take it ([`held_for_a_favour`]).
    world.agreements[index].state = AgreementState::Accepted;
    if let Err(error) = actions::apply_action(world, &payer, "accept_offered_item", &args) {
        world.agreements[index].state = AgreementState::Offered;
        return Err(error);
    }
    let agreement = &mut world.agreements[index];
    let (office, terms) = (agreement.office, agreement.terms.clone());
    let ends = time.next_ringing(office) + office.span_days();
    agreement.carried = Some(item.clone());
    agreement.due = Some(ends);
    world.things.errands.push(Errand {
        actor: payer.clone(),
        item,
        from: carry.to_string(),
        to: carry.to_string(),
        warned: None,
        watched: None,
        due: time.game_days(),
        ends,
    });
    let piece = things::piece_name(world, carry);
    let when = ringing(office, time.next_ringing(office), Some(time));
    let who = cap_first(&identify_ids(world, &payer, player));
    notify(
        world,
        &payer,
        format!(
            "{who} calls in your favour: {terms}; you have the {noun} to carry to {piece} by the \
             end of {when}"
        ),
    );
    Ok(format!(
        "{name} takes the {noun} to carry to {piece} by the end of {when}"
    ))
}

/// Whether `offer` holds out what a favour carries ([`call_in`]): the whole of
/// one thing of a kind that does not stack, and nobody's to have back.
fn carriable(world: &World, offer: &Offer) -> bool {
    world.items.get(&offer.item_id).is_some_and(|stack| {
        !world.item_catalog.stackable(stack) && offer.quantity == stack.quantity
    }) && !world.things.keepers.contains_key(&offer.item_id)
}

/// Whether `offer` waits on a favour: the player's thing that a favour could
/// carry, held out to the payer of a favour on offer, which they take only
/// when the player calls it in ([`call_in`]). Until then they neither take
/// nor turn it down by themselves, and their sheet does not offer it them.
/// Anything else the player holds out to them, sparks, bread or a thing
/// somebody keeps, is taken or turned down as ever.
pub(crate) fn held_for_a_favour(world: &World, offer: &Offer) -> bool {
    let Some(target) = offer.target_id.as_ref() else {
        return false;
    };
    world.is_player(&offer.giver_id)
        && carriable(world, offer)
        && world.agreements.iter().any(|agreement| {
            agreement.state == AgreementState::Offered
                && agreement.carry.is_some()
                && agreement.payer == *target
        })
}

/// When an agreement taken up at `time` falls due: the next ringing of its
/// office, or, when a matter it withholds awaits a review that falls later,
/// the first ringing of its office at or after that review, so the review
/// reads whatever was lodged in breach of it.
fn falls_due(world: &World, agreement: &Agreement, time: WorldTime) -> f64 {
    let start = agreement.office.start_fraction();
    world
        .inquiries
        .iter()
        .filter(|inquiry| agreement.withhold.contains(&inquiry.id))
        .filter_map(|inquiry| inquiry.review_due)
        .map(|review| {
            let ringing = review.floor() + start;
            if ringing >= review {
                ringing
            } else {
                ringing + 1.0
            }
        })
        .fold(time.next_ringing(agreement.office), f64::max)
}

/// When an agreement falls due, as the player's record says it: while
/// offered, when it would if taken up now; once made, when it does, and
/// whether its sparks are still only put by, or that the player has breached
/// it and it breaks then. A favour says by when its thing is carried.
/// Nothing once it is decided.
pub(crate) fn due_line(world: &World, agreement: &Agreement) -> Option<String> {
    let office = agreement.office;
    let at = |due: f64| crate::inquiry::stamp(office, due.floor() as i64);
    match (agreement.state, &agreement.carry) {
        (AgreementState::Offered, Some(_)) => {
            let ringing = world.current_time?.next_ringing(office);
            Some(format!(
                "carried by the end of {} if called in now",
                at(ringing)
            ))
        }
        (AgreementState::Offered, None) => {
            let due = falls_due(world, agreement, world.current_time?);
            Some(format!("falls due at {} if agreed now", at(due)))
        }
        // A favour's due is the end of the office it is carried in.
        (AgreementState::Accepted, Some(_)) => {
            let ends = agreement.due?;
            Some(format!(
                "carried by the end of {}",
                at(ends - office.span_days())
            ))
        }
        (AgreementState::Accepted, None) => {
            let due = at(agreement.due?);
            Some(match (&agreement.breached, agreement.reserved.is_empty()) {
                (Some(why), _) => format!("breached: {why}; it breaks at {due}"),
                (None, true) => format!("due at {due}"),
                (None, false) => format!("due at {due}; payment outstanding"),
            })
        }
        (AgreementState::Unoffered | AgreementState::Kept | AgreementState::Broken, _) => None,
    }
}

/// The payer of an agreement just taken up at `time` admits `fact` and owns
/// to `owned`: from now on they hold the one as one who was there, and the
/// other, installed the first time anybody owns to it, in their own words.
/// Unless somebody told them `fact` first: then what they hold of it still
/// rests on nobody's eyes, and they own to nothing, for a detail they could
/// have been taught proves nothing they say beside it. Either way they give
/// the player their account of each they hold. Returns their words.
fn admit(
    world: &mut World,
    payer: &ActorId,
    fact: Option<&FactId>,
    owned: Option<&Owning>,
    time: WorldTime,
) -> Vec<String> {
    let first_hand = Telling {
        hops: 0,
        from: None,
        heat: 1.0,
        view: FactView::default(),
    };
    let admitted = fact.and_then(|fact| world.knowledge.key_of(fact));
    let told = admitted.is_some_and(|key| knowledge::holds_key(world, payer, key).is_some());
    if let Some(key) = admitted.filter(|_| !told) {
        knowledge::learn(world, payer, key, first_hand.clone(), None);
    }
    let owned = owned.filter(|_| !told).and_then(|owned| {
        if let Some(key) = world.knowledge.key_of(&owned.fact) {
            if knowledge::holds_key(world, payer, key).is_none() {
                knowledge::learn(world, payer, key, first_hand, None);
            }
            return Some(key);
        }
        let at = world.characters.get(payer)?.position_m();
        knowledge::mint::install_fact(
            world,
            owned.fact.clone(),
            Topic::Law,
            owned.said.clone(),
            BTreeMap::from([(payer.clone(), owned.own.clone())]),
            vec![payer.clone()],
            BTreeSet::from([payer.clone()]),
            at,
            GarbleMask::NONE,
            false,
            FactSource::authored(),
            Some(time.game_days()),
        )
    });
    admitted
        .into_iter()
        .chain(owned)
        .filter_map(|key| knowledge::recount(world, payer, key).ok())
        .collect()
}

fn notify(world: &mut World, who: &ActorId, percept: String) {
    world
        .characters
        .get_mut(who)
        .expect("a party to an agreement is a person of the world")
        .notify_percept(percept);
}

/// The player has lodged or told an account that bears on `matters`, `why`.
/// Each agreement taken up and still standing that withholds one of them is
/// breached by its payee, the player, unless the account was told to its own
/// payer, `to`. The first breach is the one kept, and it breaks the agreement
/// when it falls due ([`tick`]). Returns what to add to the player's reply:
/// whose agreements this breached, or nothing.
pub(crate) fn breach(
    world: &mut World,
    matters: &[String],
    to: Option<&ActorId>,
    why: &str,
) -> String {
    let mut payers = Vec::new();
    for agreement in &mut world.agreements {
        if agreement.state == AgreementState::Accepted
            && agreement.breached.is_none()
            && to != Some(&agreement.payer)
            && agreement
                .withhold
                .iter()
                .any(|matter| matters.contains(matter))
        {
            agreement.breached = Some(why.to_string());
            payers.push(agreement.payer.clone());
        }
    }
    let Some(player) = world.player_id().filter(|_| !payers.is_empty()) else {
        return String::new();
    };
    let names: Vec<String> = payers
        .iter()
        .map(|payer| identify_ids(world, player, payer))
        .collect();
    format!("; this breaks your agreement with {}", names.join(" and "))
}

/// The sparks agreements have paid `who`: an upfront one's once it is made,
/// any other's once it is kept. They are theirs, and no household's to share
/// out ([`crate::round::Round::settle_households`]).
pub fn paid_to(world: &World, who: &ActorId) -> u32 {
    world
        .agreements
        .iter()
        .filter(|agreement| agreement.payee == *who)
        .filter(|agreement| match agreement.state {
            AgreementState::Accepted | AgreementState::Broken => agreement.upfront,
            AgreementState::Kept => true,
            AgreementState::Unoffered | AgreementState::Offered => false,
        })
        .fold(0u32, |sum, agreement| sum.saturating_add(agreement.sparks))
}

/// The facts whose telling to anybody but its payer would breach `agreement`
/// now: every fact of a matter it withholds, while it stands unbreached.
pub(crate) fn breaking_facts(world: &World, agreement: &Agreement) -> Vec<FactId> {
    if agreement.state != AgreementState::Accepted || agreement.breached.is_some() {
        return Vec::new();
    }
    let mut facts: Vec<FactId> = world
        .inquiries
        .iter()
        .filter(|inquiry| agreement.withhold.contains(&inquiry.id))
        .flat_map(|inquiry| inquiry.facts.iter().cloned())
        .collect();
    facts.sort();
    facts.dedup();
    facts
}

/// Offer each agreement whose payer has come to know one of its facts, then
/// decide each accepted one whose office has rung. It is broken by its payee
/// if they breached it meanwhile; otherwise it is kept, everything put by
/// paid over together, or broken by its payer if that cannot be done. A
/// favour called in is decided instead once its payer's errand with the
/// thing is over, however it ended. Called on every poll; returns a line for
/// each agreement offered or decided. The state it writes is what does each
/// only once, so a payer who later forgets what put an agreement on offer
/// withdraws nothing.
pub fn tick(world: &mut World) -> Vec<String> {
    let offered: Vec<usize> = (0..world.agreements.len())
        .filter(|&index| {
            let agreement = &world.agreements[index];
            agreement.state == AgreementState::Unoffered
                && agreement
                    .offered_when
                    .iter()
                    .any(|fact| knowledge::holds(world, &agreement.payer, fact).is_some())
        })
        .collect();
    let mut lines: Vec<String> = offered
        .into_iter()
        .map(|index| {
            let agreement = &mut world.agreements[index];
            agreement.state = AgreementState::Offered;
            format!("[agreement] {} offered", agreement.id)
        })
        .collect();
    let Some(time) = world.current_time else {
        return lines;
    };
    let due: Vec<usize> = (0..world.agreements.len())
        .filter(|&index| {
            let agreement = &world.agreements[index];
            agreement.state == AgreementState::Accepted
                && match &agreement.carried {
                    Some(item) => !world
                        .things
                        .errands
                        .iter()
                        .any(|errand| errand.actor == agreement.payer && errand.item == *item),
                    None => agreement.due.is_some_and(|due| due <= time.game_days()),
                }
        })
        .collect();
    lines.extend(due.into_iter().map(|index| decide(world, index, time)));
    lines
}

fn decide(world: &mut World, index: usize, time: WorldTime) -> String {
    let agreement = &world.agreements[index];
    if let (Some(carry), Some(item)) = (&agreement.carry, &agreement.carried) {
        let (piece, thing) = (
            things::piece_name(world, carry),
            things::object_name(world, item),
        );
        if world.things.placed.get(item) != Some(carry) {
            let payer = agreement.payer.clone();
            let ended = format!("the {thing} did not reach {piece}");
            return broken(world, index, &payer, ended, time);
        }
        let agreement = &mut world.agreements[index];
        agreement.state = AgreementState::Kept;
        agreement.ended = Some(format!("carried to {piece}"));
        return format!("[agreement] {} kept", agreement.id);
    }
    let office = agreement.office.label();
    if let Some(why) = &agreement.breached {
        let payee = agreement.payee.clone();
        let ended = format!("{why} before {office}");
        return broken(world, index, &payee, ended, time);
    }
    if agreement.upfront {
        let agreement = &mut world.agreements[index];
        agreement.state = AgreementState::Kept;
        agreement.ended = Some(format!("paid when it was made, and kept until {office}"));
        return format!("[agreement] {} kept", agreement.id);
    }
    let agreement = agreement.clone();
    let paid = world.all_or_nothing(&[&agreement.payer, &agreement.payee], |world| {
        pay(world, index)
    });
    match paid {
        Ok(()) => format!("[agreement] {} kept", agreement.id),
        Err(error) => {
            let payer = agreement.payer.clone();
            world.agreements[index] = agreement;
            let ended = format!("the sparks were not there to pay at {office}");
            format!("{} ({error})", broken(world, index, &payer, ended, time))
        }
    }
}

/// Pay over everything `world.agreements[index]` has put by, and mark it kept.
/// The caller undoes it if it fails, so one stack that will not move fails the
/// whole payment.
fn pay(world: &mut World, index: usize) -> Result<(), InventoryError> {
    let agreement = &mut world.agreements[index];
    let office = agreement.office.label();
    agreement.state = AgreementState::Kept;
    agreement.ended = Some(format!("paid at {office}"));
    let reserved = std::mem::take(&mut agreement.reserved);
    let (id, payer, payee, purpose) = (
        agreement.id.clone(),
        agreement.payer.clone(),
        agreement.payee.clone(),
        agreement.purpose.clone(),
    );
    let owed = counted(agreement.sparks as usize, "spark");
    transfer(world, &id, &payer, &payee, &reserved)?;
    let to = identify_ids(world, &payer, &payee);
    let from = cap_first(&identify_ids(world, &payee, &payer));
    notify(
        world,
        &payer,
        format!("you pay {to} {owed} at {office}, as you agreed, for {purpose}"),
    );
    notify(
        world,
        &payee,
        format!("{from} pays you {owed} at {office}, as agreed, for {purpose}"),
    );
    Ok(())
}

/// Move `stacks`, so much of each of the payer's, to the payee of the
/// agreement `id`. The caller undoes it if it fails.
fn transfer(
    world: &mut World,
    id: &str,
    payer: &ActorId,
    payee: &ActorId,
    stacks: &[(ItemId, u32)],
) -> Result<(), InventoryError> {
    for (n, (stack, quantity)) in stacks.iter().enumerate() {
        let operation = format!("agreement:{id}:{n}");
        world.transfer_item_quantity(payer, payee, stack, *quantity, &operation)?;
    }
    world.touch_public_state();
    Ok(())
}

/// Mark `world.agreements[index]` broken by `breaker`, `ended` saying how.
/// What was put by is free again, and the wronged party is told. Where the
/// agreement says what they will say of it, their word goes round the ward as
/// a notice against the breaker instead: by name if the wronged party knows
/// them, as "a stranger" if not. Returns the line to log.
fn broken(
    world: &mut World,
    index: usize,
    breaker: &ActorId,
    ended: String,
    time: WorldTime,
) -> String {
    let agreement = &mut world.agreements[index];
    agreement.state = AgreementState::Broken;
    agreement.reserved.clear();
    agreement.ended = Some(ended.clone());
    let wronged = if *breaker == agreement.payer {
        agreement.payee.clone()
    } else {
        agreement.payer.clone()
    };
    let (id, terms) = (agreement.id.clone(), agreement.terms.clone());
    let Some(deed) = agreement.if_broken.clone() else {
        let who = cap_first(&identify_ids(world, &wronged, breaker));
        notify(
            world,
            &wronged,
            format!("{who} broke the agreement with you: {terms}; {ended}"),
        );
        return format!("[agreement] {id} broken: {ended}");
    };
    let about = match (
        world.characters.get(&wronged),
        world.characters.get(breaker),
    ) {
        (Some(them), Some(it)) if them.knows().contains(breaker) => it.name().to_string(),
        _ => "a stranger".to_string(),
    };
    let since = format!("{}'s {}", time.weekday.label(), time.office.label());
    let raised = world.notices.raise(
        about,
        deed,
        None,
        Some(since),
        Some(time.game_days()),
        wronged.clone(),
        Some(breaker.clone()),
        Some(wronged),
        None,
    );
    let Some(notice_id) = raised else {
        return format!(
            "[agreement] {id} broken: {ended}; the ward carries as many warrants as it can hold"
        );
    };
    let line = world.notices.get(notice_id).expect("just raised").line();
    for carrier in carrier_ids(world, notice_id, breaker) {
        world
            .characters
            .get_mut(&carrier)
            .expect("carriers come from the world")
            .notify_percept(format!("word in the ward: {line}"));
    }
    format!("[agreement] {id} broken: {ended}")
}
