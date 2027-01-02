//! The map in the player's hands, and what they do with it (`features/implemented/fysisk_karta.md`).
//!
//! M takes it up and puts it away, and so does Escape. While it is up the mouse moves a finger over
//! it in place of the head, unless the right button is held. A click lays the finger down, and the
//! engine hears where. What comes back in [`CityMapState`] is shown here: the name of the place, the
//! finger of whoever points back, and a piece of wood where somebody has promised to be.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    window::PrimaryWindow,
};
use cathedral_sim::{
    AppearanceSnapshot,
    city_map::{AnswerView, MeetingView},
    lore::PlanningWard,
};

use super::{
    CityMapState, MapState, WardHeatState, resolve_teleport_target,
    rig::{self, HALF_VIEW, SCALE, SHEET},
};
use crate::{
    art_style::Sight,
    controller::{PlayerCamera, PlayerController, TeleportPlayer},
    fonts::CathedralFonts,
    ground::{City, Land},
    nav_overlay::Navigation,
    opening,
    smart_actors::{
        AreaDebugState, ChatInputState, SmartActorRuntime,
        body::{self, BodyRig},
        bridge::{BridgeCommand, BridgeHandle},
        model::{ActorId, WorldMirror, actor_id_from_sim},
        saving::WorldLoaded,
    },
};

const RAISE_SECONDS: f32 = 0.40;
const REACH_SECONDS: f32 = 0.65;
/// The finger hovers so far over the sheet.
const HOVER_M: f32 = 0.010;
/// A mouse that is let go of moves a little. The finger is lifted when it has gone further than this, in pixels.
const SLACK_PX: f32 = 16.0;
/// The steps of the wheel from the whole sheet to close to the eye.
const WHEEL_STEPS: f32 = 5.0;
/// As many as there are pieces of wood for. Nobody has that many friends.
const PIECES: usize = 8;

const SLIP: Color = Color::srgba(0.045, 0.035, 0.030, 0.86);
const WORDS: Color = Color::srgb(0.96, 0.92, 0.82);
const GOLD: Color = Color::srgb(0.96, 0.78, 0.42);
const QUIET: Color = Color::srgb(0.74, 0.72, 0.68);

/// Lay the finger on the place of this name, or at `x z`, or lift it: the `map` action of
/// `CATHEDRAL_DRIVE`. The map is taken up first if it is not.
#[derive(Message, Debug, Clone, PartialEq)]
pub struct PointOnMap(pub Option<String>);

/// How the map is held now.
#[derive(Resource, Debug)]
pub(super) struct Held {
    /// From 0, put away, to 1.
    raised: f32,
    /// From 0, all of it seen, to 1, close to the eye.
    near: f32,
    near_to: f32,
    /// Where the finger is, as [`rig::uv_of`] has it.
    finger: Vec2,
    laid: bool,
    /// How far over the sheet its tip is.
    over: f32,
    /// How far the mouse has gone since it was laid down.
    slack: Vec2,
    /// What the camera is turned down by when the map is all the way up.
    tilt: f32,
    /// Who points back, and how far their arm has come, from 0 to 1.
    answer: Option<AnswerView>,
    reach: f32,
    was_open: bool,
}

impl Default for Held {
    fn default() -> Self {
        Self {
            raised: 0.0,
            near: 0.0,
            near_to: 0.0,
            finger: Vec2::new(0.6, 0.6),
            laid: false,
            over: HOVER_M,
            slack: Vec2::ZERO,
            tilt: 0.0,
            answer: None,
            reach: 0.0,
            was_open: false,
        }
    }
}

/// What the engine has been told, so that it is told once.
#[derive(Default, Debug)]
struct Told {
    held: bool,
    finger: Option<Vec2>,
    over: Option<Vec2>,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Held>()
        .add_message::<PointOnMap>()
        .add_message::<WorldLoaded>()
        .add_message::<TeleportPlayer>()
        .add_systems(
            PostStartup,
            take_the_map_along.run_if(resource_exists::<Assets<Mesh>>),
        )
        .add_systems(
            Update,
            (
                put_away_on_load,
                take_up,
                move_the_finger,
                go_where_it_points,
                tell_the_engine,
                reach_over,
                hold_it,
                keep_the_ink,
                name_what_is_on_it,
            )
                .chain()
                .after(super::toggle_map),
        )
        .add_systems(
            PostUpdate,
            lend_their_arm.before(TransformSystems::Propagate),
        );
}

