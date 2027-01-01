use super::{MeshData, Road};
use crate::{
    city::{
        CityMaterials, GROUND_MAX_X, GROUND_MAX_Z, GROUND_MIN_X, GROUND_MIN_Z, add_surface_quad,
        spawn_batch,
        terrain_trial::{BANK_X, View},
    },
    controller::CollisionWorld,
};
use bevy::{math::vec3, prelude::*};
use std::f32::consts::TAU;

const REACH: f32 = 2_000.;
/// In a city with a view the land goes on until it meets the horizon. An eye on the
/// cathedral's terrace is 32 m up and would see past the edge of anything nearer.
const FAR: f32 = 10_000.;
const SOIL: f32 = -0.035;

pub(in crate::city) fn extend_ground(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    collision: &mut CollisionWorld,
    trial: Option<&View>,
) {
    // Continue the existing plane's height, UVs and support. Nothing
    // under the plan (in particular the Serle) gets a second surface.
    let (x0, x1) = (GROUND_MIN_X, GROUND_MAX_X);
    let (z0, z1) = (GROUND_MIN_Z, GROUND_MAX_Z);
    let mut skirt = MeshData::default();
    for (a, b, c, d) in [
        (x0 - REACH, x0, z0, z1),
        (x1, x1 + REACH, z0, z1),
        (x0 - REACH, x1 + REACH, z0 - REACH, z0),
        (x0 - REACH, x1 + REACH, z1, z1 + REACH),
    ] {
        add_surface_quad(&mut skirt, a, b, c, d, SOIL, 9.);
        collision.add_box(vec3(a, -1.2, c), vec3(b, 0., d));
    }
    if let Some(view) = trial {
        skirt = beyond(view);
    }
    spawn_batch(
        commands,
        meshes,
        &materials.ground,
        skirt,
        "Beyond Ombreval",
    );

    let mut lanes = MeshData::default();
    let mut banks = MeshData::default();
    for road in Road::ALL {
        lane(&mut lanes, road);
        for side in [-1., 1.] {
            outfields(&mut banks, road, side, trial.is_some());
            // Leave a break facing the reserved mill site, all the
            // way down to the trestle as seen from West Approach.
            let start = if road == Road::Brede && side > 0. {
                16.
            } else {
                5.6
            };
            hedge(&mut banks, road, side, road.hedge(), start, 69.);
            hedge(&mut banks, road, side, 132., 7., 42.);
        }
    }
    if let Some(view) = trial {
        super::follow(view, &mut lanes);
        super::follow(view, &mut banks);
    }
    spawn_batch(
        commands,
        meshes,
        &materials.dry_cut,
        lanes,
        "Country wheel tracks",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.dry_cut,
        banks,
        "Hedgerows and outfields",
    );
}

/// The same soil on the terrain. Out here the land keeps the height it has at
/// the edge, so a sheet needs points only along the city, and takes those of
/// the city's own soil.
fn beyond(view: &View) -> MeshData {
    const STEP: f32 = 2.;
    let points = |from: f32, to: f32| -> Vec<f32> {
        let last = ((to - from) / STEP).ceil() as u32;
        (0..=last)
            .map(|i| (from + i as f32 * STEP).min(to))
            .collect()
    };
    let (x0, x1) = (GROUND_MIN_X, GROUND_MAX_X);
    let (z0, z1) = (GROUND_MIN_Z, GROUND_MAX_Z);
    let mut xs = points(x0, x1);
    xs.push(x1 + FAR);

    let mut sheet = MeshData::default();
    let mut lay = |xs: &[f32], zs: &[f32]| {
        let first = sheet.positions.len() as u32;
        let width = zs.len() as u32;
        for &x in xs {
            // The river's own bank begins at the bare height of the land, and so
            // does all beyond its far side.
            let soil = if x == BANK_X || x <= x0 { 0. } else { SOIL };
            for &z in zs {
                let at = Vec2::new(x, z);
                let rise = |d: Vec2| {
                    let mut back = at - d;
                    if x == BANK_X {
                        back.x = x; // Never across the drop to the river.
                    }
                    (view.ground(at + d) - view.ground(back)) * 2.
                };
                let normal = vec3(-rise(Vec2::X * 0.25), 1., -rise(Vec2::Y * 0.25));
                sheet.vertex(vec3(x, soil + view.ground(at), z), normal, at / 9.);
            }
        }
        for i in 1..xs.len() as u32 {
            for j in 1..width {
                let d = first + i * width + j - 1;
                let a = d - width;
                sheet.indices.extend([a, a + 1, d + 1, a, d + 1, d]);
            }
        }
    };
    lay(&[x0 - FAR, x0], &[z0, z1]);
    lay(&[x1, x1 + FAR], &points(z0, z1));
    // Past both ends of the plan the river has all beyond the bank.
    xs.retain(|&x| x > BANK_X);
    xs.insert(0, BANK_X);
    lay(&xs, &[z0 - FAR, z0]);
    lay(&xs, &[z1, z1 + FAR]);
    sheet
}

