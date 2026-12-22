//! The whole ring on ground that runs on beneath the masonry.
//!
//! [`super::fit`] welds a stone to the cut edge of a street. The ground of the
//! city has no such edge: it continues under the curtain and the ring towers.
//! Here every stone goes down past the lowest ground it meets instead, on both
//! sides of the wall. Crown, walk and gate seats are those of the same plan.

use bevy::prelude::*;
use cathedral_sim::terrain::{Profile, Terrain};
use std::f32::consts::PI;

use super::super::{
    CityMaterials, CityMeshes, MeshData, gates, spawn_batch, spawn_box_named, spawn_mesh_named,
};
use super::{
    Barrier, CityPlan, Face, Form, Gate, GateRequest, Masonry, Part, Rect, SolidId, SupportId,
    WallFault, WallFit, WallInput, WallPlan, Xz, entrance::Seat,
};
use crate::controller::CollisionWorld;

/// How far a stone continues below the lowest ground at its sides. Paving and
/// kerbs of the finished ground keep within 0.25 m of the terrain.
pub(crate) const FOOT_M: f32 = 0.4;
const STEP_M: f64 = 0.5;
/// The street through every gate.
const STREET: SupportId = SupportId(1);

/// A stone face from its foot in the ground to the walk or the eaves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skirt {
    pub face: Face,
    pub bottom: [[f32; 3]; 2],
    pub top: [[f32; 3]; 2],
}

/// Every solid of the ring has a key of its own from here on.
fn key(part: Part) -> Option<SolidId> {
    let place = |gate| {
        0x20 * match gate {
            Gate::River => 0,
            Gate::Stone => 1,
            Gate::Wool => 2,
            Gate::Harne => 3,
            Gate::Reed => 4,
        }
    };
    let local = match part {
        Part::Flank(gate, n) => place(gate) + u32::from(n),
        Part::Store(gate) => place(gate) + 0x10,
        Part::Barrier(gate) => place(gate) + 0x11,
        Part::Tower(n) => 0x100 + n,
        Part::Curtain { edge, run, bay } => 0x1_0000 + (edge << 12) + (run << 8) + bay,
    };
    Some(SolidId(u64::from(0x4000_0000 + local)))
}

/// A loaded wagon and its companion on the line of the gate street.
fn request(gate: Gate) -> GateRequest {
    let line = match gate {
        Gate::River => -94.625,
        Gate::Stone => 94.625,
        _ => gate.center()[0],
    };
    GateRequest {
        gate,
        support: STREET,
        pad_id: 0x4000_0000 + gate as u32,
        blend_m: 5.0,
        lane: (gate != Gate::Reed).then_some([line - 1.312, line + 1.312]),
    }
}

/// The middle of every gate and the lift of its two towers, which is one.
fn levels(lift: &dyn Fn(&str) -> f32) -> Result<Vec<(Xz, f32)>, WallFault> {
    let level = |gate: Gate| {
        let lifts: Vec<f32> = gate.tower_ids().iter().map(|&id| lift(id)).collect();
        if lifts.iter().any(|&y| y != lifts[0]) {
            return Err(WallFault::InvalidGate(gate));
        }
        Ok((gate.center(), lifts[0]))
    };
    Gate::ALL.into_iter().map(level).collect()
}

/// The level ground that each gate needs below its towers and leaves, for a city
/// where the terrain slopes there. It is as high as the floor of the towers.
pub(in crate::city) fn yards(
    city: &CityPlan,
    lift: &dyn Fn(&str) -> f32,
) -> Result<Vec<Seat>, WallFault> {
    let levels = levels(lift)?;
    let requests = Gate::ALL.map(request);
    let input = WallInput {
        city,
        gates: &requests,
        ring: false,
        solid_id: &key,
    };
    let plan = super::plan(&input, |at| {
        let (_, y) = levels.iter().find(|(center, _)| *center == at)?;
        Some([f64::from(*y), 0., 0.])
    })?;
    Ok(plan.gates.into_iter().map(|gate| gate.seat).collect())
}

