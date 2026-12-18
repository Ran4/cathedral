//! Each score starts on a bare flag. Even indices are White's pebbles,
//! odd indices Red's tiles. A man keeps its identity after the opening.

use bevy::prelude::*;

// Clockwise from the far left corner of each square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub(super) enum Point {
    A7, D7, G7, G4, G1, D1, A1, A4,
    B6, D6, F6, F4, F2, D2, B2, B4,
    C5, D5, E5, E4, E3, D3, C3, C4,
}
use Point::*;

impl Point {
    pub(super) fn offset(self) -> Vec3 {
        let i = self as usize;
        let (x, z) = [
            (-1., -1.),
            (0., -1.),
            (1., -1.),
            (1., 0.),
            (1., 1.),
            (0., 1.),
            (-1., 1.),
            (-1., 0.),
        ][i % 8];
        Vec3::new(x, 0., z) * (0.07 * (3 - i / 8) as f32)
    }
}

// The same sixteen strokes define both the scratches and the legal mills.
#[rustfmt::skip]
pub(super) const LINES: [[Point; 3]; 16] = [
    [A7, D7, G7], [G7, G4, G1], [G1, D1, A1], [A1, A4, A7],
    [B6, D6, F6], [F6, F4, F2], [F2, D2, B2], [B2, B4, B6],
    [C5, D5, E5], [E5, E4, E3], [E3, D3, C3], [C3, C4, C5],
    [D7, D6, D5], [G4, F4, E4], [D1, D2, D3], [A4, B4, C4],
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Turn {
    pub from: Option<Point>,
    pub to: Point,
    pub take: Option<Point>,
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

pub(super) type Position = [Option<Point>; 18];

// Replay only on a change of position, including a direct jump to a later bell.
pub(super) fn position(game: usize, stage: usize) -> Position {
    let mut men = [None; 18];
    for (i, turn) in GAMES[game][..15 + 3 * stage].iter().enumerate() {
        let at = |p| men.iter().position(|&q| q == Some(p)).unwrap();
        let man = turn.from.map_or(i, at);
        if let Some(point) = turn.take {
            let taken = at(point);
            men[taken] = None;
        }
        men[man] = Some(turn.to);
    }
    men
}
