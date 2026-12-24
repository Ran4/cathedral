//! Hands: carried and offered item props (`features/npc_bodies.md` §6, M2).
//!
//! The successor of the retired above-head offer fan. The first held
//! non-currency item rides the LEFT hand (firewood rests on the shoulder).
//! The oldest standing offer rides the RIGHT hand at the end of the extended arm
//! (`body.rs` L2 owns that arm), and the consent dance the sim already runs —
//! accept / decline / retract — plus the silent `sale` hand-over
//! choreography: a short prop flight between hands and a habit-tier nod or
//! head-shake. Everything here is presentation: props reconcile from the
//! authoritative snapshot exactly like the fan did (no command intent removes
//! one), and the flights are keyed on world events the sim already emitted.
//!
//! One reach here is not a hand-over at all: custody's grip
//! (`features/implemented/law_and_order.md` M4c). It borrows the same extended
//! arm, but it is a *state* rather than a beat — the hand stays on the
//! prisoner's upper arm, tracking them, until the law lets go.

use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{image::ImageAddressMode, prelude::*};
use cathedral_sim::custody::CUSTODY_REACH_M;
use cathedral_sim::nav::in_the_nave;

use super::body::idle_arms::AtPrayer;
use super::body::pillory;
use super::body::{self, BodyPoseState, BodyRig, BodySide, HandAnchor, OneShotGesture};
use super::custody::PlayerCustodyState;
use super::model::{
    ActorControl, ActorId, ActorSnapshot, ItemId, ItemSnapshot, MovementInbox, OfferSnapshot,
    WorldMirror,
};
use crate::city::bread_board::BreadBoard;
use crate::city::water::drips::Pails;
use crate::controller::{PhysicalPosition, PlayerController};

pub(super) mod pie_basket;
pub(super) mod procession;

/// Renna's drinking vessel stays at the house. No inventory id, sale
/// or transfer is involved. The round also owns the walk with it.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct HangmanAle(bool);

/// Like Gile's pot, these belong to the house. The round decides when
/// each regular has actually reached their place and stopped walking.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct OxDrinkers(pub(super) [bool; 2]);

impl OxDrinkers {
    pub(super) fn index(&self, id: &ActorId) -> Option<usize> {
        cathedral_sim::round::hungry_ox::REGULARS
            .iter()
            .position(|(who, _)| *who == id.0)
            .filter(|&i| self.0[i])
    }
}

pub(super) fn follow_ox(
    engine: NonSend<super::local_engine::LocalEngine>,
    mut guests: ResMut<OxDrinkers>,
) {
    let here = engine
        .world()
        .zip(engine.round())
        .map_or([false; 2], |(world, round)| round.ox_drinkers(world));
    guests.set_if_neq(OxDrinkers(here));
}

/// Whoever is in the nave of the Lanthorn is at prayer. They have put away what they carry
/// until they are outside again, but not what they hold out to somebody.
pub(super) fn follow_nave(
    mirror: Res<WorldMirror>,
    inbox: Res<MovementInbox>,
    mut at_prayer: ResMut<AtPrayer>,
) {
    if !mirror.is_changed() && !inbox.is_changed() {
        return;
    }
    for actor in mirror.actors() {
        // A walker's place in the snapshot is old. By that alone their things would come and
        // go on the threshold.
        let walked = inbox.0.get(&actor.id);
        let at: Vec3 = walked.map_or_else(|| actor.position_m.into(), |sample| sample.position);
        // The mothers have their arms full while they lift their children to the light.
        let lifts = walked.is_some_and(|sample| sample.swaddle_lift.is_some());
        let prays = !lifts && in_the_nave(at.x.into(), at.z.into());
        if prays && !at_prayer.0.contains(&actor.id) {
            at_prayer.0.insert(actor.id.clone());
        } else if !prays && at_prayer.0.contains(&actor.id) {
            at_prayer.0.remove(&actor.id);
        }
    }
}

#[derive(Component)]
pub(crate) struct LadlePot(Entity);

pub(super) fn follow_hangman(
    engine: NonSend<super::local_engine::LocalEngine>,
    mut ale: ResMut<HangmanAle>,
    mut duty: ResMut<pillory::Duty>,
) {
    let visit = engine
        .world()
        .and_then(|world| engine.round()?.hangman_at_ladle(world, world.current_time?));
    ale.set_if_neq(HangmanAle(visit.is_some()));
    let occupied = engine
        .world()
        .filter(|w| cathedral_sim::custody::pillory::occupied(w));
    duty.set_if_neq(pillory::Duty {
        day: occupied.and_then(|w| w.current_time).map(|t| t.day),
        serving: occupied
            .and_then(|w| engine.round()?.hangman_at_pillory(w))
            .is_some(),
        sounds: occupied.is_some_and(|w| w.sounds_enabled),
    });
}

/// How long a hand-over prop flies giver-hand → recipient-hand (§6: ~0.3 s).
const HANDOVER_FLIGHT_SECONDS: f64 = 0.3;
/// The flight's small upward arc, so a pass reads as a toss-and-take.
const FLIGHT_ARC_M: f32 = 0.12;
/// Prop offset below the hand anchor, so the item sits in the palm rather
/// than on the wrist.
pub(super) const PROP_IN_HAND_Y: f32 = -0.05;
/// Where a flight lands on an actor with no body (the player is a disembodied
/// camera): chest height over the mirror position.
const HANDLESS_HAND_HEIGHT_M: f32 = 0.35;
/// Where an untargeted "to anyone" offer aims: a point this far ahead.
const OPEN_OFFER_AHEAD_M: f32 = 1.5;
/// How far below the shoulder joint a hand lands when the law takes hold: the
/// top of the upper arm, which is where somebody actually grips you — not the
/// wrist, and not the chest a hand-over aims at (`law_and_order.md` M4c).
const GRIP_BELOW_SHOULDER_M: f32 = 0.10;
/// How far the pair may drift before a held arm gives up: an arm cannot follow
/// past its own length ([`CUSTODY_REACH_M`], with a pace of slack so an ordinary
/// step never flickers it).
///
/// A backstop only. Every ending of a grip says so — `let_go` for the hand,
/// `release` and `broke_free` for the whole custody — and this catches the pair
/// a message never reached: a body that stopped being rendered, or two people
/// simply walking apart between events.
pub(crate) const GRIP_BREAKS_AT_M: f32 = CUSTODY_REACH_M as f32 + 1.0;

/// A renderer-only prop occupying one hand.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct HeldProp {
    pub actor: ActorId,
    pub side: BodySide,
    pub item_id: ItemId,
    pub visual_key: String,
}

/// A well errand refills a need. Its temporary vessel has no item id
/// and cannot be offered or taken into a handover flight.
#[derive(Component)]
pub(super) struct DrawnPail(Entity);

/// A prop in flight between two hands after a hand-over event.
#[derive(Component, Debug, Clone)]
pub(crate) struct HandoverFlight {
    item_id: ItemId,
    to_actor: ActorId,
    visual_key: String,
    from: Transform,
    started_at: f64,
}

impl HandoverFlight {
    fn progress(&self, now: f64) -> f32 {
        ((now - self.started_at) / HANDOVER_FLIGHT_SECONDS) as f32
    }
}

/// Several unrelated kinds share the catalog's escape-hatch key. The four
/// authored small bundles are themselves generic. Never parse their names.
fn prop_key(item: &ItemSnapshot) -> &str {
    match (item.visual_key.as_str(), item.kind.as_str()) {
        ("generic", "tool" | "catch_half" | "holy_water" | "poop") => &item.kind,
        ("generic", _) => "bundle",
        ("writing_kit", "chalk_pen") => "chalk_pen",
        (key, _) => key,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CarryGrip {
    Palm,
    Handle,
    PieBasket,
    Shoulder,
}

fn carry_grip(key: &str) -> CarryGrip {
    match key {
        "firewood" => CarryGrip::Shoulder,
        "bucket" | "water_pail" | "basket" | "milk_can" | "cook_pot" => CarryGrip::Handle,
        _ => CarryGrip::Palm,
    }
}

/// One anchor and local transform for both a held item and a flight's landing.
/// The shoulder socket lives in torso space so it inherits the carrier's build,
/// stature, lean and stride without inheriting the arm's rotation.
fn attachment(rig: &BodyRig, side: BodySide, key: &str) -> (Entity, Transform) {
    let grip = carry_grip(key);
    if side == BodySide::Left && grip == CarryGrip::Shoulder {
        return (
            rig.torso,
            Transform::from_translation(body::LEFT_SHOULDER + Vec3::new(-0.055, 0.082, 0.030))
                .with_rotation(Quat::from_rotation_x(0.12)),
        );
    }
    let hand = match side {
        BodySide::Left => rig.left_hand,
        BodySide::Right => rig.right_hand,
    };
    let mut at = Transform::from_xyz(0.0, PROP_IN_HAND_Y, 0.0);
    match key {
        // The original props are already authored in the hand frame.
        "fish" | "copper_coin" | "coin" | "stew" | "ale_pot" | "cup" | "bowl" | "apple"
        | "candle" | "letter" | "page" | "book" => {}
        // Offer crosswise on the palm, clear of the giver's own shoulder.
        "firewood" => {
            at.rotation = body::level_in_hand(side, grip);
            at.translation += at.rotation * Vec3::Y * 0.093;
            at.rotation *= Quat::from_rotation_y(FRAC_PI_2);
        }
        "blanket" | "coat" => {
            at.rotation = body::level_in_hand(side, grip);
            // Straddle the wrist, with the longer loose end away from the ribs.
            at.translation += at.rotation * Vec3::new(0.0, 0.040, 0.080);
            if side == BodySide::Right {
                at.rotation *= Quat::from_rotation_y(PI);
            }
        }
        _ => at.rotation = body::level_in_hand(side, grip),
    }
    (hand, at)
}

/// One world event the hands choreograph, forwarded from the engine drain
/// (`process_engine_message`'s WorldEvent arm). The HUD toast text for these
/// events is produced there and stays untouched.
#[derive(Message, Debug, Clone)]
pub(crate) enum HandoverFeedback {
    /// `accept_offered_item`: the prop flies giver-hand → recipient-hand and
    /// the recipient nods.
    Accepted {
        giver: ActorId,
        recipient: ActorId,
        item: ItemId,
    },
    /// `decline_offer`: the decliner shakes their head; the giver's arm
    /// retracts on its own as the offer leaves the snapshot.
    Declined { decliner: ActorId, giver: ActorId },
    /// `sale`: the silent purchase — vendor arm pulse, prop flight,
    /// buyer nod. Same choreography, no standing offer behind it.
    StallSale {
        vendor: ActorId,
        buyer: ActorId,
        item: ItemId,
    },
    /// `grab` (`law_and_order.md` M4c): the only reach in this file that is not
    /// a beat. The holder's arm goes to the prisoner's upper arm and **stays**
    /// there, tracking them, for as long as the law has hold.
    TookHold { holder: ActorId, prisoner: ActorId },
    /// `release` / `broke_free`: every hand comes off at once. Both of the
    /// events that reach here end the custody itself, so there is no half-let-go
    /// to present.
    HandsOff { prisoner: ActorId },
    /// `let_go`: one hand comes off, and the custody usually stands — every
    /// clock-driven ending of a *grip* is this (the dead-man timer, the station
    /// cap, arriving at a station), and the sim's hold is refcounted per holder,
    /// so it drops that holder's arm and leaves any other officer's where it is.
    HandOff { holder: ActorId },
}

/// Who has a hand on whom, keyed on the holder — the presentation twin of the
/// sim's `CustodyRecord::holders` (`law_and_order.md` M4c).
///
/// Unlike every other hand state in this file it is fed by events rather than
/// reconciled from a snapshot, and that is forced: custody is projected to the
/// host for the **player** only ([`PlayerCustodyState`]), so an officer taking
/// hold of an NPC exists in no snapshot the mirror ever sees. The arm therefore
/// learns of a grip from the `grab` world event, and lets go on `let_go` (the
/// hand alone), on `release` or `broke_free` (the whole custody), or when the
/// two of them are simply too far apart to be holding each other
/// ([`GRIP_BREAKS_AT_M`]) — a backstop that an escort never reaches, because
/// `custody::follow_escorts` keeps the prisoner a pace behind the shoulder.
#[derive(Resource, Debug, Default)]
pub(crate) struct GripHolds {
    by_holder: HashMap<ActorId, ActorId>,
}

impl GripHolds {
    fn took_hold(&mut self, holder: &ActorId, prisoner: &ActorId) {
        self.by_holder.insert(holder.clone(), prisoner.clone());
    }

    /// Every hand off one person. A holder with no hand on anybody leaves the
    /// map entirely, so "is anybody being held" stays one `is_empty` call.
    fn hands_off(&mut self, prisoner: &ActorId) {
        self.by_holder.retain(|_, held| held != prisoner);
    }

    /// One hand off, whoever else still has hold. The twin of the sim's
    /// [`cathedral_sim::custody::Custody::let_go`], and the map is keyed on the
    /// holder for exactly this.
    fn hand_off(&mut self, holder: &ActorId) {
        self.by_holder.remove(holder);
    }

    fn is_empty(&self) -> bool {
        self.by_holder.is_empty()
    }
}

/// The shared item-prop meshes and palette (moved out of the offer fan).
#[derive(Resource)]
pub(crate) struct ItemPropAssets {
    models: HashMap<&'static str, Handle<Mesh>>,
    pie_cloth: Vec<Handle<Mesh>>,
    pub(super) painted: Handle<StandardMaterial>,
    ball_mesh: Handle<Mesh>,
    coin_mesh: Handle<Mesh>,
    generic_item_mesh: Handle<Mesh>,
    copper: Handle<StandardMaterial>,
    generic_item: Handle<StandardMaterial>,
    apple_red: Handle<StandardMaterial>,
    pale_wax: Handle<StandardMaterial>,
    parchment: Handle<StandardMaterial>,
}

/// Creates the bounded shared handles every hand prop draws from. The body
/// itself draws from [`super::body::BodyAssets`].
pub(crate) fn setup_item_prop_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let matte = |color: Color| StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.78,
        ..default()
    };

    commands.insert_resource(ItemPropAssets {
        models: models::build(&mut meshes),
        pie_cloth: models::pies::linen(&mut meshes),
        // Wool, wood and the rest, in grey. Each model brings its colours (`models::painted`).
        painted: materials.add(StandardMaterial {
            base_color_texture: Some(body::load_figure_texture(
                &asset_server,
                "textures/npc/things.ktx2".into(),
                ImageAddressMode::Repeat,
            )),
            perceptual_roughness: 0.88,
            reflectance: 0.3,
            ..default()
        }),
        ball_mesh: meshes.add(Sphere::new(1.0).mesh().uv(16, 10)),
        coin_mesh: meshes.add(Cylinder::new(0.20, 0.055)),
        generic_item_mesh: meshes.add(Cuboid::new(0.30, 0.30, 0.30)),
        copper: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.34, 0.12),
            metallic: 0.72,
            perceptual_roughness: 0.30,
            ..default()
        }),
        generic_item: materials.add(matte(Color::srgb(0.74, 0.66, 0.24))),
        apple_red: materials.add(matte(Color::srgb(0.62, 0.22, 0.14))),
        pale_wax: materials.add(matte(Color::srgb(0.85, 0.80, 0.62))),
        parchment: materials.add(matte(Color::srgb(0.82, 0.76, 0.60))),
    });
}

