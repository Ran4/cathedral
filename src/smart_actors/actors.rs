//! Snapshot-driven smart-actor presentation.
//!
//! The engine owns identities, inventory, and offers.  Entities in this
//! module are a disposable visual projection: actor roots (and their puppet
//! bodies, labels and anchors) are created, updated, or removed only to match
//! the current `WorldMirror`. Carried and offered item props live in
//! `super::hands` (npc_bodies M2).

use std::collections::{HashMap, HashSet};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use bevy::mesh::MeshTag;
use bevy::prelude::*;
use cathedral_sim::MOVEMENT_TICK_SECONDS;

use crate::{controller::PlayerCamera, fonts::CathedralFonts, ground::Land};

use super::body::averted_gaze::{LANTHORN, Visitors, clear_lanthorn_at};
use super::body::figures::ClothesMaterial;
use super::body::firelight::FireLit;
use super::body::wall_rest::Idler;
use super::model::{ActorControl, ActorId, MovementInbox, WorldMirror};
use super::name_sight::{Between, NameSight, Sign};
use super::targeting::{ActorFocus, ActorTarget};
use super::{HEARING_RADIUS_M, SmartActorRuntime};

pub(super) const NAME_ANCHOR_Y: f32 = 0.9;
const MAX_NAME_LABEL_DISTANCE_M: f32 = 35.0;
const FULL_STRANGER_NAME_LABEL_DISTANCE_M: f32 = 8.0;
const MAX_STRANGER_NAME_LABEL_DISTANCE_M: f32 = 15.0;
/// Where over a label the place of the name is, from its corner. The label is 108 pixels wide.
const NAME_LABEL_ANCHOR: Vec2 = Vec2::new(54.0, 34.0);
const NAME_LABEL_BACKGROUND_ALPHA: f32 = 0.78;
const NAME_LABEL_SHADOW_ALPHA: f32 = 0.75;
const MAX_VISIBLE_NAME_LABELS: usize = 20;
/// Only who is near has a label at all. It is made this much further off than a name is seen, so
/// that it is ready before anybody sees it, and it goes at the second distance.
const LABEL_AHEAD_M: f32 = 3.0;
const LABEL_KEPT_M: f32 = 45.0;
/// Draw order for the two label layers. These were the labels' own `ZIndex`es
/// while each was a UI root; they moved to the layers so the sorted root list
/// puts the whole group exactly where the individual labels used to sit.
const NAME_LABEL_Z_INDEX: i32 = 4;
const THINKING_INDICATOR_Z_INDEX: i32 = 5;
const THINKING_INDICATOR_WIDTH_PX: f32 = 38.0;
const THINKING_INDICATOR_HEAD_OFFSET_PX: f32 = 68.0;
const THINKING_DOT_STEP_SECONDS: f32 = 0.32;
pub(super) const SPEECH_ANCHOR_Y: f32 = 1.35;

/// Marker for an NPC root projected from the authoritative snapshot.
#[derive(Component, Debug)]
pub struct ActorView;

/// Per-mover interpolation state for [`drive_npc_bodies`].
///
/// The engine steps movers on a fixed [`MOVEMENT_TICK_SECONDS`] slice and ships
/// each new pose on the hot channel; this carries the previous and current
/// samples so the body sweeps smoothly between them at render rate rather than
/// snapping 20 times a second. `t0` is the host `elapsed_secs_f64()` at which
/// `current` was last set, and `seq` mirrors the inbox sample's so a re-read of
/// the same tick does not restart the sweep. Only movers carry it; it is
/// inserted lazily on their first sample.
#[derive(Component, Debug)]
pub struct NpcMotion {
    previous: Vec3,
    current: Vec3,
    prev_yaw: f32,
    cur_yaw: f32,
    t0: f64,
    seq: u64,
}

/// The world-space attachment point for an actor's speech bubble.
///
/// The ID makes the anchor directly discoverable without walking its hierarchy.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct SpeechAnchor(pub ActorId);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub(crate) struct NameAnchor(pub(super) ActorId);

/// Beside the [`NameAnchor`]: how many bodies were made before this one. While one of two names on
/// top of each other fades, that of whoever came last lies over the other.
#[derive(Component, Debug)]
pub(crate) struct LabelOrder(i32);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActorNameLabel(pub(super) ActorId);

/// Small animated thought bubble above whoever is thinking. That is one at a time, so there is one.
#[derive(Component, Debug)]
pub(crate) struct ThinkingIndicator;

/// The single parent every [`ActorNameLabel`] hangs from.
#[derive(Component, Debug)]
pub(crate) struct NameLabelLayer;

/// The parent of the [`ThinkingIndicator`].
#[derive(Component, Debug)]
pub(crate) struct ThinkingIndicatorLayer;

/// For measuring only, and nothing looks different: with `CATHEDRAL_ALL_LABELS=1` everybody in the
/// city has a name and three dots on the screen, hidden, and so has every box of the area debug
/// layer, as before. Bevy lays out all of them anew in every frame, seen or not.
pub(super) fn labels_for_everybody() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = std::env::var_os("CATHEDRAL_ALL_LABELS").is_some();
        if asked {
            info!("[labels] CATHEDRAL_ALL_LABELS: a hidden name and three dots for everybody");
        }
        asked
    })
}

