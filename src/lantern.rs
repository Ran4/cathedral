//! The player's own lantern (`features/implemented/egen_lykta.md`).
//!
//! Q takes it up, sets it down and takes it up again, and lights it at a fire that is near. Q held
//! down blows it out and hangs it at the belt. Whoever runs with it sees the flame go low and then out,
//! and so does the worst of a storm where there is no roof.
//!
//! What the lantern does is settled here at once. The engine hears of it, for the people of the city see
//! the lantern and can give it a light, and a save has it (`cathedral_sim::player_lantern`). Its answer
//! comes in [`LanternNews`]. [`flame`] has the numbers, [`rig`] the shapes, and [`show`] draws it.

pub(crate) mod flame;
pub(crate) mod rig;
pub(crate) mod show;

use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::{
    GestureKind, Vec3 as SimVec3, WALK_Y,
    player_lantern::{LanternAct, LanternPlace, LanternView},
};

use self::{
    flame::{Flame, Swing},
    show::{Picture, Shown, Where},
};
use crate::{
    city::{MerelsHand, hungry_ox, is_on_the_stone},
    controller::{CollisionWorld, PlayerCamera, PlayerController},
    dream,
    fonts::CathedralFonts,
    ground::{Ground, Land},
    map::MapState,
    opening::{self, Opening},
    sleep::Sleep,
    smart_actors::{
        CarriedLight, ChatInputState, SmartActorHudState, SmartActorRuntime, WorldClockState,
        actors::ActorView,
        body::PresentGesture,
        bridge::{BridgeCommand, BridgeHandle},
        model::{ActorId, actor_id_from_sim},
        saving::WorldLoaded,
    },
    weather::{PrecipitationOcclusionMap, SmoothedWeather},
};

const KEY: KeyCode = KeyCode::KeyQ;
/// Q held for so long is not a tap.
const HOLD_SECONDS: f32 = 0.45;
const RAISE_SECONDS: f32 = 0.42;
/// From the hand to the ground, or back.
const TRAVEL_SECONDS: f32 = 0.38;
/// A fire is near enough to light it at, from the eye.
const FIRE_M: f32 = 2.5;
/// It is taken up from so far off along the ground, and from no more than this over or under the feet.
const PICK_UP_M: f32 = 2.0;
const PICK_UP_HIGH_M: f32 = 1.5;
/// Set down for the game on the stone, it comes along when its owner has gone so far from it, and stays when
/// they were away in no time, as in a script.
const TAKE_ALONG_M: std::ops::Range<f32> = 1.3..3.0;
/// It is not set down on what is higher than this, nor down a wall deeper than that.
const HIGH_M: f32 = 1.05;
const DEEP_M: f32 = 0.55;
/// The player walks at 8 m/s, and the flame stands that. At 12, a run, it has the worst of it.
const CALM_M_S: f32 = 9.0;
const RUN_M_S: f32 = 12.0;
/// A hint is read in this time.
const HINT_SECONDS: f32 = 7.0;
/// Walls are looked for this far from the wick.
const WALL_M: f32 = 1.5;

/// What the engine says of the lantern. It is reset when a city is loaded.
#[derive(Resource, Default)]
pub struct LanternNews(pub LanternView);

/// Does with the lantern what a key would: the `lantern` action of `CATHEDRAL_DRIVE`.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanternOrder {
    /// From the belt or from where it stands.
    Up,
    /// In the hand and burning, whether there is a fire near or not.
    Lit,
    Down,
    /// As if the wind did it.
    Out,
    Away,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Place {
    #[default]
    Belt,
    Hand,
    /// In the city as it is drawn.
    Standing {
        at: Vec3,
        yaw: f32,
    },
}

/// The lantern as the player has it.
#[derive(Resource, Default)]
pub struct Lantern {
    place: Place,
    flame: Flame,
    swing: Swing,
    /// How far it has come up from the belt.
    raised: f32,
    /// Where it stood last, and how far it is from there to the hand.
    stand: Option<(Vec3, f32)>,
    travel: f32,
    /// How many acts the engine has been told of, and how many gifts of light have been seen.
    sent: u64,
    gifts: u64,
    /// How long Q has been down. None when what it did is done.
    pressed: Option<f32>,
    /// The map took the hands, or the blanket, and the lantern was set down for it.
    for_the_map: bool,
    /// The game scratched in the stone took a hand, and it was set down for that.
    for_the_game: bool,
    /// It was asked for from afar, and the engine is to say if it comes.
    called: bool,
    hint: f32,
    /// The wick in the last frame, for the swing.
    was: Option<Vec3>,
    /// What [`Picture`] is to have, smoothed.
    reach: f32,
    near: f32,
    /// How much of the light the face that the player looks at leaves the eye.
    face: f32,
    dark: f32,
    wind: f32,
}

