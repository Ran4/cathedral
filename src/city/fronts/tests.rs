use super::{
    works::{BEATS, beat, prism, told},
    *,
};
use crate::{
    city::{
        CHAMBER, WallKind, add_building_roof, add_building_walls, building_verticals,
        cut_margin_profile, door_edges, footings::Foot, gator, hungry_ox::fire::Hearth,
        jetty_bands, plan, plan_facade_openings, point_in_polygon, segment_distance_squared,
        shop_signs, wall_kind,
    },
    controller::{CollisionWorld, WALK_BAND_HI},
};
use cathedral_sim::NavData;
use std::{collections::BTreeSet, ops::RangeInclusive};

/// What people have over their heads by the walls, and the carts under a load on the street.
const CLEAR_M: f32 = 2.6;
const LOAD_M: f32 = 3.5;
/// A bridge or a beam over the way of the carts, and over the banks.
const OVER_CARTS_M: f32 = 5.5;
const OVER_BANKS_M: f32 = 5.0;
/// What lies this near a wall stands in nobody's way.
const FLAT_M: f32 = 0.165;
/// Two roofs can touch.
const HAIR_M: f32 = 0.005;

/// What the tests know of a street, beside its file. Lengths are from its middle.
struct Rules {
    file: &'static str,
    /// To the walls, to where the banks begin and end, and to where the loads hang.
    walls: f32,
    carts: f32,
    banks: f32,
    loads: f32,
    /// The houses on each side, and how many of all have two gables.
    houses: [usize; 2],
    broad: usize,
    /// What is free under what goes from house to house, over the carts and over the banks.
    over: [f32; 2],
    /// How many windows there are in the fronts at least, how many storeys go out over the one
    /// below, how many neighbours stand close, and how many corners of the tiles lie where the rain
    /// ends.
    panes: usize,
    joists: usize,
    near: usize,
    tiles: usize,
    /// The fewest triangles of a city close by, and the most, close by and far away.
    least: usize,
    most: [usize; 2],
}

