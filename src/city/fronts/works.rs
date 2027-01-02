//! The open workshops of a street, beside their meshes: the fires in them, whose flames move, the
//! light that those send out, and what stops a body within the house and before it.
//!
//! `scripts/tally/pack.py` writes it as a list next to the file of the street: a word, the house,
//! the cities that have it, and numbers. They are places on the map, and heights over the floor
//! of the house.

use super::{KNOWN, Street, TERRACES, city, fronted};
use crate::{
    city::{
        Building, add_footprint_colliders,
        hungry_ox::fire::{self, Hearth},
        terrain_trial::View,
    },
    controller::CollisionWorld,
    ground::Stone,
    materials::load_repeating_texture,
    mesh_batch::{BatchScratch, batch_mesh, idle_batch_mesh},
};
use bevy::{
    camera::{
        primitives::Aabb,
        visibility::{NoAutoAabb, VisibilityRange},
    },
    light::NotShadowCaster,
    math::vec3,
    prelude::*,
};
use std::{collections::BTreeMap, sync::Arc};

/// The bricks of the rooms are drawn so many times as light as their picture
/// (`HEARTH` in `scripts/tally/glaziers.py`). Their corners have the light of the fire.
const BRICK: f32 = 2.5;
/// From farther off than this nobody sees a flame through an arch.
const SEEN_M: f32 = 60.0;

/// A line of the list.
pub(super) struct Told {
    pub house: &'static str,
    pub cities: u32,
    pub numbers: Vec<f32>,
}

/// All the lines of a street that begin with a word.
pub(super) fn told(street: &Street, word: &str) -> impl Iterator<Item = Told> {
    let lines = street.told.lines().map(|line| line.split('\t'));
    lines.filter_map(move |mut line| {
        (line.next() == Some(word)).then(|| Told {
            house: line.next().unwrap(),
            cities: line.next().unwrap().parse().unwrap(),
            numbers: line.map(|number| number.parse().unwrap()).collect(),
        })
    })
}

/// The outline of an upright solid, its foot and its top.
pub(in crate::city) fn prism(numbers: &[f32]) -> (Vec<[f32; 2]>, [f32; 2]) {
    let ring = numbers[2..].chunks_exact(2).map(|at| [at[0], at[1]]);
    (ring.collect(), [numbers[0], numbers[1]])
}

/// The solids of a house with open workshops, in the place of the plain one: its walls and its
/// floors, and over the rooms all of it. Says whether this is such a house.
pub(in crate::city) fn add_solids(
    world: &mut CollisionWorld,
    building: &Building,
    [bottom, top]: [f32; 2],
    trial: Option<&View>,
) -> bool {
    if !fronted(&building.id) {
        return false;
    }
    let city = city(&building.id, trial);
    let own = |word: &'static str| {
        let streets = KNOWN.streets.iter();
        let all = streets.flat_map(move |street| told(street, word));
        all.filter(move |line| line.house == building.id && line.cities & city != 0)
    };
    let Some(ceiling) = own("ceiling").next() else {
        return false;
    };
    for line in own("shell") {
        let (ring, [low, high]) = prism(&line.numbers);
        world.add_convex_prism(&ring, low.max(bottom), high);
    }
    add_footprint_colliders(world, &building.polygon, ceiling.numbers[0], top);
    true
}

/// What the workshops have put out on the street, the anvil of the smithy, and what people have by
/// their walls.
pub(in crate::city) fn stand(world: &mut CollisionWorld, trial: Option<&View>) {
    put(world, trial, "thing");
    put(world, trial, STEP);
}

/// What one goes up on along the wall, and the rails beside it. Nobody of the city does, and the streets are baked round
/// the things that these stand on.
const STEP: &str = "step";

/// The outlines of those steps in the level city.
#[cfg(test)]
pub(in crate::city) fn steps() -> impl Iterator<Item = Vec<[f32; 2]>> {
    let lines = KNOWN.all().flat_map(|street| told(street, STEP));
    let lines = lines.filter(|line| line.cities & city(line.house, None) != 0);
    lines.map(|line| prism(&line.numbers).0)
}

/// A stair along the wall that one can go up: from its foot over a flight of stone to a landing, and from there on
/// timber to its end, where a platform leads in over the wall.
#[derive(Clone, Copy, Debug)]
pub(in crate::city) struct Climb {
    /// How high its foot and its platform are.
    pub low: f32,
    pub high: f32,
    /// The middle of its foot, of the upper end of its stone, of where its timber begins and of where that ends, and a
    /// place where the platform meets the walk.
    pub way: [Vec2; 5],
    /// Where the leaf of its gate hangs.
    pub hinge: Vec2,
}

/// Half as broad as such a stair (`stair` in `scripts/tally/wallfoot.py`).
pub(in crate::city) const CLIMB_HALF_M: f32 = 0.525;

