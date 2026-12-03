//! Things in places (M6): what lies in the rooms layer's furniture, whose each
//! piece is, who has its owner's leave to search it, and who is to move what
//! at which office.
//!
//! An item is in exactly one place: one character's hands (`Character.holds`,
//! a pocket being a reservation on them) or a piece of furniture
//! ([`Things::placed`]). Hands move it between the two with [`take`] and
//! [`put`], and each asks [`may_open`] again as it commits, so leave that has
//! run out, a step away or a key handed over refuses the act itself. Where a
//! piece stands is geometry ([`crate::rooms::Furniture`]); everything here is
//! saved.
//!
//! An [`Errand`] is walked by the round's ladder, which sends its actor to
//! the piece it wants and calls [`errand_act`] there. Whether they are
//! carrying is read off their hands, and where the item goes off what they
//! know, at every step, so neither is ever stored.
//!
//! An [`Examination`] is two things the player carries set side by side by
//! somebody who knows a [`Method`] for them, over game time. Done, it gives
//! the player the examiner's account of what they found; broken off, nothing.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    HEARING_RADIUS_M,
    actions::{counted_noun, inventory_action_error, within_hands_reach},
    clock::WorldTime,
    error::{ActionError, ActionErrorCode},
    event::DomainEvent,
    ids::{ActorId, FactId, ItemId},
    item::ItemKind,
    knowledge::{self, FactSource, GarbleMask, Topic},
    perception::{cap_first, identify},
    rooms::{Furniture, Rooms, no_key_reason},
    world::World,
};

/// What lies where, whose each piece is, and who may search it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Things {
    /// Each item lying in furniture, and the id of the piece it lies in.
    pub placed: BTreeMap<ItemId, String>,
    /// The owned pieces, by furniture id. Anybody may open an unowned one.
    pub owners: BTreeMap<String, Owned>,
    /// The words of the documents among the items, wherever they are.
    pub texts: BTreeMap<ItemId, Text>,
    /// The leave owners have given. Asking again replaces a person's leave
    /// for a piece; leave that has run out is kept until then, so a refusal
    /// can say when it ran out.
    pub grants: Vec<Grant>,
    /// The errands not yet done, at most one a person. Each leaves when its
    /// last move is made, when a move fails, or when its office ends.
    pub errands: Vec<Errand>,
    /// The ways people here compare things, as a case pack taught them.
    pub methods: Vec<Method>,
    /// The comparisons the player has asked for, at most one an examiner:
    /// the one under way, or the last one ended until another replaces it.
    pub examinations: Vec<Examination>,
}

/// How `examiner` compares two things: set side by side for `minutes` game
/// minutes, things of the two `kinds` show them the fact `fact`, in the words
/// `said`. Nobody holds that fact until a comparison is done.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Method {
    pub examiner: ActorId,
    pub kinds: [ItemKind; 2],
    pub minutes: f64,
    pub fact: FactId,
    pub said: String,
}

/// One comparison the player asked for: `examiner` at work on `objects`, two
/// things in the player's hands, by `Things::methods[method]`, due at `due`
/// in game days. `end` is set once, and that is the whole of the once-only
/// guard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Examination {
    pub examiner: ActorId,
    pub method: usize,
    pub objects: [ItemId; 2],
    pub due: f64,
    pub end: Option<End>,
}

/// How a comparison ended: held, with its finding on the player's record, or
/// broken off, with nothing, and why in the player's terms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum End {
    Held(WorldTime),
    BrokenOff { at: WorldTime, why: String },
}

/// `actor` is to carry `item` out of the piece `from` and put it in `to`
/// while the office it was set for lasts: live while `due <= now < ends`, in
/// game days.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Errand {
    pub actor: ActorId,
    pub item: ItemId,
    pub from: String,
    pub to: String,
    pub warned: Option<Warned>,
    pub due: f64,
    pub ends: f64,
}

/// What a warning does to an errand: once its actor holds `fact`, the item
/// goes in the piece `put_in` instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Warned {
    pub fact: FactId,
    pub put_in: String,
}

/// Whose a piece of furniture is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Owned {
    pub owner: ActorId,
    /// How many game hours the owner's leave to search it lasts, or `None`
    /// for an owner who will not have it searched.
    pub leave_hours: Option<f64>,
}

