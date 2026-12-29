//! The roofs of the ordinary houses, so that no two of them look alike from above.
//!
//! `scripts/roofs/plan.py` says which form each house gets, after what the house is for, who lives in
//! it and how old it is, and writes it down in `assets/places/roofs.tsv`: a line for every roof and for
//! every thing on it. `scripts/roofs/form.py` draws them for a picture, and this builds the same for the
//! game. A house without a row keeps the plain gable of `add_building_roof`, and so does one that has got
//! a front (`fronts.rs`) on a wall that the table does not know of.
//!
//! No roof is higher than the plain one was, and none reaches further out than its eaves did but for
//! the beam of a hoist. What stops a body is still the plain one. The rain ends on what is drawn here
//! ([`Rain`]).
//!
//! `CATHEDRAL_PLAIN_ROOFS=1` builds all houses with the plain gable, to measure what these cost.

use super::{
    Building, MeshData, RoofKind, WallKind, building_verticals,
    foundations::{FLOORS, TERRACED, column},
    fronts,
    gator::Look,
    house_stone, jetty_bands, plan, smoke, stable_hash, wall_tint,
};
use bevy::{
    math::{ivec2, vec2, vec3},
    platform::collections::HashMap,
    prelude::*,
};
use std::{collections::BTreeMap, f32::consts::PI, ops::Range, sync::LazyLock};

#[cfg(test)]
mod tests;

const TABLE: &str = include_str!("../../assets/places/roofs.tsv");
const LEVER: &str = "CATHEDRAL_PLAIN_ROOFS";

/// One picture covers so much of a wall or a roof, and of the timber.
pub(super) const PICTURE_M: f32 = 7.0;
const PLANK_M: f32 = 3.5;
/// A pane without a light behind it, times the timber that it is drawn with.
const DARK: [f32; 3] = [0.50, 0.90, 1.90];
/// The same for a pot of burnt clay, which is so small that it goes with the timber.
const POT: [f32; 3] = [6.6, 4.4, 4.2];
/// How far the timbers in a gable stand out.
const PROUD_M: f32 = 0.05;
/// How far the roof of a dormer goes past its walls.
const ASIDE_M: f32 = 0.17;
/// How thick the head of the wall of the old Gaunt house is, how far its top is over the eaves, and how
/// far down one sees it from behind.
const COPING_M: f32 = 0.42;
const COPING_Y: f32 = 0.08;
const BEHIND_M: f32 = 4.3;
/// The alpha of a corner says how old the roof is there, and so how much moss it has. New tiles have none.
const NEW: f32 = 0.03;
/// The squares that the rain finds a roof by.
const SQUARE_M: f32 = 8.0;

/// What there is in a wall that looks out of the roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    Panes,
    Hatch,
    Slats,
    /// A gable as high as the roof, with a hatch or panes, and with a frame if the house is of timber.
    Great {
        hatch: bool,
        oak: bool,
    },
}

impl Face {
    fn of(word: &str) -> Self {
        match word {
            "panes" => Self::Panes,
            "hatch" => Self::Hatch,
            "slats" => Self::Slats,
            great if great.starts_with("great") => Self::Great {
                hatch: great.contains("hatch"),
                oak: great.contains("oak"),
            },
            other => panic!("{other} in roofs.tsv"),
        }
    }
}

/// What stands on a roof. A place on it is `at`, in metres along the ridge from its first end, on one of its
/// two sides.
#[derive(Debug)]
enum Thing {
    /// A small house that looks out of the roof, its front at `down` from the ridge (0) to the wall (1).
    Gabled {
        side: usize,
        at: f32,
        wide: f32,
        down: f32,
        walls: f32,
        steep: f32,
        over: f32,
        face: Face,
    },
    /// A long low light under a roof of its own, which goes up to `end`.
    Shed {
        side: usize,
        at: f32,
        wide: f32,
        down: f32,
        walls: f32,
        end: f32,
        face: Face,
    },
    /// What is in the wall under an end of the ridge.
    Gable {
        end: usize,
        walls: f32,
        face: Face,
    },
    Stack {
        at: f32,
        flues: usize,
        wide: f32,
    },
    /// Some courses of tiles of another firing.
    Patch {
        side: usize,
        at: f32,
        down: f32,
        wide: f32,
        high: f32,
        shade: f32,
        clean: bool,
    },
}

/// What a roof lies over.
#[derive(Debug)]
enum Over {
    /// A part of the house: from and to along its ridge and across it. A turned one has its ridge across.
    Part {
        u: [f32; 2],
        v: [f32; 2],
        turn: bool,
    },
    /// A rectangle on the map, by its least and its greatest corner.
    Map([Vec2; 2]),
}

/// How a roof ends.
#[derive(Clone, Copy, Debug)]
struct End {
    /// How far the tiles go past the wall there. Less than nothing if it goes in under another roof.
    verge: f32,
    /// How far down from the ridge a hip begins, or 0 for a gable, and how steep it is.
    cut: f32,
    pitch: f32,
}

/// One roof as the table has it.
#[derive(Debug)]
struct Plan {
    over: Over,
    /// How high its foot is over the eaves of the house, and its ridge over that.
    low: f32,
    rise: f32,
    ends: [End; 2],
    /// How far its eaves go past the wall on either side.
    reach: [f32; 2],
    /// How much the ridge hangs, and how far from the middle.
    sag: f32,
    lean: f32,
    /// How far in from its ends the ridge stays straight.
    straight: [f32; 2],
    parts: usize,
    /// The tiles of either side, if they are not those of the house.
    tiles: [Option<[f32; 3]>; 2],
    /// Where the eaves are cut away for a gable that stands on the wall.
    notches: [Vec<[f32; 2]>; 2],
    things: Vec<Thing>,
}

/// The roofs of a house.
struct Known {
    /// The walls that had a front when the table was written.
    fronts: Vec<usize>,
    roofs: Vec<Plan>,
}

static KNOWN: LazyLock<HashMap<&'static str, Known>> = LazyLock::new(|| read(TABLE));

