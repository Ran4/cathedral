//! Idonea holds the bow with her left hand. The right draws the red
//! cloth over the food, without displacing an offer, a gesture or a grip.
use super::{BodyPoseState, BodyRig, BodySide, CarryGrip, ItemPropAssets, PROP_IN_HAND_Y, body};
use crate::smart_actors::{SmartActorSet, local_engine::LocalEngine};
use bevy::prelude::*;
use cathedral_sim::round::pie_basket::{Basket, Stage};

#[cfg(test)]
mod tests;

#[derive(Resource, Default, PartialEq)]
pub(in crate::smart_actors) struct Trade(pub(super) Option<Basket>);

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<Trade>()
        .add_systems(
            PostUpdate,
            follow_round
                .before_ignore_deferred(super::reconcile_hand_props)
                .in_set(SmartActorSet::ReconcileMirror),
        )
        .add_systems(
            PostUpdate,
            draw_cloth
                .after_ignore_deferred(body::animate_body_pose)
                .in_set(SmartActorSet::Present),
        );
    #[cfg(debug_assertions)]
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_PIES",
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
                .before_ignore_deferred(SmartActorSet::DrainBridge),
        );
    }
}

fn follow_round(engine: NonSend<LocalEngine>, mut trade: ResMut<Trade>) {
    trade.set_if_neq(Trade(
        engine.round().and_then(|r| r.pie_basket(engine.world()?)),
    ));
}

#[derive(Component)]
pub(in crate::smart_actors) struct Kit {
    willow: Entity,
    pastry: Entity,
    cloth: Entity,
    draw: f32,
}

impl Kit {
    pub(super) fn put_away(&self, commands: &mut Commands, root: Entity) {
        commands.entity(self.willow).try_despawn();
        commands.entity(root).remove::<Self>();
    }
}

pub(super) fn equip(
    commands: &mut Commands,
    assets: &ItemPropAssets,
    root: Entity,
    rig: &BodyRig,
    basket: Basket,
) {
    let closed = matches!(basket.stage, Stage::Walking | Stage::LookingBack);
    let at = Transform::from_xyz(0., PROP_IN_HAND_Y, 0.)
        .with_rotation(body::level_in_hand(BodySide::Left, CarryGrip::PieBasket));
    let part = |name: &'static str, mesh: &Handle<Mesh>, parent| {
        (
            Name::new(name),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(assets.painted.clone()),
            body::crowd_fade(),
            ChildOf(parent),
        )
    };
    let willow = commands
        .spawn((
            part(
                "Idonea's basket",
                &assets.models["pie_basket"],
                rig.left_hand,
            ),
            at,
            Visibility::Inherited,
        ))
        .id();
    let pastry = commands
        .spawn((
            part("Six raised pies", &assets.models["pie_lids"], willow),
            if closed {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        ))
        .id();
    let index = if closed {
        assets.pie_cloth.len() - 1
    } else {
        0
    };
    let cloth = commands
        .spawn((
            part("Madder linen", &assets.pie_cloth[index], willow),
            Visibility::Inherited,
        ))
        .id();
    commands.entity(root).insert(Kit {
        willow,
        pastry,
        cloth,
        draw: if closed { 1. } else { 0. },
    });
}

