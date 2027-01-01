//! The bodies of the town in their clothes (`features/figurerna.md` F2 and F3).
//!
//! `scripts/figures/build_bodies.py` models seven classes of dress for women and men, grown, under
//! twelve and stout, in three details, and packs them into `assets/figures/bodies.bin`. One skinned mesh per person hangs on
//! the joints of [`BodyRig`], which are the entities the limbs used to be: everything that poses a
//! figure still turns the same transforms. A person's own colours are a number, read by
//! `shaders/clothes.wgsl`, so the whole town shares fourteen materials, and all of them lie in one
//! group on the graphics card.

use super::*;
use crate::materials::{Layer, Over};
use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    math::Affine3A,
    mesh::{
        morph::MeshMorphWeights,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    pbr::MaterialExtension,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::sync::{LazyLock, OnceLock};

static PACK: &[u8] = include_bytes!("../../../assets/figures/bodies.bin");
const MAGIC: &[u8] = b"BODIES\x03\0";
/// Two builds of seven classes in three details, for each of the three shapes. Then the two hands
/// in two details, and the two doing each thing in [`Doing`].
const BODIES: usize = 7 * 2 * 3;
const SHAPES: usize = 3;
const BLOCKS: usize = SHAPES * BODIES + 4 + 2 * 6;
/// The sitters with the broadest faces. They have bodies to match.
const BROAD: [usize; 3] = [7, 14, 18];
const METRES: f32 = 1e-3 / 30.0;
/// How many ways of dressing there are in each class, and how many of them for the small and the stout.
/// Those who sit at their work have the first.
const CUTS: usize = 6;
const FEW: usize = 3;
/// What some wear and others do not, in the order of `OPTIONS` in clothes.py.
const OPTIONS: usize = 10;
const ALWAYS: usize = 0;
const SLEEVES: usize = 1;
const OTHERS: usize = 2;
const APRON: usize = 3;
const CAPE: usize = 4;
const COLLAR: usize = 5;
/// How far out from the body the arms were modelled.
const RAISED: f32 = 0.55;
/// Where the belt lies, over the root of the figure.
pub(super) const BELT_Y: f32 = 0.045;
/// The region of a vertex, its low three bits: its colour is as painted, the coat's or the legs'.
/// There are the skin's, the linen's and the nape's too.
const PLAIN: u8 = 0;
const DYE_A: u8 = 1;
const DYE_B: u8 = 2;

/// A body shows its folds and its shoes out to here, and its shape out to there.
const NEAR_M: f32 = 14.0;
const MID_M: f32 = 40.0;
/// How many may take a new shape in one frame.
const AT_ONCE: usize = 8;

/// Parts of a mesh, in the order of `PIECES` in clothes.py.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Piece {
    Trunk,
    LeftArm,
    RightArm,
    Skirt,
    LeftLeg,
    RightLeg,
    RightShin,
}

impl Piece {
    fn of(kind: u8) -> Self {
        match kind >> 3 {
            0 => Self::Trunk,
            1 => Self::LeftArm,
            2 => Self::RightArm,
            3 => Self::Skirt,
            4 => Self::LeftLeg,
            5 => Self::RightLeg,
            _ => Self::RightShin,
        }
    }
}

/// The few who are not dressed like the rest of their class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tailoring {
    Plain,
    /// Works sitting: the cloth below the belt goes with the legs and lies on them.
    Seated,
    /// Sits too, and has a peg below the right knee.
    Peg,
    /// Under twelve: no waist, and the coat to the knee.
    Child,
    /// Round before and broad behind.
    Stout,
}

impl Tailoring {
    const ALL: [Self; 5] = [
        Self::Plain,
        Self::Seated,
        Self::Peg,
        Self::Child,
        Self::Stout,
    ];

    /// The cut for somebody on their feet.
    pub(super) fn of(look: &AppearanceSnapshot) -> Self {
        if matches!(look.face_age, FaceAge::SmallChild | FaceAge::Child) {
            Self::Child
        } else if is_stout(look) {
            Self::Stout
        } else {
            Self::Plain
        }
    }

    fn cuts(self) -> usize {
        match self {
            Self::Plain => CUTS,
            Self::Seated | Self::Peg => 1,
            Self::Child | Self::Stout => FEW,
        }
    }

    /// Which of the modelled shapes it is cut from.
    fn shape(self) -> usize {
        match self {
            Self::Plain | Self::Seated | Self::Peg => 0,
            Self::Child => 1,
            Self::Stout => 2,
        }
    }
}

/// Whoever has a broad face is broad all over.
pub(super) fn is_stout(look: &AppearanceSnapshot) -> bool {
    BROAD.contains(&face_index(look))
}

/// Which of the bodies a person has.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BodyForm {
    class: usize,
    male: bool,
    pub(super) tailoring: Tailoring,
    /// Which of the ways of dressing in this class. Everybody has their own for good.
    cut: usize,
    pub(super) detail: heads::Detail,
}

impl BodyForm {
    fn of(appearance: &AppearanceSnapshot, tailoring: Tailoring) -> Self {
        Self {
            class: class_index(appearance.outfit),
            male: appearance.build == Build::Male,
            tailoring,
            // This salt gives Renna the cape under her stole, and Tobin rolled sleeves for the cuffs
            // he wears over them.
            cut: draw(appearance, 0x0019_660D, tailoring.cuts()),
            detail: heads::Detail::Mid,
        }
    }

    /// Among the bodies of one shape.
    fn body(self) -> usize {
        (self.class * 2 + usize::from(self.male)) * 3 + self.detail as usize
    }

    fn block(self) -> usize {
        self.tailoring.shape() * BODIES + self.body()
    }

    /// Among everything that is sewn: every cut of every tailoring.
    fn garment(self) -> usize {
        let earlier = Tailoring::ALL
            .into_iter()
            .take_while(|&tailoring| tailoring != self.tailoring)
            .map(Tailoring::cuts)
            .sum::<usize>();
        (earlier + self.cut) * BODIES + self.body()
    }

    fn is_long(self) -> bool {
        match self.class {
            0 | 5 => true,
            4 => false,
            _ => !self.male,
        }
    }
}

/// Whose skirts reach the shins. They take shorter steps.
pub(super) fn is_long(appearance: &AppearanceSnapshot) -> bool {
    BodyForm::of(appearance, Tailoring::Plain).is_long()
}

/// Which of the six ways in which a grown person of their class dresses is theirs.
pub(super) fn cut(appearance: &AppearanceSnapshot) -> Option<usize> {
    let tailoring = Tailoring::of(appearance);
    (tailoring == Tailoring::Plain).then(|| BodyForm::of(appearance, tailoring).cut)
}

