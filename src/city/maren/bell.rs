//! Maren Smallvoice, the one bell of the church. She is tolled for the dead, one stroke for
//! each year of a life, and swings once to a stroke.

use super::shape::{Batches, OAK};
use crate::{
    city::{
        CityMaterials,
        cathedral::carve::{lathe, limb},
        ilvane::stone::beam,
    },
    soundscape::CivicBellState,
};
use bevy::{math::vec3, prelude::*, transform::TransformSystems};
use cathedral_sim::BELL_STROKE_INTERVAL_SECONDS;
use std::f32::consts::TAU;

/// The stock turns so high over the middle of the bell.
pub(super) const AXLE: f32 = 0.72;
/// Radius and height of the bell from its middle: down the inside from the crown to the lip,
/// then up the outside. That way both sides are turned the way they are lit.
pub(super) const SHELL: [[f32; 2]; 13] = [
    [0., 0.5],
    [0.24, 0.4],
    [0.3, 0.12],
    [0.38, -0.2],
    [0.52, -0.58],
    [0.6, -0.62],
    [0.57, -0.5],
    [0.44, -0.2],
    [0.37, 0.15],
    [0.33, 0.4],
    [0.2, 0.55],
    [0.08, 0.58],
    [0., 0.58],
];
/// How far she swings to either side, and the clapper within her.
const THROW: f32 = 0.44;
const CLAP: f32 = 0.33;
/// How long she goes on after the last stroke.
const REST: f64 = 2.6;

#[derive(Component)]
enum Swing {
    Stock,
    Clapper,
}

pub(super) fn install(app: &mut App) {
    // The strokes of this frame are set in Update.
    app.add_systems(PostUpdate, animate.before(TransformSystems::Propagate));
}

/// How far she is thrown, from -1 to 1. At each stroke but the first, for which she still
/// hangs straight, she is at the end of her swing on the side where the clapper strikes.
pub(super) fn swing(strokes: &[f64], now: f64) -> f32 {
    let i = strokes.partition_point(|at| *at <= now);
    if i == 0 {
        return 0.;
    }
    let (first, from) = (strokes[0], strokes[i - 1]);
    let beat = BELL_STROKE_INTERVAL_SECONDS;
    let next = strokes.get(i).copied().unwrap_or(from + beat);
    let pulled = ((now - first) / beat).min(1.) as f32;
    let left = if i == strokes.len() {
        (-(now - from) / REST).exp() as f32
    } else {
        1.
    };
    if left < 0.004 {
        return 0.;
    }
    let turn = ((now - from) / (next - from)) as f32;
    pulled * left * (TAU * turn).cos()
}

fn animate(
    time: Res<Time>,
    bell: Option<Res<CivicBellState>>,
    mut parts: Query<(&Swing, &mut Transform)>,
) {
    let now = time.elapsed_secs_f64();
    let amount = bell.map_or(0., |bell| swing(&bell.knell_strokes, now));
    for (part, mut pose) in &mut parts {
        let angle = match part {
            Swing::Stock => THROW,
            Swing::Clapper => CLAP,
        };
        let rotation = Quat::from_rotation_z(angle * amount);
        if pose.rotation != rotation {
            pose.rotation = rotation;
        }
    }
}

/// `middle` is the middle of the bell, where the sound of it comes from.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    middle: Vec3,
) {
    let mut b = Batches::new();
    let down = Vec3::NEG_Y * AXLE;
    b.plain.brush([1., 1., 1.]);
    lathe(&mut b.plain, down, &SHELL, 24);
    b.wood.brush(OAK);
    let end = Vec3::Z * 1.08;
    beam(&mut b.wood, [-end, end], [0.11, 0.1], Vec3::Y, 3);
    let m = &mut b.iron;
    m.brush([1., 1., 1.]);
    for z in [-0.13, 0.13] {
        let strap = [vec3(0., 0.12, z), vec3(0., -0.2, z)];
        beam(m, strap, [0.125, 0.012], Vec3::Z, 3);
    }
    let mut clapper = Batches::new();
    let m = &mut clapper.iron;
    m.brush([1., 1., 1.]);
    let ball = vec3(0., -AXLE - 0.5, 0.);
    limb(m, vec3(0., -0.22, 0.), ball, [0.018, 0.026]);
    let r = 0.085;
    let round = [
        [0., -r],
        [0.7 * r, -0.7 * r],
        [r, 0.],
        [0.7 * r, 0.7 * r],
        [0., r],
    ];
    lathe(m, ball, &round, 10);
    let [bronze, wood, iron, tongue] = [b.plain.mesh, b.wood.mesh, b.iron.mesh, clapper.iron.mesh]
        .map(|part| Mesh3d(meshes.add(part.into_mesh())));
    commands
        .spawn((
            Name::new("Maren Smallvoice"),
            Swing::Stock,
            Transform::from_translation(middle + Vec3::Y * AXLE),
            Visibility::Inherited,
        ))
        .with_children(|stock| {
            stock.spawn((bronze, MeshMaterial3d(city.bronze.clone())));
            stock.spawn((wood, MeshMaterial3d(city.timber.clone())));
            stock.spawn((iron, MeshMaterial3d(city.iron.clone())));
            stock.spawn((
                Swing::Clapper,
                Transform::default(),
                tongue,
                MeshMaterial3d(city.iron.clone()),
            ));
        });
}
