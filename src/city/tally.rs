//! The Tally Bridge over the Cut, with the toll tower at its north end and the lofts on the face
//! of the bonded warehouse, and the great balance of the Tallage with its house and the goods
//! that wait for it.
//!
//! `scripts/tally` makes the form and packs it with its solids. The ground under all of it is
//! level in both cities, so it stands on one height. Only what is on the side of the warehouse
//! towards the square goes with the floor of that house ([`HANGS`]). The oxen under the yoke are
//! those of `smart_actors/oxen.rs`.
//!
//! The pier stands where the plan has a stall, and the tower and the goods where nobody walks
//! (`tests.rs`). The streets go round them, so they have to be baked anew when one moves. The way along the toll-house goes through under the tower, and so does the one
//! from the bridge to its door.

#[cfg(test)]
pub(super) mod tests;

use super::{
    Building, CityMaterials, CollisionWorld, FacadeOpening, OpeningKind,
    pack::{self, Batch, Pack, numbers},
    smoke, stable_hash,
    terrain_trial::View,
    trade_props,
};
use crate::{
    materials::load_repeating_texture, smart_actors::WorldClockState, weather::WetResponse,
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};

pub(super) const HOUSE: &str = "named_tally_bridge";
const WAREHOUSE: &str = "named_bonded_warehouse";
const TOLL_HOUSE: &str = "named_toll_house";
/// Two stands of the plan that nobody sold from. The pier has the place of the first, and the
/// tower most of that of the second.
pub(super) const STANDS: [&str; 2] = ["tallage_fixture_01", "tallage_fixture_07"];

/// The middle of the bridge. The form counts from here.
const PLACE: Vec2 = vec2(-213.5, 73.5);
/// The roofs, from corner to corner, and how high the rain ends on them: at the eaves to the
/// south and to the north, and on the ridge between, in metres over the street.
const ROOFS: [([f32; 4], [f32; 2]); 3] = [
    // Over the arches, then the two halves of the tower.
    ([-233.2, 68.15, -204.9, 75.2], [14.5, 17.7]),
    ([-205.6, 66.4, -198.7, 79.9], [18.9, 21.8]),
    ([-199.4, 65.7, -191.4, 80.5], [15.4, 18.4]),
];
/// Where the tower stands before the toll-house: the posts and the hood of its arcade stop there.
const TOWER_Z: [f32; 2] = [66.6, 79.7];
/// Where the lofts hide the wall of the warehouse, and from what height.
const LOFTS_Z: [f32; 2] = [49.4, 69.2];
const LOFTS_Y: f32 = 4.0;
/// The mouths of the chimneys, from [`PLACE`].
const CHIMNEYS: [Vec3; 3] = [
    vec3(-14.6, 20.0, -1.475),
    vec3(3.4, 19.8, -2.125),
    vec3(13.8, 23.5, 3.8),
];
/// The lanterns that give light: in the hall under the tower, in the house of the balance, and on
/// the corner of the lofts. How bright each is, in lumens, and how much of it is left by day: the
/// clerks of the balance never put theirs out.
const LANTERNS: [(Vec3, f32, f32); 3] = [
    (vec3(12.0, 2.55, 0.1), 900_000.0, 0.0),
    (vec3(-6.7, 1.85, -38.6), 600_000.0, 0.8),
    (vec3(-16.45, 3.85, -5.3), 700_000.0, 0.0),
];
/// The hall under the tower, from [`PLACE`]: from its west side to the passage along the toll-house,
/// and from wall to wall.
const HALL_X: [f32; 2] = [8.5, 14.8];
const HALL_Z: [f32; 2] = [-3.2, 3.45];
/// How far in the stones of its arch to the west end, and how high its foot and its crown are.
const HALL_ARCH_X: f32 = 9.09;
const HALL_ARCH_Y: [f32; 2] = [2.35, 3.2];
/// The boards of its ceiling are at 3.77 m. What closes it goes on behind them, as far as one can
/// look up who stands by the wall.
const HALL_TOP: f32 = 3.87;
/// The colour of its stone, and how light it is under the ceiling and over the arch.
const HALL_STONE: [f32; 3] = [0.77, 0.67, 0.53];
const HALL_TONES: [f32; 2] = [0.2, 0.36];
/// The picture of the walls is as broad as this.
const WALL_TILE_M: f32 = 5.0;
const STONE: [f32; 3] = [0.62, 0.60, 0.57];
const GLOW: LinearRgba = LinearRgba::rgb(7.0, 3.6, 1.1);
/// The balance of the plan stands in the middle of the street. This one is a dozen steps from
/// there, on the open ground before the warehouse, and its arm hangs here, from [`PLACE`]. It
/// still swings for what is weighed at the old place.
const BALANCE: Vec3 = vec3(-214.2, 0.0, 45.5);
const PIVOT: Vec3 = vec3(-11.5, 3.28, -30.9);
/// What the names of the parts that swing begin with.
const SWINGS: &str = "a_";
/// And of those that go up and down with the warehouse, whose floor is lower than the square in the
/// city that climbs.
const HANGS: &str = "h_";
/// Small things are gone where the haze has them.
const FAR_M: std::ops::Range<f32> = 190.0..220.0;

