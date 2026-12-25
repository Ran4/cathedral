//! The market as seen from the street. These displays are static scenery.
//! Those of the Wickmarket are drawn by `wickmarket.rs`.
//! `scripts/tally/market.py` makes the fruit, the cheeses and the wax.
//! In particular the baker's pitch and her stock belong to the simulation.

use std::{collections::BTreeMap, f32::consts::TAU};

use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{
    CityMaterials, MeshData, add_oriented_box, bell_square::grain, pack, spawn_mesh_named,
    stable_hash,
};

pub(crate) mod bread_awning;

// Local metres for a 5 × 2.8 m fixture. The two long sides are equally public.
const BOARD: f32 = 1.02;
const RAIL: f32 = 2.15;
const POST_X: f32 = 2.31;
const POST_Z: f32 = 1.22;
const POST_HEIGHT: f32 = 2.80;
const EAVE: f32 = 2.69;
const CLOTH_HALF: Vec2 = Vec2::new(2.48, 1.37);
/// How much canvas its picture covers. That has some 170 threads each way, so one is 7 mm thick
/// and a stitch is 3 cm long.
const CANVAS_M: f32 = 1.2;
/// The timber of the city is brown. This is what makes grey oak of it, as in Wickmarket.
const GREYED: [f32; 3] = [0.85, 1.0, 1.17];

static PACK: &[u8] = include_bytes!("../../assets/places/market.bin");
/// How many times lighter the colours are in the pack, which has them in steps of 1/64.
const LIGHTER: f32 = 5.0;

