//! The loft over the public room: a stair up from the passage, a corridor, the rooms of four who
//! live there, and the chamber that one can rent (`features/implemented/eget_rum.md`).
//!
//! `scripts/hungry_ox/loft.py` makes the form and `loft_bake.py` works out the light in it, as for
//! the room below. Here the light lies in three layers on the same faces: what always burns, the
//! daylight from the windows in its colour of the hour, and the candles of the evening, which the
//! neighbours light at dusk and put out at bedtime. The floors lie as high over that of the house in
//! both cities, so one file does for both, and so do the nodes in `rooms.json`.
//!
//! All counts as in `hungry_ox`: along the front, up from the floor of the house, and into it.

pub(crate) mod chamber;
#[cfg(test)]
pub(super) mod tests;

use super::{
    ALONG, CORNER, HOUSE, INTO, LEAST, SIZE, Solid, TO_THE_CUT, all_round, lit, own,
    rooms::{self, InSight},
};
use crate::{
    city::{
        FacadeOpening, MeshData, OPENING_DEPTH, OpeningKind, add_glass, add_oriented_box, lettering,
        pack::{self, Batch},
        shutters::Shutters,
        terrain_trial::View,
    },
    controller::PlayerCamera,
    lantern::show::Picture,
    materials::load_repeating_texture,
    smart_actors::WorldClockState,
};
use bevy::{light::NotShadowCaster, math::vec2, prelude::*, render::render_resource::Face};
use std::collections::HashMap;

/// The corridor and the stair, and the rooms in the order of the file.
pub(in crate::city) const ZONES: usize = 5;
pub(in crate::city) const CHAMBER: usize = 4;
const NAMES: [&str; ZONES] = [
    "stair",
    "blue room",
    "green room",
    "ochre room",
    "red chamber",
];

/// The boards up there, and the ceiling over them.
pub(crate) const FLOOR: f32 = 3.90;
pub(super) const HIGH: f32 = FLOOR + 2.40;
/// Whoever is over this in the house is in the loft, and not in the room under it.
pub(crate) const UP: f32 = 3.5;
/// What one reads before the door at the head of the stair, which was nailed up for good (`plan.SHUT`).
pub(crate) const NAILED_UP: &str = "This door is nailed up";
/// Where whoever stands before it is, and no wall is between.
const BEFORE_IT: Rect = Rect {
    min: vec2(11.25, 9.15),
    max: vec2(12.45, 10.55),
};
/// The first step, just inside the stair door. From there on the stair is hollow.
const FIRST_STEP: f32 = 0.195;
/// Where the stair door is in the wall of the passage, and how high it is.
const STAIR_DOOR: Rect = Rect {
    min: vec2(10.74, 3.30),
    max: vec2(11.06, 4.40),
};
const STAIR_DOOR_HEAD: f32 = 2.395;
/// The stair with its door and its landing, as far as the corridor.
const STAIR: Rect = Rect {
    min: vec2(10.92, 3.30),
    max: vec2(12.45, 9.26),
};
/// The floors up there, along the front and into the house.
const ROOMS: [(usize, Rect); 6] = [
    (0, rect(11.25, 9.26, 12.45, 21.0)),
    (0, rect(12.45, 19.7, 17.2, 21.0)),
    (1, rect(12.65, 9.46, 19.55, 13.9)),
    (2, rect(12.65, 14.1, 19.55, 19.5)),
    (3, rect(9.10, 10.5, 11.05, 15.5)),
    (CHAMBER, rect(15.0, 21.2, 19.55, 27.55)),
];
/// The windows in the wall to the Cut: the room behind, and from where to where along the wall. The
/// daylight of the file comes in by them.
pub(super) const WINDOWS: [(usize, [f32; 2]); 3] = [
    (1, [10.64, 11.64]),
    (2, [16.54, 17.54]),
    (CHAMBER, [22.03, 23.03]),
];
const SILL: f32 = FLOOR + 0.62;
const HEAD: f32 = FLOOR + 1.97;
/// How much of the sky is over the eaves on the other side, as `loft_bake.py` has it.
const OVER_THE_WAY: f32 = 0.85;
/// The middle of the sill of the last of them, along that wall and up.
pub(super) const LODGERS_SILL: [f32; 2] = [(WINDOWS[2].1[0] + WINDOWS[2].1[1]) * 0.5, SILL];
/// The lodger's window has two casements, and the one towards the lane stands open.
const CASEMENT: f32 = 0.5;
const AJAR: f32 = 1.25;

const fn rect(u0: f32, v0: f32, u1: f32, v1: f32) -> Rect {
    Rect {
        min: vec2(u0, v0),
        max: vec2(u1, v1),
    }
}

/// The colour of every room is on its door, its window and its walls.
const BLUE: [f32; 3] = [0.055, 0.15, 0.34];
const GREEN: [f32; 3] = [0.07, 0.21, 0.085];
const OCHRE: [f32; 3] = [0.50, 0.27, 0.05];
const RED: [f32; 3] = [0.40, 0.045, 0.028];
const SEA: [f32; 3] = [0.045, 0.16, 0.15];
const PAINT: [[f32; 3]; ZONES] = [SEA, BLUE, GREEN, OCHRE, RED];

static LOFT: &[u8] = include_bytes!("../../../assets/places/hungry_ox_loft.bin");
const MAGIC: &[u8] = b"OXLOFT01";
const TOLD: &str = include_str!("../../../assets/places/hungry_ox_loft.tsv");

