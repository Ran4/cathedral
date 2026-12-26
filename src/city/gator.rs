//! The streets and the walls of the whole city: what the ground is laid with, how the houses
//! are washed, and what the weather has done to both.
//!
//! The builders in this folder make the shapes as they always have, in the materials that
//! [`CityMaterials`] has. Two things are done to that here, and nothing else about it changes:
//!
//! * [`Before::dress`] goes over the corners of each house when it is built. It gives the house
//!   its own colour of wash, stone, oak and tiles out of its id, and tells every corner of its
//!   walls how high over the street it is and how much water runs down there.
//! * [`lay`] gives the streets and the walls their real material once the city stands. The
//!   ground is one surface: `street_ground.wgsl` asks a picture of the city what lies at each
//!   place, so the stone goes on from the street to the houses. `walls.wgsl` has the patches,
//!   the rain and the dirt, and the moss on the roofs. `scripts/gator` makes the pictures and
//!   can draw a street with the same two shaders, without the game.

use super::{
    Building, CityMaterials, FacadeOpening, MeshData, OpeningKind, RoofKind, WallKind,
    building_tint, plan, stable_hash, terrain_trial::View, wall_tint,
};
use crate::{
    materials::{Layer, Over, OwnKinds, load_repeating_texture, one_layout, own_groups},
    weather::{WeatherReactiveMaterials, WetResponse},
};
use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    mesh::{MeshTag, VertexAttributeValues},
    pbr::MaterialExtension,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use cathedral_sim::terrain::Profile;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::OnceLock,
};

#[cfg(test)]
mod tests;

// ------------------------------------------------------------------ a house

type Colour = [f32; 3];
/// A colour, and how many houses have it beside the others.
type Choice = (Colour, f32);

/// What a washed wall gives back of the light.
const WASHES: [Choice; 9] = [
    ([0.285, 0.252, 0.200], 7.0), // old white lime
    ([0.240, 0.202, 0.148], 6.0), // cream, yellowed
    ([0.205, 0.190, 0.162], 6.0), // grey lime
    ([0.150, 0.118, 0.084], 4.0), // umber
    ([0.160, 0.122, 0.080], 3.0), // dirty yellow
    ([0.115, 0.100, 0.083], 3.0), // smoke
    // Every fifth house or so has a colour that one remembers.
    ([0.235, 0.160, 0.078], 2.4), // ochre
    ([0.200, 0.122, 0.082], 1.6), // brick dust in the lime
    ([0.148, 0.151, 0.100], 1.6), // green earth
];
/// What the material of the plaster gives back: its picture, on average, times its colour.
const PLASTER: Colour = [0.370, 0.297, 0.178];
/// Tarred, brown, weathered and silver grey.
const OAKS: [Choice; 4] = [
    ([0.034, 0.026, 0.020], 4.0),
    ([0.058, 0.043, 0.031], 5.0),
    ([0.092, 0.080, 0.066], 5.0),
    ([0.128, 0.118, 0.103], 3.0),
];
/// The same for the material of the timber.
const TIMBER: Colour = [0.0270, 0.0160, 0.0090];
/// Times the tiles as they are: red, brown, faded, grey green, black with smoke, and new.
const ROOFS: [Choice; 6] = [
    ([1.00, 1.02, 1.02], 4.0),
    ([0.90, 1.25, 1.50], 4.0),
    ([1.45, 2.00, 2.40], 3.0),
    ([0.78, 1.40, 1.50], 3.0),
    ([0.52, 0.70, 0.88], 3.0),
    ([1.40, 1.35, 1.25], 2.0),
];
/// So many houses are looked after: washed not long ago, light and nearly whole.
const KEPT: f32 = 0.32;

const PAWNSHOP: &str = "named_copp_shop";

/// Everything about a house that comes out of its id. The colours are for the brush, times
/// the material of the city that they go with.
pub(super) struct Look {
    pub wash: Colour,
    pub stone: Colour,
    pub oak: Colour,
    pub roof: Colour,
    /// From 0 for a house that was washed last year to 1 for one that never is.
    pub age: f32,
    /// How far the pictures are moved on this house, so that no two show the same stain.
    shift: Vec2,
}

/// A number from 0 to 1 out of a hash, another for every salt.
fn share(hash: u32, salt: u32) -> f32 {
    let mut v = hash ^ salt.wrapping_mul(0x9E37_79B9);
    v = (v ^ (v >> 15)).wrapping_mul(0x85EB_CA6B);
    v = (v ^ (v >> 13)).wrapping_mul(0xC2B2_AE35);
    ((v ^ (v >> 16)) & 0xFFFF) as f32 / 65536.0
}

fn luminance([red, green, blue]: Colour) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn pick(choices: &[Choice], share: f32) -> Colour {
    let all: f32 = choices.iter().map(|(_, weight)| weight).sum();
    let mut left = share * all;
    for (colour, weight) in choices {
        if left < *weight {
            return *colour;
        }
        left -= weight;
    }
    choices[choices.len() - 1].0
}

impl Look {
    pub fn of(building: &Building) -> Self {
        let hash = stable_hash(&building.id);
        let of = |salt| share(hash, salt);
        if building.id == PAWNSHOP {
            // `tallage` builds the storeys under it in the colours of before.
            let tint = building_tint(building);
            return Self {
                wash: tint,
                stone: wall_tint(WallKind::Fieldstone, tint),
                oak: [0.24, 0.22, 0.25],
                roof: [1.0; 3],
                age: 0.3,
                shift: Vec2::ZERO,
            };
        }
        let kept = of(12) < KEPT;
        let light = 0.86 + 0.28 * of(2) + if kept { 0.14 } else { 0.0 };
        let wash = pick(&WASHES, of(1));
        // Grey timber in a grey wall would not be seen.
        let oak = Some(pick(&OAKS, of(3)))
            .filter(|oak| luminance(*oak) < 0.5 * light * luminance(wash))
            .unwrap_or(OAKS[0].0);
        let old = 0.85 + 0.30 * of(9);
        let (stone, warm) = (0.80 + 0.32 * of(5), 0.94 + 0.12 * of(6));
        let roof = pick(&ROOFS, of(7));
        let dim = 0.85 + 0.35 * of(8);
        let working = matches!(
            building.use_name.as_str(),
            "storage" | "workshop" | "industrial"
        );
        Self {
            wash: std::array::from_fn(|k| light * wash[k] / PLASTER[k]),
            stone: [stone * 1.04 * warm, stone, stone * 0.94 / warm]
                .map(|channel| channel * super::HOUSE_STONE),
            oak: std::array::from_fn(|k| old * oak[k] / TIMBER[k]),
            roof: roof.map(|channel| channel * dim),
            age: match (kept, working) {
                (true, _) => 0.02 + 0.14 * of(4),
                (false, false) => 0.34 + 0.52 * of(4),
                (false, true) => 0.46 + 0.52 * of(4),
            },
            shift: Vec2::new(of(10), of(11)),
        }
    }

    fn wall(&self, kind: WallKind) -> Colour {
        match kind {
            WallKind::Plaster | WallKind::HalfTimber => self.wash,
            WallKind::Fieldstone => self.stone,
            // Dressed stone was paid for. It keeps nearly the same colour all over the city.
            WallKind::Limestone => {
                let level = self.stone[1] / super::HOUSE_STONE;
                [level * 1.04, level, level * 0.95]
            }
        }
    }
}