fn read(table: &'static str) -> HashMap<&'static str, Known> {
    let mut houses = HashMap::new();
    let mut house = "";
    for line in table.lines().filter(|line| !line.starts_with('#')) {
        let mut words = line.split_ascii_whitespace();
        let Some(first) = words.next() else { continue };
        if first == "house" {
            house = words.next().expect("a house in roofs.tsv");
            let walls = words.next().expect("its fronts in roofs.tsv");
            let walls = walls.split(',').filter(|wall| *wall != "-");
            let known = Known {
                fronts: walls.map(|wall| wall.parse().unwrap()).collect(),
                roofs: Vec::new(),
            };
            houses.insert(house, known);
            continue;
        }
        let known = houses.get_mut(house).expect("a house before its roofs");
        let mut number = || -> f32 {
            let word = words.next().expect("a number in roofs.tsv");
            word.parse()
                .unwrap_or_else(|_| panic!("{word} is no number: {line}"))
        };
        match first {
            "roof" => {
                let [u0, u1, v0, v1, turn, low, rise] = std::array::from_fn(|_| number());
                let ends = std::array::from_fn(|_| {
                    let [verge, cut, pitch] = std::array::from_fn(|_| number());
                    End { verge, cut, pitch }
                });
                let reach = std::array::from_fn(|_| number());
                let [sag, lean] = std::array::from_fn(|_| number());
                let straight = std::array::from_fn(|_| number());
                let parts = number() as usize;
                let tiles = std::array::from_fn(|_| {
                    let colour: [f32; 3] = std::array::from_fn(|_| number());
                    (colour[0] > 0.0).then_some(colour)
                });
                known.roofs.push(Plan {
                    over: Over::Part {
                        u: [u0, u1],
                        v: [v0, v1],
                        turn: turn > 0.5,
                    },
                    low,
                    rise,
                    ends,
                    reach,
                    sag,
                    lean,
                    straight,
                    parts,
                    tiles,
                    notches: default(),
                    things: Vec::new(),
                });
            }
            "sunk" => {
                let [x0, z0, x1, z1, low, rise, sag, lean] = std::array::from_fn(|_| number());
                let bare = End {
                    verge: 0.0,
                    cut: 0.0,
                    pitch: 1.0,
                };
                known.roofs.push(Plan {
                    over: Over::Map([vec2(x0, z0), vec2(x1, z1)]),
                    low,
                    rise,
                    ends: [bare; 2],
                    reach: [0.0; 2],
                    sag,
                    lean,
                    straight: [0.0; 2],
                    parts: number() as usize,
                    tiles: [None; 2],
                    notches: default(),
                    things: Vec::new(),
                });
            }
            _ => {
                let roof = known.roofs.last_mut().expect("a roof before what is on it");
                if first == "notch" {
                    let side = number() as usize;
                    roof.notches[side].push([number(), number()]);
                    continue;
                }
                let thing = thing(first, &mut number, line);
                roof.things.push(thing);
            }
        }
    }
    houses
}

/// A line of the table that says what stands on a roof.
fn thing(first: &str, number: &mut dyn FnMut() -> f32, line: &str) -> Thing {
    let face = || Face::of(line.rsplit(' ').next().unwrap_or_default());
    match first {
        "gabled" => Thing::Gabled {
            side: number() as usize,
            at: number(),
            wide: number(),
            down: number(),
            walls: number(),
            steep: number(),
            over: number(),
            face: face(),
        },
        "shed" => Thing::Shed {
            side: number() as usize,
            at: number(),
            wide: number(),
            down: number(),
            walls: number(),
            end: number(),
            face: face(),
        },
        "gable" => Thing::Gable {
            end: number() as usize,
            walls: number(),
            face: face(),
        },
        "stack" => Thing::Stack {
            at: number(),
            flues: number() as usize,
            wide: number(),
        },
        "patch" => Thing::Patch {
            side: number() as usize,
            at: number(),
            down: number(),
            wide: number(),
            high: number(),
            shade: number(),
            clean: number() > 0.5,
        },
        other => panic!("{other} in roofs.tsv"),
    }
}

/// Whether the table knows all the walls of a house that have a front. One that came later is made for the
/// plain gable, and goes into the roof behind it.
fn fits(known: &Known, building: &Building) -> bool {
    let edges = 0..building.polygon.len();
    let mut fronts = edges.filter(|&edge| fronts::on_street(building, edge));
    fronts.all(|edge| known.fronts.contains(&edge))
}

/// The roofs that a house has other than the plain gable.
fn known(building: &Building) -> Option<&'static Known> {
    static PLAIN: LazyLock<bool> = LazyLock::new(|| {
        let plain = std::env::var_os(LEVER).is_some();
        if plain {
            info!("[roofs] {LEVER}: every house has the plain gable");
        }
        plain
    });
    let known = KNOWN.get(building.id.as_str())?;
    (!*PLAIN && fits(known, building)).then_some(known)
}

/// The corners of a house from the first end of its ridge to the other, on the one side of it and on
/// the other. The ridge joins the middles of the two short walls, as in `add_building_roof`.
fn sides(ring: &[[f32; 2]]) -> [[Vec2; 2]; 2] {
    let p = [0, 1, 2, 3].map(|k| Vec2::from_array(ring[k]));
    if p[0].distance(p[1]) <= p[1].distance(p[2]) {
        [[p[0], p[3]], [p[1], p[2]]]
    } else {
        [[p[1], p[0]], [p[2], p[3]]]
    }
}

/// A roof in its place. A place on it is `s`, in metres along the ridge from its first end, and `t`, from the
/// ridge (0) down to the wall (1), on one of its two sides.
#[derive(Clone)]
struct Roof {
    plan: &'static Plan,
    /// The line of the wall on either side, from the first end to the other.
    walls: [[Vec2; 2]; 2],
    ridge: [Vec2; 2],
    foot: f32,
    long: f32,
    along: Vec2,
    half: [f32; 2],
    out: [Vec2; 2],
}

impl Roof {
    fn new(plan: &'static Plan, ring: &[[f32; 2]], eave: f32) -> Self {
        let walls = match plan.over {
            Over::Part { u, v, turn } => {
                let [[a, b], [c, d]] = sides(ring);
                let at = |u: f32, v: f32| a.lerp(b, u).lerp(c.lerp(d, u), v);
                if turn {
                    [
                        [at(u[0], v[0]), at(u[0], v[1])],
                        [at(u[1], v[0]), at(u[1], v[1])],
                    ]
                } else {
                    [
                        [at(u[0], v[0]), at(u[1], v[0])],
                        [at(u[0], v[1]), at(u[1], v[1])],
                    ]
                }
            }
            Over::Map([low, high]) => [[low, vec2(high.x, low.y)], [vec2(low.x, high.y), high]],
        };
        let ridge = [0, 1].map(|end| (walls[0][end] + walls[1][end]) * 0.5);
        let middle = (ridge[0] + ridge[1]) * 0.5;
        let out = walls.map(|[near, far]| (near + far) * 0.5 - middle);
        let long = ridge[0].distance(ridge[1]);
        Self {
            plan,
            walls,
            ridge,
            foot: eave + plan.low,
            long,
            along: (ridge[1] - ridge[0]) / long,
            half: out.map(Vec2::length),
            out: out.map(Vec2::normalize_or_zero),
        }
    }

    /// How high the ridge is over the foot of the roof. It is an old beam, and hangs between its ends.
    /// Where the gable of a front runs into it, it is as straight as it was.
    fn crest(&self, s: f32) -> f32 {
        let [first, last] = self.plan.straight;
        let x = ((s - first) / (self.long - first - last).max(1e-6)).clamp(0.0, 1.0);
        let hang = (PI * x).sin() * (1.0 + self.plan.lean * (PI * x).cos());
        self.plan.rise - self.plan.sag * hang
    }

    fn height(&self, s: f32, t: f32) -> f32 {
        self.crest(s) * (1.0 - t)
    }

    /// A place of the roof on the map. Past the walls it goes on the way it went, as far as the eaves reach.
    fn flat(&self, s: f32, side: usize, t: f32) -> Vec2 {
        let x = s / self.long;
        // Past its ends the roof goes on as well, so the share may be more than one.
        let on = |[near, far]: [Vec2; 2]| near + (far - near) * x;
        let (top, low) = (on(self.ridge), on(self.walls[side]));
        top + (low - top) * t.min(1.0) + self.out[side] * ((t - 1.0).max(0.0) * self.half[side])
    }