/// Whether a cape or a broad collar lies over their shoulders, on top of what hangs from the head.
pub(super) fn covers_shoulders(appearance: &AppearanceSnapshot) -> bool {
    let cut = Cut::of(BodyForm::of(appearance, Tailoring::of(appearance)));
    cut.wears(CAPE) || cut.wears(COLLAR)
}

/// One of `count` things for each person, for good and the same in every run. The few with a dress
/// of their own have the first of everything. The salt keeps their choices apart.
pub(super) fn draw(appearance: &AppearanceSnapshot, salt: u32, count: usize) -> usize {
    if appearance.bespoke.is_some() {
        return 0;
    }
    (appearance.palette_seed.wrapping_mul(salt) >> 20) as usize % count
}

/// The linen of a shirt, a collar, and a cap or kerchief.
fn linen(appearance: &AppearanceSnapshot) -> usize {
    FIRST_LINEN + draw(appearance, 0x85EB_CA6B, LINEN.len())
}

// ---------------------------------------------------------------------------
// Dyes
// ---------------------------------------------------------------------------

/// Cloth in the colours of madder, woad, weld, walnut and undyed wool, all of it worn and washed.
/// The sun and the tone curve of the game draw colours out, so these are greyer than they look.
/// The first of a pair is the tunic or bodice, the second the hose, the skirt or the cape.
type Dye = [u8; 3];
const COATS: [[Dye; 8]; 7] = [
    // Cleric
    [
        [52, 49, 48],
        [63, 59, 54],
        [47, 47, 50],
        [75, 71, 65],
        [54, 45, 42],
        [50, 52, 49],
        [68, 63, 60],
        [41, 40, 40],
    ],
    // Merchant
    [
        [91, 65, 58],
        [74, 81, 88],
        [104, 89, 66],
        [85, 90, 74],
        [81, 57, 59],
        [67, 76, 77],
        [110, 96, 81],
        [76, 67, 75],
    ],
    // Craftsman
    [
        [92, 84, 70],
        [81, 85, 78],
        [96, 80, 67],
        [76, 80, 84],
        [107, 99, 84],
        [84, 72, 65],
        [71, 75, 69],
        [97, 91, 85],
    ],
    // Laborer
    [
        [97, 87, 74],
        [86, 84, 78],
        [106, 97, 82],
        [80, 78, 71],
        [88, 77, 67],
        [80, 83, 83],
        [113, 105, 93],
        [82, 73, 66],
    ],
    // Watch
    [
        [84, 88, 95],
        [78, 82, 88],
        [92, 94, 100],
        [85, 86, 88],
        [81, 86, 95],
        [89, 90, 94],
        [76, 80, 88],
        [92, 92, 96],
    ],
    // Notable
    [
        [78, 53, 53],
        [52, 58, 70],
        [68, 55, 64],
        [59, 68, 62],
        [94, 76, 58],
        [56, 46, 50],
        [50, 62, 68],
        [77, 62, 55],
    ],
    // Poor
    [
        [89, 83, 74],
        [78, 74, 70],
        [96, 89, 78],
        [72, 70, 64],
        [82, 75, 68],
        [94, 90, 86],
        [68, 64, 60],
        [85, 81, 76],
    ],
];
const LEGS: [[Dye; 4]; 7] = [
    [[81, 75, 67], [69, 66, 63], [89, 84, 77], [61, 58, 57]],
    [[71, 77, 85], [71, 67, 61], [60, 63, 62], [89, 76, 66]],
    [[71, 68, 65], [65, 69, 74], [81, 75, 66], [57, 56, 55]],
    [[84, 86, 84], [72, 68, 64], [68, 72, 76], [88, 82, 73]],
    [[64, 60, 57], [59, 60, 62], [70, 66, 62], [53, 52, 52]],
    [[53, 54, 60], [61, 50, 50], [48, 50, 48], [71, 65, 59]],
    [[71, 67, 61], [65, 64, 60], [79, 74, 67], [59, 56, 54]],
];
/// The three majors keep the colours they have always worn, washed as everybody else's: known
/// across a square, but no brighter than cloth gets.
const SVEN: Dye = [69, 80, 90];
const CONNY: Dye = [72, 91, 95];
const ILSE: Dye = [102, 73, 65];

/// What hats are made of: linen from the wash, wool, and felt. Whoever wears one has a dye of their own.
const LINEN: [Dye; 4] = [
    [158, 148, 128],
    [140, 130, 110],
    [168, 161, 145],
    [128, 120, 105],
];
const WOOL: [Dye; 6] = [
    [77, 69, 61],
    [61, 71, 82],
    [92, 64, 51],
    [69, 77, 56],
    [51, 48, 48],
    [102, 87, 66],
];
const FELT: [Dye; 5] = [
    [43, 40, 36],
    [69, 59, 48],
    [84, 74, 61],
    [54, 56, 48],
    [38, 38, 43],
];

const COLOURS: usize = 192;
const FIRST_LEGS: usize = 7 * 8;
const FIRST_MAJOR: usize = FIRST_LEGS + 7 * 4;
const FIRST_SKIN: usize = FIRST_MAJOR + 3;
const FIRST_LINEN: usize = FIRST_SKIN + FACE_COUNT;
const FIRST_WOOL: usize = FIRST_LINEN + LINEN.len();
const FIRST_FELT: usize = FIRST_WOOL + WOOL.len();
/// The nape of each sitter. How far it lies after the skin the shader knows (clothes.wgsl).
const FIRST_NAPE: usize = FIRST_FELT + FELT.len();
/// What the neck in the collar is painted with, beside that grey (`NAPE` in skin_paint.py).
const NAPE: [f32; 3] = [0.993, 0.948, 0.885];
/// The grey that stands for undyed cloth in the pictures (`NEUTRAL` in cloth_paint.py).
const NEUTRAL: u8 = 182;

/// The colour of somebody's sleeve.
pub(super) fn coat(appearance: &AppearanceSnapshot) -> Color {
    let [r, g, b] = match appearance.bespoke.as_deref() {
        Some("sven") => SVEN,
        Some("conny") => CONNY,
        Some("ilse") => ILSE,
        _ => COATS[class_index(appearance.outfit)][tint_index(appearance.palette_seed)],
    };
    Color::srgb_u8(r, g, b)
}

/// Coat, legs, skin and linen of one person, eight bits each.
pub(super) fn dyes(appearance: &AppearanceSnapshot) -> MeshTag {
    let class = class_index(appearance.outfit);
    let coat = match appearance.bespoke.as_deref() {
        Some("sven") => FIRST_MAJOR,
        Some("conny") => FIRST_MAJOR + 1,
        Some("ilse") => FIRST_MAJOR + 2,
        _ => class * 8 + tint_index(appearance.palette_seed),
    };
    let legs = FIRST_LEGS + class * 4 + hose_index(appearance.palette_seed);
    let skin = FIRST_SKIN + face_index(appearance);
    MeshTag((coat | legs << 8 | skin << 16 | linen(appearance) << 24) as u32)
}

