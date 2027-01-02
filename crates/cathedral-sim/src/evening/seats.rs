//! Where one can sit in the house of an evening, and the seat that the player has taken.
//!
//! Every seat has a number: first those of the public room ([`crate::round::ox_room::SEATS`]), then
//! those of the games room, and those of the dance hall last. [`PLACES`] says which of them stand
//! round one table, so that whoever sits down has company there.

use serde::{Deserialize, Serialize};

use super::{
    Chance, EveningAct, Key, Moment,
    rooms::{DANCE_SEATS, GAMES_SEATS},
};
use crate::{
    error::ActionError,
    ids::ActorId,
    math::Vec3,
    perception::identify_ids,
    round::{
        Round,
        ox_room::{self, Seat, Spot},
    },
    world::World,
};

/// The number of a seat, from 0 up to [`COUNT`].
pub type Number = usize;

pub const TAPROOM: usize = ox_room::SEATS.len();
/// The first seat of the games room, and of the dance hall.
pub const GAMES: usize = TAPROOM;
pub const DANCE: usize = GAMES + GAMES_SEATS.len();
pub const COUNT: usize = DANCE + DANCE_SEATS.len();

/// The rooms of the evening.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Room {
    Taproom,
    Games,
    Dance,
}

/// Seats that stand together, from one number up to another, and what the player is told that they
/// sit down at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub room: Room,
    pub first: Number,
    pub end: Number,
    pub name: &'static str,
}

const fn place(room: Room, first: Number, count: usize, name: &'static str) -> Place {
    Place {
        room,
        first,
        end: first + count,
        name,
    }
}

/// The long board itself has a bench behind it, which nobody gets to while the game goes on, and
/// Ede Rook has a high chair of her own. They are no seats for guests.
pub const PLACES: [Place; 17] = [
    place(Room::Taproom, 0, 9, "at the long table"),
    place(Room::Taproom, 9, 2, "at the table by the door"),
    place(Room::Taproom, 11, 5, "at the table in the corner"),
    place(Room::Taproom, 16, 5, "at the table by the wall"),
    place(Room::Taproom, 21, 2, "by the fire"),
    place(Room::Games, GAMES, 6, "at the dice table"),
    place(Room::Games, GAMES + 6, 2, "at the little table"),
    place(Room::Games, GAMES + 8, 2, "at the cask"),
    place(Room::Games, GAMES + 10, 2, "on the settle"),
    place(Room::Games, GAMES + 15, 3, "on the bench"),
    place(Room::Games, GAMES + 19, 4, "by the brazier"),
    place(Room::Dance, DANCE, 4, "on the bench"),
    place(Room::Dance, DANCE + 4, 5, "on the bench"),
    place(Room::Dance, DANCE + 9, 5, "on the bench"),
    place(Room::Dance, DANCE + 14, 4, "on the bench"),
    place(Room::Dance, DANCE + 18, 1, "on the cask"),
    // Ede Rook's.
    place(Room::Games, EDE_ROOKS, 1, ""),
];

/// The high chair from which Ede Rook sees to it that nobody is cheated.
pub const EDE_ROOKS: Number = GAMES + 18;

/// A spot of the floor of the rooms behind: so far along the front of the house and into it, one
/// step over the walk plane. `looks` is 0 into the house and 90 along its front.
const fn floor([u, v]: [f64; 2]) -> Vec3 {
    let [corner, along, into] = ox_room::HOUSE;
    Vec3::new(
        corner[0] + along[0] * u + into[0] * v,
        crate::nav::WALK_Y + 0.12,
        corner[1] + along[1] * u + into[1] * v,
    )
}

/// Somebody who sits at `seat` and comes to it from `at`.
pub(super) const fn sit(at: [f64; 2], seat: [f64; 2], looks: f64, high: f64, table: bool) -> Spot {
    Spot {
        at: floor(at),
        looks: looks + 185.0,
        seat: Some(Seat {
            at: floor(seat),
            high,
            table,
        }),
    }
}

pub(super) const fn stand(at: [f64; 2], looks: f64) -> Spot {
    Spot {
        at: floor(at),
        looks: looks + 185.0,
        seat: None,
    }
}

