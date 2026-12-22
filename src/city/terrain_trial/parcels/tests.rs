use super::*;
use crate::city;

/// Two houses on a yard can stand on two terraces. As drawn, the line between
/// them falls up to 31 degrees, and one hangs 1.63 m over the upper terrace.
#[test]
fn a_washing_line_between_two_terraces_is_not_too_steep() {
    let mut steep = Vec::new();
    // The floors, the ends over them and the length: one line that was on a hill
    // before the terraces, and the five of the terraced city.
    for (id, lifts, local, length) in [
        ("omb_i0227", [3.3158, 1.5739], [5.0, 4.6], 5.75),
        ("omb_f0239", [12.557, 13.765], [4.5, 4.9], 4.95),
        ("omb_i0018", [18.418, 16.486], [4.9, 5.0], 4.95),
        ("omb_i0109", [27.358, 24.593], [4.3, 4.6], 6.55),
        ("omb_i0270", [22.862, 26.502], [4.5, 4.4], 6.55),
        ("omb_i0518", [23.066, 27.369], [3.9, 3.6], 6.55),
    ] {
        let drawn: [f32; 2] = std::array::from_fn(|i| lifts[i] + local[i]);
        let [low, high] = if drawn[0] < drawn[1] { [0, 1] } else { [1, 0] };
        // Control: every one of them is too steep as drawn.
        assert!(drawn[high] - drawn[low] > STEEPEST * length, "{id}");
        for turned in [false, true] {
            let turn = |[a, b]: [f32; 2]| if turned { [b, a] } else { [a, b] };
            let ends = turn(fasten(turn(lifts), turn(local), length));
            assert_eq!(ends[high], drawn[high], "{id} leaves the upper house");
            assert!(ends[low] >= drawn[low], "{id} comes down");
            let fall = (ends[high] - ends[low]) / length;
            if fall > STEEPEST + 0.0001 {
                steep.push((id, fall));
            }
        }
    }
    assert!(steep.is_empty(), "{steep:?}");
}

#[test]
fn a_washing_line_goes_no_higher_than_the_eaves_of_the_lower_house() {
    assert_eq!(fasten([0.0, 9.0], [4.0, 4.0], 5.0), [UNDER_EAVES, 13.0]);
    assert_eq!(fasten([9.0, 0.0], [4.0, 4.0], 5.0), [13.0, UNDER_EAVES]);
    let plan = city::plan::load();
    let homes = plan.buildings.iter().filter(|building| {
        let other = ["bridge", "ecclesiastical", "fortification"];
        building.levels >= 2
            && !other.contains(&building.use_name.as_str())
            && city::building_verticals(building).0 <= 0.1
    });
    let eaves = homes.map(|building| city::building_verticals(building).1);
    let lowest = eaves.fold(f32::INFINITY, f32::min);
    assert!(lowest - 0.6 > UNDER_EAVES - 0.001, "{lowest}");
    const { assert!(UNDER_EAVES < 2.0 * city::BUILDING_FLOOR_HEIGHT) };
}

/// One not far below the limit, one right below it in the terraced city and one in the
/// level city.
#[test]
fn a_washing_line_that_is_not_too_steep_stays_where_it_was() {
    for (lifts, local, length) in [
        ([6.9602, 8.5057], [4.9, 4.8], 4.95),
        ([19.942, 21.256], [4.1, 4.5], 5.75),
        ([0.0, 0.0], [3.6, 4.0], 4.9),
    ] {
        let drawn: [f32; 2] = std::array::from_fn(|i| lifts[i] + local[i]);
        assert_eq!(fasten(lifts, local, length), drawn);
    }
}
