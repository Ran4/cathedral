//! The animals that `scripts/animals` models: the horse of the road parties and the oxen of the
//! Tallage. Each is one skinned net, with a picture that holds two coats.
//!
//! The measures are in metres from the street, and they face -Z. A joint stands without any turn when
//! the animal is at rest, so a pose is where the joints are and how far they have turned.

use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    mesh::{
        Indices, PrimitiveTopology, VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
};

/// Written by `scripts/animals/build_animals.py`, which says how it is laid out.
static PACK: &[u8] = include_bytes!("../../assets/figures/animals.bin");
const MAGIC: &[u8] = b"ANIMALS1";
/// Bytes to a corner.
const CORNER: usize = 22;

pub(crate) const JOINTS: usize = 24;

// The joints in the order of the pack. After these come four to each leg: fore and hind, the left
// one first.
pub(crate) const BODY: usize = 0;
pub(crate) const NECK: usize = 1;
pub(crate) const HEAD: usize = 2;
pub(crate) const JAW: usize = 3;
pub(crate) const EARS: [usize; 2] = [4, 5];
pub(crate) const TAIL: usize = 6;
pub(crate) const SWITCH: usize = 7;

/// The upper leg, the lower, the hoof and the cannon between them.
pub(crate) const fn leg(which: usize, part: usize) -> usize {
    8 + 4 * which + part
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Horse,
    Ox,
}

fn word(at: usize) -> usize {
    u32::from_le_bytes(PACK[at..at + 4].try_into().unwrap()) as usize
}

fn number(at: usize) -> f32 {
    f32::from_le_bytes(PACK[at..at + 4].try_into().unwrap())
}

/// Where the joints of an animal are when it stands.
#[derive(Debug, Clone)]
pub(crate) struct Rest {
    pub joints: [Vec3; JOINTS],
    /// Above the hoof of a fore leg and of a hind leg.
    pub fetlocks: [Vec3; 2],
}

struct Block {
    rest: Rest,
    corners: &'static [u8],
    triangles: &'static [u8],
}

impl Block {
    fn of(kind: Kind) -> Self {
        assert!(PACK.starts_with(MAGIC), "animals.bin is not checked out");
        let at = word(MAGIC.len() + 4 * kind as usize);
        let [joints, corners, triangles] = [0, 4, 8].map(|k| word(at + k));
        assert_eq!(joints, JOINTS);
        let places = at + 12;
        let fetlocks = places + 12 * JOINTS;
        let first = fetlocks + 16;
        let last = first + corners * CORNER;
        Self {
            rest: Rest {
                joints: std::array::from_fn(|k| {
                    Vec3::from([0, 4, 8].map(|axis| number(places + 12 * k + axis)))
                }),
                fetlocks: [0, 8].map(|k| Vec3::new(0.0, number(fetlocks + k), number(fetlocks + k + 4))),
            },
            corners: &PACK[first..last],
            triangles: &PACK[last..last + triangles * 6],
        }
    }

    fn mesh(&self) -> Mesh {
        let corners = || self.corners.chunks_exact(CORNER);
        let half = |b: &[u8], at: usize| [b[at], b[at + 1]];
        let places = corners().map(|b| [0, 2, 4].map(|k| f32::from(i16::from_le_bytes(half(b, k))) / 1e4));
        let normals = corners().map(|b| {
            let up = Vec3::from([6, 7, 8].map(|k| f32::from(b[k] as i8)));
            up.normalize_or(Vec3::Y).to_array()
        });
        let picture = corners().map(|b| [10, 12].map(|k| f32::from(u16::from_le_bytes(half(b, k))) / 65535.0));
        let joints = corners().map(|b| [14, 15, 16, 17].map(|k| u16::from(b[k])));
        let weights = corners().map(|b| [18, 19, 20, 21].map(|k| f32::from(b[k]) / 255.0));
        let triangles = self.triangles.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places.collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, picture.collect::<Vec<_>>())
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(joints.collect()),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights.collect::<Vec<_>>())
            .with_inserted_indices(Indices::U16(triangles.collect()))
    }
}

/// A picture with its own smaller copies. The same as `load_figure_texture` in body.rs, for whoever
/// asks first for a picture decides how it is read.
pub(crate) fn picture(
    server: &AssetServer,
    path: String,
    edges: ImageAddressMode,
) -> Handle<Image> {
    server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler.set_address_mode(edges).set_anisotropic_filter(4);
            settings.sampler = ImageSampler::Descriptor(sampler);
            settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
        })
        .load(path)
}

/// An animal, ready to be put in the world as often as one likes.
pub(crate) struct Animal {
    pub rest: Rest,
    mesh: Handle<Mesh>,
    binds: Handle<SkinnedMeshInverseBindposes>,
    coats: [Handle<StandardMaterial>; 2],
}

impl Animal {
    /// Without a server it has no picture, which some tests do not need.
    pub fn new(
        kind: Kind,
        meshes: &mut Assets<Mesh>,
        binds: &mut Assets<SkinnedMeshInverseBindposes>,
        materials: &mut Assets<StandardMaterial>,
        server: Option<&AssetServer>,
    ) -> Self {
        let block = Block::of(kind);
        let coat = server.map(|server| {
            let name = match kind {
                Kind::Horse => "horse",
                Kind::Ox => "ox",
            };
            let path = format!("textures/npc/animals/{name}.ktx2");
            picture(server, path, ImageAddressMode::ClampToEdge)
        });
        // The one coat is in the upper half of the picture and the other in the lower.
        let coats = [0.0, 0.5].map(|down| {
            materials.add(StandardMaterial {
                base_color_texture: coat.clone(),
                uv_transform: Affine2::from_scale_angle_translation(
                    Vec2::new(1.0, 0.5),
                    0.0,
                    Vec2::new(0.0, down),
                ),
                perceptual_roughness: 0.82,
                ..default()
            })
        });
        let inverse = block.rest.joints.map(|at| Mat4::from_translation(-at));
        Self {
            mesh: meshes.add(block.mesh()),
            binds: binds.add(SkinnedMeshInverseBindposes::from(inverse.to_vec())),
            coats,
            rest: block.rest,
        }
    }