impl Lantern {
    pub fn is_lit(&self) -> bool {
        self.flame.is_lit()
    }
}

/// Whether any of it, or of its light, is before the eye.
#[cfg(test)]
pub fn is_seen_for_tests(world: &World) -> bool {
    let picture: &Picture = world.resource();
    picture.place != Where::Away || picture.power > 0.0
}

/// The player's own light is not a fire to light the lantern at.
#[derive(Component)]
struct OwnLight;

#[derive(Component)]
struct LanternHint;

pub struct LanternPlugin;

impl Plugin for LanternPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lantern>()
            .init_resource::<LanternNews>()
            .init_resource::<Picture>()
            .add_message::<LanternOrder>()
            .add_message::<WorldLoaded>()
            .add_message::<PresentGesture>()
            .add_systems(
                PostStartup,
                take_it_along.run_if(resource_exists::<Assets<Mesh>>),
            )
            .add_systems(
                Update,
                (
                    hear,
                    use_it,
                    // Nor is it blown out or dropped by who lies asleep and flies about in a dream.
                    burn.run_if(not(dream::is_on)),
                    say_what_q_does,
                )
                    .chain()
                    .after(crate::map::toggle_map),
            )
            .add_systems(
                PostUpdate,
                (
                    look,
                    put_away_in_a_dream.run_if(dream::is_on),
                    show::show,
                    show::drops,
                )
                    .chain()
                    .before(TransformSystems::Propagate)
                    .run_if(resource_exists::<Shown>),
            );
    }
}

/// A raven carries no lantern, and the one that stands in a street of the city throws no light in the city
/// of a dream.
fn put_away_in_a_dream(mut picture: ResMut<Picture>) {
    picture.set_if_neq(Picture::default());
}

/// The parts hang on the camera from the start, so that what draws them is built behind the opening picture.
fn take_it_along(
    mut commands: Commands,
    camera: Option<Single<Entity, With<PlayerCamera>>>,
    assets: Res<AssetServer>,
    fonts: Option<Res<CathedralFonts>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(camera) = camera else {
        return;
    };
    let shadows = std::env::var("CATHEDRAL_LANTERN_SHADOWS").as_deref() != Ok("0");
    if !shadows {
        info!("[lantern] CATHEDRAL_LANTERN_SHADOWS=0: the player's lantern throws no shadows");
    }
    let shown = show::build(
        &mut commands,
        *camera,
        &mut meshes,
        &mut materials,
        &mut images,
        assets.load("textures/npc/skin.ktx2"),
        // The coat that the map is held in.
        Color::srgb(0.30, 0.22, 0.15),
        shadows,
    );
    for light in shown.lights() {
        commands.entity(light).insert(OwnLight);
    }
    commands.insert_resource(shown);

    commands
        .spawn((
            Name::new("Lantern words"),
            Node {
                position_type: PositionType::Absolute,
                left: percent(3),
                bottom: percent(20),
                ..default()
            },
            ZIndex(12),
        ))
        .with_child((
            LanternHint,
            Text::new(""),
            TextFont {
                font: fonts.map(|fonts| fonts.body()).unwrap_or_default(),
                font_size: FontSize::Px(15.0),
                ..default()
            },
            TextColor(Color::srgb(0.96, 0.92, 0.82)),
            Node {
                padding: UiRect::axes(px(9), px(3)),
                border_radius: BorderRadius::all(px(4)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.045, 0.035, 0.030, 0.86)),
        ));
}

// --------------------------------------------------------------------- what the engine says

