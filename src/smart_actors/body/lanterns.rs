//! Horn lanterns for the walk home. Only the right arm's stance changes.
//! The grip, swing and height come from the same joints as the real goods.

use super::{
    ARM_HANG_TILT_RAD, ActorView, BodyPoseState, BodyRig, ELBOW_BEND_RAD, GROUND_Y,
    PoseDeltas, PoseTier, TIER_B_DISTANCE_M, Wheelman, crowd_fade, merge_meshes,
};
use crate::{
    city::hungry_ox,
    controller::PlayerCamera,
    ground::{Ground, Land},
    smart_actors::{SmartActorSet, WorldClockState, hands::PROP_IN_HAND_Y},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

#[cfg(test)]
mod tests;

const MAX_LIGHTS: usize = 6;
const WICK: Vec3 = Vec3::new(0.0, -0.232, 0.0);
const OUTWARD: f32 = 0.37;

pub(in crate::smart_actors) fn install(app: &mut App) {
    // The puppet, any new offer and its lantern all write local transforms
    // after propagation. They will reach the renderer together next frame.
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        (sync, ox_lamp)
            .after_ignore_deferred(super::animate_body_pose)
            .in_set(SmartActorSet::Present),
    );
    #[cfg(debug_assertions)]
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_LANTERNS",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
        .iter()
        .all(|key| std::env::var(key).as_deref() == Ok("1"))
    {
        app.add_systems(
            PostUpdate,
            capture
                .after(TransformSystems::Propagate)
                .before(SmartActorSet::DrainBridge),
        );
    }
}

// Private drives only. Record the propagated pose at the screenshot request,
// before the next actor sample. Only the six actual light sources need poses.
#[cfg(debug_assertions)]
fn capture(
    shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
    time: Res<Time<Virtual>>,
    walkers: Query<(&super::ActorId, &GlobalTransform, &Lantern)>,
    parts: Query<&GlobalTransform>,
    lights: Query<(), With<PointLight>>,
) {
    if shots.is_empty() {
        return;
    }
    let total = walkers.iter().count();
    for (id, body, lamp) in &walkers {
        if !lights.contains(lamp.spill) {
            continue;
        }
        let at = body.translation();
        let wick = parts.get(lamp.frame).unwrap().transform_point(WICK);
        debug!(target: "walker_lanterns", seconds = time.elapsed_secs_f64(), actor = id.0.as_str(),
            total = total, x = at.x, z = at.z, height = wick.y - at.y - GROUND_Y,
            swing = body.affine().inverse().transform_point3(wick).z, "Walking lantern");
    }
}

pub(super) fn after_dark(clock: Option<&WorldClockState>) -> bool {
    clock.is_some_and(|c| c.present && c.brightness <= 0.22)
}

pub(super) fn can_carry(state: &BodyPoseState) -> bool {
    // The blend handles stale samples. A reported stop wins immediately,
    // including the instant Noll steps off a still-turning wheel.
    state.tier != PoseTier::C
        && !state.uses_stick()
        && state.walk_blend > 0.05
        && state
            .history
            .is_some_and(|g| g.speed > super::SETTLED_SPEED_MPS as f32)
        && state.right_hand_free()
        && state.talk_blend <= 0.001
}

/// In the room of the Ox there is light enough, and the tables are close.
pub(super) fn is_dark_at(land: &Ground, at: Vec3) -> bool {
    !hungry_ox::within(land.level(at))
}

pub(super) fn clear_hem(pose: &mut PoseDeltas) {
    // Keep the normal fore-and-aft swing. Open the arm a little further
    // when the torso tips inwards on a turn or a drunken step.
    let (roll, ..) = pose.torso.rotation.to_euler(EulerRot::ZXY);
    pose.right_upper_arm.rotation =
        Quat::from_rotation_z(OUTWARD - 0.55 * roll) * pose.right_upper_arm.rotation;
}

