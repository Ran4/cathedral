//! The dream in which the sleeper is a raven.
//!
//! Whoever sleeps in a room of their own can dream, and then sits on the rail of the scaffold
//! round the north tower, where the ravens live. For three minutes and a half they fly over the
//! town, in the white fog of the morning, and do what they like: draw the wedges that hold the
//! cracked tower up, until it comes down; or steal what glimmers in the streets and carry it to
//! the nest; or follow the other ravens, to the end. It ends when the bell strikes, or when they
//! land at the one window that is lit, or fall dead to the ground.
//!
//! Nothing of it happens in the town. The sim stands still behind it, as behind the opening
//! picture, and all that the dream puts there it takes away again.

mod air;
mod flight;
mod flock;
mod look;
mod nest;
mod shell;
mod sounds;
#[cfg(test)]
mod tests;
mod tower;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    ecs::system::SystemParam,
    input::{
        InputSystems,
        keyboard::KeyboardInput,
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseWheel},
    },
    math::{vec2, vec3},
    prelude::*,
    transform::TransformSystems,
    ui::UiTargetCamera,
    window::PrimaryWindow,
};
use cathedral_sim::{Office, WorldClock};

use self::{
    air::{Air, into_the_rose},
    flight::{Met, Perch, Raven, Solid, Wish},
    flock::{BIRDS, Bird, Flock},
    nest::{Hoard, Place},
    shell::Shell,
    sounds::{Sound, Sounds},
    tower::Tower,
};
use crate::{
    art_style::ArtStyle,
    city::{
        hungry_ox,
        north_tower::{self, ROOST},
        ravens::{DreamtRavens, OwnBody, Pose, SEATS, banked, in_own_bill},
        smoke::ChimneySmoke,
        terrain_trial::View,
    },
    controller::{MOUSE_SENSITIVITY, PlayerCamera, PlayerController},
    fonts::CathedralFonts,
    map::MapState,
    sleep::Sleep,
    smart_actors::{ChatInputSet, DreamHour, WorldClockState},
    weather::SmoothedWeather,
};
pub(crate) use look::{AirUniform, DreamAir};
pub(crate) use nest::Brought;

/// Seconds in the air until the bell strikes.
const LASTS_S: f32 = 210.0;
/// In the dark, where one hears claws on wood, and until the town is seen.
const DARK_S: f32 = 2.6;
const OPENS_S: f32 = 1.8;
/// From the bell until one wakes, from the sill of the window, and after Esc.
const BELL_S: f32 = 5.0;
const SILL_S: f32 = 1.6;
const CALLED_S: f32 = 0.35;
/// Black, after the ground.
const GROUND_S: f32 = 1.1;
/// Until the cover over the waking town is gone.
const WAKES_S: f32 = 0.9;
/// The hour over the town as the dream begins, and how much of an hour it is long at the pace
/// of a day of 3,600 seconds.
const FROM_HOUR: f64 = 5.12;
const HOURS: f64 = 1.4;
/// Which of the seats on the rail is the sleeper's: one of the two in the middle.
const OWN_SEAT: usize = 9;
/// As near as this a bird that brakes comes down on a perch by itself.
const PERCH_M: f32 = 7.0;
/// A raven sees more to the sides than a person.
const SEES: f32 = 78.0;
/// The steepest that a dead bird looks.
const LIMP: f32 = -1.38;

/// Asks for a dream, now.
#[derive(Message, Debug, Clone, Copy)]
pub(crate) struct FallAsleep;

/// The dream is over, and everything is as it was before it.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Woke {
    /// The bell struck.
    Morning,
    /// The raven landed at the sleeper's own window.
    Window,
    /// It hit the ground.
    Fell,
    /// Esc.
    Called,
}

/// A script has no mouse, so it can ask for these.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) enum DreamPoke {
    /// Where the eyes are, and where they look, in degrees.
    Put {
        at: Vec3,
        yaw: f32,
        pitch: f32,
    },
    Fly(Goal),
}

/// What a raven that flies by itself is after.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Goal {
    Flock,
    /// One wedge after another.
    Shores,
    /// What glimmers, and home to the nest with it.
    Nest,
    Window,
    To(Vec3),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// So many seconds of it have gone.
    Dark(f32),
    Aloft,
    /// Dead, and on its way down.
    Falls(Vec3, f32),
    Ends(Woke, f32),
}

/// Everything about the dream that is dreamt now.
struct Night {
    stage: Stage,
    /// Seconds since the town came out of the dark.
    time: f32,
    raven: Raven,
    flock: Flock,
    tower: Tower,
    /// The bodies of the tower, in the same order. What never moves has none of its own.
    bodies: Vec<Option<Entity>>,
    /// Which of them is the nest.
    nest: usize,
    hoard: Hoard,
    /// The things in it, and what is out in the town still: the kind, and which of the hoard.
    things: Vec<(Entity, usize, Option<usize>)>,
    church: f32,
    window: Perch,
    /// What the bill has hold of, and for how long it has pulled.
    pulls: Option<(Vec3, f32)>,
    /// What the last peck met of the shores.
    pecked: Option<Vec3>,
    /// It came down on something in this step.
    alights: bool,
    /// How far the head is out after it, from 0 to 1.
    leans: f32,
    pilot: Option<Goal>,
    base: WorldClockState,
    saved: Saved,
    beat: u32,
}

/// What the dream changes on the camera and in the sky, as it was.
struct Saved {
    camera: Transform,
    style: ArtStyle,
    tone: Tonemapping,
    sees: f32,
    weather: Option<SmoothedWeather>,
}

#[derive(Resource, Default)]
pub(crate) struct Dream {
    night: Option<Box<Night>>,
}

impl Dream {
    /// How much covers the view, from 0 to 1, and how white it is.
    fn cover(&self) -> [f32; 2] {
        let Some(night) = self.night.as_deref() else {
            return [0.0; 2];
        };
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        match night.stage {
            Stage::Dark(gone) => [1.0 - ease(((gone - DARK_S) / OPENS_S).clamp(0.0, 1.0)), 0.0],
            Stage::Aloft | Stage::Falls(..) => [0.0; 2],
            Stage::Ends(Woke::Fell, _) => [1.0, 0.0],
            Stage::Ends(Woke::Morning, gone) => [ease((gone / (BELL_S - 0.4)).min(1.0)), 1.0],
            Stage::Ends(Woke::Window, gone) => [ease((gone / SILL_S).min(1.0)), 0.25],
            Stage::Ends(Woke::Called, gone) => [(gone / CALLED_S).min(1.0), 0.0],
        }
    }
}

