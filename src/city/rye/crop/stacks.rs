use super::{DynamicBarrier, MeshData, Road, Strip, TAU, vec2, vec3};
use bevy::prelude::*;

// Courses from the ground up. Each gives height, radius and the colour
// of the band leading up to it, in linear multiples of the thatch.
const HAY: Vec3 = vec3(5.41, 3.28, 1.17);
const CAP: Vec3 = vec3(3.43, 1.92, 0.96);
const WITHY: Vec3 = vec3(0.47, 0.27, 0.16);
const RICK: &[(f32, f32, Vec3)] = &[
    (-0.05, 2.25, HAY),
    (0.32, 2.39, CAP),
    (3.17, 2.74, HAY),
    (3.25, 3.18, WITHY),
    (3.48, 3.21, CAP),
    (5.66, 0.86, CAP),
    (5.98, 0.19, CAP),
    (6.28, 0.08, WITHY),
];
const STOOK: &[(f32, f32, Vec3)] = &[
    (-0.03, 0.64, HAY),
    (0.85, 0.21, HAY),
    (0.94, 0.20, WITHY),
    (1.32, 0.39, HAY),
    (1.42, 0.26, CAP),
];

pub(super) fn ricks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    straw: &Handle<StandardMaterial>,
    road: Road,
    #[cfg(test)] trial: Option<&crate::city::terrain_trial::View>,
) {
    let side = if road == Road::Harne { 1. } else { -1. };
    // Both caps must clear the jambs from inside each gate. The Wool
    // road bends away from the mill, towards the left-hand ricks.
    let [near, far] = match road {
        Road::Lantern => [15., 25.],
        Road::Brede => [8.5, 16.25],
        Road::Harne => [13., 21.],
    };
    for (out, offset, scale) in [(6., near, 1.), (9., far, 0.86)] {
        let p = road.at(road.hedge() + out, side * offset);
        #[cfg(test)]
        let p = p + Vec3::Y * trial.map_or(0., |view| view.ground(p.xz()));
        let mut mesh = MeshData::default();
        stack(&mut mesh, Vec3::ZERO, scale, offset, 20, RICK);
        commands.spawn((
            Name::new(format!("{road:?} hayrick")),
            Mesh3d(meshes.add(mesh.into_mesh())),
            MeshMaterial3d(straw.clone()),
            Transform::from_translation(p),
        ));
        // A solid core for the player, wholly outside the navigable
        // city. Keep these out of the cadastral footprint export.
        commands.spawn((
            Name::new(format!("{road:?} hayrick core")),
            DynamicBarrier {
                half_size: vec3(1.86, 2., 1.86) * scale,
                active: true,
            },
            Transform::from_translation(p + Vec3::Y * 2. * scale),
        ));
    }
}

pub(super) fn stooks(
    mesh: &mut MeshData,
    strip: Strip,
    #[cfg(test)] trial: Option<&crate::city::terrain_trial::View>,
) {
    let count = ((strip.end - strip.start) / 5.8).round() as u32;
    for i in 0..count {
        let phase = i as f32 * 4.3 + strip.rank as f32;
        let out = strip.start + (strip.end - strip.start) * (i as f32 + 0.5) / count as f32;
        let base = strip.at(out, 0.42 + 0.05 * phase.cos());
        #[cfg(test)]
        let base = base + Vec3::Y * trial.map_or(0., |view| view.ground(base.xz()));
        stack(mesh, base, 1. + 0.08 * phase.sin(), phase, 10, STOOK);
    }
}

fn stack(
    mesh: &mut MeshData,
    base: Vec3,
    scale: f32,
    phase: f32,
    sides: usize,
    courses: &[(f32, f32, Vec3)],
) {
    let point = |i: usize, (height, radius, _): (f32, f32, Vec3)| {
        let a = TAU * (i % sides) as f32 / sides as f32 + phase;
        let r = radius * (1. + 0.064 * (a * 3.).sin() + 0.043 * (a * 7.).cos());
        let h = height * (1. + 0.024 * (a * 4.).cos());
        base + scale * vec3(r * a.cos() + 0.045 * height, h, r * a.sin())
    };
    let last = *courses.last().unwrap();
    let top = base + scale * vec3(0.045 * last.0, last.0 * 1.03, 0.);
    for i in 0..sides {
        let shade = 0.97 + 0.14 * (phase + i as f32 * 2.57).sin();
        for pair in courses.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            let a = point(i, low);
            let b = point(i, high);
            let c = point(i + 1, high);
            let d = point(i + 1, low);
            let u = i as f32 * 0.26;
            let v = |y: f32| -y * 0.36;
            mesh.set_brush((high.2 * shade).to_array());
            mesh.quad(
                [a, b, c, d],
                (b - a).cross(d - a),
                [
                    vec2(u, v(low.0)),
                    vec2(u, v(high.0)),
                    vec2(u + 0.26, v(high.0)),
                    vec2(u + 0.26, v(low.0)),
                ],
            );
        }
        mesh.set_brush((HAY * shade).to_array());
        mesh.triangle(
            [point(i, last), top, point(i + 1, last)],
            [Vec2::ZERO, Vec2::Y, Vec2::X],
            true,
        );
    }
}