/// Spawns the prop hierarchy for one visual key under a fresh root and returns
/// it. Every mesh and material is shared. Every mesh carries the crowd fade
/// so a distant prop leaves the render with its owner.
fn spawn_prop_root(
    commands: &mut Commands,
    assets: &ItemPropAssets,
    name: String,
    visual_key: &str,
    transform: Transform,
) -> Entity {
    let fade = body::crowd_fade();
    let root = commands
        .spawn((Name::new(name), transform, Visibility::default()))
        .id();
    commands
        .entity(root)
        .with_children(|prop| match visual_key {
            "copper_coin" | "coin" => {
                prop.spawn((
                    Name::new("Coin"),
                    Mesh3d(assets.coin_mesh.clone()),
                    MeshMaterial3d(assets.copper.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2))
                        .with_scale(Vec3::splat(0.7)),
                    fade.clone(),
                ));
            }
            "stew" | "ale_pot" | "cup" | "bowl" => {
                // A squat cylinder standing in for a bowl, pot or cup.
                prop.spawn((
                    Name::new("Bowl of stew"),
                    Mesh3d(assets.coin_mesh.clone()),
                    MeshMaterial3d(assets.generic_item.clone()),
                    Transform::from_scale(Vec3::new(0.9, 0.7, 0.9)),
                    fade.clone(),
                ));
            }
            "apple" => {
                prop.spawn((
                    Name::new("Apple"),
                    Mesh3d(assets.ball_mesh.clone()),
                    MeshMaterial3d(assets.apple_red.clone()),
                    Transform::from_scale(Vec3::splat(0.05)),
                    fade.clone(),
                ));
            }
            "candle" => {
                // A thin upright stick of wax — the carried light of the
                // Wickmarket chandlers (unlit; lamplight stays the lamps' job).
                prop.spawn((
                    Name::new("Candle"),
                    Mesh3d(assets.coin_mesh.clone()),
                    MeshMaterial3d(assets.pale_wax.clone()),
                    Transform::from_scale(Vec3::new(0.12, 3.6, 0.12)),
                    fade.clone(),
                ));
            }
            "letter" | "page" | "book" => {
                // A flat parchment leaf on the palm.
                prop.spawn((
                    Name::new("Paper"),
                    Mesh3d(assets.generic_item_mesh.clone()),
                    MeshMaterial3d(assets.parchment.clone()),
                    Transform::from_scale(Vec3::new(0.75, 0.06, 1.0)),
                    fade.clone(),
                ));
            }
            _ => {
                // One vertex-coloured mesh per model, including its details.
                // An unfamiliar good can still travel as a wrapped parcel.
                let mesh = assets
                    .models
                    .get(visual_key)
                    .unwrap_or_else(|| &assets.models["bundle"]);
                prop.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(assets.painted.clone()),
                    Transform::IDENTITY,
                    fade.clone(),
                ));
            }
        });
    root
}

/// Meshes are built once, in metres relative to the grip. Each part supplies
/// its colour before merging so a tied load costs one mesh instance in a crowd.
pub(super) mod models {
    pub(super) mod pies;
    mod pillory;
    use super::body::{Caps, Ring, loft, merge_meshes};
    use bevy::{
        asset::RenderAssetUsages,
        camera::primitives::MeshAabb,
        mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
        prelude::*,
    };
    use std::{
        collections::HashMap,
        f32::consts::{FRAC_PI_2, PI, TAU},
    };

    /// A colour as it was new. `worn` washes it.
    pub(in crate::smart_actors) type Dye = [u8; 3];
    pub(in crate::smart_actors) const BARK: Dye = [111, 63, 38];
    pub(in crate::smart_actors) const OAK: Dye = [170, 108, 61];
    pub(in crate::smart_actors) const PINE: Dye = [196, 142, 84];
    const WILLOW: Dye = [206, 158, 92];
    const HEMP: Dye = [210, 165, 94];
    const SACKING: Dye = [163, 126, 81];
    pub(in crate::smart_actors) const LINEN: Dye = [233, 217, 180];
    const SOILED: Dye = [208, 192, 162];
    pub(in crate::smart_actors) const RED: Dye = [146, 52, 40];
    pub(in crate::smart_actors) const BLUE: Dye = [58, 92, 110];
    /// The cut end of a stick.
    const HEARTWOOD: Dye = [214, 176, 124];
    /// As pale as linen, but not woven: bone, tallow, chalk, foam and eggs.
    const BONE: Dye = [232, 216, 181];
    pub(in crate::smart_actors) const IRON: Dye = [63, 62, 62];
    const STEEL: Dye = [176, 184, 182];
    const BRASS: Dye = [188, 140, 70];

    /// The grey of the picture, over which a colour comes out as it is
    /// (`NEUTRAL` in scripts/figures/thing_paint.py).
    const NEUTRAL: u8 = 182;

    /// What a part is made of, and so which band of the picture it shows.
    #[derive(Clone, Copy)]
    enum Stuff {
        Cloth,
        Wood,
        Plain,
    }

    impl Stuff {
        fn of(dye: Dye) -> Self {
            match dye {
                RED | BLUE | LINEN | SOILED | HEMP | SACKING => Self::Cloth,
                BARK | OAK | PINE | WILLOW => Self::Wood,
                _ => Self::Plain,
            }
        }

        /// A place in the picture for a place on a part, both in metres: round it or across it, and
        /// along it, as the grain runs. The bands repeat along the picture. Across, one turns back
        /// at the edge of the band.
        fn picture(self, [across, along]: [f32; 2], shift: f32) -> [f32; 2] {
            const PIXEL: f32 = 0.0005;
            const SIZE: f32 = 1024.0;
            // Keeps the smaller copies of the picture from bleeding into each other.
            const MARGIN: f32 = 8.0;
            let (top, height) = match self {
                Self::Cloth => (0.0, 512.0),
                Self::Wood => (512.0, 256.0),
                Self::Plain => (768.0, 256.0),
            };
            let turn = (across / (height * PIXEL)).rem_euclid(2.0);
            let inside = turn.min(2.0 - turn) * (height - 2.0 * MARGIN);
            [
                along / (SIZE * PIXEL) + shift,
                (top + MARGIN + inside) / SIZE,
            ]
        }
    }

    /// A dye after years of sun and washing, over the grey of the picture. The light of the game
    /// draws colours out, so half of the colour is enough, and pale things are never white.
    fn worn(dye: Dye) -> [f32; 4] {
        let [r, g, b] = dye.map(|v| f32::from(v) / 255.0);
        let grey = 0.30 * r + 0.59 * g + 0.11 * b;
        let [r, g, b] = [r, g, b].map(|v| (grey + (v - grey) * 0.45) * (0.90 - 0.25 * grey));
        over_the_grey(Color::srgb(r, g, b).to_linear().to_f32_array())
    }

    fn over_the_grey([r, g, b, a]: [f32; 4]) -> [f32; 4] {
        let neutral = Color::srgb_u8(NEUTRAL, NEUTRAL, NEUTRAL).to_linear().red;
        [r / neutral, g / neutral, b / neutral, a]
    }

    fn for_each_uv(mesh: &mut Mesh, change: impl Fn([f32; 2]) -> [f32; 2]) {
        if let Some(VertexAttributeValues::Float32x2(uvs)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            for uv in uvs {
                *uv = change(*uv);
            }
        }
    }

    pub(in crate::smart_actors) fn painted(parts: impl IntoIterator<Item = (Dye, Mesh)>) -> Mesh {
        let mut colors = Vec::new();
        let mesh = merge_meshes(parts.into_iter().enumerate().map(|(k, (dye, mut mesh))| {
            colors.resize(colors.len() + mesh.count_vertices(), worn(dye));
            // No two parts show the same piece of the picture.
            let (stuff, shift) = (Stuff::of(dye), k as f32 * 0.137);
            for_each_uv(&mut mesh, |uv| stuff.picture(uv, shift));
            mesh
        }));
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    }

    fn solid(rings: &[Ring]) -> Mesh {
        const SECTORS: usize = 12;
        let mut mesh = loft(rings, SECTORS, Caps::BOTH, 1.0);
        // The loft's flat end fans wind opposite their normals. The ends
        // of a handle or blade are visible from both above and below.
        if let Some(Indices::U32(indices)) = mesh.indices_mut() {
            let sides = (rings.len() - 1) * SECTORS * 6;
            for triangle in indices[sides..].chunks_exact_mut(3) {
                triangle.swap(1, 2);
            }
        }
        mesh
    }

    // The forms of Bevy number their pictures from 0 to 1. Ours are laid out in metres, round a part
    // first and then along it, as `loft` does.