    /// The same at a height over its foot.
    fn raised(&self, s: f32, side: usize, t: f32, y: f32) -> Vec3 {
        self.flat(s, side, t).extend(self.foot + y).xzy()
    }

    fn at(&self, s: f32, side: usize, t: f32) -> Vec3 {
        self.raised(s, side, t, self.height(s, t))
    }

    fn verge(&self, end: usize) -> f32 {
        self.plan.ends[end].verge.max(0.0)
    }

    /// Where the ridge ends, for each of its ends.
    fn tips(&self) -> [f32; 2] {
        let tip = self.plan.ends.map(|end| {
            if end.cut > 0.0 {
                (end.cut * self.plan.rise / end.pitch - end.verge).max(0.0)
            } else {
                -end.verge.max(0.0)
            }
        });
        [tip[0], self.long - tip[1]]
    }

    /// The ends of the roof with its overhang.
    fn edges(&self) -> [f32; 2] {
        [-self.verge(0), self.long + self.verge(1)]
    }

    fn level(&self) -> Vec3 {
        vec3(self.along.x, 0.0, self.along.y)
    }

    fn away(&self, side: usize) -> Vec3 {
        vec3(self.out[side].x, 0.0, self.out[side].y)
    }

    fn notched(&self, side: usize, s: f32) -> bool {
        let notches = &self.plan.notches[side];
        notches.iter().any(|[from, to]| (*from..=*to).contains(&s))
    }

    /// How high the roof is at a place on the map. None where there is none.
    fn over(&self, at: Vec2) -> Option<f32> {
        let from = at - self.ridge[0];
        // Most of those that are asked are not over this place.
        let span = self.half[0].max(self.half[1]) + 1.0;
        if from.dot(self.along.perp()).abs() > span
            || (from.dot(self.along) - self.long * 0.5).abs() > self.long * 0.5 + 1.0
        {
            return None;
        }
        let across = from - self.along * from.dot(self.along);
        let side = usize::from(across.dot(self.out[1]) > 0.0);
        // Few houses are quite square, so the way from the ridge to the wall turns a little along it.
        let (mut x, mut t, mut low) = (0.5, 0.0, Vec2::ZERO);
        for _ in 0..4 {
            let on = |[near, far]: [Vec2; 2]| near + (far - near) * x;
            let top = on(self.ridge);
            low = on(self.walls[side]);
            let reach = low - top;
            t = (at - top).dot(reach) / reach.length_squared();
            x += (at - (top + reach * t)).dot(self.along) / self.long;
        }
        if t > 1.0 {
            t = 1.0 + (at - low).dot(self.out[side]) / self.half[side];
        }
        let s = x * self.long;
        let edges = self.edges();
        if !(edges[0]..=edges[1]).contains(&s) || t > 1.0 + self.plan.reach[side] / self.half[side]
        {
            return None;
        }
        let mut best = (t <= 1.0 || !self.notched(side, s)).then(|| self.height(s, t));
        for (end, (tip, edge)) in self.tips().into_iter().zip(edges).enumerate() {
            let cut = self.plan.ends[end].cut;
            if cut > 0.0 && (s - edge).abs() < (tip - edge).abs() {
                let (foot, head) = (self.height(edge, cut), self.crest(tip));
                let hip = foot + (head - foot) * (s - edge) / (tip - edge);
                best = best.map(|best| best.min(hip));
            }
        }
        for thing in &self.plan.things {
            let own = match *thing {
                Thing::Gabled {
                    side: own,
                    at,
                    wide,
                    down,
                    walls,
                    steep,
                    over,
                    ..
                } => {
                    let top = self.height(at, down) + walls + wide * 0.5 * steep;
                    let back = self.back(at, top);
                    let aside = (s - at).abs();
                    (own == side
                        && aside <= wide * 0.5 + ASIDE_M
                        && (back..=down + over / self.half[side]).contains(&t))
                    .then_some(top - aside * steep)
                }
                Thing::Shed {
                    side: own,
                    at,
                    wide,
                    down,
                    walls,
                    end,
                    ..
                } => {
                    let [ahead, low, high] = self.lid(at, side, down, walls, end);
                    (own == side
                        && (s - at).abs() <= wide * 0.5 + 0.16
                        && (end..=ahead).contains(&t))
                    .then(|| high + (low - high) * (t - end) / (ahead - end))
                }
                _ => None,
            };
            best = match (best, own) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            };
        }
        best.map(|y| self.foot + y)
    }

    /// How far down the roof is as high as `y` over its foot, or a hair above that.
    fn back(&self, s: f32, y: f32) -> f32 {
        (1.0 - y / self.crest(s) - 0.02).max(0.0)
    }

    /// The roof of a long low light: where its lower edge is, and how high that and its upper one are.
    fn lid(&self, s: f32, side: usize, down: f32, walls: f32, end: f32) -> [f32; 3] {
        let (low, high) = (self.height(s, down) + walls, self.height(s, end));
        let ahead = down + 0.26 / self.half[side];
        let droop = low - (high - low) / (down - end) * (ahead - down);
        [ahead, droop + 0.03, high + 0.03]
    }
}

/// What a face is of. Tiles have a colour, if it is not that of the house.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    Tile(Option<[f32; 3]>),
    Wall,
    Stone,
    Oak,
    Dark,
    Pot,
}

/// How a face looks.
#[derive(Clone, Copy, Debug)]
struct Skin {
    of: Of,
    shade: f32,
    /// Nobody sees it from far away.
    small: bool,
    /// New tiles, without moss.
    clean: bool,
}

const fn skin(of: Of, shade: f32) -> Skin {
    Skin {
        of,
        shade,
        small: false,
        clean: false,
    }
}

const WALL: Skin = skin(Of::Wall, 1.0);

/// A flat face of three to five corners, each with its place in the picture.
struct Piece {
    skin: Skin,
    corners: [(Vec3, Vec2); 5],
    count: usize,
    normal: Vec3,
}

impl Piece {
    fn corners(&self) -> &[(Vec3, Vec2)] {
        &self.corners[..self.count]
    }
}

/// The way that a face looks by the turn of its corners. Its length is twice the area.
fn turn(points: &[Vec3]) -> Vec3 {
    let first = points[0];
    let pairs = points[1..].windows(2);
    pairs
        .map(|pair| (pair[0] - first).cross(pair[1] - first))
        .sum()
}

/// A face of four corners that is not quite flat is cut along the diagonal that lies higher, so that
/// nothing of it is lower than the beams beneath it. The cut goes from the first corner.
fn upward(points: [Vec3; 4]) -> [Vec3; 4] {
    let [a, b, c, d] = points;
    let [ac, bd, ab] = [c - a, d - b, b - a].map(|way| way.xz());
    let area = ac.perp_dot(bd);
    if area.abs() < 1e-6 {
        return points;
    }
    let [s, t] = [ab.perp_dot(bd) / area, ab.perp_dot(ac) / area];
    if a.y + (c.y - a.y) * s >= b.y + (d.y - b.y) * t {
        points
    } else {
        [b, c, d, a]
    }
}

