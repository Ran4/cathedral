//! Self-contained excerpt of the 03 walk (715d2e7ab1a2). Keep both complete
//! wall rings. The outer cut on the far side of the cobbles omits patch 28.
//! No clipped contact in the windows tested here needs a cut from that patch.
use super::*;

pub(super) const RIVER: SupportId = SupportId(1);
pub(super) const STOP: Xz = [-317.6407470703125, -97.62026977539062]; // tick 1269
pub(super) const SIDE: Xz = [-320.25, -98.]; // 8353

// T1A-445c05e41450. Cubic control ordinates in mm on the 5 m grid,
// X -340..-240, Z -120..-85. Just the two patches and their spline halo.
const A: [[i16; 8]; 21] = [
    [800, 800, 800, 800, 800, 800, 800, 800],
    [800, 800, 800, 800, 800, 800, 800, 800],
    [890, 901, 910, 918, 924, 928, 929, 928],
    [1055, 1083, 1108, 1128, 1143, 1153, 1157, 1154],
    [1276, 1323, 1367, 1402, 1428, 1443, 1450, 1446],
    [1529, 1598, 1663, 1715, 1750, 1770, 1779, 1774],
    [1794, 1885, 1971, 2039, 2082, 2104, 2113, 2108],
    [2049, 2159, 2265, 2349, 2393, 2412, 2420, 2416],
    [2274, 2396, 2518, 2616, 2648, 2658, 2662, 2660],
    [2451, 2569, 2692, 2800, 2800, 2800, 2800, 2800],
    [2577, 2668, 2750, 2800, 2800, 2800, 2800, 2800],
    [2669, 2727, 2774, 2800, 2800, 2800, 2800, 2800],
    [2746, 2773, 2790, 2800, 2800, 2800, 2800, 2800],
    [2826, 2822, 2810, 2800, 2800, 2800, 2800, 2800],
    [2927, 2898, 2853, 2800, 2800, 2800, 2800, 2800],
    [3066, 3031, 2984, 2938, 2923, 2919, 2920, 2925],
    [3245, 3218, 3183, 3150, 3134, 3129, 3133, 3146],
    [3457, 3445, 3427, 3411, 3403, 3403, 3411, 3430],
    [3692, 3699, 3701, 3703, 3707, 3715, 3728, 3750],
    [3938, 3966, 3989, 4010, 4028, 4044, 4061, 4085],
    [4184, 4232, 4277, 4317, 4349, 4373, 4393, 4414],
];
const B: [[i16; 8]; 21] = [
    [800, 800, 800, 800, 800, 800, 800, 800],
    [800, 800, 800, 800, 800, 800, 800, 800],
    [949, 965, 979, 991, 999, 1005, 1008, 1007],
    [1222, 1263, 1300, 1331, 1353, 1368, 1375, 1372],
    [1588, 1657, 1723, 1776, 1814, 1839, 1849, 1844],
    [2010, 2111, 2206, 2284, 2338, 2369, 2383, 2377],
    [2453, 2584, 2710, 2812, 2877, 2912, 2926, 2920],
    [2879, 3036, 3192, 3318, 3384, 3414, 3426, 3421],
    [3255, 3426, 3605, 3752, 3800, 3817, 3822, 3819],
    [3554, 3714, 3889, 4050, 4050, 4050, 4050, 4050],
    [3770, 3880, 3985, 4050, 4050, 4050, 4050, 4050],
    [3930, 3983, 4027, 4050, 4050, 4050, 4050, 4050],
    [4067, 4063, 4056, 4050, 4050, 4050, 4050, 4050],
    [4210, 4153, 4091, 4050, 4050, 4050, 4050, 4050],
    [4390, 4288, 4168, 4050, 4050, 4050, 4050, 4050],
    [4634, 4522, 4398, 4292, 4257, 4245, 4245, 4253],
    [4944, 4845, 4741, 4654, 4610, 4592, 4594, 4613],
    [5306, 5231, 5156, 5094, 5057, 5043, 5049, 5077],
    [5700, 5657, 5614, 5579, 5559, 5555, 5567, 5598],
    [6108, 6099, 6089, 6084, 6084, 6092, 6109, 6141],
    [6509, 6533, 6557, 6582, 6605, 6625, 6646, 6674],
];