/// A document's words.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub title: String,
    pub body: String,
}

/// An owner's leave for `to` to search one piece; its issuer is the owner of
/// its scope. It never opens a lock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    pub to: ActorId,
    /// The furniture id it covers.
    pub scope: String,
    /// When it runs out, in game days.
    pub until: f64,
}

/// What the player's hand can do at a piece of furniture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FurnitureOp {
    Take(ItemId),
    Put(ItemId),
    AskLeave,
}

/// Whether `actor` may open `furniture` now, and the piece when they may. In
/// order: the piece exists; their hand reaches it; it is unowned, theirs, or
/// they hold its owner's live leave for it; and a key they hold fits its lock.
/// Every refusal names its reason.
pub fn may_open(world: &World, actor: &ActorId, furniture: &str) -> Result<Furniture, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let (rooms, piece) = find(world, furniture)?;
    let Some(character) = world.characters.get(actor) else {
        return refuse(
            ActionErrorCode::UnknownActor,
            format!("there is nobody with id {actor}"),
        );
    };
    let name = &piece.name;
    if !rooms.reaches(piece, character.position_m()) {
        return refuse(
            ActionErrorCode::OutOfRange,
            format!("{name} is out of reach"),
        );
    }
    if let Some(owned) = world.things.owners.get(furniture)
        && owned.owner != *actor
    {
        let now = world.current_time.map(|time| time.game_days());
        let live = |until: f64| now.is_some_and(|now| until > now);
        let theirs: Vec<&Grant> = world
            .things
            .grants
            .iter()
            .filter(|grant| grant.to == *actor)
            .collect();
        if !theirs
            .iter()
            .any(|grant| grant.scope == furniture && live(grant.until))
        {
            let elsewhere = theirs
                .iter()
                .filter(|grant| grant.scope != furniture && live(grant.until))
                .filter(|grant| {
                    world
                        .things
                        .owners
                        .get(&grant.scope)
                        .is_some_and(|other| other.owner == owned.owner)
                })
                .find_map(|grant| rooms.furniture(&grant.scope));
            let lapsed = theirs.iter().find(|grant| grant.scope == furniture);
            let reason = match (elsewhere, lapsed) {
                (Some(other), _) => format!("your leave covers {}, not {name}", other.name),
                (None, Some(lapsed)) => format!(
                    "your leave to search {name} ran out at {}",
                    clock_stamp(lapsed.until)
                ),
                (None, None) => {
                    let owner = world
                        .characters
                        .get(&owned.owner)
                        .map_or_else(|| "somebody".to_string(), |them| identify(character, them));
                    format!("{name} is {owner}'s; ask leave")
                }
            };
            return refuse(ActionErrorCode::NotOwner, reason);
        }
    }
    if let Some(pattern) = piece.lock.as_deref()
        && world.usable_key(actor, pattern).is_none()
    {
        return refuse(
            ActionErrorCode::InvalidAction,
            no_key_reason(world, actor, name, pattern),
        );
    }
    Ok(piece.clone())
}

/// `actor` takes `item` out of `furniture`, if they may open it now and it
/// still lies there.
pub fn take(
    world: &mut World,
    actor: &ActorId,
    furniture: &str,
    item: &ItemId,
) -> Result<String, ActionError> {
    let piece = may_open(world, actor, furniture)?;
    if world.things.placed.get(item).map(String::as_str) != Some(furniture) {
        return Err(ActionError::new(
            ActionErrorCode::UnknownItem,
            format!("it is not in {} any more", piece.name),
        ));
    }
    let stack = &world.items[item];
    let quantity = stack.quantity;
    let noun = counted_noun(world, stack, quantity);
    let text = format!("the {noun} from {}", piece.name);
    let held = world
        .take_out(actor, item)
        .map_err(inventory_action_error)?;
    Ok(moved(world, actor, "take", held, quantity, text))
}

