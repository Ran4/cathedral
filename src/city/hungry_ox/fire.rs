//! The two fires of the Hungry Ox: the one on the hearth, and the small one under Bertran's pot.
//!
//! Each tongue is two ribbons that cross. Their spine is bright, and their edges, their roots and
//! their tips are nothing at all, and they are laid on top of what is behind them, so no flame has
//! an edge, and none begins in a line behind a log. Over them a piece comes loose now and then, and
//! goes out on its way up. All that a fire
//! does is made once, when the city is built, and a fire that somebody sees goes through it
//! (`fronts/works.rs`, which has the forges of the glaziers as well, and turns each tongue on its
//! way up). `Inn.blaze` in `scripts/hungry_ox/tools.py` draws the same tongues at rest, unturned.

use super::{Within, told};
use crate::{city::fronts, mesh_batch::BatchScratch};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The parts of a ribbon from its root to its tip.
const ROWS: usize = 10;
/// The lines of a ribbon from side to side: how far out each lies, and how much of the light it has.
pub(in crate::city) const LINES: [(f32, f32); 5] = [
    (-1.0, 0.0),
    (-0.5, 0.42),
    (0.0, 1.0),
    (0.5, 0.42),
    (1.0, 0.0),
];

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

/// From nothing to all, gently.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The colour of a spine, from the root up. It gives out before the tip, and is redder there.
fn spine(u: f32, strong: f32) -> [f32; 3] {
    let left = 1.0 - u;
    let much = smooth(u / 0.18) * (1.0 - u.powi(3)) * strong;
    [
        2.5 * much,
        (0.16 + 1.15 * left * left) * much,
        0.15 * left.powi(3) * much,
    ]
}

/// All the tongues of one fire at the time `t`, in seconds. `Inn.blaze` is the same, line by line.
pub(in crate::city) fn blaze(batch: &mut BatchScratch, hearth: &Hearth, t: f32) {
    let &Hearth { at, wide, high } = hearth;
    let count = (wide * 26.0).round().max(5.0) as usize;
    let broadest = 0.115 * high / 0.6 + 0.03;
    for i in 0..count {
        let own = i as f32 * 2.4;
        let phase = t * (6.3 + 0.9 * own.sin()) + own * 3.1;
        // Behind the bright tongues stand broad and dim ones, that make a body of them.
        let (part, broad, strong) = if i % 3 == 1 {
            (0.62, 1.15, 0.40)
        } else {
            (1.0, 0.62, 0.80)
        };
        // The highest are in the middle, no two are as high, and each leaps in its own time.
        let along = 2.0 * (i as f32 + 0.5) / count as f32 - 1.0 + 0.10 * (own * 5.1).sin();
        let grown = 0.94 + 0.24 * (own * 7.7).sin();
        let leap = 0.78 + 0.12 * phase.sin() + 0.09 * (phase * 2.3 + own).sin();
        let tall = high * part * (1.0 - 0.50 * along.abs().min(1.0).powf(1.6)) * grown * leap;
        let root = at + vec3(along * wide, 0.0, 0.16 * wide * (own * 1.7).sin());
        let lean = Quat::from_rotation_y(own) * Vec3::X * (0.20 * tall * (phase * 0.6).sin());
        for turn in [own, own + FRAC_PI_2] {
            let tongue = Tongue {
                root,
                across: Quat::from_rotation_y(turn % TAU) * Vec3::X,
                lean,
                tall,
                wide: broadest * broad,
                strong,
                phase,
            };
            ribbon(batch, &tongue);
        }
    }
    for i in 0..count.div_ceil(3) {
        let own = i as f32 * 3.7 + 1.0;
        // It burns on its way up, and comes back in the dark.
        let (rise, height) = (t * (3.6 + 0.8 * own.sin()) + own * 2.3).sin_cos();
        let gone = 0.5 - 0.5 * height;
        let root = at
            + vec3(
                0.55 * wide * (own * 2.9).sin(),
                high * (0.46 + 0.34 * gone),
                0.0,
            );
        for turn in [own, own + FRAC_PI_2] {
            let tongue = Tongue {
                root,
                across: Quat::from_rotation_y(turn % TAU) * Vec3::X,
                lean: Vec3::ZERO,
                tall: high * 0.24 * (1.0 - 0.45 * gone),
                wide: broadest * 0.42 * (1.0 - 0.5 * gone),
                strong: 0.50 * rise.max(0.0),
                phase: t * 7.0 + own,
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
        // It licks: the wave goes up through it, and grows on its way.
        let sway =
            0.10 * u * (phase * 1.3 - u * 4.6).sin() + 0.07 * u * u * (phase * 2.2 - u * 8.0).sin();
        let middle = root + Vec3::Y * (tall * u) + lean * (u * u) + across * (sway * tall);
        // Narrow where it comes up, broad a little over that, and then drawn out.
        let half = wide * (0.60 + 0.50 * smooth(u / 0.35)) * (1.0 - u).powf(0.8);
        let [red, green, blue] = spine(u, strong);
        for (out, much) in LINES {
            batch
                .positions
                .push((middle + across * (half * out)).to_array());
            batch.normals.push([0.0, 1.0, 0.0]);
            batch.uvs.push([0.0; 2]);
            // Its sides are redder than its heart.
            let cool = much * (0.55 + 0.45 * much);
            batch
                .colors
                .push([red * much, green * cool, blue * cool, 1.0]);
        }
    }
    let lines = LINES.len() as u32;
    for row in 0..ROWS as u32 {
        for side in 0..lines - 1 {
            let a = first + row * lines + side;
            let over = a + lines;
            batch
                .indices
                .extend_from_slice(&[a, a + 1, over + 1, a, over + 1, over]);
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

    /// The edges, the roots and the tips of the flames are nothing, whenever one looks, and all of a fire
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
                let broad = LINES.len();
                let tongues = ((hearth.wide * 26.0).round().max(5.0) as usize) * 2;
                for (n, strip) in batch.colors.chunks_exact(broad * (ROWS + 1)).enumerate() {
                    for row in strip.chunks_exact(broad) {
                        assert_eq!([row[0][0], row[broad - 1][0]], [0.0; 2]);
                    }
                    for row in [0, ROWS] {
                        assert!(strip[broad * row + broad / 2][0] < 1e-3);
                    }
                    // And what has not come loose has a bright heart.
                    let heart = strip.iter().map(|c| c[0]).fold(0.0, f32::max);
                    assert!(n >= tongues || heart > 0.7, "{heart}");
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
