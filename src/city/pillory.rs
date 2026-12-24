//! The Bellstand's split stock. All its measurements are in the
//! prisoner's axes, in metres above the paving. -Z is the front.
use super::*;
use cathedral_sim::custody::pillory::{FACING, FEET};

pub(crate) const SEAM: f32 = 1.29;
pub(crate) const WRIST: f32 = 0.435;
pub(crate) const DEPTH: f32 = 0.38;
const HALF: f32 = 0.040;
const END: f32 = 0.855;
const HOLES: [(f32, f32, f32); 3] = [
    (-WRIST, 0.080, 0.080),
    (0.0, 0.140, 0.177),
    (WRIST, 0.080, 0.080),
];
const HIT: Vec3 = Vec3::new(0.253, SEAM + 0.115, -HALF - 0.004);

fn frame() -> Transform {
    Transform::from_xyz(FEET.x as f32 + DEPTH, 0.0, FEET.z as f32)
        .with_rotation(Quat::from_rotation_y(FACING as f32))
}

pub(crate) fn impact_point() -> Vec3 {
    frame().transform_point(HIT)
}

type Tint = [f32; 3];
// All of it has the picture of the oak, which is about as dark as a seventh of white. The iron is
// tinted against that.
const OAK: Tint = bell_square::OAK;
const LOWER: Tint = [0.64, 0.60, 0.56];
const END_GRAIN: Tint = [0.36, 0.32, 0.28];
const IRON: Tint = [0.35, 0.39, 0.49];
const WORN: Tint = [1.29, 1.38, 1.48];

/// A face of the stock, whose grain runs from post to post.
fn face(mesh: &mut MeshData, tint: Tint, points: [Vec3; 4]) {
    mesh.set_brush(tint);
    let normal = (points[1] - points[0]).cross(points[2] - points[0]);
    let first = mesh.positions.len();
    mesh.quad(points, normal, [Vec2::ZERO; 4]);
    bell_square::grain(mesh, first..first + 4, Vec3::X);
}

// Extrude each strip between the split (or the chisel cut) and
// the outer edge. The holes go all the way through, including the
// backs and the darker edges inside the stock.
fn plank(mesh: &mut MeshData, upper: bool) {
    let sign = if upper { 1.0 } else { -1.0 };
    let tint = if upper { OAK } else { LOWER };
    let edge = SEAM + sign * 0.225;
    let seam = SEAM + sign * 0.004;
    let mut line = vec![vec2(-END, seam)];
    for (x, rx, ry) in HOLES {
        for step in 0..=18 {
            let a = PI * step as f32 / 18.0;
            line.push(vec2(x - rx * a.cos(), seam + sign * ry * a.sin()));
        }
    }
    line.push(vec2(END, seam));
    if !upper {
        line.reverse();
    }
    let back = Vec3::Z * (2.0 * HALF);
    for pair in line.windows(2) {
        let a = pair[0].extend(-HALF);
        let b = pair[1].extend(-HALF);
        let c = vec3(b.x, edge, -HALF);
        let d = vec3(a.x, edge, -HALF);
        face(mesh, tint, [a, d, c, b]);
        face(mesh, tint, [a + back, b + back, c + back, d + back]);
        face(mesh, END_GRAIN, [a, b, b + back, a + back]);
    }
    let a = vec3(-sign * END, edge, -HALF);
    let b = vec3(sign * END, edge, -HALF);
    face(mesh, tint, [a, a + back, b + back, b]);
    for (outer, inner) in [(a, line[0]), (b, *line.last().unwrap())] {
        let inner = inner.extend(-HALF);
        let (p, q) = if outer == a {
            (outer, inner)
        } else {
            (inner, outer)
        };
        face(mesh, END_GRAIN, [p, q, q + back, p + back]);
    }
}

