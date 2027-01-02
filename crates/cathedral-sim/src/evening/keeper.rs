//! Bertran by his casks: he comes in from the lane when nobody wants anything of the pot, and stands
//! under the slate, where one can talk with him. He goes out again when somebody does.
//!
//! He knows who sits where, and how the evening before went for the player. Ask him whom to sit down
//! with, and he points somebody out who has a free seat by them. With a model he says it in words of
//! his own as well, and can be asked anything else about the house.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    Chance, EveningAct, Key, Moment, Offer, Part, closing, drinks, hours, how_far, is_there,
    let_go, lot,
    memory::{self, listed, number, o_clock},
    night, player_is_in, refusal, ring,
    seats::{self, Number, PLACES, Place, Room, place_of},
    send, shove, tell_player, wants_a_word,
};
use crate::{
    actions::apply_action,
    error::ActionError,
    ids::ActorId,
    math::Vec3,
    music::{self, Company, Tune},
    nav::WALK_Y,
    perception::{cap_first, identify_ids, sees},
    round::{FoodStall, Round, ox_room::Spot},
    tenancy::HOST,
    world::World,
};

/// Where he stands: beside Sibbe Hobbe, with the casks and the slate behind him and the room before
/// him.
pub const AT_THE_CASKS: Spot = Spot {
    at: Vec3::new(-230.625, WALK_Y, -333.625),
    looks: 185.0,
    seat: None,
};
/// So long nobody is to have wanted anything of the pot before he comes in.
const CALM_S: f64 = 20.0;
/// Who is on the way to the pot and this near wants something.
const COMES_M: f64 = 18.0;
/// Whose way ends so near the pot is on the way to it.
const AT_THE_POT_M: f64 = 1.6;
/// And so near it the player stands before it.
const PLAYER_AT_IT_M: f64 = 3.0;
/// He comes in from no further off than this: not from across the city.
const NEAR_M: f64 = 40.0;
/// So near one asks him, and with him before one.
const ASKS_M: f64 = 2.6;
const BEFORE_ONE_DEGREES: f64 = 80.0;
/// He points at whoever is in sight of him, and so near.
const POINTS_M: f64 = 15.0;
/// From this hour of the evening on he weeps at The Water Knows One, which is at ten.
const WEEPS_H: f64 = 4.0;
const LOOK_S: f64 = 0.5;

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Keeper {
    /// Since when nobody has wanted anything of the pot, in the engine's seconds.
    calm: Option<f64>,
    /// The evening that the rest is of.
    night: Option<i64>,
    /// Whom he has pointed out to the player, the last one last.
    pointed: Vec<ActorId>,
    wept: bool,
    next_look: f64,
}

/// What a press of a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Act {
    /// Ask him whom to sit down with.
    Whom,
}

fn host() -> ActorId {
    ActorId::from_raw(HOST)
}

/// Whether he stands by his casks.
pub(crate) fn is_by_the_casks(world: &World) -> bool {
    let him = host();
    world.evening.place(&him) == Some(AT_THE_CASKS) && is_there(world, &him)
}

/// Somebody he can send the player to, and the table that they are at.
#[derive(Debug, Clone, PartialEq)]
struct Pick {
    who: ActorId,
    place: &'static Place,
}

pub(super) fn chances(world: &World, player: &ActorId) -> Vec<Chance> {
    let him = host();
    let (Some(you), Some(they)) = (world.characters.get(player), world.characters.get(&him)) else {
        return Vec::new();
    };
    let near = is_by_the_casks(world)
        && world.evening.seats.player.is_none()
        && you.position_m().distance(they.position_m()) <= ASKS_M
        && sees(you, they, BEFORE_ONE_DEGREES)
        && !world.custody.is_held(player);
    if !near {
        return Vec::new();
    }
    // The room above and the slate have P and H before him, as in [`super::chances`], and the other
    // parts of the evening what they want. The seat comes after him, so it is asked as well.
    let lodging = crate::tenancy::chance(world);
    let pays = lodging
        .as_ref()
        .is_some_and(|it| it.act.is_some() || !it.line.is_empty());
    let asks = lodging.is_some_and(|it| it.aside.is_some());
    let others = [
        closing::chances(world, player),
        shove::chances(world, player),
        ring::chances(world, player),
        drinks::chances(world, player),
        seats::chances(world, player),
    ];
    let others = others.concat();
    let free = |key: &Key| {
        let taken = (*key == Key::P && pays) || (*key == Key::H && asks);
        !taken && !others.iter().any(|other| other.key == *key)
    };
    let Some(key) = [Key::H, Key::P, Key::E].into_iter().find(free) else {
        return Vec::new();
    };
    let chance = match whom(world).is_empty() {
        true => Chance::idle(key, "there is nobody with a free seat by them"),
        false => Chance::of(
            key,
            EveningAct::Keeper(Act::Whom),
            "ask Bertran whom to sit down with",
        ),
    };
    vec![chance]
}

