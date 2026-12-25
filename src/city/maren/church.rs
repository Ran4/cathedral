//! The church: a low nave with two arms and a chancel, and a turret on the last gable of the
//! nave for its one bell. Heights are counted from its floor, and places in the plan are
//! those of the city.

use super::{shape::*, worn::*};
use crate::city::{cathedral::carve::*, ilvane::stone::*};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};

/// The middles of the four gables in the plan. The church stands well within its old walls,
/// but wherever it comes out to them it stands on the old line: the streets of the city that
/// climbs end there, and the soil under its houses lies deeper.
pub(super) const NAVE: [f32; 2] = [-140.5, -236.6];
pub(super) const SOUTH: [f32; 2] = [-175.5, -262.];
pub(super) const NORTH: [f32; 2] = [-106.5, -263.35];
pub(super) const CHANCEL: [f32; 2] = [-140.5, -298.6];
/// Half the breadth of each.
pub(super) const HALF: [f32; 4] = [7.2, 7.4, 5.75, 5.6];
/// The buttresses at the corners stand with their middles so far from the gables.
const CORNER: f32 = 0.62;
/// Each of them with its walls, as a box [x0, z0, x1, z1] in the plan.
pub(super) const BLOCKS: [[f32; 4]; 4] = [
    [-147.7, -275., -133.3, -236.6],
    [-175.5, -269.4, -147.7, -254.6],
    [-133.3, -269.1, -106.5, -257.6],
    [-146.1, -298.6, -134.9, -275.],
];
/// Where the nave ends and the chancel begins.
pub(super) const CROSSING: f32 = -275.;
/// The turret of the bell, in the plan, and half its breadth.
pub(super) const TURRET: [f32; 2] = [-140.5, -275.6];
pub(super) const TURRET_HALF: f32 = 1.7;
/// The floor of the bell chamber, the foot of its cap, and the tip of that.
pub(super) const CHAMBER: Span = [15.35, 19.4];
pub(super) const CAP: f32 = 21.6;
/// The door to the Green: its middle on the gable, its breadth and its head. The city puts
/// the leaf in it.
pub(super) const GREEN_DOOR: f32 = -5.6;
const GREEN_DOOR_WIDE: f32 = 1.35;
const GREEN_DOOR_HEAD: f32 = 2.5;
/// The door in the south arm that the gate of the churchyard leads to, in the plan.
pub(super) const SOUTH_DOOR: [f32; 2] = [-169.1, -269.4];
/// The porch by the north door: its middle on the wall of the north arm, how far it stands
/// out, and its size.
pub(super) const PORCH_X: f32 = -115.5;
pub(super) const PORCH_Z: f32 = -251.6;
pub(super) const PORCH_HALF: f32 = 2.95;
/// Its two posts, along its gable and out from it. At the back the wall carries it.
pub(super) const PORCH_POSTS: [[f32; 2]; 2] = [[-PORCH_HALF, -0.3], [PORCH_HALF, -0.3]];

/// The buttresses along the long walls: which hall, which side of its gable, how far out they
/// stand, and how far their middles are behind the gable.
pub(super) const PIERS: [(usize, f32, f32, &[f32]); 8] = [
    (0, -1., 1.3, &[CORNER, 6.4, 12.2]),
    (0, 1., 1.3, &[CORNER, 6.4, 12.2]),
    (1, -1., 1.2, &[10.1, 15.6, 21.1, 26.4]),
    (1, -1., 0.8, &[CORNER]),
    (1, 1., 1.2, &[12.9, 18., 23.1]),
    (2, 1., 1.1, &[CORNER, 7., 13.4, 19.8]),
    (3, 1., 1., &[CORNER, 7.6, 14.6]),
    (3, -1., 1., &[CORNER, 7.6, 14.6]),
];
/// The plaster has gone the colour of cream.
const LIMED: [f32; 3] = [1.30, 1.30, 1.44];
/// Half as broad as each buttress is.
pub(super) const PIER_HALF: f32 = 0.55;

