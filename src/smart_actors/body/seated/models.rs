//! Three draws per worker, even where a tray holds a dozen small things.
use super::*;
use cathedral_sim::round::seated::WORKERS;
use hands::models::{block, hoop, oval, painted, rod};

type Dye = [u8; 3];
type Pieces = Vec<(Dye, Mesh)>;
const DARK: Dye = [89, 49, 28];
const OAK: Dye = [165, 104, 57];
const WOOD: Dye = [195, 139, 77];
const IRON: Dye = [45, 50, 51];
const LEAD: Dye = [150, 164, 170];
const GOLD: Dye = [221, 163, 72];
const LINEN: Dye = [238, 222, 181];
const WAX: Dye = [232, 190, 103];
const RED: Dye = [159, 45, 27];
const BLUE: Dye = [45, 84, 105];

#[derive(Resource)]
pub(super) struct Furniture {
    pub(super) folded: [Handle<Mesh>; 3],
    pub(super) jobs: [Job; 8],
}

pub(super) struct Job {
    pub(super) stool: Handle<Mesh>,
    pub(super) lap: Handle<Mesh>,
    pub(super) tool: Handle<Mesh>,
}

pub(super) fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let common = meshes.add(stool(false));
    let jobs = WORKERS.map(|job| {
        let (lap, tool) = match job {
            Work::Letter => letter(),
            Work::Stone => stone(),
            Work::Rushlights => rushlights(),
            Work::Oakum => oakum(),
            Work::Badges => badges(),
            Work::Oven => oven(),
            Work::Needlework => needlework(),
            Work::Wax => wax(),
        };
        Job {
            stool: if job == Work::Wax {
                meshes.add(stool(true))
            } else {
                common.clone()
            },
            lap: meshes.add(painted(lap)),
            tool: meshes.add(painted(tool)),
        }
    });
    let folded = [0.423, 0.254, 0.186].map(|hem| meshes.add(folded_skirt(hem)));
    commands.insert_resource(Furniture { folded, jobs });
}

// Cloth over both knees, with a returned hem. The folds inherit the
// existing skirt dye. The original tube would hang through the seat.
fn folded_skirt(hem: f32) -> Mesh {
    let section =
        |z: f32, width, depth| Ring::new(z, width, depth).at(0., 0.02 - z * 0.11).boxy(3.);
    loft(
        &[
            section(0.073, 0.146, 0.081),
            section(-hem, 0.194, 0.068),
            section(-hem - 0.005, 0.206, 0.078),
            section(-hem * 0.5, 0.194, 0.095),
            section(0., 0.168, 0.103),
            section(0.073, 0.158, 0.092),
        ],
        GARMENT_SECTORS,
        Caps::NONE,
        CLOTH_TILE_M,
    )
    .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
}

fn stool(footrest: bool) -> Mesh {
    let mut parts = vec![
        (
            OAK,
            block(vec3(0.426, 0.055, 0.30), vec3(0., HEIGHT - 0.0275, 0.)),
        ),
        (
            DARK,
            block(vec3(0.37, 0.044, 0.225), vec3(0., HEIGHT - 0.072, 0.)),
        ),
    ];
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let foot = vec3(x * 0.18, 0., z * 0.136);
            let top = vec3(x * 0.138, HEIGHT, z * 0.088);
            parts.push((WOOD, rod(foot, top, 0.029)));
            parts.push((
                DARK,
                rod(top - Vec3::Y * 0.008, top + Vec3::Y * 0.002, 0.015),
            ));
        }
        let across = vec3(0.164 * x, 0.17, 0.);
        parts.push((
            OAK,
            rod(across - Vec3::Z * 0.117, across + Vec3::Z * 0.117, 0.017),
        ));
    }
    parts.push((
        DARK,
        rod(vec3(-0.165, 0.17, 0.), vec3(0.165, 0.17, 0.), 0.018),
    ));
    if footrest {
        parts.push((
            OAK,
            block(vec3(0.20, PROP, 0.30), vec3(0.094, PROP / 2., -0.56)),
        ));
        parts.push((
            RED,
            block(vec3(0.19, 0.014, 0.29), vec3(0.094, PROP - 0.006, -0.56)),
        ));
    }
    painted(parts)
}

