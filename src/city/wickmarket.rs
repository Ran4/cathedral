//! The Wickmarket: the chandlers' square, with the gate that one comes in by, the pound-house,
//! the row of workshops, the bridge between them and the stalls.
//!
//! `scripts/wickmarket` makes the form and packs it with its solids and its lights. The square
//! is level in both cities, so all of it stands on one height. Its paving, the houses round it,
//! the cistern, the awning over the bread and the lamps of the lamplighter are the city's own.
//!
//! The streets were baked when this was open ground, and they stay as they were. Whatever stops
//! a body stands clear of every way over the square and of everybody's place on it
//! (`tests.rs`). The lower floors of the pound-house and of the near end of the row are open.

#[cfg(test)]
pub(super) mod tests;

use super::{CityMaterials, CollisionWorld, MeshData, smoke, terrain_trial::View};
use crate::{
    materials::load_repeating_texture, smart_actors::WorldClockState, weather::WetResponse,
};
use bevy::{
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::{Rect, vec2, vec3},
    prelude::*,
};

/// The middle of the square. The form counts from here.
const PLACE: Vec2 = vec2(-17.5, 248.5);
/// Candles, ropes and irons are gone where nobody can tell them any more.
const FAR_M: std::ops::Range<f32> = 95.0..110.0;

/// What stands elsewhere in the city that climbs: from where, how high, and how far away. It
/// goes up or down with the street there. The stall before the great stair goes with its solid
/// (`terrain_trial/stalls.rs`), the bench under the gate and its fire stand in from the rail
/// along the edge of the street, and the booth at the gate only goes down with the street.
const MOVED: [(Rect, f32, Vec2); 3] = [
    (area([-14.2, 224.2], [-6.9, 229.6]), 3.6, vec2(5.972, 0.016)),
    (area([-22.2, 274.2], [-20.6, 277.68]), 1.75, vec2(1.05, 0.0)),
    (area([-12.38, 276.1], [-10.22, 277.78]), 3.6, Vec2::ZERO),
];

/// A roof that keeps the rain off: its middle, half its size, how it is turned about Y in
/// degrees, and its height over the street.
struct Roof(Vec2, Vec2, f32, f32);

const ROOFS: [Roof; 7] = [
    // The pound-house, which stands askew, and both houses of the row with their awnings.
    Roof(vec2(-4.2, 235.3), vec2(5.2, 5.3), -28.0, 18.5),
    Roof(vec2(-29.55, 240.6), vec2(6.05, 4.7), 0.0, 14.5),
    Roof(vec2(-32.8, 251.9), vec2(6.2, 6.4), 0.0, 16.5),
    // The gate, the roof over the bench that leans on it, and the dipping house in the corner.
    Roof(vec2(-17.5, 281.1), vec2(5.3, 4.1), 0.0, 10.5),
    Roof(vec2(-21.15, 275.6), vec2(1.65, 1.9), 0.0, 3.3),
    Roof(vec2(-25.5, 271.4), vec2(3.2, 3.0), 0.0, 16.0),
    // The shelter over the kettle behind the row.
    Roof(vec2(-34.45, 260.9), vec2(2.75, 2.0), 0.0, 3.6),
];

static PACK: &[u8] = include_bytes!("../../assets/places/wickmarket.bin");
const MAGIC: &[u8] = b"WICKMKT2";
/// The largest colour of a corner.
const BRIGHT: f32 = 4.0;

/// The glass of the windows and the lanterns when the candles behind it burn.
const GLOW: LinearRgba = LinearRgba::rgb(3.4, 1.6, 0.46);
/// A lantern, and a fire of embers under a kettle.
const LANTERN: f32 = 900_000.0;
const FIRE: f32 = 420_000.0;

const fn area(min: [f32; 2], max: [f32; 2]) -> Rect {
    Rect {
        min: vec2(min[0], min[1]),
        max: vec2(max[0], max[1]),
    }
}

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

/// Where a light is, how far it reaches, how strong it is, and whether it burns by day too.
struct Light {
    at: Vec3,
    reach: f32,
    strong: f32,
    fire: bool,
}