/// Seat the ring by the two questions of the private city: the ground at a
/// point and the lift of a building. A gate takes the lift of its own towers,
/// so its store and leaves keep their places between them.
pub(in crate::city) fn ring(
    city: &CityPlan,
    ground: &dyn Fn(Vec2) -> f32,
    lift: &dyn Fn(&str) -> f32,
) -> Result<WallPlan, WallFault> {
    let seats = levels(lift)?;
    let requests = Gate::ALL.map(request);
    let input = WallInput {
        city,
        gates: &requests,
        ring: true,
        solid_id: &key,
    };
    super::plan(&input, |at| {
        let seat = seats.iter().find(|(center, _)| *center == at);
        let y = seat.map_or_else(|| ground(flat(at)), |&(_, y)| y);
        Some([f64::from(y), 0., 0.])
    })
}

/// River Gate alone. The town asks for it before there is any street, which has
/// to be level where the leaves swing.
#[derive(Clone, Copy)]
pub(crate) struct River {
    pub gate: Barrier,
    /// The level ground below the towers and the leaves, as two opposite
    /// corners.
    pub plate: [Vec2; 2],
}

/// The gate stands as high as the terrain at its middle.
pub(in crate::city) fn river(city: &CityPlan, field: &Terrain) -> River {
    let requests = [request(Gate::River)];
    let input = WallInput {
        city,
        gates: &requests,
        ring: false,
        solid_id: &key,
    };
    let plan = super::plan(&input, |at| field.sample(at)).unwrap_or_else(|e| panic!("{e}"));
    let gate = &plan.gates[0];
    let plate = Rect::bounds(&gate.seat.ring_xz);
    River {
        gate: gate.barrier.expect("the leaves of River Gate"),
        plate: [plate.min, plate.max].map(flat),
    }
}

/// Take every stone from the crown to below the lowest ground around it. The
/// building renderer and its foundations keep the nine gate towers.
pub(crate) fn raise(plan: &WallPlan, ground: &dyn Fn(Vec2) -> f32) -> WallFit {
    let mut fit = WallFit::new(plan);
    for gate in &plan.gates {
        fit.place(gate);
    }
    for body in &plan.masonry {
        if matches!(body.form, Form::Flank { .. }) {
            continue;
        }
        let foot = lowest(body, ground) - FOOT_M;
        for face in body.faces() {
            let a = usize::from(face.edge);
            let corners = [a, (a + 1) % 4];
            let at = |i: usize, y: f32| {
                let [x, z] = body.outline[i];
                [x as f32, y, z as f32]
            };
            fit.skirts.push(Skirt {
                face,
                bottom: corners.map(|i| at(i, foot)),
                top: corners.map(|i| at(i, body.datum[i] as f32 + body.local_top())),
            });
        }
        body.finish(foot, &mut fit);
    }
    fit.tally();
    fit
}

fn flat([x, z]: Xz) -> Vec2 {
    Vec2::new(x as f32, z as f32)
}

/// The solid of a bay reaches past its stone, so walk round both.
fn lowest(body: &Masonry, ground: &dyn Fn(Vec2) -> f32) -> f32 {
    let mut low = f32::INFINITY;
    for ring in [body.outline, body.footprint] {
        for i in 0..4 {
            let ([x, z], [u, v]) = (ring[i], ring[(i + 1) % 4]);
            let count = ((u - x).hypot(v - z) / STEP_M).ceil().max(1.) as usize;
            for k in 0..count {
                let t = k as f64 / count as f64;
                low = low.min(ground(flat([x + (u - x) * t, z + (v - z) * t])));
            }
        }
    }
    low
}

