//! Where a house meets the ground. The shell stands rigid on its own level, so
//! the ground rises against some of its walls and falls away from others. A
//! base of fieldstone goes down to it, the foot of the street door follows the
//! landing outside, and a window the ground comes too near is walled up.
//!
//! All heights here count from the base of the shell. The level city of today
//! has no lifts, and nothing changes there.

use super::{
    BOTTOM_RAIL, Building, FacadeOpening, MeshData, OpeningKind, RAIL_HALF, WALL_BELOW_FOOT_M,
    add_oriented_box, building_verticals, grime_shade, plan,
};
use bevy::prelude::*;

#[cfg(test)]
pub(super) mod tests;

/// Least wall between the ground and a window.
const UNDER_WINDOW: f32 = 0.60;
/// The stone course under the plaster of a house on level ground.
const PLINTH: f32 = 0.65;
/// Least stone between the ground and the plaster on a slope.
const UNDER_PLASTER: f32 = 0.30;
/// How far a base goes into the ground. Paving can lie lower than the land.
const BURIED: f32 = 0.35;
/// Distance between the heights taken along a wall.
const PACE: f32 = 2.0;
/// The same where the ground does not go straight from one of those to the next.
const CLOSE: f32 = 0.25;
/// How far it may leave that line. The base still goes 0.10 m into it.
const BEND: f32 = BURIED - 0.10;
/// The ground of a wall is asked for this far outside it. A house can be the
/// edge of a terrace, and on the line itself either level could answer.
const OUTSIDE: f32 = 0.05;
const LEVEL: f32 = 0.001;
/// The lane beside this house is a terrace lower than its street, so the wall there shows
/// a whole cellar storey. It has a barred light under each window of the ground floor.
const CELLAR: &str = "omb_f0137";
/// Where that wall shows this much stone.
const CELLAR_WALL: f32 = 2.4;
/// The middle of a light, from the floor.
const LIGHT: f32 = -0.95;
/// No window of the ground floor starts higher.
const GROUND_FLOOR: f32 = 2.0;
/// Vertices of one room behind a window: the back wall, the floor, the ceiling
/// and two cheeks.
const ROOM: usize = 20;
/// How far the floor of such a room keeps above the ground inside the shell,
/// with the paving that lies on it.
const OVER_LAND: f32 = 0.08;

pub(super) struct Foot<'a> {
    building: &'a Building,
    lift: f32,
    ground: &'a dyn Fn(Vec2) -> f32,
    /// For each wall, distances along it with the ground there. Empty in the
    /// level city and for a shell raised on piers or other rooms.
    walls: Vec<Vec<[f32; 2]>>,
}

/// The bottom of the stone where the ground stands at this height.
fn bottom(land: f32) -> f32 {
    (land - BURIED).min(0.0)
}

impl<'a> Foot<'a> {
    pub fn new(building: &'a Building, lift: f32, ground: &'a dyn Fn(Vec2) -> f32) -> Self {
        let mut foot = Self {
            building,
            lift,
            ground,
            walls: Vec::new(),
        };
        if building_verticals(building).0 > 0.1 {
            return foot;
        }
        let edges = 0..building.polygon.len();
        let walls: Vec<_> = edges.map(|edge| foot.stations(edge)).collect();
        // A lifted house goes into the ground where that is level too. The land
        // is drawn a little lower than the heights here and has a hole under
        // the house, so a wall that ends at the ground lets the sky in.
        if lift != 0.0 || walls.iter().flatten().any(|[_, land]| land.abs() > LEVEL) {
            foot.walls = walls;
        }
        foot
    }

