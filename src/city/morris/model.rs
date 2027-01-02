use super::on_the_stone;
use crate::city::MeshData;
use bevy::prelude::*;
use cathedral_sim::merels::LINES;
use std::f32::consts::TAU;

pub(super) fn scratches() -> Mesh {
    let mut mesh = MeshData::default();
    for (i, [a, _, b]) in LINES.into_iter().enumerate() {
        let (a, b) = (on_the_stone(a), on_the_stone(b));
        let along = (b - a).normalize();
        let across = along.cross(Vec3::Y);
        // A dark cut with a fine lip of fresh stone along one edge. The tool
        // wavers, varies in pressure and runs a little beyond the corners.
        let edge = |n: usize| {
            let phase = (i * 13 + n) as f32 * 1.43;
            let t = n as f32 / 10.0;
            let p = (a - along * 0.005).lerp(b + along * 0.006, t)
                + across * (0.0011 * phase.sin())
                + Vec3::Y * (0.0007 + 0.0002 * (i % 2) as f32);
            let w = 0.0026 + 0.0006 * phase.cos();
            [p - across * w, p + across * w, p + across * (w + 0.0022)]
        };
        for n in 0..10 {
            let (p, q) = (edge(n), edge(n + 1));
            for (k, tint) in [[0.008, 0.005, 0.003], [0.20, 0.175, 0.13]]
                .into_iter()
                .enumerate()
            {
                mesh.set_brush(tint);
                mesh.quad([p[k], p[k + 1], q[k + 1], q[k]], Vec3::Y, [Vec2::ZERO; 4]);
            }
        }
    }

    // One punched seat per point. Walking the three squares visits each
    // corner once if we leave the end of each stroke for the next one.
    mesh.set_brush([0.013, 0.009, 0.005]);
    for &[a, b, _] in &LINES[..12] {
        for point in [a, b] {
            let p = on_the_stone(point) + Vec3::Y * 0.0012;
            let rim = |i| {
                let angle = i as f32 * TAU / 9.0;
                p + Vec3::new(angle.cos(), 0.0, angle.sin()) * 0.0065
            };
            for i in 0..9 {
                mesh.triangle([p, rim(i), rim(i + 1)], [Vec2::ZERO; 3], true);
            }
        }
    }
    mesh.into_mesh()
}

/// Round a man and clear of the next one.
pub(super) fn ring() -> Mesh {
    let mut mesh = MeshData::default();
    let rim = |i: usize, radius: f32| {
        let angle = i as f32 * TAU / 32.0;
        Vec3::new(angle.cos() * radius, 0.0018, angle.sin() * radius)
    };
    for i in 0..32 {
        let j = (i + 1) % 32;
        let corners = [rim(i, 0.029), rim(j, 0.029), rim(j, 0.0325), rim(i, 0.0325)];
        mesh.facing_quad(corners, Vec3::Y, [Vec2::ZERO; 4]);
    }
    mesh.into_mesh()
}

// Rim coordinates and heights in millimetres. Each ring gives the width
// and the colour of the band above it, the last gives the face colour.
fn piece<const N: usize>(outline: [[f32; 2]; N], rings: &[(f32, f32, [f32; 3])]) -> Mesh {
    let mut mesh = MeshData::default();
    let rim = |(y, scale, _): (f32, f32, [f32; 3])| {
        outline.map(|[x, z]| Vec3::new(x * scale, y, z * scale) * 0.001)
    };
    for band in rings.windows(2) {
        let (lo, hi) = (rim(band[0]), rim(band[1]));
        mesh.set_brush(band[0].2);
        for i in 0..N {
            let j = (i + 1) % N;
            let normal = (hi[i] - lo[i]).cross(lo[j] - lo[i]);
            mesh.quad([lo[i], hi[i], hi[j], lo[j]], normal, [Vec2::ZERO; 4]);
        }
    }
    let top = *rings.last().unwrap();
    mesh.set_brush(top.2);
    let cap = rim(top);
    for i in 1..N - 1 {
        mesh.triangle([cap[0], cap[i], cap[i + 1]], [Vec2::ZERO; 3], true);
    }
    mesh.into_mesh()
}

// The paving has 0.03 of white in its picture, and the sun and the lantern are as strong as that asks
// for. So these are dark for what they are: a pebble six times as light as the stone, and a tile no
// lighter than it, but red. At twenty-seven times the pebbles looked like lamps.
pub(super) fn pebble() -> Mesh {
    piece(
        [
            [23., 1.],
            [19., 11.],
            [9., 17.],
            [-3., 19.],
            [-15., 16.],
            [-22., 7.],
            [-21., -6.],
            [-12., -16.],
            [1., -19.],
            [15., -14.],
        ],
        &[
            (0., 0.64, [0.066, 0.061, 0.049]),
            (5., 0.95, [0.125, 0.118, 0.104]),
            (10., 1.0, [0.172, 0.165, 0.148]),
            (16., 0.78, [0.190, 0.185, 0.168]),
            (19., 0.40, [0.205, 0.200, 0.183]),
        ],
    )
}

pub(super) fn tile() -> Mesh {
    piece(
        [
            [-20., -15.],
            [7., -18.],
            [21., -7.],
            [16., 16.],
            [-13., 18.],
            [-21., 9.],
        ],
        &[
            (0., 0.90, [0.016, 0.004, 0.002]),
            (2., 1.0, [0.040, 0.009, 0.004]),
            (11., 1.0, [0.100, 0.031, 0.014]),
            (13., 0.88, [0.060, 0.013, 0.007]),
        ],
    )
}