/// The one dye of a hat. The majors wear the first of its kind, the same as ever.
pub(super) fn hat_dye(hat: heads::Hat, appearance: &AppearanceSnapshot) -> MeshTag {
    use heads::Hat::*;
    let of = |first: usize, dyes: &[Dye]| first + draw(appearance, 0xC2B2_AE3D, dyes.len());
    MeshTag(match hat {
        Coif | Knotted | Wrapped | Veil => linen(appearance),
        Hood | Rolled => of(FIRST_WOOL, &WOOL),
        Brim => of(FIRST_FELT, &FELT),
        Kettle | Straw => 0,
    } as u32)
}

/// Every dye and every sitter's skin, over the neutral grey they are painted on.
#[derive(ShaderType, Reflect, Debug, Clone)]
struct Palette {
    colours: [Vec4; COLOURS],
}

/// What to lay over the neutral grey of a picture for this colour to come out.
pub(super) fn undyed(colour: Color) -> Color {
    let neutral = Color::srgb_u8(NEUTRAL, NEUTRAL, NEUTRAL).to_linear().red;
    let c = colour.to_linear();
    Color::linear_rgb(c.red / neutral, c.green / neutral, c.blue / neutral)
}

impl Default for Palette {
    fn default() -> Self {
        let over = |colour: Color| {
            let c = undyed(colour).to_linear();
            Vec4::new(c.red, c.green, c.blue, 1.0)
        };
        let dye = |[r, g, b]: Dye| over(Color::srgb_u8(r, g, b));
        let mut colours = [Vec4::ONE; COLOURS];
        let cloth = COATS
            .as_flattened()
            .iter()
            .chain(LEGS.as_flattened())
            .chain([&SVEN, &CONNY, &ILSE]);
        for (slot, &colour) in colours.iter_mut().zip(cloth) {
            *slot = dye(colour);
        }
        for (portrait, slot) in colours[FIRST_SKIN..][..FACE_COUNT].iter_mut().enumerate() {
            *slot = over(bare_skin(portrait));
        }
        let painted =
            Color::srgb_from_array(NAPE.map(|k| k * f32::from(NEUTRAL) / 255.0)).to_linear();
        for (tone, slot) in FACE_NAPE_TONES.iter().zip(&mut colours[FIRST_NAPE..]) {
            let tone = Color::srgb_from_array(*tone).to_linear();
            *slot = Vec4::new(
                tone.red / painted.red,
                tone.green / painted.green,
                tone.blue / painted.blue,
                1.0,
            );
        }
        let hats = LINEN.iter().chain(&WOOL).chain(&FELT);
        for (slot, &colour) in colours[FIRST_LINEN..].iter_mut().zip(hats) {
            *slot = dye(colour);
        }
        Self { colours }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(100, Palette, binding_array(111))]
#[bindless(index_table(range(100..101), binding(110)))]
pub(crate) struct Dyed {
    palette: Palette,
}

impl From<&Dyed> for Palette {
    fn from(own: &Dyed) -> Self {
        own.palette.clone()
    }
}

impl MaterialExtension for Dyed {
    fn fragment_shader() -> ShaderRef {
        "shaders/clothes.wgsl".into()
    }
}

impl Layer for Dyed {
    /// For measuring only, with `CATHEDRAL_OWN_CLOTHES=1`.
    fn alone() -> bool {
        static ASKED: OnceLock<bool> = OnceLock::new();
        *ASKED.get_or_init(|| std::env::var_os("CATHEDRAL_OWN_CLOTHES").is_some())
    }
}

pub(crate) type ClothesMaterial = Over<Dyed>;

// ---------------------------------------------------------------------------
// The pack
// ---------------------------------------------------------------------------

fn word(at: usize) -> usize {
    u32::from_le_bytes(PACK[at..at + 4].try_into().unwrap()) as usize
}

fn at_block(block: usize) -> usize {
    word(MAGIC.len() + 4 + 4 * block)
}

/// One vertex of a clothed body, in metres from the root of the figure.
#[derive(Debug, Clone, Copy)]
pub(super) struct Vertex {
    pub(super) at: Vec3,
    normal: Vec3,
    kind: u8,
    uv: Vec2,
    joints: [u16; 4],
    pub(super) weights: [f32; 4],
}

impl Vertex {
    fn read(b: &[u8]) -> Self {
        Self {
            at: point(b),
            normal: direction(b),
            kind: b[9],
            uv: Vec2::from(
                [10, 12].map(|k| f32::from(u16::from_le_bytes([b[k], b[k + 1]])) / 65535.0),
            ),
            joints: [14, 15, 16, 17].map(|k| u16::from(b[k])),
            weights: [18, 19, 20, 21].map(|k| f32::from(b[k]) / 255.0),
        }
    }

    pub(super) fn piece(&self) -> Piece {
        Piece::of(self.kind)
    }

    /// The skirt and what lies upon it.
    fn hangs_below_the_belt(&self) -> bool {
        let on_a_thigh = || {
            let thighs = [Joint::LeftThigh, Joint::RightThigh].map(|joint| joint as u16);
            (0..4).any(|k| thighs.contains(&self.joints[k]) && self.weights[k] > 0.0)
        };
        self.at.y < BELT_Y
            && (self.piece() == Piece::Skirt || self.piece() == Piece::Trunk && on_a_thigh())
    }

    /// Hang it on the four of these joints that count for most.
    fn hang(&mut self, mut parts: [(Joint, f32); 5]) {
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        let sum: f32 = parts[..4].iter().map(|p| p.1).sum();
        for k in 0..4 {
            self.joints[k] = parts[k].0 as u16;
            self.weights[k] = parts[k].1 / sum;
        }
    }

    /// Under a cape the upper arm is thinner than it would be, where no one sees it, so that it does
    /// not come through when it moves (`slimmer` in clothes.py).
    fn slim(&mut self) {
        let side = self.at.x.signum();
        let root = Vec3::new(side * SHOULDER_X, SHOULDER_ROOT_Y, 0.0);
        let down = Vec3::new(side * RAISED.sin(), -RAISED.cos(), 0.0);
        let s = (self.at - root).dot(down);
        let axis = root + s * down;
        let hidden = smoothstep(0.0, 0.070, s) * (1.0 - smoothstep(0.190, 0.290, s));
        self.at = axis + (self.at - axis) * (1.0 - 0.40 * hidden);
    }

