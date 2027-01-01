//! The heads and hats of the town (`features/figurerna.md` F1).
//!
//! `scripts/figures/build_heads.py` models one head after each painted sitter, in Blender, and
//! packs every shape into `assets/figures/heads.bin`: bare and under a hat, near, middling and
//! far. Hair and beard are part of the head, so a person needs no entity for them. All under one
//! hat share the skull above the brow, which is how nine hats fit everybody.

use super::*;
use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    math::Affine3A,
    mesh::{
        morph::{MeshMorphWeights, MorphAttributes},
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
};

static PACK: &[u8] = include_bytes!("../../../assets/figures/heads.bin");
const MAGIC: &[u8] = b"HEADS\x02\0\0";
/// Bare and covered, times the three details.
const FORMS: usize = 6;
/// Every hat has a simpler form for those who stand far off.
const HATS: usize = 9 * 2;
const MARKS: usize = 5;

/// The near form shows its lids and lips out to here, the middling one its nose and ears.
pub(super) const NEAR_M: f32 = 10.0;
pub(super) const MID_M: f32 = 32.0;
/// A form holds on this much further than it came, so that nobody flickers on the line.
const SLACK: f32 = 1.12;
/// Each frame looks at one person in this many. Nobody walks a detail's width in six frames.
pub(super) const SHARE: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Detail {
    Near,
    Mid,
    Far,
}

impl Detail {
    /// What to show at a distance, for something whose finer details end at `near` and `mid`.
    pub(super) fn at(self, distance: f32, near: f32, mid: f32) -> Self {
        let edge = |metres: f32, inside: bool| metres * if inside { SLACK } else { 1.0 };
        if distance < edge(near, self == Self::Near) {
            Self::Near
        } else if distance < edge(mid, self != Self::Far) {
            Self::Mid
        } else {
            Self::Far
        }
    }
}

/// Which of the shapes a head shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HeadForm {
    pub(super) portrait: usize,
    pub(super) covered: bool,
    pub(super) detail: Detail,
}

impl HeadForm {
    pub(super) fn of(appearance: &AppearanceSnapshot) -> Self {
        Self {
            portrait: face_index(appearance),
            covered: appearance.headgear != Headgear::None,
            detail: Detail::Mid,
        }
    }
}

/// Where a bare head ends, in metres from the joint of the neck: a hand on it has to know.
#[derive(Debug, Clone, Copy)]
pub(super) struct Landmarks {
    /// Over the hair.
    pub(super) crown: f32,
    /// Behind it, the knot of a woman's hair included.
    #[cfg(test)]
    pub(super) back: f32,
    #[cfg(test)]
    pub(super) chin: f32,
}

fn word(at: usize) -> usize {
    u32::from_le_bytes(PACK[at..at + 4].try_into().unwrap()) as usize
}

pub(super) fn landmarks(portrait: usize) -> Landmarks {
    assert!(portrait < FACE_COUNT);
    let at = MAGIC.len() + 8 + portrait * MARKS * 4;
    let metres =
        |k: usize| f32::from_le_bytes(PACK[at + 4 * k..at + 4 * k + 4].try_into().unwrap());
    Landmarks {
        crown: metres(0),
        #[cfg(test)]
        back: metres(1),
        #[cfg(test)]
        chin: metres(4),
    }
}

/// Bytes to a vertex.
const STRIDE: usize = 18;

/// A shape out of the pack: its vertices and its triangles.
fn shape(block: usize) -> (&'static [u8], &'static [u8]) {
    let table = MAGIC.len() + 8 + FACE_COUNT * MARKS * 4;
    let at = word(table + 4 * block);
    let (vertices, indices) = (word(at), word(at + 4));
    let points = &PACK[at + 8..][..vertices * STRIDE];
    let corners = &PACK[at + 8 + vertices * STRIDE..][..indices * 2];
    (points, corners)
}

/// Where a vertex is. A head is kept to 1/100 mm, a hat, which may reach further, to 1/50.
fn place(v: &[u8], hat: bool) -> Vec3 {
    let step = if hat { 2e-5 } else { 1e-5 };
    Vec3::from([0, 2, 4].map(|k| f32::from(i16::from_le_bytes([v[k], v[k + 1]])) * step))
}

fn direction(v: &[u8]) -> Vec3 {
    Vec3::from([6, 7, 8].map(|k| f32::from(v[k] as i8))).normalize_or(Vec3::Y)
}

