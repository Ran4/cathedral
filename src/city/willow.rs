//! The one pollard in the dry Alder Moorings. Local +X runs right along
//! the masonry as seen from the yard and +Z comes out towards the viewer.

use super::{CityMaterials, CityPlan, MeshData, add_dressed_stone};
use bevy::{camera::visibility::VisibilityRange, prelude::*};
use std::f32::consts::TAU;

const WAREHOUSE: &str = "named_moorings_3";

fn wall(plan: &CityPlan) -> Transform {
    let range = plan
        .buildings
        .iter()
        .find(|b| b.id == WAREHOUSE)
        .expect(WAREHOUSE);
    let a = Vec2::from_array(range.polygon[0]);
    let along = (Vec2::from_array(range.polygon[3]) - a).normalize();
    // The gap between two groups of standing spots on the warehouse face.
    let foot = a + along * 8.6;
    Transform::from_xyz(foot.x, 0.0, foot.y)
        .with_rotation(Quat::from_rotation_y(-along.y.atan2(along.x)))
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    trial: Option<&super::terrain_trial::View>,
) {
    let pose = wall(plan);
    let (tree, iron) = (pose, pose);
    let (tree, iron) = trial.map_or((tree, iron), |view| {
        let raise = |lift: f32| pose.with_translation(pose.translation + Vec3::Y * lift);
        let stem = pose.transform_point(Vec3::Z * 0.72).xz();
        (raise(view.ground(stem)), raise(view.town_lift(WAREHOUSE)))
    });
    // Stretch the pale, rough plaster grain down the bark. Its two-sided
    // material also lets the thin folded leaves catch light from either side.
    for (name, data, material, pose) in [
        (
            "Alder Moorings pollard willow",
            willow(),
            &materials.plaster,
            tree,
        ),
        ("Alder Moorings iron rings", rings(), &materials.iron, iron),
    ] {
        commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(data.into_mesh())),
            MeshMaterial3d(material.clone()),
            pose,
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 65.0..85.0,
                use_aabb: true,
            },
        ));
    }
}

type Section = (Vec3, f32);

fn joint(x: f32, y: f32, z: f32, radius: f32) -> Section {
    (Vec3::new(x, y, z), radius)
}

// Carry the section around bends so the grain follows the limb. The old
// trunk has deep ridges and a long dark cleft on its yard side.
fn sweep(mesh: &mut MeshData, path: &[Section], sides: u32) {
    swept(mesh, path, sides, 0.);
}

// As `sweep`, with cracks along the limb: `bark` is 1 for old dead wood.
fn swept(mesh: &mut MeshData, path: &[Section], sides: u32, bark: f32) {
    let mut front = Vec3::Z;
    let mut length = 0.0;
    let last = path.len() - 1;
    for (i, &(p, r)) in path.iter().enumerate() {
        let (before, r0) = path[i.saturating_sub(1)];
        let (after, r1) = path[(i + 1).min(last)];
        let axis = (after - before).normalize();
        let across = axis.cross(front).normalize();
        front = across.cross(axis);
        length += p.distance(before);
        let start = mesh.positions.len() as u32;
        for j in 0..=sides {
            let u = j as f32 / sides as f32;
            let angle = u * TAU;
            let (s, c) = angle.sin_cos();
            let radial = front * c + across * s;
            let grain = (angle * 7.0 + length).cos() * (angle * 3.0 - length * 0.6).cos();
            let split = if r > 0.3 {
                ((c - 0.91) / 0.09).max(0.0) * (1.0 - ((p.y - 1.2) / 0.82).powi(2)).max(0.0)
            } else {
                0.0
            };
            let radius = r * (1.0 + (r * 0.32 + 0.09 * bark) * grain - 0.44 * split);
            let light = 0.82 - 0.17 * bark + (0.18 + 0.20 * bark) * grain;
            mesh.vertex_shaded(
                p + radial * radius,
                radial - axis * ((r1 - r0) / before.distance(after)),
                Vec2::new(u * 3.0, length * 0.38),
                light * (1.0 - 0.98 * split),
            );
            if i > 0 && j > 0 {
                let b = start + j;
                let a = b - sides - 1;
                mesh.indices
                    .extend_from_slice(&[a - 1, a, b, a - 1, b, b - 1]);
            }
        }
        // All starts are buried in the ground, parent wood or the staple.
        if i == last {
            for j in 0..sides {
                let a = (start + j) as usize;
                let edge = [a, a + 1].map(|k| Vec3::from_array(mesh.positions[k]));
                mesh.triangle([p, edge[0], edge[1]], [Vec2::ZERO; 3], false);
            }
        }
    }
}