/// Run condition: somebody dreams.
pub(crate) fn is_on(dream: Option<Res<Dream>>) -> bool {
    dream.is_some_and(|dream| dream.night.is_some())
}

/// All that is there only in the dream.
#[derive(Component)]
struct Dreamt;

/// Stands there to the end of it, and can be flown into like the city.
#[derive(Component)]
struct Stays;

/// Hidden for as long as the dream lasts.
#[derive(Component)]
struct PutAway;

#[derive(Component)]
struct Cover {
    white: f32,
    /// What is left of it once one is awake, from 1 to 0.
    left: f32,
}

/// What the keys do, which is told once in a life.
#[derive(Component)]
struct Told;

const TOLD: &str = "The mouse steers.   W beats your wings, or you glide.   S comes down.   The left button pecks.";
/// Until it goes by itself, if the raven stays on the rail.
const TOLD_S: f32 = 16.0;

/// The keys and the mouse, which belong to the raven alone.
#[derive(Resource, Default)]
struct Hands {
    keys: ButtonInput<KeyCode>,
    mouse: ButtonInput<MouseButton>,
    moved: Vec2,
    taken: bool,
}

pub(crate) struct DreamPlugin;

impl Plugin for DreamPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dream>()
            .init_resource::<Hands>()
            .init_resource::<Brought>()
            .add_message::<FallAsleep>()
            .add_message::<Woke>()
            .add_message::<DreamPoke>()
            .add_plugins(look::LookPlugin)
            .add_systems(
                PreUpdate,
                (
                    give_back.before(InputSystems),
                    take.run_if(is_on)
                        .after(InputSystems)
                        .after(bevy::ui::UiSystems::Focus)
                        .after(crate::drive::DriveSet)
                        .before(ChatInputSet),
                ),
            )
            .add_systems(
                Update,
                (
                    fall_asleep.run_if(on_message::<FallAsleep>),
                    (
                        shell::lay,
                        dream,
                        draw_the_tower,
                        draw_the_things,
                        draw_the_birds,
                        wake,
                    )
                        .chain()
                        .run_if(is_on),
                    cover,
                    tell,
                    sounds::hush,
                )
                    .chain()
                    .before(crate::weather::WeatherSet::Smooth),
            )
            // After the lids have been drawn for this frame, so that they cover the room until the
            // dark of the dream does.
            .add_systems(Last, take_the_dark.before(crate::sleep::shut_the_ears))
            .add_systems(
                PostUpdate,
                see.run_if(is_on).before(TransformSystems::Propagate),
            );
    }
}

/// Nobody dreams by day. From then to then, as parts of a day.
const NIGHT: [f64; 2] = [20.0 / 24.0, 4.5 / 24.0];

/// Asks for the dark behind the sleeper's lids on a night that has a dream, and gives it back. When
/// the bell has struck the rest of the night goes by. Otherwise the sleeper starts up in bed.
fn take_the_dark(
    sleep: Option<ResMut<Sleep>>,
    clock: Option<Res<WorldClockState>>,
    mut brought: ResMut<Brought>,
    mut asks: MessageWriter<FallAsleep>,
    mut woke: MessageReader<Woke>,
) {
    let why = woke.read().last().copied();
    let Some(mut sleep) = sleep else {
        return;
    };
    if sleep.is_held() {
        match why {
            None => {}
            Some(Woke::Morning) => sleep.let_go(),
            Some(_) => sleep.refused(),
        }
        return;
    }
    let Some(clock) = clock.filter(|clock| clock.present && sleep.is_dark()) else {
        return;
    };
    let [from, to] = NIGHT;
    let night = clock.day - i64::from(clock.fraction < to);
    if (to..from).contains(&clock.fraction) || !brought.falls_asleep(night) {
        return;
    }
    sleep.hold();
    asks.write(FallAsleep);
}

/// The keyboard is whole again before this frame's keys come to it, or one that is let go
/// during the dream would be held for ever after it.
fn give_back(
    mut hands: ResMut<Hands>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
) {
    if std::mem::take(&mut hands.taken) {
        *keys = std::mem::take(&mut hands.keys);
        *mouse = std::mem::take(&mut hands.mouse);
    }
}

/// Nothing awake hears of what is pressed in a dream, but for the key that takes a picture.
#[allow(clippy::too_many_arguments)]
fn take(
    mut hands: ResMut<Hands>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<AccumulatedMouseMotion>,
    mut scroll: ResMut<AccumulatedMouseScroll>,
    mut typed: ResMut<Messages<KeyboardInput>>,
    mut wheel: Option<ResMut<Messages<MouseWheel>>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let pictured = keys.just_pressed(KeyCode::F5);
    hands.keys = keys.clone();
    hands.mouse = mouse.clone();
    // Another window's mouse moves the one of a hidden window too.
    let seen = windows.iter().any(|window| window.visible);
    hands.moved = if seen { motion.delta } else { Vec2::ZERO };
    hands.taken = true;
    keys.reset_all();
    mouse.reset_all();
    motion.delta = Vec2::ZERO;
    scroll.delta = Vec2::ZERO;
    typed.clear();
    if let Some(wheel) = &mut wheel {
        wheel.clear();
    }
    if pictured {
        keys.press(KeyCode::F5);
    }
}

/// The window of the sleeper's room, in the east wall of the Hungry Ox over the Cut.
fn own_window(view: Option<&View>) -> Perch {
    let [sill, out] = hungry_ox::upstairs_window(view);
    Perch {
        feet: sill + out * 0.16,
        looks: sill - out * 1.5 + Vec3::Y * 0.2,
    }
}

/// A flat thing that glows, as wide as this, looking along `out`.
fn lit_pane(sill: Vec3, out: Vec3) -> (Mesh, Transform) {
    let mesh = Rectangle::new(1.0, 1.35).mesh().build();
    let middle = sill + Vec3::Y * 0.69 + out * 0.03;
    (
        mesh,
        Transform::from_translation(middle).looking_to(-out, Vec3::Y),
    )
}

#[derive(SystemParam)]
struct Stand<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    map: Option<ResMut<'w, MapState>>,
    named: Query<
        'w,
        's,
        (
            Entity,
            &'static Name,
            &'static MeshMaterial3d<StandardMaterial>,
            &'static mut Visibility,
        ),
    >,
}

