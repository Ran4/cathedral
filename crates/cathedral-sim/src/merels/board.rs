//! The board and the one set of rules. Every move on the stone goes through
//! [`Pos::step`] and [`Pos::take`], whoever makes it: the player, the street
//! that answers, and the mind that looks ahead for either.

use serde::{Deserialize, Serialize};

/// The twenty-four points, clockwise from the corner by the bollard and the
/// Cut: first the outer square, then the middle one, then the inner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Point {
    A7, D7, G7, G4, G1, D1, A1, A4,
    B6, D6, F6, F4, F2, D2, B2, B4,
    C5, D5, E5, E4, E3, D3, C3, C4,
}
use Point::*;

/// From one square to the next, in metres.
pub const RANK_M: f64 = 0.07;

impl Point {
    #[rustfmt::skip]
    pub const ALL: [Point; 24] = [
        A7, D7, G7, G4, G1, D1, A1, A4,
        B6, D6, F6, F4, F2, D2, B2, B4,
        C5, D5, E5, E4, E3, D3, C3, C4,
    ];

    /// Where the point lies from the middle of the stone, `[x, z]` in metres.
    /// `-x` is towards the Cut and `-z` towards the bollard.
    pub fn offset_m(self) -> [f64; 2] {
        let i = self as usize;
        let [x, z] = [
            [-1., -1.],
            [0., -1.],
            [1., -1.],
            [1., 0.],
            [1., 1.],
            [0., 1.],
            [-1., 1.],
            [-1., 0.],
        ][i % 8];
        let out = RANK_M * (3 - i / 8) as f64;
        [x * out, z * out]
    }

    const fn bit(self) -> u32 {
        1 << self as u32
    }

    /// How somebody standing over the stone would say which point they mean.
    /// The Cut and the bollard are in sight from it, and nobody in the street
    /// carries a compass.
    pub fn in_words(self) -> String {
        let i = self as usize;
        let square = ["outer", "middle", "inner"][i / 8];
        let place = [
            "corner by the bollard and the Cut",
            "side towards the bollard",
            "corner by the bollard and the pawnshop",
            "side towards the pawnshop",
            "corner by the pawnshop, away from the bollard",
            "side away from the bollard",
            "corner by the Cut, away from the bollard",
            "side towards the Cut",
        ][i % 8];
        format!("the {square} square's {place}")
    }
}

/// The sixteen strokes. They are both what is scratched in the stone and what
/// a mill may stand on.
#[rustfmt::skip]
pub const LINES: [[Point; 3]; 16] = [
    [A7, D7, G7], [G7, G4, G1], [G1, D1, A1], [A1, A4, A7],
    [B6, D6, F6], [F6, F4, F2], [F2, D2, B2], [B2, B4, B6],
    [C5, D5, E5], [E5, E4, E3], [E3, D3, C3], [C3, C4, C5],
    [D7, D6, D5], [G4, F4, E4], [D1, D2, D3], [A4, B4, C4],
];

const fn mask(line: [Point; 3]) -> u32 {
    line[0].bit() | line[1].bit() | line[2].bit()
}

/// The next points along the lines from each point.
const NEXT: [u32; 24] = {
    let mut next = [0; 24];
    let mut i = 0;
    while i < LINES.len() {
        let [a, b, c] = LINES[i];
        next[a as usize] |= b.bit();
        next[b as usize] |= a.bit() | c.bit();
        next[c as usize] |= b.bit();
        i += 1;
    }
    next
};

const ALL_POINTS: u32 = (1 << 24) - 1;

/// White has the pebbles and begins. Red has the chips of tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    White,
    Red,
}

impl Side {
    pub const fn other(self) -> Self {
        match self {
            Self::White => Self::Red,
            Self::Red => Self::White,
        }
    }
}

/// One man of one side laid or moved, and the man it took if it made a mill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    /// `None` when it was laid from the hand.
    pub from: Option<Point>,
    pub to: Point,
    pub take: Option<Point>,
}