fn willow() -> MeshData {
    let mut mesh = MeshData::default();
    mesh.set_brush([0.41, 0.39, 0.34]);
    let trunk = [
        joint(0.00, -0.08, 0.72, 0.58),
        joint(-0.02, 0.23, 0.69, 0.47),
        joint(0.01, 0.60, 0.67, 0.40),
        joint(0.04, 1.16, 0.69, 0.38),
        joint(-0.03, 1.70, 0.73, 0.42),
        joint(-0.06, 2.00, 0.77, 0.54),
        joint(-0.07, 2.30, 0.80, 0.73),
        joint(0.01, 2.58, 0.82, 0.64),
        joint(0.03, 2.76, 0.81, 0.44),
    ];
    sweep(&mut mesh, &trunk, 32);

    // The three old arms fan out separately before each divides. They are dead and grey, and
    // broken off at the end.
    mesh.set_brush([0.32, 0.365, 0.53]);
    for (limb, fork) in [
        (
            [
                joint(-0.36, 2.32, 0.84, 0.23),
                joint(-1.04, 2.68, 0.96, 0.18),
                joint(-1.73, 2.97, 1.18, 0.12),
                joint(-2.31, 3.42, 1.26, 0.085),
                joint(-2.47, 3.68, 1.22, 0.062),
            ],
            Vec3::new(-2.64, 3.12, 1.55),
        ),
        (
            [
                joint(-0.23, 2.51, 0.71, 0.24),
                joint(-0.62, 3.11, 0.65, 0.19),
                joint(-1.12, 3.68, 0.56, 0.15),
                joint(-1.43, 4.23, 0.73, 0.110),
                joint(-1.52, 4.63, 0.78, 0.075),
            ],
            Vec3::new(-2.13, 4.10, 0.83),
        ),
        (
            [
                joint(0.09, 2.55, 0.97, 0.25),
                joint(-0.09, 3.26, 1.10, 0.21),
                joint(0.04, 3.98, 1.26, 0.17),
                joint(-0.06, 4.68, 1.36, 0.125),
                joint(-0.18, 5.10, 1.31, 0.088),
            ],
            Vec3::new(0.64, 4.97, 1.02),
        ),
    ] {
        swept(&mut mesh, &limb, 20, 1.);
        let elbow = limb[2].0.lerp(fork, 0.54) - Vec3::Y * 0.09;
        swept(
            &mut mesh,
            &[(limb[2].0, 0.10), (elbow, 0.070), (fork, 0.042)],
            12,
            1.,
        );
        for (root, end) in [(limb[3].0, limb[4].0), (elbow, fork)] {
            let tip = end.lerp(root, 0.37);
            let spur = tip + (end - root).rotate_z(0.92) * 0.63;
            sweep(&mut mesh, &[(tip, 0.034), (spur, 0.009)], 6);
        }
    }

    let bow = [
        joint(0.26, 2.38, 0.91, 0.25),
        joint(0.69, 2.97, 1.21, 0.21),
        joint(1.06, 3.36, 1.71, 0.17),
        joint(1.50, 3.62, 2.13, 0.13),
        joint(2.26, 3.87, 2.36, 0.10),
        joint(3.12, 3.82, 2.48, 0.078),
        joint(3.85, 3.59, 2.37, 0.054),
        joint(4.28, 3.19, 2.28, 0.025),
    ];
    mesh.set_brush([0.44, 0.32, 0.22]);
    sweep(&mut mesh, &bow, 14);
    for (i, pair) in bow[3..].windows(2).enumerate() {
        for j in 0..7 {
            let base = pair[0].0.lerp(pair[1].0, j as f32 / 7.0);
            trail(&mut mesh, base, (i * 7 + j) as f32);
        }
    }

    // A few leaves just proud of the yard surface (y = 0.012).
    for (i, (x, z)) in [
        (1.11, 2.79),
        (1.45, 2.18),
        (1.63, 2.40),
        (1.78, 2.25),
        (2.12, 3.06),
        (2.72, 2.43),
        (3.45, 2.61),
        (3.68, 2.34),
        (3.90, 2.68),
        (4.11, 2.53),
        (4.54, 2.94),
    ]
    .into_iter()
    .enumerate()
    {
        let t = i as f32;
        let root = Vec3::new(x, 0.018, z);
        let (s, c) = (t * 2.41).sin_cos();
        mesh.set_brush([1.10, 0.80 + s * 0.16, 0.26]);
        leaf(
            &mut mesh,
            root,
            Vec3::new(c, 0.025, s) * 0.23,
            Vec3::new(s, 0.0, -c) * 0.041,
        );
    }
    mesh
}