/// A wall that looks out: a point of it by how far along it is and how high, and which way is out.
struct Front<'a> {
    at: &'a dyn Fn(f32, f32) -> Vec3,
    way: Vec3,
}

impl Front<'_> {
    fn off(&self, x: f32, y: f32, far: f32) -> Vec3 {
        (self.at)(x, y) + self.way * far
    }
}

/// The roofs of a house, face by face.
pub(super) struct Raised {
    pieces: Vec<Piece>,
    /// Where the smoke comes out, from the first chimney on.
    flues: Vec<Vec3>,
    /// The walls below: where each begins, which way it goes and which way is out. The picture of the
    /// stone goes on from them.
    walls: Vec<[Vec2; 3]>,
}

impl Raised {
    fn new(ring: &[[f32; 2]]) -> Self {
        let turn = plan::signed_area(ring).signum();
        let next = ring.iter().cycle().skip(1);
        let walls = ring.iter().zip(next).map(|(a, b)| {
            let [a, b] = [a, b].map(|corner| Vec2::from_array(*corner));
            let way = (b - a).normalize_or_zero();
            [a, way, vec2(way.y, -way.x) * turn]
        });
        Self {
            pieces: Vec::new(),
            flues: Vec::new(),
            walls: walls.collect(),
        }
    }

    /// A face that looks the way `way`, or upwards if there is none.
    fn face(&mut self, skin: Skin, corners: &[(Vec3, Vec2)], way: Option<Vec3>) {
        // Where two corners meet it has one less.
        let mut kept = [corners[0]; 5];
        let mut count = 0;
        let mut before = corners[corners.len() - 1].0;
        for &corner in corners {
            if corner.0.distance_squared(before) > 1e-8 {
                kept[count] = corner;
                count += 1;
            }
            before = corner.0;
        }
        if count < 3 {
            return;
        }
        let points = kept.map(|(point, _)| point);
        let turned = turn(&points[..count]);
        if turned.length_squared() < 1e-8 {
            return;
        }
        let up = if turned.y < 0.0 { -turned } else { turned };
        let normal = way.unwrap_or(up).normalize();
        if turned.dot(normal) < 0.0 {
            // It is still cut from the same corner.
            kept[1..count].reverse();
        }
        self.pieces.push(Piece {
            skin,
            corners: kept,
            count,
            normal,
        });
    }

    /// A piece of a wall.
    fn wall(&mut self, skin: Skin, points: &[Vec3], way: Vec3) {
        let out = way.xz();
        let facing = |wall: &&[Vec2; 3]| wall[2].dot(out);
        let below = self
            .walls
            .iter()
            .max_by(|a, b| facing(a).total_cmp(&facing(b)));
        let &[from, along, _] = below.expect("a house has walls");
        let mut corners = [(Vec3::ZERO, Vec2::ZERO); 5];
        for (corner, &point) in corners.iter_mut().zip(points) {
            let place = vec2((point.xz() - from).dot(along), point.y) / PICTURE_M;
            *corner = (point, place);
        }
        self.face(skin, &corners[..points.len()], Some(way));
    }