// Raise the hand before drawing, let go as the hem drops. Reverse the
// same motion to open. Only the short transition writes the second arm.
fn draw_cloth(
    time: Res<Time>,
    trade: Res<Trade>,
    assets: Res<ItemPropAssets>,
    mut people: Query<(&BodyRig, &BodyPoseState, &mut Kit)>,
    mut parts: Query<&mut Transform>,
    mut fabrics: Query<&mut Mesh3d>,
    mut visibility: Query<&mut Visibility>,
) {
    let Some(basket) = trade.0 else { return };
    let target: f32 = if basket.stage == Stage::Selling {
        0.
    } else {
        1.
    };
    for (rig, pose, mut kit) in &mut people {
        if kit.draw == target {
            continue;
        }
        let step = time.delta_secs() / 0.92;
        let remaining = target - kit.draw;
        kit.draw += remaining.clamp(-step, step);
        let t = kit.draw;
        let drawn = ((t - 0.2) / 0.60).clamp(0., 1.);
        let last = assets.pie_cloth.len() - 1;
        let index = (drawn * last as f32).round() as usize;
        if let Ok(mut fabric) = fabrics.get_mut(kit.cloth) {
            fabric.set_if_neq(Mesh3d(assets.pie_cloth[index].clone()));
        }
        if let Ok(mut pies) = visibility.get_mut(kit.pastry) {
            pies.set_if_neq(if index == last {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
        if !pose.can_draw_linen() {
            continue;
        }
        let reach = (t.min(1. - t) / 0.20).clamp(0., 1.);
        let reach = reach * reach * (3. - 2. * reach);
        let palm = parts
            .get(rig.left_hand)
            .unwrap()
            .transform_point(Vec3::Y * PROP_IN_HAND_Y);
        let wrist = parts.get(rig.left_forearm).unwrap().transform_point(palm);
        let bow = parts
            .get(rig.left_upper_arm)
            .unwrap()
            .transform_point(wrist);
        let edge = (drawn / 0.8).min(1.);
        let palm = bow
            + vec3(
                0.135,
                -0.07 - (edge - 0.5).abs() * 0.078,
                0.143 - 0.316 * edge,
            );
        let [upper, fore] = super::procession::grip(1., palm);
        for (joint, goal) in [(rig.right_upper_arm, upper), (rig.right_forearm, fore)] {
            if let Ok(mut at) = parts.get_mut(joint) {
                at.rotation = at.rotation.slerp(goal, reach);
            }
        }
    }
}

/// Read the already propagated frame at the shutter, before the next
/// engine poll. Both people stay on their ordinary rounds.
#[cfg(debug_assertions)]
fn capture(
    shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
    time: Res<Time<Virtual>>,
    engine: NonSend<LocalEngine>,
    trade: Res<Trade>,
    people: Query<(&BodyRig, &Kit)>,
    parts: Query<&GlobalTransform>,
    visibility: Query<&Visibility>,
    camera: Single<(&Camera, &GlobalTransform), With<crate::controller::PlayerCamera>>,
) {
    use cathedral_sim::round::pie_basket::{ASHE, IDONEA};
    if shots.is_empty() {
        return;
    }
    let (Some(world), Some(basket)) = (engine.world(), trade.0) else {
        return;
    };
    let (Some(seller), Some(guard)) = (world.characters.get(IDONEA), world.characters.get(ASHE))
    else {
        return;
    };
    let a = seller.position_m();
    let b = guard.position_m();
    let (sin, cos) = seller.facing_yaw().sin_cos();
    let behind = (b - a)
        .normalize_or_zero()
        .dot(cathedral_sim::Vec3::new(-sin, 0., -cos));
    let guard_px = camera
        .0
        .world_to_viewport(camera.1, b.as_vec3() + Vec3::Y * 0.4)
        .unwrap_or(Vec2::NEG_ONE);
    for (rig, kit) in &people {
        let bow = parts.get(kit.willow).unwrap();
        let palm = parts
            .get(rig.left_hand)
            .unwrap()
            .transform_point(Vec3::Y * PROP_IN_HAND_Y);
        let centre = bow.transform_point(Vec3::NEG_Y * 0.20);
        let pixel = camera
            .0
            .world_to_viewport(camera.1, centre)
            .unwrap_or(Vec2::NEG_ONE);
        debug!(target: "pie_basket", seconds = time.elapsed_secs_f64(),
            step = ?basket.stage, corner = ?basket.corner, distance = a.distance(b),
            idonea_x = a.x, idonea_z = a.z, ashe_x = b.x, ashe_z = b.z,
            speed = seller.speed(), facing_ashe = behind, cloth = kit.draw,
            pies = *visibility.get(kit.pastry).unwrap() != Visibility::Hidden,
            grip = bow.translation().distance(palm), x = pixel.x, y = pixel.y,
            guard_x = guard_px.x, guard_y = guard_px.y,
            "Idonea at the Wickmarket");
    }
}
