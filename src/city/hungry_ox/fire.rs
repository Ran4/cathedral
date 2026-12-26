//! The two fires of the Hungry Ox: the one on the hearth, and the small one under Bertran's pot.
//!
//! Each tongue is two ribbons that cross. Their spine is bright and their edges are nothing at
//! all, and they are laid on top of what is behind them, so no flame has an edge. All that a fire
//! does is made once, when the city is built, and a fire that somebody sees goes through it
//! (`fronts/works.rs`, which has the forges of the glaziers as well, and turns each tongue on its
//! way up). `Inn.blaze` in `scripts/hungry_ox/tools.py` draws the same tongues at rest, unturned.

use super::{Within, told};
use crate::{city::fronts, mesh_batch::BatchScratch};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The parts of a ribbon from its root to its tip.
const ROWS: usize = 7;

/// Where it burns, over the corner of the house, half how wide it is, and how high it goes.
pub(in crate::city) struct Hearth {
    pub at: Vec3,
    pub wide: f32,
    pub high: f32,
}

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

/// The fires, over the first corner of the house and the floor of the room. They light nothing:
/// what is round them has their light already.
pub(super) fn light(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    corner: Vec3,
) {
    let flames = palette.add(material());
    let fires = told("fire").map(|n| (corner + vec3(n[0], n[1], n[2]), [n[3], n[4]]));
    let lights = std::iter::empty();
    fronts::light_up(commands, meshes, &flames, "the Hungry Ox", lights, fires);
    // They come and go with the room: the sides of its bays are its own, and without them one would
    // see the fire from the lane through what is a wall. No other fire has this material.
    commands.queue(move |world: &mut World| {
        let mut all = world.query::<(Entity, &MeshMaterial3d<StandardMaterial>)>();
        let ours = all.iter(world).filter(|(_, look)| look.0 == flames);
        let ours: Vec<Entity> = ours.map(|(fire, _)| fire).collect();
        for fire in ours {
            world.entity_mut(fire).insert(Within);
        }
    });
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
    use bevy::{camera::primitives::Aabb, math::Vec3A};

    /// The fires are of the room. Whatever they do is there from the start, and none of it leaves
    /// the box by which the renderer finds that fire.
    #[test]
    fn the_flames_stay_in_their_boxes() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut palette = Assets::<StandardMaterial>::default();
        light(&mut world.commands(), &mut meshes, &mut palette, Vec3::ZERO);
        world.flush();
        let mut fires = world.query_filtered::<(&Transform, &Aabb), With<Within>>();
        assert_eq!(fires.iter(&world).count(), 2);
        for n in told("fire") {
            let at = vec3(n[0], n[1], n[2]);
            let hearth = Hearth {
                at: Vec3::ZERO,
                wide: n[3],
                high: n[4],
            };
            let mut now = BatchScratch::default();
            blaze(&mut now, &hearth, 0.0);
            let of_this = |mesh: &Mesh| mesh.count_vertices() == now.positions.len();
            let found = fires
                .iter(&world)
                .find(|(place, _)| place.translation == at);
            let (_, room) = found.unwrap();
            let mut beats = 0;
            for (_, mesh) in meshes.iter().filter(|(_, mesh)| of_this(mesh)) {
                beats += 1;
                let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                for corner in corners.as_float3().unwrap() {
                    let off = (Vec3A::from(*corner) - room.center).abs();
                    let left = room.half_extents - off;
                    assert!(left.min_element() > -1e-3, "{corner:?} of {at}");
                }
            }
            assert!(beats > 60, "{beats} of {at}");
        }
    }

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