type Eyes<'a> = (
    Entity,
    &'a mut Transform,
    &'a mut Projection,
    &'a mut ArtStyle,
    &'a mut Tonemapping,
);

/// Puts the dream in place of the night.
#[allow(clippy::too_many_arguments)]
fn fall_asleep(
    mut dream: ResMut<Dream>,
    mut stand: Stand,
    camera: Single<Eyes, With<PlayerCamera>>,
    view: Option<Res<View>>,
    clock: Option<Res<WorldClockState>>,
    weather: Option<Res<SmoothedWeather>>,
    brought: Res<Brought>,
    fonts: Option<Res<CathedralFonts>>,
    air: Air,
) {
    if dream.night.is_some() {
        return;
    }
    // A raven has no hands for it.
    if let Some(map) = stand.map.as_mut().filter(|map| map.open) {
        map.open = false;
    }
    let church = air.church();
    let up = Vec3::Y * church;
    let window = own_window(view.as_deref());

    // The tower that stands there is put away, and the cracked one stands in its place.
    let mut stone = Handle::default();
    let mut timber = Handle::default();
    for (entity, name, material, mut shows) in &mut stand.named {
        let own = match name.as_str() {
            name if name.starts_with("Lanthorn north tower [") => &mut stone,
            name if name.starts_with("Lanthorn scaffold [") => &mut timber,
            _ => continue,
        };
        *own = material.0.clone();
        *shows = Visibility::Hidden;
        stand.commands.entity(entity).insert(PutAway);
    }
    let apart = north_tower::apart();
    let rest = |part: &north_tower::Part| (part.at, part.turn, part.half, part.wood);
    let mut parts: Vec<_> = apart.parts.iter().map(rest).collect();
    let nest = parts.len();
    parts.push((
        nest::NEST,
        Quat::IDENTITY,
        vec3(nest::WIDE, 0.2, nest::WIDE),
        true,
    ));
    let shores: Vec<_> = apart
        .shores
        .iter()
        .map(|shore| {
            (
                shore.perch,
                [&shore.pole, &shore.rope, &shore.wedge].map(rest),
            )
        })
        .collect();
    let tower = Tower::new(&parts, &shores);
    let sticks = stand.materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.085, 0.062, 0.042),
        perceptual_roughness: 0.95,
        ..default()
    });
    let hoard = Hoard::of(*brought, |at| air.under(at.extend(f32::MAX).xzy()));
    let in_it = (0..nest::KINDS).filter(|kind| brought.0.nest & (1 << kind) != 0);
    let out_there = hoard.things.iter().enumerate();
    let things: Vec<_> = in_it
        .map(|kind| (kind, None))
        .chain(out_there.map(|(n, thing)| (thing.kind, Some(n))))
        .map(|(kind, own)| {
            let (mesh, colour, light) = nest::shape(kind);
            let metal = stand.materials.add(StandardMaterial {
                base_color: colour,
                emissive: light.into(),
                perceptual_roughness: 0.3,
                ..default()
            });
            (mesh, metal, kind, own)
        })
        .collect();
    let mut put = |name: &'static str, mesh: Mesh, material: &Handle<StandardMaterial>, pose| {
        let shape = (
            Mesh3d(stand.meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
        );
        let named = (Name::new(name), Dreamt, pose);
        stand.commands.spawn((named, shape)).id()
    };
    let things = things
        .into_iter()
        .map(|(mesh, metal, kind, own)| {
            let pose = Transform::from_translation(up);
            (
                put("Dreamt thing that glimmers", mesh, &metal, pose),
                kind,
                own,
            )
        })
        .collect();
    // What stands to the end is one mesh, of stone and of wood.
    let mut still = [Some(apart.foot), None];
    let of_the_shores = (apart.shores.into_iter())
        .flat_map(|shore| [shore.pole, shore.rope, shore.wedge])
        .map(|part| (part.mesh, if part.wood { &timber } else { &stone }));
    let mut bodies = Vec::with_capacity(tower.bodies.len());
    for (n, part) in apart.parts.into_iter().enumerate() {
        let body = &tower.bodies[n];
        let pose = Transform::from_translation(body.at).with_rotation(body.turn);
        let material = if part.wood { &timber } else { &stone };
        bodies.push(if tower.stands(n) {
            let part_of_it = part.mesh.transformed_by(pose);
            match &mut still[usize::from(part.wood)] {
                Some(all) => all.merge(&part_of_it).expect("the parts are alike"),
                none => *none = Some(part_of_it),
            }
            None
        } else {
            let pose = pose.with_translation(body.at + up);
            Some(put("Dreamt part of the tower", part.mesh, material, pose))
        });
    }
    for (mesh, material) in [(nest::nest(), &sticks)].into_iter().chain(of_the_shores) {
        let body = &tower.bodies[bodies.len()];
        let pose = Transform::from_translation(body.at + up).with_rotation(body.turn);
        bodies.push(Some(put("Dreamt part of the tower", mesh, material, pose)));
    }
    let mut stays = None;
    for (mesh, material) in still.into_iter().zip([&stone, &timber]) {
        let Some(mesh) = mesh else { continue };
        let pose = Transform::from_translation(up);
        let whole = put("Dreamt tower", mesh, material, pose);
        stays = stays.or(Some(whole));
    }

    let [sill, out] = hungry_ox::upstairs_window(view.as_deref());
    let (pane, pose) = lit_pane(sill, out);
    let glow = stand.materials.add(StandardMaterial {
        base_color: Color::linear_rgb(9.0, 5.2, 1.7),
        unlit: true,
        ..default()
    });
    put("Dreamt window", pane, &glow, pose);
    if let Some(stone) = stays {
        stand.commands.entity(stone).insert(Stays);
    }

    let seat = |n: usize| tower.on_the_scaffold(ROOST + Vec3::X * SEATS[n]) + up;
    let mut others = (0..SEATS.len()).filter(|&n| n != OWN_SEAT);
    let seats = [(); BIRDS].map(|()| seat(others.next().expect("a seat for each raven")));
    let flock = Flock::new(seats, air::ROSE + up, church, |at| air.ground(at));
    let raven = Raven::on(seat(OWN_SEAT), PI, -0.2);

    let (camera, mut pose, mut lens, mut style, mut tone) = camera.into_inner();
    let mut sees = 0.0;
    if let Projection::Perspective(lens) = lens.as_mut() {
        sees = lens.fov;
        lens.fov = SEES.to_radians();
    }
    let saved = Saved {
        camera: *pose,
        style: *style,
        tone: *tone,
        sees,
        weather: weather.as_deref().copied(),
    };
    *style = ArtStyle::Dream;
    *tone = ArtStyle::Dream.tonemapping();
    pose.set_changed();

    // Everything on the screen belongs to somebody who is awake. So it goes to a camera that
    // draws nothing, and only the cover is laid on the picture.
    let camera_of_the_awake = Camera {
        is_active: false,
        order: -1,
        ..default()
    };
    stand.commands.spawn((
        Name::new("What nobody sees in a dream"),
        Dreamt,
        Camera2d,
        camera_of_the_awake,
        IsDefaultUiCamera,
    ));
    stand.commands.spawn((
        Name::new("The dark of the dream"),
        Cover {
            white: 0.0,
            left: 1.0,
        },
        UiTargetCamera(camera),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(90),
        Pickable::IGNORE,
        BackgroundColor(Color::BLACK),
    ));

    if let Some(fonts) = fonts.filter(|_| brought.0.had == 0) {
        stand.commands.spawn((
            Name::new("What a raven's keys are"),
            Dreamt,
            Told,
            UiTargetCamera(camera),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: percent(7),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(91),
            Pickable::IGNORE,
            children![(
                Text::new(TOLD),
                TextFont {
                    font: fonts.body(),
                    font_size: FontSize::Vw(1.7),
                    ..default()
                },
                TextColor(Color::NONE),
                TextShadow {
                    offset: Vec2::splat(1.5),
                    color: Color::NONE,
                },
                Pickable::IGNORE,
            )],
        ));
    }

    let base = clock.as_deref().copied().unwrap_or_default();
    stand.commands.insert_resource(DreamHour(hour(&base, 0.0)));
    stand.commands.insert_resource(DreamtRavens::default());
    stand.commands.insert_resource(Shell::default());
    dream.night = Some(Box::new(Night {
        stage: Stage::Dark(0.0),
        time: 0.0,
        raven,
        flock,
        tower,
        bodies,
        nest,
        hoard,
        things,
        church,
        window,
        pulls: None,
        pecked: None,
        alights: false,
        leans: 0.0,
        pilot: None,
        base,
        saved,
        beat: 0,
    }));
    info!("[dream] somebody falls asleep, and is a raven");
}

