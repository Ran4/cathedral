//! The rooms that the Hungry Ox got in 2027 (`features/vardshuskvallen.md`, part 9): the kitchen, the store, the dancing
//! floor, Ede Rook's room and the brewhouse round the public room, and on the loft a corridor to the west with five more.
//!
//! Where they are, with their doors and windows, stands in `scripts/hungry_ox/rooms/plan.py` alone, which writes
//! `ox_rooms.tsv` for this file. Each room has a pack with its meshes, the light of its flames and its windows in their corners,
//! in the three layers of the loft: what always burns, the daylight, and what somebody lights at dusk. Beside it is a list
//! of what stands there, of its lamps and its fires.
//!
//! A room is drawn for whoever can look into it: from the eye through one doorway after the other ([`Sight`]). Only a door that
//! stands open lets one look on.
//!
//! All counts as in `hungry_ox`: along the front, up from the floor of the house, and into it.

#[cfg(test)]
mod tests;

use super::{
    ALONG, CLEAR_M, CORNER, HOLES, HOUSE, Hole, INTO, LEAST, RISE, ROOM, SIZE, Solid, WALL,
    all_round, down_the_passage, fire, lit, loft, own,
};
use crate::{
    city::{
        FacadeOpening, MeshData, OpeningKind,
        dev_house::DoorLeaf,
        fronts,
        pack::{self, Batch},
        terrain_trial::View,
        window_candles,
    },
    controller::PlayerCamera,
    materials::load_repeating_texture,
    smart_actors::WorldClockState,
};
use bevy::{light::NotShadowCaster, math::vec2, prelude::*, render::render_resource::Face};
use cathedral_sim::Office;
use std::{
    collections::{HashMap, HashSet},
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

pub(in crate::city) const ROOMS: usize = 11;
/// What was there before: the passage, the public room, and the stair with the corridor over it.
const OLD: usize = 3;
const ALL: usize = ROOMS + OLD;
pub(super) const IN_PASSAGE: usize = ROOMS;
pub(super) const IN_TAPROOM: usize = ROOMS + 1;
pub(super) const IN_HALL: usize = ROOMS + 2;

/// The floors of those on the ground lie so far over the one that they are on.
pub(crate) const STEP: f32 = 0.12;

const TOLD: &str = include_str!("../../../assets/places/ox_rooms.tsv");
const MAGIC: &[u8] = b"OXROOM01";

/// The meshes of a room, and what stands there.
struct Made {
    bin: &'static [u8],
    told: &'static str,
}

macro_rules! made {
    ($name:literal) => {
        Made {
            bin: include_bytes!(concat!("../../../assets/places/ox_rooms/", $name, ".bin")),
            told: include_str!(concat!("../../../assets/places/ox_rooms/", $name, ".tsv")),
        }
    };
}

/// In the order of the plan. The store has steps up to the kitchen in the city that climbs.
static MADE: [Made; ROOMS] = [
    made!("kitchen"),
    made!("store"),
    made!("dance"),
    made!("games"),
    made!("brewhouse"),
    made!("landing"),
    made!("orange"),
    made!("lilac"),
    made!("dormitory"),
    made!("brown"),
    made!("closet"),
];
static STORE_ON_THE_HILL: Made = made!("store_terraces");
const STORE: usize = 1;

fn made(room: usize, climbs: bool) -> &'static Made {
    if climbs && room == STORE {
        &STORE_ON_THE_HILL
    } else {
        &MADE[room]
    }
}

impl Made {
    /// The numbers after a word, of every line that begins with it.
    fn told(&self, what: &'static str) -> impl Iterator<Item = Vec<f32>> + use<'_> {
        let lines = self.told.lines().map(|line| line.split('\t'));
        let lines = lines.filter_map(move |mut line| (line.next() == Some(what)).then_some(line));
        lines.map(|line| line.map(|n| n.parse().unwrap()).collect())
    }
}

// ------------------------------------------------------------------ the plan

pub(super) struct Room {
    pub(super) name: &'static str,
    /// Its floor, along the front and into the house. One goes round a corner.
    boxes: Vec<Rect>,
    /// 0 is the floor of the house, 1 that of the public room, and 2 the loft.
    floor: usize,
    high: f32,
}

/// A way from one room to another.
pub(super) struct Way {
    pub(super) id: &'static str,
    rooms: [usize; 2],
    /// The hole in the wall, along the front and into the house. It goes through the wall along `axis`.
    hole: Rect,
    axis: usize,
    y: [f32; 2],
    /// Whether a door hangs in it.
    shuts: bool,
}

/// The leaf of a door: in which room it swings, where it hangs and where it ends when it stands open.
pub(super) struct Leaf {
    pub(super) id: &'static str,
    room: usize,
    open: [Vec2; 2],
    /// Whether it hangs at the end of the hole that comes first.
    low: bool,
}

pub(super) struct Window {
    room: usize,
    /// Which wall: to the front, to the Cut, to the lane or to the yard.
    edge: usize,
    /// From where to where along the edge of the plan, as it goes round the house.
    along: [f32; 2],
    /// Over the floor of the room.
    y: [f32; 2],
    /// How much of the sky is over the way.
    sky: f32,
}

pub(super) struct Plan {
    pub(super) rooms: Vec<Room>,
    pub(super) ways: Vec<Way>,
    pub(super) leaves: Vec<Leaf>,
    windows: Vec<Window>,
}

pub(super) static PLAN: LazyLock<Plan> = LazyLock::new(Plan::read);

impl Plan {
    fn read() -> Self {
        let mut plan = Self {
            rooms: Vec::new(),
            ways: Vec::new(),
            leaves: Vec::new(),
            windows: Vec::new(),
        };
        // The passage is -1, and the two others follow.
        let place = |word: &str| match word.parse::<i32>().unwrap() {
            old @ ..0 => ROOMS + (-1 - old) as usize,
            new => new as usize,
        };
        for line in TOLD.lines().filter(|line| !line.starts_with('#')) {
            let words: Vec<&'static str> = line.split('\t').collect();
            let n = |k: usize| words[k].parse::<f32>().unwrap();
            let rect = |k: usize| Rect::new(n(k), n(k + 2), n(k + 1), n(k + 3));
            match words[0] {
                "room" => plan.rooms.push(Room {
                    name: words[1],
                    boxes: vec![rect(2)],
                    floor: n(6) as usize,
                    high: n(7),
                }),
                "more" => plan.rooms[place(words[1])].boxes.push(rect(2)),
                "door" => {
                    let axis = n(4) as usize;
                    let ([low, high], [from, to]) = ([n(5), n(6)], [n(7), n(8)]);
                    let [a, b] = [[low, from], [high, to]].map(|[through, along]| {
                        if axis == 0 { vec2(through, along) } else { vec2(along, through) }
                    });
                    plan.ways.push(Way {
                        id: words[1],
                        rooms: [place(words[2]), place(words[3])],
                        hole: Rect::from_corners(a, b),
                        axis,
                        y: [n(9), n(10)],
                        shuts: words[11] != "none",
                    });
                }
                "leaf" => plan.leaves.push(Leaf {
                    id: words[1],
                    room: place(words[2]),
                    open: [vec2(n(3), n(4)), vec2(n(5), n(6))],
                    low: words[7] == "low",
                }),
                "window" => {
                    let edge = n(2) as usize;
                    let along = [n(3), n(4)];
                    plan.windows.push(Window {
                        room: place(words[1]),
                        edge,
                        along: match edge {
                            0 | 1 => along,
                            2 => [SIZE.x - along[1], SIZE.x - along[0]],
                            _ => [SIZE.y - along[1], SIZE.y - along[0]],
                        },
                        y: [n(5), n(6)],
                        sky: n(7),
                    });
                }
                other => panic!("{other} in ox_rooms.tsv"),
            }
        }
        assert_eq!(plan.rooms.len(), ROOMS);
        // And the two ways between the old ones.
        plan.ways.extend([
            Way {
                id: "the end of the passage",
                rooms: [IN_PASSAGE, IN_TAPROOM],
                hole: Rect::new(9.35, 17.80, 10.65, 18.25),
                axis: 1,
                y: [0.0, 2.20],
                shuts: false,
            },
            Way {
                id: "ox_stair_door",
                rooms: [IN_PASSAGE, IN_HALL],
                hole: Rect::new(10.92, 3.30, 11.25, 4.40),
                axis: 0,
                y: [0.195, 2.395],
                shuts: true,
            },
        ]);
        plan
    }
}

impl Room {
    /// How high its floor lies over that of the house.
    pub(super) fn lift(&self, climbs: bool) -> f32 {
        match self.floor {
            0 => STEP,
            1 if climbs => RISE + STEP,
            1 => STEP,
            _ => loft::FLOOR,
        }
    }