fn grip() -> Transform {
    // The ring pivots at the fingers. Cancel the resting bend and most
    // of the outward tilt, leaving the base just clear of a long robe.
    Transform::from_xyz(0.0, PROP_IN_HAND_Y, 0.0).with_rotation(
        Quat::from_rotation_x(-ELBOW_BEND_RAD)
            * Quat::from_rotation_z(0.16 - OUTWARD - ARM_HANG_TILT_RAD),
    )
}

#[derive(Resource)]
struct LanternAssets {
    frame: Handle<Mesh>,
    iron: Handle<StandardMaterial>,
    panes: Handle<Mesh>,
    horn: Handle<StandardMaterial>,
    quad: Handle<Mesh>,
    glow: Handle<StandardMaterial>,
}

fn frame() -> Mesh {
    let mut parts = vec![
        Torus::new(0.035, 0.045)
            .mesh()
            .major_resolution(16)
            .minor_resolution(6)
            .build()
            .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
            .translated_by(-Vec3::Y * 0.040),
        Mesh::from(Cuboid::new(0.024, 0.025, 0.024)).translated_by(-Vec3::Y * 0.085),
        Cone::new(0.116, 0.064)
            .mesh()
            .resolution(4)
            .build()
            .rotated_by(Quat::from_rotation_y(FRAC_PI_4))
            .translated_by(-Vec3::Y * 0.112),
        Mesh::from(Cuboid::new(0.162, 0.012, 0.162)).translated_by(-Vec3::Y * 0.144),
        Mesh::from(Cuboid::new(0.149, 0.022, 0.149)).translated_by(-Vec3::Y * 0.326),
    ];
    for x in [-0.061, 0.061] {
        for z in [-0.061, 0.061] {
            parts.push(
                Mesh::from(Cuboid::new(0.015, 0.174, 0.015))
                    .translated_by(WICK + Vec3::new(x, 0.0, z)),
            );
        }
    }
    merge_meshes(parts)
}

fn light_map(pixel: impl Fn(Vec2) -> [u8; 4]) -> Image {
    const SIZE: u32 = 32;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = Vec2::new(x as f32, y as f32) * (2.0 / (SIZE - 1) as f32) - Vec2::ONE;
            pixels.extend_from_slice(&pixel(p));
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // Diffuse the candle behind horn. A bright core and amber edges read
    // from all four sides, including beyond the point-light budget.
    let horn = light_map(|p| {
        let core = (1.0 - (p * Vec2::new(2.8, 1.4)).length()).max(0.0);
        let edge = (1.0 - p.length_squared() * 0.5).max(0.0);
        [
            255,
            (132.0 + 80.0 * edge + 43.0 * core) as u8,
            (40.0 + 65.0 * edge + 115.0 * core) as u8,
            255,
        ]
    });
    let glow = light_map(|p| {
        let r2 = p.length_squared();
        let alpha = (1.0 - r2).max(0.0).powi(3) / (1.0 + 2.2 * r2);
        [255, 255, 255, (255.0 * alpha) as u8]
    });
    commands.insert_resource(LanternAssets {
        frame: meshes.add(frame()),
        iron: materials.add(StandardMaterial {
            base_color: Color::srgb(0.23, 0.145, 0.074),
            metallic: 0.58,
            perceptual_roughness: 0.68,
            ..default()
        }),
        panes: meshes.add(Cuboid::new(0.120, 0.172, 0.120)),
        horn: materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.30, 0.10),
            emissive: LinearRgba::rgb(3.2, 1.85, 0.68),
            emissive_texture: Some(images.add(horn)),
            ..default()
        }),
        quad: meshes.add(Plane3d::default().mesh().size(2.6, 2.6)),
        glow: materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.30, 0.14, 0.029),
            base_color_texture: Some(images.add(glow)),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            ..default()
        }),
    });
}

fn fade() -> VisibilityRange {
    // Finish fading by the distance where puppets stop stepping.
    VisibilityRange {
        end_margin: (TIER_B_DISTANCE_M - 20.0)..TIER_B_DISTANCE_M,
        ..crowd_fade()
    }
}