/// The nave, the south arm, the north arm and the chancel.
pub(super) fn halls() -> [Hall; 4] {
    let hall = |[x, z]: [f32; 2], out: Vec3, rows: usize, [eaves, ridge]: Span, long: f32| Hall {
        front: Wall::new(vec3(x, 0., z), out),
        half: HALF[rows],
        eaves,
        ridge,
        long,
        rows: 3 + rows,
    };
    let to_axis = [NAVE[0] - SOUTH[0], NORTH[0] - NAVE[0]];
    [
        hall(NAVE, Vec3::Z, 0, [5.3, 13.6], NAVE[1] - CROSSING),
        hall(SOUTH, Vec3::NEG_X, 1, [5., 13.4], to_axis[0]),
        hall(NORTH, Vec3::X, 2, [5., 11.7], to_axis[1]),
        hall(CHANCEL, Vec3::NEG_Z, 3, [4.6, 10.9], CROSSING - CHANCEL[1]),
    ]
}

/// `ground` is the height of the street over the floor of the church.
pub(super) fn build(b: &mut Batches, ground: &dyn Fn(Vec2) -> f32) {
    let [nave, south, north, chancel] = halls();
    south_gable(b, &south);
    west_front(b, &nave, ground);
    plain_gable(b, &north, 5);
    east_end(b, &chancel);
    // What of the long walls stands free between the arms.
    let past = |arm: &Hall| {
        let s = nave.front.at(0., 0., 0.).z - arm.front.at(0., 0., 0.).z;
        [s - arm.half, s + arm.half]
    };
    let beside_south = past(&south);
    flank(b, &nave, 0, [0., beside_south[0]], 11);
    blank(b, &nave, -1., [beside_south[1], nave.long], 13);
    let beside_north = past(&north);
    flank(b, &nave, 1, [0., beside_north[0]], 15);
    blank(b, &nave, 1., [beside_north[1], nave.long], 17);
    let free = NAVE[0] - HALF[0] - SOUTH[0];
    south_door(b, &south, free);
    flank(b, &south, 4, [0., free], 21);
    let free = NORTH[0] - NAVE[0] - HALF[0];
    flank(b, &north, 5, [0., free], 23);
    north_door(b, &north, free, ground);
    flank(b, &chancel, 6, [0., chancel.long], 25);
    flank(b, &chancel, 7, [0., chancel.long], 27);
    for (i, hall) in [nave, south, north, chancel].iter().enumerate() {
        roofed(b, hall, [-VERGE, hall.long], 0.16, false, 3 + 7 * i);
    }
    nave_end(b, &nave, &chancel);
    turret(b);
    // Lime from old coats lies on all of it, and most on the great gable. The large stones at
    // its corners stand clear.
    let much = |p: Vec3| {
        let corner = (south.half - (p.z - SOUTH[1]).abs()) / 1.7;
        if p.x < SOUTH[0] + 0.1 {
            0.28 + 0.52 * (corner - 0.25).clamp(0., 1.)
        } else {
            0.36
        }
    };
    washed(&mut b.wall.mesh, much);
    washed(&mut b.blocks.mesh, much);
}

/// The end of the nave: a strip on either side of the narrower chancel, and over its roof the
/// gable that carries the turret.
fn nave_end(b: &mut Batches, nave: &Hall, chancel: &Hall) {
    let w = Wall::new(vec3(NAVE[0], 0., CROSSING), Vec3::NEG_Z);
    let m = &mut b.wall;
    m.brush(STONE.map(|c| c * 0.85));
    for u in [[-nave.half, 0.], [0., nave.half]] {
        walled(m, &w, [u, [4., 4.], [1.2, 1.2]], 0., &[], |u| {
            nave.roof(u) + 0.1
        });
    }
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let u = beside(0., side, [chancel.half - 0.1, nave.half]);
        let m = &mut b.wall;
        m.brush(BED);
        panel(m, &w, u, [SOIL, 4.], 0., 1.);
        let how = Courses {
            size: 1.,
            rows: nave.rows,
            seed: 87 + 6 * i,
        };
        b.blocks.brush(STONE);
        laid(&mut b.blocks, &w, [u, [SOIL, 4.]], &[], |_| 99., how);
    }
}

