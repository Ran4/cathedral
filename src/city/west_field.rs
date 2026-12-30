//! The two open plots inside the western wall, where the way from the Stone Gate comes down and
//! crosses the way along the houses.
//!
//! On one stands what the Hammering left of a house whose heirs cannot be found: its stack with a
//! hearth on the ground and one in the air, its door in its frame, and its walls as high as a knee.
//! The neighbours grow what they eat in the rooms, and Idonea, who sells pies without leave on the
//! Wickmarket (`pie_basket.rs` in the simulation), bakes them in the old hearth. On the other a bridge is made for a lane somewhere else, since the carpenters have
//! no guild and no yard of their own. Beside the way to the wall are the poles of a woman who builds
//! scaffolds. The houses about them carry fronts (`fronts.rs`).
//!
//! `scripts/west` makes the form for each of the cities, because the ground falls away here in the one
//! that climbs, and packs it with its solids. One can go into the ruin where its wall is worn down, and
//! up into the bridge from the crossing.
//!
//! `CATHEDRAL_NO_WEST=1` draws none of it, to measure what it costs. It stops a body all the same.

#[cfg(test)]
mod tests;

use super::{
    CityMaterials,
    fronts::{self, Lit},
    pack::{self, Batch, Pack},
    point_in_polygon, smoke, stable_hash,
    tally::Stuff,
    terrain_trial::View,
    wickmarket,
};
use crate::{controller::CollisionWorld, smart_actors::WorldClockState, weather::CoverMaterial};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use std::sync::LazyLock;

/// The form counts from here, and up from the ground here.
const PLACE: Vec2 = vec2(190.0, 300.0);
/// No roof is farther from there.
const REACH_M: f32 = 45.0;
/// What is small is gone where the haze has it.
const FAR_M: std::ops::Range<f32> = 110.0..130.0;

/// For the level city and for the one that climbs.
static PACKS: [&[u8]; 2] = [
    include_bytes!("../../assets/places/west_level.bin"),
    include_bytes!("../../assets/places/west_terraces.bin"),
];
const MAGIC: &[u8] = b"WEST0001";
/// What the game makes itself: a word, a bit for each city, and numbers. Places count from [`PLACE`].
const TOLD: &str = include_str!("../../assets/places/west.tsv");
/// What the names of the meshes of all that is small begin with.
const SMALL: &str = "g_";
/// She has her fire going long before others.
const EARLY: bool = true;
/// The light of the fire on the smoke, where the list says 1.
const GLOW_LUMENS: f32 = 500_000.0;
const LEVER: &str = "CATHEDRAL_NO_WEST";

fn pack(climbs: bool) -> Pack {
    pack::read(PACKS[usize::from(climbs)], MAGIC, "west.bin")
}

/// The numbers after a word, of every line for this city that begins with it.
fn told(what: &str, climbs: bool) -> impl Iterator<Item = Vec<f32>> + '_ {
    let city = 1 << u32::from(climbs);
    TOLD.lines().filter_map(move |line| {
        let mut line = line.split('\t');
        let word = line.next()?;
        let cities: u32 = line.next()?.parse().unwrap();
        let ours = word == what && cities & city != 0;
        ours.then(|| line.map(|n| n.parse().unwrap()).collect())
    })
}

/// How high the ground of the form lies.
fn ground(trial: Option<&View>) -> f32 {
    trial.map_or(0.0, |view| view.ground(PLACE))
}

/// The hearth in the stack is the first, and the oven beside it the second.
fn seed(k: usize) -> u32 {
    // Only a seed that four divides is lit.
    stable_hash(&format!("smoke-west-field-{k}")) & !3
}

fn on_the_map(at: &[f32], level: f32) -> Vec3 {
    vec3(PLACE.x + at[0], at[1] + level, PLACE.y + at[2])
}

pub(super) fn stand(collision_world: &mut CollisionWorld, trial: Option<&View>) {
    let level = ground(trial);
    for solid in pack(trial.is_some()).solids {
        let ring = solid.ring.iter();
        let ring: Vec<_> = ring.map(|&[x, z]| [PLACE.x + x, PLACE.y + z]).collect();
        collision_world.add_convex_prism(&ring, solid.low + level, solid.high + level);
    }
}

/// The old stack, and the oven of clay beside it, from which it leaks.
pub(super) fn smokes(trial: Option<&View>) -> Vec<smoke::ChimneyAnchor> {
    if left_out() {
        return Vec::new();
    }
    let (level, climbs) = (ground(trial), trial.is_some());
    let stack = told("chimney", climbs).map(|at| (at, 1.0));
    let oven = told("smoke", climbs).map(|at| {
        let size = at[3];
        (at, size)
    });
    let all = stack.chain(oven).enumerate();
    let anchors = all.map(|(k, (at, size))| smoke::ChimneyAnchor {
        top: on_the_map(&at, level),
        seed: seed(k),
        early: EARLY,
        cold: false,
        size,
    });
    anchors.collect()
}

/// The corners of a roof on the map, how high the rain ends on it over the street, and on what.
type Roof = ([[f32; 2]; 4], f32, CoverMaterial);

