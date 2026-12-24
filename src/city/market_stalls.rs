//! The market as seen from the street. These displays are static scenery.
//! In particular the baker's pitch and her stock belong to the simulation.

use std::{collections::BTreeMap, f32::consts::TAU};

use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{CityMaterials, MeshData, add_oriented_box, spawn_mesh_named, stable_hash};

pub(crate) mod bread_awning;

// Local metres for a 5 × 2.8 m fixture. The two long sides are equally public.
const BOARD: f32 = 1.02;
const RAIL: f32 = 2.15;
const POST_X: f32 = 2.31;
const POST_Z: f32 = 1.22;
const POST_HEIGHT: f32 = 2.80;
const EAVE: f32 = 2.69;
const CLOTH_HALF: Vec2 = Vec2::new(2.48, 1.37);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Goods {
    Wick,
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
        Some("wick") => [Apples, Wax, Wick][pick % 3],
        Some("osanne") => Wax,
        Some("maren" | "coswald") => [Herring, Eels][pick % 2],
        Some("gradine") => [Wax, Apples][pick % 2],
        _ => Provisions,
    }
}

/// Trim the low and high ends of one local axis, in metres. Only the art
/// moves. The collider in spawn_market_stall still uses the full plot.
fn stand_pose(id: &str, position: Vec3, size: Vec2, yaw: f32) -> Transform {
    let (axis, low, high) = match id {
        // Four pairs share part of their plots. Keep each outer edge fixed.
        "wick_fixture_05" => (Vec2::Y, 1.28, 0.0),
        "wick_fixture_09" => (Vec2::Y, 0.0, 1.28),
        "tallage_fixture_04" => (Vec2::X, 0.0, 1.12),
        "tallage_fixture_06" => (Vec2::X, 1.12, 0.0),
        "gradine_fixture_02" => (Vec2::X, 1.35, 0.0),
        "gradine_fixture_06" => (Vec2::X, 0.0, 1.35),
        "gradine_fixture_05" => (Vec2::Y, 0.70, 0.0),
        "gradine_fixture_08" => (Vec2::Y, 0.0, 0.70),
        // The cistern drain and roof post, toll house arcade and smoke rack.
        "wick_fixture_10" | "wick_fixture_11" => (Vec2::Y, 0.0, 0.44),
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

/// One frame, three dyes and six complete displays shared across the city.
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
            cloth: [[0.83, 0.21, 0.18], [0.36, 0.68, 0.86], [1.1, 0.74, 0.31]]
                .map(|dye| meshes.add(canopy(dye).into_mesh())),
            goods: [Wick, Wax, Apples, Provisions, Herring, Eels]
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

/// A length of square stock, including the end grain visible at the feet.
fn spar(mesh: &mut MeshData, from: Vec3, to: Vec3, width: f32) {
    let first = mesh.positions.len();
    let delta = to - from;
    let rotation = Quat::from_rotation_arc(Vec3::Y, delta.normalize());
    block(mesh, Vec3::ZERO, Vec3::new(width, delta.length(), width));
    place(mesh, first, (from + to) * 0.5, rotation);
}

fn frame() -> MeshData {
    let mut wood = MeshData::default();
    for side in [-1.0, 1.0] {
        let post = POST_X * side;
        let leg = 1.68 * side;
        wood.set_brush([2.35, 2.10, 1.80]);
        for end in [-1.0, 1.0] {
            block(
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
        block(
            &mut wood,
            Vec3::new(leg, BOARD - 0.13, 0.0),
            Vec3::new(0.16, 0.10, 2.04),
        );
        block(
            &mut wood,
            Vec3::new(leg, 0.33, 0.0),
            Vec3::new(0.08, 0.08, 1.72),
        );
        block(
            &mut wood,
            Vec3::new(post, RAIL, 0.0),
            Vec3::new(0.085, 0.09, 2.44),
        );
    }
    for i in 0..8 {
        // Scrubbed planks catch more light than the weathered uprights.
        let tint = 3.8 + (i * 3 % 5) as f32 * 0.32;
        wood.set_brush([tint, tint * 0.88, tint * 0.73]);
        block(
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
/// is carried through the skirt, including its little sawtooth points.
fn canopy(dye: [f32; 3]) -> MeshData {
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
        let tint = if i / 2 % 2 == 0 { 1.0 } else { 0.83 };
        for j in 0..ROWS {
            let corners = [
                point(i, j),
                point(i, j + 1),
                point(i + 1, j + 1),
                point(i + 1, j),
            ];
            panel(corners, tint, corners.map(|p| p.xz() / 2.4));
        }
        for j in [0, ROWS] {
            let (a, b) = (point(i, j), point(i + 1, j));
            let hem = |n: i32| Vec3::Y * (0.13 + 0.065 * (n % 2) as f32);
            let mut corners = [a, a - hem(i), b - hem(i + 1), b];
            if j == 0 {
                corners.reverse();
            }
            panel(corners, tint * 0.83, corners.map(|p| p.xy() / 1.2));
        }
    }
    cloth
}

fn wares(kind: Goods) -> MeshData {
    use Goods::*;
    let mut mesh = MeshData::default();
    if matches!(kind, Wick | Wax | Eels) {
        mesh.set_brush([0.24, 0.13, 0.048]);
        block(
            &mut mesh,
            Vec3::Y * RAIL,
            Vec3::new(POST_X * 2.0, 0.046, 0.046),
        );
    }
    let (left, right) = (-1.04, 1.04);
    match kind {
        Wick | Provisions => {
            combs(&mut mesh, left);
            apples(&mut mesh, right);
            if kind == Wick {
                tapers(&mut mesh, left);
            }
        }
        Wax => {
            for x in [left, right] {
                combs(&mut mesh, x);
                tapers(&mut mesh, x);
            }
        }
        Apples => {
            apples(&mut mesh, left);
            apples(&mut mesh, right);
        }
        Herring | Eels => {
            fish_boards(&mut mesh);
            if kind == Eels {
                eels(&mut mesh);
            }
        }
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

fn tapers(mesh: &mut MeshData, x: f32) {
    for pair in 0..7 {
        let hook = Vec3::new(x + (pair as f32 - 3.0) * 0.27, RAIL + 0.026, 0.0);
        let wax = if pair % 3 == 0 {
            [0.96, 0.63, 0.20]
        } else {
            [1.0, 0.88, 0.58]
        };
        for side in [-1.0, 1.0] {
            // Dip a length of wick in pairs, then sling its middle over the rail.
            let top = hook + Vec3::new(side * 0.055, -0.15, side * 0.028);
            let length = 0.39 + 0.023 * (pair * 3 % 5) as f32;
            mesh.set_brush([0.12, 0.064, 0.02]);
            spar(mesh, hook, top, 0.012);
            loft(
                mesh,
                &[
                    (top - Vec3::Y * length, 0.041),
                    (top - Vec3::Y * 0.026, 0.031),
                    (top, 0.016),
                ],
                Vec3::X,
                Vec3::NEG_Z,
                8,
                |_| wax,
            );
        }
    }
}

fn combs(mesh: &mut MeshData, x: f32) {
    // Thick cut combs, staggered like the cells on the two open faces.
    for (i, (dx, dz)) in [(-0.49, -0.26), (0.0, 0.23), (0.52, -0.16)]
        .into_iter()
        .enumerate()
    {
        let base = Vec3::new(x + dx, BOARD, dz);
        let rows = if i == 0 { 5 } else { 4 };
        let height = 0.041 + rows as f32 * 0.0825;
        mesh.set_brush([0.54, 0.195, 0.014]);
        block(
            mesh,
            base + Vec3::Y * (height * 0.5),
            Vec3::new(0.70, height, 0.155),
        );
        for row in 0..rows {
            let n = 7 - row % 2;
            for col in 0..n {
                let cell = base
                    + Vec3::new(
                        (col as f32 - (n - 1) as f32 * 0.5) * 0.0953,
                        0.061 + row as f32 * 0.0825,
                        0.0,
                    );
                let amber = 0.38 + 0.057 * ((col + 2 * row) % 4) as f32;
                mesh.set_brush([1.0, amber, 0.033]);
                for side in [-1.0, 1.0] {
                    let center = cell + Vec3::Z * (side * 0.080);
                    let corner = |k| {
                        let (s, c) = (TAU * k as f32 / 6.0).sin_cos();
                        center + Vec3::new(-s * side, c, 0.0) * 0.048
                    };
                    for k in 1..5 {
                        mesh.triangle(
                            [corner(0), corner(k), corner(k + 1)],
                            [Vec2::ZERO; 3],
                            false,
                        );
                    }
                }
            }
        }
    }
}

fn apples(mesh: &mut MeshData, x: f32) {
    // Four offset courses. Each fruit above the bottom rests in the hollow
    // left by four below it. Only exposed fruit needs a stalk.
    for layer in 0..4 {
        for row in 0..4 - layer {
            for col in 0..8 - layer {
                let center = Vec3::new(
                    x + (col as f32 - (7 - layer) as f32 * 0.5) * 0.18,
                    BOARD + 0.082 + layer as f32 * 0.113,
                    (row as f32 - (3 - layer) as f32 * 0.5) * 0.18 + 0.15,
                );
                let pick = (layer + row * 3 + col * 7) % 11;
                let skin = match pick {
                    0 | 4 => [0.88, 0.28, 0.036],
                    1 | 7 => [0.39, 0.47, 0.058],
                    _ if x < 0.0 => [0.59, 0.55, 0.055],
                    _ => [0.78, 0.042, 0.022],
                };
                let apple = [
                    (-0.082, 0.032),
                    (-0.045, 0.074),
                    (0.018, 0.091),
                    (0.069, 0.060),
                    (0.079, 0.027),
                ]
                .map(|(h, r)| (center + Vec3::Y * h, r));
                loft(mesh, &apple, Vec3::X, Vec3::NEG_Z, 8, |_| skin);
                if row == 0 || row == 3 - layer || col == 0 || col == 7 - layer {
                    mesh.set_brush([0.098, 0.049, 0.014]);
                    spar(
                        mesh,
                        center + Vec3::Y * 0.07,
                        center + Vec3::new(0.018, 0.115, 0.0),
                        0.011,
                    );
                }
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
        tally,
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
        assert_eq!(parts.len(), 43 * 3);
        // The bread counter has a sheet of its own outside the 43 plots.
        let mut roofs = vec![("Averil's bread awning", bread_awning::cloth_pose())];
        let mut wick = BTreeSet::new();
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
            let name = if id == "osanne_vells_stall" {
                "Osanne Vell's stall".to_owned()
            } else {
                format!("stall [{id}]")
            };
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
            if id.starts_with("wick_") {
                wick.insert(kind);
            }
            if id.starts_with("maren_") {
                maren.insert(kind);
            }
            if id.starts_with("osanne_") {
                assert_eq!(kind, Goods::Wax);
            }
        }
        assert_eq!(
            wick,
            BTreeSet::from([Goods::Wick, Goods::Wax, Goods::Apples])
        );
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
        assert_eq!(stands.len(), 43);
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

    #[test]
    fn four_posts_carry_a_sagging_sheet_above_an_open_trestle() {
        let wood = frame();
        let cloth = canopy([1.0; 3]);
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
        for kind in [Wick, Wax, Apples, Provisions, Herring, Eels] {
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
            assert_eq!(hanging, matches!(kind, Wick | Wax | Eels), "{kind:?}");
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