/// A city that is loaded has a map that is put away, and the player in it has pointed at nothing.
fn put_away_on_load(mut loads: MessageReader<WorldLoaded>, mut map: ResMut<MapState>) {
    if loads.read().count() > 0 && map.open {
        map.open = false;
    }
}

/// The names are to be read in the two painted styles too.
fn keep_the_ink(held: Res<Held>, mut paints: Query<&mut Sight, With<PlayerCamera>>) {
    for mut paint in &mut paints {
        let told = Sight {
            page: held.raised,
            ..*paint
        };
        paint.set_if_neq(told);
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Brings the sheet up before the eye and the eye down to the sheet, or back.
fn take_up(
    time: Res<Time>,
    mut map: ResMut<MapState>,
    mut held: ResMut<Held>,
    player: Option<Single<(&PlayerController, &Transform)>>,
    mut asked: MessageReader<PointOnMap>,
    navigation: Option<Res<Navigation>>,
) {
    let asked = asked.read().last().cloned();
    if asked.is_some() && !map.open {
        map.open = true;
    }
    if map.open && !held.was_open {
        let (mut pitch, mut finger) = (0.0, Held::default().finger);
        if let Some(player) = player {
            let (controller, transform) = player.into_inner();
            pitch = controller.pitch();
            // Beside the arrow, and not over it.
            let at = rig::uv_of(transform.translation.x, transform.translation.z);
            finger = at + Vec2::new(0.07, 0.09);
        }
        *held = Held {
            raised: held.raised,
            finger: on_the_sheet(finger),
            tilt: (rig::LOOK_DOWN - pitch).clamp(-0.8, 0.0),
            ..default()
        };
    }
    match asked {
        Some(PointOnMap(Some(place))) => match find(&place, navigation.as_deref()) {
            Some((x, z)) => {
                held.finger = on_the_sheet(rig::uv_of(x, z));
                held.laid = true;
                held.slack = Vec2::ZERO;
            }
            None => warn!("[map] there is no place called `{place}`"),
        },
        Some(PointOnMap(None)) => held.laid = false,
        None => {}
    }
    if !map.open && held.raised == 0.0 {
        if held.was_open {
            held.was_open = false;
        }
        if map.tilt != 0.0 {
            map.tilt = 0.0;
        }
        return;
    }
    held.was_open = map.open;
    let dt = time.delta_secs();
    let step = dt / RAISE_SECONDS;
    held.raised = (held.raised + if map.open { step } else { -step }).clamp(0.0, 1.0);
    held.near += (held.near_to - held.near) * (1.0 - (-dt * 9.0).exp());
    let to = if held.laid { 0.0 } else { HOVER_M };
    held.over += (to - held.over) * (1.0 - (-dt * 22.0).exp());
    let tilt = held.tilt * ease(held.raised);
    if map.tilt != tilt {
        map.tilt = tilt;
    }
}

/// The finger stays where there is something to point at.
fn on_the_sheet(uv: Vec2) -> Vec2 {
    uv.clamp(Vec2::new(0.02, 0.015), Vec2::new(0.98, 0.975))
}

/// A place by its name, or by its `x z` in the plan.
fn find(place: &str, navigation: Option<&Navigation>) -> Option<(f32, f32)> {
    let numbers: Vec<f32> = place
        .split_whitespace()
        .map_while(|n| n.parse().ok())
        .collect();
    if let [x, z] = numbers[..] {
        return Some((x, z));
    }
    let nav = &navigation?.0;
    let named = nav
        .places()
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(place))?;
    let [x, z] = nav.node_xz(named.node);
    Some((x as f32, z as f32))
}

/// The mouse moves the finger as far over the picture as it would move a pointer, and the wheel
/// brings the sheet nearer. With the right button down it is the head that turns.
fn move_the_finger(
    map: Res<MapState>,
    mut held: ResMut<Held>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    motion: Option<Res<AccumulatedMouseMotion>>,
    wheel: Option<Res<AccumulatedMouseScroll>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
) {
    let (Some(buttons), Some(window)) = (buttons, window) else {
        return;
    };
    if !map.open || held.raised < 0.5 {
        return;
    }
    if let Some(wheel) = wheel.filter(|wheel| wheel.delta.y != 0.0) {
        let lines = match wheel.unit {
            MouseScrollUnit::Line => wheel.delta.y,
            MouseScrollUnit::Pixel => wheel.delta.y / 60.0,
        };
        held.near_to = (held.near_to + lines / WHEEL_STEPS).clamp(0.0, 1.0);
    }
    if buttons.just_pressed(MouseButton::Left) {
        held.laid = true;
        held.slack = Vec2::ZERO;
    }
    // A window that is not shown hears of every mouse there is, as `controller::mouse_look` says.
    let moved = motion.map_or(Vec2::ZERO, |motion| motion.delta);
    if !window.visible || moved == Vec2::ZERO || buttons.pressed(MouseButton::Right) {
        return;
    }
    let mut way = moved;
    if held.laid {
        held.slack += moved;
        if held.slack.length() < SLACK_PX {
            return;
        }
        way = held.slack;
        held.laid = false;
    }
    let sheet = rig::sheet_pose(held.near, held.finger, 1.0);
    let metres = HALF_VIEW * -sheet.translation.z * 2.0 / window.height().max(1.0);
    let flat = (sheet.rotation * Vec3::Y).y;
    let uv = held.finger + way * metres / (SHEET * Vec2::new(1.0, flat));
    held.finger = on_the_sheet(uv);
}

/// In the developer's layer, B, a click on the map takes the player there, to a place where one can stand.
fn go_where_it_points(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    held: Res<Held>,
    area_debug: Option<Res<AreaDebugState>>,
    navigation: Option<Res<Navigation>>,
    player: Option<Single<&PlayerController>>,
    land: Land,
    mut map: ResMut<MapState>,
    mut teleports: MessageWriter<TeleportPlayer>,
) {
    if !map.open
        || held.raised < 0.5
        || !buttons.is_some_and(|buttons| buttons.just_pressed(MouseButton::Left))
        || !area_debug.is_some_and(|debug| debug.is_enabled())
    {
        return;
    }
    let (Some(navigation), Some(player)) = (navigation, player) else {
        return;
    };
    let (x, z) = rig::place_of(held.finger);
    let Some(target) = resolve_teleport_target(&navigation.0, x.into(), z.into()) else {
        return; // No ground there that anybody can reach.
    };
    teleports.write(TeleportPlayer {
        position: land.raise(target).as_vec3(),
        yaw_degrees: player.yaw().to_degrees(),
        pitch_degrees: 0.0,
        // Going by the map is not flying.
        fly: false,
    });
    map.open = false;
}

fn tell_the_engine(
    map: Res<MapState>,
    held: Res<Held>,
    mut told: Local<Told>,
    mut loads: MessageReader<WorldLoaded>,
    handle: Option<Res<BridgeHandle>>,
    runtime: Option<Res<SmartActorRuntime>>,
) {
    if loads.read().count() > 0 {
        *told = Told::default();
    }
    let Some(handle) = handle.filter(|_| runtime.is_some_and(|r| r.interactions_enabled())) else {
        return;
    };
    let tell = |command| handle.try_send(command).is_ok();
    let place = |uv: Vec2| {
        let (x, z) = rig::place_of(uv);
        (f64::from(x), f64::from(z))
    };
    if map.open != told.held {
        if !tell(BridgeCommand::PlayerMap { held: map.open }) {
            return;
        }
        *told = Told {
            held: map.open,
            ..default()
        };
    }
    if !map.open || held.raised < 0.5 {
        return;
    }
    if held.laid {
        if told.finger != Some(held.finger)
            && tell(BridgeCommand::PlayerMapFinger(Some(place(held.finger))))
        {
            told.finger = Some(held.finger);
        }
        return;
    }
    if told.finger.is_some() {
        if !tell(BridgeCommand::PlayerMapFinger(None)) {
            return;
        }
        told.finger = None;
    }
    if told.over != Some(held.finger)
        && tell(BridgeCommand::PlayerMapOver(Some(place(held.finger))))
    {
        told.over = Some(held.finger);
    }
}

/// Somebody points back, and a hand of theirs comes over the edge. A new answer waits for the old hand
/// to be gone.
fn reach_over(
    time: Res<Time>,
    map: Res<MapState>,
    state: Res<CityMapState>,
    mut held: ResMut<Held>,
) {
    let wanted = state.view.answer.as_ref().filter(|_| map.open);
    if wanted.is_none() && held.answer.is_none() {
        return;
    }
    let same = held.answer.as_ref() == wanted;
    let step = time.delta_secs() / REACH_SECONDS;
    if same {
        held.reach = (held.reach + step).min(1.0);
        return;
    }
    held.reach = (held.reach - step * 1.4).max(0.0);
    if held.reach > 0.0 && held.raised > 0.0 {
        return;
    }
    held.reach = 0.0;
    held.answer = wanted.cloned();
}

/// The arm that comes over the edge is drawn with the map, from their shoulder to the finger. Their own
/// is drawn in to the shoulder for as long, or they would have three. Their pose, which is written anew
/// in every frame, has it back in the next.
fn lend_their_arm(
    held: Res<Held>,
    rigs: Query<(&ActorId, &BodyRig)>,
    mut joints: Query<&mut Transform>,
) {
    let Some(answer) = held.answer.as_ref().filter(|_| held.reach > 0.0) else {
        return;
    };
    let actor = actor_id_from_sim(&answer.actor_id);
    let Some((_, rig)) = rigs.iter().find(|(id, _)| **id == actor) else {
        return;
    };
    let arm = their_arm(rig, rig::with_the_left(answered(answer)));
    if let Ok(mut arm) = joints.get_mut(arm) {
        arm.scale = Vec3::splat(0.001);
    }
}

fn their_arm(rig: &BodyRig, left: bool) -> Entity {
    if left {
        rig.left_upper_arm
    } else {
        rig.right_upper_arm
    }
}

/// Where on the sheet somebody points.
fn answered(answer: &AnswerView) -> Vec2 {
    on_the_sheet(rig::uv_of(answer.point.x as f32, answer.point.z as f32))
}

// --------------------------------------------------------------------------- the picture

/// A part of what is held before the eye.
#[derive(Component)]
struct Part;

/// The parts by what they are. All but the first are seen only when there is a reason.
#[derive(Resource)]
struct Rig {
    root: Entity,
    sheet: Entity,
    hand: Entity,
    you: Entity,
    ring: Entity,
    their_hand: Entity,
    their_sleeve: [Entity; 3],
    their_hands: [Handle<Mesh>; 2],
    their_skin: Handle<StandardMaterial>,
    their_coat: Handle<StandardMaterial>,
    /// What lies on the sheet and is bent as it is: the shades of the two hands, and the talk of the wards.
    shades: [Spot; 4],
    wards: Vec<(PlanningWard, Spot)>,
    pieces: [Entity; PIECES],
    tip: Vec3,
}

struct Spot {
    entity: Entity,
    mesh: Handle<Mesh>,
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Slip {
    Finger,
    Answer,
    /// Beside the pieces at one place. This is the first of them.
    Piece(usize),
    Hint,
}

/// The parts hang on the camera from the start, so that what draws them is built behind the opening picture.
fn take_the_map_along(
    mut commands: Commands,
    camera: Option<Single<Entity, With<PlayerCamera>>>,
    assets: Res<AssetServer>,
    city: Option<Res<City>>,
    fonts: Option<Res<CathedralFonts>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(camera) = camera else {
        return;
    };
    let picture = assets.load(match city.map_or(City::Level, |city| *city) {
        City::Level => "textures/hand_map.ktx2",
        City::Terraces => "textures/hand_map_terraces.ktx2",
    });
    let paper = materials.add(rig::parchment_material(picture));
    let skin = rig::skin_material(assets.load("textures/npc/skin.ktx2"));
    let their_skin = materials.add(skin.clone());
    let skin = materials.add(skin);
    let wool = materials.add(rig::cloth_material(Color::srgb(0.30, 0.22, 0.15)));
    let linen = materials.add(rig::cloth_material(Color::srgb(0.62, 0.57, 0.46)));
    let their_coat = materials.add(rig::cloth_material(Color::srgb(0.36, 0.33, 0.27)));
    let painted = materials.add(rig::painted_material(true));
    let wood = materials.add(rig::painted_material(false));
    let soft = images.add(rig::blot_image());
    let shade = rig::blot_material(soft.clone(), Color::srgba(0.05, 0.025, 0.01, 0.62), true);
    let shade = materials.add(shade);
    let talk = rig::blot_material(soft, Color::srgba(0.80, 0.30, 0.04, 0.62), false);
    let talk = materials.add(talk);

    let pointing = meshes.add(rig::hand_mesh(true));
    let holding = meshes.add(rig::hand_mesh(false));
    let their_left = meshes.add(rig::mirrored(rig::hand_mesh(true)));
    let [sleeve, cuff] = [false, true].map(|cuff| meshes.add(rig::sleeve_mesh(cuff)));
    let upper = meshes.add(rig::upper_arm_mesh());

    let root = (commands.spawn((
        Name::new("Map in the hand"),
        Part,
        Transform::from_scale(Vec3::splat(SCALE)),
        Visibility::Inherited,
        ChildOf(*camera),
    )))
    .id();
    let sheet = (commands.spawn((
        Part,
        Transform::IDENTITY,
        Visibility::Inherited,
        ChildOf(root),
    )))
    .id();
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, parent: Entity| {
        commands
            .spawn((
                Part,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::IDENTITY,
                rig::before_the_eye(),
                ChildOf(parent),
            ))
            .id()
    };
    part(&meshes.add(rig::parchment_mesh()), &paper, sheet);
    let hand = part(&pointing, &skin, sheet);
    let other = part(&holding, &skin, sheet);
    for mine in [hand, other] {
        part(&sleeve, &wool, mine);
        part(&cuff, &linen, mine);
    }
    let their_hand = part(&pointing, &their_skin, sheet);
    let their_sleeve = [
        part(&sleeve, &their_coat, sheet),
        part(&cuff, &linen, sheet),
        part(&upper, &their_coat, sheet),
    ];
    let you = part(&meshes.add(rig::arrow_mesh()), &painted, sheet);
    let ring = part(&meshes.add(rig::ring_mesh()), &painted, sheet);
    let piece = meshes.add(rig::piece_mesh());
    let pieces = [(); PIECES].map(|_| part(&piece, &wood, sheet));
    let mut spot = |material: &Handle<StandardMaterial>| {
        let mesh = meshes.add(rig::spot_mesh(Vec2::splat(0.5), Vec2::splat(0.01), 0.0));
        let entity = part(&mesh, material, sheet);
        Spot { entity, mesh }
    };
    let shades = [(); 4].map(|_| spot(&shade));
    let wards = PlanningWard::ALL.iter().map(|&ward| (ward, spot(&talk)));
    let wards: Vec<_> = wards.collect();
    for entity in (shades.iter())
        .chain(wards.iter().map(|(_, spot)| spot))
        .map(|spot| spot.entity)
    {
        commands.entity(entity).insert(rig::without_shadow());
    }
    commands.entity(other).insert(rig::holding_pose());
    commands.insert_resource(Rig {
        root,
        sheet,
        hand,
        you,
        ring,
        their_hand,
        their_sleeve,
        their_hands: [pointing, their_left],
        their_skin,
        their_coat,
        shades,
        wards,
        pieces,
        tip: rig::fingertip(),
    });

    let font = fonts.map(|fonts| fonts.body()).unwrap_or_default();
    let places = (0..PIECES).map(Slip::Piece);
    for slip in [Slip::Finger, Slip::Answer, Slip::Hint]
        .into_iter()
        .chain(places)
    {
        let (size, colour) = match slip {
            Slip::Finger | Slip::Answer => (18.0, WORDS),
            Slip::Piece(_) => (15.0, WORDS),
            Slip::Hint => (14.0, QUIET),
        };
        // The words stand over what they are about, and under a piece of wood.
        let (gap, up) = match slip {
            Slip::Finger | Slip::Answer => (UiRect::bottom(px(20)), -100.0),
            Slip::Piece(_) => (UiRect::top(px(8)), 0.0),
            Slip::Hint => (UiRect::bottom(px(14)), -100.0),
        };
        commands
            .spawn((
                Name::new("Map words"),
                slip,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    top: percent(100),
                    padding: gap,
                    ..default()
                },
                UiTransform::from_translation(Val2::percent(-50.0, up)),
                GlobalZIndex(11),
                Visibility::Hidden,
            ))
            .with_child((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(size),
                    ..default()
                },
                TextColor(colour),
                TextLayout::justify(Justify::Center),
                Node {
                    padding: UiRect::axes(px(9), px(3)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(SLIP),
            ));
    }
}

/// The shoulder that somebody reaches from, from the eye and in the rig's own metres.
fn shoulder_of(
    actor: &ActorId,
    left: bool,
    camera: Option<&GlobalTransform>,
    bodies: &Query<(&ActorId, &BodyRig)>,
    joints: &Query<&GlobalTransform>,
) -> Vec3 {
    let body = bodies.iter().find(|(id, _)| *id == actor);
    let shoulder = body.and_then(|(_, rig)| joints.get(their_arm(rig, left)).ok());
    let seen = shoulder.zip(camera).map(|(shoulder, eye)| {
        let to_the_eye = eye.affine().inverse();
        to_the_eye.transform_point3(shoulder.translation())
    });
    // Whoever is not before the eye reaches in from behind the sheet all the same.
    let at = seen.filter(|at| at.z < -0.8 && at.x.abs() < -at.z);
    let side = if left { 0.17 } else { -0.17 };
    at.unwrap_or(Vec3::new(side, 0.0, -2.2)) / SCALE
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn hold_it(
    time: Res<Time>,
    held: Res<Held>,
    state: Res<CityMapState>,
    heat: Res<WardHeatState>,
    rig: Option<Res<Rig>>,
    opening: Option<Res<opening::Opening>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    player: Option<Single<(&PlayerController, &Transform), Without<Part>>>,
    camera: Option<Single<&GlobalTransform, With<PlayerCamera>>>,
    (bodies, joints): (Query<(&ActorId, &BodyRig)>, Query<&GlobalTransform>),
    mirror: Option<Res<WorldMirror>>,
    mut parts: Query<(&mut Transform, &mut Visibility, Option<&mut Mesh3d>), With<Part>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dressed_as: Local<Option<ActorId>>,
) {
    let Some(rig) = rig else {
        return;
    };
    let dark = opening::is_dark(opening);
    let mut put = |entity: Entity, pose: Option<Transform>| {
        let Ok((mut transform, mut visibility, _)) = parts.get_mut(entity) else {
            return;
        };
        if let Some(pose) = pose {
            transform.set_if_neq(pose);
        }
        visibility.set_if_neq(if pose.is_some() || dark {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    };
    let root = Transform::from_scale(Vec3::splat(SCALE));
    if held.raised == 0.0 {
        put(rig.root, dark.then_some(root));
        return;
    }
    put(rig.root, Some(root));

    let aspect = window.map_or(16.0 / 9.0, |window| {
        window.width() / window.height().max(1.0)
    });
    let mut sheet = rig::sheet_pose(held.near, held.finger, aspect);
    // It comes up from below, and is never quite still in the hands.
    let down = 1.0 - ease(held.raised);
    sheet.translation.y -= 0.72 * down;
    sheet.rotation *= Quat::from_rotation_x(-0.5 * down);
    let now = time.elapsed_secs();
    let speed = player.as_ref().map_or(0.0, |player| {
        let (controller, _) = **player;
        (controller.horizontal_speed() / 8.0).min(1.5)
    });
    sheet.translation += Vec3::new(
        0.0010 * (now * 0.9).sin() + 0.0040 * speed * (now * 7.0).sin(),
        0.0012 * (now * 1.4).sin() + 0.0055 * speed * (now * 14.0).sin(),
        0.0,
    );
    put(rig.sheet, Some(sheet));
    let hand = rig::pointing_pose(held.finger, held.over, rig.tip);
    put(rig.hand, Some(hand));
    let you = player.map(|player| {
        let (controller, transform) = player.into_inner();
        let at = rig::uv_of(transform.translation.x, transform.translation.z);
        // Yaw 0 looks to -z, which is to the right on the sheet, and more of it turns to the left.
        let turn = controller.yaw() - std::f32::consts::FRAC_PI_2;
        rig::lying(at.clamp(Vec2::splat(0.01), Vec2::splat(0.99)), 0.0020, turn)
    });
    put(rig.you, you);

    // Whoever points back.
    let their = held
        .answer
        .as_ref()
        .filter(|_| held.reach > 0.0)
        .map(|answer| {
            let to = answered(answer);
            let left = rig::with_the_left(to);
            let t = ease(held.reach);
            // From behind the edge, over it, and down on the place.
            let from = Vec2::new(0.5_f32.lerp(to.x, 0.7), -0.30);
            let uv = from.lerp(to, t);
            let over = 0.055 * (1.0 - t) * (1.0 - t) + 0.05 * (t * std::f32::consts::PI).sin();
            let actor = actor_id_from_sim(&answer.actor_id);
            let camera = camera.as_ref().map(|camera| **camera);
            let shoulder = shoulder_of(&actor, left, camera, &bodies, &joints);
            let arm = rig::answering_pose(uv, over, rig.tip, &sheet, shoulder, left);
            (actor, to, uv, over, arm)
        });
    put(rig.their_hand, their.as_ref().map(|their| their.4.hand));
    let [sleeve, cuff, upper] = rig.their_sleeve;
    put(sleeve, their.as_ref().map(|their| their.4.forearm));
    let bare = |their: &Transform| their.with_scale(Vec3::ONE);
    put(cuff, their.as_ref().map(|their| bare(&their.4.forearm)));
    put(upper, their.as_ref().map(|their| their.4.upper));
    let ring = (their.as_ref())
        .filter(|_| held.reach > 0.9)
        .map(|(_, to, ..)| {
            let breath = 1.0 + 0.05 * (now * 4.0).sin();
            rig::lying(*to, 0.0020, 0.0).with_scale(Vec3::new(breath, breath, 1.0))
        });
    put(rig.ring, ring);

    // Where somebody has promised to be. Two at one place stand beside each other.
    for (k, &piece) in rig.pieces.iter().enumerate() {
        let pose = state.view.meetings.get(k).map(|meeting| {
            let before = &state.view.meetings[..k];
            let beside = before
                .iter()
                .filter(|other| other.place == meeting.place)
                .count();
            let uv = piece_at(meeting) + Vec2::new(0.022 * beside as f32, 0.0);
            rig::lying(on_the_sheet(uv), 0.0, 0.0)
        });
        put(piece, pose);
    }

    // The shades, and the talk of the town.
    let mut lay = |spot: &Spot, lies: Option<(Vec2, Vec2, f32)>| {
        put(spot.entity, lies.map(|_| Transform::IDENTITY));
        if let (Some((uv, size, turn)), Some(mut mesh)) = (lies, meshes.get_mut(&spot.mesh)) {
            rig::lay_spot(&mut mesh, uv, size, turn);
        }
    };
    let mine = rig::shades(held.finger, held.over, &hand);
    let theirs = their
        .as_ref()
        .map(|(_, _, uv, over, arm)| rig::shades(*uv, *over, &arm.hand));
    let [a, b, c, d] = &rig.shades;
    lay(a, Some(mine[0]));
    lay(b, Some(mine[1]));
    lay(c, theirs.map(|shades| shades[0]));
    lay(d, theirs.map(|shades| shades[1]));
    if heat.is_changed() || held.raised < 1.0 {
        for (ward, spot) in &rig.wards {
            let row = heat
                .wards
                .iter()
                .find(|row| row.ward == *ward && row.heat_pct > 0);
            let lies = row.map(|row| {
                let heat = f32::from(row.heat_pct.min(100)) / 100.0;
                let size = Vec2::splat(0.026 + 0.050 * heat);
                (rig::uv_of(row.at.x as f32, row.at.z as f32), size, 0.0)
            });
            lay(spot, lies);
        }
    }

    // Their own hand in their own sleeve.
    let Some((actor, _, _, _, arm)) = their else {
        return;
    };
    if let Ok((_, _, Some(mut mesh))) = parts.get_mut(rig.their_hand) {
        let of = &rig.their_hands[usize::from(arm.left)];
        if mesh.0 != *of {
            mesh.0 = of.clone();
        }
    }
    if dressed_as.as_ref() != Some(&actor)
        && let Some(seen) = mirror.as_ref().and_then(|mirror| mirror.actor(&actor))
    {
        dress(&seen.appearance, &rig, &mut materials);
        *dressed_as = Some(actor);
    }
}

fn dress(appearance: &AppearanceSnapshot, rig: &Rig, materials: &mut Assets<StandardMaterial>) {
    let [skin, sleeve] = body::skin_and_sleeve(appearance);
    for (material, colour) in [(&rig.their_skin, skin), (&rig.their_coat, sleeve)] {
        if let Some(mut material) = materials.get_mut(material) {
            material.base_color = colour;
        }
    }
}

fn piece_at(meeting: &MeetingView) -> Vec2 {
    rig::uv_of(meeting.point.x as f32, meeting.point.z as f32)
}

/// Where something on the sheet is in the picture, in hundredths from its upper left corner.
fn in_the_picture(sheet: &Transform, uv: Vec2, over: f32, aspect: f32) -> Vec2 {
    let at = sheet.transform_point(rig::on_sheet(uv) + Vec3::Z * over);
    let seen = at.xy() / (at.z.min(-0.01) * -HALF_VIEW * Vec2::new(aspect, 1.0));
    (seen * Vec2::new(0.5, -0.5) + 0.5) * 100.0
}

/// "Ilse", "Ilse and Conny", "Ilse, Conny and Sven".
fn in_a_row(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_string(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

fn hint(readers: &[&str]) -> String {
    let keys = "M  put it away    ·    click  lay your finger on a place    ·    wheel  nearer    ·    right button  look about";
    if readers.is_empty() {
        return keys.to_string();
    }
    let see = if readers.len() == 1 { "sees" } else { "see" };
    format!("{} {see} what you point at\n{keys}", in_a_row(readers))
}

/// The words on and round the map. They are drawn over the picture, where they can be read by any light.
fn name_what_is_on_it(
    held: Res<Held>,
    state: Res<CityMapState>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    chat: Option<Res<ChatInputState>>,
    mirror: Option<Res<WorldMirror>>,
    sheets: Query<&Transform>,
    rig: Option<Res<Rig>>,
    mut slips: Query<(&Slip, &mut Node, &mut Visibility, &Children)>,
    mut words: Query<(&mut Text, &mut TextColor)>,
) {
    let Some(rig) = rig else {
        return;
    };
    let view = &state.view;
    let up = held.raised > 0.95;
    let aspect = window.map_or(16.0 / 9.0, |window| {
        window.width() / window.height().max(1.0)
    });
    let Ok(sheet) = sheets.get(rig.sheet) else {
        return;
    };
    for (slip, mut node, mut visibility, children) in &mut slips {
        let on = |uv: Vec2, over: f32| in_the_picture(sheet, uv, over, aspect);
        let (at, text, colour) = match *slip {
            _ if !up => (Vec2::ZERO, String::new(), WORDS),
            Slip::Finger => {
                let laid = view.finger.as_ref().filter(|_| held.laid);
                let text = laid.map_or(&view.over, |finger| &finger.words);
                let colour = if laid.is_some() { GOLD } else { WORDS };
                (on(held.finger, held.over), text.clone(), colour)
            }
            Slip::Answer => match held.answer.as_ref().filter(|_| held.reach > 0.9) {
                Some(answer) => {
                    let uv = rig::uv_of(answer.point.x as f32, answer.point.z as f32);
                    let text = format!("{}: {}", answer.who, answer.place);
                    (on(on_the_sheet(uv), 0.03), text, GOLD)
                }
                None => (Vec2::ZERO, String::new(), GOLD),
            },
            Slip::Piece(k) => match view.meetings.get(k) {
                Some(meeting) if k < PIECES => {
                    let here = |other: &&MeetingView| other.place == meeting.place;
                    let first = view.meetings[..k].iter().all(|other| !here(&other));
                    let all = view.meetings.iter().filter(here);
                    let lines: Vec<_> = all.map(|m| format!("{} · {}", m.who, m.when)).collect();
                    let text = if first {
                        lines.join("\n")
                    } else {
                        String::new()
                    };
                    (on(on_the_sheet(piece_at(meeting)), 0.0), text, WORDS)
                }
                _ => (Vec2::ZERO, String::new(), WORDS),
            },
            Slip::Hint if chat.as_ref().is_some_and(|chat| chat.open) => {
                (Vec2::ZERO, String::new(), QUIET)
            }
            Slip::Hint => {
                let readers = view.readers.iter().filter_map(|id| {
                    let id = actor_id_from_sim(id);
                    let actor = mirror.as_ref()?.actor(&id)?;
                    Some(actor.name_for_player.as_str())
                });
                let readers: Vec<&str> = readers.collect();
                (Vec2::new(50.0, 100.0), hint(&readers), QUIET)
            }
        };
        // A place out of the picture has no words in it, and words at the rim stay inside.
        let seen = at.cmpge(Vec2::splat(-2.0)).all() && at.cmple(Vec2::splat(102.0)).all();
        let shown = !text.is_empty() && seen;
        visibility.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        let at = at.clamp(Vec2::new(7.0, 6.0), Vec2::new(93.0, 100.0));
        let (left, top) = (percent(at.x), percent(at.y));
        if node.left != left || node.top != top {
            (node.left, node.top) = (left, top);
        }
        for &child in children {
            if let Ok((mut written, mut ink)) = words.get_mut(child) {
                if written.0 != text {
                    written.0.clone_from(&text);
                }
                ink.set_if_neq(TextColor(colour));
            }
        }
    }
}

#[cfg(test)]
mod tests;
