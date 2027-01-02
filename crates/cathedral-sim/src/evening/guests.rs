//! Who comes to the Ox of an evening, when, where they sit, and who comes over to the player's table.
//!
//! They are people who live round the Ox and are in the city anyway, the boat folk of the Cut
//! before others. Chance says for each evening who of them comes ([`plan`]), so that it is not the
//! same company every night. Some go home before the Snuffing bell shuts the streets, and the rest
//! sit on until the Watch. Ewart Alder and Renn have their pots in the lane until then, as ever,
//! and come in to the others after that.
//!
//! Sits the player down, then two to four of them move over to the same table, one after the other,
//! and stay there for as long as the player does.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    Moment, Part, hours, how_far, is_there, let_go, lot, night,
    seats::{self, EDE_ROOKS, Number, place_of, seat},
    send,
};
use crate::{ids::ActorId, round::Round, world::World};

/// Who can come, and how gladly. Nobody here is under eighteen.
const REGULARS: [(&str, f64); 16] = [
    // Wyn Alder, the boatwoman, and those who carry and sell on the quays.
    ("gw4ld", 2.0),
    ("fw7ub", 1.8),
    ("g2rhs", 1.5),
    ("p000q", 1.5),
    ("p000t", 1.4),
    // The neighbours.
    ("p000e", 1.0),
    ("p0007", 1.0),
    ("eatan", 1.0),
    ("p000h", 1.0),
    ("p000c", 1.0),
    ("ax5nf", 1.0),
    ("p002z", 1.0),
    ("p0032", 1.0),
    ("p0008", 0.9),
    ("p001y", 0.9),
    ("p0049", 0.8),
];

/// The two who have their pots in the lane until the streets are shut (`round/hungry_ox.rs`).
const FROM_THE_LANE: [&str; 2] = ["g4ewt", "g8rnn"];

/// Three of the house give up their seats at the long table to guests for the evening: Ede Rook for
/// her high chair in the games room, and the two young Motts for the bench in the dance hall. It
/// has a place for every 55 cm, and they leave one free between them.
const OF_THE_HOUSE: [(&str, Number); 3] = [
    ("p009f", EDE_ROOKS),
    ("p009m", seats::DANCE),
    ("p009n", seats::DANCE + 2),
];

/// Where they sit down, a table at a time. The other free seats of the public room are for those
/// whose own round takes them to the Ox (`round/ox_room.rs`).
const LONG_TABLE: [Number; 6] = [5, 4, 2, 6, 1, 3];
const DICE: [Number; 6] = [
    seats::GAMES + 4,
    seats::GAMES,
    seats::GAMES + 3,
    seats::GAMES + 1,
    seats::GAMES + 5,
    seats::GAMES + 2,
];
const CASK: [Number; 4] = [
    seats::GAMES + 8,
    seats::GAMES + 9,
    seats::GAMES + 6,
    seats::GAMES + 7,
];
const BENCHES: [Number; 6] = [
    seats::DANCE + 10,
    seats::DANCE + 11,
    seats::DANCE + 5,
    seats::DANCE + 6,
    seats::DANCE + 15,
    seats::DANCE + 16,
];

/// So many at most at the long table by themselves, which leaves room for the player among them.
const AT_THE_LONG_TABLE: usize = 4;
/// A look round the room, in seconds of the engine.
const LOOK_S: f64 = 0.5;
/// The first comes over so soon after the player has sat down, and the next ones after that.
const COMES_OVER_S: f64 = 7.0;
const AND_THE_NEXT_S: f64 = 16.0;
/// Whoever has not found the way in so many hours of the game goes home instead.
const LOST_H: f64 = 2.0;
/// The Snuffing bell, in hours of the evening, and the Watch.
const SNUFFING_H: f64 = 3.0;
const WATCH_H: f64 = 8.0;

/// Somebody who comes this evening, in its hours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Guest {
    pub comes: f64,
    /// The hour at which they go. Whoever sits with the player stays longer.
    pub goes: f64,
    /// The seat they have been given, once they have set out.
    pub seat: Option<Number>,
}

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Guests {
    /// The evening that the list is for.
    night: Option<i64>,
    guests: BTreeMap<ActorId, Guest>,
    /// When somebody last came over to the player, in the engine's seconds, or when the player sat
    /// down.
    came_over: Option<f64>,
    next_look: f64,
}

impl Guests {
    /// Who is on the list of this evening.
    pub fn all(&self) -> impl Iterator<Item = (&ActorId, &Guest)> {
        self.guests.iter()
    }
}

