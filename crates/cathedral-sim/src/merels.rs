//! The game scratched in the stone where the Cut leaves the Tallage
//! (`features/implemented/kvarnspelet.md`): nine white pebbles against nine chips of red
//! tile.
//!
//! The player has the pebbles and the street has the tiles. Whoever works or
//! passes near walks up to the stone and answers, on their own feet and by the
//! rules of [`board`], and only while the player is more than [`WATCHED_M`]
//! away. Nothing on the HUD says how the game goes. People know, all of them
//! the same ([`sheet_lines`]), and the code refuses what they would
//! ([`Refusal`]).
//!
//! While the player leaves it alone the street's own game lies there
//! ([`street`]), and costs nothing.

pub mod board;
mod mind;
pub mod street;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    character::Character,
    clock::WorldTime,
    error::{ActionError, ActionErrorCode},
    event::DomainEvent,
    gesture::GestureKind,
    ids::ActorId,
    math::Vec3,
    perception::{cap_first, identify_ids},
    round::Round,
    world::World,
};

pub use board::{LINES, Match, Outcome, Place, Point, Pos, Refusal, Side, Turn};
use street::Picture;

/// The middle of the board, as the render has it, `[x, z]`.
pub const STONE_XZ: [f64; 2] = [-208.08, 22.86];
/// Where whoever answers stands, on the side away from the Cut.
pub const STAND_XZ: [f64; 2] = [-207.35, 22.86];
/// How near one has to be to reach the men.
pub const HAND_M: f64 = 2.0;
/// Nothing on the stone is touched by others while the player is this near.
pub const WATCHED_M: f64 = 15.0;
/// How near one has to be to see how the men stand.
const SIGHT_M: f64 = 12.0;
/// How far somebody comes to answer.
const CALL_M: f64 = 60.0;
/// Those who would have seen who it was that bent over the stone.
const SEEN_M: f64 = 25.0;
/// How long somebody is given to come, in seconds, before another is asked,
/// and how long they are then left in peace.
const COME_S: f64 = 120.0;
const PEACE_S: f64 = 180.0;
/// How long one stands bent over the stone.
const BENT_S: f64 = 2.5;
/// A game the player has not touched for so many days is the street's again.
const LEFT_ALONE_DAYS: f64 = 2.0;
/// At most one in so many seconds speaks up about a move that is none.
const SPEAK_UP_S: f64 = 30.0;
/// For half a game hour a try is news to whoever can see the stone.
const NEWS_DAYS: f64 = 0.5 / 24.0;

/// Who answers with the tiles when they are near, and how many turns ahead
/// they look. All are of the shipped cast, and there at some hour every day.
pub const REGULARS: [(&str, u8); 9] = [
    ("p000s", 2), // Hamel Clove, at the hoist
    ("p000r", 1), // Dunstan Galt, at the hoist
    ("p004s", 2), // Osanne Sedge, at the pawnshop
    ("p002r", 1), // Hamel Quern, who goes by with cloth
    ("dbskl", 3), // Bertran Skell, the butcher
    ("bnrse", 3), // Rohese Sedge, the grocer with one true measure
    ("bnawr", 3), // Aubin Wren, who makes weights
    ("p007v", 2), // Idonea Dunn, the ostler, at night
    ("p001b", 1), // Bertran Rasp, the rag-picker, at night
];

