//! A second use of the shared puppet meshes. No player mesh on a camera
//! layer, no extra light or decal. Even the hood's bob is in the projection.
use super::*;
use crate::{
    city::CobbleRoadNetwork,
    controller::{CollisionWorld, PlayerController},
    ground::Land,
    scene::Sun,
    smart_actors::{
        WorldClockState,
        bridge::{BridgeCommand, BridgeHandle},
    },
    weather::SmoothedWeather,
};
use bevy::{
    camera::visibility::RenderLayers,
    pbr::{ExtractedDirectionalLight, LightEntity},
    render::{Render, RenderApp, RenderSystems},
};
use cathedral_sim::{Office, WALK_Y, round::one_shadow::Shadow};

use super::super::hammer_weather::Awnings;

#[cfg(test)]
mod tests;

const LAYER: usize = 1;

pub(super) fn install(app: &mut App) {
    app.add_systems(PostStartup, (spawn, isolate).chain())
        .add_systems(PostUpdate, walk.before(TransformSystems::Propagate))
        .add_systems(
            PostUpdate,
            observe
                .after(TransformSystems::Propagate)
                .before_ignore_deferred(SmartActorSet::DrainBridge),
        );
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(Render, cascade_layers.in_set(RenderSystems::PrepareViews));
    }
    #[cfg(debug_assertions)]
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
            "CATHEDRAL_DRIVE_ONE_SHADOW",
        ]
        .iter()
        .all(|key| std::env::var(key).as_deref() == Ok("1"))
    {
        app.add_systems(
            PostUpdate,
            capture.after(TransformSystems::Propagate).before(observe),
        );
    }
}

// Bevy 0.19 tests layers twice. The main world uses the directional
// light's mask, but queue_shadows reads the cascade view's own mask,
// which starts on layer zero. Copy the sun's mask on view creation only.
fn cascade_layers(
    mut commands: Commands,
    views: Query<(Entity, &LightEntity), Added<LightEntity>>,
    lights: Query<&ExtractedDirectionalLight>,
) {
    for (view, light) in &views {
        if let LightEntity::Directional { light_entity, .. } = light
            && let Ok(sun) = lights.get(*light_entity)
            && sun.render_layers.intersects(&RenderLayers::layer(LAYER))
        {
            commands.entity(view).insert(sun.render_layers.clone());
        }
    }
}

#[derive(Component)]
struct Caster {
    rig: BodyRig,
    rest: RestPose,
    stride: f32,
    weight: f32,
}

fn spawn(
    mut commands: Commands,
    players: Query<Entity, With<PlayerController>>,
    suns: Query<Entity, With<Sun>>,
    assets: Option<Res<BodyAssets>>,
) {
    let (Ok(player), Ok(sun), Some(assets)) = (players.single(), suns.single(), assets) else {
        return;
    };
    commands
        .entity(sun)
        .insert(RenderLayers::default().with(LAYER));
    let root = commands
        .spawn((
            Name::new("Player daylight silhouette"),
            Transform::IDENTITY,
            Visibility::Hidden,
            ChildOf(player),
        ))
        .id();
    let appearance = AppearanceSnapshot {
        headgear: Headgear::Hood,
        ..default()
    };
    let rig = spawn_body(
        &mut commands,
        root,
        &assets,
        &ActorId("player".into()),
        &appearance,
        &VisibilityRange::abrupt(0.0, 10.0),
    );
    commands
        .entity(root)
        .remove::<BodyPoseState>()
        .insert(Caster {
            rig,
            rest: rest_pose(&build_scales(appearance.build), 1.0),
            stride: 0.0,
            weight: 0.0,
        });
}

fn isolate(
    mut commands: Commands,
    casters: Query<Entity, With<Caster>>,
    children: Query<&Children>,
) {
    for root in &casters {
        // Layers do not propagate. Strip NPC-only bindings from the private
        // hierarchy before any of the hand or reconciliation systems run.
        for part in children.iter_descendants::<Children>(root) {
            commands
                .entity(part)
                .remove::<(
                    ActorOutfit,
                    ActorFace,
                    HosePart,
                    HandAnchor,
                    VisibilityRange,
                )>()
                .insert(RenderLayers::layer(LAYER));
        }
    }
}