/// Why something tried on the stone is no move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Refusal {
    /// It is the other side's turn.
    NotYourTurn,
    /// The game has been decided.
    Over,
    /// Someone stands there.
    Occupied,
    /// A man on the board was moved while some were still to be laid.
    StillLaying,
    /// There is none left to lay.
    NoneToLay,
    /// Further than the next point, or where no line goes.
    NoLine,
    /// The man lifted was not one's own.
    NotYourMan,
    /// A man was taken without a mill.
    NoMill,
    /// The man stands in a mill, and another does not.
    InAMill,
    /// A mill was made and its man not yet taken.
    OwesATake,
    /// There is nobody of the other side on that point.
    NobodyThere,
}

/// Where the men stand, without saying which is which: what the rules need
/// and the mind looks ahead in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Pos {
    on: [u32; 2],
    hand: [u8; 2],
}

/// Men to a side.
pub const MEN: u8 = 9;

impl Pos {
    /// A bare stone, and nine to lay on each side.
    pub const fn bare() -> Self {
        Self {
            on: [0; 2],
            hand: [MEN; 2],
        }
    }

    pub fn at(&self, point: Point) -> Option<Side> {
        [Side::White, Side::Red]
            .into_iter()
            .find(|&side| self.on[side as usize] & point.bit() != 0)
    }

    /// How many a side has yet to lay.
    pub fn in_hand(&self, side: Side) -> u8 {
        self.hand[side as usize]
    }

    /// How many a side has on the board.
    pub fn on_board(&self, side: Side) -> u8 {
        self.on[side as usize].count_ones() as u8
    }

    /// How many a side has left, laid or not.
    pub fn left(&self, side: Side) -> u8 {
        self.in_hand(side) + self.on_board(side)
    }

    fn empty(&self) -> u32 {
        ALL_POINTS & !(self.on[0] | self.on[1])
    }

    /// Where the man standing on `from` may go.
    fn reach(&self, side: Side, from: Point) -> u32 {
        self.empty()
            & if self.on_board(side) == 3 {
                ALL_POINTS
            } else {
                NEXT[from as usize]
            }
    }

    /// Whether the man on `point` stands in a mill.
    pub fn in_a_mill(&self, side: Side, point: Point) -> bool {
        self.mills(side) & point.bit() != 0
    }

    /// Every man of a side who stands in a mill.
    fn mills(&self, side: Side) -> u32 {
        let on = self.on[side as usize];
        LINES
            .iter()
            .map(|&line| mask(line))
            .filter(|line| on & line == *line)
            .fold(0, |all, line| all | line)
    }

    /// The points `side` may take from.
    fn takeable(&self, side: Side) -> u32 {
        let other = side.other();
        let men = self.on[other as usize];
        match men & !self.mills(other) {
            0 => men,
            loose => loose,
        }
    }

    /// Whether `side` may take the man on `point` for a mill.
    pub fn may_be_taken(&self, side: Side, point: Point) -> bool {
        self.takeable(side) & point.bit() != 0
    }

    /// Lay a man from the hand, or move one. `Ok(true)` when it made a mill,
    /// and a man is owed. The position is as it was when it is refused.
    pub fn step(&mut self, side: Side, from: Option<Point>, to: Point) -> Result<bool, Refusal> {
        let me = side as usize;
        if let Some(from) = from {
            if self.on[me] & from.bit() == 0 {
                return Err(Refusal::NotYourMan);
            }
            if self.hand[me] > 0 {
                return Err(Refusal::StillLaying);
            }
        } else if self.hand[me] == 0 {
            return Err(Refusal::NoneToLay);
        }
        if self.empty() & to.bit() == 0 {
            return Err(Refusal::Occupied);
        }
        match from {
            Some(from) if self.reach(side, from) & to.bit() == 0 => return Err(Refusal::NoLine),
            Some(from) => self.on[me] &= !from.bit(),
            None => self.hand[me] -= 1,
        }
        self.on[me] |= to.bit();
        Ok(self.in_a_mill(side, to))
    }