/// How far down the rain runs from the eaves and from a sill, and how far beside the sill it
/// is still seen.
pub(super) const EAVES_RUN_M: f32 = 1.1;
const SILL_RUN_M: f32 = 1.7;
const BESIDE_M: f32 = 0.12;
/// `Drips::at` right below a sill.
const RUN_MOST: f32 = 1.8;

/// The sills that drip on one face of a wall: where each begins and ends along it, and how
/// high it is.
pub(super) struct Drips(Vec<[f32; 3]>);

impl Drips {
    pub fn below(openings: &[FacadeOpening], bottom: f32, top: f32) -> Self {
        let windows = openings.iter().filter(|opening| {
            matches!(opening.kind, OpeningKind::Window { .. })
                && opening.min_y() > bottom + 0.05
                && opening.min_y() < top - 0.01
        });
        let sill = |opening: &FacadeOpening| {
            let half = opening.width * 0.5;
            [opening.along - half, opening.along + half, opening.min_y()]
        };
        Self(windows.map(sill).collect())
    }

    /// Where a wall has to be cut across so that the runs end where they should.
    pub fn levels(&self) -> impl Iterator<Item = f32> + '_ {
        self.0.iter().map(|[_, _, sill]| sill - SILL_RUN_M)
    }

    /// The runs that go over a piece of the wall with its middle at this height.
    fn over(&self, middle: f32) -> impl Iterator<Item = &[f32; 3]> {
        let runs = move |[_, _, sill]: &&[f32; 3]| (*sill - SILL_RUN_M..*sill).contains(&middle);
        self.0.iter().filter(runs)
    }

    /// The same along it, in order: below every sill, and halfway to the next. That is two
    /// pieces of wall to a window.
    pub fn marks(&self, middle: f32) -> Vec<f32> {
        let mut wet: Vec<_> = self.over(middle).copied().collect();
        wet.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let halfway = wet.windows(2).map(|pair| (pair[0][1] + pair[1][0]) * 0.5);
        let mut marks: Vec<f32> = halfway.collect();
        marks.extend(wet.iter().map(|[from, to, _]| (from + to) * 0.5));
        marks.sort_by(f32::total_cmp);
        marks
    }

    /// How much runs down at a corner of a piece of the wall. The middle of the piece says
    /// which side of a sill it is on: beside a window it is dry right to the sill. It is most
    /// below the middle of the sill and goes on falling beside it and downwards, so that it
    /// passes 0 just outside. The shader keeps what is between 0 and 1: a tongue that narrows
    /// downwards. It falls evenly, or one would see the two triangles of each piece.
    pub fn at(&self, along: f32, y: f32, middle: f32) -> f32 {
        let run = |&[from, to, sill]: &[f32; 3]| {
            let half = (to - from) * 0.5 + BESIDE_M;
            let side = 1.0 - (along - (from + to) * 0.5).abs() / half;
            RUN_MOST * (side - (sill - y) / SILL_RUN_M)
        };
        self.over(middle).map(run).reduce(f32::max).unwrap_or(0.0)
    }
}

/// The course of stone that plaster ends on, from the top of the stone below it: how far each
/// edge stands out and how high it is, from below. Rain runs off it.
const COURSE: [[f32; 2]; 4] = [[0.0, -0.085], [0.045, -0.065], [0.045, -0.015], [0.0, 0.02]];
/// How light its underside, its face and its top are.
const COURSE_SHADES: [f32; 3] = [0.45, 0.95, 1.05];

/// Lay it round a house, but not across its doors and windows.
pub(super) fn add_course(
    stone: &mut MeshData,
    polygon: &[[f32; 2]],
    top: f32,
    openings: &[Vec<FacadeOpening>],
) {
    let brush = stone.brush;
    let turn = plan::signed_area(polygon).signum();
    let next = polygon.iter().cycle().skip(1);
    for (edge, (from, to)) in polygon.iter().zip(next).enumerate() {
        let (from, to) = (Vec2::from_array(*from), Vec2::from_array(*to));
        let length = from.distance(to);
        if length < 0.3 {
            continue;
        }
        let along = (to - from) / length;
        let out = Vec2::new(along.y, -along.x) * turn;
        let met = openings.get(edge).into_iter().flatten().filter(|opening| {
            opening.min_y() < top + COURSE[3][1] && opening.max_y() > top + COURSE[0][1]
        });
        let mut gaps: Vec<[f32; 2]> = met
            .map(|opening| [-0.5, 0.5].map(|side| opening.along + side * opening.width))
            .collect();
        gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
        // Round a corner it goes on, and beside an opening it is cut off.
        gaps.insert(0, [f32::NEG_INFINITY, 0.0]);
        gaps.push([length, f32::INFINITY]);
        for pair in gaps.windows(2) {
            let ends = [pair[0][1], pair[1][0]];
            let corners = [pair[0][0].is_infinite(), pair[1][1].is_infinite()];
            if ends[1] - ends[0] < 0.1 {
                continue;
            }
            // An end of the course: its four edges.
            let section = |end: usize| {
                COURSE.map(|[proud, high]| {
                    let beyond = if corners[end] { proud } else { 0.0 };
                    let far = ends[end] + if end == 0 { -beyond } else { beyond };
                    let at = from + along * far + out * proud;
                    (
                        Vec3::new(at.x, top + high, at.y),
                        Vec2::new(far, top + high) / 7.0,
                    )
                })
            };
            let [left, right] = [section(0), section(1)];
            for (k, shade) in COURSE_SHADES.into_iter().enumerate() {
                let [low, high] = [COURSE[k], COURSE[k + 1]];
                let way = out * (high[1] - low[1]);
                let normal = Vec3::new(way.x, low[0] - high[0], way.y);
                let ring = [left[k], right[k], right[k + 1], left[k + 1]];
                stone.brush = [0, 1, 2, 3].map(|c| if c < 3 { brush[c] * shade } else { 1.0 });
                stone.facing_quad(ring.map(|(at, _)| at), normal, ring.map(|(_, uv)| uv));
            }
            stone.brush = brush;
            for (end, ring) in [left, right].into_iter().enumerate() {
                if !corners[end] {
                    let way = if end == 0 { -along } else { along };
                    let normal = Vec3::new(way.x, 0.0, way.y);
                    stone.facing_quad(ring.map(|(at, _)| at), normal, ring.map(|(_, uv)| uv));
                }
            }
        }
    }
}

/// How many corners each mesh had before a house was built into it.
pub(super) struct Before {
    walls: BTreeMap<WallKind, usize>,
    roofs: BTreeMap<RoofKind, usize>,
    base: usize,
    frames: usize,
    framing: usize,
}

/// The meshes that the houses are built into.
pub(super) struct Batches<'a> {
    pub walls: &'a mut BTreeMap<WallKind, MeshData>,
    pub roofs: &'a mut BTreeMap<RoofKind, MeshData>,
    pub bases: &'a mut MeshData,
    /// Sills, lintels and shutters' frames.
    pub frames: &'a mut MeshData,
    /// The timber frame of the storeys.
    pub framing: &'a mut MeshData,
}

