//! Where the houses of a city stand. The table of the terraced city is made for its
//! ground and is kept here. A and B get theirs from outside, so that a house there can
//! move without a new build.

use std::{collections::BTreeMap, ops::RangeInclusive};

/// Every building of the plan with its floor, in metres, and the landing outside its
/// street door above that. One without a street door says zero for the landing.
pub const TERRACED: &str = include_str!("houses.tsv");

/// No house stands higher, and no door is farther from its place in the wall. The lowest
/// is the tall door that A has.
pub const FLOORS: RangeInclusive<f32> = 0. ..=32.;
pub const LANDINGS: RangeInclusive<f32> = -0.56..=0.26;
/// Whole steps of 2^-19 m. Up to 32 m each of them is the same number in f32, so a house
/// and its landing meet without a gap.
const STEPS_PER_M: f64 = 524_288.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// How far the whole house is lifted.
    pub floor: f64,
    /// The landing above that.
    pub landing: f64,
}

impl Place {
    pub fn new(floor: f32, landing: f32) -> Self {
        let whole = |y: f32| (f64::from(y) * STEPS_PER_M).round() / STEPS_PER_M;
        Self {
            floor: whole(floor),
            landing: whole(landing),
        }
    }

    pub fn landing_y(self) -> f64 {
        self.floor + self.landing
    }
}

/// One column of a table by the name in its first line. The first column has the house.
pub fn column(text: &str, name: &str, within: RangeInclusive<f32>) -> BTreeMap<String, f32> {
    let mut lines = text
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let names = lines.next().expect("the names of the columns");
    let at = names.iter().position(|&n| n == name);
    let at = at.unwrap_or_else(|| panic!("no column {name} in {names:?}"));
    let mut column = BTreeMap::new();
    for row in lines {
        let line = row.join("\t");
        assert_eq!(row.len(), names.len(), "{line}");
        let value: f32 = row[at].parse().unwrap_or_else(|e| panic!("{line}: {e}"));
        assert!(within.contains(&value), "{line}");
        let again = column.insert(row[0].to_owned(), value);
        assert!(again.is_none(), "{line}");
    }
    column
}

/// The places of the same houses in two columns.
pub fn places(
    floors: &BTreeMap<String, f32>,
    landings: &BTreeMap<String, f32>,
) -> BTreeMap<String, Place> {
    assert!(floors.keys().eq(landings.keys()));
    let landings = landings.values();
    let both = floors.iter().zip(landings);
    both.map(|((id, &floor), &landing)| (id.clone(), Place::new(floor, landing)))
        .collect()
}