/// The engine's word goes where it knows of everything that has been done here. That is so when somebody
/// gives a light, when a city is loaded, and when the lantern is sent after the player in the morning.
fn hear(
    mut lantern: ResMut<Lantern>,
    news: Res<LanternNews>,
    mut loads: MessageReader<WorldLoaded>,
    land: Land,
    walls: Option<Res<CollisionWorld>>,
    mut gestures: MessageWriter<PresentGesture>,
    mut hud: Option<ResMut<SmartActorHudState>>,
    eye: Option<Single<&Transform, With<PlayerController>>>,
) {
    let loaded = loads.read().count() > 0;
    if loaded {
        *lantern = Lantern::default();
    }
    if !loaded && !news.is_changed() {
        return;
    }
    let view = &news.0;
    if view.acts < lantern.sent {
        return;
    }
    let mut toast = |text: String| {
        if let Some(hud) = &mut hud {
            hud.toast(text);
        }
    };
    let place = match view.place {
        LanternPlace::Belt => Place::Belt,
        LanternPlace::Hand => Place::Hand,
        LanternPlace::Standing { at, yaw, .. } => match lantern.place {
            // It is known better here where it was set down.
            Place::Standing { .. } => lantern.place,
            _ => Place::Standing {
                at: off_the_plan(&land, walls.as_deref(), at),
                yaw: yaw as f32,
            },
        },
    };
    if place != lantern.place {
        let from_afar = matches!(lantern.place, Place::Standing { .. }) && place == Place::Hand;
        lantern.go(place);
        if from_afar {
            (lantern.stand, lantern.raised) = (None, 0.0);
            lantern.hint = HINT_SECONDS;
        }
    }
    let gift = view
        .gift
        .as_ref()
        .filter(|gift| gift.number > lantern.gifts);
    if let Some(gift) = gift {
        lantern.gifts = gift.number;
        gestures.write(PresentGesture {
            actor_id: actor_id_from_sim(&gift.actor_id),
            kind: GestureKind::Point,
            target_id: Some(ActorId("player".into())),
        });
        toast(format!("{} gives you a light", sentence_start(&gift.who)));
    }
    if view.lit != lantern.flame.is_lit() {
        if loaded {
            lantern.flame.be(view.lit);
        } else {
            lantern.flame.set(view.lit);
        }
    }
    if loaded && place == Place::Hand {
        lantern.raised = 1.0;
    }
    if std::mem::take(&mut lantern.called)
        && let Place::Standing { at, .. } = lantern.place
    {
        let far = eye.map_or(0.0, |eye| eye.translation.xz().distance(at.xz()));
        toast(stands_by(&view.by, far));
    }
}