static PACK: &[u8] = include_bytes!("../../assets/places/tally.bin");
const MAGIC: &[u8] = b"TALLY001";

fn pack() -> Pack {
    let mut pack = pack::read(PACK, MAGIC, "tally.bin");
    let walls = pack.batches.iter_mut().find(|batch| batch.name == "wall");
    close_the_hall(walls.expect("the bridge has walls"));
    pack
}

/// In the form the sky shows in two places in the hall under the tower: its walls end 2 cm under the
/// boards of the ceiling, and the wall over its arch to the west has no inside. Here are both, of
/// the same stone.
fn close_the_hall(walls: &mut Batch) {
    // An upright piece from the line between `a` and `b` up to `HALL_TOP`.
    let mut close = |a: Vec3, b: Vec3, tone: f32, normal: Vec3| {
        let along = (b - a).with_y(0.0).normalize();
        let first = walls.mesh.positions.len() as u32;
        for (at, tone) in [
            (a, tone),
            (b, tone),
            (b.with_y(HALL_TOP), HALL_TONES[0]),
            (a.with_y(HALL_TOP), HALL_TONES[0]),
        ] {
            let [r, g, blue] = HALL_STONE.map(|c| c * tone);
            walls.mesh.positions.push(at.to_array());
            walls.mesh.normals.push(normal.to_array());
            let [u, v] = [at.dot(along) / WALL_TILE_M, -at.y / WALL_TILE_M];
            walls.mesh.uvs.push([u, v]);
            walls.mesh.colors.push([r, g, blue, 1.0]);
            let hand = normal.cross(along).y.signum();
            walls.tangents.push(along.extend(hand).to_array());
        }
        let turned = along.cross(Vec3::Y).dot(normal) < 0.0;
        let faces = if turned {
            [0, 2, 1, 0, 3, 2]
        } else {
            [0, 1, 2, 0, 2, 3]
        };
        walls.mesh.indices.extend(faces.map(|k| first + k));
    };
    let [from, to] = HALL_X;
    for (z, way) in [(HALL_Z[0] - 0.01, 1.0), (HALL_Z[1] + 0.01, -1.0)] {
        // Behind the face of the wall, so that only the gap shows it.
        let [a, b] = [from, to].map(|x| vec3(x, 3.7, z));
        close(a, b, HALL_TONES[0], Vec3::Z * way);
    }
    let [middle, half] = [(HALL_Z[0] + HALL_Z[1]) * 0.5, (HALL_Z[1] - HALL_Z[0]) * 0.5];
    let [foot, crown] = HALL_ARCH_Y;
    let edge = |k: usize| {
        let (sin, cos) = (std::f32::consts::PI * k as f32 / 16.0).sin_cos();
        vec3(
            HALL_ARCH_X,
            foot + (crown - foot) * sin,
            middle - half * cos,
        )
    };
    for k in 0..16 {
        close(edge(k), edge(k + 1), HALL_TONES[1], Vec3::X);
    }
}

