//! The outside of the Lanthorn: the west front with its two towers, and the walls and roofs
//! of the nave behind it. The room within is cut in `inside` and furnished by `scene.rs`.
//!
//! Heights count from the church floor. In the terraced city the whole church is lifted.

mod body;
pub(super) mod carve;
mod crossing;
pub(crate) mod inside;
mod rose;
mod saint;
mod south_tower;
mod vault;
mod west_front;

#[cfg(test)]
mod tests;

pub(super) use carve::weather;

use super::{CityMaterials, afar::of_the_church, terrain_trial};
use crate::{
    materials::load_repeating_texture, scene::nave::NaveRite, smart_actors::SkyClock,
    weather::WeatherReactiveMaterials,
};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, math::vec3, prelude::*};
use carve::{Carving, Span, WARM, beside};
use west_front::*;

/// Metres of wall in one tile of the limestone, and of roof in one of the slate.
const LIMESTONE_M: f32 = 9.6;
const SLATE_M: f32 = 7.;
const TIMBER_M: f32 = 3.5;
/// So far from the middle of the church its stone is seen as it is cut for far away. No part of
/// it is nearer than 130 m then, and the west front no nearer than 157.
const CHANGE_M: f32 = 250.;
/// How coarsely that is cut. It is a third of a pixel at the most, on a screen of 1080 lines.
const COARSE_M: f32 = 0.06;

/// Everything under the chisel, one batch to a material. `fine` is the carved work: the
/// same stone as `stone`, but small.
struct Works {
    stone: Carving,
    fine: Carving,
    /// Blind arches and other relief of a hand's breadth. It casts no shadow: that would be
    /// thinner than the grain of the shadow map.
    thin: Carving,
    /// The faces of the vaults within, washed with lime.
    webs: Carving,
    glass: Carving,
    lead: Carving,
    wood: Carving,
    /// Dark runs laid a hand before the stone.
    soot: Carving,
}

