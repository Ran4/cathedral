//! What the lodger has set down in the room above the Ox (`features/implemented/eget_rum.md`, R4): how it lies
//! there, and the hand that sets it down.
//!
//! The engine knows where each thing lies (`cathedral_sim::keepsakes`), and here it is drawn there,
//! as the same thing is in somebody's hand. The right mouse button sets down what is selected: for
//! as long as it is held one sees the thing, as if it were of glass, where the crosshair rests, the
//! wheel turns it, and it stands there when one lets go. U takes up what the crosshair rests on, and
//! P lights it, if it is a thing that one lights.

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    input::mouse::AccumulatedMouseScroll,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    platform::collections::HashMap,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::{
    keepsakes::{self, Amiss, BREADTHS, Room, SetDown},
    rooms::{FURNITURE_REACH_M, Surface},
    things::FurnitureOp,
};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::{
    ROOMS, SmartActorRuntime,
    body::firelight::{self, Loose},
    hands::{ItemPropAssets, models},
    hud::SmartActorHudState,
    interaction::{InteractionState, PendingKind, PlayerIntent, PlayerSpatialState},
    lodging::PlayerLodging,
    model::{ItemId, WorldMirror},
    targeting::ActorFocus,
};
use crate::{
    city::hungry_ox::{
        all_round::Part,
        loft::{
            Candles,
            chamber::{self, Chamber},
        },
    },
    controller::{PlayerCamera, PlayerController},
    map::MapState,
};

const REACH: f32 = FURNITURE_REACH_M as f32;
/// The wheel turns a thing so much at a time.
const STEP: f32 = TAU / 24.0;
/// A heap shows no more than so many of its things.
const SHOWN: u32 = 5;
/// On what is narrower than this one aims at the air over it, for one hardly sees its top.
const NARROW: f32 = 0.5;
/// The candle on the wall is so wide to whoever aims at it.
const BRACKET: f32 = 0.16;
/// How strong a light is beside the one on the wall.
const CANDLE: f32 = 0.75;
const LAMP: f32 = 1.0;
/// Seen at daylight exposure, as the other lamps of the loft are.
const LUMENS: f32 = 420_000.0;

/// The player's things in their room, and what their hand is about to do there.
#[derive(Resource, Debug, Default)]
pub(crate) struct Keepsakes {
    room: Room,
    /// Goes up when `room` changes.
    told: u32,
    /// What the crosshair rests on.
    aim: Option<Aim>,
    /// Where the thing that is selected would go.
    place: Option<Place>,
    held: Option<Held>,
}

#[derive(Debug, Clone, PartialEq)]
enum Aim {
    Thing(SetDown),
    /// The candle on the wall.
    Bracket,
}

#[derive(Debug, Clone, PartialEq)]
struct Place {
    surface: &'static Surface,
    /// Its foot, as `rooms.json` counts.
    at: Vec3,
    /// Why it cannot lie there.
    amiss: Option<String>,
}

/// What the right mouse button holds out.
#[derive(Debug, Clone, PartialEq)]
struct Held {
    item: ItemId,
    name: String,
    visual_key: String,
    quantity: u32,
    yaw: f32,
}

impl Keepsakes {
    pub(super) fn take(&mut self, room: Room) {
        self.room = room;
        self.told = self.told.wrapping_add(1);
    }

    /// Another world has other things.
    pub(super) fn forget(&mut self) {
        let told = self.told.wrapping_add(1);
        *self = Self { told, ..default() };
    }

    /// Whether the player holds something out, and the wheel turns that.
    pub(super) fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// What P would light or put out, and `None` in that for the candle on the wall.
    pub(crate) fn burns(&self) -> Option<Option<cathedral_sim::ItemId>> {
        match self.aim.as_ref()? {
            Aim::Bracket => Some(None),
            Aim::Thing(thing) => thing.burns.then(|| Some(thing.item.clone())),
        }
    }

    /// Whether U and the wheel are for one thing here, and not for a piece of furniture.
    pub(super) fn has_the_hand(&self) -> bool {
        self.is_held() || self.to_take_up().is_some()
    }

    /// What U would take up.
    fn to_take_up(&self) -> Option<&SetDown> {
        match self.aim.as_ref()? {
            Aim::Thing(thing) => Some(thing),
            Aim::Bracket => None,
        }
    }

    /// What the hand may do here, for the focus line. `selected` is the name of what is selected.
    pub(super) fn hint(&self, selected: Option<&str>) -> Option<String> {
        if let Some(held) = &self.held {
            let place = self.place.as_ref();
            return Some(match place.map(|place| (place, &place.amiss)) {
                None => format!("{}  ·  there is nothing to set it on", held.name),
                Some((_, Some(amiss))) => format!("{}  ·  {amiss}", held.name),
                Some((place, None)) => format!(
                    "{}  ·  Let go: set it on {}  ·  Wheel: turn it",
                    held.name, place.surface.name
                ),
            });
        }
        let light = |lit: bool| if lit { "P: put it out" } else { "P: light it" };
        match &self.aim {
            Some(Aim::Thing(thing)) if thing.burns => {
                let light = light(thing.lit);
                Some(format!("{}  ·  {light}  ·  U: take it up", thing.name))
            }
            Some(Aim::Thing(thing)) => Some(format!("{}  ·  U: take it up", thing.name)),
            Some(Aim::Bracket) => {
                let light = light(self.room.candle);
                Some(format!("the candle by the window  ·  {light}"))
            }
            None => {
                let (name, place) = (selected?, self.place.as_ref()?);
                let free = place.amiss.is_none();
                free.then(|| format!("Right click: set down {name}"))
            }
        }
    }
}

