//! The soil and the streets of today's city on the terrain, and the division of a
//! level polygon that both are cut with.
use super::{View, land::NO_COBBLES};
use crate::city::{self, MeshData};
use bevy::prelude::*;
use std::thread;

pub(super) type Point = [f64; 2];

// Split once and give both halves the identical intersection, including
// vertices exactly on the cut. Point and line remnants have no area.
pub(super) fn split(poly: Vec<Point>, distance: impl Fn(Point) -> f64) -> (Vec<Point>, Vec<Point>) {
    let Some(mut a) = poly.last().copied() else {
        return (vec![], vec![]);
    };
    let mut da = distance(a);
    let mut neg = Vec::new();
    let mut pos = Vec::new();
    for b in poly {
        let db = distance(b);
        if (da < 0. && db > 0.) || (da > 0. && db < 0.) {
            let t = da / (da - db);
            let cut = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
            neg.push(cut);
            pos.push(cut);
        }
        if db <= 0. {
            neg.push(b);
        }
        if db >= 0. {
            pos.push(b);
        }
        a = b;
        da = db;
    }
    (neg, pos)
}

pub(super) fn emit(out: &mut MeshData, p: &[Point], y: f32, uv_span: f32) {
    for i in 2..p.len() {
        let tri = [p[0], p[i - 1], p[i]].map(|[x, z]| Vec3::new(x as f32, y, z as f32));
        if (tri[1] - tri[0]).cross(tri[2] - tri[0]).y != 0. {
            out.triangle(tri, tri.map(|a| a.xz() / uv_span), true);
        }
    }
}

impl View {
    pub(in crate::city) fn trim_soil(&self, soil: &mut MeshData) {
        *soil = self.soil(soil.positions[0][1], 9.);
    }

    /// Returns the stone of the banks of the Cut, see `part_roads`.
    pub(in crate::city) fn trim_roads(
        &self,
        cobbles: &mut MeshData,
        cut: &mut MeshData,
    ) -> MeshData {
        let mut banks = super::land::part_roads(cobbles, cut, city::FLOOR_TEXTURE_SPAN_METERS);
        thread::scope(|scope| {
            scope.spawn(|| self.lay(cut, &[]));
            scope.spawn(|| self.lay(&mut banks, &[]));
            self.lay(cobbles, &NO_COBBLES);
        });
        banks
    }
}