impl Climb {
    /// Up along it, and out from the wall.
    pub fn ways(&self) -> [Vec2; 2] {
        let up = (self.way[3] - self.way[0]).normalize();
        let out = self.way[0] - self.hinge;
        [up, (out - up * out.dot(up)).normalize()]
    }
}

/// The stairs that one can go up, from the Stone Gate on.
pub(in crate::city) fn climbs(view: Option<&View>) -> Vec<Climb> {
    let lines = KNOWN.all().flat_map(|street| told(street, "climb"));
    let here = lines.filter(|line| line.cities & city(line.house, view) != 0);
    let mut all: Vec<Climb> = here
        .map(|line| {
            let lift = view.map_or(0.0, |view| view.town_lift(line.house));
            let place = |k: usize| Vec2::new(line.numbers[2 + 2 * k], line.numbers[3 + 2 * k]);
            Climb {
                low: line.numbers[0] + lift,
                high: line.numbers[1] + lift,
                way: [0, 1, 2, 3, 4].map(place),
                hinge: place(5),
            }
        })
        .collect();
    all.sort_by(|a, b| b.hinge.y.total_cmp(&a.hinge.y));
    all
}

/// The solids with this word in the city that there is.
fn put(world: &mut CollisionWorld, view: Option<&View>, word: &'static str) {
    let lines = KNOWN.all().flat_map(|street| told(street, word));
    for line in lines.filter(|line| line.cities & city(line.house, view) != 0) {
        let lift = view.map_or(0.0, |view| view.town_lift(line.house));
        let (ring, [low, high]) = prism(&line.numbers);
        world.add_convex_prism(&ring, low + lift, high + lift);
    }
}

/// The floors of the open workshops in the city that climbs, a house at a time.
pub(in crate::city) fn floors(view: &View) -> Vec<Vec<Stone>> {
    let mut houses: BTreeMap<&str, Vec<Stone>> = BTreeMap::new();
    let there = |line: &Told| line.cities & TERRACES != 0;
    for street in &KNOWN.streets {
        let ceilings = told(street, "ceiling").filter(there);
        let ceilings: BTreeMap<_, _> = ceilings.map(|line| (line.house, line.numbers[0])).collect();
        for line in told(street, "shell").filter(there) {
            let (ring, [low, high]) = prism(&line.numbers);
            // The walls come up from as deep, and go to the ceiling.
            if low < -5.0 && high < ceilings[line.house] - 0.5 {
                houses.entry(line.house).or_default().push(Stone {
                    ring: ring.into_iter().map(Vec2::from).collect(),
                    top: high + view.town_lift(line.house),
                });
            }
        }
    }
    houses.into_values().collect()
}

/// What has light of its own, by day and by night: the rooms, the embers in them, and the flames
/// of the lanterns, which are laid on top of what is behind them.
pub(in crate::city) struct Lit {
    pub hearth: Handle<StandardMaterial>,
    pub glow: Handle<StandardMaterial>,
    pub flame: Handle<StandardMaterial>,
}