#[derive(Clone, Copy, Debug)]
pub(super) enum Field {
    N,
    A,
    B,
}

fn taps(t: f64) -> ([f64; 4], [f64; 4]) {
    let a = 1. - t;
    let b = t * t * t;
    (
        [
            a * a * a,
            3. * b - 6. * t * t + 4.,
            -3. * b + 3. * t * t + 3. * t + 1.,
            b,
        ]
        .map(|w| w / 6.),
        [
            -3. * a * a,
            9. * t * t - 12. * t,
            -9. * t * t + 6. * t + 3.,
            3. * t * t,
        ]
        .map(|w| w / 6.),
    )
}

impl Field {
    pub(super) fn sample(self, [x, z]: Xz) -> [f64; 3] {
        let grid = match self {
            Self::N => return [0.; 3],
            Self::A => &A,
            Self::B => &B,
        };
        let (u, v) = ((x + 425.) / 5., (z + 520.) / 5.);
        let (i, j) = (u as usize - 18, v as usize - 81);
        let (wx, dx) = taps(u.fract());
        let (wz, dz) = taps(v.fract());
        // Use differences in this independent 16-term sum so the flat
        // control at 1046 has an exactly zero gradient.
        let datum = f64::from(grid[i + 1][j + 1]);
        let (mut h, mut gx, mut gz) = (0., 0., 0.);
        for a in 0..4 {
            for b in 0..4 {
                let y = f64::from(grid[i + a][j + b]) - datum;
                h += y * wx[a] * wz[b];
                gx += y * dx[a] * wz[b];
                gz += y * wx[a] * dz[b];
            }
        }
        [(datum + h) / 1000., gx / 5000., gz / 5000.]
    }

    pub(super) fn levels(self) -> [f64; 2] {
        match self {
            Self::N => [0., 0.],
            Self::A => [1.640, 2.8],
            Self::B => [2.0802958736978296, 4.05],
        }
    }
}

pub(super) fn river(field: Field, blend_m: f64, mode: Option<Approach>) -> StreetSurface {
    ordered(field, blend_m, mode, false)
}