fn point(stature: f32) -> PointLight {
    // Fixed daylight exposure (EV100 12.8). Keep the pool small and the
    // illuminance at a child's feet the same as at an adult's.
    PointLight {
        color: Color::srgb(1.0, 0.735, 0.31),
        intensity: 125_000.0 * stature * stature,
        range: 2.3 * stature,
        radius: 0.07 * stature,
        shadow_maps_enabled: false,
        contact_shadows_enabled: false,
        ..default()
    }
}

/// The light of a lantern that somebody carries.
#[derive(Component)]
pub(crate) struct Pool;

/// Project the wick through the current, unpropagated pose into root
/// space. The root already includes the Cut's kerb lift and turns only in
/// yaw. Its child lies along the street, level where that is, even on the
/// return swing.
fn pool_pose(
    rig: &BodyRig,
    stature: f32,
    root: &Transform,
    land: &Ground,
    parts: &Query<&Transform, Without<Pool>>,
) -> Transform {
    let mut at = grip().transform_point(WICK);
    for joint in [
        rig.right_hand,
        rig.right_forearm,
        rig.right_upper_arm,
        rig.torso,
        rig.pelvis,
    ] {
        at = parts.get(joint).unwrap().transform_point(at);
    }
    // Half the way out to the edge of the light.
    let [across, along] = [Vec3::X, Vec3::Z].map(|way| {
        let ahead = (root.rotation * way).xz();
        land.rise(root.translation.xz(), ahead, 0.65)
    });
    let y = GROUND_Y + 0.044 + across * at.x + along * at.z;
    let up = Vec3::new(-across, 1.0, -along).normalize();
    Transform::from_translation(at.with_y(y))
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, up))
        .with_scale(Vec3::splat(stature))
}

#[derive(Component)]
#[component(storage = "SparseSet")]
struct Lantern {
    frame: Entity,
    spill: Entity,
    near: bool,
}

fn hang(commands: &mut Commands, assets: &LanternAssets, mount: impl Bundle) -> Entity {
    let frame = commands
        .spawn((
            Name::new("Horn lantern"),
            Mesh3d(assets.frame.clone()),
            MeshMaterial3d(assets.iron.clone()),
            NotShadowCaster,
            fade(),
            mount,
        ))
        .id();
    commands.spawn((
        Mesh3d(assets.panes.clone()),
        MeshMaterial3d(assets.horn.clone()),
        NotShadowCaster,
        fade(),
        Transform::from_translation(WICK),
        ChildOf(frame),
    ));
    frame
}

/// When the regulars take their pots outside, a horn lamp hangs from
/// the lower edge of the projecting sign. The lane gets almost no sky.
fn ox_lamp(
    mut commands: Commands,
    assets: Res<LanternAssets>,
    guests: Option<Res<super::super::hands::OxDrinkers>>,
    land: Land,
    mut lamp: Local<Option<Entity>>,
) {
    use cathedral_sim::round::hungry_ox::{DOOR, OUTWARD_YAW};
    let Some(guests) = guests.filter(|g| g.is_changed()) else {
        return;
    };
    if !guests.0.contains(&true) {
        if let Some(frame) = lamp.take() {
            commands.entity(frame).try_despawn();
        }
    } else if lamp.is_none() {
        let rotation = Quat::from_rotation_y(OUTWARD_YAW as f32);
        let door = land.over(DOOR.as_vec3().with_y(2.42));
        let hook = door + rotation * Vec3::NEG_Z * 1.32;
        let frame = hang(
            &mut commands,
            &assets,
            Transform::from_translation(hook).with_rotation(rotation),
        );
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.79, 0.49),
                intensity: 575_000.0,
                range: 3.8,
                radius: 0.14,
                ..point(1.0)
            },
            Transform::from_translation(WICK),
            ChildOf(frame),
        ));
        *lamp = Some(frame);
    }
}

