//! The way along the top of the wall of the city, from the Stone Gate to the Harne Gate, and through the seven towers
//! that stand on it. `scripts/wall/wall_walk.py` builds what one sees of it, and the stone of the wall and of the towers
//! is in `wall_stone.rs`.
//!
//! What stops a body up there is here too, for both cities. The streets are baked round the wall as it is at the ground,
//! so below the walk everything stops a body as before: a box round each bay, and the whole tower. Those boxes stood out
//! from the stone, and whoever jumped from the walk would have come down on one that nobody sees. So now they end
//! `LEDGE_M` over the ground, and the stone goes on by itself.

pub(crate) mod rain;
#[cfg(test)]
pub(super) mod tests;

use super::{
    CityMaterials, MeshData, WALL_HEIGHT, WALL_THICKNESS,
    afar::near_and_far,
    drapers::pack::{Batch, Hall, Rest},
    fronts::works::{self, Climb},
    gates::stairs,
    plan::{self, CityPlan},
    tally,
    terrain_trial::View,
    wall_ground::{Form, Masonry, Part as Body},
    wall_stone::{self, Line},
};
use crate::{controller::CollisionWorld, ground::Slope};
use bevy::{light::NotShadowCaster, prelude::*};

static FILE: &[u8] = include_bytes!("../../assets/places/wall_walk.bin");
const MAGIC: &[u8] = b"WALKS001";
const PATH: &str = "assets/places/wall_walk.bin";

/// The sides of the wall in the plan that one can walk along, and which run of each. `scripts/wall/wall_way.py` has these
/// measures too, and `tests.rs` compares them.
const STRETCH: [[u32; 2]; 3] = [[1, 0], [2, 0], [3, 0]];
/// The towers that one goes through.
const TOWERS: [u32; 7] = [3, 4, 10, 11, 12, 13, 14];
/// What one walks on, over the line of the wall, and where the plain stone under it ends.
pub(super) const DECK_M: f32 = WALL_HEIGHT + 0.24;
const UNDER_M: f32 = WALL_HEIGHT - 0.1;
/// So high over the ground the boxes of the bays go. That is over the head of whoever walks there.
const LEDGE_M: f32 = 3.0;
/// Half as broad as the walk.
const BROAD_M: f32 = WALL_THICKNESS * 0.5 + 0.75;
/// From the middle of a tower to its doors. The floor of a porch is with its tower, and beside the porches the walk goes on
/// until it is in the stone.
const FRONT_M: f32 = 8.85;
/// And to where the floor of a room is level, and a passage begins that climbs to the door.
const PORTAL_M: f32 = 5.25;
const BESIDE_M: f32 = 5.5;
const PORCH_M: f32 = 1.35;
/// One piece of the floor is no higher than this over the next, where the wall climbs.
const TREAD_M: f32 = 0.04;

/// From farther off than this one does not see the rails, and not what is within a tower.
const RAILS_M: f32 = 260.0;
const STONES_M: f32 = 120.0;
const WITHIN_M: f32 = 45.0;
/// Half as long as a piece of the walk.
const REACH_M: f32 = 36.0;

/// Whether one can walk along this run of the wall.
pub(super) fn goes_on(edge: u32, run: u32) -> bool {
    !wall_stone::old() && STRETCH.contains(&[edge, run])
}

/// Whether one goes through this tower, by its number in the plan.
pub(super) fn goes_through(tower: u32) -> bool {
    !wall_stone::old() && TOWERS.contains(&tower)
}

/// How high the box round a bay goes that one can walk on, over the line of the wall.
pub(super) fn ledge(edge: u32, run: u32) -> f32 {
    if goes_on(edge, run) { LEDGE_M } else { WALL_HEIGHT + 0.5 }
}

/// How high the whole stone of a tower goes, over the line of the wall.
pub(super) fn whole(tower: u32, height: f32) -> f32 {
    if goes_through(tower) { UNDER_M } else { height }
}

/// A few bays of the walk, by the side of the wall, a room in a tower by the number of that, or the leaf of a stair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Of {
    Walk(u32),
    Room(u32),
    Leaf,
}