/// The clock of the sky, so many seconds into the dream.
fn hour(base: &WorldClockState, seconds: f32) -> WorldClockState {
    const DAY_S: f64 = 3600.0;
    let from = (FROM_HOUR / 24.0 - Office::Kindling.start_fraction()) * DAY_S;
    let gone = f64::from(seconds / LASTS_S) * HOURS / 24.0 * DAY_S;
    let clock = WorldClock::new(DAY_S, Office::Kindling, base.day, 0.05);
    let now = clock.at(from + gone);
    WorldClockState {
        present: true,
        fraction: now.fraction,
        office: now.office,
        brightness: clock.brightness(from + gone),
        scale: 1.0,
        seconds_per_day: DAY_S,
        ..*base
    }
}

/// The air over the town in the dream: clear above the fog, with a few clouds and a breeze.
fn fair(weather: &mut SmoothedWeather) {
    weather.cloud_cover = 0.22;
    weather.precipitation = 0.0;
    weather.wind = vec2(1.6, 0.7);
    weather.gust = 0.1;
    weather.fog = 0.0;
    weather.visibility_m = 2_000.0;
    weather.surface_wetness = 0.1;
    weather.standing_water = 0.0;
    weather.thunder = 0.0;
}

#[derive(SystemParam)]
struct Around<'w, 's> {
    air: Air<'w>,
    meshes: Res<'w, Assets<Mesh>>,
    smoke: Query<'w, 's, &'static ChimneySmoke>,
    weather: Option<ResMut<'w, SmoothedWeather>>,
    hour: Option<ResMut<'w, DreamHour>>,
    look: Option<ResMut<'w, DreamAir>>,
}

fn dream(
    time: Res<Time>,
    hands: Res<Hands>,
    mut dream: ResMut<Dream>,
    mut around: Around,
    mut pokes: MessageReader<DreamPoke>,
    mut sounds: Sounds,
    mut draughts: Local<Vec<(Vec3, f32)>>,
) {
    let Some(night) = dream.night.as_deref_mut() else {
        return;
    };
    // No step is so long that a stone or a bird goes through a wall in it.
    let dt = time.delta_secs().min(0.1);
    if let Stage::Dark(gone) = night.stage
        && gone == 0.0
    {
        let heat = hour(&night.base, LASTS_S * 0.5).fraction;
        draughts.clear();
        for smoke in &around.smoke {
            draughts.extend(smoke.rising(heat));
        }
        sounds.begin(night.raven.at);
    }
    for poke in pokes.read() {
        match *poke {
            DreamPoke::Put { at, yaw, pitch } => {
                let [yaw, pitch] = [yaw, pitch].map(f32::to_radians);
                night.raven = Raven::aloft(at, yaw, pitch);
                night.pilot = None;
            }
            DreamPoke::Fly(goal) => night.pilot = Some(goal),
        }
    }
    if hands.keys.just_pressed(KeyCode::Escape) && !matches!(night.stage, Stage::Ends(..)) {
        night.stage = Stage::Ends(Woke::Called, 0.0);
    }
    let steps = (dt / 0.02).ceil().max(1.0);
    let mut wish = Wish {
        turn: -hands.moved * MOUSE_SENSITIVITY / steps,
        beat: hands.keys.any_pressed([KeyCode::KeyW, KeyCode::Space]),
        brake: hands.keys.pressed(KeyCode::KeyS),
    };
    let mut pulls = hands.mouse.pressed(MouseButton::Left);
    for _ in 0..steps as u32 {
        let dt = dt / steps;
        if let Some(goal) = night.pilot {
            (wish, pulls) = night.by_itself(goal, dt);
        }
        night.step(dt, wish, pulls, &around.air, &draughts, &mut sounds);
        let on = night.raven.feet() - Vec3::Y * (night.church + 0.07);
        if std::mem::take(&mut night.alights) && !night.tower.is_solid(on) {
            around.air.stand(&mut night.raven, &around.meshes);
        }
    }

    if let Some(weather) = &mut around.weather {
        fair(weather);
    }
    if let Some(of_the_sky) = &mut around.hour {
        of_the_sky.0 = hour(&night.base, night.time);
    }
    if let Some(look) = &mut around.look {
        let window = night.window.feet + Vec3::Y * 0.8;
        look.tell(night.time, night.time / LASTS_S, window);
        let dust = night.tower.dust();
        let up = Vec3::Y * night.church;
        look.raise_dust(dust.map(|(at, since)| (at + up, since)));
        if let Some((at, since)) = night.tower.grit() {
            look.let_grit_fall(at + up, since);
        }
        for (n, thing) in night.hoard.things.iter().enumerate() {
            let (strong, hue) = nest::glint(thing.kind, night.time);
            let lies = f32::from(thing.place == Place::Lies);
            let at = thing.at + Vec3::Y * 0.15;
            // It calls from across the town, and close by one sees what it is.
            let far = (night.raven.at.distance(at) / 14.0).min(1.0).powf(1.5);
            look.glow(n + 1, at, strong * lies * far, hue);
        }
    }
    sounds.wind(&night.raven, night.stage);
}

