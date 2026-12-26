//! Skinners' Court and the way in to it from Malt Passage, after `skinners_court_001.png`. The
//! picture looks out of a dark way under the malt-house into a wet and crowded court: a drying
//! loft on stone posts, a tall house in the corner, a stone tower, a covered way between them over
//! everybody's heads, and a stair up to it. Hides hang in frames wherever there is room. Under the
//! malt-house go the sacks, and a kiln shines out from the dark behind the posts.
//!
//! `scripts/skinners` makes the form and packs it with its solids. The court was open ground when
//! the streets were baked. The new houses stand clear of every way over it, of the post of the
//! skinners and of the places of the residents (`skinners::tests`), and whoever plays goes up the
//! stair to the loft. Until the streets are baked anew, a few of those who wait out the rain under
//! the malt-house choose a place in the breast of boards there.
//!
//! In the city that climbs the court falls towards the malt-house, so every part goes up with a
//! place of its own (`skinners.tsv`): the joinery with the middle of the court, what is under the
//! malt-house with its floor, a bench or a frame with the street where it stands, and the flags
//! corner by corner.

#[cfg(test)]
pub(super) mod tests;

use super::{
    CityMaterials, CollisionWorld, bell_square, ilvane,
    pack::{self, Batch, Pack, Solid},
    tally,
    terrain_trial::View,
    wickmarket,
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use std::ops::Range;

/// The form counts from here.
const PLACE: Vec2 = vec2(122.0, 118.0);
/// The loft, the corner house, the tower, the covered way and the stair are one piece of joinery,
/// and stand as high as the street does here.
pub(crate) const COURT: Vec2 = vec2(124.0, 122.0);
const MALT_HOUSE: &str = "named_malt_house";

/// The benches, the hides and the boards are gone beyond this. From the way in one sees the whole
/// court, which is 30 m long.
const FAR_M: Range<f32> = 62.0..70.0;

static PACK: &[u8] = include_bytes!("../../assets/places/skinners.bin");
const MAGIC: &[u8] = b"SKINNER1";
/// The parts and the lamps, which `scripts/skinners/pack.py` writes beside it.
const PARTS: &str = include_str!("../../assets/places/skinners.tsv");

/// The names of the flags out in the rain and of those that a roof keeps dry.
pub(super) const FLAGS: &str = "Skinners' Court flags";
const DRY_FLAGS: &str = "Malt Passage flags";
/// How much more of the light in the shade they give back (`ilvane::wet`), by day and in the dark.
/// Beside the stone of the streets they would be black.
pub(super) const LIFTED: [(&str, [f32; 2]); 2] = [(FLAGS, [1.8, 1.7]), (DRY_FLAGS, [1.5, 1.5])];

/// A roof as the rain meets it.
struct Roof {
    /// The middle of its ridge.
    middle: Vec2,
    /// Which way the ridge goes.
    along: Vec2,
    /// Half of its length, and how far down it comes on either side, both in the plan.
    half: Vec2,
    /// How high the ridge is over the court, and how much the roof falls with every metre.
    ridge: f32,
    fall: f32,
}

/// By `roof` in `scripts/skinners/court.py`.
const ROOFS: [Roof; 4] = [
    // The loft. It is turned by 14 degrees about its corner at the tall house.
    Roof {
        middle: vec2(124.375, 127.959),
        along: vec2(0.970_296, 0.241_922),
        half: vec2(6.7, 3.085),
        ridge: 12.4,
        fall: 1.16,
    },
    Roof {
        middle: vec2(118.0, 126.25),
        along: Vec2::Y,
        half: vec2(6.49, 3.97),
        ridge: 13.5,
        fall: 0.994,
    },
    // The tower, and the covered way from it to the tall house.
    Roof {
        middle: vec2(120.5, 106.05),
        along: Vec2::Y,
        half: vec2(2.98, 2.8),
        ridge: 12.3,
        fall: 0.966,
    },
    Roof {
        middle: vec2(119.9, 114.45),
        along: Vec2::Y,
        half: vec2(6.05, 1.82),
        ridge: 7.2,
        fall: 0.679,
    },
];

/// How high over the street in the middle of the court the rain ends.
pub(crate) fn roof(x: f32, z: f32) -> Option<f32> {
    let tops = ROOFS.iter().filter_map(|roof| {
        let from = vec2(x, z) - roof.middle;
        let own = vec2(from.dot(roof.along), from.perp_dot(roof.along)).abs();
        own.cmple(roof.half)
            .all()
            .then(|| roof.ridge - roof.fall * own.y)
    });
    tops.reduce(f32::max)
}

/// What a part of all this goes up with.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stands {
    /// The street at a place of the plan.
    At(Vec2),
    /// The floor of the malt-house.
    House,
    /// The street under each corner of its own.
    Street,
}

