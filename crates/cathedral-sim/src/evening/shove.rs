//! Shoving the coin along the long board in the games room, for the next round and never for money.
//!
//! The board has nine beds, worth one to nine, and the farthest is worth most. Two shove by turns, one coin
//! each time, and what it is worth is settled where it stops. A coin on a line, short of the beds or over the
//! edge is worth nothing, and the first who has 31 to the point has won. Each has one coin lying, until they
//! shove the next, so that one can lie in the other's way.
//!
//! How a coin glides is in [`board`]. The player stands at the head of the board, turns the wheel for how hard,
//! looks at where it is to go, and shoves with E. H finds somebody to play with: one of the guests, who comes
//! over, stands by the line, and is as good at it as chance has made them, and worse when they have drunk.
//! Without anybody one shoves for the exercise. Whoever plays is told the rules and how it stands, and what
//! they say of it is their own.

pub mod board;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use self::board::{BEDS, Glide, Lies, RADIUS_M, START_X, STRENGTHS, Stroke, Worth};
use super::{
    Chance, EveningAct, Key, Moment, Offer, Part, ale,
    drinks::next_round_is_on,
    is_there, let_go, lot,
    memory::{Happened, happened},
    night, refusal,
    rooms::GAMES_STANDS,
    seats::{EDE_ROOKS, Room, is_in, seat},
    send, tell_player,
};
use crate::{
    character::Movement,
    error::ActionError,
    event::DomainEvent,
    gesture::GestureKind,
    ids::ActorId,
    perception::identify_ids,
    round::{Round, at_work::THE_LONG_BOARD, ox_room::Spot},
    world::World,
};

/// Whoever has so many, to the point, has won.
pub const OUT: u8 = 31;
/// What one does with `join_in` to play.
const WHAT: &str = "shove_the_coin";
/// Where the one who plays against the player comes to the long side of the board, and where they stand at the
/// line. The ways of the house end at the first, and the step from there is taken here ([`goes_to_the_line`]).
const THEIR_PLACE: Spot = GAMES_STANDS[1];
pub const AT_THE_LINE: Spot = Spot {
    at: THE_LONG_BOARD.at,
    ..THEIR_PLACE
};
/// So near the line they stand at it.
const AT_IT_M: f64 = 0.03;

/// From the press of the key until the coin leaves the line, and how long one looks at it when it lies.
pub const PUSH_S: f64 = 0.14;
const LOOKS_S: f64 = 0.7;
/// How long they look at how the coins lie, and how long they draw theirs back.
const STEPS_UP_S: f64 = 1.5;
pub const DRAWS_BACK_S: f64 = 0.9;
/// Whoever has not come to the board by then does not come, and nobody waits longer for the player.
const COMES_S: f64 = 75.0;
const WAITS_S: f64 = 45.0;
/// So long they stand there after a game, for another one.
const ANOTHER_S: f64 = 25.0;
/// From how far away somebody is asked to play, and may offer it.
const ASKS_M: f64 = 22.0;
const OFFERS_M: f64 = 5.0;
/// Nobody shoves further aside than that, which goes over the edge before the beds.
const MOST_ASIDE: f64 = 0.16;

/// Who has shoved, or is to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Player,
    Them,
}

impl Side {
    pub fn other(self) -> Self {
        match self {
            Self::Player => Self::Them,
            Self::Them => Self::Player,
        }
    }
}

/// How far a game has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// They are on their way to the board.
    Comes,
    /// It is the player's turn.
    Players,
    /// It is theirs: they look at it, and then draw the coin back.
    StepsUp,
    DrawsBack,
    /// A coin glides, or has just stopped.
    Glides,
    Won(Side),
}

/// A stroke that was made, and how many there had been.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Made {
    pub count: u32,
    pub by: Side,
    pub stroke: Stroke,
}