fn trail(mesh: &mut MeshData, base: Vec3, seed: f32) {
    let spread = Vec3::new((seed * 1.93).cos() * 0.30, 0.0, (seed * 2.63).sin() * 0.33);
    let shoulder = base + spread + Vec3::Y * (0.12 + 0.08 * (seed * 0.94).sin());
    let tip = Vec3::new(
        shoulder.x + 0.12 * (seed * 3.5).sin(),
        0.28 + 1.05 * (seed * 0.81).cos().powi(4),
        shoulder.z.max(2.07),
    );
    let middle = shoulder.lerp(tip, 0.45) + Vec3::X * (seed * 1.23).sin() * 0.12;
    let shoot = [
        (base, 0.020),
        (shoulder, 0.014),
        (middle, 0.009),
        (tip, 0.004),
    ];
    mesh.set_brush([0.24, 0.31, 0.14]);
    sweep(mesh, &shoot, 5);
    let mut angle = seed;
    for pair in shoot.windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        let count = (a.distance(b) / 0.058).ceil() as usize;
        for j in 0..count {
            let root = a.lerp(b, j as f32 / count as f32);
            angle += 2.40;
            let (s, c) = angle.sin_cos();
            let out = Vec3::new(c, 0.0, s);
            let fall = 0.175 + 0.04 * (angle * 1.47).sin();
            let light = (angle * 0.71).cos();
            // Dull and a little grey, as the leaves of a willow are.
            mesh.set_brush([
                0.26 + 0.09 * light,
                0.43 + 0.13 * light,
                0.15 + 0.04 * light,
            ]);
            leaf(
                mesh,
                root,
                out * 0.125 - Vec3::Y * fall,
                (out * fall + Vec3::Y * 0.125) * 0.17,
            );
        }
    }
}

/// Two tapered halves folded along a raised midrib.
fn leaf(mesh: &mut MeshData, base: Vec3, delta: Vec3, half: Vec3) {
    let mid = base + delta * 0.39;
    let normal = delta.cross(half).normalize();
    let tilt = half.normalize() * 0.43;
    let a = mesh.vertex_shaded(base, normal, Vec2::new(0.0, 0.03), 0.54);
    let l = mesh.vertex_shaded(mid - half, normal - tilt, Vec2::new(0.08, 0.0), 0.77);
    let m = mesh.vertex(mid + normal * 0.012, normal, Vec2::new(0.08, 0.03));
    let r = mesh.vertex_shaded(mid + half, normal + tilt, Vec2::new(0.08, 0.06), 0.82);
    let b = mesh.vertex(base + delta, normal, Vec2::new(0.2, 0.03));
    mesh.indices
        .extend_from_slice(&[a, l, m, m, l, b, a, m, r, m, b, r]);
}

const RINGS: [f32; 3] = [-3.88, -1.84, 5.87];