/// `actor` puts the whole of `item`, from their hands, in `furniture`, if they
/// may open it now.
pub fn put(
    world: &mut World,
    actor: &ActorId,
    item: &ItemId,
    furniture: &str,
) -> Result<String, ActionError> {
    let piece = may_open(world, actor, furniture)?;
    world
        .put_in(actor, item, furniture)
        .map_err(inventory_action_error)?;
    let stack = &world.items[item];
    let quantity = stack.quantity;
    let noun = counted_noun(world, stack, quantity);
    let text = format!("the {noun} in {}", piece.name);
    Ok(moved(world, actor, "put", item.clone(), quantity, text))
}

/// A hand's move, once made: the snapshot is owed the change, everyone in
/// earshot gets the `take_thing` or `put_thing` event with `text` ("the deed
/// from the chest"), and an acting NPC remembers its own act. Mints nothing.
fn moved(
    world: &mut World,
    actor: &ActorId,
    verb: &str,
    item: ItemId,
    quantity: u32,
    text: String,
) -> String {
    world.touch_public_state();
    world.assert_invariants();
    let character = &world.characters[actor];
    let (at, who) = (character.position_m(), character.name().to_string());
    let recipients = world.characters_within(at, HEARING_RADIUS_M, Some(actor));
    let mut event = DomainEvent::world_event(
        format!("{verb}_thing"),
        actor.clone(),
        None,
        Some(item),
        quantity,
        at,
        recipients,
    );
    event.text = Some(text.clone());
    world.emit(event);
    world
        .characters
        .get_mut(actor)
        .expect("the actor was found above")
        .remember_percept(format!("You {verb} {text}."));
    format!("{who} {verb}s {text}")
}

/// The player asks the owner of `furniture` for leave to search it. The
/// owner's authored leave is the consent, given when the player asks (D04): it
/// lasts the owner's `leave_hours` from now and replaces any leave `actor`
/// had for that piece. The owner must be present and in earshot of them.
pub fn ask_leave(
    world: &mut World,
    actor: &ActorId,
    furniture: &str,
) -> Result<String, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let name = find(world, furniture)?.1.name.clone();
    let Some(owned) = world.things.owners.get(furniture).cloned() else {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("nobody owns {name}"),
        );
    };
    let (Some(asker), Some(them)) = (
        world.characters.get(actor),
        world.characters.get(&owned.owner),
    ) else {
        return refuse(
            ActionErrorCode::UnknownActor,
            "there is nobody to ask".into(),
        );
    };
    let owner = cap_first(&identify(asker, them));
    let asked_by = identify(them, asker);
    if knowledge::player_in_earshot(world, &owned.owner) != Some(actor) {
        return refuse(
            ActionErrorCode::OutOfRange,
            format!("{owner} is not here to ask"),
        );
    }
    let Some(hours) = owned.leave_hours else {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{owner} will not have {name} searched"),
        );
    };
    let Some(time) = world.current_time else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there is no clock to give leave by".into(),
        );
    };
    let until = time.game_days() + hours / 24.0;
    let stamp = clock_stamp(until);
    let grants = &mut world.things.grants;
    grants.retain(|grant| !(grant.to == *actor && grant.scope == furniture));
    grants.push(Grant {
        to: actor.clone(),
        scope: furniture.to_string(),
        until,
    });
    world
        .characters
        .get_mut(&owned.owner)
        .expect("the owner was found above")
        .notify_percept(format!(
            "{} asked you for leave to search {name}, and you gave it until {stamp}.",
            cap_first(&asked_by)
        ));
    Ok(format!(
        "{owner} gives you leave to search {name} until {stamp}"
    ))
}