/// The gable to the Green: blank but for the small door at its left end, a ledge at the
/// height of the eaves, and two small lights over that.
fn south_gable(b: &mut Batches, hall: &Hall) {
    let great = Arch::new(-0.2, 0.46, 9.1, 0.66);
    let small = Arch::new(2.25, 0.27, 7.75, 0.29);
    let sills = [7.25, 7.];
    let half = GREEN_DOOR_WIDE / 2.;
    let gap = square(
        [GREEN_DOOR - half, GREEN_DOOR + half],
        [SOIL, GREEN_DOOR_HEAD],
    );
    let parts = [
        ([-hall.half, -4.4], gap),
        ([-4.4, -1.5], Vec::new()),
        ([-1.5, 1.2], cut(&great, sills[0])),
        ([1.2, 3.4], cut(&small, sills[1])),
        ([3.4, hall.half], Vec::new()),
    ];
    gable(b, hall, SOIL, &parts, &[], 1);
    let w = &hall.front;
    light(b, w, &great, sills[0], 41);
    light(b, w, &small, sills[1], 47);
    let m = &mut b.stone;
    m.brush([0.92, 0.91, 0.87]);
    let y = [hall.eaves - 0.1, hall.eaves + 0.1];
    moulding(m, w, [-hall.half, hall.half], y, 0., 0.13, STRING);
    // Round the door, long and short. The head is one worn slab.
    let out = 0.03;
    for side in [-1., 1.] {
        let mut y = SOIL;
        let mut i = 0;
        while y < GREEN_DOOR_HEAD - 0.1 {
            let high = (0.42 + 0.08 * chance(61, i)).min(GREEN_DOOR_HEAD - y);
            let long = if i % 2 == 0 { 0.44 } else { 0.26 };
            let u = beside(GREEN_DOOR, side, [half, half + long]);
            stone(m, w, u, [y + 0.005, y + high - 0.005], [-0.3, out], 60 + i);
            y += high;
            i += 1;
        }
    }
    let u = [GREEN_DOOR - half - 0.38, GREEN_DOOR + half + 0.38];
    let y = [GREEN_DOOR_HEAD, GREEN_DOOR_HEAD + 0.42];
    stone(m, w, u, y, [-0.3, out + 0.02], 66);
    // What is left of the plaster, over the ledge and under it.
    let ledge = hall.eaves;
    let clear = |p: Vec2| {
        let near = |u: f32, wide: f32, y: Span| (p.x - u).abs() < wide && y[0] < p.y && p.y < y[1];
        p.y < hall.roof(p.x) - 0.3
            && p.x.abs() < hall.half - 0.8
            && !near(great.u, 0.86, [6.9, 10.3])
            && !near(small.u, 0.66, [6.6, 8.5])
            && !near(GREEN_DOOR, 1.15, [SOIL, 3.05])
    };
    b.lime.brush(LIMED);
    for (i, patch) in [
        [-3., 6.8, 2., 1.4],
        [-1.9, 9.3, 0.9, 1.1],
        [0.2, 11.6, 0.9, 1.],
        [4.3, 6.3, 1.5, 0.9],
        [1.7, 9.4, 0.9, 0.9],
    ]
    .into_iter()
    .enumerate()
    {
        let over = |p: Vec2| clear(p) && p.y > ledge + 0.14;
        limed(&mut b.lime, w, patch, over, 311 + i);
    }
    for (i, patch) in [
        [-2.3, 3.4, 2.3, 1.4],
        [2.7, 3.5, 2.6, 1.3],
        [0.7, 1.2, 1.7, 0.7],
        [5., 1.9, 1.3, 1.],
    ]
    .into_iter()
    .enumerate()
    {
        let under = |p: Vec2| clear(p) && p.y < ledge - 0.14 && p.y > 0.35;
        limed(&mut b.lime, w, patch, under, 321 + i);
    }
    age(b, w, &[vec2(4.9, 6.6), vec2(-3.1, 8.4)], 3);
}

