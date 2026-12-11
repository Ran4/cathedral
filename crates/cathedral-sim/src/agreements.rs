//! Agreements (`M7_orders_enforcement_agreements.md`): one person pays
//! another so many sparks when an office next rings, for something said in
//! words. A case pack offers them ([`crate::inquiry::install`]).
//!
//! The player takes one up with its other party in earshot ([`accept`]). From
//! then on the payer's sparks are put by, a commitment like an offer
//! ([`World::agreed_quantity`]), so no purchase, offer, fee or second
//! agreement can spend them. When the office rings it is decided once
//! ([`tick`]). Kept, the put-by sparks are paid over. Broken, they are free
//! again, and the wronged party's word of it goes round the ward as a notice
//! against the one who broke it, in the words the agreement gave.
//!
//! An agreement may withhold a matter under inquiry: the payee is to lodge
//! nothing more with it before the office rings, and lodging anyway breaks it.

use serde::{Deserialize, Serialize};

use crate::{
    clock::{Office, WorldTime},
    error::{ActionError, ActionErrorCode},
    ids::{ActorId, ItemId},
    inquiry::counted,
    inventory::InventoryError,
    knowledge,
    notices::carrier_ids,
    perception::{cap_first, identify, identify_ids},
    world::World,
};

/// Where an agreement stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgreementState {
    /// Offered, and nobody has taken it up.
    Offered,
    /// Taken up: the payer's sparks are put by until it falls due.
    Accepted,
    /// Paid when it fell due.
    Kept,
    /// Broken by one party; the other's word of it is going round.
    Broken,
}

/// One agreement. Everything down to `if_broken` is the pack's; the rest is
/// what play has done with it.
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
    /// It falls due at the first ringing of this office after it is taken up.
    pub office: Office,
    /// The inquiry the payee is to lodge nothing more with until then.
    pub withhold: Option<String>,
    /// What the wronged party says the one who broke it did.
    pub if_broken: String,
    pub state: AgreementState,
    /// Game days at which it falls due, once taken up.
    pub due: Option<f64>,
    /// The payer's stacks, and how much of each is put by, while accepted.
    pub reserved: Vec<(ItemId, u32)>,
    /// How many accounts the withheld inquiry held when it was taken up.
    pub lodged: usize,
    /// How it ended, in a few words.
    pub ended: Option<String>,
}

/// The player takes up the agreement `id` with its other party, who must be
/// in earshot. The payer's sparks are put by from this moment, and it falls
/// due at the next ringing of its office. A refusal says why and leaves the
/// world as it was.
pub fn accept(world: &mut World, id: &str) -> Result<String, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let Some(index) = world.agreements.iter().position(|agreement| agreement.id == id) else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there is no such agreement".into(),
        );
    };
    let agreement = &world.agreements[index];
    if agreement.state != AgreementState::Offered {
        return refuse(
            ActionErrorCode::InvalidAction,
            "that agreement has already been made".into(),
        );
    }
    let Some(player) = world.player_id().cloned() else {
        return refuse(
            ActionErrorCode::UnknownActor,
            "there is nobody to take it up".into(),
        );
    };
    let other = if agreement.payer == player {
        agreement.payee.clone()
    } else if agreement.payee == player {
        agreement.payer.clone()
    } else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "that agreement is not yours to make".into(),
        );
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
    let (payer, office, terms) = (
        agreement.payer.clone(),
        agreement.office,
        agreement.terms.clone(),
    );
    let owed = counted(agreement.sparks as usize, "spark");
    if world.spendable_sparks(&payer) < agreement.sparks {
        let who = if payer == player {
            "you have".to_string()
        } else {
            format!("{name} has")
        };
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{who} not got {owed} to put by"),
        );
    }
    let lodged = agreement
        .withhold
        .as_ref()
        .and_then(|matter| world.inquiries.iter().find(|inquiry| inquiry.id == *matter))
        .map_or(0, |inquiry| inquiry.lodged.len());
    let mut left = agreement.sparks;
    let mut reserved = Vec::new();
    for stack in world.spark_stacks(&payer) {
        let take = left.min(world.uncommitted_quantity(stack));
        if take > 0 {
            reserved.push((stack.clone(), take));
            left -= take;
        }
    }

    let agreement = &mut world.agreements[index];
    agreement.state = AgreementState::Accepted;
    agreement.due = Some(time.next_ringing(office));
    agreement.reserved = reserved;
    agreement.lodged = lodged;
    let who = cap_first(&identify_ids(world, &other, &player));
    let put_by = if other == payer {
        format!("you have {owed} put by for it")
    } else {
        format!("they have {owed} put by for you")
    };
    world
        .characters
        .get_mut(&other)
        .expect("the other party was found above")
        .notify_percept(format!(
            "{who} agrees with you: {terms}; {put_by} until {}",
            office.label()
        ));
    Ok(format!("{name} agrees; {owed} put by until {}", office.label()))
}

