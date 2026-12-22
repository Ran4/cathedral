//! The stone of the Cut on sloping ground. Replaces `build_kerb`.
//!
//! Every piece is first built as on level ground, with the same dimensions and
//! seeds, and then moved to the height of its place. What lies along the
//! street follows it. A post, a vent or a mooring stone stands upright, at the
//! lowest point under it, and a cellar hatch is flat.
//!
//! The height of the bank comes from `StreetGround::bank_y` alone. This does
//! not insert `CutMarginProfile`, which would lift feet on the bank again.

use bevy::prelude::*;

use crate::city::{
    CUT_BANK_TOP_Y, CUT_BOLLARD_Y, CUT_BREAK_RAMP_RUN_M, CUT_KERB_SEAT_M, CUT_MARGIN_Y,
    CUT_MOORING_STANDOFF_M, CUT_MOORING_STONE_HALF_Z, CUT_RISER_TOP_M, CUT_STAIR_TREAD_M,
    CUT_STAIR_TREADS, CityMaterials, MeshData, add_bollard, add_cellar_hatch, add_cellar_vent,
    add_dressed_stone, add_kerb_break, add_kerb_marking, add_kerbstone_run, add_margin_slab,
    add_water_stair, cut_margin_strips, cut_stair_half_head, cut_stair_seed, spawn_batch,
};
use crate::controller::CollisionWorld;

use super::*;

/// The flags are cut to pieces this long, so that they follow the ground.
const FLAG_M: f32 = 1.0;
/// The box that stops a body at the kerb has a level top, a centimetre below
/// the bank. Its height above the street must stay over the 0.22 m that a
/// body steps up, so the street may only fall this much along one box.
const RISER_FALL_M: f32 = 0.015;
const RISER_STEP_M: f32 = 0.05;
const BOLLARD_HALF_M: f32 = 0.21;
/// Half the frame of a cellar hatch across the bank and along it, and how high
/// it is drawn over the bank.
const HATCH_HALF_M: Vec2 = Vec2::new(0.95, 1.0);
const HATCH_TOP_M: f32 = 0.038;
/// The frame stands this far over the highest flag in it.
const HATCH_PROUD_M: f32 = 0.03;

/// The batches by material, and the boxes that stop a body.
#[derive(Default)]
pub(super) struct CutStone {
    pub margin: MeshData,
    pub kerbstones: MeshData,
    pub markings: MeshData,
    pub furniture: MeshData,
    pub hatch_leaves: MeshData,
    pub ironwork: MeshData,
    pub solids: Vec<[Vec3; 2]>,
}

/// Move what `draw` adds to the meshes, and turn its faces to match. The
/// pieces are all made of faces with four corners of their own.
pub(super) fn placed<const N: usize>(
    mut meshes: [&mut MeshData; N],
    draw: impl FnOnce(&mut [&mut MeshData; N]),
    place: impl Fn(Vec3) -> Vec3,
) {
    let first = meshes.each_ref().map(|mesh| mesh.positions.len());
    draw(&mut meshes);
    for (mesh, first) in meshes.into_iter().zip(first) {
        let corners = mesh.positions[first..].chunks_exact_mut(4);
        let normals = mesh.normals[first..].chunks_exact_mut(4);
        let uvs = mesh.uvs[first..].chunks_exact_mut(4);
        for ((corners, normals), uvs) in corners.zip(normals).zip(uvs) {
            let made = [0, 1, 2, 3].map(|i| Vec3::from_array(corners[i]));
            for p in corners.iter_mut() {
                *p = place(Vec3::from_array(*p)).to_array();
            }
            keep_scale(made, corners, uvs);
            let at = |i: usize| Vec3::from_array(corners[i]);
            let normal = (at(1) - at(0)).cross(at(2) - at(0));
            let normal = normal.normalize_or(Vec3::from_array(normals[0]));
            normals.fill(normal.to_array());
        }
    }
}

/// A side that is drawn taller than it was made shows more of its pattern, not
/// a longer one. An upright edge has a corner of its own at each end.
fn keep_scale(made: [Vec3; 4], drawn: &[[f32; 3]], uvs: &mut [[f32; 2]]) {
    for i in 0..4 {
        let k = (i + 1) % 4;
        let (foot, head) = if made[i].y < made[k].y {
            (i, k)
        } else {
            (k, i)
        };
        let tall = made[head].y - made[foot].y;
        if tall > 0.0 && made[head].xz() == made[foot].xz() {
            let share = (drawn[head][1] - drawn[foot][1]) / tall;
            for n in 0..2 {
                uvs[head][n] = uvs[foot][n] + (uvs[head][n] - uvs[foot][n]) * share;
            }
        }
    }
}