fn times(mesh: &mut MeshData, from: usize, colour: Colour) {
    for corner in &mut mesh.colors[from..] {
        for (channel, times) in corner.iter_mut().zip(colour) {
            *channel *= times;
        }
    }
}

fn over(new: Colour, old: Colour) -> Colour {
    std::array::from_fn(|k| new[k] / old[k])
}

impl Before {
    pub fn house(
        walls: &BTreeMap<WallKind, MeshData>,
        roofs: &BTreeMap<RoofKind, MeshData>,
        [bases, frames, framing]: [&MeshData; 3],
    ) -> Self {
        let count = |mesh: &MeshData| mesh.positions.len();
        Self {
            walls: walls
                .iter()
                .map(|(kind, mesh)| (*kind, count(mesh)))
                .collect(),
            roofs: roofs
                .iter()
                .map(|(kind, mesh)| (*kind, count(mesh)))
                .collect(),
            base: count(bases),
            frames: count(frames),
            framing: count(framing),
        }
    }

    /// Give a house that has just been built, and stands at its height, its own look. `eaves`
    /// is the height of its eaves and `ground` that of the street.
    pub fn dress(
        self,
        building: &Building,
        eaves: f32,
        batches: Batches,
        ground: &dyn Fn(Vec2) -> f32,
    ) {
        let Batches {
            walls,
            roofs,
            bases,
            frames,
            framing,
        } = batches;
        let look = Look::of(building);
        let tint = building_tint(building);
        let wall = |mesh: &mut MeshData, from: usize, kind: WallKind| {
            times(mesh, from, over(look.wall(kind), wall_tint(kind, tint)));
            mesh.uvs_b.resize(mesh.positions.len(), [0.0; 2]);
            for corner in from..mesh.positions.len() {
                let [x, y, z] = mesh.positions[corner];
                let [nx, _, nz] = mesh.normals[corner];
                mesh.colors[corner][3] = look.age;
                mesh.uvs[corner][0] += look.shift.x;
                mesh.uvs[corner][1] += look.shift.y;
                // The street is asked for a little way out from the wall, as the base of the
                // house asks for it.
                let street = ground(Vec2::new(x + nx * 0.05, z + nz * 0.05));
                let [high, run] = &mut mesh.uvs_b[corner];
                *high = y - street;
                let under_eaves = 1.0 - (eaves - y) / EAVES_RUN_M;
                if (0.0..=1.05).contains(&under_eaves) {
                    *run = run.max(0.75 * under_eaves.min(1.0));
                }
            }
        };
        for (kind, mesh) in walls.iter_mut() {
            let from = self.walls.get(kind).copied().unwrap_or(0);
            wall(mesh, from, *kind);
        }
        wall(bases, self.base, WallKind::Fieldstone);
        for (kind, mesh) in roofs.iter_mut() {
            let from = self.roofs.get(kind).copied().unwrap_or(0);
            // Slate and straw have one colour, lighter here and darker there. The slate is
            // greyer than it was made.
            let dim = look.stone[1] / super::HOUSE_STONE;
            times(
                mesh,
                from,
                match kind {
                    RoofKind::Terracotta => look.roof,
                    RoofKind::Slate => [dim * 1.40, dim * 1.10, dim * 0.80],
                    RoofKind::Thatch => [dim; 3],
                },
            );
            for (colour, picture) in mesh.colors.iter_mut().zip(&mut mesh.uvs).skip(from) {
                colour[3] = look.age;
                // Only along the eaves, where the lowest course still ends.
                picture[0] += look.shift.x;
            }
        }
        times(frames, self.frames, look.oak);
        times(framing, self.framing, over(look.oak, tint));
        along_the_grain(framing, self.framing);
    }
}

/// How far away the walls lose the runs below their sills, if they do.
pub(super) const FAR_M: f32 = 190.0;

/// The walls of a tile as they are seen from far away: without the runs below the sills, which
/// cut a wall with windows into half as many pieces again. It covers exactly what the tile
/// does. Only with CATHEDRAL_FAR_WALLS, until it is known whether the runs cost anything there.
pub(super) fn from_afar(name: &str, near: &MeshData) -> Option<MeshData> {
    let wall = name.ends_with(" buildings");
    (wall && std::env::var_os("CATHEDRAL_FAR_WALLS").is_some()).then(|| without_runs(near))
}

/// Joins the pieces that stand side by side in one wall.
fn without_runs(near: &MeshData) -> MeshData {
    let joined = |a: u32, b: u32| {
        let [a, b] = [a, b].map(|corner| corner as usize);
        let place = |corner: usize| Vec3::from_array(near.positions[corner]);
        let picture = |corner: usize| Vec2::from_array(near.uvs[corner]);
        near.normals[a] == near.normals[b]
            && near.colors[a] == near.colors[b]
            && place(a).distance_squared(place(b)) < 1e-6
            && picture(a).distance_squared(picture(b)) < 1e-6
    };
    let (mut pieces, mut rest) = (Vec::<([u32; 4], bool)>::new(), Vec::new());
    let mut left = near.indices.as_slice();
    while let &[a, b, c, ref after @ ..] = left {
        left = after;
        // Most walls are wound the other way (`add_extruded_walls`).
        let (piece, turned) = match *after {
            [d, e, f, ..] if [d, e] == [a, c] => ([a, b, c, f], false),
            [d, e, f, ..] if [d, f] == [a, b] => ([a, c, b, e], true),
            _ => {
                rest.extend([a, b, c]);
                continue;
            }
        };
        left = &after[3..];
        match pieces.last_mut() {
            Some((last, way))
                if *way == turned && joined(last[1], piece[0]) && joined(last[2], piece[3]) =>
            {
                [last[1], last[2]] = [piece[1], piece[2]];
            }
            _ => pieces.push((piece, turned)),
        }
    }
    let mut far = MeshData::default();
    let mut places = BTreeMap::new();
    let pieces = pieces.into_iter().flat_map(|([a, b, c, d], turned)| {
        if turned {
            [a, c, b, a, d, c]
        } else {
            [a, b, c, a, c, d]
        }
    });
    for corner in pieces.chain(rest) {
        let own = *places.entry(corner).or_insert_with(|| {
            let from = corner as usize;
            far.positions.push(near.positions[from]);
            far.normals.push(near.normals[from]);
            far.uvs.push(near.uvs[from]);
            far.uvs_b.push(near.uvs_b[from]);
            far.colors.push(near.colors[from]);
            far.positions.len() as u32 - 1
        });
        far.indices.push(own);
    }
    far
}