// -------------------------------------------------------------- how it lies

/// How a thing lies when nobody holds it: what its model goes through, and what room it takes.
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    /// The models count from the grip. This puts the foot on the ground and the middle over it.
    lie: Transform,
    /// Half of its longer side.
    breadth: f32,
    high: f32,
    /// Where the flame stands, for what burns.
    flame: Option<Vec3>,
    /// What it is drawn with in the chamber.
    stuff: Handle<StandardMaterial>,
}

/// What everything that is set down is drawn with.
#[derive(Resource)]
pub(super) struct Shapes {
    of: HashMap<&'static str, (Handle<Mesh>, Shape)>,
    stuff: StandardMaterial,
    /// As if it were of glass, where it may go and where not.
    ghost: [Handle<StandardMaterial>; 2],
    shade: Handle<Mesh>,
    shadow: Handle<StandardMaterial>,
    dish: (Handle<Mesh>, Handle<StandardMaterial>),
    linen: (Handle<Mesh>, Handle<StandardMaterial>),
    flame: Handle<Mesh>,
    fire: Handle<StandardMaterial>,
}

/// How each is turned that does not lie as it is held, and where the tip of its wick is.
fn turned(key: &str) -> (Quat, Option<Vec3>) {
    match key {
        "candle" => (
            Quat::from_rotation_z(FRAC_PI_2),
            Some(vec3(0.113, 0.034, 0.003)),
        ),
        "lamp" => (Quat::IDENTITY, Some(vec3(-0.095, 0.064, 0.0))),
        // What is long and thin and is held upright lies on its side.
        "walking_stick" | "rehearsal_broom" | "work_spade" | "work_paddle" | "work_hammer" | "work_iron"
        | "work_shears" | "work_cutter" | "work_chopper" | "work_brush" => (Quat::from_rotation_z(FRAC_PI_2), None),
        _ => (Quat::IDENTITY, None),
    }
}

fn shape(key: &str, mesh: &Mesh) -> Option<Shape> {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return None;
    };
    let (turn, wick) = turned(key);
    let corners = at.iter().map(|at| turn * Vec3::from(*at));
    let (low, high) = corners.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| {
        (low.min(at), high.max(at))
    });
    let size = high - low;
    let middle = (low + high) * 0.5;
    let foot = vec3(-middle.x, -low.y, -middle.z);
    Some(Shape {
        lie: Transform::from_translation(foot).with_rotation(turn),
        breadth: size.x.max(size.z) * 0.5,
        high: size.y,
        flame: wick.map(|wick| turn * wick + foot),
        stuff: default(),
    })
}

impl Shapes {
    /// Cloth, wood and the rest, for something that is on the loft. [`Loose`] gives it the light there.
    pub(super) fn stuff(&self) -> StandardMaterial {
        self.stuff.clone()
    }

    fn get(&self, key: &str) -> &(Handle<Mesh>, Shape) {
        // An unfamiliar good is a parcel, as it is in a hand.
        self.of.get(key).unwrap_or_else(|| &self.of["bundle"])
    }

    /// How far a heap of these reaches from its middle.
    fn breadth(&self, key: &str, quantity: u32) -> f32 {
        let (_, shape) = self.get(key);
        let [low, high] = [BREADTHS.0, BREADTHS.1].map(|m| m as f32);
        let heap = heap(shape, quantity);
        let far = heap.iter().map(|at| at.translation.xz().length());
        (far.fold(0.0, f32::max) + shape.breadth).clamp(low, high)
    }
}

/// Where each of a heap of like things lies. Flat ones lie in a pile, and the others side by side
/// with the last of them on top.
fn heap(shape: &Shape, quantity: u32) -> Vec<Transform> {
    let many = quantity.clamp(1, SHOWN);
    // Somebody has put them there by hand.
    let askew = |k: u32| Quat::from_rotation_y((k as f32 * 2.4).sin() * 0.35);
    if shape.high < shape.breadth * 0.45 {
        let pile = |k: u32| {
            let at = Vec3::Y * (k as f32 * shape.high);
            Transform::from_translation(at).with_rotation(if k == 0 {
                Quat::IDENTITY
            } else {
                askew(k)
            })
        };
        return (0..many).map(pile).collect();
    }
    // What stands on a thing that has a flame would burn.
    let (round, top) = match (many, shape.flame) {
        (4 | 5, None) => (many - 1, 1),
        _ => (many, 0),
    };
    let out = match round {
        1 => 0.0,
        round => shape.breadth * 0.98 / (TAU / round as f32 * 0.5).sin(),
    };
    let ring = (0..round).map(|k| {
        let way = Quat::from_rotation_y(TAU * k as f32 / round as f32) * Vec3::X;
        Transform::from_translation(way * out).with_rotation(if round == 1 {
            Quat::IDENTITY
        } else {
            askew(k)
        })
    });
    let over = (0..top).map(|_| {
        Transform::from_translation(Vec3::Y * shape.high * 0.9).with_rotation(askew(round))
    });
    ring.chain(over).collect()
}

