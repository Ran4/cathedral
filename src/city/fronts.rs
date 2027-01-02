//! The fronts that houses carry out over their street: storeys of oak and plaster under gables of
//! their own, with awnings, gates, stalls and beams with loads, and what goes from house to house.
//!
//! [`STREETS`] has the streets. `scripts/tally/fronts.py` makes the form of each from its table in
//! `scripts/tally/streets.py`, and a new street is a new row in both. The house behind a front is
//! that of the plan, but its wall on the street has only the windows that are seen, and it has no
//! storeys of its own that step out. A front goes up and down with its house. What stands on the
//! ground is made for each city, since a street can slope or lie higher than the floors beside it
//! in the one that climbs.
//!
//! No way through the city is another than it was: whatever is lower than 2.6 m lies within a hand
//! of the wall, or it is what the glaziers of Cinder Row have put out, or the workshops within the
//! Stone Gate, or those who live in a lane, or the wood of the smokehouses, or it carries the house of
//! a hoist and stands on the wall of a terrace. That stops a body and stands in nobody's way (`tests.rs`). The workshops of the
//! glaziers are open, and the player can walk in (`works.rs`).
//!
//! `CATHEDRAL_NO_FRONTS=harne_road,the_cut` builds the streets with these files as if they had no
//! row here, and `all` every street, to measure what each of them costs.

#[cfg(test)]
mod tests;
pub(super) mod works;

pub(super) use works::{Lit, add_solids, floors, light_up, prism, stand};

use super::{
    Building, Chamber, CityMaterials, CityPlan, FacadeOpening, MeshData, OPENING_DEPTH,
    OpeningKind, ROOM_DEPTH, add_pane, afar,
    foundations::{FLOORS, TERRACED, column},
    gator::Look,
    pack::{self, Batch, Front, Fronts, Kind},
    stable_hash,
    tally::Stuff,
    terrain_trial::View,
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{ivec2, vec2, vec3},
    prelude::*,
};
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    sync::LazyLock,
};

/// A street whose houses carry fronts: what its meshes are called, its file in `assets/places`,
/// and the list beside that, if it has open workshops, a lantern or things that stand on the ground.
struct Street {
    name: &'static str,
    file: &'static str,
    pack: &'static [u8],
    told: &'static str,
}