fn daylight(clock: &WorldClockState, light: &DirectionalLight) -> bool {
    clock.present
        && (Office::Kindling.start_fraction()..Office::Snuffing.start_fraction())
            .contains(&clock.fraction)
        && light.shadow_maps_enabled
        && light.illuminance > 0.0
}

fn walk(
    time: Res<Time>,
    clock: Res<WorldClockState>,
    suns: Query<&DirectionalLight, With<Sun>>,
    players: Query<&PlayerController>,
    mut casters: Query<(&mut Caster, &mut Visibility)>,
    mut parts: Query<&mut Transform, Without<ActorView>>,
) {
    let Ok((mut caster, mut visibility)) = casters.single_mut() else {
        return;
    };
    let Ok(player) = players.single() else { return };
    if player.flying || !suns.single().is_ok_and(|sun| daylight(&clock, sun)) {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let returning = *visibility == Visibility::Hidden;
    visibility.set_if_neq(Visibility::Inherited);
    let speed = player.horizontal_speed();
    if speed == 0.0 && caster.weight == 0.0 && !returning {
        return;
    }
    let dt = time.delta_secs();
    caster.stride = (caster.stride + speed * dt * 0.67).fract();
    caster.weight = move_toward(caster.weight, walk_factor(speed), dt / WALK_BLEND_SECONDS);
    let mut pose = PoseDeltas::default();
    apply_locomotion(
        &mut pose,
        caster.weight,
        caster.stride,
        0.0,
        Carriage::default(),
        time.elapsed_secs_f64(),
        0,
    );
    write_pose(&mut parts, &caster.rig, &caster.rest, &pose);
}

/// The compositor looks from the solar position towards (0, 0, 40).
/// Read its *forward* vector, not the position or a second solar model.
fn projected_head(hood: Vec3, ray: Dir3, roads: &CobbleRoadNetwork) -> Option<Vec3> {
    if ray.y >= -0.1 {
        return None;
    }
    let at = |height: f32| hood + *ray * ((height - hood.y) / ray.y);
    let paving = at(0.012);
    let ribbon = at(0.024);
    Some(if roads.contains(ribbon.xz()) {
        ribbon
    } else {
        paving
    })
}

fn sunlit(at: Vec3, sky: Dir3, solids: &CollisionWorld, cloth: &Awnings) -> bool {
    let ray = Ray3d::new(at + Vec3::Y * 0.03, sky);
    !cloth.blocks(ray) && solids.nearest_ray_hit(ray.origin, *sky, 140.0).is_none()
}

#[derive(Default)]
struct Last {
    sent: bool,
    next: f64,
}

#[allow(clippy::too_many_arguments)]
fn observe(
    time: Res<Time>,
    clock: Res<WorldClockState>,
    engine: NonSend<LocalEngine>,
    handle: Res<BridgeHandle>,
    weather: Option<Res<SmoothedWeather>>,
    roads: Option<Res<CobbleRoadNetwork>>,
    solids: Option<Res<CollisionWorld>>,
    cloth: Option<Res<Awnings>>,
    players: Query<(&PlayerController, &GlobalTransform)>,
    casters: Query<(&Caster, &Visibility)>,
    land: Land,
    suns: Query<(&DirectionalLight, &GlobalTransform), With<Sun>>,
    transforms: Query<&GlobalTransform>,
    mut last: Local<Last>,
) {
    let now = time.elapsed_secs_f64();
    if now < last.next {
        return;
    }
    last.next = now + 0.05;
    let sample = (|| {
        if clock.office != Office::Waning
            || clock.fraction < 17.0 / 24.0
            || engine.round()?.shadow_game().is_some_and(Game::counted)
        {
            return None;
        }
        let (player, root) = players.single().ok()?;
        let (caster, visibility) = casters.single().ok()?;
        let (light, sun) = suns.single().ok()?;
        let w = weather.as_deref()?;
        let feet = root.translation();
        let level = land.level(feet);
        if *visibility == Visibility::Hidden
            || player.flying
            || !player.is_grounded()
            || !daylight(&clock, light)
            || w.cloud_cover >= 0.4
            || w.precipitation > 0.001
            || w.fog >= 0.1
            || (level.y - WALK_Y as f32).abs() > 0.04
            || engine.area_map()?.containing_area(level.as_dvec3())?.id != "wickmarket"
        {
            return None;
        }
        let hood = transforms.get(caster.rig.headgear?).ok()?.translation();
        let head = projected_head(land.level(hood), sun.forward(), roads.as_deref()?)?;
        let head = land.over(head);
        let sky = sun.back();
        let (solids, cloth) = (solids.as_deref()?, cloth.as_deref()?);
        if !sunlit(head, sky, solids, cloth)
            || !sunlit(feet.with_y(head.y), sky, solids, cloth)
            || !sunlit(feet.with_y(head.y).lerp(head, 0.5), sky, solids, cloth)
        {
            return None;
        }
        Some(Shadow {
            day: clock.day,
            fraction: clock.fraction,
            feet: feet.as_dvec3().with_y(WALK_Y),
            head: head.as_dvec3().with_y(WALK_Y),
        })
    })();
    if (sample.is_some() || last.sent)
        && handle.try_send(BridgeCommand::PlayerShadow(sample)).is_ok()
    {
        last.sent = sample.is_some();
    }
}

// Observe the rendered stance on drive shots only. Use the already
// propagated shoe transforms, before the next engine poll moves the roots.
#[cfg(debug_assertions)]
#[allow(clippy::too_many_arguments)]
fn capture(
    shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
    time: Res<Time<Virtual>>,
    beat: Res<Beat>,
    roads: Res<CobbleRoadNetwork>,
    suns: Single<&GlobalTransform, With<Sun>>,
    casters: Single<(&Caster, &Visibility)>,
    land: Land,
    players: Single<&GlobalTransform, With<PlayerController>>,
    camera: Single<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    actors: Query<(&ActorId, &BodyRig, &GlobalTransform), With<ActorView>>,
    parts: Query<&GlobalTransform>,
) {
    if shots.is_empty() {
        return;
    }
    let Ok(hood) = parts.get(casters.0.rig.headgear.unwrap()) else {
        return;
    };
    let hood = land.level(hood.translation());
    let Some(head) = projected_head(hood, suns.forward(), &roads) else {
        return;
    };
    let head = land.over(head);
    let feet = players.translation().with_y(head.y);
    let pixel = |p| {
        camera
            .0
            .world_to_viewport(camera.1, p)
            .unwrap_or(Vec2::NEG_ONE)
    };
    let seconds = time.elapsed_secs_f64();
    let centre = pixel(head);
    let chest = pixel(feet.lerp(head, 0.74));
    debug!(target:"one_shadow", seconds, visible = *casters.1 != Visibility::Hidden,
        stage = ?beat.game.map(|g| g.stage), elapsed = beat.game.map_or(0.0, |g| g.elapsed),
        length = head.distance(feet), x = head.x, y = head.y, z = head.z,
        px = centre.x, py = centre.y, chest_x = chest.x, chest_y = chest.y, "Player shadow");
    for (id, rig, root) in &actors {
        if !CHILDREN.contains(&id.0.as_str()) {
            continue;
        }
        let shoe = parts
            .get(rig.right_shin)
            .unwrap()
            .transform_point(Vec3::new(0.0, ANKLE_Y - FOOT_HEIGHT, -0.082));
        let p = pixel(shoe);
        debug!(target:"one_shadow", seconds, actor = id.0.as_str(),
            x = root.translation().x, z = root.translation().z,
            shoe_px = p.x, shoe_py = p.y, height = shoe.y, miss = shoe.distance(head),
            "Stamping foot");
    }
}
