//! The tower left under scaffold since F.390. North is +X, the Gradine is
//! beyond the +Z wall. Everything here rests above the playable church.

mod parts;
#[cfg(test)]
mod tests;

pub(crate) use parts::{Part, apart};
use parts::Parts;

use super::{CityMaterials, MeshData, add_face_member, cathedral, spawn_batch};
use crate::soundscape::NORTH_TOWER_NESTS;
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};

const CENTRE: Vec3 = vec3(NORTH_TOWER_NESTS.x, 0., 72.);
const ROOF: f32 = 17.775; // build_piers in scene.rs
const FRONT: f32 = 30.; // build_west_end
const WALL: f32 = 7.1;
const INSIDE: f32 = 6.;
const POSTS: f32 = 8.75;
const LIFTS: [f32; 7] = [18., 24., 30.6, 36.3, 41.8, 47.4, 52.8];
const RAIL: f32 = LIFTS[LIFTS.len() - 1] + 1.1;
// Top surface of the squared west handrail. All ten departures and
// arrivals use its centre line, launching outwards over the Gradine.
pub(crate) const ROOST: Vec3 = vec3(CENTRE.x, RAIL + 0.11, CENTRE.z + POSTS + 0.2);

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    trial: Option<&super::terrain_trial::View>,
) {
    let mut stone = masonry();
    weather(&mut stone);
    let batches = [stone, scaffold()];
    let batches = batches.map(|mut batch| {
        let lift = trial.map_or(0., |view| view.church());
        super::terrain_trial::parcels::shift(&mut batch, 0, lift);
        batch
    });
    let [stone, wood] = batches;
    spawn_batch(
        commands,
        meshes,
        &materials.lanthorn_stone,
        stone,
        "Lanthorn north tower",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.timber,
        wood,
        "Lanthorn scaffold",
    );
}

fn weather(stone: &mut MeshData) {
    // The picture of the church's own stone covers 9.6 m, that of the city's 2.4.
    for uv in &mut stone.uvs {
        *uv = uv.map(|c| c / 4.);
    }
    cathedral::weather(stone, &[30.8, 42.6]);
}

fn masonry() -> MeshData {
    let mut stone = Parts::whole();
    foot(&mut stone);
    crown(&mut stone);
    stone.into_one()
}

/// The shaft up to the open storey.
fn foot(stone: &mut Parts) {
    // The west end of the roof stops just short of the west wall. Bridge
    // that seam with a broad foot, well above the chapel vaults.
    // It stops short of the glass in the west front, which hangs just before the shaft.
    for (low, high, half, short) in [
        (ROOF, 18.55, 7.6, 0.25),
        (18.55, 30.8, WALL, 0.),
        (30.8, 31.5, 7.5, 0.),
    ] {
        stone.set_brush([1., 0.985, 0.955]);
        stone.stone(
            CENTRE.with_y((high + low) / 2.) - Vec3::Z * short,
            vec3(half, (high - low) / 2., half - short),
        );
    }
}