/// What a stroke was worth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fell {
    by: Side,
    worth: Worth,
    /// It would have been more than [`OUT`], and so was nothing.
    too_many: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Game {
    with: ActorId,
    /// The player's first.
    points: [u8; 2],
    phase: Phase,
    /// Since when that has been so, and since when the player has been away, in the engine's seconds.
    since: f64,
    away: Option<f64>,
}

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Shove {
    game: Option<Game>,
    /// The player wants somebody to play with.
    asks: bool,
    /// Who has said that they will play.
    agreed: Option<ActorId>,
    /// How hard the player's hand is set to shove, and how hard it last did.
    strength: Option<u8>,
    before: Option<u8>,
    /// Where the coin of each lies.
    coins: [Option<Lies>; 2],
    made: Option<Made>,
    /// When the coin of the last stroke lies still, and is counted.
    lies_at: Option<f64>,
    fell: Option<Fell>,
}

/// What a press of a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Act {
    Harder,
    Softer,
    /// Which way, to the left of straight on. The game says it as exactly as the player looks there
    /// ([`board::aim`]), and else it is by how they stand.
    Shove(Option<f64>),
    /// Somebody to play with, or the same one once more.
    Ask,
}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// The player has a hand on a coin at the line, and is to shove so hard.
    pub hand: Option<u8>,
    /// Where the coins lie, the player's first. During a stroke this is where they will.
    pub coins: [Option<Lies>; 2],
    pub made: Option<Made>,
    /// Who plays with the player, and how far they have come.
    pub with: Option<(ActorId, Phase)>,
    /// The points, the player's first.
    pub points: Option<[u8; 2]>,
}

impl Shove {
    fn index(side: Side) -> usize {
        match side {
            Side::Player => 0,
            Side::Them => 1,
        }
    }

    fn strength(&self) -> u8 {
        self.strength.unwrap_or(STRENGTHS / 2)
    }

    /// Whether the player's hand may be on a coin.
    fn is_the_players(&self) -> bool {
        let turn = self
            .game
            .as_ref()
            .is_none_or(|game| game.phase == Phase::Players);
        turn && self.lies_at.is_none()
    }

    /// Whom the player plays with.
    pub fn with(&self) -> Option<&ActorId> {
        self.game.as_ref().map(|game| &game.with)
    }

    /// The points, the player's first.
    pub fn points(&self) -> Option<[u8; 2]> {
        self.game.as_ref().map(|game| game.points)
    }

    fn turns_to(&mut self, phase: Phase, now: f64) {
        if let Some(game) = &mut self.game {
            (game.phase, game.since) = (phase, now);
        }
    }
}

/// Whether the player stands at the head of the board and looks along it.
fn at_the_head(world: &World, player: &ActorId) -> bool {
    let Some(who) = world.characters.get(player) else {
        return false;
    };
    world.evening.seats.player.is_none()
        && !world.custody.is_held(player)
        && is_in(world, player, Room::Games)
        && board::is_at_the_head(who.position_m(), who.facing_yaw())
}

/// Nobody is a stranger for a whole game, so the lines have their names.
fn name(world: &World, who: &ActorId) -> String {
    let who = world.characters.get(who);
    who.map_or_else(String::new, |who| who.name().to_string())
}

/// How hard the hand is set, beside the last time: that is what one learns by.
fn how_hard(shove: &Shove) -> String {
    let now = shove.strength();
    let Some(before) = shove.before else {
        return match now {
            0..=13 => "a gentle shove",
            14..=33 => "a middling shove",
            _ => "a hard shove",
        }
        .into();
    };
    match i16::from(now) - i16::from(before) {
        0 => "as hard as last time".into(),
        more @ 1.. => format!("{more} harder than last time"),
        less => format!("{} softer than last time", -less),
    }
}

/// What a coin that lies still was worth, in a few words.
fn in_words(fell: Fell) -> String {
    match fell.worth {
        Worth::Bed(bed) if fell.too_many => format!("{bed} is too many"),
        Worth::Bed(bed) => bed.to_string(),
        Worth::Short => "short of the beds".into(),
        Worth::OnALine => "on a line".into(),
        Worth::Over => "over the edge".into(),
    }
}

/// How it stands, for the player.
fn how_it_stands(world: &World, game: &Game) -> String {
    let [own, theirs] = game.points;
    let name = name(world, &game.with);
    let last = world.evening.shove.fell.map(|fell| match fell.by {
        Side::Player => format!("you: {}", in_words(fell)),
        Side::Them => format!("{name}: {}", in_words(fell)),
    });
    let score = format!("you have {own} and {name} {theirs}, of {OUT}");
    last.map_or_else(|| score.clone(), |last| format!("{last} · {score}"))
}