/// The player asks `examiner` to compare two things they carry, by the first
/// of the examiner's methods whose two kinds match two different things the
/// player holds whole and free. The examiner must be within arm's reach and
/// standing: one on the move is refused, and from here the ladder holds them
/// where they stand ([`examining`]) until [`tick`] holds the comparison at its
/// due time or breaks it off.
pub fn examine(world: &mut World, examiner: &ActorId) -> Result<String, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let them = world
        .characters
        .get(examiner)
        .filter(|_| !world.is_player(examiner));
    let (Some(player), Some(them)) = (world.player_id(), them) else {
        return refuse(
            ActionErrorCode::UnknownTarget,
            "there is nobody by that id to ask".into(),
        );
    };
    let player = player.clone();
    let you = &world.characters[&player];
    let name = cap_first(&identify(you, them));
    let asked_by = cap_first(&identify(them, you));
    if !world.is_present(examiner)
        || !world.is_present(&player)
        || !within_hands_reach(world, you.position_m(), them.position_m())
    {
        return refuse(ActionErrorCode::OutOfRange, format!("{name} is out of reach"));
    }
    if them.is_walking() {
        return refuse(ActionErrorCode::InvalidAction, format!("{name} is on the move"));
    }
    if let Some(busy) = world
        .things
        .examinations
        .iter()
        .find(|examination| examination.examiner == *examiner && examination.end.is_none())
    {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{name} is already comparing {}", pair(world, &busy.objects)),
        );
    }
    let Some((method, objects)) = world
        .things
        .methods
        .iter()
        .enumerate()
        .filter(|(_, method)| method.examiner == *examiner)
        .find_map(|(index, method)| Some((index, matching(world, &player, &method.kinds)?)))
    else {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{name} has nothing to compare in what you carry"),
        );
    };
    let Some(time) = world.current_time else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there is no clock to time it by".into(),
        );
    };
    let due = time.game_days() + world.things.methods[method].minutes / (24.0 * 60.0);
    let (compared, stamp) = (pair(world, &objects), clock_stamp(due));
    let examination = Examination {
        examiner: examiner.clone(),
        method,
        objects,
        due,
        end: None,
    };
    let examinations = &mut world.things.examinations;
    match examinations.iter_mut().find(|ended| ended.examiner == *examiner) {
        Some(ended) => *ended = examination,
        None => examinations.push(examination),
    }
    world
        .characters
        .get_mut(examiner)
        .expect("the examiner was found above")
        .notify_percept(format!(
            "{asked_by} asked you to compare {compared}, and you will be done at about {stamp}."
        ));
    Ok(format!(
        "{name} begins to compare {compared}; done at about {stamp}"
    ))
}

/// Whether `actor` is at work on a comparison, which holds them where they
/// stand.
pub(crate) fn examining(world: &World, actor: &ActorId) -> bool {
    world
        .things
        .examinations
        .iter()
        .any(|examination| examination.examiner == *actor && examination.end.is_none())
}

/// Two different things `holder` holds whole and free, of `kinds` in order.
fn matching(world: &World, holder: &ActorId, kinds: &[ItemKind; 2]) -> Option<[ItemId; 2]> {
    let holds = world.characters.get(holder)?.holds();
    let of_kind = |id: &ItemId, kind: &ItemKind| {
        world.items.get(id).is_some_and(|item| item.kind == *kind) && in_hand(world, holder, id)
    };
    let first = holds.iter().find(|id| of_kind(*id, &kinds[0]))?;
    let second = holds
        .iter()
        .find(|id| *id != first && of_kind(*id, &kinds[1]))?;
    Some([first.clone(), second.clone()])
}

/// Whether `holder` holds the whole of `item` with none of it pocketed,
/// offered or set aside, as a comparison needs it.
fn in_hand(world: &World, holder: &ActorId, item: &ItemId) -> bool {
    world
        .characters
        .get(holder)
        .is_some_and(|character| character.holds().contains(item))
        && world
            .items
            .get(item)
            .is_some_and(|stack| world.uncommitted_quantity(item) == stack.quantity)
}

/// "the letter to the hall and the deed of the yard".
fn pair(world: &World, objects: &[ItemId; 2]) -> String {
    let [a, b] = objects.each_ref().map(|item| object_name(world, item));
    format!("the {a} and the {b}")
}

/// What a compared thing is called, or "something" once it is gone.
pub(crate) fn object_name(world: &World, item: &ItemId) -> String {
    world.items.get(item).map_or_else(
        || "something".to_string(),
        |stack| world.item_catalog.display_name(stack),
    )
}

/// `actor`'s errand, if it is live at `now`, in game days.
pub(crate) fn errand_live<'w>(
    world: &'w World,
    actor: &ActorId,
    now: f64,
) -> Option<&'w Errand> {
    world
        .things
        .errands
        .iter()
        .find(|errand| errand.actor == *actor && errand.due <= now && now < errand.ends)
}