struct Door {
    sill: Vec2,
    /// The side of the wall that it opens on.
    side: u32,
}

struct Part {
    of: Of,
    hall: Hall,
    /// Those of a room: where the way from the Stone Gate comes in, and where it goes on.
    doors: Vec<Door>,
}

fn parts(meshes: bool) -> Vec<Part> {
    let mut rest = Rest::of(FILE, MAGIC, PATH);
    let parts = (0..rest.word()).map(|_| {
        let hall = rest.hall(meshes);
        let mut words = hall.house.split(' ');
        let kind = words.next();
        let number = words.next().and_then(|number| number.parse().ok());
        let of = match (kind, number) {
            (Some("walk"), Some(side)) => Of::Walk(side),
            (Some("room"), Some(number)) => Of::Room(number),
            (Some("gate"), Some(1)) => Of::Leaf,
            _ => panic!("no part of the walk is called {}", hall.house),
        };
        let doors = (0..rest.word()).map(|_| {
            let [x, z, side] = rest.floats();
            Door {
                sill: Vec2::new(x, z),
                side: side as u32,
            }
        });
        let doors = doors.collect();
        Part { of, hall, doors }
    });
    let parts = parts.collect();
    rest.end(PATH);
    parts
}

impl Part {
    /// How high the line of the wall is under a place. The floor of a tower is level, and the walk outside is higher or
    /// lower at its doors: `follows` tells how much of that a place in a passage has, and at which of them (`wall_walk.py`).
    fn lift(&self, line: &Line, at: Vec2, follows: f32) -> f32 {
        match self.of {
            Of::Walk(side) => line.along(side, at),
            Of::Room(number) => {
                let floor = line.tower(number);
                let door = &self.doors[usize::from(follows > 0.0)];
                floor + (line.along(door.side, door.sill) - floor) * follows.abs()
            }
            Of::Leaf => 0.0,
        }
    }
}

/// What one walks on up there and what stops one, over the plain stone of the bays and the towers.
pub(super) fn add_solids(world: &mut CollisionWorld, masonry: &[Masonry]) {
    if wall_stone::old() {
        return;
    }
    let line = Line::of(masonry);
    let parts = parts(false);
    for bay in bays(masonry) {
        let [low, high] = [bay.datum[0].min(bay.datum[1]), bay.datum[0].max(bay.datum[1])];
        world.add_convex_prism(&bay.strip(0.0, bay.long, WALL_THICKNESS * 0.5), high + LEDGE_M - 0.05, low + UNDER_M);
        bay.floor(world, &parts);
    }
    for part in &parts {
        for solid in &part.hall.solids {
            let ring: Vec<_> = solid.ring.iter().map(|&at| part.hall.place + Vec2::from(at)).collect();
            let middle = ring.iter().sum::<Vec2>() / ring.len() as f32;
            let lift = part.lift(&line, middle, solid.rise);
            let ring: Vec<_> = ring.iter().map(|at| at.to_array()).collect();
            world.add_convex_prism(&ring, solid.low + lift, solid.high + lift);
        }
    }
}

/// A bay that one can walk on.
struct Bay {
    side: u32,
    from: Vec2,
    way: Vec2,
    long: f32,
    /// How high the line of the wall is at either end.
    datum: [f32; 2],
}

fn bays(masonry: &[Masonry]) -> impl Iterator<Item = Bay> {
    masonry.iter().filter_map(|body| {
        let (Body::Curtain { edge, run, .. }, Form::Curtain { .. }) = (body.part, body.form) else {
            return None;
        };
        if !goes_on(edge, run) {
            return None;
        }
        let end = |a: usize, b: usize| {
            let [x, z] = [0, 1].map(|k| (body.outline[a][k] + body.outline[b][k]) * 0.5);
            Vec2::new(x as f32, z as f32)
        };
        let (from, to) = (end(0, 3), end(1, 2));
        let (way, long) = (to - from).normalize_and_length();
        Some(Bay {
            side: edge,
            from,
            way,
            long,
            datum: [body.datum[0], body.datum[1]].map(|y| y as f32),
        })
    })
}

