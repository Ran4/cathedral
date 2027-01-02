//! The pots of the Ox: turned from brown clay, glazed as far down as the potter could hold them, with a
//! handle for a whole hand. And what is in them, and the board that they are carried on.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use cathedral_sim::evening::drinks::{Drink, SIPS};

/// From the foot to the rim, and half the breadth of the mouth.
pub(crate) const HIGH: f32 = 0.130;
pub(crate) const MOUTH_M: f32 = 0.0385;
/// The middle of the handle, from the foot. It is upright there.
pub(crate) const GRIP: Vec3 = Vec3::new(0.0835, 0.068, 0.0);

/// What is in a full pot comes so high, and what is in an empty one is a drop at the bottom.
const BRIM: f32 = 0.113;
const BOTTOM: f32 = 0.0125;

/// Half the breadth of it at so many heights, up the outside, over the rim and down within.
const WALL: [[f32; 2]; 27] = [
    [0.0, 0.0],
    [0.0, 0.0345],
    [0.0025, 0.0372],
    [0.0060, 0.0378],
    [0.0090, 0.0366],
    [0.0180, 0.0385],
    [0.0300, 0.0420],
    [0.0430, 0.0453],
    [0.0560, 0.0472],
    [0.0690, 0.0478],
    [0.0820, 0.0470],
    [0.0940, 0.0450],
    [0.1040, 0.0428],
    [0.1110, 0.0412],
    [0.1150, 0.0418],
    [0.1185, 0.0410],
    [0.1230, 0.0408],
    [0.1275, 0.0412],
    [0.1298, 0.0402],
    [0.1300, 0.0388],
    [0.1285, 0.0375],
    [0.1180, 0.0366],
    [0.1000, 0.0392],
    [0.0720, 0.0430],
    [0.0420, 0.0408],
    [0.0160, 0.0350],
    [0.0120, 0.0],
];
const AROUND: usize = 40;

/// The bar of the handle from its root under the rim out and down to its root in the belly.
const HANDLE: [[f32; 2]; 11] = [
    [0.0375, 0.1080],
    [0.0480, 0.1125],
    [0.0610, 0.1140],
    [0.0730, 0.1080],
    [0.0805, 0.0960],
    [0.0835, 0.0820],
    [0.0835, 0.0680],
    [0.0810, 0.0540],
    [0.0740, 0.0410],
    [0.0620, 0.0310],
    [0.0440, 0.0270],
];

/// The part of the picture that goes round the pot, from its foot to the rim and down within. Over it each
/// drink has a stripe, from its own colour to that of its foam, and the wood of the board has the last.
const GLAZED: f32 = 0.90;
const STRIPES: usize = Drink::ALL.len() + 1;
const WOOD: usize = STRIPES - 1;

/// Where in the picture a stripe is, and how far along it.
fn on_stripe(stripe: usize, along: f32) -> [f32; 2] {
    let up = GLAZED + 0.02 + (0.98 - GLAZED) * (stripe as f32 + 0.5) / STRIPES as f32;
    [0.02 + 0.96 * along.clamp(0.0, 1.0), up]
}

/// So high it stands in the pot with so many pulls left.
pub(super) fn level(full: f32) -> f32 {
    let share = (full / f32::from(SIPS)).clamp(0.0, 1.0);
    BOTTOM + (BRIM - BOTTOM) * share
}

/// Half the breadth of the pot within, at a height.
pub(super) fn within(high: f32) -> f32 {
    let inner = &WALL[19..];
    let pair = inner.windows(2).find(|pair| high <= pair[0][0] && high >= pair[1][0]);
    pair.map_or(MOUTH_M, |pair| {
        let [[a, wide_a], [b, wide_b]] = [pair[0], pair[1]];
        wide_b + (wide_a - wide_b) * ((high - b) / (a - b).max(1e-6)).clamp(0.0, 1.0)
    })
}

/// How far a pot with so much in it is tipped, for that to come to the lips.
pub(crate) fn tipped(full: f32) -> f32 {
    (((HIGH - level(full)) / MOUTH_M).atan() + 0.10).clamp(0.35, 1.18)
}