/// Towards the way up to the city: a door, two lights over it, and a round one in the tip.
fn west_front(b: &mut Batches, hall: &Hall, ground: &dyn Fn(Vec2) -> f32) {
    let w = &hall.front;
    let foot = ground(w.at(0., 0., 0.6).xz());
    let entry = Arch::new(0., 0.8, foot + 1.75, 1.05);
    let sill = 5.3;
    let pair = [-2.3_f32, 2.3].map(|u| Arch::new(u, 0.42, 7.6, 0.75));
    let eye = Arch::new(0., 0.34, 10.6, 0.36);
    // The strip in the middle has two holes, one over the other.
    let split = 4.9;
    let m = &mut b.wall;
    m.brush(STONE);
    m.shift = vec2(0.31, 0.12);
    strips(m, w, SOIL, &[([-1.5, 1.5], doorway(&entry, foot))], |_| {
        split
    });
    m.shift = Vec2::ZERO;
    let parts = [
        ([-hall.half, -3.6], Vec::new()),
        ([-3.6, -1.5], cut(&pair[0], sill)),
        ([1.5, 3.6], cut(&pair[1], sill)),
        ([3.6, hall.half], Vec::new()),
    ];
    let round = cut(&eye, 9.95);
    let more = [frame(&doorway(&entry, foot)), frame(&round)];
    gable(b, hall, SOIL, &parts, &more, 2);
    let parts = [([-1.5, 1.5], round)];
    b.wall.brush(BED);
    strips(&mut b.wall, w, split, &parts, |u| hall.roof(u) + 0.1);
    light(b, w, &pair[0], sill, 71);
    light(b, w, &pair[1], sill, 77);
    light(b, w, &eye, 9.95, 83);
    door(b, w, &entry, foot, 5);
    b.lime.brush(LIMED);
    let clear =
        |p: Vec2| p.y < hall.roof(p.x) - 0.3 && p.y > foot + 0.4 && p.x.abs() < hall.half - 0.8;
    for (i, patch) in [[-4.3, 3., 1.7, 1.2], [4.4, 6.3, 1.1, 0.9]]
        .into_iter()
        .enumerate()
    {
        limed(&mut b.lime, w, patch, clear, 331 + i);
    }
    age(b, w, &[vec2(-4.8, 6.3), vec2(5.1, 4.4)], 8);
}

/// One light and nothing else.
fn plain_gable(b: &mut Batches, hall: &Hall, seed: usize) {
    let arch = Arch::new(0., 0.4, 6.9, 0.7);
    let parts = [
        ([-hall.half, -1.4], Vec::new()),
        ([-1.4, 1.4], cut(&arch, 4.9)),
        ([1.4, hall.half], Vec::new()),
    ];
    gable(b, hall, SOIL, &parts, &[], seed);
    light(b, &hall.front, &arch, 4.9, seed * 17);
}

/// Behind the altar, three lights in a row.
fn east_end(b: &mut Batches, hall: &Hall) {
    let arches = [[-1.7, 4.9], [0., 5.8], [1.7, 4.9]].map(|[u, y]| Arch::new(u, 0.4, y, 0.7));
    let parts = [
        ([-hall.half, -2.6], Vec::new()),
        ([-2.6, -0.85], cut(&arches[0], 2.4)),
        ([-0.85, 0.85], cut(&arches[1], 2.4)),
        ([0.85, 2.6], cut(&arches[2], 2.4)),
        ([2.6, hall.half], Vec::new()),
    ];
    gable(b, hall, SOIL, &parts, &[], 4);
    for (i, arch) in arches.iter().enumerate() {
        light(b, &hall.front, arch, 2.4, 91 + 6 * i);
    }
}

