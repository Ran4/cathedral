//! Saint Maren's: a low old church with a turret for its one bell, the churchyard with its
//! gate, and the charnel house behind what a fire left of an older one.
//!
//! In the plan the church is one great cross with thick arms. The walking net goes round
//! that, and so do the doors, the places to stand and the shelter by the north door. The
//! church is smaller and stands well within its old walls, and what is left is the
//! churchyard, where only the player walks. Heights are counted from the floor of the
//! church.

mod bell;
mod charnel;
mod church;
mod grave;
pub(super) mod shape;
#[cfg(test)]
mod tests;
pub(super) mod worn;
mod yard;

use super::{
    CityMaterials, MeshData,
    cathedral::carve::{Carving, Span, Wall, beside, block, split, weather},
    ilvane::{
        self, Solid, brighten, embossed, solid,
        stone::{SOIL, join, moss},
    },
    terrain_trial,
};
use crate::{
    controller::CollisionWorld, materials::load_repeating_texture, soundscape::SMALLVOICE_TOWER,
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use shape::{Batches, Hall};

pub(super) use yard::GARTHS;

/// The zero of what fades with the distance: the shader measures from there, and not from
/// where the thing is seen.
const HEART: Vec3 = Vec3::new(-150., 0., -267.);

/// The grass, and the flags of the path through it. In the shade of the church both were black at
/// noon, and under the moon as well. So they give back so many times more of the light there, by
/// day and in the dark (`ilvane::wet`). The path is always the lighter of the two.
const TURF_BATCH: &str = "Saint Maren's turf";
const PATH_BATCH: &str = "Saint Maren's path";
pub(super) const LIFTED: [(&str, [f32; 2]); 2] =
    [(TURF_BATCH, [2., 3.8]), (PATH_BATCH, [1.6, 4.2])];

pub(super) const CHURCH: &str = "named_saint_marens";
pub(super) const CHARNEL: &str = "named_charnel_house";

/// These two are carved here. The builder of the ordinary houses leaves out their walls,
/// windows and roofs, and still hangs their doors, for people live behind both.
pub(super) fn carves(id: &str) -> bool {
    id == CHURCH || id == CHARNEL
}

pub(super) fn install(app: &mut App) {
    bell::install(app);
}

/// The height of the bell over the floor: it hangs where it is heard from.
fn bell_height(street: &dyn Fn(Vec2) -> f32) -> f32 {
    SMALLVOICE_TOWER.y + street(SMALLVOICE_TOWER.xz())
}

/// Where whoever stands before the door of the charnel house has their feet.
fn threshold(street: &dyn Fn(Vec2) -> f32) -> f32 {
    street(charnel::face().at(0., 0., 0.5).xz())
}

/// All of it in one batch to a material. `base` is the floor of the charnel house over that
/// of the church.
fn carved(street: &dyn Fn(Vec2) -> f32, base: f32) -> Batches {
    let mut b = Batches::new();
    church::build(&mut b, street);
    church::bearings(&mut b, bell_height(street) + bell::AXLE - 0.1);
    yard::build(&mut b, street);
    charnel::build(&mut b, threshold(street), base);
    // As light as in the picture of the lore, where the sun is on the great gable.
    for stone in [&mut b.wall, &mut b.stone, &mut b.blocks, &mut b.path] {
        brighten(&mut stone.mesh, [1.65, 1.70, 1.86]);
    }
    brighten(&mut b.rubble.mesh, [1.30, 1.33, 1.44]);
    // Rain runs black from the eaves of the church and from those of the turret.
    weather(&mut b.lime.mesh, &[5.2, 13.6]);
    for stone in [
        &mut b.wall,
        &mut b.stone,
        &mut b.blocks,
        &mut b.path,
        &mut b.rubble,
    ] {
        weather(&mut stone.mesh, &[5.2, 13.6]);
        moss(&mut stone.mesh);
        dull(&mut stone.mesh);
    }
    b
}

/// What lies level has the sun full on it, and with its moss it would shine as yellow as straw
/// among the stones. It is dark with wet and lichen.
fn dull(mesh: &mut MeshData) {
    for (n, colour) in mesh.normals.iter().zip(&mut mesh.colors) {
        let level = ((n[1] - 0.35) / 0.4).clamp(0., 1.);
        colour[0] *= 1. - 0.52 * level;
        colour[1] *= 1. - 0.48 * level;
        colour[2] *= 1. - 0.32 * level;
    }
}

fn upright([x0, z0, x1, z1]: [f32; 4], y: Span) -> Solid {
    ([[x0, z0], [x1, z0], [x1, z1], [x0, z1]], y)
}

/// A post or a pier with its middle at `p`, from the ground to `top` over it.
fn post(p: Vec2, half: f32, top: f32, street: &dyn Fn(Vec2) -> f32) -> Solid {
    let foot = street(p);
    let ring = [p.x - half, p.y - half, p.x + half, p.y + half];
    upright(ring, [foot - 0.5, foot + top])
}

/// What stops the player within the old walls at the height of a body.
fn low_solids(street: &dyn Fn(Vec2) -> f32) -> Vec<Solid> {
    let halls = church::halls();
    let walls = church::BLOCKS.iter().zip(&halls);
    let mut all: Vec<Solid> = walls
        .map(|(plan, hall)| upright(*plan, [SOIL, hall.eaves]))
        .collect();
    let half = church::PIER_HALF;
    for (hall, side, out, piers) in church::PIERS {
        let w = halls[hall].flank(side);
        for s in piers {
            let u = beside(0., side, [s - half, s + half]);
            all.push(solid(&w, [u, [SOIL, 2.4], [0., out]]));
            let top = halls[hall].eaves - 0.7;
            all.push(solid(&w, [u, [2.4, top], [0., out / 2.]]));
        }
    }
    for run in yard::WALLS {
        for pair in run.windows(2) {
            let (from, to) = (Vec2::from_array(pair[0]), Vec2::from_array(pair[1]));
            all.extend(fenced([from, to], street));
        }
    }
    for [x, z, turn, tall, wide, shape] in yard::graves() {
        // One steps over those that lie down.
        if shape > yard::CROSS {
            continue;
        }
        let foot = street(vec2(x, z));
        let w = Wall::new(vec3(x, 0., z), yard::facing(turn));
        let u = [-wide / 2., wide / 2.];
        all.push(solid(&w, [u, [foot - 0.3, foot + tall], [-0.07, 0.07]]));
    }
    let gate = yard::gate_front();
    for [u, d] in &yard::GATE_POSTS[2..] {
        all.push(post(gate.at(*u, 0., *d).xz(), yard::POST_HALF, 2.5, street));
    }
    let pier = yard::PIER.into();
    all.push(post(pier, yard::PIER_HALF, yard::PIER_TOP, street));
    all
}

/// The wall of the churchyard with its fence, in pieces that follow the ground.
fn fenced([from, to]: [Vec2; 2], street: &dyn Fn(Vec2) -> f32) -> Vec<Solid> {
    let way = (to - from).normalize();
    let side = way.perp() * yard::WALL_HALF;
    let ends = [-yard::WALL_HALF, from.distance(to) + yard::WALL_HALF];
    let piece = |[s, t]: Span| {
        let (a, z) = (from + way * s, from + way * t);
        let (low, high) = (street(a).min(street(z)), street(a).max(street(z)));
        let ring = [a - side, z - side, z + side, a + side].map(|p| p.to_array());
        (ring, [low - 0.5, high + yard::FENCE_TOP])
    };
    split(ends, 2.5).into_iter().map(piece).collect()
}

/// What stands before the old walls, in the margin that the walking net leaves free and in
/// the corners that nobody's way goes through.
fn street_solids(street: &dyn Fn(Vec2) -> f32) -> Vec<Solid> {
    let gate = yard::gate_front();
    let porch = church::porch_front();
    let posts = yard::GATE_POSTS[..2].iter().map(|at| (gate, *at));
    let posts = posts.chain(church::PORCH_POSTS.map(|at| (porch, at)));
    let mut all: Vec<Solid> = posts
        .map(|(w, [u, d])| post(w.at(u, 0., d).xz(), yard::POST_HALF, 2.5, street))
        .collect();
    let [u, y, d] = charnel::TOOLS;
    let foot = threshold(street);
    all.push(solid(&charnel::face(), [u, y.map(|y| y + foot), d]));
    all
}

/// Everything over the heads of people: the roofs in steps, the turret, the roofs on posts
/// and what still stands of the burnt wall.
fn high_solids(street: &dyn Fn(Vec2) -> f32, base: f32) -> Vec<Solid> {
    let mut all = Vec::new();
    let mut roof = |hall: &Hall, foot: f32| {
        let rise = hall.ridge - hall.eaves;
        for (share, reach) in [(0.35, 0.65), (0.7, 0.3), (0.95, 0.05)] {
            let half = hall.half * reach;
            let y = [hall.eaves, hall.eaves + rise * share].map(|y| y + foot);
            all.push(solid(&hall.front, [[-half, half], y, [-hall.long, 0.]]));
        }
    };
    for hall in church::halls() {
        roof(&hall, 0.);
    }
    roof(&charnel::hall(0.), base);
    let ([x, z], half) = (church::TURRET, church::TURRET_HALF);
    let ring = [x - half, z - half, x + half, z + half];
    all.push(upright(ring, [church::CHAMBER[0] - 4., church::CAP - 1.]));
    let gate = yard::gate_front();
    let [half, deep] = yard::GATE_SIZE;
    let low = street(gate.at(0., 0., -1.).xz()) + 2.6;
    all.push(solid(
        &gate,
        [[-half, half], [low, low + 1.2], [-deep, 0.4]],
    ));
    let porch = church::porch_front();
    let low = street(porch.at(0., 0., -1.).xz()) + 2.6;
    let half = church::PORCH_HALF;
    all.push(solid(
        &porch,
        [[-half, half], [low, low + 1.2], [-5.6, 0.4]],
    ));
    let burnt = charnel::face();
    let foot = threshold(street);
    for pair in charnel::TORN.windows(2) {
        let ([u0, y0], [u1, y1]) = (pair[0], pair[1]);
        let top = (y0 + y1) / 2.;
        if top > 3. {
            let y = [2.6, top].map(|y| y + foot);
            all.push(solid(&burnt, [[u0, u1], y, [-charnel::THICK, 0.]]));
        }
    }
    all
}

/// The pit and the earth out of it. Nobody falls into the one, for the ground of the level city is
/// whole to walk on, and nobody jumps over what stops them.
fn dug_solids(street: &dyn Fn(Vec2) -> f32) -> [Solid; 2] {
    let ([x, z], half) = (grave::HEAP, grave::HEAP_HALF.map(|half| half * 0.9));
    let heap = [x - half[0], z - half[1], x + half[0], z + half[1]];
    [(grave::PIT, 1.3), (heap, grave::HEAP_HIGH)].map(|(ring, high)| {
        let foot = street(vec2((ring[0] + ring[2]) / 2., (ring[1] + ring[3]) / 2.));
        upright(ring, [foot - 0.3, foot + high])
    })
}

/// The walking net was baked before the grave was there. So this comes after `build_city`, until
/// the net is baked again ("En andra bakning" in `features/gangvagarna_bakas_om.md`).
pub(super) fn dig(
    mut collision_world: ResMut<CollisionWorld>,
    trial: Option<Res<super::terrain_trial::View>>,
) {
    let view = trial.as_deref();
    let floor = view.map_or(0., |view| view.town_lift(CHURCH));
    let street = |at: Vec2| view.map_or(0., |view| view.ground(at)) - floor;
    add(&mut collision_world, dug_solids(&street).to_vec(), floor);
}

/// The soil of the level city is one sheet [x0, x1, z0, z1]. This is all of it but the open grave, in
/// pieces that meet at their corners.
pub(super) fn round_the_grave([x0, x1, z0, z1]: [f32; 4]) -> impl Iterator<Item = [f32; 4]> {
    let [left, back, right, front] = grave::PIT;
    let along = [[x0, left], [left, right], [right, x1]];
    let across = [[z0, back], [back, front], [front, z1]];
    let all = (0..9).filter(|i| *i != 4);
    all.map(move |i| {
        let ([a, c], [e, g]) = (along[i / 3], across[i % 3]);
        [a, c, e, g]
    })
}

fn add(world: &mut CollisionWorld, solids: Vec<Solid>, floor: f32) {
    for (ring, y) in solids {
        world.add_convex_prism(&ring, y[0] + floor, y[1] + floor);
    }
}

/// The church and its yard, in the place of the one great block.
pub(super) fn wall_in(
    world: &mut CollisionWorld,
    ground: &dyn Fn(Vec2) -> f32,
    floor: f32,
    climbs: bool,
) {
    let street = |at: Vec2| ground(at) - floor;
    add(world, low_solids(&street), floor);
    if climbs {
        // The streets of the city that climbs end at the walls of its houses.
        for ([from, to], top) in lawn(ground) {
            world.add_box(vec3(from.x, top - 1., from.y), vec3(to.x, top, to.y));
        }
    }
}

/// What the player walks on in the churchyard: slabs that follow the ground, with their tops.
fn lawn(ground: &dyn Fn(Vec2) -> f32) -> Vec<([Vec2; 2], f32)> {
    let mut slabs = Vec::new();
    for [x0, z0, x1, z1] in GARTHS {
        for x in split([x0, x1], 1.) {
            for z in split([z0, z1], 1.) {
                let (from, to) = (vec2(x[0], z[0]), vec2(x[1], z[1]));
                slabs.push(([from, to], ground((from + to) / 2.)));
            }
        }
    }
    slabs
}

/// The walking net is baked from the solids of `build_city`. These posts came later, and
/// leave the net as it is.
pub(super) fn stand(
    mut collision_world: ResMut<CollisionWorld>,
    trial: Option<Res<terrain_trial::View>>,
) {
    let view = trial.as_deref();
    let floor = view.map_or(0., |view| view.town_lift(CHURCH));
    let street = |at: Vec2| view.map_or(0., |view| view.ground(at)) - floor;
    add(&mut collision_world, street_solids(&street), floor);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    collision_world: &mut CollisionWorld,
    ground: &dyn Fn(Vec2) -> f32,
    lift: &dyn Fn(&str) -> f32,
) {
    let [floor, low] = [CHURCH, CHARNEL].map(lift);
    let street = |at: Vec2| ground(at) - floor;
    add(collision_world, high_solids(&street, low - floor), floor);
    let mut b = carved(&street, low - floor);
    join(&mut b.stone.mesh, std::mem::take(&mut b.wall.mesh), 0.);
    let ashlar = materials.add(ilvane::masonry(assets, ilvane::ASHLAR));
    let rubble = materials.add(ilvane::masonry(assets, ilvane::RUBBLE));
    // No light comes out of the church, and little of the sky is seen in its old panes.
    let glass = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.012, 0.014, 0.017),
        perceptual_roughness: 0.55,
        reflectance: 0.25,
        ..default()
    });
    let plain = materials.add(StandardMaterial {
        perceptual_roughness: 1.,
        reflectance: 0.1,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    // The yard of the city lies on its streets, and is drawn as they are. This is grass.
    let turf = materials.add(StandardMaterial {
        base_color_texture: Some(load_repeating_texture(
            assets,
            "textures/ombreval_yard_ground.png",
        )),
        perceptual_roughness: 1.,
        reflectance: 0.1,
        ..default()
    });
    let place = Transform::from_xyz(0., floor, 0.);
    let flat = |part: MeshData| part.into_mesh();
    let around = |mut part: MeshData| {
        for p in &mut part.positions {
            *p = (Vec3::from_array(*p) - HEART).to_array();
        }
        part.into_mesh()
    };
    // From up in the city nobody sees a blade of grass or the bars of a fence.
    let near = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 125.0..145.0,
        use_aabb: false,
    };
    let [shadow, bare] = [true, false];
    for (mesh, material, name, shadow, far) in [
        (
            embossed(b.stone.mesh),
            &ashlar,
            "Saint Maren's walls",
            shadow,
            true,
        ),
        (
            embossed(b.blocks.mesh),
            &ashlar,
            "Saint Maren's blocks",
            bare,
            true,
        ),
        (embossed(b.path.mesh), &ashlar, PATH_BATCH, bare, true),
        (
            embossed(b.rubble.mesh),
            &rubble,
            "Saint Maren's rubble",
            shadow,
            true,
        ),
        (
            flat(b.lime.mesh),
            &city.plaster,
            "Saint Maren's plaster",
            bare,
            true,
        ),
        (
            flat(b.wood.mesh),
            &city.timber,
            "Saint Maren's oak",
            shadow,
            true,
        ),
        (
            flat(b.tile.mesh),
            &city.terracotta,
            "Saint Maren's tiles",
            shadow,
            true,
        ),
        (
            flat(b.slate.mesh),
            &city.slate,
            "Saint Maren's slates",
            shadow,
            true,
        ),
        (
            flat(b.glass.mesh),
            &glass,
            "Saint Maren's glass",
            bare,
            true,
        ),
        (flat(b.turf.mesh), &turf, TURF_BATCH, bare, true),
        (
            around(b.iron.mesh),
            &city.iron,
            "Saint Maren's ironwork",
            bare,
            false,
        ),
        (
            around(b.plain.mesh),
            &plain,
            "Saint Maren's grass",
            bare,
            false,
        ),
    ] {
        let mut batch = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            place,
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if !far {
            let place = Transform::from_translation(HEART + Vec3::Y * floor);
            batch.insert((near.clone(), place));
        }
    }
    lantern(commands, meshes, city, threshold(&street) + floor);
    let bell = SMALLVOICE_TOWER.with_y(bell_height(&street) + floor);
    bell::spawn(commands, meshes, city, bell);
}

/// It burns by the door of the charnel house by day and by night.
fn lantern(commands: &mut Commands, meshes: &mut Assets<Mesh>, city: &CityMaterials, foot: f32) {
    let [u, y, d] = charnel::LANTERN;
    let at = charnel::face().at(u, y + foot, d);
    let mut flame = Carving::new(1.);
    let middle = Wall::new(Vec3::ZERO, Vec3::NEG_X);
    let half = [-0.075, 0.075];
    block(&mut flame, &middle, half, [-0.17, 0.12], half);
    commands.spawn((
        Name::new("The lantern of the charnel house"),
        Mesh3d(meshes.add(flame.mesh.into_mesh())),
        MeshMaterial3d(city.lantern_glass.clone()),
        NotShadowCaster,
        PointLight {
            color: Color::srgb(1., 0.62, 0.28),
            intensity: 200_000.,
            range: 8.,
            radius: 0.08,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
    ));
}