/// The picture of the timber has its grain upright. Turn it on every piece so that the grain
/// goes the long way, and begin at another plank on each.
fn along_the_grain(timber: &mut MeshData, from: usize) {
    // Both halves of a face have the diagonal between them, so all are looked at before the
    // first is turned.
    let mut turns = BTreeMap::new();
    for t in timber.indices.chunks_exact(3) {
        let corners = [t[0], t[1], t[2]];
        if (corners[0] as usize) < from {
            continue;
        }
        let place = |i: u32| Vec3::from_array(timber.positions[i as usize]);
        let picture = |i: u32| Vec2::from_array(timber.uvs[i as usize]);
        let long = |(a, b): (u32, u32)| place(a).distance_squared(place(b));
        let sides = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (corners[a], corners[b]));
        let (a, b) = sides
            .into_iter()
            .max_by(|p, q| long(*p).total_cmp(&long(*q)))
            .unwrap();
        let way = (picture(b) - picture(a)).abs();
        // Both begin with the same corner.
        let first = place(corners[0]);
        let plank = (first.x * 0.61 + first.y * 0.23 + first.z * 0.37).rem_euclid(1.0);
        for corner in corners {
            turns.entry(corner).or_insert((way.x > way.y, plank));
        }
    }
    for (corner, (turned, plank)) in turns {
        let [u, v] = timber.uvs[corner as usize];
        let [u, v] = if turned { [v, u] } else { [u, v] };
        timber.uvs[corner as usize] = [u + plank, v + plank * 1.7];
    }
}

// ------------------------------------------------------------------ the materials

/// A standard surface with `street_ground.wgsl` over it.
pub(super) type Ground = Over<GroundExtension>;
/// A standard surface with `walls.wgsl` over it.
pub(super) type Walls = Over<WallExtension>;

/// So many kinds of ground are there. They differ in numbers alone, so that one material does for
/// all, and the [`MeshTag`] of a mesh says which of them it is.
const KINDS: usize = 10;

/// What one kind of ground is now: `GroundKind` in the shader.
#[derive(ShaderType, Reflect, Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct GroundKind {
    /// The colour it is seen in, and how rough it is.
    colour: Vec4,
    /// What the mesh is laid with, as a [`Laid`], how wet it is, how much a puddle mirrors,
    /// and how much dirt there is.
    now: Vec4,
    /// How much it mirrors, in the first place, 1 if it is to have no ruts, and how far it lies
    /// under a street.
    mirrors: Vec4,
}

impl GroundKind {
    fn of(paving: &Paving, dry: &Dry, now: &StandardMaterial, puddle: f32) -> Self {
        let LinearRgba {
            red, green, blue, ..
        } = dry.colour(now).to_linear();
        let laid = paving.laid as u8 as f32;
        Self {
            colour: Vec4::new(red, green, blue, now.perceptual_roughness),
            now: Vec4::new(laid, dry.wetness(now), puddle, paving.dirt),
            mirrors: Vec4::new(now.reflectance, f32::from(unworn()), paving.under, 0.0),
        }
    }
}

/// For measuring only: with `CATHEDRAL_NO_RUTS` the wagons leave no ruts, neither in the Cut nor in
/// the other streets, and nobody has trodden the ground before its gates.
fn unworn() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("CATHEDRAL_NO_RUTS").is_some())
}

/// The numbers count both the bindings of a card that is not bindless and, from the first of the
/// range on, the rows of the table of one that is.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[data(100, GroundNumbers, binding_array(111))]
#[bindless(index_table(range(100..107), binding(110)))]
pub(crate) struct GroundExtension {
    /// The corner of the picture of the streets, and one over its size.
    streets_at: Vec4,
    kinds: [GroundKind; KINDS],
    /// What the place is, and as a second layer the traffic on it.
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    streets: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    #[sampler(104)]
    stone: Handle<Image>,
    #[texture(105, dimension = "2d_array")]
    #[sampler(106)]
    relief: Handle<Image>,
}

/// `StreetGround` in the shader.
#[derive(ShaderType)]
struct GroundNumbers {
    streets_at: Vec4,
    kinds: [GroundKind; KINDS],
}

impl From<&GroundExtension> for GroundNumbers {
    fn from(own: &GroundExtension) -> Self {
        Self {
            streets_at: own.streets_at,
            kinds: own.kinds,
        }
    }
}

impl MaterialExtension for GroundExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/street_ground.wgsl".into()
    }
}

impl Layer for GroundExtension {}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[data(100, WallNumbers, binding_array(111))]
#[bindless(index_table(range(100..103), binding(110)))]
pub(crate) struct WallExtension {
    /// How much of the wash can come off, in the first place: all of it on plaster and none on
    /// stone. In the second, 1 for a roof, and in the third how wet the city is. The last is
    /// how much of its colour the picture keeps.
    washed: Vec4,
    #[texture(101)]
    #[sampler(102)]
    weather: Handle<Image>,
}

/// `Walls` in the shader.
#[derive(ShaderType)]
struct WallNumbers {
    washed: Vec4,
}

impl From<&WallExtension> for WallNumbers {
    fn from(own: &WallExtension) -> Self {
        Self { washed: own.washed }
    }
}

impl MaterialExtension for WallExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/walls.wgsl".into()
    }
}

impl Layer for WallExtension {}

/// What a mesh of the ground is laid with. The numbers are those of the shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Laid {
    /// Whatever the picture of the streets says.
    Asked = 0,
    Cobbles = 1,
    Flags = 2,
    Cut = 3,
    /// Flags that are no floor of a street: the walk on the city wall and the plinths of the
    /// wells and the drains.
    Dressed = 4,
    /// Stones cut one by one, that know their [`edges`].
    Worked = 5,
    /// The same flags in a room, which has its own light.
    Indoors = 6,
}

/// The corner of the pictures of the streets and their size, in metres of the plan. CORNER,
/// SIZE and PIXEL_M in `scripts/gator/mask.py`.
const STREETS_FROM: Vec2 = Vec2::new(-408.0, -504.0);
const STREETS_M: Vec2 = Vec2::new(800.0, 896.0);
/// How high `build_city` puts the cobbles of a street, a yard or a square, and the bare ground.
const STREET_Y: f32 = 0.024;
const YARD_Y: f32 = 0.012;
const GROUND_Y: f32 = -0.035;
/// How much a puddle mirrors by day: as those of Coswald's Yard. With half as much again they
/// lay in the streets like snow. The night and a closed sky have their own share, as for all
/// water.
const PUDDLE_REFLECTANCE: f32 = 0.20;

/// One of the materials that the streets were built in, and what is seen instead.
#[derive(Clone)]
struct Paving {
    source: Handle<StandardMaterial>,
    /// Only the meshes that begin with one of these, or all of them if there are none.
    only: &'static [&'static str],
    laid: Laid,
    /// The colour it is seen in, times the pictures of the stones and what the shader makes of
    /// them.
    colour: Colour,
    /// How much dirt lies there. On worked stone it is lichen.
    dirt: f32,
    /// How far it lies under the cobbles of a street, in metres.
    under: f32,
    /// Its stones have no shade of their own yet.
    alike: bool,
    /// What the rain does to the source.
    response: WetResponse,
}

/// The materials of the streets and walls that the builders used.
#[derive(Resource)]
pub(super) struct Sources {
    /// The first that a mesh fits is its own.
    streets: [Paving; KINDS],
    houses: [Face; 13],
    /// For measuring only, with `CATHEDRAL_OWN_MATERIALS=1`: each of them has a material of its
    /// own, as before, also where one does for several. It looks the same.
    apart: bool,
}

/// One of the materials of the houses.
#[derive(Clone)]
struct Face {
    source: Handle<StandardMaterial>,
    /// Of all that is built in it, the meshes that begin with this.
    name: &'static str,
    /// `WallExtension::washed`, in dry weather.
    washed: Vec4,
    /// Times its colour.
    dirt: Colour,
    /// Its corners do not know yet how high over the street they are.
    stands: bool,
    /// It is laid with [`RUBBLE`], and not with the picture of its source.
    rubble: bool,
}

