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
//! An [`Examination`] is somebody who knows a [`Method`] showing the player
//! something, in one of two ways. A comparison sets two things side by side
//! over game time: two of given kinds the player carries, or the two named
//! things it is about, each in the player's hands or the examiner's. A walk is
//! a demonstration timed by the Tallage hoist ([`crate::hoist`]): the examiner
//! waits at its start for the load to leave the ground, walks through each of
//! its stops in turn and back, and must be home with [`hoist::SPARE_MINUTES`]
//! of the lift still to go, seen off and seen back by the player. Done, either
//! gives the player the examiner's account of what they found; broken off,
//! nothing.
//!
//! A [`Watch`] is the player keeping an errand's carrier in sight from the
//! take to the put, by the host's samples of what the player's eyes make of
//! them ([`sighted`]): begun by a take made in sight, held by the put, and
//! broken off by the first sample out of sight, behind a wall or of somebody
//! else, or by the thing leaving the carrier's hands. Held where the errand
//! meant the thing to go, it gives the player their own account of what they
//! saw, when the errand says what that is. No samples, no watch.
//!
//! A door may be owned too, and its owner's leave is leave to pass it, which
//! the player's hand on the door asks for ([`owner_consents`]). An owner may
//! withdraw the player's leave for good once they know a fact their row
//! names, and a door they own left open to a player they no longer let
//! through is shut ([`tick`]).
//!
//! A full finding whose matter names a search gives the player leave to make
//! it ([`leave_on_finding`]): derived from the finding, never stored. It
//! passes a piece's owner but opens no lock, and asked about the matter, the
//! owner hands over the key or the holder the thing ([`crate::inquiry::ask`]).
//! A thing with a keeper is theirs to have back: offered to them, it is taken
//! in code, and lying in a piece of theirs, it is taken out by nobody else.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    HEARING_RADIUS_M,
    actions::{self, counted_noun, inventory_action_error, within_hands_reach},
    character::Presence,
    clock::WorldTime,
    error::{ActionError, ActionErrorCode},
    event::DomainEvent,
    hoist,
    ids::{ActorId, FactId, ItemId},
    inquiry::{Inquiry, Scope},
    item::ItemKind,
    keepsakes::Spot,
    knowledge::{self, FactSource, GarbleMask, Topic},
    math::Vec3,
    perception::{cap_first, identify},
    rooms::{DoorState, Furniture, Rooms, no_key_reason},
    round,
    world::World,
};

/// How near a stop a walker must come for it to count as passed.
const STOP_PASSED_M: f64 = 1.0;
/// A walk sets off only in the first half clock minute of a lift, so one
/// asked while a load is already rising waits for the next.
const SET_OFF_MINUTES: f64 = 0.5;

/// What lies where, whose each piece is, and who may search it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Things {
    /// Each item lying in furniture, and the id of the piece it lies in.
    pub placed: BTreeMap<ItemId, String>,
    /// Where exactly those lie that the player has set down in their own room,
    /// on one of its flats ([`crate::keepsakes`]). The others lie out of sight
    /// in their furniture.
    pub spots: BTreeMap<ItemId, Spot>,
    /// The owned pieces and doors, by furniture or threshold id. Anybody may
    /// open an unowned one.
    pub owners: BTreeMap<String, Owned>,
    /// The words of the documents among the items, wherever they are.
    pub texts: BTreeMap<ItemId, Text>,
    /// The leave owners have given. Asking again replaces a person's leave
    /// for a piece or a door; leave that has run out is kept until then, so a
    /// refusal can say when it ran out. Withdrawn leave is never replaced.
    pub grants: Vec<Grant>,
    /// The errands not yet done, at most one a person. Each leaves when its
    /// last move is made, when a move fails, or when its office ends.
    pub errands: Vec<Errand>,
    /// The ways people here compare things or show how a walk goes, as a
    /// case pack taught them.
    pub methods: Vec<Method>,
    /// The examinations the player has asked for, at most one an examiner:
    /// the one under way, or the last one ended until another replaces it.
    pub examinations: Vec<Examination>,
    /// Whom each kept thing goes back to: an offer of it to its keeper is
    /// taken in code ([`tick`]), whoever holds it out.
    pub keepers: BTreeMap<ItemId, ActorId>,
    /// The host's last sample of the player's sight of the one it was told to
    /// watch ([`watch_target`]), and whom it was of. Forgotten whenever there
    /// is nobody to watch, so a stale sample never begins a watch.
    pub sight: Option<(ActorId, Sighting)>,
    /// The player's watch of an errand's carrier: the one under way, or the
    /// last one ended until another begins, at a take in sight or at the
    /// first sight of a carrier still at the piece with the thing they took
    /// from it ([`seen_at_the_take`]).
    pub watch: Option<Watch>,
}

/// What the player's eyes make of somebody, as the host's ray finds it: in
/// view, in view but for something solid in the way, or not in view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sighting {
    Seen,
    Walled,
    Away,
}

/// The player watching `actor` carry `item` taken out of the piece `from`,
/// since `began`: the take, made in their sight, or their first sight of the
/// carrier still at the piece with it. `to` is the piece it was put in, once
/// it was, and `end` is set once.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Watch {
    pub actor: ActorId,
    pub item: ItemId,
    pub from: String,
    pub to: Option<String>,
    pub began: WorldTime,
    pub end: Option<End>,
}

/// A way `examiner` examines: done, it shows them the fact `fact`, in the
/// words `said`. Nobody holds that fact until an examination by it is done.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Method {
    pub examiner: ActorId,
    pub how: How,
    pub fact: FactId,
    pub said: String,
}

