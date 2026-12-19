//! Three shared shapes on the existing skin entities. A single index
//! clears the brim. In the closed pair it meets the pad of the thumb.

use super::*;

pub(super) const TIP: Vec3 = Vec3::new(0.026, -0.156, -0.020);

pub(super) fn nail(side: f32) -> Vec3 {
    vec3(side * 0.056, -0.117, 0.)
}

pub(in crate::smart_actors::body) struct Hands {
    raised: Handle<Mesh>,
    left: Handle<Mesh>,
    right: Handle<Mesh>,
}

impl Hands {
    pub(in crate::smart_actors::body) fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            raised: meshes.add(hand(1., false)),
            left: meshes.add(hand(-1., true)),
            right: meshes.add(hand(1., true)),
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

fn hand(side: f32, pinch: bool) -> Mesh {
    let skin = |rings: &[Ring]| loft(rings, LIMB_SECTORS, Caps::BOTH, CLOTH_TILE_M);
    let palm = skin(&[
        Ring::new(-0.094, 0.030, 0.014).boxy(2.6),
        Ring::new(-0.076, 0.040, 0.021).boxy(3.2),
        Ring::new(-0.030, 0.036, 0.025).boxy(3.0),
        Ring::new(0.006, 0.029, 0.025).boxy(2.6),
        Ring::new(0.018, 0.001, 0.001),
    ]);
    let finger = |x: f32, length: f32| {
        skin(&[
            Ring::new(-length, 0.005, 0.006).at(0., -0.026),
            Ring::new(-length + 0.006, 0.008, 0.009).at(0., -0.021),
            Ring::new(-0.100, 0.010, 0.012),
            Ring::new(-0.076, 0.010, 0.014),
        ])
        .translated_by(Vec3::X * (side * x))
    };
    let tip = if pinch {
        vec3(0.034, -0.132, -0.004)
    } else {
        TIP
    };
    let index = skin(&[
        Ring::new(tip.y, 0.003, 0.003).at(side * tip.x, tip.z),
        Ring::new(tip.y + 0.007, 0.008, 0.009).at(side * tip.x, tip.z + 0.004),
        Ring::new(-0.111, 0.010, 0.011).at(side * 0.027, 0.004),
        Ring::new(-0.076, 0.011, 0.013).at(side * 0.026, 0.003),
    ]);
    let thumb = skin(
        &[
            Ring::new(-0.130, 0.004, 0.004).at(0.041, 0.),
            Ring::new(-0.121, 0.012, 0.012).at(0.042, 0.),
            Ring::new(-0.108, 0.013, 0.012).at(0.041, -0.002),
            Ring::new(-0.075, 0.014, 0.014).at(0.038, -0.014),
            Ring::new(-0.040, 0.017, 0.017).at(0.026, -0.008),
        ]
        .map(|r| r.at(side * r.offset_x, r.offset_z)),
    );
    let thumb = if pinch {
        thumb
    } else {
        thumb
            .rotated_by(Quat::from_rotation_x(0.32))
            .translated_by(vec3(-0.014, 0.023, 0.009))
    };
    let mut mesh = merge_meshes([
        palm,
        index,
        finger(0.007, 0.128),
        finger(-0.012, 0.123),
        finger(-0.030, 0.114),
        thumb,
    ]);
    if pinch {
        // A small lighter plate on the outside of each thumb. Keep the
        // person's skin material, including through a portrait refresh.
        let plate = Sphere::new(1.)
            .mesh()
            .uv(12, 8)
            .scaled_by(vec3(0.003, 0.010, 0.009))
            .translated_by(nail(side) - Vec3::X * (side * 0.003));
        let mut tints = vec![[1_f32; 4]; mesh.count_vertices()];
        tints.resize(tints.len() + plate.count_vertices(), [1.50, 1.38, 1.27, 1.]);
        mesh = merge_meshes([mesh, plate]).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, tints);
    }
    mesh
}