fn level(trial: Option<&View>) -> f32 {
    trial.map_or(0.0, |view| view.town_lift(HOUSE))
}

/// How high the batch `name` stands, but for what swings, and the name of its material.
fn stands<'a>(name: &'a str, trial: Option<&View>) -> (f32, &'a str) {
    match name.strip_prefix(HANGS) {
        Some(name) => (trial.map_or(0.0, |view| view.town_lift(WAREHOUSE)), name),
        None => (level(trial), name.strip_prefix(SWINGS).unwrap_or(name)),
    }
}

/// The solids, in the place of the floor in the air.
pub(super) fn stand(world: &mut CollisionWorld, trial: Option<&View>) {
    let level = level(trial);
    for solid in pack().solids {
        let ring = solid.ring.iter();
        let ring: Vec<_> = ring.map(|&[x, z]| [PLACE.x + x, PLACE.y + z]).collect();
        world.add_convex_prism(&ring, solid.low + level, solid.high + level);
    }
}

/// The hearths of the clerks and of the toll. They are lifted with the house, as its walls would
/// be. Only a seed that four divides is lit.
pub(super) fn chimneys() -> impl Iterator<Item = smoke::ChimneyAnchor> {
    CHIMNEYS
        .into_iter()
        .enumerate()
        .map(|(k, top)| smoke::ChimneyAnchor {
            top: top + vec3(PLACE.x, 0.0, PLACE.y),
            seed: stable_hash(&format!("smoke-{HOUSE}-{k}")) & !3,
            early: false,
            cold: false,
            size: 1.0,
        })
}

/// Take away the windows of the warehouse that the lofts hang before, before anything is built
/// from them.
pub(super) fn wall_up(building: &Building, openings: &mut [Vec<FacadeOpening>]) {
    if building.id != WAREHOUSE {
        return;
    }
    for (edge, row) in openings.iter_mut().enumerate() {
        let [a, b] = [0, 1].map(|k| building.polygon[(edge + k) % building.polygon.len()]);
        // The face to the Cut.
        if a[0] < -233.0 || b[0] < -233.0 {
            continue;
        }
        let along = (b[1] - a[1]).signum();
        row.retain(|opening| {
            let z = a[1] + along * opening.along;
            let hidden = LOFTS_Z[0] - 0.8 < z && z < LOFTS_Z[1] + 0.8 && opening.max_y() > LOFTS_Y;
            !hidden || !matches!(opening.kind, OpeningKind::Window { .. })
        });
    }
}

/// The parts of a wall of a house, in metres along it, that keep their arcade.
pub(super) fn arcade(building: &Building, edge: usize, length: f32) -> Vec<[f32; 2]> {
    let corner = |k: usize| building.polygon[(edge + k) % building.polygon.len()];
    let [a, b] = [corner(0), corner(1)];
    if building.id != TOLL_HOUSE || a[0] != b[0] || a[0] > -192.0 {
        return vec![[0.0, length]];
    }
    let at = |z: f32| (z - a[1]) * (b[1] - a[1]).signum();
    let [from, to] = [at(TOWER_Z[0]), at(TOWER_Z[1])];
    vec![[0.0, from.min(to)], [from.max(to), length]]
}

/// Where the plan has the bridge the sky is open today, but for its roofs. How high over the
/// street the rain ends on them.
pub(crate) fn roof(x: f32, z: f32) -> Option<f32> {
    let over = |([x0, z0, x1, z1], [eave, ridge]): ([f32; 4], [f32; 2])| {
        let under = (x0..=x1).contains(&x) && (z0..=z1).contains(&z);
        let out = (z - (z0 + z1) * 0.5).abs() / ((z1 - z0) * 0.5);
        under.then(|| ridge + (eave - ridge) * out)
    };
    ROOFS.into_iter().filter_map(over).reduce(f32::max)
}

