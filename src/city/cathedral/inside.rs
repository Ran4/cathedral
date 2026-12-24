//! The room within the Lanthorn: an arcade on clustered piers, a blind gallery and tall
//! windows over it, ribbed vaults, double aisles, the transept, the dome over the crossing
//! and an apse with an ambulatory. Every window lies behind one in the outer wall.
//!
//! `x` runs north, `y` up from the floor and `z` out to the Gradine. `scene.rs` lights the
//! room and furnishes it.

use super::{
    NOON, Works,
    carve::*,
    crossing::{self, MIDDLE},
    rose::{GREAT_ROSE, pane, wheel},
    uncut,
    vault::{arch, bay, circle, cord, height, leap, web},
    west_front::{self, DOOR, FLOOR_END, HEAD, Lancet, framed},
};
use crate::{city::MeshData, materials::FLOOR_TEXTURE_SPAN_METERS};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

/// From the axis to the walls of the nave, and how thick they are.
const NAVE: f32 = 13.3;
const THICK: f32 = 1.1;
/// The columns between the two aisles, and the outer wall.
const ROW: f32 = 28.7;
const WALL: f32 = 43.;
const WEST: f32 = 77.4;
/// The straight part of the choir ends here, and the round one begins.
const APSE: f32 = -82.;
/// Half the crossing, from its middle to the arches on its four sides.
const SQUARE: f32 = 16.;
/// The arms of the transept: half their width, and where they end.
const ARM: f32 = 15.;
const ARM_END: f32 = 66.;

/// The arcade ends under a moulding here, the blind gallery under another.
const TOP: f32 = 17.2;
const GALLERY: f32 = 26.9;
/// Where the high vaults spring, and their crown.
const SPRING: f32 = 27.6;
const CROWN: f32 = 41.;
const AISLE: Span = [9.6, 17.1];
/// The ambulatory is lower at the sides, to clear the arches into it.
const WALK: Span = [13.6, 17.1];

const NAVE_BAYS: [f32; 7] = [WEST, 72., 56., 40., 24., 8., -7.];
const CHOIR_BAYS: [f32; 4] = [-39., -54., -70., APSE];
/// The middle and half the width of every arch in the arcade.
const NAVE_ARCHES: [Span; 6] = [
    [74.9, 1.5],
    [64., 6.55],
    [48., 6.55],
    [32., 6.55],
    [16., 6.55],
    [1., 5.2],
];
const CHOIR_ARCHES: [Span; 3] = [[-47., 5.2], [-62., 6.55], [-76., 4.55]];
/// Windows with sky behind them, and blind ones in between.
const NAVE_LIGHTS: [f32; 8] = [60.55, 52., 44., 36., 28., 20., 12., 4.];
const NAVE_BLIND: [f32; 3] = [74.7, 67.45, -3.];
const CHOIR_LIGHTS: [f32; 5] = [-50., -58., -66., -73., -79.];
const CHOIR_BLIND: [f32; 1] = [-43.];
const NAVE_AISLE_LIGHTS: [f32; 10] = [68., 60., 52., 44., 36., 28., 20., 12., 4.25, -3.25];
const CHOIR_AISLE_LIGHTS: [f32; 6] = [-42.75, -50.25, -58., -66., -73., -79.];
/// The side altars, each between two windows.
pub(crate) const CHAPELS: [f32; 5] = [64., 32., 0.5, -46.5, -62.];

/// Where the fog of the town ends in the west door, from corner to corner: before all of the
/// room and behind the edge of the stone round the door. `scene/veil.rs` hangs there.
pub(crate) const VEIL: [Vec3; 2] = [vec3(-5.7, -0.1, 78.02), vec3(5.7, 8.5, 78.02)];

/// Gold leaf and blue paint, laid on the stone.
const GILT: [f32; 3] = [1.75, 1.28, 0.58];
const NIGHT: [f32; 3] = [0.20, 0.31, 0.78];
const OXBLOOD: [f32; 3] = [0.72, 0.20, 0.13];
/// No sun falls on the saints in here, so theirs is a paler stone than the walls.
const STATUE: [f32; 3] = [1.8, 1.77, 1.71];

/// The room, and the floor apart from it, for that has a picture of its own.
pub(super) struct Room {
    pub(super) works: Works,
    pub(super) floor: Carving,
}

pub(super) fn cut() -> Room {
    let mut works = uncut();
    let b = &mut works;
    for side in [-1., 1.] {
        long_side(b, side);
        aisles(b, side);
        arm(b, side);
        for (i, z) in CHAPELS.into_iter().enumerate() {
            chapel(b, side, z, i + usize::from(side > 0.));
        }
        door_leaf(b, side);
    }
    high_vaults(b);
    west_wall(b);
    crossing_and_dome(b);
    apse(b);
    high_altar(b);
    ciborium(b);
    wear(&mut works.stone.mesh);
    wear(&mut works.fine.mesh);
    wear(&mut works.thin.mesh);
    wear(&mut works.webs.mesh);
    let mut floor = Carving::new(FLOOR_TEXTURE_SPAN_METERS);
    pave(&mut floor);
    wear(&mut floor.mesh);
    Room { works, floor }
}

/// A window seen from within, or a blind one with the same tracery.
#[derive(Clone, Copy)]
struct Light {
    c: f32,
    half: f32,
    sill: f32,
    spring: f32,
    rise: f32,
    /// How far behind the wall the glass is.
    deep: f32,
    open: bool,
}

impl Light {
    /// Cuts it through a field of wall, with a splay that widens inward.
    fn cut(&self, b: &mut Works, w: &Wall, field: [Span; 2]) {
        const SPLAY: f32 = 0.32;
        let &Self {
            c,
            half,
            sill,
            spring,
            rise,
            deep,
            ..
        } = self;
        let shape = Arch::new(c, half, spring, rise);
        let glass = shape.curve(0., 7);
        let mouth = shape.curve(SPLAY, 7);
        let g = &mut b.fine;
        pierced(g, w, field, 0., &below(&mouth, sill));
        let splay = [vec2(0., -deep), vec2(SPLAY, 0.)];
        g.brush(PALE);
        sweep(g, w, &stilted(&glass, sill), &splay);
        let ledge = [
            vec2(c - half, -deep),
            vec2(c + half, -deep),
            vec2(c + half + SPLAY, 0.),
            vec2(c - half - SPLAY, 0.),
        ];
        g.face(ledge.map(|p| w.at(p.x, sill, p.y)), Vec3::Y, ledge);
        g.brush(WARM);
        if self.open {
            glaze(&mut b.glass, w, &glass, sill, -deep);
        } else {
            g.brush(SHADE);
            fill(g, w, &glass, sill, -deep);
            g.brush(WARM);
        }
        let stone = Lancet {
            c,
            half,
            sill,
            spring,
            rise,
            deep,
            louvres: false,
        };
        stone.tracery(g, w, -deep);
        let rim = stilted(&mouth, sill);
        sweep(&mut b.thin, w, &rim, &roll(0.02, 0.22, -0.02, 0.14));
    }
}

/// A row of windows in one wall. The wall between two of them belongs half to each.
fn openings(b: &mut Works, w: &Wall, u: Span, y: Span, lights: &[Light]) {
    let mut lights = lights.to_vec();
    lights.sort_by(|a, b| a.c.total_cmp(&b.c));
    let mut from = u[0];
    for (i, light) in lights.iter().enumerate() {
        let next = lights.get(i + 1);
        let to = next.map_or(u[1], |next| {
            (light.c + light.half + next.c - next.half) / 2.
        });
        light.cut(b, w, [[from, to], y]);
        from = to;
    }
}