    fn holds(&self, plan: Vec2, by: f32) -> bool {
        self.boxes.iter().any(|part| part.inflate(by).contains(plan))
    }

    fn middle(&self) -> Vec2 {
        self.boxes[0].center()
    }

    fn is_upstairs(&self) -> bool {
        self.floor == 2
    }
}

impl Way {
    /// On which side of the wall the first of its rooms is.
    fn side(&self) -> f32 {
        let axis = self.axis;
        let middle = self.hole.center()[axis];
        let [a, b] = self.rooms;
        let of = |room: usize| (PLAN.rooms[room].middle()[axis] - middle).signum();
        match (a < ROOMS, b < ROOMS) {
            (true, _) => of(a),
            (_, true) => -of(b),
            // The passage is before the public room, and west of the stair.
            _ => -1.0,
        }
    }

    fn is_upstairs(&self) -> bool {
        let new = self.rooms.iter().find(|room| **room < ROOMS);
        new.is_some_and(|room| PLAN.rooms[*room].is_upstairs())
    }
}

/// Whether an eye under the boards, in the coordinates of the house, is in one of the rooms on the ground or in a way between
/// them, and clear of their walls.
pub(super) fn holds(eye: Vec3, climbs: bool) -> bool {
    let plan = eye.xz();
    let over = |floor: f32, high: f32| (floor + 0.10..floor + high).contains(&eye.y);
    let ground = || PLAN.rooms.iter().filter(|room| !room.is_upstairs());
    if ground().any(|room| room.holds(plan, -0.1) && over(room.lift(climbs), room.high)) {
        return true;
    }
    PLAN.ways.iter().filter(|way| !way.is_upstairs() && way.rooms[1] != IN_HALL).any(|way| {
        let (mut gap, axis) = (way.hole, way.axis);
        gap.min[axis] -= 0.12;
        gap.max[axis] += 0.12;
        gap.min[1 - axis] += 0.1;
        gap.max[1 - axis] -= 0.1;
        let floors = way.rooms.iter().filter(|room| **room < ROOMS);
        let floor = floors.map(|room| PLAN.rooms[*room].lift(climbs)).fold(0.0, f32::max);
        gap.contains(plan) && over(floor + way.y[0], way.y[1] - way.y[0] - 0.1)
    })
}

/// Which of the new rooms somebody is in. The height is over the floor that they are on, and on the loft over that of the
/// house. Whoever stands in a doorway is in the new room.
pub(crate) fn room_at(at: Vec3) -> Option<usize> {
    let plan = own(at.xz());
    let up = at.y > loft::UP;
    let rooms = || PLAN.rooms.iter().enumerate().filter(|(_, room)| room.is_upstairs() == up);
    if !(-0.3..loft::FLOOR + 2.6).contains(&at.y) {
        return None;
    }
    let found = rooms().find(|(_, room)| room.holds(plan, 0.0));
    let found = found.map(|(room, _)| room);
    found.or_else(|| {
        let ways = PLAN.ways.iter().filter(|way| way.is_upstairs() == up);
        let mut ways = ways.filter(|way| way.hole.contains(plan));
        ways.find_map(|way| way.rooms.into_iter().find(|room| *room < ROOMS))
    })
}

/// Whether nothing but the boards of a door is between this room and the public one.
pub(super) fn is_open_to_the_taproom(room: usize) -> bool {
    let open = |way: &&Way| way.rooms.contains(&room) && way.rooms.contains(&IN_TAPROOM);
    PLAN.ways.iter().any(|way| open(&way))
}

/// Where somebody in one of the new rooms hears the company in the public room from, over the floor of the house: as in that
/// room where the two are open to each other, farther off by the door to the passage, and through the boards of the loft.
pub(super) fn heard_from(room: usize, plan: Vec2, heads: f32) -> Vec3 {
    /// So far from a door one hears them as if they were this much farther down.
    const DEEP: f32 = 1.5;
    const UNDER: f32 = 5.0;
    let there = &PLAN.rooms[room];
    if there.is_upstairs() {
        // The corridor goes on from the hall of the loft, and the closet is beside it.
        let zone = usize::from(!["landing", "closet"].contains(&there.name));
        let at = CORNER + ALONG * plan.x + INTO * plan.y;
        return loft::heard_from(at, zone, heads, ROOM.center());
    }
    let (mut from, mut under, mut all) = (Vec2::ZERO, 0.0, 0.0);
    if is_open_to_the_taproom(room) {
        (from, all) = (ROOM.center(), 1.0);
    } else {
        let ways = || PLAN.ways.iter().filter(|way| way.rooms.contains(&room));
        let far = |way: &Way| plan.distance(plan.clamp(way.hole.min, way.hole.max));
        let near = ways().map(far).fold(f32::MAX, f32::min);
        for way in ways() {
            let share = (-3.0 * (far(way) - near)).exp();
            let deep = (far(way) / DEEP).min(1.0);
            let door = way.hole.center();
            // The store has the kitchen behind it, and the others the passage.
            let by = if way.rooms.contains(&IN_PASSAGE) { down_the_passage(door.y).lerp(door, deep) } else { ROOM.center() };
            from += by * share;
            under += UNDER * deep * share;
            all += share;
        }
    }
    let from = from / all;
    let plan = CORNER + ALONG * from.x + INTO * from.y;
    vec3(plan.x, heads - under / all, plan.y)
}

/// How much of the sky somebody has before them who stands there. Only the windows let any in.
pub(super) fn sky_within(room: usize, at: Vec2) -> f32 {
    let share = |window: &Window| {
        let [far, along] = against(window.edge, at);
        let far = (-far).max(0.3);
        let wide = (window.along[1] - along).atan2(far) - (window.along[0] - along).atan2(far);
        let half = (window.y[1] - window.y[0]) * 0.5;
        wide * half / half.hypot(far) / PI
    };
    let windows = PLAN.windows.iter().filter(|window| window.room == room);
    windows.map(share).sum()
}

/// How many lumens all lamps of a room have together, or all its candles, and how many square metres its floor has.
pub(super) fn lumens(what: &'static str, room: usize) -> f32 {
    MADE[room].told(what).map(|lamp| lamp[3]).sum()
}

pub(super) fn floor(room: usize) -> f32 {
    PLAN.rooms[room].boxes.iter().map(|part| part.size().element_product()).sum()
}

pub(super) fn has_window(room: usize) -> bool {
    PLAN.windows.iter().any(|window| window.room == room)
}

/// The name of each room on the loft with the places in it that somebody must get to: its doors, and where its beds and its
/// work are.
#[cfg(test)]
pub(super) fn places_upstairs() -> Vec<(&'static str, Vec2)> {
    let rooms = || PLAN.rooms.iter().enumerate().filter(|(_, room)| room.is_upstairs());
    let doors = rooms().flat_map(|(at, room)| {
        let ways = PLAN.ways.iter().filter(move |way| way.rooms.contains(&at));
        ways.map(|way| (room.name, way.hole.center()))
    });
    let spots = rooms().flat_map(|(at, room)| {
        let lines = MADE[at].told.lines().filter(|line| line.starts_with("spot"));
        lines.map(|line| {
            let n: Vec<f32> = line.split('\t').skip(2).map(|n| n.parse().unwrap()).collect();
            (room.name, vec2(n[0], n[1]))
        })
    });
    doors.chain(spots).collect()
}

/// How much higher the lowest floor at a place of the house lies in the city that climbs, where the public room, the kitchen and
/// the dancing floor are as high as the lane behind the house.
#[cfg(test)]
pub(super) fn higher_where_it_climbs(plan: Vec2) -> f32 {
    // The steps from the store up to the kitchen.
    let steps = Rect::new(13.05, 9.70, 14.65, 10.90);
    if steps.contains(plan) {
        return RISE * (plan.y - steps.min.y) / steps.height();
    }
    let climbs = |room: usize| room == IN_TAPROOM || (room < ROOMS && PLAN.rooms[room].floor == 1);
    let low = || PLAN.rooms.iter().enumerate().filter(|(_, room)| !room.is_upstairs());
    let within = low().find(|(_, room)| room.boxes.iter().any(|part| part.contains(plan)));
    let way = PLAN.ways.iter().find(|way| !way.is_upstairs() && way.hole.contains(plan));
    let is_up = match (within, way) {
        (Some((room, _)), _) => climbs(room),
        (None, Some(way)) => way.rooms.into_iter().any(climbs),
        (None, None) => ROOM.contains(plan),
    };
    if is_up { RISE } else { 0.0 }
}

/// Whether a place on an outer wall, over the floor of the house, is in one of their windows.
#[cfg(test)]
pub(super) fn is_at_a_window(at: Vec3) -> bool {
    PLAN.windows.iter().any(|window| {
        let [off, along] = against(window.edge, at.xz());
        let y = at.y - PLAN.rooms[window.room].lift(false);
        // The painted casing covers the edge from without.
        off.abs() < 0.01
            && (window.along[0] - 0.01..window.along[1] + 0.01).contains(&along)
            && (window.y[0] - 0.03..window.y[1] + 0.01).contains(&y)
    })
}

/// How far out from an edge of the plan a place is, and where along it.
fn against(edge: usize, at: Vec2) -> [f32; 2] {
    match edge {
        0 => [-at.y, at.x],
        1 => [at.x - SIZE.x, at.y],
        2 => [at.y - SIZE.y, SIZE.x - at.x],
        _ => [-at.x, SIZE.y - at.y],
    }
}

/// Which way is in from an edge of the plan: along the front, and into the house.
pub(super) fn way_in(edge: usize) -> Vec2 {
    [Vec2::Y, -Vec2::X, -Vec2::Y, Vec2::X][edge]
}

/// A place on an edge of the plan, so far along it.
pub(super) fn on_the_edge(edge: usize, along: f32) -> Vec2 {
    match edge {
        0 => vec2(along, 0.0),
        1 => vec2(SIZE.x, along),
        2 => vec2(SIZE.x - along, SIZE.y),
        _ => vec2(0.0, SIZE.y - along),
    }
}

// ------------------------------------------------------------------ the house round them

/// Take away the windows of the plain house that these come in place of.
pub(super) fn wall_up(openings: &mut [Vec<FacadeOpening>]) {
    for window in &PLAN.windows {
        let lift = PLAN.rooms[window.room].lift(false);
        let [low, high] = window.y.map(|y| y + lift);
        openings[window.edge].retain(|opening| {
            let half = opening.width * 0.5 + 0.30;
            opening.along + half < window.along[0]
                || opening.along - half > window.along[1]
                || opening.min_y() > high + 0.7
                || opening.max_y() < low - 0.7
        });
    }
    for (edge, openings) in openings.iter_mut().enumerate() {
        openings.retain(|opening| !paints_over_a_room(edge, opening));
    }
}

/// Whether the room that is painted behind a window of the plan would stand in one of the new ones, or in one of the loft.
/// `super::super::add_window_room` has how large it is.
pub(super) fn paints_over_a_room(edge: usize, opening: &FacadeOpening) -> bool {
    let half = opening.width * 0.5 + 0.45;
    let ends = [(-half, 0.0), (half, 1.5)].map(|(aside, deep)| {
        on_the_edge(edge, opening.along + aside) + way_in(edge) * deep
    });
    let painted = Rect::from_corners(ends[0], ends[1]);
    let [floor, ceiling] = [opening.min_y() - 0.75, opening.max_y() + 0.45];
    let new = PLAN.rooms.iter().any(|room| {
        let meets = room.boxes.iter().any(|part| !part.intersect(painted).is_empty());
        let (low, high) = (room.lift(false), room.lift(true) + room.high);
        meets && floor < high && ceiling > low
    });
    new || loft::is_cut_by(painted, [floor, ceiling])
}

/// The windows on the ground, as holes in the walls of the house. Through their glass one sees out from near by.
pub(super) fn looks_out() -> impl Iterator<Item = Hole> {
    let ground = PLAN.windows.iter().filter(|window| !PLAN.rooms[window.room].is_upstairs());
    ground.map(|window| Hole {
        edge: window.edge,
        along: window.along,
        y: window.y.map(|y| y + STEP),
        of_the_room: PLAN.rooms[window.room].floor == 1,
    })
}

/// Their holes in the walls.
pub(super) fn cut(openings: &mut [Vec<FacadeOpening>], climbs: bool) {
    for window in &PLAN.windows {
        let lift = PLAN.rooms[window.room].lift(climbs);
        let ([from, to], [low, high]) = (window.along, window.y);
        openings[window.edge].push(FacadeOpening {
            along: (from + to) * 0.5,
            center_y: (low + high) * 0.5 + lift,
            width: to - from,
            height: high - low,
            hash: 0,
            kind: OpeningKind::Door,
        });
    }
}

/// The glass and the timber of those windows, as in every other house.
pub(in crate::city) fn glaze(windows: &mut MeshData, frames: &mut MeshData, trial: Option<&View>, oak: [f32; 3]) {
    frames.set_brush(oak);
    let house = trial.map_or(0.0, |view| view.town_lift(HOUSE));
    for window in &PLAN.windows {
        let lift = house + PLAN.rooms[window.room].lift(trial.is_some());
        let ([from, to], [low, high]) = (window.along, window.y);
        let size = [(to - from) * 0.5, (high - low) * 0.5];
        let middle = (low + high) * 0.5 + lift;
        let at = on_the_edge(window.edge, (from + to) * 0.5);
        let wall = CORNER + ALONG * at.x + INTO * at.y;
        super::pane(windows, window.edge, wall, middle, size);
        super::casing(frames, window.edge, wall, middle, size);
        super::leads(frames, window.edge, wall, middle, size);
    }
    frames.reset_brush();
}

#[cfg(test)]
pub(super) fn panes_on(edge: usize) -> impl Iterator<Item = &'static Window> {
    PLAN.windows.iter().filter(move |window| window.edge == edge)
}