/// Stands in for `build_fortifications` and `build_gatehouses`, leaves and
/// barrier at Stone Gate included. The mechanism at River Gate is spawned on
/// its old level, for the host that already seats it.
#[allow(clippy::too_many_arguments)]
pub(in crate::city) fn build(
    commands: &mut Commands,
    assets: &mut Assets<Mesh>,
    meshes: &CityMeshes,
    materials: &CityMaterials,
    city: &CityPlan,
    collision: &mut CollisionWorld,
    ground: &dyn Fn(Vec2) -> f32,
    lift: &dyn Fn(&str) -> f32,
) -> WallFit {
    let plan = ring(city, ground, lift).unwrap_or_else(|fault| panic!("{fault}"));
    let fit = raise(&plan, ground);
    let mut stone = MeshData::default();
    let mut walk = MeshData::default();
    fit.append_mesh(&mut stone, &mut walk);
    spawn_batch(
        commands,
        assets,
        &materials.limestone,
        stone,
        "Ombreval city wall",
    );
    spawn_batch(
        commands,
        assets,
        &materials.paving,
        walk,
        "Ombreval wall walk",
    );
    for solid in &fit.solids {
        let area = Rect::bounds(&solid.footprint);
        let [lo, hi] = [area.min, area.max].map(flat);
        if let (Part::Tower(n), Some(eave)) = (solid.part, solid.eave_y) {
            let center = (lo + hi) * 0.5;
            spawn_mesh_named(
                commands,
                &meshes.pyramid,
                &materials.slate,
                Transform::from_xyz(center.x, eave + 3.1, center.y)
                    .with_rotation(Quat::from_rotation_y(PI * 0.25))
                    .with_scale(Vec3::new(9.4, 5.2, 9.4)),
                format!("Wall tower {n:02} roof"),
            );
            collision.add_convex_prism(
                &solid.footprint.map(|p| flat(p).to_array()),
                solid.bottom_y,
                solid.top_y,
            );
            continue;
        }
        if let (Part::Store(gate), Some(eave)) = (solid.part, solid.eave_y) {
            let size = Vec3::new(hi.x - lo.x, eave - solid.bottom_y, hi.y - lo.y);
            let center = Vec3::new(lo.x, solid.bottom_y, lo.y) + size * 0.5;
            let name = format!("{gate:?} Gate upper store");
            spawn_mesh_named(
                commands,
                &meshes.pyramid,
                &materials.slate,
                Transform::from_translation(center + Vec3::Y * 5.7).with_scale(Vec3::new(
                    size.x * 0.72,
                    3.2,
                    size.z * 0.72,
                )),
                format!("{name} roof"),
            );
            spawn_box_named(commands, meshes, &materials.limestone, center, size, name);
        }
        collision.add_box(
            Vec3::new(lo.x, solid.bottom_y, lo.y),
            Vec3::new(hi.x, solid.top_y, hi.y),
        );
    }
    gates::spawn_gate_mechanisms(
        commands,
        &meshes.cube,
        &meshes.cylinder,
        &materials.timber,
        &materials.dark_wood,
        &materials.iron,
    );
    let stone_gate = fit.gates.iter().find(|gate| gate.gate == Gate::Stone);
    if let Some(gear) = stone_gate.and_then(|gate| gate.barrier) {
        commands.queue(move |world: &mut World| hang(world, gear));
    }
    fit
}

/// Move both hinges and the barrier of one gate from the old level to its
/// seat. The clock only turns the leaves, so they stay there.
pub(super) fn hang(world: &mut World, gear: Barrier) {
    let mut moved = 0;
    for mut pose in world
        .query_filtered::<&mut Transform, Or<(With<gates::GateLeaf>, With<gates::GateBarrier>)>>()
        .iter_mut(world)
    {
        if pose.translation.x == gear.x {
            pose.translation.y += gear.bottom_y;
            moved += 1;
        }
    }
    assert_eq!(moved, 3, "two leaves and one barrier at x {}", gear.x);
}

/// Beyond the terrain the land keeps the height of its nearest edge.
pub(crate) fn land(field: &Terrain, at: Vec2) -> f32 {
    let [x, z] = at.to_array().map(f64::from);
    let nearest = [x.clamp(-402.5, 385.), z.clamp(-500., 390.)];
    field.sample(nearest).expect("inside the terrain")[0] as f32
}

/// The ring on one regional profile, for tests without a table of lifts.
pub(crate) fn on(profile: Profile) -> (WallPlan, WallFit) {
    let field = Terrain::new(profile).expect("a shipped profile");
    let ground = |at: Vec2| land(&field, at);
    let lift = |id: &str| {
        let gate = Gate::ALL.into_iter().find(|g| g.tower_ids().contains(&id));
        ground(flat(gate.expect("a gate tower").center()))
    };
    let plan = ring(&super::super::plan::load(), &ground, &lift).expect("the shipped ring");
    let fit = raise(&plan, &ground);
    (plan, fit)
}