/// The tall windows over the gallery.
fn high_light(c: f32, deep: f32, open: bool) -> Light {
    Light {
        c,
        half: 1.9,
        sill: 28.6,
        spring: 33.2,
        rise: 3.2,
        deep,
        open,
    }
}

/// The windows of the aisles and of the arms, near the floor.
fn low_light(c: f32) -> Light {
    Light {
        c,
        half: 1.7,
        sill: 4.6,
        spring: 10.4,
        rise: 3.,
        deep: 1.44,
        open: true,
    }
}

/// Arches on piers, up to [`TOP`]: both faces of the wall, the orders under every arch and
/// the shafts they stand on. The far face can be `wider` at both ends.
fn arcade(b: &mut Works, w: &Wall, u: Span, arches: &[Span], [spring, rise]: Span, wider: f32) {
    const STEP: f32 = 0.35;
    let rear = &Wall::new(w.at(0., 0., -THICK), -w.out);
    let mut arches = arches.to_vec();
    arches.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut from = u[0];
    let mut pier = u[0];
    for (i, &[c, half]) in arches.iter().enumerate() {
        let next = arches.get(i + 1);
        let to = next.map_or(u[1], |next| (c + half + next[0] - next[1]) / 2.);
        let shape = Arch::new(c, half, spring, rise.min(half * 2.2));
        let line = shape.curve(0., 8);
        let hood = shape.curve(STEP, 8);
        let mirror =
            |curve: &[Vec2]| -> Vec<Vec2> { curve.iter().rev().map(|p| vec2(-p.x, p.y)).collect() };
        let m = &mut b.stone;
        pierced(m, w, [[from, to], [0., TOP]], 0., &below(&hood, 0.));
        let far = [-to - wider, -from + wider];
        pierced(m, rear, [far, [0., TOP]], 0., &below(&mirror(&hood), 0.));
        let steps = [
            vec2(STEP, -THICK),
            vec2(STEP, 0.3 - THICK),
            vec2(0., 0.3 - THICK),
            vec2(0., -0.3),
            vec2(STEP, -0.3),
            vec2(STEP, 0.),
        ];
        sweep(m, w, &stilted(&line, 0.), &steps);
        let g = &mut b.fine;
        let order = roll(0.04, 0.26, -0.3, 0.2);
        sweep(g, w, &stilted(&line, 0.75), &order);
        sweep(g, rear, &stilted(&mirror(&line), 0.75), &order);
        sweep(g, w, &hood, &roll(0.06, 0.22, -0.02, 0.18));
        for side in [-1., 1.] {
            let foot = w.at(c + side * (half - 0.04), 0., -THICK / 2.);
            colonnette(g, foot, 0.2, [0.75, spring + 0.1], 8);
        }
        // The pier before this arch, and after the last one.
        plinth(b, w, rear, [pier, c - half + 0.35]);
        pier = c + half - 0.35;
        from = to;
    }
    plinth(b, w, rear, [pier, u[1]]);
}

fn plinth(b: &mut Works, w: &Wall, rear: &Wall, u: Span) {
    let m = &mut b.stone;
    footed(m, w, u, [0., 0.75], [-THICK - 0.14, 0.14]);
    panel(m, rear, [-u[1], -u[0]], [0., 0.75], 0.14, 1.6);
}

/// Three shafts on the wall under every rib of the high vaults. They stand on the floor or
/// on a bracket at `foot`.
fn respond(b: &mut Works, w: &Wall, c: f32, foot: f32) {
    let m = &mut b.stone;
    let wide = [c - 0.72, c + 0.72];
    let mut low = foot;
    if foot > 0. {
        block(m, w, wide, [foot, SPRING], [0., 0.5]);
        let bracket = [
            [0.06, -1.5],
            [0.24, -1.1],
            [0.34, -0.6],
            [0.62, -0.1],
            [0.62, 0.],
        ];
        lathe(&mut b.fine, w.at(c, foot, 0.35), &bracket, 10);
    } else {
        footed(m, w, wide, [0., SPRING], [0., 0.5]);
        footed(m, w, [c - 1.05, c + 1.05], [0., 0.85], [0., 1.08]);
        low = 0.85;
    }
    let shaft = if foot > 0. { hanging } else { colonnette };
    for (x, d, r) in [(-0.56, 0.5, 0.17), (0., 0.6, 0.3), (0.56, 0.5, 0.17)] {
        shaft(&mut b.stone, w.at(c + x, 0., d), r, [low, SPRING - 0.3], 8);
    }
    let g = &mut b.fine;
    let lip = [c - 0.8, c + 0.8];
    moulding(g, w, lip, [SPRING - 0.4, SPRING], 0.45, 0.62, CORNICE);
}

/// The wall over the arcade: a gallery of blind arches between two mouldings.
fn gallery(b: &mut Works, w: &Wall, u: Span, piers: &[f32]) {
    let mut ends = vec![u[0]];
    let mut piers = piers.to_vec();
    piers.sort_by(|a, b| a.total_cmp(b));
    for c in piers {
        ends.push(c - 0.72);
        ends.push(c + 0.72);
    }
    ends.push(u[1]);
    for run in ends.chunks_exact(2) {
        for cell in split([run[0], run[1]], 2.4) {
            let (c, s) = ((cell[0] + cell[1]) / 2., (cell[1] - cell[0]) / 2. - 0.28);
            let shape = Arch::new(c, s, 22.8, s * 1.7).curve(0., 4);
            let g = &mut b.fine;
            pierced(g, w, [cell, [TOP, SPRING]], 0., &below(&shape, 18.7));
            let inner = [c - s, c + s];
            g.brush(DEEP);
            sweep(
                g,
                w,
                &stilted(&shape, 18.7),
                &[vec2(0., -0.8), vec2(0., 0.)],
            );
            shelf(g, w, inner, 18.7, [-0.8, 0.], 1.);
            g.brush(SHADE);
            let back = [c - s - 0.05, c + s + 0.05];
            panel(g, w, back, [18.6, 22.9 + s * 1.7], -0.8, 3.);
            g.brush(WARM);
            block(g, w, inner, [19.6, 19.78], [-0.34, -0.16]);
            for x in split(inner, 0.62).iter().skip(1) {
                lathe(
                    &mut b.thin,
                    w.at(x[0], 0., -0.25),
                    &[[0.06, 18.7], [0.06, 19.6]],
                    4,
                );
            }
            colonnette(g, w.at(cell[0], 0., 0.04), 0.13, [TOP + 0.6, 22.8], 5);
            sweep(&mut b.thin, w, &shape, &roll(-0.02, 0.2, -0.02, 0.14));
        }
    }
    let g = &mut b.fine;
    moulding(g, w, u, [TOP, TOP + 0.6], 0., 0.34, CORNICE);
    moulding(g, w, u, [GALLERY, SPRING], 0., 0.3, STRING);
}