pub(super) fn chances(world: &World, player: &ActorId) -> Vec<Chance> {
    if !at_the_head(world, player) {
        return Vec::new();
    }
    let shove = &world.evening.shove;
    let act = |key, act, line: String| Chance::of(key, EveningAct::Shove(act), line);
    let mut all = Vec::new();
    if shove.is_the_players() {
        all.push(act(Key::E, Act::Shove(None), "shove the coin".into()));
        all.push(act(Key::Up, Act::Harder, how_hard(shove)));
        all.push(act(Key::Down, Act::Softer, String::new()));
    } else {
        // Nothing else has the hand meanwhile.
        let waits = match &shove.game {
            Some(game) if game.phase == Phase::Comes => {
                format!("{} comes to the board", name(world, &game.with))
            }
            Some(game) if matches!(game.phase, Phase::StepsUp | Phase::DrawsBack) => {
                format!("{} is to shove", name(world, &game.with))
            }
            _ => String::new(),
        };
        all.push(Chance::idle(Key::E, waits));
    }
    match &shove.game {
        Some(game) => {
            if let Phase::Won(_) = game.phase {
                all.push(act(Key::H, Act::Ask, "play another game".into()));
            }
            if game.phase != Phase::Comes {
                all.push(Chance::idle(Key::P, how_it_stands(world, game)));
            }
        }
        None => {
            if !shove.asks && super::player_is_in(world, player) {
                let line = "find somebody to play for the next round";
                all.push(act(Key::H, Act::Ask, line.into()));
            }
            if let Some(fell) = shove.fell {
                all.push(Chance::idle(
                    Key::P,
                    format!("the last one: {}", in_words(fell)),
                ));
            }
        }
    }
    all
}

pub(super) fn act(world: &mut World, moment: &Moment, act: Act) -> Result<String, ActionError> {
    if !at_the_head(world, &moment.player) {
        return Err(refusal("you do not stand at the head of the long board"));
    }
    let shove = &mut world.evening.shove;
    match act {
        Act::Harder | Act::Softer => {
            let now = shove.strength();
            let to = match act {
                Act::Harder => (now + 1).min(STRENGTHS - 1),
                _ => now.saturating_sub(1),
            };
            shove.strength = Some(to);
            Ok(format!("the player's hand is set at {to}"))
        }
        Act::Shove(way) => {
            if !shove.is_the_players() {
                return Err(refusal("it is not your turn"));
            }
            let strength = shove.strength();
            shove.before = Some(strength);
            let who = &world.characters[&moment.player];
            let way = way.filter(|way| way.is_finite());
            let way = way.unwrap_or_else(|| board::aim(who.position_m(), who.facing_yaw()));
            let speed = board::speed_of(strength);
            Ok(stroke(world, moment, Side::Player, speed, way))
        }
        Act::Ask => match &shove.game {
            Some(Game {
                phase: Phase::Won(side),
                ..
            }) => {
                // Whoever lost begins.
                let first = side.other();
                begin(world, first, moment.now);
                Ok("another game is begun".into())
            }
            Some(_) => Err(refusal("you play already")),
            None => {
                shove.asks = true;
                Ok("the player asks round for somebody to play with".into())
            }
        },
    }
}

/// How the board is tonight.
fn wood(moment: &Moment) -> f64 {
    0.95 + 0.1 * lot(night(moment.time), "the long board is waxed")
}

/// A number of the bell curve, by the lot, and never further out than most ever are.
fn strays(night: i64, of: &str) -> f64 {
    let [a, b] = ["a", "b"].map(|k| lot(night, &format!("{of} {k}")));
    let out = (-2.0 * (1.0 - a).ln()).sqrt() * (std::f64::consts::TAU * b).cos();
    out.clamp(-2.6, 2.6)
}