/// Whom he would have the player sit down with, the best first: those who know the player, and those
/// who like to talk, at a table with a seat left. Whom he has pointed out already comes last.
fn whom(world: &World) -> Vec<Pick> {
    let Some(time) = world.current_time else {
        return Vec::new();
    };
    let evening = &world.evening;
    let night = night(time);
    let pointed = |who: &ActorId| evening.keeper.pointed.iter().position(|one| one == who);
    let mut all: Vec<(Option<usize>, f64, Pick)> = PLACES
        .iter()
        .filter(|place| !place.name.is_empty())
        .flat_map(|place| {
            let at_it = at_table(world, place);
            let free = place.end - place.first > at_it.len() && has_a_seat(world, place);
            at_it
                .into_iter()
                .filter(move |_| free)
                .map(move |who| (who, place))
        })
        .filter(|(who, _)| is_company(world, who))
        .map(|(who, place)| {
            let known = if evening.memory.knows(&who) { 2.0 } else { 0.0 };
            // He sees the room before him, and only hears of the others.
            let here = if place.room == Room::Taproom {
                0.4
            } else {
                0.0
            };
            let talks = lot(night, &format!("talks {who}"));
            (pointed(&who), known + here + talks, Pick { who, place })
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    all.into_iter().map(|(_, _, company)| company).collect()
}

/// A guest of the evening or somebody who knows the player, and no child.
fn is_company(world: &World, who: &ActorId) -> bool {
    let guest = world.evening.guests.all().any(|(guest, _)| guest == who);
    let grown = super::ale::is_grown(world, who);
    grown && (guest || world.evening.memory.knows(who))
}

/// Who sits at a table now.
fn at_table(world: &World, place: &Place) -> Vec<ActorId> {
    (place.first..place.end)
        .filter_map(|k| {
            let who = seats::taken_by(world, k)?;
            let there = how_far(world, who, seats::seat(k).at).is_some_and(|far| far < 0.5);
            let sits = there && !world.is_player(who) && !world.characters[who].is_walking();
            sits.then(|| who.clone())
        })
        .collect()
}

fn has_a_seat(world: &World, place: &Place) -> bool {
    (place.first..place.end).any(|k| seats::taken_by(world, k).is_none())
}

pub(super) fn act(world: &mut World, moment: &Moment, act: Act) -> Result<String, ActionError> {
    let Act::Whom = act;
    let him = host();
    let far = how_far(world, &him, world.characters[&moment.player].position_m());
    if !is_by_the_casks(world) || far.is_none_or(|far| far > ASKS_M + 1.0) {
        return Err(refusal("Bertran is not by his casks"));
    }
    let Some(Pick { who, place }) = whom(world).into_iter().next() else {
        return Err(refusal("there is nobody with a free seat by them"));
    };
    let keeper = &mut world.evening.keeper;
    keeper.pointed.retain(|one| *one != who);
    keeper.pointed.push(who.clone());
    let name = world.characters[&who].name().to_string();
    // He says who it is, so that the player knows them from then on.
    let player = world.characters.get_mut(&moment.player);
    if player.is_some_and(|player| player.state.knows.insert(who.clone())) {
        world.touch_public_state();
    }
    let sign = match points_at(world, &him, &who) {
        true => json!({"kind": "point", "to": who.as_str()}),
        false => json!({"kind": "nod", "to": moment.player.as_str()}),
    };
    let _ = apply_action(world, &him, "gesture", &sign);
    let today = night(moment.time);
    let known = world.evening.memory.before(&who, today);
    let known = known.map(|(_, days)| memory::when(days, moment.time));
    let told = format!(
        "Bertran shows you {name}, {}{}",
        where_it_is(place),
        known
            .as_ref()
            .map_or(String::new(), |when| format!(", whom you sat with {when}"))
    );
    let player = cap_first(&identify_ids(world, &him, &moment.player));
    let news = format!(
        "{player} asked you whom to sit down with. You thought of {name}, who sits {} and has a \
         free seat by them.",
        where_it_is(place)
    );
    if let Some(him) = world.characters.get_mut(&him) {
        him.notify_percept(news);
    }
    wants_a_word(world, &him);
    tell_player(world, told);
    Ok(format!("Bertran points out {who} to the player"))
}

/// Whether he can point at somebody from where he stands.
fn points_at(world: &World, him: &ActorId, who: &ActorId) -> bool {
    let at = world.characters[him].position_m();
    let near = how_far(world, who, at).is_some_and(|far| far <= POINTS_M);
    near && seats::is_in(world, who, Room::Taproom)
}

/// "at the dice table in the back room".
fn where_it_is(place: &Place) -> String {
    let room = match place.room {
        Room::Taproom => "",
        Room::Games => " in the games room",
        Room::Dance => " in the dance hall",
    };
    format!("{}{room}", place.name)
}

pub(super) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let Some(hour) = hours(moment.time) else {
        if world.evening.keeper != Keeper::default() {
            world.evening.keeper = Keeper::default();
        }
        return Vec::new();
    };
    let keeper = &mut world.evening.keeper;
    // A load can have taken the seconds back.
    let waits = keeper.next_look - moment.now;
    if waits > 0.0 && waits <= LOOK_S {
        return Vec::new();
    }
    keeper.next_look = moment.now + LOOK_S;
    let tonight = Some(night(moment.time));
    if keeper.night != tonight {
        keeper.night = tonight;
        keeper.pointed.clear();
        keeper.wept = false;
    }
    let mut lines: Vec<String> = in_and_out(world, round, moment).into_iter().collect();
    if hour >= WEEPS_H {
        lines.extend(weeps(world, moment));
    }
    lines
}

/// In when it is calm, and out to the pot when somebody wants something of it.
fn in_and_out(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    let him = host();
    let stalls = round.stalls().iter();
    let pot = stalls
        .filter(|stall| stall.vendor.as_ref() == Some(&him))
        .find(|stall| stall.site == "The Hungry Ox");
    let wanted = pot.is_some_and(|pot| is_wanted(world, pot, &moment.player));
    let is_in = world.evening.place_by(Part::Keeper, &him).is_some();
    let calm = &mut world.evening.keeper.calm;
    if wanted {
        *calm = None;
    } else if calm.is_none_or(|since| since > moment.now) {
        *calm = Some(moment.now);
    }
    let calm = calm.map_or(0.0, |since| moment.now - since);
    if moment.talks.as_ref() == Some(&him) {
        return None;
    }
    if is_in && wanted {
        let_go(world, Part::Keeper, &him);
        return Some("Bertran goes out to the pot".into());
    }
    let near = how_far(world, &him, AT_THE_CASKS.at).is_some_and(|far| far <= NEAR_M);
    if is_in || calm < CALM_S || !near || !round.has_a_moment(world, &him, moment.time) {
        return None;
    }
    send(world, Part::Keeper, &him, AT_THE_CASKS);
    Some("Bertran comes in to his casks".into())
}

/// Whether somebody stands before the pot, or is about to. So does the player in the lane.
fn is_wanted(world: &World, pot: &FoodStall, player: &ActorId) -> bool {
    let at = |far: f64| how_far(world, player, pot.pitch).is_some_and(|off| off <= far);
    !pot.queue.is_empty()
        || at(PLAYER_AT_IT_M) && !seats::is_in(world, player, Room::Taproom)
        || world.characters.values().any(|character| {
            let walk = character.state.movement.as_ref();
            let end = walk.and_then(|walk| walk.path.last());
            end.is_some_and(|end| {
                end.distance(pot.pitch) <= AT_THE_POT_M
                    && character.position_m().distance(pot.pitch) <= COMES_M
                    && character.id().as_str() != HOST
            })
        })
}

/// Late of an evening, when the room sings The Water Knows One, he sings it with them and weeps.
/// Once a night, for whoever is there to see it.
fn weeps(world: &mut World, moment: &Moment) -> Option<String> {
    if world.evening.keeper.wept || !is_by_the_casks(world) {
        return None;
    }
    let tune = music::heard_at(world, AT_THE_CASKS.at);
    if tune != Some((Company::Ox, Tune::TheWaterKnowsOne)) {
        return None;
    }
    world.evening.keeper.wept = true;
    let him = host();
    world.characters.get_mut(&him)?.remember_percept(
        "They played The Water Knows One. You sang the low part of it with the whole room, and wept.",
    );
    if seats::is_in(world, &moment.player, Room::Taproom) {
        tell_player(
            world,
            "Bertran sings the low part of The Water Knows One, and weeps",
        );
    }
    Some("Bertran weeps at The Water Knows One".into())
}

/// What he knows of his house when the player is in it, and nothing for anybody else.
pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    if actor.as_str() != HOST {
        return None;
    }
    let player = world.player_id()?;
    let time = world.current_time?;
    if !player_is_in(world, player) {
        return None;
    }
    let you = identify_ids(world, actor, player);
    let mut told = vec![match is_by_the_casks(world) {
        true => {
            "You stand by your casks under the slate, and the house is full of the evening. You \
                 know who sits where:"
                .to_string()
        }
        false => "It is evening in your house, and you know who sits where:".to_string(),
    }];
    for place in PLACES.iter().filter(|place| !place.name.is_empty()) {
        let names = names(world, &at_table(world, place));
        if names.is_empty() {
            continue;
        }
        let free = (place.first..place.end)
            .filter(|&k| seats::taken_by(world, k).is_none())
            .count();
        let free = match free {
            0 => "no seat left".to_string(),
            1 => "one seat free".to_string(),
            n => format!("{n} seats free"),
        };
        told.push(format!(
            "- {}: {}; {free}",
            where_it_is(place),
            listed(&names)
        ));
    }
    told.extend(what_they_drink(world));
    let sits: Option<Number> = world.evening.seats.player;
    if let Some(place) = sits.and_then(place_of) {
        told.push(format!("{} sits {}.", cap_first(&you), where_it_is(place)));
    }
    let best: Vec<ActorId> = whom(world).into_iter().take(3).map(|one| one.who).collect();
    if !best.is_empty() && sits.is_none() {
        told.push(format!(
            "If they ask whom to sit down with, good company tonight with a free seat by them: {}.",
            listed(&names(world, &best))
        ));
    }
    told.extend(the_evening_before(world, &you, night(time)));
    Some(told.join("\n"))
}