/// One side of the nave and of the choir, from the floor to the vault.
fn long_side(b: &mut Works, side: f32) {
    let w = &Wall::new(vec3(side * NAVE, 0., 0.), Vec3::X * -side);
    let bays = [&NAVE_BAYS[..], &CHOIR_BAYS[..]];
    let arches = [&NAVE_ARCHES[..], &CHOIR_ARCHES[..]];
    let open = [&NAVE_LIGHTS[..], &CHOIR_LIGHTS[..]];
    let blind = [&NAVE_BLIND[..], &CHOIR_BLIND[..]];
    for i in 0..2 {
        let ends = bays[i];
        let u = beside(0., side, [ends[0], ends[ends.len() - 1]]);
        let floor: Vec<Span> = arches[i].iter().map(|a| [side * a[0], a[1]]).collect();
        arcade(b, w, u, &floor, [8.9, 7.], 0.);
        let piers: Vec<f32> = ends[1..ends.len() - 1].iter().map(|z| side * z).collect();
        for &c in &piers {
            respond(b, w, c, 0.);
        }
        gallery(b, w, u, &piers);
        let sky = open[i].iter().map(|z| high_light(side * z, 1.04, true));
        let wall = blind[i].iter().map(|z| high_light(side * z, 0.5, false));
        let mut lights: Vec<Light> = sky.chain(wall).collect();
        for light in &mut lights {
            // The half bay behind the west wall is narrow.
            if light.c.abs() > 70. && !light.open {
                light.half = 1.5;
            }
        }
        openings(b, w, u, [SPRING, CROWN], &lights);
    }
}

fn high_vaults(b: &mut Works) {
    let (webs, g) = (&mut b.webs, &mut b.fine);
    for bays in [&NAVE_BAYS[..], &CHOIR_BAYS[..]] {
        for pair in bays.windows(2) {
            let z = [pair[1], pair[0]];
            bay(webs, g, [-NAVE, NAVE], z, [SPRING, CROWN], 0.2);
        }
        for &z in &bays[1..] {
            cord(g, &across([-NAVE, NAVE], z), 0.36);
        }
    }
    for side in [-1., 1.] {
        let ends = [SQUARE, 24., 41.6, 59.2, ARM_END].map(|x| side * x);
        let z = [MIDDLE.z - ARM, MIDDLE.z + ARM];
        for pair in ends.windows(2) {
            let x = [pair[0].min(pair[1]), pair[0].max(pair[1])];
            bay(webs, g, x, z, [SPRING, CROWN], 0.2);
        }
        for &x in &ends[1..4] {
            let feet = z.map(|z| vec3(x, SPRING, z));
            cord(g, &arch(feet[0], feet[1], vec3(x, CROWN, MIDDLE.z)), 0.36);
        }
    }
}

/// The line of an arch over the nave.
fn across(x: Span, z: f32) -> Vec<Vec3> {
    let feet = x.map(|x| vec3(x, SPRING, z));
    arch(feet[0], feet[1], vec3((x[0] + x[1]) / 2., CROWN, z))
}

/// A round column with four shafts, and its place among the solids: [`solids`].
fn column(b: &mut Works, at: Vec3, top: f32) {
    let core = [
        [0.98, 0.],
        [0.98, 0.5],
        [0.84, 0.62],
        [0.84, 0.85],
        [0.66, 1.1],
        [0.56, 1.2],
        [0.56, top - 1.5],
        [0.72, top - 1.35],
        [0.6, top - 1.2],
        [0.92, top - 0.35],
        [1.06, top - 0.3],
        [1.06, top],
        [0., top],
    ];
    lathe(&mut b.stone, at, &core, 12);
    for i in 0..4 {
        let (sin, cos) = (TAU * i as f32 / 4.).sin_cos();
        let foot = at + vec3(cos, 0., sin) * 0.6;
        let shaft = [[0.16, 1.1], [0.16, top - 1.4]];
        lathe(&mut b.stone, foot, &shaft, 6);
    }
}

/// Two aisles to a side under vaults as high as the arcade, with windows in the outer wall.
fn aisles(b: &mut Works, side: f32) {
    let w = &Wall::new(vec3(side * WALL, 0., 0.), Vec3::X * -side);
    let pier = &Wall::new(vec3(side * (NAVE + THICK), 0., 0.), Vec3::X * side);
    let cells = [
        beside(0., side, [NAVE + THICK, ROW]),
        beside(0., side, [ROW, WALL]),
    ];
    let lights = [&NAVE_AISLE_LIGHTS[..], &CHOIR_AISLE_LIGHTS[..]];
    for (i, bays) in [&NAVE_BAYS[..], &CHOIR_BAYS[..]].into_iter().enumerate() {
        let u = beside(0., side, [bays[0], bays[bays.len() - 1]]);
        let lights: Vec<Light> = lights[i].iter().map(|z| low_light(side * z)).collect();
        openings(b, w, u, [0., TOP], &lights);
        let g = &mut b.fine;
        moulding(g, w, u, [0., 0.5], 0., 0.25, STRING);
        moulding(g, w, u, [4.1, 4.45], 0., 0.2, STRING);
        for cell in split([u[0] + 0.4, u[1] - 0.4], 2.1) {
            framed(
                b,
                w,
                [cell[0] + 0.12, cell[1] - 0.12],
                [0.6, 3.9],
                0.,
                false,
            );
        }
        let (webs, g) = (&mut b.webs, &mut b.fine);
        for pair in bays.windows(2) {
            let z = [pair[1], pair[0]];
            for x in cells {
                bay(webs, g, x, z, AISLE, 0.15);
            }
            let feet = z.map(|z| vec3(side * ROW, AISLE[0], z));
            let crown = vec3(side * ROW, AISLE[1], (z[0] + z[1]) / 2.);
            cord(g, &arch(feet[0], feet[1], crown), 0.26);
        }
        for &z in &bays[1..bays.len() - 1] {
            for x in cells {
                let feet = x.map(|x| vec3(x, AISLE[0], z));
                let crown = vec3((x[0] + x[1]) / 2., AISLE[1], z);
                cord(&mut b.fine, &arch(feet[0], feet[1], crown), 0.26);
            }
            column(b, vec3(side * ROW, 0., z), AISLE[0]);
            for (w, c) in [(w, side * z), (pier, -side * z)] {
                footed(
                    &mut b.stone,
                    w,
                    [c - 0.45, c + 0.45],
                    [0., AISLE[0]],
                    [0., 0.26],
                );
                colonnette(&mut b.stone, w.at(c, 0., 0.36), 0.24, [0., AISLE[0]], 8);
            }
        }
    }
    // The aisles end at the west wall, and in the choir where the ambulatory begins.
    let west = &Wall::new(Vec3::Z * WEST, Vec3::NEG_Z);
    for (i, cell) in cells.into_iter().enumerate() {
        let u = [-cell[1], -cell[0]];
        let c = (u[0] + u[1]) / 2.;
        let seed = i + usize::from(side > 0.);
        painted_bay(b, west, u, c, 2.6, seed);
        for s in [-1., 1.] {
            framed(b, west, beside(c, s, [3.4, 6.2]), [4.9, 11.4], 0., true);
        }
    }
    let east = &Wall::new(Vec3::Z * APSE, Vec3::Z);
    let cells = [[22.4, 29.35], [29.35, 36.], [36., WALL]];
    // The first is slender: the outer wall of the ambulatory runs close behind it.
    let bays = [(26.4, 1.9), (32.7, 2.25), (39.3, 2.25)];
    for (i, (cell, (c, half))) in cells.into_iter().zip(bays).enumerate() {
        let u = beside(0., side, cell);
        let seed = 3 * i + usize::from(side > 0.);
        painted_bay(b, east, u, side * c, half, seed);
    }
    // Over the way into the ambulatory the wall follows its vault.
    let way = walk_way(side * PI / 2. - PI / 2.);
    let line = arch(way[0], way[1], way[2]);
    let mut hole: Hole = line.iter().map(|p| [p.x, 0., p.y]).collect();
    if hole[0][0] > hole[hole.len() - 1][0] {
        hole.reverse();
    }
    let field = [beside(0., side, [NAVE + THICK, 22.4]), [0., TOP]];
    pierced(&mut b.fine, east, field, 0., &hole);
    cord(&mut b.fine, &line, 0.26);
}