/// The numbers after a word, of every line that begins with it.
pub(super) fn told(what: &str) -> impl Iterator<Item = Vec<f32>> + '_ {
    let lines = TOLD.lines().map(|line| line.split('\t'));
    let lines = lines.filter_map(move |mut line| (line.next() == Some(what)).then_some(line));
    lines.map(|line| line.map(|n| n.parse().unwrap()).collect())
}

/// Whether somebody stands before the door that is nailed up. The height is over the floor of the house.
pub(crate) fn is_before_the_nailed_door(at: Vec3) -> bool {
    at.y > UP && BEFORE_IT.contains(own(at.xz()))
}

/// Which part of the loft somebody is in, over the floor of the house. The doorways go to one of
/// the two that they join.
pub(crate) fn zone(at: Vec3) -> Option<usize> {
    let plan = own(at.xz());
    if !(-0.1..HIGH + 0.1).contains(&at.y) {
        return None;
    }
    if STAIR.contains(plan) {
        return Some(0);
    }
    let near = |by: f32| {
        ROOMS
            .iter()
            .find(|(_, room)| room.inflate(by).contains(plan))
    };
    let found = near(0.0).or_else(|| near(0.2)).filter(|_| at.y > UP)?;
    Some(found.0)
}

/// Is this place, along the front and into the house, on the stair or in one of these rooms?
pub(super) fn holds(at: Vec2, up: bool) -> bool {
    let near = |(_, room): &(usize, Rect)| room.inflate(0.2).contains(at);
    STAIR.contains(at) || (up && ROOMS.iter().any(near))
}

/// Does something that stands here in the plan of the house, from this height to that, come into one of these rooms?
pub(super) fn is_cut_by(what: Rect, [low, high]: [f32; 2]) -> bool {
    let meets = |(_, room): &(usize, Rect)| !room.intersect(what).is_empty();
    low < HIGH && high > FLOOR && ROOMS.iter().any(meets)
}

/// How much of the sky somebody has before them who stands up here. Only the windows let any in.
pub(super) fn sky_within(zone: usize, plan: Vec2) -> f32 {
    let at = own(plan);
    let Some((_, [from, to])) = WINDOWS.iter().find(|(room, _)| *room == zone) else {
        return 0.0;
    };
    let far = (SIZE.x - at.x).max(0.3);
    let wide = (to - at.y).atan2(far) - (from - at.y).atan2(far);
    let half = (HEAD - SILL) * 0.5;
    wide * half / half.hypot(far) / std::f32::consts::PI
}

/// How many lumens all lamps of a zone have together, or all its candles, and how many square metres its floor has.
pub(super) fn lumens(what: &'static str, zone: usize) -> f32 {
    told(what).filter(|lamp| lamp[0] as usize == zone).map(|lamp| lamp[4]).sum()
}

pub(super) fn floor(zone: usize) -> f32 {
    let rooms = ROOMS.iter().filter(|(of, _)| *of == zone);
    rooms.map(|(_, room)| room.size().element_product()).sum()
}