impl Lit {
    pub fn new(palette: &mut Assets<StandardMaterial>, assets: &AssetServer) -> Self {
        let bricks = load_repeating_texture(assets, "textures/ombreval_fieldstone.png");
        Self {
            hearth: palette.add(StandardMaterial {
                base_color: Color::linear_rgb(BRICK, BRICK, BRICK),
                base_color_texture: Some(bricks),
                unlit: true,
                ..default()
            }),
            glow: palette.add(StandardMaterial {
                unlit: true,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
            flame: palette.add(fire::material()),
        }
    }
}

/// How many pictures of a flame there are to a second, and how many before it begins anew.
const BEATS_HZ: f32 = 30.0;
pub(super) const BEATS: usize = 72;
/// Over the last so many of them it turns back into what it was at first.
const TURN: usize = 24;
/// How far a tongue has turned at its tip.
const TWIST: f32 = 1.0;

/// A fire. Its flames are one of a row of meshes, all made when the city is built: to make them anew
/// and send them to the renderer with every frame took longer than to draw the street.
#[derive(Component)]
pub(in crate::city) struct Forge {
    beats: Arc<[Handle<Mesh>]>,
    /// Where in the row it begins, for no two burn alike.
    first: usize,
}

/// The flames of a fire at one beat, from its own place.
pub(super) fn beat(hearth: &Hearth, k: usize) -> BatchScratch {
    let at = |k: f32| {
        let mut flames = BatchScratch::default();
        fire::blaze(&mut flames, hearth, k / BEATS_HZ);
        // A tongue is flat, and seen from its edge it would be a bright line. So it turns on its way
        // up. Its corners come from side to side, with the spine in their middle.
        for row in flames.positions.chunks_exact_mut(fire::LINES.len()) {
            let spine = Vec3::from(row[fire::LINES.len() / 2]);
            let turn = Quat::from_rotation_y(TWIST * spine.y / hearth.high);
            for at in row {
                *at = (spine + turn * (Vec3::from(*at) - spine)).to_array();
            }
        }
        flames
    };
    let mut now = at(k as f32);
    let Some(over) = (k + TURN).checked_sub(BEATS) else {
        return now;
    };
    // What burnt just before the first beat is laid over what burns now, more and more of it.
    let before = at(k as f32 - BEATS as f32);
    let part = over as f32 / TURN as f32;
    for (now, before) in now.positions.iter_mut().zip(before.positions) {
        *now = Vec3::from(*now).lerp(before.into(), part).to_array();
    }
    for (now, before) in now.colors.iter_mut().zip(before.colors) {
        *now = Vec4::from(*now).lerp(before.into(), part).to_array();
    }
    now
}

fn beats(meshes: &mut Assets<Mesh>, hearth: &Hearth) -> Arc<[Handle<Mesh>]> {
    let all = (0..BEATS).map(|k| {
        let BatchScratch {
            positions,
            normals,
            uvs,
            colors,
            indices,
        } = beat(hearth, k);
        meshes.add(batch_mesh(positions, normals, uvs, colors, indices))
    });
    all.collect()
}

/// The fires of a street and the light that the greater ones send out through their arches, and
/// that of the lantern in a lane.
pub(super) fn light(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    flames: &Handle<StandardMaterial>,
    street: &Street,
    trial: Option<&View>,
) {
    let of_the_city = |word: &'static str| {
        let lines = told(street, word);
        let lines = lines.filter(move |line| line.cities & city(line.house, trial) != 0);
        lines.map(move |line| {
            let lift = trial.map_or(0.0, |view| view.town_lift(line.house));
            let [x, y, z] = [0, 1, 2].map(|k| line.numbers[k]);
            (vec3(x, y + lift, z), line.numbers[3..].to_vec())
        })
    };
    let forges = of_the_city("light").map(|light| ("forge", light));
    let lanterns = of_the_city("lamp").map(|light| ("lantern", light));
    let lights = forges.chain(lanterns);
    light_up(
        commands,
        meshes,
        flames,
        street.name,
        lights.map(|(what, (at, more))| (what, at, more[0])),
        of_the_city("fire").map(|(at, more)| (at, [more[0], more[1]])),
    );
}

/// The lights of a place, each with what it is of and how many lumens it has, and its fires, with
/// how wide and how high they burn.
pub(in crate::city) fn light_up(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    flames: &Handle<StandardMaterial>,
    place: &str,
    lights: impl Iterator<Item = (&'static str, Vec3, f32)>,
    fires: impl Iterator<Item = (Vec3, [f32; 2])>,
) {
    for (what, at, lumens) in lights {
        // A puddle shows the light as large as this, and as much duller the larger it is. That of a
        // fire comes from all of it, and that of a lantern from its flame.
        let radius = if what == "lantern" { 0.1 } else { 0.45 };
        commands.spawn((
            Name::new(format!("Light of a {what} on {place}")),
            PointLight {
                color: Color::linear_rgb(1.0, 0.52, 0.20),
                intensity: lumens,
                range: 7.0,
                radius,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(at),
        ));
    }
    // Fires of one size share their meshes.
    let mut sizes: Vec<([f32; 2], Arc<[Handle<Mesh>]>)> = Vec::new();
    for (k, (at, [wide, high])) in fires.enumerate() {
        let known = sizes.iter().find(|(size, _)| *size == [wide, high]);
        let beats = known.map(|(_, beats)| beats.clone()).unwrap_or_else(|| {
            let hearth = Hearth {
                at: Vec3::ZERO,
                wide,
                high,
            };
            let beats = beats(meshes, &hearth);
            sizes.push(([wide, high], beats.clone()));
            beats
        });
        // All that a tongue can reach (`no_flame_has_an_edge`).
        let [side, up] = [wide + 0.4, high * 1.1];
        commands.spawn((
            Name::new(format!("A fire of {place}")),
            Forge {
                beats,
                first: k * 31,
            },
            // Until it is first seen.
            Mesh3d(meshes.add(idle_batch_mesh())),
            MeshMaterial3d(flames.clone()),
            Transform::from_translation(at),
            NotShadowCaster,
            NoAutoAabb,
            Aabb::from_min_max(vec3(-side, -0.01, -side), vec3(side, up, side)),
            VisibilityRange::abrupt(0.0, SEEN_M),
        ));
    }
}

/// The flames as they are now, where somebody sees them.
pub(super) fn burn(time: Res<Time>, mut fires: Query<(&Forge, &ViewVisibility, &mut Mesh3d)>) {
    let beat = (time.elapsed_secs_wrapped() * BEATS_HZ) as usize;
    for (forge, seen, mut mesh) in &mut fires {
        let now = &forge.beats[(beat + forge.first) % BEATS];
        if seen.get() && mesh.0 != *now {
            mesh.0 = now.clone();
        }
    }
}
