//! The Tally Bridge over the Cut, with the toll tower at its north end and the lofts on the face
//! of the bonded warehouse, and the great balance of the Tallage with its house and the goods
//! that wait for it.
//!
//! `scripts/tally` makes the form and packs it with its solids. The ground under all of it is
//! level in both cities, so it stands on one height.
//!
//! The streets were baked when the bridge was a floor in the air, and they stay as they were.
//! The pier stands where a stall was, and the tower and the goods where nobody walks
//! (`tests.rs`). The way along the toll-house goes through under the tower, and so does the one
//! from the bridge to its door.

#[cfg(test)]
pub(super) mod tests;

use super::{
    Building, CityMaterials, CollisionWorld, FacadeOpening, MeshData, OpeningKind, smoke,
    stable_hash, terrain_trial::View, trade_props,
};
use crate::{materials::load_repeating_texture, smart_actors::WorldClockState};
use bevy::{
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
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
    ([-233.2, 68.15, -204.9, 75.2], [13.6, 16.7]),
    ([-205.6, 66.4, -198.7, 79.9], [17.3, 20.2]),
    ([-199.4, 65.7, -191.4, 80.5], [15.4, 18.4]),
];
/// Where the tower stands before the toll-house: the posts and the hood of its arcade stop there.
const TOWER_Z: [f32; 2] = [66.6, 79.7];
/// Where the lofts hide the wall of the warehouse, and from what height.
const LOFTS_Z: [f32; 2] = [49.4, 69.2];
const LOFTS_Y: f32 = 4.0;
/// The mouths of the chimneys, from [`PLACE`].
const CHIMNEYS: [Vec3; 3] = [
    vec3(-14.6, 19.0, -1.475),
    vec3(3.4, 18.8, -2.125),
    vec3(13.8, 21.9, 3.8),
];
/// The lanterns that give light: in the hall under the tower, in the house of the balance, and on
/// the corner of the lofts. How bright each is, in lumens.
const LANTERNS: [(Vec3, f32); 3] = [
    (vec3(12.0, 2.55, 0.1), 900_000.0),
    (vec3(7.0, 1.85, -40.15), 500_000.0),
    (vec3(-16.45, 3.85, -5.3), 700_000.0),
];
const GLOW: LinearRgba = LinearRgba::rgb(7.0, 3.6, 1.1);
/// The balance of the plan stands in the way over the square. This one is a few steps from there,
/// and its arm hangs here, from [`PLACE`]. It still swings for what is weighed at the old place.
const BALANCE: Vec3 = vec3(-214.2, 0.0, 45.5);
const PIVOT: Vec3 = vec3(-0.4, 4.55, -32.5);
/// What the names of the parts that swing begin with.
const SWINGS: &str = "a_";
/// Small things are gone where the haze has them.
const FAR_M: std::ops::Range<f32> = 190.0..220.0;

static PACK: &[u8] = include_bytes!("../../assets/places/tally.bin");
const MAGIC: &[u8] = b"TALLY001";
/// The largest colour of a corner.
const BRIGHT: f32 = 4.0;

/// An upright prism with a convex plan.
struct Solid {
    ring: Vec<[f32; 2]>,
    low: f32,
    high: f32,
}

/// The mesh of one material.
struct Batch {
    name: &'static str,
    mesh: MeshData,
    tangents: Vec<[f32; 4]>,
}

struct Pack {
    batches: Vec<Batch>,
    solids: Vec<Solid>,
}

/// What is left of the pack to read.
struct Rest(&'static [u8]);

impl Rest {
    fn bytes(&mut self, count: usize) -> &'static [u8] {
        let (part, after) = self.0.split_at(count);
        self.0 = after;
        part
    }

    fn word(&mut self) -> usize {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap()) as usize
    }

    fn floats<const N: usize>(&mut self, count: usize) -> Vec<[f32; N]> {
        let float = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
        let rows = self.bytes(count * N * 4).chunks_exact(N * 4);
        rows.map(|row| std::array::from_fn(|k| float(&row[4 * k..4 * k + 4])))
            .collect()
    }

    /// Four small numbers to a corner, each a byte.
    fn quads<T>(&mut self, count: usize, read: impl Fn([u8; 4]) -> T) -> Vec<T> {
        let rows = self.bytes(count * 4).chunks_exact(4);
        rows.map(|row| read(row.try_into().unwrap())).collect()
    }
}

/// A direction and a hand, from -127 to 127.
fn way(b: [u8; 4]) -> [f32; 4] {
    let [x, y, z, hand] = b.map(|b| f32::from(i8::from_le_bytes([b])));
    let way = vec3(x, y, z).normalize_or(Vec3::Y);
    way.extend(hand.signum()).to_array()
}

