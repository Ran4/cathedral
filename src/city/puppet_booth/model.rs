//! Painted timber. Coordinates are in the proscenium, in metres.
//! Each moving piece is one vertex-coloured mesh, including its face.
use super::{Hand, TOOL};
use crate::city::{MeshData, add_oriented_box};
use bevy::{math::vec3, prelude::*};
use std::f32::consts::{PI, TAU};

const RED: Vec3 = vec3(0.55, 0.065, 0.032);
const LINEN: Vec3 = vec3(0.93, 0.75, 0.46);
const BLUE: Vec3 = vec3(0.036, 0.19, 0.44);
const GOLD: Vec3 = vec3(0.88, 0.45, 0.067);
const OAK: Vec3 = vec3(0.34, 0.144, 0.05);
const UMBER: Vec3 = vec3(0.10, 0.038, 0.013);
const SKIN: Vec3 = vec3(0.88, 0.46, 0.225);
const INK: Vec3 = vec3(0.014, 0.008, 0.008);
const WHITE: Vec3 = vec3(0.98, 0.90, 0.71);

#[derive(Default)]
struct Carving(MeshData);

impl Carving {
    fn block(&mut self, paint: Vec3, at: Vec3, size: Vec3) {
        self.0.set_brush(paint.to_array());
        add_oriented_box(&mut self.0, at, size * 0.5, Vec2::X);
    }

    // Extrude a convex silhouette from a painted front to a darker edge.
    fn cut(&mut self, paint: Vec3, face: &[Vec3], thickness: f32) {
        let back = Vec3::NEG_Z * thickness;
        self.0.set_brush(paint.to_array());
        for i in 1..face.len() - 1 {
            let [a, b, c] = [face[0], face[i], face[i + 1]];
            self.0.triangle([a, b, c], [Vec2::ZERO; 3], false);
            self.0
                .triangle([c + back, b + back, a + back], [Vec2::ZERO; 3], false);
        }
        self.0.set_brush((paint * 0.72).to_array());
        for (&a, &b) in face.iter().zip(face.iter().cycle().skip(1)) {
            self.0.quad(
                [a, a + back, b + back, b],
                back.cross(b - a),
                [Vec2::ZERO; 4],
            );
        }
    }

    fn rod(&mut self, paint: Vec3, a: Vec3, b: Vec3, r: f32) {
        let axis = (b - a).normalize();
        let x = axis.any_orthonormal_vector() * r;
        let y = axis.cross(x);
        let rim = |i| {
            let (s, c) = (TAU * i as f32 / 8.).sin_cos();
            c * x + s * y
        };
        self.0.set_brush(paint.to_array());
        for i in 0..8 {
            let (u, v) = (rim(i), rim(i + 1));
            self.0
                .quad([a + u, a + v, b + v, b + u], u + v, [Vec2::ZERO; 4]);
            self.0.triangle([a, a + v, a + u], [Vec2::ZERO; 3], false);
            self.0.triangle([b, b + u, b + v], [Vec2::ZERO; 3], false);
        }
    }

    fn oval(&mut self, paint: Vec3, at: Vec3, radius: Vec3) {
        const N: u32 = 12;
        let mesh = &mut self.0;
        mesh.set_brush(paint.to_array());
        let pole = mesh.vertex(at - Vec3::Y * radius.y, Vec3::NEG_Y, Vec2::ZERO);
        for i in 1..6 {
            let (y, r) = ((i as f32 / 6. - 0.5) * PI).sin_cos();
            let base = mesh.positions.len() as u32;
            for j in 0..N {
                let (s, c) = (j as f32 * TAU / N as f32).sin_cos();
                let p = vec3(c * r, y, -s * r);
                let a = mesh.vertex(at + p * radius, p / radius, Vec2::ZERO);
                let b = base + (j + 1) % N;
                if i == 1 {
                    mesh.indices.extend([pole, b, a]);
                } else {
                    mesh.indices.extend([a - N, b - N, a, b - N, b, a]);
                }
                if i == 5 {
                    mesh.indices.extend([a, b, base + N]);
                }
            }
        }
        mesh.vertex(at + Vec3::Y * radius.y, Vec3::Y, Vec2::ZERO);
    }