fn board(width: f32, depth: f32) -> Pieces {
    let mut p = vec![(OAK, block(vec3(width, 0.032, depth), vec3(0., -0.016, 0.)))];
    for x in [-0.105, 0.105] {
        p.push((
            DARK,
            block(vec3(0.059, 0.035, depth * 0.66), vec3(x, -0.049, -0.025)),
        ));
    }
    p
}

fn letter() -> (Pieces, Pieces) {
    let mut p = board(0.663, 0.386);
    // The customer's letter is on the right. The left of the board is
    // reserved for the real, transferable counterfoil, if he still has it.
    p.push((
        LINEN,
        block(vec3(0.217, 0.005, 0.29), vec3(0.091, 0.003, 0.)),
    ));
    for (i, length) in [0.122, 0.169, 0.152, 0.161, 0.107].into_iter().enumerate() {
        p.push((
            IRON,
            block(
                vec3(length, 0.0015, 0.004),
                vec3(0.004 + length / 2., 0.006, -0.114 + i as f32 * 0.019),
            ),
        ));
    }
    let ink = vec3(0.262, 0., -0.083);
    p.push((IRON, rod(ink, ink + Vec3::Y * 0.07, 0.045)));
    p.push((
        GOLD,
        hoop(0.039, 0.008).translated_by(ink + Vec3::Y * 0.066),
    ));
    let tip = vec3(0.119, 0.302, 0.081);
    let mut quill = vec![(WOOD, rod(Vec3::ZERO, tip, 0.005))];
    for i in 0..10 {
        let s = i as f32 / 10.;
        let mid = tip * (0.41 + 0.51 * s);
        let width = 0.014 + 0.017 * (s * PI).sin();
        for sign in [-1., 1.] {
            let edge = mid + vec3(0.014 + width * sign, 0.037 - 0.012 * sign, 0.013);
            quill.push((LINEN, rod(mid, edge, 0.008)));
        }
    }
    (p, quill)
}

fn stone() -> (Pieces, Pieces) {
    let stone = [188, 171, 141];
    let mut p = vec![
        (
            DARK,
            block(vec3(0.36, 0.059, 0.28), vec3(-0.056, -0.029, 0.)),
        ),
        (
            stone,
            block(vec3(0.35, 0.094, 0.266), vec3(-0.056, 0.045, 0.)),
        ),
        (
            IRON,
            rod(vec3(-0.065, 0.091, 0.), vec3(0., 0.226, 0.), 0.011),
        ),
        (
            LEAD,
            rod(vec3(-0.006, 0.212, 0.), vec3(0., 0.226, 0.), 0.017),
        ),
    ];
    for i in 0..5 {
        let a = TAU * i as f32 / 5.;
        p.push((
            LINEN,
            hoop(0.037, 0.012).translated_by(vec3(-0.064 + 0.06 * a.cos(), 0.094, 0.06 * a.sin())),
        ));
    }
    (
        p,
        vec![
            (DARK, rod(Vec3::ZERO, vec3(0.219, 0., 0.056), 0.014)),
            (WOOD, rod(Vec3::NEG_Z * 0.054, Vec3::Z * 0.054, 0.037)),
        ],
    )
}

fn rushlights() -> (Pieces, Pieces) {
    let mut p = board(0.57, 0.32);
    let mut bunch = Vec::new();
    for i in [-1., 0., 1.] {
        let at = Vec3::X * (i * 0.02);
        bunch.push((WAX, rod(at - Vec3::Z * 0.115, at + Vec3::Z * 0.11, 0.01)));
        bunch.push((DARK, rod(at - Vec3::Z * 0.134, at - Vec3::Z * 0.115, 0.004)));
    }
    bunch.push((RED, block(vec3(0.064, 0.023, 0.018), Vec3::Z * 0.055)));
    for x in [-0.22, -0.135, -0.05] {
        for (dye, m) in &bunch {
            p.push((*dye, m.clone().translated_by(vec3(x, 0.015, 0.))));
        }
    }
    for i in 0..3 {
        candle(
            &mut p,
            vec3(0.075 + 0.065 * i as f32, 0., -0.104),
            0.048 + 0.018 * i as f32,
        );
    }
    (p, bunch)
}