    /// Part of a wall that looks out, or something flat on it.
    fn sheet(&mut self, skin: Skin, front: &Front, x: [f32; 2], y: [f32; 2], far: f32) {
        let corners = [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])];
        let points = corners.map(|(x, y)| front.off(x, y, far));
        self.wall(skin, &points, front.way);
    }

    /// A squared timber with its face towards `way`, too small to be seen from far away. Nobody sees the
    /// back of it, and seldom its edges.
    fn board(&mut self, shade: f32, [a, b]: [Vec3; 2], [wide, deep]: [f32; 2], way: Vec3) {
        self.beam([shade, 0.0], [a, b], [wide, deep], way);
    }

    /// The same with its edges, if they have a shade.
    fn beam(
        &mut self,
        [shade, edges]: [f32; 2],
        [a, b]: [Vec3; 2],
        [wide, deep]: [f32; 2],
        way: Vec3,
    ) {
        let oak = |shade: f32| Skin {
            small: true,
            ..skin(Of::Oak, shade)
        };
        let axis = (b - a).normalize_or_zero();
        let side = way.cross(axis).normalize_or_zero() * (wide * 0.5);
        let (long, front) = (a.distance(b) / PLANK_M, way * deep);
        let plank = |points: [Vec3; 4], across: f32| {
            let across = across / PLANK_M;
            let places = [
                Vec2::ZERO,
                vec2(0.0, long),
                vec2(across, long),
                vec2(across, 0.0),
            ];
            std::array::from_fn::<_, 4, _>(|k| (points[k], places[k]))
        };
        let face = [
            a - side + front,
            b - side + front,
            b + side + front,
            a + side + front,
        ];
        self.face(oak(shade), &plank(face, wide), Some(way));
        if edges > 0.0 {
            for side in [side, -side] {
                let edge = [a + side, b + side, b + side + front, a + side + front];
                self.face(oak(edges), &plank(edge, deep), Some(side));
            }
        }
    }

    /// A dark pane in a frame, with a bar down the middle.
    fn pane(&mut self, front: &Front, x: [f32; 2], y: [f32; 2]) {
        self.sheet(skin(Of::Dark, 1.0), front, x, y, 0.02);
        let middle = (x[0] + x[1]) * 0.5;
        for [a, b] in [
            [(x[0], y[0]), (x[0], y[1])],
            [(x[1], y[0]), (x[1], y[1])],
            [(x[0] - 0.04, y[0]), (x[1] + 0.04, y[0])],
            [(x[0], y[1]), (x[1], y[1])],
            [(middle, y[0]), (middle, y[1])],
        ] {
            let ends = [a, b].map(|(x, y)| front.off(x, y, 0.02));
            self.board(1.0, ends, [0.07, 0.035], front.way);
        }
    }

    /// Two leaves with iron across them, and over them a beam with a rope.
    fn hatch(&mut self, front: &Front, wide: f32, y: [f32; 2], beam: f32) {
        let middle = (y[0] + y[1]) * 0.5;
        for leaf in [[-wide, -0.015], [0.015, wide]] {
            self.sheet(skin(Of::Oak, 0.55), front, leaf, y, 0.03);
            let iron = leaf.map(|x| if x.abs() < 0.06 { x * 4.0 } else { x });
            let ends = iron.map(|x| front.off(x, middle, 0.03));
            self.board(0.25, ends, [0.07, 0.015], front.way);
        }
        let ends = [front.off(0.0, beam, 0.0), front.off(0.0, beam, 0.95)];
        for way in [Vec3::Y, Vec3::NEG_Y] {
            self.beam([1.0, 0.8], ends, [0.15, 0.08], way);
        }
        let rope = front.off(0.0, beam, 0.85);
        let down = |y: f32| rope - Vec3::Y * y;
        self.board(1.0, [rope, down(0.75)], [0.03, 0.015], front.way);
        self.board(0.3, [down(0.72), down(0.92)], [0.10, 0.05], front.way);
    }

    /// The front of a gable as high as the roof: a row of panes, a hole for the loft over them, and in a
    /// house of timber its frame. Or it is the gable of a warehouse, with a hatch.
    fn great(
        &mut self,
        front: &Front,
        half: f32,
        walls: f32,
        top: f32,
        steep: f32,
        [hatch, oak]: [bool; 2],
    ) {
        let room = |y: f32| half - (y - walls).max(0.0) / steep;
        let tall = top > 2.6;
        let y0 = if tall { 0.62 } else { 0.42 };
        let y1 = y0 + if tall { 1.0 } else { 0.72 };
        let wide = if hatch {
            let (head, beam) = if tall { (1.95, 0.55) } else { (1.3, 0.25) };
            self.hatch(front, 0.75, [0.15, head], y1 + beam);
            0.95
        } else {
            let count = (((room(y1) - 0.28) * 2.0 / 1.08) as i32).clamp(1, 4) as f32;
            for i in 0..count as usize {
                let x = (i as f32 - (count - 1.0) * 0.5) * 1.08;
                self.pane(front, [x - 0.39, x + 0.39], [y0, y1]);
            }
            if top - y1 > 1.35 {
                self.pane(front, [-0.24, 0.24], [y1 + 0.42, y1 + 0.95]);
            }
            count * 0.54 + 0.05
        };
        if !oak {
            return;
        }
        let tie = y1 + 0.17;
        let mut beam = |a: [f32; 2], b: [f32; 2]| {
            let ends = [a, b].map(|[x, y]| front.off(x, y, 0.0));
            self.board(1.0, ends, [0.15, PROUD_M], front.way);
        };
        if !hatch {
            let reach = room(tie) - 0.06;
            beam([-reach, tie], [reach, tie]);
            beam([0.0, tie], [0.0, top - 0.12]);
        }
        for side in [-1.0, 1.0] {
            beam([side * wide, 0.0], [side * wide, tie]);
            let far = room(0.95) - 0.10;
            if far - wide > 0.5 {
                beam([side * far, 0.0], [side * wide, tie - 0.35]);
            }
        }
    }

    /// What is in the front of a small house on a roof, from `base` to `low` at its sides and to `top`
    /// in the middle.
    fn small(&mut self, front: &Front, half: f32, [base, low, top]: [f32; 3], face: Face) {
        for x in [0.07 - half, half - 0.07] {
            let ends = [base, low].map(|y| front.off(x, y, 0.0));
            self.board(1.0, ends, [0.14, PROUD_M], front.way);
        }
        if top > low {
            let ends = [-half, half].map(|x| front.off(x, low, 0.0));
            self.board(1.0, ends, [0.14, 0.06], front.way);
        }
        match face {
            Face::Hatch => {
                let wide = (half - 0.18).min(0.75);
                let beam = low + (top - low) * 0.42;
                self.hatch(front, wide, [base + 0.12, low - 0.10], beam);
            }
            Face::Slats => {
                let (y0, y1) = (base + 0.14, low - 0.10);
                let across = [0.14 - half, half - 0.14];
                self.sheet(skin(Of::Dark, 1.0), front, across, [y0, y1], 0.015);
                for i in 0..4 {
                    let y = y0 + 0.08 + (y1 - y0) * (i as f32 + 0.5) / 4.0;
                    let ends = [0.12 - half, half - 0.12].map(|x| front.off(x, y, 0.02));
                    self.board(0.8, ends, [0.13, 0.035], front.way);
                }
            }
            Face::Panes | Face::Great { .. } => {
                // Panes no wider than those of the storeys below, with the wall to be seen round
                // them, and one more under a high gable.
                if top - low > 1.25 {
                    let high = low + 0.20 + ((top - low) * 0.42).min(0.72);
                    self.pane(front, [-0.29, 0.29], [low + 0.20, high]);
                }
                let count = ((2.0 * half - 0.5) / 1.05 + 0.5).floor().max(1.0);
                let step = (2.0 * half - 0.36) / count;
                let wide = (step - 0.22).min(0.80);
                for i in 0..count as usize {
                    let x = 0.18 - half + step * (i as f32 + 0.5);
                    let across = [x - wide * 0.5, x + wide * 0.5];
                    self.pane(front, across, [base + 0.34, low - 0.06]);
                }
            }
        }
    }
}

impl Roof {
    fn tiles(&self, side: usize) -> Skin {
        skin(Of::Tile(self.plan.tiles[side]), 1.0)
    }

    /// A piece of the roof: the courses run level, and the lower edge of a tile has the higher v.
    fn tile(&self, out: &mut Raised, skin: Skin, points: &[Vec3]) {
        let cut = <[Vec3; 4]>::try_from(points).map(upward);
        let points = cut.as_ref().map_or(points, |cut| cut.as_slice());
        let normal = turn(points).normalize_or(Vec3::Y);
        let normal = if normal.y < 0.0 { -normal } else { normal };
        let level = normal.cross(Vec3::Y).normalize_or(Vec3::X);
        let down = level.cross(normal);
        let down = if down.y > 0.0 { -down } else { down };
        let from = self.at(0.0, 1, 1.0);
        let mut corners = [(Vec3::ZERO, Vec2::ZERO); 5];
        for (corner, &point) in corners.iter_mut().zip(points) {
            let place = vec2((point - from).dot(level), (point - from).dot(down));
            *corner = (point, place / PICTURE_M);
        }
        out.face(skin, &corners[..points.len()], None);
    }

    /// Tiles hung on something upright that looks `way`, as those on the roof.
    fn hung(&self, out: &mut Raised, skin: Skin, points: &[Vec3], way: Vec3) {
        let from = self.at(0.0, 1, 1.0);
        let level = way.cross(Vec3::Y);
        let mut corners = [(Vec3::ZERO, Vec2::ZERO); 5];
        for (corner, &point) in corners.iter_mut().zip(points) {
            let place = vec2((point - from).dot(level), from.y - point.y);
            *corner = (point, place / PICTURE_M);
        }
        out.face(skin, &corners[..points.len()], Some(way));
    }