impl Face {
    /// Whether one material does for both.
    fn looks_like(&self, other: &Self) -> bool {
        self.source == other.source
            && self.washed == other.washed
            && self.dirt == other.dirt
            && self.rubble == other.rubble
    }

    /// What it is built in, with its own dirt and its own picture.
    fn base(&self, given: &StandardMaterial, assets: &AssetServer) -> StandardMaterial {
        let base = soiled(given, self.dirt);
        if !self.rubble {
            return base;
        }
        StandardMaterial {
            base_color_texture: Some(load_repeating_texture(assets, RUBBLE)),
            uv_transform: Affine2::from_scale(Vec2::splat(RUBBLE_TIMES)),
            ..base
        }
    }
}

/// The stone of the common houses, and how many of its picture go on the seven metres that the
/// corners of their walls take for one. The picture of the fieldstone was drawn for half of that:
/// its stones got three quarters of a metre long and were blurred near by. And it shows the same
/// stones twice each way, so the white ones among them came again every few steps.
const RUBBLE: &str = "textures/house_stone.ktx2";
const RUBBLE_TIMES: f32 = 1.5;

/// For looking only: with `CATHEDRAL_COARSE_STONE` the houses keep the picture of the fieldstone,
/// to lay two pictures side by side.
fn coarse_stone() -> bool {
    std::env::var_os("CATHEDRAL_COARSE_STONE").is_some()
}

impl Paving {
    fn fits(&self, material: &Handle<StandardMaterial>, name: &str) -> bool {
        let named = |only: &&str| name.starts_with(*only);
        self.source == *material && (self.only.is_empty() || self.only.iter().any(named))
    }
}

impl Sources {
    pub fn of(city: &CityMaterials) -> Self {
        // The picture of the ground says what lies where, over the edges of the meshes, so the
        // shader has the colours too: STREET, YARD and SQUARE.
        let asked = [1.0; 3];
        // Dressed stone has the tone of the squares that it stands on, SQUARE there.
        let square = [0.500, 0.489, 0.467];
        // Wash comes off plaster, and moss grows on a roof. The picture of the fieldstone is
        // redder than the stone of the city.
        let plaster = Vec4::new(1.0, 0.0, 0.0, 1.0);
        let stone = Vec4::new(0.0, 0.0, 0.0, 0.66);
        let roof = Vec4::new(0.0, 1.0, 0.0, 1.0);
        let clean = [1.0; 3];
        let worn = [0.45, 0.44, 0.42];
        let paving = |source: &Handle<StandardMaterial>, laid, colour, response| Paving {
            source: source.clone(),
            only: &[],
            laid,
            colour,
            dirt: 1.0,
            under: 0.0,
            alike: false,
            response,
        };
        let face = |source: &Handle<StandardMaterial>, name, washed, dirt| Face {
            source: source.clone(),
            name,
            washed,
            dirt,
            stands: false,
            rubble: false,
        };
        let house_stone = |name| Face {
            rubble: !coarse_stone(),
            ..face(&city.fieldstone, name, stone, clean)
        };
        Self {
            streets: [
                Paving {
                    under: STREET_Y - GROUND_Y,
                    ..paving(&city.ground, Laid::Asked, asked, WetResponse::GROUND)
                },
                Paving {
                    under: STREET_Y - YARD_Y,
                    ..paving(&city.yard, Laid::Asked, asked, WetResponse::GROUND)
                },
                paving(&city.cobbles, Laid::Cobbles, asked, WetResponse::GROUND),
                Paving {
                    only: &["Named paved places", "Old Sluice paving"],
                    dirt: 1.15,
                    under: STREET_Y - YARD_Y,
                    ..paving(&city.paving, Laid::Flags, asked, WetResponse::PAVING)
                },
                Paving {
                    only: &["Terrace coping"],
                    alike: true,
                    ..paving(&city.paving, Laid::Worked, [1.0; 3], WetResponse::PAVING)
                },
                // Feet keep them bare.
                Paving {
                    only: &["Terrace stairs"],
                    dirt: 0.0,
                    ..paving(
                        &city.paving,
                        Laid::Worked,
                        [0.94, 0.89, 0.82],
                        WetResponse::PAVING,
                    )
                },
                Paving {
                    only: &["Stone House floor"],
                    ..paving(&city.paving, Laid::Indoors, square, WetResponse::PAVING)
                },
                paving(&city.paving, Laid::Dressed, square, WetResponse::PAVING),
                // The carts throw the dirt of the Cut over its banks.
                Paving {
                    dirt: 1.35,
                    ..paving(
                        &city.cut_margin,
                        Laid::Flags,
                        [0.840, 0.838, 0.824],
                        WetResponse::PAVING,
                    )
                },
                // The wheel tracks and the hedgerows outside the walls are of its dust too, and
                // stay so.
                Paving {
                    only: &["The dry Cut"],
                    ..paving(
                        &city.dry_cut,
                        Laid::Cut,
                        [0.540, 0.520, 0.480],
                        WetResponse::GROUND,
                    )
                },
            ],
            houses: [
                face(&city.plaster, "Plastered buildings", plaster, clean),
                face(&city.half_timber, "Half-timbered buildings", plaster, clean),
                house_stone("Fieldstone buildings"),
                house_stone("House footings"),
                face(&city.limestone, "Limestone buildings", stone, clean),
                // Every foot and wheel goes over the kerb of the Cut.
                face(&city.limestone, "The Cut kerb", stone, worn),
                face(&city.limestone, "The Cut margin furniture", stone, worn),
                face(&city.terracotta, "Clay-tiled roofs", roof, clean),
                face(&city.slate, "Slate roofs", roof, clean),
                face(&city.thatch, "Thatch roofs", roof, clean),
                // The walls of the terraces are as old as the houses, and as dirty where the
                // street goes along them. Their rails were red beside the grey oak.
                Face {
                    stands: true,
                    ..face(&city.fieldstone, "Terrace wall", stone, clean)
                },
                Face {
                    stands: true,
                    ..face(&city.fieldstone, "Terrace stair sides", stone, clean)
                },
                Face {
                    stands: true,
                    ..face(
                        &city.timber,
                        "Terrace rail",
                        plaster.with_x(0.0),
                        [1.2, 2.0, 3.5],
                    )
                },
            ],
            apart: std::env::var_os("CATHEDRAL_OWN_MATERIALS").is_some(),
        }
    }
}

/// The streets as they are laid, and the material of the city that each goes by. The rain and
/// the night change that one (`weather/materials.rs`), and [`follow_the_weather`] these.
#[derive(Resource)]
struct Streets {
    laid: Vec<Street>,
    houses: Vec<(Face, Handle<Walls>)>,
    puddle: Handle<StandardMaterial>,
}

/// One kind of the ground, as it is laid.
struct Street {
    paving: Paving,
    dry: Dry,
    /// Which of the kinds it is in its material, and the tag of its meshes.
    kind: usize,
    own: Handle<Ground>,
}