/// On the platform of the musicians, whose boards are `high` over the floor. The round walks people
/// to it on the floor, and the game lifts them (`src/evening/ring.rs`).
pub(super) const fn dance(at: [f64; 2], looks: f64, _high: f64) -> Spot {
    stand(at, looks)
}

/// The seat with a number.
pub fn seat(number: Number) -> Spot {
    match number {
        k if k < TAPROOM => ox_room::SEATS[k],
        k if k < DANCE => GAMES_SEATS[k - GAMES],
        k => DANCE_SEATS[k - DANCE],
    }
}

/// Where the body of the player is while it sits there, and gets up. Between the cask and the bench
/// behind it there are 71 cm, which a body of 70 does not get through, so whoever had the stool in
/// that corner gets up before the bench.
pub fn gets_up_at(spot: &Spot) -> Vec3 {
    const IN_THE_CORNER: Number = GAMES + 6;
    const BEFORE_THE_BENCH: Spot = stand([1.888, 10.776], 0.0);
    if *spot == seat(IN_THE_CORNER) {
        BEFORE_THE_BENCH.at
    } else {
        spot.at
    }
}

/// The number of a seat.
pub fn number(spot: Spot) -> Option<Number> {
    (0..COUNT).find(|&k| seat(k) == spot)
}

/// What a seat stands at.
pub fn place_of(number: Number) -> Option<&'static Place> {
    PLACES
        .iter()
        .find(|place| (place.first..place.end).contains(&number))
}

/// So near a seat somebody has it.
const ELBOW_ROOM_M: f64 = 0.3;

/// Whoever has a seat, or is on the way to it: by being sent there, by standing at it, or by
/// walking to it. `None` for a seat that is free.
pub fn taken_by<'w>(world: &'w World, number: Number) -> Option<&'w ActorId> {
    let spot = seat(number);
    if world.evening.seats.player == Some(number) {
        return world.characters.keys().find(|who| world.is_player(who));
    }
    world.evening.kept_for(spot).or_else(|| {
        let mut all = world.characters.iter();
        all.find_map(|(who, character)| {
            let walk = character.state.movement.as_ref();
            let end = walk.and_then(|walk| walk.path.last()).copied();
            let end = end.unwrap_or(character.position_m());
            let there = end.distance(spot.at) <= ELBOW_ROOM_M;
            // Whoever has a seat of the evening is at that one, however near.
            let elsewhere = world.is_player(who) || world.evening.place(who).is_some();
            (there && !elsewhere).then_some(who)
        })
    })
}

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Seats {
    /// The seat that the player has.
    pub player: Option<Number>,
}

/// What a press of a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Act {
    Sit(Number),
    Rise,
}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// Where the player sits.
    pub player: Option<(Number, Spot)>,
}

/// How near the player stands to where one sits down, and how near the seat is to what is before
/// their feet.
const STANDS_M: f64 = 1.7;
const BEFORE_M: f64 = 1.1;
/// Whoever is further from the seat than that has left it.
const LEFT_IT_M: f64 = 2.5;

/// Whether somebody is in a room of the evening, and so has no wall between them and its seats.
pub fn is_in(world: &World, who: &ActorId, room: Room) -> bool {
    let Some(at) = world.characters.get(who).map(|who| who.position_m()) else {
        return false;
    };
    let space = crate::neighbours::space_of(world, who);
    match room {
        Room::Taproom => space.is_none() && ox_room::inside(at),
        Room::Games => space.as_deref() == Some("ox_games"),
        Room::Dance => space.as_deref() == Some("ox_dance"),
    }
}

/// The free seat before the player's feet.
fn before(world: &World, player: &ActorId) -> Option<Number> {
    let who = world.characters.get(player)?;
    let at = who.position_m();
    if !ox_room::within_the_house(at) {
        return None;
    }
    let yaw = who.facing_yaw();
    let feet = [at.x - 0.5 * yaw.sin(), at.z - 0.5 * yaw.cos()];
    let far = |to: Vec3, from: [f64; 2]| (to.x - from[0]).hypot(to.z - from[1]);
    let places = PLACES.iter().filter(|place| !place.name.is_empty());
    places
        .filter(|place| is_in(world, player, place.room))
        .flat_map(|place| place.first..place.end)
        .filter_map(|k| {
            let spot = seat(k);
            let to = far(spot.seat?.at, feet);
            (to <= BEFORE_M && far(spot.at, [at.x, at.z]) <= STANDS_M).then_some((to, k))
        })
        .filter(|(_, k)| taken_by(world, *k).is_none())
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, k)| k)
}

