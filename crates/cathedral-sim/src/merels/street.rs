//! The street's own game on the stone, for the days when the player leaves it
//! alone: three scores, one a day, and six positions of each from bell to bell.
//! Every position shown has White to move, so that whoever bends down and
//! touches a pebble goes on with the game that lies there.

use super::board::{Match, Point, Point::*, Side, Turn};
use crate::clock::{Office, WorldTime};
use serde::{Deserialize, Serialize};

/// Which score, and how far into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    pub game: usize,
    pub stage: usize,
}

/// How many turns have been made at each bell, from the Kindling to the
/// Snuffing. All are even, for White began.
pub const TURNS: [usize; 6] = [16, 18, 22, 24, 28, 30];

impl Picture {
    /// The afternoon of the first score, for a city without a clock.
    pub const WITHOUT_A_CLOCK: Self = Self { game: 0, stage: 3 };

    /// The picture that belongs to this hour.
    pub fn due(time: WorldTime) -> Self {
        let stage = match time.office {
            Office::Kindling => 0,
            Office::Dayspring => 1,
            Office::HighWick => 2,
            Office::Waning => 3,
            Office::Lamplight => 4,
            Office::Snuffing | Office::Watch => 5,
        };
        // Day 2 is the first score. Snuffing spans midnight, and the Watch
        // still finds last night's game. Reduce before adding for signed days.
        let day = time.day.rem_euclid(GAMES.len() as i64) as usize;
        let overnight = stage == 5 && time.fraction < Office::Kindling.start_fraction();
        let game = (day + usize::from(!overnight)) % GAMES.len();
        Self { game, stage }
    }

    /// The game as far as the picture has come, replayed through the rules.
    pub fn replay(self) -> Match {
        let mut game = Match::default();
        for (i, &turn) in GAMES[self.game][..TURNS[self.stage]].iter().enumerate() {
            let side = [Side::White, Side::Red][i % 2];
            game.play(side, turn).expect("the scores are legal");
        }
        game
    }
}

const fn put(to: Point) -> Turn {
    Turn {
        from: None,
        to,
        take: None,
    }
}

const fn slide(from: Point, to: Point) -> Turn {
    Turn {
        from: Some(from),
        ..put(to)
    }
}

impl Turn {
    const fn takes(self, point: Point) -> Self {
        Self {
            take: Some(point),
            ..self
        }
    }
}

#[rustfmt::skip]
pub(super) const GAMES: [[Turn; 30]; 3] = [
    // Two ranks facing two ranks. White gives up the right flank.
    [
        put(A7), put(G1), put(D7), put(D1), put(G7).takes(D1), put(A1),
        put(B6), put(D1).takes(B6), put(B6), put(F2), put(D6), put(D2),
        put(F6).takes(F2), put(B2), put(C3),
        put(F2).takes(C3), put(E4), put(E3),
        slide(G7, G4), slide(B2, B4), slide(D6, D5),
        slide(B4, B2).takes(E4), slide(G4, F4), slide(A1, A4),
        slide(D7, G7), slide(A4, A1).takes(A7), slide(F6, D6),
        slide(D2, D3), slide(B6, B4), slide(A1, A4),
    ],
    // The mills on opposite arms share a man at A4 and F4 respectively.
    [
        put(A4), put(F4), put(A7), put(F6), put(A1).takes(F6), put(F2),
        put(C5), put(F6).takes(C5), put(B4), put(G4), put(C4).takes(G4), put(E4),
        put(D1), put(G4).takes(D1), put(E5),
        put(D2), put(D7), put(D3),
        slide(C4, C5), slide(F6, D6), slide(A1, D1),
        slide(G4, G1), slide(E5, D5), slide(D6, F6).takes(B4),
        slide(A4, A1), slide(G1, G4).takes(D1), slide(D7, G7),
        slide(E4, E5), slide(A7, D7), slide(D2, B2),
    ],
    // Red sets a double mill. The same tile closes one file after the other.
    [
        put(C3), put(F6), put(D3), put(E5), put(C5), put(F2),
        put(D6), put(E3), put(C4).takes(F2), put(E4).takes(D3), put(B2), put(F2),
        put(B6), put(D1), put(G1),
        put(A4), put(D7), put(A7),
        slide(D6, D5), slide(D1, D2), slide(B2, B4),
        slide(E4, F4).takes(D7), slide(B6, D6), slide(A7, D7),
        slide(C3, D3), slide(F4, E4).takes(G1), slide(D6, B6),
        slide(E4, F4).takes(D3), slide(C4, C3), slide(A4, A1),
    ],
];