    pub(in crate::smart_actors) fn rod(a: Vec3, b: Vec3, radius: f32) -> Mesh {
        let length = a.distance(b);
        let mut mesh = Cylinder::new(radius, length).mesh().resolution(8).build();
        for_each_uv(&mut mesh, |[u, v]| [u * TAU * radius, v * length]);
        mesh.rotated_by(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()))
            .translated_by((a + b) * 0.5)
    }

    pub(in crate::smart_actors) fn block(size: Vec3, center: Vec3) -> Mesh {
        let mut mesh = Mesh::from(Cuboid::from_size(size));
        let side = size.max_element();
        for_each_uv(&mut mesh, |[u, v]| [v * side, u * side]);
        mesh.translated_by(center)
    }

    pub(in crate::smart_actors) fn oval(radii: Vec3, center: Vec3) -> Mesh {
        let mut mesh = Sphere::new(1.0).mesh().uv(12, 6);
        let radius = radii.element_sum() / 3.0;
        for_each_uv(&mut mesh, |[u, v]| [u * TAU * radius, v * PI * radius]);
        mesh.scaled_by(radii).translated_by(center)
    }

    pub(in crate::smart_actors) fn hoop(radius: f32, thickness: f32) -> Mesh {
        let mut mesh = Torus::new(radius - thickness, radius + thickness)
            .mesh()
            .major_resolution(16)
            .minor_resolution(6)
            .build();
        for_each_uv(&mut mesh, |[u, v]| [v * TAU * thickness, u * TAU * radius]);
        mesh
    }

    /// A herring, a foot long and as grey as the sea it came from: silver sides, a dark back and a
    /// forked tail. It lies across the hand, its head to the right.
    fn herring() -> Mesh {
        const SIDE: Dye = [158, 163, 163];
        const BACK: Dye = [78, 87, 93];
        const FIN: Dye = [104, 110, 112];
        // From the root of the tail to the snout: how high and how thick.
        let rings = [
            Ring::new(-0.118, 0.007, 0.0035),
            Ring::new(-0.085, 0.014, 0.0075),
            Ring::new(-0.030, 0.026, 0.0135),
            Ring::new(0.030, 0.029, 0.0155),
            Ring::new(0.085, 0.025, 0.0140),
            Ring::new(0.120, 0.016, 0.0100),
            Ring::new(0.140, 0.006, 0.0040),
        ];
        let along = Quat::from_rotation_z(-FRAC_PI_2);
        let body = solid(&rings).rotated_by(along);
        let fork = |up: f32| {
            oval(vec3(0.026, 0.008, 0.0018), Vec3::NEG_X * 0.022)
                .rotated_by(Quat::from_rotation_z(-up * 0.62))
                .translated_by(Vec3::NEG_X * 0.112)
        };
        painted([
            (SIDE, body.clone()),
            // The same fish a little higher and narrower, so that only its back shows.
            (BACK, body.scaled_by(vec3(0.985, 0.90, 0.93)).translated_by(Vec3::Y * 0.0042)),
            (FIN, fork(1.0)),
            (FIN, fork(-1.0)),
            (FIN, oval(vec3(0.017, 0.010, 0.0016), vec3(-0.004, 0.030, 0.0))),
            (FIN, oval(vec3(0.012, 0.007, 0.0016), vec3(0.030, -0.030, 0.0))),
            (IRON, oval(vec3(0.0042, 0.0042, 0.0118), vec3(0.116, 0.004, 0.0))),
        ])
    }

    /// Glazed stoneware with a dark foot, rolled lip and a little
    /// foam on the amber surface. The grip is the back of the loop.
    fn ladle_pot() -> Mesh {
        let clay = [197, 117, 51];
        let centre = Vec3::NEG_Z * 0.135;
        let mut pieces = vec![
            (
                clay,
                solid(&[
                    Ring::new(-0.094, 0.060, 0.060),
                    Ring::new(-0.071, 0.074, 0.074),
                    Ring::new(0.055, 0.079, 0.079),
                    Ring::new(0.108, 0.073, 0.073),
                    Ring::new(0.108, 0.066, 0.066),
                    Ring::new(0.080, 0.066, 0.066),
                ])
                .translated_by(centre),
            ),
            (
                BARK,
                hoop(0.063, 0.009).translated_by(centre - Vec3::Y * 0.088),
            ),
            (
                BONE,
                hoop(0.071, 0.007).translated_by(centre + Vec3::Y * 0.108),
            ),
            (
                BARK,
                hoop(0.077, 0.004).translated_by(centre + Vec3::Y * 0.065),
            ),
            (
                [222, 130, 23],
                rod(centre + Vec3::Y * 0.086, centre + Vec3::Y * 0.101, 0.066),
            ),
            (
                BONE,
                hoop(0.058, 0.007).translated_by(centre + Vec3::Y * 0.102),
            ),
        ];
        let handle = [
            vec3(0.0, -0.060, -0.074),
            vec3(0.0, -0.058, -0.017),
            vec3(0.0, -0.043, 0.0),
            vec3(0.0, 0.050, 0.0),
            vec3(0.0, 0.070, -0.017),
            vec3(0.0, 0.070, -0.074),
        ];
        pieces.extend(handle.windows(2).map(|p| (clay, rod(p[0], p[1], 0.014))));
        painted(pieces)
    }

    // A long, light ash handle with a cut end, two bindings and a fan
    // of darker twigs. The upper end is as plain as the verger could
    // wish, even when seen from above.
    fn rehearsal_broom() -> Mesh {
        let mut parts = vec![
            (
                PINE,
                rod(Vec3::NEG_Y * 0.37, Vec3::Y * 1.24, 0.023),
            ),
            (HEARTWOOD, rod(Vec3::Y * 1.24, Vec3::Y * 1.25, 0.023)),
            (
                BARK,
                solid(&[
                    Ring::new(-0.67, 0.111, 0.076),
                    Ring::new(-0.49, 0.083, 0.061),
                    Ring::new(-0.34, 0.051, 0.047),
                    Ring::new(-0.28, 0.046, 0.044),
                ]),
            ),
        ];
        for i in 0..16 {
            let (s, c) = (i as f32 * PI / 8.0).sin_cos();
            let tip = -0.68 - (i * 3 % 5) as f32 * 0.009;
            parts.push((
                [HEMP, OAK, OAK, BARK][i % 4],
                rod(
                    vec3(s * 0.118, tip, c * 0.08),
                    vec3(s * 0.041, -0.285, c * 0.04),
                    0.009,
                ),
            ));
        }
        parts.push((RED, rod(Vec3::NEG_Y * 0.35, Vec3::NEG_Y * 0.31, 0.061)));
        for height in [-0.351, -0.31] {
            parts.push((HEMP, hoop(0.06, 0.006).translated_by(Vec3::Y * height)));
        }
        painted(parts)
    }

    fn walking_stick() -> Mesh {
        painted([
            (BARK, rod(-Vec3::Y, Vec3::ZERO, 0.019)),
            (IRON, rod(Vec3::NEG_Y * 1.01, Vec3::NEG_Y * 0.97, 0.022)),
            (BRASS, rod(Vec3::NEG_Y * 0.064, Vec3::NEG_Y * 0.025, 0.024)),
            (OAK, rod(Vec3::NEG_Z * 0.10, Vec3::Z * 0.08, 0.029)),
            (OAK, oval(vec3(0.03, 0.03, 0.036), Vec3::NEG_Z * 0.10)),
        ])
    }

    fn foot_wrap() -> Mesh {
        painted((0..4).map(|i| {
            let z = -0.025 - 0.048 * i as f32;
            (
                if i % 2 == 0 { LINEN } else { SOILED },
                oval(vec3(0.067, 0.055, 0.046), vec3(0.0, -0.404, z)),
            )
        }))
    }

    /// A stick from the wood, neither straight nor even, or a billet split from a thicker one.
    fn stick(front: Vec3, back: Vec3, radius: f32, seed: usize) -> Mesh {
        let length = front.distance(back);
        let uneven = |k: usize| ((seed * 37 + k * 61) * 7919 % 101) as f32 / 101.0 - 0.5;
        let split = seed % 3 == 2;
        let rings = [0.0, 0.24, 0.5, 0.77, 1.0].map(|t| {
            let k = (t * 5.0) as usize;
            let bend = if t == 0.0 || t == 1.0 { 0.0 } else { 0.010 };
            let deep = if split {
                0.70 + 0.10 * uneven(k)
            } else {
                1.0 + 0.16 * uneven(k + 9)
            };
            Ring::new(t * length, radius * (1.0 + 0.16 * uneven(k)), radius * deep)
                .at(bend * uneven(k + 20), bend * uneven(k + 30))
                .boxy(if split { 3.2 } else { 2.2 })
        });
        solid(&rings)
            .rotated_by(Quat::from_rotation_arc(Vec3::Y, (back - front).normalize()))
            .translated_by(front)
    }

    fn firewood() -> Mesh {
        let mut pieces = Vec::new();
        // One large stick inside six smaller ones. Stagger the cuts and
        // leave a few branch stubs protruding beyond the two lashings.
        for i in 0_usize..7 {
            let (sin, cos) = (i as f32 * PI / 3.0).sin_cos();
            let radius = if i == 6 {
                0.027
            } else {
                0.022 + 0.002 * (i % 3) as f32
            };
            let center = if i == 6 {
                Vec3::ZERO
            } else {
                vec3(cos, sin, 0.0) * 0.050
            };
            let front = center - Vec3::Z * (0.413 + 0.037 * (i % 4) as f32);
            let back = center + Vec3::Z * (0.382 + 0.032 * ((i * 3) % 5) as f32);
            // A split one shows its pale inside.
            let wood = if i % 3 == 2 { PINE } else { BARK };
            pieces.push((wood, stick(front, back, radius, i)));
            for end in [front, back] {
                pieces.push((
                    HEARTWOOD,
                    rod(end - Vec3::Z * 0.001, end + Vec3::Z * 0.001, radius * 0.66),
                ));
            }
            if i == 1 || i == 3 {
                let stub = center + Vec3::Z * if i == 1 { -0.365 } else { 0.30 };
                pieces.push((BARK, rod(stub, stub + center * 1.4 + Vec3::Z * 0.07, 0.008)));
            }
        }
        for z in [-0.31, 0.232] {
            for turn in [-0.007, 0.007] {
                pieces.push((
                    HEMP,
                    hoop(0.074, 0.006)
                        .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                        .translated_by(Vec3::Z * (z + turn)),
                ));
            }
        }
        painted(pieces)
    }

    /// A blanket over the forearm: one thick cloth that hangs in soft waves, unequally on the two
    /// sides, with two stripes and a fringe at either end.
    fn blanket(wool: Dye) -> Mesh {
        const OVER: f32 = 0.101;
        const THICK: f32 = 0.030;
        const HALF: f32 = 0.147;
        const HEMS: [f32; 2] = [-0.312, -0.246];
        // Up from a hem. A stripe begins and ends within half a millimetre.
        const CLIMB: [f32; 13] = [
            0.0, 0.018, 0.036, 0.0365, 0.0475, 0.048, 0.066, 0.0665, 0.0775, 0.078, 0.130, 0.190,
            0.250,
        ];
        const ACROSS: [f32; 13] = [
            -0.147, -0.143, -0.125, -0.095, -0.062, -0.030, 0.0, 0.030, 0.062, 0.095, 0.125, 0.143,
            0.147,
        ];
        let billow = |z: f32| 0.011 * (z * 41.0 + 1.1).sin();

        // The way of the cloth from hem to hem: where, which way is out of it, and if in a stripe.
        let side = |x: f32, hem: f32| {
            CLIMB
                .into_iter()
                .filter(|up| *up < -hem - 0.03)
                .map(|up| {
                    let striped = (0.0364..0.0476).contains(&up) || (0.0664..0.0776).contains(&up);
                    (vec2(x * OVER, hem + up), vec2(x, 0.0), striped)
                })
                .collect::<Vec<_>>()
        };
        let mut way = side(-1.0, HEMS[0]);
        way.extend((0..=8).map(|k| {
            let out = Vec2::from_angle(PI * (1.0 - k as f32 / 8.0));
            (out * OVER, out, false)
        }));
        way.extend(side(1.0, HEMS[1]).into_iter().rev());

        // Round the thickness of the cloth, out along its face and back along its inside, at each
        // step across it. The two selvedges are thin.
        let (mut points, mut uvs, mut stripes) = (Vec::new(), Vec::new(), Vec::new());
        for z in ACROSS {
            let thick = THICK * (0.12 + 0.88 * ((HALF - z.abs()) / 0.012).clamp(0.0, 1.0).sqrt());
            let sunk = (THICK - thick) / 2.0;
            let mut inside = Vec::new();
            let (mut along, mut last) = (0.0, way[0].0);
            for (k, &(at, out, striped)) in way.iter().enumerate() {
                along += at.distance(last);
                last = at;
                let hang = (-at.y / 0.3).clamp(0.0, 1.0);
                let wave = (billow(z) + 0.005 * (z * 83.0 + at.x * 30.0).sin()) * hang;
                let sag = 0.006 * (z * 22.0).cos() * (1.0 - hang);
                let drop = 0.010 * (z * 29.0 + at.x * 20.0).sin() * hang;
                let face = at + out * vec2(wave - sunk, sag - sunk) + Vec2::Y * drop;
                let hem = k == 0 || k == way.len() - 1;
                let back = face - out * thick + Vec2::Y * if hem { 0.006 } else { 0.0 };
                let z = z * (1.0 + 0.05 * hang);
                points.push(face.extend(z).to_array());
                uvs.push([z, along]);
                stripes.push(striped);
                inside.push((back.extend(z).to_array(), [z, along], striped));
            }
            for (point, uv, striped) in inside.into_iter().rev() {
                points.push(point);
                uvs.push(uv);
                stripes.push(striped);
            }
        }
        let round = 2 * way.len() as u32;
        let mut indices = Vec::new();
        for ring in 0..ACROSS.len() as u32 - 1 {
            for k in 0..round {
                let (a, b) = (ring * round + k, ring * round + (k + 1) % round);
                indices.extend([a, a + round, b, b, a + round, b + round]);
            }
        }
        // The selvedges, from the face over to the inside.
        let far = (ACROSS.len() as u32 - 1) * round;
        for k in 0..round / 2 - 1 {
            let [a, b, c, d] = [k, k + 1, round - 1 - k, round - 2 - k];
            indices.extend([a, b, c, b, d, c]);
            indices.extend([a, c, b, b, c, d].map(|corner| corner + far));
        }
        let cloth = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
        .with_computed_area_weighted_normals();

        let mut pieces = vec![(wool, cloth)];
        for (side, hem) in [(-1.0, HEMS[0]), (1.0, HEMS[1])] {
            for i in -6..=6 {
                let z = i as f32 * 0.0232;
                let root = vec3(
                    side * (OVER - THICK / 2.0 + billow(z)),
                    hem + 0.008,
                    z * 1.05,
                );
                let lean = vec3(side * 0.002, -0.029, 0.003 * ((i + 6) % 3 - 1) as f32);
                pieces.push((wool, rod(root, root + lean, 0.0032)));
            }
        }
        let mut mesh = painted(pieces);
        if let Some(VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            for (color, striped) in colors.iter_mut().zip(stripes) {
                if striped {
                    *color = worn(LINEN);
                }
            }
        }
        mesh
    }

    fn knife() -> Mesh {
        let blade = solid(&[
            Ring::new(-0.251, 0.001, 0.001).at(0.018, 0.0),
            Ring::new(-0.212, 0.015, 0.0026).at(0.005, 0.0),
            Ring::new(-0.164, 0.021, 0.0034),
            Ring::new(-0.060, 0.022, 0.0034),
        ]);
        painted([
            (STEEL, blade),
            (BARK, rod(-Vec3::Y * 0.064, Vec3::Y * 0.066, 0.0155)),
            (BRASS, block(vec3(0.050, 0.010, 0.026), -Vec3::Y * 0.063)),
            (BRASS, rod(Vec3::Y * 0.058, Vec3::Y * 0.071, 0.0175)),
        ])
        .rotated_by(Quat::from_rotation_z(-0.40) * Quat::from_rotation_x(0.48))
    }

    /// The top of the bail passes through the fingers at the origin. Run the
    /// profile back down the inside so an empty vessel has a rim and a floor.
    fn pail(water: bool, wicker: bool) -> Mesh {
        let bottom = if wicker { -0.317 } else { -0.404 };
        let rim = -0.150;
        let shell = solid(&[
            Ring::new(bottom, 0.111, 0.111),
            Ring::new(rim - 0.012, 0.147, 0.147),
            Ring::new(rim, 0.147, 0.147),
            Ring::new(rim, 0.135, 0.135),
            Ring::new(rim - 0.012, 0.135, 0.135),
            Ring::new(bottom + 0.015, 0.100, 0.100),
        ]);
        let handle = Torus::new(0.139, 0.161)
            .mesh()
            .major_resolution(12)
            .minor_resolution(6)
            .angle_range(0.0..=PI)
            .build()
            .rotated_by(Quat::from_rotation_x(-FRAC_PI_2))
            .translated_by(Vec3::Y * rim);
        let trim = if wicker { BARK } else { IRON };
        let mut pieces = vec![
            (if wicker { HEMP } else { OAK }, shell),
            (trim, handle),
            (trim, hoop(0.142, 0.009).translated_by(Vec3::Y * rim)),
        ];
        for i in 0..12 {
            let (sin, cos) = (i as f32 * PI / 6.0).sin_cos();
            let radial = vec3(cos, 0.0, sin);
            pieces.push((
                BARK,
                rod(
                    radial * 0.111 + Vec3::Y * bottom,
                    radial * 0.147 + Vec3::Y * (rim - 0.009),
                    0.003,
                ),
            ));
        }
        let bands: &[f32] = if wicker {
            &[0.04, 0.19, 0.34, 0.49, 0.64, 0.79]
        } else {
            &[0.12, 0.82]
        };
        for &t in bands {
            let radius = 0.111 + 0.036 * t;
            let y = bottom + (rim - 0.012 - bottom) * t;
            pieces.push((
                if wicker { OAK } else { IRON },
                hoop(radius, 0.007).translated_by(Vec3::Y * y),
            ));
        }
        if water {
            pieces.push((
                [80, 148, 176],
                rod(Vec3::Y * -0.181, Vec3::Y * -0.170, 0.134),
            ));
        }
        let mesh = painted(pieces);
        if wicker {
            mesh.scaled_by(vec3(1.13, 1.0, 0.77))
        } else {
            mesh
        }
    }

    fn sack(cloth: Dye, stripe: Dye) -> Mesh {
        painted([
            (
                cloth,
                solid(&[
                    Ring::new(-0.334, 0.086, 0.070).boxy(3.0),
                    Ring::new(-0.306, 0.124, 0.104).boxy(3.0),
                    Ring::new(-0.216, 0.137, 0.109),
                    Ring::new(-0.110, 0.110, 0.096),
                    Ring::new(-0.034, 0.044, 0.042),
                    Ring::new(0.007, 0.025, 0.024),
                    Ring::new(0.069, 0.066, 0.045).at(-0.018, 0.0).boxy(3.0),
                ]),
            ),
            (
                stripe,
                hoop(0.136, 0.007)
                    .scaled_by(vec3(1.0, 1.4, 0.81))
                    .translated_by(Vec3::Y * -0.223),
            ),
            (BARK, hoop(0.039, 0.009).translated_by(Vec3::Y * -0.025)),
            (
                HEMP,
                rod(
                    vec3(-0.034, -0.024, 0.0),
                    vec3(-0.109, -0.107, 0.040),
                    0.006,
                ),
            ),
        ])
    }

    fn bundle(cloth: Dye) -> Mesh {
        // The small cloth parcel sits in the palm and is tied in two directions.
        let mut pieces = vec![(
            cloth,
            solid(&[
                Ring::new(0.014, 0.072, 0.054).boxy(3.0),
                Ring::new(0.044, 0.116, 0.082).boxy(3.0),
                Ring::new(0.092, 0.119, 0.085).boxy(3.0),
                Ring::new(0.145, 0.079, 0.053).boxy(3.0),
            ]),
        )];
        for (extent, turn) in [(0.117, 0.0), (0.084, FRAC_PI_2)] {
            let cord = hoop(0.067, 0.006)
                .scaled_by(vec3(extent / 0.067, 1.0, 1.0))
                .rotated_by(Quat::from_rotation_y(turn) * Quat::from_rotation_x(FRAC_PI_2))
                .translated_by(Vec3::Y * 0.080);
            pieces.push((HEMP, cord));
        }
        for sign in [-1.0, 1.0] {
            let knot = oval(vec3(0.042, 0.019, 0.025), Vec3::ZERO)
                .rotated_by(Quat::from_rotation_z(sign * 0.5))
                .translated_by(vec3(sign * 0.031, 0.159, 0.0));
            pieces.push((cloth, knot));
        }
        painted(pieces)
    }

    fn coil(fibre: Dye) -> Mesh {
        let mut pieces = Vec::new();
        for z in [-0.030, 0.0, 0.030] {
            pieces.push((
                fibre,
                hoop(0.095, 0.015)
                    .scaled_by(vec3(1.0, 1.0, 1.45))
                    .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                    .translated_by(vec3(0.0, -0.137, z)),
            ));
        }
        pieces.push((
            BARK,
            hoop(0.041, 0.009)
                .scaled_by(vec3(0.58, 1.0, 1.0))
                .rotated_by(Quat::from_rotation_z(FRAC_PI_2))
                .translated_by(-Vec3::Y * 0.275),
        ));
        pieces.push((
            fibre,
            rod(
                vec3(0.082, -0.185, -0.030),
                vec3(0.122, -0.340, -0.030),
                0.012,
            ),
        ));
        painted(pieces)
    }

    fn dice() -> Mesh {
        let mut pieces = Vec::new();
        for side in [-1.0, 1.0] {
            let center = vec3(side * 0.024, 0.040, 0.0);
            pieces.push((BONE, block(Vec3::splat(0.042), center)));
            for pip in [-0.010, 0.010] {
                pieces.push((
                    IRON,
                    rod(
                        center + vec3(pip, pip * side, -0.021),
                        center + vec3(pip, pip * side, -0.022),
                        0.0045,
                    ),
                ));
            }
            pieces.push((
                IRON,
                rod(center + Vec3::Y * 0.021, center + Vec3::Y * 0.022, 0.005),
            ));
        }
        painted(pieces)
    }

    fn cheese() -> Mesh {
        let wedge = Triangle2d::new(
            Vec2::new(-0.109, 0.0),
            Vec2::new(0.083, -0.084),
            Vec2::new(0.083, 0.084),
        );
        painted([
            (
                [243, 204, 112],
                Mesh::from(Extrusion::new(wedge, 0.085))
                    .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                    .translated_by(Vec3::Y * 0.059),
            ),
            (
                OAK,
                block(vec3(0.012, 0.086, 0.169), vec3(0.085, 0.059, 0.0)),
            ),
        ])
    }

    fn flask(color: Dye) -> Mesh {
        painted([
            (
                color,
                solid(&[
                    Ring::new(-0.120, 0.044, 0.044),
                    Ring::new(-0.072, 0.068, 0.068),
                    Ring::new(-0.035, 0.061, 0.061),
                    Ring::new(0.012, 0.022, 0.022),
                    Ring::new(0.062, 0.023, 0.023),
                ]),
            ),
            (OAK, rod(Vec3::Y * 0.061, Vec3::Y * 0.081, 0.019)),
            (HEMP, hoop(0.023, 0.005).translated_by(Vec3::Y * 0.051)),
        ])
    }

    fn loaf() -> Mesh {
        // The board uses the heel as its origin. Centre the same crust on
        // the grip and retain the carried loaf's dimensions before rig scale.
        let mut mesh = crate::city::bread_board::loaf_mesh();
        // It is baked in its own colours, but shows no picture on the board.
        let crust: Vec<_> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(points)) => points
                .iter()
                .map(|&[x, _, z]| Stuff::Plain.picture([x, z], 0.0))
                .collect(),
            _ => panic!("a loaf without points"),
        };
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, crust);
        if let Some(VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            for color in colors {
                *color = over_the_grey(*color);
            }
        }
        let bounds = mesh.compute_aabb().expect("board loaf has vertices");
        let size = Vec3::from(bounds.half_extents) * 2.0;
        mesh.translated_by(-Vec3::from(bounds.center))
            .scaled_by(Vec3::new(0.27, 0.135, 0.18) / size)
    }

    pub(super) fn build(meshes: &mut Assets<Mesh>) -> HashMap<&'static str, Handle<Mesh>> {
        let mut models = HashMap::new();
        let mut add = |key: &'static str, mesh| {
            models.insert(key, meshes.add(mesh));
        };
        add("rehearsal_broom", rehearsal_broom());
        add("ladle_pot", ladle_pot());
        add("pie_basket", pies::basket());
        add("pie_lids", pies::pies());
        add("water_ladle", pillory::water_ladle());
        add("liars_stone", pillory::whetstone());
        add("walking_stick", walking_stick());
        add("foot_wrap", foot_wrap());
        add("fish", herring());
        add("loaf", loaf());
        add("firewood", firewood());
        add("blanket", blanket(RED));
        add("knife", knife());
        add("bundle", bundle(BLUE));
        add("dice", dice());
        add(
            "badge",
            painted([
                (BRASS, rod(-Vec3::Z * 0.024, -Vec3::Z * 0.033, 0.043)),
                (IRON, block(vec3(0.012, 0.068, 0.005), -Vec3::Z * 0.034)),
                (
                    IRON,
                    block(vec3(0.051, 0.010, 0.005), vec3(0.0, 0.011, -0.034)),
                ),
            ]),
        );

        add("bucket", pail(false, false));
        add("water_pail", pail(true, false));
        add("basket", pail(false, true));
        add("rope_coil", coil(HEMP));
        add("grain_sack", sack(SACKING, LINEN));
        add("flour_sack", sack(LINEN, RED));
        add("salt_sack", sack(SOILED, BLUE));
        add("cheese", cheese());
        add(
            "tool",
            painted([
                (OAK, rod(-Vec3::Y * 0.105, Vec3::Y * 0.240, 0.018)),
                (IRON, block(vec3(0.159, 0.056, 0.057), Vec3::Y * 0.203)),
                (
                    STEEL,
                    block(vec3(0.019, 0.067, 0.065), vec3(-0.075, 0.203, 0.0)),
                ),
            ])
            .rotated_by(Quat::from_rotation_z(0.33)),
        );

        // Smaller trade goods use the same cuts, bindings and finishes.
        add("wool_bale", bundle(LINEN).scaled_by(Vec3::splat(1.35)));
        add("coat", blanket(BLUE));
        add("purse", sack(BARK, HEMP).scaled_by(Vec3::splat(0.50)));
        add("wick_coil", coil(LINEN).scaled_by(Vec3::splat(0.41)));
        add("bandage", coil(LINEN).scaled_by(vec3(0.35, 0.27, 0.86)));
        for (key, material) in [("cloth_bolt", BLUE), ("hide", OAK), ("leather", BARK)] {
            add(
                key,
                painted([
                    (
                        material,
                        rod(vec3(-0.183, 0.077, 0.0), vec3(0.183, 0.077, 0.0), 0.063),
                    ),
                    (
                        HEMP,
                        hoop(0.064, 0.007)
                            .rotated_by(Quat::from_rotation_z(FRAC_PI_2))
                            .translated_by(Vec3::Y * 0.077),
                    ),
                ]),
            );
        }
        add(
            "cap",
            painted([
                (BLUE, oval(vec3(0.10, 0.059, 0.111), Vec3::Y * 0.070)),
                (BARK, hoop(0.108, 0.016).translated_by(Vec3::Y * 0.054)),
            ]),
        );
        add(
            "shoes",
            painted(
                [-0.052, 0.052]
                    .map(|x| (BARK, oval(vec3(0.048, 0.049, 0.124), vec3(x, 0.059, 0.0)))),
            ),
        );
        add("oil_flask", flask([99, 123, 66]));
        add("holy_water", flask(BLUE).scaled_by(Vec3::splat(0.56)));
        add(
            "milk_can",
            painted([
                (
                    STEEL,
                    solid(&[
                        Ring::new(-0.363, 0.101, 0.101),
                        Ring::new(-0.157, 0.106, 0.106),
                        Ring::new(-0.121, 0.073, 0.073),
                        Ring::new(-0.088, 0.075, 0.075),
                    ]),
                ),
                (
                    IRON,
                    hoop(0.074, 0.009)
                        .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                        .translated_by(Vec3::Y * -0.075),
                ),
            ]),
        );
        add(
            "cook_pot",
            painted([
                (IRON, oval(vec3(0.15, 0.113, 0.15), Vec3::Y * -0.204)),
                (STEEL, hoop(0.118, 0.012).translated_by(Vec3::Y * -0.136)),
                (
                    IRON,
                    hoop(0.126, 0.009)
                        .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                        .translated_by(Vec3::Y * -0.126),
                ),
            ]),
        );
        add(
            "lamp",
            painted([
                (OAK, oval(vec3(0.087, 0.039, 0.065), Vec3::Y * 0.055)),
                (
                    IRON,
                    hoop(0.036, 0.007)
                        .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                        .translated_by(vec3(0.071, 0.071, 0.0)),
                ),
                (
                    LINEN,
                    rod(vec3(-0.063, 0.060, 0.0), vec3(-0.091, 0.101, 0.0), 0.007),
                ),
            ]),
        );
        for (key, color) in [
            ("egg", BONE),
            ("dough", [225, 188, 136]),
            ("meat_cut", [140, 58, 50]),
            ("poop", [81, 57, 35]),
        ] {
            let size = match key {
                "egg" => vec3(0.024, 0.034, 0.024),
                "poop" => vec3(0.060, 0.027, 0.026),
                _ => vec3(0.110, 0.056, 0.081),
            };
            add(
                key,
                painted([(color, oval(size, Vec3::Y * (0.014 + size.y)))]),
            );
        }
        add(
            "pie",
            painted([
                (OAK, rod(Vec3::Y * 0.017, Vec3::Y * 0.076, 0.115)),
                (HEMP, oval(vec3(0.119, 0.021, 0.119), Vec3::Y * 0.076)),
            ]),
        );
        add(
            "honeycomb",
            painted([(
                BRASS,
                Cylinder::new(0.085, 0.044)
                    .mesh()
                    .resolution(6)
                    .build()
                    .translated_by(Vec3::Y * 0.040),
            )]),
        );
        add(
            "herb_bundle",
            painted((-2..=2).map(|i| {
                (
                    [74, 115, 64],
                    rod(-Vec3::Y * 0.065, vec3(0.045 * i as f32, 0.164, 0.0), 0.013),
                )
            })),
        );
        add(
            "key",
            painted([
                (
                    BRASS,
                    hoop(0.027, 0.007).rotated_by(Quat::from_rotation_x(FRAC_PI_2)),
                ),
                (BRASS, rod(-Vec3::Y * 0.027, -Vec3::Y * 0.115, 0.007)),
                (
                    BRASS,
                    block(vec3(0.036, 0.019, 0.014), vec3(0.012, -0.1, 0.0)),
                ),
            ]),
        );
        add(
            "catch_half",
            painted([(
                BRASS,
                hoop(0.026, 0.006).rotated_by(Quat::from_rotation_x(FRAC_PI_2)),
            )]),
        );
        add(
            "keepsake",
            painted([(BRASS, oval(Vec3::splat(0.028), Vec3::Y * 0.041))]),
        );
        add(
            "packet",
            painted([
                (LINEN, block(vec3(0.201, 0.031, 0.128), Vec3::Y * 0.033)),
                (RED, rod(Vec3::Y * 0.048, Vec3::Y * 0.055, 0.023)),
            ]),
        );
        add(
            "writing_kit",
            painted([
                (BARK, block(vec3(0.193, 0.051, 0.096), Vec3::Y * 0.041)),
                (HEMP, block(vec3(0.024, 0.054, 0.101), Vec3::Y * 0.041)),
            ]),
        );
        for (key, color) in [("tally_stick", OAK), ("chalk_pen", BONE)] {
            add(
                key,
                painted([(color, rod(-Vec3::Y * 0.067, Vec3::Y * 0.105, 0.012))]),
            );
        }
        for (key, color) in [("wax_block", [210, 165, 94]), ("tallow_block", BONE)] {
            add(
                key,
                painted([(color, block(vec3(0.130, 0.061, 0.093), Vec3::Y * 0.046))]),
            );
        }
        models
    }
}

