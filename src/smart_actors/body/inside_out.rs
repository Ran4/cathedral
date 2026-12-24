//! Which way the parts of a mesh are turned.
//!
//! The game draws only the front of a triangle. Blender shows both sides, so a sleeve that is
//! inside out looks right in every preview, and in the game one sees straight into it.

use super::*;

/// The triangles of a mesh, sorted into the parts that hang together.
pub(in crate::smart_actors) fn parts(
    count: usize,
    corners: impl IntoIterator<Item = usize>,
) -> Vec<Vec<[usize; 3]>> {
    fn root(leads: &mut [usize], mut k: usize) -> usize {
        while leads[k] != k {
            leads[k] = leads[leads[k]];
            k = leads[k];
        }
        k
    }
    let corners: Vec<_> = corners.into_iter().collect();
    let triangles = corners.chunks_exact(3).map(|t| [t[0], t[1], t[2]]);
    let mut leads: Vec<_> = (0..count).collect();
    for [a, b, c] in triangles.clone() {
        let a = root(&mut leads, a);
        for k in [b, c] {
            let k = root(&mut leads, k);
            leads[k] = a;
        }
    }
    let mut parts: HashMap<usize, Vec<_>> = HashMap::new();
    for t in triangles {
        parts.entry(root(&mut leads, t[0])).or_default().push(t);
    }
    parts.into_values().collect()
}

/// The points of a mesh, and its parts.
pub(in crate::smart_actors) fn parts_of(mesh: &Mesh) -> (Vec<Vec3>, Vec<Vec<[usize; 3]>>) {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("a mesh without points")
    };
    let at: Vec<_> = at.iter().copied().map(Vec3::from).collect();
    let parts = parts(at.len(), mesh.indices().expect("corners").iter());
    (at, parts)
}

/// Whether a part shows its front to its own middle. The volume it holds is then below zero, an
/// open one shut from every edge to the middle.
pub(in crate::smart_actors) fn faces_in(at: &[Vec3], part: &[[usize; 3]]) -> bool {
    let middle = part.iter().flatten().map(|&k| at[k]).sum::<Vec3>() / (3 * part.len()) as f32;
    let (mut volume, mut area) = (0.0_f32, 0.0_f32);
    for t in part {
        let [a, b, c] = t.map(|k| at[k] - middle);
        volume += a.dot(b.cross(c)) / 6.0;
        area += (b - a).cross(c - a).length() / 2.0;
    }
    // Beside its size, for a scrap that is all but flat faces neither way.
    volume < -0.005 * area * area.sqrt()
}

#[test]
fn a_solid_faces_out_until_its_corners_are_swapped() {
    // Two of them apart, the second with every triangle turned.
    let solid = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::ZERO];
    let at: Vec<Vec3> = [1.0, 2.0]
        .into_iter()
        .flat_map(|k| solid.map(|p| p * 0.1 + Vec3::splat(k)))
        .collect();
    let corners: [usize; 12] = [0, 1, 2, 3, 2, 1, 3, 0, 2, 3, 1, 0];
    let turned = corners.into_iter().rev().map(|k| k + 4);
    let found = parts(at.len(), corners.into_iter().chain(turned));
    assert_eq!(found.len(), 2);
    for part in &found {
        assert_eq!(faces_in(&at, part), part[0][0] >= 4);
    }
}