fn oakum() -> (Pieces, Pieces) {
    let hemp = [187, 139, 70];
    let mut p = Vec::new();
    for i in 0..5 {
        p.push((
            if i % 2 == 0 { hemp } else { WOOD },
            hoop(0.138, 0.019)
                .scaled_by(vec3(1.38, 1., 0.91))
                .translated_by(vec3(-0.025, -0.025 + i as f32 * 0.026, 0.)),
        ));
    }
    let mut tow = vec![(hemp, rod(vec3(-0.182, 0., 0.), vec3(0.04, 0., 0.), 0.014))];
    for i in -3..=3 {
        tow.push((
            WAX,
            rod(
                vec3(0.03, 0., 0.),
                vec3(0.126, i as f32 * 0.014, 0.04),
                0.004,
            ),
        ));
    }
    (p, tow)
}

fn badge(p: &mut Pieces, at: Vec3) {
    p.push((LEAD, rod(at, at + Vec3::Y * 0.012, 0.031)));
    p.push((IRON, hoop(0.022, 0.003).translated_by(at + Vec3::Y * 0.012)));
    p.push((
        LINEN,
        block(vec3(0.009, 0.006, 0.031), at + Vec3::Y * 0.014),
    ));
    p.push((
        LEAD,
        hoop(0.009, 0.004).translated_by(at + vec3(0., 0.006, -0.036)),
    ));
}

fn badges() -> (Pieces, Pieces) {
    let mut p = board(0.54, 0.315);
    p.push((BLUE, block(vec3(0.514, 0.006, 0.287), vec3(0., 0.003, 0.))));
    for i in -2..=2 {
        for z in [-0.069, 0.059] {
            badge(&mut p, vec3(i as f32 * 0.088, 0.006, z));
        }
    }
    let mut held = Vec::new();
    badge(&mut held, Vec3::ZERO);
    (p, held)
}

fn oven() -> (Pieces, Pieces) {
    let p = vec![
        (WOOD, oval(vec3(0.298, 0.034, 0.192), vec3(0., -0.031, 0.))),
        (
            OAK,
            rod(
                vec3(-0.14, -0.033, 0.05),
                vec3(-0.534, -0.052, 0.064),
                0.026,
            ),
        ),
        (
            LINEN,
            oval(vec3(0.106, 0.066, 0.111), vec3(-0.07, 0.027, 0.)),
        ),
        (
            WAX,
            rod(vec3(-0.136, 0.081, 0.), vec3(-0.023, 0.085, 0.), 0.005),
        ),
    ];
    (
        p,
        vec![(LINEN, oval(vec3(0.066, 0.048, 0.056), Vec3::ZERO))],
    )
}

fn needlework() -> (Pieces, Pieces) {
    let mut p = vec![
        (
            LINEN,
            block(vec3(0.457, 0.023, 0.315), vec3(0., -0.013, 0.)),
        ),
        (
            LINEN,
            block(vec3(0.459, 0.024, 0.235), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_x(-1.35))
                .translated_by(vec3(0., -0.12, -0.173)),
        ),
    ];
    for i in -5..=5 {
        let x = i as f32 * 0.033;
        for sign in [-1., 1.] {
            p.push((
                RED,
                rod(
                    vec3(x - 0.014, 0., 0.018 * sign),
                    vec3(x + 0.014, 0., -0.018 * sign),
                    0.004,
                ),
            ));
        }
    }
    p.push((BLUE, block(vec3(0.455, 0.004, 0.026), vec3(0., 0., -0.121))));
    (
        p,
        vec![
            (LEAD, rod(Vec3::ZERO, vec3(0.064, 0.094, 0.), 0.004)),
            (
                RED,
                rod(vec3(0.064, 0.091, 0.), vec3(0.081, -0.026, 0.042), 0.003),
            ),
        ],
    )
}

fn candle(p: &mut Pieces, at: Vec3, height: f32) {
    p.push((WAX, rod(at, at + Vec3::Y * height, 0.024)));
    p.push((
        IRON,
        rod(
            at + Vec3::Y * height,
            at + Vec3::Y * (height + 0.013),
            0.004,
        ),
    ));
}

fn wax() -> (Pieces, Pieces) {
    let mut p = board(0.49, 0.28);
    for i in 0..6 {
        let x = i as f32 * 0.067 - 0.166;
        candle(&mut p, vec3(x, 0., -0.071), 0.042 + 0.019 * (i % 3) as f32);
    }
    let mut held = Vec::new();
    candle(&mut held, Vec3::ZERO, 0.068);
    (p, held)
}
