//! Fit each parcel exactly once, between local classification and tile upload.
//! Dynamic meshes must use the same height when regenerated on later frames.
use super::View;
use crate::city::{MeshData, RoofKind, WallKind, home_doors, shutters, smoke};
use std::collections::BTreeMap;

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
    pub(in crate::city) fn fit_leaves(&self, builder: &mut home_doors::Builder) {
        // In the whole city each leaf was lifted along with its house.
        if self.is_town() {
            return;
        }
        for h in self.delivery.houses() {
            builder.trial_threshold(h.threshold);
            eprintln!(
                "M2_DISPLAY_LEAF {} node={} y={} solid={:#x}",
                h.building, h.threshold.node, h.threshold.sill.y, h.solid
            );
        }
    }
    pub(in crate::city) fn line_heights(
        &self,
        a: &str,
        b: &str,
        hash: u32,
        local: [f32; 2],
    ) -> [f32; 2] {
        let homes = [a, b];
        let world = std::array::from_fn(|i| local[i] + self.lift(homes[i]).unwrap_or(0.));
        if hash == 0xa16e_a89c {
            assert_eq!(homes, ["omb_i0177", "omb_f0087"]);
            assert!((local[0] - 4.8).abs() < 0.000001 && (local[1] - 5.2).abs() < 0.000001);
            eprintln!("M2_LINE {hash:#x} {homes:?} {local:?} -> {world:?}");
        }
        world
    }
}
