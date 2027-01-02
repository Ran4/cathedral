//! The pot of the player: in the hand, at the mouth and on the table.
//!
//! The engine says what is in it, before which seat it stands, and how often its owner has drunk
//! ([`drinks::View`]). Here the right hand takes it, lifts it to somebody, tips it, and puts it down.
//! The hand and the pot are drawn before the eye as the lantern and the map are, and use their hand.
//!
//! The pots of the others are made here too ([`Ware`]), and [`ON_THE_TABLE`] says where each stands.
//! Who drinks from them, and who brings them, is drawn with the people (`smart_actors/body/drinking.rs`).

use bevy::{light::NotShadowCaster, prelude::*};
use cathedral_sim::evening::{
    drinks::Drink,
    seats::{self, Number},
};

use super::PlayerEvening;
use crate::{
    city::hungry_ox::{
        self,
        all_round::{AllRound, Part},
    },
    controller::{PlayerCamera, PlayerController},
    dream,
    ground::Land,
    lantern,
    map::{MapState, rig as hands},
};

mod places;
mod pose;
mod pull;
mod shape;
#[cfg(test)]
mod tests;

use places::ON_THE_TABLE;
use pose::{posed, smooth};
pub(crate) use pull::Pull;
pub(crate) use shape::{GRIP, HIGH, MOUTH_M, Ware, tipped};

pub(crate) fn build(app: &mut App) {
    app.add_systems(
        PostStartup,
        make.run_if(resource_exists::<Assets<Mesh>>),
    )
    .add_systems(
        PostUpdate,
        (show, light_it)
            .chain()
            .before(TransformSystems::Propagate)
            .run_if(resource_exists::<Mine>),
    );
}

/// The foot of the pot of whoever has a table before that seat, as the city lies on the map, and the turn
/// that has its handle at their right hand.
pub(crate) fn on_the_table(number: Number) -> Option<Transform> {
    let (_, foot) = ON_THE_TABLE.iter().find(|(seat, _)| *seat == number)?;
    let yaw = seats::seat(number).yaw() as f32;
    Some(Transform::from_translation(Vec3::from(*foot)).with_rotation(Quat::from_rotation_y(yaw - ASIDE)))
}

/// The handle comes so much nearer to whoever sits there than straight out to their right.
const ASIDE: f32 = 0.55;

// -------------------------------------------------------------------------------- what is drawn

/// What the player has before them: the pot and what is in it, the hand and the sleeve.
#[derive(Resource)]
struct Mine {
    pot: Entity,
    drink: Entity,
    hand: Entity,
    sleeve: Entity,
    /// What each of them is made of, and what colour its picture is taken times, for the light that comes
    /// from every side.
    stuff: [(Handle<StandardMaterial>, Vec3); 4],
    liquid: Handle<StandardMaterial>,
    shades: Vec<Handle<Image>>,
}

fn make(
    mut commands: Commands,
    camera: Option<Single<Entity, With<PlayerCamera>>>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let ware = Ware::new(&mut meshes, &mut materials, &mut images);
    if let Some(camera) = camera {
        let skin = hands::skin_material(assets.load("textures/npc/skin.ktx2"));
        // The coat that the map and the lantern are held in.
        let cloth = hands::cloth_material(Color::srgb(0.30, 0.22, 0.15));
        let glaze = materials.get(&ware.glaze).cloned().unwrap_or_default();
        let stuff = [glaze, shape::liquid(), skin, cloth].map(|mut stuff| {
            // What glows back at the fire has its own picture, or that light would lie on it like a mist.
            stuff.emissive_texture = stuff.base_color_texture.clone();
            let colour = stuff.base_color.to_linear().to_vec3();
            (materials.add(stuff), colour)
        });
        let forms = [
            ("The player's pot", ware.pot.clone()),
            ("What is in the player's pot", ware.drinks[0].clone()),
            ("The hand with the pot", meshes.add(hands::mirrored(lantern::rig::hand_mesh()))),
            ("The sleeve of that hand", meshes.add(hands::sleeve_mesh(false))),
        ];
        let mut made = forms.into_iter().zip(&stuff).map(|((name, mesh), (material, _))| {
            commands
                .spawn((
                    Name::new(name),
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    Transform::default(),
                    NotShadowCaster,
                    Visibility::Hidden,
                    ChildOf(*camera),
                ))
                .id()
        });
        let [pot, drink, hand, sleeve] = std::array::from_fn(|_| made.next().expect("four of them"));
        drop(made);
        let liquid = stuff[1].0.clone();
        let shades = SKY_LEFT.map(|left| images.add(shape::grey(left))).to_vec();
        commands.insert_resource(Mine { pot, drink, hand, sleeve, stuff, liquid, shades });
    }
    commands.insert_resource(ware);
}

/// Where the pot is that the player drinks from, and what the hand does with it.
#[derive(Default)]
struct Kept {
    pull: Pull,
    /// How much it is in the hand and not on the table.
    held: f32,
    /// Where it stands, or stood last.
    stands: Option<Transform>,
    /// What is in it, for as long as it takes to put an empty hand away.
    drink: Drink,
    /// How much of the hand with it is in sight. It is not while the map is in both.
    shown: f32,
    /// How far the player has walked with it.
    walked: f32,
    last: Vec3,
}

