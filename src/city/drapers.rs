//! The Draper's Reach: six cloth halls along the street from the Wickmarket to Coswald's Yard.
//!
//! Four of them have a long open roof before them, half within the old wall of the house and
//! half out over the street, and two an arcade below their own floors. `scripts/drapers` makes
//! the form, shades it and writes it with its solids and its lights.
//!
//! A plain form of all six is always drawn, and it alone throws shadows, with the louvres of the
//! loft. The broken edges, the cloth and the wares are drawn near only.
//!
//! What stands in the halls and before them stands clear of every way and of everybody's place
//! (`tests.rs`).
//!
//! Whoever plays can go up into the tenter loft over the last two (`loft.rs`).

pub(super) mod loft;
pub(super) mod pack;
#[cfg(test)]
pub(super) mod tests;

use super::{CollisionWorld, MeshData, pack::numbers, smoke, terrain_trial::View, wickmarket};
use crate::{ground::Stone, materials::load_repeating_texture};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use pack::{Batch, Hall, Lamp};
use std::{collections::BTreeMap, ops::Range};

/// A roof before a house. It goes over the street from `near` to `far`, and falls off to both
/// sides from the ridge. The second half was built up again lower after the hail.
struct Roof {
    near: f32,
    far: f32,
    foot: f32,
    /// How far along the hall the second half begins, and how steep each is.
    cut: f32,
    pitch: [f32; 2],
}

/// Where a hall stands in the plan. A place in it is told by how far along its front it is, from
/// the corner nearest the Wickmarket, and how far out from its old wall.
pub(super) struct Place {
    pub house: &'static str,
    /// Its floor in the city that climbs, as in `foundations/houses.tsv`.
    floor: f32,
    corner: Vec2,
    along: Vec2,
    long: f32,
    roof: Option<Roof>,
}

pub(super) const HALLS: [Place; 6] = [
    Place {
        house: "named_cloth_hall_1",
        floor: 13.75,
        corner: vec2(22.8576, 256.4925),
        along: vec2(0.829_038, -0.559_193),
        long: 24.0,
        roof: Some(Roof {
            near: -6.4,
            far: 0.0,
            foot: 4.15,
            cut: 13.9,
            pitch: [0.98, 0.66],
        }),
    },
    Place {
        house: "named_cloth_hall_2",
        floor: 13.908,
        corner: vec2(50.4366, 248.0073),
        along: vec2(0.788_011, -0.615_661),
        long: 27.0,
        roof: None,
    },
    Place {
        house: "named_cloth_hall_3",
        floor: 14.12,
        corner: vec2(80.1856, 237.1471),
        along: vec2(0.754_71, -0.656_059),
        long: 28.0,
        roof: Some(Roof {
            near: -3.0,
            far: 3.4,
            foot: 4.4,
            cut: 13.4,
            pitch: [0.98, 0.64],
        }),
    },
    Place {
        house: "named_cloth_hall_4",
        floor: 15.008,
        corner: vec2(109.8714, 223.7572),
        along: vec2(0.743_145, -0.669_131),
        long: 29.0,
        roof: None,
    },
    Place {
        house: "named_cloth_hall_5",
        floor: 14.539,
        corner: vec2(138.474, 206.2787),
        along: vec2(0.777_146, -0.629_32),
        long: 27.0,
        roof: Some(Roof {
            near: -3.0,
            far: 4.6,
            foot: 4.4,
            cut: 13.4,
            pitch: [0.92, 0.62],
        }),
    },
    Place {
        house: "named_cloth_hall_6",
        floor: 14.337,
        corner: vec2(162.2721, 186.2129),
        along: vec2(0.829_038, -0.559_193),
        long: 23.0,
        roof: Some(Roof {
            near: -4.4,
            far: 2.4,
            foot: 4.7,
            cut: 23.0,
            pitch: [0.93, 0.93],
        }),
    },
];

impl Place {
    /// How far along the hall a place in the plan is, and how far out.
    pub(super) fn of(&self, at: Vec2) -> Vec2 {
        let from = at - self.corner;
        vec2(from.dot(self.along), from.dot(self.out()))
    }

    #[cfg(test)]
    fn at(&self, along: f32, out: f32) -> Vec2 {
        self.corner + self.along * along + self.out() * out
    }

    fn out(&self) -> Vec2 {
        vec2(self.along.y, -self.along.x)
    }
}

/// What is always drawn, all six halls in one mesh, and throws the shadows with some of it.
const PLAIN: [&str; 8] = [
    "core", "curb", "plaster", "rubble", "tile", "flags", "pane", "lit",
];
/// From here on a hall is only its plain form, counted from the middle of the house.
const FAR_M: Range<f32> = 60.0..68.0;
/// The wares and the small ironwork are gone before that.
const WARES_M: Range<f32> = 46.0..52.0;
/// Where each hall is open within the old wall: from and to along it, and from and to out from
/// it, as [x0, z0, x1, z1] of a box. They go a finger's breadth past the wall, for a place on it
/// can be reckoned to either side.
#[cfg(test)]
pub(super) const ROOMS: [[[f32; 4]; 1]; 6] = [
    [[0.0, -6.4, 24.0, 0.01]],
    [[0.55, -5.0, 26.45, 0.01]],
    [[0.0, -3.0, 28.0, 0.01]],
    [[0.0, -5.0, 29.0, 0.01]],
    [[0.0, -3.0, 27.0, 0.01]],
    [[0.0, -4.4, 23.0, 0.01]],
];