/// The one full-viewport, invisible container a whole class of actor labels
/// hangs from, created on first use and remembered in `slot`.
///
/// Bevy prices its UI *per root*, and none of that price respects
/// `Visibility`: `propagate_ui_target_cameras` re-inserts two `Propagate`
/// components on every root every frame (which then re-flags `Inherited` on
/// every root again), `ui_stack_system` re-sorts the whole root list, and
/// `ui_layout_system` runs a separate taffy root layout *and* a recursive
/// geometry walk per root. One root per actor made that a ~1,000-root bill
/// every frame for labels that are hidden almost all of the time.
///
/// It prices every node as well, a fifth of a microsecond in the layout alone. So only who is near
/// has a label ([`position_actor_name_labels`]).
///
/// Hanging them off two layers leaves two roots and changes nothing else. The
/// layer is absolutely positioned at the origin and sized to the viewport, so
/// an absolutely positioned child resolves its `left`/`top` against exactly
/// the rect it used to resolve them against as a root; and the layer carries
/// the `ZIndex` its children used to carry, so the group lands in the same
/// place in the sorted root list as before, relative to every other UI root.
fn label_layer(
    commands: &mut Commands,
    slot: &mut Option<Entity>,
    marker: impl Bundle,
    name: &'static str,
    z_index: i32,
) -> Entity {
    if let Some(entity) = *slot {
        return entity;
    }
    let entity = commands
        .spawn((
            marker,
            Name::new(name),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            // The layer covers the whole screen, and `bevy_ui`'s picking
            // backend treats a node with no `Pickable` as blocking everything
            // beneath it, so without this it would swallow every pointer hit
            // in the game. (`Interaction`, which the menus actually read, comes
            // from `ui_focus_system` and keys on `FocusPolicy`, which `Node`
            // requires and which defaults to `Pass` — so the buttons are safe
            // either way. This keeps the backend honest too.)
            Pickable::IGNORE,
            ZIndex(z_index),
        ))
        .id();
    *slot = Some(entity);
    entity
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActorOutfit(pub(super) ActorId);

/// The clothes of every body: the cloth itself, and the number that dyes it. Those within the
/// Hungry Ox wear others, and get their own back when they go.
type OutfitParts<'w, 's> = Query<
    'w,
    's,
    (
        &'static ActorOutfit,
        &'static mut MeshTag,
        &'static mut MeshMaterial3d<ClothesMaterial>,
    ),
    Without<FireLit<ClothesMaterial>>,
>;

/// Reconciles stationary NPC roots, primitive bodies, anchors, and what the name labels say.
///
/// Player-controlled records are represented by the controller's existing root
/// and therefore never get a duplicate primitive body here.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn reconcile_actor_views(
    mut commands: Commands,
    mirror: Res<WorldMirror>,
    body_assets: Res<super::body::BodyAssets>,
    fonts: Option<Res<CathedralFonts>>,
    margin: Option<Res<crate::city::CutMarginProfile>>,
    land: Land,
    mut roots: Query<(Entity, &ActorId, &mut Transform, Has<Idler>), With<ActorView>>,
    mut labels: Query<(Entity, &ActorNameLabel, &mut Text)>,
    mut outfits: OutfitParts,
    mut faces: Query<
        (
            &super::body::ActorFace,
            (
                &mut MeshMaterial3d<StandardMaterial>,
                &mut super::body::heads::HeadForm,
                &mut Mesh3d,
            ),
        ),
        Without<FireLit<StandardMaterial>>,
    >,
    // The two UI layers the labels hang from. They are created on the frame
    // the first actor appears rather than at startup, because this module
    // owns no `Startup` system of its own; `Commands::spawn` reserves the
    // entity immediately, so the children queued right after it in this same
    // frame attach cleanly.
    mut name_layer: Local<Option<Entity>>,
    mut indicator_layer: Local<Option<Entity>>,
    mut bodies_made: Local<i32>,
) {
    let _span = crate::perf::span(crate::perf::Probe::ActorViews);
    // Snapshots replace the mirror at most ~10×/s (revision bumps); between
    // them nothing below can produce a different result, and running anyway
    // costs two N-entry maps plus a whole-cast Transform pass per frame.
    if !mirror.is_changed() {
        return;
    }
    let actor_snapshots: Vec<_> = mirror
        .actors()
        .filter(|actor| actor.control == ActorControl::Llm)
        .collect();
    let desired_ids: HashSet<_> = actor_snapshots
        .iter()
        .map(|actor| actor.id.clone())
        .collect();
    let desired_by_id: HashMap<_, _> = actor_snapshots
        .iter()
        .map(|actor| (actor.id.clone(), *actor))
        .collect();

    let name_font = label_font(fonts.as_deref());
    let pavement = land.y(LANTHORN);
    let mut existing_ids = HashSet::new();
    for (entity, actor_id, mut transform, resident) in &mut roots {
        if let Some(actor) = desired_by_id.get(actor_id) {
            existing_ids.insert(actor_id.clone());
            // A sparse resident update can follow the first appearance.
            if !resident && actor.resident.is_some() {
                commands.entity(entity).insert(Idler::default());
            }
            // The sim is flat: its positions ride the nav plane, and the Cut's
            // raised margin (`the_cut_kerb.md` M3) exists only as a
            // ground-height function. The projection is where feet meet drawn
            // ground, so the lift is applied here — the authoritative
            // position, hearing ranges and every sim distance stay planar.
            let mut translation = clear_lanthorn_at(pavement, actor_id, actor.position_m.into());
            translation.y += super::body::seated::floor_lift(actor_id, translation);
            if let Some(profile) = margin.as_ref() {
                translation.y += profile.ground_lift(translation.x, translation.z);
            }
            // The render is the only place the player can read the sound
            // witness rule from: if the sim thinks an NPC faces away and the
            // body faces the player, the rule is unlearnable.
            let rotation = Quat::from_rotation_y(actor.facing_yaw);
            // Compare before writing: a `Mut` deref flags the root changed and
            // re-propagates the whole puppet subtree even for identical values.
            if transform.translation != translation
                || transform.rotation != rotation
                || transform.scale != Vec3::ONE
            {
                transform.translation = translation;
                transform.rotation = rotation;
                transform.scale = Vec3::ONE;
            }
        } else {
            // This path is reached only because the authoritative projection no
            // longer contains the actor.
            commands.entity(entity).despawn();
        }
    }

    for actor in actor_snapshots {
        if existing_ids.contains(&actor.id) {
            continue;
        }
        let names = label_layer(
            &mut commands,
            &mut name_layer,
            NameLabelLayer,
            "Actor name labels",
            NAME_LABEL_Z_INDEX,
        );
        let first = indicator_layer.is_none();
        let indicators = label_layer(
            &mut commands,
            &mut indicator_layer,
            ThinkingIndicatorLayer,
            "Actor thinking indicators",
            THINKING_INDICATOR_Z_INDEX,
        );
        if first {
            let dots = thinking_indicator(indicators, name_font.clone());
            commands.spawn((ThinkingIndicator, dots));
        }
        let order = LabelOrder(*bodies_made);
        *bodies_made += 1;
        if labels_for_everybody() {
            let font = name_font.clone();
            spawn_name_label(&mut commands, names, font, actor, order.0, None, None);
            commands.spawn(thinking_indicator(indicators, name_font.clone()));
        }
        spawn_actor(&mut commands, &body_assets, actor, order, pavement);
    }

    for (entity, label, mut text) in &mut labels {
        if let Some(actor) = desired_by_id.get(&label.0) {
            let nameplate_text = actor_nameplate_text(actor);
            if text.0 != nameplate_text {
                text.0 = nameplate_text.to_owned();
            }
        } else if !desired_ids.contains(&label.0) {
            commands.entity(entity).despawn();
        }
    }

    // Appearance hot-swap: the body in its clothes carries the actor's dyes;
    // the head carries its face, and with it its shape. The other meshes
    // (headgear, the class of dress, build) are spawn-time — appearances never
    // restructure after creation today.
    for (outfit, mut dyes, mut cloth) in &mut outfits {
        if let Some(actor) = desired_by_id.get(&outfit.0) {
            let desired = body_assets.clothes(&actor.appearance);
            dyes.set_if_neq(desired.0);
            cloth.set_if_neq(desired.1);
        }
    }
    for (face, head) in &mut faces {
        if let Some(actor) = desired_by_id.get(&face.actor) {
            face.refresh(&mut commands, head, &body_assets, &actor.appearance);
        }
    }
}