/// How fast the smoke lifts a bird at this place.
fn draught(draughts: &[(Vec3, f32)], at: Vec3) -> f32 {
    let lift = |&(top, heat): &(Vec3, f32)| {
        let up = at.y - top.y;
        if !(-1.0..34.0).contains(&up) {
            return 0.0;
        }
        // It drifts with the breeze and grows wider on its way.
        let middle = top.xz() + vec2(1.6, 0.7) * up * 0.28;
        let wide = 2.2 + up * 0.26;
        let out = at.xz().distance(middle) / wide;
        7.5 * heat * (1.0 - out * out).max(0.0) * (1.0 - up / 36.0)
    };
    draughts.iter().map(lift).fold(0.0, f32::max)
}

impl Night {
    fn step(
        &mut self,
        dt: f32,
        wish: Wish,
        pulls: bool,
        air: &Air,
        draughts: &[(Vec3, f32)],
        sounds: &mut Sounds,
    ) {
        match &mut self.stage {
            Stage::Dark(gone) => {
                *gone += dt;
                if !air.is_laid() {
                    *gone = gone.min(DARK_S - dt);
                }
                if *gone >= DARK_S + OPENS_S {
                    self.stage = Stage::Aloft;
                }
                if let Stage::Dark(gone) = self.stage
                    && gone < DARK_S
                {
                    return;
                }
            }
            Stage::Ends(_, gone) => *gone += dt,
            Stage::Aloft | Stage::Falls(..) => {}
        }
        self.time += dt;
        let up = Vec3::Y * self.church;
        let eyes = self.raven.at;
        self.flock.step(
            dt,
            eyes,
            |at| air.under(at),
            |heard| sounds.of_the_flock(heard),
        );
        let under = |at: Vec2| air.under(at.extend(f32::MAX).xzy()) - up.y;
        self.tower
            .step(dt, under, |heard| sounds.of_the_tower(heard, up));

        match self.stage {
            Stage::Dark(_) | Stage::Aloft => {
                self.fly(dt, wish, pulls, air, draughts, sounds);
                if self.time >= LASTS_S && self.stage == Stage::Aloft {
                    sounds.play(Sound::Bell, self.raven.at + vec3(0.0, 20.0, 0.0));
                    self.stage = Stage::Ends(Woke::Morning, 0.0);
                }
            }
            Stage::Falls(..) => self.fall(dt, air, sounds),
            Stage::Ends(Woke::Morning | Woke::Called, _) => {
                self.fly(dt, wish, false, air, draughts, sounds);
            }
            Stage::Ends(..) => {}
        }
    }

    fn fly(
        &mut self,
        dt: f32,
        wish: Wish,
        pulls: bool,
        air: &Air,
        draughts: &[(Vec3, f32)],
        sounds: &mut Sounds,
    ) {
        let up = Vec3::Y * self.church;
        if wish.brake
            && !self.raven.sits
            && !self.raven.is_landing()
            && let Some(perch) = self.nearest_perch(air)
        {
            self.raven.alight(perch);
        }
        let (sat, fell) = (self.raven.sits, self.raven.falls);
        let from = self.raven.at;
        let sky = air.with(&self.tower, |at| draught(draughts, at));
        let met = self.raven.step(wish, &sky, dt);
        let feet = self.raven.feet();
        let on_the_ground = feet.y - air.under(feet + Vec3::Y * 0.1) < 0.07;
        let held = !self.raven.sits || on_the_ground || sky.is_solid(feet - Vec3::Y * 0.07);
        let at = self.raven.at;
        if sat && !self.raven.sits {
            sounds.play(Sound::Leaves, at);
        }
        if !self.raven.sits {
            let beat = (self.raven.stroke * 2.0) as u32;
            if beat != self.beat && beat == 0 && self.raven.effort > 0.35 {
                sounds.play(Sound::Wing, at);
            }
            self.beat = beat;
        }
        if self.raven.falls && !fell {
            sounds.play(Sound::Leaves, at);
        }
        match met {
            Met::Perch => {
                self.alights = true;
                sounds.play(Sound::Claws, at);
            }
            Met::Wall(hard) if hard > 5.0 => sounds.play(Sound::Bump, at),
            _ => {}
        }
        let at_the_window = self.raven.feet().distance(self.window.feet) < 0.3;
        let is_over = matches!(self.stage, Stage::Ends(..));
        if self.raven.sits && at_the_window && !is_over {
            self.stage = Stage::Ends(Woke::Window, 0.0);
            return;
        }
        if !held && !at_the_window {
            self.raven.drop_off();
        }
        // After the bell nothing kills it.
        if !is_over && into_the_rose(from, at, up.y) {
            sounds.play(Sound::Glass, at);
            let way = self.raven.velocity();
            self.die(out_of_the_rose(at - up, way));
            return;
        }
        if !is_over && self.tower.strikes(at - up) {
            sounds.play(Sound::Bump, at);
            let way = self.raven.velocity();
            self.die(way * 0.35 - Vec3::Y * 2.0);
            return;
        }

        let look = self.raven.looks() * Vec3::NEG_Z;
        let sits = self.raven.sits;
        let full = self.hoard.carries().is_some();
        let by_the_nest = |nest: &Perch| sits && self.raven.feet().distance(nest.feet) < 1.2;
        let before = self.pulls.map_or(0.0, |(_, before)| before);
        let now = before + dt;
        // However short the button was pressed, the head goes down and up again.
        let pulls = !full && (pulls || before > 0.0 && before < PECK_S);
        let strikes = before == 0.0 || (now * PULLS_HZ).fract() < (before * PULLS_HZ).fract();
        let tug = if full && let Some(nest) = self.nest().filter(by_the_nest) {
            let heard = |heard| sounds.of_the_nest(heard);
            self.hoard.lay(nest.looks, dt, heard).map(|tug| tug.at)
        } else if pulls {
            let heard = |heard| sounds.of_the_nest(heard);
            let tug = self.hoard.take(at, look, sits, dt, heard);
            tug.map(|tug| tug.at)
        } else {
            None
        };
        if tug.is_none() && pulls && strikes {
            self.pecked = self.tower.peck(at - up, look).map(|at| at + up);
        }
        let met = tug.or(self.pecked.filter(|_| pulls));
        self.raven.load = if self.hoard.carries().is_some() {
            nest::LOAD
        } else {
            0.0
        };
        if strikes && let Some(at) = met {
            sounds.play(Sound::Tug, at);
        }
        let goal = met.or(pulls.then_some(at + look * 0.6));
        self.leans += (f32::from(goal.is_some()) - self.leans) * (dt / 0.13).min(1.0);
        self.pulls = goal.map(|goal| (goal, now));
    }