/// A coin goes off from the line.
fn stroke(world: &mut World, moment: &Moment, by: Side, speed: f64, way: f64) -> String {
    let count = world.evening.shove.made.map_or(0, |made| made.count) + 1;
    let (mut speed, mut way) = (speed, way);
    if by == Side::Player {
        // The hand of somebody who has drunk does not do quite what it is told.
        let drunk = ((ale::felt(world, &moment.player) - 0.2) / 0.8).clamp(0.0, 1.0);
        let stray = |what| strays(night(moment.time), &format!("the hand {what} {count}"));
        speed *= 1.0 + 0.05 * drunk * stray("strays");
        way += 0.03 * drunk * stray("swerves");
    }
    let shove = &mut world.evening.shove;
    let (own, other) = (Shove::index(by), Shove::index(by.other()));
    let stroke = Stroke {
        speed,
        way: way.clamp(-MOST_ASIDE, MOST_ASIDE),
        // What lies in the gutter is in nobody's way.
        other: shove.coins[other]
            .filter(|coin| !coin.over)
            .map(|coin| coin.at),
        wood: wood(moment),
    };
    let glide = Glide::of(&stroke);
    let [end, others] = glide.ends();
    shove.coins[own] = end;
    if others.is_some() {
        shove.coins[other] = others;
    }
    shove.made = Some(Made { count, by, stroke });
    shove.lies_at = Some(moment.now + PUSH_S + glide.seconds() + LOOKS_S);
    shove.turns_to(Phase::Glides, moment.now);
    let worth = end.map(board::worth);
    format!("{by:?} shoves at {speed:.3} m/s, {way:.3} aside: {worth:?}")
}

/// A new game with whoever is at the board.
fn begin(world: &mut World, first: Side, now: f64) {
    let shove = &mut world.evening.shove;
    shove.coins = [None; 2];
    shove.fell = None;
    if let Some(game) = &mut shove.game {
        game.points = [0; 2];
    }
    let phase = match first {
        Side::Player => Phase::Players,
        Side::Them => Phase::StepsUp,
    };
    shove.turns_to(phase, now);
}

pub(super) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let mut lines = Vec::new();
    let shove = &mut world.evening.shove;
    if let Some(at) = shove.lies_at {
        // A load can have taken the seconds to anywhere, and then it lies already.
        if !(0.0..=12.0).contains(&(at - moment.now)) {
            shove.lies_at = None;
            lines.extend(counts(world, moment));
        }
    }
    if !super::is_on(moment.time) {
        if world.evening.shove.game.is_some() || world.evening.shove.asks {
            over(world, None, &mut lines);
        }
        return lines;
    }
    if world.evening.shove.game.is_some() {
        plays(world, moment, &mut lines);
    } else {
        finds_somebody(world, round, moment, &mut lines);
    }
    lines
}

/// The coin lies still, and is counted once, where it is.
fn counts(world: &mut World, moment: &Moment) -> Option<String> {
    let shove = &mut world.evening.shove;
    let by = shove.made?.by;
    let worth = board::worth(shove.coins[Shove::index(by)]?);
    let mut fell = Fell {
        by,
        worth,
        too_many: false,
    };
    let Some(game) = &mut shove.game else {
        shove.fell = Some(fell);
        return None;
    };
    let points = &mut game.points[Shove::index(by)];
    if let Worth::Bed(bed) = worth {
        fell.too_many = *points + bed > OUT;
        if !fell.too_many {
            *points += bed;
        }
    }
    let (points, with) = (game.points, game.with.clone());
    shove.fell = Some(fell);
    let line = format!("{by:?} has {worth:?}, and it stands {points:?} against {with}");
    if points[Shove::index(by)] == OUT {
        won(world, moment, by, &with);
        return Some(format!("{line}: won"));
    }
    let next = match by {
        Side::Player => Phase::StepsUp,
        Side::Them => Phase::Players,
    };
    shove.turns_to(next, moment.now);
    let good = matches!(worth, Worth::Bed(6..)) && !fell.too_many;
    let shown = match by {
        Side::Player if good => Some(GestureKind::Nod),
        Side::Them if !good && !matches!(worth, Worth::Bed(_)) => Some(GestureKind::ShakeHead),
        Side::Them if fell.too_many => Some(GestureKind::Shrug),
        _ => None,
    };
    if let Some(kind) = shown {
        shows(world, &with, kind, moment);
    }
    Some(line)
}