/// A long wall from `run[0]` to `run[1]` behind the gable, with a row of buttresses. Between
/// two of them there is a light.
fn flank(b: &mut Batches, hall: &Hall, row: usize, run: Span, seed: usize) {
    let (_, side, out, piers) = PIERS[row];
    let w = &hall.flank(side);
    let ends: Vec<f32> = [run[0]]
        .into_iter()
        .chain(piers.iter().copied())
        .chain([run[1]])
        .collect();
    for (i, pair) in ends.windows(2).enumerate() {
        let u = beside(0., side, [pair[0], pair[1]]);
        let lit = i > 0 && i < piers.len();
        let arch = Arch::new((u[0] + u[1]) / 2., 0.46, 3.25, 0.85);
        let hole = if lit { cut(&arch, 1.35) } else { Vec::new() };
        bay(b, w, hall, (u, hole), &[], seed + i);
        if lit {
            light(b, w, &arch, 1.35, seed * 3 + i);
        }
    }
    for (i, s) in piers.iter().enumerate() {
        let u = beside(0., side, [s - PIER_HALF, s + PIER_HALF]);
        buttress(b, w, [u, [SOIL, hall.eaves - 0.95]], out, seed + i);
    }
}

/// A piece of a long wall with nothing on it.
fn blank(b: &mut Batches, hall: &Hall, side: f32, run: Span, seed: usize) {
    bay(
        b,
        &hall.flank(side),
        hall,
        (beside(0., side, run), Vec::new()),
        &[],
        seed,
    );
}

/// One piece of a low wall, dark under the roof. No large block lies in the `bare` places.
fn bay(b: &mut Batches, w: &Wall, hall: &Hall, part: (Span, Hole), bare: &[[f32; 4]], seed: usize) {
    let top = hall.eaves;
    let mut gaps = bare.to_vec();
    if !part.1.is_empty() {
        gaps.push(frame(&part.1));
    }
    let place = [part.0, [SOIL, top]];
    let m = &mut b.wall;
    m.brush(BED);
    m.shift = vec2(0.21 * seed as f32, 0.17 * seed as f32);
    let first = m.mesh.positions.len();
    strips(m, w, SOIL, &[part], |_| top + 0.12);
    let dark = |p: Vec3| 0.62 + 0.38 * ((top - p.y) / 1.1).clamp(0., 1.);
    shade(m, w, first, dark);
    m.shift = Vec2::ZERO;
    let m = &mut b.blocks;
    m.brush(STONE);
    let first = m.mesh.positions.len();
    let how = Courses {
        size: 1.,
        rows: hall.rows,
        seed: seed * 31,
    };
    laid(m, w, place, &gaps, |_| top + 0.05, how);
    shade(m, w, first, dark);
}

/// The long side that one sees over the graves, with the door that the gate leads to.
fn south_door(b: &mut Batches, hall: &Hall, free: f32) {
    let w = &hall.flank(-1.);
    let entry = Arch::new(SOUTH[0] - SOUTH_DOOR[0], 0.7, 1.75, 0.95);
    let next = PIERS[2].3[0];
    bay(b, w, hall, ([-next, -CORNER], doorway(&entry, 0.)), &[], 19);
    door(b, w, &entry, 0., 7);
    bay(b, w, hall, ([-CORNER, 0.], Vec::new()), &[], 20);
    // From the second buttress on it is like the others.
    flank(b, hall, 2, [next, free], 29);
    // The corner towards the Green carries the great gable.
    let u = [-CORNER - PIER_HALF, -CORNER + PIER_HALF];
    buttress(b, w, [u, [SOIL, hall.eaves - 0.7]], PIERS[3].2, 28);
}

pub(super) fn porch_front() -> Wall {
    Wall::new(vec3(PORCH_X, 0., PORCH_Z), Vec3::Z)
}