/// The piece an errand's actor is making for: the item's destination while
/// they hold it, and the piece it lies in until then.
pub(crate) fn errand_target<'e>(world: &World, errand: &'e Errand) -> &'e str {
    let carrying = world
        .characters
        .get(&errand.actor)
        .is_some_and(|character| character.holds().contains(&errand.item));
    if carrying {
        destination(world, errand)
    } else {
        &errand.from
    }
}

/// Where an errand puts its item: `to`, or the warning's piece once the actor
/// holds the warning. A warning only written in the player's notes is held
/// by nobody else, so it changes nothing.
fn destination<'e>(world: &World, errand: &'e Errand) -> &'e str {
    match &errand.warned {
        Some(warned) if knowledge::holds(world, &errand.actor, &warned.fact).is_some() => {
            &warned.put_in
        }
        _ => &errand.to,
    }
}

/// `actor`'s next move on their errand, made where the ladder stood them: take
/// the item out of `from` while it lies there, or put it in its destination,
/// which ends the errand. An item that is neither, or a move refused, ends it
/// too, and the actor remembers why. A move is its own world event, so
/// nothing is returned to log.
pub(crate) fn errand_act(world: &mut World, actor: &ActorId) {
    let Some(index) = world
        .things
        .errands
        .iter()
        .position(|errand| errand.actor == *actor)
    else {
        return;
    };
    let errand = world.things.errands[index].clone();
    let thing = errand_thing(world, &errand.item);
    let from = piece_name(world, &errand.from);
    let held = world
        .characters
        .get(actor)
        .is_some_and(|character| character.holds().contains(&errand.item));
    let gave_up = if held {
        let to = destination(world, &errand).to_string();
        let name = piece_name(world, &to);
        put(world, actor, &errand.item, &to)
            .err()
            .map(|refusal| format!("You meant to put {thing} in {name}, but {}.", refusal.message))
    } else if world.things.placed.get(&errand.item) == Some(&errand.from) {
        match take(world, actor, &errand.from, &errand.item) {
            Ok(_) => return,
            Err(refusal) => Some(format!(
                "You went to {from} for {thing}, but {}.",
                refusal.message
            )),
        }
    } else {
        Some(format!("You went to {from} for {thing}, and it was not there."))
    };
    world.things.errands.remove(index);
    if let Some(reason) = gave_up
        && let Some(character) = world.characters.get_mut(actor)
    {
        character.remember_percept(reason);
    }
}

/// End every errand whose office is over, and hold or break off every
/// comparison that is due or can go no further. Called on every poll; returns
/// a diagnostic line for each errand and comparison ended.
pub(crate) fn tick(world: &mut World) -> Vec<String> {
    let Some(time) = world.current_time else {
        return Vec::new();
    };
    let mut lines = lapse_errands(world, time.game_days());
    lines.extend(settle_examinations(world, time));
    lines
}

/// End every errand whose office is over at `now`: the item stays wherever
/// its last move left it, and the actor remembers the time going by.
fn lapse_errands(world: &mut World, now: f64) -> Vec<String> {
    if world.things.errands.is_empty() {
        return Vec::new();
    }
    let (over, live): (Vec<Errand>, Vec<Errand>) = std::mem::take(&mut world.things.errands)
        .into_iter()
        .partition(|errand| now >= errand.ends);
    world.things.errands = live;
    let mut lines = Vec::with_capacity(over.len());
    for errand in over {
        let thing = errand_thing(world, &errand.item);
        let to = piece_name(world, destination(world, &errand));
        if let Some(character) = world.characters.get_mut(&errand.actor) {
            character.remember_percept(format!("You did not get {thing} into {to} in time."));
        }
        lines.push(format!(
            "[things] {}'s errand lapsed unfinished at {}",
            errand.actor,
            clock_stamp(errand.ends)
        ));
    }
    lines
}