fn block(mesh: &mut MeshData, tint: Tint, centre: Vec3, size: Vec3) {
    mesh.set_brush(tint);
    let first = mesh.positions.len();
    add_oriented_box(mesh, centre, size * 0.5, Vec2::X);
    let along = if size.x >= size.max_element() {
        Vec3::X
    } else if size.y >= size.max_element() {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let corners = first..mesh.positions.len();
    bell_square::grain(mesh, corners, along);
}

fn stock() -> MeshData {
    let mut mesh = MeshData::default();
    plank(&mut mesh, true);
    plank(&mut mesh, false);
    for side in [-1.0, 1.0] {
        let x = side * 0.704;
        let post = vec3(x, 0.0, 0.111);
        block(
            &mut mesh,
            OAK,
            post + 0.824 * Vec3::Y,
            vec3(0.116, 1.648, 0.142),
        );
        mesh.set_brush(OAK);
        let tip = mesh.positions.len();
        for i in 0..4 {
            let corner = |k| {
                post + vec3(
                    if k == 0 || k == 3 { -0.058 } else { 0.058 },
                    1.648,
                    if k < 2 { -0.071 } else { 0.071 },
                )
            };
            mesh.triangle(
                [corner((i + 1) % 4), corner(i), post + 1.725 * Vec3::Y],
                [Vec2::ZERO; 3],
                true,
            );
        }
        let corners = tip..mesh.positions.len();
        bell_square::grain(&mut mesh, corners, Vec3::Y);
        // Splayed feet, each braced in two directions.
        block(
            &mut mesh,
            END_GRAIN,
            post + Vec3::Y * 0.045,
            vec3(0.163, 0.09, 0.97),
        );
        for z in [-1.0, 1.0] {
            let foot = post + vec3(0.077 * side, 0.065, z * 0.411);
            let top = post + vec3(0.0, 0.595, z * 0.026);
            let centre = (top + foot) * 0.5;
            let turn = Quat::from_rotation_arc(Vec3::Y, (top - foot).normalize());
            let start = mesh.positions.len();
            block(
                &mut mesh,
                OAK,
                Vec3::ZERO,
                vec3(0.075, foot.distance(top), 0.071),
            );
            for v in &mut mesh.positions[start..] {
                *v = (centre + turn * Vec3::from(*v)).to_array();
            }
            for n in &mut mesh.normals[start..] {
                *n = (turn * Vec3::from(*n)).to_array();
            }
        }
        for y in [SEAM - 0.152, SEAM + 0.152] {
            let at = vec3(x, y, -HALF);
            block(&mut mesh, IRON, at, vec3(0.052, 0.052, 0.017));
            block(
                &mut mesh,
                WORN,
                at - Vec3::Z * 0.012,
                vec3(0.031, 0.031, 0.019),
            );
        }
        // Weathered streaks following the grain. Keep clear of the holes.
        for (i, (y, length)) in [
            (0.188, 0.36),
            (0.121, 0.23),
            (0.105, 0.19),
            (0.059, 0.27),
            (-0.095, 0.30),
            (-0.144, 0.19),
            (-0.19, 0.48),
        ]
        .into_iter()
        .enumerate()
        {
            let at = vec3(
                side * (0.82 - 0.018 * (i % 3) as f32),
                SEAM + y,
                -HALF - 0.001,
            );
            let to = at - vec3(side * length, 0.007 * side, 0.0);
            let dy = Vec3::Y * if i % 2 == 0 { 0.006 } else { 0.003 };
            let mut strip = [at, to, to + dy, at + dy * 0.3];
            if side < 0.0 {
                strip.reverse();
            }
            face(&mut mesh, END_GRAIN, strip);
        }
    }
    // Hinge on the west, hasp with a blacksmith's lock on the east.
    block(
        &mut mesh,
        IRON,
        vec3(0.797, SEAM, -0.052),
        vec3(0.065, 0.137, 0.026),
    );
    block(
        &mut mesh,
        WORN,
        vec3(0.797, SEAM, -0.071),
        vec3(0.084, 0.023, 0.022),
    );
    block(
        &mut mesh,
        IRON,
        vec3(-0.787, SEAM, -0.053),
        vec3(0.060, 0.168, 0.026),
    );
    for x in [-0.809, -0.765] {
        block(
            &mut mesh,
            WORN,
            vec3(x, SEAM - 0.058, -0.082),
            vec3(0.013, 0.065, 0.013),
        );
    }
    block(
        &mut mesh,
        WORN,
        vec3(-0.787, SEAM - 0.028, -0.082),
        vec3(0.054, 0.013, 0.013),
    );
    block(
        &mut mesh,
        IRON,
        vec3(-0.787, SEAM - 0.119, -0.084),
        vec3(0.091, 0.084, 0.054),
    );
    block(
        &mut mesh,
        WORN,
        vec3(-0.787, SEAM - 0.119, -0.113),
        vec3(0.012, 0.025, 0.006),
    );
    mesh
}

#[derive(Component, Clone, Copy)]
pub(super) enum Splash {
    Blot,
    Ray(u8),
    Run { x: f32, length: f32 },
    Drop(u8),
}

pub(crate) const LINGER: f32 = 18.0;

impl Splash {
    fn at(self, t: f32) -> Option<Transform> {
        if !(0.0..LINGER).contains(&t) {
            return None;
        }
        let spread = 1.0 - (-38.0 * t).exp();
        let shrink = ((LINGER - t) / 4.0).min(1.0);
        let mut pose = Transform::from_translation(HIT);
        match self {
            Self::Blot => {
                pose.scale = vec3(0.065, 0.057, 0.017) * (0.25 + 0.75 * spread) * shrink;
            }
            Self::Ray(i) => {
                let angle = (2.0 * PI / 9.0) * i as f32 + 0.15;
                let ray = vec3(angle.cos(), angle.sin(), 0.0);
                let len = (0.041 + (i % 3) as f32 * 0.004) * spread;
                if len < 0.001 {
                    return None;
                }
                pose.translation += ray * len * shrink;
                pose.rotation = Quat::from_rotation_z(angle - PI / 2.0);
                pose.scale = vec3(0.012, len, 0.006) * shrink;
            }
            Self::Run { x, length } => {
                let run = length * (1.0 - (-t * 0.68).exp());
                pose.translation += vec3(x * shrink, -run * shrink / 2.0, -0.003);
                pose.scale = vec3(0.010, run / 2.0 + 0.01, 0.008) * shrink;
            }
            Self::Drop(i) => {
                // Out from the impact only. There is no inbound flight,
                // thrower or hand gesture to give the game away.
                let a = i as f32 * 2.4;
                let v = vec3(
                    a.cos() * 1.12,
                    0.7 + a.sin() * 1.38,
                    -0.42 - 0.11 * (i % 5) as f32,
                );
                pose.translation += v * t - Vec3::Y * (4.905 * t * t);
                if pose.translation.y < 0.018 {
                    return None;
                }
                pose.rotation =
                    Quat::from_rotation_arc(Vec3::Y, (v - Vec3::Y * (9.81 * t)).normalize());
                pose.scale = vec3(0.009, 0.017, 0.009) * (1.0 + 0.23 * (i % 3) as f32);
            }
        }
        Some(pose)
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    shapes: &CityMeshes,
    oak: &Handle<StandardMaterial>,
    trial: Option<&terrain_trial::View>,
) {
    let pose = frame();
    let mesh = stock().into_mesh().with_generated_tangents();
    let mesh = mesh.expect("every corner has its place on the picture");
    let pose = pose.with_translation(
        pose.translation + Vec3::Y * trial.map_or(0., |view| view.ground(pose.translation.xz())),
    );
    let yolk = palette.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.65, 0.044),
        perceptual_roughness: 0.19,
        reflectance: 0.58,
        ..default()
    });
    commands
        .spawn((
            Name::new("The Bellstand pillory"),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(oak.clone()),
            pose,
        ))
        .with_children(|stock| {
            for splash in [
                Splash::Blot,
                Splash::Run {
                    x: -0.040,
                    length: 0.18,
                },
                Splash::Run {
                    x: 0.001,
                    length: 0.31,
                },
                Splash::Run {
                    x: 0.046,
                    length: 0.245,
                },
            ]
            .into_iter()
            .chain((0..9).map(Splash::Ray))
            .chain((0..13).map(Splash::Drop))
            {
                stock.spawn((
                    splash,
                    Mesh3d(shapes.sphere.clone()),
                    MeshMaterial3d(yolk.clone()),
                    Visibility::Hidden,
                    NotShadowCaster,
                ));
            }
        });
}