    // The seams hang straight at the rail and gather into folds at the hem.
    fn stripes(&mut self, a: Vec3, b: Vec3, height: f32, count: usize) {
        let out = (b - a).cross(Vec3::Y).normalize();
        let point = |n: usize| {
            let top = a.lerp(b, n as f32 / (count * 4) as f32);
            let sag = (n as f32 * 0.67).sin() * 0.014;
            let fold = [0., 0.017, 0.026, 0.018][n % 4];
            (top - Vec3::Y * (height + sag) + out * fold, top)
        };
        for i in 0..count * 4 {
            let (p, q) = point(i);
            let (r, s) = point(i + 1);
            let tint = if i / 4 % 2 == 0 { RED } else { LINEN };
            let shade = [0.81, 1., 0.97, 0.85][i % 4];
            self.0.set_brush((tint * shade).to_array());
            self.0
                .quad([p, r, s, q], (r - p).cross(q - p), [Vec2::ZERO; 4]);
        }
    }
}

pub(super) fn stage() -> MeshData {
    let mut m = Carving::default();
    for k in [-1., 1.] {
        for z in [-0.38, 0.38] {
            m.block(UMBER, vec3(k * 0.94, -0.02, z), vec3(0.11, 2.45, 0.10));
        }
        m.stripes(
            vec3(k * 0.963, 1.21, k * 0.38),
            vec3(k * 0.963, 1.21, -k * 0.38),
            2.38,
            5,
        );
        m.block(RED, vec3(k * 0.94, 0.56, 0.438), vec3(0.09, 1.19, 0.022));
        m.block(GOLD, vec3(k * 0.895, 0.57, 0.449), vec3(0.014, 1.18, 0.012));
    }
    m.stripes(
        vec3(0.94, 1.21, -0.393),
        vec3(-0.94, 1.21, -0.393),
        2.38,
        11,
    );
    m.stripes(
        vec3(-0.94, -0.064, 0.393),
        vec3(0.94, -0.064, 0.393),
        1.10,
        11,
    );
    // Warm canvas behind the players, dark wood inside the wings.
    m.block(
        LINEN * 0.79,
        vec3(0., 0.51, -0.346),
        vec3(1.90, 1.34, 0.035),
    );
    for k in [-1., 1.] {
        m.block(UMBER, vec3(k * 0.949, 0.54, 0.), vec3(0.02, 1.31, 0.77));
    }
    m.block(UMBER, vec3(0., -0.061, 0.38), vec3(2.06, 0.10, 0.235));
    // The ox stands on a short return of the sill. The two men and
    // their hands must be free to disappear into the slot behind it.
    m.block(OAK, vec3(0., -0.037, 0.19), vec3(0.88, 0.074, 0.22));
    m.block(OAK, vec3(0., -0.031, 0.39), vec3(2.10, 0.062, 0.24));
    m.block(GOLD, vec3(0., -0.052, 0.512), vec3(2.09, 0.012, 0.006));

    m.cut(
        RED,
        &[
            vec3(-1.07, 1.20, 0.51),
            vec3(1.07, 1.20, 0.51),
            vec3(0., 1.56, 0.51),
        ],
        1.01,
    );
    m.block(UMBER, vec3(0., 1.198, 0.), vec3(2.16, 0.062, 1.055));
    for k in [-1., 1.] {
        m.rod(
            UMBER,
            vec3(k * 1.07, 1.20, 0.52),
            vec3(0., 1.56, 0.52),
            0.028,
        );
    }
    m.rod(UMBER, vec3(0., 1.56, -0.51), vec3(0., 1.56, 0.53), 0.029);
    m.oval(UMBER, vec3(0., 1.361, 0.512), vec3(0.092, 0.092, 0.022));
    m.oval(GOLD, vec3(0., 1.361, 0.526), vec3(0.076, 0.076, 0.023));
    for i in 0..11 {
        let x = (i as f32 - 5.) * 0.19;
        let hem: [Vec3; 9] = std::array::from_fn(|j| {
            let (s, c) = (j as f32 * PI / 8.).sin_cos();
            vec3(x - 0.095 * c, 1.183 - 0.126 * s, 0.539)
        });
        m.cut(if i % 2 == 0 { LINEN } else { RED }, &hem, 0.024);
        m.oval(GOLD, vec3(x, 1.15, 0.539), Vec3::splat(0.011));
    }
    m.0
}

