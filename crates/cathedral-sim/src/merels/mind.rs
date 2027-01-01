//! Whoever answers on the stone thinks ahead with the rules of
//! [`super::board`] and nothing else: it is offered the turns [`Pos::turns`]
//! lists and picks one. It sees the board, as the player does, and no more.

use super::board::{Match, Pos, Side, Turn};

/// Positions looked at for one answer, at most: about a millisecond.
const PATIENCE: u32 = 6_000;
const WON: i32 = 100_000;
/// What a man taken now is worth over one that could be had a turn later. Who
/// has a mill to close closes it.
const SOONER: i32 = 16;

struct Thought {
    left: u32,
}

/// The turn `side` makes, looking `depth` turns ahead. `salt` decides between
/// turns that look as good, so that two people do not play the same game.
/// `None` only when there is no turn to make.
pub fn choose(game: &Match, side: Side, depth: u8, salt: u64) -> Option<Turn> {
    let mut turns: Vec<(i32, Turn, Pos)> = game
        .pos()
        .turns(side)
        .into_iter()
        .filter_map(|turn| {
            let after = game.pos().after(side, turn).ok()?;
            Some((0, turn, after))
        })
        .collect();
    let mut thought = Thought { left: PATIENCE };
    let mut best = None;
    for depth in 1..=depth {
        for (score, turn, after) in &mut turns {
            *score = -thought.look(after, side.other(), depth - 1, -2 * WON, 2 * WON);
            *score += sooner(turn, depth);
            // A position that has been there before is worth less each time,
            // so whoever is ahead does not walk to and fro.
            let key = after.key(side.other());
            *score -= 25 * game.seen().iter().filter(|&&seen| seen == key).count() as i32;
            *score += (stir(salt, turn) % 5) as i32;
        }
        if thought.left == 0 && best.is_some() {
            break;
        }
        // Stable, so that equal scores keep the order of the points, and the
        // best of this depth is looked at first in the next.
        turns.sort_by_key(|&(score, ..)| -score);
        best = turns.first().map(|&(_, turn, _)| turn);
    }
    best
}

impl Thought {
    /// How good the position is for `side`, whose turn it is.
    fn look(&mut self, pos: &Pos, side: Side, depth: u8, mut floor: i32, ceiling: i32) -> i32 {
        self.left = self.left.saturating_sub(1);
        if pos.has_lost(side) {
            // Sooner is worse.
            return -WON - i32::from(depth);
        }
        if depth == 0 || self.left == 0 {
            return judge(pos, side);
        }
        let mut turns = pos.turns(side);
        turns.sort_by_key(|turn| turn.take.is_none());
        for turn in turns {
            let Ok(after) = pos.after(side, turn) else {
                continue;
            };
            let taken = sooner(&turn, depth);
            let (low, high) = (taken - ceiling, taken - floor);
            let score = taken - self.look(&after, side.other(), depth - 1, low, high);
            floor = floor.max(score);
            if floor >= ceiling {
                break;
            }
        }
        floor
    }
}

fn sooner(turn: &Turn, depth: u8) -> i32 {
    SOONER * i32::from(depth) * i32::from(turn.take.is_some())
}

/// What a glance says: men first, then mills, then lines nearly closed, then
/// room to move. A line that is nearly closed is worth most to `side`, whose
/// turn it is to close it.
fn judge(pos: &Pos, side: Side) -> i32 {
    let of = |side| {
        100 * i32::from(pos.left(side)) + 14 * pos.standing(side) as i32 + 2 * pos.room(side) as i32
    };
    let other = side.other();
    of(side) - of(other) + 30 * pos.nearly(side) as i32 - 11 * pos.nearly(other) as i32
}

/// A number that looks like chance and is the same every time.
fn stir(salt: u64, turn: &Turn) -> u64 {
    let point = |p: Option<super::Point>| p.map_or(31, |p| p as u64);
    let mut x = salt
        ^ (point(turn.from) << 10 | point(Some(turn.to)) << 5 | point(turn.take))
            .wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ x >> 31
}