/// A material of the city with this much dirt on it.
fn soiled(material: &StandardMaterial, dirt: Colour) -> StandardMaterial {
    let [red, green, blue, _] = material.base_color.to_linear().to_f32_array();
    StandardMaterial {
        base_color: Color::linear_rgb(red * dirt[0], green * dirt[1], blue * dirt[2]),
        ..material.clone()
    }
}

/// What a material is in dry weather.
#[derive(Clone, Copy)]
struct Dry {
    colour: Colour,
    given: LinearRgba,
    roughness: f32,
    smooth_to: f32,
}

impl Dry {
    /// How wet the city is, from how smooth its weather has made the material.
    fn wetness(&self, now: &StandardMaterial) -> f32 {
        let range = self.roughness - self.smooth_to;
        ((self.roughness - now.perceptual_roughness) / range.max(0.01)).clamp(0.0, 1.0)
    }

    fn colour(&self, now: &StandardMaterial) -> Color {
        let now = now.base_color.to_linear();
        // The rain darkens all three as much.
        let wet = if self.given.green > 0.0 {
            now.green / self.given.green
        } else {
            1.0
        };
        let [red, green, blue] = self.colour.map(|channel| channel * wet);
        Color::linear_rgb(red, green, blue)
    }
}

pub(super) fn install(app: &mut App) {
    install_as(app, OwnKinds::asked());
}

fn install_as(app: &mut App, kinds: OwnKinds) {
    if kinds != OwnKinds::Unknown {
        app.add_plugins((
            MaterialPlugin::<Ground>::default(),
            MaterialPlugin::<Walls>::default(),
        ));
    }
    if kinds == OwnKinds::Worn {
        app.add_systems(PostStartup, lay)
            .add_systems(Update, follow_the_weather);
    } else {
        app.add_systems(PostStartup, leave_plain);
    }
}

/// A picture that is no colour. It is read less finely aslant than one that is, which costs
/// half as much.
fn numbers(assets: &AssetServer, path: &'static str, repeats: bool) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            let mut sampler = ImageSamplerDescriptor::linear();
            if repeats {
                sampler
                    .set_address_mode(ImageAddressMode::Repeat)
                    .set_anisotropic_filter(4);
            }
            settings.sampler = ImageSampler::Descriptor(sampler);
        })
        .load(path)
}

/// Lays the streets of a city that a test has built, as the game does.
#[cfg(test)]
pub(super) fn lay_in(app: &mut App) {
    app.init_asset::<Ground>()
        .init_asset::<Walls>()
        .add_systems(PostStartup, lay);
}

/// Give everything that the city laid with its stones and its earth, and the walls of its
/// houses, the materials that are seen.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn lay(
    mut commands: Commands,
    assets: Res<AssetServer>,
    sources: Option<Res<Sources>>,
    view: Option<Res<View>>,
    reactive: Option<ResMut<WeatherReactiveMaterials>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut grounds: ResMut<Assets<Ground>>,
    mut walls: ResMut<Assets<Walls>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    drawn: Query<(
        Entity,
        &MeshMaterial3d<StandardMaterial>,
        Option<&Name>,
        Option<(&Mesh3d, &Transform)>,
    )>,
) {
    let Some(sources) = sources else {
        return;
    };
    let puddle = standard.add(StandardMaterial {
        reflectance: PUDDLE_REFLECTANCE,
        ..default()
    });
    if let Some(mut reactive) = reactive {
        reactive.mirror_by_day(&standard, &puddle);
    }
    let terraced = view
        .as_ref()
        .is_some_and(|view| view.profile == Profile::City);
    let streets = numbers(
        &assets,
        if terraced {
            "city/streets_terraces.ktx2"
        } else {
            "city/streets_level.ktx2"
        },
        false,
    );
    let stone = load_repeating_texture(&assets, "textures/street_stone.ktx2");
    let relief = numbers(&assets, "textures/street_relief.ktx2", true);
    let weather = numbers(&assets, "textures/wall_weather.ktx2", true);

    let mut kinds = [GroundKind::default(); KINDS];
    let mut found = Vec::new();
    for (kind, paving) in sources.streets.iter().enumerate() {
        let Some(given) = standard.get(&paving.source) else {
            continue;
        };
        let dry = Dry {
            colour: paving.colour,
            given: given.base_color.to_linear(),
            roughness: given.perceptual_roughness,
            smooth_to: paving.response.smooth_to,
        };
        kinds[kind] = GroundKind::of(paving, &dry, given, PUDDLE_REFLECTANCE);
        found.push((paving.clone(), dry, kind));
    }
    // What they were built in is alike but for the numbers that are in the kinds, and pictures
    // that nobody sees.
    let given = standard.get(&sources.streets[0].source);
    let whole = Ground::new(
        StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: None,
            ..given.cloned().unwrap_or_default()
        },
        GroundExtension {
            streets_at: STREETS_FROM
                .extend(1.0 / STREETS_M.x)
                .extend(1.0 / STREETS_M.y),
            kinds,
            streets,
            stone,
            relief,
        },
    );
    let mut laid: Vec<Street> = Vec::new();
    for (paving, dry, kind) in found {
        let own = match laid.first() {
            Some(first) if !sources.apart => first.own.clone(),
            _ => grounds.add(whole.clone()),
        };
        laid.push(Street {
            paving,
            dry,
            kind,
            own,
        });
    }
    let mut houses: Vec<(Face, Handle<Walls>)> = Vec::new();
    for face in &sources.houses {
        let Some(given) = standard.get(&face.source) else {
            continue;
        };
        let mut before = houses.iter().filter(|_| !sources.apart);
        let own = match before.find(|(other, _)| other.looks_like(face)) {
            Some((_, own)) => own.clone(),
            None => walls.add(Walls::new(
                face.base(given, &assets),
                WallExtension {
                    washed: face.washed,
                    weather: weather.clone(),
                },
            )),
        };
        houses.push((face.clone(), own));
    }
    info!(
        "[gator] {} kinds of ground in {} materials and {} of wall in {}, {}",
        laid.len(),
        grounds.len(),
        houses.len(),
        walls.len(),
        if own_groups() {
            "each in a group of its own"
        } else {
            "in one group each where the card can"
        }
    );

    let ground = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
    let all = drawn.iter().filter_map(|(.., shape)| shape);
    let mut shapes = Shapes::of(meshes.as_deref_mut(), all.map(|(mesh, _)| mesh));
    for (thing, material, name, shape) in &drawn {
        let mut thing = commands.entity(thing);
        let name = name.map_or("", Name::as_str);
        let street = |street: &&Street| street.paving.fits(&material.0, name);
        let face = |(face, _): &&(Face, Handle<Walls>)| {
            face.source == material.0 && name.starts_with(face.name)
        };
        let mut reshape = |part: Part| shapes.make_ready(shape?, part, &ground);
        if let Some(street) = laid.iter().find(street) {
            if let Some(own) = reshape(Part::Ground(&street.paving)) {
                thing.insert(own);
            }
            thing.remove::<MeshMaterial3d<StandardMaterial>>().insert((
                MeshMaterial3d(street.own.clone()),
                MeshTag(street.kind as u32),
            ));
        } else if let Some((face, own)) = houses.iter().find(face) {
            if let Some(own) = reshape(Part::House(face)) {
                thing.insert(own);
            }
            thing
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert(MeshMaterial3d(own.clone()));
        }
    }
    commands.remove_resource::<Sources>();
    commands.insert_resource(Streets {
        laid,
        houses,
        puddle,
    });
}