/// The walls and the roofs of these houses are not the city's.
pub(super) fn carves(house: &str) -> bool {
    HALLS.iter().any(|hall| hall.house == house)
}

/// How high the rain ends before the houses and over the loft, in the city that climbs or in the
/// level one. The roofs go with the houses, and not with the street below them.
pub(crate) fn roof(x: f32, z: f32, climbs: bool) -> Option<f32> {
    let gallery = HALLS.iter().find_map(|hall| {
        let roof = hall.roof.as_ref()?;
        let at = hall.of(vec2(x, z));
        // The tiles reach a little over the posts and the ends.
        let under =
            (-0.5..hall.long + 0.5).contains(&at.x) && (roof.near..roof.far + 0.9).contains(&at.y);
        let half = (roof.far - roof.near) * 0.5;
        let fall = half - (at.y - roof.near - half).abs();
        let pitch = roof.pitch[usize::from(at.x > roof.cut)];
        let floor = if climbs { hall.floor } else { 0.0 };
        under.then_some(floor + roof.foot + fall * pitch)
    });
    gallery.or_else(|| loft::roof(vec2(x, z), climbs))
}

/// The solids of a hall, in the place of the whole block.
pub(super) fn stand(world: &mut CollisionWorld, house: &str, trial: Option<&View>) {
    let all = pack::halls(false).into_iter().chain(pack::lofts(false));
    let own: Vec<_> = all.filter(|hall| hall.house == house).collect();
    assert!(!own.is_empty(), "{house} is no cloth hall");
    let floor = trial.map_or(0.0, |view| view.town_lift(house));
    let solids = own
        .iter()
        .flat_map(|h| h.solids.iter().map(move |s| (h, s)));
    for (hall, solid) in solids {
        // The stone under the floors. The streets of the city that climbs end at the walls of
        // its houses, and the level one is level everywhere.
        if trial.is_none() && solid.high <= 0.0 {
            continue;
        }
        let ring = solid.ring.iter();
        let ring: Vec<_> = ring
            .map(|&[x, z]| [hall.place.x + x, hall.place.y + z])
            .collect();
        let up = trial.map_or(0.0, |_| floor + solid.rise);
        world.add_convex_prism(&ring, solid.low + up, solid.high + up);
    }
}

/// The stones under the floor of each hall in the city that climbs.
pub(super) fn floors() -> Vec<Vec<Stone>> {
    let halls = pack::halls(false).into_iter().zip(&HALLS);
    let stones = halls.map(|(hall, place)| {
        let under = hall.solids.iter().filter(|solid| solid.high <= 0.0);
        let stones = under.map(|solid| Stone {
            ring: solid
                .ring
                .iter()
                .map(|&at| hall.place + Vec2::from(at))
                .collect(),
            top: place.floor + solid.rise + solid.high,
        });
        stones.collect()
    });
    stones.collect()
}

/// The hearths of the counting rooms, for the smoke. The house that they are counted with is
/// lifted afterwards.
pub(super) fn chimneys(house: &str) -> Vec<smoke::ChimneyAnchor> {
    let halls = pack::halls(false).into_iter();
    let own = halls.filter(|hall| hall.house == house);
    let flues = own.flat_map(|hall| {
        let place = vec3(hall.place.x, 0.0, hall.place.y);
        hall.flues.into_iter().map(move |at| place + at)
    });
    let anchor = |(k, top): (usize, Vec3)| smoke::ChimneyAnchor {
        top,
        seed: super::stable_hash(&format!("smoke-{house}-{k}")),
        early: false,
        cold: false,
        size: 1.0,
    };
    flues.enumerate().map(anchor).collect()
}

/// The surfaces of the halls. `look.py` has the same.
pub(super) struct Stuff {
    pub(super) oak: Handle<StandardMaterial>,
    flags: Handle<StandardMaterial>,
    pub(super) cloth: Handle<StandardMaterial>,
    /// The ends of the bolts, willow, rope and iron, in one picture.
    pub(super) small: Handle<StandardMaterial>,
}

