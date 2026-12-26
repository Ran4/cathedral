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
    controller::{CollisionWorld, PlayerCamera},
    ground::Stone,
    materials::load_repeating_texture,
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, math::vec3, prelude::*};
use std::collections::BTreeMap;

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
pub(super) fn prism(numbers: &[f32]) -> (Vec<[f32; 2]>, [f32; 2]) {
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

/// What the workshops have put out on the street.
pub(in crate::city) fn stand(world: &mut CollisionWorld, trial: Option<&View>) {
    for line in KNOWN
        .streets
        .iter()
        .flat_map(|street| told(street, "thing"))
    {
        if line.cities & city(line.house, trial) != 0 {
            let lift = trial.map_or(0.0, |view| view.town_lift(line.house));
            let (ring, [low, high]) = prism(&line.numbers);
            world.add_convex_prism(&ring, low + lift, high + lift);
        }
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
pub(super) struct Lit {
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

/// The fires of a street, from the middle of them all.
#[derive(Component)]
pub(in crate::city) struct Forges(Vec<Hearth>);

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
    for (what, (at, more)) in forges.chain(lanterns) {
        commands.spawn((
            Name::new(format!("Light of a {what} on {}", street.name)),
            PointLight {
                color: Color::linear_rgb(1.0, 0.52, 0.20),
                intensity: more[0],
                range: 7.0,
                radius: 0.1,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(at),
        ));
    }
    let fires: Vec<_> = of_the_city("fire").collect();
    if fires.is_empty() {
        return;
    }
    let middle = fires.iter().map(|(at, _)| *at).sum::<Vec3>() / fires.len() as f32;
    let hearths = fires.into_iter().map(|(at, more)| Hearth {
        at: at - middle,
        wide: more[0],
        high: more[1],
    });
    commands.spawn((
        Name::new(format!("The fires of {}", street.name)),
        Forges(hearths.collect()),
        Mesh3d(meshes.add(idle_batch_mesh())),
        MeshMaterial3d(flames.clone()),
        Transform::from_translation(middle),
        NotShadowCaster,
        // Its mesh begins as a triangle without a size.
        NoFrustumCulling,
    ));
}

/// The flames as they are now, where somebody is near enough to see them.
pub(super) fn burn(
    time: Res<Time>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut fires: Query<(&Forges, &Transform, &Mesh3d, &mut Visibility)>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mut batch: Local<BatchScratch>,
) {
    let (Ok(camera), Some(mut meshes)) = (camera.single(), meshes) else {
        return;
    };
    for (forges, place, mesh, mut seen) in &mut fires {
        let near = camera.translation().distance(place.translation) < SEEN_M;
        seen.set_if_neq(if near {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !near {
            continue;
        }
        for (k, hearth) in forges.0.iter().enumerate() {
            fire::blaze(&mut batch, hearth, time.elapsed_secs() + 4.7 * k as f32);
        }
        write_batch_mesh_reusing(&mut meshes, &mesh.0, &mut batch);
    }
}