/// The wall of the north arm in the corner where people wait out the rain, under a roof on
/// posts.
fn north_door(b: &mut Batches, hall: &Hall, free: f32, ground: &dyn Fn(Vec2) -> f32) {
    let w = &hall.flank(-1.);
    // On this wall `u` runs with x.
    let at = |x: f32| x - NORTH[0];
    let foot = ground(vec2(PORCH_X, w.at(0., 0., 0.6).z));
    let entry = Arch::new(at(PORCH_X), 0.75, foot + 1.65, 0.9);
    let edge = [at(PORCH_X) - 1.5, at(PORCH_X) + 1.5];
    bay(b, w, hall, ([edge[1], 0.], Vec::new()), &[], 33);
    bay(b, w, hall, (edge, doorway(&entry, foot)), &[], 34);
    let west = -18.6;
    // The ward chalks its signs here, on the flat wall beside the door.
    let bare = [-11.8, 0.2, -10.95, 1.5];
    bay(b, w, hall, ([west, edge[0]], Vec::new()), &[bare], 35);
    blank(b, hall, -1., [-west, free], 36);
    door(b, w, &entry, foot, 9);
    let front = porch_front();
    let deep = PORCH_Z - w.at(0., 0., 0.).z;
    let posts = PORCH_POSTS.map(|[u, d]| [u, d, ground(front.at(u, 0., d).xz())]);
    let low = foot + 2.45;
    hood(
        b,
        &front,
        [PORCH_HALF, deep - 0.45],
        [low, low + 1.95],
        &posts,
        51,
    );
}

/// The turret stands astride the end of the nave. All four sides of its chamber are open, so
/// that the bell is heard on the Green and up in the city.
fn turret(b: &mut Batches) {
    const DEEP: f32 = -0.5;
    let half = TURRET_HALF;
    let middle = vec3(TURRET[0], 0., TURRET[1]);
    let arch = Arch::new(0., 0.76, 17.75, 0.95);
    let sill = CHAMBER[0] + 0.25;
    for (i, out) in [Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z, Vec3::X]
        .into_iter()
        .enumerate()
    {
        let w = &Wall::new(middle + out * half, out);
        let u0 = [-half, half];
        let u = u0;
        let gabled = i % 2 == 1;
        let top = |u: f32| {
            if gabled {
                CAP - (CAP - CHAMBER[1]) / half * u.abs()
            } else {
                CHAMBER[1]
            }
        };
        let m = &mut b.wall;
        m.brush(STONE);
        m.shift = vec2(0.27 * i as f32, 0.11 * i as f32);
        panel(m, w, u, [8., CHAMBER[0]], 0., 0.9);
        let hole = below(&arch.curve(0.05, 7), sill);
        walled(m, w, [u, [CHAMBER[0]; 2], [0.9, 0.9]], 0., &hole, top);
        // The same wall from within the chamber.
        let within = &Wall::new(w.at(0., 0., DEEP), -out);
        m.brush([0.5, 0.49, 0.47]);
        let u = [-half - DEEP, half + DEEP];
        walled(
            m,
            within,
            [u, [CHAMBER[0]; 2], [0.9, 0.9]],
            0.,
            &hole,
            |_| CHAMBER[1],
        );
        m.shift = Vec2::ZERO;
        let m = &mut b.stone;
        m.brush([0.96, 0.95, 0.92]);
        let path = stilted(&arch.curve(0., 7), sill);
        sweep(
            m,
            w,
            &path,
            &[vec2(0., DEEP), vec2(0., -0.05), vec2(0.05, 0.)],
        );
        let round = stilted(&arch.curve(0.05, 7), sill);
        voussoirs(m, w, &round, 0.24, [-0.04, 0.012], 0.36, 97 + i);
        stone(m, w, [-1.02, 1.02], [sill - 0.2, sill], [DEEP, 0.09], 7 + i);
        let ledge = [-half - 0.13, half + 0.13];
        let y = [CHAMBER[0] - 0.24, CHAMBER[0]];
        moulding(m, w, ledge, y, 0., 0.13, STRING);
        moulding(
            m,
            w,
            ledge,
            [CHAMBER[1] - 0.2, CHAMBER[1]],
            0.,
            0.15,
            STRING,
        );
        // The shaft gets broader where it leaves the roof.
        slope(m, w, ledge, [12.6, 13.1], [0., 0.13], 0.);
        panel(m, w, ledge, [8., 12.6], 0.13, 1.2);
        let m = &mut b.blocks;
        m.brush(STONE);
        let how = Courses {
            size: 0.72,
            rows: 41,
            seed: 101 + 9 * i,
        };
        let shaft = [u0, [13.1, CHAMBER[0] - 0.24]];
        laid(m, w, shaft, &[], |_| 99., how);
        let open = [-1.06, CHAMBER[0], 1.06, 19.02];
        laid(m, w, [u0, CHAMBER], &[open], |_| CHAMBER[1] - 0.2, how);
    }
    let floor = Wall::new(middle, Vec3::Z);
    let m = &mut b.stone;
    m.brush([0.4, 0.39, 0.37]);
    let flat = [-half + 0.3, half - 0.3];
    shelf(m, &floor, flat, CHAMBER[0] + 0.02, flat, 1.);
    shelf(m, &floor, flat, CHAMBER[1] - 0.02, flat, -1.);
    cap(b, middle);
}

