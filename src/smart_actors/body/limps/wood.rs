//! A turned handle under the palm, a narrow iron shoe at the paving.
//! Cobb's peg is one piece with a leather socket and two bindings.

use super::*;
use stick::LENGTH;

pub(in crate::smart_actors::body) struct Wood {
    pub(super) material: Handle<StandardMaterial>,
    pub(super) cane: Handle<Mesh>,
    pub(super) peg: Handle<Mesh>,
}

impl Wood {
    pub(in crate::smart_actors::body) fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        Self {
            material: materials.add(StandardMaterial {
                perceptual_roughness: 0.79,
                reflectance: 0.25,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
            cane: meshes.add(cane()),
            peg: meshes.add(peg()),
        }
    }
}

const ASH: [u8; 3] = [168, 111, 63];
const IRON: [u8; 3] = [70, 65, 58];
const HIDE: [u8; 3] = [88, 52, 33];

fn join(pieces: impl IntoIterator<Item = ([u8; 3], Mesh)>) -> Mesh {
    let mut colours = Vec::new();
    let mesh = merge_meshes(pieces.into_iter().map(|([r, g, b], mesh)| {
        let colour = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
        colours.resize(colours.len() + mesh.count_vertices(), colour);
        mesh
    }));
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

fn turned(profile: &[(f32, f32)]) -> Mesh {
    let rings: Vec<_> = profile.iter().map(|&(y, r)| Ring::new(y, r, r)).collect();
    loft(&rings, LIMB_SECTORS, Caps::BOTH, CLOTH_TILE_M)
}

fn cane() -> Mesh {
    // Pivot at the centre of the rounded tip. The grip runs fore and aft.
    join([
        (IRON, turned(&[(0., 0.002), (0.008, 0.018), (0.053, 0.019)])),
        (
            ASH,
            turned(&[
                (0.05, 0.016),
                (0.50, 0.018),
                (LENGTH - 0.13, 0.020),
                (LENGTH - 0.045, 0.022),
                (LENGTH, 0.028),
            ]),
        ),
        (
            HIDE,
            turned(&[(LENGTH - 0.105, 0.023), (LENGTH - 0.04, 0.024)]),
        ),
        (
            ASH,
            turned(&[
                (-0.075, 0.002),
                (-0.064, 0.019),
                (-0.025, 0.030),
                (0.016, 0.028),
                (0.072, 0.021),
                (0.079, 0.003),
            ])
            .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
            .translated_by(Vec3::Y * LENGTH),
        ),
    ])
}

fn peg() -> Mesh {
    let end = ANKLE_Y - FOOT_HEIGHT;
    join([
        (
            IRON,
            turned(&[(end, 0.003), (end + 0.01, 0.027), (end + 0.06, 0.028)]),
        ),
        (
            ASH,
            turned(&[(end + 0.05, 0.025), (-0.19, 0.032), (-0.115, 0.052)]),
        ),
        (
            HIDE,
            turned(&[(-0.15, 0.046), (-0.064, 0.066), (0.025, 0.059)]),
        ),
        (IRON, turned(&[(-0.138, 0.051), (-0.121, 0.055)])),
        (IRON, turned(&[(-0.046, 0.067), (-0.026, 0.065)])),
    ])
}
