//! Fitted stones and beams. The four lower corners wind towards the underside.
//! Tops have real arrises. The surface colour changes on the splay so the
//! worn leading edges of a flight read even from inside the porch.

use super::layout::{Floor, Run, Strip};
use crate::{city::MeshData, controller::CollisionWorld, weather::CoverMaterial};
use bevy::math::{Vec2, Vec3, vec2, vec3};

pub(super) struct Builder<'a> {
    pub stone: &'a mut MeshData,
    pub wood: &'a mut MeshData,
    pub iron: &'a mut MeshData,
    pub world: &'a mut CollisionWorld,
    /// Bellfoot reuses the portal's tar-dark boards, the market uses timber.
    pub oak: [f32; 3],
}

pub(super) fn at(p: Vec2, y: f32) -> Vec3 {
    vec3(p.x, y, p.y)
}

pub(super) fn face(mesh: &mut MeshData, p: [Vec3; 4], tint: f32) {
    let a = p[1] - p[0];
    let b = p[3] - p[0];
    let normal = a.cross(b).normalize();
    let first = mesh.positions.len() as u32;
    // Shift the cut through the material from one member to the next.
    let origin = vec2(p[0].x + p[0].z, p[0].y) / 3.2;
    let u = Vec2::X * (a.length() / 3.2);
    let v = Vec2::Y * (b.length() / 3.2);
    for (point, uv) in p
        .into_iter()
        .zip([origin, origin + u, origin + u + v, origin + v])
    {
        mesh.vertex_shaded(point, normal, uv, tint);
    }
    mesh.indices
        .extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
}

pub(super) fn wrap(mesh: &mut MeshData, from: [Vec3; 4], to: [Vec3; 4], tint: f32) {
    for i in 0..4 {
        let j = (i + 1) % 4;
        face(mesh, [from[i], to[i], to[j], from[j]], tint);
    }
}

/// A beam with square-cut ends in any orientation, including the underside of
/// a knee brace. Its depth is measured perpendicular to the rake.
pub(super) fn beam(mesh: &mut MeshData, a: Vec3, b: Vec3, width: f32, depth: f32) {
    let axis = (b - a).normalize();
    let side = axis.cross(Vec3::Y).normalize_or(Vec3::X);
    let lift = side.cross(axis) * (depth * 0.5);
    let side = side * (width * 0.5);
    let end = |p: Vec3| {
        [
            p - side - lift,
            p + side - lift,
            p + side + lift,
            p - side + lift,
        ]
    };
    let base = end(a);
    let mut top = end(b);
    face(mesh, base, 0.70);
    wrap(mesh, base, top, 1.);
    top.reverse();
    face(mesh, top, 0.75);
}

/// Square or skewed in plan, with a bevel on all four upper edges.
pub(super) fn block(mesh: &mut MeshData, plan: Strip, low: f32, high: f32, bevel: f32) {
    debug_assert!(plan.x0 < plan.x1 && plan.z0 < plan.z1 && low < high);
    let cut = bevel
        .min((high - low) * 0.45)
        .min((plan.x1 - plan.x0) * 0.3)
        .min((plan.z1 - plan.z0) * 0.3);
    let p = plan.corners();
    let bottom = p.map(|v| at(v, low));
    let mut top = p.map(|v| at(v, high - cut));
    face(mesh, bottom, 0.63);
    wrap(mesh, bottom, top, 0.86);
    if cut > 0. {
        let inner = plan.slice(true, cut, plan.x1 - plan.x0 - cut);
        let inner = inner.slice(false, cut, plan.z1 - plan.z0 - cut);
        let cap = inner.corners().map(|v| at(v, high));
        wrap(mesh, top, cap, 1.14);
        top = cap;
    }
    top.reverse();
    face(mesh, top, 1.);
}

impl Strip {
    /// Distances from the low X or Z edge, following the sheared deck.
    pub fn slice(self, x: bool, a: f32, b: f32) -> Self {
        if x {
            let slope = self.skew / (self.x1 - self.x0);
            Self {
                x0: self.x0 + a,
                x1: self.x0 + b,
                z0: self.z0 + slope * a,
                z1: self.z1 + slope * a,
                skew: (b - a) * slope,
            }
        } else {
            Self {
                z0: self.z0 + a,
                z1: self.z0 + b,
                ..self
            }
        }
    }