/// The same for pieces that keep their place in the plan.
fn moved<const N: usize>(
    meshes: [&mut MeshData; N],
    draw: impl FnOnce(&mut [&mut MeshData; N]),
    height: impl Fn(Vec3) -> f32,
) {
    placed(meshes, draw, |p| Vec3::new(p.x, height(p), p.z));
}

/// The part of a face that lies over a rectangle in the plan.
fn clipped(face: &[Vec3], lo: Vec2, hi: Vec2) -> Vec<Vec3> {
    let sides = [
        (Vec2::X, hi.x),
        (Vec2::NEG_X, -lo.x),
        (Vec2::Y, hi.y),
        (Vec2::NEG_Y, -lo.y),
    ];
    let mut points = face.to_vec();
    for (n, far) in sides {
        let beyond = |p: Vec3| n.dot(p.xz()) - far;
        let mut kept = Vec::new();
        for (i, &p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            let (a, b) = (beyond(p), beyond(q));
            if a <= 0.0 {
                kept.push(p);
            }
            if (a < 0.0) != (b < 0.0) {
                kept.push(p.lerp(q, a / (a - b)));
            }
        }
        points = kept;
    }
    points
}

struct Place<'a> {
    ground: &'a StreetGround,
    street: &'a dyn Fn(Vec2) -> f32,
}