    /// Take the man on `point`, for a mill just made.
    pub fn take(&mut self, side: Side, point: Point) -> Result<(), Refusal> {
        let other = side.other() as usize;
        if self.on[other] & point.bit() == 0 {
            return Err(Refusal::NobodyThere);
        }
        if self.takeable(side) & point.bit() == 0 {
            return Err(Refusal::InAMill);
        }
        self.on[other] &= !point.bit();
        Ok(())
    }

    /// Every whole turn `side` has, in the order of the points.
    pub fn turns(&self, side: Side) -> Vec<Turn> {
        let mut turns = Vec::new();
        let mut from_here = |from: Option<Point>, reach: u32| {
            for to in points(reach) {
                let mut next = *self;
                let Ok(mill) = next.step(side, from, to) else {
                    continue;
                };
                let takes = if mill { next.takeable(side) } else { 0 };
                if takes == 0 {
                    let take = None;
                    turns.push(Turn { from, to, take });
                }
                turns.extend(points(takes).map(|take| Turn {
                    from,
                    to,
                    take: Some(take),
                }));
            }
        };
        if self.in_hand(side) > 0 {
            from_here(None, self.empty());
        } else {
            for from in points(self.on[side as usize]) {
                from_here(Some(from), self.reach(side, from));
            }
        }
        turns
    }

    /// The position after a whole turn.
    pub fn after(&self, side: Side, turn: Turn) -> Result<Self, Refusal> {
        let mut next = *self;
        let mill = next.step(side, turn.from, turn.to)?;
        match turn.take {
            Some(_) if !mill => return Err(Refusal::NoMill),
            Some(point) => next.take(side, point)?,
            None if mill && next.takeable(side) != 0 => return Err(Refusal::OwesATake),
            None => {}
        }
        Ok(next)
    }

    /// Whether `side`, whose turn it is, has lost: down to two, or shut in.
    pub fn has_lost(&self, side: Side) -> bool {
        self.left(side) < 3 || (self.in_hand(side) == 0 && !self.can_move(side))
    }

    fn can_move(&self, side: Side) -> bool {
        points(self.on[side as usize]).any(|from| self.reach(side, from) != 0)
    }

    /// How many empty points the men of `side` could step to, for the mind.
    pub(super) fn room(&self, side: Side) -> u32 {
        let empty = self.empty();
        points(self.on[side as usize])
            .map(|from| (NEXT[from as usize] & empty).count_ones())
            .sum()
    }

    /// Lines on which `side` has two men and the third point is empty.
    pub(super) fn nearly(&self, side: Side) -> u32 {
        let (on, empty) = (self.on[side as usize], self.empty());
        LINES
            .iter()
            .map(|&line| mask(line))
            .filter(|line| (on & line).count_ones() == 2 && (empty & line).count_ones() == 1)
            .count() as u32
    }

    /// How many mills `side` has standing.
    pub(super) fn standing(&self, side: Side) -> u32 {
        let on = self.on[side as usize];
        LINES.iter().filter(|&&l| on & mask(l) == mask(l)).count() as u32
    }

    /// The position and whose turn it is, in one number: two that are alike
    /// are the same position come back.
    pub(super) fn key(&self, side: Side) -> u64 {
        u64::from(self.on[0])
            | u64::from(self.on[1]) << 24
            | u64::from(self.hand[0]) << 48
            | u64::from(self.hand[1]) << 52
            | (side as u64) << 56
    }
}

fn points(mask: u32) -> impl Iterator<Item = Point> {
    Point::ALL.into_iter().filter(move |p| mask & p.bit() != 0)
}

/// Where one of the eighteen men is. Even ones are White's pebbles and odd
/// ones Red's tiles; each keeps its number, so that the pebble that was picked
/// up is the pebble that is put down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// Not laid yet: in the heap beside the board.
    Hand,
    On(Point),
    /// Taken, and lying on the other side of the board.
    Taken,
}

/// How a game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Won(Side),
    /// The same position came a third time.
    Nobody,
}