    /// Start, direction and length of a wall.
    fn wall(&self, edge: usize) -> (Vec2, Vec2, f32) {
        let ring = &self.building.polygon;
        let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]].map(Vec2::from_array);
        (a, (b - a).normalize_or_zero(), a.distance(b))
    }

    fn outward(&self, along: Vec2) -> Vec2 {
        -along.perp() * plan::signed_area(&self.building.polygon).signum()
    }

    /// Distances along a wall with the ground there. They stand closer beside a
    /// terrace wall or a flight of steps, where the ground changes at once.
    fn stations(&self, edge: usize) -> Vec<[f32; 2]> {
        let part = |from: f32, to: f32, pace: f32| -> Vec<[f32; 2]> {
            let steps = ((to - from) / pace).ceil().max(1.0) as usize;
            (0..=steps)
                .map(|step| from + (to - from) * step as f32 / steps as f32)
                .map(|along| [along, self.land(edge, along)])
                .collect()
        };
        let far = part(0.0, self.wall(edge).2, PACE);
        let mut all = vec![far[0]];
        for pair in far.windows(2) {
            let [[from, first], [to, last]] = [pair[0], pair[1]];
            let near = part(from, to, CLOSE);
            let straight = near.iter().all(|[along, land]| {
                let share = (along - from) / (to - from).max(LEVEL);
                (land - first - (last - first) * share).abs() <= BEND
            });
            if straight {
                all.push(pair[1]);
            } else {
                all.extend(&near[1..]);
            }
        }
        all
    }

    fn land(&self, edge: usize, along: f32) -> f32 {
        let (start, direction, _) = self.wall(edge);
        let at = start + direction * along + self.outward(direction) * OUTSIDE;
        (self.ground)(at) - self.lift
    }

    /// Fit the drawn openings to the ground before anything is built from them.
    ///
    /// The head of the street door stays and its foot goes to the landing, as
    /// on the Cut's raised paving today. `landing` is the height of that paving
    /// above the shell, and `raised` the part of it that the door builder adds
    /// by itself.
    pub fn fit(
        &self,
        openings: &mut [Vec<FacadeOpening>],
        landing: Option<f32>,
        raised: impl Fn(Vec2) -> f32,
    ) {
        for (edge, row) in openings.iter_mut().enumerate() {
            row.retain(|opening| {
                let clear = |side: f32| {
                    let land = self.land(edge, opening.along + opening.width * side);
                    opening.min_y() - land >= UNDER_WINDOW
                };
                !matches!(opening.kind, OpeningKind::Window { .. })
                    || [-0.5, 0.0, 0.5].into_iter().all(clear)
            });
            let Some(landing) = landing else { continue };
            let (start, direction, _) = self.wall(edge);
            for door in row.iter_mut().filter(|o| o.kind == OpeningKind::Door) {
                // The same point that the door builder asks about.
                let step = start + direction * door.along + self.outward(direction) * 0.3;
                let foot = landing - raised(step);
                if foot.abs() > LEVEL {
                    let head = door.max_y();
                    door.height = head - foot;
                    door.center_y = (head + foot) * 0.5;
                }
            }
        }
    }

    /// Keep the ground out of the rooms behind the windows. The land may go on
    /// inside the shell, and where it stands high it would come up through a
    /// room's floor. `from` is the first vertex of this house's rooms.
    pub fn settle_rooms(&self, rooms: &mut MeshData, from: usize) {
        if self.walls.is_empty() {
            return;
        }
        for first in (from..rooms.positions.len()).step_by(ROOM) {
            let corners = &rooms.positions[first + 4..first + 8];
            let floor = corners[0][1];
            let land = corners
                .iter()
                .map(|[x, _, z]| (self.ground)(Vec2::new(*x, *z)) - self.lift)
                .fold(f32::NEG_INFINITY, f32::max);
            let rise = land + OVER_LAND - floor;
            if rise <= 0.0 {
                continue;
            }
            for index in first..first + ROOM {
                if rooms.positions[index][1] == floor {
                    rooms.positions[index][1] += rise;
                    rooms.uvs[index][1] += rise;
                }
            }
        }
    }

    /// Height of the stone course under a plastered wall.
    pub fn plinth(&self) -> f32 {
        let lands = self.walls.iter().flatten().map(|[_, land]| *land);
        lands.fold(PLINTH, |top, land| top.max(land + UNDER_PLASTER))
    }

    /// The middle of the lowest beam of a timber frame, over the edge of the stone. In the
    /// level city a line of plaster shows between the two. On a hill the beam covers it.
    pub fn bottom_rail(&self) -> f32 {
        if self.lift == 0.0 {
            BOTTOM_RAIL
        } else {
            RAIL_HALF - 0.01
        }
    }

    /// The bottom of the whole base, for the solid.
    pub fn depth(&self) -> f32 {
        let lands = self.walls.iter().flatten().map(|[_, land]| *land);
        lands.map(bottom).fold(0.0, f32::min)
    }

    /// The base itself, in the world. It carries on the wall above it, and
    /// leaves the doorway open where the door goes below the shell.
    pub fn draw(&self, stone: &mut MeshData, openings: &[Vec<FacadeOpening>], tint: [f32; 3]) {
        stone.set_brush(tint);
        for (edge, lands) in self.walls.iter().enumerate() {
            let (start, direction, length) = self.wall(edge);
            if length < 0.01 {
                continue;
            }
            let doorway = openings[edge]
                .iter()
                .filter(|o| matches!(o.kind, OpeningKind::Door | OpeningKind::HomeDoor))
                .find(|door| door.min_y() < 0.0)
                .map(|door| {
                    let half = door.width * 0.5;
                    ([door.along - half, door.along + half], door.min_y())
                });
            let mut stations: Vec<f32> = lands.iter().map(|[along, _]| *along).collect();
            stations.extend(doorway.iter().flat_map(|(sides, _)| *sides));
            stations.sort_by(f32::total_cmp);

            // Wound like the wall above, so that both take the same light.
            let turned = plan::signed_area(&self.building.polygon) > 0.0;
            let outward = self.outward(direction);
            let normal = Vec3::new(outward.x, 0.0, outward.y);
            for pair in stations.windows(2) {
                let [from, to] = [pair[0], pair[1]];
                let middle = (from + to) * 0.5;
                // The wall itself goes on this far below the shell.
                let under = -WALL_BELOW_FOOT_M;
                let top = match doorway {
                    Some(([left, right], sill)) if left < middle && middle < right => {
                        sill.min(under)
                    }
                    _ => under,
                };
                let lands = [from, to].map(|along| self.land(edge, along));
                let lowest = lands[0].min(lands[1]);
                // The edge of a terrace can be anywhere between the two.
                let falls = lands[0].max(lands[1]) - lowest > BEND;
                let feet = lands.map(|land| bottom(if falls { lowest } else { land }).min(top));
                if to - from < 0.005 || feet.into_iter().all(|foot| top - foot < 0.005) {
                    continue;
                }
                let corners = [(from, feet[0]), (to, feet[1]), (to, top), (from, top)];
                let first = stone.positions.len() as u32;
                for (along, y) in corners {
                    let at = start + direction * along;
                    stone.vertex_shaded(
                        Vec3::new(at.x, self.lift + y, at.y),
                        normal,
                        Vec2::new(along, y) / 7.0,
                        grime_shade(y, 0.0),
                    );
                }
                let mut faces: [[u32; 3]; 2] = [[0, 1, 2], [0, 2, 3]];
                if turned {
                    faces = faces.map(|[a, b, c]| [a, c, b]);
                }
                stone
                    .indices
                    .extend(faces.as_flattened().iter().map(|i| first + i));
            }
            if self.building.id == CELLAR {
                let windows = openings[edge].iter().filter(|o| {
                    matches!(o.kind, OpeningKind::Window { .. }) && o.min_y() < GROUND_FLOOR
                });
                for window in windows {
                    if self.land(edge, window.along) <= -CELLAR_WALL {
                        self.light(stone, start + direction * window.along, direction, tint);
                        stone.set_brush(tint);
                    }
                }
            }
        }
        stone.reset_brush();
    }

    /// A frame of the same stone as the base, with a dark mouth and four iron bars.
    fn light(&self, stone: &mut MeshData, at: Vec2, direction: Vec2, tint: [f32; 3]) {
        const MOUTH: [f32; 3] = [0.05; 3];
        const IRON: [f32; 3] = [0.2; 3];
        let frame = tint.map(|channel| channel * 0.7);
        let outward = self.outward(direction);
        // Its middle along the wall and up, half its size, and how far it stands out.
        let mut piece = |color, [along, up]: [f32; 2], [wide, high]: [f32; 2], proud: f32| {
            let middle = at + direction * along + outward * (proud * 0.5);
            stone.set_brush(color);
            add_oriented_box(
                stone,
                Vec3::new(middle.x, self.lift + LIGHT + up, middle.y),
                Vec3::new(wide, high, proud * 0.5),
                direction,
            );
        };
        piece(frame, [0.0, 0.30], [0.48, 0.07], 0.06);
        piece(frame, [0.0, -0.30], [0.48, 0.07], 0.08);
        for side in [-0.41, 0.41] {
            piece(frame, [side, 0.0], [0.07, 0.23], 0.05);
        }
        piece(MOUTH, [0.0, 0.0], [0.34, 0.23], 0.012);
        for bar in [-0.204, -0.068, 0.068, 0.204] {
            piece(IRON, [bar, 0.0], [0.016, 0.23], 0.035);
        }
    }
}
