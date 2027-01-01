//! When the rent for the room above the Ox does not come (`features/implemented/eget_rum.md`,
//! R6). It is no punishment, it is Bertran who is sad.
//!
//! From the rent day on, [`stage`] tells how far it has come. He says so when
//! they meet, and means it less each time he says "next week". The day after,
//! from noon, he goes up and knocks if the lodger is at home ([`called_up`] is
//! what his feet go by), and asks the neighbours if they are not. After two days
//! it stands in chalk on the door. After three the lock is turned, never on
//! anybody who is in the room, and the house knows it before the lodger does.
//! What is in there stays theirs: he opens for an hour to whoever asks to fetch
//! it, and for good to whoever pays ([`reopen`]).
//!
//! While the law holds the lodger the days stand still.

use serde::{Deserialize, Serialize};

use crate::{
    clock::WorldTime,
    error::{ActionError, ActionErrorCode},
    ids::ActorId,
    knowledge::{Topic, mint::mint_claim},
    math::Vec3,
    neighbours,
    perception::{cap_first, identify_ids},
    rooms::DoorState,
    sleep::Waking,
    tenancy::{self, DOOR, HOST, KEY, Lease, ROOM},
    world::World,
};

/// From so many days past the rent hour he comes up about it: from the noon
/// after.
const CALLING: f64 = 0.75;
/// Then it stands on the door.
const SOUR: f64 = 2.0;
/// Then the lock is turned.
pub const TURNED: f64 = 3.0;
/// He goes up at no other hours, as fractions of a day.
const CALLING_HOURS: std::ops::Range<f64> = 0.5..0.84;
/// How long he waits at the door, and how long before he knocks again.
const WAITS: f64 = 20.0 / 1440.0;
const AGAIN: f64 = 8.0 / 1440.0;
/// He has a pot on, and goes back to it if the way up takes longer.
const WAY_UP: f64 = 90.0 / 1440.0;
/// The lodger has so long to fetch their things.
const FETCHING: f64 = 1.0 / 24.0;
/// Where he stands to knock, in `rooms.json`, and how near that is near.
const BEFORE_DOOR: &str = "ox_before_chamber";
const AT_DOOR_M: f64 = 1.2;

/// How far it has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Stage {
    #[default]
    Square,
    /// The rent day has gone by.
    Owing,
    /// He goes up and asks.
    Calling,
    /// It stands on the door.
    Sour,
    /// The lock has been turned.
    Out,
}

/// What a debt for the room has led to so far.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Arrears {
    /// As far as he has said it to the lodger's face.
    told: Stage,
    /// He is on his way up, or at the door.
    visit: Option<Visit>,
    /// He has been at the door, for this debt.
    called: bool,
    /// He has asked the neighbours, and they have passed it on.
    asked: bool,
    passed_on: bool,
    /// So many days had gone when the law took the lodger.
    stopped: Option<f64>,
    /// The lock has been turned on the lodger.
    pub(crate) out: bool,
    /// Until then the door is open to them for their things, in game days.
    fetching: Option<f64>,
}

/// In game days.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Visit {
    since: f64,
    knocked: Option<f64>,
    again: bool,
}

/// How far it has come with `lease` at `now`.
pub fn stage(lease: &Lease, now: f64) -> Stage {
    if lease.arrears.out {
        return Stage::Out;
    }
    match lease.late.map(|late| now - late) {
        None => Stage::Square,
        Some(days) if days < CALLING => Stage::Owing,
        Some(days) if days < SOUR => Stage::Calling,
        Some(_) => Stage::Sour,
    }
}

fn host() -> ActorId {
    ActorId::from_raw(HOST)
}

fn lease(world: &World) -> Option<&Lease> {
    world.tenancy.as_ref()?.lease.as_ref()
}

/// For what has looked before whether there is a lease.
fn arrears(world: &mut World) -> &mut Arrears {
    let tenancy = world.tenancy.as_mut();
    let lease = tenancy.and_then(|tenancy| tenancy.lease.as_mut());
    &mut lease.expect("a room with a lodger").arrears
}

fn is_in_the_room(world: &World, who: &ActorId) -> bool {
    neighbours::space_of(world, who).as_deref() == Some(ROOM)
}

/// Whether Bertran is there and free to go about his house.
fn is_about(world: &World) -> bool {
    let host = host();
    world.is_present(&host) && !world.custody.holds(&host)
}