/// Interpolates the walking NPCs between the engine's 20 Hz movement samples.
///
/// The sim is the authoritative mover: it ships one [`MotionSample`](super::model::MotionSample)
/// per [`MOVEMENT_TICK_SECONDS`] tick on the hot channel ([`MovementInbox`]).
/// Reusing the player controller's global 120 Hz `Time<Fixed>` would fight it,
/// so this does its own two-sample interpolation over the known tick window: as
/// each fresh sample arrives it becomes `current` and the old one `previous`,
/// and the body lerps between them by `t = (now - t0) / tick`, clamped to
/// `[0, 1]`, so `t` sweeps 0→1 across each 50 ms window.
///
/// Runs after `reconcile_actor_views` (same `ReconcileMirror` set), which writes
/// a mover's *stale* snapshot position on every revision bump; this corrects it
/// the same frame. Only while the two channels describe the same walk, though:
/// a sample the snapshot has overruled — a teleport, a re-entry at a gate — is
/// dropped from the inbox as that snapshot lands (`retire_superseded_movement`),
/// and the branch below forgets the half-finished sweep with it. (Which is why
/// this no longer skips a whole frame on an empty inbox: retiring samples is
/// exactly what empties it, and the sweeps left behind still have to go.)
/// Non-movers never appear in `MovementInbox`, so they are left to reconcile.
/// Children (body parts, labels) ride the root automatically. This only moves
/// and turns the root; `speed`/`gait_phase` are deliberately unread *here* — the
/// walk cycle they drive lives on the part transforms, in
/// `body::animate_body_pose` (npc_bodies M1), which keeps its own two-sample
/// history because this component's fields are private.
pub(crate) fn drive_npc_bodies(
    mut commands: Commands,
    time: Res<Time>,
    inbox: Res<MovementInbox>,
    margin: Option<Res<crate::city::CutMarginProfile>>,
    land: Land,
    mut loads: MessageReader<super::saving::WorldLoaded>,
    mut movers: Query<(Entity, &ActorId, &mut Transform, Option<&mut NpcMotion>), With<ActorView>>,
    mirror: Option<Res<WorldMirror>>,
    mut visitors: Local<Visitors>,
) {
    let _span = crate::perf::span(crate::perf::Probe::ActorViews);
    let now = time.elapsed_secs_f64();
    // A loaded world puts everyone where it has them: a sweep from where the
    // replaced world last had a walker would cross the city through walls.
    let snap = loads.read().count() > 0;
    visitors.begin(now, snap);
    visitors.pavement = land.y(LANTHORN);
    for (entity, actor_id, mut transform, motion) in &mut movers {
        let Some(sample) = inbox.0.get(actor_id) else {
            // Either a non-mover, who never had a sample, or somebody whose
            // sample the snapshot just overruled and `retire_superseded_movement`
            // removed. Reconcile has already placed them authoritatively this
            // frame, so the transform is right and the only thing left is to
            // forget the sweep that lost: kept, it would resume from the pose
            // they were teleported out of the moment they walk again.
            if motion.is_some() {
                commands.entity(entity).remove::<NpcMotion>();
            }
            visitors.standing(entity, actor_id, transform.translation, mirror.as_deref());
            continue;
        };
        match motion {
            // First sample: sweep from where reconcile last placed the body to
            // the sample, so the opening tick reads as a step, not a teleport.
            // Deferred insertion means there is nothing to interpolate this frame;
            // reconcile already owns the transform, so leave it be.
            None => {
                let start =
                    visitors.standing(entity, actor_id, transform.translation, mirror.as_deref());
                commands.entity(entity).insert(NpcMotion {
                    // The samples are flat sim positions, and the interpolated
                    // pose below gets the margin lift re-applied every frame —
                    // so the seed pose must be flat too, or a walker starting
                    // on the raised margin would be lifted twice. The root's
                    // XZ is reconcile's (authoritative), its y is the sim's.
                    // Keep both samples in engine space, even for a visitor
                    // already standing clear of the Lanthorn wall.
                    previous: start.with_y(sample.position.y),
                    current: sample.position,
                    prev_yaw: sample.facing_yaw,
                    cur_yaw: sample.facing_yaw,
                    t0: now,
                    seq: sample.seq,
                });
            }
            Some(mut motion) => {
                if snap || sample.seq != motion.seq {
                    motion.previous = motion.current;
                    motion.prev_yaw = motion.cur_yaw;
                    motion.current = sample.position;
                    motion.cur_yaw = sample.facing_yaw;
                    motion.t0 = now;
                    motion.seq = sample.seq;
                }
                if snap {
                    motion.previous = motion.current;
                    motion.prev_yaw = motion.cur_yaw;
                }
                let t = ((now - motion.t0) / MOVEMENT_TICK_SECONDS).clamp(0.0, 1.0) as f32;
                let mut translation =
                    visitors.walking(entity, actor_id, motion.previous, motion.current, t);
                // The motion samples are the sim's, which is flat; the Cut's
                // raised margin (M3) is applied at presentation, sampled at
                // the *interpolated* XZ so a walker takes a kerb-break ramp
                // as a slope rather than a 20 Hz staircase.
                if let Some(profile) = margin.as_ref() {
                    translation.y += profile.ground_lift(translation.x, translation.z);
                }
                if sample.swaddle_lift.is_some() {
                    translation.y += super::body::spare_shadow::runner_top(translation);
                } else {
                    translation.y += super::body::seated::floor_lift(actor_id, translation);
                }
                let rotation =
                    Quat::from_rotation_y(lerp_angle(motion.prev_yaw, motion.cur_yaw, t));
                // An arrived walker keeps its stale sample forever (the sim
                // sends no "stopped" tick); once t clamps to 1.0 the values
                // repeat every frame, so writing them again would keep the
                // whole subtree permanently dirty.
                if transform.translation != translation || transform.rotation != rotation {
                    transform.translation = translation;
                    transform.rotation = rotation;
                }
            }
        }
    }
    // Both eyes and both anchors must see the same final roots this frame.
    for (entity, p) in visitors.make_room() {
        if let Ok((_, _, mut transform, _)) = movers.get_mut(entity) {
            transform.translation.x = p.x;
            transform.translation.z = p.y;
        }
    }
}

/// Shortest-arc interpolation between two yaw angles (radians), so a mover
/// turning past ±π sweeps the short way round instead of unwinding the long way.
fn lerp_angle(from: f32, to: f32, t: f32) -> f32 {
    let mut delta = (to - from) % TAU;
    if delta > PI {
        delta -= TAU;
    } else if delta < -PI {
        delta += TAU;
    }
    from + delta * t
}

fn spawn_actor(
    commands: &mut Commands,
    body_assets: &super::body::BodyAssets,
    actor: &super::model::ActorSnapshot,
    order: LabelOrder,
    pavement: f32,
) {
    let actor_id = actor.id.clone();
    // M7: dither-fade the crowd out between 120 and 150 m
    // (`features/performance_improvements.md` item 8; see `body::crowd_fade`).
    // The fog already owns depth at that distance, and the name labels
    // self-cull far earlier.
    let fade = super::body::crowd_fade();
    let stature = actor.appearance.stature();
    let head_drop = super::body::head_drop(stature);
    // Lower the top of the focus volume with the head, keeping its base
    // at the feet. The root still owns the simulation's interaction range.
    let mut target = ActorTarget::default();
    target.center.y -= head_drop * 0.5;
    target.half_extents.y -= head_drop * 0.5;
    target.half_extents.x *= stature;
    target.half_extents.z *= stature;
    let mut at = clear_lanthorn_at(pavement, &actor_id, actor.position_m.into());
    at.y += super::body::seated::floor_lift(&actor_id, at);
    let root = commands
        .spawn((
            Name::new(format!("Smart actor: {}", actor.name_for_player)),
            actor_id.clone(),
            ActorView,
            target,
            Transform::from_translation(at).with_rotation(Quat::from_rotation_y(actor.facing_yaw)),
            Visibility::default(),
        ))
        .id();
    // The articulated puppet (npc_bodies M0). Its asymmetric silhouette and
    // headgear make the seeded facing_yaw readable — the render is how the
    // player learns the sound witness cone.
    let rig = super::body::spawn_body(
        commands,
        root,
        body_assets,
        &actor_id,
        &actor.appearance,
        &fade,
    );
    if actor.resident.is_some() {
        commands.entity(root).insert(Idler::default());
    }
    commands.entity(root).insert(rig).with_children(|root| {
        root.spawn((
            Name::new("Actor name anchor"),
            NameAnchor(actor_id.clone()),
            order,
            Transform::from_xyz(0.0, NAME_ANCHOR_Y - head_drop, 0.0),
        ));
        root.spawn((
            Name::new("Actor speech anchor"),
            SpeechAnchor(actor_id),
            Transform::from_xyz(0.0, SPEECH_ANCHOR_Y - head_drop, 0.0),
        ));
    });
}

fn label_font(fonts: Option<&CathedralFonts>) -> FontSource {
    fonts.map(CathedralFonts::display).unwrap_or_default()
}

/// The label of one actor. `at` is where its anchor is on the screen, if it is there. It is hidden
/// if it has no `opacity` yet.
fn spawn_name_label(
    commands: &mut Commands,
    name_layer: Entity,
    name_font: FontSource,
    actor: &super::model::ActorSnapshot,
    order: i32,
    at: Option<Vec2>,
    opacity: Option<f32>,
) {
    let nameplate_text = actor_nameplate_text(actor);
    let (text, background, shadow) = name_label_colors(opacity.unwrap_or(1.0));
    let [left, top] = at.map_or([Val::Auto; 2], name_label_corner);
    // UI text is projected from the world anchor each frame. Unlike Text2d it
    // is rendered by the existing 3D + UI feature set and always faces the eye.
    // It hangs from the shared layer rather than standing as its own UI root —
    // see `label_layer` for what a root costs per frame.
    commands.spawn((
        ChildOf(name_layer),
        Name::new(format!("Actor name: {nameplate_text}")),
        ActorNameLabel(actor.id.clone()),
        Text::new(nameplate_text),
        TextFont {
            font: name_font,
            font_size: FontSize::Px(18.0),
            ..default()
        },
        TextColor(text),
        TextLayout::justify(Justify::Center),
        TextShadow {
            color: shadow,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left,
            top,
            width: Val::Px(108.0),
            padding: UiRect::axes(Val::Px(5.0), Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(5.0)),
            ..default()
        },
        BackgroundColor(background),
        // Among the labels alone. The layer carries the order of the whole group.
        ZIndex(order),
        if opacity.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
    ));
}

/// Its text, what is behind that, and the shadow.
fn name_label_colors(opacity: f32) -> (Color, Color, Color) {
    (
        Color::linear_rgba(1.0, 1.0, 1.0, opacity),
        Color::srgba(0.025, 0.030, 0.040, NAME_LABEL_BACKGROUND_ALPHA * opacity),
        Color::linear_rgba(0.0, 0.0, 0.0, NAME_LABEL_SHADOW_ALPHA * opacity),
    )
}