/// What lies on the stone and who has been at it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Merels {
    /// What the street's own game shows, held while the player is near.
    shown: Option<Picture>,
    /// The player's game, once they have touched it.
    game: Option<Played>,
    /// Who is on the way to answer.
    caller: Option<Caller>,
    /// Who did not come, and until when nobody asks them again.
    passed_over: BTreeMap<ActorId, f64>,
    /// The last thing the player tried that was no move.
    tried: Option<Tried>,
    spoken_up_at: Option<f64>,
    answered: Option<Answered>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Played {
    game: Match,
    /// The game-day instant the player last touched it.
    touched: f64,
    /// Where the street's last man was put down, until the player moves.
    fresh: Option<Point>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Caller {
    id: ActorId,
    since: f64,
    bent: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Tried {
    hand: Hand,
    why: Refusal,
    days: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Answered {
    who: ActorId,
    /// `None` when they swept the stone after a game that was over.
    turn: Option<Turn>,
    days: f64,
    seen_by: BTreeSet<ActorId>,
}

/// What the player's hand does on the stone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hand {
    /// Lay a pebble from the heap.
    Lay(Point),
    /// Put the man lifted from one point down on another.
    Move(Point, Point),
    /// Take the man on a point.
    Take(Point),
    /// Sweep the stone and begin again.
    Sweep,
}

/// Whose turn it is, as far as anybody looking at the stone can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Now {
    Pebbles,
    /// The pebbles' turn is made but not done: a man is owed.
    PebblesOwed,
    Tiles,
    Over(Outcome),
}

/// What the render draws ([`crate::engine::EngineMessage::Merels`]).
#[derive(Debug, Clone, PartialEq)]
pub struct MerelsView {
    /// Even ones are pebbles and odd ones tiles.
    pub men: [Place; 18],
    pub now: Now,
    /// The tile that was put down since the player last moved.
    pub fresh: Option<Point>,
}

impl MerelsView {
    /// The afternoon of a city where no engine runs.
    pub fn without_a_clock() -> Self {
        Self::of(&Picture::WITHOUT_A_CLOCK.replay(), None)
    }

    fn of(game: &Match, fresh: Option<Point>) -> Self {
        Self {
            men: *game.men(),
            now: now(game),
            fresh,
        }
    }
}

fn now(game: &Match) -> Now {
    match (game.outcome(), game.turn()) {
        (Some(outcome), _) => Now::Over(outcome),
        (None, Side::White) if game.owes() => Now::PebblesOwed,
        (None, Side::White) => Now::Pebbles,
        (None, Side::Red) => Now::Tiles,
    }
}

impl Merels {
    /// What lies on the stone, or `None` before the clock has run.
    pub fn view(&self) -> Option<MerelsView> {
        match &self.game {
            Some(played) => Some(MerelsView::of(&played.game, played.fresh)),
            None => Some(MerelsView::of(&self.shown?.replay(), None)),
        }
    }

    /// The game that lies there, the player's or the street's.
    fn lying(&self) -> Option<Match> {
        match &self.game {
            Some(played) => Some(played.game.clone()),
            None => Some(self.shown?.replay()),
        }
    }

    /// Whether the player has a game going here.
    pub fn is_the_players(&self) -> bool {
        self.game.is_some()
    }
}

fn stone() -> Vec3 {
    Vec3::new(STONE_XZ[0], crate::nav::WALK_Y, STONE_XZ[1])
}

fn stand() -> Vec3 {
    Vec3::new(STAND_XZ[0], crate::nav::WALK_Y, STAND_XZ[1])
}

/// How far somebody is from the middle of the stone, over the ground.
fn from_stone(at: Vec3) -> f64 {
    (at.x - STONE_XZ[0]).hypot(at.z - STONE_XZ[1])
}

// --------------------------------------------------------------------------- //
// The player's hand
// --------------------------------------------------------------------------- //

/// What came of a try: what to tell the player, and who saw it and may have a
/// word to say about it.
pub(crate) struct Came {
    pub said: Result<String, ActionError>,
    pub onlooker: Option<ActorId>,
}

/// The player's hand on the stone. It takes up the pebbles where they lie, the
/// street's game or their own, and a try that is no move leaves everything as
/// it was.
pub(crate) fn play(world: &mut World, player: &ActorId, hand: Hand, now: f64) -> Came {
    let refuse = |code, text: &str| Came {
        said: Err(ActionError::new(code, text)),
        onlooker: None,
    };
    let Some(at) = world.characters.get(player).map(Character::position_m) else {
        return refuse(ActionErrorCode::UnknownActor, "nobody is there");
    };
    if from_stone(at) > HAND_M {
        return refuse(
            ActionErrorCode::OutOfRange,
            "You are too far from the stone.",
        );
    }
    let days = world.current_time.map_or(0.0, |time| time.game_days());
    let merels = &mut world.merels;
    let mut game = merels.lying().unwrap_or_default();
    let tried = match hand {
        Hand::Lay(to) => game.step(Side::White, None, to),
        Hand::Move(from, to) => game.step(Side::White, Some(from), to),
        Hand::Take(point) => game.take(Side::White, point),
        Hand::Sweep => {
            game = Match::default();
            Ok(())
        }
    };
    if let Err(why) = tried {
        merels.tried = Some(Tried { hand, why, days });
        let onlooker = speak_up(world, player, hand, why, now);
        return Came {
            said: Err(ActionError::new(ActionErrorCode::InvalidAction, told(why))),
            onlooker,
        };
    }
    merels.tried = None;
    merels.caller = None;
    let said = match (hand, self::now(&game)) {
        (Hand::Sweep, _) => "You sweep the stone. The pebbles begin.",
        (_, Now::Over(Outcome::Won(Side::White))) => "The tiles are beaten.",
        (_, Now::Over(Outcome::Nobody)) => "Nobody has won this one.",
        (Hand::Take(_), _) => "You take the tile off the board.",
        (Hand::Lay(_), _) => "You lay a pebble.",
        (Hand::Move(..), _) => "You move a pebble.",
    };
    merels.game = Some(Played {
        game,
        touched: days,
        fresh: None,
    });
    Came {
        said: Ok(said.to_string()),
        onlooker: None,
    }
}

/// What the player is told. Never the rule: that is for people to say.
fn told(why: Refusal) -> &'static str {
    match why {
        Refusal::NotYourTurn => "It is the tiles' turn, and nobody answers while you stand here.",
        Refusal::Over => "This game is over.",
        Refusal::Occupied => "That point is taken.",
        Refusal::NoneToLay => "There is no pebble left in the heap.",
        Refusal::NobodyThere => "There is no tile on that point.",
        Refusal::OwesATake => {
            "You are not done with your turn. Somebody hereabouts can tell you what is left of it."
        }
        _ => "That is no move in this game. Somebody hereabouts can tell you how it goes.",
    }
}