static STREETS: [Street; 67] = [
    Street {
        name: "the Cut",
        file: "the_cut",
        pack: include_bytes!("../../assets/places/the_cut.bin"),
        told: "",
    },
    Street {
        name: "the way from the Cut to the Bellstand",
        file: "east_cut_to_bell",
        pack: include_bytes!("../../assets/places/east_cut_to_bell.bin"),
        told: "",
    },
    Street {
        name: "Harne Road",
        file: "harne_road",
        pack: include_bytes!("../../assets/places/harne_road.bin"),
        told: "",
    },
    Street {
        name: "the first street of homes in the east",
        file: "east_residential_1",
        pack: include_bytes!("../../assets/places/east_residential_1.bin"),
        told: "",
    },
    Street {
        name: "Cinder Row",
        file: "cinder_row",
        pack: include_bytes!("../../assets/places/cinder_row.bin"),
        told: include_str!("../../assets/places/cinder_row.tsv"),
    },
    Street {
        name: "the Needle",
        file: "needle",
        pack: include_bytes!("../../assets/places/needle.bin"),
        told: include_str!("../../assets/places/needle.tsv"),
    },
    Street {
        name: "the Cut down to the Shambles",
        file: "cut_to_shambles",
        pack: include_bytes!("../../assets/places/cut_to_shambles.bin"),
        told: include_str!("../../assets/places/cut_to_shambles.tsv"),
    },
    Street {
        name: "Crookneck Lane",
        file: "crookneck",
        pack: include_bytes!("../../assets/places/crookneck.bin"),
        told: "",
    },
    Street {
        name: "the way past the bellfounders",
        file: "bellfounder_spur",
        pack: include_bytes!("../../assets/places/bellfounder_spur.bin"),
        told: "",
    },
    Street {
        name: "the way from Saint Maren's to the Bellstand",
        file: "maren_to_bell",
        pack: include_bytes!("../../assets/places/maren_to_bell.bin"),
        told: "",
    },
    Street {
        name: "the lane behind the bonded warehouse",
        file: "river_west_lane",
        pack: include_bytes!("../../assets/places/river_west_lane.bin"),
        told: include_str!("../../assets/places/river_west_lane.tsv"),
    },
    Street {
        name: "Maren's Slip",
        file: "reed_route",
        pack: include_bytes!("../../assets/places/reed_route.bin"),
        told: include_str!("../../assets/places/reed_route.tsv"),
    },
    Street {
        name: "the street beside the Gradine",
        file: "fabric_south_cross",
        pack: include_bytes!("../../assets/places/fabric_south_cross.bin"),
        told: "",
    },
    Street {
        name: "the Gradine",
        file: "gradine",
        pack: include_bytes!("../../assets/places/gradine.bin"),
        told: "",
    },
    Street {
        name: "the great stair",
        file: "great_stair",
        pack: include_bytes!("../../assets/places/great_stair.bin"),
        told: "",
    },
    Street {
        name: "the upper end of Fabric Way",
        file: "fabric_way_upper",
        pack: include_bytes!("../../assets/places/fabric_way_upper.bin"),
        told: "",
    },
    Street {
        name: "the way in from the Wool Gate",
        file: "west_approach",
        pack: include_bytes!("../../assets/places/west_approach.bin"),
        told: "",
    },
    Street {
        name: "the way in from the Stone Gate",
        file: "fabric_way",
        pack: include_bytes!("../../assets/places/fabric_way.bin"),
        told: include_str!("../../assets/places/fabric_way.tsv"),
    },
    Street {
        name: "the last stretch towards the Bellstand",
        file: "bell_approach",
        pack: include_bytes!("../../assets/places/bell_approach.bin"),
        told: "",
    },
    Street {
        name: "the Cut at the Chain Bridge",
        file: "cut_to_chain_bridge",
        pack: include_bytes!("../../assets/places/cut_to_chain_bridge.bin"),
        told: "",
    },
    Street {
        name: "the Cut at the Old Sluice",
        file: "cut_to_old_sluice",
        pack: include_bytes!("../../assets/places/cut_to_old_sluice.bin"),
        told: "",
    },
    Street {
        name: "the street behind the workshops of the Stone Gate",
        file: "north_cross_2",
        pack: include_bytes!("../../assets/places/north_cross_2.bin"),
        told: "",
    },
    Street {
        name: "the houses across from the smokehouses",
        file: "cut_by_the_green",
        pack: include_bytes!("../../assets/places/cut_by_the_green.bin"),
        told: "",
    },
    Street {
        name: "the way to the Ilvane Chapel",
        file: "way_to_ilvane",
        pack: include_bytes!("../../assets/places/way_to_ilvane.bin"),
        told: "",
    },
    Street {
        name: "the yard behind the bonded warehouse",
        file: "bonded_yard",
        pack: include_bytes!("../../assets/places/bonded_yard.bin"),
        told: include_str!("../../assets/places/bonded_yard.tsv"),
    },
    Street {
        name: "River Cartway",
        file: "river_cartway",
        pack: include_bytes!("../../assets/places/river_cartway.bin"),
        told: include_str!("../../assets/places/river_cartway.tsv"),
    },
    Street {
        name: "the houses about the open plots inside the western wall",
        file: "west_field",
        pack: include_bytes!("../../assets/places/west_field.bin"),
        told: "",
    },
    Street {
        name: "the way from the Cut to the Wickmarket",
        file: "cinder_west_cross",
        pack: include_bytes!("../../assets/places/cinder_west_cross.bin"),
        told: "",
    },
    Street {
        name: "the way from the small church to the eastern wall",
        file: "east_wall_road",
        pack: include_bytes!("../../assets/places/east_wall_road.bin"),
        told: "",
    },
    Street {
        name: "the house across from the masons by the wall",
        file: "across_masons",
        pack: include_bytes!("../../assets/places/across_masons.bin"),
        told: "",
    },
    Street {
        name: "the houses across from the wheelwrights, the kiln and the muster",
        file: "across_kiln",
        pack: include_bytes!("../../assets/places/across_kiln.bin"),
        told: "",
    },
    Street {
        name: "the house across from the bell founders' moulds",
        file: "across_moulds",
        pack: include_bytes!("../../assets/places/across_moulds.bin"),
        told: "",
    },
    Street {
        name: "the houses across from the leases and the river gates",
        file: "across_river_gates",
        pack: include_bytes!("../../assets/places/across_river_gates.bin"),
        told: "",
    },
    Street {
        name: "the houses across from the loads and the barrow",
        file: "across_loads",
        pack: include_bytes!("../../assets/places/across_loads.bin"),
        told: "",
    },
    Street {
        name: "the houses across from the sacks and the leases",
        file: "across_sacks",
        pack: include_bytes!("../../assets/places/across_sacks.bin"),
        told: "",
    },
    Street {
        name: "the house across from the bark mill",
        file: "across_bark",
        pack: include_bytes!("../../assets/places/across_bark.bin"),
        told: "",
    },
    Street {
        name: "the way from the western wall to the Wickmarket",
        file: "wick_north",
        pack: include_bytes!("../../assets/places/wick_north.bin"),
        told: "",
    },
    Street {
        name: "the way south from the Wickmarket",
        file: "west_residential_1",
        pack: include_bytes!("../../assets/places/west_residential_1.bin"),
        told: "",
    },
    Street {
        name: "the lofts of the draper within the western wall",
        file: "west_residential_2",
        pack: include_bytes!("../../assets/places/west_residential_2.bin"),
        told: "",
    },
    Street {
        name: "the way from the wall by the tanners to the Bellstand",
        file: "reed_cross",
        pack: include_bytes!("../../assets/places/reed_cross.bin"),
        told: "",
    },
    Street {
        name: "the lane along the inside of the western wall",
        file: "river_east_lane",
        pack: include_bytes!("../../assets/places/river_east_lane.bin"),
        told: "",
    },
    Street {
        name: "Eelback Alley",
        file: "eelback",
        pack: include_bytes!("../../assets/places/eelback.bin"),
        told: "",
    },
    Street {
        name: "the row across from the church of the River Ward",
        file: "cut_south_mid",
        pack: include_bytes!("../../assets/places/cut_south_mid.bin"),
        told: "",
    },
    Street {
        name: "the way from the Tallage to the River Ward",
        file: "river_ward_cross",
        pack: include_bytes!("../../assets/places/river_ward_cross.bin"),
        told: "",
    },
    Street {
        name: "the way behind the west side of the Cut",
        file: "cut_south_west",
        pack: include_bytes!("../../assets/places/cut_south_west.bin"),
        told: "",
    },
    Street {
        name: "the way from Fabric Way to the Cut",
        file: "west_cut_link",
        pack: include_bytes!("../../assets/places/west_cut_link.bin"),
        told: "",
    },
    Street {
        name: "the way from Fabric Way round to the houses of the hosier and the capper",
        file: "north_east_arc",
        pack: include_bytes!("../../assets/places/north_east_arc.bin"),
        told: "",
    },
    Street {
        name: "the upper end of that way, to the Bellstand",
        file: "north_arc_upper",
        pack: include_bytes!("../../assets/places/north_arc_upper.bin"),
        told: "",
    },
    Street {
        name: "the ring street inside the wall in the east",
        file: "north_inner_wall",
        pack: include_bytes!("../../assets/places/north_inner_wall.bin"),
        told: "",
    },
    Street {
        name: "the lower half of the ring street in the east",
        file: "north_ring_lower",
        pack: include_bytes!("../../assets/places/north_ring_lower.bin"),
        told: "",
    },
    Street {
        name: "the ring street inside the wall in the north",
        file: "east_inner_wall",
        pack: include_bytes!("../../assets/places/east_inner_wall.bin"),
        told: "",
    },
    Street {
        name: "the western half of the ring street in the north",
        file: "east_ring_lower",
        pack: include_bytes!("../../assets/places/east_ring_lower.bin"),
        told: "",
    },
    Street {
        name: "the lane along the south side of the cathedral",
        file: "south_service",
        pack: include_bytes!("../../assets/places/south_service.bin"),
        told: "",
    },
    Street {
        name: "the lane below the south side, towards the Gradine",
        file: "south_service_low",
        pack: include_bytes!("../../assets/places/south_service_low.bin"),
        told: "",
    },
    Street {
        name: "the lane along the north side of the cathedral",
        file: "north_service",
        pack: include_bytes!("../../assets/places/north_service.bin"),
        told: "",
    },
    Street {
        name: "the lane from the Tallage's weigh-house up to the cathedral",
        file: "weigh_north_lane",
        pack: include_bytes!("../../assets/places/weigh_north_lane.bin"),
        told: "",
    },
    Street {
        name: "the way from the Tallage to the Gradine",
        file: "tallage_to_gradine",
        pack: include_bytes!("../../assets/places/tallage_to_gradine.bin"),
        told: "",
    },
    Street {
        name: "the lower end of the Needle",
        file: "needle_foot",
        pack: include_bytes!("../../assets/places/needle_foot.bin"),
        told: "",
    },
    Street {
        name: "the lane behind the choir",
        file: "apse_lane",
        pack: include_bytes!("../../assets/places/apse_lane.bin"),
        told: "",
    },
    Street {
        name: "the way down from the small church to the eastern wall",
        file: "east_residential_2",
        pack: include_bytes!("../../assets/places/east_residential_2.bin"),
        told: "",
    },
    Street {
        name: "the upper end of the road along the eastern wall",
        file: "east_wall_upper",
        pack: include_bytes!("../../assets/places/east_wall_upper.bin"),
        told: "",
    },
    Street {
        name: "the lower end of that road",
        file: "east_wall_lower",
        pack: include_bytes!("../../assets/places/east_wall_lower.bin"),
        told: "",
    },
    // The last smooth walls between the quarters (`features/implemented/vertikalitet/M17_sex_grander.md`).
    Street {
        name: "the lane from Maren's Slip past the sexton to the northern wall",
        file: "maren_north_lane",
        pack: include_bytes!("../../assets/places/maren_north_lane.bin"),
        told: "",
    },
    Street {
        name: "the way from the western wall past the Seven Lofts",
        file: "loft_lane",
        pack: include_bytes!("../../assets/places/loft_lane.bin"),
        told: "",
    },
    Street {
        name: "the way up from Fabric Way to the Seven Lofts",
        file: "stone_west_spur",
        pack: include_bytes!("../../assets/places/stone_west_spur.bin"),
        told: "",
    },
    Street {
        name: "the lane from the Old Sluice down to the wall",
        file: "sluice_lane",
        pack: include_bytes!("../../assets/places/sluice_lane.bin"),
        told: "",
    },
    Street {
        name: "the lane behind the Shambles",
        file: "shambles_lane",
        pack: include_bytes!("../../assets/places/shambles_lane.bin"),
        told: "",
    },
];