fn id(who: &str) -> ActorId {
    ActorId::from_raw(who)
}

/// Who comes on which evening. Chance decides, and the same night is always the same.
pub(crate) fn plan(night: i64) -> BTreeMap<ActorId, Guest> {
    let chance = |what: &str, who: &str| lot(night, &format!("{what} {who}"));
    let mut who = REGULARS.to_vec();
    who.sort_by(|a, b| {
        let wants = |(who, gladly): &(&str, f64)| chance("comes", who).powf(1.0 / gladly);
        wants(b).total_cmp(&wants(a))
    });
    who.truncate(9 + (lot(night, "how many") * 3.0) as usize);
    let stay = 2 + (lot(night, "how late") * 3.0) as usize;
    let guests = who.iter().enumerate().map(|(k, (who, _))| {
        let comes = 0.1 + 1.5 * chance("when", who);
        let goes = if k < stay {
            WATCH_H
        } else {
            2.4 + 0.5 * chance("until", who)
        };
        (*who, comes, goes, None)
    });
    let lane = FROM_THE_LANE.map(|who| (who, SNUFFING_H, WATCH_H, None));
    let house = OF_THE_HOUSE.map(|(who, seat)| (who, 0.05, WATCH_H, Some(seat)));
    guests
        .chain(lane)
        .chain(house)
        .map(|(who, comes, goes, seat)| (id(who), Guest { comes, goes, seat }))
        .collect()
}

/// A free seat for somebody who comes in: at a table of their liking, or else at any other.
fn a_seat(world: &World, night: i64, who: &ActorId) -> Option<Number> {
    let liking = lot(night, &format!("where {who}"));
    let tables: [&[Number]; 4] = [&LONG_TABLE, &DICE, &BENCHES, &CASK];
    let first = match liking {
        x if x < 0.42 => 0,
        x if x < 0.68 => 1,
        x if x < 0.86 => 2,
        _ => 3,
    };
    (0..tables.len())
        .map(|k| (first + k) % tables.len())
        .find_map(|k| {
            let sent = world.evening.sent_by(Part::Guests);
            let there = sent
                .filter(|(_, spot)| LONG_TABLE.iter().any(|&k| seat(k) == *spot))
                .count();
            if k == 0 && there >= AT_THE_LONG_TABLE {
                return None;
            }
            let mut seats = tables[k].iter().copied();
            seats.find(|&k| seats::taken_by(world, k).is_none())
        })
}

/// Who sits at the player's table and may not be sent home yet.
fn keeps_the_player_company(world: &World, who: &ActorId) -> bool {
    seats::company(world).contains(&who)
}

pub(super) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let Some(hour) = hours(moment.time) else {
        world.evening.guests = Guests::default();
        return Vec::new();
    };
    let guests = &mut world.evening.guests;
    // A load can have taken the seconds back.
    let waits = guests.next_look - moment.now;
    if (0.0..=LOOK_S).contains(&waits) && waits > 0.0 {
        return Vec::new();
    }
    guests.next_look = moment.now + LOOK_S;
    let mut lines = Vec::new();
    let night = night(moment.time);
    if guests.night != Some(night) {
        guests.night = Some(night);
        guests.guests = plan(night);
        // Who should have come long ago is at home and in bed.
        if hour >= SNUFFING_H {
            guests
                .guests
                .retain(|who, _| FROM_THE_LANE.contains(&who.as_str()));
        }
        lines.push(format!("{} come this evening", guests.guests.len()));
    }
    lines.extend(come_and_go(world, round, moment, night, hour));
    lines.extend(come_over(world, round, moment));
    lines
}