    /// Where a bird stands by its nest, if that is there still, and the middle of it.
    fn nest(&self) -> Option<Perch> {
        let up = Vec3::Y * self.church;
        let feet = ROOST.with_x(nest::NEST.x);
        (!self.tower.has_fallen()).then(|| Perch {
            feet: self.tower.on_the_scaffold(feet) + up,
            looks: self.tower.bodies[self.nest].at + up,
        })
    }

    fn nearest_perch(&self, air: &Air) -> Option<Perch> {
        let up = Vec3::Y * self.church;
        let shores = self.tower.perches().map(|(feet, looks)| Perch {
            feet: feet + up,
            looks: looks + up,
        });
        let at = self.raven.at;
        let along = (at.x - ROOST.x).clamp(-8.9, 8.9);
        let feet = self.tower.on_the_scaffold(ROOST + Vec3::X * along) + up;
        let rail = (!self.tower.has_fallen()).then_some(Perch {
            feet,
            looks: feet + vec3(0.0, -1.5, 9.0),
        });
        let going = self.raven.velocity().normalize_or_zero();
        // With something in its bill it wants to the nest and to nowhere else on the rail.
        let full = self.hoard.carries().is_some();
        let rail = if full { self.nest() } else { rail };
        let under = |at: Vec2| air.under(at.extend(f32::MAX).xzy());
        let shores = shores.filter(|_| !full);
        let things = self.hoard.perches(at, under);
        let all = shores.chain(rail).chain(things).chain([self.window]);
        all.map(|perch| (perch.feet.distance(at), perch))
            .filter(|(far, perch)| {
                *far < PERCH_M && (perch.feet - at).normalize_or_zero().dot(going) > -0.3
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, perch)| perch)
    }

    fn die(&mut self, way: Vec3) {
        info!("[dream] the raven is struck dead at {:.1}", self.raven.at);
        self.pulls = None;
        self.stage = Stage::Falls(way, 0.0);
    }

    /// Limp, and with the eyes on the ground that comes.
    fn fall(&mut self, dt: f32, air: &Air, sounds: &mut Sounds) {
        let Stage::Falls(way, gone) = &mut self.stage else {
            return;
        };
        *gone += dt;
        way.y -= flock::FALLS * dt;
        let raven = &mut self.raven;
        raven.at += *way * dt;
        // First the head is thrown back by the blow, and then it sinks.
        let sinks = ((*gone - 0.12) / 0.75).clamp(0.0, 1.0);
        let share = 1.0 - (-dt * 5.0 * sinks).exp();
        raven.pitch += (LIMP - raven.pitch) * share;
        raven.yaw += 0.55 * dt * sinks;
        raven.roll += (0.5 * (*gone * 1.1).sin() - raven.roll) * share;
        raven.effort = 0.0;
        raven.spread += (0.55 - raven.spread) * (dt / 0.25).min(1.0);
        if raven.at.y <= air.under(raven.at) + 0.24 {
            sounds.play(Sound::Ground, raven.at);
            self.stage = Stage::Ends(Woke::Fell, 0.0);
        }
    }

    /// As somebody would fly who knows the way.
    fn by_itself(&self, goal: Goal, dt: f32) -> (Wish, bool) {
        let bird = &self.raven;
        let up = Vec3::Y * self.church;
        let idle = Wish::default();
        let to = |at: Vec3| flock::after(bird, at, dt);
        // Round the cathedral, over the roofs, and down from before the perch.
        let land = |perch: Vec3, out: Vec3| {
            let way = air::round_the_church(bird.at.xz(), perch.xz());
            if way != perch.xz() {
                return to(way.extend(self.church + 46.0).xzy());
            }
            if bird.at.distance(perch) < PERCH_M - 1.0 {
                Wish {
                    brake: true,
                    ..to(perch)
                }
            } else if out == Vec3::Z {
                // In from the square, to the tower.
                let away = (bird.at - perch).dot(out);
                let share = if away > 4.0 { 0.35 } else { 2.0 };
                to(perch + out * (bird.at.distance(perch) * share) + Vec3::Y * 1.2)
            } else {
                // Over the roofs, and straight down between the houses.
                let before = perch + out * 3.0;
                let above = bird.at.xz().distance(before.xz()) < 9.0;
                to(before + Vec3::Y * if above { 0.0 } else { 34.0 })
            }
        };
        let turned = |looks: Vec3| Wish {
            turn: to(looks).turn,
            ..idle
        };
        let wish = match goal {
            Goal::To(at) => to(at),
            Goal::Window => {
                let out = (self.window.feet - self.window.looks).with_y(0.0);
                land(self.window.feet, out.normalize_or_zero())
            }
            Goal::Nest => match (self.hoard.carries(), self.nest()) {
                (Some(_), Some(nest)) if bird.sits && bird.feet().distance(nest.feet) < 1.2 => {
                    turned(nest.looks)
                }
                (Some(_), Some(nest)) => land(nest.feet, Vec3::Z),
                _ => match self.hoard.perches(bird.at, |_| f32::MAX).next() {
                    Some(perch) if bird.sits && bird.at.distance(perch.looks) < 0.9 => {
                        return (turned(perch.looks), true);
                    }
                    Some(perch) => land(perch.looks, Vec3::ZERO),
                    None => idle,
                },
            },
            Goal::Shores => match self.tower.perches().next() {
                Some((perch, looks)) if bird.sits && bird.feet().distance(perch + up) < 0.2 => {
                    return (turned(looks + up), true);
                }
                Some((perch, _)) => land(perch + up, Vec3::Z),
                // Off over the square, and back with the eyes on it.
                None => {
                    let out = vec3(-4.0, self.church + 40.0, 190.0);
                    let tower = ROOST + up;
                    let far = bird.at.distance(tower);
                    let goes = bird.velocity().z > 0.0;
                    to(if far < 42.0 || (goes && far < 84.0) {
                        out
                    } else {
                        tower
                    })
                }
            },
            Goal::Flock if bird.sits && self.flock.has_left() < 45.0 => idle,
            Goal::Flock => {
                let over = self.flock.is_over();
                let behind = (self.flock.tail() - 12.0).max(8.0);
                to(if over {
                    air::ROSE + up
                } else {
                    self.flock.along(behind).0
                })
            }
        };
        // It turns round before it takes off, and not into what stands behind it.
        let turned = !bird.sits || wish.turn.x.abs() < 0.3 * (dt * 4.0).min(1.0);
        let beat = wish.beat && turned;
        (Wish { beat, ..wish }, false)
    }