/// What people have before houses that are no fronts: the city builds the house as ever, with its
/// own windows and in its own colour, and this is set before it. The file is like that of a street.
static YARDS: [Street; 38] = [
    Street {
        name: "the yards within the Wool Gate",
        file: "wool_yards",
        pack: include_bytes!("../../assets/places/wool_yards.bin"),
        told: include_str!("../../assets/places/wool_yards.tsv"),
    },
    Street {
        name: "the shed of the warden of the masons and the house beside it",
        file: "north_cross_yards",
        pack: include_bytes!("../../assets/places/north_cross_yards.bin"),
        told: "",
    },
    Street {
        name: "the store of the smokehouses and the loft of the bencher",
        file: "green_stores",
        pack: include_bytes!("../../assets/places/green_stores.bin"),
        told: include_str!("../../assets/places/green_stores.tsv"),
    },
    Street {
        name: "the gallery of the wick-priest",
        file: "ilvane_nursery",
        pack: include_bytes!("../../assets/places/ilvane_nursery.bin"),
        told: "",
    },
    Street {
        name: "the close of the small church in the north east",
        file: "parish_close",
        pack: include_bytes!("../../assets/places/parish_close.bin"),
        told: include_str!("../../assets/places/parish_close.tsv"),
    },
    Street {
        name: "the wall under the Dawn Bearer",
        file: "dawn_bearer_wall",
        pack: include_bytes!("../../assets/places/dawn_bearer_wall.bin"),
        told: "",
    },
    // Along the foot of the wall of the city, in the north and the east
    // (`features/implemented/vertikalitet/M15_vid_murens_fot.md`).
    Street {
        name: "the masons of the wall and their timber, south of the Stone Gate",
        file: "wall_masons",
        pack: include_bytes!("../../assets/places/wall_masons.bin"),
        told: include_str!("../../assets/places/wall_masons.tsv"),
    },
    Street {
        name: "the stair and the garden north of the Stone Gate",
        file: "wall_stone_gate",
        pack: include_bytes!("../../assets/places/wall_stone_gate.bin"),
        told: include_str!("../../assets/places/wall_stone_gate.tsv"),
    },
    Street {
        name: "the wheels of the cartwright by the wall",
        file: "wall_wheels",
        pack: include_bytes!("../../assets/places/wall_wheels.bin"),
        told: include_str!("../../assets/places/wall_wheels.tsv"),
    },
    Street {
        name: "the kiln of the potters by the wall",
        file: "wall_kiln",
        pack: include_bytes!("../../assets/places/wall_kiln.bin"),
        told: include_str!("../../assets/places/wall_kiln.tsv"),
    },
    Street {
        name: "the muster by the wall",
        file: "wall_muster",
        pack: include_bytes!("../../assets/places/wall_muster.bin"),
        told: include_str!("../../assets/places/wall_muster.tsv"),
    },
    Street {
        name: "the stair with a place to sleep under it",
        file: "wall_sleeper",
        pack: include_bytes!("../../assets/places/wall_sleeper.bin"),
        told: include_str!("../../assets/places/wall_sleeper.tsv"),
    },
    Street {
        name: "the hooks and ladders in the north east",
        file: "wall_fire",
        pack: include_bytes!("../../assets/places/wall_fire.bin"),
        told: include_str!("../../assets/places/wall_fire.tsv"),
    },
    Street {
        name: "the broken moulds of the bell founders",
        file: "wall_moulds",
        pack: include_bytes!("../../assets/places/wall_moulds.bin"),
        told: include_str!("../../assets/places/wall_moulds.tsv"),
    },
    Street {
        name: "the yard of the rakers, and the byre",
        file: "wall_rakers",
        pack: include_bytes!("../../assets/places/wall_rakers.bin"),
        told: include_str!("../../assets/places/wall_rakers.tsv"),
    },
    Street {
        name: "the brushwood of the bakers by the Harne Gate",
        file: "wall_bakers",
        pack: include_bytes!("../../assets/places/wall_bakers.bin"),
        told: include_str!("../../assets/places/wall_bakers.tsv"),
    },
    Street {
        name: "the two upper leases by the wall, and the sty",
        file: "wall_leases",
        pack: include_bytes!("../../assets/places/wall_leases.bin"),
        told: include_str!("../../assets/places/wall_leases.tsv"),
    },
    Street {
        name: "the two lower leases by the wall",
        file: "wall_low_leases",
        pack: include_bytes!("../../assets/places/wall_low_leases.bin"),
        told: include_str!("../../assets/places/wall_low_leases.tsv"),
    },
    Street {
        name: "the old gates of the river",
        file: "wall_river_gates",
        pack: include_bytes!("../../assets/places/wall_river_gates.bin"),
        told: include_str!("../../assets/places/wall_river_gates.tsv"),
    },
    // And in the south, the west and the north-west corner
    // (`features/implemented/vertikalitet/M15B_murens_fot_soder.md`).
    Street {
        name: "the shed of casks and the wood by the Reed Postern",
        file: "wall_reed",
        pack: include_bytes!("../../assets/places/wall_reed.bin"),
        told: include_str!("../../assets/places/wall_reed.tsv"),
    },
    Street {
        name: "the boat on legs, keel up",
        file: "wall_boat",
        pack: include_bytes!("../../assets/places/wall_boat.bin"),
        told: include_str!("../../assets/places/wall_boat.tsv"),
    },
    Street {
        name: "the mill for bark and the ricks",
        file: "wall_bark",
        pack: include_bytes!("../../assets/places/wall_bark.bin"),
        told: include_str!("../../assets/places/wall_bark.tsv"),
    },
    Street {
        name: "the stair of the watch in the south",
        file: "wall_watch",
        pack: include_bytes!("../../assets/places/wall_watch.bin"),
        told: include_str!("../../assets/places/wall_watch.tsv"),
    },
    Street {
        name: "the first Stone House, within the River Gate",
        file: "wall_river",
        pack: include_bytes!("../../assets/places/wall_river.bin"),
        told: include_str!("../../assets/places/wall_river.tsv"),
    },
    Street {
        name: "the bays for loads that wait, within the River Gate",
        file: "wall_loads",
        pack: include_bytes!("../../assets/places/wall_loads.bin"),
        told: include_str!("../../assets/places/wall_loads.tsv"),
    },
    Street {
        name: "the house of the barrow",
        file: "wall_barrow",
        pack: include_bytes!("../../assets/places/wall_barrow.bin"),
        told: include_str!("../../assets/places/wall_barrow.tsv"),
    },
    Street {
        name: "the boards, the poles and the yarn on lines behind the river ward",
        file: "wall_yarn",
        pack: include_bytes!("../../assets/places/wall_yarn.bin"),
        told: include_str!("../../assets/places/wall_yarn.tsv"),
    },
    Street {
        name: "the brushwood and the shed of hay behind the river ward",
        file: "wall_byre",
        pack: include_bytes!("../../assets/places/wall_byre.bin"),
        told: include_str!("../../assets/places/wall_byre.tsv"),
    },
    Street {
        name: "the wood within pales in the south-west corner",
        file: "wall_corner",
        pack: include_bytes!("../../assets/places/wall_corner.bin"),
        told: include_str!("../../assets/places/wall_corner.tsv"),
    },
    Street {
        name: "the empty shed and the shed of tools in the west",
        file: "wall_west",
        pack: include_bytes!("../../assets/places/wall_west.bin"),
        told: include_str!("../../assets/places/wall_west.tsv"),
    },
    Street {
        name: "the pier and the boards in the west",
        file: "wall_mended",
        pack: include_bytes!("../../assets/places/wall_mended.bin"),
        told: include_str!("../../assets/places/wall_mended.tsv"),
    },
    Street {
        name: "the wood and the washing by the narrow place in the west",
        file: "wall_alley",
        pack: include_bytes!("../../assets/places/wall_alley.bin"),
        told: include_str!("../../assets/places/wall_alley.tsv"),
    },
    Street {
        name: "the brushwood and the casks by the shared oven",
        file: "wall_ovens",
        pack: include_bytes!("../../assets/places/wall_ovens.bin"),
        told: include_str!("../../assets/places/wall_ovens.tsv"),
    },
    Street {
        name: "the pack saddles within the Wool Gate",
        file: "wall_saddles",
        pack: include_bytes!("../../assets/places/wall_saddles.bin"),
        told: include_str!("../../assets/places/wall_saddles.tsv"),
    },
    Street {
        name: "the shores between the wall and two houses",
        file: "wall_shores",
        pack: include_bytes!("../../assets/places/wall_shores.bin"),
        told: include_str!("../../assets/places/wall_shores.tsv"),
    },
    Street {
        name: "the stair of the watch in the north-west",
        file: "wall_stair",
        pack: include_bytes!("../../assets/places/wall_stair.bin"),
        told: include_str!("../../assets/places/wall_stair.tsv"),
    },
    Street {
        name: "the leases of the tutor, the binder and the accountant",
        file: "wall_slips",
        pack: include_bytes!("../../assets/places/wall_slips.bin"),
        told: include_str!("../../assets/places/wall_slips.tsv"),
    },
    Street {
        name: "the sacks of the Seven Lofts and the leases beside them",
        file: "wall_sacks",
        pack: include_bytes!("../../assets/places/wall_sacks.bin"),
        told: include_str!("../../assets/places/wall_sacks.tsv"),
    },
];