impl Place<'_> {
    fn street(&self, x: f32, z: f32) -> f32 {
        (self.street)(Vec2::new(x, z))
    }

    fn bank(&self, x: f32, z: f32) -> f32 {
        self.street(x, z) + self.ground.bank_y([x, z].map(f64::from)) as f32
    }

    /// Lowest under a footprint with this centre and these half sizes.
    fn lowest(&self, height: impl Fn(f32, f32) -> f32, at: Vec2, half: Vec2) -> f32 {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, z)| height(at.x + x * half.x, at.y + z * half.y))
            .into_iter()
            .fold(f32::INFINITY, f32::min)
    }

    fn risers(&self, run: CutKerbRun, solids: &mut Vec<[Vec3; 2]>) {
        let half = CUT_KERB_WIDTH_M * 0.5;
        let mut add = |z0: f32, z1: f32, y: f32| {
            solids.push([
                Vec3::new(run.x - half, y, z0),
                Vec3::new(run.x + half, y + CUT_RISER_TOP_M, z1),
            ]);
        };
        let n = ((run.z1 - run.z0) / RISER_STEP_M).ceil().max(1.0) as usize;
        let mut from = run.z0;
        let mut last = (run.z0, self.street(run.x, run.z0));
        let (mut lo, mut hi) = (last.1, last.1);
        for i in 1..=n {
            let z = if i == n {
                run.z1
            } else {
                run.z0 + RISER_STEP_M * i as f32
            };
            let y = self.street(run.x, z);
            if hi.max(y) - lo.min(y) > RISER_FALL_M {
                add(from, last.0, lo);
                from = last.0;
                (lo, hi) = (last.1, last.1);
            }
            (lo, hi) = (lo.min(y), hi.max(y));
            last = (z, y);
        }
        add(from, run.z1, lo);
    }

    /// The old flight comes down from a bank of 0.40 m. This one comes down
    /// the slope of the bank in front of it. Each tread is level with the
    /// slope at its upper edge, and the two last slabs keep their height.
    fn stair(&self, stone: &mut CutStone, bank: CutBank, z: f32) {
        let half_head = cut_stair_half_head(cut_stair_seed(bank, z));
        let old = CUT_BANK_TOP_Y / (CUT_STAIR_TREADS + 1) as f32;
        let new = CUT_STEP_M * CUT_STAIR_TREAD_M / BANK_RUN_M as f32;
        let mooring = half_head + CUT_MOORING_STANDOFF_M;
        moved(
            [&mut stone.furniture, &mut stone.ironwork],
            |[stone, iron]| add_water_stair(stone, iron, bank, z),
            |p| {
                let side = p.z - z;
                if side.abs() > mooring - CUT_MOORING_STONE_HALF_Z - 0.005 {
                    let at = Vec2::new(bank.kerb_x(), z + mooring.copysign(side));
                    let half = Vec2::new(0.19, CUT_MOORING_STONE_HALF_Z);
                    return p.y + self.lowest(|x, z| self.street(x, z), at, half);
                }
                let y = if p.y > CUT_MARGIN_Y + 0.001 {
                    CUT_STEP_M + (p.y - CUT_BANK_TOP_Y + old) * new / old
                } else {
                    p.y
                };
                y + self.street(p.x, p.z)
            },
        );
    }

    fn bollard(&self, stone: &mut CutStone, bank: CutBank, z: f32) {
        let at = Vec2::new(bank.kerb_x(), z);
        let half = Vec2::splat(BOLLARD_HALF_M);
        let y = self.lowest(|x, z| self.street(x, z), at, half);
        moved(
            [&mut stone.furniture],
            // Its own box would stay on level ground.
            |[stone]| add_bollard(stone, &mut CollisionWorld::default(), bank, z),
            |p| p.y + y,
        );
        stone.solids.push([
            Vec3::new(at.x - half.x, y, at.y - half.y),
            Vec3::new(at.x + half.x, y + CUT_BOLLARD_Y, at.y + half.y),
        ]);
    }

    /// The bank bends beside an opening, but a frame with two leaves in it is
    /// flat. It gets the slope between its corners, stands clear of the
    /// highest flag in it and goes down below the lowest.
    fn hatch(&self, stone: &mut CutStone, bank: CutBank, z: f32) {
        let half = HATCH_HALF_M;
        let at = Vec2::new(bank.facade_x() - bank.outward() * half.x, z);
        let corner = |x: f32, z: f32| self.bank(at.x + x * half.x, at.y + z * half.y);
        let (a, b) = (corner(-1.0, -1.0), corner(-1.0, 1.0));
        let (c, d) = (corner(1.0, 1.0), corner(1.0, -1.0));
        let slope = Vec2::new(c + d - a - b, b + c - a - d) / (4.0 * half);
        let plane = |p: Vec3| (a + b + c + d) * 0.25 + slope.dot(p.xz() - at);
        let highest = stone
            .margin
            .positions
            .chunks_exact(4)
            // A flag is only half as long as the frame.
            .filter(|face| face.iter().any(|p| (p[2] - z).abs() <= half.y))
            .flat_map(|face| {
                let [a, b, c, d] = [0, 1, 2, 3].map(|i| Vec3::from_array(face[i]));
                [[a, b, c], [a, c, d]]
            })
            .flat_map(|face| clipped(&face, at - half, at + half))
            .map(|p| p.y - plane(p))
            .fold(0.0, f32::max);
        moved(
            [
                &mut stone.furniture,
                &mut stone.hatch_leaves,
                &mut stone.ironwork,
            ],
            |[stone, leaves, iron]| add_cellar_hatch(stone, leaves, iron, bank, z),
            |p| {
                let over = p.y - CUT_STEP_M;
                if over < 0.01 {
                    plane(p) - 0.05
                } else {
                    plane(p) + highest + HATCH_PROUD_M - HATCH_TOP_M + over
                }
            },
        );
    }

    /// A stone between the kerb on each side of a bollard, level with the
    /// flags. The ground has no opening there.
    fn sill(&self, stone: &mut CutStone, run: CutKerbRun, z: f32) {
        let Some((a, b)) = CutProp::Bollard.kerb_gap() else {
            return;
        };
        let (top, bottom) = (CUT_STEP_M + CUT_MARGIN_Y, -CUT_KERB_SEAT_M);
        moved(
            [&mut stone.kerbstones],
            |[stone]| {
                stone.set_brush([0.80; 3]);
                let half = Vec3::new(CUT_KERB_WIDTH_M, top - bottom, b - a) * 0.5;
                add_dressed_stone(stone, Vec3::new(run.x, (top + bottom) * 0.5, z), half);
                stone.reset_brush();
            },
            |p| p.y + self.street(run.x, p.z),
        );
    }

    fn flags(&self, stone: &mut CutStone, [x0, z0, x1, z1]: [f32; 4]) {
        // Neighbouring lanes are cut at the same places.
        let mut stops = vec![z0];
        let first = (z0 / FLAG_M).floor() as i32 + 1;
        stops.extend(
            (first..)
                .map(|i| i as f32 * FLAG_M)
                .take_while(|z| *z < z1 - 0.01)
                .filter(|z| *z > z0 + 0.01),
        );
        stops.push(z1);
        for z in stops.windows(2) {
            moved(
                [&mut stone.margin],
                |[stone]| add_margin_slab(stone, [x0, z[0], x1, z[1]]),
                |p| {
                    if p.y > 0.0 {
                        p.y - CUT_STEP_M + self.bank(p.x, p.z)
                    } else {
                        p.y + self.street(p.x, p.z)
                    }
                },
            );
        }
    }

    fn piece(&self, stone: &mut CutStone, prop: CutProp, bank: CutBank, z: f32) {
        let out = bank.outward();
        match prop {
            CutProp::WaterStair => self.stair(stone, bank, z),
            CutProp::Bollard => self.bollard(stone, bank, z),
            CutProp::KerbBreak => {
                let line = bank.kerb_x();
                moved(
                    [&mut stone.markings, &mut stone.ironwork],
                    |[stone, iron]| add_kerb_break(stone, iron, bank, z),
                    |p| {
                        // The old ramp climbs the full step in two lanes. The
                        // head of this one may be lower, beside a water stair,
                        // or farther in.
                        let half = CUT_KERB_WIDTH_M * 0.5;
                        let share =
                            |run: f32| (((p.x - line) * out + half) / (run + half)).clamp(0.0, 1.0);
                        let run = CUT_BREAK_RAMP_RUN_M + longer(bank, z);
                        let head = [line + out * run, p.z].map(f64::from);
                        let rise = self.ground.margin.rise(head) as f32;
                        p.y - CUT_STEP_M * share(CUT_BREAK_RAMP_RUN_M)
                            + rise * share(run)
                            + self.street(p.x, p.z)
                    },
                );
            }
            CutProp::CellarHatch => self.hatch(stone, bank, z),
            CutProp::CellarVent => {
                let at = Vec2::new(bank.facade_x() - out * 0.30, z);
                let y = self.lowest(|x, z| self.bank(x, z), at, Vec2::new(0.28, 0.55));
                moved(
                    [&mut stone.furniture, &mut stone.ironwork],
                    |[stone, iron]| add_cellar_vent(stone, iron, bank, z),
                    |p| p.y - CUT_STEP_M + y,
                );
            }
        }
    }
}