/// What a [`Method`] has its examiner do.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum How {
    /// Set a thing of each of `kinds`, from the player's hands, side by side
    /// for `minutes` game minutes.
    Compare { kinds: [ItemKind; 2], minutes: f64 },
    /// Set `items` side by side for `minutes` game minutes, each from the
    /// player's hands or the examiner's own.
    CompareThese { items: [ItemId; 2], minutes: f64 },
    /// Walk `what`, "the upper way to the comparison room and back", while a
    /// load goes up the hoist: from the last of `stops`, through each of them
    /// in turn, the last again included.
    Walk { what: String, stops: Vec<Vec3> },
}

/// One examination the player asked for: `examiner` at work by
/// `Things::methods[method]`. `end` is set once, and that is the whole of the
/// once-only guard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Examination {
    pub examiner: ActorId,
    pub method: usize,
    pub run: Run,
    pub end: Option<End>,
}

/// How far an examination under way has got.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Run {
    /// Two things set side by side, due at `due` in game days.
    Compare { objects: [ItemId; 2], due: f64 },
    /// How many of the walk's stops are behind the walker, or `None` while
    /// they wait at its start for the load to leave the ground.
    Walk { passed: Option<usize> },
}

/// How an examination ended: held, with its finding on the player's record,
/// or broken off, with nothing, and why in the player's terms.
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
    pub watched: Option<Watched>,
    pub due: f64,
    pub ends: f64,
}

/// What the player saw, having watched an errand from its take to its put in
/// `to`: the standing fact `fact`, in the words `said`, about its actor. It is
/// installed seeded to the player alone the first time anybody sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Watched {
    pub fact: FactId,
    pub said: String,
}

/// What a warning does to an errand: once its actor holds `fact`, the item
/// goes in the piece `put_in` instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Warned {
    pub fact: FactId,
    pub put_in: String,
}

/// Whose a piece of furniture or a door is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Owned {
    pub owner: ActorId,
    /// How many game hours the owner's leave to search it, or pass it, lasts,
    /// or `None` for an owner who gives none.
    pub leave_hours: Option<f64>,
    /// Once the owner holds any of these, they withdraw the player's leave
    /// for good ([`tick`]).
    pub withdraw_when: Vec<FactId>,
}

/// A document's words.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub title: String,
    pub body: String,
}

/// An owner's leave for `to` to search one piece or pass one door; its issuer
/// is the owner of its scope. It never opens a lock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    pub to: ActorId,
    /// The furniture or threshold id it covers.
    pub scope: String,
    /// When it runs out, in game days.
    pub until: f64,
    /// Withdrawn by the owner at `until`, for good: never live again, and
    /// not replaced by asking.
    pub withdrawn: bool,
}

/// What the player's hand can do at a piece of furniture, or in a room of
/// their own.
#[derive(Debug, Clone, PartialEq)]
pub enum FurnitureOp {
    Take(ItemId),
    Put(ItemId),
    AskLeave,
    /// Set a thing down on a flat of the room, in sight.
    SetDown {
        item: ItemId,
        at: Vec3,
        yaw: f64,
        breadth: f64,
    },
    /// Take up what was set down.
    TakeUp(ItemId),
    /// Light a thing that was set down, or the candle on the wall for `None`,
    /// or put it out.
    Light(Option<ItemId>),
}

/// Whether `actor` may open `furniture` now, and the piece when they may. In
/// order: the piece exists; their hand reaches it; it is unowned, theirs, or
/// they hold its owner's live leave for it, or, for the player, leave on a
/// finding; and a key they hold fits its lock. Every refusal names its reason.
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
    owner_consents(world, actor, furniture, name, "search")?;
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

/// Whether the owner of `scope`, the piece of furniture or the door called
/// `name`, lets `actor` `verb` it now ("search", "pass"): nobody owns it, it
/// is theirs, or they hold its owner's live leave for it or, for the player,
/// leave on a finding. A refusal names its reason: leave withdrawn, leave on
/// the finding run out, leave that covers another of the owner's, leave run
/// out, or none ever asked for, with "ask leave" only of an owner who gives it.
pub(crate) fn owner_consents(
    world: &World,
    actor: &ActorId,
    scope: &str,
    name: &str,
    verb: &str,
) -> Result<(), ActionError> {
    let Some(owned) = world
        .things
        .owners
        .get(scope)
        .filter(|owned| owned.owner != *actor)
    else {
        return Ok(());
    };
    let Some(character) = world.characters.get(actor) else {
        return Err(ActionError::new(
            ActionErrorCode::UnknownActor,
            format!("there is nobody with id {actor}"),
        ));
    };
    let theirs: Vec<&Grant> = world
        .things
        .grants
        .iter()
        .filter(|grant| grant.to == *actor)
        .collect();
    let found = world
        .is_player(actor)
        .then(|| leave_on_finding(world, &Scope::Piece(scope.to_string())))
        .flatten();
    if theirs
        .iter()
        .any(|grant| grant.scope == scope && live_grant(world, grant))
        || found.is_some_and(|(_, found_live)| found_live)
    {
        return Ok(());
    }
    let owner = world
        .characters
        .get(&owned.owner)
        .map_or_else(|| "somebody".to_string(), |them| identify(character, them));
    let elsewhere = theirs
        .iter()
        .filter(|grant| grant.scope != scope && live_grant(world, grant))
        .filter(|grant| {
            world
                .things
                .owners
                .get(&grant.scope)
                .is_some_and(|other| other.owner == owned.owner)
        })
        .find_map(|grant| covered(world, &grant.scope).ok());
    let mine = theirs.iter().find(|grant| grant.scope == scope);
    let reason = match (mine.filter(|grant| grant.withdrawn), found, elsewhere, mine) {
        (Some(withdrawn), ..) => withdrawn_leave(&owner, verb, name, withdrawn.until),
        (None, Some((until, _)), _, _) => format!(
            "your leave on the finding to {verb} {name} ran out at {}",
            clock_stamp(until)
        ),
        (None, None, Some((other, _)), _) => format!("your leave covers {other}, not {name}"),
        (None, None, None, Some(lapsed)) => format!(
            "your leave to {verb} {name} ran out at {}",
            clock_stamp(lapsed.until)
        ),
        // Asking is no use with an owner who never gives leave.
        (None, None, None, None) if owned.leave_hours.is_none() => format!("{name} is {owner}'s"),
        (None, None, None, None) => format!("{name} is {owner}'s; ask leave"),
    };
    Err(ActionError::new(ActionErrorCode::NotOwner, reason))
}