/// Leaves out the fronts of the streets that it names.
const LEVER: &str = "CATHEDRAL_NO_FRONTS";

/// The bits of the two cities in `Front::cities`.
const LEVEL: u32 = 1;
const TERRACES: u32 = 2;
/// The windows of a house above this are behind its front.
const UPSTAIRS_M: f32 = 3.2;
/// The sill and the shutters of a window reach this far beside it.
const BESIDE_M: f32 = 0.15;
/// The timbers of a wall begin a hair over this. Where a front has a wall of its own below as well,
/// that of the house has a hole from here up.
const BARE_M: f32 = 2.9;
/// The course of stone under the plaster ends this far inside what a gate or a stall covers of the
/// wall, so that their frames hide its ends.
const COURSE_IN_M: f32 = 0.25;
/// So much of the wall a great gate and one of the others cover, from the ground up. A stall covers
/// less.
const GREAT_GATE_M: f32 = 3.7;
const GATE_M: f32 = 3.0;
/// The picture of these tiles is lighter than that of the roofs of the city. Times this and the
/// colour of the roof behind, one goes on from the other.
const TILES: [f32; 3] = [0.361, 0.382, 0.343];
/// Their signs would hang in the joists of the front.
const SIGNLESS: [&str; 1] = ["omb_f0010"];
/// The roofs are looked up in squares of this side.
const SQUARE_M: f32 = 8.0;
/// Small things are gone where the haze has them.
const FAR_M: Range<f32> = 190.0..220.0;
/// What stands at the foot of the wall of the city is gone from here on. A shed of three metres is five points high
/// there, on a screen of 1080.
const WALL_GONE_M: f32 = 450.0;
const BY_THE_WALL: &str = "wall_";
/// The meshes of a stretch count from this high over the floors of its houses.
const HALFWAY_M: f32 = 5.0;
/// The brow of a gable and its tiles go this far out over its wall (`scripts/tally/fronts.py`).
const BROW_M: f32 = 0.5;

/// What one asks about while the houses are built.
#[derive(Default)]
struct Known {
    streets: Vec<&'static Street>,
    yards: Vec<&'static Street>,
    /// What is in the yards, without the meshes.
    yard_pieces: Vec<Front>,
    /// The fronts without their meshes, by their houses.
    houses: HashMap<&'static str, Vec<Front>>,
    /// The houses on each side of each street, in the order they stand in there.
    rows: Vec<Vec<Home>>,
}

/// A house in one of the rows along a street, by the wall that it has there. The house between
/// Cinder Row and the Needle has one on each, and so have the three between the bonded yard and the
/// lane. Those by the Gradine have up to three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Home {
    pub house: &'static str,
    pub edge: usize,
    /// How many gables its front has. From the street each of them looks like a house.
    pub gables: usize,
}

static KNOWN: LazyLock<Known> = LazyLock::new(|| {
    let left_out = std::env::var(LEVER).unwrap_or_default();
    if !left_out.is_empty() {
        info!("[fronts] {LEVER}: no fronts along {left_out}");
    }
    Known::without(&left_out)
});

impl Known {
    /// All the streets but those with these files.
    fn without(left_out: &str) -> Self {
        let left_out: Vec<_> = left_out.split(',').map(str::trim).collect();
        let left_out: Vec<_> = left_out
            .into_iter()
            .filter(|name| !name.is_empty())
            .collect();
        for name in &left_out {
            let mut all = STREETS.iter().chain(&YARDS);
            let known = *name == "all" || all.any(|street| street.file == *name);
            assert!(known, "{LEVER}: no street has the file {name}");
        }
        let built = |street: &&Street| {
            let mut names = left_out.iter();
            !names.any(|name| [street.file, "all"].contains(name))
        };
        let mut known = Self {
            streets: STREETS.iter().filter(built).collect(),
            yards: YARDS.iter().filter(built).collect(),
            ..default()
        };
        for yard in &known.yards {
            let pieces = pack::pieces(yard.pack, yard.name).fronts;
            known.yard_pieces.extend(pieces);
        }
        for street in &known.streets {
            let mut sides = [Vec::<Home>::new(), Vec::new()];
            let mut first = None;
            for front in pack::pieces(street.pack, street.name).fronts {
                // By the Gradine some walls stand square to the others. They are with the first ones.
                let side = usize::from(first.get_or_insert(front.out).dot(front.out) < -0.3);
                let row = &mut sides[side];
                let mine = |home: &Home| home.house == front.house && home.edge == front.edge;
                let at = row.iter().position(mine);
                let at = at.unwrap_or_else(|| {
                    row.push(Home {
                        house: front.house,
                        edge: front.edge,
                        gables: 0,
                    });
                    row.len() - 1
                });
                if front.kind == Kind::House {
                    row[at].gables += front.tents.len();
                }
                known.houses.entry(front.house).or_default().push(front);
            }
            known.rows.extend(sides);
        }
        known
    }