/// A tall blind window with painted ground and gold stars behind its tracery, a saint on a
/// bracket before it and small arches at the foot of the wall.
fn painted_bay(b: &mut Works, w: &Wall, u: Span, c: f32, half: f32, seed: usize) {
    const DEEP_IN: f32 = 0.6;
    let light = Light {
        c,
        half,
        sill: 5.,
        spring: 10.,
        rise: half * 1.65,
        deep: DEEP_IN,
        open: false,
    };
    light.cut(b, w, [u, [0., TOP]]);
    let g = &mut b.fine;
    let shape = Arch::new(c, half, light.spring, light.rise).curve(0., 7);
    g.brush(if seed % 2 == 0 { OXBLOOD } else { NIGHT });
    fill(g, w, &shape, light.sill, 0.03 - DEEP_IN);
    g.brush(GILT);
    for (row, y) in split([light.sill, light.spring + 1.2], 0.95)
        .iter()
        .enumerate()
    {
        for x in split([c - half, c + half], 0.75).iter().skip(row % 2) {
            let u = (x[0] + if row % 2 == 0 { x[1] } else { x[0] }) / 2.;
            let size = 0.13 + ((row * 3 + seed) % 4) as f32 * 0.02;
            star(
                g,
                w.at(u, y[1] - 0.4, 0.06 - DEEP_IN),
                w.along,
                w.up,
                w.out,
                size,
            );
        }
    }
    g.brush(WARM);
    let bracket = [
        [0.08, -1.],
        [0.3, -0.6],
        [0.36, -0.3],
        [0.62, -0.08],
        [0.62, 0.3],
        [0., 0.3],
    ];
    lathe(g, w.at(c, light.sill, 0.1), &bracket, 10);
    g.brush(STATUE);
    saint(g, w, vec2(c, light.sill + 0.3), 0.1, 3.3, seed);
    g.brush(WARM);
    moulding(g, w, u, [0., 0.5], 0., 0.25, STRING);
    moulding(g, w, u, [4.1, 4.45], 0., 0.2, STRING);
    for cell in split([u[0] + 0.3, u[1] - 0.3], 2.1) {
        framed(
            b,
            w,
            [cell[0] + 0.12, cell[1] - 0.12],
            [0.6, 3.9],
            0.,
            false,
        );
    }
}

/// One arm of the transept.
fn arm(b: &mut Works, side: f32) {
    let ribs = [24., 41.6, 59.2];
    for out in [-1., 1.] {
        // The long walls. `u` runs along x, one way or the other.
        let w = &Wall::new(MIDDLE + Vec3::Z * out * ARM, Vec3::Z * -out);
        let turn = -out * side;
        let arches = [[23.25, 4.4], [36., 5.9]].map(|a| [turn * a[0], a[1]]);
        let open = beside(0., turn, [SQUARE, WALL]);
        arcade(b, w, open, &arches, [8.9, 7.], 0.);
        let shut = beside(0., turn, [WALL, ARM_END]);
        let low = [48.83, 56.5, 64.17].map(|x| low_light(turn * x));
        openings(b, w, shut, [0., TOP], &low);
        moulding(&mut b.fine, w, shut, [4.1, 4.45], 0., 0.2, STRING);
        let piers = ribs.map(|x| turn * x);
        for c in piers {
            respond(b, w, c, TOP);
        }
        let u = beside(0., turn, [SQUARE, ARM_END]);
        gallery(b, w, u, &piers);
        let mut lights = vec![high_light(turn * 20.2, 0.5, false)];
        for x in [28.4, 37.2, 46., 54.8, 63.6] {
            lights.push(high_light(turn * x, 1.44, true));
        }
        openings(b, w, u, [SPRING, CROWN], &lights);
    }

    // The end wall: a blind arcade, five tall windows and the round one.
    let w = &Wall::new(MIDDLE + Vec3::X * side * ARM_END, Vec3::X * -side);
    let wide = [-ARM, ARM];
    panel(&mut b.fine, w, wide, [0., 11.], 0., 1.8);
    for cell in split([-ARM + 0.5, ARM - 0.5], 2.9) {
        framed(b, w, [cell[0] + 0.2, cell[1] - 0.2], [0.9, 9.8], 0., true);
    }
    let g = &mut b.fine;
    moulding(g, w, wide, [0., 0.6], 0., 0.25, STRING);
    moulding(g, w, wide, [10.5, 11.1], 0., 0.34, CORNICE);
    let lights = [-10.56, -5.28, 0., 5.28, 10.56].map(|c| Light {
        c,
        half: 1.45,
        sill: 12.2,
        spring: 17.8,
        rise: 2.7,
        deep: 1.44,
        open: true,
    });
    openings(b, w, wide, [11., 21.6], &lights);
    moulding(&mut b.fine, w, wide, [21.3, 21.9], 0., 0.3, STRING);
    let (at, r) = crossing::ROSE;
    eye(
        b,
        w,
        [wide, [21.6, CROWN]],
        at,
        r,
        crossing::ARM - 0.5 - ARM_END,
    );
}

/// A round window in a wall, with its wheel and a deep splay.
fn eye(b: &mut Works, w: &Wall, field: [Span; 2], at: Vec2, r: f32, deep: f32) {
    let splay = 0.6;
    let g = &mut b.fine;
    pierced(g, w, field, 0., &round_hole(at, r + splay, 24));
    g.brush(PALE);
    hoop(g, w, &ring(at, r, 40), &[vec2(0., -deep), vec2(splay, 0.)]);
    g.brush(WARM);
    let rim = ring(at, r + splay, 40);
    hoop(g, w, &rim, &roll(0., 0.4, -0.02, 0.3));
    hoop(g, w, &ring(at, r, 40), &roll(-0.12, 0.26, 0.1 - deep, 0.2));
    // High up and far off: the flat of the stone is enough.
    wheel(g, w, at, r - 0.02, [0.12 - deep; 2]);
}

/// The wall behind the west front, with the great door and the Great Rose.
fn west_wall(b: &mut Works) {
    let w = &Wall::new(Vec3::Z * WEST, Vec3::NEG_Z);
    let wide = [-NAVE, NAVE];
    let door = DOOR.curve(0., 12);
    let m = &mut b.stone;
    pierced(m, w, [wide, [0., TOP]], 0., &below(&door, 0.));
    sweep(m, w, &stilted(&door, 0.), &[vec2(0., -0.6), vec2(0., 0.)]);
    sweep(
        &mut b.fine,
        w,
        &stilted(&door, 0.),
        &roll(0.04, 0.4, -0.02, 0.3),
    );
    // Over the two heads of the door the outer stone shows its back. It stands in the fog of
    // the town, so the room has a face of its own before it.
    let outer = DOOR.curve(0., 16);
    let right = HEAD.curve(0., 8);
    let left = Arch::new(-HEAD.u, HEAD.half, HEAD.spring, HEAD.rise).curve(0., 8);
    let d = -0.58;
    for head in [&left, &right] {
        for pair in head.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let [y, z] = [p, q].map(|p| west_front::height(&outer, p.x).max(p.y));
            for [s, t] in split([0., 1.], 0.25) {
                let at = |p: Vec2, y: f32, share: f32| vec2(p.x, p.y + (y - p.y) * share);
                let field = [at(p, y, s), at(q, z, s), at(q, z, t), at(p, y, t)];
                b.fine.flat(w, field, d);
            }
        }
        sweep(&mut b.fine, w, head, &roll(0.02, 0.24, d - 0.02, 0.16));
    }

    // Under the rose there is room for a row of blind arches, but not for the gallery.
    let (at, r, glass) = GREAT_ROSE;
    let sill = 24.4;
    panel(&mut b.fine, w, wide, [TOP, sill], 0., 1.8);
    for cell in split([-NAVE + 0.4, NAVE - 0.4], 2.) {
        framed(
            b,
            w,
            [cell[0] + 0.1, cell[1] - 0.1],
            [TOP + 0.8, sill - 0.5],
            0.,
            false,
        );
    }
    let g = &mut b.fine;
    moulding(g, w, wide, [TOP, TOP + 0.6], 0., 0.34, CORNICE);
    moulding(g, w, wide, [sill - 0.3, sill + 0.2], 0., 0.3, STRING);
    let hole = round_hole(at, r + 0.45, 32);
    pierced(g, w, [wide, [sill, CROWN]], 0., &hole);
    let deep = glass - 0.06 - WEST;
    let circle = ring(at, r, 56);
    hoop(g, w, &circle, &[vec2(0., -deep), vec2(0.45, 0.)]);
    hoop(g, w, &ring(at, r + 0.45, 56), &roll(0., 0.5, 0.36, 0.3));
    hoop(
        g,
        w,
        &ring(at, r + 0.45, 56),
        &[vec2(0., 0.), vec2(0., 0.36)],
    );
    wheel(g, w, at, r, [-deep, 0.24 - deep]);
}