/// One hand's desired content: the item and its prop vocabulary key.
type HandContent = Option<(ItemId, String)>;

/// How many units of `item_id` this actor has pocketed
/// (`features/extra_pockets.md`). One entry per unit, so a stack of two with
/// both cheeks full counts 2.
fn pocketed_units(actor: &ActorSnapshot, item_id: &ItemId) -> u32 {
    actor
        .pockets
        .iter()
        .filter(|(_, pocketed)| pocketed == item_id)
        .count()
        .min(u32::MAX as usize) as u32
}

/// Every giver's oldest standing offer, in one pass over the offer table.
///
/// Both the hand assignment and the offer arm want exactly this one offer, and
/// each used to scan the whole table for it per actor — `O(cast × offers)` of
/// `ActorId` string comparison, every frame of every hand-over. The tie-break
/// is the identical one those scans used (`created_seq`, then item id), and
/// `min_by` keeps the first of an exact tie, which is what the strict `is_lt`
/// below does too: same question, same winner.
fn earliest_offers(mirror: &WorldMirror) -> HashMap<&ActorId, &OfferSnapshot> {
    let mut earliest: HashMap<&ActorId, &OfferSnapshot> =
        HashMap::with_capacity(mirror.offers().len());
    for offer in mirror.offers() {
        let standing = earliest.entry(&offer.giver_id).or_insert(offer);
        if offer
            .created_seq
            .cmp(&standing.created_seq)
            .then_with(|| offer.item_id.0.cmp(&standing.item_id.0))
            .is_lt()
        {
            *standing = offer;
        }
    }
    earliest
}

/// What each hand of one actor should hold, from the authoritative snapshot:
/// this actor's oldest standing offer — `standing`, out of [`earliest_offers`]
/// — in the RIGHT hand (the rest of several simultaneous offers exist only in
/// text: accepted loss, §6), and the first held non-currency item that is not
/// that offer in the LEFT. Spark stacks
/// never render as carry — the whole cast holds a wallet, and nobody walks
/// around with their purse in their fist. A stack whose every unit is pocketed
/// is out of sight by definition (`features/extra_pockets.md`: "others see
/// nothing while an item is pocketed"), so it renders no carry prop either; a
/// partially-pocketed stack still has units in the open and does.
fn desired_hand_props(
    mirror: &WorldMirror,
    actor: &ActorSnapshot,
    standing: Option<&OfferSnapshot>,
    board: Option<&BreadBoard>,
) -> (HandContent, HandContent) {
    let offered = standing.map(|offer| offer.item_id.clone());
    let right = offered.as_ref().and_then(|item_id| {
        mirror
            .item(item_id)
            .map(|item| (item_id.clone(), prop_key(item).to_owned()))
    });
    let left = actor.holds.iter().find_map(|item_id| {
        if Some(item_id) == offered.as_ref() {
            return None;
        }
        let item = mirror.item(item_id)?;
        // The last loaf cannot be both on the planks and in the idle hand.
        // Explicit offers and the hand-over flight keep their usual poses.
        if item.kind == "spark" || board.is_some_and(|b| b.displays(&actor.id, item)) {
            return None;
        }
        if pocketed_units(actor, item_id) >= item.quantity {
            return None;
        }
        Some((item_id.clone(), prop_key(item).to_owned()))
    });
    (left, right)
}

/// The offer fan's Create/Keep/Replace idea, kept for the in-hand prop: a
/// changed item or look replaces the entity, anything else keeps it, so an
/// unchanged snapshot never respawns a prop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PropDisposition {
    Create,
    Keep,
    Replace,
}

fn prop_disposition(
    current: Option<&HeldProp>,
    item_id: &ItemId,
    visual_key: &str,
) -> PropDisposition {
    match current {
        None => PropDisposition::Create,
        Some(current) if current.item_id != *item_id || current.visual_key != visual_key => {
            PropDisposition::Replace
        }
        Some(_) => PropDisposition::Keep,
    }
}

/// Where the extended offer arm aims for one giver: the recipient's mirror
/// position, or a point ahead of the giver for an open "to anyone" offer.
fn offer_aim_point(
    mirror: &WorldMirror,
    actor: &ActorSnapshot,
    standing: Option<&OfferSnapshot>,
) -> Option<Vec3> {
    let offer = standing?;
    match offer.target_id.as_ref().and_then(|id| mirror.actor(id)) {
        Some(target) => Some(target.position_m.into()),
        None => {
            let position: Vec3 = actor.position_m.into();
            let ahead = Quat::from_rotation_y(actor.facing_yaw) * (Vec3::NEG_Z * OPEN_OFFER_AHEAD_M);
            Some(position + ahead)
        }
    }
}