/// Whether `grant` is leave now: not withdrawn, and not yet run out.
fn live_grant(world: &World, grant: &Grant) -> bool {
    !grant.withdrawn && live(world, grant.until)
}

/// Whether asking could give `actor` leave to `verb` `scope`, the piece of
/// furniture or the door called `name`, which [`owner_consents`] refuses
/// them now: its owner gives leave at all and has not withdrawn theirs for
/// good. The host's focus line offers H only then.
pub(crate) fn leave_to_ask(
    world: &World,
    actor: &ActorId,
    scope: &str,
    name: &str,
    verb: &str,
) -> bool {
    world
        .things
        .owners
        .get(scope)
        .is_some_and(|owned| owned.leave_hours.is_some())
        && owner_consents(world, actor, scope, name, verb).is_err()
        && withdrawn_grant(world, actor, scope).is_none()
}

/// The owner's withdrawal of `actor`'s leave for `scope`, a door or a piece
/// of furniture, if they have withdrawn it: for good, so asking is no use.
fn withdrawn_grant<'a>(
    world: &'a World,
    actor: &ActorId,
    scope: &str,
) -> Option<&'a Grant> {
    world
        .things
        .grants
        .iter()
        .find(|grant| grant.to == *actor && grant.scope == scope && grant.withdrawn)
}

/// "The keeper has withdrawn leave for you to pass the north gallery door,
/// since 21:00 on day 3", with `owner` as the one refused knows them.
fn withdrawn_leave(owner: &str, verb: &str, name: &str, since: f64) -> String {
    format!(
        "{} has withdrawn leave for you to {verb} {name}, since {}",
        cap_first(owner),
        clock_stamp(since)
    )
}

/// What `id`, a door or a piece of furniture, is called, and what its
/// owner's leave lets somebody do with it: pass it, or search it.
fn covered(world: &World, id: &str) -> Result<(String, &'static str), ActionError> {
    let door = world
        .nav
        .as_deref()
        .and_then(|nav| nav.rooms().thresholds.iter().find(|door| door.id == id));
    match door {
        Some(door) => Ok((door.name.clone(), "pass")),
        None => find(world, id).map(|(_, piece)| (piece.name.clone(), "search")),
    }
}

/// The player's leave on a finding to search `scope`: when it runs out in
/// game days, and whether it is live now; of several matters searching it,
/// the one that runs longest. Nothing stores it. It runs from the review that
/// found the matter, so a later full review dates it again, and a review that
/// finds the matter wanting ends it.
pub fn leave_on_finding(world: &World, scope: &Scope) -> Option<(f64, bool)> {
    let until = world
        .inquiries
        .iter()
        .filter(|inquiry| {
            inquiry
                .search
                .as_ref()
                .is_some_and(|search| search.scope == *scope)
        })
        .filter_map(leave_of)
        .max_by(f64::total_cmp)?;
    Some((until, live(world, until)))
}

/// Whether a leave running until `until`, in game days, is live now.
pub(crate) fn live(world: &World, until: f64) -> bool {
    world
        .current_time
        .is_some_and(|now| until > now.game_days())
}

/// When the leave `inquiry`'s finding gives the player runs out, in game
/// days, if the matter names a search and was found in full.
pub(crate) fn leave_of(inquiry: &Inquiry) -> Option<f64> {
    let search = inquiry.search.as_ref()?;
    let finding = inquiry
        .finding
        .as_ref()
        .filter(|finding| finding.missing.is_empty())?;
    Some(finding.held.game_days() + search.hours / 24.0)
}

/// `actor` takes `item` out of `furniture`, if they may open it now and it
/// still lies there. A thing whose keeper owns the piece it lies in is in
/// their keeping, and nobody else takes it out, whatever leave they have.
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
    if let Some(keeper) = world.things.keepers.get(item)
        && keeper != actor
        && world
            .things
            .owners
            .get(furniture)
            .is_some_and(|owned| owned.owner == *keeper)
    {
        let keeper = world.characters.get(keeper).map_or_else(
            || "somebody".to_string(),
            |them| identify(&world.characters[actor], them),
        );
        return Err(ActionError::new(
            ActionErrorCode::NotOwner,
            format!("the {noun} is in {keeper}'s keeping and stays in {}", piece.name),
        ));
    }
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
    world.assert_carried(&[actor]);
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

/// The player asks the owner of `scope`, a piece of furniture or a door, for
/// leave to search it or pass it. The owner's authored leave is the consent,
/// given when the player asks (D04): it lasts the owner's `leave_hours` from
/// now and replaces any leave `actor` had for it. The owner must be present
/// and in earshot of them, except to hear that they have withdrawn it or
/// never give it.
pub fn ask_leave(
    world: &mut World,
    actor: &ActorId,
    scope: &str,
) -> Result<String, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let (name, verb) = covered(world, scope)?;
    let Some(owned) = world.things.owners.get(scope).cloned() else {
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
    if let Some(withdrawn) = withdrawn_grant(world, actor, scope) {
        return refuse(
            ActionErrorCode::NotOwner,
            withdrawn_leave(&owner, verb, &name, withdrawn.until),
        );
    }
    let Some(hours) = owned.leave_hours else {
        let never = match verb {
            "search" => format!("{owner} will not have {name} searched"),
            _ => format!("{owner} will not let you {verb} {name}"),
        };
        return refuse(ActionErrorCode::InvalidAction, never);
    };
    if knowledge::player_in_earshot(world, &owned.owner) != Some(actor) {
        return refuse(
            ActionErrorCode::OutOfRange,
            format!("{owner} is not here to ask"),
        );
    }
    let Some(time) = world.current_time else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there is no clock to give leave by".into(),
        );
    };
    let until = time.game_days() + hours / 24.0;
    let stamp = clock_stamp(until);
    let grants = &mut world.things.grants;
    grants.retain(|grant| !(grant.to == *actor && grant.scope == scope));
    grants.push(Grant {
        to: actor.clone(),
        scope: scope.to_string(),
        until,
        withdrawn: false,
    });
    world
        .characters
        .get_mut(&owned.owner)
        .expect("the owner was found above")
        .notify_percept(format!(
            "{} asked you for leave to {verb} {name}, and you gave it until {stamp}.",
            cap_first(&asked_by)
        ));
    Ok(format!(
        "{owner} gives you leave to {verb} {name} until {stamp}"
    ))
}