/// A light of the evening, with the glass that glows round it.
#[derive(Component)]
struct Lantern {
    glass: Handle<StandardMaterial>,
    lumens: f32,
    by_day: f32,
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, burn);
}

/// How high the flame is. It is lit as the sun leaves the street, and goes out when it is back.
fn flame(clock: Option<&WorldClockState>) -> f32 {
    let Some(clock) = clock.filter(|clock| clock.present) else {
        return 0.0;
    };
    let t = ((0.75 - clock.brightness as f32) / 0.35).clamp(0.0, 1.0);
    // In steps, so that the materials rest for most of the evening.
    ((t * t * (3.0 - 2.0 * t)) * 32.0).round() / 32.0
}

fn burn(
    clock: Option<Res<WorldClockState>>,
    palette: Option<ResMut<Assets<StandardMaterial>>>,
    mut lanterns: Query<(&Lantern, &mut PointLight)>,
    mut last: Local<Option<f32>>,
) {
    let Some(mut palette) = palette else {
        return;
    };
    let flame = flame(clock.as_deref());
    if *last == Some(flame) {
        return;
    }
    for (lantern, mut light) in &mut lanterns {
        light.intensity = lantern.lumens * flame.max(lantern.by_day);
        if let Some(mut glass) = palette.get_mut(&lantern.glass) {
            glass.emissive = GLOW * flame;
        }
        *last = Some(flame);
    }
}

/// The surfaces that the city has nowhere else. The rain changes the first four.
/// `fronts` is built of the same.
pub(super) struct Stuff {
    pub oak: Handle<StandardMaterial>,
    pub tile: Handle<StandardMaterial>,
    pub sacking: Handle<StandardMaterial>,
    /// The stone of the squares for flags that are laid one by one. The streets take
    /// `CityMaterials::paving` for themselves wherever it lies (`gator.rs`).
    pub flags: Handle<StandardMaterial>,
    pub cut: Handle<StandardMaterial>,
    pub clay: Handle<StandardMaterial>,
    pub dark: Handle<StandardMaterial>,
}

impl Stuff {
    pub(super) fn new(assets: &AssetServer, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            oak: materials.add(rough(
                assets,
                "textures/coswald_oak.ktx2",
                Some("textures/coswald_oak_relief.ktx2"),
                [0.78, 0.82, 0.90],
            )),
            // As the other roofs: a smooth one shines white against the sun.
            tile: materials.add(StandardMaterial {
                reflectance: 0.1,
                ..rough(
                    assets,
                    "textures/coswald_tile.ktx2",
                    Some("textures/coswald_tile_relief.ktx2"),
                    [0.46, 0.56, 0.66],
                )
            }),
            // One looks down into the mouths of the sacks.
            sacking: materials.add(StandardMaterial {
                double_sided: true,
                cull_mode: None,
                ..rough(
                    assets,
                    "textures/tally_sacking.ktx2",
                    Some("textures/tally_sacking_relief.ktx2"),
                    [0.95, 0.95, 0.95],
                )
            }),
            flags: materials.add(rough(
                assets,
                "textures/ombreval_paving.png",
                None,
                [0.571, 0.523, 0.434],
            )),
            cut: materials.add(rough(
                assets,
                "textures/coswald_stone.ktx2",
                Some("textures/coswald_stone_relief.ktx2"),
                STONE,
            )),
            // Burnt clay: the colour is in the corners, ten times as light (`form.py`).
            clay: materials.add(StandardMaterial {
                base_color: Color::linear_rgb(0.1, 0.1, 0.1),
                base_color_texture: Some(load_repeating_texture(
                    assets,
                    "textures/coswald_stone.ktx2",
                )),
                perceptual_roughness: 0.85,
                reflectance: 0.2,
                ..default()
            }),
            dark: materials.add(StandardMaterial {
                base_color: Color::linear_rgb(0.08, 0.07, 0.06),
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                ..default()
            }),
        }
    }

    /// What the rain does to them.
    pub(super) fn wet(&self) -> [(Handle<StandardMaterial>, WetResponse); 4] {
        // As dark and as dull as the street that they lie in.
        let flags = WetResponse {
            darken: 0.45,
            smooth_to: 0.6,
            ..WetResponse::GROUND
        };
        [
            (self.oak.clone(), WetResponse::TIMBER),
            (self.tile.clone(), WetResponse::ROOF),
            (self.sacking.clone(), WetResponse::CANVAS),
            (self.flags.clone(), flags),
        ]
    }
}