/// Which room is behind each of those panes.
pub(in crate::city) fn panes() -> Vec<usize> {
    PLAN.windows.iter().map(|window| window.room).collect()
}

/// How bright their windows are from the street after dark without anybody having lit a candle: by the fires of the kitchen and
/// the brewhouse, by what comes in from the public room, and by the lanterns of the corridor.
pub(in crate::city) const ALWAYS: [f32; ROOMS] = [0.55, 0.0, 0.25, 0.0, 0.45, 0.30, 0.0, 0.0, 0.0, 0.0, 0.0];
/// How bright with those.
pub(in crate::city) const LIT: f32 = 0.6;

/// Whether whoever goes by pushes it aside with a foot: a stool, a pail or a basket, but no pan of coals. They stand so close to the tables that half of
/// the games room and of the dormitory was shut to a player who stopped at each. Those who live in the city go round them (`ways.py`).
fn gives_way(thing: &[f32]) -> bool {
    let corners = || thing[2..].chunks_exact(2).map(Vec2::from_slice);
    let middle = corners().sum::<Vec2>() / corners().count() as f32;
    thing[0] < 0.05 && thing[1] < 0.57 && corners().all(|corner| corner.distance(middle) < 0.26)
}

/// What stands in the rooms and stops a body: the outline in the plan of the city, the foot and the top over the floor of the house.
pub(super) fn things(climbs: bool) -> impl Iterator<Item = Solid> {
    (0..ROOMS).flat_map(move |room| {
        let lift = PLAN.rooms[room].lift(climbs);
        let things = made(room, climbs).told("thing").filter(|n| !gives_way(n));
        things.map(move |n| {
            let ring = n[2..].chunks_exact(2);
            let ring = ring.map(|p| [CORNER.x + p[0], CORNER.y + p[1]]);
            (ring.collect(), n[0] + lift, n[1] + lift)
        })
    })
}