    /// The streets and the yards.
    fn all(&self) -> impl Iterator<Item = &'static Street> {
        self.streets.iter().chain(&self.yards).copied()
    }
}

impl Front {
    /// Which way `along` goes, with the street before one: `out` a quarter of a turn on.
    fn on(&self) -> Vec2 {
        vec2(-self.out.y, self.out.x)
    }

    /// A place on the map from how far along the wall it is and how far out.
    fn place(&self, along: f32, out: f32) -> Vec2 {
        self.middle + self.on() * along + self.out * out
    }

    /// The other way round.
    fn along_and_out(&self, at: Vec2) -> [f32; 2] {
        let from = at - self.middle;
        [from.dot(self.on()), from.dot(self.out)]
    }

    /// The openings of the workshops in the wall: the middle along it, the floor, the breadth and
    /// the height.
    fn workshops(&self) -> impl Iterator<Item = [f32; 4]> {
        let rooms = self.panes.iter().filter(|pane| pane[5] < 0.0);
        rooms.map(|&[along, foot, width, height, _, _]| [along, foot, width, height])
    }

    /// The windows, with what each of them has in the file as its number there.
    fn windows(&self) -> impl Iterator<Item = (usize, &[f32; 6])> {
        let panes = self.panes.iter().enumerate();
        panes.filter(|(_, pane)| pane[5] >= 0.0)
    }
}

/// The pieces of one house.
fn of(id: &str) -> &'static [Front] {
    KNOWN.houses.get(id).map_or(&[], Vec::as_slice)
}

/// The city that is built. A house with a front is lifted in the one that climbs.
fn city(house: &str, trial: Option<&View>) -> u32 {
    match trial {
        Some(view) if view.town_lift(house) > 0.0 => TERRACES,
        _ => LEVEL,
    }
}

/// Has the house a front?
pub(super) fn fronted(id: &str) -> bool {
    !of(id).is_empty()
}

/// Is this a wall of a house that a front hangs on?
pub(super) fn on_street(building: &Building, edge: usize) -> bool {
    of(&building.id).iter().any(|front| front.edge == edge)
}

/// The wall with a front that a window here is in, where it looks out over the street.
pub(super) fn over_the_street(id: &str, at: Vec2) -> Option<usize> {
    let mut fronts = of(id).iter();
    let front = fronts.find(|front| front.along_and_out(at)[1] > -0.3)?;
    Some(front.edge)
}

/// The houses with a front, in the order they stand in on each side of each street.
pub(super) fn rows() -> &'static [Vec<Home>] {
    &KNOWN.rows
}

/// How far out over the street the front of a house comes between two heights over its floor, at
/// a place by its wall. What the city makes fast to the wall there has to begin outside it.
pub(super) fn depth(id: &str, at: Vec2, [low, high]: [f32; 2]) -> f32 {
    /// Ropes are made fast this far inside the wall.
    const INSIDE_M: f32 = 2.5;
    let mut depth = 0.0_f32;
    let fronts = || of(id).iter().filter(|front| front.kind == Kind::House);
    // A house by the Gradine has fronts on walls that meet. It is the wall that the place is nearest to.
    let nearest = fronts().map(|front| front.along_and_out(at)[1]);
    let nearest = nearest.fold(f32::MIN, f32::max);
    for front in fronts() {
        let [along, out] = front.along_and_out(at);
        if out < -INSIDE_M || out < nearest {
            continue;
        }
        let mut eave = 0.0_f32;
        for &[from, to, foot, head, far] in &front.storeys {
            eave = eave.max(head);
            if (from..=to).contains(&along) && foot < high && low < head {
                depth = depth.max(far);
            }
        }
        if front.storeys.is_empty() {
            // A house with one storey carries out its gable alone, from the foot of its roof.
            let tents = front.tents.iter();
            let feet = tents.map(|&[from, to, ridge, _, _, high, slope]| {
                high - slope * (to - ridge).max(ridge - from)
            });
            eave = feet.fold(f32::MAX, f32::min);
        }
        for &[from, to, _, _, far, _, _] in &front.tents {
            if (from..=to).contains(&along) && high > eave {
                depth = depth.max(far - BROW_M);
            }
        }
    }
    depth
}

/// Are the walls of the covered way between these houses among the fronts?
pub(super) fn walls_the_way(homes: [&str; 2]) -> bool {
    let mut ways = homes.into_iter().flat_map(of);
    ways.any(|front| {
        front.kind == Kind::Way && homes.contains(&front.house) && homes.contains(&front.other)
    })
}

/// Would the sign of the house hang in its front?
pub(super) fn hides_the_sign(building: &Building) -> bool {
    SIGNLESS.contains(&building.id.as_str()) && fronted(&building.id)
}