    /// The chest under a cape is thinner as well, from a little over the hem of that up to the neck
    /// (`tucked` in clothes.py).
    fn tuck(&mut self, hem: f32) {
        if self.piece() == Piece::Trunk && self.kind & 7 == DYE_A {
            let y = self.at.y;
            let neck = 1.0 - smoothstep(0.440, 0.500, y);
            let hidden = smoothstep(hem + 0.030, hem + 0.090, y) * neck;
            let out = self.at.with_y(0.0).normalize_or_zero();
            self.at -= out * 0.022 * hidden;
        }
    }

    /// How the cloth of a skirt goes with the legs beneath it (`skirt_weights` in clothes.py).
    fn swing(&mut self, long: bool) {
        let Vec3 { x, y, .. } = self.at;
        let t = ((BELT_Y - y) / (BELT_Y + 0.440)).clamp(0.0, 1.0);
        let pushed = if long { 0.80 } else { 0.62 } * smoothstep(0.0, 0.85, t);
        // The wearer's left is at -X.
        let left = 1.0 - smoothstep(-0.095, 0.095, x);
        let knee = HIP_Y + KNEE_Y;
        let low =
            if long { 0.72 } else { 0.45 } * (1.0 - smoothstep(knee - 0.200, knee + 0.060, y));
        self.hang([
            (Joint::Skirt, 1.0 - pushed),
            (Joint::LeftThigh, pushed * left * (1.0 - low)),
            (Joint::RightThigh, pushed * (1.0 - left) * (1.0 - low)),
            (Joint::LeftShin, pushed * left * low),
            (Joint::RightShin, pushed * (1.0 - left) * low),
        ]);
    }
}

fn corners(bytes: &[u8]) -> Vec<u16> {
    bytes
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect()
}

fn point(b: &[u8]) -> Vec3 {
    Vec3::from([0, 2, 4].map(|k| f32::from(i16::from_le_bytes([b[k], b[k + 1]])) * METRES))
}

fn direction(b: &[u8]) -> Vec3 {
    Vec3::from([6, 7, 8].map(|k| f32::from(b[k] as i8))).normalize_or(Vec3::Y)
}

/// How a skirt hangs otherwise than it was modelled, so that no two cuts of a class have the same folds
/// (`FALLS` in clothes.py). Angles go round from the front towards the wearer's left.
#[derive(Debug, Clone, Copy)]
struct Fall {
    /// How far its folds are drawn round, and towards where.
    draw: f32,
    toward: f32,
    /// New folds: how many, how deep and where the first lies.
    count: f32,
    depth: f32,
    first: f32,
    /// How full it is behind, and how much wider all round.
    back: f32,
    flare: f32,
    /// How high it is hitched up, and at which hip.
    lift: f32,
    hip: f32,
}

impl Fall {
    /// How many bytes it has in the file.
    const SIZE: usize = 9;

    fn read(b: &[u8]) -> Self {
        let [draw, toward, count, depth, first, back, flare, lift, hip] =
            std::array::from_fn(|k| f32::from(b[k] as i8));
        Self {
            draw: draw / 100.0,
            toward: toward / 20.0,
            count,
            depth: depth / 1000.0,
            first: first / 20.0,
            back: back / 1000.0,
            flare: flare / 1000.0,
            lift: lift / 1000.0,
            hip: hip / 20.0,
        }
    }

    /// Nothing else than what was modelled.
    fn is_plain(self) -> bool {
        self.draw == 0.0 && self.depth == 0.0 && self.lift == 0.0
    }

    /// At a turn round the skirt and a height: how far the cloth goes round, out and up. The hem is
    /// at `hem` (`drape` in clothes.py).
    fn at(self, turn: f32, y: f32, hem: f32) -> Vec3 {
        let t = ((BELT_Y - y) / (BELT_Y - hem)).clamp(0.0, 1.1);
        let pull = (turn - self.toward).sin() + 0.35 * (2.0 * turn + self.toward).sin();
        let shift = self.draw * smoothstep(0.05, 0.9, t) * pull;
        let now = turn + shift;
        // Rounded ridges, and narrower valleys between them.
        let round = (self.count * now + self.first) / 2.0 + 0.3 * (2.0 * now + self.toward).sin();
        let wave = 2.0 * round.sin().abs().powf(1.2) - 1.0;
        let from_hip = (now - self.hip + PI).rem_euclid(TAU) - PI;
        let hitched = self.lift * (-(from_hip / 0.62).powi(2)).exp();
        let out = smoothstep(0.04, 0.34, t)
            * t
            * (self.depth * (0.4 + wave)
                + self.back * smoothstep(0.1, 1.0, -now.cos())
                + self.flare
                + 0.28 * hitched * (1.0 + (7.0 * now + 9.0 * t).sin()));
        // The hands hang at the sides of whatever it is, and have as much room as before.
        let hands = smoothstep(0.50, 0.85, now.sin().abs()) * smoothstep(-0.470, -0.380, y);
        let out = if out > 0.0 { out * (1.0 - hands) } else { out };
        // A fold that stands out takes its piece of the hem up with it.
        Vec3::new(shift, out, hitched * t.powf(1.6) + 0.35 * out * t)
    }

    /// Hang a corner of the cloth so, and turn its normal with the sides of a little field round it
    /// (`let_fall` in clothes.py).
    fn lay(self, v: &mut Vertex, hem: f32) {
        // The wearer's left is at -X and their front at -Z.
        let (x, y, front) = (-v.at.x, v.at.y, -v.at.z);
        let (r, turn) = (x.hypot(front), x.atan2(front));
        // The lid over the lining has its middle where no cloth is.
        let thin = smoothstep(0.040, 0.130, r);
        let here = self.at(turn, y, hem);
        let by_turn = (self.at(turn + 0.01, y, hem) - here) / 0.01 * thin;
        let by_y = (self.at(turn, y + 0.002, hem) - here) / 0.002 * thin;
        let here = here * thin;
        let (now, far) = (turn + here.x, r + here.y);
        v.at = Vec3::new(-far * now.sin(), y + here.z, -far * now.cos());
        // Out, round and up, before and after.
        let (nx, nf) = (-v.normal.x, -v.normal.z);
        let n = Vec3::new(
            nx * turn.sin() + nf * turn.cos(),
            nx * turn.cos() - nf * turn.sin(),
            v.normal.y,
        );
        let r = r.max(0.001);
        let a = Vec3::X;
        let b = Vec3::new(by_turn.y / r, far * (1.0 + by_turn.x) / r, by_turn.z / r);
        let c = Vec3::new(by_y.y, far * by_y.x, 1.0 + by_y.z);
        let n = (n.x * b.cross(c) + n.y * c.cross(a) + n.z * a.cross(b)).normalize_or(Vec3::Y);
        v.normal = Vec3::new(
            -(n.x * now.sin() + n.y * now.cos()),
            n.z,
            -(n.x * now.cos() - n.y * now.sin()),
        );
    }
}

/// One way of dressing (`WORN` in clothes.py): a bit for each of the options, how long the skirt is
/// beside the one that was modelled, a bit for each thing that takes the other of its colours, and how
/// the skirt falls.
#[derive(Debug, Clone, Copy)]
struct Cut {
    worn: u16,
    length: f32,
    swapped: u8,
    long: bool,
    fall: Fall,
}

impl Cut {
    fn of(form: BodyForm) -> Self {
        let row = (form.class * 2 + usize::from(form.male)) * CUTS + form.cut;
        const ROW: usize = (4 + Fall::SIZE).next_multiple_of(4);
        let b = &PACK[at_block(BLOCKS) + ROW * row..][..ROW];
        Self {
            worn: u16::from_le_bytes([b[0], b[1]]),
            length: f32::from(b[2]) / 100.0,
            swapped: b[3],
            long: form.is_long(),
            fall: Fall::read(&b[4..]),
        }
    }