fn names(world: &World, who: &[ActorId]) -> Vec<String> {
    let all = who.iter();
    all.map(|who| world.characters[who].name().to_string())
        .collect()
}

/// What the guests of tonight drink as a rule: those who drink the same together.
fn what_they_drink(world: &World) -> Option<String> {
    let mut pots: BTreeMap<String, Vec<ActorId>> = BTreeMap::new();
    for (who, _) in world.evening.guests.all() {
        let here = world.evening.place(who).is_some() && is_there(world, who);
        if let Some(pot) = drinks::usual(world, who).filter(|_| here) {
            pots.entry(pot).or_default().push(who.clone());
        }
    }
    let pots = pots.iter();
    let pots: Vec<String> = pots
        .map(|(pot, who)| format!("{pot} for {}", listed(&names(world, who))))
        .collect();
    (!pots.is_empty()).then(|| format!("What they have as a rule: {}.", pots.join("; ")))
}

/// How it went for the player the evening before, as he saw it.
fn the_evening_before(world: &World, you: &str, tonight: i64) -> Option<String> {
    let went = world.evening.memory.went(tonight - 1)?;
    let with: Vec<ActorId> = went
        .with
        .iter()
        .filter(|who| who.as_str() != HOST && world.characters.contains_key(*who))
        .cloned()
        .collect();
    let mut told = format!(
        "Yesterday evening {you} was here too, until about {}",
        o_clock(went.until)
    );
    if !with.is_empty() {
        told.push_str(&format!(", with {}", listed(&names(world, &with))));
    }
    let mut did = Vec::new();
    if went.won + went.lost > 0 {
        did.push(format!(
            "won {} and lost {} of the games they played",
            number(went.won),
            number(went.lost)
        ));
    }
    match went.paid {
        0 => {}
        1 => did.push("paid for a round".into()),
        n => did.push(format!("paid for {n} rounds")),
    }
    if went.danced {
        did.push("danced".into());
    }
    if went.drunk >= memory::FAR_GONE {
        did.push("were far gone in drink".into());
    } else if went.drunk >= memory::MERRY {
        did.push("were merry with drink".into());
    }
    if !did.is_empty() {
        told.push_str(&format!(". They {}", listed(&did)));
    }
    told.push('.');
    Some(told)
}

pub(super) fn offers(_: &World, _: &ActorId) -> Vec<Offer> {
    Vec::new()
}

pub(super) fn take_up(_: &mut World, _: &ActorId, _: &str) -> Option<Result<String, ActionError>> {
    None
}

/// `evening keeper in` and `out`: he goes to his casks at once, or back to the pot.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    hours(moment.time).ok_or("it is not evening")?;
    let him = host();
    if !world.characters.contains_key(&him) {
        return Err("Bertran is not in the city".into());
    }
    match what {
        "in" => {
            send(world, Part::Keeper, &him, AT_THE_CASKS);
            Ok("Bertran comes in to his casks".into())
        }
        "out" => {
            let_go(world, Part::Keeper, &him);
            world.evening.keeper.calm = None;
            Ok("Bertran goes out to the pot".into())
        }
        other => Err(format!(
            "keeper {other:?}? There is `keeper in` and `keeper out`"
        )),
    }
}
