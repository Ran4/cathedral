//! Fit each parcel exactly once, between local classification and tile upload.
//! Dynamic meshes must use the same height when regenerated on later frames.
use super::View;
use crate::city::{self, MeshData, RoofKind, WallKind, shutters, smoke};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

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
            if cfg!(test) {
                eprintln!("M2_LINE {hash:#x} {homes:?} {local:?} -> {world:?}");
            }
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