/// Where his own feet take him for it, before his pot and everything else of
/// the day: the corridor outside the red door.
pub(crate) fn called_up(world: &World, who: &ActorId) -> Option<Vec3> {
    if who.as_str() != HOST {
        return None;
    }
    lease(world)?.arrears.visit?;
    before_door(world)
}

pub(crate) fn before_door(world: &World) -> Option<Vec3> {
    let mut nodes = world.nav.as_deref()?.rooms().nodes.iter();
    nodes
        .find(|node| node.id == BEFORE_DOOR)
        .map(|node| node.at)
}

/// What stands in chalk on the door: nothing, what is owed, or where to ask
/// now that no key fits.
pub fn chalked(world: &World) -> Option<String> {
    let lease = lease(world)?;
    let now = world.current_time?.game_days();
    match stage(lease, now) {
        Stage::Sour => Some(format!("{} OWED\nPLEASE\nBERTRAN", lease.owed)),
        Stage::Out => Some("LOCK CHANGED\nASK BERTRAN".to_string()),
        _ => None,
    }
}

/// Why the lodger's own key does nothing at the red door any more.
pub(crate) fn barred(world: &World, door: &str) -> Option<String> {
    let arrears = &lease(world).filter(|_| door == DOOR)?.arrears;
    (arrears.out && arrears.fetching.is_none())
        .then(|| "the red door has a new lock, and your key does not turn in it".to_string())
}

/// Whether the lodger may fetch their things now.
pub fn is_fetching(world: &World) -> bool {
    lease(world).is_some_and(|lease| lease.arrears.fetching.is_some())
}

/// Look at how it stands, and do what comes next. Every poll.
pub(crate) fn tick(world: &mut World, player: &ActorId, time: WorldTime) -> Vec<String> {
    let now = time.game_days();
    let mut lines = Vec::new();
    if lease(world).is_none() {
        return lines;
    }
    stand_still(world, player, now);
    let lease = lease(world).expect("looked for above");
    let (stage, late) = (stage(lease, now), lease.late);
    if stage == Stage::Square {
        if lease.arrears != Arrears::default() {
            *arrears(world) = Arrears::default();
        }
        return lines;
    }
    if stage < Stage::Calling {
        // Part of it has been paid, and that buys days.
        let arrears = arrears(world);
        (arrears.called, arrears.asked, arrears.passed_on) = (false, false, false);
    }
    if stage < Stage::Out {
        visit(world, player, time, stage);
        if late.is_some_and(|late| now - late >= TURNED) && !is_upstairs(world, player) {
            lines.push(turn_the_lock(world, player, time));
        }
    } else {
        shut_again(world, player, now);
    }
    say_so(world, player, time);
    lines
}

/// Nobody loses a room while the law has them, nor on the day they are let go.
fn stand_still(world: &mut World, player: &ActorId, now: f64) {
    let held = world.custody.holds(player);
    let tenancy = world.tenancy.as_mut();
    let Some(lease) = tenancy.and_then(|tenancy| tenancy.lease.as_mut()) else {
        return;
    };
    let Some(late) = lease.late else {
        lease.arrears.stopped = None;
        return;
    };
    if held {
        let gone = *lease.arrears.stopped.get_or_insert(now - late);
        lease.late = Some(now - gone);
    } else if let Some(gone) = lease.arrears.stopped.take() {
        lease.late = Some(now.floor() + 1.0 - gone);
    }
}

/// Anywhere on the loft, which is where a lock is not turned behind one's back.
fn is_upstairs(world: &World, who: &ActorId) -> bool {
    neighbours::space_of(world, who).is_some()
}