const RULES: [Rules; 67] = [
    Rules {
        file: "the_cut",
        walls: 11.7,
        carts: 5.0,
        banks: 8.5,
        loads: 7.5,
        houses: [14, 12],
        broad: 13,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 250,
        joists: 50,
        near: 11,
        tiles: 2_000,
        least: 40_000,
        most: [110_000, 0],
    },
    Rules {
        file: "east_cut_to_bell",
        walls: 4.2,
        carts: 1.6,
        banks: 2.6,
        loads: 1.8,
        houses: [12, 14],
        broad: 7,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 250,
        joists: 50,
        near: 11,
        tiles: 2_000,
        least: 40_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "harne_road",
        walls: 4.95,
        carts: 1.8,
        banks: 3.0,
        loads: 2.1,
        houses: [15, 13],
        broad: 11,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 220,
        joists: 50,
        near: 11,
        tiles: 2_000,
        least: 40_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "east_residential_1",
        walls: 3.6,
        carts: 1.2,
        banks: 2.2,
        loads: 1.5,
        houses: [10, 13],
        broad: 7,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 220,
        joists: 50,
        near: 11,
        tiles: 2_000,
        least: 40_000,
        most: [60_000, 5_000],
    },
    // Only handcarts come here, and the bowl hangs lower than the beam.
    Rules {
        file: "cinder_row",
        walls: 4.7,
        carts: 1.8,
        banks: 2.9,
        loads: 2.1,
        houses: [4, 3],
        broad: 0,
        over: [4.4, 4.2],
        panes: 70,
        joists: 16,
        near: 4,
        tiles: 1_200,
        least: 25_000,
        most: [60_000, 5_000],
    },
    // Two walls that hold up each other, and nothing goes across.
    Rules {
        file: "needle",
        walls: 1.6,
        carts: 1.2,
        banks: 1.5,
        loads: 0.0,
        houses: [1, 1],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 25,
        joists: 7,
        near: 0,
        tiles: 500,
        least: 9_000,
        most: [60_000, 5_000],
    },
    // Lower houses than in the rest of the Cut, and three of them have one storey.
    Rules {
        file: "cut_to_shambles",
        walls: 11.7,
        carts: 5.0,
        banks: 8.5,
        loads: 7.5,
        houses: [5, 6],
        broad: 7,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 60,
        joists: 16,
        near: 9,
        tiles: 2_000,
        least: 25_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "crookneck",
        walls: 3.8,
        carts: 1.3,
        banks: 2.3,
        loads: 1.7,
        houses: [8, 8],
        broad: 8,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 150,
        joists: 40,
        near: 14,
        tiles: 2_000,
        least: 30_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "bellfounder_spur",
        walls: 4.2,
        carts: 1.8,
        banks: 2.7,
        loads: 1.8,
        houses: [9, 14],
        broad: 5,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 100,
        joists: 25,
        near: 16,
        tiles: 2_000,
        least: 30_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "maren_to_bell",
        walls: 3.95,
        carts: 1.4,
        banks: 2.4,
        loads: 1.7,
        houses: [9, 8],
        broad: 5,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 120,
        joists: 35,
        near: 14,
        tiles: 2_000,
        least: 30_000,
        most: [60_000, 5_000],
    },
    // Seven houses, and four of them stand below the wall of the terrace in the city that climbs.
    Rules {
        file: "river_west_lane",
        walls: 6.0,
        carts: 1.6,
        banks: 2.6,
        loads: 3.2,
        houses: [3, 4],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 45,
        joists: 12,
        near: 4,
        tiles: 1_400,
        least: 12_000,
        most: [60_000, 5_000],
    },
    // Five houses from the postern to the turn. The Moorings stand along the rest of it.
    Rules {
        file: "reed_route",
        walls: 3.45,
        carts: 1.2,
        banks: 2.1,
        loads: 1.3,
        houses: [3, 2],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 20,
        joists: 7,
        near: 2,
        tiles: 1_000,
        least: 11_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "fabric_south_cross",
        walls: 3.5,
        carts: 1.2,
        banks: 2.2,
        loads: 1.4,
        houses: [9, 7],
        broad: 4,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 170,
        joists: 40,
        near: 16,
        tiles: 3_000,
        least: 35_000,
        most: [60_000, 5_000],
    },
    // The walls of houses round the Gradine and by the great stair, up to three of each. The first row
    // has also those that stand square to it, and no load hangs over them.
    Rules {
        file: "gradine",
        walls: 1.9,
        carts: 1.2,
        banks: 1.9,
        loads: 0.0,
        houses: [5, 0],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 70,
        joists: 18,
        near: 0,
        tiles: 1_200,
        least: 12_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "great_stair",
        walls: 1.9,
        carts: 1.2,
        banks: 1.9,
        loads: 0.0,
        houses: [4, 4],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        // The house at its foot was lowered by two storeys, with 47 windows and 8 storeys in its three
        // fronts: 71 are left and 14. These are the same shares of that as of 118 and 22 before.
        panes: 60,
        joists: 11,
        near: 0,
        tiles: 1_600,
        least: 12_300,
        most: [60_000, 5_000],
    },
    Rules {
        file: "fabric_way_upper",
        walls: 5.2,
        carts: 1.9,
        banks: 3.1,
        loads: 2.2,
        houses: [7, 3],
        broad: 5,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 90,
        joists: 20,
        near: 14,
        tiles: 2_000,
        least: 20_000,
        most: [60_000, 5_000],
    },
    // Four houses at an angle to each other along a broad way, and nothing goes over it. The third
    // has a gable over its bay as well.
    Rules {
        file: "west_approach",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [4, 0],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 40,
        joists: 7,
        near: 0,
        tiles: 700,
        least: 8_000,
        most: [60_000, 5_000],
    },
    // Only the houses by the gate. One of them is half a ruin, and in one all is nailed up.
    Rules {
        file: "fabric_way",
        walls: 5.2,
        carts: 2.0,
        banks: 3.1,
        loads: 2.4,
        houses: [5, 6],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 45,
        joists: 14,
        near: 20,
        tiles: 1_800,
        least: 18_000,
        most: [30_000, 3_000],
    },
    // Six houses that stand at all angles to each other, none quite opposite the first, so that they
    // count as one row. No wagon comes there.
    Rules {
        file: "bell_approach",
        walls: 4.0,
        carts: 1.4,
        banks: 2.4,
        loads: 1.5,
        houses: [6, 0],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 75,
        joists: 22,
        near: 0,
        tiles: 1_400,
        least: 17_000,
        most: [30_000, 3_000],
    },
    Rules {
        file: "cut_to_chain_bridge",
        walls: 11.7,
        carts: 5.0,
        banks: 8.5,
        loads: 7.5,
        houses: [6, 1],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 50,
        joists: 12,
        near: 2,
        tiles: 1_000,
        least: 14_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "cut_to_old_sluice",
        walls: 11.7,
        carts: 5.0,
        banks: 8.5,
        loads: 7.5,
        houses: [8, 6],
        broad: 4,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 70,
        joists: 16,
        near: 20,
        tiles: 2_200,
        least: 22_000,
        most: [60_000, 5_000],
    },
    // Houses on hardly more than one side, and two of those are in `YARDS`.
    Rules {
        file: "north_cross_2",
        walls: 3.75,
        carts: 1.4,
        banks: 2.4,
        loads: 1.5,
        houses: [1, 3],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 26,
        joists: 6,
        near: 1,
        tiles: 950,
        least: 8_000,
        most: [20_000, 2_000],
    },
    // Three houses that stand each its own way. Beside them is the store, whose gable is with the Old Sluice.
    Rules {
        file: "cut_by_the_green",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [3, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 18,
        joists: 4,
        near: 0,
        tiles: 700,
        least: 6_000,
        most: [20_000, 2_000],
    },
    // Five that stand each its own way as well, two of them workshops at the end by Fabric Way. None is
    // quite opposite the first, so that they count as one row.
    Rules {
        file: "way_to_ilvane",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [5, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 60,
        joists: 15,
        near: 0,
        tiles: 1_500,
        least: 12_000,
        most: [30_000, 3_000],
    },
    // Four houses with their doors to the yard. The other side is the wall of the warehouse.
    Rules {
        file: "bonded_yard",
        walls: 3.0,
        carts: 1.0,
        banks: 1.8,
        loads: 0.2,
        houses: [4, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 20,
        joists: 5,
        near: 2,
        tiles: 800,
        least: 10_000,
        most: [60_000, 5_000],
    },
    Rules {
        file: "river_cartway",
        walls: 6.0,
        carts: 3.2,
        banks: 4.6,
        loads: 2.1,
        houses: [6, 6],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 65,
        joists: 16,
        near: 12,
        tiles: 2_300,
        least: 26_000,
        most: [60_000, 5_000],
    },
    // No street but two open plots, with houses on all sides of them. Two of the houses have fronts on
    // two of their walls.
    Rules {
        file: "west_field",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [7, 3],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 80,
        joists: 20,
        near: 6,
        tiles: 2_500,
        least: 18_000,
        most: [25_000, 2_000],
    },
    // The teacher's house has a front to the way and one to the small place at its bend, and beside the store of
    // the glaziers there are only workshops and low houses.
    Rules {
        file: "cinder_west_cross",
        walls: 3.7,
        carts: 1.3,
        banks: 2.2,
        loads: 1.6,
        houses: [7, 6],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 60,
        joists: 14,
        near: 3,
        tiles: 1_000,
        least: 22_000,
        most: [60_000, 5_000],
    },
    // Six houses where nobody lives, and two of them are nailed up. The ground is high along the first and the
    // second in the north, so that the first has its eaves to the street.
    Rules {
        file: "east_wall_road",
        walls: 3.9,
        carts: 1.4,
        banks: 2.4,
        loads: 1.7,
        houses: [3, 3],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 12,
        joists: 8,
        near: 4,
        tiles: 1_200,
        least: 9_000,
        most: [20_000, 2_000],
    },
    // Across the ring street from what stands by the wall of the city. Each house has a front on the two walls that
    // one sees, and both are in one row.
    Rules {
        file: "across_masons",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [2, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 8,
        joists: 2,
        near: 0,
        tiles: 400,
        least: 4_000,
        most: [6_000, 300],
    },
    Rules {
        file: "across_kiln",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [6, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 25,
        joists: 8,
        near: 0,
        tiles: 1_300,
        least: 13_000,
        most: [15_000, 600],
    },
    // Nailed up from side to side.
    Rules {
        file: "across_moulds",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [2, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 0,
        joists: 5,
        near: 0,
        tiles: 400,
        least: 4_500,
        most: [7_000, 400],
    },
    Rules {
        file: "across_river_gates",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [4, 0],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 40,
        joists: 10,
        near: 0,
        tiles: 1_300,
        least: 11_500,
        most: [15_000, 900],
    },
    Rules {
        file: "across_loads",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [4, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 25,
        joists: 8,
        near: 0,
        tiles: 950,
        least: 10_000,
        most: [14_000, 500],
    },
    Rules {
        file: "across_sacks",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [4, 0],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 35,
        joists: 9,
        near: 0,
        tiles: 900,
        least: 8_000,
        most: [11_000, 600],
    },
    Rules {
        file: "across_bark",
        walls: 10.0,
        carts: 2.0,
        banks: 8.0,
        loads: 7.0,
        houses: [2, 0],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 10,
        joists: 3,
        near: 0,
        tiles: 700,
        least: 4_000,
        most: [6_000, 400],
    },
    // From the open plots inside the western wall to the Wickmarket (`features/implemented/vertikalitet/M10C_vastra_gatorna.md`).
    Rules {
        file: "wick_north",
        walls: 4.0,
        carts: 1.3,
        banks: 2.4,
        loads: 1.7,
        houses: [10, 8],
        broad: 6,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 120,
        joists: 30,
        near: 6,
        tiles: 4_200,
        least: 34_000,
        most: [39_000, 2_500],
    },
    Rules {
        file: "west_residential_1",
        walls: 4.0,
        carts: 1.3,
        banks: 2.4,
        loads: 1.7,
        houses: [5, 1],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 40,
        joists: 10,
        near: 0,
        tiles: 1_500,
        least: 13_000,
        most: [16_000, 1_000],
    },
    Rules {
        file: "west_residential_2",
        walls: 4.0,
        carts: 1.3,
        banks: 2.4,
        loads: 1.7,
        houses: [2, 0],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 14,
        joists: 3,
        near: 0,
        tiles: 600,
        least: 4_000,
        most: [6_000, 400],
    },
    Rules {
        file: "reed_cross",
        walls: 3.7,
        carts: 1.3,
        banks: 2.2,
        loads: 1.6,
        houses: [3, 2],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 20,
        joists: 6,
        near: 2,
        tiles: 800,
        least: 7_500,
        most: [10_000, 600],
    },
    Rules {
        file: "river_east_lane",
        walls: 3.7,
        carts: 1.3,
        banks: 2.2,
        loads: 1.6,
        houses: [5, 1],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 35,
        joists: 7,
        near: 4,
        tiles: 900,
        least: 13_000,
        most: [17_000, 800],
    },
    Rules {
        file: "eelback",
        walls: 2.2,
        carts: 0.9,
        banks: 1.4,
        loads: 0.6,
        houses: [2, 2],
        broad: 0,
        over: [4.0, 3.8],
        panes: 18,
        joists: 5,
        near: 2,
        tiles: 600,
        least: 5_500,
        most: [8_000, 500],
    },
    Rules {
        file: "cut_south_mid",
        walls: 10.0,
        carts: 2.0,
        banks: 3.2,
        loads: 7.0,
        houses: [5, 0],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 25,
        joists: 5,
        near: 2,
        tiles: 1_100,
        least: 10_000,
        most: [13_000, 600],
    },
    Rules {
        file: "river_ward_cross",
        walls: 3.7,
        carts: 1.3,
        banks: 2.2,
        loads: 1.6,
        houses: [7, 1],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 60,
        joists: 13,
        near: 0,
        tiles: 1_400,
        least: 16_000,
        most: [20_000, 1_200],
    },
    Rules {
        file: "cut_south_west",
        walls: 3.7,
        carts: 1.3,
        banks: 2.2,
        loads: 1.6,
        houses: [4, 5],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 55,
        joists: 16,
        near: 4,
        tiles: 2_000,
        least: 28_000,
        most: [35_000, 1_400],
    },
    Rules {
        file: "west_cut_link",
        walls: 3.9,
        carts: 1.3,
        banks: 2.2,
        loads: 1.6,
        houses: [9, 5],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 75,
        joists: 17,
        near: 15,
        tiles: 2_700,
        least: 22_000,
        most: [27_000, 1_600],
    },
    // The way that goes round from Fabric Way to the Bellstand, in two files.
    Rules {
        file: "north_east_arc",
        walls: 4.0,
        carts: 1.4,
        banks: 2.4,
        loads: 1.5,
        houses: [9, 7],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 95,
        joists: 28,
        near: 20,
        tiles: 2_400,
        least: 28_000,
        most: [36_000, 2_600],
    },
    // And the upper end of it.
    Rules {
        file: "north_arc_upper",
        walls: 4.0,
        carts: 1.4,
        banks: 2.4,
        loads: 1.5,
        houses: [7, 8],
        broad: 5,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 190,
        joists: 44,
        near: 12,
        tiles: 3_000,
        least: 36_000,
        most: [44_000, 3_200],
    },
    // Along the ring street the houses stand one by one, and the wall of the city is on the other side. In the
    // upper half all have their backs to the city.
    Rules {
        file: "north_inner_wall",
        walls: 7.0,
        carts: 2.0,
        banks: 3.2,
        loads: 4.3,
        houses: [10, 0],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 58,
        joists: 15,
        near: 0,
        tiles: 2_500,
        least: 17_000,
        most: [24_000, 1_500],
    },
    Rules {
        file: "north_ring_lower",
        walls: 7.0,
        carts: 2.0,
        banks: 3.2,
        loads: 4.3,
        houses: [6, 6],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 60,
        joists: 18,
        near: 0,
        tiles: 2_500,
        least: 19_000,
        most: [26_000, 1_600],
    },
    // The same in the north.
    Rules {
        file: "east_inner_wall",
        walls: 7.0,
        carts: 2.0,
        banks: 3.2,
        loads: 4.3,
        houses: [7, 7],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 58,
        joists: 19,
        near: 0,
        tiles: 2_500,
        least: 20_000,
        most: [27_000, 1_600],
    },
    Rules {
        file: "east_ring_lower",
        walls: 7.0,
        carts: 2.0,
        banks: 3.2,
        loads: 4.3,
        houses: [10, 3],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 75,
        joists: 20,
        near: 0,
        tiles: 2_500,
        least: 19_000,
        most: [26_000, 1_500],
    },
    // Around the cathedral, where the houses stand well back from the lanes.
    Rules {
        file: "south_service",
        walls: 6.0,
        carts: 1.5,
        banks: 2.6,
        loads: 3.3,
        houses: [5, 4],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 85,
        joists: 20,
        near: 0,
        tiles: 1_600,
        least: 18_500,
        most: [26_000, 2_900],
    },
    Rules {
        file: "south_service_low",
        walls: 6.0,
        carts: 1.5,
        banks: 2.6,
        loads: 3.3,
        houses: [2, 2],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 40,
        joists: 11,
        near: 0,
        tiles: 1_000,
        least: 7_500,
        most: [11_000, 1_200],
    },
    Rules {
        file: "north_service",
        walls: 6.0,
        carts: 1.5,
        banks: 2.6,
        loads: 3.3,
        houses: [3, 3],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 60,
        joists: 15,
        near: 0,
        tiles: 1_200,
        least: 13_000,
        most: [18_000, 1_500],
    },
    Rules {
        file: "weigh_north_lane",
        walls: 6.0,
        carts: 1.5,
        banks: 2.6,
        loads: 3.3,
        houses: [4, 1],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 40,
        joists: 11,
        near: 0,
        tiles: 1_000,
        least: 10_500,
        most: [15_000, 1_100],
    },
    Rules {
        file: "tallage_to_gradine",
        walls: 6.0,
        carts: 1.5,
        banks: 2.6,
        loads: 3.3,
        houses: [3, 2],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 38,
        joists: 10,
        near: 0,
        tiles: 1_100,
        least: 10_000,
        most: [14_000, 1_100],
    },
    Rules {
        file: "needle_foot",
        walls: 1.6,
        carts: 0.6,
        banks: 1.2,
        loads: 0.0,
        houses: [3, 1],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 45,
        joists: 16,
        near: 2,
        tiles: 900,
        least: 10_000,
        most: [14_000, 1_000],
    },
    Rules {
        file: "apse_lane",
        walls: 6.0,
        carts: 1.5,
        banks: 2.6,
        loads: 3.3,
        houses: [3, 1],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 35,
        joists: 8,
        near: 0,
        tiles: 500,
        least: 6_000,
        most: [9_000, 700],
    },
    // The last houses in the east: from the small church down to the wall, and along it, above and below
    // those that were first.
    Rules {
        file: "east_residential_2",
        walls: 3.6,
        carts: 1.4,
        banks: 2.4,
        loads: 1.0,
        houses: [10, 8],
        broad: 4,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 100,
        joists: 26,
        near: 18,
        tiles: 3_900,
        least: 32_000,
        most: [44_000, 2_700],
    },
    Rules {
        file: "east_wall_upper",
        walls: 3.9,
        carts: 1.4,
        banks: 2.4,
        loads: 1.4,
        houses: [6, 5],
        broad: 1,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 66,
        joists: 16,
        near: 18,
        tiles: 2_100,
        least: 18_000,
        most: [26_000, 1_600],
    },
    Rules {
        file: "east_wall_lower",
        walls: 3.9,
        carts: 1.4,
        banks: 2.4,
        loads: 1.4,
        houses: [10, 9],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 96,
        joists: 26,
        near: 24,
        tiles: 3_600,
        least: 30_000,
        most: [42_000, 2_400],
    },
    // The lane where the sexton lives, from Maren's Slip to the wall in the north.
    Rules {
        file: "maren_north_lane",
        walls: 3.7,
        carts: 1.3,
        banks: 2.3,
        loads: 1.5,
        houses: [6, 4],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 85,
        joists: 22,
        near: 8,
        tiles: 2_500,
        least: 24_000,
        most: [30_000, 1_700],
    },
    // Past the Seven Lofts, which have a front of their own on other walls.
    Rules {
        file: "loft_lane",
        walls: 4.2,
        carts: 1.3,
        banks: 2.5,
        loads: 1.7,
        houses: [6, 7],
        broad: 3,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 65,
        joists: 18,
        near: 12,
        tiles: 2_700,
        least: 20_000,
        most: [25_000, 1_700],
    },
    // Four houses on one side, and most of the triangles are in the goods on an open gallery.
    Rules {
        file: "stone_west_spur",
        walls: 3.9,
        carts: 1.3,
        banks: 2.3,
        loads: 1.6,
        houses: [4, 0],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 8,
        joists: 5,
        near: 3,
        tiles: 1_100,
        least: 14_000,
        most: [18_000, 600],
    },
    // Three in a row, and the tavern of the sluice is the last.
    Rules {
        file: "sluice_lane",
        walls: 3.7,
        carts: 1.3,
        banks: 2.3,
        loads: 1.5,
        houses: [3, 0],
        broad: 0,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 22,
        joists: 4,
        near: 3,
        tiles: 600,
        least: 6_000,
        most: [8_000, 500],
    },
    Rules {
        file: "shambles_lane",
        walls: 4.2,
        carts: 1.3,
        banks: 2.5,
        loads: 1.7,
        houses: [2, 2],
        broad: 2,
        over: [OVER_CARTS_M, OVER_BANKS_M],
        panes: 18,
        joists: 5,
        near: 2,
        tiles: 1_200,
        least: 6_500,
        most: [9_000, 600],
    },
];

/// These stand between two of the streets: between Cinder Row and the Needle, and between the lane
/// and the yard on either side of it. The last is at the corner of the bellfounders' spur and the ring street.
const BETWEEN: [&str; 5] = [
    "omb_f0137",
    "omb_f0361",
    "omb_f0362",
    "omb_f0363",
    "omb_f0328",
];

/// The street lies so high before these low houses that nobody would get in under a gable: theirs is only
/// boarded (`flush` in `scripts/tally/streets.py`).
const FLUSH: [&str; 3] = ["omb_f0236", "omb_f0338", "omb_f0343"];

/// These stand across the ring street from the places by the wall of the city, with a front on two walls.
const ACROSS: [&str; 13] = [
    "omb_f0246",
    "omb_i0007",
    "omb_i0015",
    "omb_i0016",
    "omb_i0088",
    "omb_i0240",
    "omb_i0254",
    "omb_i0261",
    "omb_i0263",
    "omb_i0358",
    "omb_i0404",
    "omb_i0520",
    "omb_i0566",
];

fn cities() -> [(&'static str, Option<View>); 2] {
    [("level", None), ("terraces", Some(View::terraces()))]
}

/// The streets with their pieces.
fn streets() -> impl Iterator<Item = (&'static Rules, Fronts)> {
    STREETS.iter().map(|street| {
        let rules = RULES.iter().find(|rules| rules.file == street.file);
        let rules = rules.unwrap_or_else(|| panic!("no rules for {}", street.file));
        let fronts = pack::fronts(street.pack, street.name);
        assert_eq!(fronts.width * 0.5, rules.walls, "{}", street.file);
        assert_eq!(fronts.carts, rules.carts, "{}", street.file);
        (rules, fronts)
    })
}

/// The corners of a piece on the map, over the floor of its house. Its meshes count from the
/// middle of the street.
fn corners(middle: Vec2, front: &Front) -> impl Iterator<Item = Vec3> {
    let all = front.batches.iter().flat_map(|batch| &batch.mesh.positions);
    all.map(move |&[x, y, z]| vec3(middle.x + x, y, middle.y + z))
}

/// From where to where a piece reaches, along the wall of another or of itself.
fn along(middle: Vec2, front: &Front, by: &Front) -> [f32; 2] {
    let along = corners(middle, front).map(|at| by.along_and_out(at.xz())[0]);
    let (from, to) = along.fold((f32::MAX, f32::MIN), |(a, b), u| (a.min(u), b.max(u)));
    [from, to]
}

fn house<'a>(plan: &'a CityPlan, front: &Front) -> &'a Building {
    let mut houses = plan.buildings.iter();
    houses.find(|house| house.id == front.house).unwrap()
}

/// The least that is free under the fronts of a street, over the ground that somebody stands on:
/// by the walls, under the loads, and under what goes from house to house, over the carts and over
/// the banks. The covered ways hang as high as those of the city (`spans/tests.rs`).
fn free(
    (rules, street): &(&Rules, Fronts),
    trial: Option<&View>,
    ground: &dyn Fn(Vec2) -> f32,
) -> [f32; 4] {
    let mut free = [f32::MAX; 4];
    for front in &street.fronts {
        // What stands on the ground has a test of its own.
        let hangs = !matches!(front.kind, Kind::Way | Kind::Stand);
        if front.cities & city(front.house, trial) == 0 || !hangs {
            continue;
        }
        let lift = trial.map_or(0.0, |view| view.town_lift(front.house));
        let crosses = front.kind == Kind::Crossing;
        for at in corners(street.middle, front) {
            let out = front.along_and_out(at.xz())[1];
            // On the other side it is by the other wall.
            let away = (out - rules.walls).abs();
            if away > rules.walls - FLAT_M {
                continue;
            }
            let kind = match crosses {
                true if away < rules.carts => 2,
                true if away < rules.banks => 3,
                false if away < rules.loads => 1,
                _ => 0,
            };
            free[kind] = free[kind].min(at.y + lift - ground(at.xz()));
        }
    }
    free
}

#[test]
fn nothing_hangs_where_anybody_walks_or_drives() {
    const { assert!(CLEAR_M > WALK_BAND_HI) };
    let margin = cut_margin_profile(&plan::load());
    for street in streets() {
        let file = street.0.file;
        for (city, view) in cities() {
            let ground = |at: Vec2| match &view {
                Some(view) => view.ground(at) + view.bank(at),
                None => margin.ground_lift(at.x, at.y),
            };
            let found = free(&street, view.as_ref(), &ground);
            println!("FRONTS {file} {city} free={found:?}");
            let [carts, banks] = street.0.over;
            for (least, found) in [CLEAR_M, LOAD_M, carts, banks].into_iter().zip(found) {
                assert!(
                    found > least - 0.02,
                    "{file} {city}: {found} and not {least}"
                );
            }
            // Control: with the street a metre higher it hangs too low.
            let raised = free(&street, view.as_ref(), &|at| ground(at) + 1.0);
            assert!(raised[0] < CLEAR_M, "{file} {city}: {raised:?}");
        }
    }
}

#[test]
fn every_front_hangs_on_its_house_and_is_no_higher() {
    let plan = plan::load();
    let rows = rows();
    assert_eq!(rows.len(), 2 * RULES.len());
    for ((rules, street), rows) in streets().zip(rows.chunks_exact(2)) {
        let mut fronted_houses = BTreeSet::new();
        for front in &street.fronts {
            let house = house(&plan, front);
            fronted_houses.insert(front.house);
            let walls = (0..house.polygon.len()).filter(|&edge| on_street(house, edge));
            let walls: Vec<_> = walls.collect();
            // Some houses stand between two of the streets, and some have a front to the Gradine as
            // well, or two.
            let count = match front.house {
                "omb_f0059" | "omb_f0244" | "omb_f0421" | "omb_f0423" => 3,
                "omb_f0060" | "omb_f0416" | "omb_f0422" | "omb_f0424" | "omb_f0435"
                | "omb_i0499" => 2,
                "omb_f0252" => 2,
                // At corners in the west.
                "omb_f0222" | "omb_f0224" | "omb_f0241" | "omb_i0459" | "omb_i0553" => 2,
                // And in the south.
                "omb_f0336" | "omb_f0442" => 2,
                // And by the cathedral.
                "omb_f0172" | "omb_i0412" => 2,
                // And between the lanes from one quarter to the next.
                "omb_f0233" | "omb_f0235" | "omb_f0242" | "omb_f0243" | "omb_f0349" => 2,
                across if ACROSS.contains(&across) => 2,
                between if BETWEEN.contains(&between) => 2,
                _ => 1,
            };
            assert_eq!(walls.len(), count, "{}", front.house);
            assert!(walls.contains(&front.edge), "{}", front.house);
            let [a, b] = [0, 1].map(|k| house.polygon[(front.edge + k) % house.polygon.len()]);
            let [a, b] = [a, b].map(Vec2::from_array);
            assert!(((a + b) * 0.5).distance(front.middle) < 0.001);
            assert!((b - a).normalize().dot(front.out).abs() < 0.001);
            assert!(!point_in_polygon(front.place(0.0, 0.1), &house.polygon));
            let (base, eave) = building_verticals(house);
            assert!(jetty_bands(house, base, eave).is_none());
            if front.kind != Kind::House {
                continue;
            }
            assert_eq!(front.cities, LEVEL | TERRACES);
            let [mut roof, mut gable] = [MeshData::default(), MeshData::default()];
            let (rise, _) = add_building_roof(&mut roof, &mut gable, &house.polygon, eave);
            // A beam with its load can reach higher, but no wall and no roof.
            let walls = front.batches.iter().chain(&front.simple);
            let walls = walls.filter(|batch| matches!(batch.name, "plaster" | "tile"));
            let high = walls.flat_map(|batch| batch.mesh.positions.iter().map(|at| at[1]));
            let top = high.fold(0.0, f32::max);
            assert!(top < eave + rise + 0.35, "{} is {top} high", front.house);
        }
        // They stand in two rows.
        assert_eq!([rows[0].len(), rows[1].len()], rules.houses);
        let all = || rows.iter().flatten();
        assert_eq!(
            all().map(|home| home.house).collect::<BTreeSet<_>>(),
            fronted_houses
        );
        // A house broader than this on the street has two gables (`scripts/tally/fronts.py`), but
        // for one with its eaves to the street.
        const BROAD_M: f32 = 10.3;
        let mut two = 0;
        for &Home {
            house: id,
            edge,
            gables,
        } in all()
        {
            let house = plan.buildings.iter().find(|house| house.id == id).unwrap();
            let [a, b] = [edge, edge + 1].map(|k| house.polygon[k % house.polygon.len()]);
            let broad = Vec2::from_array(a).distance(Vec2::from_array(b)) > BROAD_M;
            assert!(gables == 1 || broad && gables == 2, "{id}");
            two += usize::from(gables == 2);
        }
        assert_eq!(two, rules.broad, "{}", rules.file);
    }
}

/// No front goes into the one beside it, on either side of the street.
#[test]
fn neighbours_keep_their_roofs_apart() {
    let plan = plan::load();
    for (rules, street) in streets() {
        let own = |front: &&Front| matches!(front.kind, Kind::House | Kind::Ground);
        let fronts: Vec<_> = street.fronts.iter().filter(own).collect();
        let mut near = 0;
        for front in &fronts {
            for other in fronts.iter().filter(|other| other.house != front.house) {
                // Those that stand in one line.
                let [_, out] = front.along_and_out(other.middle);
                if front.out.dot(other.out) < 0.99 || out.abs() > 1.5 {
                    continue;
                }
                let [from, to] = along(street.middle, front, front);
                let house = house(&plan, other);
                let ends = house.polygon.iter().map(|&corner| Vec2::from_array(corner));
                let ends = ends.map(|corner| front.along_and_out(corner)[0]);
                let (a, b) = ends.fold((f32::MAX, f32::MIN), |(a, b), u| (a.min(u), b.max(u)));
                assert!(
                    to < a + HAIR_M || b < from + HAIR_M,
                    "{} in {}",
                    front.house,
                    other.house
                );
                let [a, b] = along(street.middle, other, front);
                assert!(
                    to < a + HAIR_M || b < from + HAIR_M,
                    "{} meets {}",
                    front.house,
                    other.house
                );
                near += usize::from((a - to).max(from - b) < 0.5);
            }
        }
        assert!(near >= rules.near, "{}: {near} neighbours", rules.file);
    }
}

/// The faces of these materials in a front that lie over a place, no farther than `near` from its
/// depth: the colours of their corners.
fn faces_over(
    middle: Vec2,
    front: &Front,
    names: &[&str],
    [along, high, out]: [f32; 3],
    near: f32,
) -> Vec<[[f32; 4]; 3]> {
    let mut found = Vec::new();
    let named = |batch: &&Batch| names.contains(&batch.name);
    for Batch { mesh, .. } in front.batches.iter().filter(named) {
        for face in mesh.indices.chunks_exact(3) {
            let ring = [0, 1, 2].map(|k| {
                let [x, y, z] = mesh.positions[face[k] as usize];
                let [u, d] = front.along_and_out(middle + vec2(x, z));
                (vec2(u, y), d)
            });
            if ring.iter().any(|(_, d)| (d - out).abs() > near) {
                continue;
            }
            let at = vec2(along, high);
            let side = |k: usize| {
                let (a, b) = (ring[k].0, ring[(k + 1) % 3].0);
                (b - a).perp_dot(at - a)
            };
            let sides = [side(0), side(1), side(2)];
            if sides.iter().all(|s| *s > 0.0) || sides.iter().all(|s| *s < 0.0) {
                found.push([0, 1, 2].map(|k| mesh.colors[face[k] as usize]));
            }
        }
    }
    found
}

/// How many faces of the walls of a front, or of what is dark in it, lie over a place near a depth.
fn covers(middle: Vec2, front: &Front, place: [f32; 3]) -> usize {
    faces_over(middle, front, &["plaster", "dark"], place, 0.3).len()
}

/// Under a storey that goes out over the one below one sees in between its joists. At noon it is
/// brown there, and not black.
#[test]
fn it_is_brown_between_the_joists() {
    let plan = plan::load();
    let is_brown = |colour: &[f32; 4]| colour[..3] == BETWEEN_JOISTS;
    for (street, (rules, fronts)) in STREETS.iter().zip(streets()) {
        let middle = fronts.middle;
        let (mut found, mut brown) = (0, 0);
        for mut front in fronts.fronts {
            // The storeys of a gable follow each other from below.
            let mut places = Vec::new();
            let mut below = [0.0; 5];
            for &storey in &front.storeys {
                let [from, to, foot, _, out] = storey;
                let before = if below[..2] == storey[..2] {
                    below[4]
                } else {
                    0.0
                };
                if out - before > 0.05 {
                    places.push([(from + to) * 0.5, foot - 0.1, before + 0.02]);
                }
                below = storey;
            }
            // A house of one storey has joists under its gable alone. A roof with its eaves to the
            // street has none, and does not slope along it.
            let low = front.kind == Kind::House && front.storeys.is_empty();
            if low && !FLUSH.contains(&front.house) {
                let (_, eave) = building_verticals(house(&plan, &front));
                let gables = front.tents.iter().filter(|tent| tent[6] > 0.0);
                places.extend(gables.map(|tent| [tent[2], eave - 0.1, 0.02]));
            }
            let colours = |front: &Front| {
                let faces = places
                    .iter()
                    .flat_map(|&place| faces_over(middle, front, &["dark"], place, 0.03));
                faces.flatten().collect::<Vec<_>>()
            };
            // Control: in the file it is black in every one of these places.
            let black = colours(&front);
            assert_eq!(black.len(), places.len() * 3, "{}", front.house);
            assert!(black.iter().all(|c| c[0] < 0.05), "{}", front.house);
            for batch in &mut front.batches {
                if batch.name == "dark" {
                    brown_between_joists(&mut batch.mesh);
                    let level = front.cities & LEVEL != 0;
                    let changed = batch.mesh.colors.iter().filter(|c| is_brown(c)).count();
                    brown += if level { changed } else { 0 };
                }
            }
            assert!(colours(&front).iter().all(is_brown), "{}", front.house);
            found += places.len();
        }
        // The street that is drawn has them all.
        let drawn = lengths(street, &plan, None);
        let dark = drawn.iter().filter(|length| length.material == "dark");
        let colours = dark.flat_map(|length| &length.mesh.colors);
        assert_eq!(colours.filter(|c| is_brown(c)).count(), brown);
        println!("FRONTS {} joists={found} brown={brown}", rules.file);
        assert!(found > rules.joists, "{}: {found}", rules.file);
        // Under the gables there are some more, and no other thing has that colour.
        assert!((found * 4..=found * 8).contains(&brown), "{found} {brown}");
    }
}

#[test]
fn the_street_has_its_windows_in_the_fronts_and_not_behind_them() {
    let plan = plan::load();
    let doors = door_edges();
    let (mut gone, mut set) = (0, 0);
    for (name, view) in cities() {
        for house in &plan.buildings {
            let (base, eave) = building_verticals(house);
            let before = plan_facade_openings(house, doors.get(&house.id).copied(), base, eave);
            let mut after = before.clone();
            wall_up(house, &mut after, view.as_ref());
            for (edge, (before, after)) in before.iter().zip(&after).enumerate() {
                if !on_street(house, edge) {
                    let whole = before.len() == after.len();
                    assert!(whole, "{name}: {} lost a window", house.id);
                    continue;
                }
                let door = |row: &[FacadeOpening]| {
                    let doors = row.iter().filter(|o| matches!(o.kind, OpeningKind::Door));
                    doors.count()
                };
                assert_eq!(door(before), door(after), "{}", house.id);
                let own = |o: &&FacadeOpening| o.max_y() <= UPSTAIRS_M;
                let kept = after.iter().filter(own).count();
                let mine = of(&house.id).iter().filter(|front| front.edge == edge);
                let mine = mine.flat_map(|front| front.windows());
                let mine = mine.filter(|(_, pane)| pane[4] == 0.0).count();
                assert_eq!(after.len() - kept, mine, "{}", house.id);
                gone += before.len() - kept;
                set += mine;
            }
        }
    }
    println!("FRONTS gone={gone} set={set}");
    assert!(gone > 300 && set > 20, "{gone} {set}");
    for (rules, street) in streets() {
        let (mut panes, mut walls) = (0, 0);
        for front in &street.fronts {
            for (_, &[along, foot, width, height, out, _]) in front.windows() {
                assert!(foot > 3.0 && width > 0.4 && height > 0.5);
                let middle = [along, foot + height * 0.5, out];
                if out > 0.0 {
                    panes += 1;
                    let over = covers(street.middle, front, middle);
                    assert_eq!(over, 0, "{} {along}", front.house);
                    // Control: beside the window there is a wall.
                    let beside = [along + width * 0.5 + 0.1, middle[1], out];
                    walls += usize::from(covers(street.middle, front, beside) > 0);
                }
            }
        }
        println!("FRONTS {} panes={panes} walls={walls}", rules.file);
        if rules.panes == 0 {
            assert_eq!(panes, 0, "{} is nailed up", rules.file);
            continue;
        }
        assert!(
            panes > rules.panes && walls * 3 > panes * 2,
            "{panes} {walls}"
        );
    }
}

/// How many triangles the walls of a house have, with the timbers on them: on the wall that its
/// front hangs on, behind the storeys, and in all. And how many square metres they are.
fn drawn(house: &Building, plinth: f32, openings: &[Vec<FacadeOpening>]) -> ([usize; 2], f32) {
    let (base, eave) = building_verticals(house);
    let kind = wall_kind(&house.material);
    let (mut walls, mut timber) = (BTreeMap::new(), MeshData::default());
    let tint = [1.0; 3];
    add_building_walls(
        &mut walls,
        &mut timber,
        house,
        kind,
        base,
        eave,
        plinth,
        tint,
        openings,
        openings,
        &[],
    );
    let (mut behind, mut all, mut area) = (0, 0, 0.0);
    for mesh in walls.values().chain([&timber]) {
        for face in mesh.indices.chunks_exact(3) {
            let corners = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let middle = corners.iter().sum::<Vec3>() / 3.0;
            let [a, b, c] = corners;
            area += (b - a).cross(c - a).length() * 0.5;
            all += 1;
            behind += usize::from(of(&house.id).iter().any(|front| {
                let [along, out] = front.along_and_out(middle.xz());
                front.storeys.iter().any(|&[from, to, foot, head, _]| {
                    out > -0.05
                        && (from + 0.2..to - 0.2).contains(&along)
                        && (foot + 0.6..head - 0.01).contains(&middle.y)
                })
            }));
        }
    }
    ([behind, all], area)
}

/// Does the front of a house have storeys, and not only a gable?
fn has_storeys(id: &str) -> bool {
    of(id).iter().any(|front| !front.storeys.is_empty())
}

/// The wall and the timbers that the storeys of a front hide are not there, and all the others are.
#[test]
fn no_wall_is_drawn_behind_a_front() {
    let plan = plan::load();
    let doors = door_edges();
    for (name, view) in cities() {
        let view = view.as_ref();
        let ground = |at: Vec2| view.map_or(0.0, |view| view.ground(at));
        for (street, rows) in STREETS.iter().zip(rows().chunks_exact(2)) {
            let (mut before, mut after) = ([0; 2], [0; 2]);
            let mut area = [0.0_f32; 2];
            for &Home { house: id, .. } in rows.iter().flatten() {
                let house = plan.buildings.iter().find(|house| house.id == id).unwrap();
                let (base, eave) = building_verticals(house);
                let mut openings = plan_facade_openings(house, doors.get(id).copied(), base, eave);
                wall_up(house, &mut openings, view);
                let openings = cut(house, &openings, view).unwrap_or(openings);
                let lift = view.map_or(0.0, |view| view.town_lift(id));
                let plinth = Foot::new(house, lift, &ground).plinth();
                let (whole, wall) = drawn(house, plinth, &openings);
                let (left, rest) = drawn(house, plinth, &open(house, &openings));
                area = [area[0] + wall, area[1] + rest];
                // The gable that a house of one storey carries out hides no wall.
                let storeys = has_storeys(id);
                assert_eq!(whole[0] > 0, storeys, "{name}: {id} had no wall");
                assert_eq!(left[0], 0, "{name}: {id} has a wall behind its front");
                for k in 0..2 {
                    before[k] += whole[k];
                    after[k] += left[k];
                }
                // Only the walls with a front have a hole.
                let holes = open(house, &openings);
                let more = holes.iter().zip(&openings);
                let more = more.map(|(open, row)| open.len() - row.len());
                let wanted = 0..openings.len();
                let wanted = wanted.map(|k| usize::from(storeys && on_street(house, k)));
                assert!(more.eq(wanted), "{name}: {id}");
            }
            println!(
                "FRONTS {} {name} walls before={before:?} after={after:?} area={area:.1?}",
                street.file
            );
            // Not how many triangles: round a hole the wall that is left is in more pieces, and there
            // can be more of them than were behind the front. A wall that is only cut up is as large
            // as it was, but for the rounding.
            assert!(
                area[0] - area[1] > 1.0,
                "{} {name}: {area:?} m2 of wall",
                street.file
            );
        }
    }
    // Control: a house without a front keeps its wall.
    let other = plan.buildings.iter().find(|house| !fronted(&house.id));
    let other = other.unwrap();
    let openings = vec![Vec::new(); other.polygon.len()];
    assert!(open(other, &openings).iter().all(Vec::is_empty));
}

/// The studs on the wall of a house that its front hangs on: where each of them stands, in
/// centimetres, and how high the highest goes.
fn studs(house: &Building, front: &Front, openings: &[Vec<FacadeOpening>]) -> (BTreeSet<i32>, f32) {
    let (base, eave) = building_verticals(house);
    let (mut walls, mut timber) = (BTreeMap::new(), MeshData::default());
    let kind = wall_kind(&house.material);
    let tint = [1.0; 3];
    add_building_walls(
        &mut walls,
        &mut timber,
        house,
        kind,
        base,
        eave,
        0.65,
        tint,
        openings,
        openings,
        &[],
    );
    let (mut places, mut top) = (BTreeSet::new(), 0.0_f32);
    for face in timber.indices.chunks_exact(3) {
        let corners = [0, 1, 2].map(|k| Vec3::from(timber.positions[face[k] as usize]));
        let at = corners.map(|corner| front.along_and_out(corner.xz()));
        let normal = Vec3::from(timber.normals[face[0] as usize]).xz();
        let bounds = |values: [f32; 3]| {
            let low = values.into_iter().fold(f32::MAX, f32::min);
            (low, values.into_iter().fold(f32::MIN, f32::max))
        };
        let (from, to) = bounds(at.map(|at| at[0]));
        let (low, high) = bounds(corners.map(|corner| corner.y));
        // They are narrow and stand on the stone, 6 cm in from its edge.
        let on_the_wall = normal.dot(front.out) > 0.9 && at.iter().all(|at| at[1] > 0.0);
        if on_the_wall && to - from < 0.12 && (low - 3.06).abs() < 0.005 {
            places.insert(((from + to) * 50.0).round() as i32);
            top = top.max(high);
        }
    }
    (places, top)
}

/// Under its front a wall keeps the timbers that one sees from the street. Where the front has a wall
/// of its own there, they would stand out of the stones over the arches and out of the plaster.
#[test]
fn the_studs_under_a_front_stay() {
    let plan = plan::load();
    let doors = door_edges();
    let (mut found, mut gone) = (0, 0);
    let houses = plan.buildings.iter().filter(|house| has_storeys(&house.id));
    for house in houses {
        let (base, eave) = building_verticals(house);
        let mut openings = plan_facade_openings(house, doors.get(&house.id).copied(), base, eave);
        wall_up(house, &mut openings, None);
        let holes = open(house, &openings);
        for wall in walls(house) {
            let hole = holes[wall.edge].last().unwrap();
            let [(before, high), (after, low)] =
                [&openings, &holes].map(|openings| studs(house, wall.fronts[0], openings));
            if wall.has_its_own() {
                assert!(after.is_empty(), "{}", house.id);
                gone += before.len();
                continue;
            }
            assert_eq!(before, after, "{}", house.id);
            if before.is_empty() {
                continue;
            }
            found += after.len();
            assert!(high > hole.min_y() + 1.0 && low < hole.min_y() + 0.001);
        }
    }
    println!("FRONTS studs={found} gone={gone}");
    assert!(found > 200 && gone > 10, "{found} {gone}");
}

/// The faces of the timbers of a house that look at the street, along its front and over its floor.
fn timbers(
    house: &Building,
    front: &Front,
    openings: &[Vec<FacadeOpening>],
    gates: &[Gate],
) -> Vec<[Vec2; 3]> {
    let (base, eave) = building_verticals(house);
    let (mut walls, mut timber) = (BTreeMap::new(), MeshData::default());
    add_building_walls(
        &mut walls,
        &mut timber,
        house,
        wall_kind(&house.material),
        base,
        eave,
        0.65,
        [1.0; 3],
        openings,
        openings,
        gates,
    );
    let mut faces = Vec::new();
    for face in timber.indices.chunks_exact(3) {
        let corners = [0, 1, 2].map(|k| Vec3::from(timber.positions[face[k] as usize]));
        let normal = Vec3::from(timber.normals[face[0] as usize]).xz();
        let ring = corners.map(|corner| (front.along_and_out(corner.xz()), corner.y));
        if normal.dot(front.out) > 0.9 && ring.iter().all(|([_, out], _)| *out > 0.0) {
            faces.push(ring.map(|([along, _], y)| vec2(along, y)));
        }
    }
    faces
}

/// The beam on the stone storey and the studs over it end at the stones of a high gate.
#[test]
fn no_timber_goes_across_a_gate() {
    let plan = plan::load();
    let doors = door_edges();
    let pieces: Vec<_> = streets().map(|(_, street)| street).collect();
    let (mut high, mut crossed) = (0, 0);
    for (name, view) in cities() {
        let view = view.as_ref();
        let houses = plan.buildings.iter().filter(|house| fronted(&house.id));
        for (house, wall) in
            houses.flat_map(|house| walls(house).into_iter().map(move |wall| (house, wall)))
        {
            let (edge, corner, on) = (wall.edge, wall.corner, wall.on);
            let front = wall.fronts[0];
            let mut gates = gates(house, view);
            gates.retain(|gate| gate.edge == edge);
            // The line round each gate is that of the stones in the file.
            let mut stones = Vec::new();
            for street in &pieces {
                let own = street.fronts.iter().filter(|piece| {
                    piece.house == house.id
                        && piece.edge == edge
                        && piece.kind == Kind::Ground
                        && piece.cities & city(&house.id, view) != 0
                });
                let cut = own.flat_map(|piece| &piece.batches);
                for batch in cut.filter(|batch| batch.name == "cut") {
                    stones.extend(batch.mesh.positions.iter().map(|&[x, y, z]| {
                        let at = street.middle + vec2(x, z);
                        vec2((at - corner).dot(on), y)
                    }));
                }
            }
            for gate in &gates {
                let crown = gate.top(gate.along).unwrap();
                let over = stones.iter().filter(|at| gate.top(at.x).is_some());
                let top = over.map(|at| at.y).fold(f32::MIN, f32::max);
                assert!((top - crown).abs() < 0.05, "{}: {top} {crown}", house.id);
            }
            if wall_kind(&house.material) != WallKind::HalfTimber {
                continue;
            }
            let (base, eave) = building_verticals(house);
            let mut openings =
                plan_facade_openings(house, doors.get(&house.id).copied(), base, eave);
            wall_up(house, &mut openings, view);
            let holes = open(house, &openings);
            let [before, after] =
                [&gates[..0], &gates[..]].map(|gates| timbers(house, front, &holes, gates));
            let mid = front.along_and_out(corner)[0];
            let way = on.dot(front.on());
            for gate in &gates {
                // The beam goes on over the stones that do not reach its middle.
                if gate.sides(3.065).is_none() {
                    continue;
                }
                // Places on the stones and in the way through, 6 cm inside the line round them.
                let mut places = Vec::new();
                for k in -9..=9 {
                    let along = gate.along + gate.half * k as f32 * 0.1;
                    let top = gate.top(along).unwrap() - 0.06;
                    let rows = (0..12).map(|row| 3.0 + row as f32 * 0.1);
                    let rows = rows.filter(|y| *y < top);
                    places.extend(rows.map(|y| vec2(mid + way * along, y)));
                }
                let across = |faces: &[[Vec2; 3]]| {
                    let on = |place: &&Vec2| faces.iter().any(|face| inside(face, **place));
                    places.iter().filter(on).count()
                };
                assert_eq!(across(&after), 0, "{name}: {}", house.id);
                high += 1;
                // Control: without the gates the beam went across.
                crossed += usize::from(across(&before) > 0);
            }
            // Away from the gates every timber is where it was.
            let beside = |faces: &[[Vec2; 3]]| {
                let away = faces.iter().filter(|face| {
                    let low = face.iter().map(|at| at.y).fold(f32::MAX, f32::min);
                    low > 4.3
                });
                away.count()
            };
            assert_eq!(beside(&before), beside(&after), "{name}: {}", house.id);
        }
    }
    println!("FRONTS gates among the timbers: {high}, crossed before {crossed}");
    assert!(high >= 15 && crossed == high, "{crossed} of {high}");
}

fn inside([a, b, c]: &[Vec2; 3], at: Vec2) -> bool {
    let sides = [(a, b), (b, c), (c, a)].map(|(p, q)| (*q - *p).perp_dot(at - *p));
    sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0)
}

/// The course of stone under the plaster of a house ends at the frames of its gates and stalls.
#[test]
fn the_course_of_stone_crosses_no_gate_and_no_stall() {
    let plan = plan::load();
    let doors = door_edges();
    let mut found = 0;
    for (name, view) in cities() {
        let view = view.as_ref();
        let ground = |at: Vec2| view.map_or(0.0, |view| view.ground(at));
        for house in &plan.buildings {
            if !fronted(&house.id) || wall_kind(&house.material) != WallKind::Plaster {
                continue;
            }
            let (base, eave) = building_verticals(house);
            let mut openings =
                plan_facade_openings(house, doors.get(&house.id).copied(), base, eave);
            wall_up(house, &mut openings, view);
            let lift = view.map_or(0.0, |view| view.town_lift(&house.id));
            let top = Foot::new(house, lift, &ground).plinth();
            let laid = [&openings, &stops(house, &openings, view)].map(|stops| {
                let mut stone = MeshData::default();
                gator::add_course(&mut stone, &house.polygon, top, stops);
                stone
            });
            let fronts = of(&house.id).iter();
            for front in fronts.filter(|front| front.cities & city(&house.id, view) != 0) {
                for &[from, to, low, high] in &front.covered {
                    assert!(low < top - 0.1 && top + 0.1 < high, "{name}: {}", house.id);
                    // The faces on this wall that go on inside the frame.
                    let inside = |stone: &MeshData| {
                        let faces = stone.positions.chunks_exact(4).filter(|face| {
                            let at = face
                                .iter()
                                .map(|&[x, _, z]| front.along_and_out(vec2(x, z)));
                            let at: Vec<_> = at.collect();
                            at.iter().all(|at| at[1] > -0.001)
                                && at.iter().any(|at| at[0] < to - COURSE_IN_M - 0.01)
                                && at.iter().any(|at| at[0] > from + COURSE_IN_M + 0.01)
                        });
                        faces.count()
                    };
                    let [before, after] = laid.each_ref().map(inside);
                    assert_eq!(after, 0, "{name}: {} at {from}", house.id);
                    // Control: when it only ended at the openings of the house it went across.
                    assert!(before > 0, "{name}: {} at {from}", house.id);
                    found += 1;
                }
            }
        }
    }
    println!("FRONTS gates and stalls across a course of stone: {found}");
    assert!(found >= 24, "{found}");
}

/// The boards under a window of a front that are seen from the bank: the lowest of them, straight
/// under a place, no farther down than a storey.
fn boards_under(middle: Vec2, front: &Front, [along, high, out]: [f32; 3]) -> Option<f32> {
    let oak = front.batches.iter().filter(|batch| batch.name == "oak");
    let mut lowest = None::<f32>;
    for Batch { mesh, .. } in oak {
        for face in mesh.indices.chunks_exact(3) {
            let corners = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let y = corners[0].y;
            // They lie level, and look down.
            let level = corners.iter().all(|corner| (corner.y - y).abs() < 0.001);
            let down = mesh.normals[face[0] as usize][1] < -0.99;
            if !(level && down && (high - 1.2..high).contains(&y)) {
                continue;
            }
            let ring = corners
                .map(|corner| Vec2::from(front.along_and_out(middle + vec2(corner.x, corner.z))));
            // The joists are narrow, and between them one sees the boards.
            let wide = ring.iter().map(|at| at.x).fold(f32::MIN, f32::max)
                - ring.iter().map(|at| at.x).fold(f32::MAX, f32::min);
            let at = vec2(along, out);
            let side = |k: usize| (ring[(k + 1) % 3] - ring[k]).perp_dot(at - ring[k]);
            let sides = [side(0), side(1), side(2)];
            let over = sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0);
            if over && wide > 0.5 {
                lowest = Some(lowest.map_or(y, |low| low.min(y)));
            }
        }
    }
    lowest
}

#[test]
fn nobody_sees_a_room_from_under_it() {
    for (rules, street) in streets() {
        let (mut found, mut old) = (0, 0);
        for front in street.fronts.iter().filter(|front| !front.panes.is_empty()) {
            let [mut windows, mut rooms] = [MeshData::default(), MeshData::default()];
            glaze_front(&mut windows, &mut rooms, front);
            let panes = front.panes.iter().filter(|pane| pane[4] > 0.0);
            for (&[along, foot, _, _, out, _], room) in panes.zip(rooms.positions.chunks_exact(20))
            {
                let floor = room.iter().map(|at| at[1]).fold(f32::MAX, f32::min);
                let place = [along, foot, out - 0.15];
                let Some(boards) = boards_under(street.middle, front, place) else {
                    continue;
                };
                found += 1;
                assert!(floor > boards, "{}: {floor} under {boards}", front.house);
                // Control: as deep as the rooms of the houses some of them came out below.
                old += usize::from(foot - CHAMBER.below < boards);
            }
        }
        println!("FRONTS {} boards={found} old={old}", rules.file);
        // Across from the masons the sills are too high for that, and across from the moulds there is no window.
        let none = ["across_masons", "across_moulds"].contains(&rules.file);
        assert!(found * 2 > rules.panes || rules.panes == 0, "{found}");
        assert_eq!(old == 0, none, "{}: {old}", rules.file);
    }
}

/// Every window of a front has its glass where the frame is, and its room ends before the house. The
/// wall behind an open gallery stands where that of the house was. There the rooms go in through
/// the hole that the storey fills (`fronts::open`).
#[test]
fn the_glass_is_in_the_frames() {
    /// The frame of a house of timber stands so far out of its wall.
    const FRAME_M: f32 = 0.13;
    let mut galleries = BTreeSet::new();
    let fronts = KNOWN.houses.values().flatten();
    for front in fronts.filter(|front| !front.panes.is_empty()) {
        let [mut windows, mut rooms] = [MeshData::default(), MeshData::default()];
        glaze_front(&mut windows, &mut rooms, front);
        let panes: Vec<_> = front.panes.iter().filter(|pane| pane[4] > 0.0).collect();
        assert_eq!(windows.positions.len(), 4 * panes.len());
        assert_eq!(rooms.positions.len(), 20 * panes.len());
        for (k, &&[along, foot, _, height, out, _]) in panes.iter().enumerate() {
            let corners = windows.positions[4 * k..4 * k + 4].iter();
            let middle = corners.map(|&p| Vec3::from(p)).sum::<Vec3>() / 4.0;
            let wanted = front.place(along, out);
            assert!(middle.xz().distance(wanted) < 0.001);
            assert!((middle.y - foot - height * 0.5).abs() < 0.001);
            assert!(Vec3::from(windows.normals[4 * k]).xz().dot(front.out) > 0.99);
        }
        for (pane, room) in panes.iter().zip(rooms.positions.chunks_exact(20)) {
            let gallery = pane[4] < FRAME_M;
            if gallery {
                galleries.insert(front.house);
            }
            for &[x, y, z] in room {
                let [along, out] = front.along_and_out(vec2(x, z));
                let within = |&[from, to, foot, head, _]: &[f32; 5]| {
                    (from + 0.1..to - 0.1).contains(&along) && (foot..head).contains(&y)
                };
                let clear = if gallery {
                    front.storeys.iter().any(within)
                } else {
                    out > FRAME_M
                };
                assert!(clear, "{} has a room in its wall", front.house);
            }
        }
    }
    // Washing hangs in seven of them, written leaves in one, the beds of the lodgers in two, goods
    // in three, the glass of the guild in one, the wood for the kiln in one and wicks in one. In the last
    // one the sun is kept out with four blinds.
    let wanted = [
        "omb_f0085",
        "omb_f0222",
        "omb_f0249",
        "omb_f0361",
        "omb_f0362",
        "omb_f0368",
        "omb_f0412",
        "omb_f0448",
        "omb_f0458",
        "omb_f0466",
        "omb_i0181",
        "omb_i0186",
        "omb_i0187",
        "omb_i0240",
        "omb_i0350",
        "omb_i0411",
        "omb_i0559",
    ];
    assert_eq!(galleries, BTreeSet::from(wanted));
}

/// The boards of the shops hang under the storeys, and only the one that is left out would hang
/// in them.
#[test]
fn only_one_sign_hung_in_a_front() {
    let doors = door_edges();
    let mut under = 0;
    for house in &plan::load().buildings {
        if !fronted(&house.id) || shop_signs::picture_for(house).is_none() {
            continue;
        }
        if !on_street(house, doors[&house.id]) {
            continue;
        }
        let over_the_door = of(&house.id).iter();
        let over_the_door = over_the_door.filter(|front| front.edge == doors[&house.id]);
        let storeys = over_the_door.flat_map(|front| &front.storeys);
        let lowest = storeys.map(|storey| storey[2]).fold(f32::MAX, f32::min);
        // The arm of a sign, with the joists over it (`shop_signs.rs`).
        assert!(lowest - 0.22 > 3.35, "{}: {lowest}", house.id);
        under += 1;
    }
    println!("FRONTS signs under fronts={under}");
    assert_eq!(under, 17);
}

/// Is this place beyond the edge of the roof of a front, but no farther than its tiles hang?
fn over_the_edge(front: &Front, at: Vec2) -> bool {
    const HANG_M: f32 = 0.04;
    let [along, out] = front.along_and_out(at);
    let beyond = |&[from, to, _, near, far, ..]: &[f32; 7]| {
        (from - along)
            .max(along - to)
            .max(near - out)
            .max(out - far)
    };
    let beyond = front.tents.iter().map(beyond).fold(f32::MAX, f32::min);
    beyond > 0.0 && beyond < HANG_M
}

#[test]
fn the_rain_ends_on_the_fronts() {
    let view = View::terraces();
    for terraced in [false, true] {
        let roofs = Roofs::new(terraced);
        let mut hanging = BTreeSet::new();
        for (rules, street) in streets() {
            let (mut met, mut all) = (0, 0);
            for front in street
                .fronts
                .iter()
                .filter(|front| front.kind == Kind::House)
            {
                let lift = if terraced {
                    view.town_lift(front.house)
                } else {
                    0.0
                };
                let tiles = front.batches.iter().filter(|batch| batch.name == "tile");
                for &[x, y, z] in tiles.flat_map(|batch| &batch.mesh.positions) {
                    // The tiles hang a hair beyond the edges.
                    let at = street.middle + vec2(x, z);
                    let Some(top) = roofs.over(at.x, at.y) else {
                        continue;
                    };
                    // The back of a gable lies in the roof of its own house, and where two fronts meet
                    // at a corner the other one can have its roof there.
                    let back = front.tents.iter().map(|tent| tent[3]).reduce(f32::min);
                    if front.along_and_out(at)[1] < back.unwrap() - HAIR_M {
                        continue;
                    }
                    // Then the rain goes past them, and ends on a lower roof if one is there.
                    if over_the_edge(front, at) {
                        // At a corner it ends on the front of the next wall, which is as high.
                        if y + lift <= top + 0.6 {
                            continue;
                        }
                        // Control: a tile a hand farther out would have no roof of its own.
                        assert!(!over_the_edge(front, at + front.out * 0.1));
                        hanging.insert(front.house);
                        continue;
                    }
                    all += 1;
                    assert!(y + lift < top + 0.6, "{} at {y}, {top}", front.house);
                    met += usize::from((y + lift - top).abs() < 0.6);
                }
            }
            println!(
                "FRONTS {} terraced={terraced} rain={met} of {all}",
                rules.file
            );
            assert!(all > rules.tiles && met * 10 > all * 7, "{met} of {all}");
        }
        // Only the merchant's house has a lower roof under its eaves: that of its hoist.
        let wanted = terraced.then_some("omb_f0361");
        assert_eq!(hanging, BTreeSet::from_iter(wanted));
        // The Cut itself lies in the rain, but for the deck of the bridge.
        let dry = |z: &i32| roofs.over(-213.5, *z as f32).is_some();
        assert_eq!(
            (-170..0).filter(dry).collect::<Vec<_>>(),
            [-120, -119, -118]
        );
    }
}

#[test]
fn both_cities_have_the_same_whole_meshes() {
    let plan = plan::load();
    for (street, rules) in STREETS.iter().zip(&RULES) {
        let [level, terraces] = cities().map(|(_, view)| lengths(street, &plan, view.as_ref()));
        let names = |all: &[Length]| {
            let names = all.iter().map(|length| {
                let far = length
                    .range
                    .as_ref()
                    .is_some_and(|r| r.start_margin.end > 0.0);
                (
                    far,
                    length.material,
                    length.middle.xz().to_array().map(f32::to_bits),
                )
            });
            names.collect::<Vec<_>>()
        };
        assert_eq!(names(&level), names(&terraces), "{}", street.file);
        for all in [level, terraces] {
            let (mut faces, mut shadows, mut corners) = ([0; 2], 0, 0);
            for (length, (far, ..)) in all.iter().zip(names(&all)) {
                let (mesh, name) = (&length.mesh, length.material);
                let count = mesh.positions.len();
                let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
                assert!(count > 0 && others == [count; 3] && length.tangents.len() == count);
                assert!(mesh.indices.iter().all(|k| (*k as usize) < count));
                assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
                let mut turned = 0;
                for face in mesh.indices.chunks_exact(3) {
                    let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
                    let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
                    let normal = normals.sum::<Vec3>();
                    turned += usize::from((b - a).cross(c - a).dot(normal) <= 0.0);
                }
                let triangles = mesh.indices.len() / 3;
                assert!(turned * 500 <= triangles, "{name}: {turned} turned");
                faces[usize::from(far)] += triangles;
                if !far {
                    corners += count;
                    if matches!(name, "oak" | "plaster" | "tile" | "cloth" | "sack") {
                        shadows += triangles;
                    }
                }
            }
            println!(
                "FRONTS {} meshes={} triangles={faces:?} corners={corners} shadows={shadows}",
                street.file,
                all.len()
            );
            assert!(faces[0] > rules.least, "{faces:?}");
            assert!(
                faces[0] <= rules.most[0] && faces[1] <= rules.most[1],
                "{faces:?}"
            );
            assert!(shadows * 10 < faces[0] * 9, "{shadows} in the shadow map");
            assert!(all.len() <= 45, "{} meshes", all.len());
        }
    }
}

/// From far away one sees the simple form, and nothing of the other. It is no larger, and there is
/// one wherever there is anything.
#[test]
fn the_simple_form_takes_over_where_the_other_ends() {
    let plan = plan::load();
    for (street, rules) in STREETS.iter().zip(&RULES) {
        let all = lengths(street, &plan, None);
        let bits = |length: &Length| length.middle.to_array().map(f32::to_bits);
        let places: BTreeSet<_> = all.iter().map(bits).collect();
        for place in places {
            let here = all.iter().filter(|length| bits(length) == place);
            let far = |length: &&Length| {
                let range = length.range.as_ref();
                range.is_some_and(|range| range.start_margin.end > 0.0)
            };
            let (far, near): (Vec<_>, Vec<_>) = here.partition(far);
            assert!(!near.is_empty());
            if rules.most[1] == 0 {
                assert!(far.is_empty());
                continue;
            }
            let change = far[0].range.as_ref().unwrap().start_margin.clone();
            // At once. Dot by dot a street would be a net to one who stands still there.
            assert!(change.is_empty(), "{}: {change:?}", street.file);
            for length in &far {
                let range = length.range.as_ref().unwrap();
                assert!(!range.use_aabb && range.start_margin == change);
                assert!(range.end_margin.start > 10_000.0);
            }
            for length in &near {
                let range = length.range.as_ref().unwrap();
                assert!(!range.use_aabb && range.start_margin == (0.0..0.0));
                assert_eq!(range.end_margin, change);
            }
            let size = |all: &[&Length]| {
                let corners = all.iter().flat_map(|length| &length.mesh.positions);
                let corners = corners.map(|&at| Vec3::from(at));
                corners.fold([Vec3::MAX, Vec3::MIN], |[low, high], at| {
                    [low.min(at), high.max(at)]
                })
            };
            let ([low, high], [near_low, near_high]) = (size(&far), size(&near));
            assert!(low.cmpge(near_low - 0.3).all(), "{low} {near_low}");
            assert!(high.cmple(near_high + 0.3).all(), "{high} {near_high}");
            // It is no smaller either, but for what hangs far out.
            let [far, near] = [high - low, near_high - near_low];
            assert!(
                far.cmpge(near * 0.8).all(),
                "{}: {far} of {near}",
                street.file
            );
            // One who stands in the street sees the near form of all that is around.
            let reach = (near_high - near_low).max_element() * 0.5;
            assert!(change.start > reach + 34.0, "{change:?} {reach}");
        }
    }
}

/// The oak does for what is dark in the simple form, and no face of that is lost.
#[test]
fn what_is_dark_far_away_is_in_the_mesh_of_the_oak() {
    let plan = plan::load();
    let faces = |mesh: &MeshData| mesh.indices.len() / 3;
    let mut dark = 0;
    for street in STREETS.iter().chain(&YARDS) {
        let told = pack::fronts(street.pack, street.name).fronts;
        let own = told.iter().filter(|front| front.cities & LEVEL != 0);
        let mut simple = 0;
        for batch in own.flat_map(|front| &front.simple) {
            simple += faces(&batch.mesh);
            dark += usize::from(batch.name == "dark");
        }
        let all = lengths(street, &plan, None);
        let far = all.iter().filter(|length| {
            let range = length.range.as_ref();
            range.is_some_and(|range| range.start_margin.end > 0.0)
        });
        let far: Vec<_> = far.collect();
        assert!(far.iter().all(|length| length.material != "dark"));
        let drawn: usize = far.iter().map(|length| faces(&length.mesh)).sum();
        assert_eq!(drawn, simple, "{}", street.file);
    }
    assert!(dark > 100, "{dark}");
}

/// In a yard too one sees the near form of all that is around. What stands there may be far from the walls that it is
/// told of, so the distance is not from them.
#[test]
fn a_yard_changes_its_form_far_from_all_that_stands_there() {
    let plan = plan::load();
    let mut found = 0;
    for (name, view) in cities() {
        for yard in &YARDS {
            let change = pack::fronts(yard.pack, yard.name).change;
            if change == 0.0 {
                continue;
            }
            for length in lengths(yard, &plan, view.as_ref()) {
                let places = length.mesh.positions.iter();
                let out = places.map(|&[x, _, z]| vec2(x, z).length());
                let reach = out.fold(0.0, f32::max);
                assert!(change > reach + 34.0, "{name} {}: {reach}", yard.file);
                found += 1;
            }
        }
    }
    assert!(found > 20, "{found}");
}

/// From behind a house with two gables one sees the backs of both over its old roof. The simple form closes
/// them as the other does: without that the sky came through it, seen from the Bellstand.
#[test]
fn no_sky_comes_through_the_gables_from_behind() {
    const STEP_M: f32 = 0.25;
    // The squares over the eaves that a form hides from one who stands behind the house.
    let hidden = |batches: &[Batch], front: &Front, middle: Vec2, over: f32, backs: bool| {
        let mut all = BTreeSet::new();
        for batch in batches {
            for face in seen(&batch.mesh, front, middle) {
                let [a, b, c] = face;
                let upright = (a.z - b.z).abs().max((a.z - c.z).abs()) < 0.01;
                if !backs && batch.name == "tile" && upright {
                    continue;
                }
                let [a, b, c] = face.map(|at| at.xy() / STEP_M);
                // `along` goes to the left of one who looks at the wall, and so to the right of one behind it.
                if (b - a).perp_dot(c - a) <= 1e-6 {
                    continue;
                }
                let low = a.min(b).min(c).ceil().as_ivec2();
                let high = a.max(b).max(c).floor().as_ivec2();
                for x in low.x..=high.x {
                    for y in low.y..=high.y {
                        let at = vec2(x as f32, y as f32);
                        let mut sides = [(a, b), (b, c), (c, a)].into_iter();
                        if at.y * STEP_M > over
                            && sides.all(|(p, q)| (q - p).perp_dot(at - p) >= 0.0)
                        {
                            all.insert([x, y]);
                        }
                    }
                }
            }
        }
        all
    };
    let mut found = 0;
    for (rules, fronts) in streets() {
        for front in &fronts.fronts {
            // A roof with its eaves to the street does not fall to the sides.
            let gables = || front.tents.iter().filter(|tent| tent[6] > 0.0);
            if front.kind != Kind::House || gables().count() < 2 || rules.most[1] == 0 {
                continue;
            }
            let eaves = gables().map(|&[from, to, ridge, _, _, high, slope]| {
                high - slope * (to - ridge).max(ridge - from)
            });
            let over = eaves.fold(f32::MIN, f32::max) + 0.3;
            let near = hidden(&front.batches, front, fronts.middle, over, true);
            let open = |backs| {
                let simple = hidden(&front.simple, front, fronts.middle, over, backs);
                near.difference(&simple).count()
            };
            let all = near.len();
            assert!(all > 20, "{} {}: {all}", rules.file, front.house);
            assert!(open(true) * 10 <= all, "{} {}", rules.file, front.house);
            // Control: without the backs one sees through all of it.
            assert!(open(false) * 10 > all * 8, "{} {}", rules.file, front.house);
            found += 1;
        }
    }
    assert!(found > 70, "{found}");
}

/// The lever builds a street as if it had no fronts.
#[test]
fn a_street_can_be_left_out() {
    let all = Known::without("");
    assert_eq!(all.streets.len(), STREETS.len());
    let left = Known::without("harne_road, the_cut");
    let names: Vec<_> = left.streets.iter().map(|street| street.file).collect();
    let others = [
        "east_cut_to_bell",
        "east_residential_1",
        "cinder_row",
        "needle",
        "cut_to_shambles",
        "crookneck",
        "bellfounder_spur",
        "maren_to_bell",
        "river_west_lane",
        "reed_route",
        "fabric_south_cross",
        "gradine",
        "great_stair",
        "fabric_way_upper",
        "west_approach",
        "fabric_way",
        "bell_approach",
        "cut_to_chain_bridge",
        "cut_to_old_sluice",
        "north_cross_2",
        "cut_by_the_green",
        "way_to_ilvane",
        "bonded_yard",
        "river_cartway",
        "west_field",
        "cinder_west_cross",
        "east_wall_road",
        "across_masons",
        "across_kiln",
        "across_moulds",
        "across_river_gates",
        "across_loads",
        "across_sacks",
        "across_bark",
        "wick_north",
        "west_residential_1",
        "west_residential_2",
        "reed_cross",
        "river_east_lane",
        "eelback",
        "cut_south_mid",
        "river_ward_cross",
        "cut_south_west",
        "west_cut_link",
        "north_east_arc",
        "north_arc_upper",
        "north_inner_wall",
        "north_ring_lower",
        "east_inner_wall",
        "east_ring_lower",
        "south_service",
        "south_service_low",
        "north_service",
        "weigh_north_lane",
        "tallage_to_gradine",
        "needle_foot",
        "apse_lane",
        "east_residential_2",
        "east_wall_upper",
        "east_wall_lower",
        "maren_north_lane",
        "loft_lane",
        "stone_west_spur",
        "sluice_lane",
        "shambles_lane",
    ];
    assert_eq!(names, others);
    assert_eq!(
        left.rows,
        [all.rows[2..4].to_vec(), all.rows[6..].to_vec()].concat()
    );
    for home in all.rows.iter().flatten() {
        let stays = left.rows.iter().flatten().any(|other| other == home);
        assert_eq!(left.houses.contains_key(home.house), stays, "{home:?}");
    }
    let none = Known::without("all");
    assert!(none.streets.is_empty() && none.houses.is_empty() && none.rows.is_empty());
    assert!(none.yards.is_empty() && none.yard_pieces.is_empty());
    let unknown = std::panic::catch_unwind(|| Known::without("harne"));
    assert!(unknown.is_err(), "a street that is not there");
}

/// Washing and beams begin outside the storeys.
#[test]
fn what_hangs_on_a_front_begins_outside_it() {
    let plan = plan::load();
    let mut found = 0;
    for house in plan.buildings.iter().filter(|house| fronted(&house.id)) {
        for front in of(&house.id) {
            for &[from, to, foot, head, out] in &front.storeys {
                let middle = front.place((from + to) * 0.5, -0.8);
                let y = (foot + head) * 0.5;
                assert_eq!(depth(&house.id, middle, [y, y + 0.1]), out);
                // Control: below it there is only the wall, and so there is on the other side.
                assert_eq!(depth(&house.id, middle, [0.5, 1.5]), 0.0);
                let behind = front.place((from + to) * 0.5, -4.0);
                let mut others = of(&house.id).iter();
                if !others.any(|other| other.along_and_out(behind)[1] > -2.5) {
                    assert_eq!(depth(&house.id, behind, [y, y + 0.1]), 0.0);
                }
                found += 1;
            }
        }
    }
    assert!(found > 150, "{found} storeys");
}

/// A house with one storey has only its gable over the street. What is made fast above its wall
/// begins outside that, and its wall is whole.
#[test]
fn a_low_house_carries_out_its_gable_alone() {
    let plan = plan::load();
    let low = plan.buildings.iter().filter(|house| fronted(&house.id));
    let low: Vec<_> = low.filter(|house| !has_storeys(&house.id)).collect();
    let names: BTreeSet<_> = low.iter().map(|house| house.id.as_str()).collect();
    let wanted = [
        "omb_f0003",
        "omb_f0020",
        "omb_f0023",
        "omb_f0024",
        "omb_f0033",
        "omb_f0034",
        "omb_f0065",
        "omb_f0070",
        "omb_f0127",
        "omb_f0128",
        "omb_f0167",
        "omb_f0168",
        "omb_f0218",
        "omb_f0225",
        "omb_f0233",
        "omb_f0234",
        "omb_f0236",
        "omb_f0248",
        "omb_f0257",
        "omb_f0283",
        "omb_f0291",
        "omb_f0292",
        "omb_f0293",
        "omb_f0297",
        "omb_f0299",
        "omb_f0300",
        "omb_f0307",
        "omb_f0315",
        "omb_f0322",
        "omb_f0323",
        "omb_f0329",
        "omb_f0330",
        "omb_f0335",
        "omb_f0338",
        "omb_f0343",
        "omb_f0344",
        "omb_f0356",
        "omb_f0363",
        "omb_f0373",
        "omb_f0408",
        "omb_f0432",
        "omb_f0439",
        "omb_f0442",
        "omb_f0450",
        "omb_f0451",
        "omb_f0452",
        "omb_f0460",
        "omb_i0084",
        "omb_i0099",
        "omb_i0126",
        "omb_i0166",
        "omb_i0234",
        "omb_i0266",
        "omb_i0271",
        "omb_i0313",
        "omb_i0421",
        "omb_i0428",
        "omb_i0437",
        "omb_i0448",
        "omb_i0458",
        "omb_i0469",
        "omb_i0552",
        "omb_i0562",
    ];
    assert_eq!(names, BTreeSet::from(wanted));
    let mut gables = 0;
    for house in low {
        assert_eq!(house.levels, 1, "{}", house.id);
        let (_, eave) = building_verticals(house);
        let openings = vec![Vec::new(); house.polygon.len()];
        assert!(open(house, &openings).iter().all(Vec::is_empty));
        let mut fronts = of(&house.id).iter();
        let front = fronts.find(|front| front.kind == Kind::House).unwrap();
        assert!(!front.tents.is_empty(), "{}", house.id);
        // Fifteen of them have their eaves to the street, and only a roof over the wall.
        let out = front.tents.iter().filter(|tent| tent[6] > 0.0);
        for &[from, to, _, _, far, ..] in out {
            gables += 1;
            let at = |out: f32| front.place((from + to) * 0.5, out);
            let out = far - BROW_M;
            let wanted = if FLUSH.contains(&house.id.as_str()) {
                0.04..0.05
            } else {
                0.6..1.7
            };
            assert!(wanted.contains(&out), "{}: {out}", house.id);
            assert_eq!(depth(&house.id, at(-0.8), [eave + 0.2, eave + 0.4]), out);
            // Control: under the gable there is only the wall, and so there is on the other side.
            assert_eq!(depth(&house.id, at(-0.8), [1.5, 2.8]), 0.0);
            assert_eq!(depth(&house.id, at(-4.0), [eave + 0.2, eave + 0.4]), 0.0);
        }
    }
    assert_eq!(gables, 65);
}

/// How many places of the hole in the wall behind its storeys one sees from the middle of a street, for each
/// house there: past all that its front has, and past only what is neither of oak nor dark.
fn looks_into(file: &str) -> Vec<(&'static str, [usize; 2])> {
    const EYE_M: f32 = 1.6;
    let plan = plan::load();
    let doors = door_edges();
    let street = STREETS.iter().find(|street| street.file == file).unwrap();
    let rules = RULES.iter().find(|rules| rules.file == file).unwrap();
    let Fronts { middle, fronts, .. } = pack::fronts(street.pack, street.name);
    let mut looks = Vec::new();
    for house in plan.buildings.iter().filter(|house| has_storeys(&house.id)) {
        let own = fronts.iter().filter(|front| front.house == house.id);
        let own: Vec<_> = own.filter(|front| front.cities & LEVEL != 0).collect();
        let Some(front) = own.iter().find(|front| front.kind == Kind::House) else {
            continue;
        };
        // What one sees of it, as places along the wall, over the floor and out from the wall.
        let [mut windows, mut rooms] = [MeshData::default(), MeshData::default()];
        glaze_front(&mut windows, &mut rooms, front);
        let mut faces = Vec::new();
        for batch in own.iter().flat_map(|front| &front.batches) {
            faces.extend(seen(&batch.mesh, front, middle).map(|face| (batch.name, face)));
        }
        faces.extend(seen(&windows, front, Vec2::ZERO).map(|face| ("glass", face)));
        let (base, eave) = building_verticals(house);
        let mut openings = plan_facade_openings(house, doors.get(&house.id).copied(), base, eave);
        wall_up(house, &mut openings, None);
        let walls = walls(house);
        let wall = walls.iter().find(|wall| wall.edge == front.edge).unwrap();
        let holes = open(house, &openings);
        let hole = holes[wall.edge].last().unwrap();
        let along = front.along_and_out(wall.corner + wall.on * hole.along)[0];
        let mut through = [0; 2];
        for (row, column) in (0..12).flat_map(|row| (0..24).map(move |column| (row, column))) {
            let part = |k: usize, of: usize| (k as f32 + 0.5) / of as f32;
            let at = vec3(
                along + hole.width * (part(column, 24) - 0.5),
                hole.min_y() + hole.height * part(row, 12),
                0.0,
            );
            for side in [-9.0, -4.0, 0.0, 4.0, 9.0] {
                let eye = vec3(at.x + side, EYE_M, rules.walls);
                let before = faces.iter().filter(|(_, face)| crosses(eye, at, face));
                let before: Vec<_> = before.map(|(name, _)| *name).collect();
                through[0] += usize::from(before.is_empty());
                let other = before.iter().any(|name| !matches!(*name, "oak" | "dark"));
                through[1] += usize::from(!other);
            }
        }
        looks.push((front.house, through));
    }
    println!("FRONTS looks into {file}: {looks:?}");
    looks
}

/// A house of which one half has fallen stands within the Stone Gate, and beside it are houses with
/// open gables and one that is nailed up. Whoever looks past the shores from the street sees boards or
/// a wall, and never the hole behind them.
#[test]
fn nobody_looks_into_the_houses_within_the_gate() {
    const RUIN: &str = "omb_f0064";
    let looks = looks_into("fabric_way");
    assert_eq!(looks.len(), 9);
    for (house, [through, without]) in looks {
        assert_eq!(through, 0, "{house}");
        // Control: without the boards and the dark behind them one looks into the ruin.
        assert!(house != RUIN || without > 200, "{without}");
    }
    // Nobody lives in the half that has fallen, and it has no window.
    let panes = || of(RUIN).iter().flat_map(|front| &front.panes);
    let from = panes().map(|pane| pane[0]).fold(f32::MAX, f32::min);
    let to = panes().map(|pane| pane[0]).fold(f32::MIN, f32::max);
    assert!(from > 0.0 || to < 0.0, "{from} {to}");
}

/// Where the edicts are copied the leaves dry in an open storey, and behind them is a wall.
#[test]
fn nobody_looks_into_the_houses_on_the_way_to_the_bellstand() {
    const COPIED: &str = "omb_i0350";
    let looks = looks_into("bell_approach");
    assert_eq!(looks.len(), 6);
    for (house, [through, without]) in looks {
        assert_eq!(through, 0, "{house}");
        // Control: without the boards of the gallery one looks into the house.
        assert!(house != COPIED || without > 100, "{without}");
    }
}

/// The faces of a mesh, with their corners along a wall, over the floor and out from it.
fn seen<'a>(
    mesh: &'a MeshData,
    front: &'a Front,
    middle: Vec2,
) -> impl Iterator<Item = [Vec3; 3]> + 'a {
    mesh.indices.chunks_exact(3).map(move |face| {
        [0, 1, 2].map(|k| {
            let [x, y, z] = mesh.positions[face[k] as usize];
            let [along, out] = front.along_and_out(middle + vec2(x, z));
            vec3(along, y, out)
        })
    })
}

/// Does a face that is turned to an eye lie between that and a place?
fn crosses(eye: Vec3, at: Vec3, [a, b, c]: &[Vec3; 3]) -> bool {
    let way = at - eye;
    let normal = (*b - *a).cross(*c - *a).normalize_or_zero();
    let facing = normal.dot(way);
    // `along` goes to the left of one who looks at the wall, so the faces are the other way round.
    if facing <= 1e-9 {
        return false;
    }
    let far = normal.dot(*a - eye) / facing;
    if !(0.0..1.0).contains(&far) {
        return false;
    }
    let on = eye + way * far;
    [(a, b), (b, c), (c, a)]
        .into_iter()
        .all(|(p, q)| (*q - *p).cross(on - *p).dot(normal) >= -1e-5)
}

/// The tallies of the lime carts, the hatch for the lime, the ladder of the ward and the drawings of a
/// child are flat on walls that the city builds as ever, and cover none of their windows.
#[test]
fn nothing_on_the_shed_of_the_warden_is_over_a_window() {
    let yard = &YARDS[1];
    let Fronts { middle, fronts, .. } = pack::fronts(yard.pack, yard.name);
    let houses: BTreeSet<_> = fronts.iter().map(|front| front.house).collect();
    assert_eq!(houses, BTreeSet::from(["omb_f0370", "omb_f0371"]));
    let plan = plan::load();
    let doors = door_edges();
    let over = |shift: f32| {
        let mut over = 0;
        for front in &fronts {
            let house = house(&plan, front);
            let (base, eave) = building_verticals(house);
            let door = doors.get(&house.id).copied();
            let openings = plan_facade_openings(house, door, base, eave);
            let ring = &house.polygon;
            let [corner, next] =
                [0, 1].map(|k| Vec2::from_array(ring[(front.edge + k) % ring.len()]));
            let on = (next - corner).normalize();
            assert!(!openings[front.edge].is_empty(), "{}", front.house);
            for window in &openings[front.edge] {
                let centre = front.along_and_out(corner + on * window.along)[0];
                over += corners(middle, front)
                    .filter(|at| {
                        let [along, _] = front.along_and_out(at.xz());
                        (along + shift - centre).abs() < window.width * 0.5
                            && (at.y - window.center_y).abs() < window.height * 0.5
                    })
                    .count();
            }
        }
        over
    };
    assert_eq!(over(0.0), 0);
    // Control: a step to the side they would be.
    assert!(over(1.5) > 0);
    for front in &fronts {
        assert!(front.kind == Kind::Stand && front.tents.is_empty());
        assert!(!fronted(front.house), "{}", front.house);
        for at in corners(middle, front) {
            let out = front.along_and_out(at.xz())[1];
            // No farther out than an open shutter, for people walk close along the walls.
            assert!((-0.01..0.135).contains(&out), "{}: {out}", front.house);
        }
    }
}

/// What is set before these houses is no front: the city builds the houses as ever. The rain ends on what has
/// a roof there, the lever leaves all of it out, and it has its simple form for whoever is far away.
#[test]
fn the_yards_leave_their_houses_as_they_are() {
    // The gallery of the inn and the eaves over the candles, the lofts of the store and that of the bencher,
    // and the gallery with the cradle.
    leaves_its_houses(
        "wool_yards",
        &["omb_f0230", "omb_f0231", "omb_f0336", "omb_i0245"],
        3,
        [10_000..=25_000, 100..=1_000],
    );
    leaves_its_houses(
        "green_stores",
        &["omb_f0020", "omb_i0389"],
        3,
        [6_000..=12_000, 50..=500],
    );
    leaves_its_houses("ilvane_nursery", &["omb_i0379"], 1, [800..=2_000, 20..=200]);
    // The roof of the gate, and that of the shed in three lengths.
    leaves_its_houses(
        CLOSE,
        &["omb_f0290", "omb_f0293"],
        4,
        [40_000..=60_000, 500..=2_500],
    );
    for id in ["omb_f0230", "omb_f0231", "omb_i0379"] {
        assert!(!fronted(id), "{id}");
    }
}

/// So does what stands along the foot of the wall of the city, all the way round. The walls of those houses
/// are askew to it, and so its roofs are told in strips. Each stretch keeps to what the plan gave it: at most 15,000
/// triangles close by and 1,000 far away.
#[test]
fn what_stands_by_the_wall_leaves_the_houses_as_they_are() {
    /// The file, the house that it is told by, its strips of roof, and the least that it is drawn with close by.
    const PLACES: [(&str, &str, usize, usize); 32] = [
        ("wall_masons", "omb_f0246", 16, 9_000),
        ("wall_stone_gate", "omb_i0246", 11, 6_000),
        ("wall_wheels", "omb_i0037", 5, 7_000),
        ("wall_kiln", "omb_i0358", 11, 10_000),
        ("wall_muster", "omb_i0566", 22, 6_500),
        ("wall_sleeper", "omb_i0406", 5, 2_500),
        ("wall_fire", "omb_i0428", 1, 2_500),
        ("wall_moulds", "omb_i0204", 6, 11_000),
        ("wall_rakers", "omb_i0445", 1, 6_500),
        ("wall_bakers", "omb_i0248", 3, 10_000),
        ("wall_leases", "omb_i0525", 2, 8_000),
        ("wall_low_leases", "omb_i0166", 1, 5_000),
        ("wall_river_gates", "omb_i0357", 4, 7_000),
        // In the south, the west and the north-west corner.
        ("wall_reed", "omb_i0303", 9, 4_500),
        ("wall_boat", "omb_f0369", 0, 2_000),
        ("wall_bark", "omb_i0007", 9, 10_000),
        ("wall_watch", "omb_f0367", 14, 3_000),
        ("wall_river", "omb_i0466", 0, 9_000),
        ("wall_loads", "omb_i0261", 11, 6_500),
        ("wall_barrow", "omb_i0520", 1, 3_000),
        ("wall_yarn", "omb_i0106", 0, 1_000),
        ("wall_byre", "omb_f0351", 5, 4_000),
        ("wall_corner", "omb_i0557", 7, 4_500),
        ("wall_west", "omb_i0298", 14, 2_000),
        ("wall_mended", "omb_i0361", 0, 1_000),
        ("wall_alley", "omb_i0429", 0, 2_500),
        ("wall_ovens", "omb_i0031", 0, 3_500),
        ("wall_saddles", "omb_i0545", 10, 5_000),
        ("wall_shores", "omb_f0252", 6, 4_000),
        ("wall_stair", "omb_i0301", 15, 9_000),
        ("wall_slips", "omb_i0510", 6, 9_500),
        ("wall_sacks", "omb_i0016", 4, 9_000),
    ];
    for (file, house, roofs, least) in PLACES {
        leaves_its_houses(file, &[house], roofs, [least..=15_000, 20..=1_000]);
    }
    let by_the_wall = YARDS.iter().filter(|yard| yard.file.starts_with(WALL));
    assert_eq!(by_the_wall.clone().count(), PLACES.len());
    let plan = plan::load();
    for yard in by_the_wall {
        let middle = pack::fronts(yard.pack, yard.name).middle;
        for length in lengths(yard, &plan, None) {
            // The simple form takes over so far from here, and not from the house across the lane.
            assert_eq!(length.middle.xz(), middle, "{}", yard.file);
            let change = length.range.map(|range| {
                let [start, end] = [range.start_margin.end, range.end_margin.start];
                // From far away none of it is seen any more.
                assert!(start == 0.0 || end == WALL_GONE_M, "{}: {end}", yard.file);
                if start > 0.0 { start } else { end }
            });
            // And so far that nobody sees it from less than 45 m, wherever in the yard the thing stands.
            assert!(change.is_none_or(|change| change >= 90.0), "{}", yard.file);
        }
    }
}

/// The houses of a yard, how many roofs it has in a city, and how many triangles, close by and far away.
fn leaves_its_houses(
    file: &str,
    wanted: &[&str],
    roofs_there: usize,
    triangles: [RangeInclusive<usize>; 2],
) {
    let yard = YARDS.iter().find(|yard| yard.file == file).unwrap();
    let Fronts { middle, fronts, .. } = pack::fronts(yard.pack, yard.name);
    let houses: BTreeSet<_> = fronts.iter().map(|front| front.house).collect();
    assert!(houses.iter().eq(wanted), "{file}: {houses:?}");
    for front in &fronts {
        let own = front.kind == Kind::Stand && front.storeys.is_empty() && front.panes.is_empty();
        assert!(own && front.covered.is_empty(), "{}", front.house);
        assert!(!front.simple.is_empty(), "{}", front.house);
    }
    let view = View::terraces();
    for (terraced, roofs) in [false, true].map(|city| (city, Roofs::new(city))) {
        let mut dry = 0;
        let city = if terraced { TERRACES } else { LEVEL };
        for front in fronts.iter().filter(|front| front.cities & city != 0) {
            let lift = if terraced {
                view.town_lift(front.house)
            } else {
                0.0
            };
            for &[from, to, _, _, far, high, _] in &front.tents {
                let at = front.place((from + to) * 0.5, far - 0.3);
                let over = roofs.over(at.x, at.y);
                assert!(
                    over.is_some_and(|over| (over - lift - high).abs() < 0.01),
                    "{at}"
                );
                // Control: before it, it rains.
                let before = front.place((from + to) * 0.5, far + 1.5);
                assert!(roofs.over(before.x, before.y).is_none(), "{before}");
                dry += 1;
            }
        }
        assert_eq!(dry, roofs_there, "{file}");
    }
    assert_eq!(Known::without("the_cut").yards.len(), YARDS.len());
    let left = Known::without(file);
    assert_eq!(left.yards.len(), YARDS.len() - 1);
    let mut pieces = left.yard_pieces.iter();
    assert!(!pieces.any(|piece| houses.contains(piece.house)));
    assert_eq!(left.streets.len(), STREETS.len());
    // They are drawn in both cities, and what is on the ground there only in its own.
    let plan = plan::load();
    for (name, view) in cities() {
        let all = lengths(yard, &plan, view.as_ref());
        let far = |length: &&Length| {
            let range = length.range.as_ref();
            range.is_some_and(|range| range.start_margin.end > 0.0)
        };
        let count = |all: Vec<&Length>| -> usize {
            all.iter().map(|length| length.mesh.indices.len() / 3).sum()
        };
        let (far, near): (Vec<_>, Vec<_>) = all.iter().partition(far);
        let [near, far] = [count(near), count(far)];
        println!("FRONTS {file} {name} triangles={near} far={far}");
        assert!(triangles[0].contains(&near) && triangles[1].contains(&far));
        let high = all.iter().flat_map(|length| {
            let up = length.middle;
            length
                .mesh
                .positions
                .iter()
                .map(move |&at| Vec3::from(at) + up)
        });
        let mut away = high.map(|at| at.xz().distance(middle));
        assert!(away.all(|away| away < 45.0), "{name}");
    }
}

const NETS: [(&str, &[u8]); 2] = [
    (
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    ),
    (
        include_str!("../../../assets/world/terraces/navigation.json"),
        include_bytes!("../../../assets/world/terraces/navigation.bin"),
    ),
];

/// The house, the outline on the map, and the foot and the top over the floor of the house.
type Solid = (&'static str, Vec<[f32; 2]>, [f32; 2]);

/// The solids of a street with this word.
fn solids(street: &Street, word: &str, trial: Option<&View>) -> Vec<Solid> {
    let lines = told(street, word).filter(|line| line.cities & city(line.house, trial) != 0);
    let solids = lines.map(|line| {
        let (ring, y) = prism(&line.numbers);
        (line.house, ring, y)
    });
    solids.collect()
}

/// Whatever people have put out on a street.
fn put_out(street: &Street, trial: Option<&View>) -> Vec<Solid> {
    solids(street, "thing", trial)
}

/// How far a place is from an outline, and 0 in it.
fn from_ring(at: Vec2, ring: &[[f32; 2]]) -> f32 {
    if point_in_polygon(at, ring) {
        return 0.0;
    }
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let near = sides.map(|(&a, &b)| segment_distance_squared(at, a.into(), b.into()).sqrt());
    near.fold(f32::MAX, f32::min)
}

/// Does the player stand in this outline here? They are a square, and never turn with the street
/// (`PLAYER_HALF_SIZE` with its skin).
fn touches(at: Vec2, ring: &[[f32; 2]]) -> bool {
    const HALF: f32 = 0.352;
    let corners = || ring.iter().copied().map(Vec2::from_array);
    let sides = corners().zip(corners().cycle().skip(1));
    let mut ways = sides.map(|(a, b)| (b - a).perp()).chain([Vec2::X, Vec2::Y]);
    ways.all(|way| {
        let reach = HALF * (way.x.abs() + way.y.abs());
        let along = corners().map(|corner| way.dot(corner - at));
        let (low, high) = along.fold((f32::MAX, f32::MIN), |(a, b), u| (a.min(u), b.max(u)));
        low < reach && high > -reach
    })
}

/// The close in the north east, between the houses. There the leaves and the grass, and nothing else, are of
/// the plaster of the city, which one sees from both sides. They stop nobody.
const CLOSE: &str = "parish_close";
/// How the files begin of what stands along the foot of the wall of the city. The leaves are like those in the close, and the
/// cloth is washing on lines, which one walks through.
const WALL: &str = "wall_";
/// How high the player steps.
const STEP_M: f32 = 0.22;

/// The corners of a piece that are no leaf and no grass, and no washing.
fn hard(street: &Street, middle: Vec2, front: &Front) -> impl Iterator<Item = Vec3> {
    let soft: &'static [&'static str] = match street.file {
        CLOSE => &["plaster"],
        file if file.starts_with(WALL) => &["plaster", "cloth"],
        _ => &[],
    };
    let all = front.batches.iter();
    let all = all.filter(move |batch| !soft.contains(&batch.name));
    let all = all.flat_map(|batch| &batch.mesh.positions);
    all.map(move |&[x, y, z]| vec3(middle.x + x, y, middle.y + z))
}

/// Whatever a front has low over the ground and farther out than a hand is in one of the solids.
#[test]
fn what_stands_on_the_street_stops_a_body() {
    let mut found = 0;
    for street in STREETS.iter().chain(&YARDS) {
        if street.file == GUILD_WALL {
            // It hangs on the wall across the way from its house, and has a test of its own.
            continue;
        }
        let Fronts { middle, fronts, .. } = pack::fronts(street.pack, street.name);
        for (name, view) in cities() {
            let view = view.as_ref();
            let things = put_out(street, view);
            // The two stairs that one can go up on the wall, with their rails and gates.
            let stairs = solids(street, "step", view);
            for front in fronts.iter().filter(|front| front.kind == Kind::Stand) {
                if front.cities & city(front.house, view) == 0 {
                    continue;
                }
                let lift = view.map_or(0.0, |view| view.town_lift(front.house));
                let half = 0.5 * street_wall(front);
                for at in hard(street, middle, front) {
                    let [along, out] = front.along_and_out(at.xz());
                    let ground = view.map_or(0.0, |view| view.ground(at.xz())) - lift;
                    let steps = street.file == CLOSE || street.file.starts_with(WALL);
                    if steps && at.y - ground < STEP_M {
                        // The flags round the well, and the line that they measure with. By the wall it is
                        // the foot of a heap.
                        continue;
                    }
                    // Flat on this wall, or on the one round the corner.
                    let flat = if out < 0.0 {
                        along.abs() < half + FLAT_M
                    } else {
                        out < FLAT_M
                    };
                    if flat || at.y - ground > CLEAR_M - 0.02 {
                        continue;
                    }
                    let stops = things.iter().any(|(house, ring, [low, high])| {
                        *house == front.house
                            && from_ring(at.xz(), ring) < 0.01
                            && (low - 0.01..high + 0.01).contains(&at.y)
                    });
                    // Their rails are a hand thicker than what stops a body, and the iron of a gate is over one's head.
                    let of_a_stair = stairs.iter().any(|(_, ring, [low, high])| {
                        let far = from_ring(at.xz(), ring);
                        far < 0.1 && (low - 0.01..high + 0.01).contains(&at.y)
                            || far < 0.01 && at.y - ground > 2.1
                    });
                    assert!(stops || of_a_stair, "{name}: {} at {along} {out} {}", front.house, at.y);
                    found += 1;
                }
            }
        }
    }
    println!("FRONTS corners that stand on the street: {found}");
    assert!(found > 5_000, "{found}");
}

/// The gate of the close stands open. One goes in there to the wall with the hives, past it on the north, and through
/// the lane on the south, where the shed for the wood is.
#[test]
fn one_goes_in_at_the_gate_of_the_close_and_round_it() {
    let yard = YARDS.iter().find(|yard| yard.file == CLOSE).unwrap();
    for (name, view) in cities() {
        let things = put_out(yard, view.as_ref());
        assert!(things.len() > 25, "{name}: {}", things.len());
        let free = |at: Vec2| !things.iter().any(|(_, ring, _)| touches(at, ring));
        let ways: [&[[f32; 2]]; 4] = [
            // Where Grigor Pike begins his day, and out by the gate.
            &[
                [218.75, -243.25],
                [224.0, -247.5],
                [236.75, -246.3],
                [237.35, -249.75],
            ],
            &[
                [238.2, -256.0],
                [237.35, -249.75],
                [236.4, -244.0],
                [239.4, -239.6],
                [239.7, -231.0],
            ],
            &[[240.5, -253.5], [243.4, -249.0], [244.2, -229.5]],
            &[
                [228.0, -258.5],
                [215.4, -254.6],
                [210.2, -241.0],
                [206.2, -224.0],
                [203.6, -203.0],
            ],
        ];
        for way in ways {
            for pair in way.windows(2) {
                let [from, to] = [pair[0], pair[1]].map(Vec2::from);
                for step in 0..=100 {
                    let at = from.lerp(to, step as f32 / 100.0);
                    assert!(free(at), "{name}: {at}");
                }
            }
        }
        // Control: beside the gate there is the wall, on both sides.
        assert!(!free(vec2(240.6, -248.0)) && !free(vec2(233.0, -250.8)));
    }
}

/// The masters of the glaziers have their lights on the wall of the terrace under the Dawn Bearer.
const GUILD_WALL: &str = "dawn_bearer_wall";

/// The corners of that wall in the plan, as in `terrain/walls.tsv`.
const UNDER_THE_BEARER: [Vec2; 4] = [
    vec2(-111.0, 194.0),
    vec2(-72.01, 208.51),
    vec2(-54.27, 219.77),
    vec2(-33.0, 220.0),
];

/// Everything there is flat on the wall or over the heads of people, so that nothing of it has to stop a
/// body. In the level city there is no wall, and nothing hangs in the air.
#[test]
fn the_lights_of_the_guild_hang_on_their_wall() {
    /// Half the breadth of the wall.
    const HALF: f32 = 0.25;
    let wall = YARDS.iter().find(|yard| yard.file == GUILD_WALL).unwrap();
    assert!(wall.told.is_empty());
    let Fronts { middle, fronts, .. } = pack::fronts(wall.pack, wall.name);
    let view = View::terraces();
    let [mut flat, mut over, mut lights] = [0; 3];
    for front in &fronts {
        // The two houses that stand over it.
        assert!(["omb_f0136", "omb_i0165"].contains(&front.house));
        assert_eq!(front.cities, TERRACES);
        assert!(front.kind == Kind::Stand && front.tents.is_empty() && !front.simple.is_empty());
        let lift = view.town_lift(front.house);
        for at in corners(middle, front) {
            // How far out from the face of the nearest stretch, and which way that is.
            let stretches = UNDER_THE_BEARER.windows(2).map(|ends| {
                let way = (ends[1] - ends[0]).normalize();
                let past = way.dot(at.xz() - ends[0]);
                let on = past.clamp(0.0, ends[0].distance(ends[1]));
                let foot = ends[0] + way * on;
                (
                    foot.distance(at.xz()),
                    way.perp().dot(at.xz() - foot),
                    foot,
                    way.perp(),
                )
            });
            let near = stretches.min_by(|a, b| a.0.total_cmp(&b.0));
            let (_, out, foot, away) = near.unwrap();
            let out = out - HALF;
            let street = view.ground(foot + away * (HALF + 0.7)) - lift;
            let high = at.y - street;
            assert!(high > -0.1, "{at} is {high} over the street");
            if out < FLAT_M {
                flat += 1;
                // Only the awning goes over the court, over the heads of those who stand there.
                let court = view.ground(foot - away * (HALF + 0.7)) - lift;
                assert!(out > -0.15 || at.y - court > CLEAR_M - 0.7, "{at} {out}");
                lights += usize::from(high > 2.0 && out > 0.08);
            } else {
                assert!(
                    high > CLEAR_M && out < 1.6,
                    "{at} is {out} out and {high} up"
                );
                over += 1;
            }
        }
    }
    println!("FRONTS {GUILD_WALL} flat={flat} over={over} lights={lights}");
    assert!(flat > 10_000 && over > 1_000 && lights > 1_000);
    let left = Known::without(GUILD_WALL);
    assert_eq!(left.yards.len(), YARDS.len() - 1);
}

/// The gates of the gardens and of the byre by the wall stand open wide enough to go in at. That of the sty does not.
#[test]
fn one_goes_in_at_the_gates_by_the_wall() {
    /// The file, the way in, and a place in the fence beside it.
    type Way = (&'static str, &'static [[f32; 2]], [f32; 2]);
    let ways: [Way; 15] = [
        (
            "wall_stone_gate",
            &[[332.5, 5.9], [339.3, 7.8], [340.2, 15.3]],
            [343.7, 9.4],
        ),
        (
            "wall_rakers",
            &[[95.5, -447.2], [102.5, -451.6], [105.2, -459.4]],
            [112.4, -460.6],
        ),
        (
            "wall_leases",
            &[
                [-63.6, -447.2],
                [-66.9, -450.0],
                [-67.0, -453.6],
                [-64.6, -456.1],
            ],
            [-64.7, -451.8],
        ),
        (
            "wall_leases",
            &[[-74.6, -446.9], [-77.4, -449.4], [-78.0, -457.0]],
            [-72.6, -451.1],
        ),
        (
            "wall_low_leases",
            &[
                [-110.6, -446.2],
                [-113.1, -449.2],
                [-113.1, -450.0],
                [-114.3, -459.3],
            ],
            [-109.6, -451.1],
        ),
        (
            "wall_low_leases",
            &[
                [-120.6, -446.1],
                [-122.9, -449.4],
                [-123.2, -451.2],
                [-122.9, -453.9],
                [-120.7, -456.1],
            ],
            [-119.7, -451.3],
        ),
        // The yard of the Stone House, the leases in the north-west, and what is behind a fence in the south.
        (
            "wall_river",
            &[[-335.8, -38.2], [-343.2, -37.6]],
            [-339.2, -42.5],
        ),
        (
            "wall_slips",
            &[[318.0, 290.6], [328.9, 291.5], [330.1, 290.4]],
            [321.3, 296.4],
        ),
        (
            "wall_slips",
            &[[319.0, 278.4], [325.0, 279.0], [330.4, 285.9]],
            [322.3, 284.3],
        ),
        (
            "wall_slips",
            &[[320.0, 266.3], [331.3, 267.2], [332.1, 266.2]],
            [323.3, 272.3],
        ),
        (
            "wall_sacks",
            &[[322.7, 235.2], [334.1, 235.9], [334.7, 235.4]],
            [326.4, 241.2],
        ),
        (
            "wall_sacks",
            &[[323.7, 223.0], [334.7, 223.9], [335.8, 223.0]],
            [327.4, 229.0],
        ),
        (
            "wall_corner",
            &[[-320.9, 303.3], [-328.9, 304.6]],
            [-326.5, 297.9],
        ),
        (
            "wall_byre",
            &[[-328.3, 176.5], [-337.0, 177.0], [-337.3, 176.8]],
            [-334.0, 171.1],
        ),
        (
            "wall_stair",
            &[
                [288.0, 325.9],
                [287.8, 331.6],
                [281.9, 332.8],
                [280.7, 334.3],
            ],
            [282.5, 329.9],
        ),
    ];
    for (name, view) in cities() {
        for (file, way, fence) in ways {
            let yard = YARDS.iter().find(|yard| yard.file == file).unwrap();
            let things = put_out(yard, view.as_ref());
            let free = |at: Vec2| !things.iter().any(|(_, ring, _)| touches(at, ring));
            for pair in way.windows(2) {
                let [from, to] = [pair[0], pair[1]].map(Vec2::from);
                for step in 0..=100 {
                    let at = from.lerp(to, step as f32 / 100.0);
                    assert!(free(at), "{name} {file}: {at}");
                }
            }
            // Control: beside the gate there is the fence.
            assert!(!free(fence.into()), "{name} {file}: {fence:?}");
        }
    }
}

/// What people have in the lane under the Cut is only there in the city that climbs. In the other one
/// it would stand in the middle of the way.
#[test]
fn the_lane_has_its_things_where_there_is_a_lane() {
    let street = STREETS
        .iter()
        .find(|street| street.file == "cut_to_shambles");
    let count = |word| cities().map(|(_, view)| solids(street.unwrap(), word, view.as_ref()).len());
    assert_eq!(count("thing"), [0, 8]);
}

/// The merchant's hoist goes out over the stair only where there is one, and a wall that carries it.
/// Its posts go down into that wall, its cask hangs high over the street below, and it is dry
/// under its roof.
#[test]
fn the_hoist_stands_on_the_wall_of_the_terrace() {
    let mut streets = STREETS.iter();
    let street = streets.find(|street| street.file == "river_west_lane");
    let street = street.unwrap();
    let Fronts { middle, fronts, .. } = pack::fronts(street.pack, street.name);
    let hoists = fronts
        .iter()
        .filter(|front| front.kind == Kind::Stand && !front.tents.is_empty());
    let hoists: Vec<_> = hoists.collect();
    let [hoist] = hoists[..] else {
        panic!("{} hoists", hoists.len());
    };
    assert_eq!((hoist.house, hoist.cities), ("omb_f0361", TERRACES));
    let view = View::terraces();
    let ground = |at: Vec2| view.ground(at) - view.town_lift(hoist.house);
    let mut posts = solids(street, "thing", Some(&view));
    posts.retain(|(house, ..)| *house == hoist.house);
    assert_eq!(posts.len(), 3);
    let mut farthest = 0.0_f32;
    for (_, ring, [low, high]) in &posts {
        let corners = ring.iter().map(|&corner| Vec2::from_array(corner));
        let crown = corners.clone().map(ground).fold(f32::MIN, f32::max);
        assert!(
            *low < crown + 0.05 && *high > crown + CLEAR_M,
            "{low} {crown}"
        );
        let out = corners.map(|corner| hoist.along_and_out(corner)[1]);
        farthest = out.fold(farthest, f32::max);
    }
    let beyond = corners(middle, hoist)
        .filter(|at| hoist.along_and_out(at.xz())[1] > farthest + 0.2)
        .map(|at| at.y - ground(at.xz()));
    let free = beyond.fold(f32::MAX, f32::min);
    println!("FRONTS the cask hangs {free} over the street");
    assert!(free > LOAD_M && free < 9.0, "{free}");
    let [level, terraces] = [false, true].map(Roofs::new);
    for &[from, to, _, near, far, ..] in &hoist.tents {
        let at = hoist.place((from + to) * 0.5, (near.max(2.5) + far) * 0.5);
        assert!(terraces.over(at.x, at.y).is_some(), "{at}");
        // Control: in the level city it rains on the street there.
        assert!(level.over(at.x, at.y).is_none(), "{at}");
    }
}

/// How broad the wall is that a front hangs on.
fn street_wall(front: &Front) -> f32 {
    let plan = plan::load();
    let ring = &house(&plan, front).polygon;
    let [a, b] = [0, 1].map(|k| Vec2::from_array(ring[(front.edge + k) % ring.len()]));
    a.distance(b)
}

/// Nobody's way goes through it, in either city, nor does the way to a place where somebody stands.
#[test]
fn what_stands_on_the_street_is_in_nobodys_way() {
    /// Whoever walks keeps to the right, by up to this share of the room beside the way.
    const LANE: f64 = 0.7;
    for ((name, view), (json, bits)) in cities().into_iter().zip(NETS) {
        let nav = NavData::from_parts(json, bits).unwrap();
        let things = STREETS
            .iter()
            .chain(&YARDS)
            .flat_map(|street| put_out(street, view.as_ref()));
        let rings: Vec<_> = things.map(|(_, ring, _)| ring).collect();
        assert!(rings.len() > 25, "{name}: {}", rings.len());
        let xz = |p: [f64; 2]| vec2(p[0] as f32, p[1] as f32);
        let near = |p: Vec2| rings.iter().any(|ring| p.distance(ring[0].into()) < 20.0);
        let clear = |a: Vec2, b: Vec2, room: f32, who: &str| {
            let steps = (a.distance(b) / 0.2).ceil().max(1.0) as usize;
            for at in (0..=steps).map(|k| a.lerp(b, k as f32 / steps as f32)) {
                let free = rings.iter().map(|ring| from_ring(at, ring));
                let free = free.fold(f32::MAX, f32::min);
                assert!(
                    free >= room,
                    "{name}: {who} at {at} has {free} and not {room}"
                );
            }
        };
        let (mut ways, mut places) = (0, 0);
        for (node, edges) in nav.adjacency().iter().enumerate() {
            let from = xz(nav.node_xz(node));
            for edge in edges.iter().filter(|edge| edge.to > node) {
                let to = xz(nav.node_xz(edge.to));
                if near(from) || near(to) {
                    let room = LANE * (edge.half_width_m - 0.35).max(0.0) + 0.35;
                    clear(from, to, room as f32, "a walker");
                    ways += 1;
                }
            }
        }
        for patch in &nav.resident_places().patches {
            let spots: Vec<Vec2> = patch.spots.iter().map(|spot| xz(spot.xz)).collect();
            if !near(spots[0]) {
                continue;
            }
            for spot in &spots {
                clear(*spot, *spot, 0.4, &patch.id);
                clear(spots[0], *spot, 0.36, &patch.id);
                places += 1;
            }
            for path in [&patch.graph_path, &patch.home_path] {
                for pair in path.windows(2) {
                    clear(xz(pair[0]), xz(pair[1]), 0.36, &patch.id);
                }
            }
        }
        println!(
            "FRONTS {name} things={} ways={ways} places={places}",
            rings.len()
        );
        assert!(ways > 20 && places > 20, "{name}: {ways} {places}");
    }
}

/// The player walks in through every arch and up to the bench, and nowhere else into the house.
#[test]
fn one_can_walk_into_a_workshop() {
    /// How high the player is, and how high they step.
    const TALL: f32 = 1.8;
    const STEP: f32 = 0.22;
    let plan = plan::load();
    let mut rooms = 0;
    for (name, view) in cities() {
        let view = view.as_ref();
        for front in KNOWN.houses.values().flatten() {
            if front.cities & city(front.house, view) == 0 {
                continue;
            }
            let house = house(&plan, front);
            let lift = view.map_or(0.0, |view| view.town_lift(front.house));
            for [along, floor, width, height] in front.workshops() {
                let street = STREETS.iter().find(|street| {
                    let mut shells = told(street, "shell");
                    shells.any(|line| line.house == front.house)
                });
                let mut all = solids(street.unwrap(), "shell", view);
                all.extend(solids(street.unwrap(), "thing", view));
                let own = all.iter().filter(|(house, ..)| *house == front.house);
                let own: Vec<_> = own.collect();
                // Does a body that stands on this height meet anything here?
                let meets = |at: Vec2, foot: f32| {
                    own.iter().any(|(_, ring, [low, high])| {
                        touches(at, ring) && *low < foot + TALL && *high > foot + STEP
                    })
                };
                for step in 0..=21 {
                    let at = front.place(along, 1.6 - 0.1 * step as f32);
                    assert!(
                        !meets(at, floor),
                        "{name}: {} {along} at {step}",
                        front.house
                    );
                }
                // Control: beside the opening there is the wall.
                let beside = front.place(along + width * 0.5 + 0.1, 0.0);
                assert!(meets(beside, floor), "{name}: {} {along}", front.house);
                assert!(meets(front.place(along, -3.0), floor));
                assert!(height > 2.2, "{name}: {} is {height} high", front.house);
                // The floor is a step over the street at most, and the land does not come through it.
                if let Some(view) = view {
                    let ground = |out: f32| view.ground(front.place(along, out)) - lift;
                    assert!(floor - ground(0.3) < STEP, "{} {along}", front.house);
                    for out in [-0.3, -0.8, -1.3] {
                        assert!(ground(out) < floor + 0.01, "{} {along} {out}", front.house);
                    }
                }
                rooms += 1;
            }
            // The solids of the house are its own, whatever city it is.
            if front.workshops().next().is_some() {
                let mut world = CollisionWorld::default();
                let (base, eave) = building_verticals(house);
                assert!(add_solids(&mut world, house, [base, eave], view));
                assert!(world.len() > 12, "{}", world.len());
            }
        }
    }
    assert_eq!(rooms, 14);
    // Control: a house with a front and no workshop is as it was.
    let mut world = CollisionWorld::default();
    let other = plan.buildings.iter().find(|house| house.id == "omb_f0146");
    assert!(!add_solids(&mut world, other.unwrap(), [0.0, 5.0], None));
    assert_eq!(world.len(), 0);
}

/// Every fire burns on its hearth, in a room, and the greater ones send light out.
#[test]
fn the_fires_burn_in_the_workshops() {
    let (mut fires, mut lamps) = (0, 0);
    for (_, view) in cities() {
        let view = view.as_ref();
        for street in &STREETS {
            for word in ["fire", "light"] {
                for line in told(street, word) {
                    if line.cities & city(line.house, view) == 0 {
                        continue;
                    }
                    let [x, y, z] = [0, 1, 2].map(|k| line.numbers[k]);
                    let mut fronts = of(line.house).iter();
                    let within = fronts.any(|front| {
                        let [along, out] = front.along_and_out(vec2(x, z));
                        front.cities & city(line.house, view) != 0
                            && front.workshops().any(|[middle, floor, width, height]| {
                                (along - middle).abs() < width * 0.5
                                    && (floor + 0.5..floor + height).contains(&y)
                                    && (-2.2..-0.3).contains(&out)
                            })
                    });
                    assert!(within, "{word} of {} at {x} {y} {z}", line.house);
                    if word == "fire" {
                        fires += 1;
                    } else {
                        assert!((100_000.0..1_000_000.0).contains(&line.numbers[3]));
                        lamps += 1;
                    }
                }
            }
        }
    }
    println!("FRONTS fires={fires} lamps={lamps}");
    // Seven workshops in two cities, and in each of them a fire.
    assert_eq!([fires, lamps], [14, 10]);
}

/// The lantern of the Needle hangs out over the lane, over the heads of all who pass, and lights the
/// ground under it in both cities.
#[test]
fn a_lantern_lights_the_lane_that_it_hangs_in() {
    let mut lamps = 0;
    for (name, view) in cities() {
        let view = view.as_ref();
        for street in &STREETS {
            for line in told(street, "lamp") {
                if line.cities & city(line.house, view) == 0 {
                    continue;
                }
                let [x, y, z] = [0, 1, 2].map(|k| line.numbers[k]);
                let at = vec2(x, z);
                let [along, out] = of(line.house)[0].along_and_out(at);
                assert!(
                    along.abs() < 5.3 && (0.6..1.6).contains(&out),
                    "{name}: {along} {out}"
                );
                let ground = view.map_or(0.0, |view| view.ground(at) - view.town_lift(line.house));
                assert!((2.6..3.4).contains(&(y - ground)), "{name}: {y} {ground}");
                assert!((100_000.0..1_000_000.0).contains(&line.numbers[3]));
                lamps += 1;
            }
        }
    }
    assert_eq!(lamps, 2);
}

/// The flames go round and round in a row of meshes. Where it begins anew they move no farther than
/// anywhere else in it, and they stay where the renderer thinks that they are.
#[test]
fn a_flame_goes_round_without_a_jump() {
    let fires = STREETS.iter().flat_map(|street| told(street, "fire"));
    let sizes: BTreeSet<_> = fires
        .map(|line| [line.numbers[3], line.numbers[4]].map(|m| (m * 1000.0).round() as u32))
        .collect();
    assert_eq!(sizes.len(), 2, "great fires and small ones");
    for size in sizes {
        let [wide, high] = size.map(|mm| mm as f32 / 1000.0);
        let hearth = Hearth {
            at: Vec3::ZERO,
            wide,
            high,
        };
        let row: Vec<_> = (0..BEATS).map(|k| beat(&hearth, k).positions).collect();
        let step = |k: usize| {
            let pairs = row[k].iter().zip(&row[(k + 1) % BEATS]);
            let far = pairs.map(|(a, b)| Vec3::from(*a).distance(Vec3::from(*b)));
            far.fold(0.0, f32::max)
        };
        let most = (0..BEATS - 1).map(step).fold(0.0, f32::max);
        let last = step(BEATS - 1);
        println!("FRONTS a fire of {wide} by {high}: {most} from beat to beat, {last} at the end");
        assert!(last <= most && most < 0.1, "{last} {most}");
        for at in row.iter().flatten() {
            let at = Vec3::from(*at);
            assert!((-0.01..high * 1.1).contains(&at.y), "{at}");
            assert!(at.xz().abs().max_element() < wide + 0.4, "{at}");
        }
    }
}

/// The anvil stands in one workshop in either city, with room for the two smiths and for whoever comes
/// in by the arch ("Vem som går in i rummen" in `features/implemented/gangvagarna_bakas_om.md`).
#[test]
fn there_is_room_at_the_anvil() {
    let places = [
        ("Sven", vec2(-95.875, 146.875)),
        ("Sven at the anvil", vec2(-95.875, 147.125)),
        ("in the arch", vec2(-95.2, 147.33)),
        ("Petronel Rud", vec2(-96.375, 144.125)),
    ];
    for (name, view) in cities() {
        let view = view.as_ref();
        let row = STREETS.iter().find(|street| street.file == "cinder_row");
        let mut anvils = solids(row.unwrap(), "thing", view);
        // Within reach of the smith who has it.
        anvils.retain(|(_, ring, _)| from_ring(places[1].1, ring) < 0.8);
        assert_eq!(anvils.len(), 1, "{name}");
        let (house, ring, [low, high]) = &anvils[0];
        assert_eq!(*house, "omb_f0145", "{name}");
        assert!((0.7..0.95).contains(&(high - low)), "{name}: {low} {high}");
        for (who, at) in places {
            let room = from_ring(at, ring);
            assert!(room > 0.5, "{name}: {who} has {room} m");
        }
        // Control: it stands in its room.
        let front = of(house).iter().find(|front| {
            front.cities & city(house, view) != 0 && front.workshops().next().is_some()
        });
        for at in ring {
            let [along, out] = front.unwrap().along_and_out(Vec2::from(*at));
            assert!((-2.2..-0.5).contains(&out), "{name}: {along} {out}");
        }
    }
}

/// How far the colour of the plaster on a street is from that of the walls of its houses, at the
/// most, however light it is.
fn off_colour(plan: &CityPlan, file: &str) -> f32 {
    let street = STREETS.iter().find(|street| street.file == file).unwrap();
    let mut most = 0.0_f32;
    for front in pack::fronts(street.pack, street.name).fronts {
        let plaster = front.batches.iter().find(|batch| batch.name == "plaster");
        let Some(plaster) = plaster.filter(|_| front.kind == Kind::House) else {
            continue;
        };
        let wash = Look::of(house(plan, &front)).wash;
        let sum = |k: usize| plaster.mesh.colors.iter().map(|c| c[k]).sum::<f32>();
        let [red, green, blue] = [0, 1, 2].map(|k| sum(k) / wash[k]);
        most = most.max((red / green - 1.0).abs());
        most = most.max((blue / green - 1.0).abs());
    }
    most
}

/// By the Gradine and at the upper end of Fabric Way one knows a house again: its front has the
/// colour that the city gives its walls (`city_wash` in `scripts/tally/fronts.py`).
#[test]
fn a_front_has_the_colour_of_its_house() {
    let plan = plan::load();
    let washed = [
        "fabric_south_cross",
        "gradine",
        "great_stair",
        "fabric_way_upper",
        "cut_to_chain_bridge",
        "cut_to_old_sluice",
        "north_cross_2",
        "cut_by_the_green",
        "way_to_ilvane",
        "west_field",
        "cinder_west_cross",
        "east_wall_road",
        "across_masons",
        "across_kiln",
        "across_moulds",
        "across_river_gates",
        "across_loads",
        "across_sacks",
        "wick_north",
        "west_residential_1",
        "west_residential_2",
        "reed_cross",
        "river_east_lane",
        "eelback",
        "cut_south_mid",
        "river_ward_cross",
        "cut_south_west",
        "west_cut_link",
        "north_east_arc",
        "north_arc_upper",
        "north_inner_wall",
        "north_ring_lower",
        "east_inner_wall",
        "east_ring_lower",
        "south_service",
        "south_service_low",
        "north_service",
        "weigh_north_lane",
        "tallage_to_gradine",
        "needle_foot",
        "apse_lane",
        "east_residential_2",
        "east_wall_upper",
        "east_wall_lower",
        "maren_north_lane",
        "loft_lane",
        "stone_west_spur",
        "sluice_lane",
        "shambles_lane",
    ];
    // The dust of the bark has dyed the front across from the mill.
    assert!(off_colour(&plan, "across_bark") > 0.2);
    for file in washed {
        let off = off_colour(&plan, file);
        println!("FRONTS {file} colour off={off}");
        assert!(off < 0.08, "{file}: {off}");
    }
    // Control: the older streets have plaster of their own.
    let off = off_colour(&plan, "harne_road");
    assert!(off > 0.2, "{off}");
}

/// From the Wickmarket one sees three quarters and more of the Great Rose of the Lanthorn over the house at
/// the foot of the stair. It has two storeys for that alone (`LOWERED` in `scripts/generate_top_down_map.py`).
#[test]
fn the_rose_stands_over_the_house_at_the_foot_of_the_stair() {
    const FOOT: &str = "omb_f0059";
    /// The rose over the floor of the church, and how far the fronts and their roofs go out.
    const ROSE: (Vec3, f32) = (vec3(0.0, 32.5, 78.0), 6.97);
    const OUT_M: f32 = 1.4;
    let plan = plan::load();
    let house = plan.buildings.iter().find(|b| b.id == FOOT).unwrap();
    let view = View::terraces();
    let (_, eave) = building_verticals(house);
    let ring: Vec<Vec2> = house.polygon.iter().map(|&p| p.into()).collect();
    let middle = ring.iter().sum::<Vec2>() / 4.0;
    // Its ridge goes along the longer side.
    let [short, long] = [ring[1] - ring[0], ring[3] - ring[0]];
    let half = [long, short].map(|side| side.length() * 0.5);
    let ways = [long, short].map(Vec2::normalize);
    let rise = (short.length() * 0.32 + 0.65).clamp(1.25, 4.2);
    let hidden = |at: Vec2, more: f32| {
        let eye = at.extend(view.ground(at) + 1.6).xzy();
        let looks = (0..60).filter(|&k| {
            let way = Vec2::from_angle(k as f32 * 2.399_963) * ROSE.1 * (k as f32 / 60.0).sqrt();
            let aim = ROSE.0 + vec3(way.x, view.church() + way.y, 0.0);
            (0..400).any(|step| {
                let on = eye.lerp(aim, step as f32 / 400.0);
                let [u, v] = ways.map(|way| way.dot(on.xz() - middle).abs());
                let roof = view.town_lift(FOOT) + eave + more + rise * (1.0 - v / half[1]);
                u < half[0] + OUT_M && v < half[1] + OUT_M && on.y < roof
            })
        });
        looks.count()
    };
    // Rays in Blender, with the fronts and the cathedral as they are drawn, found 79 and 89 percent of it free.
    for at in [[-10.5, 243.0], [-17.4, 248.4]] {
        let [now, one, two] = [0.0, 3.15, 6.3].map(|more| hidden(at.into(), more));
        println!("FRONTS the rose from {at:?}: of 60 hidden {now}, a storey more {one}, two {two}");
        assert!(now * 4 < 60, "{at:?}: {now}");
        // Control: one storey more hides more than half of it, and the two that it had more still.
        assert!(one * 2 > 60 && two > one, "{at:?}: {one} {two}");
    }
}

/// What is dark throws no shadow (`spawn`), and the rod of the sundial was: one could not tell the hour by it.
#[test]
fn the_rod_of_the_sundial_throws_a_shadow() {
    let mut streets = KNOWN.all();
    let street = streets.find(|street| street.file == "east_residential_2");
    let street = street.unwrap();
    let Fronts { middle, fronts, .. } = pack::fronts(street.pack, street.name);
    let mut fronts = fronts.into_iter();
    let house = fronts.find(|front| front.house == "omb_f0404" && front.kind == Kind::House);
    let house = house.unwrap();
    // So far out over the street is what stands before the board, in the middle of it and under the eaves.
    let far = |stuff: &str| {
        let batches = house.batches.iter().filter(|batch| batch.name == stuff);
        let corners = batches.flat_map(|batch| &batch.mesh.positions);
        let out = corners.filter_map(|&[x, y, z]| {
            let from = vec2(x, z) + middle - house.middle;
            let before = from.perp_dot(house.out).abs() < 0.3 && (7.6..8.2).contains(&y);
            before.then(|| from.dot(house.out))
        });
        out.fold(f32::MIN, f32::max)
    };
    let [rod, painted] = ["oak", "dark"].map(far);
    assert!((1.7..1.8).contains(&rod), "{rod}");
    // The strokes of the hours, and two thin stays.
    assert!((1.27..1.6).contains(&painted), "{painted}");
}