/// The player asks `examiner` to compare two things or, failing that, to walk
/// the way they know while the hoist lifts. A comparison goes by the first of
/// the examiner's methods whose things are at hand: two different things of
/// its two kinds the player holds whole and free, or the two things it names,
/// each whole and free in the player's hands or the examiner's. A walk goes
/// by their walking method, asked while another lift leaves today and at the
/// walk's start. The examiner must be within arm's reach and standing: one on
/// the move is refused, and from here the ladder holds them where they stand
/// ([`examining`]) until [`tick`] holds the comparison at its due time, sets
/// the walk off, or breaks either off.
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
    let standing = them.position_m();
    if let Some(busy) = world
        .things
        .examinations
        .iter()
        .find(|examination| examination.examiner == *examiner && examination.end.is_none())
    {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{name} is already {}", doing(world, busy).0),
        );
    }
    let theirs: Vec<(usize, &Method)> = world
        .things
        .methods
        .iter()
        .enumerate()
        .filter(|(_, method)| method.examiner == *examiner)
        .collect();
    let compared = theirs.iter().find_map(|&(index, method)| match &method.how {
        How::Compare { kinds, minutes } => {
            Some((index, *minutes, matching(world, &player, kinds)?))
        }
        How::CompareThese { items, minutes } => items
            .iter()
            .all(|item| in_hand(world, &player, item) || in_hand(world, examiner, item))
            .then(|| (index, *minutes, items.clone())),
        How::Walk { .. } => None,
    });
    let walked = theirs.iter().find_map(|&(index, method)| match &method.how {
        How::Walk { what, stops } => Some((index, what.clone(), stops[stops.len() - 1])),
        How::Compare { .. } | How::CompareThese { .. } => None,
    });
    let clock = world.current_time;
    let no_clock = || {
        Err(ActionError::new(
            ActionErrorCode::InvalidAction,
            "there is no clock to time it by",
        ))
    };
    let (method, run, percept, answer) = if let Some((method, minutes, objects)) = compared {
        let Some(time) = clock else {
            return no_clock();
        };
        let due = time.game_days() + minutes / (24.0 * 60.0);
        let (compared, stamp) = (pair(world, &objects), clock_stamp(due));
        (
            method,
            Run::Compare { objects, due },
            format!(
                "{asked_by} asked you to compare {compared}, and you will be done at about \
                 {stamp}."
            ),
            format!("{name} begins to compare {compared}; done at about {stamp}"),
        )
    } else if let Some((method, what, start)) = walked {
        let Some(time) = clock else {
            return no_clock();
        };
        if !hoist::lifts_again(time.fraction) {
            let why = if time.fraction < 0.5 {
                "the hoist does not lift before 07:00"
            } else {
                "the hoist has made its last lift today"
            };
            return refuse(ActionErrorCode::InvalidAction, why.into());
        }
        if !at_start(world, standing, start) {
            return refuse(
                ActionErrorCode::OutOfRange,
                format!("{name} is not where {what} begins"),
            );
        }
        (
            method,
            Run::Walk { passed: None },
            format!(
                "{asked_by} asked you to walk {what} while the hoist lifts. You set off when \
                 the next load leaves the ground, and are to be back before it is up."
            ),
            format!("{name} will walk {what} when the hoist next lifts"),
        )
    } else {
        return refuse(
            ActionErrorCode::InvalidAction,
            format!("{name} has nothing to compare in what you carry"),
        );
    };
    let examination = Examination {
        examiner: examiner.clone(),
        method,
        run,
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
        .notify_percept(percept);
    Ok(answer)
}

/// What `examination` has its examiner doing, and once done what they did:
/// "comparing the letter to the hall and the deed of the yard" and "compared
/// …", or "walking the upper way to the comparison room and back" and
/// "walked …", which until the load leaves the ground is "waiting to walk
/// …".
pub(crate) fn doing(world: &World, examination: &Examination) -> (String, String) {
    match &examination.run {
        Run::Compare { objects, .. } => {
            let compared = pair(world, objects);
            (format!("comparing {compared}"), format!("compared {compared}"))
        }
        Run::Walk { passed } => {
            let (what, _) = walk_of(world, examination.method);
            let doing = match passed {
                None => format!("waiting to walk {what}"),
                Some(_) => format!("walking {what}"),
            };
            (doing, format!("walked {what}"))
        }
    }
}

/// When an examination under way will be done, as the player's record says
/// it: "done at about 15:04 on day 1", or, for a walk, whether the load it
/// waits for has left the ground.
pub(crate) fn until(examination: &Examination) -> String {
    match examination.run {
        Run::Compare { due, .. } => format!("done at about {}", clock_stamp(due)),
        Run::Walk { passed: None } => "they start when the hoist next lifts".to_string(),
        Run::Walk { passed: Some(_) } => "the load is going up".to_string(),
    }
}

