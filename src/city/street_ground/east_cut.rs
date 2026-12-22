//! A trial of steps in the street from the Cut up to the Bell, beside the same
//! street as a slope.
//!
//! Three short flights take most of the climb. They go from house to house, so
//! they need no walls of their own. The street between them falls by two per
//! cent, and before every street door it stays as it is. In the openings
//! between the houses the change fades out behind the walls.
//!
//! The flights share one support, which is a slope through the middle of every
//! tread, like that of `stair`.

use super::stair::{Axis, PAVING_M, StairStone, TREAD_M, Treads, draw_treads};
use super::*;
use bevy::math::Vec2;

/// Two corners of the street. All places here are given as metres from the
/// first towards the second, and metres to the right.
const STREET: Axis = Axis {
    from: [-152.0, -149.6],
    to: [-98.0, -143.0],
};
/// The steepest fall of the street between the flights.
const FALL: f64 = 0.02;
/// The ground has all of the change as far as this to either side, a little
/// inside the walls of the houses. It has none of it `FADE_M` farther out.
const OPEN: Xz = [-4.82, 3.70];
const FADE_M: f64 = 4.4;
/// The flights are cut this far into the houses, which close them.
const INTO: Xz = [-4.95, 3.80];
/// The walls that the stones go in under, and where the street can be asked
/// for its height beside every flight.
const WALLS: Xz = [-4.82, 3.68];
const WITHIN: Xz = [-4.65, 3.50];

#[derive(Clone, Copy)]
pub(super) struct Flight {
    /// The street is the old one before the first of these and beyond the
    /// second.
    reach: Xz,
    first_riser_m: f64,
    steps: usize,
}

impl Flight {
    /// The support reaches half a tread beyond the first and the last riser.
    fn foot(&self) -> f64 {
        self.first_riser_m - TREAD_M * 0.5
    }

    fn head(&self) -> f64 {
        self.first_riser_m + TREAD_M * (self.steps as f64 - 0.5)
    }
}

pub(super) static FLIGHTS: [Flight; 3] = [
    Flight {
        reach: [9.0, 20.7],
        first_riser_m: 16.10,
        steps: 5,
    },
    Flight {
        reach: [23.9, 28.5],
        first_riser_m: 26.04,
        steps: 2,
    },
    Flight {
        reach: [31.7, 46.0],
        first_riser_m: 37.92,
        steps: 6,
    },
];

pub(super) fn holes() -> [(Quad, [EdgeKind; 4]); 3] {
    let open = [
        EdgeKind::Ramp,
        EdgeKind::Drop,
        EdgeKind::Ramp,
        EdgeKind::Drop,
    ];
    FLIGHTS.map(|flight| (STREET.ring([flight.foot(), flight.head()], INTO), open))
}

/// The regional ground with the new street in it. A flight keeps the old
/// ground's fall across the street.
pub(super) fn ground_y(terrain: impl Fn(Xz) -> Option<f64>, p: Xz) -> Option<f64> {
    let y = terrain(p)?;
    let [s, side] = STREET.local(p);
    let beyond = (OPEN[0] - side).max(side - OPEN[1]).max(0.0);
    let share = 1.0 - beyond / FADE_M;
    let near = |flight: &&Flight| flight.reach[0] < s && s < flight.reach[1];
    let Some(flight) = FLIGHTS.iter().find(near).filter(|_| share > 0.0) else {
        return Some(y);
    };
    let ([from, to], foot, head) = (flight.reach, flight.foot(), flight.head());
    let axis = |s: f64| terrain(STREET.at(s, 0.0));
    let (low, high) = (axis(from)?, axis(to)?);
    let fall = FALL.min((high - low) / (to - from));
    // How far the street is moved beside a place on the axis.
    let change = |s: f64| {
        let new = if s <= foot {
            low + fall * (s - from)
        } else {
            high - fall * (to - s)
        };
        Some(new - axis(s)?)
    };
    let new = if s <= foot || s >= head {
        y + change(s)?
    } else {
        let end = |s: f64| Some(terrain(STREET.at(s, side))? + change(s)?);
        let (a, b) = (end(foot)?, end(head)?);
        a + (b - a) * (s - foot) / (head - foot)
    };
    Some(y + share * (new - y))
}

/// The top of the drawn stone after so many steps of a flight, zero for the
/// street below it. The street is only asked beside the flight.
fn tread(street: &dyn Fn(Vec2) -> f32, flight: &Flight, step: usize, side: f64) -> f32 {
    let side = side.clamp(WITHIN[0], WITHIN[1]);
    let y = |s: f64| street(Vec2::from_array(STREET.at(s, side).map(|v| v as f32)));
    let (low, high) = (y(flight.foot() - 0.01), y(flight.head() + 0.01));
    low + (high - low) * step as f32 / flight.steps as f32 + PAVING_M
}

/// All the stone. `street` is the height of the street with the steps in it.
pub(super) fn stair_stone(street: &dyn Fn(Vec2) -> f32) -> StairStone {
    let mut stone = StairStone::default();
    for (i, flight) in FLIGHTS.iter().enumerate() {
        let treads = Treads {
            axis: &STREET,
            first_row: 20 * (i + 1),
            first_riser_m: flight.first_riser_m,
            tread_m: TREAD_M,
            steps: flight.steps,
            walls: [WALLS; 2],
            height: &|step, side| tread(street, flight, step, side),
        };
        draw_treads(&mut stone.steps, &treads);
    }
    stone
}

#[cfg(test)]
mod tests;