    /// The round tiles along a ridge.
    fn cap(&self, out: &mut Raised, skin: Skin, line: &[Vec3]) {
        for pair in line.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let way = (b - a).normalize_or_zero();
            let aside = way.cross(Vec3::Y).normalize_or_zero() * 0.20;
            let long = a.distance(b) / PICTURE_M;
            for side in [-1.0, 1.0] {
                let (up, low) = (Vec3::Y * 0.09, aside * side - Vec3::Y * 0.05);
                let corners = [
                    (a + up, Vec2::ZERO),
                    (b + up, vec2(long, 0.0)),
                    (b + low, vec2(long, 0.05)),
                    (a + low, vec2(0.0, 0.05)),
                ];
                out.face(skin, &corners, None);
            }
        }
    }

    /// The large form: both slopes, the hips, the walls under its ends and the ridge.
    fn slopes(&self, out: &mut Raised) {
        let plan = self.plan;
        let [tips, edges] = [self.tips(), self.edges()];
        let cuts = plan.ends.map(|end| end.cut);
        let [first, last] = [plan.straight[0], self.long - plan.straight[1]];
        // The ridge bends in so many places.
        let mut bends = vec![tips[0]];
        let steps = (0..=plan.parts).filter(|_| plan.sag > 0.0);
        let steps = steps.map(|i| first + (last - first) * i as f32 / plan.parts as f32);
        bends.extend(steps.filter(|s| (tips[0] + 0.15..tips[1] - 0.15).contains(s)));
        bends.push(tips[1]);
        let line: Vec<Vec3> = bends.iter().map(|&s| self.at(s, 1, 0.0)).collect();
        // Under a hip the slope ends in a line from the tip of the ridge down to the edge.
        let head = |s: f32| {
            if s < tips[0] {
                cuts[0] * (tips[0] - s) / (tips[0] - edges[0])
            } else if s > tips[1] {
                cuts[1] * (s - tips[1]) / (edges[1] - tips[1])
            } else {
                0.0
            }
        };
        for side in [0, 1] {
            let foot = 1.0 + plan.reach[side] / self.half[side];
            let [from, to] = [0, 1].map(|end| {
                if cuts[end] > 0.0 {
                    edges[end]
                } else {
                    tips[end]
                }
            });
            let sills = plan.notches[side].iter().flatten().copied();
            let sills: Vec<f32> = sills
                .filter(|s| (from + 0.001..to - 0.001).contains(s))
                .collect();
            let clear = |s: &f32| sills.iter().all(|sill| (s - sill).abs() > 0.25);
            let inner = &bends[1..bends.len() - 1];
            let mut places: Vec<f32> = inner.iter().copied().filter(clear).collect();
            places.extend([from, to]);
            places.extend(tips);
            // Under a hip there is a bend over the corner of the walls as well.
            let corners = [0.0, self.long].into_iter().zip(cuts);
            places.extend(corners.filter(|(_, cut)| *cut > 0.0).map(|(s, _)| s));
            places.extend(&sills);
            places.sort_by(f32::total_cmp);
            places.dedup_by(|a, b| (*a - *b).abs() < 0.001);
            for pair in places.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let low = if self.notched(side, (a + b) * 0.5) {
                    1.0
                } else {
                    foot
                };
                let points = [
                    self.at(a, side, low),
                    self.at(b, side, low),
                    self.at(b, side, head(b)),
                    self.at(a, side, head(a)),
                ];
                self.tile(out, self.tiles(side), &points);
            }
        }
        for end in [0, 1] {
            if plan.ends[end].verge < 0.0 {
                continue;
            }
            let (tip, edge, cut) = (tips[end], edges[end], cuts[end]);
            let wall = [0.0, self.long][end];
            let way = self.level() * [-1.0, 1.0][end];
            let [left, right] = [0, 1].map(|side| self.at(wall, side, 1.0));
            if cut == 0.0 {
                out.wall(WALL, &[left, right, self.at(wall, 1, 0.0)], way);
                continue;
            }
            let peak = self.at(tip, 1, 0.0);
            let corners = [0, 1].map(|side| self.at(edge, side, cut));
            self.tile(out, self.tiles(end), &[corners[0], corners[1], peak]);
            // The wall goes up under the hip, and the hip is this high there.
            let low = self.height(edge, cut);
            let y = low + (self.crest(tip) - low) * self.verge(end) / (tip - edge).abs();
            if y > 0.05 {
                let ends = corners.map(|corner| corner - Vec3::Y * 0.07);
                out.board(1.0, ends, [0.14, 0.03], way);
                let t = 1.0 - y / self.crest(wall);
                let head = [1, 0].map(|side| self.at(wall, side, t));
                out.wall(WALL, &[left, right, head[0], head[1]], way);
            }
        }
        self.cap(out, self.tiles(0), &line);
    }

    fn things(&self, out: &mut Raised) {
        for thing in &self.plan.things {
            match *thing {
                Thing::Gabled {
                    side,
                    at,
                    wide,
                    down,
                    walls,
                    steep,
                    over,
                    face,
                } => self.gabled(out, side, at, wide, down, walls, steep, over, face),
                Thing::Shed {
                    side,
                    at,
                    wide,
                    down,
                    walls,
                    end,
                    face,
                } => self.shed(out, side, at, wide, down, walls, end, face),
                Thing::Gable { end, walls, face } => self.gable(out, end, walls, face),
                Thing::Stack { at, flues, wide } => self.stack(out, at, flues, wide),
                Thing::Patch {
                    side,
                    at,
                    down,
                    wide,
                    high,
                    shade,
                    clean,
                } => {
                    let tiles = Skin {
                        shade,
                        clean,
                        ..self.tiles(side)
                    };
                    self.patch(out, tiles, side, at, down, wide, high);
                }
            }
        }
    }

    /// A small house that looks out of the roof. With its front on the wall of the house, which goes on
    /// up into it, it is a gable across the long side.
    #[allow(clippy::too_many_arguments)]
    fn gabled(
        &self,
        out: &mut Raised,
        side: usize,
        s: f32,
        wide: f32,
        t: f32,
        walls: f32,
        steep: f32,
        over: f32,
        face: Face,
    ) {
        let (base, half) = (self.height(s, t), wide * 0.5);
        let low = base + walls;
        let top = low + half * steep;
        let place = |x: f32, y: f32| self.raised(s + x, side, t, y);
        let front = Front {
            at: &place,
            way: self.away(side),
        };
        let foot = if t >= 1.0 { 0.0 } else { base - 0.05 };
        let wall = [
            place(-half, foot),
            place(half, foot),
            place(half, low),
            place(0.0, top),
            place(-half, low),
        ];
        out.wall(WALL, &wall, front.way);
        // Its cheeks are boarded.
        if walls > 0.1 {
            for x in [-1.0, 1.0] {
                let back = self.raised(s + half * x, side, self.back(s, low), low);
                let cheek = [place(half * x, foot), place(half * x, low), back];
                out.wall(skin(Of::Oak, 0.85), &cheek, self.level() * x);
            }
        }
        let ahead = t + over / self.half[side];
        let droop = low - ASIDE_M * steep;
        let ridge = [
            self.raised(s, side, ahead, top),
            self.raised(s, side, self.back(s, top), top),
        ];
        for x in [-1.0, 1.0] {
            let aside = s + (half + ASIDE_M) * x;
            let eaves = self.raised(aside, side, ahead, droop);
            let rear = self.raised(aside, side, self.back(s, droop).min(ahead), droop);
            self.tile(out, self.tiles(side), &[eaves, ridge[0], ridge[1], rear]);
            // The boards that cover the ends of the tiles.
            let ends = [eaves, ridge[0]].map(|end| end - Vec3::Y * 0.05);
            out.board(1.0, ends, [0.15, 0.03], front.way);
        }
        match face {
            Face::Great { hatch, oak } => {
                self.cap(out, self.tiles(side), &ridge);
                out.great(&front, half, walls, top, steep, [hatch, oak]);
            }
            face => out.small(&front, half, [base, low, top], face),
        }
    }

    /// A long low light under a roof of its own that lies flatter than the rest.
    #[allow(clippy::too_many_arguments)]
    fn shed(
        &self,
        out: &mut Raised,
        side: usize,
        s: f32,
        wide: f32,
        t: f32,
        walls: f32,
        end: f32,
        face: Face,
    ) {
        let (base, half) = (self.height(s, t), wide * 0.5);
        let (low, top) = (base + walls, self.height(s, end));
        let place = |x: f32, y: f32| self.raised(s + x, side, t, y);
        let front = Front {
            at: &place,
            way: self.away(side),
        };
        out.sheet(WALL, &front, [-half, half], [base - 0.05, low], 0.0);
        // Its cheeks are hung with tiles. Of boards they were paler than the roof, and from the side one saw
        // nothing of it but them.
        let tiles = |shade: f32| Skin {
            shade,
            ..self.tiles(side)
        };
        for x in [-1.0, 1.0] {
            let back = self.raised(s + half * x, side, end, top);
            let cheek = [place(half * x, base - 0.05), place(half * x, low), back];
            self.hung(out, tiles(0.8), &cheek, self.level() * x);
        }
        let [ahead, droop, high] = self.lid(s, side, t, walls, end);
        let aside = [s - half - 0.16, s + half + 0.16];
        let lid = [
            self.raised(aside[0], side, ahead, droop),
            self.raised(aside[1], side, ahead, droop),
            self.raised(aside[1], side, end, high),
            self.raised(aside[0], side, end, high),
        ];
        self.tile(out, self.tiles(side), &lid);
        let below = [lid[0], lid[1]].map(|end| end - Vec3::Y * 0.12);
        let edge = [below[0], below[1], lid[1], lid[0]];
        self.hung(out, tiles(0.55), &edge, front.way);
        out.small(&front, half, [base, low, low], face);
    }

    /// What is in the wall under an end of the ridge, where it looks out over a street.
    fn gable(&self, out: &mut Raised, end: usize, walls: f32, face: Face) {
        let Face::Great { hatch, oak } = face else {
            return;
        };
        let s = [0.0, self.long][end];
        let half = self.half[0].min(self.half[1]);
        let middle = self.raised(s, 1, 0.0, 0.0);
        let across = self.raised(s, 1, 1.0, 0.0) - self.raised(s, 0, 1.0, 0.0);
        let across = across.normalize_or_zero();
        let front = Front {
            at: &|x, y| middle + across * x + Vec3::Y * y,
            way: self.level() * [-1.0, 1.0][end],
        };
        let top = self.crest(s);
        out.great(&front, half, walls, top, top / half, [hatch, oak]);
    }

    /// A chimney on the ridge, with a course that stands out and a pot for every flue. It is as high over
    /// the ridge as that of `add_chimneys`.
    fn stack(&self, out: &mut Raised, s: f32, flues: usize, wide: f32) {
        let o = self.at(s, 1, 0.0);
        let along = self.level();
        let across = vec3(-along.z, 0.0, along.x);
        let long = wide * (1.0 + 0.62 * (flues as f32 - 1.0));
        let stone = skin(Of::Stone, 1.0);
        let pot = Skin {
            small: true,
            ..skin(Of::Pot, 1.0)
        };
        // The skin, from where to where over the ridge, half the size, where along the ridge, and how
        // light it is on top if one sees that.
        let mut blocks = vec![
            (stone, [-0.75, 0.94], [long, wide], 0.0, 0.0),
            (stone, [0.94, 1.16], [long + 0.07, wide + 0.07], 0.0, 0.6),
        ];
        blocks.extend((0..flues).map(|i| {
            let at = (i as f32 - (flues as f32 - 1.0) * 0.5) * wide * 1.24;
            (pot, [1.16, 1.38], [0.13, 0.13], at, 0.15)
        }));
        for (skin, [low, high], [u, v], at, lid) in blocks {
            let middle = o + along * at;
            let corner = |[a, b]: [f32; 2]| middle + along * (a * u) + across * (b * v);
            let ring = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(corner);
            let [low, high] = [low, high].map(|y| Vec3::Y * y);
            for k in 0..4 {
                let [p, q] = [ring[k], ring[(k + 1) % 4]];
                let way = ((p + q) * 0.5 - middle).normalize_or_zero();
                out.wall(skin, &[p + low, q + low, q + high, p + high], way);
            }
            if lid > 0.0 {
                let places = [Vec2::ZERO, vec2(u, 0.0), vec2(u, v), vec2(0.0, v)];
                let top: [_; 4] = std::array::from_fn(|k| (ring[k] + high, places[k] / PLANK_M));
                out.face(Skin { shade: lid, ..skin }, &top, Some(Vec3::Y));
            }
        }
        out.flues.push(o + Vec3::Y * 1.5);
    }

    /// Where the roof was mended: some courses of tiles of another firing, with ragged ends.
    #[allow(clippy::too_many_arguments)]
    fn patch(
        &self,
        out: &mut Raised,
        tiles: Skin,
        side: usize,
        s: f32,
        t: f32,
        wide: f32,
        high: f32,
    ) {
        let rows = (high / 0.45 + 0.5).floor().max(2.0) as usize;
        let course = high / rows as f32 / self.half[side].hypot(self.plan.rise);
        let at = |s: f32, t: f32| self.raised(s, side, t, self.height(s, t) + 0.022);
        for i in 0..rows {
            // Each reaches a little further to one side than the one over it, and then to the other.
            let a = s - wide * 0.5 + 0.27 * (i * 2 % 3) as f32;
            let b = s + wide * 0.5 - 0.27 * ((i + 1) * 2 % 3) as f32;
            let (t0, t1) = (t + course * i as f32, t + course * (i + 1) as f32);
            self.tile(out, tiles, &[at(a, t1), at(b, t1), at(b, t0), at(a, t0)]);
        }
    }
}