impl Bay {
    fn at(&self, u: f32, v: f32) -> Vec2 {
        self.from + self.way * u + self.way.perp() * v
    }

    /// The line of the wall, over its length.
    fn line(&self, u: f32) -> f32 {
        self.datum[0] + (self.datum[1] - self.datum[0]) * u / self.long
    }

    fn strip(&self, from: f32, to: f32, half: f32) -> [[f32; 2]; 4] {
        [(from, -half), (to, -half), (to, half), (from, half)].map(|(u, v)| self.at(u, v).to_array())
    }

    /// The walk on it, in level pieces. It ends at the towers, where their porches have a floor of their own.
    fn floor(&self, world: &mut CollisionWorld, parts: &[Part]) {
        let doors = parts.iter().flat_map(|part| part.doors.iter().map(move |door| (part, door)));
        let towers: Vec<f32> = doors
            .filter(|(_, door)| door.side == self.side)
            .map(|(part, _)| (part.hall.place - self.from).dot(self.way))
            .collect();
        let under = self.datum[0].min(self.datum[1]) + UNDER_M - 0.1;
        for (low, high, short) in [
            (-BROAD_M, -PORCH_M, BESIDE_M),
            (-PORCH_M, PORCH_M, FRONT_M),
            (PORCH_M, BROAD_M, BESIDE_M),
        ] {
            for [from, to] in without(self.long, &towers, short) {
                let climbs = (self.line(to) - self.line(from)).abs();
                let count = (climbs / TREAD_M).ceil().max(1.0) as usize;
                for k in 0..count {
                    let [a, b] = [k, k + 1].map(|k| from + (to - from) * k as f32 / count as f32);
                    let ring = [(a, low), (b, low), (b, high), (a, high)].map(|(u, v)| self.at(u, v).to_array());
                    world.add_convex_prism(&ring, under, self.line((a + b) * 0.5) + DECK_M);
                }
            }
        }
    }
}

/// What of a bay is farther than so much from the towers.
fn without(long: f32, towers: &[f32], short: f32) -> Vec<[f32; 2]> {
    let mut left = vec![[0.0, long]];
    for tower in towers {
        let (a, b) = (tower - short, tower + short);
        left = left
            .into_iter()
            .flat_map(|[from, to]| [[from, to.min(a)], [from.max(b), to]])
            .filter(|[from, to]| to - from > 0.01)
            .collect();
    }
    left
}