/// A small movement that says how they take it. It is only to be seen, and nobody is told of it.
fn shows(world: &mut World, who: &ActorId, kind: GestureKind, moment: &Moment) {
    let Some(character) = world.characters.get(who) else {
        return;
    };
    let at = character.position_m();
    world.emit(DomainEvent::gesture(
        who.clone(),
        None,
        kind.as_verb(),
        at,
        vec![moment.player.clone()],
    ));
}

fn won(world: &mut World, moment: &Moment, side: Side, with: &ActorId) {
    world.evening.shove.turns_to(Phase::Won(side), moment.now);
    let [own, theirs] = world.evening.shove.points().unwrap_or_default();
    let they = name(world, with);
    let (loser, what, line, kind) = match side {
        Side::Player => (
            with,
            Happened::PlayerWon,
            format!("You have won, {own} to {theirs}. The next round is on {they}."),
            GestureKind::Bow,
        ),
        Side::Them => (
            &moment.player,
            Happened::TheyWon,
            format!("{they} has won, {theirs} to {own}. The next round is on you."),
            GestureKind::Nod,
        ),
    };
    next_round_is_on(world, loser);
    happened(world, with, what);
    tell_player(world, line);
    shows(world, with, kind, moment);
    let you = identify_ids(world, with, &moment.player);
    let heard = match side {
        Side::Player => format!(
            "You have lost the game of shoving the coin to {you}, {theirs} to {own}. By the custom of the \
             board you stand the next round."
        ),
        Side::Them => format!(
            "You have won the game of shoving the coin against {you}, {theirs} to {own}. By the custom of \
             the board they stand the next round."
        ),
    };
    if let Some(with) = world.characters.get_mut(with) {
        with.notify_percept(heard);
    }
}

/// The game is over, or came to nothing, and whoever was there goes back to where they were.
fn over(world: &mut World, told: Option<String>, lines: &mut Vec<String>) {
    let shove = &mut world.evening.shove;
    shove.asks = false;
    shove.agreed = None;
    shove.coins = [None; 2];
    shove.fell = None;
    if let Some(game) = shove.game.take() {
        let_go(world, Part::Shove, &game.with);
        lines.push(format!("{} leaves the long board", game.with));
    }
    if let Some(told) = told {
        tell_player(world, told);
    }
}

/// What goes on between two strokes.
fn plays(world: &mut World, moment: &Moment, lines: &mut Vec<String>) {
    let Some(game) = world.evening.shove.game.clone() else {
        return;
    };
    let (with, now) = (&game.with, moment.now);
    let they = name(world, with);
    // Something that comes before a game has them now, or they are not here at all.
    let sent = world.evening.place_by(Part::Shove, with);
    if sent.is_none() || world.evening.place(with) != sent || !world.characters.contains_key(with) {
        over(world, Some(format!("{they} has to leave the game.")), lines);
        return;
    }
    let near = world.characters.get(&moment.player).is_some_and(|player| {
        is_in(world, &moment.player, Room::Games) && board::from_the_head(player.position_m()) < 4.0
    });
    // The seconds can be others after a load. Then it all counts from now.
    let gone = |since: f64| match now - since {
        gone if (0.0..600.0).contains(&gone) => gone,
        _ => 0.0,
    };
    if gone(game.since) == 0.0 && game.since != now {
        world.evening.shove.turns_to(game.phase, now);
    }
    let away = match (near, game.away) {
        (true, _) => None,
        (false, Some(since)) if (0.0..600.0).contains(&(now - since)) => Some(since),
        (false, _) => Some(now),
    };
    if let Some(game) = &mut world.evening.shove.game {
        game.away = away;
    }
    if away.is_some_and(|since| now - since > WAITS_S) {
        let told = super::player_is_in(world, &moment.player)
            .then(|| format!("{they} has left the long board."));
        over(world, told, lines);
        return;
    }
    let here = goes_to_the_line(world, with);
    match game.phase {
        Phase::Comes if here => begin(world, Side::Player, now),
        Phase::Comes if gone(game.since) > COMES_S => {
            over(
                world,
                Some(format!("{they} does not come after all.")),
                lines,
            );
        }
        // They look on until the player is back.
        Phase::StepsUp if here && near && gone(game.since) > STEPS_UP_S => {
            world.evening.shove.turns_to(Phase::DrawsBack, now);
        }
        Phase::DrawsBack if here && gone(game.since) > DRAWS_BACK_S => {
            let (speed, way) = their_stroke(world, moment, with, game.points[1]);
            lines.push(stroke(world, moment, Side::Them, speed, way));
        }
        Phase::Won(_) if gone(game.since) > ANOTHER_S => over(world, None, lines),
        _ => {}
    }
}