fn crown(stone: &mut Parts) {
    // Number of courses left on each stretch, in order around the open
    // crown. Long steps of surviving ashlar, not regular battlements.
    for (out, courses) in [
        (Vec3::X, [2, 4, 5, 3, 1, 1, 2, 3]),
        (Vec3::NEG_Z, [3, 2, 1, 0, 0, 1, 1, 2]),
        (Vec3::NEG_X, [2, 2, 4, 3, 2, 1, 2, 3]),
        (Vec3::Z, [4, 3, 2, 1, 2, 4, 5, 3]),
    ] {
        let along = Vec3::Y.cross(out);
        let block =
            |mesh: &mut Parts, [a, b]: [f32; 2], [lo, hi]: [f32; 2], [back, face]: [f32; 2]| {
                let mid = CENTRE + along * ((a + b) / 2.) + out * ((back + face) / 2.);
                let size = along.abs() * (b - a) + out.abs() * (face - back);
                mesh.stone(mid.with_y((lo + hi) / 2.), size.with_y(hi - lo) / 2.);
            };
        // Each run takes one corner and butts against the next.
        stone.set_brush([0.98, 0.965, 0.935]);
        for span in [[-WALL, -2.05], [2.05, INSIDE]] {
            block(stone, span, [31.5, 42.6], [INSIDE, WALL]);
        }
        lancet(stone, out);
        stone.set_brush([1.1, 1.09, 1.06]);
        block(stone, [-2.57, 2.57], [31.34, 31.72], [INSIDE, 7.55]);
        block(stone, [-0.11, 0.11], [31.72, 41.1], [6.43, 6.85]);
        block(stone, [-2.05, 2.05], [35., 35.22], [6.45, 6.83]);
        for s in [-1., 1.] {
            let u = s * 6.28;
            block(stone, [u - 0.64, u + 0.64], [18.55, 30.8], [7., 7.48]);
            block(stone, [u - 0.46, u + 0.46], [31.5, 42.6], [7., 7.33]);
        }
        block(stone, [-7.4, INSIDE], [42.6, 43.], [INSIDE, 7.4]);
        let width = (WALL + INSIDE) / courses.len() as f32;
        for (i, count) in courses.into_iter().enumerate() {
            let a = -WALL + i as f32 * width;
            for row in 0..count {
                let y = 43. + row as f32 * 0.82;
                let wear = ((i + row * 3) % 5) as f32;
                stone.set_brush([0.92, 0.905, 0.875].map(|c| c + 0.05 * wear));
                block(
                    stone,
                    [a, a + width - 0.012],
                    [y, y + 0.82],
                    [INSIDE, WALL - 0.017 * wear],
                );
            }
        }
    }
}

