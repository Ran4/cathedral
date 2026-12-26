//! The Wickmarket: the chandlers' square, with the gate that one comes in by, the pound-house,
//! the row of workshops, the bridge between them and the stalls.
//!
//! `scripts/wickmarket` makes the form and packs it with its solids and its lights. The square
//! is level in both cities, so all of it stands on one height. Its paving, the houses round it,
//! the cistern, the awning over the bread and the lamps of the lamplighter are the city's own.
//!
//! The wares are most of its corners, and a candle is as thick as a finger. They are in groups, a
//! stall or a heap to each, and a group that is far off is drawn in a simple form.
//!
//! Whatever stops a body stands clear of every way over the square and of everybody's place on it
//! (`tests.rs`). The streets go round it, so they have to be baked anew when it moves. The lower
//! floors of the pound-house and of the near end of the row are open.

#[cfg(test)]
pub(super) mod tests;

use super::{
    CityMaterials, CollisionWorld,
    afar::near_and_far,
    pack::{self, Batch, Pack, Solid, numbers},
    smoke,
    terrain_trial::View,
};
use crate::{
    materials::load_repeating_texture, smart_actors::WorldClockState, weather::WetResponse,
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{Rect, vec2, vec3},
    prelude::*,
};

/// The middle of the square. The form counts from here.
const PLACE: Vec2 = vec2(-17.5, 248.5);
/// Candles, ropes and irons are gone where nobody can tell them any more.
const FAR_M: f32 = 100.0;
/// Nearer than this every candle is round. From here on a thin one is a pixel or two broad, and
/// the simple form of any ware is nowhere more than such a pixel off (`COARSE` in `works.py`).
const NEAR_M: f32 = 12.0;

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

const ROOFS: [Roof; 9] = [
    // The pound-house, which stands askew, and both houses of the row with their awnings.
    Roof(vec2(-4.2, 235.3), vec2(5.2, 5.3), -28.0, 18.5),
    Roof(vec2(-29.55, 240.6), vec2(6.05, 4.7), 0.0, 14.5),
    Roof(vec2(-32.8, 251.9), vec2(6.2, 6.4), 0.0, 16.5),
    // The gate, the roof over the bench that leans on it, and the dipping house in the corner.
    Roof(vec2(-17.5, 281.1), vec2(5.3, 4.1), 0.0, 10.5),
    Roof(vec2(-21.15, 275.6), vec2(1.65, 1.9), 0.0, 3.3),
    Roof(vec2(-25.5, 271.4), vec2(3.2, 3.0), 0.0, 13.4),
    // The shelter over the kettle behind the row.
    Roof(vec2(-34.45, 260.9), vec2(2.75, 2.0), 0.0, 3.6),
    // The two houses on the eastern side.
    Roof(vec2(-6.6, 262.75), vec2(3.1, 3.1), 0.0, 13.5),
    Roof(vec2(-1.0, 262.55), vec2(2.95, 2.5), 0.0, 9.9),
];

static PACK: &[u8] = include_bytes!("../../assets/places/wickmarket.bin");
const MAGIC: &[u8] = b"WICKMKT4";
/// The lights, the flues and the groups of wares, which `scripts/wickmarket/pack.py` writes beside
/// it.
const LIGHTS: &str = include_str!("../../assets/places/wickmarket.tsv");

/// The glass of the windows and the lanterns when the candles behind it burn.
pub(super) const GLOW: LinearRgba = LinearRgba::rgb(3.4, 1.6, 0.46);
/// A lantern, and a fire of embers under a kettle. By night the fires are fed, and give this
/// many times as much on top.
pub(super) const LANTERN: f32 = 3_000_000.0;
const FIRE: f32 = 420_000.0;
const FED: f32 = 3.5;
/// The light of wax. On the stone of the street it is the gold of the old picture. A redder one
/// makes that stone look like copper.
pub(super) const WAXLIGHT: Color = Color::srgb(1.0, 0.78, 0.47);

const fn area(min: [f32; 2], max: [f32; 2]) -> Rect {
    Rect {
        min: vec2(min[0], min[1]),
        max: vec2(max[0], max[1]),
    }
}

/// Wares that stand together.
struct Group {
    /// Both forms count from here, so that one goes in the frame that the other comes.
    middle: Vec3,
    /// How far it is from there to the end of them.
    reach: f32,
    /// The meshes of the wares as they are, and those of their simple form.
    forms: [Vec<Batch>; 2],
}

struct Square {
    /// The houses and all that stands still by each of them, a mesh to each material. So the
    /// camera leaves out the houses behind it.
    batches: Vec<Batch>,
    groups: Vec<Group>,
    solids: Vec<Solid>,
}

fn pack() -> Square {
    let Pack {
        mut batches,
        solids,
    } = pack::read(PACK, MAGIC, "wickmarket.bin");
    // The meshes of the groups are the last ones, and come in the same order.
    let count = |[.., fine, simple]: [f32; 6]| (fine + simple) as usize;
    let count: usize = told("group").map(count).sum();
    let mut wares = batches.split_off(batches.len() - count).into_iter();
    let groups = told("group").map(|[x, y, z, reach, fine, simple]| Group {
        middle: vec3(x, y, z),
        reach,
        forms: [fine, simple].map(|count| wares.by_ref().take(count as usize).collect()),
    });
    Square {
        groups: groups.collect(),
        batches,
        solids,
    }
}

/// Where a light is, how far it reaches, how strong it is, and whether it burns by day too.
struct Light {
    at: Vec3,
    reach: f32,
    strong: f32,
    fire: bool,
}