    fn wears(self, option: usize) -> bool {
        self.worn >> option & 1 != 0
    }

    /// A vertex of one of the options, as this cut has it.
    fn sew(self, option: usize, mut v: Vertex) -> Vertex {
        let swaps = |what: u8| self.swapped >> what & 1 != 0;
        let other = match option {
            SLEEVES | OTHERS => swaps(0) && matches!(v.piece(), Piece::LeftArm | Piece::RightArm),
            ALWAYS => swaps(1) && v.piece() == Piece::Skirt,
            CAPE => swaps(2),
            COLLAR => swaps(3),
            _ => false,
        };
        if other {
            let region = match v.kind & 7 {
                DYE_A => DYE_B,
                DYE_B => DYE_A,
                _ if option == COLLAR => DYE_B,
                as_painted => as_painted,
            };
            v.kind = v.kind & !7 | region;
        }
        if matches!(option, SLEEVES | OTHERS)
            && self.wears(CAPE)
            && matches!(v.piece(), Piece::LeftArm | Piece::RightArm)
        {
            v.slim();
        }
        if matches!(option, ALWAYS | APRON) && v.piece() == Piece::Skirt && v.at.y < BELT_Y {
            v.at.y = BELT_Y + (v.at.y - BELT_Y) * self.length;
            v.normal = (v.normal / Vec3::new(1.0, self.length, 1.0)).normalize_or(Vec3::Y);
            v.swing(self.long);
        }
        v
    }
}

/// The vertices and triangles of a body, cut for whoever wears it.
pub(super) fn tailor(form: BodyForm) -> (Vec<Vertex>, Vec<u16>) {
    const STRIDE: usize = 22;
    const HEAD: usize = 8 + 2 * OPTIONS;
    let at = at_block(form.block());
    let (count, indices) = (word(at), word(at + 4));
    let of_each = corners(&PACK[at + 8..][..2 * OPTIONS]);
    let points = &PACK[at + HEAD..][..count * STRIDE];
    let everything = corners(&PACK[at + HEAD + count * STRIDE..][..indices * 2]);
    let cut = Cut::of(form);
    let mut vertices = Vec::with_capacity(count);
    let mut triangles = Vec::with_capacity(indices);
    let mut place = vec![u16::MAX; count];
    let mut rest = &everything[..];
    let (mut coat, mut hem) = (0, f32::MAX);
    for (option, &triangles_of_it) in of_each.iter().enumerate() {
        let (mine, others) = rest.split_at(3 * usize::from(triangles_of_it));
        rest = others;
        if !cut.wears(option) {
            continue;
        }
        let first = vertices.len();
        for k in mine.iter().map(|&k| usize::from(k)) {
            if place[k] == u16::MAX {
                place[k] = vertices.len() as u16;
                vertices.push(cut.sew(option, Vertex::read(&points[k * STRIDE..][..STRIDE])));
            }
            triangles.push(place[k]);
        }
        match option {
            ALWAYS => coat = vertices.len(),
            CAPE => {
                let cape = vertices[first..].iter();
                hem = cape.map(|v| v.at.y).fold(hem, f32::min);
            }
            _ => {}
        }
    }
    if cut.wears(CAPE) {
        vertices[..coat].iter_mut().for_each(|v| v.tuck(hem));
    }
    let hem = vertices
        .iter()
        .filter(|v| v.piece() == Piece::Skirt && v.kind & 7 != PLAIN)
        .map(|v| v.at.y)
        .fold(f32::MAX, f32::min);
    if matches!(form.tailoring, Tailoring::Seated | Tailoring::Peg) {
        vertices.iter_mut().for_each(|v| sit(v, hem));
    } else if !cut.fall.is_plain() {
        // What lies upon the skirt goes with it: an apron, a pouch, the ends of a cord or a sash.
        let hangs = vertices.iter_mut().filter(|v| v.hangs_below_the_belt());
        hangs.for_each(|v| {
            cut.fall.lay(v, hem);
            v.swing(cut.long);
        });
    }
    if form.tailoring == Tailoring::Peg {
        triangles = triangles
            .chunks_exact(3)
            .filter(|t| vertices[usize::from(t[0])].piece() != Piece::RightShin)
            .flatten()
            .copied()
            .collect();
    }
    (vertices, triangles)
}

/// Lay the cloth below the belt on the legs, as `seat` in clothes.py does. An apron lies on the
/// skirt, and on the thighs where that ends.
fn sit(v: &mut Vertex, hem: f32) {
    if v.piece() != Piece::Skirt {
        return;
    }
    let y = v.at.y;
    let over = v.kind & 7 == PLAIN && y > hem + 0.020;
    let deep = if over { 0.102 } else { 0.088 };
    // Over the outside of the thighs it falls away as they do; between them it spans.
    let out = ((v.at.x.abs() - HIP_X) / 0.085).clamp(0.0, 1.0);
    let deep = deep * (1.0 - 0.93 * out * out).sqrt();
    // Pressed flat, but in order: what lay outside stays outside.
    let press = |v: f32, edge: f32, give: f32| {
        v.signum() * (v.abs().min(edge) + give * (v.abs() - edge).max(0.0))
    };
    let down = 1.0 - smoothstep(BELT_Y - 0.120, BELT_Y, y);
    v.at.z += (press(v.at.z, deep, 0.12) - v.at.z) * down;
    v.at.x += (press(v.at.x, 0.180, 0.3) - v.at.x) * down;
    let cloth = 1.0 - smoothstep(BELT_Y - 0.090, BELT_Y - 0.005, y);
    // The wearer's left is at -X.
    let left = 1.0 - smoothstep(-0.095, 0.095, v.at.x);
    let knee = HIP_Y + KNEE_Y;
    let low = 1.0 - smoothstep(knee - 0.060, knee + 0.060, y);
    v.hang([
        (Joint::Skirt, 1.0 - cloth),
        (Joint::LeftThigh, cloth * left * (1.0 - low)),
        (Joint::RightThigh, cloth * (1.0 - left) * (1.0 - low)),
        (Joint::LeftShin, cloth * left * low),
        (Joint::RightShin, cloth * (1.0 - left) * low),
    ]);
}

/// The joints a body hangs on, in the order of `JOINTS` in clothes.py.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Joint {
    Pelvis,
    Torso,
    LeftUpperArm,
    RightUpperArm,
    LeftForearm,
    RightForearm,
    LeftThigh,
    RightThigh,
    LeftShin,
    RightShin,
    LeftFoot,
    RightFoot,
    Skirt,
    Neck,
}