/// What is in a pot that is tipped lies level all the same: where the middle of it is, and how the round
/// of it is turned and drawn out. `up` is the way up as the pot has it.
pub(super) fn lies(full: f32, up: Vec3) -> Transform {
    let up = if up.y < 0.0 { Vec3::Y } else { up };
    let lean = up.y.clamp(0.26, 1.0);
    // It runs over the rim into the mouth of whoever drinks, and no higher.
    let steep = (1.0 - lean * lean).sqrt() / lean;
    let high = level(full).min(HIGH - 0.006 - steep * MOUTH_M).max(BOTTOM + 0.002);
    let wide = within(high) - 0.0004;
    let along = up.with_y(0.0).normalize_or(Vec3::X);
    let normal = (along * steep + Vec3::Y).normalize();
    // The near edge lies low where the pot leans, and the round is longer that way.
    let first = (along - Vec3::Y * steep).normalize();
    Transform {
        translation: Vec3::Y * high,
        rotation: Quat::from_mat3(&Mat3::from_cols(first, normal, first.cross(normal))),
        scale: Vec3::new(wide / lean, 1.0, wide),
    }
}

// ------------------------------------------------------------------------------ meshes

/// Corners as they are laid down.
#[derive(Default)]
struct Form {
    at: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    colour: Vec<[f32; 4]>,
    corners: Vec<u32>,
}

impl Form {
    fn corner(&mut self, at: Vec3, uv: [f32; 2], colour: Vec3) -> u32 {
        self.at.push(at.to_array());
        self.uv.push(uv);
        self.colour.push(colour.extend(1.0).to_array());
        self.at.len() as u32 - 1
    }

    /// Rows of corners, each as long as the other, sewn together. It looks to where the way from row to
    /// row, turned towards the way along a row, has its screw.
    fn sheet(&mut self, rows: usize, along: usize, corner: impl Fn(usize, usize) -> (Vec3, [f32; 2], Vec3)) {
        let first = self.at.len() as u32;
        for row in 0..rows {
            for k in 0..along {
                let (at, uv, colour) = corner(row, k);
                self.corner(at, uv, colour);
            }
        }
        let along = along as u32;
        for row in 0..rows as u32 - 1 {
            for k in 0..along - 1 {
                let here = first + row * along + k;
                self.corners.extend([here, here + along, here + 1, here + 1, here + along, here + along + 1]);
            }
        }
    }

    fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
            .with_inserted_indices(Indices::U32(self.corners));
        mesh.compute_smooth_normals();
        mesh
    }
}

fn together(parts: impl IntoIterator<Item = Mesh>) -> Mesh {
    let mut parts = parts.into_iter();
    let mut whole = parts.next().expect("a part");
    for part in parts {
        whole.merge(&part).expect("parts with the same attributes");
    }
    whole
}

/// The wall of a pot. Where the sheet closes, its two edges have the same normals.
fn wall_mesh() -> Mesh {
    let mut run = vec![0.0_f32];
    for pair in WALL.windows(2) {
        let [a, b] = [Vec2::from(pair[0]), Vec2::from(pair[1])];
        run.push(run.last().unwrap() + a.distance(b));
    }
    let whole = run[WALL.len() - 1];
    let mut form = Form::default();
    form.sheet(WALL.len(), AROUND + 1, |row, k| {
        let [high, wide] = WALL[row];
        // Against the sun, for the sheet to have its face outwards.
        let (sin, cos) = (-TAU * k as f32 / AROUND as f32).sin_cos();
        // The potter's wheel was not quite true.
        let wide = wide * (1.0 + 0.006 * (TAU * k as f32 / AROUND as f32 * 2.0 + high * 20.0).sin());
        let foot = if row < 3 { 0.6 } else { 1.0 };
        let uv = [k as f32 / AROUND as f32, run[row] / whole * GLAZED];
        (Vec3::new(wide * sin, high, wide * cos), uv, Vec3::splat(foot))
    });
    let mut mesh = form.mesh();
    close(&mut mesh, WALL.len(), AROUND + 1);
    mesh
}

/// The first and the last corner of a row are at the same place, and have one normal.
fn close(mesh: &mut Mesh, rows: usize, along: usize) {
    use bevy::mesh::VertexAttributeValues::Float32x3;
    if let Some(Float32x3(normals)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
        for row in 0..rows {
            let [a, b] = [row * along, row * along + along - 1];
            let both = (Vec3::from(normals[a]) + Vec3::from(normals[b])).normalize_or(Vec3::Y);
            (normals[a], normals[b]) = (both.to_array(), both.to_array());
        }
    }
}