/// The ring over the crossing, the drum on it and the dome.
const RING: f32 = SPRING + SQUARE;
const DRUM_TOP: f32 = 60.4;
const DOME_TOP: f32 = 80.;

fn crossing_and_dome(b: &mut Works) {
    // The four great piers.
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let at = MIDDLE + vec3(x, 0., z) * SQUARE;
        for out in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
            let w = &Wall::new(at, out);
            let m = &mut b.stone;
            // A little wider than its solid, to hide the ends of the ceilings over the aisles.
            panel(m, w, [-2.25, 2.25], [0., SPRING + 0.6], 2.25, 1.8);
            panel(m, w, [-2.75, 2.75], [0., 0.9], 2.75, 1.7);
            shelf(m, w, [-2.75, 2.75], 0.9, [2.25, 2.75], 1.);
            for (u, r) in [
                (-1.55, 0.24),
                (-0.8, 0.18),
                (0., 0.34),
                (0.8, 0.18),
                (1.55, 0.24),
            ] {
                // Its base, wider than the shaft, stays on the plinth.
                let d = 2.27_f32.min(2.72 - 1.75 * r);
                colonnette(m, w.at(u, 0., d), r, [0.9, SPRING - 0.3], 8);
            }
            let g = &mut b.fine;
            moulding(
                g,
                w,
                [-2.35, 2.35],
                [SPRING - 0.5, SPRING],
                2.25,
                0.5,
                CORNICE,
            );
        }
    }
    // Over the arches the wall goes up to four round lines, the feet of the pendentives.
    let eye = MIDDLE.with_y(SPRING);
    for (out, half) in [
        (Vec3::Z, NAVE),
        (Vec3::X, ARM),
        (Vec3::NEG_Z, NAVE),
        (Vec3::NEG_X, ARM),
    ] {
        let w = &Wall::new(MIDDLE + out * SQUARE, -out);
        let edge = |u: f32| {
            let low = SPRING + (CROWN - SPRING) * height((u.abs() / half).min(1.));
            let high = SPRING + (SQUARE * SQUARE - u * u).max(0.).sqrt();
            [vec2(u, low), vec2(u, high.max(low))]
        };
        let g = &mut b.fine;
        for [u, v] in split([-SQUARE, SQUARE], 0.8) {
            let ([a, c], [e, k]) = (edge(u), edge(v));
            for [s, t] in split([0., 1.], 0.34) {
                let points = [a.lerp(c, s), e.lerp(k, s), e.lerp(k, t), a.lerp(c, t)];
                g.flat(w, points, 0.);
            }
        }
        let feet = [-half, half].map(|u| w.at(u, SPRING, 0.));
        let line = arch(feet[0], feet[1], w.at(0., CROWN, 0.));
        cord(g, &line, 0.5);
        for shift in [-0.62, 0.62] {
            let beside: Vec<Vec3> = line.iter().map(|&p| p + w.out * shift).collect();
            cord(g, &beside, 0.24);
        }
    }
    // The pendentives are parts of one sphere through the heads of the piers.
    let sphere = SQUARE * 2.0_f32.sqrt();
    let rows = 8;
    let column = |corner: usize, share: f32| -> Vec<Vec3> {
        (0..=rows)
            .map(|i| {
                let y = SQUARE * i as f32 / rows as f32;
                let r = (sphere * sphere - y * y).sqrt();
                let first = (SQUARE / r).min(1.).acos();
                let turn = first + (PI / 2. - 2. * first) * share;
                let (sin, cos) = (turn + corner as f32 * PI / 2.).sin_cos();
                eye + vec3(cos * r, y, sin * r)
            })
            .collect()
    };
    for corner in 0..4 {
        for [s, t] in split([0., 1.], 0.125) {
            web(&mut b.webs, &column(corner, s), &column(corner, t), eye);
        }
    }
    let g = &mut b.fine;
    g.brush(GILT);
    cord(g, &circle(MIDDLE.with_y(RING), SQUARE - 0.05, 64), 0.3);
    g.brush(WARM);
    cord(
        g,
        &circle(MIDDLE.with_y(RING + 0.8), SQUARE - 0.05, 64),
        0.6,
    );

    // Sixteen tall windows, and as many gilded ribs to a painted sky.
    let way = |i: usize| {
        let (sin, cos) = (TAU * i as f32 / 32.).sin_cos();
        vec3(cos, 0., sin)
    };
    let half = SQUARE * (PI / 16.).tan();
    let corner = SQUARE / (PI / 16.).cos();
    let foot = MIDDLE.with_y(DRUM_TOP);
    let crown = MIDDLE.with_y(DOME_TOP);
    for i in 0..16 {
        let out = way(2 * i + 1);
        let w = &Wall::new(MIDDLE + out * SQUARE, -out);
        let light = Light {
            c: 0.,
            half: 1.45,
            sill: 47.4,
            spring: 55.4,
            rise: 2.7,
            deep: 0.7,
            open: true,
        };
        light.cut(b, w, [[-half, half], [RING, DRUM_TOP]]);
        let g = &mut b.fine;
        moulding(g, w, [-half, half], [45.6, 46.2], 0., 0.3, STRING);
        let shaft = MIDDLE + way(2 * i) * (corner - 0.12);
        hanging(g, shaft, 0.27, [46.6, DRUM_TOP - 0.2], 8);
        moulding(
            g,
            w,
            [-half, half],
            [DRUM_TOP - 0.7, DRUM_TOP],
            0.,
            0.5,
            CORNICE,
        );
        let [a, c] = [2 * i, 2 * i + 2].map(|i| leap(foot + way(i) * corner, crown));
        b.webs.brush(NIGHT);
        web(&mut b.webs, &a, &c, foot);
        b.webs.brush(WARM);
        g.brush(GILT);
        cord(g, &a, 0.2);
        stars(g, &a, &c, i);
        g.brush(WARM);
    }
    let g = &mut b.fine;
    g.brush(GILT);
    cord(g, &circle(MIDDLE.with_y(DOME_TOP - 0.35), 1.9, 24), 0.3);
    g.brush(WARM);
}