/// The numbers after a word, of every line that begins with it.
fn told<const N: usize>(what: &str) -> impl Iterator<Item = [f32; N]> {
    let lines = LIGHTS.lines().map(|line| line.split('\t'));
    let lines = lines.filter_map(move |mut line| (line.next() == Some(what)).then_some(line));
    lines.map(|line| {
        let numbers: Vec<f32> = line.map(|n| n.parse().unwrap()).collect();
        numbers.try_into().expect("a line of wickmarket.tsv")
    })
}

fn lights() -> impl Iterator<Item = Light> {
    told("light").map(|[x, y, z, reach, strong, fire]| Light {
        at: vec3(x, y, z),
        reach,
        strong,
        fire: fire > 0.5,
    })
}

/// Where smoke comes out, and how much: 1 is a chimney, and less the steam of a kettle.
fn flues() -> impl Iterator<Item = (Vec3, f32)> {
    told("flue").map(|[x, y, z, size]| (vec3(x, y, z), size))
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
    flues().enumerate().map(move |(k, (top, size))| {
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

/// The glass that the evening lights.
#[derive(Resource)]
struct Glass(Handle<StandardMaterial>);

/// A light with how strong it is, by day and by night.
#[derive(Component)]
struct Flame([f32; 2]);

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, burn);
}

/// How high the flames are. They are lit as the sun leaves the street, and go out when it is
/// back.
pub(super) fn flame(clock: Option<&WorldClockState>) -> f32 {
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
    mut flames: Query<(&Flame, &mut PointLight)>,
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
    for (Flame([day, night]), mut light) in &mut flames {
        light.intensity = day + (night - day) * flame;
    }
    *last = Some(flame);
}

/// The light of a lantern that burns with those of the square. The cloth halls hang theirs with
/// the same glass.
pub(super) fn lantern(at: Vec3, reach: f32, strong: f32) -> impl Bundle {
    (
        Name::new("Cloth hall lantern light"),
        Flame([0.0, LANTERN * strong]),
        PointLight {
            color: WAXLIGHT,
            intensity: 0.0,
            range: reach,
            radius: 0.1,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
    )
}

/// The surfaces of this square. The oak and the dressed stone are those of Coswald's Yard, and
/// the rubble is that of the Ilvane.
pub(super) struct Stuff {
    pub(super) oak: Handle<StandardMaterial>,
    pub(super) plaster: Handle<StandardMaterial>,
    pub(super) stone: Handle<StandardMaterial>,
    pub(super) rubble: Handle<StandardMaterial>,
    pub(super) tile: Handle<StandardMaterial>,
    pub(super) wicker: Handle<StandardMaterial>,
    wax: Handle<StandardMaterial>,
    pub(super) iron: Handle<StandardMaterial>,
    pub(super) pane: Handle<StandardMaterial>,
    pub(super) lit: Handle<StandardMaterial>,
    pub(super) ember: Handle<StandardMaterial>,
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
                [2.10, 1.96, 1.80],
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
            // Kettles under their soot. The iron of the city is smoother, and blue in the evening.
            iron: materials.add(StandardMaterial {
                base_color: Color::linear_rgb(0.016, 0.0125, 0.010),
                perceptual_roughness: 0.85,
                reflectance: 0.12,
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
    let Square {
        batches,
        groups,
        solids,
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
    // `form` is how far off the simple form of a ware takes over, and which of the two this is.
    let mut lay = |batch: Batch, place: Transform, form: Option<(f32, usize)>| {
        let Batch {
            name,
            mesh,
            tangents,
        } = batch;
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
            "iron" => (&stuff.iron, "Wickmarket ironwork", false, false),
            "pane" => (&stuff.pane, "Wickmarket dark windows", false, true),
            "lit" => (&stuff.lit, "Wickmarket windows and lanterns", false, true),
            "glow" => (&stuff.ember, "Wickmarket embers", false, false),
            "spill" => (&stuff.spill, "Wickmarket spilt wax", false, false),
            // The stone that the houses round the square stand on.
            "field" => (&city.church_stone, "Wickmarket piers", true, true),
            other => panic!("no material for {other}"),
        };
        let gone = if far { f32::INFINITY } else { FAR_M };
        let range = match form {
            Some((change, form)) => {
                let [fine, simple] = near_and_far(change, gone);
                let range = if form == 0 { fine } else { simple };
                if range.is_none() {
                    return;
                }
                range
            }
            None => (!far).then(|| VisibilityRange::abrupt(0.0, gone)),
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
        if let Some(range) = range {
            batch.insert(range);
        }
    };
    for mut batch in batches {
        if trial.is_some() {
            for corner in &mut batch.mesh.positions {
                let [x, y, z] = *corner;
                *corner = (Vec3::from(*corner) + moved(trial, x, y, z)).to_array();
            }
        }
        lay(batch, place, None);
    }
    for Group {
        middle,
        reach,
        forms,
    } in groups
    {
        // A group moves whole.
        let by = moved(trial, middle.x, middle.y, middle.z);
        let place = Transform::from_translation(place.translation + middle + by);
        for (form, batches) in forms.into_iter().enumerate() {
            for mut batch in batches {
                for corner in &mut batch.mesh.positions {
                    *corner = (Vec3::from(*corner) - middle).to_array();
                }
                lay(batch, place, Some((NEAR_M + reach, form)));
            }
        }
    }
    commands.insert_resource(Glass(stuff.lit.clone()));
    for light in lights() {
        let (name, by) = if light.fire {
            let day = FIRE * light.strong;
            ("Wickmarket fire", [day, day * (1.0 + FED)])
        } else {
            ("Wickmarket lantern light", [0.0, LANTERN * light.strong])
        };
        commands.spawn((
            Name::new(name),
            Flame(by),
            PointLight {
                color: WAXLIGHT,
                intensity: by[0],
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
    }
}