#[test]
fn the_land_beyond_leaves_the_river_its_own_country() {
    use crate::city::quay_ground::is_river_country;
    use cathedral_sim::terrain::Profile;
    for profile in [Profile::Flat, Profile::City] {
        let sheet = beyond(&View::town(profile, false));
        let mut area = 0.;
        for t in sheet.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| {
                Vec3::from_array(sheet.positions[i as usize])
                    .xz()
                    .as_dvec2()
            });
            let centre = ((a + b + c) / 3.).as_vec2();
            assert!(!is_river_country(centre), "{centre}");
            area += (b - a).perp_dot(c - a).abs() * 0.5;
        }
        // The two sides whole, and both ends from the bank eastwards.
        let plan = f64::from(GROUND_MAX_Z - GROUND_MIN_Z);
        let ends = f64::from(GROUND_MAX_X + FAR - BANK_X);
        let want = f64::from(FAR) * 2. * (plan + ends);
        assert!((area - want).abs() < 20., "{area} {want}");
    }
}

/// A broad quad in small ones, or the hills would pass through its middle. It
/// lies 17 mm above the soil. Beyond the plan the land is level outwards, so
/// there it only has to be narrow.
fn divide(mesh: &mut MeshData, [a, b, c, d]: [Vec3; 4]) {
    const PIECE: f32 = 2.;
    let hilly = [a, b, c, d]
        .iter()
        .any(|p| p.x < GROUND_MAX_X && (GROUND_MIN_Z..GROUND_MAX_Z).contains(&p.z));
    let count = |length: f32| (length / PIECE).ceil() as u32;
    let across = count(a.distance(b));
    let along = if hilly { count(a.distance(d)) } else { 1 };
    let at = |i: u32, j: u32| {
        let (s, t) = (i as f32 / across as f32, j as f32 / along as f32);
        a.lerp(b, s).lerp(d.lerp(c, s), t)
    };
    for i in 0..across {
        for j in 0..along {
            let p = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            mesh.quad(p, Vec3::Y, p.map(|v| v.xz() / 8.));
        }
    }
}

// Linear tints on the city's pale, weather-reactive beaten earth.
const DUST: Vec3 = vec3(2.28, 1.94, 1.43);
const RUT: Vec3 = vec3(0.58, 0.43, 0.31);
const GRASS: Vec3 = vec3(0.47, 0.60, 0.26);

// The lime of the quarries, as light as `LIME` in street_ground.wgsl.
const LIME: Vec3 = vec3(2.11, 2.49, 3.36);

/// How white the road is with it, so far out from the arch and to its right. It lies under the Stone
/// Gate and goes on for some metres, most in the ruts.
fn lime(road: Road, out: f32, right: f32, rut: bool) -> f32 {
    if road != Road::Lantern {
        return 0.;
    }
    let t = ((out - 12.) / 13.5).clamp(0., 1.);
    let patches = 0.8 + 0.45 * (out * 1.9 + right * 0.8).sin() * (out * 0.73 - right * 1.7).sin();
    let most = 0.38 * patches + if rut { 0.42 } else { 0. };
    most * (1. - t * t * (3. - 2. * t))
}