/// Where somebody up here hears the company in the room from, over the floor of the house. It comes
/// up the stair, and through the boards, where it is as if it were far below.
pub(super) fn heard_from(plan: Vec2, zone: usize, heads: f32, room: Vec2) -> Vec3 {
    const BELOW: f32 = 7.0;
    let at = own(plan);
    let door = STAIR_DOOR.center();
    let way = if zone == 0 {
        ((at.y - STAIR.min.y) / 16.0).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let from = door.lerp(room, way);
    let plan = CORNER + ALONG * from.x + INTO * from.y;
    vec3(plan.x, heads - BELOW * way, plan.y)
}

// ------------------------------------------------------------------ the house round it

/// The windows of the loft, as the wall has them, take the place of those of the plain house.
pub(super) fn wall_up(openings: &mut [Vec<FacadeOpening>]) {
    openings[1].retain(|opening| {
        let half = opening.width * 0.5;
        let meets = |(_, [from, to]): &(usize, [f32; 2])| {
            opening.along + half > *from && opening.along - half < *to
        };
        opening.min_y() > HIGH || opening.max_y() < UP || !WINDOWS.iter().any(meets)
    });
}

/// Their holes in the wall to the Cut.
pub(super) fn cut(openings: &mut [Vec<FacadeOpening>]) {
    for (_, [from, to]) in WINDOWS {
        openings[1].push(FacadeOpening {
            along: (from + to) * 0.5,
            center_y: (SILL + HEAD) * 0.5,
            width: to - from,
            height: HEAD - SILL,
            hash: 0,
            kind: OpeningKind::Door,
        });
    }
}

/// What the plain colour of a beam is, which the brush is laid over (`gator.rs`).
const TIMBER: [f32; 3] = [0.0270, 0.0160, 0.0090];

fn painted(zone: usize) -> [f32; 3] {
    std::array::from_fn(|k| 0.62 * PAINT[zone][k] / TIMBER[k])
}

/// The glass and the frames of those windows, in the colours of the rooms. Mere and Dunn have
/// shutters. One casement of the lodger's stands open over the Cut.
pub(in crate::city) fn glaze(
    windows: &mut MeshData,
    frames: &mut MeshData,
    shutters: &mut Shutters,
    trial: Option<&View>,
) {
    let lift = trial.map_or(0.0, |view| view.town_lift(HOUSE));
    let middle = (SILL + HEAD) * 0.5 + lift;
    let tall = (HEAD - SILL) * 0.5;
    for (zone, [from, to]) in WINDOWS {
        frames.set_brush(painted(zone));
        let half = (to - from) * 0.5;
        let wall = CORNER + ALONG * SIZE.x + INTO * ((from + to) * 0.5);
        super::casing(frames, TO_THE_CUT, wall, middle, [half, tall]);
        if zone != CHAMBER {
            super::pane(windows, TO_THE_CUT, wall, middle, [half, tall]);
            super::leads(frames, TO_THE_CUT, wall, middle, [half, tall]);
            // The low bits choose which houses have shutters, and the high ones when they move.
            let opening = FacadeOpening {
                along: 0.0,
                center_y: middle,
                width: half * 2.0,
                height: tall * 2.0,
                hash: 0x5a00_0000 * zone as u32,
                kind: OpeningKind::Window { shutters: true },
            };
            shutters.add(frames, wall, ALONG, &opening);
            continue;
        }
        // The one that is shut, towards the front.
        let shut = wall - INTO * (half - CASEMENT * 0.5);
        super::pane(windows, TO_THE_CUT, shut, middle, [CASEMENT * 0.5, tall]);
        super::leads(frames, TO_THE_CUT, shut, middle, [CASEMENT * 0.5, tall]);
        // The other hangs on the far side of the window, and has swung out over the street.
        let hinge = wall + INTO * (half - 0.03) + ALONG * 0.03;
        let (sin, cos) = AJAR.sin_cos();
        let leaf = -INTO * cos + ALONG * sin;
        let out = ALONG * cos + INTO * sin;
        let reach = CASEMENT - 0.04;
        let high = tall - 0.03;
        let at = |along: f32, up: f32| {
            let plan = hinge + leaf * along;
            vec3(plan.x, middle + up, plan.y)
        };
        let stile = Vec3::new(0.025, high, 0.02);
        let rail = Vec3::new(reach * 0.5, 0.028, 0.02);
        for (along, up, size) in [
            (0.025, 0.0, stile),
            (reach - 0.025, 0.0, stile),
            (reach * 0.5, high - 0.028, rail),
            (reach * 0.5, 0.028 - high, rail),
            (reach * 0.5, 0.0, Vec3::new(reach * 0.5, 0.010, 0.008)),
            (reach * 0.5, 0.0, Vec3::new(0.010, high, 0.008)),
        ] {
            add_oriented_box(frames, at(along, up), size, leaf);
        }
        for face in [out, -out] {
            add_glass(
                windows,
                hinge + leaf * (reach * 0.5) + face * OPENING_DEPTH,
                leaf,
                face,
                &FacadeOpening {
                    along: 0.0,
                    center_y: middle,
                    width: reach - 0.10,
                    height: high * 2.0 - 0.10,
                    hash: 0,
                    kind: OpeningKind::Window { shutters: false },
                },
            );
        }
    }
    frames.reset_brush();
}

/// So many panes come from `glaze`, and whose candle each has.
pub(in crate::city) const PANES: [usize; 5] = [1, 2, CHAMBER, CHAMBER, CHAMBER];

/// What stands on these floors.
pub(super) fn things() -> impl Iterator<Item = Solid> {
    told("thing").map(|n| {
        let ring = n[3..].chunks_exact(2);
        let ring = ring.map(|p| [CORNER.x + p[0], CORNER.y + p[1]]);
        (ring.collect(), n[1], n[2])
    })
}

/// Cut the stair door out of the wall of the passage, in a mesh of the taproom.
pub(super) fn open_the_stair(mesh: &mut MeshData) {
    let place = |mesh: &MeshData, corner: u32| {
        let [x, y, z] = mesh.positions[corner as usize];
        vec3(vec2(x, z).dot(ALONG), y, vec2(x, z).dot(INTO))
    };
    // Four planes round the door: how far a point is outside each.
    let outside = |at: Vec3| {
        [
            STAIR_DOOR.min.y - at.z,
            at.z - STAIR_DOOR.max.y,
            FIRST_STEP - at.y,
            at.y - STAIR_DOOR_HEAD,
        ]
    };
    let faces = std::mem::take(&mut mesh.indices);
    let mut kept = Vec::with_capacity(faces.len());
    for face in faces.chunks_exact(3) {
        let at = [face[0], face[1], face[2]].map(|corner| place(mesh, corner));
        let meets = at
            .iter()
            .all(|p| (STAIR_DOOR.min.x..STAIR_DOOR.max.x).contains(&p.x))
            && (0..4).all(|k| at.iter().any(|p| outside(*p)[k] < 0.0));
        if !meets {
            kept.extend_from_slice(face);
            continue;
        }
        // What is left after each plane goes on to the next, and what is left after all is the door.
        let mut left = face.to_vec();
        for k in 0..4 {
            let far: Vec<f32> = left.iter().map(|c| outside(place(mesh, *c))[k]).collect();
            let [mut out, mut rest] = [Vec::new(), Vec::new()];
            for i in 0..left.len() {
                let j = (i + 1) % left.len();
                if far[i] >= 0.0 {
                    out.push(left[i]);
                }
                if far[i] <= 0.0 {
                    rest.push(left[i]);
                }
                if far[i] * far[j] < 0.0 {
                    let between = between(mesh, left[i], left[j], far[i] / (far[i] - far[j]));
                    out.push(between);
                    rest.push(between);
                }
            }
            for i in 1..out.len().saturating_sub(1) {
                kept.extend([out[0], out[i], out[i + 1]]);
            }
            left = rest;
            if left.len() < 3 {
                break;
            }
        }
    }
    mesh.indices = kept;
}

/// A new corner on the way from one to another.
fn between(mesh: &mut MeshData, a: u32, b: u32, way: f32) -> u32 {
    fn mix<const N: usize>(of: &mut Vec<[f32; N]>, a: u32, b: u32, way: f32) {
        let (a, b) = (of[a as usize], of[b as usize]);
        of.push(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * way));
    }
    mix(&mut mesh.positions, a, b, way);
    mix(&mut mesh.normals, a, b, way);
    mix(&mut mesh.uvs, a, b, way);
    mix(&mut mesh.colors, a, b, way);
    mesh.positions.len() as u32 - 1
}