fn come_and_go(
    world: &mut World,
    round: &Round,
    moment: &Moment,
    night: i64,
    hour: f64,
) -> Vec<String> {
    let mut lines = Vec::new();
    let all: Vec<(ActorId, Guest)> = world.evening.guests.guests.clone().into_iter().collect();
    for (who, guest) in all {
        if !world.characters.contains_key(&who) {
            continue;
        }
        let sent = world.evening.place_by(Part::Guests, &who).is_some();
        if !sent {
            let own = guest.seat;
            // Those of the house are there anyway, and come when they have eaten.
            let until = own.map_or(guest.comes + LOST_H, |_| guest.goes);
            let due = (guest.comes..until).contains(&hour);
            let free = || {
                moment.talks.as_ref() != Some(&who)
                    && round.may_step_aside(world, &who, moment.time)
            };
            if !due || !free() {
                continue;
            }
            let free = own.filter(|&k| seats::taken_by(world, k).is_none());
            let Some(number) = free.or_else(|| match own {
                Some(_) => None,
                None => a_seat(world, night, &who),
            }) else {
                continue;
            };
            send(world, Part::Guests, &who, seat(number));
            world.evening.guests.guests.get_mut(&who).unwrap().seat = Some(number);
            lines.push(format!("{who} sets out for seat {number}"));
        } else if hour >= guest.goes && !keeps_the_player_company(world, &who)
            || hour >= guest.comes + LOST_H
                && !OF_THE_HOUSE.iter().any(|(own, _)| *own == who.as_str())
                && !is_there(world, &who)
                && world.evening.place(&who) == world.evening.place_by(Part::Guests, &who)
                && how_far(world, &who, seat(guest.seat.unwrap_or(0)).at)
                    .is_none_or(|far| far > 30.0)
        {
            let_go(world, Part::Guests, &who);
            world.evening.guests.guests.remove(&who);
            lines.push(format!("{who} goes home"));
        }
    }
    lines
}

/// Whoever has come for the evening knows how long they mean to stay. Those of the house live there.
pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let guest = world.evening.guests.guests.get(actor)?;
    let hour = hours(world.current_time?)?;
    world.evening.place_by(Part::Guests, actor)?;
    if OF_THE_HOUSE.iter().any(|(own, _)| *own == actor.as_str()) {
        return None;
    }
    let until = if guest.goes >= WATCH_H {
        "You mean to sit there until it shuts at the Watch bell. The curfew is for the streets, and not \
         for those within its doors."
    } else if hour < guest.goes {
        "You mean to be home before the Snuffing rings."
    } else {
        "You meant to be home before the Snuffing rang, and have stayed for the company."
    };
    Some(format!("You spend this evening at The Hungry Ox. {until}"))
}

/// Two to four of them move over to the player's table.
fn come_over(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    let Some(at) = world.evening.seats.player else {
        world.evening.guests.came_over = None;
        return None;
    };
    let table = place_of(at)?;
    let Some(last) = world.evening.guests.came_over else {
        world.evening.guests.came_over = Some(moment.now - AND_THE_NEXT_S + COMES_OVER_S);
        return None;
    };
    let company = seats::company(world).len();
    let wanted = 2 + (lot(night(moment.time), &format!("company {at}")) * 3.0) as usize;
    if moment.now - last < AND_THE_NEXT_S || company >= wanted {
        return None;
    }
    let free = |k: &Number| seats::taken_by(world, *k).is_none();
    // Across from the player and beside them before the far end.
    let to = (table.first..table.end).filter(free).min_by(|a, b| {
        let far = |k: &Number| seat(*k).at.distance(seat(at).at);
        far(a).total_cmp(&far(b))
    })?;
    let of_the_house = |who: &ActorId| OF_THE_HOUSE.iter().any(|(own, _)| *own == who.as_str());
    let (_, who) = world
        .evening
        .sent_by(Part::Guests)
        .filter(|(who, spot)| {
            !of_the_house(who)
                && world.evening.place(who) == Some(*spot)
                && is_there(world, who)
                && !(table.first..table.end).any(|k| seat(k) == *spot)
                && moment.talks.as_ref() != Some(who)
                && round.has_a_moment(world, who, moment.time)
        })
        .filter_map(|(who, spot)| Some((how_far(world, &moment.player, spot.at)?, who.clone())))
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    send(world, Part::Guests, &who, seat(to));
    let guests = &mut world.evening.guests;
    guests.came_over = Some(moment.now);
    if let Some(guest) = guests.guests.get_mut(&who) {
        guest.seat = Some(to);
    }
    Some(format!("{who} comes over to seat {to}"))
}

/// `evening guests now`: everybody on the list sets out at once.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    if what != "now" {
        return Err(format!("guests {what:?}? There is only `guests now`"));
    }
    hours(moment.time).ok_or("it is not evening")?;
    let night = night(moment.time);
    let guests = plan(night);
    let count = guests.len();
    for (who, guest) in &guests {
        if world.evening.place(who).is_some() || !world.characters.contains_key(who) {
            continue;
        }
        if let Some(number) = guest.seat.or_else(|| a_seat(world, night, who)) {
            send(world, Part::Guests, who, seat(number));
        }
    }
    let list = &mut world.evening.guests;
    list.night = Some(night);
    list.guests = guests;
    Ok(format!("{count} set out"))
}