/// Reconciles one prop per occupied hand against the latest snapshot and
/// feeds the L2 activity targets (carry / offer aim) to the pose state.
///
/// No command intent calls this system directly, so accepting, declining, or
/// retracting an offer cannot make a prop disappear before the engine
/// confirms it — the fan's rule, inherited unchanged.
pub(crate) fn reconcile_hand_props(
    mut commands: Commands,
    time: Res<Time>,
    mirror: Res<WorldMirror>,
    board: Option<Res<BreadBoard>>,
    assets: Res<ItemPropAssets>,
    props: Query<(Entity, &HeldProp)>,
    flights: Query<&HandoverFlight>,
    mut removed_flights: RemovedComponents<HandoverFlight>,
    mut poses: Query<(
        Entity,
        &ActorId,
        &BodyRig,
        &mut BodyPoseState,
        Option<&mut procession::Kit>,
        Option<&LadlePot>,
        Option<&DrawnPail>,
        Option<&pillory::Kit>,
        Option<&pie_basket::Kit>,
    )>,
    inbox: Option<Res<MovementInbox>>,
    mothers: Query<&ActorId, With<body::spare_shadow::Cradle>>,
    mut last_cradles: Local<u8>,
    practice: Option<Res<procession::Practice>>,
    visits: (
        Option<Res<HangmanAle>>,
        Option<Res<OxDrinkers>>,
        Option<Res<pie_basket::Trade>>,
        Option<Res<AtPrayer>>,
    ),
    pails: Option<Res<Pails>>,
    duty: Option<Res<pillory::Duty>>,
) {
    let (ale, guests, pies, at_prayer) = visits;
    // The four cradles ride the movement channel. Only picking up or
    // putting down a child changes the props, never a step or a lift.
    let mut cradles = 0u8;
    if let Some(inbox) = inbox.as_ref() {
        for id in &mothers {
            if inbox.0.get(id).is_some_and(|s| s.swaddle_lift.is_some())
                && let Some(i) = cathedral_sim::round::spare_shadow::mother_index(&id.0)
            {
                cradles |= 1 << i;
            }
        }
    }
    let changed = std::mem::replace(&mut *last_cradles, cradles) != cradles;
    // Apart from the round's temporary props and the doors of the Lanthorn,
    // hand contents only change with a snapshot, handover flight or landing.
    if !changed
        && !at_prayer.as_ref().is_some_and(|a| a.is_changed())
        && !practice.as_ref().is_some_and(|p| p.is_changed())
        && !ale.as_ref().is_some_and(|a| a.is_changed())
        && !guests.as_ref().is_some_and(|g| g.is_changed())
        && !pies.as_ref().is_some_and(|p| p.is_changed())
        && !pails.as_ref().is_some_and(|p| p.is_changed())
        && !duty.as_ref().is_some_and(|d| d.is_changed())
        && !mirror.is_changed()
        && !board.as_ref().is_some_and(|b| b.is_changed())
        && flights.is_empty()
        && removed_flights.read().next().is_none()
    {
        return;
    }
    // While a hand-over prop is still flying, the receiving hand stays empty —
    // reconcile would otherwise double the item for the flight's 0.3 s.
    let in_flight: HashSet<(ActorId, ItemId)> = flights
        .iter()
        // On the landing frame the animation retires the flying mesh. Put
        // the carry in place in this frame too, with no blank frame between.
        .filter(|flight| flight.progress(time.elapsed_secs_f64()) < 1.0)
        .map(|flight| (flight.to_actor.clone(), flight.item_id.clone()))
        .collect();
    let standing_offers = earliest_offers(&mirror);

    // The rig already indexes both hand anchors and its torso. Keep it only
    // for occupied hands and resolve their grip only when creating a prop.
    let mut desired = HashMap::new();
    for (root, actor_id, rig, mut pose, kit, pot, pail, at_stock, basket) in &mut poses {
        let Some(actor) = mirror
            .actor(actor_id)
            .filter(|a| a.control == ActorControl::Llm)
        else {
            if let Some(basket) = basket {
                basket.put_away(&mut commands, root);
            }
            pose.set_hand_activity(None, None);
            continue;
        };
        let standing = standing_offers.get(&actor.id).copied();
        let (mut left, mut right) = desired_hand_props(&mirror, actor, standing, board.as_deref());
        // It is theirs still. What they hold out to somebody is in the other hand.
        if at_prayer.as_ref().is_some_and(|a| a.0.contains(actor_id)) {
            left = None;
        }
        let at_ox = left.is_none()
            && guests.as_ref().and_then(|g| g.index(actor_id)).is_some()
            && !pails
                .as_ref()
                .is_some_and(|p| p.0.contains(actor_id.0.as_str()));
        let drinking = at_ox
            || (actor_id.0 == cathedral_sim::round::hangman::GILE
                && ale.as_ref().is_some_and(|a| a.0));
        if drinking {
            left = None;
            if pot.is_none() {
                let (hand, at) = attachment(rig, BodySide::Left, "ladle_pot");
                let prop = commands
                    .spawn((
                        Name::new(if at_ox {
                            "Hungry Ox ale"
                        } else {
                            "Gile's pot of ale"
                        }),
                        Mesh3d(assets.models["ladle_pot"].clone()),
                        MeshMaterial3d(assets.painted.clone()),
                        at,
                        body::crowd_fade(),
                        ChildOf(hand),
                    ))
                    .id();
                commands.entity(root).insert(LadlePot(prop));
            }
        } else if let Some(pot) = pot {
            commands.entity(pot.0).try_despawn();
            commands.entity(root).remove::<LadlePot>();
        }
        let rehearsing = practice.as_ref().is_some_and(|p| p.carries(actor_id));
        if rehearsing {
            left = None;
            if let Some(mut kit) = kit {
                kit.offering = right.is_some();
            } else {
                procession::equip(&mut commands, &assets, root, rig, actor_id, right.is_some());
            }
        } else if let Some(kit) = kit {
            kit.put_away(&mut commands, root);
            // Invalidate even a distant resting pose with the same grip.
            pose.set_hand_activity(None, None);
        }
        let cradling = cradles != 0
            && inbox
                .as_ref()
                .and_then(|inbox| inbox.0.get(actor_id))
                .is_some_and(|sample| sample.swaddle_lift.is_some());
        let returning = !rehearsing
            && !cradling
            && !drinking
            && pails
                .as_ref()
                .is_some_and(|p| p.0.contains(actor_id.0.as_str()));
        if returning && pail.is_none() {
            let (anchor, at) = attachment(rig, BodySide::Left, "water_pail");
            let prop = spawn_prop_root(
                &mut commands,
                &assets,
                "Water from the well".into(),
                "water_pail",
                at,
            );
            commands.entity(prop).insert(ChildOf(anchor));
            commands.entity(root).insert(DrawnPail(prop));
        } else if !returning && let Some(pail) = pail {
            commands.entity(pail.0).try_despawn();
            commands.entity(root).remove::<DrawnPail>();
        }
        let locked = actor_id.0 == cathedral_sim::custody::pillory::AUBIN
            && duty.as_ref().is_some_and(|d| d.day.is_some());
        let serving = actor_id.0 == cathedral_sim::round::hangman::GILE
            && !returning
            && !drinking
            && !rehearsing
            && !cradling
            && duty.as_ref().is_some_and(|d| d.serving);
        if locked || serving {
            left = None;
            if locked {
                right = None;
            }
            if at_stock.is_none() {
                let (parent, name, key) = if locked {
                    (root, "The whetstone for liars", "liars_stone")
                } else {
                    (rig.left_hand, "Gile's ladle of water", "water_ladle")
                };
                let prop = commands
                    .spawn((
                        Name::new(name),
                        Mesh3d(assets.models[key].clone()),
                        MeshMaterial3d(assets.painted.clone()),
                        Transform::IDENTITY,
                        body::crowd_fade(),
                        ChildOf(parent),
                    ))
                    .id();
                commands.entity(root).insert(pillory::Kit(prop));
            }
        } else if let Some(kit) = at_stock {
            commands.entity(kit.0).try_despawn();
            commands.entity(root).remove::<pillory::Kit>();
        }
        if cradling || returning {
            // Stow the everyday carry (including Osanne's shoulder load).
            // An explicit right-hand offer still has its ordinary life.
            left = None;
        }
        // The carry arm starts posing while the flight is inbound; only the
        // prop itself waits for the landing.
        let carrying = (rehearsing || returning)
            .then_some(CarryGrip::Handle)
            .or_else(|| (drinking || serving).then_some(CarryGrip::Palm))
            .or_else(|| left.as_ref().map(|(_, key)| carry_grip(key)));
        // A real load, even an inbound handover, has first claim. The
        // right hand can independently offer an item or keep a grip.
        let carrying = if actor_id.0 == cathedral_sim::round::pie_basket::IDONEA {
            if carrying.is_none()
                && !cradling
                && !locked
                && let Some(display) = pies.as_ref().and_then(|p| p.0)
            {
                if basket.is_none() {
                    pie_basket::equip(&mut commands, &assets, root, rig, display);
                }
                Some(CarryGrip::PieBasket)
            } else {
                if let Some(basket) = basket {
                    basket.put_away(&mut commands, root);
                }
                carrying
            }
        } else {
            carrying
        };
        if let Some((item_id, visual_key)) = left
            && !in_flight.contains(&(actor.id.clone(), item_id.clone()))
        {
            desired.insert(
                (actor.id.clone(), BodySide::Left),
                (item_id, visual_key, rig),
            );
        }
        let offer_at = right
            .is_some()
            .then(|| offer_aim_point(&mirror, actor, standing))
            .flatten();
        if let Some((item_id, visual_key)) = right {
            desired.insert(
                (actor.id.clone(), BodySide::Right),
                (item_id, visual_key, rig),
            );
        }
        pose.set_hand_activity(carrying, offer_at);
    }

    for (entity, prop) in &props {
        let key = (prop.actor.clone(), prop.side);
        match desired.get(&key) {
            Some((item_id, visual_key, _))
                if prop_disposition(Some(prop), item_id, visual_key) == PropDisposition::Keep =>
            {
                desired.remove(&key);
            }
            // Replace and stale alike: the snapshot no longer backs this prop.
            _ => {
                commands.entity(entity).despawn();
            }
        }
    }

    for ((actor, side), (item_id, visual_key, rig)) in desired {
        let (anchor, at) = attachment(rig, side, &visual_key);
        let root = spawn_prop_root(
            &mut commands,
            &assets,
            format!("Held item: {}", item_id.0),
            &visual_key,
            at,
        );
        commands.entity(root).insert((
            HeldProp {
                actor,
                side,
                item_id,
                visual_key,
            },
            ChildOf(anchor),
        ));
    }
}

/// Plays the hand-over feedback the engine drain forwarded: prop flights on
/// accept and stall sales, the habit-tier nod / head-shake, and the vendor's
/// arm pulse. Runs after `reconcile_actor_views` (bodies exist) and before
/// `reconcile_hand_props` (the giver's prop is still in hand to launch from).
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_handover_feedback(
    mut commands: Commands,
    time: Res<Time>,
    mirror: Res<WorldMirror>,
    assets: Res<ItemPropAssets>,
    mut feedback: MessageReader<HandoverFeedback>,
    mut grips: ResMut<GripHolds>,
    props: Query<(Entity, &HeldProp, &GlobalTransform)>,
    anchors: Query<(&HandAnchor, &GlobalTransform)>,
    mut poses: Query<(&ActorId, &mut BodyPoseState)>,
) {
    let now = time.elapsed_secs_f64();
    for event in feedback.read() {
        match event {
            HandoverFeedback::Accepted {
                giver,
                recipient,
                item,
            } => {
                launch_flight(
                    &mut commands, &assets, &mirror, &props, &anchors, giver, recipient, item, now,
                );
                let face = chest_point(&mirror, giver);
                start_gesture_for(&mut poses, recipient, OneShotGesture::Nod, face, now);
            }
            HandoverFeedback::Declined { decliner, giver } => {
                let face = chest_point(&mirror, giver);
                start_gesture_for(&mut poses, decliner, OneShotGesture::ShakeHead, face, now);
            }
            HandoverFeedback::StallSale {
                vendor,
                buyer,
                item,
            } => {
                // The vendor has no standing offer to key the arm on; pulse it
                // toward the buyer for the hand-over beat.
                if let Some(at) = chest_point(&mirror, buyer) {
                    pulse_offer_for(&mut poses, vendor, at, now);
                }
                launch_flight(
                    &mut commands, &assets, &mirror, &props, &anchors, vendor, buyer, item, now,
                );
                let face = chest_point(&mirror, vendor);
                start_gesture_for(&mut poses, buyer, OneShotGesture::Nod, face, now);
            }
            // The hold itself is stateful, so these two only move the register;
            // the arm is aimed every frame by `hold_the_seized`, which is where
            // a walking escort is tracked and a broken hold is noticed.
            HandoverFeedback::TookHold { holder, prisoner } => {
                grips.took_hold(holder, prisoner);
            }
            HandoverFeedback::HandsOff { prisoner } => {
                grips.hands_off(prisoner);
            }
            HandoverFeedback::HandOff { holder } => {
                grips.hand_off(holder);
            }
        }
    }
}

/// The visible hand (`law_and_order.md` M4c): the holder's arm on the
/// prisoner's upper arm, held there for as long as the law has hold of them.
///
/// It runs every frame while anybody is held, and only then — a grip has to
/// track a prisoner being walked to a station, and the positions that are
/// current between snapshots are the live body transforms the hot movement
/// channel drives (`actors::drive_npc_bodies`), never the mirror's. The player
/// has no body at all, so their own held arm is read from the controller's
/// authoritative position, which is also what the tether clamps.
///
/// The two grip sources are deliberately different in kind: the player's comes
/// from [`PlayerCustodyState`], which the sim republishes on every change and is
/// therefore never stale, and the cast's from [`GripHolds`], which is all the
/// host is told about an arrest it is not part of.
pub(crate) fn hold_the_seized(
    mut grips: ResMut<GripHolds>,
    law: Option<Res<PlayerCustodyState>>,
    mirror: Option<Res<WorldMirror>>,
    player: Option<Single<&PhysicalPosition, With<PlayerController>>>,
    bodies: Query<(&ActorId, &Transform)>,
    mut poses: Query<(&ActorId, &mut BodyPoseState)>,
    mut holding: Local<bool>,
) {
    let player_id = mirror.as_ref().and_then(|mirror| mirror.player_id().cloned());
    let player_at = player.map(|position| position.current);
    let mut aims: HashMap<ActorId, Vec3> = HashMap::new();

    // The player's holders first: the sim's own word, and the case M4c exists
    // for. Their prisoner is always the player.
    if let Some(law) = law.as_ref()
        && let Some(custody) = law.custody.as_ref().filter(|custody| custody.held)
        && let Some(at) = player_at.map(upper_arm_of)
    {
        for holder in &custody.holder_ids {
            aims.insert(holder.clone(), at);
        }
    }
    // Then the cast's own arrests, dropping any pair that is no longer close
    // enough to be holding each other at all.
    if !grips.is_empty() {
        let mut broken: Vec<ActorId> = Vec::new();
        for (holder, prisoner) in &grips.by_holder {
            let held_at = if Some(prisoner) == player_id.as_ref() {
                player_at
            } else {
                body_position(&bodies, prisoner)
            };
            let holder_at = body_position(&bodies, holder);
            match (holder_at, held_at) {
                (Some(holder_at), Some(held_at))
                    if holder_at.distance(held_at) <= GRIP_BREAKS_AT_M =>
                {
                    aims.insert(holder.clone(), upper_arm_of(held_at));
                }
                // Out of reach, or one of them is no longer rendered: either way
                // there is no arm left to draw. Only *this* holder's, though —
                // the sim's hold is refcounted per holder, so a second officer
                // still at the prisoner's shoulder keeps his hand where it is,
                // and an entry dropped here never comes back (a grip is only
                // ever registered by a fresh `grab` event, which the sim will
                // not send again for a hold it still considers live).
                _ => broken.push(holder.clone()),
            }
        }
        for holder in broken {
            grips.hand_off(&holder);
        }
    }

    // Sweeping every pose costs an iteration over the whole visible cast, so it
    // happens only while a hold is live — and once more on the frame the last
    // one ends, to put the arm down.
    let any = !aims.is_empty();
    if !any && !*holding {
        return;
    }
    *holding = any;
    for (actor_id, mut pose) in poses.iter_mut() {
        pose.set_grip(aims.get(actor_id).copied());
    }
}

/// The grip point on one body: just below the shoulder joint, in world space.
fn upper_arm_of(position: Vec3) -> Vec3 {
    position + Vec3::Y * (body::SHOULDER_ROOT_Y - GRIP_BELOW_SHOULDER_M)
}

/// Where a body actually is this frame, from its own (parentless) root
/// transform rather than the mirror snapshot the movement channel has already
/// overtaken.
fn body_position(bodies: &Query<(&ActorId, &Transform)>, id: &ActorId) -> Option<Vec3> {
    bodies
        .iter()
        .find(|(actor_id, _)| *actor_id == id)
        .map(|(_, transform)| transform.translation)
}

/// Chest height over an actor's mirror position — the gaze/flight fallback
/// that also works for the bodiless player.
fn chest_point(mirror: &WorldMirror, id: &ActorId) -> Option<Vec3> {
    mirror
        .actor(id)
        .map(|actor| Vec3::from(actor.position_m) + Vec3::Y * HANDLESS_HAND_HEIGHT_M)
}

fn start_gesture_for(
    poses: &mut Query<(&ActorId, &mut BodyPoseState)>,
    id: &ActorId,
    kind: OneShotGesture,
    face: Option<Vec3>,
    now: f64,
) {
    for (actor, mut pose) in poses.iter_mut() {
        if actor == id {
            pose.start_gesture(kind, face, now);
            return;
        }
    }
}

fn pulse_offer_for(
    poses: &mut Query<(&ActorId, &mut BodyPoseState)>,
    id: &ActorId,
    at: Vec3,
    now: f64,
) {
    for (actor, mut pose) in poses.iter_mut() {
        if actor == id {
            pose.pulse_offer(at, now);
            return;
        }
    }
}

/// Moving a prop out of a rig with different height and shoulder scales
/// can leave a slight shear. A free flight needs a unit rotation for slerp.
fn flight_pose(global: &GlobalTransform) -> Transform {
    let mut at = global.compute_transform();
    at.rotation = at.rotation.normalize();
    at
}

/// Detach the giver's in-hand prop (or conjure one at the giving hand) and
/// send it flying toward the recipient's receiving hand.
#[allow(clippy::too_many_arguments)]
fn launch_flight(
    commands: &mut Commands,
    assets: &ItemPropAssets,
    mirror: &WorldMirror,
    props: &Query<(Entity, &HeldProp, &GlobalTransform)>,
    anchors: &Query<(&HandAnchor, &GlobalTransform)>,
    giver: &ActorId,
    recipient: &ActorId,
    item: &ItemId,
    now: f64,
) {
    // Launch point, best first: the actual offered prop in the giver's right
    // hand, the giver's right hand anchor, the giver's mirror position (the
    // player has no body but can still give things).
    let mut visual_key = mirror
        .item(item)
        .map(|item| prop_key(item).to_owned())
        .unwrap_or_else(|| "bundle".into());
    let mut from = None;
    if let Some((entity, prop, global)) = props
        .iter()
        .find(|(_, prop, _)| prop.actor == *giver && prop.item_id == *item)
    {
        from = Some(flight_pose(global));
        visual_key.clone_from(&prop.visual_key);
        commands.entity(entity).despawn();
    }
    let from = from
        .or_else(|| {
            anchors
                .iter()
                .find(|(anchor, _)| anchor.actor == *giver && anchor.side == BodySide::Right)
                .map(|(_, global)| flight_pose(global))
        })
        .or_else(|| chest_point(mirror, giver).map(Transform::from_translation));
    let Some(from) = from else {
        return;
    };
    let root = spawn_prop_root(
        commands,
        assets,
        format!("Handover: {}", item.0),
        &visual_key,
        from,
    );
    commands.entity(root).insert(HandoverFlight {
        item_id: item.clone(),
        to_actor: recipient.clone(),
        visual_key,
        from,
        started_at: now,
    });
}

/// Sweeps every in-flight prop along its giver-hand → recipient-hand arc and
/// retires it on landing (the reconciled carry prop takes over from there).
pub(crate) fn animate_handover_flights(
    mut commands: Commands,
    time: Res<Time>,
    mirror: Res<WorldMirror>,
    rigs: Query<(&ActorId, &BodyRig)>,
    globals: Query<&GlobalTransform>,
    mut flights: Query<(Entity, &HandoverFlight, &mut Transform)>,
) {
    let now = time.elapsed_secs_f64();
    for (entity, flight, mut transform) in &mut flights {
        let t = flight.progress(now);
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // Track the actual grip so a bundle lands on the shoulder and a
        // child's catch already has the scale inherited from their rig.
        let target = rigs
            .iter()
            .find(|(actor, _)| **actor == flight.to_actor)
            .and_then(|(_, rig)| {
                let (parent, at) = attachment(rig, BodySide::Left, &flight.visual_key);
                Some(flight_pose(&globals.get(parent).ok()?.mul_transform(at)))
            })
            .or_else(|| chest_point(&mirror, &flight.to_actor).map(Transform::from_translation));
        let Some(target) = target else {
            commands.entity(entity).despawn();
            continue;
        };
        let eased = t * t * (3.0 - 2.0 * t);
        transform.translation = flight.from.translation.lerp(target.translation, eased)
            + Vec3::Y * (FLIGHT_ARC_M * (PI * t).sin());
        transform.rotation = flight.from.rotation.slerp(target.rotation, eased);
        transform.scale = flight.from.scale.lerp(target.scale, eased);
    }
}