/// The last step from where the ways end up to the line, and whether they stand there. They are wanted where they
/// are for as long as it takes, so that nothing else walks them.
fn goes_to_the_line(world: &mut World, who: &ActorId) -> bool {
    let sent = world.evening.place_by(Part::Shove, who);
    if sent == Some(THEIR_PLACE) && !is_there(world, who) {
        return false;
    }
    let Some(character) = world.characters.get_mut(who) else {
        return false;
    };
    let at = character.position_m();
    let there = at.distance(AT_THE_LINE.at) <= AT_IT_M;
    if !there && !character.is_walking() {
        character.state.movement = Some(Movement {
            exact_local: true,
            path: vec![AT_THE_LINE.at],
            speed: 0.0,
            gait_phase: character
                .state
                .movement
                .as_ref()
                .map_or(0.0, |walk| walk.gait_phase),
            patrol: None,
            choke_wait: 0.0,
        });
    }
    let here = there && !character.is_walking();
    let turned = (character.facing_yaw() - AT_THE_LINE.yaw()).cos() > 0.99;
    let to = Spot {
        at: if here { AT_THE_LINE.at } else { at },
        ..AT_THE_LINE
    };
    if sent != Some(to) {
        send(world, Part::Shove, who, to);
    }
    here && turned
}

/// How far somebody's coin strays from where they want it, in metres: each has a hand of their own, and the ale
/// makes it worse.
fn their_hand(world: &World, who: &ActorId) -> f64 {
    let skill = lot(0, &format!("the hand of {who} at the long board"));
    (0.095 - 0.040 * skill) * (1.0 + 1.3 * ale::felt(world, who))
}

/// Which bed they try for, and how the coin goes off then: nearly as they wanted it.
fn their_stroke(world: &World, moment: &Moment, who: &ActorId, points: u8) -> (f64, f64) {
    let shove = &world.evening.shove;
    let (night, wood) = (night(moment.time), wood(moment));
    let count = shove.made.map_or(0, |made| made.count);
    let bed = match OUT - points {
        left @ 1..=BEDS => left,
        // The best ones, and what can still be made up for after it.
        left => (9 - (lot(night, &format!("{who} tries {count}")) * 3.0) as u8).min(left),
    };
    let to = board::middle_of(bed);
    let lies = shove.coins[0].filter(|coin| !coin.over).map(|coin| coin.at);
    let hits = |way: f64| {
        lies.is_some_and(|[x, z]| {
            let passes = (START_X - x) * way.tan();
            x > to - RADIUS_M && (passes - z).abs() < 2.0 * RADIUS_M + 0.012
        })
    };
    let ways = [0.0, 0.02, -0.02, 0.035, -0.035].into_iter();
    let way = ways.clone().find(|way| !hits(*way)).unwrap_or_default();
    let hand = their_hand(world, who);
    let stray = |what| strays(night, &format!("{who} {what} {count}"));
    let x = (to + hand * stray("strays")).clamp(board::END_X - 0.3, board::LINE_X - 1.0);
    let way = way + 0.10 * hand * stray("swerves");
    (board::speed_to(x, way, wood), way)
}

/// Whether somebody would play: a guest of the evening, who is grown and has sat down. Ede Rook sees to it that
/// nobody is cheated, and plays with nobody.
fn would_play(world: &World, who: &ActorId) -> bool {
    let sits = world.evening.place_by(Part::Guests, who);
    sits.is_some_and(|sits| sits != seat(EDE_ROOKS))
        && world.evening.place(who) == sits
        && ale::is_grown(world, who)
        && is_there(world, who)
}

