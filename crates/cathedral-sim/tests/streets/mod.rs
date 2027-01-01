//! The streets that the tests outside the crate walk on.

use cathedral_sim::NavData;

/// The committed streets, before the rooms layer: of the city on level ground, and in
/// `climbing_tests.rs`, where the same files are taken in once more, of the one that climbs.
pub fn streets() -> NavData {
    if env!("CARGO_CRATE_NAME") == "climbing_tests" {
        return NavData::terraced().expect("the committed nav of the terraces loads");
    }
    let json = include_str!("../../../../assets/world/navigation.json");
    let bitset = include_bytes!("../../../../assets/world/navigation.bin");
    NavData::from_parts(json, bitset).expect("the committed nav loads")
}
