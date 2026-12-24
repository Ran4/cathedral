//! The heads and hats of the town (`features/figurerna.md` F1).
//!
//! `scripts/figures/build_heads.py` models one head after each painted sitter, in Blender, and
//! packs every shape into `assets/figures/heads.bin`: bare and under a hat, near, middling and
//! far. Hair and beard are part of the head, so a person needs no entity for them. All under one
//! hat share the skull above the brow, which is how four hats fit everybody.

use super::*;

static PACK: &[u8] = include_bytes!("../../../assets/figures/heads.bin");
const MAGIC: &[u8] = b"HEADS\x01\0\0";
/// Bare and covered, times the three details.
const FORMS: usize = 6;
const HATS: usize = 4;
const MARKS: usize = 5;

/// The near form shows its lids and lips out to here, the middling one its nose and ears.
const NEAR_M: f32 = 10.0;
const MID_M: f32 = 32.0;
/// A form holds on this much further than it came, so that nobody flickers on the line.
const SLACK: f32 = 1.12;
/// Each frame looks at one head in this many. Nobody walks a detail's width in six frames.
const SHARE: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::smart_actors) enum Detail {
    Near,
    Mid,
    Far,
}

impl Detail {
    fn at(self, distance: f32) -> Self {
        let edge = |metres: f32, inside: bool| metres * if inside { SLACK } else { 1.0 };
        if distance < edge(NEAR_M, self == Self::Near) {
            Self::Near
        } else if distance < edge(MID_M, self != Self::Far) {
            Self::Mid
        } else {
            Self::Far
        }
    }
}

/// Which of the shapes a head shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::smart_actors) struct HeadForm {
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

/// Where a bare head ends, in metres from the joint of the neck: hands and walls have to know.
#[derive(Debug, Clone, Copy)]
pub(super) struct Landmarks {
    /// Over the hair.
    pub(super) crown: f32,
    /// Behind it, the knot of a woman's hair included.
    pub(super) back: f32,
}

fn word(at: usize) -> usize {
    u32::from_le_bytes(PACK[at..at + 4].try_into().unwrap()) as usize
}

pub(super) fn landmarks(portrait: usize) -> Landmarks {
    assert!(portrait < FACE_COUNT);
    let at = MAGIC.len() + 8 + portrait * MARKS * 4;
    let metres = |k: usize| f32::from_le_bytes(PACK[at + 4 * k..at + 4 * k + 4].try_into().unwrap());
    Landmarks {
        crown: metres(0),
        back: metres(1),
    }
}

/// A shape out of the pack: counts, 18 bytes a vertex, then the triangles.
fn unpack(block: usize) -> Mesh {
    const STRIDE: usize = 18;
    let table = MAGIC.len() + 8 + FACE_COUNT * MARKS * 4;
    let at = word(table + 4 * block);
    let (vertices, indices, repeats) = (word(at), word(at + 4), word(at + 8) != 0);
    let points = &PACK[at + 12..][..vertices * STRIDE];
    let corners = &PACK[at + 12 + vertices * STRIDE..][..indices * 2];
    let short = |b: &[u8], k: usize| i16::from_le_bytes([b[k], b[k + 1]]);
    let part = |b: &[u8], k: usize| u16::from_le_bytes([b[k], b[k + 1]]);
    let mut positions = Vec::with_capacity(vertices);
    let mut normals = Vec::with_capacity(vertices);
    let mut uvs = Vec::with_capacity(vertices);
    // A hat's cloth repeats, a head's picture is used once.
    let tile = if repeats { 8192.0 } else { 65535.0 };
    for v in points.chunks_exact(STRIDE) {
        positions.push([0, 2, 4].map(|k| f32::from(short(v, k)) * 1e-5));
        let n = Vec3::from([6, 7, 8].map(|k| f32::from(v[k] as i8)));
        normals.push(n.normalize_or(Vec3::Y).to_array());
        // Byte 9 marks the eyeballs and 14 to 17 hold how lids and jaw move. Nothing reads them yet.
        uvs.push([10, 12].map(|k| f32::from(part(v, k)) / tile));
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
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

pub(super) struct Heads(Vec<Handle<Mesh>>);

impl Heads {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        assert_eq!(&PACK[..MAGIC.len()], MAGIC, "assets/figures/heads.bin: git lfs pull?");
        assert_eq!(word(MAGIC.len()), FACE_COUNT);
        assert_eq!(word(MAGIC.len() + 4), FACE_COUNT * FORMS + HATS);
        Self((0..FACE_COUNT * FORMS).map(|k| meshes.add(unpack(k))).collect())
    }

    pub(super) fn mesh(&self, form: HeadForm) -> Handle<Mesh> {
        let k = form.portrait * FORMS + usize::from(form.covered) * 3 + form.detail as usize;
        self.0[k].clone()
    }
}

/// Worn about the middle of the head, [`HEAD_CENTER_ABOVE_NECK`].
pub(super) fn hat(gear: Headgear) -> Mesh {
    unpack(
        FACE_COUNT * FORMS
            + match gear {
                Headgear::Hood => 0,
                Headgear::Coif => 1,
                Headgear::Brim => 2,
                Headgear::KettleHelm => 3,
                Headgear::None => unreachable!("a bare head wears nothing"),
            },
    )
}

/// Show each head as finely as its distance deserves.
pub(in crate::smart_actors) fn pick_head_detail(
    mut turn: Local<usize>,
    assets: Option<Res<BodyAssets>>,
    cameras: Query<&GlobalTransform, With<PlayerCamera>>,
    mut heads: Query<(&GlobalTransform, &mut HeadForm, &mut Mesh3d)>,
) {
    let (Some(assets), Ok(camera)) = (assets, cameras.single()) else {
        return;
    };
    let eye = camera.translation();
    *turn = (*turn + 1) % SHARE;
    for (at, mut form, mut mesh) in heads.iter_mut().skip(*turn).step_by(SHARE) {
        let detail = form.detail.at(eye.distance(at.translation()));
        if detail != form.detail {
            form.detail = detail;
            mesh.0 = assets.heads.mesh(*form);
        }
    }
}

#[cfg(test)]
mod tests;
