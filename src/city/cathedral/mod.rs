//! The outside of the Lanthorn: the west front with its two towers, and the walls and roofs
//! of the nave behind it. `scene.rs` keeps the inside and the floor.
//!
//! Heights count from the church floor. In the terraced city the whole church is lifted.

mod body;
mod carve;
mod rose;
mod south_tower;
mod west_front;

#[cfg(test)]
mod tests;

pub(super) use carve::weather;
pub(crate) use rose::panes;

use super::{CityMaterials, terrain_trial};
use crate::{materials::load_repeating_texture, smart_actors::WorldClockState};
use bevy::{light::NotShadowCaster, math::vec3, prelude::*};
use carve::{Carving, Span, WARM, beside};
use west_front::*;

/// Metres of wall in one tile of the limestone, and of roof in one of the slate.
const LIMESTONE_M: f32 = 9.6;
const SLATE_M: f32 = 7.;
const TIMBER_M: f32 = 3.5;

/// Everything under the chisel, one batch to a material. `fine` is the carved work: the
/// same stone as `stone`, but small.
struct Works {
    stone: Carving,
    fine: Carving,
    glass: Carving,
    lead: Carving,
    wood: Carving,
}

/// Pale limestone in courses of 0.3 to 0.6 m, made by `scripts/generate_lanthorn_limestone.py`.
pub(super) fn limestone(assets: &AssetServer) -> StandardMaterial {
    let picture = load_repeating_texture(assets, "textures/lanthorn_limestone.ktx2");
    StandardMaterial {
        base_color_texture: Some(picture),
        perceptual_roughness: 0.88,
        reflectance: 0.26,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// The glow of the painted glass at noon, as in the Great Rose.
const NOON: LinearRgba = LinearRgba::rgb(2.8, 2.4, 2.);

/// The glass of every window but the rose, in the colours of the rose. Made by
/// `scripts/generate_lanthorn_glass.py`.
pub(super) fn painted_glass(assets: &AssetServer) -> StandardMaterial {
    let picture = load_repeating_texture(assets, "textures/lanthorn_glass.ktx2");
    StandardMaterial {
        base_color_texture: Some(picture.clone()),
        emissive_texture: Some(picture),
        emissive: NOON,
        emissive_exposure_weight: 0.35,
        perceptual_roughness: 0.24,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

#[derive(Resource)]
struct PaintedGlass(Handle<StandardMaterial>);

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, follow_daylight);
}

/// The colours fade with the day, in small steps, as `weather` does for the rose.
fn follow_daylight(
    glass: Option<Res<PaintedGlass>>,
    clock: Option<Res<WorldClockState>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(glass) = glass else { return };
    let day = clock
        .filter(|clock| clock.present)
        .map_or(1., |clock| clock.brightness as f32);
    let glow = NOON * ((day * 64.).round() / 64.);
    if materials.get(&glass.0).is_some_and(|m| m.emissive != glow)
        && let Some(mut material) = materials.get_mut(&glass.0)
    {
        material.emissive = glow;
    }
}

fn carved() -> Works {
    let mut works = Works {
        stone: Carving::new(LIMESTONE_M),
        fine: Carving::new(LIMESTONE_M),
        glass: Carving::new(1.),
        lead: Carving::new(SLATE_M),
        wood: Carving::new(TIMBER_M),
    };
    works.stone.brush(WARM);
    works.fine.brush(WARM);
    west_front::build(&mut works);
    body::build(&mut works);
    south_tower::build(&mut works);
    // Rain runs black from the gallery, the ledges and the cornices.
    let ledges = [9., 17.4, 21., 28.7, 39., 45.6, 57.];
    weather(&mut works.stone.mesh, &ledges);
    weather(&mut works.fine.mesh, &ledges);
    works
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    trial: Option<&terrain_trial::View>,
) {
    let lift = trial.map_or(0., |view| view.church());
    let works = carved();
    commands.insert_resource(PaintedGlass(materials.lanthorn_glass.clone()));
    // Batches of their own instead of `spawn_batch`: its tiles would cut the front in two.
    for (carving, material, name) in [
        (works.stone, &materials.lanthorn_stone, "Lanthorn masonry"),
        (works.fine, &materials.lanthorn_stone, "Lanthorn carving"),
        (
            works.glass,
            &materials.lanthorn_glass,
            "Lanthorn painted glass",
        ),
        (works.lead, &materials.slate, "Lanthorn roofs"),
        (works.wood, &materials.timber, "Lanthorn doors and louvres"),
    ] {
        let mut batch = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(carving.mesh.into_mesh())),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0., lift, 0.),
        ));
        if name == "Lanthorn painted glass" {
            batch.insert(NotShadowCaster);
        }
    }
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
    add([-DOOR.half, DOOR.half], [5.7, EAVES], NAVE);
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
        add(beside(0., side, END), [1.5, 18.], 80.55);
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