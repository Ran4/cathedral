//! The ground of the terraced city. Four nets lie over one another, and every
//! square metre has the number of the one that it reads. So the ground steps at a
//! wall and nowhere else.
//!
//! `scripts/terrain/make_city_ground.py` makes the files and reads them by the
//! same rules, in the same order.

use std::sync::LazyLock;

use super::evaluate;

#[cfg(test)]
mod tests;

type Xz = [f64; 2];
/// A straight part of a wall, from one end to the other.
type Way = [Xz; 2];

pub(super) const ORIGIN: Xz = [-406.0, -504.0];
pub(super) const SPACING: f64 = 3.0;
pub(super) const NX: usize = 266;
pub(super) const NZ: usize = 301;
const NETS: usize = 4;
/// The height of a control that says zero.
const DATUM_M: f64 = 15.0;
/// The square metres with a net of their own. The ground beyond them reads the net
/// of the nearest.
const CORNER: Xz = [-368.0, -484.0];
const CELLS: [usize; 2] = [726, 832];
/// So many squares to each side a point looks for one that it sees.
const AROUND: usize = 2;
/// No middle of such a square is farther off than this.
const SIGHT_M: f64 = 3.6;
/// How far a wall hides what is past its ends. It often ends at a house, and there
/// the squares behind the front count too.
const PAST_M: f64 = 0.75;
/// The walls that a point can meet are kept in boxes of this size.
const BOX_M: f64 = 8.0;
const FIRST_BOX: Xz = [-51.0, -63.0];
const BOXES: [usize; 2] = [100, 112];

/// A flight and its landing have a hole each in the street, 3 cm from each other. With so
/// much more at its ends the one begins where the other ends.
const ENDS_M: f64 = 0.02;

static CITY: LazyLock<City> = LazyLock::new(|| {
    let raw = include_bytes!("city.bin");
    City::read(raw, include_str!("edges.tsv"))
});

/// The lines of the walls between the terraces, as `[x, z]` from corner to corner.
/// The lower ground is on the left: along `[ux, uz]` it is towards `[uz, -ux]`.
/// Where a stair goes through a wall there is none.
pub fn walls() -> &'static [Vec<Xz>] {
    static WALLS: LazyLock<Vec<Vec<Xz>>> = LazyLock::new(|| lines(include_str!("walls.tsv")));
    &WALLS
}

/// The stairs of the streets, and those that go through a wall.
pub fn stairs() -> &'static [Stair] {
    static STAIRS: LazyLock<Vec<Stair>> = LazyLock::new(|| {
        let rows = include_str!("stairs.tsv").lines().skip(1);
        rows.map(Stair::read).collect()
    });
    &STAIRS
}

/// One straight flight, or a landing beside one. A landing has no steps.
///
/// The street meets the slope that goes through the middle of every tread. So half
/// a tread at the foot is level with the street there, and half a tread at the
/// head with the street above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stair {
    /// A point on the lower edge and one on the upper, with the way up between them.
    /// Both edges go straight across it.
    pub foot: Xz,
    pub head: Xz,
    pub steps: u32,
    /// How far the foot and then the head go to the side, each to the left first. To
    /// the right counts from zero upwards. The sides follow the walls of the street,
    /// so a stair can be wider at one end.
    pub sides: [[f64; 2]; 2],
    /// The heights of the same four corners.
    pub heights: [[f64; 2]; 2],
}

impl Stair {
    fn read(line: &str) -> Self {
        let mut row = line
            .split('\t')
            .map(|v| v.parse::<f64>().expect("a number"));
        let mut next = || row.next().expect("thirteen columns");
        Self {
            foot: [next(), next()],
            head: [next(), next()],
            steps: next() as u32,
            sides: [[next(), next()], [next(), next()]],
            heights: [[next(), next()], [next(), next()]],
        }
    }

    pub fn length(&self) -> f64 {
        (self.head[0] - self.foot[0]).hypot(self.head[1] - self.foot[1])
    }

    /// Metres up the stair, and metres to the right of the way.
    pub fn local(&self, p: Xz) -> Xz {
        let long = self.length();
        let [ux, uz] = [0, 1].map(|k| (self.head[k] - self.foot[k]) / long);
        let [x, z] = [p[0] - self.foot[0], p[1] - self.foot[1]];
        [x * ux + z * uz, z * ux - x * uz]
    }

    /// The other way round.
    pub fn place(&self, along: f64, side: f64) -> Xz {
        let long = self.length();
        let [ux, uz] = [0, 1].map(|k| (self.head[k] - self.foot[k]) / long);
        [
            self.foot[0] + ux * along - uz * side,
            self.foot[1] + uz * along + ux * side,
        ]
    }

    /// Its corners in positive order: the foot to the left first, then the head.
    pub fn outline(&self) -> [Xz; 4] {
        let long = self.length();
        let [[a, b], [c, d]] = self.sides;
        [(0.0, a), (long, c), (long, d), (0.0, b)].map(|(along, side)| self.place(along, side))
    }

    /// How far it goes to the left and to the right, after a share of the way up.
    pub fn reach(&self, share: f64) -> [f64; 2] {
        [0, 1].map(|k| self.sides[0][k] + (self.sides[1][k] - self.sides[0][k]) * share)
    }

    /// Is a foot at this place on the stone? It is a little past either end too: the stone
    /// goes on over the joint between a flight and its landing.
    pub fn holds(&self, p: Xz) -> bool {
        let [along, side] = self.local(p);
        let long = self.length();
        let [left, right] = self.reach((along / long).clamp(0.0, 1.0));
        (-ENDS_M..=long + ENDS_M).contains(&along) && left <= side && side <= right
    }