/// The walk `Things::methods[method]` teaches: what it is called, and its
/// stops. Only a walking method ever starts a [`Run::Walk`].
fn walk_of(world: &World, method: usize) -> (&str, &[Vec3]) {
    match &world.things.methods[method].how {
        How::Walk { what, stops } => (what, stops),
        How::Compare { .. } | How::CompareThese { .. } => {
            unreachable!("a walk runs only by a walking method")
        }
    }
}

/// Whether `actor` is at an examination, which holds them where they stand;
/// a walker under way is left to their walk by the ladder, which never
/// re-decides somebody walking at rest.
pub(crate) fn examining(world: &World, actor: &ActorId) -> bool {
    world
        .things
        .examinations
        .iter()
        .any(|examination| examination.examiner == *actor && examination.end.is_none())
}

/// Whether `actor` is on the way round a walk, set off and not yet ended:
/// their feet are the walk's, and only [`tick`] ends it.
pub(crate) fn walking(world: &World, actor: &ActorId) -> bool {
    world.things.examinations.iter().any(|examination| {
        examination.examiner == *actor
            && examination.end.is_none()
            && matches!(examination.run, Run::Walk { passed: Some(_) })
    })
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
/// offered or set aside, as a comparison needs it and a hand gives it.
pub(crate) fn in_hand(world: &World, holder: &ActorId, item: &ItemId) -> bool {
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

/// Whether `actor` is carrying their errand's thing to `furniture`. Their key
/// to it stays in their hands until it is put there, so a carry begun is
/// never left with the thing in their hands for want of it.
pub(crate) fn carrying_to(world: &World, actor: &ActorId, furniture: &str) -> bool {
    world.things.errands.iter().any(|errand| {
        errand.actor == *actor
            && destination(world, errand) == furniture
            && world
                .characters
                .get(actor)
                .is_some_and(|character| character.holds().contains(&errand.item))
    })
}

/// `actor`'s next move on their errand, made where the ladder stood them: take
/// the item out of `from` while it lies there, or put it in its destination,
/// which ends the errand. An item that is neither, or a move refused, ends it
/// too, and the actor remembers why; so does a take whose destination locks
/// against every key they hold, which would leave the item in their hands.
/// A take the player sees begins their watch of it, and the put holds it
/// ([`watch_put`]). A move is its own world event, so nothing is returned to
/// log.
pub fn errand_act(world: &mut World, actor: &ActorId) {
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
        match put(world, actor, &errand.item, &to) {
            Ok(_) => {
                watch_put(world, &errand, &to);
                None
            }
            Err(refusal) => Some(format!(
                "You meant to put {thing} in {name}, but {}.",
                refusal.message
            )),
        }
    } else if world.things.placed.get(&errand.item) == Some(&errand.from) {
        let to = destination(world, &errand).to_string();
        let locked = find(world, &to)
            .ok()
            .and_then(|(_, piece)| piece.lock.clone())
            .filter(|pattern| world.usable_key(actor, pattern).is_none());
        match locked {
            Some(pattern) => Some(format!(
                "You went to {from} for {thing}, but {}.",
                no_key_reason(world, actor, &piece_name(world, &to), &pattern)
            )),
            None => match take(world, actor, &errand.from, &errand.item) {
                Ok(_) => {
                    watch_take(world, &errand);
                    return;
                }
                Err(refusal) => Some(format!(
                    "You went to {from} for {thing}, but {}.",
                    refusal.message
                )),
            },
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

/// The host's sample of what the player's eyes make of `actor`, the one it
/// was told to watch, at command time: kept, and a watch under way of anybody
/// else, or of them out of sight, is broken off at once, in what the player
/// saw. Returns the line for a watch broken off.
pub fn sighted(world: &mut World, actor: &ActorId, sighting: Sighting) -> Option<String> {
    world.things.sight = Some((actor.clone(), sighting));
    let time = world.current_time?;
    if sighting == Sighting::Seen {
        seen_at_the_take(world, actor);
    }
    let watch = world.things.watch.as_ref().filter(|watch| watch.end.is_none())?;
    if watch.actor == *actor && sighting == Sighting::Seen {
        return None;
    }
    let who = watched_name(world, &watch.actor);
    let unverified = format!(
        "the {} was out of sight through that interval, so its identity is unverified",
        object_name(world, &watch.item)
    );
    let why = if watch.actor == *actor && sighting == Sighting::Walled {
        format!("{} passed behind a wall; {unverified}", cap_first(&who))
    } else {
        format!("you lost sight of {who}; {unverified}")
    };
    Some(break_watch(world, time, why))
}

/// Whom the host is to sample the player's sight of: the carrier of the
/// watch under way, or else, of everyone in the city on a live errand, the
/// one nearest the player.
pub fn watch_target(world: &World) -> Option<ActorId> {
    if let Some(watch) = world.things.watch.as_ref().filter(|watch| watch.end.is_none()) {
        return Some(watch.actor.clone());
    }
    let now = world.current_time?.game_days();
    let you = world.characters.get(world.player_id()?)?.position_m();
    world
        .things
        .errands
        .iter()
        .filter(|errand| errand.due <= now && now < errand.ends && world.is_present(&errand.actor))
        .filter_map(|errand| {
            let at = world.characters.get(&errand.actor)?.position_m();
            Some((at.distance(you), &errand.actor))
        })
        .min_by(|(near, _), (far, _)| near.total_cmp(far))
        .map(|(_, actor)| actor.clone())
}

/// A take in the player's sight, by the last sample, begins their watch of
/// what was taken.
fn watch_take(world: &mut World, errand: &Errand) {
    if world.things.sight == Some((errand.actor.clone(), Sighting::Seen)) {
        begin_watch(world, errand);
    }
}

/// The host samples where a carrier's body is shown, which reaches the piece
/// they fetch from a poll or more after the take it made there. So the
/// player's first sight of `actor` still within reach of that piece, with the
/// thing they took from it in their hands, begins the watch as a take in
/// sight would. A carrier seen only once they have left the piece, or seen
/// again after a watch of the thing was broken off, begins nothing; nor does
/// a favour's carrier, who took nothing from where they put it.
fn seen_at_the_take(world: &mut World, actor: &ActorId) {
    let Some(errand) = world.things.errands.iter().find(|errand| {
        errand.actor == *actor && errand.from != errand.to && in_hand(world, actor, &errand.item)
    }) else {
        return;
    };
    let watched = world.things.watch.as_ref().is_some_and(|watch| {
        watch.end.is_none() || (watch.actor == *actor && watch.item == errand.item)
    });
    let still_there = world.characters.get(actor).is_some_and(|body| {
        let at = body.position_m();
        find(world, &errand.from).is_ok_and(|(rooms, piece)| rooms.reaches(piece, at))
    });
    if !watched && still_there {
        let errand = errand.clone();
        begin_watch(world, &errand);
    }
}

/// Begin the player's watch of `errand`'s carrier and thing, from now.
fn begin_watch(world: &mut World, errand: &Errand) {
    let Some(time) = world.current_time else {
        return;
    };
    world.things.watch = Some(Watch {
        actor: errand.actor.clone(),
        item: errand.item.clone(),
        from: errand.from.clone(),
        to: None,
        began: time,
        end: None,
    });
}

/// The put of a thing watched since its take holds the watch, with where it
/// went. Put where the errand meant it to go, rather than where a warning
/// sent it, what the errand says the player saw is installed, seeded to the
/// player alone, and is their own account on their record.
fn watch_put(world: &mut World, errand: &Errand, to: &str) {
    let Some(time) = world.current_time else {
        return;
    };
    let Some(watch) = world.things.watch.as_mut().filter(|watch| {
        watch.end.is_none() && watch.actor == errand.actor && watch.item == errand.item
    }) else {
        return;
    };
    watch.to = Some(to.to_string());
    watch.end = Some(End::Held(time));
    let (Some(watched), Some(player)) = (
        errand.watched.as_ref().filter(|_| to == errand.to),
        world.player_id().cloned(),
    ) else {
        return;
    };
    // The errand is gone once put, and no other errand or fact may take its
    // fact's id, so this installs it the one time anybody sees it.
    let at = world.characters[&errand.actor].position_m();
    let key = knowledge::mint::install_fact(
        world,
        watched.fact.clone(),
        Topic::Law,
        watched.said.clone(),
        BTreeMap::new(),
        vec![errand.actor.clone()],
        BTreeSet::from([player.clone()]),
        at,
        GarbleMask::NONE,
        false,
        FactSource::authored(),
        Some(time.game_days()),
    );
    if let Some(key) = key {
        // Never refused: the player holds what was just installed seeded to
        // them, and nobody has recounted it before.
        let _ = knowledge::recount(world, &player, key);
    }
}

/// Break off the watch under way once its thing has left its carrier's whole
/// hands or its errand is over with no put, and forget the last sample once
/// there is nobody to watch. Returns the line for a watch broken off.
fn lose_watch(world: &mut World, time: WorldTime) -> Option<String> {
    let lost = world
        .things
        .watch
        .as_ref()
        .filter(|watch| watch.end.is_none())
        .and_then(|watch| {
            let who = cap_first(&watched_name(world, &watch.actor));
            let thing = object_name(world, &watch.item);
            if !in_hand(world, &watch.actor, &watch.item) {
                Some(format!(
                    "{who} let the {thing} out of their hands; its identity after that is \
                     unverified"
                ))
            } else if !world
                .things
                .errands
                .iter()
                .any(|errand| errand.actor == watch.actor && errand.item == watch.item)
            {
                Some(format!("{who} never put the {thing} away"))
            } else {
                None
            }
        });
    let line = lost.map(|why| break_watch(world, time, why));
    if watch_target(world).is_none() {
        world.things.sight = None;
    }
    line
}

/// End the watch under way broken off at `time`, for `why`, and say so.
fn break_watch(world: &mut World, time: WorldTime, why: String) -> String {
    let watch = world
        .things
        .watch
        .as_mut()
        .expect("only a watch under way is broken off");
    let line = format!(
        "[things] the watch on {} was broken off at {}: {why}",
        watch.actor,
        clock_stamp(time.game_days())
    );
    watch.end = Some(End::BrokenOff { at: time, why });
    line
}

/// Somebody watched, as the player knows them.
fn watched_name(world: &World, actor: &ActorId) -> String {
    let you = world.player_id().and_then(|player| world.characters.get(player));
    match (you, world.characters.get(actor)) {
        (Some(you), Some(them)) => identify(you, them),
        _ => "somebody".to_string(),
    }
}

/// End every errand whose office is over, and the player's watch of one that
/// can go no further; have each keeper take back what is held out to them,
/// then hold or break off every comparison that is due or can go no further
/// and take every walk a poll further. A thing handed back to a keeper who is
/// comparing it is in their hands before the comparison looks for it. Last,
/// every owner who now knows what withdraws their leave withdraws it, and
/// every owned door left open to a player who may no longer pass it is shut.
/// Called on every poll; returns a diagnostic line for each errand ended,
/// each watch broken off, each thing taken back, each walk set off, each
/// examination ended, each leave withdrawn and each door shut.
pub fn tick(world: &mut World) -> Vec<String> {
    let Some(time) = world.current_time else {
        return Vec::new();
    };
    let mut lines = lapse_errands(world, time.game_days());
    lines.extend(lose_watch(world, time));
    lines.extend(take_back(world));
    lines.extend(settle_examinations(world, time));
    lines.extend(withdraw_leave(world, time.game_days()));
    lines.extend(shut_doors_left_open(world));
    lines
}

/// Each owner who has come to hold one of the facts their row withdraws
/// leave on withdraws the player's leave to search or pass what they own, at
/// `now`, whether or not the player ever had any: what the player had ends
/// now if it had not run out already, and the withdrawn row, dated now,
/// stands in its place for good, which asking never replaces. The row is
/// written once, so a fact that fades from the owner later gives nothing
/// back.
fn withdraw_leave(world: &mut World, now: f64) -> Vec<String> {
    let Some(player) = world.player_id().cloned() else {
        return Vec::new();
    };
    let due: Vec<(String, ActorId)> = world
        .things
        .owners
        .iter()
        .filter(|(_, owned)| {
            owned
                .withdraw_when
                .iter()
                .any(|fact| knowledge::holds(world, &owned.owner, fact).is_some())
        })
        .filter(|(scope, _)| withdrawn_grant(world, &player, scope).is_none())
        .map(|(scope, owned)| (scope.clone(), owned.owner.clone()))
        .collect();
    let mut lines = Vec::with_capacity(due.len());
    for (scope, owner) in due {
        // Dated when it is withdrawn, whenever what it replaces ran out: the
        // refusal says since when the owner has refused.
        let grants = &mut world.things.grants;
        grants.retain(|grant| !(grant.to == player && grant.scope == scope));
        grants.push(Grant {
            to: player.clone(),
            scope: scope.clone(),
            until: now,
            withdrawn: true,
        });
        let (name, verb) =
            covered(world, &scope).unwrap_or_else(|_| (scope.clone(), "search"));
        let them = identify(&world.characters[&owner], &world.characters[&player]);
        if let Some(character) = world.characters.get_mut(&owner) {
            character.remember_percept(format!(
                "You withdrew your leave for {them} to {verb} {name}, for good."
            ));
        }
        lines.push(format!(
            "[things] {owner} withdrew leave for {player} to {verb} {scope}"
        ));
    }
    lines
}

/// Shut every owned door standing open that the player may not pass now,
/// unless somebody stands in its doorway: leave left open is not leave.
fn shut_doors_left_open(world: &mut World) -> Vec<String> {
    let (Some(player), Some(nav)) = (world.player_id(), world.nav.as_deref()) else {
        return Vec::new();
    };
    let shut: Vec<String> = nav
        .rooms()
        .thresholds
        .iter()
        .filter(|door| world.things.owners.contains_key(&door.id))
        .filter(|door| world.door_states.get(&door.id) == Some(&DoorState::Open))
        .filter(|door| owner_consents(world, player, &door.id, &door.name, "pass").is_err())
        .filter(|door| {
            !world.characters.values().any(|body| {
                body.state.presence == Presence::InCity && door.in_doorway(body.position_m())
            })
        })
        .map(|door| door.id.clone())
        .collect();
    if shut.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::with_capacity(shut.len());
    for door in shut {
        lines.push(format!("[things] {door} was shut: open, with no leave to pass it"));
        world.door_states.insert(door, DoorState::Closed);
    }
    world.touch_public_state();
    lines
}

/// Each keeper accepts every live offer of a thing they keep that is held out
/// to them, through the verb they would accept it with, so a lent paper goes
/// home with no turn spent. An offer they cannot take yet, from out of reach,
/// stands until they can or it lapses.
fn take_back(world: &mut World) -> Vec<String> {
    if world.things.keepers.is_empty() {
        return Vec::new();
    }
    let returned: Vec<(ItemId, ActorId)> = world
        .offers
        .values()
        .filter_map(|offer| {
            let keeper = world.things.keepers.get(&offer.item_id)?;
            (offer.target_id.as_ref() == Some(keeper))
                .then(|| (offer.item_id.clone(), keeper.clone()))
        })
        .collect();
    returned
        .into_iter()
        .filter_map(|(item, keeper)| {
            let args = json!({"item_id": item.as_str()});
            actions::apply_action(world, &keeper, "accept_offered_item", &args).ok()?;
            Some(format!("[things] {keeper} took back {item}"))
        })
        .collect()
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
/// hold each one still whole at its due time; then take each walk under way a
/// poll further, and hold or break it off once it can go no further.
fn settle_examinations(world: &mut World, time: WorldTime) -> Vec<String> {
    let mut lines = Vec::new();
    for index in 0..world.things.examinations.len() {
        let examination = &world.things.examinations[index];
        let Run::Compare { objects, due } = &examination.run else {
            continue;
        };
        if examination.end.is_some() {
            continue;
        }
        let (objects, due) = (objects.clone(), *due);
        let examination = examination.clone();
        let end = match broken_off(world, &examination, &objects) {
            Some(why) => End::BrokenOff { at: time, why },
            None if time.game_days() >= due => match hold(world, &examination, time) {
                Ok(()) => End::Held(time),
                Err(why) => End::BrokenOff { at: time, why },
            },
            None => continue,
        };
        lines.push(ended_line(&examination.examiner, "comparison", &end, time));
        world.things.examinations[index].end = Some(end);
    }
    for index in 0..world.things.examinations.len() {
        let examination = &world.things.examinations[index];
        let Run::Walk { passed } = examination.run else {
            continue;
        };
        if examination.end.is_some() {
            continue;
        }
        let examination = examination.clone();
        let examiner = &examination.examiner;
        let end = match walk_on(world, &examination, passed, time.fraction) {
            Walked::Going(next) => {
                if passed.is_none() && next.is_some() {
                    lines.push(format!(
                        "[things] {examiner}'s walk set off at {}",
                        clock_stamp(time.game_days())
                    ));
                }
                world.things.examinations[index].run = Run::Walk { passed: next };
                continue;
            }
            Walked::Back => match hold(world, &examination, time) {
                Ok(()) => End::Held(time),
                Err(why) => End::BrokenOff { at: time, why },
            },
            Walked::BrokenOff(why) => {
                // Off their walk, they go back to the round where they stand.
                if passed.is_some()
                    && let Some(character) = world.characters.get_mut(examiner)
                {
                    character.state.movement = None;
                }
                End::BrokenOff { at: time, why }
            }
        };
        lines.push(ended_line(examiner, "walk", &end, time));
        world.things.examinations[index].end = Some(end);
    }
    lines
}

/// "[things] b4hst's comparison was held at 15:04 on day 1".
fn ended_line(examiner: &ActorId, kind: &str, end: &End, time: WorldTime) -> String {
    let stamp = clock_stamp(time.game_days());
    match end {
        End::Held(_) => format!("[things] {examiner}'s {kind} was held at {stamp}"),
        End::BrokenOff { why, .. } => {
            format!("[things] {examiner}'s {kind} was broken off at {stamp}: {why}")
        }
    }
}

/// Why a comparison under way can go no further, if it cannot: either person
/// is gone, their hands no longer meet, or either of `objects` is no longer
/// whole and free in the player's hands, or, for a comparison of two named
/// things, in the examiner's either. In the player's terms, naming nobody.
fn broken_off(world: &World, examination: &Examination, objects: &[ItemId; 2]) -> Option<String> {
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
    let named = matches!(
        world.things.methods[examination.method].how,
        How::CompareThese { .. }
    );
    let hands = if named { "your hands or theirs" } else { "your hands" };
    objects
        .iter()
        .find(|item| {
            !(in_hand(world, player, item)
                || (named && in_hand(world, &examination.examiner, item)))
        })
        .map(|item| {
            format!(
                "the {} was no longer in {hands} to compare",
                object_name(world, item)
            )
        })
}

/// Where one poll leaves a walk under way.
enum Walked {
    /// Still waiting at the start (`None`), or on the way with this many stops
    /// behind them.
    Going(Option<usize>),
    /// Every stop passed, back with the lift's spare minutes still to go, and
    /// seen back by the player.
    Back,
    BrokenOff(String),
}

/// One poll of a walk with `passed` stops behind its walker. Waiting, they
/// must stand at the start, out of the law's hands; the first poll in the
/// first half minute of a lift, with the player there to see, lays one path
/// from where they stand back to the start and on through every stop. Under
/// way, a stop counts once they come within [`STOP_PASSED_M`] of it, the
/// stops only in their order; they must keep walking until the last, and be
/// back at it with the lift's [`hoist::SPARE_MINUTES`] still to go. A locked
/// door turns a walker round short of the stop beyond it, so it never counts.
fn walk_on(
    world: &mut World,
    examination: &Examination,
    passed: Option<usize>,
    fraction: f64,
) -> Walked {
    let examiner = &examination.examiner;
    if !world.is_present(examiner) {
        return Walked::BrokenOff("the examiner left the city".to_string());
    }
    let stops = walk_of(world, examination.method).1.to_vec();
    let at = world.characters[examiner].position_m();
    let lift = hoist::lift(fraction);
    let Some(mut passed) = passed else {
        // Rung 7¾ keeps a waiting walker standing, so on the move they were
        // sent off by a rung above it, even while still by the start.
        if world.custody.holds(examiner)
            || world.characters[examiner].is_walking()
            || !at_start(world, at, stops[stops.len() - 1])
        {
            return Walked::BrokenOff("they were called away".to_string());
        }
        if lift.is_none_or(|minutes| minutes >= SET_OFF_MINUTES) {
            return if lift.is_none() && !hoist::lifts_again(fraction) {
                Walked::BrokenOff("the hoist made its last lift before they set off".to_string())
            } else {
                Walked::Going(None)
            };
        }
        if knowledge::player_in_earshot(world, examiner).is_none() {
            return Walked::BrokenOff("you were not there to see them set off".to_string());
        }
        // From wherever they wait, back to the start first, so a walk held
        // has covered all of it, start to start.
        let whole = [&stops[stops.len() - 1..], &stops[..]].concat();
        let Some(path) = path_through(world, at, &whole) else {
            return Walked::BrokenOff("they could find no way to walk it".to_string());
        };
        round::set_route(world, examiner, path);
        return Walked::Going(Some(0));
    };
    if at.distance(stops[passed]) <= STOP_PASSED_M {
        passed += 1;
    }
    match lift {
        Some(minutes) if minutes <= hoist::LIFT_MINUTES - hoist::SPARE_MINUTES => {}
        Some(_) => {
            return Walked::BrokenOff("the load was nearly up before they were back".to_string());
        }
        None => return Walked::BrokenOff("the load was up before they were back".to_string()),
    }
    if passed == stops.len() {
        return if knowledge::player_in_earshot(world, examiner).is_some() {
            Walked::Back
        } else {
            Walked::BrokenOff("you were not there to see them come back".to_string())
        };
    }
    if world.custody.holds(examiner) {
        return Walked::BrokenOff("they were called away".to_string());
    }
    if !world.characters[examiner].is_walking() {
        return Walked::BrokenOff("they turned back before the end".to_string());
    }
    Walked::Going(Some(passed))
}

/// Whether somebody at `at` is where a walk that starts at `start` begins:
/// at it as their round counts somebody at a post, so whoever the round
/// brought there, or left there stopped short, can be asked and can wait.
fn at_start(world: &World, at: Vec3, start: Vec3) -> bool {
    world
        .nav
        .as_deref()
        .is_some_and(|nav| round::at_post(nav, at, start, round::ROUND_ARRIVE_RADIUS_M))
}

/// One path from `from` through every stop in turn, as the street graph and
/// the rooms layer lay it.
fn path_through(world: &World, from: Vec3, stops: &[Vec3]) -> Option<Vec<Vec3>> {
    let nav = world.nav.as_deref()?;
    let mut path: Vec<Vec3> = Vec::new();
    let mut at = from;
    for &stop in stops {
        for point in nav.route_between(at, stop)?.points {
            if path.last().unwrap_or(&from).distance(point) > 0.01 {
                path.push(point);
            }
        }
        at = stop;
    }
    Some(path)
}

/// Hold an examination: its examiner comes to hold what they found, the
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
pub(crate) fn piece_name(world: &World, furniture: &str) -> String {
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