fn rings() -> MeshData {
    let mut iron = MeshData::default();
    for x in RINGS {
        // The staple buries both ends of a continuous round bar. The Cut's
        // small block rings would show gaps at this diameter and eye distance.
        let staple = Vec3::new(x, 1.14, 0.063);
        iron.set_brush([2.7, 1.6, 1.1]);
        add_dressed_stone(
            &mut iron,
            Vec3::new(x, 1.19, 0.014),
            Vec3::new(0.091, 0.12, 0.020),
        );
        iron.reset_brush();
        add_dressed_stone(&mut iron, staple, Vec3::new(0.059, 0.083, 0.066));
        let hoop: [_; 21] = std::array::from_fn(|i| {
            let (s, c) = (i as f32 * TAU / 20.0).sin_cos();
            (
                staple + Vec3::new(0.176 * s, 0.19 * (c - 1.0), 0.018),
                0.030,
            )
        });
        sweep(&mut iron, &hoop, 8);
    }
    iron
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{plan, point_in_polygon, segment_distance_squared};
    use cathedral_sim::NavData;
    use std::ops::Range;

    // Intersect the actual triangles with a horizontal plane, then merge
    // overlapping spans as seen from the yard. A filled disc reads as one
    // span through its centre, a hoop as two.
    fn spans(mesh: &MeshData, y: f32, keep: fn([f32; 4]) -> bool) -> Vec<Range<f32>> {
        let mut cuts = Vec::new();
        for t in mesh.indices.chunks_exact(3) {
            if !keep(mesh.colors[t[0] as usize]) {
                continue;
            }
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[t[i] as usize]));
            let mut xs = [(a, b), (b, c), (c, a)]
                .into_iter()
                .filter(|(p, q)| (p.y < y) != (q.y < y))
                .map(|(p, q)| p.lerp(q, (y - p.y) / (q.y - p.y)).x);
            if let (Some(l), Some(r)) = (xs.next(), xs.next()) {
                cuts.push(l.min(r)..l.max(r));
            }
        }
        cuts.sort_by(|a, b| a.start.total_cmp(&b.start));
        let mut merged: Vec<Range<f32>> = Vec::new();
        for part in cuts {
            if let Some(last) = merged.last_mut()
                && part.start <= last.end + 0.001
            {
                last.end = last.end.max(part.end);
            } else {
                merged.push(part);
            }
        }
        merged
    }

    #[test]
    fn three_bare_arms_and_only_one_trailing_over_fallen_leaves() {
        let tree = willow();
        let bare = spans(&tree, 3.24, |[r, g, b, _]| r < g && g < b);
        assert_eq!(bare.len(), 3);

        // Count the living bough below its dipping tip. At the height of
        // the bare arms the same arch crosses the plane on both sides.
        let living_wood = |[r, g, _, _]: [f32; 4]| r > g * 1.3;
        assert_eq!(spans(&tree, 3.0, living_wood).len(), 1);
        let live = spans(&tree, 3.24, living_wood);
        assert_eq!(live.len(), 2);
        assert!(bare[2].end < live[0].start);
        assert!(live[0].end + 2.0 < live[1].start);
        assert_eq!(spans(&tree, 1.0, |[r, g, _, _]| r > g).len(), 1);

        let mut low_green = 0;
        let mut gold = 0;
        for (&[x, y, z], &[r, g, _, _]) in tree.positions.iter().zip(&tree.colors) {
            assert!(Vec3::new(x, y, z).is_finite());
            if g > 1.5 * r {
                assert!(x > live[0].start && y > 0.012);
                low_green += usize::from(y < 0.30);
            }
            if r > 1.0 {
                assert!(x > live[0].start && (0.012..0.05).contains(&y));
                gold += 1;
            }
        }
        assert!(low_green > 10 && gold > 10);
    }

    #[test]
    fn three_open_rings_hang_below_their_wall_fixings() {
        let iron = rings();
        for y in [0.85, 0.95, 1.05] {
            let bars = spans(&iron, y, |_| true);
            assert_eq!(bars.len(), 6);
            for (pair, x) in bars.chunks_exact(2).zip(RINGS) {
                assert!(pair[0].end < x - 0.09 && pair[1].start > x + 0.09);
            }
        }
        for x in RINGS {
            assert!(
                iron.positions
                    .iter()
                    .any(|&[u, y, z]| (u - x).abs() < 0.1 && z <= 0.0 && y > 1.1)
            );
        }
    }

    #[test]
    fn pollard_clears_the_shipped_lanes_and_the_residents_along_the_wall() {
        let plan = plan::load();
        let pose = wall(&plan);
        let yard = plan
            .sites
            .iter()
            .find(|s| s.id == "alder_moorings")
            .unwrap();
        let nav = NavData::from_parts(
            include_str!("../../assets/world/navigation.json"),
            include_bytes!("../../assets/world/navigation.bin"),
        )
        .unwrap();
        assert_ne!(nav.door(WAREHOUSE).unwrap().edge, 3);
        let tree = willow();
        let iron = rings();
        let low: Vec<_> = tree
            .positions
            .iter()
            .chain(&iron.positions)
            .filter(|p| p[1] < 2.0)
            .map(|&p| pose.transform_point(Vec3::from_array(p)).xz())
            .collect();
        assert!(low.iter().all(|&p| point_in_polygon(p, &yard.polygon)));

        // Keep the entire footprint outside even the widest allowed lane.
        let center = pose.transform_point(Vec3::new(1.0, 0.0, 1.5)).xz();
        let radius = low.iter().map(|p| p.distance(center)).fold(0.0, f32::max);
        let node = |i| nav.node_point(i).as_vec3().xz();
        for (i, edges) in nav.adjacency().iter().enumerate() {
            for edge in edges {
                assert!(
                    segment_distance_squared(center, node(i), node(edge.to))
                        > (radius + edge.half_width_m as f32).powi(2)
                );
            }
        }
        // Residents can walk from the first spot in a patch to every other.
        for patch in nav
            .resident_places()
            .patches
            .iter()
            .filter(|p| p.building == WAREHOUSE)
        {
            let start = patch.spots[0].position().as_vec3().xz();
            for spot in &patch.spots {
                let end = spot.position().as_vec3().xz();
                assert!(
                    low.iter().all(|&p| segment_distance_squared(p, start, end)
                        > (nav.grid().agent_radius_m as f32).powi(2)),
                    "{}",
                    spot.id
                );
            }
        }
    }
}