const JOINTS: [Joint; 14] = [
    Joint::Pelvis,
    Joint::Torso,
    Joint::LeftUpperArm,
    Joint::RightUpperArm,
    Joint::LeftForearm,
    Joint::RightForearm,
    Joint::LeftThigh,
    Joint::RightThigh,
    Joint::LeftShin,
    Joint::RightShin,
    Joint::LeftFoot,
    Joint::RightFoot,
    Joint::Skirt,
    Joint::Neck,
];

impl Joint {
    fn entity(self, rig: &BodyRig) -> Entity {
        match self {
            Self::Pelvis => rig.pelvis,
            Self::Torso => rig.torso,
            Self::LeftUpperArm => rig.left_upper_arm,
            Self::RightUpperArm => rig.right_upper_arm,
            Self::LeftForearm => rig.left_forearm,
            Self::RightForearm => rig.right_forearm,
            Self::LeftThigh => rig.left_thigh,
            Self::RightThigh => rig.right_thigh,
            Self::LeftShin => rig.left_shin,
            Self::RightShin => rig.right_shin,
            Self::LeftFoot => rig.feet[0],
            Self::RightFoot => rig.feet[1],
            Self::Skirt => rig.skirt,
            Self::Neck => rig.neck,
        }
    }

    /// Where the joint stood when the body was modelled: the limbs straight, the arms raised.
    fn bind(self) -> Affine3A {
        let at = |x: f32, y: f32| Affine3A::from_translation(Vec3::new(x, y, 0.0));
        let arm = |side: f32| {
            at(side * SHOULDER_X, SHOULDER_ROOT_Y) * Affine3A::from_rotation_z(side * RAISED)
        };
        match self {
            Self::Pelvis | Self::Skirt => Affine3A::IDENTITY,
            Self::Torso | Self::Neck => at(0.0, TORSO_JOINT_Y),
            Self::LeftUpperArm => arm(-1.0),
            Self::RightUpperArm => arm(1.0),
            Self::LeftForearm => arm(-1.0) * at(0.0, ELBOW_Y),
            Self::RightForearm => arm(1.0) * at(0.0, ELBOW_Y),
            Self::LeftThigh => at(-HIP_X, HIP_Y),
            Self::RightThigh => at(HIP_X, HIP_Y),
            Self::LeftShin => at(-HIP_X, HIP_Y + KNEE_Y),
            Self::RightShin => at(HIP_X, HIP_Y + KNEE_Y),
            Self::LeftFoot => at(-HIP_X, HIP_Y + KNEE_Y + ANKLE_Y),
            Self::RightFoot => at(HIP_X, HIP_Y + KNEE_Y + ANKLE_Y),
        }
    }
}

fn dress_mesh(form: BodyForm) -> Mesh {
    let (vertices, triangles) = tailor(form);
    let joints: Vec<[u16; 4]> = vertices.iter().map(|v| v.joints).collect();
    // Nobody reads these again once the card has them, and there are many.
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_indices(Indices::U16(triangles))
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vertices.iter().map(|v| v.at.to_array()).collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vertices
            .iter()
            .map(|v| v.normal.to_array())
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vertices.iter().map(|v| v.uv.to_array()).collect::<Vec<_>>(),
    )
    // Which dye: none, the coat's, the legs', the skin's, the linen's or the nape's.
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_1,
        vertices
            .iter()
            .map(|v| [f32::from(v.kind & 7), 0.0])
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(joints),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_WEIGHT,
        vertices.iter().map(|v| v.weights).collect::<Vec<_>>(),
    )
}

/// Lay a plain cuff in the cloth of the coat: its own picture coordinates run round and along
/// it, and the sleeve's part of the picture is no larger than this.
pub(super) fn in_sleeve_cloth(mesh: &mut Mesh) {
    // `BOXES["sleeve"]` in clothes.py, a little inside its edges, over 1024.
    const CORNER: Vec2 = Vec2::new(640.0, 560.0);
    const SIZE: Vec2 = Vec2::new(200.0, 120.0);
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    else {
        panic!("a cuff without picture coordinates")
    };
    let wide = uvs
        .iter()
        .map(|uv| Vec2::from(*uv))
        .fold(Vec2::splat(1e-3), Vec2::max);
    for uv in uvs.iter_mut() {
        *uv = ((CORNER + Vec2::from(*uv) / wide * SIZE) / 1024.0).to_array();
    }
    let dyed = vec![[1.0_f32, 0.0]; mesh.count_vertices()];
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, dyed);
}

/// What a hand can be busy with. The order is that of `BUSY` in hand.py.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Doing {
    /// The forefinger out.
    Scratching,
    /// A louse between the thumb and the forefinger.
    Pinching,
    /// Two fingers for an eyelid, and the thumb on the others.
    Blessing,
    /// Flat under a child.
    Holding,
    /// Shut round a shaft that lies across the palm.
    Gripping,
    /// Loosely round the other hand, a wrist or an arm.
    Clasping,
}

/// A hand at rest.
pub(super) fn hand_mesh(side: BodySide, far: bool) -> Mesh {
    shaped_hand(usize::from(far), side)
}

/// A hand with something to do. There is only the one detail: they are seen near by.
pub(super) fn busy_hand(doing: Doing, side: BodySide) -> Mesh {
    shaped_hand(2 + doing as usize, side)
}