/// Somebody gets up and comes over to play, when the player has asked or they have said that they will.
fn finds_somebody(world: &mut World, round: &Round, moment: &Moment, lines: &mut Vec<String>) {
    let shove = &world.evening.shove;
    let who = if let Some(who) = shove.agreed.clone() {
        // Whoever has said so gets up when they have talked to the end.
        if moment.talks.as_ref() == Some(&who) {
            return;
        }
        world.evening.shove.agreed = None;
        would_play(world, &who).then_some(who)
    } else if shove.asks {
        let Some(at) = world
            .characters
            .get(&moment.player)
            .map(|who| who.position_m())
        else {
            return;
        };
        let all = world.evening.sent_by(Part::Guests);
        all.filter(|(who, _)| {
            would_play(world, who)
                && moment.talks.as_ref() != Some(who)
                && round.has_a_moment(world, who, moment.time)
        })
        .filter_map(|(who, spot)| {
            let far = spot.at.distance(at);
            // Whoever sits in this room has seen that the player wants to play.
            let elsewhere = !is_in(world, who, Room::Games);
            (far < ASKS_M).then_some((elsewhere, far, who))
        })
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(.., who)| who.clone())
    } else {
        return;
    };
    let asked = std::mem::take(&mut world.evening.shove.asks);
    let Some(who) = who else {
        if asked {
            tell_player(world, "Nobody here has a mind to play now.");
        }
        return;
    };
    comes(world, &who, moment.now);
    let they = name(world, &who);
    tell_player(
        world,
        format!("{they} will play you for the next round, and comes to the long board."),
    );
    lines.push(format!("{who} comes to the long board"));
}

fn comes(world: &mut World, who: &ActorId, now: f64) {
    send(world, Part::Shove, who, THEIR_PLACE);
    let shove = &mut world.evening.shove;
    shove.coins = [None; 2];
    shove.fell = None;
    shove.game = Some(Game {
        with: who.clone(),
        points: [0; 2],
        phase: Phase::Comes,
        since: now,
        away: None,
    });
}

/// The rules, as facts. Each finds their own words for them.
const RULES: &str = "How it is played at the long board: two shove a coin each by turns from the line at the \
    head, along the waxed oak towards nine beds marked with lines across the far end. The nearest bed is worth \
    1 and the farthest 9. A coin that touches a line, stops short of the beds or goes over the edge is worth \
    nothing. The first to have 31 to the point has won, and a shove that would make it more counts for nothing. \
    One may knock the other's coin aside. One plays for the next round of ale, and never for money.";

pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let shove = &world.evening.shove;
    let game = shove.game.as_ref()?;
    let player = world.player_id()?;
    let [own, theirs] = game.points;
    let you = identify_ids(world, actor, player);
    if *actor != game.with {
        let sees = is_in(world, actor, Room::Games) && is_in(world, player, Room::Games);
        let plays = !matches!(game.phase, Phase::Comes | Phase::Won(_));
        return (sees && plays).then(|| {
            let they = identify_ids(world, actor, &game.with);
            format!(
                "At the long board in this room {you} and {they} shove the coin for the next round: {own} to \
                 {theirs}, and {OUT} wins."
            )
        });
    }
    let now = match game.phase {
        Phase::Comes => format!(
            "You have said that you will shove the coin with {you} on the long board in the games room, and \
             are on your way there."
        ),
        Phase::Won(side) => {
            let (who, loser) = match side {
                Side::Player => ("they", "you stand"),
                Side::Them => ("you", "they stand"),
            };
            format!(
                "You stand at the long board with {you}, and {who} have just won: you have {theirs} and they \
                 {own}. By the custom of the board {loser} the next round."
            )
        }
        _ => {
            let turn = match game.phase {
                Phase::Players => "It is their turn.",
                Phase::Glides => "A coin is on its way along the board.",
                _ => "It is your turn, and your hand is on the coin.",
            };
            let last = shove.fell.map(|fell| {
                let whose = match fell.by {
                    Side::Player => "Their",
                    Side::Them => "Your",
                };
                let worth = match fell.worth {
                    Worth::Bed(bed) if fell.too_many => {
                        format!(
                            "lay in the bed for {bed}, which is too many, and counted for nothing"
                        )
                    }
                    Worth::Bed(bed) => format!("lay in the bed for {bed}"),
                    Worth::Short => "stopped short of the beds".into(),
                    Worth::OnALine => "stopped on a line".into(),
                    Worth::Over => "went over the edge".into(),
                };
                format!(" {whose} last coin {worth}.")
            });
            format!(
                "You stand at the long board in The Hungry Ox and shove the coin with {you}, for the next \
                 round. You have {theirs} and they {own}. {turn}{}",
                last.unwrap_or_default()
            )
        }
    };
    Some(format!("{now}\n{RULES}"))
}