/// A star of eight points.
fn star(g: &mut Carving, at: Vec3, side: Vec3, up: Vec3, normal: Vec3, size: f32) {
    for turn in 0..4 {
        let (sin, cos) = (PI * turn as f32 / 4.).sin_cos();
        let long = (side * cos + up * sin) * size * if turn % 2 == 0 { 1.7 } else { 1. };
        let thin = (up * cos - side * sin) * size * 0.24;
        g.face(
            [at - long, at - thin, at + long, at + thin],
            normal,
            [Vec2::ZERO; 4],
        );
    }
}

/// Gold stars on one side of the dome, between two ribs.
fn stars(g: &mut Carving, a: &[Vec3], b: &[Vec3], seed: usize) {
    for i in 1..a.len() - 1 {
        let n = if i < 4 { 3 } else { 2 };
        for k in 0..n {
            let odd = (seed * 5 + i * 3 + k * 7) % 11;
            let across = (k as f32 + 0.5 + (odd as f32 - 5.) * 0.03) / n as f32;
            let climb = 0.25 + odd as f32 * 0.045;
            let low = a[i].lerp(b[i], across);
            let at = low.lerp(a[i + 1].lerp(b[i + 1], across), climb);
            // Where the ribs run together under the crown there is no room for them.
            if at.with_y(0.).distance(MIDDLE) < 3.6 {
                continue;
            }
            let side = (b[i] - a[i]).normalize();
            let up = (a[i + 1] - a[i]).normalize();
            let normal = side.cross(up);
            let normal = if normal.y > 0. { -normal } else { normal };
            let size = 0.42 + (odd % 4) as f32 * 0.09;
            star(g, at + normal * 0.07, side, up, normal, size);
        }
    }
}

/// The way from the middle of the apse at an angle: 0 is north, a quarter turn is east.
fn way(turn: f32) -> Vec3 {
    vec3(turn.cos(), 0., -turn.sin())
}

/// The feet and the crown of the vault over the ambulatory at one angle.
fn walk_way(turn: f32) -> [Vec3; 3] {
    let centre = Vec3::Z * APSE;
    let (inner, outer) = (NAVE + THICK, 22.5);
    let turn = way(turn);
    [
        centre + turn * inner + Vec3::Y * WALK[0],
        centre + turn * outer + Vec3::Y * WALK[0],
        centre + turn * (inner + outer) / 2. + Vec3::Y * WALK[1],
    ]
}

const SIDES: usize = 7;

/// Seven tall sides round the high altar, each open below to the ambulatory behind.
fn apse(b: &mut Works) {
    let centre = Vec3::Z * APSE;
    let step = PI / SIDES as f32;
    let half = NAVE * (step / 2.).tan();
    let key = centre + Vec3::Y * CROWN;
    let eye = centre + Vec3::Y * SPRING;
    for i in 0..SIDES {
        let out = way((i as f32 + 0.5) * step);
        let w = &Wall::new(centre + out * NAVE, -out);
        let u = [-half, half];
        let wider = THICK * (step / 2.).tan();
        arcade(b, w, u, &[[0., half - 0.75]], [8.4, 5.], wider);
        gallery(b, w, u, &[]);
        let mut light = high_light(0., 1.34, true);
        light.half = 1.75;
        light.sill = 28.;
        light.cut(b, w, [u, [SPRING, CROWN]]);
        // A web from either rib to the arch over the window.
        let head = w.at(0., CROWN, 0.);
        let g = &mut b.fine;
        for end in u {
            let corner = w.at(end, SPRING, 0.);
            let rib = leap(corner, key);
            web(&mut b.webs, &rib, &leap(corner, head), eye);
            if end < 0. {
                cord(g, &rib, 0.24);
            }
        }
    }
    let boss = [[0., -0.9], [0.4, -0.8], [0.8, -0.3], [0.8, 0.]];
    lathe(&mut b.fine, key, &boss, 10);
    for i in 0..=SIDES {
        let out = way(i as f32 * step);
        // At both ends the pier of the choir stands here already.
        let at = centre + out * (NAVE / (step / 2.).cos());
        let shaft = at - out * 0.12;
        colonnette(&mut b.stone, shaft, 0.34, [0.75, SPRING], 10);
        for side in [-1., 1.] {
            let beside = shaft + out.cross(Vec3::Y) * side * 0.42 + out * 0.06;
            colonnette(&mut b.stone, beside, 0.17, [0.75, SPRING], 6);
        }
        let back = centre + out * ((NAVE + THICK) / (step / 2.).cos());
        colonnette(&mut b.stone, back, 0.3, [0.75, WALK[0]], 8);
        for (at, wide) in [(at + out * 0.2, 1.1), (back, 0.62)] {
            let foot = [[wide, 0.], [wide, 0.6], [wide - 0.1, 0.75], [0., 0.75]];
            lathe(&mut b.stone, at, &foot, 10);
        }
    }

    // The ambulatory: a round tunnel with a rib at every column along its outer wall.
    const PARTS: usize = 24;
    let g = &mut b.fine;
    for i in 0..PARTS {
        let [a, c] = [i, i + 1].map(|i| walk_way(PI * i as f32 / PARTS as f32));
        let eye = ((a[2] + c[2]) / 2.).with_y(WALK[0]);
        for k in 0..2 {
            web(&mut b.webs, &leap(a[k], a[2]), &leap(c[k], c[2]), eye);
        }
        if i % 2 == 0 && i > 0 {
            cord(g, &arch(a[0], a[1], a[2]), 0.18);
        }
        cord(g, &[a[2], c[2]], 0.1);
    }
    const WALLS: usize = 12;
    let step = PI / WALLS as f32;
    let reach = 22.3;
    let half = reach * (step / 2.).tan();
    for i in 0..WALLS {
        let out = way((i as f32 + 0.5) * step);
        let w = &Wall::new(centre + out * reach, -out);
        // Behind these two the aisle of the choir ends.
        let blind = i == 2 || i == 9;
        let light = Light {
            c: 0.,
            half: 1.3,
            sill: 5.,
            spring: 11.,
            rise: 2.4,
            deep: if blind { 0.5 } else { 1.37 },
            open: !blind,
        };
        light.cut(b, w, [[-half, half], [0., TOP]]);
        moulding(&mut b.fine, w, [-half, half], [4.1, 4.45], 0., 0.2, STRING);
        for u in [[-half + 0.5, 0.], [0., half - 0.5]] {
            framed(b, w, [u[0] + 0.1, u[1] - 0.1], [0.6, 3.9], 0., false);
        }
    }
}