/// Those over the bridge, over her table and over the ropes.
static ROOFS: LazyLock<Vec<Roof>> = LazyLock::new(|| {
    let roofs = told("roof", false).map(|roof| {
        let corner = |k: usize| [PLACE.x + roof[2 + 2 * k], PLACE.y + roof[3 + 2 * k]];
        let material = if roof[0] == 0.0 {
            CoverMaterial::Tile
        } else {
            CoverMaterial::Timber
        };
        ([0, 1, 2, 3].map(corner), roof[1], material)
    });
    roofs.collect()
});

/// How high over the street the rain ends, and on what.
pub(crate) fn roof(x: f32, z: f32) -> Option<(f32, CoverMaterial)> {
    let at = vec2(x, z);
    if at.distance_squared(PLACE) > REACH_M * REACH_M {
        return None;
    }
    let mut roofs = ROOFS.iter();
    let roof = roofs.find(|(corners, ..)| point_in_polygon(at, corners));
    roof.map(|&(_, high, material)| (high, material))
}

/// The light of the fire on the smoke as it comes out of the stack, once it is dark. It is gone when
/// the smoke is.
#[derive(Component)]
struct Glow(f32);

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, glow);
}

fn glow(clock: Option<Res<WorldClockState>>, mut glows: Query<(&Glow, &mut PointLight)>) {
    let clock = clock.as_deref().filter(|clock| clock.present);
    let heat = clock.map_or(0.0, |clock| {
        smoke::hearth_heat(clock.fraction, seed(0), EARLY)
    });
    let burns = heat * wickmarket::flame(clock);
    for (Glow(lumens), mut light) in &mut glows {
        let now = lumens * burns;
        if light.intensity != now {
            light.intensity = now;
        }
    }
}

fn left_out() -> bool {
    std::env::var_os(LEVER).is_some()
}

/// Draws all of it. The oak is that of the bridge over the Cut.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    assets: &AssetServer,
    city: &CityMaterials,
    stuff: &Stuff,
    trial: Option<&View>,
) {
    if left_out() {
        info!("[west] {LEVER}: nothing of the plots inside the western wall is drawn");
        return;
    }
    let (level, climbs) = (ground(trial), trial.is_some());
    let place = Transform::from_xyz(PLACE.x, level, PLACE.y);
    let lit = Lit::new(palette, assets);
    fronts::light_up(
        commands,
        meshes,
        &lit.flame,
        "the plots inside the western wall",
        std::iter::empty(),
        told("fire", climbs).map(|at| (on_the_map(&at, level), [at[3], at[4]])),
    );
    // A hearth throws its light out into the room. One to all sides would be on the ground behind the
    // stack as well, since no wall holds it back.
    for (fire, light) in told("fire", climbs).zip(told("light", climbs)) {
        let at = on_the_map(&light, level);
        let out = (at - on_the_map(&fire, level)).with_y(0.0);
        commands.spawn((
            Name::new("Light of the hearth inside the western wall"),
            SpotLight {
                color: Color::linear_rgb(1.0, 0.52, 0.20),
                intensity: light[3],
                range: 6.0,
                radius: 0.45,
                inner_angle: 0.9,
                outer_angle: 1.45,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(at).looking_to(out, Vec3::Y),
        ));
    }
    for at in told("evening", climbs) {
        commands.spawn((
            Name::new("Glow over the stack inside the western wall"),
            Glow(GLOW_LUMENS * at[4]),
            PointLight {
                color: Color::linear_rgb(1.0, 0.52, 0.20),
                intensity: 0.0,
                range: at[3],
                radius: 0.1,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(on_the_map(&at, level)),
        ));
    }
    let gone = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: FAR_M,
        use_aabb: true,
    };
    for Batch {
        name,
        mesh,
        tangents,
    } in pack(climbs).batches
    {
        let (name, small) = match name.strip_prefix(SMALL) {
            Some(name) => (name, true),
            None => (name, false),
        };
        // Whether it throws a shadow.
        let (material, title, shadow) = match name {
            "oak" => (&stuff.oak, "oak", true),
            "stone" => (&city.rubble, "rubble", true),
            "cut" => (&stuff.cut, "stones", true),
            "tile" => (&stuff.tile, "tiles", true),
            "leaf" => (&stuff.dark, "leaves", !small),
            "plaster" => (&city.plaster, "clay", false),
            "dark" => (&stuff.dark, "marks", false),
            "rope" => (&city.linen, "ropes", false),
            "iron" => (&city.iron, "ironwork", false),
            "glow" => (&lit.glow, "embers", false),
            // The stones about the fire, in its light.
            "hearth" => (&lit.hearth, "hearth", false),
            other => panic!("no material for {other}"),
        };
        let what = if small { "small things" } else { "plots" };
        let mesh = mesh
            .into_mesh()
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
        let mut batch = commands.spawn((
            Name::new(format!("Inside the western wall, {what}: {title}")),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            place,
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if small {
            batch.insert(gone.clone());
        }
    }
}