/// From the table into the hand of who gets up, and back.
const TAKE_S: f32 = 0.6;
const SHOW_S: f32 = 0.45;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    time: Res<Time<Virtual>>,
    evening: Res<PlayerEvening>,
    map: Option<Res<MapState>>,
    dream: Option<Res<dream::Dream>>,
    (land, ware, mine): (Land, Res<Ware>, Res<Mine>),
    player: Single<(&Transform, &PlayerController), Without<PlayerCamera>>,
    camera: Single<&Transform, (With<PlayerCamera>, Without<PlayerController>)>,
    mut parts: Query<(&mut Transform, &mut Visibility, &mut Mesh3d), (Without<PlayerCamera>, Without<PlayerController>)>,
    mut kept: Local<Kept>,
) {
    let seconds = time.delta_secs();
    let (body, controller) = player.into_inner();
    let kept = &mut *kept;
    let mut put = |part: Entity, at: Option<Transform>, mesh: Option<&Handle<Mesh>>| {
        let Ok((mut place, mut seen, mut form)) = parts.get_mut(part) else {
            return;
        };
        seen.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = at {
            place.set_if_neq(at);
        }
        if let Some(mesh) = mesh.filter(|mesh| **mesh != form.0) {
            form.0 = mesh.clone();
        }
    };
    let mug = evening.view.drinks.mug.filter(|_| !dream::is_on(dream));
    let Some(mug) = mug else {
        for part in [mine.pot, mine.drink, mine.hand, mine.sleeve] {
            put(part, None, None);
        }
        *kept = Kept::default();
        return;
    };

    kept.pull.step(&mug, seconds);
    kept.drink = mug.drink;
    // Where there is no table one sits with it in the hand.
    let table = mug.at.and_then(on_the_table).map(|at| at.with_translation(land.over(at.translation)));
    let fresh = kept.last == Vec3::ZERO;
    if let Some(table) = table {
        kept.stands = Some(table);
    }
    let held = if table.is_some() { 0.0 } else { 1.0 };
    kept.held = if fresh { held } else { towards(kept.held, held, seconds / TAKE_S) };
    if kept.held >= 1.0 {
        kept.stands = None;
    }
    let both_hands = map.is_some_and(|map| map.open);
    kept.shown = towards(kept.shown, if both_hands { 0.0 } else { 1.0 }, seconds / SHOW_S);
    let step = body.translation.distance(kept.last);
    if !fresh && step < 1.0 {
        kept.walked += step;
    }
    kept.last = body.translation;

    // The frame of the eye, which turns with the body, and that of the camera in it.
    let eye = body.transform_point(camera.translation);
    let here = Transform::from_translation(eye).with_rotation(body.rotation);
    let stands = kept.stands.map(|at| Transform::from_matrix(here.to_matrix().inverse() * at.to_matrix()));
    let pace = (controller.horizontal_speed() / 4.0).min(1.0);
    let bob = Vec3::new((kept.walked * 2.1).sin() * 0.006, (kept.walked * 4.2).sin() * 0.005, 0.0) * pace;
    let full = kept.pull.full;
    let mut posed = posed(&kept.pull, stands, kept.held, controller.pitch(), full, bob);
    let down = Vec3::new(0.06, -0.50, 0.10) * (1.0 - smooth(kept.shown));
    if stands.is_none() {
        posed.pot.translation += down;
    }
    if let Some(arm) = &mut posed.arm {
        arm.iter_mut().for_each(|part| part.translation += down);
    }
    let in_sight = kept.shown > 0.0;

    let to_camera = Transform::from_rotation(camera.rotation.inverse());
    let drawn = |pose: Transform| {
        let Transform { translation, rotation, scale } = to_camera * pose;
        Transform { translation: translation * posed.near, rotation, scale: scale * posed.near }
    };
    let pot = (stands.is_some() || in_sight).then_some(posed.pot);
    put(mine.pot, pot.map(drawn), None);
    let top = pot.filter(|_| full > 0.05).map(|pot| {
        let up = pot.rotation.inverse() * Vec3::Y;
        drawn(pot * shape::lies(full, up))
    });
    put(mine.drink, top, Some(&ware.drinks[mug.drink as usize]));
    let arm = posed.arm.filter(|_| in_sight);
    put(mine.hand, arm.map(|[hand, _]| drawn(hand)), None);
    put(mine.sleeve, arm.map(|[_, sleeve]| drawn(sleeve)), None);
}

fn towards(at: f32, to: f32, step: f32) -> f32 {
    if at < to { (at + step).min(to) } else { (at - step).max(to) }
}

// --------------------------------------------------------------------------------- its light

/// How much of the sky is left to what is held in the house, from the depth of a room to its doors, and
/// outside (`smart_actors/body/firelight.rs` has the same for the people).
const SKY_LEFT: [f32; 6] = [0.03, 0.07, 0.15, 0.32, 0.65, 1.0];

/// What the player holds has the light of the room that they are in, as the people there have.
fn light_it(
    mine: Res<Mine>,
    evening: Res<PlayerEvening>,
    all_round: Option<Res<AllRound>>,
    land: Land,
    player: Single<&Transform, With<PlayerController>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last: Local<Option<(usize, Vec3, Drink)>>,
) {
    let Some(mug) = evening.view.drinks.mug else {
        return;
    };
    let place = land.level(player.translation);
    let sky = hungry_ox::sky_within(place).unwrap_or(1.0);
    let step = SKY_LEFT.iter().position(|left| sky <= *left * 1.5).unwrap_or(SKY_LEFT.len() - 1);
    let glow = all_round.zip(Part::of(place)).map_or(Vec3::ZERO, |(all, part)| all.on(part));
    if *last == Some((step, glow, mug.drink)) {
        return;
    }
    *last = Some((step, glow, mug.drink));
    for (stuff, colour) in &mine.stuff {
        let Some(mut material) = materials.get_mut(stuff) else {
            continue;
        };
        let colour = if *stuff == mine.liquid { shape::glows(mug.drink) } else { *colour };
        material.occlusion_texture = Some(mine.shades[step].clone());
        material.emissive = LinearRgba::from_vec3(glow * colour);
    }
}