fn lane(mesh: &mut MeshData, road: Road) {
    // The entire cross-section shares vertices. The ruts are shallow
    // hollows with raised lips, at the wagon's 1.10 m hub offset. Start
    // beneath the round cobble cap (y = 0.0242) and taper to a dirt track.
    let mut previous = None;
    let near = (0..160).map(|i| i as f32 * 1.5);
    let far = (240..REACH as u32).step_by(6).map(|d| d as f32);
    for d in near.chain(far).chain([REACH]) {
        let track = 0.09 * (d * 0.31).sin();
        let width = 2.64 + 0.17 * (d * 0.62).sin() + 0.55 * (1. - d / 22.).max(0.)
            - 0.85 * (1. - d / 3.).max(0.);
        let rough = 0.03 * (d * 1.76).cos();
        let lip = DUST * 0.71;
        let first = mesh.positions.len() as u32;
        let section = [
            (-width - 0.73, SOIL + 0.002, GRASS * 0.45),
            (-width - 0.27, -0.014, GRASS),
            (-width, -0.004, DUST * 0.76),
            (track - 1.33, 0.006, DUST),
            (track - 1.25, 0.008, lip),
            (track - 1.21 - rough, -0.012, RUT),
            (track - 1.00, -0.012, RUT),
            (track - 0.94, 0.006, lip),
            (track - 0.83, 0.004, DUST),
            (track, 0.008, DUST * (0.82 + 0.13 * (d * 0.83).sin())),
            (track + 0.83, 0.004, DUST),
            (track + 0.95, 0.006, lip),
            (track + 1.00, -0.012, RUT),
            (track + 1.20 - rough, -0.012, RUT),
            (track + 1.26, 0.008, lip),
            (track + 1.33, 0.006, DUST),
            (width, -0.004, DUST * 0.76),
            (width + 0.34, -0.014, GRASS),
            (width + 0.81, SOIL + 0.002, GRASS * 0.45),
        ];
        for (x, y, colour) in section {
            let white = lime(road, d, x, colour == RUT);
            mesh.set_brush(colour.lerp(LIME, white).to_array());
            let p = road.at(d, x).with_y(y);
            let j = mesh.vertex(p, Vec3::Y, p.xz() / 4.5);
            if let Some(prev) = previous
                && j > first
            {
                let k = prev + (j - first);
                mesh.indices.extend([k - 1, k, j, k - 1, j, j - 1]);
            }
        }
        previous = Some(first);
    }
}

/// Rye, stubble, a green crop and barley, as tints on the beaten earth. They give back no more
/// light than such fields do, or they shine in the dark.
pub(super) const FIELDS: [Vec3; 4] = [
    vec3(1.34, 0.96, 0.34),
    vec3(1.18, 0.94, 0.46),
    vec3(0.88, 0.99, 0.32),
    vec3(1.29, 0.92, 0.31),
];