/// Whether a try shows that somebody does not know how the game goes, and not
/// only that their hand slipped.
fn shows(why: Refusal) -> bool {
    !matches!(
        why,
        Refusal::Over | Refusal::Occupied | Refusal::NobodyThere | Refusal::NoneToLay
    )
}

/// The nearest who sees it gets to know of a move that is none, and may say
/// so. Who they are comes back, to be given a turn.
fn speak_up(
    world: &mut World,
    player: &ActorId,
    hand: Hand,
    why: Refusal,
    now: f64,
) -> Option<ActorId> {
    let quiet = world
        .merels
        .spoken_up_at
        .is_some_and(|at| (0.0..SPEAK_UP_S).contains(&(now - at)));
    if quiet || !shows(why) {
        return None;
    }
    let onlooker = world
        .characters_within(stone(), SIGHT_M, Some(player))
        .into_iter()
        .find(|id| world.characters[id].control().is_llm() && !world.custody.holds(id))?;
    let who = cap_first(&identify_ids(world, &onlooker, player));
    world.characters.get_mut(&onlooker)?.notify_percept(format!(
        "{who}, at the scratched board by the Cut, {}. That is no move.",
        did(hand, why)
    ));
    world.merels.spoken_up_at = Some(now);
    Some(onlooker)
}

/// A try in words, for somebody who saw it.
fn did(hand: Hand, why: Refusal) -> String {
    match hand {
        _ if why == Refusal::NotYourTurn => {
            "tried to go on with the pebbles before the tiles had answered".to_string()
        }
        Hand::Lay(to) if why == Refusal::OwesATake => format!(
            "has made a mill, and tried to lay another pebble on {} before taking a tile for it",
            to.in_words()
        ),
        Hand::Move(..) if why == Refusal::OwesATake => {
            "has made a mill, and tried to move again before taking a tile for it".to_string()
        }
        Hand::Lay(to) => format!("tried to lay a pebble on {}", to.in_words()),
        Hand::Move(from, to) => format!(
            "tried to move the man on {} to {}{}",
            from.in_words(),
            to.in_words(),
            match why {
                Refusal::StillLaying => " while there were men still to lay",
                Refusal::NoLine => ", which is not the next point on any line from there",
                Refusal::NotYourMan => ", and it is no pebble",
                _ => "",
            }
        ),
        Hand::Take(point) => format!(
            "tried to take the tile on {}{}",
            point.in_words(),
            match why {
                Refusal::NoMill => " without having made a mill",
                Refusal::InAMill => ", which stands in a mill, though others do not",
                _ => "",
            }
        ),
        Hand::Sweep => "swept the stone".to_string(),
    }
}

// --------------------------------------------------------------------------- //
// The street's hand
// --------------------------------------------------------------------------- //