    /// All that is seen of it. `joints` are where a `Pose` has them.
    pub fn skin(&self, coat: usize, joints: Vec<Entity>) -> impl Bundle + use<> {
        assert_eq!(joints.len(), JOINTS);
        (
            Mesh3d(self.mesh.clone()),
            MeshMaterial3d(self.coats[coat].clone()),
            SkinnedMesh {
                inverse_bindposes: self.binds.clone(),
                joints,
            },
            // Room for a stride, a bowed head and a swinging tail, which Bevy would not measure.
            Aabb {
                center: Vec3::new(0.0, 1.0, -0.25).into(),
                half_extents: Vec3::new(0.75, 1.15, 1.75).into(),
            },
            NoAutoAabb,
        )
    }
}

/// Where the joints are now, in the frame that the animal stands in.
pub(crate) struct Pose<'a> {
    rest: &'a Rest,
    pub joints: [Transform; JOINTS],
}

impl<'a> Pose<'a> {
    pub fn at_rest(rest: &'a Rest) -> Self {
        Self {
            rest,
            joints: rest.joints.map(Transform::from_translation),
        }
    }

    /// Turn a joint about its own place, and take it along with the one it hangs on.
    pub fn turn(&mut self, joint: usize, on: usize, by: Quat) {
        let bearer = self.joints[on];
        let away = self.rest.joints[joint] - self.rest.joints[on];
        self.joints[joint] = Transform::from_translation(bearer.transform_point(away))
            .with_rotation(bearer.rotation * by);
    }
}

/// From 0 up to 1 and back in the first `part` of every round, and 0 for the rest of it.
pub(crate) fn now_and_then(rounds: f32, part: f32) -> f32 {
    let t = rounds.rem_euclid(1.0) / part;
    if t < 1.0 { (std::f32::consts::PI * t).sin().powi(2) } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(block: &Block) -> Vec<Vec3> {
        let half = |b: &[u8], at: usize| f32::from(i16::from_le_bytes([b[at], b[at + 1]])) / 1e4;
        block.corners.chunks_exact(CORNER).map(|b| Vec3::from([0, 2, 4].map(|k| half(b, k)))).collect()
    }

    /// Every corner hangs on joints that there are, and all of its weight does. The animal stands on
    /// the street, and is as tall and as long as one is.
    #[test]
    fn the_animals_are_whole_and_stand_on_the_street() {
        for (kind, withers, long) in [(Kind::Horse, 1.95..2.15, 2.3..2.6), (Kind::Ox, 1.55..1.75, 2.5..2.8)] {
            let block = Block::of(kind);
            let points = places(&block);
            let (low, high) = points
                .iter()
                .fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| (low.min(p), high.max(p)));
            assert!(low.y.abs() < 0.002, "{kind:?} {low}");
            assert!(withers.contains(&high.y), "{kind:?} {high}");
            assert!(long.contains(&(high.z - low.z)), "{kind:?} {low} {high}");
            assert!((low.x + high.x).abs() < 0.05, "{kind:?} {low} {high}");
            for b in block.corners.chunks_exact(CORNER) {
                assert!(b[14..18].iter().all(|&joint| usize::from(joint) < JOINTS));
                assert_eq!(b[18..22].iter().map(|&w| u32::from(w)).sum::<u32>(), 255);
            }
            for t in block.triangles.chunks_exact(6) {
                let [a, b, c] = [0, 2, 4].map(|k| usize::from(u16::from_le_bytes([t[k], t[k + 1]])));
                assert!(a.max(b).max(c) < points.len());
                assert!(a != b && b != c && c != a, "{kind:?}");
            }
            // Left and right are not mixed up: -X is the animal's left.
            for part in 0..4 {
                for pair in [0, 2] {
                    let [left, right] = [0, 1].map(|side| block.rest.joints[leg(pair + side, part)]);
                    assert!(left.x < 0.0 && left == right * Vec3::new(-1.0, 1.0, 1.0));
                    assert!(if pair == 0 { left.z < -0.3 } else { left.z > 0.3 });
                }
            }
        }
    }

    /// A pose in which nothing has turned leaves the joints where they are at rest.
    #[test]
    fn a_turned_neck_takes_the_head_along() {
        let rest = Block::of(Kind::Horse).rest;
        let mut pose = Pose::at_rest(&rest);
        for (joint, on) in [(NECK, BODY), (HEAD, NECK), (JAW, HEAD)] {
            pose.turn(joint, on, Quat::IDENTITY);
            assert!(pose.joints[joint].translation.distance(rest.joints[joint]) < 1e-5);
        }
        // Down with it.
        for (joint, on, by) in [(NECK, BODY, -0.3), (HEAD, NECK, 0.0), (JAW, HEAD, 0.0)] {
            pose.turn(joint, on, Quat::from_rotation_x(by));
        }
        assert!(pose.joints[HEAD].translation.y < rest.joints[HEAD].y - 0.1);
        assert!(pose.joints[JAW].translation.y < rest.joints[JAW].y - 0.1);
    }
}