pub(super) fn offers(world: &World, actor: &ActorId) -> Vec<Offer> {
    let shove = &world.evening.shove;
    let free = shove.game.is_none() && shove.agreed.is_none();
    let near = || {
        let player = world.player_id()?;
        let at = world.characters.get(player)?.position_m();
        let far = super::how_far(world, actor, at)?;
        Some(super::player_is_in(world, player) && far < OFFERS_M)
    };
    if !free || !would_play(world, actor) || near() != Some(true) {
        return Vec::new();
    }
    vec![Offer {
        what: WHAT,
        does: "go to the long board in the games room and shove the coin there with the stranger, for the next \
               round of ale and never for money"
            .into(),
    }]
}

pub(super) fn take_up(
    world: &mut World,
    actor: &ActorId,
    what: &str,
) -> Option<Result<String, ActionError>> {
    (what == WHAT).then(|| {
        world.evening.shove.agreed = Some(actor.clone());
        Ok("You will shove the coin with them on the long board, and go there when this talk is over.".into())
    })
}

/// Who stands at the line of the board to play against the player, and whether their hand is on the coin.
pub fn at_the_line(world: &World) -> Option<(&ActorId, bool)> {
    let game = world.evening.shove.game.as_ref()?;
    let here = world.evening.place(&game.with) == Some(AT_THE_LINE);
    let hand = match game.phase {
        Phase::StepsUp | Phase::DrawsBack => true,
        Phase::Glides => world.evening.shove.made?.by == Side::Them,
        _ => false,
    };
    here.then_some((&game.with, hand))
}

pub(super) fn view(world: &World, player: &ActorId) -> View {
    let shove = &world.evening.shove;
    let hand = shove.is_the_players() && at_the_head(world, player);
    let game = shove.game.as_ref();
    View {
        hand: hand.then(|| shove.strength()),
        coins: shove.coins,
        made: shove.made,
        with: game.map(|game| (game.with.clone(), game.phase)),
        points: game.map(|game| game.points),
    }
}

/// `evening shove play` finds somebody as H does, and `play gw4ld` has that one come. `hand 30` sets how hard,
/// and `points 24 28` how it stands, with the player's first.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    let words: Vec<&str> = what.split_whitespace().collect();
    let number = |word: &str, most: u8| {
        let number = word.parse::<u8>().ok().filter(|number| *number < most);
        number.ok_or_else(|| format!("{word:?} is no number under {most}"))
    };
    match words[..] {
        ["play"] => {
            world.evening.shove.asks = true;
            Ok("the player asks for somebody to play with".into())
        }
        ["play", who] => {
            let who = ActorId::from_raw(who);
            if !world.characters.contains_key(&who) || !ale::is_grown(world, &who) {
                return Err(format!("{who} plays with nobody"));
            }
            over(world, None, &mut Vec::new());
            comes(world, &who, moment.now);
            Ok(format!("{who} comes to the long board"))
        }
        ["hand", how] => {
            let strength = number(how, STRENGTHS)?;
            world.evening.shove.strength = Some(strength);
            Ok(format!("the player's hand is set at {strength}"))
        }
        ["points", own, theirs] => {
            let points = [number(own, OUT)?, number(theirs, OUT)?];
            let game = world.evening.shove.game.as_mut().ok_or("nobody plays")?;
            game.points = points;
            Ok(format!("it stands {points:?}"))
        }
        _ => Err(format!(
            "shove {what:?}? There are `play`, `hand` and `points`"
        )),
    }
}