/// The head of the wall of the old Gaunt house, which goes up past the roofs behind it, and its side
/// towards them.
fn coping(out: &mut Raised, ring: &[[f32; 2]], top: f32) {
    let count = ring.len();
    let walls = out.walls.clone();
    let corner = |k: usize| Vec2::from_array(ring[k % count]);
    let inner = |k: usize| {
        let k = k % count;
        corner(k) - (walls[(k + count - 1) % count][2] + walls[k][2]) * COPING_M
    };
    for (k, [.., outward]) in walls.iter().enumerate() {
        let head = [corner(k), corner(k + 1), inner(k + 1), inner(k)];
        let head = head.map(|at| (at.extend(top).xzy(), at / PICTURE_M));
        // It has tiles on it, like any wall that the rain falls on.
        out.face(skin(Of::Tile(None), 1.0), &head, Some(Vec3::Y));
        let [a, b] = [corner(k), corner(k + 1)];
        let low = top - COPING_Y;
        let front = [(a, low), (b, low), (b, top), (a, top)];
        let front = front.map(|(at, y)| at.extend(y).xzy());
        out.wall(WALL, &front, outward.extend(0.0).xzy());
        let [a, b] = [inner(k), inner(k + 1)];
        let low = top - BEHIND_M;
        let back = [(a, low), (b, low), (b, top), (a, top)];
        let back = back.map(|(at, y)| at.extend(y).xzy());
        let way = -outward.extend(0.0).xzy();
        out.wall(skin(Of::Wall, 0.8), &back, way);
    }
}