/// Where the corner of a label goes for an anchor here on the screen.
fn name_label_corner(anchor: Vec2) -> [Val; 2] {
    (anchor - NAME_LABEL_ANCHOR).to_array().map(Val::Px)
}

fn thinking_indicator(indicator_layer: Entity, name_font: FontSource) -> impl Bundle {
    (
        ChildOf(indicator_layer),
        Name::new("Actor thinking indicator"),
        Text::new("..."),
        TextFont {
            font: name_font,
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(Color::srgb(0.10, 0.08, 0.045)),
        TextShadow::default(),
        TextLayout::justify(Justify::Center),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(THINKING_INDICATOR_WIDTH_PX),
            min_height: Val::Px(26.0),
            padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(13.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.96, 0.90, 0.72, 0.94)),
        Visibility::Hidden,
    )
}

/// Projects actor name anchors to screen space, producing billboarded labels. Only who
/// the player sees or has just talked with has one that is drawn.
///
/// It also makes the labels, for those who come near, and takes them away again. One that is made
/// here is laid out and drawn in the next frame, as is one that comes into sight. Without the
/// layer that they hang from, as in most tests, there are those that somebody else has made.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn position_actor_name_labels(
    mut commands: Commands,
    fonts: Option<Res<CathedralFonts>>,
    layers: Query<Entity, With<NameLabelLayer>>,
    time: Option<Res<Time>>,
    mirror: Res<WorldMirror>,
    doors: Option<Res<super::home_doors::HomeDoors>>,
    reflex: Option<Res<super::body::ReflexState>>,
    focus: Option<Res<ActorFocus>>,
    between: Between,
    mut sight: Local<NameSight>,
    land: Land,
    cameras: Query<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    anchors: Query<(&NameAnchor, &GlobalTransform, Option<&LabelOrder>)>,
    mut labels: Query<(
        Entity,
        &ActorNameLabel,
        &ComputedNode,
        &mut Node,
        &mut Visibility,
        &mut TextColor,
        &mut BackgroundColor,
        &mut TextShadow,
    )>,
) {
    let Ok((camera, camera_transform)) = cameras.single() else {
        for (_, _, _, _, mut visibility, _, _, _) in &mut labels {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
        }
        return;
    };
    // One pass, no per-actor allocation: only anchors inside the widest label
    // radius (a couple dozen in a crowd) are collected and sorted. Same
    // policy as `nearest_name_anchor_ids`, which the tests pin.
    let camera_position = camera_transform.translation();
    // The decks are asked about at the heights of the Bellfoot's own street.
    let bellfoot = Vec3::Y * land.y(vec2(37.5, -167.0));
    let mut nearest: Vec<(&ActorId, Vec3, bool, f32)> = Vec::new();
    let layer = layers.iter().next().filter(|_| !labels_for_everybody());
    // Those whose label stays, and those who are to have one.
    let mut kept: HashSet<&ActorId> = HashSet::new();
    let mut ready: Vec<(&ActorId, Vec3, i32)> = Vec::new();
    for (anchor, transform, order) in &anchors {
        let position = transform.translation();
        let distance_squared = camera_position.distance_squared(position);
        // The free distance test comes first and the mirror lookup and the
        // strangerhood string test are paid only by the couple of dozen
        // anchors that could possibly qualify — not by the whole cast, most of
        // which is hundreds of metres away. Same visible set either way.
        if distance_squared > LABEL_KEPT_M * LABEL_KEPT_M {
            continue;
        }
        if layer.is_some() {
            kept.insert(&anchor.0);
        }
        if distance_squared > (MAX_NAME_LABEL_DISTANCE_M + LABEL_AHEAD_M).powi(2) {
            continue;
        }
        let stranger = mirror
            .actor(&anchor.0)
            .is_some_and(actor_is_stranger_to_player);
        let reach = if stranger {
            MAX_STRANGER_NAME_LABEL_DISTANCE_M
        } else {
            MAX_NAME_LABEL_DISTANCE_M
        };
        if distance_squared <= (reach + LABEL_AHEAD_M).powi(2) {
            ready.push((&anchor.0, position, order.map_or(0, |order| order.0)));
        }
        if distance_squared > reach * reach
            || doors.as_ref().is_some_and(|doors| doors.hidden(&anchor.0))
        {
            continue;
        }
        // Test a handful of nearby anchors before the label cap. A name
        // behind the walk should not take a slot from someone in plain view.
        if crate::city::walk_hides_name(camera_position - bellfoot, position - bellfoot) {
            continue;
        }
        nearest.push((&anchor.0, position, stranger, distance_squared));
    }
    nearest.sort_unstable_by(|left, right| {
        left.3.total_cmp(&right.3).then_with(|| left.0.cmp(right.0))
    });
    // The walls are asked before the cap too, for the same reason. A test without a clock
    // has no fading.
    let (now, seconds) = time.map_or((0.0, f32::INFINITY), |time| {
        (time.elapsed_secs_f64(), time.delta_secs())
    });
    let people: Vec<(&ActorId, Vec3)> = nearest
        .iter()
        .map(|&(actor_id, position, ..)| (actor_id, position))
        .collect();
    let mut shown = sight.look(
        &people,
        seconds,
        |name| between.hides(camera_position, name),
        |id, already| {
            let focus = focus.as_ref().and_then(|focus| focus.actor.as_ref());
            let focus = focus.is_some_and(|actor| actor.actor_id == *id);
            let reflex = reflex.as_ref();
            reflex.is_some_and(|reflex| reflex.talks_with_player(id, focus, already, now))
        },
    );
    let aimed = focus.as_ref().and_then(|focus| focus.actor.as_ref());
    let aimed = aimed.map(|actor| &actor.actor_id);
    sight.thin_out(&people, &mut shown, seconds, aimed, |name| {
        // Behind the camera the depth is negative.
        let place = camera.world_to_ndc(camera_transform, name);
        place.is_some_and(|at| at.z > 0.0 && at.x.abs().max(at.y.abs()) < 1.0)
    });
    // How large every label is, by the last layout. One that has had none yet is in nobody's way.
    let labelled: HashMap<&ActorId, Vec2> = labels
        .iter()
        .map(|(_, label, laid_out, ..)| {
            let size = laid_out.size() * laid_out.inverse_scale_factor();
            (&label.0, size)
        })
        .collect();
    let picture = camera.logical_viewport_size().unwrap_or_default();
    let picture = Rect::from_corners(Vec2::ZERO, picture);
    let signs: Vec<Option<Sign>> = nearest
        .iter()
        .zip(&mut shown)
        .map(|(&(actor_id, position, stranger, squared), shown)| {
            if *shown <= 0.0 {
                return None;
            }
            let Ok(at) = camera.world_to_viewport(camera_transform, position) else {
                // Behind the player. Nor does it take one of the names that there are at most.
                *shown = 0.0;
                return None;
            };
            let size = labelled.get(actor_id).filter(|size| size.x > 0.0)?;
            let corner = at - NAME_LABEL_ANCHOR;
            let place = Rect::from_corners(corner, corner + *size);
            let distance_m = squared.sqrt();
            // Beside the picture it is in nobody's way.
            (!place.intersect(picture).is_empty()).then(|| Sign {
                place,
                distance_m,
                strength: name_label_opacity(distance_m, stranger),
            })
        })
        .collect();
    sight.make_way(&people, &signs, &mut shown, seconds);
    let visible: HashMap<&ActorId, (Vec3, bool, f32)> = nearest
        .iter()
        .zip(shown)
        .filter(|(_, shown)| *shown > 0.0)
        .take(MAX_VISIBLE_NAME_LABELS)
        .map(|((actor_id, position, stranger, _), shown)| {
            (*actor_id, (*position, *stranger, shown))
        })
        .collect();

    if let Some(layer) = layer {
        for (actor_id, position, order) in ready {
            if labelled.contains_key(actor_id) {
                continue;
            }
            let Some(actor) = mirror.actor(actor_id) else {
                continue;
            };
            let at = camera.world_to_viewport(camera_transform, position).ok();
            // Whoever is suddenly there has the name at once.
            let opacity = at.and(visible.get(actor_id)).map(|&(_, stranger, shown)| {
                name_label_opacity(camera_position.distance(position), stranger) * shown
            });
            let font = label_font(fonts.as_deref());
            spawn_name_label(&mut commands, layer, font, actor, order, at, opacity);
        }
    }

    for (
        entity,
        label,
        _,
        mut node,
        mut visibility,
        mut text_color,
        mut background_color,
        mut text_shadow,
    ) in &mut labels
    {
        if layer.is_some() && !kept.contains(&label.0) {
            commands.entity(entity).try_despawn();
            continue;
        }
        // Every write below is compare-guarded: most labels are
        // hidden on any given frame, and re-flagging their UI components
        // would keep taffy busy for nothing.
        let Some((world_position, stranger, shown)) = visible.get(&label.0).copied() else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        let Ok(viewport_position) = camera.world_to_viewport(camera_transform, world_position)
        else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };

        let [left, top] = name_label_corner(viewport_position);
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        let distance = camera_position.distance(world_position);
        let opacity = name_label_opacity(distance, stranger) * shown;
        let (text, background, shadow) = name_label_colors(opacity);
        if text_color.0 != text {
            text_color.0 = text;
        }
        if background_color.0 != background {
            background_color.0 = background;
        }
        if text_shadow.color != shadow {
            text_shadow.color = shadow;
        }
        if *visibility != Visibility::Inherited {
            *visibility = Visibility::Inherited;
        }
    }
}