/// All the stone. `street` is the height of the street without the bank.
pub(super) fn cut_stone(
    plan: &CityPlan,
    ground: &StreetGround,
    street: &dyn Fn(Vec2) -> f32,
) -> CutStone {
    let place = Place { ground, street };
    let mut stone = CutStone::default();
    for run in cut_kerb_plan(plan) {
        let along = |p: Vec3| p.y + place.street(run.x, p.z);
        if run.laid {
            moved(
                [&mut stone.kerbstones],
                |[stone]| add_kerbstone_run(stone, run),
                along,
            );
        } else {
            moved(
                [&mut stone.markings],
                |[stone]| add_kerb_marking(stone, run),
                along,
            );
        }
    }
    for run in kerb_lines(plan) {
        place.risers(run, &mut stone.solids);
        for (bank, z) in furniture(CutProp::Bollard) {
            if bank == run.bank && run.z0 < z && z < run.z1 {
                place.sill(&mut stone, run, z);
            }
        }
    }
    for strip in cut_margin_strips(plan) {
        place.flags(&mut stone, strip);
    }
    for (prop, bank, z) in CUT_FURNITURE {
        place.piece(&mut stone, prop, bank, z);
    }
    stone
}

/// Draws the Cut and stops bodies at its kerb and bollards.
#[allow(dead_code)] // The private city calls it from `build_city`.
pub(in crate::city) fn build_cut(
    commands: &mut Commands,
    mesh_assets: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    collision_world: &mut CollisionWorld,
    ground: &StreetGround,
    street: &dyn Fn(Vec2) -> f32,
) {
    let stone = cut_stone(plan, ground, street);
    for [min, max] in stone.solids {
        collision_world.add_box(min, max);
    }
    for (material, data, name) in [
        (&materials.cut_margin, stone.margin, "The Cut margin"),
        (&materials.limestone, stone.kerbstones, "The Cut kerbstone"),
        (&materials.limestone, stone.markings, "The Cut kerb marking"),
        (
            &materials.limestone,
            stone.furniture,
            "The Cut margin furniture",
        ),
        (
            &materials.dark_wood,
            stone.hatch_leaves,
            "The Cut cellar hatches",
        ),
        (&materials.iron, stone.ironwork, "The Cut margin ironwork"),
    ] {
        spawn_batch(commands, mesh_assets, material, data, name);
    }
}