fn sentence_start(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// "Your lantern stands by The Bellstand, 120 m off".
fn stands_by(by: &str, far: f32) -> String {
    let steps = (far / 5.0).round().max(1.0) * 5.0;
    let by = match by {
        "" => String::new(),
        near if near.starts_with("near ") => format!(" {near}"),
        place => format!(" by {place}"),
    };
    format!("Your lantern stands{by}, {steps:.0} m off")
}

// ------------------------------------------------------------------------- what the player does

impl Lantern {
    fn go(&mut self, place: Place) {
        match (self.place, place) {
            (Place::Hand, Place::Standing { at, yaw }) => {
                self.stand = Some((at, yaw));
                self.travel = 1.0;
            }
            (Place::Standing { at, yaw }, Place::Hand) => {
                self.stand = Some((at, yaw));
                self.travel = 0.0;
                self.raised = 1.0;
                self.swing.still();
            }
            (Place::Belt, Place::Standing { at, yaw }) => {
                (self.stand, self.travel) = (Some((at, yaw)), 0.0);
            }
            (Place::Standing { .. }, Place::Belt) => self.stand = None,
            _ => {}
        }
        if place == Place::Belt {
            self.for_the_map = false;
        }
        self.place = place;
    }
}

/// Everything that is asked before Q does something.
#[derive(SystemParam)]
struct Around<'w, 's> {
    land: Land<'w>,
    walls: Option<Res<'w, CollisionWorld>>,
    lights: Query<
        'w,
        's,
        (
            &'static PointLight,
            &'static GlobalTransform,
            &'static InheritedVisibility,
        ),
        (Without<OwnLight>, Without<CarriedLight>),
    >,
}

impl Around<'_, '_> {
    /// Something burns near enough to light the lantern at: a fire, or a lantern in the street, and not one
    /// that somebody carries, for that one has to ask about.
    fn has_fire(&self, eye: Vec3) -> bool {
        hungry_ox::has_candles(self.land.level(eye))
            || self.lights.iter().any(|(light, at, seen)| {
                seen.get() && is_fire(light) && at.translation().distance(eye) < FIRE_M
            })
    }

    /// Where the lantern can stand, ahead of whoever has the feet there, or to the left of them, by the map
    /// and by the game on the stone. It is never set among the men.
    fn room_for_it(&self, feet: Vec3, yaw: f32, aside: bool) -> Option<Vec3> {
        let turned = Quat::from_rotation_y(yaw);
        let ahead = [(-0.12, -0.95), (-0.12, -0.72), (-0.10, -0.48)];
        let beside = [
            (-0.52, -0.42),
            (-0.45, -0.20),
            (-0.30, -0.45),
            (0.52, -0.42),
            (0.45, -0.20),
        ];
        let ahead = if aside { &[][..] } else { &ahead[..] };
        ahead.iter().chain(&beside).find_map(|&(x, z)| {
            ground_ahead(
                &self.land,
                self.walls.as_deref(),
                feet,
                turned * Vec3::new(x, 0.0, z),
            )
            .filter(|at| !is_on_the_stone(*at))
        })
    }
}

/// A lamp of the city is warm. The moon through a window is not, nor is a lamp that is out.
fn is_fire(light: &PointLight) -> bool {
    let colour = light.color.to_linear();
    light.intensity > 2_000.0 && colour.red > 1.35 * colour.blue
}

/// The top of what is there `way` from the feet, if the lantern can stand on it: the street, a step, a
/// bench or a table, and not what is behind a wall.
fn ground_ahead(
    land: &Ground,
    walls: Option<&CollisionWorld>,
    feet: Vec3,
    way: Vec3,
) -> Option<Vec3> {
    let over = feet + Vec3::Y * (HIGH_M + 0.15);
    let at = feet + way;
    let hit = |from: Vec3, to: Vec3| {
        walls.and_then(|walls| walls.nearest_ray_hit(from, to - from, from.distance(to)))
    };
    // A lantern is not a point, so there has to be room behind it.
    if hit(over, over + way + way.normalize_or_zero() * 0.12).is_some() {
        return None;
    }
    let from = over + way;
    let top = hit(from, from - Vec3::Y * (HIGH_M + 0.15 + DEEP_M)).map(|down| from.y - down);
    let plan = at.xz();
    let street = land.tread(plan).unwrap_or_else(|| land.y(plan));
    // How far these feet would be over the street or the floor of a house at a place.
    let over = |at: Vec3| land.level(at.with_y(feet.y + WALK_Y as f32)).y - WALK_Y as f32;
    let ground = if (street - feet.y).abs() <= DEEP_M {
        Some(street)
    } else {
        Some(over(at))
            .filter(|over| over.abs() <= DEEP_M)
            .map(|over| feet.y - over)
    };
    // A bridge or a gallery goes on as high as it is under the feet.
    let bridge = (ground.or(top).is_none() && over(feet) > DEEP_M).then_some(feet.y);
    let y = [ground, top, bridge]
        .into_iter()
        .flatten()
        .reduce(f32::max)?;
    Some(at.with_y(y))
}

/// Where the lantern stands, for the engine, which has the city flat. It is written down as a body that
/// stands there would be.
fn on_the_plan(land: &Ground, at: Vec3) -> SimVec3 {
    land.lower((at + Vec3::Y * WALK_Y as f32).as_dvec3())
}

/// And back. The plan has it on the slope of a stair, and it stands on a tread.
fn off_the_plan(land: &Ground, walls: Option<&CollisionWorld>, at: SimVec3) -> Vec3 {
    let at = land.raise(at).as_vec3() - Vec3::Y * WALK_Y as f32;
    ground_ahead(land, walls, at, Vec3::ZERO).unwrap_or(at)
}

#[derive(SystemParam)]
struct Hands<'w, 's> {
    keyboard: Option<Res<'w, ButtonInput<KeyCode>>>,
    cursor: Query<'w, 's, &'static CursorOptions, With<PrimaryWindow>>,
    chat: Option<Res<'w, ChatInputState>>,
    opening: Option<Res<'w, Opening>>,
    map: Option<Res<'w, MapState>>,
    game: Option<Res<'w, MerelsHand>>,
    sleep: Option<Res<'w, Sleep>>,
}

impl Hands<'_, '_> {
    /// Nobody is writing, looking through the pockets or waiting for the city.
    fn are_free(&self) -> bool {
        self.chat.as_ref().is_none_or(|chat| !chat.open)
            && !self.opening.as_ref().is_some_and(|o| o.is_up())
            && !self.have_the_map()
            && !self.are_in_bed()
            && (self.cursor.single()).is_ok_and(|cursor| cursor.grab_mode != CursorGrabMode::None)
    }

    fn have_the_map(&self) -> bool {
        self.map.as_ref().is_some_and(|map| map.open)
    }

    /// From the pillow until the feet are on the floor again.
    fn are_in_bed(&self) -> bool {
        self.sleep.as_ref().is_some_and(|sleep| !sleep.is_up())
    }

    fn are_at_the_game(&self) -> bool {
        self.game.as_ref().is_some_and(|hand| hand.is_at_work())
    }
}

/// What a tap on Q does here and now, which is also what the hint says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tap {
    TakeUp,
    PickUp,
    Light,
    SetDown,
    /// It stands somewhere else.
    Call,
}