/// End each comparison under way that can go no further, giving nothing, and
/// hold each one still whole at its due time.
fn settle_examinations(world: &mut World, time: WorldTime) -> Vec<String> {
    let mut lines = Vec::new();
    for index in 0..world.things.examinations.len() {
        if world.things.examinations[index].end.is_some() {
            continue;
        }
        let examination = world.things.examinations[index].clone();
        let end = match broken_off(world, &examination) {
            Some(why) => End::BrokenOff { at: time, why },
            None if time.game_days() >= examination.due => match hold(world, &examination, time) {
                Ok(()) => End::Held(time),
                Err(why) => End::BrokenOff { at: time, why },
            },
            None => continue,
        };
        let (examiner, stamp) = (&examination.examiner, clock_stamp(time.game_days()));
        lines.push(match &end {
            End::Held(_) => format!("[things] {examiner}'s comparison was held at {stamp}"),
            End::BrokenOff { why, .. } => {
                format!("[things] {examiner}'s comparison was broken off at {stamp}: {why}")
            }
        });
        world.things.examinations[index].end = Some(end);
    }
    lines
}

/// Why a comparison under way can go no further, if it cannot: either person
/// is gone, their hands no longer meet, or either thing is no longer whole
/// and free in the player's hands. In the player's terms, naming nobody.
fn broken_off(world: &World, examination: &Examination) -> Option<String> {
    if !world.is_present(&examination.examiner) {
        return Some("the examiner left the city".to_string());
    }
    let Some(player) = world.player_id().filter(|player| world.is_present(player)) else {
        return Some("you left the city".to_string());
    };
    let (examiner, you) = (
        world.characters[&examination.examiner].position_m(),
        world.characters[player].position_m(),
    );
    if !within_hands_reach(world, examiner, you) {
        return Some("you went out of each other's reach".to_string());
    }
    examination
        .objects
        .iter()
        .find(|item| !in_hand(world, player, item))
        .map(|item| {
            format!(
                "the {} was no longer in your hands to compare",
                object_name(world, item)
            )
        })
}

/// Hold a comparison: its examiner comes to hold what they found, the
/// method's standing fact, installed seeded to them alone the first time
/// anybody finds it, and gives the player their account of it, as somebody
/// who saw it. The reason when either cannot be done.
fn hold(world: &mut World, examination: &Examination, time: WorldTime) -> Result<(), String> {
    let method = world.things.methods[examination.method].clone();
    let examiner = &examination.examiner;
    let key = match world.knowledge.key_of(&method.fact) {
        Some(key) => key,
        None => {
            let at = world.characters[examiner].position_m();
            knowledge::mint::install_fact(
                world,
                method.fact,
                Topic::Craft,
                method.said,
                BTreeMap::new(),
                Vec::new(),
                BTreeSet::from([examiner.clone()]),
                at,
                GarbleMask::NONE,
                false,
                FactSource::authored(),
                Some(time.game_days()),
            )
            .ok_or_else(|| "what was found could not be recorded".to_string())?
        }
    };
    knowledge::recount(world, examiner, key).map_err(str::to_string)?;
    Ok(())
}

/// "the packet sealed with a red cross", for an errand's memories.
fn errand_thing(world: &World, item: &ItemId) -> String {
    world.items.get(item).map_or_else(
        || "the thing".to_string(),
        |stack| format!("the {}", counted_noun(world, stack, stack.quantity)),
    )
}

/// "the shelf", or the id of a piece this world's rooms lack.
fn piece_name(world: &World, furniture: &str) -> String {
    find(world, furniture).map_or_else(|_| furniture.to_string(), |(_, piece)| piece.name.clone())
}

/// The rooms layer, and its piece of furniture with id `furniture`.
fn find<'w>(world: &'w World, furniture: &str) -> Result<(&'w Rooms, &'w Furniture), ActionError> {
    world
        .nav
        .as_deref()
        .map(|nav| nav.rooms())
        .and_then(|rooms| Some((rooms, rooms.furniture(furniture)?)))
        .ok_or_else(|| {
            ActionError::new(
                ActionErrorCode::UnknownTarget,
                format!("there is no furniture {furniture}"),
            )
        })
}

/// An instant in game days as the clock on the player's screen reads it:
/// "08:00 on day 3".
pub(crate) fn clock_stamp(game_days: f64) -> String {
    let minutes = (game_days * 24.0 * 60.0).round() as i64;
    let (day, minute) = (minutes.div_euclid(24 * 60), minutes.rem_euclid(24 * 60));
    format!("{:02}:{:02} on day {day}", minute / 60, minute % 60)
}