// ------------------------------------------------------------------ what one sees of them

/// What an eye sees between two directions, which are angles in the plan. None is all round.
type Gap = Option<[f32; 2]>;

/// Which rooms an eye can look into.
struct Sight<'a> {
    eye: Vec2,
    /// It is as high as the loft.
    up: bool,
    /// The doors that stand open.
    open: &'a HashSet<&'static str>,
    seen: [bool; ALL],
}

/// What of a hole in a wall meets what one sees: from where to where, as angles.
fn narrowed(eye: Vec2, hole: [[Vec2; 2]; 2], gap: Gap) -> Option<Gap> {
    let mut gap = gap;
    // One looks in past the edges of both faces of the wall.
    for [a, b] in hole {
        let [a, b] = [a - eye, b - eye];
        let first = a.to_angle();
        let wide = a.angle_to(b);
        let [mut low, mut high] = if wide < 0.0 { [first + wide, first] } else { [first, first + wide] };
        if let Some([from, to]) = gap {
            let turn = ((from + to - low - high) * 0.5 / TAU).round() * TAU;
            low = (low + turn).max(from);
            high = (high + turn).min(to);
        }
        if high - low < 0.002 {
            return None;
        }
        gap = Some([low, high]);
    }
    Some(gap)
}

/// The two faces of a hole.
fn faces(hole: Rect, axis: usize) -> [[Vec2; 2]; 2] {
    let (a, b) = (hole.min, hole.max);
    if axis == 0 {
        [[a, vec2(a.x, b.y)], [vec2(b.x, a.y), b]]
    } else {
        [[a, vec2(b.x, a.y)], [vec2(a.x, b.y), b]]
    }
}

impl<'a> Sight<'a> {
    /// The eye is along the front, up over the floor of the house, and into it.
    fn of(eye: Vec3, open: &'a HashSet<&'static str>) -> Self {
        let plan = eye.xz();
        let up = eye.y > loft::UP;
        let mut sight = Self { eye: plan, up, open, seen: [false; ALL] };
        let inside = plan.cmpge(Vec2::ZERO).all() && plan.cmple(SIZE).all();
        if inside && (-0.3..loft::FLOOR + 2.6).contains(&eye.y) {
            // In a doorway one is in both rooms.
            for way in PLAN.ways.iter().filter(|way| way.is_upstairs() == up || way.rooms[1] == IN_HALL) {
                if way.hole.inflate(0.12).contains(plan) && sight.is_open(way, way.rooms[0]) {
                    way.rooms.into_iter().for_each(|room| sight.look(room, None, 0));
                }
            }
            let room = (0..ALL).find(|room| is_in(*room, plan, up));
            // In a wall, which only a camera that flies can be, one sees them all.
            match room {
                Some(room) => sight.look(room, None, 0),
                None if sight.seen == [false; ALL] => sight.seen = [true; ALL],
                None => {}
            }
            return sight;
        }
        if inside {
            return sight;
        }
        for hole in &HOLES {
            let room = if hole.edge == 0 { IN_PASSAGE } else { IN_TAPROOM };
            sight.look_in(hole.edge, hole.along, hole.has_glass(), is_hidden(hole, plan), room);
        }
        for window in &PLAN.windows {
            let middle = on_the_edge(window.edge, (window.along[0] + window.along[1]) * 0.5);
            sight.look_in(window.edge, window.along, true, middle.distance(plan) > CLEAR_M, window.room);
        }
        sight
    }

    /// From outside, by a hole in one of the outer walls. Of a window one sees the sides too, which belong to the room.
    fn look_in(&mut self, edge: usize, [from, to]: [f32; 2], glass: bool, hidden: bool, room: usize) {
        let [out, along] = against(edge, self.eye);
        let aside = along - (from + to) * 0.5;
        if out <= 0.0 || hidden || (to - from) * out / (out * out + aside * aside) < LEAST {
            return;
        }
        self.seen[room] |= glass;
        let [a, b] = [from, to].map(|along| on_the_edge(edge, along));
        let deep = [Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y, Vec2::X][edge] * WALL;
        match narrowed(self.eye, [[a, b], [a + deep, b + deep]], None) {
            Some(Some([low, high])) if glass || high - low >= LEAST => self.look(room, Some([low, high]), 0),
            _ => {}
        }
    }

    /// Whether one can look on by this way, out of one of its rooms. Between the passage and the corridor of the loft is the
    /// stair: from under it one sees no more than that, and from its head no more than the passage.
    fn is_open(&self, way: &Way, from: usize) -> bool {
        let stair = match from {
            IN_HALL if way.rooms.contains(&IN_PASSAGE) => !self.up || loft::sees_the_passage(self.eye),
            IN_HALL => self.up,
            _ => true,
        };
        stair && (!way.shuts || self.open.contains(way.id))
    }

    /// See a room, and look on by its doors.
    fn look(&mut self, room: usize, gap: Gap, deep: usize) {
        self.seen[room] = true;
        if deep > 6 {
            return;
        }
        for way in &PLAN.ways {
            if !way.rooms.contains(&room) || !self.is_open(way, room) {
                continue;
            }
            let [a, b] = way.rooms;
            // One is before the wall, on the side of this room.
            let side = if room == a { way.side() } else { -way.side() };
            let [near, far] = if side < 0.0 { [way.hole.min, way.hole.max] } else { [way.hole.max, way.hole.min] };
            let before = (self.eye[way.axis] - near[way.axis]) * side;
            let past = (self.eye[way.axis] - far[way.axis]) * side;
            if past <= 0.05 {
                continue;
            }
            let all = faces(way.hole, way.axis);
            // Whoever stands in the doorway has only its farther face before them.
            let hole = if before <= 0.05 { [all[usize::from(side < 0.0)]; 2] } else { all };
            if let Some(gap) = narrowed(self.eye, hole, gap) {
                self.look(if room == a { b } else { a }, gap, deep + 1);
            }
        }
    }
}

