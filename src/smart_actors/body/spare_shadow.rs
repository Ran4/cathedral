//! Two-handed cradle on the real rig. All targets are in torso space, so
//! stride, breathing, build and stature affect the arms and child together.
//! No head transform is read or written by this layer.
use super::*;
use crate::smart_actors::SmartActorSet;
use cathedral_sim::round::spare_shadow::mother_index;

mod cloth;
#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        cradle
            .after_ignore_deferred(super::animate_body_pose)
            .in_set(SmartActorSet::Present),
    );
}

/// The general portrait lottery assigns three male faces (two identical)
/// to these four women. Use distinct adult portraits from the same atlas
/// throughout the week, including on an appearance refresh.
pub(super) fn portrait(id: &ActorId, appearance: &AppearanceSnapshot) -> usize {
    mother_index(&id.0).map_or_else(
        || face_index(appearance.palette_seed),
        |i| [9, 17, 15, 4][i],
    )
}

/// The non-colliding marble inlays in scene.rs sit above the walk plane.
pub(in crate::smart_actors) fn runner_top(p: Vec3) -> f32 {
    if p.x.abs() > 3.8 || !(29.0..=77.5).contains(&p.z) {
        return 0.0;
    }
    let from_diamond = (p.z.rem_euclid(16.0) - 8.0).abs();
    if p.x.abs() + from_diamond < 2.1 * std::f32::consts::SQRT_2 {
        0.078
    } else {
        0.05
    }
}

pub(super) struct ChapelAssets {
    swaddle: Handle<Mesh>,
    wimple: Handle<Mesh>,
    stole: Handle<Mesh>,
    sleeve: Handle<Mesh>,
    forearm: Handle<Mesh>,
    palms: [Handle<Mesh>; 2],
    linen: Handle<StandardMaterial>,
}

impl ChapelAssets {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            swaddle: meshes.add(cloth::swaddle()),
            wimple: meshes.add(cloth::wimple()),
            stole: meshes.add(cloth::stole()),
            sleeve: meshes.add(cloth::sleeve()),
            forearm: meshes.add(cloth::forearm()),
            palms: [-1.0, 1.0].map(|side| meshes.add(cloth::palm(side))),
            linen: materials.add(StandardMaterial {
                perceptual_roughness: 0.91,
                reflectance: 0.22,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
        }
    }
}