/// Decide each accepted agreement whose office has rung. It is broken by its
/// payee if the withheld matter has had anything lodged with it since it was
/// taken up; otherwise it is kept, everything put by paid over together, or
/// broken by its payer if that cannot be done. Called on every poll; returns
/// a line for each agreement decided. The state it writes is what decides
/// each only once.
pub fn tick(world: &mut World) -> Vec<String> {
    let Some(time) = world.current_time else {
        return Vec::new();
    };
    let due: Vec<usize> = (0..world.agreements.len())
        .filter(|&index| {
            let agreement = &world.agreements[index];
            agreement.state == AgreementState::Accepted
                && agreement.due.is_some_and(|due| due <= time.game_days())
        })
        .collect();
    due.into_iter()
        .map(|index| decide(world, index, time))
        .collect()
}

fn decide(world: &mut World, index: usize, time: WorldTime) -> String {
    let agreement = &world.agreements[index];
    let office = agreement.office.label();
    let lodged_since = agreement
        .withhold
        .as_ref()
        .and_then(|matter| world.inquiries.iter().find(|inquiry| inquiry.id == *matter))
        .is_some_and(|inquiry| inquiry.lodged.len() > agreement.lodged);
    if lodged_since {
        let payee = agreement.payee.clone();
        let ended = format!("the withheld matter was lodged before {office}");
        return broken(world, index, &payee, ended, time);
    }
    let mut staged = world.clone();
    match pay(&mut staged, index) {
        Ok(()) => {
            *world = staged;
            format!("[agreement] {} kept", world.agreements[index].id)
        }
        Err(error) => {
            let payer = agreement.payer.clone();
            let ended = format!("the sparks were not there to pay at {office}");
            format!("{} ({error})", broken(world, index, &payer, ended, time))
        }
    }
}

/// Pay over everything `world.agreements[index]` has put by, and mark it kept.
/// The caller stages it on a clone, so one stack that will not move fails the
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
    for (n, (stack, quantity)) in reserved.iter().enumerate() {
        world.transfer_item_quantity(
            &payer,
            &payee,
            stack,
            *quantity,
            &format!("agreement:{id}:{n}"),
        )?;
    }
    world.touch_public_state();
    let to = identify_ids(world, &payer, &payee);
    let from = cap_first(&identify_ids(world, &payee, &payer));
    world
        .characters
        .get_mut(&payer)
        .expect("the payer paid")
        .notify_percept(format!(
            "you pay {to} {owed} at {office}, as you agreed, for {purpose}"
        ));
    world
        .characters
        .get_mut(&payee)
        .expect("the payee was paid")
        .notify_percept(format!(
            "{from} pays you {owed} at {office}, as agreed, for {purpose}"
        ));
    Ok(())
}

/// Mark `world.agreements[index]` broken by `breaker`, `ended` saying how.
/// What was put by is free again, and the other party's word of it goes round
/// the ward as a notice against the breaker: by name if the wronged party
/// knows them, as "a stranger" if not. Returns the line to log.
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
    let (id, deed) = (agreement.id.clone(), agreement.if_broken.clone());
    let about = match (world.characters.get(&wronged), world.characters.get(breaker)) {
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