/// Which rooms the camera looks into now.
#[derive(Resource, Default)]
pub(super) struct InSight([bool; ALL]);

impl InSight {
    fn sees(&self, room: usize) -> bool {
        self.0[room]
    }

    /// The public room, or the passage before it, which are drawn as one.
    pub(super) fn sees_the_taproom(&self) -> bool {
        self.0[IN_TAPROOM] || self.0[IN_PASSAGE]
    }

    pub(super) fn sees_the_hall(&self) -> bool {
        self.0[IN_HALL]
    }
}

pub(super) fn look_about(
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    house: Query<&Transform, With<super::Taproom>>,
    leaves: Query<(&DoorLeaf, &Transform)>,
    mut sight: ResMut<InSight>,
) {
    let (Ok(camera), Ok(house)) = (camera.single(), house.single()) else {
        return;
    };
    let eye = camera.translation();
    let plan = own(eye.xz());
    let open = open_doors(leaves.iter());
    sight.0 = Sight::of(vec3(plan.x, eye.y - house.translation.y, plan.y), &open).seen;
    if *NOT_DRAWN {
        sight.0[..ROOMS].fill(false);
    }
}

/// To measure what the rooms cost: nobody sees into any of them. What stands there stops a body all the same.
static NOT_DRAWN: LazyLock<bool> = LazyLock::new(|| {
    let asked = std::env::var_os("CATHEDRAL_NO_OX_ROOMS").is_some();
    if asked {
        info!("[ox] CATHEDRAL_NO_OX_ROOMS: the eleven new rooms are not drawn");
    }
    asked
});

fn is_in(room: usize, plan: Vec2, up: bool) -> bool {
    match room {
        IN_PASSAGE => !up && Rect::new(9.06, 0.0, 10.92, 17.80).contains(plan),
        IN_TAPROOM => !up && ROOM.inflate(WALL).contains(plan) && plan.y > 18.25,
        IN_HALL => loft::holds(plan, up),
        _ => PLAN.rooms[room].is_upstairs() == up && PLAN.rooms[room].holds(plan, 0.0),
    }
}

/// Whether the house over the way is before one of the old holes, or its glass is no longer clear.
fn is_hidden(hole: &Hole, eye: Vec2) -> bool {
    let [out, along] = against(hole.edge, eye);
    let aside = along - (hole.along[0] + hole.along[1]) * 0.5;
    match hole.edge {
        _ if hole.has_glass() => vec2(out, aside).length() > CLEAR_M,
        0 => out > 8.0,
        1 => out > 60.0,
        _ => out > 4.0 && eye.x < 20.8,
    }
}

// ------------------------------------------------------------------ what is drawn

/// So far behind the walls, over the ceiling and under the floor of a room the dark lies.
const BEHIND: f32 = 0.06;
/// How far out from the lime the glass of a window is.
const TO_THE_GLASS: f32 = 0.44;

/// Close the slits between the boards, the posts and the stones of a room with black, which one sees only from within. Through them
/// one would look past the room at the sky. Its windows and its doorways stay open.
fn close_behind(room: usize, climbs: bool, mesh: &mut MeshData) {
    // A hole goes so far past the edges that it has in the plan.
    const HAIR: f32 = 0.015;
    let of = &PLAN.rooms[room];
    let lift = of.lift(climbs);
    let (foot, top) = (-BEHIND, of.high + BEHIND);
    mesh.set_brush([0.0; 3]);
    let mut face = |corners: [Vec3; 4], out: Vec3| {
        let [corners, [out, ..]] = [corners, [out; 4]].map(|them| {
            them.map(|at| {
                let plan = ALONG * at.x + INTO * at.z;
                vec3(plan.x, at.y, plan.y)
            })
        });
        mesh.facing_quad(corners, out, [Vec2::ZERO; 4]);
    };
    for part in &of.boxes {
        let in_another = |at: Vec2| of.boxes.iter().any(|other| other != part && other.contains(at));
        let Rect { min, max } = part.inflate(BEHIND);
        for (y, out) in [(foot, Vec3::Y), (top, Vec3::NEG_Y)] {
            let corners = [[min.x, min.y], [max.x, min.y], [max.x, max.y], [min.x, max.y]];
            face(corners.map(|[x, z]| vec3(x, y, z)), out);
        }
        for (axis, far) in [(0, false), (0, true), (1, false), (1, true)] {
            let (along, out) = (1 - axis, if far { 1.0 } else { -1.0 });
            let wall = if far { part.max[axis] } else { part.min[axis] };
            // So far along the wall, up, and out from it.
            let at = |a: f32, y: f32, off: f32| {
                let mut plan = Vec2::ZERO;
                plan[axis] = wall + out * off;
                plan[along] = a;
                vec3(plan.x, y, plan.y)
            };
            let way = at(0.0, 0.0, 1.0) - at(0.0, 0.0, 0.0);
            let side = at(1.0, 0.0, 0.0) - at(0.0, 0.0, 0.0);
            // Where the room goes round a corner nothing may stand out of it.
            let ends = [(part.min[along], -1.0), (part.max[along], 1.0)].map(|(end, sign): (f32, f32)| {
                let more = if in_another(at(end + sign * 0.05, 0.0, -0.05).xz()) { 0.0 } else { BEHIND };
                end + sign * more
            });
            let mut holes = Vec::<[f32; 4]>::new();
            for other in of.boxes.iter().filter(|other| *other != part) {
                let beside = wall + out * 0.05;
                if (other.min[axis]..other.max[axis]).contains(&beside) {
                    holes.push([other.min[along], other.max[along], foot - 1.0, top + 1.0]);
                }
            }
            let on_it = |a: f32| (part.min[along]..part.max[along]).contains(&a);
            for way in PLAN.ways.iter().filter(|way| way.axis == axis && way.rooms.contains(&room)) {
                let [near, past] = [way.hole.min[axis], way.hole.max[axis]].map(|edge| (edge - wall).abs() < 0.02);
                if (near || past) && on_it(way.hole.center()[along]) {
                    let floors = way.rooms.iter().filter(|room| **room < ROOMS);
                    let floor = floors.map(|room| PLAN.rooms[*room].lift(climbs)).fold(0.0, f32::max) - lift;
                    let [low, high] = way.y.map(|y| y + floor);
                    holes.push([
                        way.hole.min[along] - HAIR,
                        way.hole.max[along] + HAIR,
                        low - HAIR,
                        high + HAIR,
                    ]);
                    // Under the boards in the doorway, as far as the step at its other side, and in under the walls beside it.
                    let (a, b) = (way.hole.min[along] - 0.05, way.hole.max[along] + 0.05);
                    let (y, far) = (low - BEHIND, way.hole.size()[axis] - 0.05);
                    face([at(a, y, BEHIND), at(b, y, BEHIND), at(b, y, far), at(a, y, far)], Vec3::Y);
                }
            }
            for window in PLAN.windows.iter().filter(|window| window.room == room) {
                let [a, b] = window.along.map(|a| on_the_edge(window.edge, a));
                if [(1, false), (0, true), (1, true), (0, false)][window.edge] != (axis, far) || !on_it((a + b)[along] * 0.5) {
                    continue;
                }
                let (from, to) = (a.min(b)[along] - HAIR, a.max(b)[along] + HAIR);
                let (low, high) = (window.y[0] - HAIR, window.y[1] + HAIR);
                holes.push([from, to, low, high]);
                // The sides of the hole as far as the glass.
                for (a, out) in [(from, side), (to, -side)] {
                    face([at(a, low, BEHIND), at(a, high, BEHIND), at(a, high, TO_THE_GLASS), at(a, low, TO_THE_GLASS)], out);
                }
                for (y, out) in [(low, Vec3::Y), (high, Vec3::NEG_Y)] {
                    face([at(from, y, BEHIND), at(to, y, BEHIND), at(to, y, TO_THE_GLASS), at(from, y, TO_THE_GLASS)], out);
                }
            }
            let cuts = |from: f32, to: f32, those: [usize; 2]| {
                let edges = holes.iter().flat_map(|hole| those.map(|k| hole[k]));
                let mut cuts: Vec<f32> = edges.chain([from, to]).map(|at| at.clamp(from, to)).collect();
                cuts.sort_by(f32::total_cmp);
                cuts.dedup();
                cuts
            };
            let (across, up) = (cuts(ends[0], ends[1], [0, 1]), cuts(foot, top, [2, 3]));
            for a in across.windows(2) {
                for y in up.windows(2) {
                    let (x, high) = ((a[0] + a[1]) * 0.5, (y[0] + y[1]) * 0.5);
                    let open = |hole: &[f32; 4]| (hole[0]..hole[1]).contains(&x) && (hole[2]..hole[3]).contains(&high);
                    if !holes.iter().any(open) {
                        let corners = [(a[0], y[0]), (a[1], y[0]), (a[1], y[1]), (a[0], y[1])];
                        face(corners.map(|(a, y)| at(a, y, BEHIND)), -way);
                    }
                }
            }
        }
    }
    mesh.reset_brush();
}