/// A side altar: a table of stone, and over it a saint under a canopy between two panels.
fn chapel(b: &mut Works, side: f32, z: f32, seed: usize) {
    let w = &Wall::new(vec3(side * WALL, 0., 0.), Vec3::X * -side);
    let u = side * z;
    // The table stands where its solid is: `scene.rs`.
    let table = [2.6, 5.8];
    let m = &mut b.stone;
    footed(
        m,
        w,
        [u - 2.4, u + 2.4],
        [0., 0.98],
        [table[0] + 0.2, table[1] - 0.2],
    );
    let rear = &Wall::new(w.at(0., 0., table[0] + 0.2), -w.out);
    panel(m, rear, [-u - 2.4, -u + 2.4], [0., 0.98], 0., 1.6);
    m.brush(PALE);
    block(m, w, [u - 2.6, u + 2.6], [0.98, 1.14], table);
    let rear = &Wall::new(w.at(0., 0., table[0]), -w.out);
    panel(m, rear, [-u - 2.6, -u + 2.6], [0.98, 1.14], 0., 6.);
    m.brush(WARM);
    footed(m, w, [u - 1.7, u + 1.7], [0., 2.2], [0., 0.62]);
    // Three painted niches under gables: a tall one for the saint, a low one on either side.
    let ground = if seed % 2 == 0 { NIGHT } else { OXBLOOD };
    for (c, half, spring) in [(0., 0.72, 4.7), (-1.15, 0.36, 3.9), (1.15, 0.36, 3.9)] {
        let c = u + c;
        let rise = half * 1.6;
        let edge = half + 0.1;
        let top = spring + rise + 0.25;
        let shape = Arch::new(c, half, spring, rise).curve(0., 6);
        let g = &mut b.fine;
        let field = [[c - edge, c + edge], [2.2, top]];
        pierced(g, w, field, 0.55, &below(&shape, 2.4));
        for (x, s) in [(c - edge, -1.), (c + edge, 1.)] {
            cheek(g, w, x, [2.2, top], [0., 0.55], s);
        }
        sweep(
            g,
            w,
            &stilted(&shape, 2.4),
            &[vec2(0., 0.15), vec2(0., 0.55)],
        );
        shelf(g, w, [c - half, c + half], 2.4, [0.15, 0.55], 1.);
        g.brush(ground);
        // Before the small arches along the foot of the wall.
        fill(g, w, &shape, 2.4, 0.15);
        g.brush(GILT);
        gablet(g, w, c, edge, [top, top + half * 2.6], 0.2, 0.35);
        sweep(g, w, &shape, &roll(0.02, 0.12, 0.53, 0.1));
        for y in [3., 3.6, 4.2] {
            star(g, w.at(c, y, 0.17), w.along, w.up, w.out, 0.09);
        }
        g.brush(WARM);
    }
    b.fine.brush(STATUE);
    saint(&mut b.fine, w, vec2(u, 2.42), 0.36, 2.3, seed);
    b.fine.brush(WARM);
}

/// One leaf of the great door, folded back along the wall of the nave.
fn door_leaf(b: &mut Works, side: f32) {
    const TALL: f32 = 8.2;
    for (face, d) in [(-side, -5.05), (side, 5.35)] {
        let w = &Wall::new(Vec3::ZERO, Vec3::X * face);
        let u = beside(0., -face, [71.6, 77.3]);
        for (i, board) in split(u, 0.52).into_iter().enumerate() {
            // No light falls on their flat sides, so the wood itself is pale.
            let shade = 2.3 + ((i * 7) % 5) as f32 * 0.16;
            b.wood.brush([shade * 1.1, shade * 0.86, shade * 0.62]);
            let lift = if i % 2 == 0 { 0. } else { 0.02 };
            footed(&mut b.wood, w, board, [0.04, TALL], [d - 0.15, d + lift]);
        }
        b.wood.brush([0.10, 0.095, 0.09]);
        for y in [0.9, 3.2, 5.6, 7.6] {
            block(&mut b.wood, w, u, [y - 0.11, y + 0.11], [d, d + 0.06]);
        }
    }
}

/// Four sides and the top of a block that stands free.
fn chest(m: &mut Carving, low: Vec3, high: Vec3) {
    let middle = (low + high) / 2.;
    let half = (high - low) / 2.;
    for out in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
        let w = &Wall::new(middle.with_y(0.), out);
        let (wide, deep) = if out.x == 0. {
            (half.x, half.z)
        } else {
            (half.z, half.x)
        };
        panel(m, w, [-wide, wide], [low.y, high.y], deep, 1.6);
        if out == Vec3::Z {
            shelf(m, w, [-wide, wide], high.y, [-deep, deep], 1.);
        }
    }
}

/// The high altar before the steps: a red front under gilt arches, a table of pale stone and
/// the gilt house of the sacrament, which carries the great candle: `scene.rs`.
fn high_altar(b: &mut Works) {
    let m = &mut b.stone;
    m.brush(OXBLOOD);
    chest(m, vec3(-3.2, 0., -76.95), vec3(3.2, 2.5, -75.25));
    m.brush(PALE);
    chest(m, vec3(-3.45, 0., -77.1), vec3(3.45, 0.22, -75.05));
    chest(m, vec3(-3.6, 2.45, -77.25), vec3(3.6, 2.75, -74.95));
    shelf(
        m,
        &Wall::new(Vec3::ZERO, Vec3::Z),
        [-3.6, 3.6],
        2.45,
        [-77.25, -74.95],
        -1.,
    );
    m.brush(GILT);
    chest(m, vec3(-0.8, 2.75, -76.7), vec3(0.8, 4., -75.7));
    chest(m, vec3(-0.92, 4., -76.82), vec3(0.92, 4.175, -75.58));
    m.brush(WARM);
    b.fine.brush(GILT);
    b.thin.brush(GILT);
    let front = &Wall::new(Vec3::Z * -75.25, Vec3::Z);
    for cell in split([-3.1, 3.1], 1.05) {
        framed(
            b,
            front,
            [cell[0] + 0.06, cell[1] - 0.06],
            [0.3, 2.4],
            0.,
            false,
        );
    }
    let face = &Wall::new(Vec3::Z * -75.7, Vec3::Z);
    framed(b, face, [-0.42, 0.42], [2.8, 3.95], 0., false);
    let g = &mut b.fine;
    for x in [-0.62, 0.62] {
        colonnette(g, face.at(x, 0., 0.05), 0.07, [2.75, 4.], 6);
        gablet(g, face, x, 0.2, [4.175, 4.7], -0.12, 0.2);
    }
    b.fine.brush(WARM);
    b.thin.brush(WARM);
}

/// A gilded canopy of stone over the high altar, on the four columns that stand there.
fn ciborium(b: &mut Works) {
    let at = vec3(0., 0., -83.55);
    let foot = 11.1;
    let m = &mut b.stone;
    m.brush(GILT);
    b.fine.brush(GILT);
    for (out, half, deep) in [
        (Vec3::Z, 4.9, 3.2),
        (Vec3::X, 3.2, 4.9),
        (Vec3::NEG_Z, 4.9, 3.2),
        (Vec3::NEG_X, 3.2, 4.9),
    ] {
        let w = &Wall::new(at, out);
        let s = half - 0.85;
        let line = Arch::new(0., s, foot, 4.4).curve(0., 8);
        let field = [[-half, half], [foot, 16.4]];
        let m = &mut b.stone;
        pierced(m, w, field, deep, &below(&line, foot));
        let rear = &Wall::new(at + out * (deep - 0.6), -out);
        pierced(m, rear, field, 0., &below(&line, foot));
        sweep(m, w, &line, &[vec2(0., deep - 0.6), vec2(0., deep)]);
        let g = &mut b.fine;
        sweep(g, w, &line, &roll(0.04, 0.3, deep - 0.02, 0.2));
        moulding(
            g,
            w,
            [-half - 0.1, half + 0.1],
            [16., 16.5],
            deep,
            0.3,
            CORNICE,
        );
        let tip = 16.4 + half * 0.95;
        gablet(g, w, 0., half * 0.8, [16.5, tip], deep - 0.35, 0.3);
        for side in [-1., 1.] {
            let (a, c) = (vec2(side * half * 0.82, 16.5), vec2(0., tip + 0.1));
            for k in 0..6 {
                let p = a.lerp(c, (k as f32 + 0.5) / 6.);
                bud(g, w.at(p.x, p.y, deep - 0.1), Vec3::Y + w.along * side, 0.3);
            }
        }
        hoop(
            g,
            w,
            &ring(vec2(0., 17.7), 0.62, 16),
            &roll(0., 0.2, deep - 0.06, 0.16),
        );
    }
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        Pinnacle {
            half: 0.42,
            foot: 15.2,
            shaft: 2.4,
            top: 22.6,
            buds: 4,
            size: 0.24,
        }
        .raise(&mut b.fine, at + vec3(x * 4.6, 0., z * 2.9));
    }
    let deck = &Wall::new(at, Vec3::Z);
    shelf(&mut b.stone, deck, [-4.9, 4.9], 16.4, [-3.2, 3.2], 1.);
    shelf(&mut b.stone, deck, [-4.9, 4.9], 15.6, [-3.2, 3.2], -1.);
    spire(&mut b.fine, at, 1.9, [16.4, 27.], 8, 0.42);
    b.stone.brush(WARM);
    b.fine.brush(WARM);
}