    /// Where the eyes are, with all that the head does besides.
    fn eyes(&self) -> Transform {
        let bird = &self.raven;
        let mut at = bird.at;
        let mut looks = bird.looks();
        if let Some((goal, seconds)) = self.pulls {
            let jerk = (seconds * PULLS_HZ).fract();
            let back = (1.0 - jerk).powi(3) * 0.5 + 0.5;
            at += ((goal - at) * 0.44).clamp_length_max(0.45) * self.leans * back;
            let wag = (seconds * 31.0).sin() * 0.022 * (1.0 - jerk);
            looks *= Quat::from_euler(EulerRot::YXZ, wag, -0.04 * back, wag * 1.6);
        } else if !bird.sits && matches!(self.stage, Stage::Aloft | Stage::Dark(_)) {
            // The body rises on each stroke of the wings.
            at.y += (bird.stroke * TAU).sin() * 0.035 * bird.effort;
            // And shakes when the wings are about to lose the air.
            let shakes = bird.shudders * bird.shudders;
            let [one, two] = [41.0, 53.0].map(|pace| (self.time * pace).sin() * shakes);
            at.y += one * 0.010;
            looks *= Quat::from_euler(EulerRot::YXZ, two * 0.004, one * 0.007, two * 0.014);
        }
        Transform::from_translation(at).with_rotation(looks)
    }
}

/// Pulls in a second, and how long the shortest peck is.
const PULLS_HZ: f32 = 1.9;
const PECK_S: f32 = 0.30;

/// A bird that has flown into the glass falls away from it, and clears the stone below it.
/// `at` is over the floor of the cathedral.
fn out_of_the_rose(at: Vec3, way: Vec3) -> Vec3 {
    let aside = at.x - air::ROSE.x;
    let hole = (air::ROSE_M * air::ROSE_M - aside * aside).max(0.0).sqrt();
    let drop = (at.y - (air::ROSE.y - hole)).max(0.4);
    let seconds = (0.5 + (0.25 + 2.0 * flock::FALLS * drop).sqrt()) / flock::FALLS;
    let clear = (3.1 / seconds).clamp(2.0, 4.6);
    vec3((way.x * 0.12).clamp(-1.0, 1.0), 0.5, clear)
}

fn draw_the_tower(mut dream: ResMut<Dream>, mut poses: Query<&mut Transform, With<Dreamt>>) {
    let Some(night) = dream.night.as_deref_mut() else {
        return;
    };
    let up = Vec3::Y * night.church;
    for (body, entity) in night.tower.bodies.iter_mut().zip(&night.bodies) {
        if std::mem::take(&mut body.moved)
            && let Some(entity) = *entity
            && let Ok(mut pose) = poses.get_mut(entity)
        {
            pose.translation = body.at + up;
            pose.rotation = body.turn;
        }
    }
}

/// What glimmers, where it lies, in the bill or in the nest.
fn draw_the_things(dream: Res<Dream>, mut poses: Query<&mut Transform, With<Dreamt>>) {
    let Some(night) = dream.night.as_deref() else {
        return;
    };
    let nest = &night.tower.bodies[night.nest];
    let nest =
        Transform::from_translation(nest.at + Vec3::Y * night.church).with_rotation(nest.turn);
    let eyes = night.eyes();
    let eyes = eyes.with_rotation(eyes.rotation * Quat::from_rotation_y(FRAC_PI_2));
    for &(entity, kind, own) in &night.things {
        let Ok(mut pose) = poses.get_mut(entity) else {
            continue;
        };
        let thing = own.map(|own| &night.hoard.things[own]);
        pose.set_if_neq(match thing {
            Some(thing) if thing.place == Place::Lies => {
                Transform::from_translation(thing.at + Vec3::Y * 0.012)
                    .with_rotation(Quat::from_rotation_y(kind as f32 * 1.3))
            }
            Some(thing) if thing.place == Place::Bill => {
                // Across the bill, where it has hold of it.
                in_own_bill(eyes, night.leans)
                    * Transform::from_rotation(Quat::from_rotation_y(1.2))
            }
            _ => nest * nest::in_the_nest(kind),
        });
    }
}

