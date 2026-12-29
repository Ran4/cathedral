//! Gaunt Passage: the covered way under the old Gaunt house, where the salt is unloaded.
//!
//! The lane between that house and Doctor Ferrant's is a metre to three metres wide. The
//! room is cut out of the ground floor of the Gaunt house beside it, and a timber ceiling
//! goes over both. The upper floors and the plan stay as they were, and so does the net
//! that people walk on (`carved.rs`): they keep to the lane, and only the player goes in.
//!
//! The arch to the street in the east has an iron gate that is never open. The way round
//! from the pawnshop to the court behind it has to be long (`tallage.rs`), and this court
//! is at the other end of the lane.
//!
//! `scripts/gaunt` makes the shapes and the pictures. Heights count from the floor of the
//! house, and the lower part of everything follows the ground of the terraced city.

mod solids;
#[cfg(test)]
mod tests;

pub(super) use solids::add as add_solids;

use super::{Building, FacadeOpening, OpeningKind, terrain_trial};
use crate::{materials::load_repeating_texture, smart_actors::WorldClockState};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::{vec2, vec3},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

const HOUSE: &str = "named_gaunt_house";
const NEIGHBOUR: &str = "named_ferrant_house";

/// Where the house above the room begins.
const HEAD: f32 = 3.9;
/// Below the foot of every wall and of its base.
const FOOT: f32 = -1.0;
/// The long wall of the house, over the edge of the room.
const WALL_X: f32 = -157.8;
/// Where the lane is roofed.
const ROOFED_Z: [f32; 2] = [-5.9, 20.7];

/// The walls that the room is open through: the edge of the plan, and from where to where
/// along it. The arches at both ends stand before the first two and hide the cuts.
const CUTS: [(usize, [f32; 2]); 5] = [
    (0, [4.9, 8.6]),
    (3, [4.82, 6.0]),
    (4, [0.0, 9.0]),
    (5, [0.0, 32.0]),
    (6, [0.0, 4.1]),
];
/// Where no window of the ground floor can be: in those walls, behind the arch to the
/// street, and in Ferrant's wall along the room and where the other arch meets it.
const BLIND: [(&str, usize, [f32; 2]); 6] = [
    (HOUSE, 0, [4.8, 11.0]),
    (HOUSE, 4, [0.0, 9.0]),
    (HOUSE, 5, [0.0, 32.0]),
    (HOUSE, 6, [0.0, 9.0]),
    (NEIGHBOUR, 1, [0.0, 26.5]),
    (NEIGHBOUR, 2, [7.0, 8.2]),
];

/// Where the stone of the room stands before Ferrant's plaster, on two sides of his corner. The
/// course of stone that his plaster ends on is prouder than that wall, and came through it.
const CLAD: [(usize, [f32; 2]); 2] = [(0, [16.5, 18.1]), (1, [-0.1, 26.05])];

/// Take away the windows that would look into the room, before anything is built from them.
pub(super) fn wall_up(building: &Building, openings: &mut [Vec<FacadeOpening>]) {
    for (_, edge, [from, to]) in BLIND.iter().filter(|(house, ..)| building.id == *house) {
        openings[*edge].retain(|opening| {
            let half = opening.width * 0.5;
            opening.min_y() > HEAD || opening.along + half < *from || opening.along - half > *to
        });
    }
}

/// Ends the course under the plaster of the house next door where the stone of the room begins.
pub(super) fn stop(building: &Building, stops: &mut [Vec<FacadeOpening>]) {
    if building.id == NEIGHBOUR {
        for (edge, along) in CLAD {
            stops[edge].push(gap(along));
        }
    }
}

/// From where to where along a wall something is left out, from its foot to the rooms above.
fn gap([from, to]: [f32; 2]) -> FacadeOpening {
    FacadeOpening {
        along: (from + to) * 0.5,
        center_y: (HEAD + FOOT) * 0.5,
        width: to - from,
        height: HEAD - FOOT,
        hash: 0,
        kind: OpeningKind::Door,
    }
}

/// The openings of the house with the room and its arches cut out of the walls and the base.
/// Only those two are built from it: a cut has no frame, no leaf and no glass.
pub(super) fn cut(
    building: &Building,
    openings: &[Vec<FacadeOpening>],
) -> Option<Vec<Vec<FacadeOpening>>> {
    if building.id != HOUSE {
        return None;
    }
    let mut cut = openings.to_vec();
    for (edge, along) in CUTS {
        cut[edge].push(gap(along));
    }
    Some(cut)
}

/// The long wall of Doctor Ferrant's house, on the other side of the lane.
fn ferrant_x(z: f32) -> f32 {
    -160.868 + (z + 5.491) * (2.092 / 29.927)
}

