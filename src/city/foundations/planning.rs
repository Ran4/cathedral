//! One house at its place: the level landing outside its street door, and the stations that
//! its walls give the street.

use super::{
    city_street::{Lot, Stretch},
    geometry::*,
    houses::Place,
};
use cathedral_sim::street_surface::Xz;

/// The leaf of a street door grows by this much at most, from 2.405 to 2.655 m.
const DOOR_DROP_M: f64 = 0.25;
/// The stone before a door goes this far past either jamb, and this far out.
const STONE_BESIDE: f64 = 0.05;
const STONE_AHEAD: f64 = 0.38;

/// Why a house cannot stand at its place. The table has to change, or the ground.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Fault {
    /// The landing lies farther below the floor than the leaf can follow.
    DoorTravel,
    /// The landing goes past a corner of its wall, or its stop lies in the wall.
    NoRoom,
    /// Another house or a terrace wall covers part of the doorway.
    HiddenDoor,
    /// The house across the lane stands where somebody has to stand.
    Obstructed,
}

/// The level place outside a street door. Its first two corners are on the wall.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Landing {
    pub outline: Vec<Xz>,
    pub world_y: f64,
}

/// A wall along the ground: its two ends and the stations between them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct WallLine {
    pub boundary: u32,
    pub xz: Vec<Xz>,
}

/// What a house at its place asks of the street.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Seat {
    pub landing: Landing,
    pub walls: Vec<WallLine>,
}

impl Lot<'_> {
    pub fn wall(&self, edge: usize) -> [Xz; 2] {
        let ring = &self.building.polygon;
        [edge, (edge + 1) % ring.len()].map(|i| ring[i].map(f64::from))
    }

    /// Straight out from the wall with the door.
    pub fn out(&self) -> Xz {
        let ring = self.building.polygon.iter().map(|p| p.map(f64::from));
        let ring: Vec<Xz> = ring.collect();
        let [a, b] = self.wall(self.door.edge);
        outward(a, b, area(&ring).signum())
    }

    /// A point before the door, from its middle on the wall. The points are located on the
    /// original straight wall, in f64, for the street builder.
    pub fn before(&self, across: f64, ahead: f64) -> Xz {
        let [a, b] = self.wall(self.door.edge);
        let t = (f64::from(self.door.along) + across) / len(sub(b, a));
        offset(lerp(a, b, t), self.out(), ahead)
    }

    /// Half the width of the stone before the door.
    fn stone(&self) -> f64 {
        f64::from(self.door.width * 0.5 + STONE_BESIDE as f32)
    }

    /// Half the width of the landing, and how far it goes out: the stone before the door
    /// and all of a body at the stop.
    fn reach(&self) -> Result<[f64; 2], Fault> {
        let [a, b] = self.wall(self.door.edge);
        let (out, middle) = (self.out(), self.before(0., 0.));
        // The body stays on the landing also when both are rounded.
        let padding = corner_roundoff(&[a, b, self.stop]);
        let mut half = self.stone();
        let mut ahead = STONE_AHEAD;
        for corner in body(self.stop) {
            let from = sub(corner, middle);
            if dot(out, from) < 0. {
                return Err(Fault::NoRoom);
            }
            half = half.max(cross(out, from).abs() + padding);
            ahead = ahead.max(dot(out, from) + padding);
        }
        let along = f64::from(self.door.along);
        if along - half < 0. || along + half > len(sub(b, a)) {
            return Err(Fault::NoRoom);
        }
        Ok([half, ahead])
    }

    pub fn landing(&self, place: Place) -> Result<Landing, Fault> {
        if place.landing < -DOOR_DROP_M {
            return Err(Fault::DoorTravel);
        }
        let [half, ahead] = self.reach()?;
        let corners = [[-half, 0.], [half, 0.], [half, ahead], [-half, ahead]];
        let mut outline = corners.map(|[x, y]| self.before(x, y)).to_vec();
        for ring in &self.facing {
            self.end_at(ring, &mut outline)?;
        }
        Ok(Landing {
            outline,
            world_y: place.landing_y(),
        })
    }

    /// End the landing at the wall of a house across a narrow lane. There is no street to
    /// level inside that house. The stone, the middle of the stop and the edge at the own
    /// wall stay on the landing. A body may reach past it only where the other house already
    /// stands in its way.
    fn end_at(&self, facing: &[Xz], outline: &mut Vec<Xz>) -> Result<(), Fault> {
        // Rounding along a shared line leaves far less, in square metres.
        const CONTACT: f64 = 1e-9;
        let meets = |ring: &[Xz]| area(&clip(facing, ring)).abs() > CONTACT;
        if !meets(&outline[..]) {
            return Ok(());
        }
        let [a, b] = [outline[0], outline[1]];
        let half = (f64::from(self.door.width) * 0.5 + STONE_BESIDE) / len(sub(b, a));
        let stone =
            [0.5 - half, 0.5 + half].map(|t| offset(lerp(a, b, t), self.out(), STONE_AHEAD));
        let keep = [a, b, self.stop, stone[0], stone[1]];
        let sign = -area(facing).signum();
        let rest = edges(facing)
            .filter(|&(p, q)| keep.iter().all(|&k| sign * side(p, q, k) >= 0.))
            .map(|(p, q)| {
                let mut rest = Vec::new();
                cut(&outline[..], p, q, sign, &mut rest);
                rest
            })
            .filter(|rest| convex(rest) && !meets(rest))
            .max_by(|a, b| area(a).abs().total_cmp(&area(b).abs()));
        *outline = rest.ok_or(Fault::Obstructed)?;
        Ok(())
    }

    /// The house at its place in the table.
    pub fn seat(&self, place: Place) -> Result<Seat, Fault> {
        let landing = self.landing(place)?;
        let mut walls = Vec::new();
        for (edge, stretches) in self.walls.iter().enumerate() {
            let [a, b] = self.wall(edge);
            let along = sub(b, a);
            let station = |p: Xz| dot(sub(p, a), along) / len(along);
            let mut stations = Vec::new();
            if edge == self.door.edge {
                let jamb = f64::from(self.door.width) * 0.5;
                let stone = self.stone();
                stations.extend([-jamb, jamb, -stone, stone].map(|x| self.before(x, 0.)));
                stations.extend_from_slice(&landing.outline[..2]);
                stations.sort_by(|&p, &q| station(p).total_cmp(&station(q)));
                stations.dedup();
                let [from, to] = [landing.outline[0], landing.outline[1]].map(station);
                let holds = |&(_, ends): &Stretch| {
                    let [start, end] = ends.map(station);
                    start <= from && to <= end
                };
                if !stretches.iter().any(holds) {
                    return Err(Fault::HiddenDoor);
                }
            }
            for &(boundary, [from, to]) in stretches {
                let within = |&p: &Xz| station(from) < station(p) && station(p) < station(to);
                let mut xz = vec![from];
                xz.extend(stations.iter().copied().filter(within));
                xz.push(to);
                walls.push(WallLine { boundary, xz });
            }
        }
        Ok(Seat { landing, walls })
    }
}