/// The limestone of the church in courses of 0.3 to 0.6 m, made by
/// `scripts/generate_lanthorn_limestone.py`. The tint is that of old stone in a smoky town.
pub(crate) fn limestone(assets: &AssetServer) -> StandardMaterial {
    let picture = load_repeating_texture(assets, "textures/lanthorn_limestone.ktx2");
    StandardMaterial {
        base_color: Color::linear_rgb(0.66, 0.61, 0.54),
        base_color_texture: Some(picture),
        perceptual_roughness: 0.92,
        reflectance: 0.2,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// What the church needs beside its stone and the timber of the city.
#[derive(Resource)]
struct Stuff {
    stone: Handle<StandardMaterial>,
    /// The glass of the tall windows, in the colours of the rose. Made by
    /// `scripts/generate_lanthorn_glass.py`.
    glass: Handle<StandardMaterial>,
    rose: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    soot: Handle<StandardMaterial>,
}

impl Stuff {
    fn new(
        assets: &AssetServer,
        materials: &mut Assets<StandardMaterial>,
        stone: Handle<StandardMaterial>,
    ) -> Self {
        let picture = |path: &'static str| load_repeating_texture(assets, path);
        let window = |path: &'static str| StandardMaterial {
            base_color_texture: Some(picture(path)),
            emissive_texture: Some(picture(path)),
            emissive: NOON,
            emissive_exposure_weight: 0.35,
            perceptual_roughness: 0.24,
            double_sided: true,
            cull_mode: None,
            ..default()
        };
        Self {
            stone,
            glass: materials.add(window("textures/lanthorn_glass.ktx2")),
            // The small one in the gable lies in the full sun, which would bleach it.
            rose: materials.add(StandardMaterial {
                base_color: Color::linear_rgb(0.45, 0.45, 0.45),
                ..window("textures/lanthorn_rose.ktx2")
            }),
            slate: materials.add(StandardMaterial {
                base_color: Color::srgb(0.72, 0.75, 0.78),
                base_color_texture: Some(picture("textures/lanthorn_slate.ktx2")),
                perceptual_roughness: 0.8,
                reflectance: 0.28,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
            soot: materials.add(StandardMaterial {
                base_color_texture: Some(picture("textures/lanthorn_soot.ktx2")),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 1.,
                reflectance: 0.1,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
        }
    }
}

/// The glow of the painted glass at noon, as in the window over the nave.
const NOON: LinearRgba = LinearRgba::rgb(2.8, 2.4, 2.);
/// Through the same glass by night: the candles of the nave, all of them.
const CANDLES: LinearRgba = LinearRgba::rgb(0.95, 0.52, 0.24);

pub(crate) fn install(app: &mut App) {
    app.add_systems(PostStartup, mirror_the_sky)
        .add_systems(Update, light_windows);
}

/// From outside the windows show the sky by day, as those of the houses do. By night there is
/// only the light in the shade for them to show, and they would be blue.
fn mirror_the_sky(
    stuff: Option<Res<Stuff>>,
    materials: Res<Assets<StandardMaterial>>,
    weather: Option<ResMut<WeatherReactiveMaterials>>,
) {
    if let (Some(stuff), Some(mut weather)) = (stuff, weather) {
        for window in [&stuff.glass, &stuff.rose] {
            weather.mirror_by_day(&materials, window);
        }
    }
}

/// By day the colours follow the sun, in small steps, as `weather` does for the window in
/// the nave. After dark plain candlelight shines out, and sinks as the lights within are
/// put out one stroke at a time.
fn light_windows(
    stuff: Option<Res<Stuff>>,
    clock: SkyClock,
    rite: Option<Res<NaveRite>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(stuff) = stuff else { return };
    let day = clock
        .as_deref()
        .filter(|clock| clock.present)
        .map_or(1., |clock| clock.brightness as f32);
    let burning = rite.map_or(1., |rite| rite.burning());
    let glow = window_glow(day, burning);
    // In a dream all the candles behind the rose burn, and it is seen from the whole city.
    let rose = if clock.is_dreamt() { NOON } else { glow };
    for (window, glow) in [(&stuff.glass, glow), (&stuff.rose, rose)] {
        if materials.get(window).is_some_and(|m| m.emissive != glow)
            && let Some(mut material) = materials.get_mut(window)
        {
            material.emissive = glow;
        }
    }
}

fn window_glow(day: f32, burning: f32) -> LinearRgba {
    let day = (day.clamp(0., 1.) * 64.).round() / 64.;
    NOON * day + CANDLES * (burning * (1. - day))
}

fn uncut() -> Works {
    let mut works = Works {
        stone: Carving::new(LIMESTONE_M),
        fine: Carving::new(LIMESTONE_M),
        thin: Carving::new(LIMESTONE_M),
        webs: Carving::new(LIMESTONE_M),
        glass: Carving::new(1.),
        lead: Carving::new(SLATE_M),
        wood: Carving::new(TIMBER_M),
        soot: Carving::new(1.),
    };
    works.stone.brush(WARM);
    works.fine.brush(WARM);
    works.thin.brush(WARM);
    works.webs.brush(WARM);
    works.thin.soft = 0.6;
    works
}

fn carved() -> Works {
    built(uncut())
}

/// The same church with the same tools, but in fewer corners. Its glass, its roofs and its doors
/// have few anyhow.
fn carved_for_afar() -> Works {
    let mut works = uncut();
    for batch in [&mut works.stone, &mut works.fine, &mut works.thin] {
        batch.coarse = COARSE_M;
    }
    built(works)
}

fn built(mut works: Works) -> Works {
    west_front::build(&mut works);
    body::build(&mut works);
    south_tower::build(&mut works);
    crossing::build(&mut works);
    // Rain runs black from the gallery, the ledges and the cornices.
    let ledges = [9., 17.4, 21., 28.7, 39., 45.6, 57.];
    weather(&mut works.stone.mesh, &ledges);
    weather(&mut works.fine.mesh, &ledges);
    weather(&mut works.thin.mesh, &ledges);
    works
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    trial: Option<&terrain_trial::View>,
) {
    let stuff = Stuff::new(assets, materials, city.lanthorn_stone.clone());
    let lift = Vec3::Y * trial.map_or(0., |view| view.church());
    let (works, coarse) = std::thread::scope(|scope| {
        let coarse = scope.spawn(carved_for_afar);
        (carved(), coarse.join().expect("the church for far away"))
    });
    let [near, afar] = of_the_church(CHANGE_M);
    // Batches of their own instead of `spawn_batch`: its tiles would cut the front in two.
    let mut lay = |carving: Carving,
                   material: &Handle<StandardMaterial>,
                   name: &str,
                   shadow: bool,
                   range: Option<VisibilityRange>| {
        let mut batch = commands.spawn((
            Name::new(name.to_owned()),
            Mesh3d(meshes.add(carving.mesh.into_mesh())),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(lift),
        ));
        if let Some(range) = range {
            batch.insert(range);
        }
        if !shadow {
            batch.insert(NotShadowCaster);
        }
    };
    for (close, coarse, name, shadow) in [
        (works.stone, coarse.stone, "Lanthorn masonry", true),
        (works.fine, coarse.fine, "Lanthorn carving", true),
        (works.thin, coarse.thin, "Lanthorn blind arches", false),
    ] {
        lay(close, &stuff.stone, name, shadow, near.clone());
        if afar.is_some() {
            let name = format!("{name} from afar");
            lay(coarse, &stuff.stone, &name, shadow, afar.clone());
        }
    }
    for (carving, material, name, shadow) in [
        // The glass keeps the sun out. What of its light comes in is laid by `scene.rs`.
        (works.glass, &stuff.glass, "Lanthorn painted glass", true),
        (works.lead, &stuff.slate, "Lanthorn roofs", true),
        (works.wood, &city.timber, "Lanthorn doors and louvres", true),
        (works.soot, &stuff.soot, "Lanthorn soot", false),
    ] {
        lay(carving, material, name, shadow, None);
    }
    let disc = meshes.add(Circle::new(1.).mesh().resolution(64));
    for pane in rose::panes() {
        commands.spawn((
            Name::new("Lanthorn rose"),
            Mesh3d(disc.clone()),
            MeshMaterial3d(stuff.rose.clone()),
            pane.with_translation(pane.translation + lift),
        ));
    }
    commands.insert_resource(stuff);
}

/// The solids of the west front, from corner to corner. The middle door stays open 11 m
/// wide, and nothing in the way of people reaches further out than the walking net allows.
pub(crate) fn west_solids() -> Vec<[Vec3; 2]> {
    const BACK: f32 = 77.4;
    let half = vec3(south_tower::HALF, 0., south_tower::HALF);
    let mut solids = vec![
        [
            south_tower::CENTRE - half + Vec3::Y * south_tower::FOOT,
            south_tower::CENTRE + half + Vec3::Y * south_tower::TOP,
        ],
        // The floor of the church ends at z = 80. Between the buttresses it goes on to
        // the street.
        [vec3(-45., -1., 79.9), vec3(45., 0., 81.)],
    ];
    // The west block between the high wall and the tower.
    for side in [-1., 1.] {
        let x = beside(0., side, [body::HIGH_WALL - 0.3, B2[1]]);
        let [rear, _] = body::BLOCK;
        solids.push([vec3(x[0], 17.8, rear), vec3(x[1], 40.6, BACK)]);
    }
    let mut add = |x: Span, y: Span, front: f32| {
        solids.push([vec3(x[0], y[0], BACK), vec3(x[1], y[1], front)]);
    };
    let edge = DOOR.half + ORDERS as f32 * ORDER.x;
    // Over the middle door: the low arch, the porch, the gallery, the rose and the gable.
    add([-DOOR.half, DOOR.half], [DOOR_TOP, EAVES], NAVE);
    add([-edge, edge], [14., 17.], PORCH);
    add([-B1[0], B1[0]], [17., 21.], 80.5);
    add([-B1[0], B1[0]], [21., EAVES], 79.6);
    for side in [-1., 1.] {
        // The jambs of the middle door, step by step.
        for i in 0..ORDERS {
            let x = [DOOR.half + i as f32 * ORDER.x, 8.9];
            let d = PORCH - (ORDERS - i) as f32 * ORDER.y + 0.44;
            add(beside(0., side, x), [0., DOOR.spring], d);
        }
        add(beside(0., side, [edge, 8.9]), [0., 14.], PORCH);
        add(
            beside(0., side, [DOOR.half, edge]),
            [DOOR.spring, 14.],
            NAVE,
        );
        // The plinth and the niches beside it.
        add(beside(0., side, [8.9, B1[0]]), [0., 1.5], 80.7);
        add(beside(0., side, [8.9, B1[0]]), [1.5, 17.], 79.95);
        // Buttresses, the front of the aisle and the tower up to the ledge.
        add(beside(0., side, B1), [0., EAVES + 0.9], OUT);
        add(beside(0., side, [B2[0], B3[1]]), [0., LEDGE], OUT);
        add(beside(0., side, B2), [LEDGE, 41.], OUT);
        add(beside(0., side, B4), [0., LEDGE], OUT);
        add(beside(0., side, AISLE), [0., 17.], NAVE);
        add(beside(0., side, AISLE), [17., 40.3], 80.5);
        add(beside(0., side, BAY), [0., 1.5], OUT - 0.35);
        add(beside(0., side, BAY), [1.5, 28.7], 80.5);
        add(beside(0., side, [B3[0], B4[1]]), [28.7, LEDGE], 81.2);
        add(beside(0., side, END), [0., 1.5], OUT - 0.35);
        add(beside(0., side, END), [1.5, 25.], 80.55);
        // The side door is shut.
        let c = side * (AISLE[0] + AISLE[1]) / 2.;
        let inner = SIDE_PORCH - SIDE_ORDERS as f32 * SIDE_ORDER.y;
        add([c - SIDE_DOOR, c + SIDE_DOOR], [0., 8.7], inner - 0.25);
        let edge = SIDE_DOOR + SIDE_ORDERS as f32 * SIDE_ORDER.x + SIDE_EDGE;
        for i in 0..SIDE_ORDERS {
            let x = [SIDE_DOOR + i as f32 * SIDE_ORDER.x, edge];
            let d = inner + i as f32 * SIDE_ORDER.y + 0.42;
            add(beside(c, side, x), [0., 8.7], d);
            add(beside(c, -side, x), [0., 8.7], d);
        }
        add([c - edge, c + edge], [8.7, 14.], SIDE_PORCH);
    }
    solids
}