pub(super) fn chances(world: &World, player: &ActorId) -> Vec<Chance> {
    let held = world.custody.is_held(player);
    if world.evening.seats.player.is_some() {
        return vec![Chance::of(Key::P, EveningAct::Seats(Act::Rise), "get up")];
    }
    let seat = before(world, player).filter(|_| !held);
    let chance = seat.and_then(|k| {
        let line = format!("sit down {}", place_of(k)?.name);
        Some(Chance::of(Key::E, EveningAct::Seats(Act::Sit(k)), line))
    });
    chance.into_iter().collect()
}

pub(super) fn act(world: &mut World, moment: &Moment, act: Act) -> Result<String, ActionError> {
    match act {
        Act::Sit(number) => {
            if world.evening.seats.player.is_some() {
                return Err(super::refusal("you sit already"));
            }
            if world.custody.is_held(&moment.player) {
                return Err(super::refusal("somebody has a hand on you"));
            }
            let place = place_of(number)
                .filter(|place| is_in(world, &moment.player, place.room))
                .ok_or_else(|| super::refusal("there is no such seat here"))?;
            if super::how_far(world, &moment.player, seat(number).at)
                .is_none_or(|far| far > LEFT_IT_M)
            {
                return Err(super::refusal("the seat is too far off"));
            }
            if let Some(who) = taken_by(world, number) {
                let name = world.characters[who].name().to_string();
                return Err(super::refusal(format!("{name} has that seat")));
            }
            world.evening.seats.player = Some(number);
            Ok(format!("the player sits down {}", place.name))
        }
        Act::Rise => {
            let sat = world.evening.seats.player.take();
            sat.ok_or_else(|| super::refusal("you are on your feet"))?;
            Ok("the player gets up".into())
        }
    }
}

pub(super) fn tick(world: &mut World, _: &mut Round, moment: &Moment) -> Vec<String> {
    let Some(number) = world.evening.seats.player else {
        return Vec::new();
    };
    let far = super::how_far(world, &moment.player, seat(number).at);
    let gone = far.is_none_or(|far| far > LEFT_IT_M) || world.custody.is_held(&moment.player);
    if !gone {
        return Vec::new();
    }
    world.evening.seats.player = None;
    vec!["the player has left the seat".into()]
}

/// Who sits round the same table as the player.
pub fn company(world: &World) -> Vec<&ActorId> {
    let place = world.evening.seats.player.and_then(place_of);
    place.map_or_else(Vec::new, |place| {
        (place.first..place.end)
            .filter_map(|k| taken_by(world, k).map(|who| (who, seat(k))))
            .filter(|(who, seat)| {
                // Whoever is up to dance or to fetch something is not at the table meanwhile.
                let elsewhere = world.evening.place(who).is_some_and(|at| at != *seat);
                !world.is_player(who) && !elsewhere
            })
            .map(|(who, _)| who)
            .collect()
    })
}

/// Who sits at the player's table knows that they do.
pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let number = world.evening.seats.player?;
    let place = place_of(number)?;
    let company = company(world);
    let sits = company.contains(&actor) && !world.characters.get(actor)?.is_walking();
    if !sits {
        return None;
    }
    let others = company
        .into_iter()
        .filter(|who| *who != actor)
        .chain(world.player_id());
    let others: Vec<String> = others.map(|who| identify_ids(world, actor, who)).collect();
    Some(format!(
        "You sit {} in The Hungry Ox this evening, and with you sit {}.",
        place.name,
        others.join("; ")
    ))
}

pub(super) fn view(world: &World, _: &ActorId) -> View {
    View {
        player: world.evening.seats.player.map(|k| (k, seat(k))),
    }
}

/// `evening seats 7`: the player has that seat, wherever they are in the city. The game takes them
/// there.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    _: &Moment,
    what: &str,
) -> Result<String, String> {
    let number: Number = what
        .parse()
        .map_err(|_| format!("which seat is {what:?}?"))?;
    let place = place_of(number).ok_or("there is no such seat")?;
    world.evening.seats.player = Some(number);
    Ok(format!("the player sits {}", place.name))
}