#[cfg(test)]
mod tests {
    mod stocks;

    use bevy::asset::{AssetApp, AssetPlugin};

    use super::*;
    use crate::smart_actors::actors::reconcile_actor_views;
    use crate::smart_actors::model::{
        ActorControl, ActorSnapshot, ItemSnapshot, OfferSnapshot, Position, WorldSnapshot,
    };

    fn item(id: &str, kind: &str, visual_key: &str) -> ItemSnapshot {
        ItemSnapshot {
            id: ItemId(id.into()),
            kind: kind.into(),
            name: id.into(),
            display_plural: format!("{id}s"),
            visual_key: visual_key.into(),
            quantity: 1,
            metadata: Default::default(),
        }
    }

    fn actor(id: &str, holds: &[&str]) -> ActorSnapshot {
        ActorSnapshot {
            resident: None,
            id: ActorId(id.into()),
            name_for_player: id.into(),
            control: ActorControl::Llm,
            position_m: Position::new(0.0, 0.91, 0.0).unwrap(),
            facing_yaw: 0.0,
            appearance: Default::default(),
            holds: holds.iter().map(|held| ItemId((*held).into())).collect(),
            active_gesture: None,
            statuses: Vec::new(),
            pockets: Vec::new(),
        }
    }

    /// `actor`, plus `count` units of `item` tucked into the cheek
    /// (`features/extra_pockets.md`: one pocket entry per stack-unit).
    fn actor_pocketing(id: &str, holds: &[&str], item: &str, count: usize) -> ActorSnapshot {
        let mut snapshot = actor(id, holds);
        snapshot.pockets = (0..count)
            .map(|_| (cathedral_sim::BodySlot::Mouth, ItemId(item.into())))
            .collect();
        snapshot
    }

    fn stack(id: &str, kind: &str, visual_key: &str, quantity: u32) -> ItemSnapshot {
        ItemSnapshot {
            quantity,
            ..item(id, kind, visual_key)
        }
    }

    fn mirror_with(
        actors: Vec<ActorSnapshot>,
        items: Vec<ItemSnapshot>,
        offers: Vec<OfferSnapshot>,
    ) -> WorldMirror {
        let mut player = actor("player", &[]);
        player.control = ActorControl::Player;
        let mut all = vec![player];
        all.extend(actors);
        let mut mirror = WorldMirror::default();
        mirror
            .replace_snapshot(WorldSnapshot {
                world_revision: 1,
                player_id: ActorId("player".into()),
                actors: all,
                items,
                offers,
                road_carts: vec![],
                marks: Vec::new(),
                doors: Vec::new(),
            })
            .unwrap();
        mirror
    }

    /// What one actor's hands should hold. The reconcile indexes the offer
    /// table once for the whole cast and hands each actor its own standing
    /// offer; a test looking at a single actor builds the same index and reads
    /// the same entry out of it, so the two agree by construction.
    fn hand_props(mirror: &WorldMirror, actor: &ActorSnapshot) -> (HandContent, HandContent) {
        let standing = earliest_offers(mirror);
        desired_hand_props(mirror, actor, standing.get(&actor.id).copied(), None)
    }

    #[test]
    fn authored_starting_hands_resolve_the_seeded_bundles_and_tools() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let seed = cathedral_backends::world_data::load_world_seed(
            &root.join("assets"),
            &root.join("lore"),
        )
        .unwrap();
        let world = cathedral_sim::build_world(&seed, Default::default());
        let snapshot = world.public_snapshot(&cathedral_sim::ActorId::from_raw("player"));
        let mut mirror = WorldMirror::default();
        mirror
            .replace_snapshot(WorldSnapshot::from(&snapshot))
            .unwrap();