/// The private picture host has no cast. Hang the same lanterns where a hand
/// would hold them, and light the one that the regulars at the Ox drink under.
#[cfg(test)]
pub(crate) fn hang_for_pictures(app: &mut App, grips: Vec<Vec3>) {
    app.insert_resource(super::super::hands::OxDrinkers([true; 2]))
        .add_systems(
            Startup,
            (
                setup,
                move |mut commands: Commands, assets: Res<LanternAssets>| {
                    for &grip in &grips {
                        let frame = hang(&mut commands, &assets, Transform::from_translation(grip));
                        commands.spawn((
                            point(1.0),
                            Transform::from_translation(WICK),
                            ChildOf(frame),
                        ));
                    }
                },
            )
                .chain(),
        )
        .add_systems(PostUpdate, ox_lamp);
}

#[allow(clippy::too_many_arguments)]
fn sync(
    mut commands: Commands,
    assets: Res<LanternAssets>,
    clock: Res<WorldClockState>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    bodies: Query<
        (
            Entity,
            &BodyRig,
            &BodyPoseState,
            Option<&Wheelman>,
            &Visibility,
        ),
        With<ActorView>,
    >,
    carried: Query<&Lantern>,
    parts: Query<&Transform, Without<Pool>>,
    mut pools: Query<&mut Transform, With<Pool>>,
    land: Land,
) {
    let eye = camera.single().ok().filter(|_| after_dark(Some(&clock)));
    if eye.is_none() && carried.is_empty() {
        return;
    }
    let mut walkers = Vec::new();
    for (owner, rig, state, worker, visible) in &bodies {
        let old = carried.get(owner).ok();
        if let Some(eye) = eye
            && *visible != Visibility::Hidden
            && worker.is_none_or(|man| man.tread.is_none())
            && can_carry(state)
            && is_dark_at(&land, parts.get(owner).unwrap().translation)
        {
            let distance = eye
                .translation()
                .distance_squared(parts.get(owner).unwrap().translation);
            walkers.push((distance, owner, rig, state.rest.pelvis.scale.y, old));
        } else if let Some(lantern) = old {
            commands.entity(lantern.frame).despawn();
            if !lantern.near {
                commands.entity(lantern.spill).despawn();
            }
            commands.entity(owner).remove::<Lantern>();
        }
    }
    if walkers.len() > MAX_LIGHTS {
        walkers.select_nth_unstable_by(MAX_LIGHTS - 1, |a, b| {
            a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
        });
    }
    for (index, (distance, owner, rig, stature, old)) in walkers.into_iter().enumerate() {
        let near = index < MAX_LIGHTS;
        let pose = || {
            let root = parts.get(owner).unwrap();
            pool_pose(rig, stature, root, &land, &parts)
        };
        if let Some(lantern) = old
            && lantern.near == near
        {
            // Farther off it has faded out.
            let seen = distance <= TIER_B_DISTANCE_M * TIER_B_DISTANCE_M;
            if !near
                && seen
                && let Ok(mut pool) = pools.get_mut(lantern.spill)
            {
                pool.set_if_neq(pose());
            }
            continue;
        }
        // Changing rank replaces only the light. The hand keeps its lamp.
        let frame = if let Some(lantern) = old {
            commands.entity(lantern.spill).despawn();
            lantern.frame
        } else {
            hang(&mut commands, &assets, (grip(), ChildOf(rig.right_hand)))
        };
        let spill = if near {
            commands
                .spawn((
                    point(stature),
                    Transform::from_translation(WICK),
                    ChildOf(frame),
                ))
                .id()
        } else {
            commands
                .spawn((
                    Pool,
                    Mesh3d(assets.quad.clone()),
                    MeshMaterial3d(assets.glow.clone()),
                    NotShadowCaster,
                    fade(),
                    pose(),
                    ChildOf(owner),
                ))
                .id()
        };
        commands
            .entity(owner)
            .insert(Lantern { frame, spill, near });
    }
}
