//! The two fires of the Hungry Ox: the one on the hearth, and the small one under Bertran's pot.
//!
//! Each tongue is two ribbons that cross. Their spine is bright and their edges are nothing at
//! all, and they are laid on top of what is behind them, so no flame has an edge. Both fires are one
//! mesh, made anew with every frame that somebody can see them. `Inn.blaze` in
//! `scripts/hungry_ox/tools.py` draws the same fire at rest. The forges of the glaziers burn in the
//! same way (`fronts/works.rs`).

use super::{Within, told};
use crate::mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The parts of a ribbon from its root to its tip.
const ROWS: usize = 7;

/// Where it burns, over the corner of the house, half how wide it is, and how high it goes.
pub(in crate::city) struct Hearth {
    pub at: Vec3,
    pub wide: f32,
    pub high: f32,
}

#[derive(Component)]
pub(super) struct Fires(Vec<Hearth>);

/// What flames are drawn with: they only make lighter what is behind them.
pub(in crate::city) fn material() -> StandardMaterial {
    StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Add,
        // The haze would be laid on with every ribbon, where it is black too.
        fog_enabled: false,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

pub(super) fn light(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    place: Transform,
    up: Vec3,
) {
    let hearths = told("fire").map(|n| Hearth {
        at: vec3(n[0], n[1], n[2]) + up,
        wide: n[3],
        high: n[4],
    });
    commands.spawn((
        Name::new("The fires of the Hungry Ox"),
        Within,
        Fires(hearths.collect()),
        Mesh3d(meshes.add(idle_batch_mesh())),
        MeshMaterial3d(palette.add(material())),
        place,
        NotShadowCaster,
        // Its mesh begins as a triangle without a size.
        NoFrustumCulling,
    ));
}

pub(super) fn burn(
    time: Res<Time>,
    fires: Query<(&Fires, &Mesh3d, &Visibility)>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mut batch: Local<BatchScratch>,
) {
    let (Ok((fires, mesh, seen)), Some(mut meshes)) = (fires.single(), meshes) else {
        return;
    };
    if *seen == Visibility::Hidden {
        return;
    }
    for (k, hearth) in fires.0.iter().enumerate() {
        blaze(&mut batch, hearth, time.elapsed_secs() + 4.7 * k as f32);
    }
    write_batch_mesh_reusing(&mut meshes, &mesh.0, &mut batch);
}

/// The colour of a spine, from the root up. It gives out before the tip.
fn spine(u: f32, strong: f32) -> [f32; 4] {
    let left = 1.0 - u;
    let much = (1.0 - u.powi(4)) * strong;
    [
        2.5 * much,
        (0.22 + 1.15 * left * left) * much,
        0.13 * left.powi(3) * much,
        1.0,
    ]
}

/// All the tongues of one fire at the time `t`, in seconds. `Inn.blaze` is the same, line by line.
pub(in crate::city) fn blaze(batch: &mut BatchScratch, hearth: &Hearth, t: f32) {
    let &Hearth { at, wide, high } = hearth;
    let count = (wide * 26.0).round().max(5.0) as usize;
    for i in 0..count {
        let own = i as f32 * 2.4;
        let phase = t * (6.3 + 0.9 * own.sin()) + own * 3.1;
        // Behind the bright tongues stand broad and dim ones, that make a body of them.
        let (tall, broad, strong) = if i % 3 == 1 {
            (0.74, 1.9, 0.42)
        } else {
            (1.0, 1.15, 0.80)
        };
        // The highest are in the middle, and each leaps in its own time.
        let along = 2.0 * (i as f32 + 0.5) / count as f32 - 1.0 + 0.10 * (own * 5.1).sin();
        let leap = 0.80 + 0.16 * phase.sin() + 0.09 * (phase * 2.3 + own).sin();
        let tall = high * tall * (1.0 - 0.62 * along.abs().min(1.0).powf(1.6)) * leap;
        let root = at + vec3(along * wide, 0.0, 0.16 * wide * (own * 1.7).sin());
        let lean = Quat::from_rotation_y(own) * Vec3::X * (0.20 * tall * (phase * 0.6).sin());
        for turn in [own, own + FRAC_PI_2] {
            let tongue = Tongue {
                root,
                across: Quat::from_rotation_y(turn % TAU) * Vec3::X,
                lean,
                tall,
                wide: (0.115 * high / 0.6 + 0.03) * broad,
                strong,
                phase,
            };
            ribbon(batch, &tongue);
        }
    }
}

struct Tongue {
    root: Vec3,
    across: Vec3,
    lean: Vec3,
    tall: f32,
    wide: f32,
    strong: f32,
    phase: f32,
}

fn ribbon(batch: &mut BatchScratch, tongue: &Tongue) {
    let &Tongue {
        root,
        across,
        lean,
        tall,
        wide,
        strong,
        phase,
    } = tongue;
    let first = batch.positions.len() as u32;
    for row in 0..=ROWS {
        let u = row as f32 / ROWS as f32;
        let sway = across * (0.05 * tall * u * (phase * 1.3 - u * 5.0).sin());
        let middle = root + Vec3::Y * (tall * u) + lean * (u * u) + sway;
        let belly = 0.62 + 0.38 * (std::f32::consts::PI * (u * 1.7).min(1.0)).sin();
        let half = across * (wide * (1.0 - u * u).max(0.0).powf(0.8) * belly);
        for (at, colour) in [
            (middle - half, [0.0, 0.0, 0.0, 1.0]),
            (middle, spine(u, strong)),
            (middle + half, [0.0, 0.0, 0.0, 1.0]),
        ] {
            batch.positions.push(at.to_array());
            batch.normals.push([0.0, 1.0, 0.0]);
            batch.uvs.push([0.0; 2]);
            batch.colors.push(colour);
        }
    }
    for row in 0..ROWS as u32 {
        for side in 0..2 {
            let a = first + row * 3 + side;
            batch
                .indices
                .extend_from_slice(&[a, a + 1, a + 4, a, a + 4, a + 3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The edges and the tips of the flames are nothing, whenever one looks, and all of a fire
    /// stays within the cheeks of the hearth, under its timber and off the pot.
    #[test]
    fn no_flame_has_an_edge() {
        let hearths: Vec<Hearth> = told("fire")
            .map(|n| Hearth {
                at: vec3(n[0], n[1], n[2]),
                wide: n[3],
                high: n[4],
            })
            .collect();
        assert_eq!(hearths.len(), 2);
        for hearth in &hearths {
            for k in 0..200 {
                let mut batch = BatchScratch::default();
                blaze(&mut batch, hearth, k as f32 * 0.137);
                let strips = batch.colors.chunks_exact(3 * (ROWS + 1));
                for strip in strips {
                    for row in strip.chunks_exact(3) {
                        assert_eq!([row[0][0], row[2][0]], [0.0; 2]);
                    }
                    assert!(strip[3 * ROWS + 1][0] < 1e-3);
                    assert!(strip[1][0] > 1.0);
                }
                for at in &batch.positions {
                    let off = Vec3::from(*at) - hearth.at;
                    assert!((-0.01..hearth.high * 1.1).contains(&off.y), "{off}");
                    assert!(off.xz().length() < hearth.wide + 0.40, "{off}");
                }
                let last = batch.positions.len() as u32;
                assert!(batch.indices.iter().all(|&i| i < last));
            }
        }
    }
}