/// What a thing would have been laid in the materials of, had it not been left as it was
/// (`leave_plain`).
#[derive(Component)]
pub(super) enum LeftPlain {
    Ground,
    Walls,
}

/// Instead of [`lay`] for a run that measures (`OwnKinds`): everything keeps the material that it
/// was built in, and only the shapes are made ready as there.
#[allow(clippy::type_complexity)]
fn leave_plain(
    mut commands: Commands,
    sources: Option<Res<Sources>>,
    view: Option<Res<View>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    drawn: Query<(
        Entity,
        &MeshMaterial3d<StandardMaterial>,
        Option<&Name>,
        Option<(&Mesh3d, &Transform)>,
    )>,
) {
    let Some(sources) = sources else {
        return;
    };
    let ground = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
    let all = drawn.iter().filter_map(|(.., shape)| shape);
    let mut shapes = Shapes::of(meshes.as_deref_mut(), all.map(|(mesh, _)| mesh));
    let mut plain = 0;
    for (thing, material, name, shape) in &drawn {
        let name = name.map_or("", Name::as_str);
        let paving = |paving: &&Paving| paving.fits(&material.0, name);
        let face = |face: &&Face| face.source == material.0 && name.starts_with(face.name);
        let part = match sources.streets.iter().find(paving) {
            Some(paving) => Part::Ground(paving),
            None => match sources.houses.iter().find(face) {
                Some(face) => Part::House(face),
                None => continue,
            },
        };
        plain += 1;
        commands.entity(thing).insert(match part {
            Part::Ground(_) => LeftPlain::Ground,
            Part::House(_) => LeftPlain::Walls,
        });
        if let Some(own) = shape.and_then(|shape| shapes.make_ready(shape, part, &ground)) {
            commands.entity(thing).insert(own);
        }
    }
    commands.remove_resource::<Sources>();
    info!("[gator] CATHEDRAL_PLAIN_MATERIALS: {plain} meshes keep the plain materials of the city");
}

/// What a mesh of the city is made ready for.
#[derive(Clone, Copy)]
enum Part<'a> {
    Ground(&'a Paving),
    House(&'a Face),
}

impl Part<'_> {
    /// Tells the corners of a mesh that stands at `place` what its shader asks of them.
    fn tell(self, mesh: &mut Mesh, place: Vec3, ground: &dyn Fn(Vec2) -> f32) {
        match self {
            Self::Ground(paving) => {
                if paving.laid == Laid::Worked {
                    if paving.alike {
                        stone_by_stone(mesh, place, ground);
                    }
                    edges(mesh);
                }
                in_one_layout(mesh, [1.0; 2], 1.0);
            }
            Self::House(face) => {
                if face.stands {
                    over_the_street(mesh, place, ground);
                }
                in_one_layout(mesh, [3.0, 0.0], 0.5);
            }
        }
    }
}

/// Lets a mesh tell all that any of the ground and the walls does, so that all of a kind are drawn
/// in one set: each set costs the renderer time in every view, also in those of the shadows. What
/// it did not tell is what the shader took it for: `high` is the second place in the picture, and
/// `age` how old a wall without colours is.
fn in_one_layout(mesh: &mut Mesh, high: [f32; 2], age: f32) {
    if !one_layout() {
        return;
    }
    let corners = mesh.count_vertices();
    if mesh.attribute(Mesh::ATTRIBUTE_UV_1).is_none() {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![high; corners]);
    }
    match mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        None => mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, age]; corners]),
        // `painted` has said so of it.
        Some(VertexAttributeValues::Float32x4(colours))
            if colours.iter().all(|colour| *colour == [1.0; 4]) =>
        {
            for [.., own] in colours {
                *own = age;
            }
        }
        Some(_) => {}
    }
}

/// The meshes of the city while they are made ready.
struct Shapes<'a> {
    meshes: Option<&'a mut Assets<Mesh>>,
    /// How many things have each.
    uses: HashMap<AssetId<Mesh>, usize>,
    /// What the ground has in place of those that others have too. No wall shares its own.
    copies: HashMap<AssetId<Mesh>, Handle<Mesh>>,
}

impl<'a> Shapes<'a> {
    fn of<'b>(meshes: Option<&'a mut Assets<Mesh>>, all: impl Iterator<Item = &'b Mesh3d>) -> Self {
        let mut uses = HashMap::<_, usize>::new();
        for mesh in all {
            *uses.entry(mesh.0.id()).or_default() += 1;
        }
        Self {
            meshes,
            uses,
            copies: HashMap::new(),
        }
    }

    /// Changes the mesh of a thing where it is, or gives back another if more things have it.
    fn make_ready(
        &mut self,
        (mesh, place): (&Mesh3d, &Transform),
        part: Part,
        ground: &dyn Fn(Vec2) -> f32,
    ) -> Option<Mesh3d> {
        let idle = match part {
            Part::Ground(paving) => paving.laid != Laid::Worked,
            Part::House(face) => !face.stands,
        };
        if idle && !one_layout() {
            return None;
        }
        let meshes = self.meshes.as_deref_mut()?;
        let id = mesh.0.id();
        if self.uses.get(&id).is_none_or(|uses| *uses < 2) {
            part.tell(&mut *meshes.get_mut(id)?, place.translation, ground);
            return None;
        }
        if let Some(copy) = self.copies.get(&id) {
            return Some(Mesh3d(copy.clone()));
        }
        let mut copy = meshes.get(id)?.clone();
        part.tell(&mut copy, place.translation, ground);
        let copy = meshes.add(copy);
        self.copies.insert(id, copy.clone());
        Some(Mesh3d(copy))
    }
}

/// Tell the corners of a wall that is no house what `Before::dress` tells those of a house: how
/// high over the street they are, and that no water runs down from a sill. It is half as old as
/// a wall can be.
fn over_the_street(mesh: &mut Mesh, place: Vec3, ground: &dyn Fn(Vec2) -> f32) {
    let corners = [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL].map(|a| mesh.attribute(a));
    let [
        Some(VertexAttributeValues::Float32x3(positions)),
        Some(VertexAttributeValues::Float32x3(normals)),
    ] = corners
    else {
        return;
    };
    let high = |(position, normal): (&[f32; 3], &[f32; 3])| {
        let at = Vec3::from_array(*position) + place;
        // A step out from the wall, so that each side answers for its own street.
        let before = at + Vec3::from_array(*normal) * 0.3;
        [at.y - ground(before.xz()), 0.0]
    };
    let high: Vec<[f32; 2]> = positions.iter().zip(normals).map(high).collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, high);
    if let Some(VertexAttributeValues::Float32x4(colours)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for [.., age] in colours {
            *age = 0.5;
        }
    }
}