fn draw_the_birds(dream: Res<Dream>, birds: Option<ResMut<DreamtRavens>>) {
    let (Some(night), Some(mut birds)) = (dream.night.as_deref(), birds) else {
        return;
    };
    birds.others.clear();
    for (n, &bird) in night.flock.birds.iter().enumerate() {
        let phase = night.time + n as f32 * 1.37;
        birds.others.push(match bird {
            Bird::Sits => Pose {
                feet: night.flock.seat(n),
                facing: vec2((n as f32 * 1.9).sin() * 0.7, 1.0).normalize(),
                look: (phase * 1.53).sin() * 0.56,
                ..default()
            },
            Bird::Flies(at, moves) => {
                let climbs = moves.y.atan2(moves.xz().length());
                let glides = ((phase * 0.9).sin() - 0.45) * 6.0;
                let rows = 1.0 - glides.clamp(0.0, 1.0) * ((0.14 - climbs) * 12.0).clamp(0.0, 1.0);
                let (sin, cos) = (phase * TAU * 2.9).sin_cos();
                Pose {
                    feet: at - Vec3::Y * 0.2,
                    facing: moves.xz().normalize_or(Vec2::Y),
                    pitch: climbs.clamp(-0.9, 0.6),
                    spread: 1.0,
                    roll: banked(night.flock.turns(n)),
                    beat: 0.12 + 0.76 * sin * rows,
                    drive: 0.12 * (1.0 - rows) - cos * rows,
                    ..default()
                }
            }
            Bird::Falls(at, _, turned) => Pose {
                feet: at - Vec3::Y * 0.2,
                facing: vec2(0.2, 1.0).normalize(),
                spread: 0.5,
                beat: -0.1,
                limp: 1.0,
                tumble: Quat::from_euler(
                    EulerRot::ZXY,
                    turned * (2.2 + n as f32 * 0.3),
                    turned * 1.3,
                    0.0,
                ),
                ..default()
            },
            Bird::Lies(at) => Pose {
                // On its back, with a wing out.
                feet: at - Vec3::Y * 0.1,
                facing: Vec2::from_angle(n as f32 * 2.2),
                spread: 0.5,
                beat: -0.1,
                limp: 1.0,
                tumble: Quat::from_rotation_x(PI - 0.25),
                ..default()
            },
        });
    }
    let eyes = night.eyes();
    let bird = &night.raven;
    let dead = matches!(night.stage, Stage::Falls(..));
    let (sin, cos) = (bird.stroke * TAU).sin_cos();
    // Wings that the air lets go of flap like cloth.
    let flaps = bird.shudders * (night.time * 47.0).sin();
    birds.own = Some((
        eyes.with_rotation(eyes.rotation * Quat::from_rotation_y(FRAC_PI_2)),
        OwnBody {
            spread: bird.spread * (1.0 - 0.10 * bird.shudders),
            beat: if dead {
                0.75
            } else {
                0.1 + sin * (0.12 + 0.75 * bird.effort) + 0.10 * flaps
            },
            drive: if dead {
                -0.7
            } else {
                0.12 * (1.0 - bird.effort) - cos * bird.effort - 0.35 * bird.shudders
            },
            peck: night.leans,
        },
    ));
}

/// The eyes of the player are the raven's, while the body lies in its bed.
fn see(
    dream: Res<Dream>,
    player: Single<&Transform, (With<PlayerController>, Without<PlayerCamera>)>,
    mut camera: Single<&mut Transform, With<PlayerCamera>>,
) {
    let Some(night) = dream.night.as_deref() else {
        return;
    };
    let own = player.compute_affine().inverse() * night.eyes().compute_affine();
    **camera = Transform::from_matrix(own.into());
}

/// Puts back what the dream took, once it is over.
#[allow(clippy::too_many_arguments)]
fn wake(
    mut commands: Commands,
    mut dream: ResMut<Dream>,
    camera: Single<Eyes, With<PlayerCamera>>,
    dreamt: Query<Entity, With<Dreamt>>,
    mut hidden: Query<(Entity, &mut Visibility), With<PutAway>>,
    mut weather: Option<ResMut<SmoothedWeather>>,
    mut brought: ResMut<Brought>,
    mut woke: MessageWriter<Woke>,
) {
    let Some(night) = dream.night.as_deref() else {
        return;
    };
    let Stage::Ends(why, gone) = night.stage else {
        return;
    };
    let lasts = match why {
        Woke::Morning => BELL_S,
        Woke::Window => SILL_S,
        Woke::Fell => GROUND_S,
        Woke::Called => CALLED_S,
    };
    if gone < lasts {
        return;
    }
    let (_, mut pose, mut lens, mut style, mut tone) = camera.into_inner();
    *pose = night.saved.camera;
    *style = night.saved.style;
    *tone = night.saved.tone;
    if let Projection::Perspective(lens) = lens.as_mut() {
        lens.fov = night.saved.sees;
    }
    if let (Some(now), Some(before)) = (&mut weather, night.saved.weather) {
        **now = before;
    }
    for entity in &dreamt {
        commands.entity(entity).despawn();
    }
    for (entity, mut shows) in &mut hidden {
        *shows = Visibility::Inherited;
        commands.entity(entity).remove::<PutAway>();
    }
    commands.remove_resource::<DreamHour>();
    commands.remove_resource::<DreamtRavens>();
    commands.remove_resource::<Shell>();
    brought.woke(night.hoard.kinds());
    let things = night.hoard.kinds().count_ones();
    info!(
        "[dream] awake after {:.0} s: {why:?}, {things} things in the nest",
        night.time
    );
    woke.write(why);
    dream.night = None;
}

/// The words come in the dark, and go when the raven has taken off.
fn tell(
    time: Res<Time>,
    dream: Res<Dream>,
    told: Query<&Children, With<Told>>,
    mut words: Query<(&mut TextColor, &mut TextShadow)>,
    mut shows: Local<f32>,
) {
    let Some(night) = dream.night.as_deref() else {
        *shows = 0.0;
        return;
    };
    let stays = match night.stage {
        Stage::Dark(gone) => gone > 0.7,
        Stage::Aloft => night.raven.sits && night.time < TOLD_S && *shows > 0.0,
        _ => false,
    };
    let goes = time.delta_secs() / if stays { 0.9 } else { 2.2 };
    *shows = (*shows + if stays { goes } else { -goes }).clamp(0.0, 1.0);
    for children in &told {
        for &child in children {
            if let Ok((mut colour, mut shadow)) = words.get_mut(child) {
                colour.0 = Color::srgba(0.95, 0.90, 0.78, *shows);
                shadow.color = Color::srgba(0.02, 0.02, 0.05, 0.8 * *shows);
            }
        }
    }
}

/// The dark before the dream and after it, and the white of the morning.
fn cover(
    mut commands: Commands,
    time: Res<Time>,
    dream: Res<Dream>,
    mut covers: Query<(Entity, &mut Cover, &mut BackgroundColor)>,
) {
    for (entity, mut cover, mut shows) in &mut covers {
        let mut covered = cover.left;
        if dream.night.is_some() {
            [covered, cover.white] = dream.cover();
        } else {
            cover.left -= time.delta_secs() / WAKES_S;
            if cover.left <= 0.0 {
                commands.entity(entity).despawn();
                continue;
            }
        }
        let white = cover.white;
        let [r, g, b] = [0.95, 0.90, 0.80].map(|light: f32| light * white);
        shows.set_if_neq(BackgroundColor(Color::srgba(r, g, b, covered)));
    }
}