/// A hand with its fingers, and the shade between them as vertex colours. The back of it looks
/// along +Z, and the thumb stands on the outside.
fn shaped_hand(shape: usize, side: BodySide) -> Mesh {
    const STRIDE: usize = 18;
    let at = at_block(SHAPES * BODIES + shape * 2 + usize::from(side == BodySide::Right));
    let (count, indices) = (word(at), word(at + 4));
    let points = &PACK[at + 8..][..count * STRIDE];
    let each = points.chunks_exact(STRIDE);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    // Joined to other models by `merge_meshes`, which takes wide indices.
    .with_inserted_indices(Indices::U32(
        corners(&PACK[at + 8 + count * STRIDE..][..indices * 2])
            .into_iter()
            .map(u32::from)
            .collect(),
    ))
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        each.clone()
            .map(|b| point(b).to_array())
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        each.clone()
            .map(|b| direction(b).to_array())
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        each.clone()
            .map(|b| [14, 16].map(|k| f32::from(u16::from_le_bytes([b[k], b[k + 1]])) / 65535.0))
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_COLOR,
        each.map(|b| [10, 11, 12, 13].map(|k| f32::from(b[k]) / 127.0))
            .collect::<Vec<_>>(),
    )
}

// ---------------------------------------------------------------------------
// Shared assets
// ---------------------------------------------------------------------------

/// The bodies, their pictures and the pose they were modelled in.
pub(super) struct Figures {
    meshes: Vec<Handle<Mesh>>,
    materials: Vec<Handle<ClothesMaterial>>,
    /// Cloth and iron, for the hats.
    hats: [Handle<ClothesMaterial>; 2],
    bind: Handle<SkinnedMeshInverseBindposes>,
    /// Near and further off, left and right.
    pub(super) hands: [[Handle<Mesh>; 2]; 2],
}

impl Figures {
    pub(super) fn new(
        assets: &AssetServer,
        meshes: &mut Assets<Mesh>,
        // A bare test has no renderer, and then nobody asks what the clothes look like.
        clothes: Option<ResMut<Assets<ClothesMaterial>>>,
        poses: Option<ResMut<Assets<SkinnedMeshInverseBindposes>>>,
    ) -> Self {
        assert_eq!(
            &PACK[..MAGIC.len()],
            MAGIC,
            "assets/figures/bodies.bin: git lfs pull?"
        );
        // The last block is the list of cuts.
        assert_eq!(word(MAGIC.len()), BLOCKS + 1);
        const CLASSES: [&str; 7] = [
            "cleric",
            "merchant",
            "craftsman",
            "laborer",
            "watch",
            "notable",
            "poor",
        ];
        const DETAILS: [heads::Detail; 3] =
            [heads::Detail::Near, heads::Detail::Mid, heads::Detail::Far];
        let mut bodies = Vec::new();
        // In the order of `BodyForm::garment`.
        for tailoring in Tailoring::ALL {
            for cut in 0..tailoring.cuts() {
                for class in 0..CLASSES.len() {
                    for male in [false, true] {
                        for detail in DETAILS {
                            bodies.push(meshes.add(dress_mesh(BodyForm {
                                class,
                                male,
                                tailoring,
                                cut,
                                detail,
                            })));
                        }
                    }
                }
            }
        }
        let (materials, hats) = clothes.map_or_else(
            || (vec![Handle::default(); CLASSES.len() * 2], default()),
            |mut clothes| {
                let drawn = picture(
                    assets,
                    "textures/npc/hats.ktx2".into(),
                    ImageAddressMode::ClampToEdge,
                );
                // Hats are open below, so both sides are drawn. Iron that mirrors more than this has
                // the whole sky in its brim, and is white with it.
                let hats = [
                    (Color::WHITE, 0.90, 0.50, 0.0),
                    (Color::srgb(0.88, 0.82, 0.76), 0.68, 0.25, 0.40),
                ]
                .map(|(base_color, roughness, reflectance, metallic)| {
                    clothes.add(ClothesMaterial::new(
                        StandardMaterial {
                            base_color,
                            base_color_texture: Some(drawn.clone()),
                            perceptual_roughness: roughness,
                            reflectance,
                            metallic,
                            double_sided: true,
                            cull_mode: None,
                            ..default()
                        },
                        Dyed::default(),
                    ))
                });
                let materials = CLASSES
                    .iter()
                    .flat_map(|class| ["f", "m"].map(|build| (class, build)))
                    .map(|(class, build)| {
                        clothes.add(ClothesMaterial::new(
                            StandardMaterial {
                                base_color_texture: Some(picture(
                                    assets,
                                    format!("textures/npc/clothes/{class}_{build}.ktx2"),
                                    ImageAddressMode::ClampToEdge,
                                )),
                                perceptual_roughness: 0.88,
                                reflectance: 0.24,
                                ..default()
                            },
                            Dyed::default(),
                        ))
                    })
                    .collect();
                info!(
                    "[figures] {} materials of clothes, {}",
                    clothes.len(),
                    if Dyed::alone() {
                        "each in a group of its own"
                    } else {
                        "in one group where the card can"
                    }
                );
                (materials, hats)
            },
        );
        let bind = poses.map_or_else(Handle::default, |mut poses| {
            let matrices: Vec<Mat4> = JOINTS
                .iter()
                .map(|j| Mat4::from(j.bind().inverse()))
                .collect();
            poses.add(SkinnedMeshInverseBindposes::from(matrices))
        });
        Self {
            meshes: bodies,
            materials,
            hats,
            bind,
            hands: [false, true].map(|far| {
                [BodySide::Left, BodySide::Right].map(|side| meshes.add(hand_mesh(side, far)))
            }),
        }
    }

    pub(super) fn mesh(&self, form: BodyForm) -> Handle<Mesh> {
        self.meshes[form.garment()].clone()
    }

    pub(super) fn material(&self, appearance: &AppearanceSnapshot) -> Handle<ClothesMaterial> {
        let male = appearance.build == Build::Male;
        self.materials[class_index(appearance.outfit) * 2 + usize::from(male)].clone()
    }

    pub(super) fn hat_material(&self, hat: heads::Hat) -> Handle<ClothesMaterial> {
        self.hats[usize::from(hat == heads::Hat::Kettle)].clone()
    }

    /// Everything the clothed body itself needs, on an entity right under the root.
    pub(super) fn body(
        &self,
        tailoring: Tailoring,
        appearance: &AppearanceSnapshot,
        rig: &BodyRig,
    ) -> impl Bundle + use<> {
        let form = BodyForm::of(appearance, tailoring);
        (
            form,
            Mesh3d(self.mesh(form)),
            MeshMaterial3d(self.material(appearance)),
            dyes(appearance),
            SkinnedMesh {
                inverse_bindposes: self.bind.clone(),
                joints: JOINTS.iter().map(|joint| joint.entity(rig)).collect(),
            },
            // Bevy would measure the mesh as modelled. This box holds whoever waves, sits, bows
            // or leans on a wall a stride and a half from where the simulation has them.
            Aabb {
                center: Vec3::ZERO.into(),
                half_extents: Vec3::new(1.6, 1.25, 1.6).into(),
            },
            NoAutoAabb,
        )
    }
}