/// Bertran goes up about it, knocks, waits, and goes down again.
fn visit(world: &mut World, player: &ActorId, time: WorldTime, stage: Stage) {
    let now = time.game_days();
    let hours = CALLING_HOURS.contains(&time.fraction);
    let (home, about) = (is_in_the_room(world, player), is_about(world));
    let arrears = arrears(world);
    let Some(visit) = arrears.visit else {
        if stage < Stage::Calling || !hours || !about {
            return;
        }
        if home && !arrears.called {
            arrears.visit = Some(Visit {
                since: now,
                knocked: None,
                again: false,
            });
        } else if !home && !arrears.asked {
            arrears.asked = true;
            ask_the_neighbours(world, player);
        }
        return;
    };
    let too_long = now - visit.since > WAY_UP;
    if !about || (visit.knocked.is_none() && (!home || too_long)) {
        arrears.visit = None;
        arrears.called |= too_long;
        return;
    }
    let there = before_door(world);
    let body = &world.characters[&host()];
    let at = body.position_m();
    if body.is_walking() || !there.is_some_and(|there| at.distance(there) < AT_DOOR_M) {
        return;
    }
    let shut = world.door_states.get(DOOR) != Some(&DoorState::Open);
    match visit.knocked {
        None => {
            knock(world, player, at, shut, KNOCKS[0]);
            set_visit(world, |visit| visit.knocked = Some(now));
        }
        Some(knocked) if now - knocked > WAITS || !home => {
            let arrears = self::arrears(world);
            (arrears.visit, arrears.called) = (None, true);
            if home {
                knock_off(world, shut);
            }
        }
        Some(knocked) if now - knocked > AGAIN && !visit.again && shut => {
            knock(world, player, at, shut, KNOCKS[1]);
            set_visit(world, |visit| visit.again = true);
        }
        Some(_) => {}
    }
}

fn set_visit(world: &mut World, with: impl FnOnce(&mut Visit)) {
    if let Some(visit) = &mut arrears(world).visit {
        with(visit);
    }
}

const KNOCKS: [&str; 2] = [
    "It's only Bertran. It's about the week",
    "I can hear you in there. I'm not angry. It's twenty stairs, with my knees, that's all",
];

/// On a door that stands open he does not knock: he is seen.
fn knock(world: &mut World, player: &ActorId, at: Vec3, shut: bool, words: &str) {
    if !shut {
        return;
    }
    neighbours::sounds(world, neighbours::KNOCK, at, &[player]);
    let line = format!("“{words}”, Bertran says through the door");
    world.rouse = Some(Waking::Roused(line.clone()));
    tenancy::notify_player(world, line);
}

fn knock_off(world: &mut World, shut: bool) {
    if shut {
        tenancy::notify_player(
            world,
            "“Next week, then. Next week.” Bertran goes down again".to_string(),
        );
    }
}

/// The lodger is out, so he asks those who live beside them.
fn ask_the_neighbours(world: &mut World, player: &ActorId) {
    for one in neighbours::all()
        .filter(|one| world.is_present(one))
        .collect::<Vec<_>>()
    {
        let bertran = cap_first(&identify_ids(world, &one, &host()));
        let lodger = identify_ids(world, &one, player);
        if let Some(body) = world.characters.get_mut(&one) {
            body.notify_percept(format!(
                "{bertran} came up and asked whether you had seen {lodger}, who is late with the \
                 rent for the room at the end of your corridor."
            ));
        }
    }
}

/// What a neighbour says of it in passing, the first who meets the lodger
/// after he has asked them.
pub(crate) fn passed_on(tenancy: &mut tenancy::Tenancy) -> bool {
    let Some(arrears) = tenancy.lease.as_mut().map(|lease| &mut lease.arrears) else {
        return false;
    };
    let news = arrears.asked && !arrears.passed_on;
    arrears.passed_on |= news;
    news
}

/// The smith has been, and no key that the lodger has fits any more.
fn turn_the_lock(world: &mut World, player: &ActorId, time: WorldTime) -> String {
    let tenancy = world.tenancy.as_mut().expect("there is a lodger");
    tenancy.turned_out.push(time.game_days());
    let cut = tenancy.turned_out.len() + 1;
    tenancy.lock = Some(format!("ox chamber {cut}"));
    tenancy.write(time, format!("the lock changed, {KEY} sparks on the slate"));
    let lease = tenancy.lease.as_mut().expect("there is a lodger");
    lease.owed += KEY;
    lease.ahead = 0;
    lease.arrears.out = true;
    lease.arrears.visit = None;
    lock(world);
    let words = "Bertran has had the lock turned on the lodger over his taproom, for the rent \
                 that never came";
    word(world, player, words, time);
    tenancy::remember(
        world,
        "You have had the lock turned on the room above your taproom. You did not sleep for it."
            .to_string(),
    );
    "[lodging] the lock is turned on the lodger".to_string()
}

fn lock(world: &mut World) {
    world
        .door_states
        .insert(DOOR.to_string(), DoorState::Locked);
    world.touch_public_state();
}

/// It goes round the house as any other word does, from Bertran's mouth.
pub(crate) fn word(world: &mut World, player: &ActorId, words: &str, time: WorldTime) {
    let _ = mint_claim(
        world,
        &host(),
        Topic::Coin,
        words.to_string(),
        vec![player.clone()],
        None,
        Some(time.game_days()),
    );
}

