//! Three shared shapes on the existing skin entities. A single index
//! clears the brim. In the closed pair it meets the pad of the thumb.

use super::*;

/// Where the forefinger of a scratching right hand ends.
pub(super) const TIP: Vec3 = Vec3::new(0.026, -0.156, -0.020);

/// The middle of a thumbnail, where a pinching hand is widest. The tests measure
/// both points on the models.
pub(super) fn nail(side: f32) -> Vec3 {
    vec3(side * 0.0523, -0.0921, -0.0227)
}

pub(in crate::smart_actors::body) struct Hands {
    raised: Handle<Mesh>,
    left: Handle<Mesh>,
    right: Handle<Mesh>,
}

impl Hands {
    /// The left one and the right one, with something small between thumb and forefinger.
    pub(in crate::smart_actors::body) fn pinching(&self) -> [&Handle<Mesh>; 2] {
        [&self.left, &self.right]
    }

    pub(in crate::smart_actors::body) fn new(meshes: &mut Assets<Mesh>) -> Self {
        let mut hand = |doing, side| meshes.add(figures::busy_hand(doing, side));
        Self {
            raised: hand(figures::Doing::Scratching, BodySide::Right),
            left: hand(figures::Doing::Pinching, BodySide::Left),
            right: hand(figures::Doing::Pinching, BodySide::Right),
        }
    }
}

pub(super) enum Shape {
    Loose,
    Raised,
    Pinching,
}

pub(super) fn dress(palms: &mut needle::Palms, rig: &BodyRig, shape: Shape) {
    let a = &palms.assets;
    let [left, right] = match shape {
        Shape::Loose => [&a.left_hand_mesh, &a.right_hand_mesh],
        Shape::Raised => [&a.left_hand_mesh, &a.itching.raised],
        Shape::Pinching => [&a.itching.left, &a.itching.right],
    };
    for (entity, model) in [(rig.left_palm, left), (rig.right_palm, right)] {
        if let Ok(mut mesh) = palms.meshes.get_mut(entity)
            && mesh.0 != *model
        {
            mesh.0.clone_from(model);
        }
    }
}