struct Pack {
    batches: Vec<Batch>,
    solids: Vec<Solid>,
    lights: Vec<Light>,
    /// Where smoke comes out, and how much: 1 is a chimney, and less the steam of a kettle.
    flues: Vec<(Vec3, f32)>,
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
    assert_eq!(magic, MAGIC, "assets/places/wickmarket.bin: git lfs pull?");
    let [batches, solids, lights, flues] = std::array::from_fn(|_| rest.word());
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
    let lights = rest.floats::<6>(lights).into_iter();
    let lights = lights.map(|[x, y, z, reach, strong, fire]| Light {
        at: vec3(x, y, z),
        reach,
        strong,
        fire: fire > 0.5,
    });
    let lights = lights.collect();
    let flues = rest.floats::<4>(flues).into_iter();
    let flues = flues.map(|[x, y, z, size]| (vec3(x, y, z), size));
    let flues = flues.collect();
    assert!(
        rest.0.is_empty(),
        "assets/places/wickmarket.bin is too long"
    );
    Pack {
        batches,
        solids,
        lights,
        flues,
    }
}

/// How far something is moved that stands here in the level city, with the height of the street
/// there over that of the square.
fn moved(trial: Option<&View>, x: f32, y: f32, z: f32) -> Vec3 {
    let Some(view) = trial else {
        return Vec3::ZERO;
    };
    let at = PLACE + vec2(x, z);
    let found = MOVED
        .iter()
        .find(|(area, top, _)| area.contains(at) && y < *top);
    found.map_or(Vec3::ZERO, |(area, _, by)| {
        let there = area.center() + *by;
        vec3(by.x, view.ground(there) - view.ground(PLACE), by.y)
    })
}

/// The stalls that are drawn here and not by `market_stalls.rs`. Their solids stay with the plan.
pub(super) fn draws(fixture: &str) -> bool {
    fixture.starts_with("wick_fixture_") || fixture == "osanne_vells_stall"
}

/// How high over the street the rain ends.
pub(crate) fn roof(x: f32, z: f32) -> Option<f32> {
    let mut roofs = ROOFS.iter();
    let found = roofs.find(|Roof(middle, half, turn, _)| {
        let (sin, cos) = turn.to_radians().sin_cos();
        let from = vec2(x, z) - *middle;
        let own = vec2(from.x * cos - from.y * sin, from.x * sin + from.y * cos);
        own.abs().cmple(*half).all()
    });
    found.map(|roof| roof.3)
}

/// The hearths of the houses and the kettles, for the smoke. Only a seed that four divides is
/// lit.
pub(super) fn chimneys(trial: Option<&View>) -> impl Iterator<Item = smoke::ChimneyAnchor> {
    let level = trial.map_or(0.0, |view| view.ground(PLACE));
    let flues = pack().flues.into_iter().enumerate();
    flues.map(move |(k, (top, size))| {
        let by = moved(trial, top.x, top.y, top.z);
        smoke::ChimneyAnchor {
            top: top + by + vec3(PLACE.x, level, PLACE.y),
            seed: super::stable_hash(&format!("smoke-wickmarket-{k}")) & !3,
            early: size < 1.0,
            cold: false,
            size,
        }
    })
}

/// The glass that the evening lights, and every lantern with how strong it is.
#[derive(Resource)]
struct Glass(Handle<StandardMaterial>);

#[derive(Component)]
struct Lantern(f32);

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, burn);
}

/// How high the flames are. They are lit as the sun leaves the street, and go out when it is
/// back.
fn flame(clock: Option<&WorldClockState>) -> f32 {
    let Some(clock) = clock.filter(|clock| clock.present) else {
        return 0.0;
    };
    let t = ((0.75 - clock.brightness as f32) / 0.35).clamp(0.0, 1.0);
    // In steps that nobody sees, so that the material is not made anew with every frame.
    (t * t * (3.0 - 2.0 * t) * 32.0).round() / 32.0
}