/// Keep the stone, once a poll: turn the street's own picture at the bell, and
/// have somebody come and answer the player. Returns a line for the log when
/// something was done.
pub(crate) fn tick(
    world: &mut World,
    round: &mut Round,
    player: &ActorId,
    now: f64,
) -> Option<String> {
    let time = world.current_time?;
    let watched = world
        .characters
        .get(player)
        .is_some_and(|player| from_stone(player.position_m()) <= WATCHED_M);
    let merels = &mut world.merels;
    if !watched
        && let Some(played) = &merels.game
        && time.game_days() - played.touched >= LEFT_ALONE_DAYS
    {
        merels.game = None;
    }
    if merels.game.is_none() && (!watched || merels.shown.is_none()) {
        merels.shown = Some(Picture::due(time));
    }
    let wanted = merels
        .game
        .as_ref()
        .is_some_and(|played| matches!(self::now(&played.game), Now::Tiles | Now::Over(_)));
    if watched || !wanted {
        let caller = merels.caller.take()?;
        round.turn_back(world, &caller.id, stand());
        return None;
    }
    let Some(caller) = merels.caller.clone() else {
        merels.passed_over.retain(|_, until| *until > now);
        let id = nearest(world, round, time)?;
        world.merels.caller = Some(Caller {
            id,
            since: now,
            bent: None,
        });
        return None;
    };
    if !round.may_step_aside(world, &caller.id, time) || now - caller.since > COME_S {
        world.merels.caller = None;
        world
            .merels
            .passed_over
            .insert(caller.id.clone(), now + PEACE_S);
        round.turn_back(world, &caller.id, stand());
        return Some(format!("[merels] {} did not come to the stone", caller.id));
    }
    if !is_there(world, &caller.id) {
        return None;
    }
    match caller.bent {
        None => {
            bend(world, player, &caller.id);
            world.merels.caller = Some(Caller {
                bent: Some(now),
                ..caller
            });
            None
        }
        Some(bent) if now - bent >= BENT_S => answer(world, &caller.id, time),
        Some(_) => None,
    }
}

/// Where somebody is to walk to answer on the stone, and whether they have
/// come there: [`crate::round`]'s rung for it.
pub(crate) fn called(world: &World, id: &ActorId) -> Option<(Vec3, bool)> {
    let caller = world.merels.caller.as_ref()?;
    (caller.id == *id).then(|| (stand(), is_there(world, id)))
}

fn is_there(world: &World, id: &ActorId) -> bool {
    let at = world.characters[id].position_m();
    let stand = stand();
    !world.characters[id].is_walking() && (at.x - stand.x).hypot(at.z - stand.z) < 0.6
}