/// Slabs of stone over the turret, with their gables to the Green and to the north, and the
/// iron cross.
fn cap(b: &mut Batches, middle: Vec3) {
    let gable = Wall::new(middle + Vec3::NEG_X * TURRET_HALF, Vec3::NEG_X);
    let half = TURRET_HALF + 0.24;
    let steep = (CAP - CHAMBER[1]) / TURRET_HALF;
    let run = [0.2, -2. * TURRET_HALF - 0.2];
    let m = &mut b.stone;
    m.brush([0.72, 0.70, 0.66]);
    const ROWS: usize = 4;
    for side in [-1., 1.] {
        // Each row lies over the one below it.
        for i in 0..ROWS {
            let [s, t] = [i, i + 1].map(|i| half * (1. - i as f32 / ROWS as f32));
            let y = |u: f32| CAP + 0.06 - steep * u;
            for (k, [a, z]) in split(run, 0.95).into_iter().enumerate() {
                let lap = 0.05 + 0.015 * chance(i + 3, k);
                let corners = [
                    gable.at(side * s, y(s) + lap, a - 0.006),
                    gable.at(side * s, y(s) + lap, z + 0.006),
                    gable.at(side * t, y(t), z + 0.006),
                    gable.at(side * t, y(t), a - 0.006),
                ];
                slab(m, corners, 0.1, 113 + i * 5 + k);
            }
        }
    }
    let ends = [run[0], run[1]].map(|d| gable.at(0., CAP + 0.08, d));
    beam(m, ends, [0.11, 0.09], Vec3::Y, 3);
    b.iron.brush([1., 1., 1.]);
    let foot = gable.at(0., CAP, -TURRET_HALF);
    let up = |y: f32| foot + Vec3::Y * y;
    let m = &mut b.iron;
    beam(m, [up(0.), up(1.55)], [0.035, 0.03], gable.out, 1);
    let arm = gable.along * 0.36;
    beam(
        m,
        [up(1.08) - arm, up(1.08) + arm],
        [0.03, 0.028],
        gable.out,
        1,
    );
}

/// Cracks, and the holes where the scaffold went in.
fn age(b: &mut Batches, w: &Wall, cracks: &[Vec2], seed: usize) {
    let m = &mut b.rubble;
    for (i, from) in cracks.iter().enumerate() {
        let way = if i % 2 == 0 { 1. } else { -1. };
        crack(m, w, *from, from.y - 3.1, 0.004, way, seed + 9 * i);
    }
    putlogs(
        m,
        w,
        &[[-3.9, 4.1], [-1.1, 4.2], [2., 4.1], [4.7, 4.2]],
        0.004,
    );
}

/// The two timbers across the chamber that carry the stock of the bell, with their middles at `y`.
pub(super) fn bearings(b: &mut Batches, y: f32) {
    let m = &mut b.wood;
    m.brush(OAK);
    let reach = TURRET_HALF - 0.45;
    for side in [-1., 1.] {
        let at = |x: f32| vec3(TURRET[0] + x, y, TURRET[1] + side * 0.98);
        beam(m, [at(-reach), at(reach)], [0.1, 0.12], Vec3::Z, 5);
    }
}