pub(super) fn animate(
    time: Res<Time>,
    hit: Option<Res<crate::soundscape::WetStrike>>,
    mut parts: Query<(&Splash, &mut Visibility, &mut Transform)>,
) {
    let Some(hit) = hit else { return };
    let elapsed = hit.0.map(|start| (time.elapsed_secs_f64() - start) as f32);
    if !hit.is_changed() && elapsed.is_none() {
        return;
    }
    for (part, mut visible, mut pose) in &mut parts {
        if let Some(at) = elapsed.and_then(|t| part.at(t)) {
            *pose = at;
            visible.set_if_neq(Visibility::Inherited);
        } else {
            visible.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pillory_stock_has_three_real_holes_and_solid_wood_at_the_impact() {
        let mesh = stock();
        // Look along Z through both planks. Test actual triangles.
        let wood = |p: Vec2| {
            mesh.indices.chunks_exact(3).any(|tri| {
                let at = |i: usize| Vec3::from(mesh.positions[tri[i] as usize]);
                let (a, b, c) = (at(0), at(1), at(2));
                if (a.z - b.z).abs() > 0.001 || (b.z - c.z).abs() > 0.001 {
                    return false;
                }
                let (a, b, c) = (a.xy(), b.xy(), c.xy());
                let side = |a: Vec2, b: Vec2| (b - a).perp_dot(p - a);
                let d = [side(a, b), side(b, c), side(c, a)];
                d.iter().all(|&x| x >= 0.0) || d.iter().all(|&x| x <= 0.0)
            })
        };
        for (x, rx, ry) in HOLES {
            for sign in [-1.0, 1.0] {
                assert!(!wood(vec2(x + 0.4 * rx, SEAM + sign * 0.63 * ry)));
                assert!(wood(vec2(x, SEAM + sign * (ry + 0.025))));
            }
        }
        assert!(wood(HIT.xy()));
        assert!(impact_point().x > FEET.x as f32 + DEPTH + HALF);
        for triangle in mesh.indices.chunks_exact(3) {
            let at = |i: usize| Vec3::from(mesh.positions[triangle[i] as usize]);
            let normal = Vec3::from(mesh.normals[triangle[0] as usize]);
            assert!((at(1) - at(0)).cross(at(2) - at(0)).dot(normal) > 0.0);
        }
    }

    #[test]
    fn pillory_strike_bursts_on_the_plank_runs_and_falls() {
        let drop = Splash::Drop(2);
        assert_eq!(
            frame().transform_point(drop.at(0.0).unwrap().translation),
            impact_point()
        );
        assert!(drop.at(0.25).unwrap().translation.z < HIT.z);
        assert!(drop.at(0.85).is_none());
        let drip = Splash::Run {
            x: 0.001,
            length: 0.31,
        };
        let early = drip.at(0.1).unwrap();
        let late = drip.at(5.0).unwrap();
        assert!(late.translation.y < early.translation.y && late.scale.y > 0.14);
        assert!(drip.at(LINGER).is_none());
    }
}