        let hands: HashMap<_, _> = mirror
            .actors()
            .filter(|a| a.control == ActorControl::Llm)
            .filter_map(|a| {
                desired_hand_props(&mirror, a, None, None)
                    .0
                    .map(|(_, key)| (a.id.0.as_str(), key))
            })
            .collect();
        for (actor, key) in [
            ("p0036", "firewood"),
            ("p002o", "blanket"),
            ("p000p", "knife"),
            ("p005s", "bundle"),
            ("p00ar", "bundle"),
            ("p009f", "dice"),
            ("p0014", "badge"),
        ] {
            assert_eq!(hands[actor], key, "{actor}");
        }
        for (key, count) in [
            ("firewood", 18),
            ("blanket", 15),
            ("knife", 10),
            ("bundle", 4),
        ] {
            assert_eq!(
                hands.values().filter(|k| k.as_str() == key).count(),
                count,
                "{key}"
            );
        }
        // The catalog deliberately gives both the hammer and the parcel
        // the same visual key. An offer must use the same resolution as a carry.
        let mut tool = item("mallet", "tool", "generic");
        tool.name = "small bundle".into();
        let offer = OfferSnapshot {
            giver_id: ActorId("maker".into()),
            item_id: tool.id.clone(),
            target_id: None,
            created_seq: 1,
        };
        let maker = actor("maker", &["mallet"]);
        let mirror = mirror_with(vec![maker.clone()], vec![tool], vec![offer]);
        assert_eq!(hand_props(&mirror, &maker).1.unwrap().1, "tool");
    }

    #[test]
    fn catalog_models_have_complete_geometry_and_distinct_silhouettes() {
        use bevy::mesh::VertexAttributeValues;
        let mut meshes = Assets::<Mesh>::default();
        let models = models::build(&mut meshes);
        let catalog = cathedral_sim::ItemCatalog::embedded();
        for def in catalog.kinds() {
            let item = item("thing", def.kind.as_str(), &def.visual_key);
            let key = prop_key(&item);
            if matches!(
                key,
                "copper_coin"
                    | "stew"
                    | "ale_pot"
                    | "cup"
                    | "bowl"
                    | "apple"
                    | "candle"
                    | "letter"
                    | "page"
                    | "book"
            ) {
                continue;
            }
            assert!(
                models.contains_key(key),
                "{} fell through to the fallback",
                def.kind
            );
            assert_eq!(carry_grip(key) == CarryGrip::Shoulder, key == "firewood");
        }
        let mut sizes = HashMap::new();
        for (&key, handle) in &models {
            let mesh = meshes.get(handle).unwrap();
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("{key} has no positions");
            };
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for &xyz in vertices {
                let v = Vec3::from_array(xyz);
                assert!(v.is_finite(), "{key}");
                min = min.min(v);
                max = max.max(v);
            }
            assert!((max - min).min_element() > 0.0, "{key} is empty or flat");
            for attr in [
                Mesh::ATTRIBUTE_NORMAL,
                Mesh::ATTRIBUTE_COLOR,
                Mesh::ATTRIBUTE_UV_0,
            ] {
                assert_eq!(mesh.attribute(attr).unwrap().len(), vertices.len(), "{key}");
            }
            let indices = mesh.indices().unwrap();
            assert!(
                !indices.is_empty() && indices.iter().all(|i| i < vertices.len()),
                "{key}"
            );
            sizes.insert(key, max - min);
        }
        assert!(sizes["firewood"].z > 0.90 && sizes["firewood"].x < 0.25);
        assert!((0.27..0.32).contains(&sizes["fish"].x) && sizes["fish"].yz().max_element() < 0.08);
        assert!(sizes["blanket"].y > 0.40 && sizes["blanket"].z > 0.25);
        assert!(sizes["knife"].y > 0.22 && sizes["knife"].z < 0.17);
        assert!(sizes["bundle"].max_element() < 0.27);
        assert!(sizes["bucket"].y > 0.38 && sizes["basket"].x > sizes["basket"].z);
        assert!(
            meshes.get(&models["water_pail"]).unwrap().count_vertices()
                > meshes.get(&models["bucket"]).unwrap().count_vertices()
        );
    }

    /// Every part of every thing shows one band of the shared picture and never the edge of another,
    /// and nothing is as bright or as strong in colour as when it was new.
    #[test]
    fn things_are_woven_grained_and_worn() {
        use bevy::mesh::VertexAttributeValues;
        let mut meshes = Assets::<Mesh>::default();
        for (key, handle) in models::build(&mut meshes) {
            let mesh = meshes.get(&handle).unwrap();
            let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("{key} shows no picture")
            };
            let band = |i: usize| match uvs[i][1] * 1024.0 {
                8.0..=504.0 => 0,
                520.0..=760.0 => 1,
                776.0..=1016.0 => 2,
                row => panic!("{key} at row {row}"),
            };
            let corners: Vec<_> = mesh.indices().unwrap().iter().collect();
            for t in corners.chunks_exact(3) {
                assert!(band(t[0]) == band(t[1]) && band(t[1]) == band(t[2]), "{key}");
            }
            let Some(VertexAttributeValues::Float32x4(colors)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("{key} has no colours")
            };
            // The loaf keeps the crust it has on the board.
            for [r, g, b, _] in colors.iter().filter(|_| key != "loaf") {
                let (low, high) = (r.min(*g).min(*b), r.max(*g).max(*b));
                assert!(high < 1.0 && low > 0.0 && high / low < 4.5, "{key}: {r} {g} {b}");
            }
        }
    }

    /// The cloth over an arm and the wood on a shoulder are whole, seen from outside.
    #[test]
    fn blankets_and_sticks_are_not_inside_out() {
        let mut meshes = Assets::<Mesh>::default();
        let models = models::build(&mut meshes);
        for key in ["blanket", "coat", "firewood", "grain_sack", "bundle"] {
            let (at, parts) = body::inside_out::parts_of(meshes.get(&models[key]).unwrap());
            for part in &parts {
                assert!(!body::inside_out::faces_in(&at, part), "{key}: {:?}", at[part[0][0]]);
            }
        }
    }

    pub(super) fn prop_app(mirror: WorldMirror) -> App {
        use crate::controller::PlayerCamera;
        use crate::smart_actors::model::MovementInbox;
        use bevy::{time::TimeUpdateStrategy, transform::TransformPlugin};
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(mirror)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                75,
            )))
            .init_resource::<MovementInbox>()
            .init_resource::<body::ReflexState>()
            .init_resource::<GripHolds>()
            .add_message::<HandoverFeedback>()
            .add_systems(Startup, (setup_item_prop_assets, body::setup_body_assets))
            .add_systems(
                Update,
                (
                    reconcile_actor_views,
                    apply_handover_feedback,
                    reconcile_hand_props,
                    animate_handover_flights,
                    body::animate_body_pose,
                )
                    .chain(),
            );
        app.world_mut()
            .spawn((PlayerCamera, Transform::from_xyz(0.0, 1.5, 2.0)));
        for _ in 0..5 {
            app.update();
        }
        app
    }

    fn prop_mesh(world: &World, prop: Entity) -> Handle<Mesh> {
        use bevy::camera::visibility::VisibilityRange;
        let parts = world.get::<Children>(prop).unwrap();
        assert_eq!(parts.len(), 1, "detail belongs in the shared mesh");
        let part = parts[0];
        let fade = world.get::<VisibilityRange>(part).unwrap();
        assert_eq!(fade.end_margin, body::crowd_fade().end_margin);
        world.get::<Mesh3d>(part).unwrap().0.clone()
    }

    #[test]
    fn hangman_holds_one_upright_pot_then_resumes_his_usual_carry() {
        use cathedral_sim::round::hangman::GILE;
        let mirror = mirror_with(
            vec![
                actor(GILE, &["sticks", "fruit"]),
                actor("a2gpk", &["bread"]),
            ],
            vec![
                item("sticks", "firewood", "firewood"),
                item("fruit", "apple", "apple"),
                item("bread", "loaf", "loaf"),
            ],
            vec![OfferSnapshot {
                item_id: ItemId("fruit".into()),
                giver_id: ActorId(GILE.into()),
                target_id: Some(ActorId("player".into())),
                created_seq: 5,
            }],
        );
        let mut app = prop_app(mirror);
        app.insert_resource(HangmanAle(true));
        for _ in 0..8 {
            app.update();
        }

        let world = app.world_mut();
        let mut pots = world.query::<(&ActorId, &BodyRig, &LadlePot)>();
        let (who, rig, pot) = pots.single(world).unwrap();
        assert_eq!(who.0, GILE);
        let prop = pot.0;
        assert_eq!(world.get::<ChildOf>(prop).unwrap().parent(), rig.left_hand);
        assert_eq!(
            world.get::<Mesh3d>(prop).unwrap().0,
            world.resource::<ItemPropAssets>().models["ladle_pot"]
        );
        let global = |e| *world.get::<GlobalTransform>(e).unwrap();
        let load = global(prop).affine().inverse();
        let palm = global(rig.left_hand).transform_point(Vec3::Y * PROP_IN_HAND_Y);
        assert!(load.transform_point3(palm).length() < 1e-4);
        let up = load.transform_vector3(global(rig.torso).affine().transform_vector3(Vec3::Y));
        assert!(up.normalize().dot(Vec3::Y) > 0.99, "{up:?}");

        let mut holds = world.query::<&HeldProp>();
        let carrying = |p: &HeldProp| p.actor.0 == GILE && p.side == BodySide::Left;
        assert!(!holds.iter(world).any(carrying));
        assert!(
            holds
                .iter(world)
                .any(|p| p.actor.0 == GILE && p.side == BodySide::Right && p.item_id.0 == "fruit")
        );
        assert!(
            holds
                .iter(world)
                .any(|p| p.actor.0 == "a2gpk" && p.item_id.0 == "bread")
        );

        world.resource_mut::<HangmanAle>().0 = false;
        app.update();
        let world = app.world();
        assert!(world.get_entity(prop).is_err());
        assert!(pots.iter(world).next().is_none());
        assert!(
            holds
                .iter(world)
                .any(|p| carrying(p) && p.item_id.0 == "sticks")
        );
    }

    #[test]
    fn drips_borrow_the_filled_pail_without_disturbing_an_offer_or_inventory() {
        let carrier = actor("p005v", &["sticks", "loaf"]);
        let offer = OfferSnapshot {
            giver_id: carrier.id.clone(),
            target_id: None,
            item_id: ItemId("loaf".into()),
            created_seq: 1,
        };
        let mut app = prop_app(mirror_with(
            vec![carrier.clone()],
            vec![
                item("sticks", "firewood", "firewood"),
                item("loaf", "loaf", "loaf"),
            ],
            vec![offer],
        ));
        let mut held = app.world_mut().query::<(&HeldProp, &ChildOf)>();
        assert_eq!(held.iter(app.world()).count(), 2);
        let mesh_count = app.world().resource::<Assets<Mesh>>().len();
        let id = cathedral_sim::ActorId::from_raw("p005v");
        app.insert_resource(Pails([id].into_iter().collect()));
        app.update();
        let mut pails = app.world_mut().query::<(&BodyRig, &DrawnPail)>();
        let world = app.world();
        let (rig, &DrawnPail(pail)) = pails.single(world).unwrap();
        let shoulder = rig.torso;
        assert_eq!(world.get::<ChildOf>(pail).unwrap().parent(), rig.left_hand);
        assert_eq!(
            prop_mesh(world, pail),
            world.resource::<ItemPropAssets>().models["water_pail"]
        );
        let (offered, hand) = held.single(world).unwrap();
        assert_eq!(offered.item_id, ItemId("loaf".into()));
        assert_eq!(hand.parent(), rig.right_hand);
        app.update();
        assert_eq!(pails.single(app.world()).unwrap().1.0, pail);

        app.world_mut().resource_mut::<Pails>().0.clear();
        app.update();
        let world = app.world();
        assert!(pails.iter(world).next().is_none());
        assert!(world.get_entity(pail).is_err());
        assert_eq!(held.iter(world).count(), 2);
        assert!(
            held.iter(world)
                .any(|(prop, parent)| prop.visual_key == "firewood" && parent.parent() == shoulder)
        );
        assert_eq!(world.resource::<Assets<Mesh>>().len(), mesh_count);
        assert_eq!(
            world
                .resource::<WorldMirror>()
                .actor(&carrier.id)
                .unwrap()
                .holds,
            carrier.holds
        );
    }

    #[test]
    fn a_pot_and_a_pail_can_coexist_but_never_on_the_same_hand() {
        use cathedral_sim::round::hangman::GILE;

        let mut app = prop_app(mirror_with(
            vec![actor(GILE, &["sticks"]), actor("p005v", &["loaf"])],
            vec![
                item("sticks", "firewood", "firewood"),
                item("loaf", "loaf", "loaf"),
            ],
            vec![OfferSnapshot {
                item_id: ItemId("loaf".into()),
                giver_id: ActorId("p005v".into()),
                target_id: None,
                created_seq: 1,
            }],
        ));
        // Exercise both temporary claims in the same reconciliation pass,
        // including a stale claim on Gile's occupied hand.
        let carriers = [GILE, "p005v"].map(cathedral_sim::ActorId::from_raw);
        app.insert_resource(Pails(carriers.into_iter().collect()))
            .insert_resource(HangmanAle(true));
        app.update();
        let world = app.world_mut();
        let mut pots = world.query_filtered::<&ActorId, With<LadlePot>>();
        let mut pails = world.query_filtered::<&ActorId, With<DrawnPail>>();
        let mut held = world.query::<&HeldProp>();
        assert_eq!(pots.single(world).unwrap().0, GILE);
        assert_eq!(pails.single(world).unwrap().0, "p005v");
        let offer = held.single(world).unwrap();
        assert_eq!(offer.item_id.0, "loaf");
        assert_eq!(offer.side, BodySide::Right);

        world.resource_mut::<Pails>().0.clear();
        app.update();
        assert_eq!(pots.single(app.world()).unwrap().0, GILE);
        assert!(pails.iter(app.world()).next().is_none());
        app.world_mut().resource_mut::<HangmanAle>().0 = false;
        app.update();
        assert!(pots.iter(app.world()).next().is_none());
        assert_eq!(held.iter(app.world()).count(), 2);
    }

    #[test]
    fn loaded_arms_meet_the_grip_in_motion_and_at_distance() {
        use crate::smart_actors::model::{MotionSample, MovementInbox};
        let mut distant = actor("distant", &["other"]);
        distant.position_m = Position::new(130.0, 0.91, 0.0).unwrap();
        let mirror = mirror_with(
            vec![
                actor("wood", &["sticks"]),
                distant,
                actor("cloth", &["rug"]),
                actor("seller", &["pail"]),
            ],
            vec![
                item("sticks", "firewood", "firewood"),
                item("other", "firewood", "firewood"),
                item("rug", "blanket", "blanket"),
                item("pail", "water", "water_pail"),
            ],
            vec![],
        );
        let mut app = prop_app(mirror);
        for seq in 1..=5 {
            app.world_mut().resource_mut::<MovementInbox>().0.insert(
                ActorId("wood".into()),
                MotionSample {
                    speed: 1.1,
                    gait_phase: seq as f32 * 0.15,
                    seq,
                    ..default()
                },
            );
            app.update();
        }

        let world = app.world_mut();
        let mut rigs = world.query::<(&ActorId, &BodyRig)>();
        let mut props = world.query::<(Entity, &HeldProp, &ChildOf)>();
        assert_eq!(props.iter(world).count(), 4);
        let global = |e| *world.get::<GlobalTransform>(e).unwrap();
        for (actor, rig) in rigs.iter(world) {
            let (entity, prop, parent) = props
                .iter(world)
                .find(|(_, p, _)| &p.actor == actor)
                .unwrap();
            assert_eq!(prop.side, BodySide::Left);
            let assets = world.resource::<ItemPropAssets>();
            assert_eq!(
                prop_mesh(world, entity),
                assets.models[prop.visual_key.as_str()]
            );
            let load = global(entity).affine().inverse();
            let palm = global(rig.left_hand).transform_point(Vec3::Y * PROP_IN_HAND_Y);
            let grip = load.transform_point3(palm);
            match prop.visual_key.as_str() {
                "firewood" => {
                    assert_eq!(parent.parent(), rig.torso);
                    // The hand rests on the outer circumference of the front lashing.
                    assert!((grip.xy().length() - 0.074).abs() < 0.022, "{grip:?}");
                    assert!((grip.z + 0.31).abs() < 0.04, "{grip:?}");
                    assert!(palm.y > global(rig.left_forearm).translation().y + 0.20);
                }
                "water_pail" => {
                    assert_eq!(parent.parent(), rig.left_hand);
                    assert!(grip.length() < 1e-4);
                    let torso = global(rig.torso).affine();
                    let at = torso.inverse().transform_point3(palm);
                    assert!(
                        at.x < -0.34 && at.y < -0.22,
                        "lowered, outside the thigh: {at:?}"
                    );
                    assert!(
                        load.transform_vector3(torso.transform_vector3(Vec3::Y))
                            .distance(Vec3::Y)
                            < 1e-4,
                        "pail is upright"
                    );
                }
                "blanket" => {
                    assert_eq!(parent.parent(), rig.left_hand);
                    let wrist = global(rig.left_forearm).transform_point(-Vec3::Y * 0.26);
                    let fold = load.transform_point3(wrist);
                    assert!(fold.x.abs() < 0.035 && fold.z.abs() < 0.030, "{fold:?}");
                    assert!(fold.y.abs() < 0.035);
                }
                other => panic!("unexpected prop {other}"),
            }
        }
    }

    #[test]
    fn stall_sale_passes_one_scored_loaf_to_the_buyers_palm() {
        use bevy::camera::primitives::MeshAabb;

        let scene = |sold: bool| {
            let mut buyer = actor("buyer", if sold { &["sold"] } else { &[] });
            buyer.position_m = Position::new(0.0, 0.91, -1.5).unwrap();
            let items = sold
                .then(|| item("sold", "loaf", "loaf"))
                .into_iter()
                .collect();
            mirror_with(vec![actor("davqn", &[]), buyer], items, vec![])
        };
        let mut app = prop_app(scene(false));
        let world = app.world_mut();
        let mut held = world.query::<(Entity, &HeldProp, &ChildOf)>();
        let mut flights = world.query::<(Entity, &HandoverFlight)>();
        let palm = world
            .query::<(&ActorId, &BodyRig)>()
            .iter(world)
            .find(|(id, _)| id.0 == "buyer")
            .unwrap()
            .1
            .left_hand;
        let handle = world.resource::<ItemPropAssets>().models["loaf"].clone();
        let mesh = world.resource::<Assets<Mesh>>().get(&handle).unwrap();
        let board = crate::city::bread_board::loaf_mesh();
        assert_eq!(mesh.indices(), board.indices());
        // The same crust, laid over the grey of the picture.
        let crust = |mesh: &Mesh| match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) => colors.clone(),
            _ => panic!("a loaf without colours"),
        };
        let grey = Color::srgb_u8(182, 182, 182).to_linear().red;
        let (carried, baked) = (crust(mesh), crust(&board));
        assert_eq!(carried.len(), baked.len());
        for (c, b) in carried.iter().zip(&baked) {
            assert!((0..3).all(|i| (c[i] * grey - b[i]).abs() < 1e-4), "{c:?} {b:?}");
        }
        let bounds = mesh.compute_aabb().unwrap();
        assert!(bounds.center.length() < 1e-5);
        let size = Vec3::from(bounds.half_extents) * 2.0;
        assert!(size.distance(Vec3::new(0.27, 0.135, 0.18)) < 1e-5);

        // A stall sale has no standing offer. The engine reports the
        // destination item in the same poll as the buyer's new inventory.
        app.insert_resource(scene(true));
        app.world_mut().write_message(HandoverFeedback::StallSale {
            vendor: ActorId("davqn".into()),
            buyer: ActorId("buyer".into()),
            item: ItemId("sold".into()),
        });
        for frame in 0..6 {
            app.update();
            let world = app.world();
            assert_eq!(held.iter(world).count() + flights.iter(world).count(), 1);
            let root = if frame < 4 {
                flights.single(world).unwrap().0
            } else {
                let (root, prop, parent) = held.single(world).unwrap();
                assert_eq!(prop.item_id.0, "sold");
                assert_eq!(parent.parent(), palm);
                let at = world.get::<Transform>(root).unwrap();
                assert_eq!(at.translation, Vec3::Y * PROP_IN_HAND_Y);
                assert_eq!(at.scale, Vec3::ONE);
                root
            };
            assert_eq!(prop_mesh(world, root), handle);
            let part = world.get::<Children>(root).unwrap()[0];
            let paint = world.get::<MeshMaterial3d<StandardMaterial>>(part).unwrap();
            assert_eq!(paint.0, world.resource::<ItemPropAssets>().painted);
        }
    }

    #[test]
    fn firewood_moves_from_shoulder_to_offer_to_a_smaller_carrier_without_a_gap() {
        let scene = |offered: bool, accepted: bool| {
            let giver = actor("giver", if accepted { &[] } else { &["load"] });
            let mut receiver = actor("receiver", if accepted { &["load"] } else { &[] });
            receiver.position_m = Position::new(0.0, 0.91, -2.0).unwrap();
            let offers = if offered {
                vec![OfferSnapshot {
                    giver_id: giver.id.clone(),
                    target_id: Some(receiver.id.clone()),
                    item_id: ItemId("load".into()),
                    created_seq: 1,
                }]
            } else {
                vec![]
            };
            mirror_with(
                vec![giver, receiver],
                vec![item("load", "firewood", "firewood")],
                offers,
            )
        };
        let mut app = prop_app(scene(false, false));
        let world = app.world_mut();
        let mut rigs = world.query::<(Entity, &ActorId, &BodyRig)>();
        let mut held = world.query::<(Entity, &HeldProp, &ChildOf)>();
        let mut flights = world.query::<(Entity, &HandoverFlight)>();
        let (_, _, giver) = rigs.iter(world).find(|(_, a, _)| a.0 == "giver").unwrap();
        let (receiver, _, receiving_rig) = rigs
            .iter(world)
            .find(|(_, a, _)| a.0 == "receiver")
            .unwrap();
        let (right, shoulder) = (giver.right_hand, receiving_rig.torso);
        let receiving_hand = receiving_rig.left_hand;
        let (carried, _, parent) = held.single(world).unwrap();
        assert_eq!(parent.parent(), giver.torso);
        let mesh = prop_mesh(world, carried);
        let shoulder_offset = *world.get::<Transform>(carried).unwrap();
        let resources = world.resource::<Assets<Mesh>>().len();

        // Apply scale above the entire rig, without relying on how a particular
        // age is represented in the appearance or which joint owns stature.
        let small = world.spawn(Transform::from_scale(Vec3::splat(0.65))).id();
        world.entity_mut(receiver).insert(ChildOf(small));
        app.insert_resource(scene(true, false));
        for _ in 0..5 {
            app.update();
        }
        let world = app.world();
        let (offered, prop, parent) = held.single(world).unwrap();
        assert_eq!(parent.parent(), right);
        assert_eq!(prop.side, BodySide::Right);
        assert_eq!(prop_mesh(world, offered), mesh);
        let start = world.get::<GlobalTransform>(offered).unwrap().translation();

        app.insert_resource(scene(false, true));
        app.world_mut().write_message(HandoverFeedback::Accepted {
            giver: ActorId("giver".into()),
            recipient: ActorId("receiver".into()),
            item: ItemId("load".into()),
        });
        // One 75 ms tick per frame. The 300 ms flight retires on frame 4.
        for frame in 0..=5 {
            app.update();
            let world = app.world();
            assert_eq!(
                held.iter(world).count() + flights.iter(world).count(),
                1,
                "frame {frame}"
            );
            if frame < 4 {
                let (entity, flight) = flights.single(world).unwrap();
                assert_eq!(prop_mesh(world, entity), mesh);
                assert!(flight.from.translation.distance(start) < 1e-5);
                if frame == 3 {
                    let at = world.get::<Transform>(entity).unwrap();
                    assert!(
                        at.scale.max_element() < 0.82,
                        "scaling toward the smaller rig"
                    );
                    let target = world
                        .get::<GlobalTransform>(shoulder)
                        .unwrap()
                        .mul_transform(shoulder_offset)
                        .translation();
                    assert!(at.translation.distance(target) < at.translation.distance(start));
                }
            } else {
                let (entity, prop, parent) = held.single(world).unwrap();
                assert_eq!(prop.actor.0, "receiver");
                assert_eq!(parent.parent(), shoulder);
                assert_eq!(*world.get::<Transform>(entity).unwrap(), shoulder_offset);
                assert_eq!(prop_mesh(world, entity), mesh);
            }
        }
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), resources);

        // Emptying the hand retires the mesh and lets the raised arm relax.
        app.insert_resource(mirror_with(
            vec![actor("giver", &[]), actor("receiver", &[])],
            vec![],
            vec![],
        ));
        for _ in 0..5 {
            app.update();
        }
        let world = app.world();
        assert!(held.iter(world).next().is_none());
        let torso = world.get::<GlobalTransform>(shoulder).unwrap().affine();
        let hand = world
            .get::<GlobalTransform>(receiving_hand)
            .unwrap()
            .translation();
        assert!(torso.inverse().transform_point3(hand).y < 0.0);
    }

    /// §6's hand assignment: the offered item sits in the RIGHT hand, the
    /// carry falls to the first held item that is neither the offer nor a
    /// spark wallet.
    #[test]
    fn offered_item_takes_the_right_hand_and_carry_skips_it() {
        let mirror = mirror_with(
            vec![actor("ilse", &["wallet", "fish", "loaf"])],
            vec![
                item("wallet", "spark", "copper_coin"),
                item("fish", "herring", "fish"),
                item("loaf", "loaf", "loaf"),
            ],
            vec![OfferSnapshot {
                item_id: ItemId("fish".into()),
                giver_id: ActorId("ilse".into()),
                target_id: Some(ActorId("player".into())),
                created_seq: 5,
            }],
        );
        let snapshot = mirror.actor(&ActorId("ilse".into())).unwrap().clone();
        let (left, right) = hand_props(&mirror, &snapshot);
        assert_eq!(right, Some((ItemId("fish".into()), "fish".into())));
        assert_eq!(
            left,
            Some((ItemId("loaf".into()), "loaf".into())),
            "carry skips the wallet and the offered fish"
        );
    }

    /// Concealment (`features/extra_pockets.md`): a stack with every unit
    /// pocketed shows no carry prop — that is the entire point of a cheek —
    /// while a stack with units still in the open keeps its prop.
    #[test]
    fn a_fully_pocketed_stack_renders_no_carry_prop() {
        let hidden = mirror_with(
            vec![actor_pocketing("ilse", &["loaf"], "loaf", 1)],
            vec![item("loaf", "loaf", "loaf")],
            vec![],
        );
        let snapshot = hidden.actor(&ActorId("ilse".into())).unwrap().clone();
        let (left, right) = hand_props(&hidden, &snapshot);
        assert_eq!(left, None, "a pocketed loaf is out of sight");
        assert_eq!(right, None);

        let partial = mirror_with(
            vec![actor_pocketing("ilse", &["herrings"], "herrings", 1)],
            vec![stack("herrings", "herring", "fish", 2)],
            vec![],
        );
        let snapshot = partial.actor(&ActorId("ilse".into())).unwrap().clone();
        let (left, _) = hand_props(&partial, &snapshot);
        assert_eq!(
            left,
            Some((ItemId("herrings".into()), "fish".into())),
            "one of two herrings is still in the open"
        );
    }

    /// At the doors of the Lanthorn they put away what they carry. It is theirs all the while,
    /// and in their hands again outside. Whoever holds something out goes on doing so.
    #[test]
    fn nobody_carries_fish_to_the_prayers() {
        use crate::smart_actors::model::MotionSample;

        let mut people = vec![
            actor("ilse", &["fish"]),
            actor("hodge", &["sticks"]),
            actor("gude", &["blanket", "loaf"]),
            actor("verger", &["candle"]),
        ];
        // This one has not taken a step since the city was loaded.
        people[3].position_m = Position::new(3.0, 0.91, 60.0).unwrap();
        let mut app = prop_app(mirror_with(
            people,
            vec![
                item("fish", "herring", "fish"),
                item("sticks", "firewood", "firewood"),
                item("blanket", "blanket", "blanket"),
                item("loaf", "loaf", "loaf"),
                item("candle", "candle", "candle"),
            ],
            vec![OfferSnapshot {
                item_id: ItemId("loaf".into()),
                giver_id: ActorId("gude".into()),
                target_id: None,
                created_seq: 1,
            }],
        ));
        let held = |app: &mut App| {
            let world = app.world_mut();
            let mut props = world.query::<&HeldProp>();
            let mut held: Vec<String> = props
                .iter(world)
                .map(|prop| prop.item_id.0.clone())
                .collect();
            held.sort();
            held
        };
        // As it was while nobody asked where they are.
        let all = ["blanket", "candle", "fish", "loaf", "sticks"];
        assert_eq!(held(&mut app), all);
        app.init_resource::<AtPrayer>()
            .add_systems(Update, follow_nave.before(reconcile_hand_props));
        for (x, z, inside) in [
            (0.0, 90.0, false),
            (2.0, 80.0, true),
            (-8.0, 50.0, true),
            // Beside the church, as far from the altar.
            (50.0, 50.0, false),
            (8.0, 60.0, true),
            (0.0, 82.0, false),
        ] {
            for id in ["ilse", "hodge", "gude"] {
                app.world_mut().resource_mut::<MovementInbox>().0.insert(
                    ActorId(id.into()),
                    MotionSample {
                        position: Vec3::new(x, 0.91, z),
                        ..default()
                    },
                );
            }
            // The second time with a snapshot that has them where they set out.
            for _ in 0..2 {
                app.update();
                if inside {
                    assert_eq!(held(&mut app), ["loaf"], "{x} {z}");
                } else {
                    let all = ["blanket", "fish", "loaf", "sticks"];
                    assert_eq!(held(&mut app), all, "{x} {z}");
                }
                app.world_mut().resource_mut::<WorldMirror>().set_changed();
            }
            let praying = &app.world().resource::<AtPrayer>().0;
            assert!(praying.contains(&ActorId("verger".into())));
            assert_eq!(praying.len(), if inside { 4 } else { 1 });
            let mirror = app.world().resource::<WorldMirror>();
            let ilse = mirror.actor(&ActorId("ilse".into())).unwrap();
            assert_eq!(ilse.holds, [ItemId("fish".into())]);
        }

        // With a child in her arms she has no hands to fold, and has them again after.
        let ilse = ActorId("ilse".into());
        for lift in [Some(0.0), Some(1.0), None] {
            let mut inbox = app.world_mut().resource_mut::<MovementInbox>();
            let sample = inbox.0.get_mut(&ilse).unwrap();
            sample.position = Vec3::new(1.0, 0.91, 32.0);
            sample.swaddle_lift = lift;
            app.update();
            let praying = &app.world().resource::<AtPrayer>().0;
            assert_eq!(praying.contains(&ilse), lift.is_none(), "{lift:?}");
        }
    }

    /// The whole cast holds a spark wallet; it must never render as carry.
    #[test]
    fn a_lone_wallet_leaves_the_hands_empty() {
        let mirror = mirror_with(
            vec![actor("anyone", &["wallet"])],
            vec![item("wallet", "spark", "copper_coin")],
            vec![],
        );
        let snapshot = mirror.actor(&ActorId("anyone".into())).unwrap().clone();
        let (left, right) = hand_props(&mirror, &snapshot);
        assert_eq!(left, None);
        assert_eq!(right, None);
    }

    /// §6's accepted loss: of several simultaneous offers only the oldest is
    /// in-hand; the rest exist only in text.
    #[test]
    fn only_the_oldest_offer_is_in_hand() {
        let offer = |item: &str, seq: u64| OfferSnapshot {
            item_id: ItemId(item.into()),
            giver_id: ActorId("ilse".into()),
            target_id: None,
            created_seq: seq,
        };
        let mirror = mirror_with(
            vec![actor("ilse", &["fish", "loaf"])],
            vec![item("fish", "herring", "fish"), item("loaf", "loaf", "loaf")],
            vec![offer("loaf", 9), offer("fish", 4)],
        );
        let snapshot = mirror.actor(&ActorId("ilse".into())).unwrap().clone();
        let (left, right) = hand_props(&mirror, &snapshot);
        assert_eq!(
            right,
            Some((ItemId("fish".into()), "fish".into())),
            "the older offer wins the hand"
        );
        assert_eq!(
            left,
            Some((ItemId("loaf".into()), "loaf".into())),
            "the newer offer's item stays an ordinary carry"
        );
    }

    /// The reconcile indexes the offer table once instead of scanning it per
    /// actor, so the index has to answer per giver and settle an exact
    /// `created_seq` tie exactly as the per-actor `min_by` did: on the item id.
    #[test]
    fn the_offer_index_answers_per_giver_and_breaks_ties_on_the_item() {
        let offer = |giver: &str, item: &str, seq: u64| OfferSnapshot {
            item_id: ItemId(item.into()),
            giver_id: ActorId(giver.into()),
            target_id: None,
            created_seq: seq,
        };
        let mirror = mirror_with(
            vec![
                actor("ilse", &["apple", "loaf", "pear"]),
                actor("odo", &["fish"]),
            ],
            vec![
                item("apple", "apple", "apple"),
                item("loaf", "loaf", "loaf"),
                item("pear", "pear", "apple"),
                item("fish", "herring", "fish"),
            ],
            vec![
                offer("ilse", "pear", 7),
                offer("ilse", "loaf", 4),
                offer("odo", "fish", 9),
                offer("ilse", "apple", 4),
            ],
        );
        let index = earliest_offers(&mirror);
        assert_eq!(index.len(), 2, "one standing offer per giver, not per offer");
        let standing = |giver: &str| {
            index
                .get(&ActorId(giver.into()))
                .map(|offer| offer.item_id.0.clone())
        };
        assert_eq!(
            standing("ilse").as_deref(),
            Some("apple"),
            "the oldest sequence wins, and an exact tie goes to the lower item id"
        );
        assert_eq!(standing("odo").as_deref(), Some("fish"));
    }

    /// The fan's Create/Keep/Replace contract, kept for the in-hand prop.
    #[test]
    fn prop_create_keep_and_replace_are_distinct() {
        let current = HeldProp {
            actor: ActorId("ilse".into()),
            side: BodySide::Left,
            item_id: ItemId("fish".into()),
            visual_key: "fish".into(),
        };
        assert_eq!(
            prop_disposition(None, &ItemId("fish".into()), "fish"),
            PropDisposition::Create
        );
        assert_eq!(
            prop_disposition(Some(&current), &ItemId("fish".into()), "fish"),
            PropDisposition::Keep
        );
        assert_eq!(
            prop_disposition(Some(&current), &ItemId("eel".into()), "fish"),
            PropDisposition::Replace
        );
        assert_eq!(
            prop_disposition(Some(&current), &ItemId("fish".into()), "generic"),
            PropDisposition::Replace
        );
    }

    /// End-to-end through the real systems: a carried loaf grows a prop under
    /// the LEFT hand anchor, an offered fish under the RIGHT; dropping the
    /// offer from the snapshot retires its prop (snapshot omission stays the
    /// only removal signal).
    #[test]
    fn hand_props_reconcile_from_the_snapshot() {
        let snapshot = |world_revision: u64, offers: Vec<OfferSnapshot>| WorldSnapshot {
            world_revision,
            player_id: ActorId("player".into()),
            actors: vec![
                {
                    let mut player = actor("player", &[]);
                    player.control = ActorControl::Player;
                    player
                },
                actor("ilse", &["loaf", "fish"]),
            ],
            items: vec![
                item("loaf", "loaf", "loaf"),
                item("fish", "herring", "fish"),
            ],
            offers,
            road_carts: vec![],
            marks: Vec::new(),
            doors: Vec::new(),
        };
        let offer = vec![OfferSnapshot {
            item_id: ItemId("fish".into()),
            giver_id: ActorId("ilse".into()),
            target_id: Some(ActorId("player".into())),
            created_seq: 2,
        }];
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(snapshot(1, offer)).unwrap();

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(mirror)
            .add_systems(
                Startup,
                (
                    setup_item_prop_assets,
                    crate::smart_actors::body::setup_body_assets,
                ),
            )
            .add_systems(
                Update,
                (reconcile_actor_views, reconcile_hand_props).chain(),
            );
        app.update();

        let world = app.world_mut();
        let mut held: Vec<(ActorId, BodySide, ItemId, Entity)> = world
            .query::<(Entity, &HeldProp)>()
            .iter(world)
            .map(|(entity, prop)| {
                (prop.actor.clone(), prop.side, prop.item_id.clone(), entity)
            })
            .collect();
        held.sort_by_key(|(_, side, ..)| *side == BodySide::Right);
        assert_eq!(held.len(), 2, "one prop per occupied hand");
        assert_eq!(
            (&held[0].0.0[..], held[0].1, &held[0].2.0[..]),
            ("ilse", BodySide::Left, "loaf")
        );
        assert_eq!(
            (&held[1].0.0[..], held[1].1, &held[1].2.0[..]),
            ("ilse", BodySide::Right, "fish")
        );
        // Each prop is parented to the matching hand anchor.
        for (actor_id, side, _, entity) in &held {
            let anchor = world.entity(*entity).get::<ChildOf>().unwrap().parent();
            let hand = world.entity(anchor).get::<HandAnchor>().unwrap();
            assert_eq!(&hand.actor, actor_id);
            assert_eq!(hand.side, *side);
        }
        // The pose state received the L2 targets: carrying, offering.
        let mut poses = world.query::<(&ActorId, &BodyPoseState)>();
        assert!(
            poses
                .iter(world)
                .any(|(id, _)| id.0 == "ilse"),
            "the puppet has a pose state"
        );

        // Retract: the offer leaves the snapshot; only the carry prop stays
        // (the fish drops back to being an in-holds carry candidate, but the
        // loaf is first in holds).
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(snapshot(2, vec![]))
            .unwrap();
        app.update();
        app.update();
        let world = app.world_mut();
        let remaining: Vec<BodySide> = world
            .query::<&HeldProp>()
            .iter(world)
            .map(|prop| prop.side)
            .collect();
        assert_eq!(
            remaining,
            vec![BodySide::Left],
            "the offered prop retires with its offer"
        );
    }

    /// The visible hand (`law_and_order.md` M4c). Unlike every other reach in
    /// this file, a grip is not a beat: it goes onto the prisoner's upper arm,
    /// *stays* there frame after frame, and comes off on the answering event —
    /// or, for the release paths the sim takes silently, when the two of them
    /// are no longer close enough to be holding each other at all.
    #[test]
    fn a_grip_holds_the_arm_until_the_law_lets_go() {
        let standing = |world_revision: u64, apart_m: f32| WorldSnapshot {
            world_revision,
            player_id: ActorId("player".into()),
            actors: vec![
                {
                    let mut player = actor("player", &[]);
                    player.control = ActorControl::Player;
                    player
                },
                actor("ashe", &[]),
                {
                    let mut thief = actor("thief", &[]);
                    thief.position_m = Position::new(apart_m, 0.91, 0.0).unwrap();
                    thief
                },
            ],
            items: vec![],
            offers: vec![],
            road_carts: vec![],
            marks: Vec::new(),
            doors: Vec::new(),
        };
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(standing(1, 1.0)).unwrap();

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .add_message::<HandoverFeedback>()
            .init_resource::<GripHolds>()
            .insert_resource(mirror)
            .add_systems(
                Startup,
                (
                    setup_item_prop_assets,
                    crate::smart_actors::body::setup_body_assets,
                ),
            )
            .add_systems(
                Update,
                (
                    reconcile_actor_views,
                    apply_handover_feedback,
                    hold_the_seized,
                )
                    .chain(),
            );
        app.update();

        let grip_of = |app: &mut App, id: &str| -> Option<Vec3> {
            let world = app.world_mut();
            world
                .query::<(&ActorId, &BodyPoseState)>()
                .iter(world)
                .find(|(actor_id, _)| actor_id.0 == id)
                .and_then(|(_, pose)| pose.grip())
        };
        assert_eq!(grip_of(&mut app, "ashe"), None, "nobody is held yet");

        app.world_mut().write_message(HandoverFeedback::TookHold {
            holder: ActorId("ashe".into()),
            prisoner: ActorId("thief".into()),
        });
        app.update();
        let arm =
            Vec3::new(1.0, 0.91, 0.0) + Vec3::Y * (body::SHOULDER_ROOT_Y - GRIP_BELOW_SHOULDER_M);
        assert_eq!(
            grip_of(&mut app, "ashe"),
            Some(arm),
            "the hand lands just below the prisoner's shoulder"
        );

        // The whole point of M4c's hand: it is still there next frame, with no
        // event to renew it.
        app.update();
        assert_eq!(grip_of(&mut app, "ashe"), Some(arm), "and it stays");
        assert_eq!(grip_of(&mut app, "thief"), None, "the held arm is not theirs");

        // An arm cannot follow past its own length: whatever ended this hold
        // without saying so (the dead-man timer, a station's four minutes), the
        // two of them standing apart ends the presentation of it.
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(standing(2, GRIP_BREAKS_AT_M + 1.0))
            .unwrap();
        app.update();
        assert_eq!(grip_of(&mut app, "ashe"), None, "out of reach, so out of hand");

        // And the ordinary path: `release` takes every hand off at once.
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(standing(3, 1.0))
            .unwrap();
        app.world_mut().write_message(HandoverFeedback::TookHold {
            holder: ActorId("ashe".into()),
            prisoner: ActorId("thief".into()),
        });
        app.update();
        assert_eq!(grip_of(&mut app, "ashe"), Some(arm));
        app.world_mut().write_message(HandoverFeedback::HandsOff {
            prisoner: ActorId("thief".into()),
        });
        app.update();
        assert_eq!(grip_of(&mut app, "ashe"), None, "the law let go");
    }

    /// The reach backstop measures one *pair*, and must only end that pair:
    /// the sim's hold is refcounted per holder (`CustodyRecord::holders`), so
    /// two officers on one runner is a modelled state, and the one nudged out
    /// of reach takes his own arm off and nobody else's. Nothing would ever put
    /// the other back — a grip is only ever registered by a fresh `grab`.
    #[test]
    fn one_holder_losing_his_reach_leaves_the_other_hand_on() {
        let standing = |world_revision: u64, ashe_x: f32| WorldSnapshot {
            world_revision,
            player_id: ActorId("player".into()),
            actors: vec![
                {
                    let mut player = actor("player", &[]);
                    player.control = ActorControl::Player;
                    player
                },
                {
                    let mut ashe = actor("ashe", &[]);
                    ashe.position_m = Position::new(ashe_x, 0.91, 0.0).unwrap();
                    ashe
                },
                // Odo never moves: a pace off the runner's shoulder throughout.
                actor("odo", &[]),
                {
                    let mut runner = actor("runner", &[]);
                    runner.position_m = Position::new(1.0, 0.91, 0.0).unwrap();
                    runner
                },
            ],
            items: vec![],
            offers: vec![],
            road_carts: vec![],
            marks: Vec::new(),
            doors: Vec::new(),
        };
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(standing(1, 0.0)).unwrap();

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .add_message::<HandoverFeedback>()
            .init_resource::<GripHolds>()
            .insert_resource(mirror)
            .add_systems(
                Startup,
                (
                    setup_item_prop_assets,
                    crate::smart_actors::body::setup_body_assets,
                ),
            )
            .add_systems(
                Update,
                (
                    reconcile_actor_views,
                    apply_handover_feedback,
                    hold_the_seized,
                )
                    .chain(),
            );
        app.update();

        let grip_of = |app: &mut App, id: &str| -> Option<Vec3> {
            let world = app.world_mut();
            world
                .query::<(&ActorId, &BodyPoseState)>()
                .iter(world)
                .find(|(actor_id, _)| actor_id.0 == id)
                .and_then(|(_, pose)| pose.grip())
        };

        for holder in ["ashe", "odo"] {
            app.world_mut().write_message(HandoverFeedback::TookHold {
                holder: ActorId(holder.into()),
                prisoner: ActorId("runner".into()),
            });
        }
        app.update();
        let arm =
            Vec3::new(1.0, 0.91, 0.0) + Vec3::Y * (body::SHOULDER_ROOT_Y - GRIP_BELOW_SHOULDER_M);
        assert_eq!(grip_of(&mut app, "ashe"), Some(arm), "both have hold");
        assert_eq!(grip_of(&mut app, "odo"), Some(arm));

        // The separation pass shoulders Ashe out past his own arm's length.
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(standing(2, GRIP_BREAKS_AT_M + 2.0))
            .unwrap();
        app.update();
        assert_eq!(grip_of(&mut app, "ashe"), None, "his reach broke, so his hand");
        assert_eq!(
            grip_of(&mut app, "odo"),
            Some(arm),
            "but Odo is still at the shoulder, and stays there"
        );

        // And he keeps it: the register was not emptied behind him, so the next
        // frame draws the same arm without a single event to renew it.
        app.update();
        assert_eq!(grip_of(&mut app, "odo"), Some(arm), "frame after frame");
    }
}