// ------------------------------------------------------------------ what is drawn

/// A mesh or a lamp of one of the zones. Those of the evening are there while its candle burns.
#[derive(Component)]
pub(super) struct Upstairs {
    zone: usize,
    evening: bool,
}

/// A lamp, and how strong it is when it burns.
#[derive(Component)]
struct Burns(f32);

/// Where the house stands.
#[derive(Component)]
struct Loft;

/// The candles of those who live here, from nothing to one, and the surfaces that have their light.
#[derive(Resource, Default)]
pub(crate) struct Candles {
    pub(crate) burning: [f32; ZONES],
    /// That on the wall of the chamber. Whoever rents it lights it themselves.
    pub(crate) lodger: f32,
    /// What else burns there: where each flame is, over the floor of the house on the map, and how
    /// strong it is beside the one on the wall.
    pub(crate) set_down: Vec<(Vec3, f32)>,
    /// The same of the player's own lantern, while it burns in the chamber.
    lantern: Option<(Vec3, f32)>,
    lit: [Vec<Handle<StandardMaterial>>; ZONES],
    /// The flames themselves.
    flames: [Option<Handle<StandardMaterial>>; ZONES],
}

/// The habits of each, as `stable_hash` would give them to a house.
const HABITS: [u32; ZONES] = [0, 0x2c81_19d3, 0xb07e_6a45, 0x51f3_c20e, 0];

pub(super) fn install(app: &mut App) {
    app.init_resource::<Candles>().add_systems(
        Update,
        (
            (
                bring_the_lantern,
                light_the_candles,
                show_the_loft.after(rooms::look_about),
                (shine, chamber::relight),
            )
                .chain(),
            (take_down_the_board, write_on_the_door, hang_the_licence),
        ),
    );
}