pub(super) fn man(hand: Hand) -> MeshData {
    let mut m = Carving::default();
    let boat = hand == Hand::Boatman;
    let k = hand.inward();
    let shirt = if boat { BLUE } else { RED };
    let hat = if boat { BLUE } else { WHITE };
    let at = |x: f32, y, z: f32| vec3(k * (x - 0.102), y, z - 0.146);
    let girth = if boat { 0.152 } else { 0.216 };
    // Loose sleeve, brass button, and the hand on the hip.
    m.oval(shirt, at(0., -0.166, 0.), vec3(girth, 0.281, 0.132));
    m.rod(
        shirt * 0.84,
        at(-0.075, 0.014, 0.012),
        at(-girth, -0.133, 0.032),
        0.054,
    );
    m.oval(SKIN, at(-girth + 0.025, -0.149, 0.084), Vec3::splat(0.05));
    if boat {
        m.oval(UMBER, at(0., -0.191, 0.), vec3(0.16, 0.041, 0.137));
        m.block(GOLD, at(0., -0.191, 0.137), vec3(0.067, 0.042, 0.012));
    } else {
        m.oval(WHITE, at(0.016, -0.216, 0.088), vec3(0.167, 0.214, 0.079));
        for (x, y) in [(-0.058, -0.148), (0.027, -0.199), (-0.002, -0.236)] {
            m.oval(RED, at(x, y, 0.16), vec3(0.016, 0.019, 0.008));
        }
    }

    m.rod(UMBER, at(0., 0.02, 0.), at(0., 0.22, 0.), 0.066);
    m.oval(
        SKIN,
        at(0., 0.254, 0.),
        vec3(if boat { 0.151 } else { 0.176 }, 0.171, 0.139),
    );
    m.oval(SKIN, at(-0.15, 0.242, 0.), vec3(0.048, 0.057, 0.034));
    m.oval(hat, at(-0.015, 0.383, 0.), vec3(0.163, 0.105, 0.142));
    m.oval(hat * 0.68, at(0.02, 0.356, 0.015), vec3(0.181, 0.038, 0.15));
    m.oval(
        RED * 1.16,
        at(-0.072, 0.222, 0.119),
        vec3(0.035, 0.025, 0.012),
    );
    for (x, z) in [(0.007, 0.139), (0.102, 0.093)] {
        m.oval(WHITE, at(x, 0.292, z), vec3(0.032, 0.037, 0.018));
        m.oval(INK, at(x + 0.009, 0.29, z + 0.014), Vec3::splat(0.018));
        m.rod(
            UMBER,
            at(x - 0.027, 0.343, z),
            at(x + 0.021, 0.326, z + 0.006),
            0.008,
        );
    }
    m.oval(
        if boat { SKIN } else { RED },
        at(0.105, 0.238, 0.13),
        vec3(0.079, 0.043, 0.057),
    );
    if boat {
        m.oval(GOLD, at(-0.004, 0.136, 0.075), vec3(0.137, 0.112, 0.086));
        m.oval(INK, at(0.057, 0.157, 0.151), vec3(0.032, 0.023, 0.014));
    } else {
        m.oval(INK, at(0.062, 0.166, 0.12), vec3(0.033, 0.039, 0.016));
        m.oval(UMBER, at(0.036, 0.193, 0.135), vec3(0.073, 0.021, 0.019));
    }
    m.0
}