    /// The height after a share of the way up, for a place to the side.
    pub fn at(&self, share: f64, side: f64) -> f64 {
        let [left, right] = self.reach(share);
        let across = (side - left) / (right - left);
        let [foot, head] = self.heights.map(|[a, b]| a + (b - a) * across);
        foot + (head - foot) * share
    }

    /// The top of the stone under a place on the stair.
    pub fn tread(&self, p: Xz) -> f64 {
        let [along, side] = self.local(p);
        let steps = f64::from(self.steps.max(1));
        let step = (along / self.length() * steps + 0.5).floor();
        self.at(step.clamp(0.0, steps) / steps, side)
    }
}

pub(super) fn sample(at: Xz) -> [f64; 3] {
    CITY.sample(at)
}

struct City {
    nets: Vec<[i16; NZ]>,
    /// Two bits to a square.
    numbers: &'static [u8],
    /// Every line where the ground steps, a stair there or not.
    edges: Vec<Vec<Xz>>,
    boxes: Vec<Vec<Way>>,
}

/// One line to a row, with its corners.
fn lines(table: &str) -> Vec<Vec<Xz>> {
    let corner = |text: &str| -> Xz {
        let (x, z) = text.split_once(',').expect("two coordinates");
        [x, z].map(|v| v.parse().expect("a coordinate in metres"))
    };
    let rows = table.lines().skip(1);
    rows.map(|row| row.split('\t').map(corner).collect())
        .collect()
}

impl City {
    fn read(raw: &'static [u8], edges: &str) -> Self {
        let (nets, numbers) = raw.split_at(NETS * NX * NZ * 2);
        assert_eq!(numbers.len(), CELLS[0] * CELLS[1] / 4);
        let row = |row: &[u8]| -> [i16; NZ] {
            std::array::from_fn(|j| i16::from_le_bytes([row[2 * j], row[2 * j + 1]]))
        };
        let edges = lines(edges);
        Self {
            nets: nets.chunks_exact(NZ * 2).map(row).collect(),
            numbers,
            boxes: boxes(&edges),
            edges,
        }
    }

    fn sample(&self, at: Xz) -> [f64; 3] {
        let net = &self.nets[self.net(at) * NX..][..NX];
        let [y, dx, dz] = evaluate(net, ORIGIN, SPACING, at);
        [y + DATUM_M, dx, dz]
    }

    /// The number of the net that a point reads: that of the nearest square whose
    /// middle it sees past the walls.
    fn net(&self, at: Xz) -> usize {
        let own = [0, 1].map(|k| {
            let last = (CELLS[k] - 1) as f64;
            (at[k] - CORNER[k]).floor().clamp(0.0, last) as usize
        });
        let walls = &self.boxes[box_of(at[0], 0) * BOXES[1] + box_of(at[1], 1)];
        let mut nearest = (f64::INFINITY, own);
        if !walls.is_empty() {
            let [rows, columns] = [0, 1].map(|k| {
                let last = CELLS[k] - 1;
                own[k].saturating_sub(AROUND)..=last.min(own[k] + AROUND)
            });
            for i in rows {
                for j in columns.clone() {
                    let middle = [i as f64 + CORNER[0] + 0.5, j as f64 + CORNER[1] + 0.5];
                    let [x, z] = [middle[0] - at[0], middle[1] - at[1]];
                    let away = x * x + z * z;
                    // The first of two as near as each other counts.
                    if away < nearest.0 && !walls.iter().any(|&way| between(way, at, middle)) {
                        nearest = (away, [i, j]);
                    }
                }
            }
        }
        let [i, j] = nearest.1;
        let four = self.numbers[(i * CELLS[1] + j) / 4];
        usize::from((four >> (2 * (j % 4))) & 3)
    }
}

fn box_of(v: f64, axis: usize) -> usize {
    let last = (BOXES[axis] - 1) as f64;
    ((v / BOX_M).floor() - FIRST_BOX[axis]).clamp(0.0, last) as usize
}

/// The parts of the walls by the boxes from which they can be met.
fn boxes(walls: &[Vec<Xz>]) -> Vec<Vec<Way>> {
    let mut boxes = vec![Vec::new(); BOXES[0] * BOXES[1]];
    for way in walls.iter().flat_map(|wall| ways(wall)) {
        let [rows, columns] = [0, 1].map(|k| {
            let [a, b] = way.map(|p| p[k]);
            box_of(a.min(b) - SIGHT_M, k)..=box_of(a.max(b) + SIGHT_M, k)
        });
        for i in rows {
            for j in columns.clone() {
                boxes[i * BOXES[1] + j].push(way);
            }
        }
    }
    boxes
}

fn ways(wall: &[Xz]) -> Vec<Way> {
    let past = |from: Xz, to: Xz| {
        let [x, z] = [to[0] - from[0], to[1] - from[1]];
        let long = (x * x + z * z).sqrt();
        [to[0] + PAST_M * x / long, to[1] + PAST_M * z / long]
    };
    let mut ways: Vec<Way> = wall.windows(2).map(|part| [part[0], part[1]]).collect();
    let last = ways.len() - 1;
    ways[0][0] = past(ways[0][1], ways[0][0]);
    ways[last][1] = past(ways[last][0], ways[last][1]);
    ways
}

/// Does a part of a wall stand between two points? A point that is right on the line
/// is on the right of it, so that nothing slips through.
fn between([a, b]: Way, p: Xz, q: Xz) -> bool {
    let left = |from: Xz, to: Xz, p: Xz| {
        (to[0] - from[0]) * (p[1] - from[1]) - (to[1] - from[1]) * (p[0] - from[0]) < 0.0
    };
    left(a, b, p) != left(a, b, q) && left(p, q, a) != left(p, q, b)
}