fn pack() -> Pack {
    let mut rest = Rest(PACK);
    let magic = rest.bytes(MAGIC.len());
    assert_eq!(magic, MAGIC, "assets/places/tally.bin: git lfs pull?");
    let [batches, solids] = std::array::from_fn(|_| rest.word());
    let batches = (0..batches).map(|_| {
        let name = std::str::from_utf8(rest.bytes(8)).unwrap();
        let [corners, indices] = std::array::from_fn(|_| rest.word());
        let positions = rest.floats(corners);
        let normals = rest.quads(corners, |b| {
            let [x, y, z, _] = way(b);
            [x, y, z]
        });
        let tangents = rest.quads(corners, way);
        let uvs = rest.floats(corners);
        let colors = rest.quads(corners, |b| b.map(|b| f32::from(b) * (BRIGHT / 255.0)));
        let indices = (0..indices).map(|_| rest.word() as u32).collect();
        Batch {
            name: name.trim_end_matches('\0'),
            mesh: MeshData {
                positions,
                normals,
                uvs,
                colors,
                indices,
                ..default()
            },
            tangents,
        }
    });
    let batches = batches.collect();
    let solids = (0..solids).map(|_| {
        let corners = rest.word();
        let [low, high] = rest.floats(1)[0];
        Solid {
            ring: rest.floats(corners),
            low,
            high,
        }
    });
    let solids = solids.collect();
    assert!(rest.0.is_empty(), "assets/places/tally.bin is too long");
    Pack { batches, solids }
}

fn level(trial: Option<&View>) -> f32 {
    trial.map_or(0.0, |view| view.town_lift(HOUSE))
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

/// A relief is numbers and no colour. Read as a colour, every face leans down and gets no sun.
fn numbers(settings: &mut ImageLoaderSettings) {
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler
        .set_address_mode(ImageAddressMode::Repeat)
        .set_anisotropic_filter(8);
    settings.sampler = ImageSampler::Descriptor(sampler);
    settings.is_srgb = false;
}

/// A light of the evening, with the glass that glows round it.
#[derive(Component)]
struct Lantern {
    glass: Handle<StandardMaterial>,
    lumens: f32,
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
        light.intensity = lantern.lumens * flame;
        if let Some(mut glass) = palette.get_mut(&lantern.glass) {
            glass.emissive = GLOW * flame;
        }
        *last = Some(flame);
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    trial: Option<&View>,
) {
    let place = Transform::from_xyz(PLACE.x, level(trial), PLACE.y);
    // Horn, dull by day.
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.47, 0.33),
        perceptual_roughness: 0.4,
        ..default()
    });
    let mut own =
        |face: &'static str, bumps: Option<&'static str>, [r, g, b]: [f32; 3], shine: f32| {
            let bumps = bumps.map(|path| assets.load_builder().with_settings(numbers).load(path));
            materials.add(StandardMaterial {
                base_color: Color::linear_rgb(r, g, b),
                base_color_texture: Some(load_repeating_texture(assets, face)),
                normal_map_texture: bumps,
                perceptual_roughness: 0.92,
                reflectance: shine,
                ..default()
            })
        };
    // `scripts/tally/look.py` has the same tints.
    let stone = [0.60, 0.58, 0.57];
    let wall = own(
        "textures/sluice_stone.ktx2",
        Some("textures/sluice_stone_relief.ktx2"),
        stone,
        0.2,
    );
    let cut = own("textures/sluice_block.ktx2", None, stone, 0.2);
    let oak = own(
        "textures/coswald_oak.ktx2",
        Some("textures/coswald_oak_relief.ktx2"),
        [0.78, 0.82, 0.90],
        0.2,
    );
    // As the other roofs: a smooth one shines white against the sun.
    let tile = own(
        "textures/coswald_tile.ktx2",
        Some("textures/coswald_tile_relief.ktx2"),
        [0.62, 0.72, 0.82],
        0.1,
    );
    let dark = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.08, 0.07, 0.06),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    });
    // Hides, horn and burnt clay: the colour is in the corners.
    let plain = materials.add(StandardMaterial {
        perceptual_roughness: 0.75,
        reflectance: 0.25,
        ..default()
    });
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
        // Whether it throws a shadow, and whether it is seen from far away.
        let swings = name.strip_prefix(SWINGS);
        let (material, title, shadow, far) = match swings.unwrap_or(name) {
            "wall" => (&wall, "Tally Bridge walls", true, true),
            "cut" => (&cut, "Tally Bridge cut stones", true, true),
            "oak" => (&oak, "Tally Bridge oak", true, true),
            "plaster" => (&city.plaster, "Tally Bridge plaster", true, true),
            "tile" => (&tile, "Tally Bridge tiles", true, true),
            "slate" => (&city.slate, "Tallage slates", true, true),
            "plain" => (&plain, "Tallage oxen and jars", true, false),
            "sack" => (&city.linen, "Tally Bridge sacking", true, false),
            "cloth" => (&city.canvas, "Tally Bridge awning", true, false),
            "rope" => (&city.linen, "Tally Bridge ropes", false, false),
            "iron" => (&city.iron, "Tally Bridge ironwork", false, false),
            "dark" => (&dark, "Tally Bridge rooms", false, true),
            "glow" => (&glass, "Tally Bridge lantern", false, false),
            other => panic!("no material for {other}"),
        };
        let mesh = mesh.into_mesh();
        let mut batch = commands.spawn((
            Name::new(title),
            Mesh3d(meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents))),
            MeshMaterial3d(material.clone()),
            if swings.is_some() {
                Transform::default()
            } else {
                place
            },
        ));
        if swings.is_some() {
            batch.insert(ChildOf(balance));
        }
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if !far {
            batch.insert(small.clone());
        }
    }
    for (at, lumens) in LANTERNS {
        commands.spawn((
            Name::new("Lantern of the Tallage"),
            Lantern {
                glass: glass.clone(),
                lumens,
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