// Broad alternating furlongs beyond the detailed crop. Run well past
// clear-weather visibility, including the longer view from under a vault.
fn outfields(mesh: &mut MeshData, road: Road, side: f32, town: bool) {
    let edges = [
        4.25, 11., 20., 33., 51., 74., 93., 119., 158., 193., 235., 292.,
    ];
    for (i, pair) in edges.windows(2).enumerate() {
        let start = if i < 3 {
            218.
        } else {
            20. + (i % 3) as f32 * 3.
        };
        let tint = FIELDS[(i + usize::from(side > 0.)) % FIELDS.len()];
        let section = |d: f32| {
            let shift = 0.11 * (d * 0.27).sin();
            [pair[0] + shift, pair[1] - 0.68 + shift].map(|w| road.at(d, w * side).with_y(-0.018))
        };
        let mut a = section(start);
        for j in 1..=64 {
            let b = section(start + j as f32 * 8.);
            let mut p = [a[0], a[1], b[1], b[0]];
            if side < 0. {
                p.reverse();
            }
            mesh.set_brush((tint * (0.94 + 0.06 * (j as f32 * 0.5).sin())).to_array());
            if town {
                divide(mesh, p);
                a = b;
                continue;
            }
            mesh.quad(p, Vec3::Y, p.map(|v| v.xz() / 8.));
            a = b;
        }
    }
    // Whoever is up on the wall sees past them at the north-east corner, where nobody looked from the ground.
    let farther: &[f32] = match (road, side > 0.) {
        (Road::Lantern, false) => &[292., 338., 371., 428., 466., 521., 590., 634., 711., 800.],
        (Road::Harne, true) => &[292., 319., 352.],
        _ => &[],
    };
    for (i, pair) in farther.windows(2).enumerate() {
        let tint = FIELDS[(i * 3 + 1) % FIELDS.len()];
        let section = |j: u32| [pair[0] + 0.3, pair[1] - 0.9].map(|w| road.at(22. + j as f32 * 24., w * side).with_y(-0.018));
        for j in 0..21 {
            let (a, b) = (section(j), section(j + 1));
            let mut p = [a[0], a[1], b[1], b[0]];
            if side < 0. {
                p.reverse();
            }
            mesh.set_brush((tint * (0.94 + 0.06 * (j as f32 * 1.5).sin())).to_array());
            if town {
                divide(mesh, p);
            } else {
                mesh.quad(p, Vec3::Y, p.map(|v| v.xz() / 8.));
            }
        }
    }
}

fn hedge(mesh: &mut MeshData, road: Road, side: f32, out: f32, start: f32, end: f32) {
    // Overlapping thorn stools with a dark skirt and smaller sunlit
    // sprays. Vary both the crowns and the gaps at the headland.
    let mut w = start;
    while w < end {
        let seed = w * 4.21 + side * out;
        let base = road.at(out + 0.46 * (w * 0.25).sin(), side * w);
        let h = 1.71 + 0.33 * seed.sin() + 0.23 * (w * 0.73).cos();
        for (p, r, height) in [
            (base, 1.26, h),
            (
                base + vec3(0.65 * seed.sin(), 0., 0.82 * seed.cos()),
                0.79,
                h * 0.76,
            ),
        ] {
            let ring = |i: i32, radius: f32, y: f32| {
                let theta = (i % 7) as f32 * TAU / 7. + seed;
                let radius = r * radius * (1. + 0.17 * (theta * 4.).cos());
                p + vec3(theta.cos() * radius, y, theta.sin() * radius)
            };
            let shoulder = |i: i32| {
                ring(
                    i,
                    0.78,
                    height * (0.83 + 0.08 * (seed + (i % 7) as f32).sin()),
                )
            };
            for i in 0..7 {
                let a = ring(i, 0.67, SOIL);
                let b = ring(i, 1., height * 0.55);
                let c = ring(i + 1, 1., height * 0.55);
                let d = ring(i + 1, 0.67, SOIL);
                let e = shoulder(i);
                let f = shoulder(i + 1);
                let tip = p + vec3(0.27 * seed.sin(), height, 0.23 * seed.cos());
                let green = GRASS * (0.57 + 0.14 * (seed + i as f32).cos());
                mesh.set_brush((green * 0.53).to_array());
                mesh.quad(
                    [a, b, c, d],
                    (b - a).cross(c - a),
                    [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X],
                );
                mesh.set_brush(green.to_array());
                mesh.quad(
                    [b, e, f, c],
                    (e - b).cross(c - b),
                    [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X],
                );
                mesh.set_brush((green * 1.33).to_array());
                mesh.triangle([e, tip, f], [Vec2::ZERO, Vec2::Y, Vec2::X], true);
            }
        }
        w += 1.59 + 0.29 * seed.sin();
    }
}