/// The goods called `name` in the pack.
fn laid(name: &str) -> MeshData {
    let pack = pack::read(PACK, b"MARKET01", "market.bin");
    let batch = pack.batches.into_iter().find(|batch| batch.name == name);
    let mut mesh = batch.expect("a kind of goods").mesh;
    for [r, g, b, _] in &mut mesh.colors {
        for part in [r, g, b] {
            *part /= LIGHTER;
        }
    }
    mesh
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Goods {
    Wax,
    Apples,
    Provisions,
    Herring,
    Eels,
}

fn display(id: &str) -> Goods {
    use Goods::*;
    let pick = stable_hash(id) as usize;
    match id.split_once('_').map(|(square, _)| square) {
        Some("maren" | "coswald") => [Herring, Eels][pick % 2],
        Some("gradine") => [Wax, Apples][pick % 2],
        _ => Provisions,
    }
}

/// Trim the low and high ends of one local axis, in metres. Only the art
/// moves. The collider in spawn_market_stall still uses the full plot.
fn stand_pose(id: &str, position: Vec3, size: Vec2, yaw: f32) -> Transform {
    let (axis, low, high) = match id {
        // Three pairs share part of their plots. Keep each outer edge fixed.
        "tallage_fixture_04" => (Vec2::X, 0.0, 1.12),
        "tallage_fixture_06" => (Vec2::X, 1.12, 0.0),
        "gradine_fixture_02" => (Vec2::X, 1.35, 0.0),
        "gradine_fixture_06" => (Vec2::X, 0.0, 1.35),
        "gradine_fixture_05" => (Vec2::Y, 0.70, 0.0),
        "gradine_fixture_08" => (Vec2::Y, 0.0, 0.70),
        // The toll house arcade and the smoke rack.
        "tallage_fixture_02" => (Vec2::Y, 0.0, 0.32),
        "maren_fixture_08" => (Vec2::Y, 0.55, 0.0),
        // One board fits between the Moorings wall and its arcade posts.
        // The other stands outside the posts, as beside Coswald's stone pile.
        "maren_fixture_07" => (Vec2::Y, 1.28, 0.64),
        "maren_fixture_10" => (Vec2::X, 3.60, 0.0),
        "coswald_fixture_08" => (Vec2::X, 0.0, 4.18),
        _ => (Vec2::ZERO, 0.0, 0.0),
    };
    let rotation = Quat::from_rotation_y(yaw);
    let offset = axis * ((low - high) * 0.5);
    let extent = size - axis * (low + high);
    // Run the fish board along the longer edge of a narrow end strip.
    let (face, span) = if extent.x < extent.y {
        (rotation * Quat::from_rotation_y(TAU * 0.25), extent.yx())
    } else {
        (rotation, extent)
    };
    Transform {
        translation: position + rotation * Vec3::new(offset.x, 0.0, offset.y),
        rotation: face,
        scale: Vec3::new(span.x / 5.0, 1.0, span.y / 2.8),
    }
}

/// One frame, three dyes and five complete displays shared across the city.
#[derive(Clone)]
pub(super) struct StallMeshes {
    frame: Handle<Mesh>,
    cloth: [Handle<Mesh>; 3],
    goods: BTreeMap<Goods, Handle<Mesh>>,
}

impl StallMeshes {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        use Goods::*;
        Self {
            frame: meshes.add(frame().into_mesh()),
            cloth: [[0.46, 0.20, 0.17], [0.33, 0.43, 0.42], [0.56, 0.47, 0.37]]
                .map(|dye| meshes.add(canopy(dye, Vec2::ONE).into_mesh())),
            goods: [Wax, Apples, Provisions, Herring, Eels]
                .map(|kind| (kind, meshes.add(wares(kind).into_mesh())))
                .into(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn spawn(
        &self,
        commands: &mut Commands,
        materials: &CityMaterials,
        position: Vec3,
        size: Vec2,
        yaw: f32,
        id: &str,
        name: String,
    ) {
        let pose = stand_pose(id, position, size, yaw);
        let dye = (stable_hash(id) >> 16) as usize % self.cloth.len();
        spawn_mesh_named(commands, &self.frame, &materials.timber, pose, name);
        spawn_mesh_named(
            commands,
            &self.cloth[dye],
            &materials.canvas,
            pose,
            "Stall awning",
        );
        commands.spawn((
            Name::new("Stall goods"),
            Mesh3d(self.goods[&display(id)].clone()),
            MeshMaterial3d(materials.stall_goods.clone()),
            pose,
            // No reason to draw individual wicks across the river.
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 60.0..85.0,
                use_aabb: true,
            },
        ));
    }
}

fn block(mesh: &mut MeshData, center: Vec3, size: Vec3) {
    add_oriented_box(mesh, center, size * 0.5, Vec2::X);
}

/// Put a subassembly drawn at the origin into the shared mesh.
fn place(mesh: &mut MeshData, first: usize, position: Vec3, rotation: Quat) {
    for v in &mut mesh.positions[first..] {
        *v = (position + rotation * Vec3::from_array(*v)).to_array();
    }
    for n in &mut mesh.normals[first..] {
        *n = (rotation * Vec3::from_array(*n)).to_array();
    }
}

/// A piece of timber, with the grain along it.
fn timber(mesh: &mut MeshData, center: Vec3, size: Vec3) {
    let first = mesh.positions.len();
    block(mesh, center, size);
    let along = Vec3::AXES[size.max_position()];
    grain(mesh, first..first + 24, along);
}

/// A length of square stock, including the end grain visible at the feet.
fn spar(mesh: &mut MeshData, from: Vec3, to: Vec3, width: f32) {
    let first = mesh.positions.len();
    let delta = to - from;
    let along = delta.normalize();
    let rotation = Quat::from_rotation_arc(Vec3::Y, along);
    block(mesh, Vec3::ZERO, Vec3::new(width, delta.length(), width));
    place(mesh, first, (from + to) * 0.5, rotation);
    grain(mesh, first..first + 24, along);
}

fn frame() -> MeshData {
    let mut wood = MeshData::default();
    for side in [-1.0, 1.0] {
        let post = POST_X * side;
        let leg = 1.68 * side;
        wood.set_brush(GREYED.map(|c| c * 2.6));
        for end in [-1.0, 1.0] {
            timber(
                &mut wood,
                Vec3::new(post, POST_HEIGHT * 0.5, POST_Z * end),
                Vec3::new(0.11, POST_HEIGHT, 0.11),
            );
            spar(
                &mut wood,
                Vec3::new(leg, 0.0, end * 0.96),
                Vec3::new(leg, BOARD - 0.13, end * 0.57),
                0.12,
            );
        }
        // Each trestle has a head and a lower stretcher. The high crossbars
        // tie the uprights and carry the removable display rail.
        timber(
            &mut wood,
            Vec3::new(leg, BOARD - 0.13, 0.0),
            Vec3::new(0.16, 0.10, 2.04),
        );
        timber(
            &mut wood,
            Vec3::new(leg, 0.33, 0.0),
            Vec3::new(0.08, 0.08, 1.72),
        );
        timber(
            &mut wood,
            Vec3::new(post, RAIL, 0.0),
            Vec3::new(0.085, 0.09, 2.44),
        );
    }
    for i in 0..8 {
        // Scrubbed planks catch more light than the weathered uprights.
        let tint = 3.6 + (i * 3 % 5) as f32 * 0.30;
        wood.set_brush(GREYED.map(|c| c * tint));
        timber(
            &mut wood,
            Vec3::new(0.0, BOARD - 0.04, (i as f32 - 3.5) * 0.27),
            Vec3::new(4.44, 0.08, 0.263),
        );
    }
    wood
}

fn sheet_height(u: f32, v: f32) -> f32 {
    EAVE - 0.27 * (1.0 - u * u) - 0.10 * (1.0 - v * v)
}

/// A single two-sided sheet. Quadratic fall between the four tied corners
/// is carried through the skirt, including its little sawtooth points. It is sewn of eight
/// lengths of canvas. They are drawn `wider` than they are here, and the threads keep their size.
fn canopy(dye: [f32; 3], wider: Vec2) -> MeshData {
    const PANELS: i32 = 16;
    const ROWS: i32 = 6;
    let mut cloth = MeshData::default();
    let point = |i: i32, j: i32| {
        let u = 2.0 * i as f32 / PANELS as f32 - 1.0;
        let v = 2.0 * j as f32 / ROWS as f32 - 1.0;
        Vec3::new(CLOTH_HALF.x * u, sheet_height(u, v), CLOTH_HALF.y * v)
    };
    let mut panel = |corners: [Vec3; 4], tint: f32, uv: [Vec2; 4]| {
        let [a, b, _, d] = corners;
        cloth.set_brush(dye.map(|c| c * tint));
        cloth.quad(corners, (b - a).cross(d - a), uv);
    };
    for i in 0..PANELS {
        let length = i / 2;
        let tint = if length % 2 == 0 { 1.0 } else { 0.83 };
        // Where a point is on the roll, so far down the skirt. No two lengths have the same seams.
        let weave = |p: Vec3, down: f32| {
            let on = p.xz() * wider + Vec2::Y * (down * p.z.signum());
            on / CANVAS_M + Vec2::new(0.37, 0.61) * length as f32
        };
        for j in 0..ROWS {
            let corners = [
                point(i, j),
                point(i, j + 1),
                point(i + 1, j + 1),
                point(i + 1, j),
            ];
            panel(corners, tint, corners.map(|p| weave(p, 0.0)));
        }
        for j in [0, ROWS] {
            let (a, b) = (point(i, j), point(i + 1, j));
            let hem = |n: i32| 0.13 + 0.065 * (n % 2) as f32;
            let mut corners = [(a, 0.0), (a, hem(i)), (b, hem(i + 1)), (b, 0.0)];
            if j == 0 {
                corners.reverse();
            }
            panel(
                corners.map(|(p, down)| p - Vec3::Y * down),
                tint * 0.83,
                corners.map(|(p, down)| weave(p, down)),
            );
        }
    }
    cloth
}

fn wares(kind: Goods) -> MeshData {
    use Goods::*;
    match kind {
        Wax => return laid("wax"),
        Apples => return laid("apples"),
        Provisions => return laid("provis"),
        Herring | Eels => {}
    }
    let mut mesh = MeshData::default();
    if kind == Eels {
        mesh.set_brush([0.24, 0.13, 0.048]);
        block(
            &mut mesh,
            Vec3::Y * RAIL,
            Vec3::new(POST_X * 2.0, 0.046, 0.046),
        );
    }
    fish_boards(&mut mesh);
    if kind == Eels {
        eels(&mut mesh);
    }
    mesh
}

/// Join a series of parallel sections. u × v points from the first end
/// towards the last. The fish use an elliptical section and change colour
/// from belly to back. Adjacent faces share normals around the girth.
fn loft(
    mesh: &mut MeshData,
    sections: &[(Vec3, f32)],
    u: Vec3,
    v: Vec3,
    sides: u32,
    color: impl Fn(f32) -> [f32; 3],
) {
    let first = mesh.positions.len() as u32;
    let last = sections.len() - 1;
    for (i, &(center, radius)) in sections.iter().enumerate() {
        let (before, r0) = sections[i.saturating_sub(1)];
        let (after, r1) = sections[(i + 1).min(last)];
        for j in 0..sides {
            let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
            let radial = u * c + v * s;
            let normal = (v * c - u * s).cross(after - before + radial * (r1 - r0));
            mesh.set_brush(color(c));
            mesh.vertex(center + radial * radius, normal, Vec2::ZERO);
        }
    }
    for (i, &(tip, _)) in sections.iter().enumerate() {
        let start = first + i as u32 * sides;
        for j in 0..sides {
            let a = start + j;
            let b = start + (j + 1) % sides;
            if i < last {
                mesh.indices
                    .extend_from_slice(&[a, b, b + sides, a, b + sides, a + sides]);
            }
            if i == 0 || i == last {
                let pa = Vec3::from_array(mesh.positions[a as usize]);
                let pb = Vec3::from_array(mesh.positions[b as usize]);
                let cap = if i == 0 { [tip, pb, pa] } else { [tip, pa, pb] };
                mesh.triangle(cap, [Vec2::ZERO; 3], false);
            }
        }
    }
}

fn fish_boards(mesh: &mut MeshData) {
    // Prop the boards against a central timber so both rows face up the
    // street, and the keeper can still hang the reeds down the middle.
    mesh.set_brush([0.17, 0.079, 0.023]);
    block(
        mesh,
        Vec3::new(0.0, BOARD + 0.145, 0.0),
        Vec3::new(3.92, 0.29, 0.16),
    );
    for yaw in [0.0, TAU * 0.5] {
        let start = mesh.positions.len();
        mesh.set_brush([0.33, 0.18, 0.081]);
        block(
            mesh,
            Vec3::new(0.0, 0.024, -0.5),
            Vec3::new(4.10, 0.048, 1.0),
        );
        mesh.set_brush([0.18, 0.085, 0.034]);
        block(
            mesh,
            Vec3::new(0.0, 0.073, -0.027),
            Vec3::new(4.10, 0.05, 0.054),
        );
        for row in 0..4 {
            for i in 0..7 {
                let x = (i as f32 - 3.0) * 0.56 + 0.024 * (row % 2) as f32;
                herring(mesh, Vec3::new(x, 0.089, -0.18 - row as f32 * 0.224));
            }
        }
        let turn = Quat::from_rotation_y(yaw);
        place(
            mesh,
            start,
            turn * Vec3::new(0.0, BOARD, 1.0),
            turn * Quat::from_rotation_x(0.30),
        );
    }
}

fn herring(mesh: &mut MeshData, at: Vec3) {
    let sections = [
        (-0.15, 0.017),
        (-0.04, 0.063),
        (0.092, 0.080),
        (0.181, 0.055),
        (0.225, 0.015),
    ]
    .map(|(x, r)| (at + Vec3::X * x, r));
    loft(mesh, &sections, Vec3::NEG_Z, Vec3::Y * 0.52, 8, |back| {
        if back > 0.6 {
            [0.043, 0.13, 0.18]
        } else if back < -0.6 {
            [0.90, 0.89, 0.78]
        } else {
            [0.52, 0.72, 0.77]
        }
    });
    mesh.set_brush([0.085, 0.21, 0.25]);
    for sign in [-1.0, 1.0] {
        mesh.triangle(
            [
                at + Vec3::X * -0.13,
                at + Vec3::new(-0.25, 0.0, sign * 0.072),
                at + Vec3::X * -0.211,
            ],
            [Vec2::ZERO; 3],
            true,
        );
    }
    mesh.set_brush([0.007, 0.012, 0.016]);
    block(
        mesh,
        at + Vec3::new(0.163, 0.031, -0.012),
        Vec3::splat(0.018),
    );
}

fn eels(mesh: &mut MeshData) {
    for x in [-1.0, 1.0] {
        // Two split reeds lashed below the rail, with their tips splayed.
        let reed = Vec3::new(x, RAIL - 0.095, 0.0);
        for side in [-1.0, 1.0] {
            mesh.set_brush([0.16, 0.075, 0.028]);
            let tie = reed + Vec3::X * (side * 0.79);
            spar(mesh, tie, tie + Vec3::Y * 0.095, 0.021);
            mesh.set_brush([0.77, 0.54, 0.15]);
            let stem = reed + Vec3::Y * (0.011 * side);
            spar(mesh, stem - Vec3::X * 0.85, stem + Vec3::X * 0.85, 0.019);
            spar(
                mesh,
                stem + Vec3::X * 0.85,
                stem + Vec3::new(0.96, side * 0.028, 0.0),
                0.016,
            );
        }
        for i in 0..6 {
            let head = reed + Vec3::X * ((i as f32 - 2.5) * 0.25);
            let length = 0.53 + 0.029 * ((i * 3) % 5) as f32;
            let body = [
                (1.0, 0.008),
                (0.86, 0.025),
                (0.68, 0.042),
                (0.50, 0.050),
                (0.32, 0.052),
                (0.15, 0.051),
                (0.0, 0.054),
                (-0.077, 0.026),
            ]
            .map(|(t, r)| {
                let bend = (TAU * t + i as f32).sin() * t * 0.116;
                (head + Vec3::new(bend, -t * length, 0.0), r)
            });
            loft(mesh, &body, Vec3::X, Vec3::NEG_Z, 8, |belly| {
                if belly > 0.6 {
                    [0.61, 0.51, 0.24]
                } else {
                    [0.088, 0.116, 0.061]
                }
            });
            for side in [-1.0, 1.0] {
                mesh.set_brush([0.012, 0.009, 0.004]);
                block(
                    mesh,
                    head + Vec3::new(0.006, 0.026, side * 0.038),
                    Vec3::splat(0.015),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{
        CityMeshes, ROOM_DEPTH, build_fixtures, build_osanne_stall, build_square_arcades,
        building_verticals, create_materials, create_meshes, door_edges, plan, point_in_polygon,
        tally, wickmarket,
    };
    use crate::controller::CollisionWorld;
    use std::collections::BTreeSet;

    const GAP: f32 = 0.02;

    // Project the neighbouring roof, wall or prop triangle onto the paving. A
    // separating axis can belong to either shape, especially at skew beams.
    fn clears_stand<const N: usize>(stand: Transform, polygon: [Vec3; N], gap: f32) -> bool {
        let half = CLOTH_HALF * stand.scale.xz() + Vec2::splat(gap);
        let points = polygon.map(|p| (stand.rotation.inverse() * (p - stand.translation)).xz());
        let normals = (0..N).map(|i| (points[(i + 1) % N] - points[i]).perp());
        [Vec2::X, Vec2::Y].into_iter().chain(normals).any(|axis| {
            let extent = half.dot(axis.abs());
            points.iter().all(|p| p.dot(axis) > extent)
                || points.iter().all(|p| p.dot(axis) < -extent)
        })
    }

    fn scene() -> (App, Assets<Mesh>, CityMeshes, CityMaterials) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>();
        let world = app.world_mut();
        let mut assets = Assets::default();
        let meshes = create_meshes(&mut assets);
        let materials = create_materials(
            world.resource::<AssetServer>(),
            &mut Assets::default(),
            &mut Assets::default(),
        );
        (app, assets, meshes, materials)
    }

    /// Thirteen of them are drawn by the Wickmarket, and have only a name and a solid here.
    #[test]
    fn all_43_stands_share_meshes_and_keep_the_baked_obstacles() {
        let mut fixtures = plan::load().fixtures;
        fixtures.retain(|f| f.kind == "stall");
        assert_eq!(fixtures.len(), 44);
        // Two have given way to the Tally Bridge.
        fixtures.retain(|f| !tally::STANDS.contains(&f.id.as_str()));

        let (mut app, mut assets, meshes, materials) = scene();
        let world = app.world_mut();
        let mut solids = CollisionWorld::default();
        build_fixtures(
            &mut world.commands(),
            &meshes,
            &mut assets,
            &materials,
            &fixtures,
            &mut solids,
            None,
        );
        build_osanne_stall(
            &mut world.commands(),
            &meshes,
            &materials,
            &mut solids,
            None,
        );
        world.flush();

        #[derive(serde::Deserialize)]
        struct Export {
            footprints: Vec<Vec<[f32; 2]>>,
        }
        let baked: Export =
            serde_json::from_str(include_str!("../../assets/world/collision_footprints.json"))
                .unwrap();
        let footprints = solids.solid_footprints_in_band(0.0, 0.0);
        assert_eq!(solids.len(), 43);
        assert_eq!(footprints.len(), 43);
        assert_eq!(footprints, solids.solid_footprints_in_band(1.35, 1.35));
        assert!(solids.solid_footprints_in_band(1.351, 3.0).is_empty());
        for polygon in &footprints {
            let corners: Vec<_> = polygon.iter().map(|p| p.to_array()).collect();
            assert!(
                baked.footprints.contains(&corners),
                "{corners:?} absent from nav source"
            );
        }

        // Match actual spawned displays to their original plan plots, including
        // Osanne's wider one. A loose apple must never cost a whole entity.
        let parts: Vec<_> = world
            .query::<(
                &Name,
                &Transform,
                &Mesh3d,
                &MeshMaterial3d<StandardMaterial>,
            )>()
            .iter(world)
            .map(|(name, pose, mesh, mat)| {
                (name.as_str().to_owned(), *pose, mesh.0.id(), mat.0.id())
            })
            .collect();
        assert_eq!(parts.len(), 30 * 3);
        // The bread counter has a sheet of its own outside the 43 plots.
        let mut roofs = vec![("Averil's bread awning", bread_awning::cloth_pose())];
        let mut maren = BTreeSet::new();
        let plots = fixtures
            .iter()
            .map(|f| (f.id.as_str(), Vec2::from_array(f.position)))
            .chain([("osanne_vells_stall", Vec2::new(12.6, 245.0))]);
        for ((id, center), footprint) in plots.zip(footprints) {
            assert!(
                center.distance((footprint[0] + footprint[2]) * 0.5) < 0.001,
                "{id}"
            );
            if wickmarket::draws(id) {
                continue;
            }
            let name = format!("stall [{id}]");
            let &(_, pose, frame_mesh, _) = parts
                .iter()
                .find(|p| p.0 == name)
                .unwrap_or_else(|| panic!("no frame at {id}"));
            assert_eq!(frame_mesh, meshes.stalls.frame.id());
            let corners = [
                CLOTH_HALF,
                Vec2::new(-CLOTH_HALF.x, CLOTH_HALF.y),
                -CLOTH_HALF,
                Vec2::new(CLOTH_HALF.x, -CLOTH_HALF.y),
            ]
            .map(|p| pose.transform_point(Vec3::new(p.x, 0.0, p.y)));
            for &(other, previous) in &roofs {
                assert!(
                    clears_stand(previous, corners, GAP),
                    "{other} and {id} overlap"
                );
            }
            roofs.push((id, pose));
            let at_frame = || parts.iter().filter(|p| p.1 == pose);
            assert_eq!(at_frame().count(), 3, "{id}");
            for &(_, _, mesh, _) in at_frame() {
                let vertices = assets
                    .get(mesh)
                    .unwrap()
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                for &v in vertices {
                    let p = pose.transform_point(Vec3::from_array(v)).xz();
                    assert!(
                        p.cmpge(footprint[0]).all() && p.cmple(footprint[2]).all(),
                        "{id} at {p:?}"
                    );
                }
            }
            assert!(at_frame().any(|p| p.3 == materials.canvas.id()
                && meshes.stalls.cloth.iter().any(|c| c.id() == p.2)));
            let goods = at_frame()
                .find(|p| p.3 == materials.stall_goods.id())
                .unwrap()
                .2;
            let (&kind, _) = meshes
                .stalls
                .goods
                .iter()
                .find(|(_, h)| h.id() == goods)
                .unwrap();
            if id.starts_with("maren_") {
                maren.insert(kind);
            }
        }
        assert_eq!(maren, BTreeSet::from([Goods::Herring, Goods::Eels]));
    }

    #[test]
    fn stands_clear_walls_window_rooms_and_market_props() {
        let mut plan = plan::load();
        plan.fixtures.retain(|f| {
            f.id == "slate_cistern"
                || matches!(f.kind.as_str(), "stall" | "smoke_rack" | "stone_stack")
        });
        let (mut app, mut assets, meshes, materials) = scene();
        let world = app.world_mut();
        let mut solids = CollisionWorld::default();
        build_fixtures(
            &mut world.commands(),
            &meshes,
            &mut assets,
            &materials,
            &plan.fixtures,
            &mut solids,
            None,
        );
        build_osanne_stall(
            &mut world.commands(),
            &meshes,
            &materials,
            &mut solids,
            None,
        );
        build_square_arcades(
            &mut world.commands(),
            &mut assets,
            &materials,
            &plan,
            &door_edges(),
            &|_| 0.0,
            &|_| 0.0,
        );
        world.flush();

        // The colonnade is tiled, the rack beam rotated and its posts square
        // to the street. Read their actual mesh faces in world coordinates.
        let mut parts = world.query::<(&Name, &Transform, &Mesh3d)>();
        let mut stands: Vec<_> = parts
            .iter(world)
            .filter(|(_, _, mesh)| mesh.0 == meshes.stalls.frame)
            .map(|(name, pose, _)| (name.as_str(), *pose))
            .collect();
        assert_eq!(stands.len(), 30);
        stands.push(("Averil's bread awning", bread_awning::cloth_pose()));

        // Three old Tallage plots fall inside closed shells. No stand may
        // cut a facade or show through the rooms behind its windows.
        for building in &plan.buildings {
            if building_verticals(building).0 > POST_HEIGHT {
                continue;
            }
            let wall = &building.polygon;
            for &(id, stand) in &stands {
                let gap = if point_in_polygon(stand.translation.xz(), wall) {
                    ROOM_DEPTH + GAP
                } else {
                    GAP
                };
                for (&a, &b) in wall.iter().zip(wall.iter().cycle().skip(1)) {
                    let edge = [a, b].map(|[x, z]| Vec3::new(x, 0.0, z));
                    assert!(clears_stand(stand, edge, gap), "{id} meets {}", building.id);
                }
            }
        }

        for (name, pose, mesh) in parts.iter(world) {
            if mesh.0 == meshes.stalls.frame
                || meshes.stalls.cloth.contains(&mesh.0)
                || meshes.stalls.goods.values().any(|h| h == &mesh.0)
            {
                continue;
            }
            for triangle in assets.get(&mesh.0).unwrap().triangles().unwrap() {
                let points = triangle.vertices.map(|p| pose.transform_point(p));
                if points.iter().all(|p| p.y > POST_HEIGHT) {
                    continue;
                }
                for &(id, stand) in &stands {
                    assert!(
                        clears_stand(stand, points, GAP),
                        "{id} meets {name} at {points:?}"
                    );
                }
            }
        }
    }

    /// Every side of every triangle: how it goes in metres, and how on the picture.
    fn sides(mesh: &MeshData, wider: Vec3) -> Vec<(Vec3, Vec2)> {
        let at = |k: u32| Vec3::from(mesh.positions[k as usize]) * wider;
        let on = |k: u32| Vec2::from(mesh.uvs[k as usize]);
        let triangles = mesh.indices.chunks_exact(3);
        let pairs = triangles.flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]]);
        pairs.map(|[a, b]| (at(b) - at(a), on(b) - on(a))).collect()
    }

    /// The bread awning was stretched, with threads of 17 by 25 mm, and a post had 12 of the
    /// 1024 pixels of the timber drawn out over it.
    #[test]
    fn threads_and_grain_have_their_size_on_a_whole_stand() {
        // The points of the skirt hang down where the sheet itself rises, and the other way.
        for wider in [Vec2::ONE, bread_awning::WIDER] {
            let cloth = canopy([1.0; 3], wider);
            for (way, on) in sides(&cloth, Vec3::new(wider.x, 1.0, wider.y)) {
                let picture = way.length() / on.length();
                assert!(
                    (0.9..1.15).contains(&(picture / CANVAS_M)),
                    "{way} has {on}"
                );
            }
        }
        for (wood, covers) in [(frame(), 2.0), (bread_awning::poles(), 1.0)] {
            for (way, on) in sides(&wood, Vec3::ONE) {
                let picture = way.length() / on.length();
                assert!((picture / covers - 1.0).abs() < 0.03, "{way} has {on}");
                assert!(way.length() < 0.4 || on.y.abs() > on.x.abs(), "{way}");
            }
        }
    }

    #[test]
    fn four_posts_carry_a_sagging_sheet_above_an_open_trestle() {
        let wood = frame();
        let cloth = canopy([1.0; 3], Vec2::ONE);
        for x in [-POST_X, POST_X] {
            for z in [-POST_Z, POST_Z] {
                for height in [0.0, 2.8] {
                    assert!(wood.positions.iter().any(|&[a, y, b]| {
                        (a - x).abs() < 0.06 && (b - z).abs() < 0.06 && (y - height).abs() < 0.001
                    }));
                }
                assert!(
                    cloth.positions.iter().any(|&[a, y, b]| {
                        (a - x).abs() < 0.2 && (b - z).abs() < 0.2 && y > 2.6
                    })
                );
            }
        }
        // A box can also have four corner vertices. No low triangle may
        // close the open span between the two supports.
        for tri in wood.indices.chunks_exact(3) {
            let points = [tri[0], tri[1], tri[2]].map(|i| wood.positions[i as usize]);
            if points.iter().any(|p| p[1] < 0.8) {
                assert!(points.iter().all(|p| p[0] < -1.4) || points.iter().all(|p| p[0] > 1.4));
            }
        }
        assert!(
            cloth
                .positions
                .iter()
                .any(|&[x, y, z]| x == 0.0 && z == 0.0 && y < 2.4)
        );
        assert!(cloth.positions.iter().all(|p| p[1] > RAIL + 0.05));
    }

    #[test]
    fn goods_sit_on_the_planks_and_only_hanging_displays_reach_the_rail() {
        use Goods::*;
        for kind in [Wax, Apples, Provisions, Herring, Eels] {
            let mesh = wares(kind);
            assert!(
                mesh.positions.iter().all(|&[x, y, z]| {
                    x.abs() < 2.4 && z.abs() < 1.08 && (BOARD - 0.001..=RAIL + 0.05).contains(&y)
                }),
                "{kind:?}"
            );
            assert!(
                mesh.positions.iter().any(|p| (p[1] - BOARD).abs() < 0.001),
                "{kind:?}"
            );
            let hanging = mesh.positions.iter().any(|p| p[1] > 1.9);
            assert_eq!(hanging, matches!(kind, Wax | Eels), "{kind:?}");
            // The wares material culls back faces. A reversed section would
            // turn transparent from outside even with correct vertex normals.
            for tri in mesh.indices.chunks_exact(3) {
                let [a, b, c] =
                    [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
                let normal: Vec3 = tri
                    .iter()
                    .map(|&i| Vec3::from_array(mesh.normals[i as usize]))
                    .sum();
                assert!((b - a).cross(c - a).dot(normal) > 0.0, "{kind:?} at {a:?}");
            }
        }
    }
}