/// The linings of a hole in the wall end a finger's breadth before its far face, or a sill does, where the leaf of another room hangs, and
/// one would see the sky past the edge of it. Draw them out to there, in a mesh of `rooms`.
pub(super) fn reach_the_leaves(mesh: &mut MeshData, rooms: &[usize], climbs: bool) {
    // The new rooms have their own floor at nought, and the others that of the house.
    let lift = |room: &usize| PLAN.rooms.get(*room).map(|room| room.lift(climbs));
    let own_of = |way: Vec2| vec2(way.dot(ALONG), way.dot(INTO));
    let under = rooms.first().and_then(lift).unwrap_or(0.0);
    for leaf in &PLAN.leaves {
        let way = PLAN.ways.iter().find(|way| way.id == leaf.id).unwrap();
        if !way.rooms.iter().any(|room| *room != leaf.room && rooms.contains(room)) {
            continue;
        }
        let (through, hole) = (way.axis, way.hole);
        let along = 1 - through;
        let foot = way.rooms.iter().filter_map(lift).fold(0.0, f32::max) - under;
        // From the near face of the wall to the one where the leaf hangs.
        let (near, far) = if leaf.open[0][through] > hole.center()[through] {
            (hole.min[through], hole.max[through])
        } else {
            (hole.max[through], hole.min[through])
        };
        let deep = (far - near).abs();
        // How far into the hole each corner lies, and which way its side of the hole looks.
        let mut sides: [Vec<(usize, f32)>; 4] = Default::default();
        for (corner, (at, looks)) in mesh.positions.iter().zip(&mesh.normals).enumerate() {
            let plan = own_of(vec2(at[0], at[2]));
            let into = (plan[through] - near) * (far - near).signum();
            let within = (0.0..deep).contains(&into)
                && (hole.min[along] - 0.03..hole.max[along] + 0.03).contains(&plan[along])
                && (way.y[0] - 0.1..way.y[1] + 0.1).contains(&(at[1] - foot));
            let sideways = own_of(vec2(looks[0], looks[2]))[along];
            let side = [looks[1], -looks[1], sideways, -sideways]
                .iter()
                .position(|much| *much > 0.7);
            if let (true, Some(side)) = (within, side) {
                sides[side].push((corner, into));
            }
        }
        for (side, corners) in sides.iter().enumerate() {
            let most = corners.iter().map(|corner| corner.1).fold(0.0, f32::max);
            // What ends well before is a post, or something that stands there.
            let least = if side == 0 { 0.6 } else { 0.8 };
            if most < deep * least {
                continue;
            }
            for &(corner, into) in corners {
                let by =
                    (far - near).signum() * into * (deep / most - 1.0) * [ALONG, INTO][through];
                let at = &mut mesh.positions[corner];
                *at = [at[0] + by.x, at[1], at[2] + by.y];
            }
        }
    }
}

/// The coins that lie drawn on the long board of the games room, where one shoves now (`src/evening/shove.rs`), are gone from
/// there. Those at its head, beside the line, stay. It counts from the floor of the room.
fn clear_the_long_board(mesh: &mut MeshData) {
    use cathedral_sim::evening::shove::board::{END_X, HALF_M, TOP_M, on_the_board};
    let is_coin = |corner: &u32| {
        let [x, y, z] = mesh.positions[*corner as usize].map(f64::from);
        let [along, across] = on_the_board(cathedral_sim::Vec3::new(x + f64::from(CORNER.x), 0.0, z + f64::from(CORNER.y)));
        // Over the planks, and under anything that stands there. The knife lies further up.
        (TOP_M + 0.0007..TOP_M + 0.0125).contains(&y) && (END_X..0.99).contains(&along) && across.abs() < HALF_M + 0.005
    };
    let faces: Vec<[u32; 3]> = mesh.indices.chunks_exact(3).map(|face| [face[0], face[1], face[2]]).collect();
    mesh.indices = faces.into_iter().filter(|face| !face.iter().all(is_coin)).flatten().collect();
}

/// The meshes of a room as they are in its file, and the dark behind its walls in one that has only one side.
fn batches(room: usize, climbs: bool) -> Vec<Batch> {
    let mut batches = pack::read(made(room, climbs).bin, MAGIC, PLAN.rooms[room].name).batches;
    let solid = |batch: &&mut Batch| batch.name.starts_with(' ') && !is_thin(&batch.name[1..]);
    let first = batches.iter_mut().find(solid).expect("a mesh with one side");
    close_behind(room, climbs, &mut first.mesh);
    if PLAN.rooms[room].name == "games" {
        // The cuts over the board and what was spilt on it are of another stuff.
        let coins = batches.iter_mut().filter(|batch| &batch.name[1..] == "games");
        coins.for_each(|batch| clear_the_long_board(&mut batch.mesh));
    }
    for batch in &mut batches {
        reach_the_leaves(&mut batch.mesh, &[room], climbs);
    }
    batches
}

/// All that is drawn in one of them at any hour, over the floor of the house, and whether each mesh has two sides.
#[cfg(test)]
fn drawn_in(room: usize, climbs: bool) -> impl Iterator<Item = (MeshData, bool)> {
    let lift = PLAN.rooms[room].lift(climbs);
    let always = batches(room, climbs).into_iter().filter(|batch| batch.name.starts_with(' ') && batch.name != " flame");
    always.map(move |Batch { name, mut mesh, .. }| {
        mesh.positions.iter_mut().for_each(|at| at[1] += lift);
        (mesh, is_thin(&name[1..]))
    })
}

/// The same in all of them.
#[cfg(test)]
pub(super) fn drawn(climbs: bool) -> Vec<(MeshData, bool)> {
    (0..ROOMS).flat_map(|room| drawn_in(room, climbs)).collect()
}

/// A mesh, a lamp or a fire of one of the rooms. Those of the evening are there while somebody has lit them.
#[derive(Component)]
pub(super) struct Beyond {
    room: usize,
    evening: bool,
}