fn handle_mesh() -> Mesh {
    const ROUND: usize = 12;
    let bar: Vec<Vec3> = HANDLE.iter().map(|[x, y]| Vec3::new(*x, *y, 0.0)).collect();
    let mut form = Form::default();
    form.sheet(bar.len(), ROUND + 1, |row, k| {
        let (before, after) = (bar[row.saturating_sub(1)], bar[(row + 1).min(bar.len() - 1)]);
        let along = (after - before).normalize();
        let across = Vec3::Z;
        let out = across.cross(along);
        let (sin, cos) = (TAU * k as f32 / ROUND as f32).sin_cos();
        // A strap, broader where it sits on the pot, with the thumb's hollow along its back.
        let end = (row as f32 / (bar.len() - 1) as f32 - 0.5).abs() * 2.0;
        let broad = 0.0100 + 0.0035 * end.powi(4);
        let thick = 0.0058 + 0.0022 * end.powi(4) - 0.0014 * (1.0 - end) * sin.max(0.0).powi(4);
        let at = bar[row] + across * cos * broad + out * sin * thick;
        // Where the fingers go it is worn light.
        let worn = Vec3::splat(1.0 + 0.25 * (1.0 - end));
        (at, [0.10 + 0.05 * cos, 0.28 + 0.10 * row as f32 / bar.len() as f32], worn)
    });
    let mut mesh = form.mesh();
    close(&mut mesh, HANDLE.len(), ROUND + 1);
    mesh
}

fn colour_of(drink: Drink) -> Vec3 {
    Vec3::from(match drink {
        Drink::Small => [0.300, 0.165, 0.055],
        Drink::Ale => [0.130, 0.052, 0.014],
        Drink::Cider => [0.400, 0.235, 0.060],
        Drink::Mead => [0.420, 0.190, 0.025],
        Drink::Wine => [0.060, 0.006, 0.010],
    })
}

const FOAM: Vec3 = Vec3::new(0.60, 0.50, 0.33);

/// How much of it has foam on it.
fn foam_on(drink: Drink) -> f32 {
    match drink {
        Drink::Small => 0.50,
        Drink::Ale => 0.62,
        Drink::Cider => 0.20,
        Drink::Mead | Drink::Wine => 0.0,
    }
}

/// The top of what is in a pot: a round of 1 about the origin that looks up, with foam along its edge and in
/// patches where somebody's breath has driven it together.
fn round(drink: Drink, rings: usize, around: usize) -> Form {
    let foam = foam_on(drink);
    let mut form = Form::default();
    form.sheet(rings + 1, around + 1, |ring, k| {
        let r = (ring as f32 / rings as f32).powf(0.8);
        let (sin, cos) = (TAU * k as f32 / around as f32).sin_cos();
        let (x, z) = (r * sin, r * cos);
        let waves = (x * 5.1 + 2.0 * (z * 3.3).sin()).sin() * (z * 6.3 + 1.3 * (x * 4.1).cos()).sin();
        let fine = (x * 23.0 + 3.0 * (z * 17.0).sin()).sin() * (z * 21.0 + 1.0).cos();
        let edge = ((r - 0.72) / 0.28).clamp(0.0, 1.0);
        let here = ((0.55 * waves + 0.22 * fine + 0.9 * edge + foam - 0.55) * 3.5).clamp(0.0, 1.0);
        let here = if foam > 0.0 { here } else { 0.0 };
        let light = Vec3::splat(1.0 - 0.14 * here * (1.0 - fine));
        (Vec3::new(x, 0.018 * here, z), on_stripe(drink as usize, here), light)
    });
    form
}

/// For the player, who sees it from a hand's breadth off.
fn drink_mesh(drink: Drink) -> Mesh {
    let mut mesh = round(drink, 14, 48).mesh();
    close(&mut mesh, 15, 49);
    mesh
}

/// Eight pots at the most, for no table has more guests, and the one for the player.
pub(crate) const ON_A_BOARD: usize = 9;
const BOARD_M: f32 = 0.205;