/// How high over the street the rain ends in the lane. Beside it the house keeps it out.
pub(crate) fn roof(x: f32, z: f32) -> Option<f32> {
    let left = if z < -5.45 { -161.95 } else { ferrant_x(z) };
    let under = (ROOFED_Z[0]..=ROOFED_Z[1]).contains(&z) && (left..=WALL_X).contains(&x);
    under.then(|| 3.99 + 0.37 * (x - left) / (WALL_X - left))
}

// ------------------------------------------------------------------ what is drawn

/// A standard surface under a roof, with the light that `gaunt.wgsl` tells of.
pub(crate) type Roofed = ExtendedMaterial<StandardMaterial, RoofedExtension>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub(crate) struct RoofedExtension {
    /// The colour of the light of the lanterns.
    #[uniform(100)]
    pub lanterns: Vec4,
    /// The colour of the day in the arch, as much of it as there is now, and how much that is.
    #[uniform(100)]
    pub day: Vec4,
}

impl MaterialExtension for RoofedExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/gaunt.wgsl".into()
    }
}

static PACK: &[u8] = include_bytes!("../../assets/places/gaunt.bin");
const MAGIC: &[u8] = b"GAUNT\x03\0\0";
/// The meshes count from here, in the middle of the room.
const MIDDLE: Vec3 = vec3(-158.0, 0.0, 5.0);
/// Up to here a thing stands on the ground, and from there on it hangs in the house.
const STANDS: [f32; 2] = [1.0, 2.3];

const LANTERN: LinearRgba = LinearRgba::rgb(1.0, 0.78, 0.54);
const DAY: LinearRgba = LinearRgba::rgb(0.74, 0.87, 1.0);
/// Where a lantern burns, its lumens and its reach. `scripts/gaunt/lamps.py` has the same,
/// for the light that is thrown back. The camera is set for the street at noon.
const LANTERNS: [(Vec3, f32, f32); 4] = [
    (vec3(-156.36, 1.98, -3.42), 380_000.0, 9.0),
    (vec3(-160.70, 1.72, -6.86), 420_000.0, 7.0),
    (vec3(-157.42, 2.62, 8.2), 1_600_000.0, 10.0),
    (vec3(-157.62, 2.62, 25.2), 1_200_000.0, 8.0),
];
/// The day that falls in through the arch: from where, to where, and its lumens at noon. It
/// is low, so that the wet floor shines near the arch and not at the feet of who comes.
const DAYLIGHT: (Vec3, Vec3, f32) = (
    vec3(-160.05, 1.10, -15.2),
    vec3(-158.9, 0.0, -9.5),
    2_000_000.0,
);

pub(super) fn install(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Roofed>::default())
        .add_systems(Startup, furnish)
        .add_systems(Update, follow_the_day);
}

/// One mesh of the pack: its name, the corners and the triangles.
struct Batch {
    name: &'static str,
    corners: Vec<Corner>,
    triangles: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Corner {
    place: Vec3,
    normal: Vec3,
    tangent: Vec4,
    picture: Vec2,
    colour: Vec3,
    /// How much of the sky reaches it, and the light that is thrown back.
    light: Vec2,
    /// The light of the day in the arch at noon, in cd/m2.
    day: f32,
}

fn unpack() -> Vec<Batch> {
    const FLOATS: usize = 18;
    assert_eq!(
        &PACK[..MAGIC.len()],
        MAGIC,
        "assets/places/gaunt.bin: git lfs pull?"
    );
    let word = |at: usize| u32::from_le_bytes(PACK[at..at + 4].try_into().unwrap());
    let mut at = MAGIC.len() + 4;
    (0..word(MAGIC.len()))
        .map(|_| {
            let name = std::str::from_utf8(&PACK[at..at + 8]).expect("a name");
            let [corners, triangles] = [at + 8, at + 12].map(|at| word(at) as usize);
            let from = at + 16;
            let to = from + corners * FLOATS * 4;
            at = to + triangles * 12;
            let corner = |raw: &[u8]| {
                let v = |k: usize| f32::from_le_bytes(raw[4 * k..4 * k + 4].try_into().unwrap());
                Corner {
                    place: vec3(v(0), v(1), v(2)),
                    normal: vec3(v(3), v(4), v(5)),
                    tangent: Vec4::new(v(6), v(7), v(8), v(9)),
                    picture: vec2(v(10), v(11)),
                    colour: vec3(v(12), v(13), v(14)),
                    light: vec2(v(15), v(16)),
                    day: v(17),
                }
            };
            Batch {
                name: name.trim_end_matches('\0'),
                corners: PACK[from..to]
                    .chunks_exact(FLOATS * 4)
                    .map(corner)
                    .collect(),
                triangles: (to..at).step_by(4).map(word).collect(),
            }
        })
        .collect()
}

impl Batch {
    /// `rise` is how far the ground at a place lies over the floor of the house.
    fn mesh(&self, rise: impl Fn(Vec2) -> f32) -> Mesh {
        let place = |corner: &Corner| {
            let p = corner.place;
            let share = ((STANDS[1] - p.y) / (STANDS[1] - STANDS[0])).clamp(0.0, 1.0);
            let up = if share > 0.0 {
                share * rise(p.xz())
            } else {
                0.0
            };
            (p + Vec3::Y * up - MIDDLE).to_array()
        };
        let of = &self.corners;
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_indices(Indices::U32(self.triangles.clone()))
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            of.iter().map(place).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            of.iter().map(|c| c.normal.to_array()).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_TANGENT,
            of.iter().map(|c| c.tangent.to_array()).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            of.iter().map(|c| c.picture.to_array()).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_1,
            of.iter().map(|c| c.light.to_array()).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_COLOR,
            // Nothing here is seen through, so the day has the fourth place.
            of.iter()
                .map(|c| c.colour.extend(c.day).to_array())
                .collect::<Vec<_>>(),
        )
    }
}