impl Stands {
    fn read(told: &str) -> Self {
        match told {
            "ground" => Self::Street,
            MALT_HOUSE => Self::House,
            place => {
                let mut place = place.split(',').map(|n| n.parse().unwrap());
                let [x, z] = std::array::from_fn(|_| place.next().unwrap());
                Self::At(vec2(x, z))
            }
        }
    }

    /// How far up it is at a corner that has this place in the plan.
    fn lift(self, trial: Option<&View>, corner: Vec2) -> f32 {
        trial.map_or(0.0, |view| match self {
            Self::At(place) => view.ground(place),
            Self::House => view.town_lift(MALT_HOUSE),
            Self::Street => view.ground(corner),
        })
    }
}

struct Part {
    stands: Stands,
    /// Which corners of each mesh it has, and which solids.
    corners: Vec<Range<usize>>,
    solids: Range<usize>,
}

/// A flame, with how bright it is and how far it reaches.
struct Lamp {
    at: Vec3,
    lumens: f32,
    reach: f32,
}

/// All of it as it stands in a city. The corners count from `PLACE` and the height 0, and the
/// solids and the lamps have their places in the city.
struct Built {
    batches: Vec<Batch>,
    solids: Vec<Solid>,
    lamps: Vec<Lamp>,
    /// Only the tests ask for them again.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the tests ask what stands where")
    )]
    parts: Vec<Part>,
}

/// From one corner or solid to another, or none.
fn range(told: &str) -> Range<usize> {
    told.split_once(',').map_or(0..0, |(first, last)| {
        first.parse().unwrap()..last.parse().unwrap()
    })
}

fn parts() -> Vec<Part> {
    let rows = PARTS.lines().skip(1).map(|row| row.split('\t'));
    let rows = rows.filter_map(|mut row| Some((row.next().filter(|word| *word != "lamp")?, row)));
    let parts = rows.map(|(place, mut row)| Part {
        stands: Stands::read(place),
        solids: range(row.next().expect("the solids of a part")),
        corners: row.map(range).collect(),
    });
    parts.collect()
}

fn lamps() -> impl Iterator<Item = Lamp> {
    let rows = PARTS.lines().filter_map(|row| row.strip_prefix("lamp\t"));
    rows.map(|row| {
        let mut numbers = row.split('\t').map(|n| n.parse().unwrap());
        let [x, y, z, lumens, reach] = std::array::from_fn(|_| numbers.next().unwrap());
        Lamp {
            at: vec3(x, y, z),
            lumens,
            reach,
        }
    })
}