pub(super) fn ordered(
    field: Field,
    blend_m: f64,
    mode: Option<Approach>,
    reverse: bool,
) -> StreetSurface {
    let mut edges = [
        border(
            20,
            &[[-334., -97.6732177734375], [-332., -95.30863959748]],
            EdgeKind::Limit,
        ),
        border(
            21,
            &[[-332., -95.30863959748], [-290.5, -93.00206504959502]],
            EdgeKind::Limit,
        ),
        border(
            22,
            &[[-290.5, -93.00206504959502], [-248., -91.07024686777683]],
            EdgeKind::Limit,
        ),
        border(
            23,
            &[[-248., -91.07024686777683], [-246., -93.23165784286792]],
            EdgeKind::Limit,
        ),
        border(
            36,
            &[
                [-334., -97.6732177734375],
                [-290.28560636519353, -95.24464034928158],
            ],
            EdgeKind::Seam,
        ),
        border(
            37,
            &[
                [-290.28560636519353, -95.24464034928158],
                [-246., -93.23165784286792],
            ],
            EdgeKind::Seam,
        ),
        border(
            38,
            &[[-334., -97.6732177734375], [-332., -114.]],
            EdgeKind::Limit,
        ),
        border(39, &[[-332., -114.], [-248., -114.]], EdgeKind::Limit),
        border(
            40,
            &[[-248., -114.], [-246., -93.23165784286792]],
            EdgeKind::Limit,
        ),
        border(
            20320,
            &[
                [-322.1396789550781, -110.67692565917969],
                [-311.6308898925781, -110.09310913085938],
            ],
            EdgeKind::Wall,
        ),
        border(
            20321,
            &[
                [-311.6308898925781, -110.09310913085938],
                [-312.29327392578125, -98.16991424560547],
            ],
            EdgeKind::Wall,
        ),
        border(
            20322,
            &[
                [-312.29327392578125, -98.16991424560547],
                [-316.8237999226414, -98.42161049978195],
                [-316.8737229519812, -98.42438400543905],
                [-318.2216444465916, -98.49926864164962],
                [-318.27156747593136, -98.50204214730672],
                [-322.8020935058594, -98.75373840332031],
            ],
            EdgeKind::Wall,
        ),
        border(
            20323,
            &[
                [-322.8020935058594, -98.75373840332031],
                [-322.1396789550781, -110.67692565917969],
            ],
            EdgeKind::Wall,
        ),
        border(
            20460,
            &[
                [-283.46942138671875, -107.66816711425781],
                [-272.27679443359375, -107.15940856933594],
            ],
            EdgeKind::Wall,
        ),
        border(
            20461,
            &[
                [-272.27679443359375, -107.15940856933594],
                [-272.7771911621094, -96.15055847167969],
            ],
            EdgeKind::Wall,
        ),
        border(
            20462,
            &[
                [-272.7771911621094, -96.15055847167969],
                [-277.6492523486867, -96.37201700598395],
                [-277.6992007870442, -96.37428740192641],
                [-279.0478083249821, -96.43558807884037],
                [-279.09775676333965, -96.43785847478283],
                [-283.9698181152344, -96.65931701660156],
            ],
            EdgeKind::Wall,
        ),
        border(
            20463,
            &[
                [-283.9698181152344, -96.65931701660156],
                [-283.46942138671875, -107.66816711425781],
            ],
            EdgeKind::Wall,
        ),
    ];
    let [first, second] = field.levels();
    let mut pads = [
        Pad {
            id: 1032,
            support: RIVER,
            xz: &[
                [-316.8237999226414, -98.42161049978195],
                [-318.27156747593136, -98.50204214730672],
                [-318.3387329295055, -97.29306573840415],
                [-316.89096537621555, -97.21263409087938],
            ],
            world_y: first,
            blend_m,
        },
        Pad {
            id: 1046,
            support: RIVER,
            xz: &[
                [-277.6492523486867, -96.37201700598395],
                [-279.09775676333965, -96.43785847478283],
                [-279.1498329218992, -95.29218923398744],
                [-277.7013285072462, -95.22634776518856],
            ],
            world_y: second,
            blend_m: 2.,
        },
    ];
    let f = EdgeRef::forward;
    let r = EdgeRef::reversed;
    let centre = [[-353.5, -94.5], [-290.5, -91.], [-213.5, -87.5]].map(|xz| Station {
        xz,
        half_width_m: 4.25,
        crown_m: 0.,
    });
    let mut seam = Vec::new();
    let mut wall = Vec::new();
    if reverse {
        for (id, out) in [(36, &mut seam), (20322, &mut wall)] {
            let edge = edges.iter().find(|e| e.id == id).unwrap();
            out.extend(edge.xz.iter().rev().copied());
        }
        edges.iter_mut().find(|e| e.id == 36).unwrap().xz = &seam;
        edges.iter_mut().find(|e| e.id == 20322).unwrap().xz = &wall;
        edges.reverse();
        pads.reverse();
    }
    let road = [
        r(23),
        r(22),
        r(21),
        r(20),
        EdgeRef { id: 36, reverse },
        f(37),
    ];
    let verge = [
        r(37),
        EdgeRef {
            id: 36,
            reverse: !reverse,
        },
        f(38),
        f(39),
        f(40),
    ];
    let holes: [&[EdgeRef]; 2] = [
        &[f(20320), f(20321), EdgeRef { id: 20322, reverse }, f(20323)],
        &[f(20460), f(20461), f(20462), f(20463)],
    ];
    let lane = Patch {
        id: 15,
        support: RIVER,
        outer: &road,
        holes: &[],
        profile: Profile::Street { centre: &centre },
        spacing_m: 1.,
    };
    let mut patches = [
        lane,
        Patch {
            id: 82,
            outer: &verge,
            holes: &holes,
            ..lane
        },
    ];
    if reverse {
        patches.reverse();
    }
    let input = StreetInput {
        patches: &patches,
        edges: &edges,
        pads: &pads,
        links: &[],
    };
    let height = |q| Some(field.sample(q));
    match mode {
        Some(mode) => StreetSurface::build_with_approach(&input, height, RIVER, 1032, mode),
        None => StreetSurface::build(&input, height),
    }
    .unwrap()
}