/// How far the ground of the room lies over the floor of the house. The terrain is asked
/// every half metre: it bends less than a millimetre from one of those places to the next.
struct Rise {
    heights: Vec<f32>,
}

impl Rise {
    const FROM: Vec2 = vec2(-168.0, -17.0);
    const SIZE: [usize; 2] = [28, 92];
    const PACE: f32 = 0.5;

    fn of(ground: impl Fn(Vec2) -> f32) -> Self {
        let place = |k: usize| vec2((k % Self::SIZE[0]) as f32, (k / Self::SIZE[0]) as f32);
        let places = (0..Self::SIZE[0] * Self::SIZE[1]).map(place);
        Self {
            heights: places
                .map(|p| ground(Self::FROM + p * Self::PACE))
                .collect(),
        }
    }

    fn at(&self, plan: Vec2) -> f32 {
        let last = vec2(Self::SIZE[0] as f32 - 1.001, Self::SIZE[1] as f32 - 1.001);
        let p = ((plan - Self::FROM) / Self::PACE).clamp(Vec2::ZERO, last);
        let (i, j) = (p.x as usize, p.y as usize);
        let (s, t) = (p.x.fract(), p.y.fract());
        let h = |i: usize, j: usize| self.heights[j * Self::SIZE[0] + i];
        let near = h(i, j) + (h(i + 1, j) - h(i, j)) * s;
        let far = h(i, j + 1) + (h(i + 1, j + 1) - h(i, j + 1)) * s;
        near + (far - near) * t
    }
}

/// A picture that is no colour.
fn numbers(assets: &AssetServer, path: &'static str) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler
                .set_address_mode(ImageAddressMode::Repeat)
                .set_anisotropic_filter(8);
            settings.sampler = ImageSampler::Descriptor(sampler);
        })
        .load(path)
}