fn burn(
    clock: Option<Res<WorldClockState>>,
    glass: Option<Res<Glass>>,
    palette: Option<ResMut<Assets<StandardMaterial>>>,
    mut lanterns: Query<(&Lantern, &mut PointLight)>,
    mut last: Local<Option<f32>>,
) {
    let (Some(glass), Some(mut palette)) = (glass, palette) else {
        return;
    };
    let flame = flame(clock.as_deref());
    if *last == Some(flame) {
        return;
    }
    let Some(mut glass) = palette.get_mut(&glass.0) else {
        return;
    };
    glass.emissive = GLOW * flame;
    for (Lantern(strong), mut light) in &mut lanterns {
        light.intensity = LANTERN * strong * flame;
    }
    *last = Some(flame);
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

/// The surfaces of this square. The oak and the dressed stone are those of Coswald's Yard, and
/// the rubble is that of the Ilvane.
pub(super) struct Stuff {
    oak: Handle<StandardMaterial>,
    plaster: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    rubble: Handle<StandardMaterial>,
    tile: Handle<StandardMaterial>,
    wicker: Handle<StandardMaterial>,
    wax: Handle<StandardMaterial>,
    pane: Handle<StandardMaterial>,
    lit: Handle<StandardMaterial>,
    ember: Handle<StandardMaterial>,
    spill: Handle<StandardMaterial>,
}

impl Stuff {
    pub(super) fn new(assets: &AssetServer, materials: &mut Assets<StandardMaterial>) -> Self {
        // The tints bring them to the colours of the old picture, and `look.py` has the same.
        let rough = |face, relief: Option<&'static str>, [r, g, b]: [f32; 3]| StandardMaterial {
            base_color: Color::linear_rgb(r, g, b),
            base_color_texture: Some(load_repeating_texture(assets, face)),
            normal_map_texture: relief
                .map(|path| assets.load_builder().with_settings(numbers).load(path)),
            perceptual_roughness: 0.92,
            reflectance: 0.2,
            ..default()
        };
        // Horn and old glass, dull by day.
        let glass = |[r, g, b]: [f32; 3]| StandardMaterial {
            base_color: Color::linear_rgb(r, g, b),
            perceptual_roughness: 0.3,
            reflectance: super::GLASS_REFLECTANCE,
            ..default()
        };
        Self {
            oak: materials.add(rough(
                "textures/coswald_oak.ktx2",
                Some("textures/coswald_oak_relief.ktx2"),
                [0.78, 0.80, 0.86],
            )),
            plaster: materials.add(rough(
                "textures/wickmarket_plaster.ktx2",
                Some("textures/wickmarket_plaster_relief.ktx2"),
                [0.95, 0.94, 0.95],
            )),
            stone: materials.add(rough(
                "textures/coswald_stone.ktx2",
                Some("textures/coswald_stone_relief.ktx2"),
                [0.56, 0.555, 0.57],
            )),
            rubble: materials.add(rough(
                "textures/ilvane_rubble.ktx2",
                Some("textures/ilvane_rubble_relief.ktx2"),
                [0.80, 0.80, 0.82],
            )),
            // As the other roofs: a smooth one shines white against the sun.
            tile: materials.add(StandardMaterial {
                reflectance: 0.1,
                ..rough(
                    "textures/wickmarket_tile.ktx2",
                    Some("textures/wickmarket_tile_relief.ktx2"),
                    [0.86, 0.88, 0.92],
                )
            }),
            wicker: materials.add(rough("textures/wickmarket_wicker.ktx2", None, [0.8; 3])),
            wax: materials.add(StandardMaterial {
                base_color: Color::linear_rgb(0.80, 0.80, 0.80),
                perceptual_roughness: 0.42,
                reflectance: 0.25,
                ..default()
            }),
            pane: materials.add(glass([0.012, 0.016, 0.022])),
            lit: materials.add(glass([0.030, 0.028, 0.026])),
            ember: materials.add(StandardMaterial {
                base_color: Color::linear_rgb(1.0, 0.42, 0.10),
                emissive: LinearRgba::rgb(5.0, 1.7, 0.32),
                perceptual_roughness: 0.9,
                ..default()
            }),
            // It thins out over the paving.
            spill: materials.add(StandardMaterial {
                perceptual_roughness: 0.7,
                alpha_mode: AlphaMode::Blend,
                ..rough("textures/wickmarket_spill.ktx2", None, [0.85; 3])
            }),
        }
    }

    /// They show the sky by day. By night there is only the light of the shade, and they would
    /// be blue.
    pub(super) fn glass(&self) -> [&Handle<StandardMaterial>; 2] {
        [&self.pane, &self.lit]
    }

    /// What the rain does to them.
    pub(super) fn wet(&self) -> [(Handle<StandardMaterial>, WetResponse); 2] {
        [
            (self.oak.clone(), WetResponse::TIMBER),
            (self.tile.clone(), WetResponse::ROOF),
        ]
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &Stuff,
    collision_world: &mut CollisionWorld,
    trial: Option<&View>,
) {
    let level = trial.map_or(0.0, |view| view.ground(PLACE));
    let place = Transform::from_xyz(PLACE.x, level, PLACE.y);
    let Pack {
        batches,
        solids,
        lights,
        ..
    } = pack();
    for solid in solids {
        let count = solid.ring.len() as f32;
        let middle = solid.ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / count;
        let by = moved(trial, middle.x, solid.low, middle.y);
        let ring = solid.ring.iter();
        let ring: Vec<_> = ring
            .map(|&[x, z]| [PLACE.x + x + by.x, PLACE.y + z + by.z])
            .collect();
        let up = level + by.y;
        collision_world.add_convex_prism(&ring, solid.low + up, solid.high + up);
    }
    let small = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: FAR_M,
        use_aabb: true,
    };
    for Batch {
        name,
        mut mesh,
        tangents,
    } in batches
    {
        if trial.is_some() {
            for corner in &mut mesh.positions {
                let [x, y, z] = *corner;
                *corner = (Vec3::from(*corner) + moved(trial, x, y, z)).to_array();
            }
        }
        // Whether it throws a shadow, and whether it is seen from far away. Ropes, candles and
        // irons are finer than the grain of the shadow map.
        let (material, title, shadow, far) = match name {
            "oak" => (&stuff.oak, "Wickmarket oak", true, true),
            "plaster" => (&stuff.plaster, "Wickmarket plaster", true, true),
            "stone" => (&stuff.stone, "Wickmarket dressed stones", true, true),
            "rubble" => (&stuff.rubble, "Wickmarket walls", true, true),
            "tile" => (&stuff.tile, "Wickmarket tiles", true, true),
            "cloth" => (&city.canvas, "Wickmarket awnings", true, true),
            "wicker" => (&stuff.wicker, "Wickmarket baskets", false, false),
            "wax" => (&stuff.wax, "Wickmarket candles", false, false),
            "rope" => (&city.linen, "Wickmarket ropes", false, false),
            "iron" => (&city.iron, "Wickmarket ironwork", false, false),
            "pane" => (&stuff.pane, "Wickmarket dark windows", false, true),
            "lit" => (&stuff.lit, "Wickmarket windows and lanterns", false, true),
            "glow" => (&stuff.ember, "Wickmarket embers", false, false),
            "spill" => (&stuff.spill, "Wickmarket spilt wax", false, false),
            other => panic!("no material for {other}"),
        };
        let mesh = mesh.into_mesh();
        let mesh = mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
        let mut batch = commands.spawn((
            Name::new(title),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            place,
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if !far {
            batch.insert(small.clone());
        }
    }
    commands.insert_resource(Glass(stuff.lit.clone()));
    for light in lights {
        let mut lamp = commands.spawn((
            Name::new(if light.fire {
                "Wickmarket fire"
            } else {
                "Wickmarket lantern light"
            }),
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: if light.fire { FIRE * light.strong } else { 0.0 },
                range: light.reach,
                radius: 0.1,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(
                place.translation + light.at + moved(trial, light.at.x, light.at.y, light.at.z),
            ),
        ));
        if !light.fire {
            lamp.insert(Lantern(light.strong));
        }
    }
}
