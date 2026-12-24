//! The houses of the terraced city at their places in the table, and the street that the game
//! builds for them.

use super::{
    city_street::{Lot, Stretch, lots, seats, street_of},
    planning::{Fault, Landing, Seat},
    *,
};
use crate::city::{self, home_doors::tests::NAV, plan::CityPlan};
use cathedral_sim::{
    street_surface::{Pad, StreetSurface, SupportId, Xz},
    terrain::{Profile, Terrain},
};
use std::{collections::BTreeMap, sync::LazyLock};

mod bake;
pub(in crate::city) mod delivered;
mod doors;
mod meets;
mod shapes;
mod table;

static CITY: LazyLock<CityPlan> = LazyLock::new(city::plan::load);
/// Every house with a street door, the gate towers too.
static LOTS: LazyLock<Vec<Lot<'static>>> = LazyLock::new(|| lots(&CITY, &NAV, terraced_ground()));
/// Those that the street is built round.
static HOUSES: LazyLock<Vec<Lot<'static>>> = LazyLock::new(|| {
    let houses = LOTS.iter().filter(|lot| !lot.in_a_gate());
    houses.cloned().collect()
});

fn lot(id: &str) -> &'static Lot<'static> {
    LOTS.iter().find(|lot| lot.building.id == id).unwrap()
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} expected {expected} ± {tolerance}"
    );
}