/// The roofs of a house over its topmost walls, or None if it has the plain gable.
pub(super) fn raise(building: &Building, ring: &[[f32; 2]], eave: f32) -> Option<Raised> {
    let known = known(building)?;
    let mut out = Raised::new(ring);
    for plan in &known.roofs {
        let roof = Roof::new(plan, ring, eave);
        roof.slopes(&mut out);
        roof.things(&mut out);
    }
    if matches!(known.roofs[0].over, Over::Map(_)) {
        coping(&mut out, ring, eave + COPING_Y);
    }
    Some(out)
}

/// What a new colour is times an old one that is laid over it later.
fn over(new: [f32; 3], old: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|k| new[k] / old[k])
}

/// The brush for tiles that have a colour of their own, or for those of the house. `gator::Before::dress`
/// gives them the colour of the house over this.
fn tiled(own: Option<[f32; 3]>, kind: RoofKind, look: &Look, tint: [f32; 3]) -> [f32; 3] {
    let own = own.filter(|_| kind == RoofKind::Terracotta);
    own.map_or(tint, |own| over(own, look.roof))
}

/// The brush for what others build on to a house and cover with the same tiles.
pub(super) fn brush(building: &Building, kind: RoofKind, tint: [f32; 3]) -> [f32; 3] {
    let own = known(building).and_then(|known| known.roofs[0].tiles[0]);
    tiled(own, kind, &Look::of(building), tint)
}

/// The meshes of the city that a roof goes into.
pub(super) struct Batches<'a> {
    pub walls: &'a mut BTreeMap<WallKind, MeshData>,
    pub roofs: &'a mut BTreeMap<RoofKind, MeshData>,
    pub frames: &'a mut MeshData,
}

impl Raised {
    /// Draw the roofs of a house. Says which corners of the tiles are new ([`without_moss`]).
    pub(super) fn draw(
        &self,
        building: &Building,
        (roof_kind, gable_kind): (RoofKind, WallKind),
        tint: [f32; 3],
        batches: Batches,
    ) -> Vec<Range<usize>> {
        let Batches {
            walls,
            roofs,
            frames,
        } = batches;
        // `gator::Before::dress` gives the tiles and the timber their colour over this.
        let look = Look::of(building);
        let times = |colour: [f32; 3], shade: f32| colour.map(|channel| channel * shade);
        let tiles = roofs.entry(roof_kind).or_default();
        let mut clean = Vec::new();
        let mut small = Vec::new();
        for piece in &self.pieces {
            let shade = piece.skin.shade;
            match piece.skin.of {
                Of::Tile(own) => {
                    let first = tiles.positions.len();
                    let colour = tiled(own, roof_kind, &look, tint);
                    polygon(tiles, piece, times(colour, shade));
                    if piece.skin.clean {
                        clean.push(first..tiles.positions.len());
                    }
                }
                Of::Wall => {
                    let colour = times(wall_tint(gable_kind, tint), shade);
                    polygon(walls.entry(gable_kind).or_default(), piece, colour);
                }
                Of::Stone => {
                    let stone = walls.entry(WallKind::Fieldstone).or_default();
                    polygon(stone, piece, times(house_stone(tint), shade));
                }
                Of::Oak | Of::Dark | Of::Pot => {
                    let colour = match piece.skin.of {
                        Of::Dark => over(DARK, look.oak),
                        Of::Pot => over(POT, look.oak),
                        _ => [1.0; 3],
                    };
                    let colour = times(colour, shade);
                    if piece.skin.small {
                        small.push((piece, colour));
                    } else {
                        polygon(frames, piece, colour);
                    }
                }
            }
        }
        frames.finely(|frames| {
            for (piece, colour) in small {
                polygon(frames, piece, colour);
            }
        });
        clean
    }

    /// Where its chimneys smoke, as `add_chimneys` has it for the others.
    pub(super) fn hearths(&self, building: &Building) -> Vec<smoke::ChimneyAnchor> {
        let hearth = |(index, top): (usize, &Vec3)| {
            let seed = stable_hash(&format!("smoke-{}-{index}", building.id));
            smoke::ChimneyAnchor {
                top: *top,
                seed,
                early: smoke::early_hearth(seed, &building.use_name),
                cold: building.use_name == "storage",
                size: 1.0,
            }
        };
        self.flues.iter().enumerate().map(hearth).collect()
    }
}

/// Moss grows on old tiles. It is `gator::Before::dress` that says how old a house is, so this comes after it.
pub(super) fn without_moss(tiles: &mut MeshData, clean: &[Range<usize>]) {
    for corner in clean.iter().cloned().flatten() {
        tiles.colors[corner][3] = NEW;
    }
}

fn polygon(mesh: &mut MeshData, piece: &Piece, colour: [f32; 3]) {
    mesh.set_brush(colour);
    let first = mesh.positions.len() as u32;
    for &(point, place) in piece.corners() {
        mesh.vertex(point, piece.normal, place);
    }
    for k in 2..piece.count as u32 {
        mesh.indices.extend([first, first + k - 1, first + k]);
    }
    mesh.reset_brush();
}

/// The roofs as the rain meets them, by the squares that they reach into.
#[derive(Clone)]
pub(crate) struct Rain(HashMap<IVec2, Vec<Roof>>);

impl Rain {
    /// Those of the level city, or of the one that climbs.
    pub(crate) fn new(terraced: bool) -> Self {
        let lifts = terraced.then(|| column(TERRACED, "floor", FLOORS));
        let mut squares = HashMap::<_, Vec<_>>::new();
        for building in &plan::load().buildings {
            let Some(known) = known(building) else {
                continue;
            };
            let (base, eave) = building_verticals(building);
            let bands = jetty_bands(building, base, eave);
            let top = bands.as_ref().and_then(|bands| bands.last());
            let ring = top.map_or(&building.polygon, |band| &band.polygon);
            let lift = lifts
                .as_ref()
                .map_or(0.0, |lifts| lifts[building.id.as_str()] as f32);
            for plan in &known.roofs {
                let roof = Roof::new(plan, ring, eave + lift);
                let edges = roof.edges();
                let corners = [0, 1].map(|side| {
                    let foot = 1.0 + plan.reach[side] / roof.half[side];
                    edges.map(|s| roof.flat(s, side, foot))
                });
                let corners = corners.as_flattened();
                let min = corners.iter().copied().reduce(Vec2::min).unwrap();
                let max = corners.iter().copied().reduce(Vec2::max).unwrap();
                let [min, max] = [min, max].map(square);
                for x in min.x..=max.x {
                    for z in min.y..=max.y {
                        squares.entry(ivec2(x, z)).or_default().push(roof.clone());
                    }
                }
            }
        }
        Self(squares)
    }

    /// How high the rain ends on them at this place.
    pub(crate) fn over(&self, x: f32, z: f32) -> Option<f32> {
        let at = vec2(x, z);
        let roofs = self.0.get(&square(at))?;
        roofs
            .iter()
            .filter_map(|roof| roof.over(at))
            .reduce(f32::max)
    }
}

fn square(at: Vec2) -> IVec2 {
    (at / SQUARE_M).floor().as_ivec2()
}