/// A game under way: the position, whose turn it is, and what the rule about
/// a position that returns has to remember.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Match {
    men: [Place; 18],
    pos: Pos,
    turn: Side,
    /// The side to move has made a mill and not taken its man.
    owes: bool,
    /// Every position since a man was last laid or taken, for none from before
    /// that can return.
    seen: Vec<u64>,
    outcome: Option<Outcome>,
}

impl Default for Match {
    fn default() -> Self {
        Self {
            men: [Place::Hand; 18],
            pos: Pos::bare(),
            turn: Side::White,
            owes: false,
            seen: Vec::new(),
            outcome: None,
        }
    }
}

impl Match {
    pub fn men(&self) -> &[Place; 18] {
        &self.men
    }

    pub fn pos(&self) -> &Pos {
        &self.pos
    }

    pub fn turn(&self) -> Side {
        self.turn
    }

    pub fn owes(&self) -> bool {
        self.owes
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// The positions that could still come back, for the mind.
    pub(super) fn seen(&self) -> &[u64] {
        &self.seen
    }

    fn ready(&self, side: Side) -> Result<(), Refusal> {
        if self.outcome.is_some() {
            Err(Refusal::Over)
        } else if self.turn != side {
            Err(Refusal::NotYourTurn)
        } else {
            Ok(())
        }
    }

    /// Lay a man of `side`, or move one. Nothing is changed when it is refused.
    pub fn step(&mut self, side: Side, from: Option<Point>, to: Point) -> Result<(), Refusal> {
        self.ready(side)?;
        if self.owes {
            return Err(Refusal::OwesATake);
        }
        let mill = self.pos.step(side, from, to)?;
        let was = from.map_or(Place::Hand, Place::On);
        let man = (side as usize..18)
            .step_by(2)
            .find(|&man| self.men[man] == was)
            .expect("the men stand where the position has them");
        self.men[man] = Place::On(to);
        if from.is_none() {
            self.seen.clear();
        }
        if mill && self.pos.takeable(side) != 0 {
            self.owes = true;
        } else {
            self.pass();
        }
        Ok(())
    }

    /// Take the man on `point` for the mill just made.
    pub fn take(&mut self, side: Side, point: Point) -> Result<(), Refusal> {
        self.ready(side)?;
        if !self.owes {
            return Err(match self.pos.at(point) {
                Some(there) if there != side => Refusal::NoMill,
                _ => Refusal::NobodyThere,
            });
        }
        self.pos.take(side, point)?;
        let man = self
            .men
            .iter()
            .position(|&place| place == Place::On(point))
            .expect("the men stand where the position has them");
        self.men[man] = Place::Taken;
        self.owes = false;
        self.seen.clear();
        self.pass();
        Ok(())
    }

    /// A whole turn of `side`, or none of it.
    pub fn play(&mut self, side: Side, turn: Turn) -> Result<(), Refusal> {
        let mut next = self.clone();
        next.step(side, turn.from, turn.to)?;
        match turn.take {
            Some(point) => next.take(side, point)?,
            None if next.owes => return Err(Refusal::OwesATake),
            None => {}
        }
        *self = next;
        Ok(())
    }

    /// Hand the turn over, and see whether that ended the game.
    fn pass(&mut self) {
        self.turn = self.turn.other();
        let key = self.pos.key(self.turn);
        self.seen.push(key);
        if self.pos.has_lost(self.turn) {
            self.outcome = Some(Outcome::Won(self.turn.other()));
        } else if self.seen.iter().filter(|&&seen| seen == key).count() >= 3 {
            self.outcome = Some(Outcome::Nobody);
        }
    }
}

#[cfg(test)]
impl Match {
    /// Men set down where a test wants them, all laid and the rest taken.
    pub(super) fn lay_out(&mut self, white: &[Point], red: &[Point], turn: Side) {
        self.men = [Place::Taken; 18];
        self.pos = Pos::default();
        for (side, points) in [white, red].into_iter().enumerate() {
            for (i, &point) in points.iter().enumerate() {
                self.men[2 * i + side] = Place::On(point);
                self.pos.on[side] |= point.bit();
            }
        }
        self.turn = turn;
        self.seen = vec![self.pos.key(turn)];
    }
}