/// Whether the lodger may have their things from a room whose lock has been
/// turned: always, for an hour.
pub(crate) fn may_fetch(world: &World) -> bool {
    lease(world).is_some_and(|lease| lease.arrears.out && lease.arrears.fetching.is_none())
}

pub(crate) fn fetch(
    world: &mut World,
    player: &ActorId,
    time: WorldTime,
) -> Result<String, ActionError> {
    if !may_fetch(world) {
        return Err(ActionError::new(
            ActionErrorCode::InvalidAction,
            "the room is open to you as it is",
        ));
    }
    arrears(world).fetching = Some(time.game_days() + FETCHING);
    world
        .door_states
        .insert(DOOR.to_string(), DoorState::Closed);
    world.touch_public_state();
    tenancy::tell(
        world,
        player,
        "Your things are your things. I've opened it. An hour, and then I'll lock it again, and \
         leave the bed, it was made for my mother.",
    );
    Ok("the red door is open to you for an hour".into())
}

/// The hour is over. Nobody is locked in.
fn shut_again(world: &mut World, player: &ActorId, now: f64) {
    let until = lease(world).and_then(|lease| lease.arrears.fetching);
    if until.is_some_and(|until| now >= until) && !is_in_the_room(world, player) {
        arrears(world).fetching = None;
        lock(world);
    }
}

/// The slate is wiped, lock and all: a new key, and the days count from now.
pub(crate) fn reopen(world: &mut World, player: &ActorId, time: WorldTime) {
    let now = time.game_days();
    let tenancy = world.tenancy.as_mut().expect("there is a lodger");
    let lease = tenancy.lease.as_mut().expect("there is a lodger");
    lease.arrears = Arrears::default();
    lease.late = None;
    lease.due = tenancy::first_due(now);
    // The old one is no use to anybody.
    let old: Vec<_> = world.characters[player]
        .holds()
        .iter()
        .filter(|item| {
            let pattern = world.items[*item].metadata.get("pattern");
            pattern.is_some_and(|pattern| pattern.starts_with("ox chamber"))
        })
        .cloned()
        .collect();
    for key in old {
        let _ = world.consume_item_quantity(player, &key, 1);
    }
    let _ = tenancy::cut_key(world, player);
    let words = "The lodger over the Ox has paid what was owing, lock and all, and Bertran has \
                 let them up again";
    word(world, player, words, time);
}

/// What he says of it himself, once at every stage, when the lodger is near
/// him. Somebody who has just come to pay hears nothing of it.
fn say_so(world: &mut World, player: &ActorId, time: WorldTime) {
    let Some(lease) = lease(world) else {
        return;
    };
    let (stage, told) = (stage(lease, time.game_days()), lease.arrears.told);
    if stage <= told || !tenancy::is_by_him(world) {
        return;
    }
    let owed = tenancy::owed(world);
    let words = match stage {
        Stage::Square => return,
        Stage::Owing => {
            "That's the week gone, then. Next week, next week. But do come by with it, will you?"
                .to_string()
        }
        Stage::Calling => format!(
            "I don't like to ask. I've never liked to ask. It's {owed} sparks, and it's been a \
             day, and I said to my mother it would come."
        ),
        Stage::Sour => format!(
            "It's on your door, in chalk, and it was me that wrote it. {owed} sparks. I went up \
             twice and stood there."
        ),
        Stage::Out => format!(
            "I've had the lock turned. Don't look at me like that, I looked at myself like that. \
             {owed} sparks, the smith's four and all, and it's yours again. And your things are \
             your things. Say the word and I'll open."
        ),
    };
    arrears(world).told = stage;
    tenancy::tell(world, player, &words);
}

/// How it stands, for his own prompt.
pub(crate) fn briefing(lease: &Lease, now: f64) -> Option<&'static str> {
    Some(match stage(lease, now) {
        Stage::Square => return None,
        Stage::Owing => {
            "The rent day has gone by. You say next week, next week, and nearly mean it."
        }
        Stage::Calling => "They are a day late. It wounds you more than it angers you.",
        Stage::Sour => {
            "They are two days late and more, and you have chalked it on their door. You are hurt, \
             you grant no favours and take nothing off the price."
        }
        Stage::Out => {
            "You have had the lock turned on them, which cost you a night's sleep. The room is \
             theirs again the moment the slate is clear. What is in it is theirs all the while, \
             and you open for an hour if they ask to fetch it."
        }
    })
}
