//! Fit each parcel exactly once, between local classification and tile upload.
//! Dynamic meshes must use the same height when regenerated on later frames.
use super::View;
use crate::city::{self, MeshData, RoofKind, WallKind, shutters, smoke};
use std::collections::BTreeMap;

/// The steepest a washing line may hang: its fall over its length.
const STEEPEST: f32 = 0.30;
/// The highest place for the end of a line over the floor of its house. Every
/// house with washing has its eaves above this, and the second jetty begins
/// higher up, so the wall is where the line in the plan has it.
const UNDER_EAVES: f32 = 6.15;

pub(in crate::city) struct Parcel {
    height: f32,
    walls: BTreeMap<WallKind, usize>,
    roofs: BTreeMap<RoofKind, usize>,
    plain: [usize; 5],
    chimneys: usize,
    shutters: BTreeMap<(i32, i32), usize>,
}
fn starts<K: Copy + Ord>(map: &BTreeMap<K, MeshData>) -> BTreeMap<K, usize> {
    map.iter().map(|(&k, b)| (k, b.positions.len())).collect()
}
fn finish<K: Ord>(map: &mut BTreeMap<K, MeshData>, before: &BTreeMap<K, usize>, y: f32) {
    for (k, batch) in map {
        shift(batch, before.get(k).copied().unwrap_or_default(), y);
    }
}
pub(in crate::city) fn shift(data: &mut MeshData, start: usize, height: f32) {
    for p in &mut data.positions[start..] {
        p[1] += height;
    }
}
impl Parcel {
    pub(in crate::city) fn begin(
        height: f32,
        walls: &BTreeMap<WallKind, MeshData>,
        roofs: &BTreeMap<RoofKind, MeshData>,
        plain: [&MeshData; 5],
        chimneys: usize,
        shutters: &shutters::Shutters,
    ) -> Self {
        Self {
            height,
            walls: starts(walls),
            roofs: starts(roofs),
            plain: plain.map(|data| data.positions.len()),
            chimneys,
            shutters: shutters.trial_starts(),
        }
    }
    pub(in crate::city) fn finish(
        self,
        walls: &mut BTreeMap<WallKind, MeshData>,
        roofs: &mut BTreeMap<RoofKind, MeshData>,
        plain: [&mut MeshData; 5],
        chimneys: &mut [smoke::ChimneyAnchor],
        shutters: &mut shutters::Shutters,
    ) {
        finish(walls, &self.walls, self.height);
        finish(roofs, &self.roofs, self.height);
        for (mesh, start) in plain.into_iter().zip(self.plain) {
            shift(mesh, start, self.height);
        }
        for c in &mut chimneys[self.chimneys..] {
            c.top.y += self.height;
        }
        shutters.trial_lift(&self.shutters, self.height);
    }
}
impl View {
    pub(in crate::city) fn line_heights(
        &self,
        a: &str,
        b: &str,
        hash: u32,
        local: [f32; 2],
        length: f32,
    ) -> [f32; 2] {
        let homes = [a, b];
        let world = fasten(homes.map(|id| self.town_lift(id)), local, length);
        if hash == 0xa16e_a89c {
            assert_eq!(homes, ["omb_i0177", "omb_f0087"]);
            assert!((local[0] - 4.8).abs() < 0.000001 && (local[1] - 5.2).abs() < 0.000001);
            eprintln!("M2_LINE {hash:#x} {homes:?} {local:?} -> {world:?}");
        }
        world
    }
}

/// The two ends of a washing line, from the floors of its two houses, the
/// heights over them and the length on the map. Where the line would hang too
/// steep, its end on the lower house goes up the wall.
fn fasten(lifts: [f32; 2], local: [f32; 2], length: f32) -> [f32; 2] {
    let mut ends: [f32; 2] = std::array::from_fn(|i| lifts[i] + local[i]);
    let low = usize::from(ends[1] < ends[0]);
    let wanted = ends[1 - low] - STEEPEST * length;
    if ends[low] < wanted {
        ends[low] = wanted.min(lifts[low] + UNDER_EAVES);
    }
    ends
}

/// Two houses on a yard can stand on two terraces. As drawn, the line between
/// them falls up to 31 degrees, and one hangs 1.63 m over the upper terrace.
#[test]
fn a_washing_line_between_two_terraces_is_not_too_steep() {
    let mut steep = Vec::new();
    // The floors, the ends over them and the length: one line on B and the five
    // of the terraced city.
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

/// The steepest line on A, one right below the limit in the terraced city and
/// one in the level city.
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