/// Give each stone of a coping a shade of its own. The picture begins at another place on every
/// stone, in the first corner of each of its faces, and tells them apart. A kerb in the street
/// is of the same stones. Feet have made it as dark as the stairs, like the foot of a post.
fn stone_by_stone(mesh: &mut Mesh, place: Vec3, ground: &dyn Fn(Vec2) -> f32) {
    let (
        Some(VertexAttributeValues::Float32x3(positions)),
        Some(VertexAttributeValues::Float32x2(pictures)),
        Some(faces),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        mesh.indices(),
    )
    else {
        return;
    };
    // A coping lies on the line between two streets, with a lip on either side. So each of its
    // corners has the street of its own side below it.
    let trodden = |corner: &[f32; 3]| {
        let at = Vec3::from_array(*corner) + place;
        let high = at.y - ground(at.xz());
        0.6 + 0.4 * ((high - 0.12) / 0.33).clamp(0.0, 1.0)
    };
    let mut colours: Vec<_> = positions
        .iter()
        .map(|corner| [trodden(corner); 3])
        .collect();
    let faces: Vec<usize> = faces.iter().collect();
    let mut done = vec![false; colours.len()];
    for corners in faces.chunks_exact(3) {
        let [u, v] = pictures[corners[0]].map(f32::to_bits);
        // The slopes on the head of a post begin at the same four places on every post, each
        // as far along as down.
        let shade = if u == v {
            1.0
        } else {
            0.84 + 0.30 * share(u ^ v.rotate_left(16), 13)
        };
        for &corner in corners {
            if !std::mem::replace(&mut done[corner], true) {
                colours[corner] = colours[corner].map(|channel| channel * shade);
            }
        }
    }
    let colours: Vec<[f32; 4]> = colours
        .into_iter()
        .map(|[r, g, b]| [r, g, b, 1.0])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
}

/// Tell every corner of the worked stones how far it is from the edges of its face, in metres:
/// from the left and the lower one in the first picture, which nothing else needs, and from the
/// right and the upper one in the second. With that the shader rounds the edges, builds a tall
/// post of courses and puts dirt where a tread meets the next step. On a face that lies down the
/// left edge is the one that its first side goes out from, which on a tread is at the back.
fn edges(mesh: &mut Mesh) {
    let (Some(VertexAttributeValues::Float32x3(positions)), Some(faces)) =
        (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.indices())
    else {
        return;
    };
    let faces: Vec<usize> = faces.iter().collect();
    // Half a face, where a tile of the city ends, has no edge that is near.
    let mut from = vec![[0.3_f32; 2]; positions.len()];
    let mut to = from.clone();
    let mut rest = faces.as_slice();
    while let &[a, b, c, ref after @ ..] = rest {
        rest = after;
        let &[d, e, f, ref after @ ..] = after else {
            break;
        };
        if [d, e] != [a, c] {
            continue;
        }
        rest = after;
        let ring = [a, b, c, f];
        let at = ring.map(|corner| Vec3::from_array(positions[corner]));
        let side = |k: usize| at[(k + 1) % 4] - at[k % 4];
        let steep = |k: usize| side(k).normalize_or_zero().y.abs();
        let high = |k: usize| at[k % 4].y + at[(k + 1) % 4].y;
        let normal = side(0).cross(side(1)).normalize_or_zero();
        let first = if normal.y.abs() < 0.6 {
            let level = usize::from(steep(0) + steep(2) > steep(1) + steep(3));
            if high(level) <= high(level + 2) {
                level
            } else {
                level + 2
            }
        } else {
            0
        };
        let [lower, right, upper, left] = [0, 1, 2, 3].map(|k| side(first + k).length());
        for (k, (near, far)) in [
            ([0.0, 0.0], [lower, left]),
            ([lower, 0.0], [0.0, right]),
            ([upper, right], [0.0, 0.0]),
            ([0.0, left], [upper, 0.0]),
        ]
        .into_iter()
        .enumerate()
        {
            let corner = ring[(first + k) % 4];
            (from[corner], to[corner]) = (near, far);
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, from);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, to);
}

/// Take over what the rain and the night have just done to the materials of the city. They
/// touch them only when something is to be seen of it.
///
/// Whatever is written here makes the renderer go over every mesh with that material again, in
/// one frame. So what stays as it was is not written, and the small steps of the light are
/// taken a few at a time.
fn follow_the_weather(
    mut changes: MessageReader<AssetEvent<StandardMaterial>>,
    streets: Option<Res<Streets>>,
    standard: Res<Assets<StandardMaterial>>,
    mut grounds: ResMut<Assets<Ground>>,
    mut walls: ResMut<Assets<Walls>>,
) {
    let changed: HashSet<_> = changes
        .read()
        .filter_map(|change| match change {
            AssetEvent::Modified { id } => Some(*id),
            _ => None,
        })
        .collect();
    let Some(streets) = streets.filter(|_| !changed.is_empty()) else {
        return;
    };
    let night = changed.contains(&streets.puddle.id());
    let puddle = standard
        .get(&streets.puddle)
        .map_or(PUDDLE_REFLECTANCE, |puddle| {
            in_steps(puddle.reflectance, 100.0)
        });
    let mut wet = None;
    let first = streets.laid.first();
    let mut kinds = first
        .and_then(|street| grounds.get(&street.own))
        .map_or_else(Default::default, |own| own.extension.kinds);
    for Street {
        paving, dry, kind, ..
    } in &streets.laid
    {
        if !night && !changed.contains(&paving.source.id()) {
            continue;
        }
        let Some(now) = standard.get(&paving.source) else {
            continue;
        };
        kinds[*kind] = GroundKind::of(paving, dry, now, puddle);
        wet = Some(in_steps(dry.wetness(now), 32.0));
    }
    for Street { own, .. } in &streets.laid {
        // The first of them has it already where all have the same.
        if grounds
            .get(own)
            .is_some_and(|own| own.extension.kinds != kinds)
            && let Some(mut own) = grounds.get_mut(own)
        {
            own.extension.kinds = kinds;
        }
    }
    let mut seen = HashSet::new();
    for (face, own) in &streets.houses {
        if !seen.insert(own.id()) {
            continue;
        }
        let now = standard.get(&face.source);
        let now = now.filter(|_| changed.contains(&face.source.id()));
        let Some(mut own) = walls.get_mut(own) else {
            continue;
        };
        if let Some(now) = now {
            // The weather changes no picture, and a wall can have one of its own.
            own.base = StandardMaterial {
                base_color_texture: own.base.base_color_texture.take(),
                uv_transform: own.base.uv_transform,
                ..soiled(now, face.dirt)
            };
        }
        // The rain wets the walls with the streets.
        if let Some(wet) = wet.filter(|wet| *wet != own.extension.washed.z) {
            own.extension.washed.z = wet;
        }
    }
}

/// The nearest of so many steps to one.
fn in_steps(value: f32, steps: f32) -> f32 {
    (value * steps).round() / steps
}

/// The pictures that only the streets and the walls have, for whoever has to wait until the
/// whole city can be drawn.
#[cfg(test)]
pub(crate) fn pictures(world: &World) -> Vec<Handle<Image>> {
    let grounds = world.resource::<Assets<Ground>>().iter();
    let grounds = grounds.map(|(_, own)| &own.extension);
    let walls = world.resource::<Assets<Walls>>().iter();
    let walls = walls.flat_map(|(_, own)| {
        let picture = own.base.base_color_texture.as_ref();
        [Some(&own.extension.weather), picture]
    });
    grounds
        .flat_map(|own| [&own.streets, &own.stone, &own.relief])
        .chain(walls.flatten())
        .cloned()
        .collect()
}