/// A lamp, and how strong it is when it burns.
#[derive(Component)]
struct Burns(f32);

/// What is lit at dusk in each room, from nothing to one, and the surfaces that have its light.
#[derive(Resource)]
pub(in crate::city) struct Evenings {
    pub(in crate::city) burning: [f32; ROOMS],
    lit: [Vec<Handle<StandardMaterial>>; ROOMS],
}

/// Who lights the candles of a room, and puts them out.
#[derive(Clone, Copy)]
enum Keeper {
    /// Somebody who goes to bed, with their habits, as on the loft.
    Lodger(u32),
    /// The house itself, which has people up until two.
    House,
}

const KEEPERS: [Keeper; ROOMS] = [
    Keeper::House,
    Keeper::House,
    Keeper::House,
    Keeper::House,
    Keeper::House,
    Keeper::House,
    Keeper::Lodger(0x6d12_a8f0),
    Keeper::Lodger(0x93c4_07be),
    Keeper::House,
    Keeper::Lodger(0xe851_3b27),
    Keeper::House,
];

/// At dusk the lamps of the house are lit within a few minutes, and somebody puts them out when the last have gone, at two.
fn of_the_house(fraction: f64) -> f32 {
    const MINUTE: f64 = 1.0 / (24.0 * 60.0);
    let ease = |from: f64, long: f64| {
        let t = ((fraction - from) / (long * MINUTE)).clamp(0.0, 1.0) as f32;
        t * t * (3.0 - 2.0 * t)
    };
    if fraction < 0.5 {
        1.0 - ease(2.0 / 24.0, 9.0)
    } else {
        ease(Office::Lamplight.start_fraction(), 7.0)
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<InSight>()
        .add_systems(Update, ((look_about, light_the_evening), (show_the_rooms, shine)).chain());
}

/// The picture of a material, if it has one. Whatever is not one of the city's is one of the house's own.
fn picture(what: &str) -> Option<String> {
    Some(match what {
        "oak" => "textures/ox_oak.ktx2".into(),
        "lime" => "textures/wickmarket_plaster.ktx2".into(),
        "stone" => "textures/coswald_stone.ktx2".into(),
        "tile" => "textures/wickmarket_tile.ktx2".into(),
        "sack" => "textures/tally_sacking.ktx2".into(),
        "wicker" => "textures/wickmarket_wicker.ktx2".into(),
        "plain" | "glow" | "flame" => return None,
        own => format!("textures/ox_{own}.ktx2"),
    })
}

/// What is thin is seen from both sides. `BOTH` in `scripts/hungry_ox/rooms/ox_look.py` has the same.
fn is_thin(what: &str) -> bool {
    matches!(what, "plain" | "glow" | "flame" | "linen" | "hay" | "hide" | "dastuff")
}

pub(super) fn furnish(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    assets: &AssetServer,
    place: Transform,
    climbs: bool,
    skylit: &mut Vec<Handle<StandardMaterial>>,
) -> Coats {
    let mut lit_by: [Vec<Handle<StandardMaterial>>; ROOMS] = default();
    let mut same = HashMap::<(char, &str, usize), Handle<StandardMaterial>>::new();
    let flames = palette.add(fire::material());
    for (room, of) in PLAN.rooms.iter().enumerate() {
        let made = made(room, climbs);
        let here = place.with_translation(place.translation + Vec3::Y * of.lift(climbs));
        for Batch { name, mut mesh, .. } in batches(room, climbs) {
            for colour in &mut mesh.colors {
                *colour = lit(*colour);
            }
            let layer = name.chars().next().unwrap();
            let what = &name[1..];
            let evening = layer == '*';
            let own = if evening { room } else { ROOMS };
            let material = same.entry((layer, what, own)).or_insert_with(|| {
                let on_top = layer != ' ' || what == "flame";
                let thin = is_thin(what);
                let material = palette.add(StandardMaterial {
                    base_color: if on_top && what != "flame" || evening { Color::BLACK } else { Color::WHITE },
                    base_color_texture: picture(what).map(|path| load_repeating_texture(assets, path)),
                    unlit: true,
                    alpha_mode: if on_top { AlphaMode::Add } else { AlphaMode::Opaque },
                    fog_enabled: !on_top,
                    depth_bias: match layer {
                        '+' => 1.0,
                        '*' => 2.0,
                        _ => 0.0,
                    },
                    double_sided: thin,
                    cull_mode: (!thin).then_some(Face::Back),
                    ..default()
                });
                match layer {
                    '+' => skylit.push(material.clone()),
                    '*' => lit_by[room].push(material.clone()),
                    _ => {}
                }
                material
            });
            commands.spawn((
                Name::new(format!("The {} of the Hungry Ox, {name}", of.name)),
                Beyond { room, evening },
                Mesh3d(meshes.add(mesh.into_mesh())),
                MeshMaterial3d(material.clone()),
                here,
                Visibility::Hidden,
                NotShadowCaster,
            ));
        }
        // For whoever is there, and for what they carry. The surfaces have their light already.
        let lamps = made.told("lamp").map(|lamp| (lamp, false));
        for (lamp, evening) in lamps.chain(made.told("candle").map(|lamp| (lamp, true))) {
            commands.spawn((
                Name::new(format!("Light in the {} of the Hungry Ox", of.name)),
                Beyond { room, evening },
                Burns(lamp[3]),
                PointLight {
                    color: Color::linear_rgb(1.0, 0.66, 0.34),
                    intensity: if evening { 0.0 } else { lamp[3] },
                    range: if of.is_upstairs() { 4.0 } else { 6.0 },
                    radius: 0.08,
                    shadow_maps_enabled: false,
                    contact_shadows_enabled: false,
                    ..default()
                },
                Transform::from_translation(here.translation + vec3(lamp[0], lamp[1], lamp[2])),
                Visibility::Hidden,
            ));
        }
        for window in PLAN.windows.iter().filter(|window| window.room == room) {
            let day = all_round::day_in(here, window.edge, window.along, window.y, window.sky);
            commands.spawn((Beyond { room, evening: false }, day));
        }
        let fires = made.told("fire").map(|n| (here.translation + vec3(n[0], n[1], n[2]), [n[3], n[4]]));
        fronts::light_up(commands, meshes, &flames, of.name, std::iter::empty(), fires);
        // They come and go with the room, like its meshes. Nothing else has found them yet.
        let flames = flames.clone();
        commands.queue(move |world: &mut World| {
            let mut all = world.query_filtered::<(Entity, &MeshMaterial3d<StandardMaterial>), Without<Beyond>>();
            let ours = all.iter(world).filter(|(_, look)| look.0 == flames);
            let ours: Vec<Entity> = ours.map(|(fire, _)| fire).collect();
            for fire in ours {
                world.entity_mut(fire).insert(Beyond { room, evening: false });
            }
        });
    }
    let leaves = paint_the_leaves(meshes, palette, assets, skylit, &mut lit_by);
    commands.insert_resource(Evenings { burning: [0.0; ROOMS], lit: lit_by });
    leaves
}

fn light_the_evening(clock: Option<Res<WorldClockState>>, evenings: Option<ResMut<Evenings>>) {
    let Some(mut evenings) = evenings else { return };
    let clock = clock.filter(|clock| clock.present);
    let burning = KEEPERS.map(|keeper| match (&clock, keeper) {
        (None, _) => 0.0,
        (Some(clock), Keeper::House) => of_the_house(clock.fraction),
        (Some(clock), Keeper::Lodger(habits)) => window_candles::evening(habits, clock.day, clock.fraction),
    });
    if evenings.burning != burning {
        evenings.burning = burning;
    }
}

/// The doors that stand open now.
fn open_doors<'a>(leaves: impl Iterator<Item = (&'a DoorLeaf, &'a Transform)>) -> HashSet<&'static str> {
    let open = leaves.filter(|(leaf, at)| leaf.is_open(at));
    let ids = open.filter_map(|(leaf, _)| PLAN.ways.iter().find(|way| way.id == leaf.door.id));
    ids.map(|way| way.id).collect()
}

fn show_the_rooms(
    sight: Res<InSight>,
    evenings: Option<Res<Evenings>>,
    mut parts: Query<(&Beyond, &mut Visibility)>,
    mut leaves: Query<(&Between, &mut Visibility), Without<Beyond>>,
) {
    for (leaf, mut visibility) in &mut leaves {
        let there = leaf.0.iter().any(|room| sight.sees(*room));
        visibility.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(evenings) = evenings else { return };
    for (part, mut visibility) in &mut parts {
        let there = sight.sees(part.room) && (!part.evening || evenings.burning[part.room] > 0.0);
        visibility.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The light of what is lit at dusk on all that is round it, in steps that nobody sees.
fn shine(
    evenings: Option<Res<Evenings>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut lamps: Query<(&Beyond, &Burns, &mut PointLight)>,
    mut last: Local<[f32; ROOMS]>,
) {
    let (Some(evenings), Some(mut materials)) = (evenings, materials) else {
        return;
    };
    for room in 0..ROOMS {
        let now = (evenings.burning[room] * 64.0).round() / 64.0;
        if last[room] == now {
            continue;
        }
        last[room] = now;
        for material in &evenings.lit[room] {
            if let Some(mut material) = materials.get_mut(material) {
                material.base_color = LinearRgba::rgb(now, now, now).into();
            }
        }
        for (part, full, mut lamp) in &mut lamps {
            if part.evening && part.room == room {
                lamp.intensity = full.0 * now;
            }
        }
    }
}

// ------------------------------------------------------------------ the doors

/// How the leaf of one of these doors hangs, shut and open: where its two ends are in the plan of the city, and how high the
/// doorway is. The first end is the one that it hangs by.
pub(in crate::city) struct Hung {
    pub(in crate::city) shut: [Vec2; 2],
    pub(in crate::city) open: [Vec2; 2],
    pub(in crate::city) high: f32,
    /// How far its floor is over the one that the sim has for it, in the city that climbs.
    pub(in crate::city) up: f32,
}

pub(in crate::city) fn hung(door: &str) -> Option<Hung> {
    let leaf = PLAN.leaves.iter().find(|leaf| leaf.id == door)?;
    let way = PLAN.ways.iter().find(|way| way.id == door)?;
    let [hinge, _] = leaf.open;
    // Shut, it lies before the hole, where it hangs.
    let (from, to) = (way.hole.min, way.hole.max);
    let along = 1 - way.axis;
    let mut end = hinge;
    end[along] = if leaf.low { to[along] } else { from[along] };
    let place = |at: Vec2| CORNER + ALONG * at.x + INTO * at.y;
    let lane = way.rooms.iter().any(|room| *room < ROOMS && PLAN.rooms[*room].floor == 1);
    Some(Hung {
        shut: [hinge, end].map(place),
        open: leaf.open.map(place),
        high: way.y[1],
        up: if lane { RISE } else { 0.0 },
    })
}

/// The leaves of these doors, painted and lit by `scripts/hungry_ox/rooms/ox_doors.py`, each in a cube of one metre. Of every
/// leaf there is a mesh with the light that always burns, one with the day, and one for each room that has candles at dusk.
const LEAVES: &[u8] = include_bytes!("../../../assets/places/ox_doors.bin");

struct Coat {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    /// Whose candles it has the light of.
    dusk: Option<usize>,
}

/// What the leaves are drawn with: the leaf itself as it is in the dark, and what light is laid on it.
pub(in crate::city) struct Coats(HashMap<&'static str, (Coat, Vec<Coat>)>);

/// A leaf is drawn while one looks into either of the rooms that it is between.
#[derive(Component)]
pub(super) struct Between([usize; 2]);

/// What a mesh of that file is: the number of the door, and the room whose candles it has the light of.
fn coat(name: &str) -> (usize, Option<usize>) {
    let [_, door, room @ ..] = name.as_bytes() else {
        panic!("no door: {name}");
    };
    let digit = |b: u8| (b as char).to_digit(16).unwrap() as usize;
    (digit(*door), room.first().map(|room| digit(*room)))
}

fn paint_the_leaves(
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    assets: &AssetServer,
    skylit: &mut Vec<Handle<StandardMaterial>>,
    lit_by: &mut [Vec<Handle<StandardMaterial>>; ROOMS],
) -> Coats {
    let mut same = HashMap::<(u8, Option<usize>), Handle<StandardMaterial>>::new();
    let mut coats = HashMap::new();
    for Batch { name, mut mesh, .. } in pack::read(LEAVES, MAGIC, "ox_doors.bin").batches {
        for colour in &mut mesh.colors {
            *colour = lit(*colour);
        }
        let layer = name.as_bytes()[0];
        let (door, dusk) = coat(&name);
        let material = same.entry((layer, dusk)).or_insert_with(|| {
            let on_top = layer != b' ';
            let material = palette.add(StandardMaterial {
                base_color: if on_top { Color::BLACK } else { Color::WHITE },
                base_color_texture: Some(load_repeating_texture(assets, "textures/ox_leaf.ktx2")),
                unlit: true,
                alpha_mode: if on_top { AlphaMode::Add } else { AlphaMode::Opaque },
                fog_enabled: !on_top,
                depth_bias: match layer {
                    b'+' => 1.0,
                    b'*' => 2.0,
                    _ => 0.0,
                },
                ..default()
            });
            match dusk {
                Some(room) => lit_by[room].push(material.clone()),
                None if on_top => skylit.push(material.clone()),
                None => {}
            }
            material
        });
        let coat = Coat { mesh: meshes.add(mesh.into_mesh()), material: material.clone(), dusk };
        let id = PLAN.leaves[door].id;
        if layer == b' ' {
            coats.insert(id, (coat, Vec::new()));
        } else {
            coats.get_mut(id).expect("the leaf comes before its light").1.push(coat);
        }
    }
    Coats(coats)
}

impl Coats {
    /// The leaf of a door, if it is one of these, as `dev_house` hangs it.
    pub(in crate::city) fn of(&self, door: &str) -> Option<(Handle<Mesh>, Handle<StandardMaterial>)> {
        let (leaf, _) = self.0.get(door)?;
        Some((leaf.mesh.clone(), leaf.material.clone()))
    }

    /// Lay the light on a leaf that hangs, which is drawn with the rooms on its two sides from then on.
    pub(in crate::city) fn light(&self, leaf: &mut EntityCommands, door: &str) {
        let Some((_, light)) = self.0.get(door) else { return };
        let way = PLAN.ways.iter().find(|way| way.id == door).unwrap();
        leaf.insert((Between(way.rooms), Visibility::Hidden));
        for coat in light {
            let on = (
                Name::new(format!("Light on {door}")),
                Mesh3d(coat.mesh.clone()),
                MeshMaterial3d(coat.material.clone()),
                Transform::default(),
                NotShadowCaster,
            );
            match coat.dusk {
                Some(room) => leaf.with_child((on, Beyond { room, evening: true }, Visibility::Hidden)),
                None => leaf.with_child(on),
            };
        }
    }
}