/// A round board with a low edge, and the pots on it, full. Its middle is at the origin, where the hands that
/// carry it are `BOARD_M` off to either side.
fn board_mesh(pots: usize, pot: &Mesh) -> Mesh {
    let wall = [
        [0.0, 0.0],
        [0.0, 0.190],
        [0.006, 0.204],
        [0.024, 0.206],
        [0.026, 0.202],
        [0.014, 0.194],
        [0.012, 0.188],
        [0.012, 0.0],
    ];
    let around = 48;
    let mut form = Form::default();
    form.sheet(wall.len(), around + 1, |row, k| {
        let [high, wide] = wall[row];
        let (sin, cos) = (-TAU * k as f32 / around as f32).sin_cos();
        let (x, z) = (wide * sin, wide * cos);
        let grain = 0.5 + 0.5 * (x * 120.0 + 2.0 * (z * 9.0).sin()).sin();
        (Vec3::new(x, high - 0.012, z), on_stripe(WOOD, grain), Vec3::ONE)
    });
    let board = form.mesh();
    let places = (0..pots).map(|k| {
        // One in the middle when they are many, and the others round it.
        let (first, ring) = if pots > 6 { (1, pots - 1) } else { (0, pots) };
        if k < first {
            return Transform::from_rotation(Quat::from_rotation_y(0.7));
        }
        let turn = TAU * (k - first) as f32 / ring as f32;
        let far = if pots == 1 { 0.0 } else { 0.125 };
        Transform::from_translation(Quat::from_rotation_y(turn) * Vec3::Z * far).with_rotation(Quat::from_rotation_y(turn + 1.1))
    });
    let pots = places.map(|place| pot.clone().transformed_by(place));
    together(std::iter::once(board).chain(pots))
}

// ------------------------------------------------------------------------------ the picture

/// Even values from 0 to 1 that run on over the edge of the picture from side to side.
fn clouds(u: f32, v: f32, seed: f32) -> f32 {
    let turn = u * TAU;
    let wave = |n: f32, high: f32, shift: f32| (n * turn + shift + 1.7 * (v * high + shift * 2.3).sin()).sin();
    let sum = wave(1.0, 7.0, seed) + 0.7 * wave(3.0, 13.0, seed * 1.9) + 0.5 * wave(7.0, 29.0, seed * 3.1);
    (0.5 + sum / 4.4).clamp(0.0, 1.0)
}

fn speck(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / (1 << 24) as f32
}