/// Which point of a clothed back meets a wall when the body leans on it: height over the waist
/// and depth, for each shape, class and build. Whatever lies furthest back once the chest is tipped.
pub(super) fn shoulder(appearance: &AppearanceSnapshot, pitch: f32) -> Vec2 {
    /// One for each cut of each tailoring, class and build.
    static BACKS: [OnceLock<Vec<Vec2>>; (CUTS + 1 + 1 + 2 * FEW) * BODIES / 3] =
        [const { OnceLock::new() }; (CUTS + 1 + 1 + 2 * FEW) * BODIES / 3];
    let form = BodyForm {
        detail: heads::Detail::Near,
        ..BodyForm::of(appearance, Tailoring::of(appearance))
    };
    let back = BACKS[form.garment() / 3].get_or_init(|| {
        let (vertices, _) = tailor(form);
        vertices
            .iter()
            .filter(|v| v.at.z > 0.05 && v.share(Joint::Torso) > 0.90)
            .map(|v| Vec2::new(v.at.y - TORSO_JOINT_Y, v.at.z))
            .collect()
    });
    let chest = rest_pose(&figure_scales(appearance), 1.0).torso.scale;
    let (sin, cos) = pitch.sin_cos();
    let depth = |p: &Vec2| p.x * chest.y * sin + p.y * chest.z * cos;
    // The end of a linen thrown over the shoulder comes between.
    static LINEN: LazyLock<Vec<Vec2>> =
        LazyLock::new(|| heads::linen_on_the_back().iter().map(|p| p.yz()).collect());
    let linen: &[Vec2] = match heads::Hat::of(appearance) {
        Some(heads::Hat::Wrapped) => &LINEN,
        _ => &[],
    };
    *back
        .iter()
        .chain(linen)
        .max_by(|a, b| depth(a).total_cmp(&depth(b)))
        .unwrap()
}

impl Vertex {
    fn share(&self, joint: Joint) -> f32 {
        (0..4)
            .filter(|&k| self.joints[k] == joint as u16)
            .map(|k| self.weights[k])
            .sum()
    }
}

/// Show each person as finely as their distance deserves: body, head and hands together.
pub(crate) fn pick_detail(
    mut commands: Commands,
    mut turn: Local<usize>,
    assets: Option<Res<BodyAssets>>,
    cameras: Query<&GlobalTransform, With<PlayerCamera>>,
    people: Query<(&GlobalTransform, &BodyRig)>,
    mut bodies: Query<&mut BodyForm>,
    mut heads: Query<&mut heads::HeadForm>,
    hats: Query<&heads::Hat>,
    mut meshes: Query<&mut Mesh3d>,
) {
    let (Some(assets), Ok(camera)) = (assets, cameras.single()) else {
        return;
    };
    let eye = camera.translation();
    // Each frame looks at a sixth of the town. Nobody walks a detail's width in six frames.
    *turn = (*turn + 1) % heads::SHARE;
    let mut share: Vec<_> = people
        .iter()
        .skip(*turn)
        .step_by(heads::SHARE)
        .map(|(at, rig)| (eye.distance(at.translation()), rig))
        .collect();
    // The renderer has to look again at whoever takes a new shape. After a leap across the city
    // that is everybody, so the nearest go first and the rest wait for their next turn.
    share.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut left = AT_ONCE;
    for (distance, rig) in share {
        let mut changed = false;
        if let Ok(mut form) = heads.get_mut(rig.head) {
            let detail = form.detail.at(distance, heads::NEAR_M, heads::MID_M);
            if detail != form.detail && left > 0 {
                changed = true;
                form.detail = detail;
                if let Ok(mut mesh) = meshes.get_mut(rig.head) {
                    mesh.0 = assets.heads.mesh(*form);
                }
                // Only the finest head moves its face. The body may be on its way out of the world.
                let mut head = commands.entity(rig.head);
                if detail == heads::Detail::Near {
                    head.try_insert(heads::calm());
                } else {
                    head.try_remove::<MeshMorphWeights>();
                }
            }
        }
        if let Ok(mut form) = bodies.get_mut(rig.body) {
            let detail = form.detail.at(distance, NEAR_M, MID_M);
            if detail != form.detail && left > 0 {
                changed = true;
                form.detail = detail;
                if let Ok(mut mesh) = meshes.get_mut(rig.body) {
                    mesh.0 = assets.figures.mesh(*form);
                }
            }
            let far = form.detail != heads::Detail::Near;
            if let Some(hat) = rig.headgear
                && let (Ok(kind), Ok(mut mesh)) = (hats.get(hat), meshes.get_mut(hat))
            {
                mesh.set_if_neq(Mesh3d(assets.heads.hat(*kind, far).clone()));
            }
            // A hand that is doing something has a shape of its own. Leave it.
            let far = usize::from(far);
            for (side, palm) in [rig.left_palm, rig.right_palm].into_iter().enumerate() {
                if let Ok(mut mesh) = meshes.get_mut(palm)
                    && mesh.0 == assets.figures.hands[1 - far][side]
                {
                    mesh.0 = assets.figures.hands[far][side].clone();
                }
            }
        }
        left -= usize::from(changed);
    }
}

/// The vertices of a body moved by its joints as the renderer moves them.
#[cfg(test)]
fn skin(vertices: &[Vertex], joints: [Affine3A; 14]) -> Vec<Vec3> {
    let moved: Vec<_> = JOINTS
        .iter()
        .zip(joints)
        .map(|(joint, at)| at * joint.bind().inverse())
        .collect();
    vertices
        .iter()
        .map(|v| {
            (0..4)
                .map(|k| v.weights[k] * moved[usize::from(v.joints[k])].transform_point3(v.at))
                .sum()
        })
        .collect()
}

/// Where every part of a figure stands in the world, at its finest.
#[cfg(test)]
pub(super) fn worn(world: &World, root: Entity) -> Vec<(Piece, Vec3)> {
    let rig = world.get::<BodyRig>(root).unwrap();
    let form = BodyForm {
        detail: heads::Detail::Near,
        ..*world.get::<BodyForm>(rig.body).unwrap()
    };
    let joints = JOINTS.map(|joint| {
        world
            .get::<GlobalTransform>(joint.entity(rig))
            .unwrap()
            .affine()
    });
    let (vertices, triangles) = tailor(form);
    let mut used = vec![false; vertices.len()];
    for &corner in &triangles {
        used[usize::from(corner)] = true;
    }
    vertices
        .iter()
        .zip(skin(&vertices, joints))
        .zip(used)
        .filter(|(_, used)| *used)
        .map(|((v, at), _)| (v.piece(), at))
        .collect()
}

#[cfg(test)]
pub(super) mod sketch;
#[cfg(test)]
mod tests;