/// Shows an animated ellipsis above the actor whose LLM request is in flight.
#[allow(clippy::too_many_arguments)]
pub(crate) fn update_thinking_indicators(
    time: Res<Time>,
    runtime: Res<SmartActorRuntime>,
    doors: Option<Res<super::home_doors::HomeDoors>>,
    cameras: Query<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    anchors: Query<(&NameAnchor, &GlobalTransform)>,
    between: Between,
    names: Query<(&ActorNameLabel, &Visibility), Without<ThinkingIndicator>>,
    mut indicators: Query<(&mut Text, &mut Node, &mut Visibility), With<ThinkingIndicator>>,
) {
    let Ok((camera, camera_transform)) = cameras.single() else {
        for (_, _, mut visibility) in &mut indicators {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
        }
        return;
    };
    let active_actor = runtime
        .thinking_actor()
        .filter(|id| !doors.as_ref().is_some_and(|doors| doors.hidden(id)));
    // At most one actor thinks at a time; only its anchor is worth resolving
    // (an N-entry map here cloned every actor id every frame).
    let active_position = active_actor.and_then(|actor_id| {
        anchors
            .iter()
            .find(|(anchor, _)| &anchor.0 == actor_id)
            .map(|(_, transform)| transform.translation())
            // Behind a wall the dots stay only by a name that does.
            .filter(|&at| {
                !between.hides(camera_transform.translation(), at)
                    || names.iter().any(|(name, visibility)| {
                        name.0 == *actor_id && *visibility != Visibility::Hidden
                    })
            })
    });
    let dots = thinking_dots(time.elapsed_secs());

    let active_position = active_position.filter(|&world_position| {
        thinking_indicator_in_range(camera_transform.translation(), world_position)
    });
    for (mut text, mut node, mut visibility) in &mut indicators {
        let Some(world_position) = active_position else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        let Ok(viewport_position) = camera.world_to_viewport(camera_transform, world_position)
        else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };

        if text.0 != dots {
            text.0 = dots.into();
        }
        let left = Val::Px(viewport_position.x - THINKING_INDICATOR_WIDTH_PX * 0.5);
        let top = Val::Px(viewport_position.y - THINKING_INDICATOR_HEAD_OFFSET_PX);
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        if *visibility != Visibility::Inherited {
            *visibility = Visibility::Inherited;
        }
    }
}

fn thinking_indicator_in_range(camera_position: Vec3, actor_position: Vec3) -> bool {
    camera_position.distance_squared(actor_position) <= HEARING_RADIUS_M * HEARING_RADIUS_M
}

fn thinking_dots(elapsed_seconds: f32) -> &'static str {
    match ((elapsed_seconds / THINKING_DOT_STEP_SECONDS) as u32) % 3 {
        0 => ".",
        1 => "..",
        _ => "...",
    }
}

fn name_label_opacity(distance_m: f32, stranger: bool) -> f32 {
    if stranger {
        stranger_name_label_opacity(distance_m)
    } else {
        1.0
    }
}

fn stranger_name_label_opacity(distance_m: f32) -> f32 {
    ((MAX_STRANGER_NAME_LABEL_DISTANCE_M - distance_m)
        / (MAX_STRANGER_NAME_LABEL_DISTANCE_M - FULL_STRANGER_NAME_LABEL_DISTANCE_M))
        .clamp(0.0, 1.0)
}

/// Test-only twin of the selection pass inlined in
/// `position_actor_name_labels` (which avoids the per-actor id clones this
/// map-based form needs): the tests pin the policy — per-actor radius, sort
/// by (distance, id), cap at `MAX_VISIBLE_NAME_LABELS`.
#[cfg(test)]
fn nearest_name_anchor_ids(
    camera_position: Vec3,
    anchor_positions: &HashMap<ActorId, Vec3>,
    is_stranger: impl Fn(&ActorId) -> bool,
) -> HashSet<ActorId> {
    let mut nearest: Vec<_> = anchor_positions
        .iter()
        .filter_map(|(actor_id, position)| {
            let distance_squared = camera_position.distance_squared(*position);
            // Same order as the system: cull on the wider radius first, then
            // ask whether this is a stranger and apply the tighter cut.
            if distance_squared > MAX_NAME_LABEL_DISTANCE_M * MAX_NAME_LABEL_DISTANCE_M {
                return None;
            }
            if is_stranger(actor_id)
                && distance_squared
                    > MAX_STRANGER_NAME_LABEL_DISTANCE_M * MAX_STRANGER_NAME_LABEL_DISTANCE_M
            {
                return None;
            }
            if crate::city::walk_hides_name(camera_position, *position) {
                return None;
            }
            Some((actor_id, distance_squared))
        })
        .collect();
    nearest.sort_unstable_by(|left, right| {
        left.1.total_cmp(&right.1).then_with(|| left.0.cmp(right.0))
    });
    nearest.truncate(MAX_VISIBLE_NAME_LABELS);
    nearest
        .into_iter()
        .map(|(actor_id, _)| actor_id.clone())
        .collect()
}

fn actor_is_stranger_to_player(actor: &super::model::ActorSnapshot) -> bool {
    actor
        .name_for_player
        .strip_prefix("a stranger (id ")
        .and_then(|name| name.strip_suffix(')'))
        .is_some_and(|id| id == actor.id.0)
}

