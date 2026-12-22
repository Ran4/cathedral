//! The market stalls that have another place in the terraced city than in the level one.

use super::{Profile, View};
use crate::city::plan::Fixture;

#[cfg(test)]
mod tests;

/// The stall that stood right before the great stair up from the Wickmarket is six metres
/// along the wall, off the cobbles. `scripts/terrain/bake_terrace_navigation.py` shuts the
/// same place to feet.
const MOVED: [(&str, [f32; 2]); 1] = [("wick_fixture_07", [-4.5, 227.1])];

/// Put them there. A stall is one thing with its goods and its awning, and nobody in the
/// simulation has a pitch at one.
fn arrange(fixtures: &mut [Fixture]) {
    for (id, place) in MOVED {
        let stall = fixtures.iter_mut().find(|fixture| fixture.id == id);
        stall.unwrap_or_else(|| panic!("no {id}")).position = place;
    }
}

impl View {
    /// The fixtures of the plan as they stand on this ground.
    pub(in crate::city) fn arrange(&self, fixtures: &mut [Fixture]) {
        if self.profile == Profile::City {
            arrange(fixtures);
        }
    }
}