/// How high the ground of the sim lies under who is up there, in the city that climbs: the line of the wall, the level floors
/// of the towers, and along a stair what its foot is higher than in the level city, and on its platform what that is.
pub(super) fn slopes(view: &View, masonry: &[Masonry]) -> Vec<Slope> {
    if wall_stone::old() {
        return Vec::new();
    }
    let line = wall_stone::line(&plan::load(), Some(view));
    let rooms = parts(false).into_iter().filter(|part| matches!(part.of, Of::Room(_))).flat_map(|room| {
        let middle = room.hall.place;
        let floor = room.lift(&line, middle, 0.0);
        let to_a_door = |door: &Door| {
            let way = (door.sill - middle).normalize();
            let at = |far: f32| middle + way * far;
            let slope = |ends, y| Slope { ends, half: BROAD_M, y };
            let high = line.along(door.side, door.sill);
            [
                slope([at(-BROAD_M), at(PORTAL_M)], [floor, floor]),
                slope([at(PORTAL_M), at(FRONT_M)], [floor, high]),
            ]
        };
        room.doors.iter().flat_map(to_a_door).collect::<Vec<_>>()
    });
    // Where two of them lie, the first counts.
    let walk = bays(masonry).map(|bay| Slope {
        ends: [bay.at(0.0, 0.0), bay.at(bay.long, 0.0)],
        half: BROAD_M,
        y: bay.datum,
    });
    let level = works::climbs(None);
    let stairs = works::climbs(Some(view)).into_iter().zip(level).flat_map(|(stair, level)| {
        let [up, _] = stair.ways();
        let foot = stair.way[0];
        let end = |climb: &Climb| (climb.way[3] - foot).dot(up);
        let slope = |[from, to]: [f32; 2], y| Slope {
            ends: [foot + up * from, foot + up * to],
            half: works::CLIMB_HALF_M + 0.1,
            y,
        };
        // The steps are as high in both cities, and here the flight ends a step sooner or later than in the level one. There is
        // no crack between two of them.
        let [low, high] = [stair.low - level.low, stair.high - level.high];
        let near = end(&stair).min(end(&level));
        let far = end(&stair).max(end(&level)).max(near + 0.05);
        [
            slope([near, far], [low, high]),
            slope([0.0, near + 0.02], [low, low]),
            // With its platform.
            slope([far - 0.02, far + 1.2], [high, high]),
        ]
    });
    rooms.chain(walk).chain(stairs).collect()
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &tally::Stuff,
    plan: &CityPlan,
    trial: Option<&View>,
) {
    if wall_stone::old() {
        return;
    }
    let line = wall_stone::line(plan, trial);
    let climbs: Vec<Climb> = works::climbs(trial);
    for part in parts(true) {
        let leaf = part.of == Of::Leaf;
        let batches = wall_stone::in_one_stone(part.hall.batches);
        let part = Part { hall: Hall { batches: Vec::new(), ..part.hall }, ..part };
        for batch in batches {
            let Batch {
                name,
                mut mesh,
                tangents,
                rise,
            } = batch;
            let kind = name.trim_start_matches('~');
            let far = kind != name;
            let reach = match part.of {
                Of::Walk(_) => REACH_M,
                _ => 0.0,
            };
            let [stones, afar] = near_and_far(STONES_M, f32::INFINITY);
            let until = |far: f32| near_and_far(far + reach, far + reach)[0].clone();
            let range = match (part.of, kind) {
                _ if far => afar,
                (Of::Walk(_), "paving") => near_and_far(f32::INFINITY, f32::INFINITY)[0].clone(),
                (Of::Walk(_), "oak") => until(RAILS_M),
                (Of::Room(_), "wall" | "cut") => stones,
                _ => until(WITHIN_M),
            };
            // When all is drawn as near by, the plain form is not.
            let Some(range) = range else {
                continue;
            };
            for (at, rise) in mesh.positions.iter_mut().zip(&rise) {
                at[1] += part.lift(&line, part.hall.place + Vec2::new(at[0], at[2]), *rise);
            }
            // What is finer than a rail throws no shadow, and not what only the light of a window falls on.
            let (material, title, shadow) = match kind {
                "wall" => (&city.limestone, "stone", true),
                "stone" => (&city.rubble, "rubble", false),
                "plaster" => (&city.plaster, "lime", false),
                "oak" => (&stuff.oak, "oak", matches!(part.of, Of::Walk(_))),
                "cut" => (&stuff.cut, "cut stones", false),
                "paving" => (&stuff.flags, "flags", false),
                "iron" => (&city.iron, "ironwork", false),
                "dark" => (&stuff.dark, "dark", false),
                "rope" => (&city.linen, "rope", false),
                "sack" => (&stuff.sacking, "cloth", false),
                other => panic!("no material for {other}"),
            };
            let mesh = MeshData::into_mesh(mesh).with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
            let mesh = meshes.add(mesh);
            let what = if far { "far " } else { "" };
            let name = format!("The {what}{} of the wall walk, {title}", part.hall.house);
            let mut put = |place: Transform, hinge: Option<Entity>| {
                let mut thing = commands.spawn((
                    Name::new(name.clone()),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    place,
                    range.clone(),
                ));
                if !shadow {
                    thing.insert(NotShadowCaster);
                }
                if let Some(hinge) = hinge {
                    thing.insert(ChildOf(hinge));
                }
            };
            if !leaf {
                put(Transform::from_xyz(part.hall.place.x, 0.0, part.hall.place.y), None);
                continue;
            }
            for climb in &climbs {
                let hinge = stairs::spawn(commands, climb);
                let mut thing = commands.spawn((
                    Name::new(name.clone()),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::default(),
                    range.clone(),
                    NotShadowCaster,
                ));
                thing.insert(ChildOf(hinge));
            }
        }
    }
}
