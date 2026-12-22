//! Today's flat ground layers laid over the terrain, for pictures of the whole
//! city. The delivered street surface takes their place when it is built. None
//! of this is measured for walking.

use super::{
    BANK_X, View,
    render::{Point, emit, split},
};
use crate::city::{self, GROUND_MAX_X, GROUND_MAX_Z, GROUND_MIN_X, GROUND_MIN_Z, MeshData, plan};
use bevy::prelude::*;

/// Paving is cut along world lines this far apart, so that pieces side by side
/// meet on the same points and the thin layers never pass through each other.
const PAVING_M: f64 = 1.;
const SOIL_M: f32 = 2.;

fn strips(mut piece: Vec<Point>, axis: usize) -> Vec<Vec<Point>> {
    let across = |p: &Point| p[axis];
    let low = piece.iter().map(across).fold(f64::INFINITY, f64::min);
    let high = piece.iter().map(across).fold(f64::NEG_INFINITY, f64::max);
    let mut strips = Vec::new();
    let mut line = ((low / PAVING_M).floor() + 1.) * PAVING_M;
    while line < high {
        let (before, after) = split(piece, |p| p[axis] - line);
        strips.push(before);
        piece = after;
        line += PAVING_M;
    }
    strips.push(piece);
    strips
}

impl View {
    fn raise(&self, data: &mut MeshData) {
        for (point, normal) in data.positions.iter_mut().zip(&mut data.normals) {
            let [y, dx, dz] = self.slope(Vec2::new(point[0], point[2]));
            point[1] += y;
            *normal = Vec3::new(-dx, 1., -dz).normalize().to_array();
        }
    }

    /// Level triangles follow the terrain and keep their own height above it.
    /// Nothing happens on the River street.
    pub(in crate::city) fn drape(&self, data: &mut MeshData, uv_span: f32) {
        if !self.is_town() {
            return;
        }
        assert!(data.uvs_b.is_empty() && data.colors.iter().all(|color| *color == [1.; 4]));
        let mut out = MeshData::default();
        for triangle in data.indices.chunks_exact(3) {
            let corners = [triangle[0], triangle[1], triangle[2]]
                .map(|i| Vec3::from_array(data.positions[i as usize]));
            let y = corners[0].y;
            assert!(corners.iter().all(|corner| corner.y == y));
            let flat = corners.map(|corner| [f64::from(corner.x), f64::from(corner.z)]);
            for strip in strips(flat.to_vec(), 0) {
                for cell in strips(strip, 1) {
                    emit(&mut out, &cell, y, uv_span);
                }
            }
        }
        self.raise(&mut out);
        *data = out;
    }

    /// One sheet for the single soil quad, as far as the river's bank.
    pub(super) fn soil(&self, y: f32, uv_span: f32) -> MeshData {
        let mut sheet = MeshData::default();
        let [rows, columns] = [GROUND_MAX_X - GROUND_MIN_X, GROUND_MAX_Z - GROUND_MIN_Z]
            .map(|length| (length / SOIL_M).ceil() as u32);
        let bank = ((BANK_X - GROUND_MIN_X) / SOIL_M).floor() as u32;
        for row in bank..=rows {
            for column in 0..=columns {
                let x = (GROUND_MIN_X + row as f32 * SOIL_M).clamp(BANK_X, GROUND_MAX_X);
                let z = (GROUND_MIN_Z + column as f32 * SOIL_M).min(GROUND_MAX_Z);
                sheet.vertex(Vec3::new(x, y, z), Vec3::Y, Vec2::new(x, z) / uv_span);
            }
        }
        for row in 0..rows - bank {
            for column in 0..columns {
                let a = row * (columns + 1) + column;
                let d = a + columns + 1;
                sheet.indices.extend([a, a + 1, d + 1, a, d + 1, d]);
            }
        }
        self.raise(&mut sheet);
        // The stone slope of the shore begins at the bare height of the bank.
        for point in &mut sheet.positions[..=columns as usize] {
            point[1] -= y;
        }
        sheet
    }
}

#[test]
fn draped_paving_keeps_its_plan_and_lies_on_the_terrain() {
    use cathedral_sim::terrain::Profile;
    let area = |data: &MeshData| {
        let corner = |i: u32| Vec3::from_array(data.positions[i as usize]).xz().as_dvec2();
        data.indices
            .chunks_exact(3)
            .map(|t| {
                let [a, b, c] = [corner(t[0]), corner(t[1]), corner(t[2])];
                (b - a).perp_dot(c - a).abs() * 0.5
            })
            .sum::<f64>()
    };
    let city = plan::load();
    let mut roads = MeshData::default();
    for road in &city.roads {
        city::add_road_ribbon(&mut roads, road, 0.024);
    }
    let street = View::new(Profile::A, false);
    let mut kept = roads.clone();
    street.drape(&mut kept, 4.);
    assert_eq!(
        kept.positions, roads.positions,
        "the River street is no town"
    );
    for profile in [Profile::Flat, Profile::A] {
        let town = View::town(profile, false);
        let mut laid = roads.clone();
        town.drape(&mut laid, 4.);
        let lost = area(&roads) - area(&laid);
        assert!(
            lost.abs() < 0.01 * roads.indices.len() as f64 / 3.,
            "{lost} m2"
        );
        let mut worst = 0_f32;
        for triangle in laid.indices.chunks_exact(3) {
            let corners = [triangle[0], triangle[1], triangle[2]]
                .map(|i| Vec3::from_array(laid.positions[i as usize]));
            let middle = (corners[0] + corners[1] + corners[2]) / 3.;
            worst = worst.max((middle.y - town.ground(middle.xz()) - 0.024).abs());
        }
        let soil = town.soil(-0.035, 9.);
        let highest = soil.positions.iter().map(|p| p[1]).fold(0., f32::max);
        eprintln!(
            "M2_DRAPE {profile:?} triangles={} lost={lost} worst={worst} soil={} top={highest}",
            laid.indices.len() / 3,
            soil.indices.len() / 3
        );
        // Half the 12 mm between a square and the road across it.
        assert!(worst < 0.006, "{worst}");
        assert!(soil.normals.iter().all(|n| n[1] > 0.98));
    }
}