fn unpack(block: usize) -> Mesh {
    let (points, corners) = shape(block);
    let vertices = points.len() / STRIDE;
    let part = |b: &[u8], k: usize| u16::from_le_bytes([b[k], b[k + 1]]);
    let mut positions = Vec::with_capacity(vertices);
    let mut normals = Vec::with_capacity(vertices);
    let mut uvs = Vec::with_capacity(vertices);
    for v in points.chunks_exact(STRIDE) {
        positions.push(place(v, block >= FACE_COUNT * FORMS).to_array());
        normals.push(direction(v).to_array());
        // Byte 9 marks the eyeballs, and 14 to 17 hold how lids and jaw move (`expressions`). A
        // hat keeps other things there (`hat_mesh`).
        uvs.push([10, 12].map(|k| f32::from(part(v, k)) / 8192.0));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(Indices::U16(
        corners
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect(),
    ))
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

/// Where the jaw turns, just before the ears, from the joint of the neck.
const JAW_HINGE: Vec3 = Vec3::new(0.0, 0.096, 0.005);
/// How far down it goes at full weight.
const JAW_RAD: f32 = 0.157;

/// The two ways a face moves, as differences from the face at rest: first every vertex with the
/// lids shut, then every vertex with the jaw down.
fn expressions(block: usize) -> Vec<MorphAttributes> {
    let (points, ..) = shape(block);
    let lids = points.chunks_exact(STRIDE).map(|v| {
        // An eighth of a millimetre to a step, down along the eye and forward over it.
        let [up, forward] = [14, 15].map(|k| f32::from(v[k] as i8) * 1.25e-4);
        MorphAttributes::new(Vec3::new(0.0, up, -forward), Vec3::ZERO, Vec3::ZERO)
    });
    let jaw = points.chunks_exact(STRIDE).map(|v| {
        let turn = Quat::from_rotation_x(-JAW_RAD * f32::from(v[16]) / 127.0);
        let from = place(v, false) - JAW_HINGE;
        let normal = direction(v);
        MorphAttributes::new(turn * from - from, turn * normal - normal, Vec3::ZERO)
    });
    lids.chain(jaw).collect()
}

/// A face at rest: lids open, jaw up. Only the finest head has one ([`faces::move_faces`]).
pub(super) fn calm() -> MeshMorphWeights {
    MeshMorphWeights::Value {
        weights: vec![0.0; 2],
    }
}

/// What covers a head. A man's linen is a cap, a woman's a kerchief: knotted at the nape, or
/// drawn under the chin and thrown back over the shoulder.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hat {
    Hood,
    Coif,
    Brim,
    Kettle,
    Knotted,
    Wrapped,
    Straw,
    /// A stuffed roll of cloth with the rest of it hanging by the ear.
    Rolled,
    /// Laid over the hair, and open.
    Veil,
}

impl Hat {
    pub(super) const ALL: [Self; HATS / 2] = [
        Self::Hood,
        Self::Coif,
        Self::Brim,
        Self::Kettle,
        Self::Knotted,
        Self::Wrapped,
        Self::Straw,
        Self::Rolled,
        Self::Veil,
    ];

    /// What somebody wears of a kind is their own choice, for good. The first is the most usual.
    pub(super) fn of(look: &AppearanceSnapshot) -> Option<Self> {
        let (man, class) = (look.build == Build::Male, look.outfit);
        let choice: &[Self] = match look.headgear {
            Headgear::None => return None,
            Headgear::Hood => &[Self::Hood],
            Headgear::KettleHelm => &[Self::Kettle],
            // A girl ties her linen back.
            Headgear::Coif if !man && look.stature() < 1.0 => &[Self::Knotted],
            Headgear::Coif => match (man, class) {
                (true, OutfitClass::Laborer) => &[Self::Coif, Self::Straw, Self::Coif],
                (true, _) => &[Self::Coif],
                // The sisters veil themselves.
                (false, OutfitClass::Cleric) => &[Self::Wrapped],
                (false, _) => &[Self::Knotted, Self::Wrapped, Self::Veil],
            },
            Headgear::Brim => match (man, class) {
                (_, OutfitClass::Craftsman) => &[Self::Brim, Self::Straw],
                (true, _) => &[Self::Brim, Self::Rolled],
                (false, _) => &[Self::Brim, Self::Veil],
            },
        };
        Some(
            match choice[figures::draw(look, 0x5851_F42D, choice.len())] {
                Self::Veil if look.stature() < 1.0 => Self::Knotted,
                // A cape or a collar would lie on the ends of an open one.
                Self::Veil if figures::covers_shoulders(look) => Self::Wrapped,
                hat => hat,
            },
        )
    }
}

fn hat_block(hat: Hat, far: bool) -> usize {
    FACE_COUNT * FORMS + hat as usize * 2 + usize::from(far)
}

/// How much of the way each vertex of a hat goes with the shoulders and not with the head.
fn on_shoulders(hat: Hat, far: bool) -> impl Iterator<Item = f32> {
    shape(hat_block(hat, far))
        .0
        .chunks_exact(STRIDE)
        .map(|v| f32::from(v[16]) / 127.0)
}

/// Worn about the middle of the head, [`HEAD_CENTER_ABOVE_NECK`].
fn hat_mesh(hat: Hat, far: bool) -> Mesh {
    let block = hat_block(hat, far);
    let shade: Vec<_> = shape(block)
        .0
        .chunks_exact(STRIDE)
        .map(|v| {
            let light = 1.0 - f32::from(v[14]) / 127.0;
            [light, light, light, 1.0]
        })
        .collect();
    // Whether the picture is dyed for the wearer (clothes.wgsl). Iron and straw are as painted.
    let dyed = if matches!(hat, Hat::Kettle | Hat::Straw) {
        0.0
    } else {
        1.0
    };
    let mesh = unpack(block)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[dyed, 0.0]; shade.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shade);
    if hat != Hat::Wrapped {
        return mesh;
    }
    let weights: Vec<_> = on_shoulders(hat, far)
        .map(|share| [1.0 - share, share, 0.0, 0.0])
        .collect();
    mesh.with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(vec![[0, 1, 0, 0]; weights.len()]),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
}