/// The corners of the walls of the covered ways in a city, by the houses at their ends.
#[cfg(test)]
pub(super) fn ways(trial: Option<&View>) -> Vec<([&'static str; 2], Vec<Vec3>)> {
    let mut ways = Vec::new();
    for street in &STREETS {
        let Fronts { middle, fronts, .. } = pack::fronts(street.pack, street.name);
        for front in fronts.iter().filter(|front| front.kind == Kind::Way) {
            if front.cities & city(front.house, trial) == 0 {
                continue;
            }
            let lift = trial.map_or(0.0, |view| view.town_lift(front.house));
            let meshes = front.batches.iter().chain(&front.simple);
            let corners = meshes.flat_map(|batch| &batch.mesh.positions);
            let corners = corners.map(|&[x, y, z]| vec3(middle.x + x, y + lift, middle.y + z));
            ways.push(([front.house, front.other], corners.collect()));
        }
    }
    ways
}

/// A wall of a house that fronts hang on: which it is, its first corner, the way along it, and the
/// pieces on it.
struct Wall {
    edge: usize,
    corner: Vec2,
    on: Vec2,
    fronts: Vec<&'static Front>,
}

impl Wall {
    /// How far a place on the map is along the wall.
    fn along(&self, at: Vec2) -> f32 {
        (at - self.corner).dot(self.on)
    }

    /// Does the front have a wall of its own under its storeys? It has where there are workshops,
    /// and in a lane.
    fn has_its_own(&self) -> bool {
        self.fronts.iter().any(|front| {
            front.workshops().next().is_some()
                || front.kind == Kind::Stand && !front.covered.is_empty()
        })
    }
}

fn walls(building: &Building) -> Vec<Wall> {
    let ring = &building.polygon;
    let mut walls: Vec<Wall> = Vec::new();
    for front in of(&building.id) {
        if let Some(wall) = walls.iter_mut().find(|wall| wall.edge == front.edge) {
            wall.fronts.push(front);
            continue;
        }
        let [corner, next] = [0, 1].map(|k| Vec2::from_array(ring[(front.edge + k) % ring.len()]));
        walls.push(Wall {
            edge: front.edge,
            corner,
            on: (next - corner).normalize(),
            fronts: vec![front],
        });
    }
    walls
}

/// What the course of stone under the plaster of a house does not cross: its openings, and the gates
/// and the stalls before its wall.
pub(super) fn stops(
    building: &Building,
    openings: &[Vec<FacadeOpening>],
    trial: Option<&View>,
) -> Vec<Vec<FacadeOpening>> {
    let mut stops = openings.to_vec();
    let city = city(&building.id, trial);
    for wall in &walls(building) {
        let fronts = wall.fronts.iter();
        for front in fronts.filter(|front| front.cities & city != 0) {
            for &[from, to, low, high] in &front.covered {
                stops[wall.edge].push(FacadeOpening {
                    along: wall.along(front.place((from + to) * 0.5, 0.0)),
                    center_y: (low + high) * 0.5,
                    width: to - from - 2.0 * COURSE_IN_M,
                    height: high - low,
                    hash: 0,
                    kind: OpeningKind::Door,
                });
            }
        }
    }
    stops
}

/// The openings of a house with the arches of its workshops cut out of its walls and its base. A
/// cut has no frame, no leaf and no glass.
pub(super) fn cut(
    building: &Building,
    openings: &[Vec<FacadeOpening>],
    trial: Option<&View>,
) -> Option<Vec<Vec<FacadeOpening>>> {
    let city = city(&building.id, trial);
    let mut cut = None;
    for wall in &walls(building) {
        let fronts = wall.fronts.iter();
        for front in fronts.filter(|front| front.cities & city != 0) {
            for [along, foot, width, height] in front.workshops() {
                let cut = cut.get_or_insert_with(|| openings.to_vec());
                cut[wall.edge].push(FacadeOpening {
                    along: wall.along(front.place(along, 0.0)),
                    center_y: foot + height * 0.5,
                    width,
                    height,
                    hash: 0,
                    kind: OpeningKind::Door,
                });
            }
        }
    }
    cut
}

/// The stones round a gate before the wall of a house. Over `foot` they are half an ellipse.
pub(super) struct Gate {
    /// The wall, and how far along it the middle of the gate is.
    pub edge: usize,
    along: f32,
    half: f32,
    /// Over the floor of the house.
    foot: f32,
    rise: f32,
}

impl Gate {
    /// One of timber, from post to post, whose head is level.
    pub(super) fn square(edge: usize, [from, to]: [f32; 2], head: f32) -> Self {
        Self {
            edge,
            along: (from + to) * 0.5,
            half: (to - from) * 0.5,
            foot: head,
            rise: 0.001,
        }
    }

    /// How high the stones reach at a place along the wall, if they reach it.
    pub(super) fn top(&self, along: f32) -> Option<f32> {
        let x = (along - self.along) / self.half;
        (x.abs() < 1.0).then(|| self.foot + self.rise * (1.0 - x * x).sqrt())
    }

    /// From where to where along the wall there are stones at a height, if there are any.
    pub(super) fn sides(&self, y: f32) -> Option<[f32; 2]> {
        let y = ((y - self.foot) / self.rise).max(0.0);
        let half = self.half * (1.0 - y * y).max(0.0).sqrt();
        (y < 1.0).then_some([self.along - half, self.along + half])
    }
}

/// The gates of stone before the wall of a house. A high one reaches up among the timbers.
pub(super) fn gates(building: &Building, trial: Option<&View>) -> Vec<Gate> {
    let city = city(&building.id, trial);
    let mut gates = Vec::new();
    for wall in &walls(building) {
        let fronts = wall.fronts.iter();
        for front in fronts.filter(|front| front.cities & city != 0) {
            for &[from, to, low, high] in &front.covered {
                // What a gate covers of the wall tells its size (`below` in
                // `scripts/tally/fronts.py`): half the breadth of the way through, how high
                // its arch begins and how much it rises.
                let near = |of: f32| (high - low - of).abs() < 0.01;
                let [half, foot, rise] = if near(GREAT_GATE_M) {
                    [1.42, 1.85, 1.35]
                } else if near(GATE_M) {
                    let half = (to - from) * 0.5 - 0.35;
                    [half, 1.62, half * 0.92]
                } else {
                    continue;
                };
                let stones = 0.29 * half / 1.05;
                gates.push(Gate {
                    edge: wall.edge,
                    along: wall.along(front.place((from + to) * 0.5, 0.0)),
                    half: half + stones,
                    foot: low - 0.04 + foot,
                    rise: rise + stones,
                });
            }
        }
    }
    gates
}

/// The openings of a house, and the hole in its wall that the storeys of its front fill from side
/// to side. Only the wall and its timbers are built from this: a hole has no frame and no glass.
pub(super) fn open(
    building: &Building,
    openings: &[Vec<FacadeOpening>],
) -> Vec<Vec<FacadeOpening>> {
    /// The plaster on the ends of a front lies a little less than this inside them.
    const INSET_M: f32 = 0.06;
    let mut open = openings.to_vec();
    for wall in &walls(building) {
        // From and to along the wall and over the floor, for each storey.
        let storeys = wall.fronts.iter().flat_map(|front| {
            let ends =
                move |from: f32, to: f32| [from, to].map(|u| wall.along(front.place(u, 0.0)));
            front.storeys.iter().map(move |&[from, to, foot, head, _]| {
                let [a, b] = ends(from, to);
                [a.min(b), a.max(b), foot, head]
            })
        });
        let storeys: Vec<[f32; 4]> = storeys.collect();
        let bound = |k: usize, pick: fn(f32, f32) -> f32| storeys.iter().map(|s| s[k]).reduce(pick);
        // Each half of a broad house has storeys of its own, and the lowest of each begins here.
        let foot = |of: &[f32; 4]| {
            let half = storeys.iter().filter(|storey| storey[0] == of[0]);
            half.map(|storey| storey[2]).fold(f32::MAX, f32::min)
        };
        let foot = storeys.iter().map(foot).reduce(f32::max);
        let foot = foot.map(|foot| if wall.has_its_own() { BARE_M } else { foot });
        if let (Some(from), Some(to), Some(foot), Some(head)) = (
            bound(0, f32::min),
            bound(1, f32::max),
            foot,
            bound(3, f32::max),
        ) {
            open[wall.edge].push(FacadeOpening {
                along: (from + to) * 0.5,
                center_y: (foot + head) * 0.5,
                width: to - from - 2.0 * INSET_M,
                height: head - foot,
                hash: 0,
                kind: OpeningKind::Door,
            });
        }
    }
    open
}

/// Take away the windows that nobody sees behind a front, a gate or a stall, and set those of the
/// wall under a high front, before anything is built from them.
pub(super) fn wall_up(
    building: &Building,
    openings: &mut [Vec<FacadeOpening>],
    trial: Option<&View>,
) {
    let city = city(&building.id, trial);
    for wall in &walls(building) {
        let row = &mut openings[wall.edge];
        for front in wall.fronts.iter().filter(|front| front.cities & city != 0) {
            row.retain(|opening| {
                let [along, _] = front.along_and_out(wall.corner + wall.on * opening.along);
                let half = opening.width * 0.5 + BESIDE_M;
                let hidden = front.covered.iter().any(|&[from, to, low, high]| {
                    along + half > from
                        && along - half < to
                        && opening.max_y() + BESIDE_M > low
                        && opening.min_y() - BESIDE_M < high
                });
                let window = matches!(opening.kind, OpeningKind::Window { .. });
                !window || !(hidden || opening.max_y() > UPSTAIRS_M)
            });
        }
        for front in &wall.fronts {
            for (k, &[along, foot, width, height, out, _]) in front.windows() {
                if out == 0.0 {
                    row.push(FacadeOpening {
                        along: wall.along(front.place(along, 0.0)),
                        center_y: foot + height * 0.5,
                        width,
                        height,
                        hash: stable_hash(&format!("front-{}-{k}", building.id)),
                        kind: OpeningKind::Window { shutters: false },
                    });
                }
            }
        }
    }
}

/// The glass of the windows in the front and the rooms behind it, over the floor of the house. The
/// frames are in the pack.
pub(super) fn glaze(windows: &mut MeshData, rooms: &mut MeshData, building: &Building) {
    for front in of(&building.id) {
        glaze_front(windows, rooms, front);
    }
}

fn glaze_front(windows: &mut MeshData, rooms: &mut MeshData, front: &Front) {
    for (k, &[along, foot, width, height, out, room]) in front.windows() {
        if out == 0.0 {
            continue;
        }
        let opening = FacadeOpening {
            along,
            center_y: foot + height * 0.5,
            width,
            height,
            hash: stable_hash(&format!("front-{}-{k}", front.house)),
            kind: OpeningKind::Window { shutters: false },
        };
        let face = out + OPENING_DEPTH;
        add_pane(
            windows,
            rooms,
            front.place(along, face),
            front.on(),
            front.out,
            &opening,
            // The rooms of a pair do not go into each other. They end before the wall behind, and
            // over the boards that one sees from the bank.
            Chamber {
                beside: 0.08,
                below: 0.5,
                depth: ROOM_DEPTH.min(OPENING_DEPTH + room),
            },
        );
    }
}

/// The roof of a front or the deck of the bridge, as the rain meets it.
#[derive(Clone, Copy)]
struct Tent {
    /// The middle of the wall of its house, and which way is out.
    middle: Vec2,
    out: Vec2,
    /// From and to along the wall, and out from it.
    along: [f32; 2],
    away: [f32; 2],
    /// Where its ridge is and how high, and how the roof falls from there.
    ridge: [f32; 2],
    slope: f32,
}

impl Tent {
    /// How high the rain ends on it at this place.
    fn over(&self, at: Vec2) -> Option<f32> {
        let from = at - self.middle;
        let (along, away) = (from.dot(vec2(-self.out.y, self.out.x)), from.dot(self.out));
        let within = |[a, b]: [f32; 2], x: f32| (a..=b).contains(&x);
        (within(self.along, along) && within(self.away, away))
            .then(|| self.ridge[1] - self.slope * (along - self.ridge[0]).abs())
    }
}

/// The roofs of all the fronts, by the squares that they reach into.
#[derive(Clone)]
pub(crate) struct Roofs(HashMap<IVec2, Vec<Tent>>);

impl Roofs {
    /// Those of the level city, or of the one that climbs.
    pub(crate) fn new(terraced: bool) -> Self {
        let city = if terraced { TERRACES } else { LEVEL };
        let lifts = terraced.then(|| column(TERRACED, "floor", FLOORS));
        let mut squares = HashMap::<_, Vec<_>>::new();
        let fronts = KNOWN.houses.values().flatten().chain(&KNOWN.yard_pieces);
        for front in fronts.filter(|front| front.cities & city != 0) {
            let floor = lifts
                .as_ref()
                .map_or(0.0, |lifts| lifts[front.house] as f32);
            for &[from, to, ridge, near, far, high, slope] in &front.tents {
                let tent = Tent {
                    middle: front.middle,
                    out: front.out,
                    along: [from, to],
                    away: [near, far],
                    ridge: [ridge, high + floor],
                    slope,
                };
                let corners = [(from, near), (from, far), (to, near), (to, far)]
                    .map(|(along, out)| front.place(along, out));
                let [min, max] = [
                    corners.into_iter().reduce(Vec2::min).unwrap(),
                    corners.into_iter().reduce(Vec2::max).unwrap(),
                ]
                .map(square);
                for x in min.x..=max.x {
                    for z in min.y..=max.y {
                        squares.entry(ivec2(x, z)).or_default().push(tent);
                    }
                }
            }
        }
        Self(squares)
    }

    /// How high the rain ends on them at this place.
    pub(crate) fn over(&self, x: f32, z: f32) -> Option<f32> {
        let at = vec2(x, z);
        let tents = self.0.get(&square(at))?;
        tents
            .iter()
            .filter_map(|tent| tent.over(at))
            .reduce(f32::max)
    }
}

fn square(at: Vec2) -> IVec2 {
    (at / SQUARE_M).floor().as_ivec2()
}

/// One mesh of a street: all of a material along a stretch of it.
struct Length {
    /// Where the mesh counts from. All those of a stretch have the same place, so that they come
    /// and go together.
    middle: Vec3,
    material: &'static str,
    mesh: MeshData,
    tangents: Vec<[f32; 4]>,
    /// From where to where one sees it.
    range: Option<VisibilityRange>,
}

/// From where to where one sees a mesh of a street whose simple form takes over at a distance. It does so
/// at once: changing dot by dot, a whole street looked like a net to one who stood still there, and the
/// sky came through wherever one of the two forms had no face. The simple form is seen up to `gone`.
fn range(material: &str, simple: bool, change: f32, gone: f32) -> Option<VisibilityRange> {
    let never = 0.0..0.0;
    let always = gone..gone;
    let change = (change > 0.0).then_some(change..change);
    let [start_margin, end_margin] = match (simple, change) {
        (true, change) => [change?, always],
        (false, Some(change)) => [never, change],
        (false, None) if matches!(material, "sack" | "clay" | "rope" | "iron") => [never, FAR_M],
        (false, None) => return None,
    };
    Some(VisibilityRange {
        start_margin,
        end_margin,
        use_aabb: false,
    })
}

/// The boards between the joists of a storey, over the wall below it. They see so little of the sky
/// that the files have them all but black, and at noon there was a black wedge over each wall.
const BETWEEN_JOISTS: [f32; 3] = [0.42, 0.29, 0.18];

/// Give those boards their colour. In the dark mesh of a piece they are the long strips as high as
/// a joist: what lies in the shops is short, and what is behind the gates is higher. Five strips
/// behind planks are as high, and only show in the cracks.
fn brown_between_joists(dark: &mut MeshData) {
    let at = |k: u32| Vec3::from(dark.positions[k as usize]);
    let black = |k: &u32| dark.colors[*k as usize][..3].iter().all(|c| *c < 0.1);
    let strips = dark.indices.chunks_exact(3).filter(|face| {
        let [a, b, c] = [at(face[0]), at(face[1]), at(face[2])];
        let size = a.max(b).max(c) - a.min(b).min(c);
        (0.2..0.3).contains(&size.y) && size.xz().length() > 0.6 && face.iter().all(black)
    });
    // Two faces of a strip share corners, so all are found before any has its colour.
    let corners: Vec<u32> = strips.flatten().copied().collect();
    for k in corners {
        dark.colors[k as usize][..3].copy_from_slice(&BETWEEN_JOISTS);
    }
}

/// The meshes of the fronts of a street, with their corners at the height of their houses.
fn lengths(street: &Street, plan: &CityPlan, trial: Option<&View>) -> Vec<Length> {
    let Fronts {
        middle,
        change,
        fronts,
        ..
    } = pack::fronts(street.pack, street.name);
    let lift = |front: &Front| trial.map_or(0.0, |view| view.town_lift(front.house));
    // Where each stretch has its middle. In a yard there are no houses among the pieces.
    let mut stretches = BTreeMap::<_, (Vec3, f32)>::new();
    let housed = fronts.iter().any(|front| front.kind == Kind::House);
    // What stands in one place may be told by a house across the lane. How far away it is counts from the thing, and
    // not from there.
    let told_from_afar = !housed
        && fronts
            .iter()
            .all(|front| front.stretch == fronts[0].stretch);
    let middles = |front: &&Front| front.kind == Kind::House || !housed;
    for front in fronts.iter().filter(middles) {
        let (sum, count) = stretches.entry(front.stretch).or_default();
        *sum += front.middle.extend(lift(front) + HALFWAY_M).xzy();
        *count += 1.0;
    }
    let gone = if street.file.starts_with(BY_THE_WALL) {
        WALL_GONE_M
    } else {
        f32::MAX
    };
    let mut lengths = BTreeMap::<_, Length>::new();
    for front in fronts {
        if front.cities & city(front.house, trial) == 0 {
            continue;
        }
        let house = plan.buildings.iter().find(|house| house.id == front.house);
        let look = Look::of(house.unwrap_or_else(|| panic!("no {}", front.house)));
        let (sum, count) = stretches[&front.stretch];
        let mut from = sum / count;
        if told_from_afar {
            from = vec3(middle.x, from.y, middle.y);
        }
        let step = vec3(middle.x, lift(&front), middle.y) - from;
        let near = front.batches.into_iter().map(|batch| (false, batch));
        let simple = front.simple.into_iter().map(|batch| (true, batch));
        for (simple, batch) in near.chain(simple) {
            let Batch {
                name,
                mut mesh,
                tangents,
            } = batch;
            if name == "dark" && !simple {
                brown_between_joists(&mut mesh);
            }
            // The tiles go on from the roof of the house, and the stones are those of its foot.
            let dye = match name {
                "tile" => [0, 1, 2].map(|k| look.roof[k] * TILES[k]),
                "stone" => look.stone,
                _ => [1.0; 3],
            };
            // From far away the oak does for what is dark.
            let (name, dye) = match afar::dyed(name, "oak") {
                Some(dye) if simple => ("oak", dye),
                _ => (name, dye),
            };
            let length = lengths
                .entry((front.stretch, simple, name))
                .or_insert_with(|| Length {
                    middle: from,
                    material: name,
                    mesh: MeshData::default(),
                    tangents: Vec::new(),
                    range: range(name, simple, change, gone),
                });
            let all = &mut length.mesh;
            let first = all.positions.len() as u32;
            let places = mesh.positions.iter();
            all.positions
                .extend(places.map(|&place| (Vec3::from(place) + step).to_array()));
            all.normals.extend(mesh.normals);
            all.uvs.extend(mesh.uvs);
            all.colors.extend(mesh.colors.iter().map(|&[r, g, b, a]| {
                let [red, green, blue] = dye;
                [r * red, g * green, b * blue, a]
            }));
            all.indices.extend(mesh.indices.iter().map(|k| k + first));
            length.tangents.extend(tangents);
        }
    }
    lengths.into_values().collect()
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, works::burn);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands,
    assets: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    pictures: &AssetServer,
    city: &CityMaterials,
    stuff: &Stuff,
    plan: &CityPlan,
    trial: Option<&View>,
) {
    let lit = works::Lit::new(palette, pictures);
    for street in KNOWN.all() {
        // Before a front the house throws the shadow, and its stones are flat on that. In a yard they are walls of
        // their own, that stand free in the sun.
        let free = KNOWN.yards.iter().any(|yard| yard.file == street.file);
        works::light(commands, assets, &lit.flame, street, trial);
        // The meshes and the triangles close by, and those for far away.
        let mut count = [[0; 2]; 2];
        for length in lengths(street, plan, trial) {
            let simple = length.range.as_ref();
            let simple = simple.is_some_and(|range| range.start_margin.end > 0.0);
            let [meshes, triangles] = &mut count[usize::from(simple)];
            *meshes += 1;
            *triangles += length.mesh.indices.len() / 3;
            // Whether it throws a shadow.
            let (material, title, shadow) = match length.material {
                "oak" => (&stuff.oak, "oak", !simple || free),
                "plaster" => (&city.plaster, "plaster", true),
                "tile" => (&stuff.tile, "tiles", true),
                "cloth" => (&city.sheer, "awnings", true),
                "sack" => (&stuff.sacking, "loads", true),
                "cut" => (&stuff.cut, "stones", free),
                "dark" => (&stuff.dark, "dark", false),
                // The bare stone of the Needle is drawn at less than half its size already.
                "stone" if street.file == "needle" => (&city.fieldstone, "rubble", false),
                "stone" => (&city.rubble, "rubble", free),
                "paint" => (&city.sign_paint, "signs", false),
                "clay" => (&stuff.clay, "jars", false),
                "rope" => (&city.linen, "ropes", false),
                "iron" => (&city.iron, "ironwork", false),
                "hearth" => (&lit.hearth, "workshops", false),
                "glow" => (&lit.glow, "embers", false),
                "flame" => (&lit.flame, "lantern flames", false),
                other => panic!("no material for {other}"),
            };
            let title = if simple {
                format!("{title} far away")
            } else {
                title.into()
            };
            let mesh = length
                .mesh
                .into_mesh()
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, length.tangents);
            let mut batch = commands.spawn((
                Name::new(format!("Front of {}: {title}", street.name)),
                Mesh3d(assets.add(mesh)),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(length.middle),
            ));
            if !shadow {
                batch.insert(NotShadowCaster);
            }
            if let Some(range) = length.range {
                batch.insert(range);
            }
        }
        let [near, far] = count;
        info!(
            "[fronts] {}: {} meshes with {} triangles, and far away {} with {}",
            street.file, near[0], near[1], far[0], far[1]
        );
    }
}