/// Worn flags, a darker way from the great door to the altar, and at the crossing the
/// old stone with eight sides on which people stand to see both lights.
fn pave(m: &mut Carving) {
    let flat = &Wall::new(Vec3::ZERO, Vec3::Z);
    let plain = [1., 0.93, 0.83];
    let dark = [0.5, 0.43, 0.36];
    let warm = [0.80, 0.70, 0.58];
    let bands = [
        ([-43.2, -3.5], plain),
        ([-3.5, -3.05], dark),
        ([-3.05, 3.05], warm),
        ([3.05, 3.5], dark),
        ([3.5, 43.2], plain),
    ];
    for (x, colour) in bands {
        for u in split(x, 3.) {
            for z in split([APSE, FLOOR_END], 3.) {
                // The noon sun reaches as far in as this. The stone there is as dark as the
                // flags outside, or it would blaze white in the door.
                let door = z[0] > 74. && (u[0] + u[1]).abs() < 14.;
                m.brush(if door { [0.40, 0.355, 0.30] } else { colour });
                shelf(m, flat, u, 0., z, 1.);
            }
        }
    }
    m.brush(plain);
    for side in [-1., 1.] {
        for u in split(beside(0., side, [43.2, ARM_END + 0.2]), 3.) {
            for z in split([-38.2, -7.8], 3.) {
                shelf(m, flat, u, 0., z, 1.);
            }
        }
    }
    let centre = Vec3::Z * APSE;
    for i in 0..24 {
        let [a, c] = [i, i + 1].map(|i| way(PI * i as f32 / 24.));
        for r in split([0., 22.7], 4.) {
            let corners = [a * r[0], c * r[0], c * r[1], a * r[1]];
            m.face(
                corners.map(|p| centre + p),
                Vec3::Y,
                corners.map(|p| p.xz()),
            );
        }
    }
    for (r, y, colour) in [
        (9.6, 0.012, dark),
        (9., 0.018, plain),
        (5.4, 0.024, dark),
        (5., 0.03, warm),
        (2., 0.036, dark),
        (1.75, 0.042, plain),
    ] {
        m.brush(colour);
        for i in 0..8 {
            let [a, c] = [i, i + 1].map(|i| way(TAU * (i as f32 + 0.5) / 8.) * r);
            let points = [Vec3::ZERO, a, c];
            m.face(
                points.map(|p| MIDDLE + p + Vec3::Y * y),
                Vec3::Y,
                points.map(|p| p.xz()),
            );
        }
    }
}

/// What a batch of the room is made of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Surface {
    Stone,
    Vault,
    Glass,
    Oak,
    Floor,
}

/// A name, the mesh, what it is made of and whether it casts shadows.
pub(crate) type Batch = (&'static str, Mesh, Surface, bool);

/// The room, ready to be set up by `scene.rs`, and the corners of its low glass.
pub(crate) fn batches() -> (Vec<Batch>, Vec<(Vec3, Vec2, Vec3)>) {
    let Room { works, floor } = cut();
    let glass = low_glass(&works.glass.mesh);
    let batch = |name, carving: Carving, surface, shadow| -> Batch {
        (name, carving.mesh.into_mesh(), surface, shadow)
    };
    let batches = vec![
        batch("Lanthorn piers", works.stone, Surface::Stone, true),
        batch("Lanthorn carving within", works.fine, Surface::Stone, false),
        batch("Lanthorn vaults", works.webs, Surface::Vault, false),
        batch("Lanthorn wall arches", works.thin, Surface::Stone, false),
        batch(
            "Lanthorn windows within",
            works.glass,
            Surface::Glass,
            false,
        ),
        batch("Lanthorn great door", works.wood, Surface::Oak, true),
        batch("Lanthorn floor", floor, Surface::Floor, false),
    ];
    (batches, glass)
}

/// The glass of the round windows within, as a unit disc: the Great Rose first.
pub(crate) fn roses() -> [Transform; 3] {
    let (at, r, glass) = GREAT_ROSE;
    let west = pane(&Wall::new(Vec3::ZERO, Vec3::NEG_Z), at, r, 0.05 - glass);
    let (at, r) = crossing::ROSE;
    let [south, north] = [-1., 1.].map(|side| {
        let w = Wall::new(
            MIDDLE + Vec3::X * side * (crossing::ARM - 0.5),
            Vec3::X * -side,
        );
        pane(&w, at, r, 0.)
    });
    [west, south, north]
}

/// The corners of the glass near the floor, three to a pane, for the colours that the sun
/// lays there: where they are, their place in the picture, the way in.
fn low_glass(mesh: &MeshData) -> Vec<(Vec3, Vec2, Vec3)> {
    let corner = |&i: &u32| {
        let i = i as usize;
        let at = Vec3::from(mesh.positions[i]);
        (at, Vec2::from(mesh.uvs[i]), Vec3::from(mesh.normals[i]))
    };
    let panes = mesh.indices.chunks_exact(3);
    panes
        .filter(|pane| {
            let at = mesh.positions[pane[0] as usize];
            // Those of the ambulatory look away from the sun all day.
            at[1] < 22. && at[2] > APSE
        })
        .flatten()
        .map(corner)
        .collect()
}

/// The columns and walls that stand on the floor and that `scene.rs` has no solid for.
pub(crate) fn solids() -> Vec<[Vec3; 2]> {
    let mut solids = Vec::new();
    let mut post = |x: f32, z: f32, half: Vec2, top: f32| {
        solids.push([
            vec3(x - half.x, 0., z - half.y),
            vec3(x + half.x, top, z + half.y),
        ]);
    };
    let round = Vec2::splat(0.62);
    for side in [-1., 1.] {
        for z in [72., 56., 40., 24., 8., -54., -70.] {
            post(side * ROW, z, round, AISLE[0]);
        }
        // Between the two arches from the aisles into each arm.
        for z in [-7.45, -38.55] {
            post(side * 28.87, z, vec2(1.1, 0.7), TOP);
        }
        // Half of the high altar.
        post(side * 1.8, -76.1, vec2(1.8, 1.15), 2.75);
        // From the last pier of the nave to the west wall, and beside the ambulatory.
        post(side * (NAVE + THICK / 2.), 76.9, vec2(THICK / 2., 0.6), TOP);
        post(
            side * (22.4 + WALL) / 2.,
            APSE - 0.5,
            vec2((WALL - 22.4) / 2., 0.5),
            TOP,
        );
    }
    for i in 1..SIDES {
        let at = way(i as f32 * PI / SIDES as f32) * 13.95;
        post(at.x, APSE + at.z, Vec2::splat(0.7), TOP);
    }
    solids
}

/// The glow of the painted glass by day. By night the windows are dark within.
pub(crate) fn glow(day: f32) -> LinearRgba {
    NOON * day
}