/// The nearest of those who play, if any is near and has a moment.
fn nearest(world: &World, round: &Round, time: WorldTime) -> Option<ActorId> {
    REGULARS
        .iter()
        .filter_map(|&(id, _)| {
            let (id, character) = world.characters.get_key_value(id)?;
            let far = from_stone(character.position_m());
            let comes = far <= CALL_M
                && !world.merels.passed_over.contains_key(id)
                && round.may_step_aside(world, id, time);
            comes.then_some((far, id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id.clone())
}

/// Turn to the stone and bend down to it.
fn bend(world: &mut World, player: &ActorId, id: &ActorId) {
    let character = world.characters.get_mut(id).expect("the caller is here");
    let at = character.position_m();
    character.state.facing_yaw = (at.x - STONE_XZ[0]).atan2(at.z - STONE_XZ[1]);
    world.touch_public_state();
    // Only to be seen: nobody is bowed to, so nobody is told of a bow.
    world.emit(DomainEvent::gesture(
        id.clone(),
        None,
        GestureKind::Bow.as_verb(),
        at,
        vec![player.clone()],
    ));
}

/// Make the street's turn, or sweep the stone when the game is over.
fn answer(world: &mut World, id: &ActorId, time: WorldTime) -> Option<String> {
    let seen_by: BTreeSet<ActorId> = world
        .characters_within(stone(), SEEN_M, Some(id))
        .into_iter()
        .filter(|seer| !world.is_player(seer))
        .collect();
    let merels = &mut world.merels;
    merels.caller = None;
    let played = merels.game.as_mut()?;
    let depth = REGULARS
        .iter()
        .find(|(regular, _)| *regular == id.as_str())
        .map_or(1, |&(_, depth)| depth);
    let (turn, line) = if played.game.outcome().is_some() {
        played.game = Match::default();
        played.fresh = None;
        (
            None,
            "You swept the board scratched in the stone by the Cut, for a new game.".to_string(),
        )
    } else {
        let turn = mind::choose(&played.game, Side::Red, depth, salt(id, &played.game))?;
        played.game.play(Side::Red, turn).ok()?;
        played.fresh = Some(turn.to);
        let what = if turn.take.is_some() {
            "You made a move with the red tiles on the board scratched in the stone by the Cut, \
             and took a pebble."
        } else {
            "You made a move with the red tiles on the board scratched in the stone by the Cut."
        };
        (Some(turn), what.to_string())
    };
    merels.answered = Some(Answered {
        who: id.clone(),
        turn,
        days: time.game_days(),
        seen_by,
    });
    world.characters.get_mut(id)?.remember_percept(line);
    Some(format!("[merels] {id} at the stone: {turn:?}"))
}

/// What tells one person's game from another's, and one turn from the next.
fn salt(id: &ActorId, game: &Match) -> u64 {
    id.as_str()
        .bytes()
        .chain(game.men().iter().map(|man| match man {
            Place::Hand => 30,
            Place::Taken => 31,
            Place::On(point) => *point as u8,
        }))
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

// --------------------------------------------------------------------------- //
// What people know of it
// --------------------------------------------------------------------------- //

/// The rules and the rest of what the sheet says, `[merels]` in
/// `assets/prompts/strings.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MerelsStrings {
    /// The parenthesis after `**the_scratched_board**`.
    pub note: String,
    pub board: String,
    pub lay: String,
    pub slide: String,
    pub hop: String,
    pub mill: String,
    pub apart: String,
    pub spare: String,
    pub end: String,
    pub fair: String,
    /// Who plays.
    pub street: String,
    /// The same for one of [`REGULARS`].
    pub regular: String,
}

impl MerelsStrings {
    /// All the rules, for whoever has them to explain as they like.
    pub fn rules(&self) -> [&str; 9] {
        [
            &self.board,
            &self.lay,
            &self.slide,
            &self.hop,
            &self.mill,
            &self.apart,
            &self.spare,
            &self.end,
            &self.fair,
        ]
    }
}

/// Words that mean this game wherever they are said.
const ITS_WORDS: [&str; 7] = [
    "merels",
    "morris",
    "nine men",
    "pebble",
    "red tile",
    "board game",
    "game",
];
/// Words that mean it within sight of the stone.
const WORDS_BY_THE_STONE: [&str; 13] = [
    "play", "board", "stone", "mill", "tile", "rule", "move", "scratch", "winning", "won", "lose",
    "lost", "turn",
];

/// Whether what was said lately is about the game. Only speech counts, so
/// that whoever remembers having played does not go about with the rules.
fn spoken_of<'a>(said: impl Iterator<Item = &'a str>, by_the_stone: bool) -> bool {
    said.filter_map(|line| line.split_once(": \""))
        .any(|(_, words)| {
            let words = words.to_lowercase();
            let has = |list: &[&str]| list.iter().any(|word| words.contains(word));
            has(&ITS_WORDS) || (by_the_stone && has(&WORDS_BY_THE_STONE))
        })
}

/// The sheet's `the_scratched_board`: empty for everybody who has nothing to
/// do with it, which is nearly everybody nearly always.
///
/// The rules are word for word the same for all who get them. How the men
/// stand comes only to whoever can see them, and who it was that answered only
/// to those who did it or saw it.
pub(crate) fn sheet_lines(
    world: &World,
    actor: &Character,
    since: &[&str],
    recent: &[&str],
    strings: &MerelsStrings,
) -> Vec<String> {
    let merels = &world.merels;
    let Some(game) = merels.lying() else {
        return Vec::new();
    };
    let sees = from_stone(actor.position_m()) <= SIGHT_M;
    let player = world.player_id().filter(|player| {
        *player != actor.id() && from_stone(world.characters[*player].position_m()) <= HAND_M + 1.0
    });
    let lately = recent.iter().rev().take(6).chain(since).copied();
    if !(sees && player.is_some()) && !spoken_of(lately, sees) {
        return Vec::new();
    }
    let mut lines: Vec<String> = strings.rules().map(str::to_string).into();
    lines.push(strings.street.clone());
    if REGULARS.iter().any(|(id, _)| *id == actor.id().as_str()) {
        lines.push(strings.regular.clone());
    }
    if let Some(line) = who_answered(world, actor) {
        lines.push(line);
    }
    if sees {
        lines.push(how_it_stands(&game));
        lines.push(whose_turn(&game));
        if let (Some(player), Some(tried)) = (player, &merels.tried)
            && let Some(time) = world.current_time
            && (0.0..NEWS_DAYS).contains(&(time.game_days() - tried.days))
        {
            lines.push(format!(
                "Just now {} {}. It did not count.",
                identify_ids(world, actor.id(), player),
                did(tried.hand, tried.why)
            ));
        }
    }
    lines
}

/// Who was last at the stone for the street, to one who knows.
fn who_answered(world: &World, actor: &Character) -> Option<String> {
    let answered = world.merels.answered.as_ref()?;
    let days = world.current_time?.game_days() - answered.days;
    let when = match days * 24.0 {
        hours if hours < 1.0 => "within the hour",
        hours if hours < 12.0 => "some hours ago",
        hours if hours < 36.0 => "yesterday or last night",
        _ => "some days ago",
    };
    let what = match answered.turn {
        None => "swept the stone for a new game".to_string(),
        Some(Turn { to, take, .. }) => format!(
            "answered with a tile on {}{}",
            to.in_words(),
            match take {
                Some(point) => format!(", and took the pebble on {}", point.in_words()),
                None => String::new(),
            }
        ),
    };
    if answered.who == *actor.id() {
        return Some(format!("It was you who last {what}, {when}."));
    }
    (answered.seen_by.contains(actor.id()) && world.characters.contains_key(&answered.who)).then(
        || {
            let who = identify_ids(world, actor.id(), &answered.who);
            format!("You saw who last {what}, {when}: {who}.")
        },
    )
}

fn how_it_stands(game: &Match) -> String {
    let men = |side: Side| {
        let on: Vec<String> = Point::ALL
            .into_iter()
            .filter(|&point| game.pos().at(point) == Some(side))
            .map(Point::in_words)
            .collect();
        if on.is_empty() {
            "none on the board".to_string()
        } else {
            on.join("; ")
        }
    };
    let count = |side: Side| {
        let pos = game.pos();
        let lost = board::MEN - pos.left(side);
        format!(
            "{} on the board, {} still to lay, {lost} taken",
            pos.on_board(side),
            pos.in_hand(side)
        )
    };
    format!(
        "On the stone now. Pebbles ({}): {}. Tiles ({}): {}.",
        count(Side::White),
        men(Side::White),
        count(Side::Red),
        men(Side::Red)
    )
}

/// Whose turn it is. For the pebbles there is a move that is as good as most,
/// so that whoever is asked for advice has some to give, or else the tiles that
/// may be taken, which are hard to make out from words.
fn whose_turn(game: &Match) -> String {
    match now(game) {
        Now::Over(Outcome::Won(Side::White)) => "The game is over, and the pebbles won.".into(),
        Now::Over(Outcome::Won(Side::Red)) => "The game is over, and the tiles won.".into(),
        Now::Over(Outcome::Nobody) => "The game is over, and nobody won.".into(),
        Now::Tiles => "It is the tiles' turn, and nobody has answered yet.".into(),
        Now::PebblesOwed => {
            let free: Vec<String> = Point::ALL
                .into_iter()
                .filter(|&point| game.pos().may_be_taken(Side::White, point))
                .map(Point::in_words)
                .collect();
            format!(
                "The pebbles have closed a mill, and their turn lasts until a tile is taken for it. Free to take: {}.",
                free.join("; ")
            )
        }
        Now::Pebbles => {
            let advice = mind::choose(game, Side::White, 2, 0).map(|turn| match turn.from {
                Some(from) => format!(
                    " The best they can do, in your view: the one on {} to {}.",
                    from.in_words(),
                    turn.to.in_words()
                ),
                None => format!(
                    " The best they can do, in your view: one from the heap on {}.",
                    turn.to.in_words()
                ),
            });
            let part = match game.pos().in_hand(Side::White) {
                0 => "the second part, moving",
                _ => "the first part, laying",
            };
            let advice = advice.unwrap_or_default();
            format!("This game is in {part}. It is the pebbles' turn.{advice}")
        }
    }
}