#[derive(Component)]
pub(in crate::smart_actors) struct Cradle {
    child: Entity,
    palms: [Entity; 2],
    work_skirt: Entity,
    gown: Entity,
    wimple: Entity,
    stole: Option<Entity>,
    worn: bool,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn dress(
    commands: &mut Commands,
    assets: &BodyAssets,
    root: Entity,
    rig: &BodyRig,
    fade: &VisibilityRange,
    appearance: &AppearanceSnapshot,
    work_skirt: Entity,
    palms: [Entity; 2],
) {
    let kit = &assets.chapel;
    for garment in std::iter::once(work_skirt).chain(rig.headgear) {
        commands.entity(garment).insert(Visibility::Inherited);
    }
    let mut part = |name: &'static str,
                    mesh: &Handle<Mesh>,
                    material: &Handle<StandardMaterial>,
                    at,
                    parent| {
        commands
            .spawn((
                Name::new(name),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                at,
                Visibility::Hidden,
                fade.clone(),
                ChildOf(parent),
            ))
            .id()
    };
    let child = part(
        "Swaddled child",
        &kit.swaddle,
        &kit.linen,
        bundle(0.0),
        rig.torso,
    );
    let gown = part(
        "Bellday gown",
        &assets.skirt_meshes[0],
        &assets.outfit_material(appearance),
        Transform::from_xyz(0.0, -0.05, 0.0).with_scale(Vec3::new(1.02, 1.36, 1.14)),
        rig.pelvis,
    );
    let wimple = part(
        "Linen wimple",
        &kit.wimple,
        &assets.coif_material,
        Transform::from_xyz(0.0, HEAD_CENTER_ABOVE_NECK, 0.0),
        rig.head,
    );
    let stole = (appearance.outfit == OutfitClass::Cleric).then(|| {
        part(
            "Wick-priest's stole",
            &kit.stole,
            &kit.linen,
            Transform::IDENTITY,
            rig.torso,
        )
    });
    commands.entity(root).insert(Cradle {
        child,
        palms,
        work_skirt,
        gown,
        wimple,
        stole,
        worn: false,
    });
}

/// Head at local +Y. Start almost horizontal in the crook of the left
/// arm, face up. Clear the chest first, then turn upright towards the glass.
fn bundle(u: f32) -> Transform {
    let cradle = 1.0 - u;
    Transform::from_xyz(
        -0.018 * cradle,
        0.217 + 0.425 * u,
        -0.257 - 0.227 * u - 0.045 * (u * std::f32::consts::PI).sin(),
    )
    .with_rotation(
        Quat::from_rotation_z(1.19 * cradle)
            * Quat::from_rotation_y(-1.10 * cradle)
            * Quat::from_rotation_x(0.11 + 0.21 * u),
    )
}

const PALM_CENTRE: Vec3 = Vec3::new(0.0, -0.064, 0.0);

/// Resolve a real wrist, not just an elbow pointed roughly at the baby.
/// The palms roll from under the cloth to either side. The upper hand
/// keeps supporting the neck while the lower one slides up from the feet.
fn supporting_arm(child: Transform, u: f32, side: f32) -> [Quat; 3] {
    let (out, under) = (u * std::f32::consts::FRAC_PI_2).sin_cos();
    let normal = child.rotation * Vec3::new(side * out, 0.0, under);
    let along = -side * (0.127 - 0.079 * u);
    let centre = child.transform_point(Vec3::new(side * out * 0.122, along, under * 0.098));
    // Fingers curl round the far side. In the palm mesh local -Y points
    // towards the fingertips and the thumb sits on the outside edge.
    // At mid-lift the lower hand passes behind the bundle, with its
    // normal almost parallel to the mother's line of sight. Use the
    // cloth's tangent frame so the wrist never flips over at that point.
    let tangent = Vec3::new(under, 0.0, -side * out);
    let fingers = if side < 0.0 {
        -tangent
    } else {
        let (s, c) = (u * std::f32::consts::PI).sin_cos();
        Vec3::Y * s - tangent * c
    };
    let x = normal.cross(child.rotation * fingers);
    let hand = Quat::from_mat3(&Mat3::from_cols(x, normal.cross(x), normal));
    let wrist = centre - hand * PALM_CENTRE;
    let shoulder = Vec3::new(side * SHOULDER_X, SHOULDER_Y, 0.0);
    let reach = wrist - shoulder;
    let length = reach.length();
    let axis = reach / length;
    let pole = Vec3::new(side * 0.75, -1.0, 0.1);
    let bend = (pole - axis * pole.dot(axis)).normalize();
    let a = UPPER_ARM_LENGTH;
    let b = FOREARM_LENGTH;
    let foot = (a * a - b * b + length * length) / (2.0 * length);
    let elbow = shoulder + axis * foot + bend * (a * a - foot * foot).max(0.0).sqrt();
    let upper = Quat::from_rotation_arc(Vec3::NEG_Y, (elbow - shoulder).normalize());
    let fore = Quat::from_rotation_arc(Vec3::NEG_Y, (wrist - elbow).normalize());
    [upper, upper.inverse() * fore, fore.inverse() * hand]
}

fn cradle(
    time: Res<Time>,
    inbox: Res<MovementInbox>,
    assets: Res<BodyAssets>,
    mut women: Query<(&ActorId, &BodyRig, &mut Cradle, &mut BodyPoseState), With<ActorView>>,
    mut parts: Query<&mut Transform, Without<ActorView>>,
    mut visible: Query<&mut Visibility>,
    mut meshes: Query<&mut Mesh3d>,
) {
    for (id, rig, mut kit, mut pose) in &mut women {
        let lift = inbox.0.get(id).and_then(|sample| sample.swaddle_lift);
        let arms = [
            (-1.0, rig.left_upper_arm, rig.left_forearm),
            (1.0, rig.right_upper_arm, rig.right_forearm),
        ];
        if kit.worn != lift.is_some() {
            kit.worn = lift.is_some();
            // Keep the rig, skin tones, sleeve materials and prop anchors.
            // Only these four women change meshes, once at each transition.
            let chapel = &assets.chapel;
            let hands = [&assets.left_hand_mesh, &assets.right_hand_mesh];
            for (i, (_, upper, fore)) in arms.into_iter().enumerate() {
                for (entity, carrying, ordinary) in [
                    (upper, &chapel.sleeve, &assets.upper_arm_mesh),
                    (fore, &chapel.forearm, &assets.forearm_mesh),
                    (kit.palms[i], &chapel.palms[i], hands[i]),
                ] {
                    if let Ok(mut mesh) = meshes.get_mut(entity) {
                        mesh.0
                            .clone_from(if kit.worn { carrying } else { ordinary });
                    }
                }
            }
            for entity in [kit.child, kit.gown, kit.wimple]
                .into_iter()
                .chain(kit.stole)
            {
                if let Ok(mut vis) = visible.get_mut(entity) {
                    *vis = if kit.worn {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            }
            for garment in std::iter::once(kit.work_skirt).chain(rig.headgear) {
                if let Ok(mut vis) = visible.get_mut(garment) {
                    *vis = if kit.worn {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                }
            }
            if !kit.worn {
                // A distant puppet otherwise stays in the last written
                // pose until it comes back into the animated tiers.
                pose.at_rest = false;
                for palm in kit.palms {
                    if let Ok(mut part) = parts.get_mut(palm) {
                        part.rotation = Quat::IDENTITY;
                    }
                }
            }
        }
        let Some(mut u) = lift else { continue };
        // A sale or a deliberate offer can borrow the right hand. Tuck
        // the child back against the chest until that reach has ended.
        let offering = pose.right_arm_target(time.elapsed_secs_f64()).is_some();
        if offering {
            u = 0.0;
        }
        let child = bundle(u);
        if let Ok(mut transform) = parts.get_mut(kit.child) {
            transform.set_if_neq(child);
        }
        for (i, (side, upper, fore)) in arms.into_iter().enumerate() {
            if offering && i == 1 {
                if let Ok(mut part) = parts.get_mut(kit.palms[i]) {
                    part.rotation = Quat::IDENTITY;
                }
                continue;
            }
            let rotations = supporting_arm(child, u, side);
            for (entity, rotation) in [upper, fore, kit.palms[i]].into_iter().zip(rotations) {
                if let Ok(mut part) = parts.get_mut(entity)
                    && part.rotation != rotation
                {
                    part.rotation = rotation;
                }
            }
        }
    }
}