// Local zero is the pivot. Both blades end at (±TOOL, 0, 0).
pub(super) fn tool(hand: Hand) -> MeshData {
    let mut m = Carving::default();
    let k = hand.inward();
    let pt = |x, y, z| vec3(x * k, y, z);
    let boat = hand == Hand::Boatman;
    m.rod(
        if boat { BLUE } else { RED },
        pt(0., 0., -0.054),
        pt(0.15, 0., -0.024),
        0.051,
    );
    m.oval(GOLD, pt(0., 0., 0.), Vec3::splat(0.024));
    m.rod(OAK, pt(0.068, 0., 0.), pt(0.505, 0., 0.), 0.021);
    m.oval(SKIN, pt(0.176, 0., 0.004), Vec3::splat(0.051));
    if boat {
        m.cut(
            OAK,
            &[
                pt(0.242, -0.018, 0.019),
                pt(0.355, -0.057, 0.019),
                pt(0.559, -0.057, 0.019),
                pt(TOOL, 0., 0.019),
                pt(0.568, 0.057, 0.019),
                pt(0.355, 0.057, 0.019),
                pt(0.242, 0.018, 0.019),
            ],
            0.038,
        );
        m.rod(UMBER, pt(0.245, 0., 0.019), pt(0.48, 0., 0.019), 0.009);
    } else {
        m.cut(
            vec3(0.29, 0.32, 0.34),
            &[
                pt(TOOL, 0., 0.019),
                pt(0.414, 0., 0.019),
                pt(0.394, 0.14, 0.019),
                pt(0.60, 0.14, 0.019),
            ],
            0.038,
        );
        m.rod(WHITE, pt(0.396, 0.14, 0.018), pt(0.599, 0.14, 0.018), 0.008);
        m.oval(INK, pt(0.542, 0.044, 0.019), Vec3::splat(0.014));
    }
    m.0
}

pub(super) fn ox() -> MeshData {
    let mut m = Carving::default();
    let dun = vec3(0.49, 0.30, 0.155);
    for (x, z) in [
        (-0.209, -0.032),
        (-0.159, 0.03),
        (0.079, -0.03),
        (0.128, 0.031),
    ] {
        m.rod(UMBER, vec3(x, 0.02, z), vec3(x, 0.227, z), 0.012);
        m.block(INK, vec3(x + 0.005, 0.013, z), vec3(0.036, 0.026, 0.027));
    }
    m.rod(UMBER, vec3(-0.229, 0.255, 0.), vec3(-0.32, 0.135, 0.), 0.01);
    m.oval(INK, vec3(-0.317, 0.10, 0.), vec3(0.02, 0.051, 0.018));
    m.oval(dun, vec3(-0.05, 0.244, 0.), vec3(0.223, 0.062, 0.061));
    for x in [-0.205, 0.111] {
        m.oval(dun, vec3(x, 0.233, 0.), vec3(0.066, 0.094, 0.065));
    }
    for i in -2..=2 {
        let x = -0.054 + i as f32 * 0.04;
        m.rod(
            UMBER,
            vec3(x, 0.277, 0.049),
            vec3(x + 0.012, 0.215, 0.057),
            0.0075,
        );
    }
    let head = vec3(0.205, 0.234, 0.03);
    m.oval(dun, head, vec3(0.095, 0.122, 0.073));
    for k in [-1., 1.] {
        let brow = head + vec3(k * 0.055, 0.083, 0.);
        let bend = brow + vec3(k * 0.049, 0.047, 0.);
        m.rod(WHITE, brow, bend, 0.017);
        m.rod(WHITE, bend, bend + vec3(-k * 0.012, 0.072, 0.), 0.011);
        m.oval(
            OAK,
            head + vec3(k * 0.099, 0.051, 0.),
            vec3(0.046, 0.021, 0.027),
        );
        let eye = head + vec3(k * 0.042, 0.036, 0.059);
        m.oval(WHITE, eye, Vec3::splat(0.03));
        m.oval(INK, eye + vec3(0., 0.006, 0.023), Vec3::splat(0.014));
    }
    m.oval(
        LINEN,
        head + vec3(0., -0.072, 0.054),
        vec3(0.076, 0.054, 0.049),
    );
    for k in [-1., 1.] {
        m.oval(
            INK,
            head + vec3(0.029 * k, -0.065, 0.099),
            Vec3::splat(0.011),
        );
    }
    m.0
}