fn tap(lantern: &Lantern, feet: Vec3, near_fire: impl FnOnce() -> bool) -> Tap {
    match lantern.place {
        Place::Belt => Tap::TakeUp,
        Place::Hand if !lantern.is_lit() && near_fire() => Tap::Light,
        Place::Hand => Tap::SetDown,
        Place::Standing { at, .. } => {
            let near =
                at.xz().distance(feet.xz()) < PICK_UP_M && (at.y - feet.y).abs() < PICK_UP_HIGH_M;
            if near { Tap::PickUp } else { Tap::Call }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn use_it(
    time: Res<Time<Real>>,
    mut lantern: ResMut<Lantern>,
    hands: Hands,
    around: Around,
    player: Option<Single<(&PlayerController, &Transform)>>,
    mut orders: MessageReader<LanternOrder>,
    handle: Option<Res<BridgeHandle>>,
    runtime: Option<Res<SmartActorRuntime>>,
    mut hud: Option<ResMut<SmartActorHudState>>,
) {
    let Some(player) = player else {
        return;
    };
    let (controller, body) = player.into_inner();
    let feet = body.translation - Vec3::Y * WALK_Y as f32;
    let eye = body.translation + Vec3::Y * crate::controller::EYE_OFFSET;
    let yaw = controller.yaw();
    let handle = handle.filter(|_| runtime.is_some_and(|r| r.interactions_enabled()));
    // Without an engine the lantern burns all the same.
    let tell = |lantern: &mut Lantern, act: LanternAct| {
        if let Some(handle) = &handle
            && handle.try_send(BridgeCommand::PlayerLantern(act)).is_ok()
        {
            lantern.sent += 1;
        }
    };
    let set_down = |lantern: &mut Lantern, aside: bool, toast: &mut dyn FnMut(&str)| {
        let Some(at) = around.room_for_it(feet, yaw, aside) else {
            toast("There is nowhere to set the lantern down here");
            return;
        };
        let turn = yaw + 0.35;
        lantern.go(Place::Standing { at, yaw: turn });
        lantern.hint = 0.0;
        tell(
            lantern,
            LanternAct::SetDown {
                at: on_the_plan(&around.land, at),
                yaw: turn.into(),
            },
        );
    };
    let mut toast = |text: &str| {
        if let Some(hud) = &mut hud {
            hud.toast(text);
        }
    };

    // The map takes both hands, and gives them back. So does the bed.
    if hands.have_the_map() || hands.are_in_bed() {
        lantern.pressed = None;
        if lantern.place == Place::Hand {
            set_down(&mut lantern, true, &mut |_| {});
            if lantern.place == Place::Hand {
                // There is always room between one's own feet.
                let at = feet;
                lantern.go(Place::Standing { at, yaw });
                let (at, yaw) = (on_the_plan(&around.land, at), yaw.into());
                tell(&mut lantern, LanternAct::SetDown { at, yaw });
            }
            lantern.for_the_map = true;
        }
        return;
    }
    let mut wanted = None;
    let mut held_down = false;
    if std::mem::take(&mut lantern.for_the_map) && tap(&lantern, feet, || false) == Tap::PickUp {
        wanted = Some(Tap::PickUp);
    }

    // The game on the stone takes the hand that is free, and nobody bends over it with a lantern in the other.
    // It stands beside, for the light, until its owner goes.
    let at_the_game = hands.are_at_the_game();
    if at_the_game && lantern.place == Place::Hand {
        set_down(&mut lantern, true, &mut |_| {});
        lantern.for_the_game = lantern.place != Place::Hand;
    } else if lantern.for_the_game {
        let far = match lantern.place {
            Place::Standing { at, .. } => at.distance(feet),
            _ => f32::INFINITY,
        };
        lantern.for_the_game = far < TAKE_ALONG_M.start;
        if TAKE_ALONG_M.contains(&far) {
            wanted = Some(Tap::PickUp);
        }
    }

    let keys = (hands.keyboard.as_deref()).filter(|_| hands.are_free() && !at_the_game);
    match (keys, lantern.pressed) {
        (Some(keys), _) if keys.just_pressed(KEY) => lantern.pressed = Some(0.0),
        (Some(keys), Some(seconds)) if keys.pressed(KEY) => {
            let seconds = seconds + time.delta_secs();
            lantern.pressed = (seconds < HOLD_SECONDS).then_some(seconds);
            if lantern.pressed.is_none() {
                match tap(&lantern, feet, || false) {
                    tap @ (Tap::TakeUp | Tap::Call) => wanted = Some(tap),
                    _ => held_down = true,
                }
            }
        }
        (Some(_), Some(_)) => {
            lantern.pressed = None;
            wanted = Some(tap(&lantern, feet, || around.has_fire(eye)));
        }
        (None, Some(_)) => lantern.pressed = None,
        _ => {}
    }

    let mut burning = None;
    for order in orders.read() {
        match order {
            LanternOrder::Up | LanternOrder::Lit => {
                if lantern.place != Place::Hand {
                    wanted = Some(tap(&lantern, feet, || false));
                }
                if *order == LanternOrder::Lit {
                    burning = Some(true);
                }
            }
            LanternOrder::Down => wanted = (lantern.place == Place::Hand).then_some(Tap::SetDown),
            LanternOrder::Out => burning = Some(false),
            LanternOrder::Away => held_down = true,
        }
    }

    if held_down {
        // Also one that stands beside the player.
        if tap(&lantern, feet, || false) == Tap::PickUp {
            lantern.go(Place::Hand);
            tell(&mut lantern, LanternAct::TakeUp);
        }
        if lantern.place == Place::Hand {
            lantern.flame.set(false);
            lantern.go(Place::Belt);
            lantern.hint = 0.0;
            tell(&mut lantern, LanternAct::PutAway);
        }
        return;
    }
    match wanted {
        Some(Tap::TakeUp | Tap::PickUp) => {
            lantern.go(Place::Hand);
            lantern.hint = HINT_SECONDS;
            tell(&mut lantern, LanternAct::TakeUp);
        }
        Some(Tap::Light) => burning = Some(true),
        Some(Tap::SetDown) => set_down(&mut lantern, false, &mut toast),
        Some(Tap::Call) => {
            tell(&mut lantern, LanternAct::TakeUp);
            if handle.is_some() {
                lantern.called = true;
            } else if let Place::Standing { at, .. } = lantern.place {
                toast(&stands_by("", at.xz().distance(feet.xz())));
            }
        }
        None => {}
    }
    match burning {
        Some(true) if lantern.place == Place::Hand => {
            lantern.flame.set(true);
            lantern.hint = HINT_SECONDS;
            tell(&mut lantern, LanternAct::Kindle);
        }
        Some(false) => {
            lantern.flame.set(false);
            tell(&mut lantern, LanternAct::GoOut);
        }
        _ => {}
    }
}

// ------------------------------------------------------------------------------- the flame

/// How hard the wind of a run lies on the flame, from 0 to 1.
fn run_wind(speed: f32) -> f32 {
    ((speed - CALM_M_S) / (RUN_M_S - CALM_M_S)).clamp(0.0, 1.0)
}

/// How hard the storm does. It comes in gusts, a few seconds of each, and only a grown storm puts a flame out.
fn storm_wind(gust: f32, seconds: f32) -> f32 {
    let strong = ((gust - 0.45) / 0.45).clamp(0.0, 1.0);
    let t = seconds;
    let comes = 0.5 + 0.34 * (t * 0.37).sin() + 0.16 * (t * 0.91 + 1.3).sin();
    strong * (0.25 + 0.75 * comes * comes)
}

#[derive(SystemParam)]
struct Sky<'w> {
    weather: Option<Res<'w, SmoothedWeather>>,
    cover: Option<Res<'w, PrecipitationOcclusionMap>>,
    clock: Option<Res<'w, WorldClockState>>,
}

impl Sky<'_> {
    fn is_roofed(&self, at: Vec3) -> bool {
        self.cover
            .as_ref()
            .is_some_and(|cover| cover.sample(at.x, at.z).sheltered_listener)
    }

    /// How much a lantern is worth: nothing in the sun, a little in a room by day, and all in the dark.
    fn darkness(&self, roofed: bool) -> f32 {
        let brightness = self
            .clock
            .as_ref()
            .filter(|clock| clock.present)
            .map_or(1.0, |clock| clock.brightness as f32);
        let t = ((0.62 - brightness) / 0.47).clamp(0.0, 1.0);
        (t * t * (3.0 - 2.0 * t)).max(if roofed { 0.22 } else { 0.0 })
    }
}

fn towards(value: &mut f32, to: f32, rate: f32, dt: f32) {
    *value += (to - *value) * (1.0 - (-dt * rate).exp());
}

#[allow(clippy::too_many_arguments)]
fn burn(
    time: Res<Time>,
    mut lantern: ResMut<Lantern>,
    sky: Sky,
    player: Option<Single<(&PlayerController, &Transform)>>,
    handle: Option<Res<BridgeHandle>>,
    runtime: Option<Res<SmartActorRuntime>>,
) {
    let dt = time.delta_secs();
    let Some(player) = player.filter(|_| dt > 0.0) else {
        return;
    };
    let (controller, body) = player.into_inner();
    let lantern = &mut *lantern;
    let step = |value: &mut f32, up: bool, seconds: f32| {
        let by = dt / seconds;
        *value = (*value + if up { by } else { -by }).clamp(0.0, 1.0);
    };
    let held = lantern.place == Place::Hand;
    // It is blown out before it goes to the belt, and goes there by way of the hand.
    if held || (lantern.stand.is_none() && lantern.flame.power() < 0.02) {
        step(&mut lantern.raised, held, RAISE_SECONDS);
    }
    if lantern.stand.is_some() {
        let comes = !matches!(lantern.place, Place::Standing { .. });
        step(&mut lantern.travel, comes, TRAVEL_SECONDS);
        if comes && lantern.travel >= 1.0 {
            lantern.stand = None;
        }
    }
    lantern.hint = (lantern.hint - dt).max(0.0);

    let at = match lantern.place {
        Place::Standing { at, .. } => at,
        _ => body.translation,
    };
    let roofed = sky.is_roofed(at);
    let gust = sky.weather.as_ref().map_or(0.0, |weather| weather.gust);
    let storm = if roofed {
        0.0
    } else {
        storm_wind(gust, time.elapsed_secs())
    };
    let run = if held && !controller.flying {
        run_wind(controller.horizontal_speed())
    } else {
        0.0
    };
    lantern.wind = storm.max(run);
    if lantern.flame.step(dt, lantern.wind) {
        lantern.hint = HINT_SECONDS;
        if let Some(handle) = handle.filter(|_| runtime.is_some_and(|r| r.interactions_enabled()))
            && handle
                .try_send(BridgeCommand::PlayerLantern(LanternAct::GoOut))
                .is_ok()
        {
            lantern.sent += 1;
        }
    }
    let dark = sky.darkness(roofed);
    towards(&mut lantern.dark, dark, 1.2, dt);
    // By day there is to be no light at all, for one that is next to nothing costs as much.
    if (lantern.dark - dark).abs() < 0.004 {
        lantern.dark = dark;
    }
}

// --------------------------------------------------------------------------- what is seen of it

/// The light keeps so far from a wall, if it can.
const OFF_THE_WALL_M: f32 = 0.06;

/// How far from the eye to the wick the way is free, and how near the wick then is to a wall.
fn walls_about(walls: &CollisionWorld, eye: Vec3, wick: Vec3) -> (f32, f32) {
    let way = wick - eye;
    let long = way.length().max(0.01);
    let free = walls
        .nearest_ray_hit(eye, way, long + OFF_THE_WALL_M)
        .map_or(1.0, |hit| ((hit - OFF_THE_WALL_M) / long).clamp(0.0, 1.0));
    let at = eye + way * free.max(rig::LEAST_REACH);
    let ahead = way.with_y(0.0).normalize_or(Vec3::NEG_Z);
    let aside = Vec3::new(-ahead.z, 0.0, ahead.x);
    let near = [ahead, aside, -aside, Vec3::Y]
        .into_iter()
        .filter_map(|to| walls.nearest_ray_hit(at, to, WALL_M))
        .fold(WALL_M, f32::min);
    (free, near)
}

/// Where somebody has their face, from the middle of a standing body.
const FACE_Y_M: f32 = 0.62;

/// How much the eye lets in with these people about, when the light is `at`. It goes by whoever takes the
/// most of it. Nobody does who stands aside or behind the player, or round a corner, and there is no step
/// between who counts and who does not: people walk in and out of the light all evening.
fn faces_about(
    people: impl Iterator<Item = Vec3>,
    walls: Option<&CollisionWorld>,
    eye: Vec3,
    looks: Vec3,
    at: Vec3,
) -> f32 {
    /// Cosines: from here on somebody is looked at, and here they are at the edge of the picture.
    const MIDDLE: f32 = 0.90;
    const EDGE: f32 = 0.66;
    let looks = looks.with_y(0.0).normalize_or(Vec3::NEG_Z);
    let mut least: f32 = 1.0;
    for body in people {
        let face = body + Vec3::Y * FACE_Y_M;
        let far = face.distance(at);
        if far >= rig::FACE_M {
            continue;
        }
        let way = (face - eye).with_y(0.0).normalize_or(looks);
        let t = ((way.dot(looks) - EDGE) / (MIDDLE - EDGE)).clamp(0.0, 1.0);
        let lets = rig::dazzle_of_a_face(far, t * t * (3.0 - 2.0 * t));
        let hidden =
            || walls.is_some_and(|walls| walls.nearest_ray_hit(at, face - at, far - 0.1).is_some());
        if lets < least && !hidden() {
            least = lets;
        }
    }
    least
}

/// Puts together what [`show`] draws.
#[allow(clippy::too_many_arguments)]
fn look(
    time: Res<Time>,
    mut lantern: ResMut<Lantern>,
    mut picture: ResMut<Picture>,
    opening: Option<Res<Opening>>,
    walls: Option<Res<CollisionWorld>>,
    sky: Sky,
    player: Option<Single<(&PlayerController, &Transform), Without<PlayerCamera>>>,
    camera: Option<Single<&Transform, With<PlayerCamera>>>,
    people: Query<&Transform, (With<ActorView>, Without<PlayerCamera>)>,
) {
    let (Some(player), Some(camera)) = (player, camera) else {
        return;
    };
    let (controller, body) = player.into_inner();
    let lantern = &mut *lantern;
    let dt = time.delta_secs();
    // Behind the opening picture it is held up and burns, so that all that draws it and its shadows is there
    // when it is first lit in the city.
    let dark = opening::is_dark(opening);

    picture.eye = body.translation + camera.translation;
    picture.yaw = controller.yaw();
    picture.pitch = camera.rotation.to_euler(EulerRot::YXZ).1;
    picture.ground = body.translation.y - WALK_Y as f32;
    picture.power = if dark { 1.0 } else { lantern.flame.power() };
    picture.ember = lantern.flame.ember();
    picture.colour = lantern.flame.colour();
    picture.shift = lantern.flame.shift();
    picture.dark = if dark { 1.0 } else { lantern.dark };
    if let Some(weather) = &sky.weather {
        picture.fog = weather.fog.clamp(0.0, 1.0);
        picture.drift = Vec3::new(weather.wind.x, 0.0, weather.wind.y);
    }

    let now = time.elapsed_secs();
    let pace = (controller.horizontal_speed() / 8.0).min(1.5);
    let sway = Vec3::new(
        0.003 * (now * 0.8).sin() + 0.011 * pace * (now * 7.0).sin(),
        0.004 * (now * 1.3).sin() + 0.010 * pace * (now * 14.0).sin(),
        0.0,
    );
    let in_hand = Where::Held {
        lean: lantern.swing.turn(),
        up: if dark { 1.0 } else { lantern.raised },
        sway,
    };
    picture.place = in_hand;
    picture.arm = 0.0;
    if let Some((at, yaw)) = lantern.stand.filter(|_| !dark) {
        let t = lantern.travel * lantern.travel * (3.0 - 2.0 * lantern.travel);
        let stands = show::standing(at, yaw);
        let held = picture.in_the_hand().unwrap_or(stands);
        picture.place = Where::Loose {
            body: Transform {
                translation: stands.translation.lerp(held.translation, t),
                rotation: stands.rotation.slerp(held.rotation, t),
                ..default()
            },
            settled: 1.0 - t,
        };
        picture.arm = t;
    } else if lantern.raised == 0.0 && !dark {
        picture.place = Where::Away;
    }

    let Some(wick) = picture.wick() else {
        (lantern.was, lantern.reach, lantern.near) = (None, 1.0, WALL_M);
        lantern.face = 1.0;
        picture.rain = 0.0;
        return;
    };
    // The hand carries the lantern, and the lantern follows as it can.
    if let Where::Held { .. } = picture.place {
        if let Some(was) = lantern.was.replace(wick).filter(|_| dt > 0.0) {
            let speed = (wick - was).xz() / dt;
            if speed.length() < 40.0 {
                lantern.swing.step(dt, speed);
            } else {
                lantern.swing.still();
            }
        }
    } else {
        lantern.was = None;
    }
    if let Some(walls) = &walls {
        let (reach, near) = walls_about(walls, picture.eye, wick);
        // It comes home at once, or it would shine from inside the wall.
        if reach < lantern.reach {
            lantern.reach = reach;
        } else {
            towards(&mut lantern.reach, reach, 6.0, dt);
        }
        towards(&mut lantern.near, near, 5.0, dt);
    }
    picture.reach = lantern.reach;
    picture.near = lantern.near;
    let looks = Quat::from_rotation_y(picture.yaw) * Vec3::NEG_Z;
    let light = picture.light_at().unwrap_or(wick);
    let bodies = people.iter().map(|body| body.translation);
    let face = faces_about(bodies, walls.as_deref(), picture.eye, looks, light);
    towards(&mut lantern.face, face, 4.0, dt);
    picture.face = lantern.face;
    let roofed = sky.is_roofed(wick);
    picture.rain = match &sky.weather {
        Some(weather) if !roofed => weather.precipitation.clamp(0.0, 1.0),
        _ => 0.0,
    };
}

/// The words in the corner by the lantern: what Q does, when there is a reason to say it.
fn say_what_q_does(
    lantern: Res<Lantern>,
    hands: Hands,
    around: Around,
    player: Option<Single<&Transform, With<PlayerController>>>,
    mut words: Query<(&mut Text, &mut Node), With<LanternHint>>,
) {
    let Ok((mut text, mut node)) = words.single_mut() else {
        return;
    };
    let hint = player.filter(|_| hands.are_free()).map_or("", |body| {
        let eye = body.translation + Vec3::Y * crate::controller::EYE_OFFSET;
        let feet = body.translation - Vec3::Y * WALK_Y as f32;
        match tap(&lantern, feet, || around.has_fire(eye)) {
            Tap::PickUp if lantern.travel == 0.0 && !lantern.for_the_game => "Q  take up the lantern",
            Tap::Light => "Q  light the lantern",
            Tap::SetDown if lantern.hint > 0.0 && lantern.is_lit() => {
                "Q  set it down   ·   hold Q  blow it out"
            }
            Tap::SetDown if lantern.hint > 0.0 => {
                "The lantern is out. Hold it to a fire, or ask somebody for a light"
            }
            _ => "",
        }
    });
    if text.0 != hint {
        text.0 = hint.into();
    }
    let display = if hint.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if node.display != display {
        node.display = display;
    }
}

#[cfg(test)]
mod tests;