/// The surface of a batch, by its name in the pack, and what the batch is called here.
fn surface(assets: &AssetServer, name: &str) -> (StandardMaterial, &'static str) {
    let colours = |path: &'static str| Some(load_repeating_texture(assets, path));
    let relief = |path: &'static str| Some(numbers(assets, path));
    let plain = |rough: f32, shine: f32| StandardMaterial {
        perceptual_roughness: rough,
        reflectance: shine,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    match name {
        "salt" => (
            StandardMaterial {
                base_color_texture: colours("textures/gaunt_salt_wall.ktx2"),
                normal_map_texture: relief("textures/gaunt_salt_wall_relief.ktx2"),
                ..plain(0.93, 0.25)
            },
            "Gaunt Passage salt wall",
        ),
        "stone" => (
            StandardMaterial {
                base_color_texture: colours("textures/gaunt_stone.ktx2"),
                normal_map_texture: relief("textures/gaunt_stone_relief.ktx2"),
                ..plain(0.92, 0.25)
            },
            "Gaunt Passage masonry",
        ),
        // The wall of the house goes on round the arches, so this is as `create_materials`
        // has its stone. The corners have the colour of the house.
        "field" => (
            StandardMaterial {
                base_color: Color::srgb(0.72, 0.69, 0.65),
                base_color_texture: colours("textures/ombreval_fieldstone.png"),
                ..plain(0.91, 0.28)
            },
            "Gaunt Passage outer wall",
        ),
        "floor" => (
            StandardMaterial {
                base_color_texture: colours("textures/gaunt_floor.ktx2"),
                normal_map_texture: relief("textures/gaunt_floor_relief.ktx2"),
                metallic_roughness_texture: relief("textures/gaunt_floor_wet.ktx2"),
                // By the openings it has the blue of the sky.
                base_color: Color::linear_rgb(1.0, 0.94, 0.85),
                ..plain(1.0, 0.4)
            },
            "Gaunt Passage setts",
        ),
        "timber" => (
            StandardMaterial {
                base_color_texture: colours("textures/ombreval_timber.png"),
                ..plain(0.86, 0.25)
            },
            "Gaunt Passage timber",
        ),
        "slate" => (
            StandardMaterial {
                base_color: Color::srgb(0.72, 0.75, 0.78),
                base_color_texture: colours("textures/ombreval_slate.png"),
                ..plain(0.8, 0.28)
            },
            "Gaunt Passage slates",
        ),
        "cloth" => (
            StandardMaterial {
                base_color_texture: colours("textures/ombreval_canvas.png"),
                ..plain(0.95, 0.15)
            },
            "Gaunt Passage sacks",
        ),
        "plain" => (plain(0.55, 0.4), "Gaunt Passage salt"),
        "iron" => (plain(0.75, 0.4), "Gaunt Passage ironwork"),
        "glass" => (
            StandardMaterial {
                base_color: Color::linear_rgb(0.02, 0.015, 0.01),
                emissive: LinearRgba::rgb(9.0, 4.4, 1.3),
                ..plain(0.4, 0.1)
            },
            "Gaunt Passage lantern glass",
        ),
        _ => panic!("no surface is called {name}"),
    }
}

fn furnish(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Roofed>>,
    view: Option<Res<terrain_trial::View>>,
) {
    let lift = view.as_ref().map_or(0.0, |view| view.town_lift(HOUSE));
    let rise = view.map(|view| Rise::of(|at| view.ground(at) - lift));
    let up = Vec3::Y * lift;
    for batch in unpack() {
        let (base, name) = surface(&assets, batch.name);
        // The walls and the roof keep the sun out. All else is in their shade.
        let casts = matches!(batch.name, "stone" | "field" | "slate");
        let far = if casts { 420.0 } else { 150.0 };
        // The wall of the house is lifted as one, and this goes on in it.
        let bends = batch.name != "field";
        let rise = rise.as_ref().filter(|_| bends);
        let mut part = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(batch.mesh(|at| rise.map_or(0.0, |rise| rise.at(at))))),
            MeshMaterial3d(materials.add(Roofed {
                base,
                extension: RoofedExtension {
                    lanterns: LANTERN.to_vec4(),
                    day: DAY.to_vec4(),
                },
            })),
            Transform::from_translation(MIDDLE + up),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: far..far + 20.0,
                use_aabb: false,
            },
        ));
        if !casts {
            part.insert(NotShadowCaster);
        }
    }
    for (at, lumens, range) in LANTERNS {
        commands.spawn((
            Name::new("Gaunt Passage lantern"),
            PointLight {
                color: LANTERN.into(),
                intensity: lumens,
                range,
                radius: 0.06,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(at + up),
        ));
    }
    let (from, to, lumens) = DAYLIGHT;
    commands.spawn((
        Name::new("Daylight in the Gaunt arch"),
        Daylight,
        SpotLight {
            color: DAY.into(),
            intensity: lumens,
            range: 20.0,
            radius: 0.3,
            inner_angle: 0.35,
            outer_angle: 0.85,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(from + up).looking_at(to + up, Vec3::Y),
    ));
}

#[derive(Component)]
struct Daylight;

/// How much of the noon is left. The clock keeps a twentieth at night, for the streets.
fn day(clock: Option<&WorldClockState>) -> f32 {
    let bright = clock
        .filter(|clock| clock.present)
        .map_or(1.0, |clock| clock.brightness as f32);
    (((bright - 0.05) / 0.95).clamp(0.0, 1.0) * 64.0).round() / 64.0
}

fn follow_the_day(
    clock: Option<Res<WorldClockState>>,
    mut lights: Query<&mut SpotLight, With<Daylight>>,
    surfaces: Query<&MeshMaterial3d<Roofed>>,
    mut materials: ResMut<Assets<Roofed>>,
) {
    let share = day(clock.as_deref());
    for mut light in &mut lights {
        let lumens = DAYLIGHT.2 * share;
        if light.intensity == lumens {
            continue;
        }
        light.intensity = lumens;
        for surface in &surfaces {
            if let Some(mut material) = materials.get_mut(&surface.0) {
                material.extension.day = DAY.to_vec4() * share;
            }
        }
    }
}