/// The skin of a pot: bare clay below, the edge of the glaze with its drips, the glaze with the rings of the
/// wheel under it, the rim worn by lips, and the glaze within. Deep down there it is dark.
fn glaze_image() -> Image {
    const WIDE: u32 = 256;
    const TALL: u32 = 512;
    let pixels = (0..WIDE * TALL).flat_map(|k| {
        let (x, y) = (k % WIDE, k / WIDE);
        let (u, v) = ((x as f32 + 0.5) / WIDE as f32, (y as f32 + 0.5) / TALL as f32);
        if v > GLAZED + 0.02 {
            let stripe = ((v - GLAZED - 0.02) / (0.98 - GLAZED) * STRIPES as f32) as usize;
            let [from, to] = match Drink::ALL.get(stripe) {
                Some(drink) => [colour_of(*drink), FOAM],
                None => [Vec3::new(0.105, 0.056, 0.025), Vec3::new(0.150, 0.080, 0.036)],
            };
            let colour = from.lerp(to, ((u - 0.02) / 0.96).clamp(0.0, 1.0));
            return Color::linear_rgb(colour.x, colour.y, colour.z).to_srgba().to_u8_array();
        }
        // From 0 at the middle of the foot to 1 in the bottom within. The rim is at 0.55.
        let t = (v / GLAZED).min(1.0);
        let cloud = clouds(u, t, 0.4);
        let fine = speck(x, y);
        let clay = Vec3::new(0.56, 0.385, 0.245) * (0.84 + 0.20 * clouds(u, t * 2.0, 2.2) + 0.08 * fine);
        // Thin glaze is honey, and where it has run together it is nearly black.
        let drip = clouds(u * 1.0, 0.1, 5.0) * 0.5 + 0.5 * (u * TAU * 9.0 + 3.0 * (u * TAU * 2.0).sin()).sin().max(0.0).powi(3);
        let end = 0.235 + 0.055 * clouds(u, 0.0, 1.3) - 0.060 * drip;
        let thick = (0.55 + 0.35 * cloud + 0.9 * (1.0 - ((t - end) / 0.03).clamp(0.0, 1.0))).min(1.0);
        let rings = 0.5 + 0.5 * (t * 420.0 + 2.0 * (u * TAU).sin()).sin();
        let honey = Vec3::new(0.52, 0.315, 0.130).lerp(Vec3::new(0.200, 0.110, 0.055), thick);
        let green = Vec3::new(0.27, 0.235, 0.105);
        let glaze = honey.lerp(green, 0.35 * clouds(u, t, 7.7)) * (0.90 + 0.14 * rings);
        let edge = ((t - end) / 0.006).clamp(0.0, 1.0);
        let mut colour = clay.lerp(glaze, edge);
        // Iron in the clay has burnt through here and there.
        if speck(x / 3, y / 3) > 0.992 {
            colour *= 0.55;
        }
        // The rim.
        let worn = 1.0 - ((t - 0.548).abs() / 0.018).clamp(0.0, 1.0);
        colour = colour.lerp(Vec3::new(0.47, 0.315, 0.185), 0.75 * worn * (0.6 + 0.4 * cloud));
        colour *= 1.0 - 0.65 * ((t - 0.62) / 0.30).clamp(0.0, 1.0);
        let [r, g, b] = (colour.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).to_array().map(|c| c as u8);
        [r, g, b, 255]
    });
    let mut image = Image::new(
        Extent3d { width: WIDE, height: TALL, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.address_mode_u = ImageAddressMode::Repeat;
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

/// A picture of a single point.
pub(super) fn grey(light: f32) -> Image {
    let light = (light * 255.0).round() as u8;
    Image::new_fill(
        Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[light, light, light, 255],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// What is in the pot before one's own eyes, with the picture of the pots.
pub(super) fn liquid(glaze: &StandardMaterial) -> StandardMaterial {
    StandardMaterial { perceptual_roughness: 0.16, reflectance: 0.35, ..glaze.clone() }
}

// ------------------------------------------------------------------------------ what there is

/// All the pots there are. There are few meshes, and everybody has the same.
#[derive(Resource)]
pub(crate) struct Ware {
    /// An empty one, with its foot at the origin and the handle out along X.
    pub(crate) pot: Handle<Mesh>,
    /// The top of each drink, a round of 1 (`Drink::ALL`).
    pub(super) drinks: [Handle<Mesh>; 5],
    /// With that in it, full, half full and nearly empty.
    filled: [[Handle<Mesh>; 3]; 5],
    /// On a board, from one up to [`ON_A_BOARD`].
    boards: [Handle<Mesh>; ON_A_BOARD],
    pub(crate) glaze: Handle<StandardMaterial>,
}

impl Ware {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Self {
        let empty = together([wall_mesh(), handle_mesh()]);
        let filled = |drink: Drink, full: f32| {
            let mut top = round(drink, 5, 20).mesh();
            close(&mut top, 6, 21);
            together([empty.clone(), top.transformed_by(lies(full, Vec3::Y))])
        };
        let ale = filled(Drink::Ale, f32::from(SIPS));
        let picture = images.add(glaze_image());
        Self {
            drinks: Drink::ALL.map(|drink| meshes.add(drink_mesh(drink))),
            filled: Drink::ALL.map(|drink| [5.5, 3.3, 1.3].map(|full| meshes.add(filled(drink, full)))),
            boards: std::array::from_fn(|k| meshes.add(board_mesh(k + 1, &ale))),
            pot: meshes.add(empty),
            glaze: materials.add(StandardMaterial {
                base_color_texture: Some(picture.clone()),
                // What has a light of its own is not given another (`smart_actors/body/firelight.rs`), and
                // these have that of the player's table (`light_it`).
                emissive_texture: Some(picture),
                emissive: LinearRgba::rgb(1e-4, 1e-4, 1e-4),
                perceptual_roughness: 0.46,
                reflectance: 0.45,
                ..default()
            }),
        }
    }

    /// A pot with so much in it, as one sees it over a table.
    pub(crate) fn with(&self, drink: Drink, full: f32) -> &Handle<Mesh> {
        let of_it = &self.filled[drink as usize];
        match full {
            x if x <= 0.15 => &self.pot,
            x if x <= 2.0 => &of_it[2],
            x if x <= 4.0 => &of_it[1],
            _ => &of_it[0],
        }
    }

    pub(crate) fn board(&self, pots: usize) -> &Handle<Mesh> {
        &self.boards[pots.clamp(1, ON_A_BOARD) - 1]
    }
}