    pub fn length(self, x: bool) -> f32 {
        if x {
            self.x1 - self.x0
        } else {
            self.z1 - self.z0
        }
    }

    pub fn centre(self) -> Vec2 {
        vec2(
            (self.x0 + self.x1) * 0.5,
            (self.z0 + self.z1 + self.skew) * 0.5,
        )
    }
}

impl Builder<'_> {
    pub fn oak_tint(&mut self, factor: f32) {
        self.wood.set_brush(self.oak.map(|v| v * factor));
    }

    pub fn reset(&mut self) {
        self.stone.reset_brush();
        self.wood.reset_brush();
        self.iron.reset_brush();
    }

    /// Keep adjacent nosings watertight, but trim the six-centimetre hidden
    /// part of the old overlapping solids so their exposed cheeks never fight.
    pub fn steps(&mut self, run: Run) {
        for (i, tread) in run.treads().enumerate() {
            tread.solid(self.world);
            let mut p = tread.plan;
            if run == Run::Porch && i < 16 {
                p.z0 = run.tread(i + 1).plan.z1;
            }
            let grain = ((7 * i + 3) % 11) as f32 * 0.012;
            let cap = (tread.y - 0.085).max(tread.bottom + 0.01);
            if tread.material == CoverMaterial::Stone {
                self.stone
                    .set_brush([0.63 + grain, 0.60 + grain, 0.56 + grain]);
                if matches!(run, Run::Porch | Run::Tower) {
                    // A second bright arris directly under the nosing
                    // breaks into dots on the long view from the square.
                    block(self.stone, p, tread.bottom, cap, 0.);
                    super::bellfoot::nosings(self.stone, p, cap, tread.y, i);
                    continue;
                }
                block(self.stone, p, tread.bottom, cap, 0.006);
                // Joints stagger across the width. The nosings are separate
                // pieces, worn lighter than the shaded masonry behind them.
                let across = run != Run::Market;
                let width = p.length(across);
                let joint = width
                    * if i % 2 == 0 {
                        0.37 + grain
                    } else {
                        0.65 - grain
                    };
                self.stone
                    .set_brush([0.89 + grain, 0.87 + grain, 0.82 + grain]);
                block(self.stone, p.slice(across, 0., joint), cap, tread.y, 0.013);
                self.stone
                    .set_brush([0.97 - grain, 0.94 - grain, 0.90 - grain]);
                block(
                    self.stone,
                    p.slice(across, joint, width),
                    cap,
                    tread.y,
                    0.013,
                );
            } else if run == Run::Outside {
                super::bellfoot::return_tread(self, tread, i, grain);
            } else {
                self.oak_tint(0.65 + grain);
                block(self.wood, p, tread.bottom, cap, 0.005);
                self.oak_tint(1.33 - grain);
                block(self.wood, p, cap, tread.y, 0.012);
            }
        }
    }

    /// The lower boards of each floor close it against both light and rain.
    /// On top are fitted flags or planks, with a seam across the direction of
    /// travel. There is one collision solid for the entire piece.
    pub fn deck(&mut self, floor: Floor, x: bool) {
        floor.solid(self.world);
        let p = floor.plan;
        let stone = floor.material == CoverMaterial::Stone;
        let bed = floor.y - if stone { 0.10 } else { 0.07 };
        let (mesh, tint, spacing) = if stone {
            (&mut *self.stone, [0.87, 0.85, 0.80], 0.82)
        } else {
            (&mut *self.wood, self.oak, 0.275)
        };
        mesh.set_brush(tint.map(|v| v * 0.68));
        block(mesh, p, floor.bottom, bed, 0.);
        let length = p.length(x);
        let n = (length / spacing).round().max(1.) as usize;
        let pitch = length / n as f32;
        for i in 0..n {
            let shade = 0.91 + ((3 * i) % 7) as f32 * 0.032;
            let plank = p.slice(x, pitch * i as f32, pitch * (i + 1) as f32);
            mesh.set_brush(tint.map(|v| v * shade));
            block(mesh, plank, bed, floor.y, if stone { 0.012 } else { 0.006 });
        }
    }
}