pub(super) fn furnish(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    assets: &AssetServer,
    place: Transform,
    skylit: &mut Vec<Handle<StandardMaterial>>,
) {
    commands.spawn((Name::new("The loft of the Hungry Ox"), Loft, place));
    let mut candles: [Vec<Handle<StandardMaterial>>; ZONES] = default();
    let mut flames: [Option<Handle<StandardMaterial>>; ZONES] = default();
    let mut chamber = chamber::Chamber::new(place.translation.y);
    let mut made = HashMap::<(char, &str, usize), Handle<StandardMaterial>>::new();
    for Batch { name, mut mesh, .. } in pack::read(LOFT, MAGIC, "hungry_ox_loft.bin").batches {
        for colour in &mut mesh.colors {
            *colour = lit(*colour);
        }
        // The loft is the same in both cities.
        rooms::reach_the_leaves(&mut mesh, &[rooms::IN_HALL], false);
        let mut letters = name.chars();
        let zone = letters.next().and_then(|c| c.to_digit(10)).unwrap() as usize;
        let layer = letters.next().unwrap();
        let what = letters.as_str();
        let evening = layer == '*';
        let own = if evening { zone } else { ZONES };
        let material = made.entry((layer, what, own)).or_insert_with(|| {
            let picture = match what {
                "oak" => Some("textures/ox_oak.ktx2"),
                "lime" => Some("textures/wickmarket_plaster.ktx2"),
                "plain" | "glow" | "flame" => None,
                other => panic!("no material for {other}"),
            };
            let on_top = layer != ' ' || what == "flame";
            let thin = picture.is_none();
            let material = palette.add(StandardMaterial {
                base_color: if on_top { Color::BLACK } else { Color::WHITE },
                base_color_texture: picture.map(|path| load_repeating_texture(assets, path)),
                unlit: true,
                alpha_mode: if on_top {
                    AlphaMode::Add
                } else {
                    AlphaMode::Opaque
                },
                fog_enabled: !on_top,
                depth_bias: match layer {
                    '+' => 1.0,
                    '*' => 2.0,
                    _ => 0.0,
                },
                double_sided: thin,
                cull_mode: (!thin).then_some(Face::Back),
                ..default()
            });
            match layer {
                '+' => skylit.push(material.clone()),
                '*' if what == "flame" => flames[zone] = Some(material.clone()),
                '*' => candles[zone].push(material.clone()),
                _ => {}
            }
            material
        });
        if zone == CHAMBER && layer == ' ' {
            chamber.lay_on(&mesh);
        }
        // The flame on the wall shines only with its own light.
        let drawn = meshes.reserve_handle();
        if zone == CHAMBER && evening && what != "flame" {
            let evening = chamber::Evening::of(&mesh, drawn.clone());
            chamber.evening.push(evening);
        }
        let _ = meshes.insert(&drawn, mesh.into_mesh());
        commands.spawn((
            Name::new(format!("The {} of the Hungry Ox, {name}", NAMES[zone])),
            Upstairs { zone, evening },
            Mesh3d(drawn),
            MeshMaterial3d(material.clone()),
            place,
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
    let paper = palette.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let wall = Upstairs {
        zone: 0,
        evening: false,
    };
    commands
        .spawn((
            Name::new("By the red door"),
            wall,
            place,
            Visibility::Hidden,
        ))
        .with_child((
            Name::new("The licence for the bed"),
            Licence,
            Mesh3d(meshes.add(licence().into_mesh())),
            MeshMaterial3d(paper),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    // For whoever is up there, and for what stands there. The surfaces have their light already.
    let lamps = told("lamp").map(|lamp| (lamp, false));
    for (lamp, evening) in lamps.chain(told("candle").map(|lamp| (lamp, true))) {
        commands.spawn((
            Name::new("Light in the loft of the Hungry Ox"),
            Upstairs {
                zone: lamp[0] as usize,
                evening,
            },
            Burns(lamp[4]),
            PointLight {
                color: Color::linear_rgb(1.0, 0.66, 0.34),
                intensity: if evening { 0.0 } else { lamp[4] },
                range: 4.0,
                radius: 0.08,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(place.translation + vec3(lamp[1], lamp[2], lamp[3])),
            Visibility::Hidden,
        ));
    }
    for (zone, [from, to]) in WINDOWS {
        let day = all_round::day_in(place, TO_THE_CUT, [from, to], [SILL, HEAD], OVER_THE_WAY);
        commands.spawn((Upstairs { zone, evening: false }, day));
    }
    commands.insert_resource(chamber);
    commands.insert_resource(Candles {
        lit: candles,
        flames,
        ..default()
    });
}

/// How strong the lantern is beside the candle on the wall.
const LANTERN: f32 = 0.9;
/// The walls of the chamber have its light in their corners, so they get it anew only so often, and
/// for a step that one sees.
const LANTERN_SECONDS: f32 = 0.05;
const LANTERN_M: f32 = 0.04;

/// What the player's lantern gives the chamber, whether it is in their hand there or stands by the bed.
fn bring_the_lantern(
    time: Res<Time>,
    picture: Option<Res<Picture>>,
    chamber: Option<Res<chamber::Chamber>>,
    mut candles: ResMut<Candles>,
    mut waited: Local<f32>,
) {
    *waited += time.delta_secs();
    let lantern = picture.zip(chamber).and_then(|(picture, chamber)| {
        let at = picture.wick()? - Vec3::Y * chamber.lift;
        let strong = (picture.power * picture.dark * 16.0).round() / 16.0;
        let there = strong > 0.0 && chamber::is_within(at);
        there.then(|| ((at / LANTERN_M).round() * LANTERN_M, strong * LANTERN))
    });
    let goes = lantern.is_none() && candles.lantern.is_some();
    if candles.lantern != lantern && (goes || *waited >= LANTERN_SECONDS) {
        *waited = 0.0;
        candles.lantern = lantern;
    }
}

/// The neighbours have their candles from dusk till bedtime, like everybody in the city.
fn light_the_candles(clock: Option<Res<WorldClockState>>, mut candles: ResMut<Candles>) {
    let clock = clock.filter(|clock| clock.present);
    let burning = std::array::from_fn(|zone| match (&clock, zone) {
        (None, _) | (_, 0) => 0.0,
        // From the street one cannot tell how many they are.
        (_, CHAMBER) => {
            let others = candles.set_down.iter().chain(&candles.lantern);
            let strong = others.map(|(_, by)| *by);
            strong.fold(candles.lodger, f32::max).min(1.0)
        }
        (Some(clock), _) => {
            crate::city::window_candles::evening(HABITS[zone], clock.day, clock.fraction)
        }
    });
    if candles.burning != burning {
        candles.burning = burning;
    }
}

/// Which zones an eye can see. It is along the front and into the house, and over its floor. `hall` is
/// whether it sees the stair or the corridor, by the doors of the house (`rooms::Sight`).
fn seen(eye: Vec2, over: f32, hall: bool) -> [bool; ZONES] {
    let there = CORNER + ALONG * eye.x + INTO * eye.y;
    let there = vec3(there.x, over, there.y);
    if zone(there).is_some() {
        return [true; ZONES];
    }
    // In the rooms to the west one has the corridor before the door, and the doors in that.
    if over > UP && rooms::room_at(there).is_some() {
        return [hall; ZONES];
    }
    let mut seen = [false; ZONES];
    seen[0] = hall;
    // By the windows, and by a door that stands open behind them.
    let out = eye.x - SIZE.x;
    for (zone, [from, to]) in WINDOWS {
        let aside = eye.y - (from + to) * 0.5;
        let far = vec2(out, aside).length();
        let near = if zone == CHAMBER {
            60.0
        } else {
            super::CLEAR_M
        };
        if out > 0.0 && far < near && (to - from) * out / (far * far) >= LEAST {
            seen[zone] = true;
            seen[0] = true;
        }
    }
    seen
}

fn show_the_loft(
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    loft: Query<&Transform, With<Loft>>,
    sight: Res<InSight>,
    candles: Res<Candles>,
    mut parts: Query<(&Upstairs, &mut Visibility)>,
) {
    let (Ok(camera), Ok(house)) = (camera.single(), loft.single()) else {
        return;
    };
    let eye = camera.translation();
    let over = eye.y - house.translation.y;
    let seen = seen(own(eye.xz()), over, sight.sees_the_hall());
    for (part, mut visibility) in &mut parts {
        let there = seen[part.zone] && (!part.evening || candles.burning[part.zone] > 0.0);
        visibility.set_if_neq(if there {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The light of the candles on all that is round them, in steps that nobody sees. In the chamber
/// each corner knows itself what it gets ([`chamber::relight`]).
fn shine(
    candles: Res<Candles>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut lamps: Query<(&Upstairs, &Burns, &mut PointLight)>,
    mut last: Local<[[f32; 2]; ZONES]>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    for zone in 1..ZONES {
        let burning = candles.burning[zone];
        let now = match zone {
            CHAMBER => [f32::from(burning > 0.0), candles.lodger],
            _ => [burning; 2],
        };
        let now = now.map(|by| (by * 64.0).round() / 64.0);
        if last[zone] == now {
            continue;
        }
        last[zone] = now;
        let [around, flame] = now;
        let surfaces = candles.lit[zone].iter().map(|lit| (lit, around));
        for (material, by) in surfaces.chain(candles.flames[zone].iter().map(|lit| (lit, flame))) {
            if let Some(mut material) = materials.get_mut(material) {
                material.base_color = LinearRgba::rgb(by, by, by).into();
            }
        }
        for (part, full, mut lamp) in &mut lamps {
            if part.evening && part.zone == zone {
                lamp.intensity = full.0 * flame;
            }
        }
    }
}

/// Where one lies in the chamber, in level coordinates.
pub(crate) struct Pillow {
    pub(crate) eye: Vec3,
    /// What is before the eyes of whoever lies down: the window on the lane.
    pub(crate) sight: Vec3,
}

pub(crate) fn pillow() -> Pillow {
    let at = |u: f32, v: f32, over: f32| {
        let plan = CORNER + ALONG * u + INTO * v;
        vec3(plan.x, FLOOR + over, plan.y)
    };
    Pillow {
        eye: at(15.50, 26.34, 0.80),
        sight: at(SIZE.x, 22.50, 1.20),
    }
}

/// Does one see the stair door from here, on the stair or in the corridor at its head? Farther in the
/// edge of the floor hides it.
pub(super) fn sees_the_passage(eye: Vec2) -> bool {
    eye.y < 15.0 && eye.x < 12.5
}

// ------------------------------------------------------------------ the doors

/// The doors of the loft in `rooms.json`, with the zone whose colour each has and how high it is.
const DOORS: [(&str, usize, f32); 5] = [
    ("ox_stair_door", 0, 2.20),
    ("ox_mere_door", 1, 2.10),
    ("ox_dunn_door", 2, 2.10),
    ("ox_pell_door", 3, 2.10),
    ("ox_chamber_door", CHAMBER, 2.10),
];
const LEAF_M: f32 = 0.06;

/// The board on the door of a room that nobody rents.
#[derive(Component)]
pub(crate) struct ToLet;

/// The board is down for as long as the room is the player's.
fn take_down_the_board(
    lodging: Option<Res<crate::smart_actors::lodging::PlayerLodging>>,
    mut boards: Query<&mut Visibility, With<ToLet>>,
) {
    let is_let = lodging.is_some_and(|lodging| lodging.is_let);
    for mut board in &mut boards {
        board.set_if_neq(if is_let {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// What the ward gives for a spark a week, on the wall beside the picture of the bed.
#[derive(Component)]
pub(crate) struct Licence;

fn hang_the_licence(
    lodging: Option<Res<crate::smart_actors::lodging::PlayerLodging>>,
    mut papers: Query<&mut Visibility, With<Licence>>,
) {
    let is_licensed = lodging.is_some_and(|lodging| lodging.is_licensed);
    for mut paper in &mut papers {
        paper.set_if_neq(if is_licensed {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// What Bertran has written on the door of somebody who is behind with the rent, as it stands there.
#[derive(Component)]
pub(crate) struct Chalk(Option<String>);

fn write_on_the_door(
    lodging: Option<Res<crate::smart_actors::lodging::PlayerLodging>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mut chalk: Query<(&mut Chalk, &mut Mesh3d, &mut Visibility)>,
) {
    let (Some(lodging), Some(mut meshes)) = (lodging, meshes) else {
        return;
    };
    for (mut chalk, mut mesh, mut seen) in &mut chalk {
        if chalk.0 == lodging.chalked {
            continue;
        }
        chalk.0.clone_from(&lodging.chalked);
        *seen = match &chalk.0 {
            Some(words) => {
                mesh.0 = meshes.add(chalked(words, vec3(1.0, 2.10, LEAF_M)).into_mesh());
                Visibility::Inherited
            }
            None => Visibility::Hidden,
        };
    }
}

/// What the doors of the house are drawn with. They hang where the light is as in `loft_bake.py`, so they
/// take none of their own.
pub(in crate::city) struct Leaves {
    paint: Handle<StandardMaterial>,
    leaves: HashMap<&'static str, Handle<Mesh>>,
    board: Handle<Mesh>,
    /// Those of the new rooms, which have a light of their own.
    coats: rooms::Coats,
}

/// How high the doorway is, if that door is one of these.
pub(in crate::city) fn doorway(door: &str) -> Option<f32> {
    let of = DOORS.iter().find(|(id, ..)| *id == door);
    of.map(|(.., high)| *high)
}

impl Leaves {
    pub(in crate::city) fn new(
        meshes: &mut Assets<Mesh>,
        paint: &Handle<StandardMaterial>,
        coats: rooms::Coats,
    ) -> Self {
        let wide = |zone: usize| match zone {
            0 => 1.10,
            CHAMBER => 1.00,
            _ => 0.90,
        };
        let leaves = DOORS.map(|(id, zone, high)| {
            let size = vec3(wide(zone), high, LEAF_M);
            (id, meshes.add(planks(PAINT[zone], size).into_mesh()))
        });
        let size = vec3(wide(CHAMBER), 2.10, LEAF_M);
        Self {
            paint: paint.clone(),
            leaves: leaves.into(),
            board: meshes.add(to_let(size).into_mesh()),
            coats,
        }
    }

    /// The mesh of a door, in a cube of one metre that its leaf stretches.
    pub(in crate::city) fn of(
        &self,
        door: &str,
    ) -> Option<(Handle<Mesh>, Handle<StandardMaterial>)> {
        let old = self.leaves.get(door).map(|mesh| (mesh.clone(), self.paint.clone()));
        old.or_else(|| self.coats.of(door))
    }

    /// What lies on it, or hangs on it.
    pub(in crate::city) fn finish(&self, leaf: &mut EntityCommands, door: &str) {
        self.coats.light(leaf, door);
        if let Some(board) = self.board(door) {
            leaf.with_child(board);
        }
        if let Some(chalk) = self.chalk(door) {
            leaf.with_child(chalk);
        }
    }

    /// The board that hangs on the red door, in the same cube.
    fn board(&self, door: &str) -> Option<impl Bundle + use<>> {
        (door == "ox_chamber_door").then(|| {
            (
                Name::new("Room to let"),
                ToLet,
                Mesh3d(self.board.clone()),
                MeshMaterial3d(self.paint.clone()),
                Transform::default(),
            )
        })
    }

    /// And what may come to stand on it in chalk.
    fn chalk(&self, door: &str) -> Option<impl Bundle + use<>> {
        (door == "ox_chamber_door").then(|| {
            (
                Name::new("Chalk on the red door"),
                Chalk(None),
                Mesh3d(self.board.clone()),
                MeshMaterial3d(self.paint.clone()),
                Transform::default(),
                Visibility::Hidden,
            )
        })
    }
}

/// What the light in the corridor leaves of a colour, at the head and the foot of a door.
const ON_A_DOOR: [f32; 2] = [0.34, 0.20];

/// Press a mesh of this size into a cube of one metre.
fn pressed(mut mesh: MeshData, size: Vec3) -> MeshData {
    for (at, colour) in mesh.positions.iter_mut().zip(&mut mesh.colors) {
        let p = Vec3::from_array(*at) / size;
        *at = p.to_array();
        let light = ON_A_DOOR[1] + (ON_A_DOOR[0] - ON_A_DOOR[1]) * (p.y + 0.5);
        for c in &mut colour[..3] {
            *c *= light;
        }
    }
    mesh
}

/// Five planks, three ledges across them on both sides, and a ring to pull.
fn planks(paint: [f32; 3], size: Vec3) -> MeshData {
    const PLANKS: usize = 5;
    let mut mesh = MeshData::default();
    let shade = |by: f32| paint.map(|c| c * by);
    let wide = size.x / PLANKS as f32;
    for plank in 0..PLANKS {
        mesh.set_brush(shade([0.86, 1.0, 0.92, 1.05, 0.9][plank]));
        let x = (plank as f32 + 0.5) * wide - size.x * 0.5;
        let half = vec3(wide * 0.5 - 0.004, size.y * 0.5, 0.020);
        add_oriented_box(&mut mesh, vec3(x, 0.0, 0.0), half, Vec2::X);
    }
    mesh.set_brush(shade(0.35));
    add_oriented_box(
        &mut mesh,
        Vec3::ZERO,
        vec3(size.x * 0.5 - 0.01, size.y * 0.5 - 0.01, 0.012),
        Vec2::X,
    );
    for y in [-0.36, 0.02, 0.38] {
        mesh.set_brush(shade(1.12));
        let half = vec3(size.x * 0.5 - 0.04, 0.055, size.z * 0.5);
        add_oriented_box(&mut mesh, vec3(0.0, y * size.y, 0.0), half, Vec2::X);
    }
    // The ring is on the side of the latch, at the height of a hand, and a strap over each hinge.
    let iron = [0.05, 0.047, 0.045];
    mesh.set_brush(iron);
    for side in [-1.0, 1.0] {
        let z = side * (size.z * 0.5 + 0.006);
        let at = vec3(size.x * 0.5 - 0.10, 1.02 - size.y * 0.5, z);
        for (x, y, half) in [
            (0.0, 0.045, vec3(0.045, 0.009, 0.006)),
            (0.0, -0.045, vec3(0.045, 0.009, 0.006)),
            (0.045, 0.0, vec3(0.009, 0.045, 0.006)),
            (-0.045, 0.0, vec3(0.009, 0.045, 0.006)),
        ] {
            add_oriented_box(&mut mesh, at + vec3(x, y, 0.0), half, Vec2::X);
        }
        for y in [-0.36, 0.38] {
            let half = vec3(size.x * 0.30, 0.018, 0.005);
            let at = vec3(half.x - size.x * 0.5, y * size.y, z);
            add_oriented_box(&mut mesh, at, half, Vec2::X);
        }
    }
    pressed(mesh, size)
}

/// Lines of chalk on the bare planks, over the ledge in the middle.
fn chalked(words: &str, size: Vec3) -> MeshData {
    let mut mesh = MeshData::default();
    mesh.set_brush([1.9, 1.82, 1.66]);
    let lines = words.lines().count() as f32;
    for (nth, line) in words.lines().enumerate() {
        let high = (size.x * 0.80 / lettering::width(line, 1.0)).min(0.115);
        let up = 0.42 + ((lines - 1.0) * 0.5 - nth as f32) * 0.19;
        // Nobody writes straight on a door at night.
        let way = (Vec3::X + Vec3::Y * 0.025).normalize();
        lettering::write(&mut mesh, line, vec3(0.0, up, 0.0212), way, Vec3::Z, high);
    }
    pressed(mesh, size)
}

/// "Room to let", on a board on the side of the corridor.
fn to_let(size: Vec3) -> MeshData {
    let mut mesh = MeshData::default();
    let middle = vec3(0.0, 0.42, size.z * 0.5 + 0.012);
    let bone = [0.80, 0.70, 0.50];
    mesh.set_brush([0.30, 0.05, 0.03]);
    add_oriented_box(&mut mesh, middle, vec3(0.33, 0.185, 0.010), Vec2::X);
    mesh.set_brush(bone);
    add_oriented_box(
        &mut mesh,
        middle + Vec3::Z * 0.003,
        vec3(0.31, 0.165, 0.010),
        Vec2::X,
    );
    let face = middle + Vec3::Z * 0.0145;
    mesh.set_brush([0.10, 0.03, 0.02]);
    for (line, up, high) in [
        ("ROOM TO LET", 0.075, 0.085),
        ("ASK BERTRAN", -0.030, 0.050),
        ("AT THE POT", -0.105, 0.050),
    ] {
        lettering::write(&mut mesh, line, face + Vec3::Y * up, Vec3::X, Vec3::Z, high);
    }
    pressed(mesh, size)
}

/// Where the middle of the licence is on the wall at the end of the corridor, along the front, up
/// and into the house, and how far it reaches.
const LICENCE: Vec3 = vec3(14.84, FLOOR + 1.56, 21.0);
const LICENCE_HALF: Vec2 = vec2(0.20, 0.24);

/// A blue board with a sheet of parchment, and the seal of the ward on two ribbons. It hangs near
/// the lantern, so it has more light than the doors.
fn licence() -> MeshData {
    let out = -INTO;
    // The way one reads, with one's back to the corridor.
    let right = -ALONG;
    let plan = ALONG * LICENCE.x + INTO * LICENCE.z;
    let middle = vec3(plan.x, LICENCE.y, plan.y);
    let at = |x: f32, y: f32, z: f32| {
        let plan = right * x + out * z;
        middle + vec3(plan.x, y, plan.y)
    };
    let mut mesh = MeshData::default();
    let mut board = |colour: [f32; 3], [x, y, z]: [f32; 3], [wide, high]: [f32; 2]| {
        mesh.set_brush(colour.map(|c| c * 0.62));
        let half = vec3(wide, high, 0.005);
        add_oriented_box(&mut mesh, at(x, y, z), half, right);
    };
    board(
        BLUE.map(|c| c * 1.3),
        [0.0, 0.0, 0.008],
        LICENCE_HALF.into(),
    );
    board([0.80, 0.70, 0.50], [0.0, 0.0, 0.012], [0.178, 0.218]);
    for y in [-0.098, 0.150] {
        board(RED, [0.0, y, 0.0125], [0.150, 0.0035]);
    }
    // The ribbons, and the wax on them.
    for (x, colour) in [(-0.022, GREEN), (0.022, OCHRE)] {
        board(colour, [x, -0.185, 0.014], [0.013, 0.050]);
    }
    for (wide, high, z) in [
        (0.040, 0.022, 0.0165),
        (0.022, 0.040, 0.0165),
        (0.032, 0.032, 0.018),
    ] {
        board(RED.map(|c| c * 1.5), [0.0, -0.150, z], [wide, high]);
    }
    let (right, out) = (vec3(right.x, 0.0, right.y), vec3(out.x, 0.0, out.y));
    for (line, y, high, colour) in [
        ("FABRIC WARD", 0.182, 0.032, RED),
        ("LICENSED", 0.103, 0.044, [0.05, 0.03, 0.02]),
        ("BED", 0.034, 0.044, [0.05, 0.03, 0.02]),
        ("ONE LODGER", -0.030, 0.026, BLUE),
        ("A SPARK A WEEK", -0.070, 0.022, BLUE),
    ] {
        mesh.set_brush(colour.map(|c| c * 0.62));
        lettering::write(&mut mesh, line, at(0.0, y, 0.0185), right, out, high);
    }
    mesh
}