/// A round spot that is dark in the middle, for a thing that the light of the room knows nothing of.
fn shade() -> Mesh {
    const ROUND: u32 = 20;
    let rings = [(0.0, 0.62), (0.55, 0.55), (0.85, 0.22), (1.15, 0.0)];
    let (mut at, mut colours, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for (far, dark) in rings {
        for k in 0..ROUND {
            let (sin, cos) = (TAU * k as f32 / ROUND as f32).sin_cos();
            at.push([cos * far, 0.0, sin * far]);
            colours.push([1.0, 1.0, 1.0, dark]);
        }
    }
    for ring in 0..rings.len() as u32 - 1 {
        for k in 0..ROUND {
            let next = (k + 1) % ROUND;
            let [a, b] = [ring * ROUND + k, ring * ROUND + next];
            indices.extend([a, b, a + ROUND, b, b + ROUND, a + ROUND]);
        }
    }
    let up = vec![[0.0, 1.0, 0.0]; at.len()];
    let uv = vec![[0.0, 0.0]; at.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_indices(Indices::U32(indices))
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

pub(super) fn measure(
    mut commands: Commands,
    props: Res<ItemPropAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut loose: ResMut<Loose>,
) {
    let stuff = materials.get(&props.painted).cloned().unwrap_or_default();
    // No sky is seen from where they stand. What comes of it there is with the rest of the light of the room.
    let within = StandardMaterial {
        occlusion_texture: Some(images.add(firelight::shade(firelight::SKY_LEFT[0]))),
        ..stuff.clone()
    };
    let mut of_its_own = |mesh: &Mesh| {
        let stuff = materials.add(within.clone());
        loose.lie(stuff.clone(), Part::chamber(), firelight::colour(mesh));
        stuff
    };
    let of = props.models().filter_map(|(key, handle)| {
        let mesh = meshes.get(handle)?;
        let mut shape = shape(key, mesh)?;
        shape.stuff = of_its_own(mesh);
        Some((key, (handle.clone(), shape)))
    });
    let of: HashMap<_, _> = of.collect();
    let [dish, linen] = [models::candle_dish(), models::linen()].map(|mesh| {
        let stuff = of_its_own(&mesh);
        (meshes.add(mesh), stuff)
    });
    let glass = |tint: [f32; 3]| StandardMaterial {
        base_color: Color::linear_rgba(tint[0], tint[1], tint[2], 0.55),
        emissive: LinearRgba::from_vec3(Vec3::from(tint) * 30.0),
        alpha_mode: AlphaMode::Blend,
        ..stuff.clone()
    };
    let ghost = [glass([1.0, 0.95, 0.8]), glass([1.0, 0.12, 0.08])];
    commands.insert_resource(Shapes {
        of,
        ghost: ghost.map(|ghost| materials.add(ghost)),
        stuff: within,
        shade: meshes.add(shade()),
        shadow: materials.add(StandardMaterial {
            base_color: Color::BLACK,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            fog_enabled: false,
            // After the daylight and the candlelight, which lie on the same boards.
            depth_bias: 3.0,
            ..default()
        }),
        dish,
        linen,
        flame: meshes.add(models::flame()),
        fire: materials.add(StandardMaterial {
            base_color: Color::linear_rgb(9.0, 5.2, 1.9),
            unlit: true,
            ..default()
        }),
    });
}

// ------------------------------------------------------- what the eye rests on

/// A glance in the room, as `rooms.json` counts.
#[derive(Debug, Clone, Copy)]
struct Glance {
    /// Where the body stands, which is what the engine measures a reach from.
    body: Vec3,
    eye: Vec3,
    way: Vec3,
}

impl Glance {
    /// How far past a ball the glance goes, of its breadth. Less than one rests on it.
    fn past(&self, middle: Vec3, breadth: f32) -> Option<f32> {
        let to = middle - self.eye;
        let along = to.dot(self.way);
        let past = (to - self.way * along).length() / breadth;
        (along > 0.0 && past < 1.0 && self.reaches(middle)).then_some(past)
    }

    fn reaches(&self, at: Vec3) -> bool {
        at.xz().distance(self.body.xz()) <= REACH
    }

    /// Where it meets a flat, as near the edge as a thing so wide may lie, and how far off.
    fn on(&self, flat: &'static Surface, breadth: f32) -> Option<(f32, Vec3)> {
        let own = |at: Vec3| {
            let at = at.as_dvec3();
            flat.frame.map_or(at, |frame| frame.own(at)).as_vec3()
        };
        let (low, high) = (flat.min.as_vec3(), flat.max.as_vec3());
        let (from, to) = (own(self.eye), own(self.eye + self.way));
        let way = to - from;
        let narrow = (high - low).xz().min_element() < NARROW;
        let far = if narrow {
            let high = high.with_y(high.y + 0.30);
            let low = low.with_y(high.y - 0.34);
            let (a, b) = ((low - from) / way, (high - from) / way);
            let (enter, leave) = (a.min(b).max_element(), a.max(b).min_element());
            (enter < leave && enter > 0.0).then_some(enter)?
        } else {
            let far = (high.y - from.y) / way.y;
            let at = from + way * far;
            let over = (low.x..=high.x).contains(&at.x) && (low.z..=high.z).contains(&at.z);
            (far > 0.0 && far.is_finite() && over).then_some(far)?
        };
        let at = from + way * far;
        // As `Surface::holds` has it, and a hair more.
        let edge = breadth * 0.6 + 0.002;
        let put = |at: f32, low: f32, high: f32| {
            let (middle, room) = ((low + high) * 0.5, ((high - low) * 0.5 - edge).max(0.0));
            at.clamp(middle - room, middle + room)
        };
        let at = vec3(put(at.x, low.x, high.x), high.y, put(at.z, low.z, high.z)).as_dvec3();
        let at = flat.frame.map_or(at, |frame| frame.place(at));
        Some((far, at.as_vec3()))
    }
}

/// Every flat of the chamber.
fn flats() -> impl Iterator<Item = &'static Surface> {
    let of = |flat: &&Surface| ROOMS.spaces[flat.space].id == cathedral_sim::tenancy::ROOM;
    ROOMS.surfaces.iter().filter(of)
}

/// What the glance rests on of what is set down.
fn aimed(room: &Room, glance: Glance, shapes: &Shapes) -> Option<Aim> {
    let bracket = glance.past(chamber::on_the_wall(), BRACKET);
    let bracket = bracket.map(|past| (past, Aim::Bracket));
    let things = room.things.iter().filter_map(|thing| {
        let (_, shape) = shapes.get(&thing.visual_key);
        let high = shape.high * 0.5;
        let middle = thing.at.as_vec3() + Vec3::Y * high;
        let past = glance.past(middle, high.max(thing.breadth as f32) + 0.03)?;
        Some((past, Aim::Thing(thing.clone())))
    });
    let nearest = things.chain(bracket).min_by(|a, b| a.0.total_cmp(&b.0));
    nearest.map(|(_, aim)| aim)
}

/// Where a thing so wide would go.
fn placed(room: &Room, glance: Glance, breadth: f32) -> Option<Place> {
    let meets = flats().filter_map(|flat| {
        let (far, at) = glance.on(flat, breadth)?;
        Some((far, flat, at))
    });
    let (_, surface, at) = meets.min_by(|a, b| a.0.total_cmp(&b.0))?;
    let others = room
        .things
        .iter()
        .filter(|other| other.surface == surface.id);
    let others = others.map(|other| (&other.item, other.at, other.breadth));
    let amiss = if glance.reaches(at) {
        let amiss = keepsakes::amiss(surface, others, at.as_dvec3(), f64::from(breadth));
        amiss.map(|amiss| match amiss {
            Amiss::NoRoom => format!("it does not lie well there on {}", surface.name),
            Amiss::Taken(item) => {
                let other = room.things.iter().find(|other| other.item == *item);
                let name = other.map_or("something", |other| &other.name);
                format!("{name} is in the way")
            }
        })
    } else {
        Some("it is out of reach".into())
    };
    Some(Place { surface, at, amiss })
}

/// What the player's hand can do in their room, from where they stand and look.
pub(super) fn look_about(
    runtime: Res<SmartActorRuntime>,
    (lodging, chamber, shapes, map): (
        Res<PlayerLodging>,
        Option<Res<Chamber>>,
        Option<Res<Shapes>>,
        Option<Res<MapState>>,
    ),
    mirror: Res<WorldMirror>,
    state: Res<InteractionState>,
    player: Query<&GlobalTransform, With<PlayerController>>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut keepsakes: ResMut<Keepsakes>,
) {
    let keepsakes = &mut *keepsakes;
    (keepsakes.aim, keepsakes.place) = (None, None);
    let (Ok(player), Ok(camera), Some(chamber), Some(shapes)) =
        (player.single(), camera.single(), chamber, shapes)
    else {
        return;
    };
    let level = |at: Vec3| at - Vec3::Y * chamber.lift;
    let glance = Glance {
        body: level(player.translation()),
        eye: level(camera.translation()),
        way: camera.forward().into(),
    };
    // Whose lock has been turned may take their things up, and set nothing down.
    let hands = (lodging.is_home || lodging.is_fetching) && !map.is_some_and(|map| map.open);
    if !hands || !runtime.interactions_enabled() || !chamber::is_within(glance.body) {
        return;
    }
    if keepsakes.held.is_none() {
        keepsakes.aim = aimed(&keepsakes.room, glance, &shapes);
    }
    if let Some(item) = state.selected_item.as_ref().and_then(|id| mirror.item(id))
        && lodging.is_home
    {
        let breadth = shapes.breadth(&item.visual_key, item.quantity);
        keepsakes.place = placed(&keepsakes.room, glance, breadth);
    }
}

// ------------------------------------------------------------------- the hand

/// The player at the engine's ear, for something that their hand does in the room.
#[derive(SystemParam)]
pub(super) struct Hand<'w, 's> {
    players: Query<'w, 's, &'static GlobalTransform, With<PlayerController>>,
    runtime: Res<'w, SmartActorRuntime>,
    spatial: ResMut<'w, PlayerSpatialState>,
    state: ResMut<'w, InteractionState>,
    intents: MessageWriter<'w, PlayerIntent>,
}

impl Hand<'_, '_> {
    fn act(&mut self, surface: &str, op: FurnitureOp) {
        let Ok(player) = self.players.single() else {
            return;
        };
        let position = player.translation();
        let request_id = self.state.request_id();
        self.state.insert_pending(
            request_id.clone(),
            PendingKind::Keepsake,
            self.runtime.mirror_revision.unwrap_or(0),
        );
        self.intents.write(PlayerIntent::Furniture {
            request_id,
            furniture: surface.into(),
            op,
            spatial_seq: self.spatial.position_for_action(position),
            position,
        });
    }
}

/// The right mouse button, U and P in the player's own room.
#[allow(clippy::too_many_arguments)]
pub(super) fn use_the_hand(
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    focus: Res<ActorFocus>,
    mirror: Res<WorldMirror>,
    (shapes, map): (Option<Res<Shapes>>, Option<Res<MapState>>),
    lodging: Res<PlayerLodging>,
    mut keepsakes: ResMut<Keepsakes>,
    mut hud: ResMut<SmartActorHudState>,
    mut hand: Hand,
) {
    let free = !map.is_some_and(|map| map.open)
        && cursor
            .single()
            .is_ok_and(|cursor| cursor.grab_mode != CursorGrabMode::None);
    let (true, true, true, Some(shapes)) = (
        free,
        hand.runtime.interactions_enabled(),
        lodging.is_home || lodging.is_fetching,
        shapes,
    ) else {
        keepsakes.bypass_change_detection().held = None;
        return;
    };
    if let Some(held) = keepsakes.held.clone() {
        let selected = hand.state.selected_item.as_ref() == Some(&held.item);
        if !selected {
            keepsakes.held = None;
        } else if mouse.pressed(MouseButton::Right) {
            if wheel.delta.y != 0.0 {
                let held = keepsakes.held.as_mut().expect("just seen");
                held.yaw = (held.yaw - wheel.delta.y.signum() * STEP).rem_euclid(TAU);
            }
        } else {
            keepsakes.held = None;
            match &keepsakes.place {
                None => hud.toast("there is nothing to set it on"),
                Some(Place {
                    amiss: Some(amiss), ..
                }) => hud.toast(amiss.clone()),
                Some(place) => {
                    let breadth = shapes.breadth(&held.visual_key, held.quantity);
                    let op = FurnitureOp::SetDown {
                        item: cathedral_sim::ItemId::from_raw(held.item.0.clone()),
                        at: place.at.as_dvec3(),
                        yaw: f64::from(held.yaw),
                        breadth: f64::from(breadth),
                    };
                    hand.act(&place.surface.id, op);
                }
            }
        }
        return;
    }
    // Who stands there is given it, and is not in the way of a thing that lies there.
    if mouse.just_pressed(MouseButton::Right) && focus.item.is_none() {
        let selected = hand.state.selected_item.as_ref();
        let inside = keepsakes.place.is_some();
        if let (Some(item), true) = (selected.and_then(|id| mirror.item(id)), inside) {
            let yaw = camera.single().map_or(0.0, |camera| {
                let way = camera.forward();
                (-way.x).atan2(-way.z)
            });
            keepsakes.held = Some(Held {
                item: item.id.clone(),
                name: item.name.clone(),
                visual_key: item.visual_key.clone(),
                quantity: item.quantity,
                yaw: squared(yaw),
            });
        }
        return;
    }
    if keyboard.just_pressed(KeyCode::KeyU)
        && let Some(thing) = keepsakes.to_take_up()
    {
        let (surface, item) = (thing.surface.clone(), thing.item.clone());
        hand.act(&surface, FurnitureOp::TakeUp(item));
    }
    if keyboard.just_pressed(KeyCode::KeyP)
        && let Some(what) = keepsakes.burns()
    {
        hand.act("ox_sill", FurnitureOp::Light(what));
    }
}

/// The nearest step of the wheel, counted from the walls of the house.
fn squared(yaw: f32) -> f32 {
    let along = flats()
        .find_map(|flat| flat.frame)
        .map_or(Vec3::X, |frame| {
            let at = |x: f64| frame.place(Vec3::X.as_dvec3() * x).as_vec3();
            at(1.0) - at(0.0)
        });
    let house = (-along.z).atan2(along.x);
    (((yaw - house) / STEP).round() * STEP + house).rem_euclid(TAU)
}

// ------------------------------------------------------------- what one sees

/// Something that the player has set down.
#[derive(Component)]
pub(super) struct Keepsake;

/// What is held out and not yet set down.
#[derive(Component)]
pub(super) struct Ghost(Held, bool);

fn stand(
    commands: &mut Commands,
    shapes: &Shapes,
    (key, quantity): (&str, u32),
    at: Transform,
    ghost: Option<bool>,
) -> Entity {
    let (mesh, shape) = shapes.get(key);
    let ghost = ghost.map(|may| &shapes.ghost[usize::from(!may)]);
    let root = commands.spawn((at, Visibility::default())).id();
    commands.entity(root).with_children(|root| {
        for copy in heap(shape, quantity) {
            let part = |mesh: &Handle<Mesh>, own: &Handle<StandardMaterial>, at: Transform| {
                (
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(ghost.unwrap_or(own).clone()),
                    at,
                    NotShadowCaster,
                )
            };
            root.spawn(part(mesh, &shape.stuff, copy * shape.lie));
            if key == "candle" {
                let (dish, own) = &shapes.dish;
                root.spawn(part(dish, own, copy));
            }
        }
        if ghost.is_none() {
            let wide = shapes.breadth(key, quantity);
            root.spawn((
                Mesh3d(shapes.shade.clone()),
                MeshMaterial3d(shapes.shadow.clone()),
                Transform::from_xyz(0.0, 0.003, 0.0).with_scale(vec3(wide, 1.0, wide)),
                NotShadowCaster,
            ));
        }
    });
    root
}

/// Where a thing stands in the drawn city, on what is drawn there.
fn foot(chamber: Option<&Chamber>, at: Vec3, yaw: f32) -> Transform {
    let on = chamber.map_or(at, |chamber| {
        let top = chamber.top(at.xz(), at.y).unwrap_or(at.y);
        at.with_y(top + chamber.lift)
    });
    Transform::from_translation(on).with_rotation(Quat::from_rotation_y(yaw))
}

/// Everything that is set down, where the engine has it, and the light of what burns.
pub(super) fn lay_out(
    mut commands: Commands,
    keepsakes: Res<Keepsakes>,
    shapes: Option<Res<Shapes>>,
    chamber: Option<Res<Chamber>>,
    candles: Option<ResMut<Candles>>,
    mut told: Local<Option<u32>>,
    mut laid: Local<Vec<(SetDown, Entity)>>,
) {
    let Some(shapes) = shapes else { return };
    if *told == Some(keepsakes.told) {
        return;
    }
    *told = Some(keepsakes.told);
    let room = &keepsakes.room;
    laid.retain(|(thing, entity)| {
        let stays = room.things.contains(thing);
        if !stays {
            commands.entity(*entity).try_despawn();
        }
        stays
    });
    let mut flames = Vec::new();
    for thing in &room.things {
        let at = foot(chamber.as_deref(), thing.at.as_vec3(), thing.yaw as f32);
        let (_, shape) = shapes.get(&thing.visual_key);
        let burning: Vec<Vec3> = if thing.lit {
            let heap = heap(shape, thing.quantity);
            let wicks = heap.iter().filter_map(|copy| Some(*copy * shape.flame?));
            wicks.collect()
        } else {
            Vec::new()
        };
        if let Some(first) = burning.first() {
            let middle = burning.iter().sum::<Vec3>() / burning.len() as f32;
            let of = if thing.visual_key == "lamp" {
                LAMP
            } else {
                CANDLE
            };
            let strong = of * (1.0 + 0.3 * (burning.len() - 1) as f32);
            let over = at * middle.with_y(first.y + 0.02);
            flames.push((over, strong));
        }
        if laid.iter().any(|(known, _)| known == thing) {
            continue;
        }
        let key = (thing.visual_key.as_str(), thing.quantity);
        let root = stand(&mut commands, &shapes, key, at, None);
        commands
            .entity(root)
            .insert((Keepsake, Name::new(format!("Set down: {}", thing.name))));
        commands.entity(root).with_children(|root| {
            for wick in &burning {
                root.spawn((
                    Mesh3d(shapes.flame.clone()),
                    MeshMaterial3d(shapes.fire.clone()),
                    Transform::from_translation(*wick),
                    NotShadowCaster,
                ));
            }
            if let (true, Some((over, strong))) = (!burning.is_empty(), flames.last()) {
                root.spawn((
                    Name::new("Light of what the lodger has lit"),
                    PointLight {
                        color: Color::linear_rgb(1.0, 0.66, 0.34),
                        intensity: LUMENS * strong,
                        range: 4.0,
                        radius: 0.05,
                        shadow_maps_enabled: false,
                        contact_shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_translation(at.rotation.inverse() * (over - at.translation)),
                ));
            }
        });
        laid.push((thing.clone(), root));
    }
    if let Some(mut candles) = candles {
        let lift = chamber.map_or(0.0, |chamber| chamber.lift);
        for (over, _) in &mut flames {
            over.y -= lift;
        }
        let lodger = f32::from(room.candle);
        if candles.lodger != lodger || candles.set_down != flames {
            (candles.lodger, candles.set_down) = (lodger, flames);
        }
    }
}

/// The stool by the table, where nothing else may be set down, and how high it is. In the house, as
/// `scripts/hungry_ox/loft.py` has it.
const STOOL: Vec3 = vec3(18.42, 3.90 + 0.46, 24.15);

/// What Nan has washed.
#[derive(Component)]
pub(super) struct Linen;

/// The clean linen lies on the stool for as long as she does the lodger's washing.
pub(super) fn leave_the_linen(
    mut commands: Commands,
    lodging: Res<PlayerLodging>,
    shapes: Option<Res<Shapes>>,
    chamber: Option<Res<Chamber>>,
    laid: Query<Entity, With<Linen>>,
) {
    let Some(shapes) = shapes else { return };
    if lodging.is_washed == !laid.is_empty() {
        return;
    }
    for linen in &laid {
        commands.entity(linen).despawn();
    }
    if !lodging.is_washed {
        return;
    }
    commands.spawn((
        Linen,
        Name::new("Clean linen"),
        Mesh3d(shapes.linen.0.clone()),
        MeshMaterial3d(shapes.linen.1.clone()),
        linen_at(chamber.as_deref()),
        NotShadowCaster,
    ));
}

fn linen_at(chamber: Option<&Chamber>) -> Transform {
    let frame = ROOMS.spaces.iter().find_map(|space| space.frame);
    let frame = frame.expect("the Ox has a frame");
    let at = frame.place(STOOL.as_dvec3()).as_vec3();
    // The folds look to the middle of the room.
    let aside = frame.place((STOOL - Vec3::X).as_dvec3()).as_vec3() - at;
    let yaw = aside.x.atan2(aside.z) + 0.12;
    foot(chamber, at, yaw)
}

/// What the right mouse button holds out, where it would stand.
pub(super) fn hold_out(
    mut commands: Commands,
    keepsakes: Res<Keepsakes>,
    shapes: Option<Res<Shapes>>,
    chamber: Option<Res<Chamber>>,
    mut ghosts: Query<(Entity, &Ghost, &mut Transform)>,
) {
    let Some(shapes) = shapes else { return };
    let shown = keepsakes.held.as_ref().zip(keepsakes.place.as_ref());
    let wanted = shown.map(|(held, place)| {
        let at = foot(chamber.as_deref(), place.at, held.yaw);
        (held, place.amiss.is_none(), at)
    });
    for (entity, Ghost(held, may), mut at) in &mut ghosts {
        match wanted {
            Some((now, can, there)) if can == *may && now.item == held.item => {
                at.set_if_neq(there);
                return;
            }
            _ => commands.entity(entity).despawn(),
        }
    }
    if let Some((held, may, at)) = wanted {
        let key = (held.visual_key.as_str(), held.quantity);
        let root = stand(&mut commands, &shapes, key, at, Some(may));
        commands.entity(root).insert(Ghost(held.clone(), may));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cathedral_sim::item::ItemCatalog;

    const ITEMS: &str = include_str!("../../assets/world/items.json");

    fn shapes() -> (Vec<(&'static str, Mesh)>, HashMap<&'static str, Shape>) {
        let mut meshes = Assets::<Mesh>::default();
        let models = models::build(&mut meshes);
        let models = models
            .into_iter()
            .map(|(key, handle)| (key, meshes.get(&handle).unwrap().clone()));
        let models: Vec<_> = models.collect();
        let of = models.iter().map(|(key, mesh)| {
            let shape = shape(key, mesh).expect("a mesh with corners");
            (*key, shape)
        });
        let of = of.collect();
        (models, of)
    }

    /// The linen stands on the stool that is drawn there, where nothing of the lodger's may go.
    #[test]
    fn the_linen_lies_on_the_stool() {
        let floor = ROOMS.surfaces.iter().find(|flat| flat.id == "ox_floor");
        let plan = vec2(STOOL.x, STOOL.z);
        let floor = floor.unwrap();
        let taken = floor.taken.iter().any(|[u0, v0, u1, v1]| {
            let middle = vec2((u0 + u1) as f32, (v0 + v1) as f32) * 0.5;
            middle.distance(plan) < 0.02
        });
        assert!(taken, "the stool stands elsewhere");
        let linen = shape("linen", &models::linen()).unwrap();
        assert!((0.10..0.25).contains(&linen.high), "{}", linen.high);
        assert!((0.13..0.21).contains(&linen.breadth), "{}", linen.breadth);
    }

    /// The sheets are white, one cloth is blue and one red, and the sprig on them is green.
    #[test]
    fn all_that_stands_there_has_its_own_colours() {
        let (models, _) = shapes();
        let more = [("dish", models::candle_dish()), ("linen", models::linen())];
        for (key, mesh) in models.iter().chain(&more) {
            let Some(VertexAttributeValues::Float32x4(dyes)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
                panic!("{key} has lost its colours")
            };
            assert_eq!(dyes.len(), mesh.count_vertices(), "{key}");
            let colour = firelight::colour(mesh);
            assert!(colour.min_element() > 0.0 && colour.max_element() < 1.6, "{key}: {colour}");
        }
        let Some(VertexAttributeValues::Float32x4(dyes)) = more[1].1.attribute(Mesh::ATTRIBUTE_COLOR) else { unreachable!() };
        for (most, name) in [(0, "red"), (1, "green"), (2, "blue")] {
            let pure = dyes.iter().any(|dye| (0..3).all(|k| k == most || dye[k] < dye[most] * 0.95));
            assert!(pure, "nothing {name}");
        }
    }

    /// Whatever the player can have goes on the floor, whole, and most of it on the table.
    #[test]
    fn everything_has_a_foot_and_goes_somewhere() {
        let (_, shapes) = shapes();
        let catalog = ItemCatalog::from_json_str(ITEMS).unwrap();
        let mut narrow = Vec::new();
        for kind in catalog.kinds() {
            let key = shapes.get_key_value(kind.visual_key.as_str());
            let (_, shape) = key.unwrap_or_else(|| shapes.get_key_value("bundle").unwrap());
            assert!(
                shape.high > 0.0 && shape.breadth > 0.005,
                "{}",
                kind.visual_key
            );
            assert!(
                f64::from(shape.breadth) < BREADTHS.1,
                "{}: {}",
                kind.visual_key,
                shape.breadth
            );
            if shape.breadth > 0.73 * 0.75 * 0.5 {
                narrow.push(kind.visual_key.clone());
            }
            for many in [1, 2, 3, 4, 5, 200] {
                assert_eq!(heap(shape, many).len() as u32, many.min(SHOWN));
            }
        }
        println!("NARROW: {narrow:?}");
    }

    #[test]
    fn the_eye_finds_every_flat_of_the_room() {
        let frame = flats().next().unwrap().frame.unwrap();
        let at = |u: f64, y: f64, v: f64| frame.place(cathedral_sim::Vec3::new(u, y, v)).as_vec3();
        for (id, from) in [
            ("ox_bed", [16.8, 25.6]),
            ("ox_table", [18.0, 24.2]),
            ("ox_shelf", [18.4, 26.0]),
            ("ox_mantel", [17.0, 25.4]),
            ("ox_sill", [18.4, 22.5]),
            ("ox_lid", [16.6, 23.2]),
            ("ox_floor", [17.2, 23.0]),
        ] {
            let flat = flats().find(|flat| flat.id == id).expect(id);
            let middle = (flat.min + flat.max) * 0.5;
            let to = if id == "ox_floor" {
                at(17.4, 3.9, 25.0)
            } else {
                at(middle.x, flat.max.y + 0.02, middle.z)
            };
            let eye = at(from[0], 3.9 + 1.56, from[1]);
            let glance = Glance {
                body: at(from[0], 4.81, from[1]),
                eye,
                way: (to - eye).normalize(),
            };
            let place = placed(&Room::default(), glance, 0.05).expect(id);
            assert_eq!(place.surface.id, id);
            assert_eq!(place.amiss, None, "{id}");
            assert!((place.at.y - flat.max.y as f32).abs() < 1e-4);
            assert!(place.at.distance(to) < 0.3, "{id}: {} {to}", place.at);
        }
    }

    #[test]
    fn the_line_says_what_the_hand_may_do() {
        let mut keepsakes = Keepsakes::default();
        assert_eq!(keepsakes.hint(Some("loaf")), None);
        let surface = flats().find(|flat| flat.id == "ox_table").unwrap();
        keepsakes.place = Some(Place {
            surface,
            at: Vec3::ZERO,
            amiss: None,
        });
        let hint = keepsakes.hint(Some("loaf"));
        assert_eq!(hint.as_deref(), Some("Right click: set down loaf"));
        assert_eq!(keepsakes.hint(None), None);
        keepsakes.aim = Some(Aim::Bracket);
        let hint = keepsakes.hint(Some("loaf"));
        assert_eq!(
            hint.as_deref(),
            Some("the candle by the window  ·  P: light it")
        );
        assert_eq!(keepsakes.burns(), Some(None));
        assert!(!keepsakes.has_the_hand());
    }

    /// The house stands five degrees askew, and a thing turns in steps from its walls.
    #[test]
    fn a_thing_lies_square_to_the_walls() {
        let house = 5.0_f32.to_radians();
        for yaw in [0.0, 0.3, 2.0, 4.4] {
            let steps = (squared(yaw) - house) / STEP;
            assert!((steps - steps.round()).abs() < 2e-3, "{yaw}: {steps}");
        }
    }
}