/// A dull surface with a picture and its relief. `scripts/tally/look.py` has the same tints.
fn rough(
    assets: &AssetServer,
    face: &'static str,
    relief: Option<&'static str>,
    [r, g, b]: [f32; 3],
) -> StandardMaterial {
    let relief = relief.map(|path| assets.load_builder().with_settings(numbers).load(path));
    StandardMaterial {
        base_color: Color::linear_rgb(r, g, b),
        base_color_texture: Some(load_repeating_texture(assets, face)),
        normal_map_texture: relief,
        perceptual_roughness: 0.92,
        reflectance: 0.2,
        ..default()
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    stuff: &Stuff,
    trial: Option<&View>,
) {
    let place = Transform::from_xyz(PLACE.x, level(trial), PLACE.y);
    // Horn, dull by day.
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.47, 0.33),
        perceptual_roughness: 0.4,
        ..default()
    });
    let wall = materials.add(rough(
        assets,
        "textures/ombreval_limestone.png",
        None,
        STONE,
    ));
    let level = level(trial);
    let balance = commands
        .spawn(trade_props::balance(
            BALANCE + Vec3::Y * level,
            place * PIVOT,
        ))
        .id();
    let small = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: FAR_M,
        // From the middle of the mesh, which is near the bridge.
        use_aabb: true,
    };
    for Batch {
        name,
        mesh,
        tangents,
    } in pack().batches
    {
        let swings = name.starts_with(SWINGS);
        let (high, name) = stands(name, trial);
        // Whether it throws a shadow, and whether it is seen from far away.
        let (material, title, shadow, far) = match name {
            "wall" => (&wall, "Tally Bridge walls", true, true),
            "cut" => (&stuff.cut, "Tally Bridge cut stones", false, true),
            "pier" => (&stuff.cut, "Tally Bridge pier", true, true),
            "oak" => (&stuff.oak, "Tally Bridge oak", true, true),
            "plaster" => (&city.plaster, "Tally Bridge plaster", true, true),
            "tile" => (&stuff.tile, "Tally Bridge tiles", true, true),
            "clay" => (&stuff.clay, "Tallage jars", true, false),
            "sack" => (&stuff.sacking, "Tally Bridge sacking", true, false),
            "cloth" => (&city.canvas, "Tally Bridge awning", true, false),
            "rope" => (&city.linen, "Tally Bridge ropes", false, false),
            "iron" => (&city.iron, "Tally Bridge ironwork", false, false),
            "dark" => (&stuff.dark, "Tally Bridge rooms", false, true),
            "glow" => (&glass, "Tally Bridge lantern", false, false),
            other => panic!("no material for {other}"),
        };
        let mesh = mesh.into_mesh();
        let mut batch = commands.spawn((
            Name::new(title),
            Mesh3d(meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents))),
            MeshMaterial3d(material.clone()),
            if swings {
                Transform::default()
            } else {
                Transform::from_xyz(PLACE.x, high, PLACE.y)
            },
        ));
        if swings {
            batch.insert(ChildOf(balance));
        }
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if !far {
            batch.insert(small.clone());
        }
    }
    for (at, lumens, by_day) in LANTERNS {
        commands.spawn((
            Name::new("Lantern of the Tallage"),
            Lantern {
                glass: glass.clone(),
                lumens,
                by_day,
            },
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: 0.0,
                range: 11.0,
                radius: 0.1,
                shadow_maps_enabled: false,
                ..default()
            },
            place * Transform::from_translation(at),
        ));
    }
}