/// Open arch with a full-depth reveal. Each segment fills the space
/// between the pointed head and the last continuous course.
fn lancet(stone: &mut Parts, out: Vec3) {
    let along = Vec3::Y.cross(out);
    let at = |p: Vec2, depth: f32| CENTRE.with_y(p.y) + along * p.x + out * depth;
    for sign in [-1., 1.] {
        let edge = [
            vec2(sign * 2.05, 31.5),
            vec2(sign * 2.05, 37.),
            vec2(sign * 1.77, 38.53),
            vec2(sign * 1.10, 39.9),
            vec2(0., 41.06),
        ];
        for (i, pair) in edge.windows(2).enumerate() {
            let (a, b) = if sign < 0. {
                (pair[0], pair[1])
            } else {
                (pair[1], pair[0])
            };
            if i > 0 {
                stone.set_brush([0.98, 0.965, 0.935]);
                let stone = stone.next(Quat::IDENTITY);
                let front = [a, b, vec2(b.x, 42.6), vec2(a.x, 42.6)];
                let back = [b, a, front[3], front[2]];
                stone.quad(front.map(|p| at(p, WALL)), out, front.map(|p| p / 2.4));
                stone.quad(back.map(|p| at(p, INSIDE)), -out, back.map(|p| p / 2.4));
                let face = [at(a, INSIDE), at(b, INSIDE), at(b, WALL), at(a, WALL)];
                stone.quad(
                    face,
                    (face[1] - face[0]).cross(out),
                    [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                );
            }
            stone.set_brush([1.12, 1.11, 1.08]);
            let lap = (b - a).normalize() * 0.065;
            add_face_member(
                stone.next(Quat::IDENTITY),
                (CENTRE + out * WALL).xz(),
                along.xz(),
                out.xz(),
                a - lap,
                b + lap,
                0.19,
                0.24,
                true,
            );
        }
    }
}

// Grey poles, bleached boards and straw-coloured bindings, multiplied
// into the city's very dark brown timber in linear space.
const GREY: [f32; 3] = [3.1, 4.7, 7.7];
const ROPE: [f32; 3] = [13., 13., 9.];

/// One length of round stock in any direction, with the grain along it
/// and both cut ends visible from below or in flight.
fn pole(wood: &mut MeshData, a: Vec3, b: Vec3, radius: f32) {
    let axis = (b - a).normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let rim = |i: usize| {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        (u * c + v * s) * radius
    };
    let grain = Vec2::Y * a.distance(b) * 0.28;
    for i in 0..8 {
        let (p, q) = (rim(i), rim(i + 1));
        let uv = Vec2::new(0.23 + i as f32 * 0.012, 0.);
        let next = uv + Vec2::X * 0.012;
        wood.quad(
            [a + p, a + q, b + q, b + p],
            p + q,
            [uv, next, next + grain, uv + grain],
        );
        wood.triangle([a, a + q, a + p], [uv; 3], false);
        wood.triangle([b, b + p, b + q], [uv; 3], false);
    }
}

fn scaffold() -> MeshData {
    let mut wood = Parts::whole();
    frame(&mut wood);
    wood.into_one()
}

fn frame(wood: &mut Parts) {
    // The west standards straddle the perches. Leave a bay either side
    // of the middle of the north run for the alternating ladder flights.
    let front = [-POSTS, -5.58, -1.34, 1.35, 4.52, POSTS];
    let side = [-POSTS, -4., 0., 3.8, POSTS];
    for out in [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X] {
        let (along, stations) = if out.z != 0. {
            (Vec3::X, front.as_slice())
        } else {
            (Vec3::Z, side.as_slice())
        };
        let at = |u: f32, y: f32| (CENTRE + out * POSTS + along * u).with_y(y);
        let west = out == Vec3::Z;
        let bottom = if west { FRONT } else { ROOF };
        for (i, &u) in stations.iter().enumerate() {
            // Front and back runs already own all four corners.
            if out.x != 0. && u.abs() == POSTS {
                continue;
            }
            let end = RAIL + [1.14, 0.43, 0.68, 0.29, 0.97, 0.54][i];
            wood.set_brush(GREY);
            let from = if wood.is_apart() {
                LIFTS.map(|lift| lift - 0.1).to_vec()
            } else {
                vec![bottom]
            };
            for (i, &low) in from.iter().enumerate() {
                let high = from.get(i + 1).copied().unwrap_or(end);
                if high > bottom {
                    wood.pole(at(u, low.max(bottom)), at(u, high), 0.155);
                }
            }
            for y in LIFTS[1..].iter().map(|y| y - 0.32).chain([RAIL]) {
                if y < bottom {
                    continue;
                }
                wood.set_brush(ROPE);
                let knot = at(u, y) + out * 0.18;
                wood.join(|wood| {
                    for sign in [-1., 1.] {
                        let diagonal = along * 0.24 + Vec3::Y * (0.25 * sign);
                        wood.pole(knot - diagonal, knot + diagonal, 0.042);
                    }
                });
            }
        }

        for (i, pair) in LIFTS.windows(2).enumerate() {
            let (lo, y) = (pair[0], pair[1]);
            if y < bottom {
                continue;
            }
            // Cut the low side boards off against the inside of the
            // front. Higher boards butt into the west and east runs.
            let short = out.x != 0. && i == 0;
            let (a, b) = if out.x == 0. {
                (-9.1, 9.1)
            } else {
                (-7.35, if short { 7. } else { 7.35 })
            };
            wood.set_brush(GREY);
            wood.pole(
                at(-9.18, y - 0.32),
                at(if short { 7. } else { 9.18 }, y - 0.32),
                0.132,
            );
            for &u in stations {
                if short && u == POSTS {
                    continue;
                }
                let putlog = at(u, y - 0.205);
                wood.pole(putlog - out * 1.94, putlog + out * 0.49, 0.1);
            }
            if out == Vec3::X {
                // Across the heads of both ladder bays, outside the posts.
                wood.board(
                    at(0., y - 0.055) + out * 0.30,
                    vec3(0.20, 0.055, 4.1),
                    Vec2::X,
                );
            }
            for j in 0..3 {
                let fade = ((j + i) % 3) as f32 * 0.16;
                wood.set_brush(GREY.map(|c| c * (1.42 - fade)));
                wood.board(
                    at((a + b) / 2., y - 0.055) - out * (0.42 + j as f32 * 0.40),
                    vec3((b - a) / 2., 0.055, 0.18),
                    along.xz(),
                );
            }
            // Two light ledgers between the boards, and stub putlogs left where the masons
            // worked their way up. The ladders on the north side keep their bay.
            if lo >= bottom {
                wood.set_brush([2.6, 3.8, 6.]);
                for (k, share) in [0.34, 0.67].into_iter().enumerate() {
                    let y = lo + (y - lo) * share;
                    let runs = if out == Vec3::X {
                        vec![[-9.05, -3.95], [3.75, 9.05]]
                    } else {
                        vec![[-9.05 - 0.2 * k as f32, 9.3 - 0.35 * k as f32]]
                    };
                    // Under the ledge the stone of the west front fills the last bay.
                    let inner = if out.x != 0. && y < FRONT { 7. } else { 10. };
                    for [a, b] in runs {
                        wood.pole(at(a, y), at(f32::min(b, inner), y), 0.085);
                    }
                    for &u in stations.iter().skip(k).step_by(2) {
                        if u < inner && (out != Vec3::X || u.abs() > 3.5) {
                            wood.pole(at(u, y) - out * 1.5, at(u, y) + out * 0.7, 0.07);
                        }
                    }
                }
            }
            // Brace the end bays in opposing directions, keeping the
            // openings and ladders in the middle clear.
            wood.set_brush([2.35, 3.35, 5.2]);
            for j in [0, stations.len() - 2] {
                if lo < bottom || (out.x != 0. && i < 2 && j != 0) {
                    continue;
                }
                let (u, v) = (stations[j], stations[j + 1]);
                let (u, v) = if (i + j) % 2 == 0 { (u, v) } else { (v, u) };
                wood.pole(
                    at(u, lo - 0.13) + out * 0.2,
                    at(v, y - 0.19) + out * 0.2,
                    0.112,
                );
            }
        }
        wood.set_brush(GREY);
        if west {
            wood.board(
                ROOST - Vec3::Y * 0.11,
                vec3(9.2, 0.11, 0.16),
                Vec2::X,
            );
        } else {
            wood.pole(at(-9.18, RAIL), at(9.18, RAIL), 0.118);
        }
    }
    for flight in ladders() {
        flight.build(wood);
    }
}

/// World-space path for #86. Walk along the outer board to Z = 72
/// before crossing to the next foot. Start on the outer aisle wall.
pub(super) struct Ladder {
    pub(super) foot: Vec3,
    pub(super) head: Vec3,
}

pub(super) fn ladders() -> impl Iterator<Item = Ladder> {
    LIFTS.windows(2).enumerate().map(|(i, h)| {
        let side = if i % 2 == 0 { -1. } else { 1. };
        Ladder {
            foot: CENTRE + vec3(10.36, h[0], side * 2.85),
            head: CENTRE + vec3(9.03, h[1], side * 2.35),
        }
    })
}

impl Ladder {
    pub(super) fn rungs(&self) -> impl Iterator<Item = Vec3> + '_ {
        let steps = ((self.head.y - self.foot.y) / 0.31).round() as usize;
        (1..steps).map(move |i| self.foot.lerp(self.head, i as f32 / steps as f32))
    }

    fn build(&self, wood: &mut Parts) {
        let climb = self.head - self.foot;
        let across = climb.cross(Vec3::Y).normalize();
        wood.set_brush([5., 6.4, 8.]);
        wood.join(|wood| {
            for sign in [-1., 1.] {
                let edge = across * (0.39 * sign);
                wood.pole(
                    self.foot + edge,
                    self.head + edge + climb.normalize() * 0.76,
                    0.075,
                );
            }
            for p in self.rungs() {
                wood.pole(p - across * 0.45, p + across * 0.45, 0.049);
            }
        });
        if self.foot.y == LIFTS[0] {
            return;
        }
        // A short projecting landing under the next ladder. Only board
        // its half of the bay, leaving the incoming flight open.
        let sign = (self.foot.z - CENTRE.z).signum();
        let level = CENTRE.with_y(self.foot.y);
        wood.set_brush(GREY);
        for u in [0., 3.65] {
            let edge = level + vec3(10.75, -0.23, sign * u);
            wood.pole(edge - Vec3::X * 2.52, edge, 0.12);
            wood.pole(edge - vec3(2., 2., 0.), edge, 0.095);
        }
        for j in 0..4 {
            let mid = level + vec3(9.46 + j as f32 * 0.37, -0.055, sign * 1.86);
            wood.board(mid, vec3(0.17, 0.055, 1.94), Vec2::X);
        }
    }
}
