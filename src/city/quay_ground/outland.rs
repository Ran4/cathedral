//! The Serle in the country beyond both ends of the city's plan. The bed goes
//! on with the same section and bends away from the city, so the view along
//! the water ends on land before the haze closes. The water runs as far as
//! the land itself does.
//!
//! This is drawn, not walked on. Whoever draws the land there leaves out
//! `is_river_country`: the river brings its own banks and all beyond them.

use super::*;
use crate::city::{CityMaterials, GROUND_MAX_Z, GROUND_MIN_X, GROUND_MIN_Z, spawn_batch};
use bevy::prelude::{Assets, Commands, Mesh, Vec2, Vec3};

/// As far as the land goes beyond the plan. Where it ends the sky has a brown ground of
/// its own, and from the cathedral's terrace this edge lies on the horizon of that. Any
/// farther out the land would be brown itself: the air takes light from it all the way,
/// but gives none back beyond the 2.5 km of the camera's `AtmosphereSettings`.
const REACH: f64 = 10_000.;
const WEST: f64 = GROUND_MIN_X as f64 - REACH;
/// The host's soil lies a few centimetres lower, or more on a level city.
const LIP: f32 = 0.5;

/// One end of the plan, the direction from it along Z, and the bend: the
/// river turns over a distance until it leans so far aside for each metre.
pub(super) struct Course {
    pub end: f64,
    way: f64,
    lean: f64,
    turn_m: f64,
}

pub(super) const COURSES: [Course; 2] = [
    Course {
        end: GROUND_MIN_Z as f64,
        way: -1.,
        lean: 0.6,
        turn_m: 260.,
    },
    Course {
        end: GROUND_MAX_Z as f64,
        way: 1.,
        lean: 0.9,
        turn_m: 420.,
    },
];

impl Course {
    /// How far aside the river has gone, and its lean there.
    pub fn bend(&self, out: f64) -> [f64; 2] {
        let t = (out / self.turn_m).min(1.);
        let turned = self.turn_m * t * t * t * (1. - t / 2.);
        [
            self.lean * (turned + (out - self.turn_m).max(0.)),
            self.lean * t * t * (3. - 2. * t),
        ]
    }

    /// Across the river towards the city. The breadth is that of the bed,
    /// measured square to the stream, and a little more in the bend. Its
    /// shores are then no steeper than 0.16 either.
    fn section(&self, out: f64) -> [Vec3; 7] {
        let [aside, lean] = self.bend(out);
        let z = self.end + self.way * out;
        let point = |x: f64, y: f64| Vec3::new(x as f32, y as f32, z as f32);
        let breadth = lean.hypot(1.) * (1. + lean / 8.);
        let bed = |x: f64| {
            let across = (BANK_X - x) * breadth;
            point(BANK_X - aside - across, bed::height([x, self.end])[0])
        };
        [
            point(WEST, bed::height([bed::FIELD.min[0], self.end])[0]),
            bed(bed::FIELD.min[0]),
            bed(WaterRef::SERLE.bounds.min[0]),
            bed(bed::FAR_TOE_X),
            bed(bed::TOE_X),
            bed(BANK_X),
            point(BANK_X, WaterRef::SERLE.deck_y()),
        ]
    }
}

/// Close together as far as anything shows through the haze. From there on the
/// river is straight.
fn stops() -> impl Iterator<Item = f64> {
    let near = (0..=80).map(|i| 8. * f64::from(i));
    let far = (1..=17).map(|i| 640. + 80. * f64::from(i));
    near.chain(far).chain([REACH])
}

/// The country that the river has for itself, open at its edges.
#[allow(dead_code)] // Asked by the land beyond the city in the private host.
pub(in crate::city) fn is_river_country(at: Vec2) -> bool {
    let [x, z] = at.to_array().map(f64::from);
    let out = COURSES.iter().map(|c| (z - c.end) * c.way);
    let out = out.fold(f64::NEG_INFINITY, f64::max);
    WEST < x && x < BANK_X && 0. < out && out < REACH
}

fn cell(mesh: &mut MeshData, [a, b, c, d]: [Vec3; 4], span: f32) {
    for t in [[a, b, c], [a, c, d]] {
        // The bank and the edge of the land part at the first section.
        if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
            mesh.triangle(t, t.map(|p| Vec2::new(p.x, p.z) / span), true);
        }
    }
}

/// Earth and water.
pub(super) fn build() -> [MeshData; 2] {
    let mut earth = MeshData::default();
    let mut water = MeshData::default();
    for course in &COURSES {
        let sections: Vec<_> = stops().map(|out| course.section(out)).collect();
        for pair in sections.windows(2) {
            let [near, next] = [pair[0], pair[1]];
            for i in 1..near.len() {
                cell(&mut earth, [near[i - 1], next[i - 1], next[i], near[i]], 9.);
            }
            let level = |p: Vec3| p.with_y(WaterRef::SERLE.world_y as f32);
            let surface = [near[2], next[2], next[5], near[5]].map(level);
            cell(&mut water, surface, 18.);
        }
    }

    // Seen from lower soil there would be a gap under every outer edge, and
    // under the slopes and the far country inside the plan.
    let [low, high] = COURSES.each_ref().map(|c| c.end);
    let [quay_low, .., quay_high] = bed::quay_z();
    let west = bed::FIELD.min[0];
    let top = WaterRef::SERLE.deck_y();
    for ([x0, z0], [x1, z1], y) in [
        ([BANK_X, high + REACH], [BANK_X, quay_high], top),
        ([BANK_X, quay_low], [BANK_X, low - REACH], top),
        ([west, low], [west, high], 0.),
        ([west, high], [WEST, high], 0.),
        ([WEST, low], [west, low], 0.),
    ] {
        let [a, b] = [[x0, z0], [x1, z1]].map(|p| {
            let [x, z] = p.map(|v| v as f32);
            Vec3::new(x, y as f32, z)
        });
        let down = Vec3::NEG_Y * LIP;
        let face = [a, a + down, b + down, b];
        let uv = face.map(|p| Vec2::new(p.x + p.z, p.y) / 9.);
        earth.quad(face, down.cross(b - a), uv);
    }
    [earth, water]
}

pub(super) fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &CityMaterials) {
    let [earth, water] = build();
    let name = "Bed of the Serle beyond Ombreval";
    spawn_batch(commands, meshes, &materials.ground, earth, name);
    let name = "The Serle beyond Ombreval";
    spawn_batch(commands, meshes, &materials.water, water, name);
}