fn actor_nameplate_text(actor: &super::model::ActorSnapshot) -> &str {
    if actor_is_stranger_to_player(actor) {
        "A stranger"
    } else {
        &actor.name_for_player
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use bevy::asset::{AssetApp, AssetPlugin};
    use bevy::camera::visibility::VisibilityRange;

    use super::*;
    use crate::smart_actors::model::{ActorControl, ActorSnapshot, Position, WorldSnapshot};

    #[test]
    fn lerp_angle_takes_the_short_way_round() {
        // A quarter turn is unambiguous.
        assert!((lerp_angle(0.0, FRAC_PI_2, 0.5) - FRAC_PI_2 / 2.0).abs() < 1e-6);
        // Endpoints are exact.
        assert!((lerp_angle(1.0, 2.0, 0.0) - 1.0).abs() < 1e-6);
        assert!((lerp_angle(1.0, 2.0, 1.0) - 2.0).abs() < 1e-6);
        // The seam: -0.9π to +0.9π is a 0.2π step across ±π, not a 1.8π unwind.
        // The short arc at t=0.5 lands just past ±π (equivalently ∓π), never 0.
        let mid = lerp_angle(-0.9 * PI, 0.9 * PI, 0.5);
        assert!(mid.abs() > 0.99 * PI, "took the long way: {mid}");
    }

    fn wide_camera() -> Camera {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};

        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(1920, 1080),
                    scale_factor: 1.,
                }),
                clip_from_view: Mat4::perspective_infinite_reverse_rh(
                    70_f32.to_radians(),
                    16. / 9.,
                    0.1,
                ),
                ..default()
            },
            ..default()
        }
    }

    #[test]
    fn a_name_disappears_behind_the_walk_and_returns_over_the_square() {
        // Use the actual projection pass, including changes back to visible on
        // the same UI entity. The camera always looks straight at the anchor.
        let mut app = App::new();
        app.init_resource::<WorldMirror>()
            .add_systems(Update, position_actor_name_labels);
        let id = ActorId("resident".into());
        let target = Vec3::new(18.64266, 1.81, -173.89162);
        let world = app.world_mut();
        let anchor = world
            .spawn((
                NameAnchor(id.clone()),
                GlobalTransform::from_translation(target),
            ))
            .id();
        let label = world
            .spawn((
                ActorNameLabel(id),
                Node::default(),
                Visibility::Hidden,
                TextColor::default(),
                BackgroundColor::default(),
                TextShadow::default(),
            ))
            .id();
        let camera = world
            .spawn((PlayerCamera, wide_camera(), GlobalTransform::default()))
            .id();
        let mut check = |eye: Vec3, name: Vec3, expected: Visibility| {
            let at = Transform::from_translation(eye).looking_at(name, Vec3::Y);
            app.world_mut()
                .entity_mut(camera)
                .insert(GlobalTransform::from(at));
            app.world_mut()
                .entity_mut(anchor)
                .insert(GlobalTransform::from_translation(name));
            app.update();
            assert_eq!(
                *app.world().get::<Visibility>(label).unwrap(),
                expected,
                "{eye}"
            );
        };
        use Visibility::{Hidden, Inherited};
        check(Vec3::new(41.4, 1.552, -175.86), target, Inherited);
        check(Vec3::new(41.4, 10.262, -175.86), target, Hidden);
        check(Vec3::new(39.15, 10.262, -175.56), target, Hidden);
        check(Vec3::new(36.86, 10.262, -175.55), target, Hidden);
        check(Vec3::new(33.20, 10.262, -175.55), target, Inherited);
        check(Vec3::new(33.20, 1.552, -175.55), target, Inherited);
        check(
            Vec3::new(36.5, 10.262, -175.64),
            Vec3::new(36.5, 7.7, -173.),
            Inherited,
        );
        // From the crossing, a ground-level anchor is behind the second
        // timber tread, then in the open after a few steps to the side.
        let across = Vec3::new(24.125, 1.81, -171.125);
        check(Vec3::new(37.5, 5.752, -167.), across, Hidden);
        check(Vec3::new(33.702_732, 5.752, -167.), across, Inherited);
        // Identical ray in a different street crosses no such walk.
        let other = Vec3::X * 100.;
        check(
            Vec3::new(41.4, 10.262, -175.86) + other,
            target + other,
            Inherited,
        );
    }

    #[test]
    fn name_labels_stop_at_the_label_radius() {
        let far = MAX_NAME_LABEL_DISTANCE_M;
        let anchors = HashMap::from([
            (ActorId("near".into()), Vec3::new(0.0, 0.0, far - 1.0)),
            (ActorId("boundary".into()), Vec3::new(0.0, 0.0, far)),
            (ActorId("far".into()), Vec3::new(0.0, 0.0, far + 0.01)),
        ]);

        let visible = nearest_name_anchor_ids(Vec3::ZERO, &anchors, |_| false);

        assert!(visible.contains(&ActorId("near".into())));
        assert!(visible.contains(&ActorId("boundary".into())));
        assert!(!visible.contains(&ActorId("far".into())));
    }

    #[test]
    fn stranger_name_labels_stop_after_fifteen_metres() {
        let anchors = HashMap::from([
            (
                ActorId("known".into()),
                Vec3::new(0.0, 0.0, MAX_NAME_LABEL_DISTANCE_M - 1.0),
            ),
            (ActorId("near".into()), Vec3::new(0.0, 0.0, 14.99)),
            (ActorId("boundary".into()), Vec3::new(0.0, 0.0, 15.0)),
            (ActorId("far".into()), Vec3::new(0.0, 0.0, 15.01)),
        ]);
        let strangers = HashSet::from([
            ActorId("near".into()),
            ActorId("boundary".into()),
            ActorId("far".into()),
        ]);

        let visible = nearest_name_anchor_ids(Vec3::ZERO, &anchors, |id| strangers.contains(id));

        assert!(visible.contains(&ActorId("known".into())));
        assert!(visible.contains(&ActorId("near".into())));
        assert!(visible.contains(&ActorId("boundary".into())));
        assert!(!visible.contains(&ActorId("far".into())));
    }

    #[test]
    fn stranger_name_labels_fade_linearly_from_fifteen_to_eight_metres() {
        assert_eq!(stranger_name_label_opacity(7.0), 1.0);
        assert_eq!(stranger_name_label_opacity(8.0), 1.0);
        assert_eq!(stranger_name_label_opacity(11.5), 0.5);
        assert_eq!(stranger_name_label_opacity(15.0), 0.0);
        assert_eq!(stranger_name_label_opacity(16.0), 0.0);
    }

    #[test]
    fn name_labels_are_limited_to_the_nearest_twenty_people() {
        let anchors: HashMap<_, _> = (1..=25)
            .map(|distance| {
                (
                    ActorId(format!("actor-{distance:02}")),
                    Vec3::new(distance as f32, 0.0, 0.0),
                )
            })
            .collect();

        let visible = nearest_name_anchor_ids(Vec3::ZERO, &anchors, |_| false);

        assert_eq!(visible.len(), 20);
        for distance in 1..=20 {
            assert!(visible.contains(&ActorId(format!("actor-{distance:02}"))));
        }
        for distance in 21..=25 {
            assert!(!visible.contains(&ActorId(format!("actor-{distance:02}"))));
        }
    }

    #[test]
    fn stranger_nameplates_hide_the_actor_id() {
        let actor = ActorSnapshot {
            resident: None,
            id: ActorId("pv3k4b".into()),
            name_for_player: "a stranger (id pv3k4b)".into(),
            control: ActorControl::Llm,
            position_m: Position::new(0.0, 0.91, 0.0).unwrap(),
            facing_yaw: 0.0,
            appearance: Default::default(),
            holds: vec![],
            active_gesture: None,
            statuses: Vec::new(),
            pockets: Vec::new(),
        };

        assert!(actor_is_stranger_to_player(&actor));
        assert_eq!(actor_nameplate_text(&actor), "A stranger");
    }

    #[test]
    fn thinking_ellipsis_animates_through_three_steps() {
        assert_eq!(thinking_dots(0.0), ".");
        assert_eq!(thinking_dots(THINKING_DOT_STEP_SECONDS), "..");
        assert_eq!(thinking_dots(THINKING_DOT_STEP_SECONDS * 2.0), "...");
        assert_eq!(thinking_dots(THINKING_DOT_STEP_SECONDS * 3.0), ".");
    }

    #[test]
    fn thinking_indicator_uses_the_conversation_radius() {
        assert!(thinking_indicator_in_range(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, HEARING_RADIUS_M)
        ));
        assert!(!thinking_indicator_in_range(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, HEARING_RADIUS_M + 0.01)
        ));
    }

    /// The M0 contract: every LLM actor grows one articulated puppet whose
    /// parts are all fade-carrying shared-handle meshes, `ActorView` stays
    /// root-only, and the whole crowd draws from a bounded material set.
    #[test]
    fn puppet_rig_spawns_bounded_shared_parts() {
        use crate::smart_actors::body::{BodyRig, BodySide, HandAnchor};
        use cathedral_sim::{AppearanceSnapshot, Headgear, OutfitClass};

        let mut mirror = WorldMirror::default();
        let actor = |id: &str, appearance: AppearanceSnapshot| ActorSnapshot {
            resident: None,
            id: ActorId(id.into()),
            name_for_player: id.into(),
            control: ActorControl::Llm,
            position_m: Position::new(0.0, 0.91, 112.0).unwrap(),
            facing_yaw: 0.0,
            appearance,
            holds: vec![],
            active_gesture: None,
            statuses: Vec::new(),
            pockets: Vec::new(),
        };
        mirror
            .replace_snapshot(WorldSnapshot {
                world_revision: 1,
                player_id: ActorId("player".into()),
                actors: vec![
                    // Bare-headed default: body, head and two hands.
                    actor("plain", AppearanceSnapshot::default()),
                    // Helmed watch: one mesh more, of iron.
                    actor(
                        "watch",
                        AppearanceSnapshot {
                            outfit: OutfitClass::Watch,
                            headgear: Headgear::KettleHelm,
                            palette_seed: 0xDEAD_BEEF,
                            ..Default::default()
                        },
                    ),
                    // A half-height rig still shares the cloth hood.
                    actor(
                        "cleric",
                        AppearanceSnapshot {
                            stature_pct: Some(50),
                            outfit: OutfitClass::Cleric,
                            headgear: Headgear::Hood,
                            palette_seed: 7,
                            ..Default::default()
                        },
                    ),
                    ActorSnapshot {
                        resident: None,
                        id: ActorId("player".into()),
                        name_for_player: "You".into(),
                        control: ActorControl::Player,
                        position_m: Position::new(0.0, 0.91, 95.0).unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                ],
                items: vec![],
                offers: vec![],
                road_carts: vec![],
                marks: Vec::new(),
                doors: Vec::new(),
            })
            .unwrap();

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(mirror)
            .add_systems(Startup, super::super::body::setup_body_assets)
            .add_systems(Update, reconcile_actor_views);
        app.update();

        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<Entity, With<ActorView>>()
                .iter(world)
                .count(),
            3,
            "ActorView stays root-only — the parts must not carry it"
        );
        let rigs: Vec<_> = world
            .query::<(&ActorId, &BodyRig)>()
            .iter(world)
            .map(|(id, rig)| (id.0.clone(), rig.headgear.is_some()))
            .collect();
        assert_eq!(rigs.len(), 3);
        for (id, has_headgear) in &rigs {
            assert_eq!(*has_headgear, id != "plain", "headgear mismatch for {id}");
        }

        // The child's labels and focus volume descend with the head.
        // A horizontal ray at the player's eyes should clear the child.
        for (id, target) in world.query::<(&ActorId, &ActorTarget)>().iter(world) {
            if id.0 == "cleric" {
                let top = 0.91 + target.center.y + target.half_extents.y;
                let bottom = 0.91 + target.center.y - target.half_extents.y;
                assert!((0.93..1.1).contains(&top) && bottom.abs() < 0.03);
            } else {
                assert_eq!(*target, ActorTarget::default());
            }
        }
        let child = ActorId("cleric".into());
        let name_y = world
            .query::<(&NameAnchor, &Transform)>()
            .iter(world)
            .find_map(|(anchor, t)| (anchor.0 == child).then_some(t.translation.y))
            .unwrap();
        let speech_y = world
            .query::<(&SpeechAnchor, &Transform)>()
            .iter(world)
            .find_map(|(anchor, t)| (anchor.0 == child).then_some(t.translation.y))
            .unwrap();
        assert!((1.0..1.1).contains(&(0.91 + name_y)));
        assert!((speech_y - name_y - (SPEECH_ANCHOR_Y - NAME_ANCHOR_Y)).abs() < 1e-5);

        let parts: Vec<_> = world
            .query::<(
                &Mesh3d,
                Option<&MeshMaterial3d<StandardMaterial>>,
                Option<&VisibilityRange>,
            )>()
            .iter(world)
            .map(|(mesh, material, fade)| {
                (
                    mesh.0.clone(),
                    material.map(|m| m.0.clone()),
                    fade.is_some(),
                )
            })
            .collect();
        // The body in its clothes, the head and two hands, and a hat if they wear one.
        assert_eq!(parts.len(), 4 + 5 + 5, "the per-actor part budget");
        assert!(
            parts.iter().all(|(_, _, fade)| *fade),
            "every mesh part carries the VisibilityRange fade"
        );
        let distinct_meshes: HashSet<_> = parts.iter().map(|(mesh, ..)| mesh.clone()).collect();
        let distinct_materials: HashSet<_> = parts
            .iter()
            .filter_map(|(_, material, _)| material.clone())
            .collect();
        // Three bodies, one sitter bare and covered, two hats and two hands.
        assert_eq!(distinct_meshes.len(), 3 + 2 + 2 + 2);
        // One face and its skin.
        assert_eq!(distinct_materials.len(), 2);
        let dyes: HashSet<u32> = world
            .query_filtered::<&MeshTag, With<ActorOutfit>>()
            .iter(world)
            .map(|tag| tag.0)
            .collect();
        assert_eq!(dyes.len(), 3, "everybody has dyes of their own");

        let hands: Vec<_> = world
            .query::<&HandAnchor>()
            .iter(world)
            .map(|anchor| anchor.side)
            .collect();
        assert_eq!(hands.len(), 6);
        assert_eq!(
            hands.iter().filter(|side| **side == BodySide::Left).count(),
            3
        );
    }

    #[test]
    fn stationary_actor_projection_reasserts_authoritative_spawn_positions() {
        let mut mirror = WorldMirror::default();
        let actor = |id: &str, name: &str, position_m: Position| ActorSnapshot {
            resident: None,
            id: ActorId(id.into()),
            name_for_player: name.into(),
            control: ActorControl::Llm,
            position_m,
            facing_yaw: 0.0,
            appearance: Default::default(),
            holds: vec![],
            active_gesture: None,
            statuses: Vec::new(),
            pockets: Vec::new(),
        };
        mirror
            .replace_snapshot(WorldSnapshot {
                world_revision: 1,
                player_id: ActorId("player".into()),
                actors: vec![
                    actor("cb947", "Conny", Position::new(0.0, 0.91, 112.0).unwrap()),
                    actor("sv3n1", "Sven", Position::new(-1.8, 0.91, 114.0).unwrap()),
                    actor("k0fb1", "Ilse", Position::new(1.8, 0.91, 114.0).unwrap()),
                    ActorSnapshot {
                        resident: None,
                        id: ActorId("player".into()),
                        name_for_player: "You".into(),
                        control: ActorControl::Player,
                        position_m: Position::new(0.0, 0.91, 95.0).unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                ],
                items: vec![],
                offers: vec![],
                road_carts: vec![],
                marks: Vec::new(),
                doors: Vec::new(),
            })
            .unwrap();

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(mirror)
            .add_systems(Startup, super::super::body::setup_body_assets)
            .add_systems(Update, reconcile_actor_views);
        app.update();

        {
            let world = app.world_mut();
            let dots = world
                .query_filtered::<&Visibility, With<ThinkingIndicator>>()
                .single(world)
                .expect("one set of dots for everybody");
            assert_eq!(*dots, Visibility::Hidden);
        }

        {
            let world = app.world_mut();
            let mut actors = world.query_filtered::<(&ActorId, &mut Transform), With<ActorView>>();
            let mut count = 0;
            for (id, mut transform) in actors.iter_mut(world) {
                count += 1;
                if id.0 == "sv3n1" {
                    assert_eq!(transform.translation, Vec3::new(-1.8, 0.91, 114.0));
                    transform.translation = Vec3::splat(999.0);
                }
            }
            assert_eq!(count, 3, "the player must not get a duplicate actor body");
        }

        // The projection is change-gated (2026-07 perf work): between
        // snapshots nothing re-runs it — that is what stops the whole cast
        // being re-flagged every frame — so authority reasserts on the next
        // mirror write, the same trigger a live snapshot arrival produces.
        app.world_mut()
            .resource_mut::<super::super::model::WorldMirror>()
            .set_changed();
        app.update();
        let world = app.world_mut();
        let mut actors = world.query_filtered::<(&ActorId, &Transform), With<ActorView>>();
        let sven = actors
            .iter(world)
            .find(|(id, _)| id.0 == "sv3n1")
            .expect("Sven actor view should remain present");
        assert_eq!(sven.1.translation, Vec3::new(-1.8, 0.91, 114.0));
    }

    /// Every label hangs from one of two shared layers, and never stands as a
    /// UI root of its own. Bevy's per-frame UI bill is priced per root and
    /// ignores `Visibility`, so a root per actor was ~1,000 root layouts,
    /// root sorts and `Propagate` re-inserts a frame for labels that are
    /// almost always hidden.
    #[test]
    fn actor_labels_hang_from_two_shared_layers_rather_than_a_root_each() {
        let actor = |id: &str, z: f32| ActorSnapshot {
            resident: None,
            id: ActorId(id.into()),
            name_for_player: id.into(),
            control: ActorControl::Llm,
            position_m: Position::new(0.0, 0.91, z).unwrap(),
            facing_yaw: 0.0,
            appearance: Default::default(),
            holds: vec![],
            active_gesture: None,
            statuses: Vec::new(),
            pockets: Vec::new(),
        };
        // The projection refuses a snapshot whose named player is not in its own
        // cast (`SnapshotError::UnknownPlayer`), so every revision carries one —
        // exactly as the sibling tests above do.
        let snapshot = |world_revision: u64, mut actors: Vec<ActorSnapshot>| {
            actors.push(ActorSnapshot {
                resident: None,
                id: ActorId("player".into()),
                name_for_player: "You".into(),
                control: ActorControl::Player,
                position_m: Position::new(0.0, 0.91, 95.0).unwrap(),
                facing_yaw: 0.0,
                appearance: Default::default(),
                holds: vec![],
                active_gesture: None,
                statuses: Vec::new(),
                pockets: Vec::new(),
            });
            WorldSnapshot {
                world_revision,
                player_id: ActorId("player".into()),
                actors,
                items: vec![],
                offers: vec![],
                road_carts: vec![],
                marks: Vec::new(),
                doors: Vec::new(),
            }
        };

        let mut mirror = WorldMirror::default();
        mirror
            .replace_snapshot(snapshot(
                1,
                vec![actor("cb947", 112.0), actor("sv3n1", 114.0)],
            ))
            .unwrap();

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(mirror)
            .add_systems(Startup, super::super::body::setup_body_assets)
            .add_systems(Update, reconcile_actor_views)
            .add_systems(
                PostUpdate,
                position_actor_name_labels.after(TransformSystems::Propagate),
            );
        let eye = Transform::from_xyz(0.0, 1.56, 105.0).looking_to(Vec3::Z, Vec3::Y);
        app.world_mut().spawn((PlayerCamera, wide_camera(), eye));
        app.update();

        // A later arrival joins the layers already standing — the layers are
        // created once, not once per spawning frame.
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(snapshot(
                2,
                vec![
                    // By id, as the engine sends them.
                    actor("cb947", 112.0),
                    actor("k0fb1", 116.0),
                    actor("sv3n1", 114.0),
                ],
            ))
            .unwrap();
        for _ in 0..3 {
            app.update();
        }

        let world = app.world_mut();
        let name_layer = world
            .query_filtered::<Entity, With<NameLabelLayer>>()
            .single(world)
            .expect("exactly one name-label layer");
        let indicator_layer = world
            .query_filtered::<Entity, With<ThinkingIndicatorLayer>>()
            .single(world)
            .expect("exactly one thinking-indicator layer");
        assert_ne!(name_layer, indicator_layer);

        let mut labels: Vec<_> = world
            .query::<(&ActorNameLabel, &ChildOf, &ZIndex)>()
            .iter(world)
            .map(|(label, parent, order)| (order.0, label.0.0.as_str(), parent.parent()))
            .collect();
        labels.sort();
        assert!(labels.iter().all(|(.., parent)| *parent == name_layer));
        let who: Vec<_> = labels.iter().map(|(_, id, _)| *id).collect();
        // Whoever came last lies on top.
        assert_eq!(who, ["cb947", "sv3n1", "k0fb1"]);

        let dots = world
            .query_filtered::<&ChildOf, With<ThinkingIndicator>>()
            .single(world)
            .expect("one set of dots for everybody");
        assert_eq!(dots.parent(), indicator_layer);

        // The layers inherit the draw order the labels used to carry, and must
        // not swallow the clicks of every UI element beneath them: a
        // full-screen node with no `Pickable` blocks the whole picking stack.
        for (entity, z_index) in [
            (name_layer, NAME_LABEL_Z_INDEX),
            (indicator_layer, THINKING_INDICATOR_Z_INDEX),
        ] {
            assert_eq!(world.get::<ZIndex>(entity).map(|z| z.0), Some(z_index));
            assert_eq!(world.get::<Pickable>(entity), Some(&Pickable::IGNORE));
            let node = world.get::<Node>(entity).expect("the layer is a UI node");
            assert_eq!(node.position_type, PositionType::Absolute);
            assert_eq!(node.left, Val::Px(0.0));
            assert_eq!(node.top, Val::Px(0.0));
            assert_eq!(node.width, Val::Percent(100.0));
            assert_eq!(node.height, Val::Percent(100.0));
            assert!(
                world.get::<ChildOf>(entity).is_none(),
                "the layer is the root"
            );
        }
    }

    #[test]
    fn only_who_is_near_has_a_label_and_it_is_ready_before_it_is_seen() {
        // Down the street from the player: a stranger, and Ilse, who has told her name.
        let person = |id: &str, name: &str, control| ActorSnapshot {
            resident: None,
            id: ActorId(id.into()),
            name_for_player: name.into(),
            control,
            position_m: Position::new(0.0, 0.91, 0.0).unwrap(),
            facing_yaw: 0.0,
            appearance: Default::default(),
            holds: vec![],
            active_gesture: None,
            statuses: Vec::new(),
            pockets: Vec::new(),
        };
        let mut mirror = WorldMirror::default();
        mirror
            .replace_snapshot(WorldSnapshot {
                world_revision: 1,
                player_id: ActorId("player".into()),
                actors: vec![
                    person("player", "You", ActorControl::Player),
                    person("k0fb1", "Ilse", ActorControl::Llm),
                    person("p006v", "a stranger (id p006v)", ActorControl::Llm),
                ],
                items: vec![],
                offers: vec![],
                road_carts: vec![],
                marks: Vec::new(),
                doors: Vec::new(),
            })
            .unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(mirror)
            .add_systems(Startup, super::super::body::setup_body_assets)
            .add_systems(Update, reconcile_actor_views)
            .add_systems(
                PostUpdate,
                position_actor_name_labels.after(TransformSystems::Propagate),
            );
        let camera = app
            .world_mut()
            .spawn((PlayerCamera, wide_camera(), Transform::default()))
            .id();
        // Whose label there is one frame later, so many metres away from both, and whether it is drawn.
        let mut from = |metres: f32| {
            let eye = Transform::from_xyz(0.0, 1.81, -metres).looking_to(Vec3::Z, Vec3::Y);
            app.world_mut().entity_mut(camera).insert(eye);
            app.update();
            let world = app.world_mut();
            let mut labels: Vec<_> = world
                .query::<(&ActorNameLabel, &Text, &TextColor, &Visibility, &Node)>()
                .iter(world)
                .map(|(_, text, color, visibility, node)| {
                    let (Val::Px(left), Val::Px(top)) = (node.left, node.top) else {
                        panic!("a label without a place");
                    };
                    // The two stand in the middle of the picture, also before they are seen.
                    assert!(Vec2::new(left, top).distance(Vec2::new(906.0, 506.0)) < 0.1);
                    let drawn = *visibility != Visibility::Hidden;
                    let opacity = name_label_opacity(metres, text.0 == "A stranger");
                    assert!(!drawn || (color.0.alpha() - opacity).abs() < 0.01);
                    (text.0.clone(), drawn)
                })
                .collect();
            labels.sort();
            labels
        };
        let ilse = |drawn| ("Ilse".to_string(), drawn);
        let stranger = |drawn| ("A stranger".to_string(), drawn);
        assert!(from(200.0).is_empty(), "the crowd of a whole city has none");
        assert!(from(39.0).is_empty());
        assert_eq!(from(37.0), [ilse(false)], "ready, and not seen yet");
        assert_eq!(from(34.0), [ilse(true)]);
        assert_eq!(from(17.0), [stranger(false), ilse(true)]);
        assert_eq!(from(10.0), [stranger(true), ilse(true)]);
        // Nobody who walks up and down at the edge has theirs made anew each time.
        assert_eq!(from(44.0), [stranger(false), ilse(false)]);
        assert!(from(46.0).is_empty());
        // Whoever is suddenly there has theirs as soon as those who had one all along.
        assert_eq!(from(10.0), [stranger(true), ilse(true)]);
    }
}