fn built(trial: Option<&View>) -> Built {
    let Pack {
        mut batches,
        mut solids,
    } = pack::read(PACK, MAGIC, "skinners.bin");
    let names = PARTS.lines().next().unwrap().split('\t').skip(2);
    assert!(
        names.eq(batches.iter().map(|batch| batch.name)),
        "assets/places/skinners.tsv is not of this skinners.bin"
    );
    let parts = parts();
    for part in &parts {
        // Only the flags have to ask for every corner.
        let whole = (part.stands != Stands::Street).then(|| part.stands.lift(trial, PLACE));
        let lift = |at: Vec2| whole.unwrap_or_else(|| part.stands.lift(trial, at));
        for (batch, corners) in batches.iter_mut().zip(&part.corners) {
            for [x, y, z] in &mut batch.mesh.positions[corners.clone()] {
                *y += lift(PLACE + vec2(*x, *z));
            }
        }
        for solid in &mut solids[part.solids.clone()] {
            for [x, z] in &mut solid.ring {
                (*x, *z) = (PLACE.x + *x, PLACE.y + *z);
            }
            let up = lift(solid.ring[0].into());
            solid.low += up;
            solid.high += up;
        }
    }
    let lamps = lamps().map(|lamp| {
        let up = Stands::House.lift(trial, PLACE);
        Lamp {
            at: lamp.at + Vec3::Y * up,
            ..lamp
        }
    });
    Built {
        batches,
        solids,
        lamps: lamps.collect(),
        parts,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "it is all of the stone of others"
)]
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    bells: &bell_square::Stuff,
    chandlery: &wickmarket::Stuff,
    bridge: &tally::Stuff,
    collision_world: &mut CollisionWorld,
    trial: Option<&View>,
) {
    let Built {
        batches,
        solids,
        lamps,
        ..
    } = built(trial);
    for solid in solids {
        collision_world.add_convex_prism(&solid.ring, solid.low, solid.high);
    }
    // For measuring only: what stops a body is there all the same, and the rain ends where it did.
    if std::env::var_os("CATHEDRAL_NO_SKINNERS").is_some() {
        info!("[skinners] CATHEDRAL_NO_SKINNERS: Skinners' Court and Malt Passage are not drawn");
        return;
    }
    // The flags of the lane by the Ilvane. Those under a roof have no pools that show a sky.
    let flags = materials.add(ilvane::flagstones(assets));
    let dry = materials.add(StandardMaterial {
        metallic_roughness_texture: None,
        reflectance: 0.1,
        ..ilvane::flagstones(assets)
    });
    // The embers of the kiln have their heat in their corners: dull red at the edge of the fire, and
    // yellow in the middle.
    let embers = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    // The mesh stays near its own height, so that no corner loses a hair's breadth.
    let level = trial.map_or(0.0, |view| view.ground(COURT));
    let place = Transform::from_xyz(PLACE.x, level, PLACE.y);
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
        for [_, y, _] in &mut mesh.positions {
            *y -= level;
        }
        // Whether it throws a shadow, and whether it is seen from far away. `core`, the walls and
        // the roofs are a third of all. The rest are the boards on them and the work before them.
        let (material, title, shadow, far) = match name {
            "core" => (&bells.oak, "Skinners' Court timbers", true, true),
            "rubble" => (&bells.rubble, "Skinners' Court walls", true, true),
            "lime" => (&chandlery.plaster, "Skinners' Court plaster", true, true),
            "tile" => (&bells.tile, "Skinners' Court tiles", true, true),
            "glass" => (&bells.glass, "Skinners' Court dark panes", false, true),
            "lit" => (&chandlery.lit, "Skinners' Court candles", false, true),
            "glow" => (&city.lantern_glass, "Skinners' Court lanterns", false, true),
            "flags" => (&flags, FLAGS, false, true),
            "dry" => (&dry, DRY_FLAGS, false, true),
            "oak" => (&bells.oak, "Skinners' Court boards", false, false),
            "stone" => (&bells.stone, "Skinners' Court stones", false, false),
            "fine" => (&bells.cut, "Skinners' Court posts", false, false),
            "iron" => (&city.iron, "Skinners' Court ironwork", false, false),
            "paper" => (&bells.paper, "Skinners' Court hides", false, false),
            "rope" => (&city.linen, "Skinners' Court ropes", false, false),
            "flake" => (&chandlery.plaster, "Skinners' Court lime", false, false),
            "cloth" => (&bridge.sacking, "Malt Passage sacks", false, false),
            "wicker" => (&chandlery.wicker, "Skinners' Court baskets", false, false),
            "ember" => (&embers, "Malt-kiln embers", false, false),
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
    // They burn day and night, for under the malt-house it is always evening.
    for lamp in lamps {
        commands.spawn((
            Name::new("Malt Passage light"),
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: lamp.lumens,
                range: lamp.reach,
                radius: 0.08,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(lamp.at),
        ));
    }
}