/// From a hat to the head and to the chest it was draped on: a grown woman's, at rest.
fn hat_binds() -> [Affine3A; 2] {
    let worn = Affine3A::from_translation(Vec3::Y * HEAD_CENTER_ABOVE_NECK);
    let head = rest_pose(&build_scales(Build::Female), 1.0).head;
    [worn, head.compute_affine() * worn]
}

/// The linen that lies on the back of whoever wraps herself in it, from the joint of the chest.
pub(super) fn linen_on_the_back() -> Vec<Vec3> {
    let [_, chest] = hat_binds();
    let (points, ..) = shape(hat_block(Hat::Wrapped, false));
    points
        .chunks_exact(STRIDE)
        .zip(on_shoulders(Hat::Wrapped, false))
        .filter(|(_, share)| *share > 0.98)
        .map(|(v, _)| chest.transform_point3(place(v, true)))
        .collect()
}

/// The lower edge of the neck that comes with a head.
#[cfg(test)]
pub(super) fn edge_of_the_neck(portrait: usize) -> Vec<Vec3> {
    let (points, _) = shape(portrait * FORMS);
    let points = points.chunks_exact(STRIDE).map(|v| place(v, false));
    points.filter(|p| p.y < NECK_EDGE.y + 0.002).collect()
}

pub(super) struct Heads {
    heads: Vec<Handle<Mesh>>,
    hats: Vec<[Handle<Mesh>; 2]>,
    binds: Handle<SkinnedMeshInverseBindposes>,
}

impl Heads {
    pub(super) fn new(
        meshes: &mut Assets<Mesh>,
        poses: Option<&mut Assets<SkinnedMeshInverseBindposes>>,
    ) -> Self {
        assert_eq!(
            &PACK[..MAGIC.len()],
            MAGIC,
            "assets/figures/heads.bin: git lfs pull?"
        );
        assert_eq!(word(MAGIC.len()), FACE_COUNT);
        assert_eq!(word(MAGIC.len() + 4), FACE_COUNT * FORMS + HATS);
        Self {
            heads: (0..FACE_COUNT * FORMS)
                .map(|k| {
                    let mut mesh = unpack(k);
                    if k % 3 == Detail::Near as usize {
                        mesh.set_morph_targets(expressions(k));
                    }
                    meshes.add(mesh)
                })
                .collect(),
            hats: Hat::ALL
                .map(|hat| [false, true].map(|far| meshes.add(hat_mesh(hat, far))))
                .to_vec(),
            binds: poses.map_or_else(Handle::default, |poses| {
                let binds: Vec<Mat4> = hat_binds().into_iter().map(Mat4::from).collect();
                poses.add(SkinnedMeshInverseBindposes::from(binds))
            }),
        }
    }

    pub(super) fn mesh(&self, form: HeadForm) -> Handle<Mesh> {
        let k = form.portrait * FORMS + usize::from(form.covered) * 3 + form.detail as usize;
        self.heads[k].clone()
    }

    pub(super) fn hat(&self, hat: Hat, far: bool) -> &Handle<Mesh> {
        &self.hats[hat as usize][usize::from(far)]
    }

    /// What lies on the shoulders stays there when the head turns.
    pub(super) fn drape(
        &self,
        hat: Hat,
        head: Entity,
        torso: Entity,
    ) -> Option<impl Bundle + use<>> {
        (hat == Hat::Wrapped).then(|| {
            (
                SkinnedMesh {
                    inverse_bindposes: self.binds.clone(),
                    joints: vec![head, torso],
                },
                // Bevy would turn a measured box with the head, away from the end on the back.
                Aabb {
                    center: Vec3::new(0.0, -0.18, 0.01).into(),
                    half_extents: Vec3::new(0.28, 0.32, 0.30).into(),
                },
                NoAutoAabb,
            )
        })
    }
}

/// Where the finest form of a hat stands in the world, and how much of it is on the shoulders.
#[cfg(test)]
pub(super) fn worn(world: &World, hat: Entity) -> Vec<(f32, Vec3)> {
    let kind = *world.get::<Hat>(hat).unwrap();
    let at = |entity| world.get::<GlobalTransform>(entity).unwrap().affine();
    let [head, chest] = match world.get::<SkinnedMesh>(hat) {
        Some(skin) => {
            let [head, chest] = hat_binds();
            [at(skin.joints[0]) * head, at(skin.joints[1]) * chest]
        }
        None => [at(hat); 2],
    };
    shape(hat_block(kind, false))
        .0
        .chunks_exact(STRIDE)
        .zip(on_shoulders(kind, false))
        .map(|(v, share)| {
            let v = place(v, true);
            let p = head.transform_point3(v) * (1.0 - share) + chest.transform_point3(v) * share;
            (share, p)
        })
        .collect()
}

#[cfg(test)]
mod tests;