impl Stuff {
    pub(super) fn new(assets: &AssetServer, materials: &mut Assets<StandardMaterial>) -> Self {
        let rough = |face, relief: Option<&'static str>, roughness, reflectance| StandardMaterial {
            base_color_texture: Some(load_repeating_texture(assets, face)),
            normal_map_texture: relief
                .map(|path| assets.load_builder().with_settings(numbers).load(path)),
            perceptual_roughness: roughness,
            reflectance,
            ..default()
        };
        Self {
            oak: materials.add(rough(
                "textures/drapers_oak.ktx2",
                Some("textures/drapers_oak_relief.ktx2"),
                0.9,
                0.2,
            )),
            // The rain blows in over the outer half, and the picture has it dark there. A floor
            // that shone would mirror the sky through the roof.
            flags: materials.add(rough(
                "textures/drapers_flags.ktx2",
                Some("textures/drapers_flags_relief.ktx2"),
                0.75,
                0.15,
            )),
            cloth: materials.add(StandardMaterial {
                double_sided: true,
                cull_mode: None,
                ..rough(
                    "textures/drapers_wool.ktx2",
                    Some("textures/drapers_wool_relief.ktx2"),
                    0.95,
                    0.1,
                )
            }),
            small: materials.add(rough("textures/drapers_small.ktx2", None, 0.85, 0.12)),
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    stuff: &Stuff,
    chandlery: &wickmarket::Stuff,
    trial: Option<&View>,
) {
    let open = loft::spawn(commands, meshes, stuff, chandlery, trial);
    // The plain form of the whole street, by material.
    let mut plain: BTreeMap<&str, (MeshData, Vec<[f32; 4]>)> = BTreeMap::new();
    for hall in pack::halls(true) {
        let Hall {
            house,
            place,
            batches,
            lamps,
            ..
        } = hall;
        let floor = trial.map_or(0.0, |view| view.town_lift(house));
        let place = vec3(place.x, floor, place.y);
        for batch in batches {
            let Batch {
                name,
                mut mesh,
                tangents,
                rise,
            } = batch;
            if trial.is_some() {
                for (corner, rise) in mesh.positions.iter_mut().zip(rise) {
                    corner[1] += rise;
                }
            }
            if PLAIN.contains(&name) {
                let (whole, along) = plain.entry(name).or_default();
                let first = whole.positions.len() as u32;
                let corners = mesh.positions.into_iter();
                let corners = corners.map(|at| (Vec3::from(at) + place).to_array());
                whole.positions.extend(corners);
                whole.normals.extend(mesh.normals);
                whole.uvs.extend(mesh.uvs);
                whole.colors.extend(mesh.colors);
                whole.indices.extend(mesh.indices.iter().map(|k| first + k));
                along.extend(tangents);
                continue;
            }
            if name == "slats" && !open {
                continue;
            }
            let (material, title, reach) = match name {
                // Whoever is behind them sees the sun fall in between.
                "slats" => (&stuff.oak, "Cloth hall louvres", FAR_M),
                "oak" => (&stuff.oak, "Cloth hall timbers", FAR_M),
                "stone" => (&chandlery.stone, "Cloth hall dressed stones", FAR_M),
                "wool" => (&stuff.cloth, "Cloth of the halls", FAR_M),
                "ware" => (&stuff.oak, "Cloth hall tables and shelves", WARES_M),
                "small" => (&stuff.small, "Cloth hall ironwork and baskets", WARES_M),
                // A flat length hangs in the place of each that has folds.
                "veil" => (&stuff.cloth, "Cloth of the halls from afar", 0.0..0.0),
                other => panic!("no material for {other}"),
            };
            // Counted from the middle of the house, so that one goes as the other comes.
            let range = match name {
                "veil" => VisibilityRange {
                    start_margin: FAR_M,
                    end_margin: 10_000.0..10_001.0,
                    use_aabb: false,
                },
                _ => VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: reach,
                    use_aabb: false,
                },
            };
            let mesh = mesh.into_mesh();
            let mut part = commands.spawn((
                Name::new(title),
                Mesh3d(meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents))),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(place),
                range,
            ));
            if name != "slats" {
                part.insert(NotShadowCaster);
            }
        }
        for Lamp { at, reach, strong } in lamps {
            commands.spawn(wickmarket::lantern(place + at, reach, strong));
        }
    }
    for (name, (mesh, tangents)) in plain {
        let (material, title, shadow) = match name {
            "core" => (&stuff.oak, "Cloth hall frames", true),
            "plaster" => (&chandlery.plaster, "Cloth hall plaster", true),
            "rubble" => (&chandlery.rubble, "Cloth hall walls", true),
            "tile" => (&chandlery.tile, "Cloth hall tiles", true),
            "curb" => (&chandlery.stone, "Cloth hall kerbs", false),
            "flags" => (&stuff.flags, "Cloth hall floors", false),
            "pane" => (&chandlery.pane, "Cloth hall dark windows", false),
            "lit" => (&chandlery.lit, "Cloth hall windows and lanterns", false),
            other => panic!("no material for {other}"),
        };
        let mesh = mesh.into_mesh();
        let mut whole = commands.spawn((
            Name::new(title),
            Mesh3d(meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents))),
            MeshMaterial3d(material.clone()),
        ));
        if !shadow {
            whole.insert(NotShadowCaster);
        }
    }
}
