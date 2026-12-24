//! The west front: three portals, the gallery of kings, the Great Rose under its arch, the
//! gable between the towers. `x` runs north, `y` up from the church floor and `z` out
//! towards the Gradine.
//!
//! Nobody walks nearer than z = 81.5, so whatever stands below 2.5 m ends at [`OUT`]. The
//! depth is won inward: the walls between the buttresses stand almost three metres back.

use super::{
    Works,
    carve::*,
    rose::{GABLE_ROSE, GREAT_ROSE, wheel},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_4, TAU};

/// How far out anything may stand at the height of people.
pub(super) const OUT: f32 = 81.35;
/// The wall behind the portals and the gallery.
pub(super) const NAVE: f32 = 78.6;
/// The wall of the towers. Its glass has to clear the shafts behind it, which end at 79.1.
const TOWER: f32 = 79.7;
/// The wall of the rose and of the gable.
const FIELD: f32 = 79.6;
/// The outer wall over the tall blind arches.
const BAND: f32 = 80.5;
const BASE: f32 = 1.5;
/// Walls go on down into the soil, so that no slit shows where it lies a little low.
pub(super) const GROUND: f32 = -0.4;
/// The gallery of kings, and the sills over it.
const WALK: Span = [17.4, 20.5];
const SILL: f32 = 21.;
/// The scaffold of the north tower stands on this ledge.
pub(super) const LEDGE: f32 = 30.;
pub(super) const EAVES: f32 = 41.5;
const ROSE: Vec2 = GREAT_ROSE.0;
const ROSE_RADIUS: f32 = 7.;

// Buttresses and the bays between them, from the middle outward on either side.
pub(super) const B1: Span = [13.4, 16.2];
pub(super) const AISLE: Span = [16.2, 22.8];
pub(super) const B2: Span = [22.8, 24.4];
pub(super) const B3: Span = [24.4, 26.9];
pub(super) const BAY: Span = [26.9, 39.8];
pub(super) const B4: Span = [39.8, 42.9];
pub(super) const END: Span = [42.9, 45.];

/// The main door: 11 m clear at the ground.
pub(super) const DOOR: Arch = Arch {
    u: 0.,
    half: 5.5,
    spring: 5.6,
    rise: 8.6,
};
/// The two heads over its leaves meet in a boss that hangs in the middle, over everybody.
pub(super) const HEAD: Arch = Arch {
    u: 2.75,
    half: 2.75,
    spring: 5.,
    rise: 3.3,
};
/// Under this height nothing hangs in the door, and over it all is stone.
pub(super) const HEADROOM: f32 = 4.6;
pub(super) const DOOR_TOP: f32 = HEAD.spring + HEAD.rise;
/// Its five orders, each so wide and so deep.
pub(super) const ORDERS: usize = 5;
pub(super) const ORDER: Vec2 = vec2(0.46, 0.5);
pub(super) const PORCH: f32 = OUT - 0.1;
/// The floor of the church ends here, in the shade behind the doors.
pub(super) const FLOOR_END: f32 = 78.;

pub(super) fn front() -> Wall {
    Wall::new(Vec3::ZERO, Vec3::Z)
}

pub(super) fn build(b: &mut Works) {
    walls(b);
    piers(b);
    main_portal(b);
    for side in [-1., 1.] {
        side_portal(b, side * (AISLE[0] + AISLE[1]) / 2.);
        gallery(b, beside(0., side, AISLE), 4);
    }
    gallery(b, [-B1[0], B1[0]], 16);
    rose(b);
    cornices(b);
    great_gable(b);
}

/// The walls between the buttresses.
fn walls(b: &mut Works) {
    let w = &front();
    let behind = below(&DOOR.curve(0.3, 12), DOOR.spring);
    let field = [[-9.2, 9.2], [DOOR.spring, WALK[0]]];
    pierced(&mut b.stone, w, field, NAVE, &behind);
    for side in [-1., 1.] {
        // Beside the main door, two rows of saints.
        let u = beside(0., side, [8.9, B1[0]]);
        plinth(&mut b.stone, w, u, NAVE, 80.7);
        let mut row = Niches {
            u,
            n: 2,
            y: [BASE, 9.],
            front: 79.95,
            back: NAVE,
            pier: 0.3,
            windows: 0..0,
            saints: 2.6,
        };
        row.build(b);
        moulding(&mut b.fine, w, u, [8.95, 9.35], 79.9, 0.3, STRING);
        row.y = [9.3, WALK[0]];
        row.saints = 2.5;
        row.build(b);
        let jamb = [NAVE, 79.95];
        cheek(&mut b.stone, w, side * 8.9, [0., WALK[0]], jamb, -side);

        // The aisle, behind the side door and up to its cornice.
        let u = beside(0., side, AISLE);
        panel(&mut b.stone, w, u, [0., WALK[0]], NAVE, 1.2);
        stain(&mut b.soot, w, u, [10.4, WALK[0] - 0.35], NAVE);
        for x in [AISLE[0] + 0.35, AISLE[1] - 0.35] {
            let foot = w.at(side * x, 0., NAVE + 0.1);
            colonnette(&mut b.thin, foot, 0.16, [0., WALK[0] - 0.4], 5);
        }
        tall_bay(b, u, NAVE, [SILL, 39.]);

        // The tower: niches below, two tall windows above, a shaft all the way between.
        let u = beside(0., side, BAY);
        let middle = (u[0] + u[1]) / 2.;
        plinth(&mut b.stone, w, u, TOWER, OUT - 0.35);
        Niches {
            u,
            n: 4,
            y: [BASE, 10.6],
            front: 80.4,
            back: TOWER,
            pier: 0.36,
            windows: 1..3,
            saints: 0.,
        }
        .build(b);
        moulding(&mut b.fine, w, u, [10.5, 11.3], 80.35, 0.4, CORNICE);
        shelf(&mut b.stone, w, u, 11.3, [TOWER, 80.7], 1.);
        tall_bay(b, [u[0], middle], TOWER, [11.3, 28.7]);
        tall_bay(b, [middle, u[1]], TOWER, [11.3, 28.7]);
        let mullion = [middle - 0.45, middle + 0.45];
        let depth = [BAND - 0.1, BAND + 0.35];
        footed(&mut b.stone, w, mullion, [BASE, 28.7], depth);
        let seat = [middle - 0.75, middle + 0.75];
        footed(&mut b.stone, w, seat, [GROUND, BASE], [TOWER, OUT - 0.1]);
        for (x, d) in [(-0.33, 0.33), (0., 0.42), (0.33, 0.33)] {
            let foot = w.at(middle + x, 0., BAND + d);
            colonnette(&mut b.thin, foot, 0.15, [BASE, 28.7], 5);
        }

        // The corner is the end of the aisle wall, below the shoulder of the tower.
        let u = beside(0., side, END);
        plinth(&mut b.stone, w, u, 78.2, OUT - 0.35);
        footed(&mut b.stone, w, u, [BASE, 25.], [78.2, 80.55]);
        stain(&mut b.soot, w, u, [10.5, 17.5], 80.55);
        stain(&mut b.soot, w, u, [19.5, 25.], 80.55);
        slope(&mut b.stone, w, u, [25., 28.6], [78.2, 80.55], 78.2);
        let rear = Wall::new(Vec3::ZERO, Vec3::NEG_Z);
        panel(&mut b.stone, &rear, [-u[1], -u[0]], [17., 28.6], -78.2, 1.6);
        moulding(&mut b.fine, w, u, [17.5, 17.95], 80.55, 0.2, STRING);
        let inner = [u[0] + 0.3, u[1] - 0.3];
        framed(b, w, inner, [2., 9.8], 80.55, true);
        framed(b, w, inner, [10.2, 17.2], 80.55, true);
        framed(b, w, inner, [18.3, 24.6], 80.55, true);
        Pinnacle {
            half: 0.6,
            foot: 25.4,
            shaft: 3.4,
            top: 38.5,
            buds: 5,
            size: 0.24,
        }
        .raise(&mut b.fine, w.at(side * 44.1, 0., 79.9));
    }
}

fn plinth(m: &mut Carving, w: &Wall, u: Span, back: f32, d: f32) {
    footed(m, w, u, [GROUND, BASE - 0.35], [back, d]);
    slope(m, w, u, [BASE - 0.35, BASE], [d - 0.3, d], back);
    shelf(m, w, u, BASE, [back, d - 0.3], 1.);
}

/// A blind field: a pointed arch in slender rolls laid on the wall. A wide one can hold
/// two smaller arches and a ring.
pub(super) fn framed(b: &mut Works, w: &Wall, u: Span, y: Span, d: f32, cusped: bool) {
    let g = &mut b.thin;
    let (c, s) = ((u[0] + u[1]) / 2., (u[1] - u[0]) / 2.);
    let spring = y[1] - s * 1.7;
    let arch = Arch::new(c, s - 0.1, spring, s * 1.55).curve(0., 5);
    sweep(g, w, &stilted(&arch, y[0]), &roll(0., 0.13, d, 0.12));
    if cusped && s > 0.45 {
        for side in [-1., 1.] {
            let light = Arch::new(c + side * s * 0.46, s * 0.4, spring - s * 0.25, s * 0.62);
            let path = stilted(&light.curve(0., 3), y[0]);
            sweep(g, w, &path, &roll(-0.03, 0.08, d, 0.08));
        }
        let eye = ring(vec2(c, spring + s * 0.62), s * 0.3, 8);
        hoop(g, w, &eye, &roll(-0.04, 0.09, d, 0.08));
    }
}

/// A ring round `n` smaller ones.
pub(super) fn foil(g: &mut Carving, w: &Wall, at: Vec2, r: f32, d: f32, n: usize) {
    hoop(g, w, &ring(at, r, 16), &roll(0., 0.16, d - 0.02, 0.16));
    for i in 0..n {
        let way = Vec2::from_angle(FRAC_PI_4 + TAU * i as f32 / n as f32);
        let small = ring(at + way * 0.5 * r, 0.42 * r, 8);
        hoop(g, w, &small, &roll(0., 0.08, d - 0.02, 0.12));
    }
}

/// A row of niches, each under its own gable.
struct Niches {
    u: Span,
    n: usize,
    y: Span,
    front: f32,
    back: f32,
    pier: f32,
    /// These have a window at the back.
    windows: std::ops::Range<usize>,
    /// The height of the saint in each, if there are any.
    saints: f32,
}

impl Niches {
    fn build(&self, b: &mut Works) {
        let w = &front();
        let &Self {
            u,
            n,
            y,
            front,
            back,
            pier,
            saints,
            ..
        } = self;
        let wide = (u[1] - u[0]) / n as f32;
        for i in 0..n {
            let a = u[0] + wide * i as f32;
            let (c, s) = (a + wide / 2., wide / 2. - pier);
            let rise = s * 1.75;
            let half = wide / 2. - 0.1;
            let tip = y[1] - 0.35;
            let spring = tip - half * 2.2 - rise * 0.45;
            let arch = Arch::new(c, s, spring, rise);
            let path = arch.curve(0., 6);
            let bay = [a, a + wide];
            pierced(&mut b.stone, w, [bay, y], front, &below(&path, y[0]));
            reveal(&mut b.stone, w, &stilted(&path, y[0]), [back, front]);
            // Its floor. Below an upper row lies nothing but the hollow behind the lower one.
            shelf(
                &mut b.stone,
                w,
                [c - s, c + s],
                y[0] + 0.01,
                [back, front],
                1.,
            );
            let g = &mut b.fine;
            sweep(g, w, &path, &roll(-0.02, 0.18, front - 0.02, 0.16));
            sweep(
                g,
                w,
                &arch.curve(-0.24, 6),
                &roll(-0.1, 0.18, front - 0.5, 0.16),
            );
            for side in [-1., 1.] {
                let outer = w.at(c + side * (s + 0.02), 0., front + 0.02);
                colonnette(&mut b.thin, outer, 0.12, [y[0], spring], 6);
                let inner = w.at(c + side * (s - 0.24), 0., front - 0.42);
                colonnette(&mut b.thin, inner, 0.1, [y[0], spring], 5);
            }
            Gable {
                c,
                half,
                foot: tip - half * 2.2,
                tip,
                d: [front - 0.05, front + 0.14],
                buds: 5,
                size: 0.17,
                finial: false,
            }
            .raise(b, w, &arch.curve(0.18, 6));
            Pinnacle {
                half: 0.17,
                foot: spring,
                shaft: 1.3,
                top: tip + 0.1,
                buds: 2,
                size: 0.12,
            }
            .raise(&mut b.fine, w.at(a, 0., front + 0.02));
            if self.windows.contains(&i) {
                Lancet {
                    c,
                    half: s * 0.62,
                    sill: y[0] + 1.6,
                    spring: spring - 0.2,
                    rise: rise * 0.72,
                    deep: 0.55,
                    louvres: false,
                }
                .cut(b, w, [bay, [y[0], spring + rise]], back);
                continue;
            }
            let inside = [c - s, c + s];
            panel(&mut b.stone, w, inside, [y[0], spring + rise], back, 1.5);
            let field = [c - s + 0.16, c + s - 0.16];
            framed(b, w, field, [y[0] + 0.1, spring + rise - 0.3], back, true);
            if saints > 0. {
                let g = &mut b.fine;
                let seat = [
                    [0.46, 0.],
                    [0.46, 0.15],
                    [0.33, 0.3],
                    [0.33, 0.85],
                    [0.48, 1.],
                    [0.48, 1.15],
                    [0., 1.15],
                ];
                lathe(g, w.at(c, y[0], back + 0.62), &seat, 8);
                let seed = (c.abs() * 3. + y[0]) as usize + 1;
                saint(g, w, vec2(c, y[0] + 1.15), back + 0.62, saints, seed);
            }
        }
    }
}

/// The inside of an opening, from `d[0]` within to `d[1]` without, in the shade.
fn reveal(m: &mut Carving, w: &Wall, path: &[Vec2], d: Span) {
    m.brush(DEEP);
    sweep(m, w, path, &[vec2(0., d[0]), vec2(0., d[1])]);
    m.brush(WARM);
}

/// A pointed window: its splay, its tracery, and painted glass or the louvres of a belfry.
pub(super) struct Lancet {
    pub(super) c: f32,
    pub(super) half: f32,
    pub(super) sill: f32,
    pub(super) spring: f32,
    pub(super) rise: f32,
    pub(super) deep: f32,
    pub(super) louvres: bool,
}

impl Lancet {
    /// Cuts the window through a field of wall at `d`.
    pub(super) fn cut(&self, b: &mut Works, w: &Wall, field: [Span; 2], d: f32) {
        let &Self {
            c,
            half: s,
            sill,
            spring,
            rise,
            deep,
            louvres,
        } = self;
        let arch = Arch::new(c, s, spring, rise);
        let path = arch.curve(0., 7);
        let whole = stilted(&path, sill);
        pierced(&mut b.stone, w, field, d, &below(&path, sill));
        reveal(&mut b.stone, w, &whole, [d - deep, d]);
        // Water stands on the sill and runs down below it.
        let under = [c - s - 0.3, c + s + 0.3];
        let run = (sill - 0.22 - field[1][0]).min(4.5);
        if run > 1. {
            stain(&mut b.soot, w, under, [sill - 0.22 - run, sill - 0.22], d);
        }
        shelf(&mut b.stone, w, [c - s, c + s], sill, [d - deep, d], 1.);
        let g = &mut b.fine;
        block(
            g,
            w,
            [c - s - 0.15, c + s + 0.15],
            [sill - 0.22, sill],
            [d, d + 0.16],
        );
        sweep(&mut b.thin, w, &whole, &roll(0., 0.2, d - 0.02, 0.17));
        let hood = arch.curve(0.28, 7);
        sweep(&mut b.thin, w, &hood, &roll(0., 0.14, d - 0.02, 0.1));
        if louvres {
            self.boards(&mut b.wood, w, &path, d);
        } else {
            glaze(&mut b.glass, w, &path, sill, d - deep);
        }
        self.tracery(g, w, d - deep + if louvres { 0.3 } else { 0. });
    }

    /// A mullion, two small arches and a ring, a finger before `e`, and iron bars.
    pub(super) fn tracery(&self, g: &mut Carving, w: &Wall, e: f32) {
        let &Self {
            c,
            half: s,
            sill,
            spring,
            rise,
            louvres,
            ..
        } = self;
        let foot = vec2(c, sill);
        bar(g, w, foot, vec2(c, spring - 0.05), 0.09, [e, e + 0.22]);
        for side in [-1., 1.] {
            let light = Arch::new(c + side * s / 2., s / 2., spring - s * 0.45, s * 0.8);
            sweep(g, w, &light.curve(0., 4), &bead(0.07, [e, e + 0.2]));
        }
        let eye = ring(
            vec2(c, spring + rise * 0.42),
            (s * 0.42).min(rise * 0.3),
            10,
        );
        hoop(g, w, &eye, &bead(0.07, [e, e + 0.2]));
        if s > 1. && !louvres {
            for [_, y] in split([sill, spring - 0.4], 1.3).into_iter().rev().skip(1) {
                bar(g, w, vec2(c - s, y), vec2(c + s, y), 0.03, [e, e + 0.05]);
            }
        }
    }

    fn boards(&self, m: &mut Carving, w: &Wall, path: &[Vec2], d: f32) {
        let mut y = self.sill + 0.25;
        while y < self.spring + self.rise * 0.8 {
            let over = ((y - self.spring) / self.rise).max(0.);
            let half = self.half * (1. - over.powf(1.6));
            if half > 0.15 {
                m.brush([2.4, 3.1, 4.4]);
                let (low, high) = (y, y + 0.42);
                let board = [
                    w.at(self.c - half, low, d - 0.2),
                    w.at(self.c + half, low, d - 0.2),
                    w.at(self.c + half, high, d - self.deep),
                    w.at(self.c - half, high, d - self.deep),
                ];
                let uv = [
                    vec2(0., 0.),
                    vec2(0., 2. * half),
                    vec2(0.6, 2. * half),
                    vec2(0.6, 0.),
                ];
                m.face(board, w.out + Vec3::Y, uv);
                m.face(board.map(|p| p - Vec3::Y * 0.05), -w.out - Vec3::Y, uv);
            }
            y += 0.62;
        }
        m.brush([0.15; 3]);
        fill(m, w, path, self.sill, d - self.deep - 0.02);
    }
}

/// A tall field: a pointed blind arch in the outer wall, a window far in, shafts between.
fn tall_bay(b: &mut Works, u: Span, d: f32, y: Span) {
    let w = &front();
    let (c, s) = ((u[0] + u[1]) / 2., (u[1] - u[0]) / 2.);
    let rise = s * 1.6;
    let apex = y[1] - 0.75;
    let spring = apex - rise;
    let path = Arch::new(c, s - 0.02, spring, rise).curve(0., 10);
    pierced(&mut b.stone, w, [u, y], BAND, &below(&path, y[0]));
    reveal(&mut b.stone, w, &stilted(&path, y[0]), [d, BAND]);
    let g = &mut b.fine;
    sweep(g, w, &path, &roll(-0.02, 0.26, BAND - 0.02, 0.2));
    let arch = Arch::new(c, s, spring, rise);
    for (grow, profile) in [
        (-0.45, roll(-0.12, 0.22, BAND - 0.6, 0.2)),
        (-0.85, roll(-0.1, 0.16, d + 0.35, 0.14)),
    ] {
        sweep(g, w, &stilted(&arch.curve(grow, 10), y[0]), &profile);
    }
    let half = s * 0.5;
    for side in [-1., 1.] {
        let at = vec2(c + side * (s - 0.62), y[1] - 0.8);
        foil(&mut b.thin, w, at, 0.42, BAND, 3);
        let x = c + side * (half + (s - 0.85 - half) * 0.5);
        let foot = w.at(x, 0., d + 0.06);
        colonnette(&mut b.thin, foot, 0.09, [y[0], spring + 0.3], 5);
    }
    Lancet {
        c,
        half,
        sill: y[0] + 1.5,
        spring: spring + rise * 0.1,
        rise: half * 1.75,
        deep: 0.55,
        louvres: false,
    }
    .cut(b, w, [u, [y[0], apex + 0.1]], d);
}

/// A buttress in stages: the top of each, and how far out it stands. The shafts on its
/// edges rise without a break from the plinth to the head.
pub(super) struct Buttress<'a> {
    pub(super) u: Span,
    pub(super) back: f32,
    /// Where the first stage starts. On the ground it stands on a plinth.
    pub(super) foot: f32,
    pub(super) stages: &'a [Span],
    /// The stage with a saint before it is left plain.
    pub(super) plain: usize,
    /// A third shaft in the middle, with a blind field to either side.
    pub(super) double: bool,
}

impl Buttress<'_> {
    pub(super) fn build(&self, b: &mut Works) {
        let w = &front();
        let &Self { u, back, .. } = self;
        let wide = u[1] - u[0];
        let first = self.stages[0][1];
        let mut low = self.foot.max(BASE);
        if self.foot == 0. {
            let m = &mut b.stone;
            footed(m, w, u, [GROUND, BASE - 0.3], [back, OUT]);
            slope(m, w, u, [BASE - 0.3, BASE], [first, OUT], back);
            shelf(m, w, u, BASE, [back, first], 1.);
        }
        for (i, &[top, d]) in self.stages.iter().enumerate() {
            let after = self.stages.get(i + 1).map_or(d, |next| next[1]);
            let high = top - (d - after) * 2.2;
            footed(&mut b.stone, w, u, [low, high], [back, d]);
            let mut shafts = vec![u[0] + 0.13, u[1] - 0.13];
            if self.double {
                shafts.push((u[0] + u[1]) / 2.);
            }
            for x in shafts {
                // The foot of a shaft is wider than the shaft and may not reach the walkers.
                let foot = w.at(x, 0., (d + 0.03).min(OUT - 0.3));
                if low == BASE {
                    colonnette(&mut b.thin, foot, 0.15, [low - 0.3, high], 5);
                } else {
                    hanging(&mut b.thin, foot, 0.15, [low + 0.4, high], 5);
                }
            }
            let run = (high - low - 0.6).min(6.5);
            stain(&mut b.soot, w, u, [high - run, high], d);
            if high < top {
                slope(&mut b.stone, w, u, [high, top], [after, d], back);
                let n = if wide > 2. { 2 } else { 1 };
                let half = wide / (2 * n) as f32;
                for k in 0..n {
                    let x = u[0] + half * (2 * k + 1) as f32;
                    let y = [high, high + half * 2.3];
                    gablet(&mut b.fine, w, x, half * 0.97, y, d - 0.12, 0.24);
                }
            }
            if i != self.plain {
                let cells = if self.double { 2. } else { 1. };
                for [a, e] in split(u, wide / cells) {
                    for y in split([low + 0.35, high - 0.35], 9.) {
                        let y = [y[0] + 0.15, y[1] - 0.15];
                        framed(b, w, [a + 0.36, e - 0.36], y, d, false);
                    }
                }
            }
            low = top;
        }
    }
}

fn piers(b: &mut Works) {
    let w = &front();
    for side in [-1., 1.] {
        let seed = if side > 0. { 1 } else { 0 };
        // Between the rose and the aisle, from the ground to a pinnacle at 59.5 m.
        let u = beside(0., side, B1);
        let c = (u[0] + u[1]) / 2.;
        let head = EAVES + 0.9;
        Buttress {
            u,
            back: NAVE - 0.6,
            foot: 0.,
            stages: &[[17., 81.2], [30., 81.], [head, 80.8]],
            plain: 1,
            double: true,
        }
        .build(b);
        tabernacle(b, w, vec2(c, 21.6), 81., 10 + 2 * seed, 2.5);
        Pinnacle {
            half: 1.15,
            foot: head,
            shaft: 6.2,
            top: 59.5,
            buds: 8,
            size: 0.42,
        }
        .raise(&mut b.fine, w.at(c, 0., 79.55));
        let rear = Wall::new(Vec3::ZERO, Vec3::NEG_Z);
        footed(
            &mut b.stone,
            &rear,
            [-u[1], -u[0]],
            [18., head],
            [0.6 - NAVE, -77.2],
        );

        // Between the aisle and the tower. The scaffold leaves it free.
        let u = beside(0., side, B2);
        Buttress {
            u,
            back: NAVE - 0.6,
            foot: 0.,
            stages: &[[17., 81.05], [30., 80.9], [41., 80.75]],
            plain: usize::MAX,
            double: false,
        }
        .build(b);
        Pinnacle {
            half: 0.68,
            foot: 41.,
            shaft: 4.,
            top: 52.5,
            buds: 6,
            size: 0.28,
        }
        .raise(&mut b.fine, w.at((u[0] + u[1]) / 2., 0., 80.));

        // The two of the tower.
        for (i, u) in [B3, B4].into_iter().enumerate() {
            let u = beside(0., side, u);
            Buttress {
                u,
                back: 79.,
                foot: 0.,
                stages: &[[10.9, 81.25], [20.5, 81.], [LEDGE, 80.8]],
                plain: 1,
                double: true,
            }
            .build(b);
            let seat = vec2((u[0] + u[1]) / 2., 12.4);
            tabernacle(b, w, seat, 81., 13 + 3 * i + 2 * seed, 2.4);
        }
    }
}

/// A saint on a bracket under a canopy.
pub(super) fn tabernacle(b: &mut Works, w: &Wall, foot: Vec2, d: f32, seed: usize, h: f32) {
    let g = &mut b.fine;
    let (u, y) = (foot.x, foot.y);
    let bracket = [
        [0.05, -0.75],
        [0.2, -0.5],
        [0.24, -0.3],
        [0.42, -0.1],
        [0.42, 0.],
        [0., 0.],
    ];
    lathe(g, w.at(u, y, d + 0.28), &bracket, 6);
    saint(g, w, foot, d + 0.28, h, seed);
    let top = y + h + 0.22;
    block(g, w, [u - 0.48, u + 0.48], [top, top + 0.3], [d, d + 0.72]);
    for x in [u - 0.24, u + 0.24] {
        gablet(g, w, x, 0.25, [top + 0.3, top + 0.95], d + 0.6, 0.14);
    }
    spire(
        g,
        w.at(u, 0., d + 0.3),
        0.3,
        [top + 0.3, top + 2.3],
        2,
        0.16,
    );
}

/// The orders of a portal in one sweep, from the depth of the door out to the front.
fn orders(n: usize, size: Vec2, porch: f32, door: f32) -> Vec<Vec2> {
    let inner = porch - n as f32 * size.y;
    let mut profile = vec![vec2(0., door), vec2(0., inner)];
    for i in 0..n {
        let (r, d) = ((i + 1) as f32 * size.x, inner + i as f32 * size.y);
        profile.extend([vec2(r, d), vec2(r, d + size.y)]);
    }
    profile
}

fn main_portal(b: &mut Works) {
    let w = &front();
    let s = DOOR.half;
    let inner = DOOR.curve(0., 16);
    let profile = orders(ORDERS, ORDER, PORCH, FLOOR_END);
    sweep(&mut b.stone, w, &stilted(&inner, 0.), &profile);
    for i in 0..ORDERS {
        let d = PORCH - (ORDERS - i) as f32 * ORDER.y;
        let mid = DOOR.curve((i as f32 + 0.5) * ORDER.x, 16);
        let g = &mut b.fine;
        if i % 2 == 1 {
            sweep(g, w, &mid, &roll(-0.14, 0.28, d, 0.2));
        }
        let edge = DOOR.curve((i + 1) as f32 * ORDER.x, 16);
        sweep(g, w, &edge, &roll(-0.1, 0.2, d + ORDER.y - 0.12, 0.17));
        // Figures climb every other order, each on a console that is the canopy of the
        // one below. Leaves climb the rest.
        for (at, up) in climb(&mid[..17], if i % 2 == 0 { 1.25 } else { 0.62 }) {
            for side in [-1., 1.] {
                let turned = w.turned(vec2(at.x * -side, at.y), vec2(up.x * -side, up.y));
                if i % 2 == 0 {
                    let g = &mut b.fine;
                    let foot = [d - 0.05, d + 0.42];
                    block(g, &turned, [-0.21, 0.21], [-0.13, 0.], foot);
                    gablet(g, &turned, 0., 0.2, [-0.13, 0.14], d + 0.36, 0.08);
                    let seed = i + (at.y * 5.) as usize + if side > 0. { 1 } else { 0 };
                    saint(g, &turned, Vec2::ZERO, d + 0.24, 0.98, seed);
                } else {
                    let g = &mut b.fine;
                    let out = turned.out + turned.up * 0.5;
                    bud(g, turned.at(0., 0., d + 0.2), out, 0.3);
                }
            }
        }
        let g = &mut b.fine;
        for side in [-1., 1.] {
            let x = side * (s + (i as f32 + 0.5) * ORDER.x);
            let foot = [d - 0.05, d + 0.44];
            footed(&mut b.stone, w, [x - 0.25, x + 0.25], [GROUND, 1.2], foot);
            colonnette(g, w.at(x, 0., d + 0.2), 0.145, [1.2, DOOR.spring], 6);
            let seed = 2 * i + if side > 0. { 1 } else { 0 };
            saint(g, w, vec2(x, 2.1), d + 0.24, 2.6, seed);
            lathe(g, w.at(x, 2.11, d + 0.3), &BRACKET, 7);
        }
    }
    let hood = DOOR.curve(ORDERS as f32 * ORDER.x, 16);
    sweep(&mut b.fine, w, &hood, &roll(0., 0.32, PORCH - 0.02, 0.14));
    for side in [-1., 1.] {
        for i in 0..=ORDERS {
            let d = PORCH - (ORDERS - i) as f32 * ORDER.y;
            let from = s + i as f32 * ORDER.x;
            let u = beside(0., side, [from - 0.06, from + ORDER.x + 0.02]);
            let y = [DOOR.spring - 0.02, DOOR.spring + 0.3];
            block(&mut b.fine, w, u, y, [d - 0.1, d + 0.14]);
        }
    }
    tympanum(b, w, &inner);

    // Flags from every door to the edge of the soil, two fingers above the floor within.
    let m = &mut b.stone;
    m.brush(FLAGS);
    shelf(m, w, [-8.5, 8.5], 0.015, [FLOOR_END, 81.], 1.);
    for side in [-1., 1.] {
        shelf(m, w, beside(0., side, AISLE), 0.015, [FLOOR_END, 81.], 1.);
    }
    for u in split([-43., 43.], 8.) {
        shelf(m, w, u, 0.015, [81., 84.6], 1.);
        panel(m, w, u, [GROUND, 0.015], 84.6, 8.);
    }
    for side in [-1., 1.] {
        cheek(m, w, side * 43., [GROUND, 0.015], [81., 84.6], side);
    }
    m.brush(DEEP);

    // The gable, the roof of the porch behind it and the piers under its feet.
    let (tip, half) = (23.7, 8.3);
    let foot = tip - half * 1.9;
    for side in [-1., 1.] {
        for [s, t] in split([0., 1.], 0.34) {
            let at = |t: f32, z: f32| w.at(side * half * (1. - t), foot + (tip - foot) * t, z);
            m.face(
                [
                    at(s, NAVE),
                    at(s, PORCH - 0.5),
                    at(t, PORCH - 0.5),
                    at(t, NAVE),
                ],
                vec3(side * (tip - foot), half, 0.),
                [
                    vec2(0., -18. * s),
                    vec2(2.4, -18. * s),
                    vec2(2.4, -18. * t),
                    vec2(0., -18. * t),
                ],
            );
        }
    }
    m.brush(WARM);
    for side in [-1., 1.] {
        let edge = s + ORDERS as f32 * ORDER.x;
        let u = beside(0., side, [edge, half]);
        panel(m, w, u, [GROUND, foot + 0.6], PORCH - 0.02, 1.2);
        let u = beside(0., side, [half - 0.2, half + 0.6]);
        footed(m, w, u, [GROUND, foot], [NAVE, PORCH - 0.05]);
        Pinnacle {
            half: 0.36,
            foot,
            shaft: 2.6,
            top: foot + 8.6,
            buds: 4,
            size: 0.2,
        }
        .raise(&mut b.fine, w.at(side * (half + 0.2), 0., PORCH - 0.45));
    }
    Gable {
        c: 0.,
        half,
        foot,
        tip,
        d: [PORCH - 0.55, PORCH - 0.05],
        buds: 11,
        size: 0.36,
        finial: true,
    }
    .raise(b, w, &hood);
    round_light(b, w, vec2(0., 19.9), 0.8, PORCH - 0.05);
}

/// Under the feet of a saint against a shaft or a flat wall, down from its top.
const BRACKET: [Span; 5] = [
    [0.08, -0.46],
    [0.2, -0.21],
    [0.28, -0.11],
    [0.28, 0.],
    [0., 0.],
];

/// Over the two heads of the main door: Ambrelle in her glory between two rows of figures.
fn tympanum(b: &mut Works, w: &Wall, inner: &[Vec2]) {
    const D: f32 = 78.6;
    let right = HEAD.curve(0., 8);
    let left = Arch::new(-HEAD.u, HEAD.half, HEAD.spring, HEAD.rise).curve(0., 8);
    let (m, g) = (&mut b.stone, &mut b.fine);
    m.brush(DEEP);
    for head in [&left, &right] {
        for pair in head.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let (y, z) = (height(inner, p.x).max(p.y), height(inner, q.x).max(q.y));
            for [s, t] in split([0., 1.], 0.2) {
                m.flat(
                    w,
                    [
                        vec2(p.x, p.y + (y - p.y) * s),
                        vec2(q.x, q.y + (z - q.y) * s),
                        vec2(q.x, q.y + (z - q.y) * t),
                        vec2(p.x, p.y + (y - p.y) * t),
                    ],
                    D,
                );
            }
        }
        m.brush(WARM);
        let soffit = [
            vec2(0., FLOOR_END),
            vec2(0., 79.),
            vec2(0.34, 79.),
            vec2(0.34, D),
        ];
        sweep(m, w, head, &soffit);
        sweep(g, w, head, &roll(0.05, 0.22, 78.98, 0.14));
        sweep(g, w, head, &roll(0.34, 0.16, D, 0.22));
        m.brush(DEEP);
    }
    m.brush(WARM);
    // The boss, and a saint on it where other churches have a pillar.
    let boss = [
        [0., HEADROOM],
        [0.16, HEADROOM + 0.1],
        [0.3, HEADROOM + 0.4],
        [0.62, HEADROOM + 0.75],
        [0.62, HEADROOM + 0.95],
        [0., HEADROOM + 0.95],
    ];
    lathe(g, w.at(0., 0., 78.75), &boss, 8);
    saint(g, w, vec2(0., HEADROOM + 0.95), 78.95, 2.3, 7);
    for (y, half) in [(8.75, 4.3), (12.05, 2.1)] {
        block(g, w, [-half, half], [y - 0.2, y], [D, D + 0.34]);
    }
    for i in 0..9 {
        let x = (i as f32 - 4.) * 0.92;
        if i != 4 {
            saint(g, w, vec2(x, 8.75), D + 0.17, 1.5 - 0.13 * x.abs(), i);
        }
    }
    let glory: Vec<Vec2> = ring(Vec2::ZERO, 1., 18)
        .iter()
        .map(|p| vec2(0., 10.2) + *p * vec2(0.95, 1.45))
        .collect();
    hoop(g, w, &glory, &roll(0., 0.15, D, 0.2));
    saint(g, w, vec2(0., 9.05), D + 0.2, 2.1, 6);
    for x in [-1.6, 1.6] {
        lathe(g, w.at(x, 10.61, D + 0.12), &BRACKET, 7);
        saint(g, w, vec2(x, 10.6), D + 0.14, 1.1, 5);
    }
    saint(g, w, vec2(0., 12.05), D + 0.16, 1.35, 9);
}

/// The height of a curve at `x`.
pub(super) fn height(curve: &[Vec2], x: f32) -> f32 {
    let i = curve.partition_point(|p| p.x < x).clamp(1, curve.len() - 1);
    let (a, b) = (curve[i - 1], curve[i]);
    a.y + (b.y - a.y) * ((x - a.x) / (b.x - a.x)).clamp(0., 1.)
}

/// A gable: the wall between an arch below it and two raking copings with crockets.
pub(super) struct Gable {
    pub(super) c: f32,
    pub(super) half: f32,
    pub(super) foot: f32,
    pub(super) tip: f32,
    pub(super) d: Span,
    pub(super) buds: usize,
    pub(super) size: f32,
    pub(super) finial: bool,
}

impl Gable {
    pub(super) fn raise(&self, b: &mut Works, w: &Wall, under: &[Vec2]) {
        let &Self {
            c,
            half,
            foot,
            tip,
            d,
            size: t,
            ..
        } = self;
        let rake = |x: f32| tip - (tip - foot) * (x - c).abs() / half;
        let low = |x: f32| match (under.first(), under.last()) {
            (Some(a), Some(e)) if a.x < x && x < e.x => height(under, x).max(foot),
            _ => foot,
        };
        let m = &mut b.stone;
        for [a, e] in split([c - half, c + half], half / 12.) {
            let field = [
                vec2(a, low(a)),
                vec2(e, low(e)),
                vec2(e, rake(e).max(low(e))),
                vec2(a, rake(a).max(low(a))),
            ];
            m.flat(w, field, d[1]);
            m.face(
                field.map(|p| w.at(p.x, p.y, d[0])),
                -w.out,
                field.map(|p| vec2(p.x, -p.y)),
            );
        }
        let g = &mut b.fine;
        let coping = [
            vec2(-0.2 * t, d[1]),
            vec2(0., d[1] + 0.55 * t),
            vec2(0.55 * t, d[1] + 0.8 * t),
            vec2(1.1 * t, d[1] + 0.5 * t),
            vec2(1.1 * t, d[0] - 0.1),
            vec2(0., d[0] - 0.1),
        ];
        let feet = [vec2(c - half, foot), vec2(c + half, foot)];
        let top = vec2(c, tip);
        sweep(g, w, &[feet[0], top, feet[1]], &coping);
        let middle = (d[0] + d[1]) / 2.;
        for (foot, side) in feet.into_iter().zip([-1., 1.]) {
            let out = vec2(side * (top.y - foot.y), half).normalize();
            let away = w.along * out.x + Vec3::Y * out.y;
            for i in 0..self.buds {
                let p = foot.lerp(top, (i as f32 + 0.7) / (self.buds as f32 + 0.4));
                let at = w.at(p.x, p.y, middle + 0.1) + away * 0.7 * t;
                bud(g, at, away, t * 1.25);
            }
        }
        if self.finial {
            let k = t * 0.9;
            let at = w.at(c, tip, middle);
            let stem = [
                [0.7, 0.6],
                [0.45, 1.6],
                [1.2, 2.3],
                [0.45, 2.9],
                [0.35, 3.8],
                [0., 3.9],
            ];
            lathe(g, at, &stem.map(|[r, y]| [r * k, y * k]), 6);
            for out in [w.along, -w.along, w.out, -w.out] {
                bud(g, at + Vec3::Y * 3.4 * k, out, 1.1 * k);
            }
            bud(g, at + Vec3::Y * 3.9 * k, w.out * 0.01 + Vec3::Y, 1.1 * k);
        }
    }
}

/// A small round light in a gable.
fn round_light(b: &mut Works, w: &Wall, at: Vec2, r: f32, d: f32) {
    roundel(&mut b.glass, w, at, r, d + 0.03);
    let frame = roll(-0.05, 0.26 * r + 0.05, d, 0.18);
    hoop(&mut b.fine, w, &ring(at, r, 16), &frame);
}

/// The side doors: this wide, in three orders of this size.
pub(super) const SIDE_DOOR: f32 = 1.7;
pub(super) const SIDE_ORDERS: usize = 3;
pub(super) const SIDE_ORDER: Vec2 = vec2(0.4, 0.6);
pub(super) const SIDE_PORCH: f32 = OUT - 0.15;
/// Beside the orders the wall goes on to the buttresses, and a little way into them.
pub(super) const SIDE_EDGE: f32 = 0.42;

fn side_portal(b: &mut Works, c: f32) {
    let w = &front();
    let s = SIDE_DOOR;
    let arch = Arch::new(c, s, 4.7, 4.);
    let path = arch.curve(0., 10);
    let back = SIDE_PORCH - SIDE_ORDERS as f32 * SIDE_ORDER.y;
    let profile = orders(SIDE_ORDERS, SIDE_ORDER, SIDE_PORCH, back - 0.35);
    sweep(&mut b.stone, w, &stilted(&path, 0.), &profile);
    let g = &mut b.fine;
    for i in 0..SIDE_ORDERS {
        let d = back + i as f32 * SIDE_ORDER.y;
        let mid = arch.curve((i as f32 + 0.5) * SIDE_ORDER.x, 10);
        sweep(g, w, &mid, &roll(-0.12, 0.24, d, 0.26));
        let edge = arch.curve((i + 1) as f32 * SIDE_ORDER.x, 10);
        sweep(
            g,
            w,
            &edge,
            &roll(-0.1, 0.18, d + SIDE_ORDER.y - 0.12, 0.17),
        );
        for side in [-1., 1.] {
            let x = c + side * (s + (i as f32 + 0.5) * SIDE_ORDER.x);
            let foot = [d - 0.05, d + 0.42];
            footed(&mut b.stone, w, [x - 0.2, x + 0.2], [GROUND, 0.9], foot);
            colonnette(g, w.at(x, 0., d + 0.2), 0.13, [0.9, arch.spring], 6);
            if i > 0 {
                let seed = 2 * i + c.abs() as usize + if side > 0. { 1 } else { 0 };
                saint(g, w, vec2(x, 1.9), d + 0.4, 1.8, seed);
                lathe(g, w.at(x, 1.91, d + 0.4), &BRACKET, 7);
            }
        }
    }
    for (i, (x, h)) in [(-0.95, 1.5), (0., 2.35), (0.95, 1.5)]
        .into_iter()
        .enumerate()
    {
        saint(g, w, vec2(c + x, 4.42), back - 0.13, h, i + 2);
    }
    let hood = arch.curve(SIDE_ORDERS as f32 * SIDE_ORDER.x, 10);
    sweep(g, w, &hood, &roll(0., 0.22, SIDE_PORCH - 0.02, 0.1));
    oak_doors(&mut b.wood, w, [c - s, c + s], 3.9, back - 0.3);

    let edge = s + SIDE_ORDERS as f32 * SIDE_ORDER.x;
    let (tip, half) = (14., edge + SIDE_EDGE);
    let foot = tip - half * 2.15;
    let m = &mut b.stone;
    m.brush(DEEP);
    block(m, w, [c - s, c + s], [3.9, 4.4], [back - 0.35, back - 0.1]);
    fill(m, w, &path, 4.4, back - 0.25);
    for side in [-1., 1.] {
        let x = c + side * half;
        m.face(
            [
                w.at(x, foot, NAVE),
                w.at(x, foot, SIDE_PORCH - 0.35),
                w.at(c, tip, SIDE_PORCH - 0.35),
                w.at(c, tip, NAVE),
            ],
            vec3(side * (tip - foot), half, 0.),
            [vec2(0., 0.), vec2(2.4, 0.), vec2(2.4, -7.), vec2(0., -7.)],
        );
        cheek(m, w, x, [0., foot], [NAVE, SIDE_PORCH - 0.02], side);
    }
    m.brush(WARM);
    for side in [-1., 1.] {
        let u = beside(c, side, [edge, half]);
        panel(m, w, u, [0., foot + 0.6], SIDE_PORCH - 0.02, 1.2);
    }
    Gable {
        c,
        half,
        foot,
        tip,
        d: [SIDE_PORCH - 0.4, SIDE_PORCH - 0.05],
        buds: 8,
        size: 0.27,
        finial: true,
    }
    .raise(b, w, &hood);
    round_light(b, w, vec2(c, 11.35), 0.5, SIDE_PORCH - 0.05);
}

/// Two leaves of upright boards with iron bands, shut. The tints multiply the very dark
/// timber of the city.
fn oak_doors(m: &mut Carving, w: &Wall, u: Span, h: f32, d: f32) {
    let middle = (u[0] + u[1]) / 2.;
    m.brush([0.2; 3]);
    panel(m, w, u, [0., h], d - 0.03, 4.);
    for leaf in [[u[0], middle - 0.02], [middle + 0.02, u[1]]] {
        for (i, [a, e]) in split(leaf, 0.3).into_iter().enumerate() {
            m.brush([[1.9, 1.75, 1.6], [1.6, 1.5, 1.4], [2.2, 2., 1.8]][i % 3]);
            let d = d + 0.02 * (i % 2) as f32;
            let board = [
                w.at(a + 0.012, 0., d),
                w.at(e - 0.012, 0., d),
                w.at(e - 0.012, h, d),
                w.at(a + 0.012, h, d),
            ];
            // The grain of the picture runs along v.
            let grain = [vec2(a, 0.), vec2(e, 0.), vec2(e, -h), vec2(a, -h)];
            m.face(board, w.out, grain);
        }
        m.brush([0.35, 0.42, 0.55]);
        for y in [0.55, h / 2., h - 0.45] {
            let band = [leaf[0] + 0.05, leaf[1] - 0.05];
            block(m, w, band, [y - 0.06, y + 0.06], [d, d + 0.06]);
        }
    }
}

/// An arcade of kings in the shade between the portals and the rose.
fn gallery(b: &mut Works, u: Span, n: usize) {
    const FACE: f32 = 80.35;
    let w = &front();
    let [lo, hi] = WALK;
    let (m, g) = (&mut b.stone, &mut b.fine);
    block(m, w, u, [lo - 0.35, lo], [NAVE, FACE + 0.15]);
    moulding(g, w, u, [lo - 0.38, lo + 0.02], FACE + 0.14, 0.22, STRING);
    m.brush(SHADE);
    panel(m, w, u, WALK, NAVE, 1.5);
    m.brush(WARM);
    let wide = (u[1] - u[0]) / n as f32;
    let spring = hi - 0.95;
    for i in 0..n {
        let a = u[0] + i as f32 * wide;
        let c = a + wide / 2.;
        let path = Arch::new(c, wide / 2. - 0.13, spring, 0.75).curve(0., 4);
        let head = [[a, a + wide], [spring, hi]];
        pierced(m, w, head, FACE, &below(&path, spring));
        reveal(m, w, &path, [FACE - 0.35, FACE]);
        sweep(g, w, &path, &roll(0., 0.1, FACE - 0.01, 0.08));
        if i > 0 {
            colonnette(g, w.at(a, 0., FACE - 0.17), 0.13, [lo, spring], 6);
        }
        let seed = i * 5 + (u[0].abs() * 3.) as usize;
        saint(g, w, vec2(c, lo + 0.12), FACE - 0.75, 1.95, seed);
    }
    shelf(m, w, u, hi - 0.02, [NAVE, FACE], -1.);
    moulding(g, w, u, [hi, hi + 0.5], FACE - 0.05, 0.4, CORNICE);
    shelf(m, w, u, hi + 0.5, [NAVE, FACE - 0.04], 1.);
}

/// The Great Rose from without: the same painted glass as within, behind a wheel of stone.
/// `scene.rs` hangs the glass, whose light follows the day.
fn rose(b: &mut Works) {
    let w = &front();
    let r = ROSE_RADIUS;
    let (m, g) = (&mut b.stone, &mut b.fine);
    let hole = round_hole(ROSE, r + 1., 24);
    pierced(m, w, [[-B1[0], B1[0]], [SILL, EAVES]], FIELD, &hole);
    for side in [-1., 1.] {
        let u = beside(0., side, [10.3, B1[0]]);
        stain(&mut b.soot, w, u, [34.8, EAVES], FIELD);
    }
    let steps = [
        vec2(0., 77.8),
        vec2(0., 78.35),
        vec2(0.34, 78.35),
        vec2(0.34, 78.8),
        vec2(0.68, 78.8),
        vec2(0.68, 79.25),
        vec2(1., 79.25),
        vec2(1., FIELD),
    ];
    m.brush(DEEP);
    hoop(m, w, &ring(ROSE, r, 48), &steps);
    m.brush(WARM);
    for (grow, d) in [(0.17, 78.3), (0.5, 78.75), (0.84, 79.2)] {
        hoop(g, w, &ring(ROSE, r + grow, 48), &roll(-0.13, 0.26, d, 0.24));
    }
    g.brush(PALE);
    hoop(
        g,
        w,
        &ring(ROSE, r + 1., 48),
        &roll(0., 0.34, FIELD - 0.02, 0.3),
    );
    g.brush(WARM);
    for i in 0..48 {
        let way = Vec2::from_angle(TAU * (i as f32 + 0.5) / 48.);
        let at = ROSE + way * (r + 1.32);
        bud(g, w.at(at.x, at.y, FIELD + 0.02), way.extend(0.7), 0.24);
    }
    // A round arch on two long legs down to the gallery.
    let arch = half_ring(ROSE, 9.6, 28);
    let path = stilted(&arch, SILL);
    let steps = [
        vec2(-0.55, FIELD),
        vec2(-0.55, 80.1),
        vec2(0., 80.1),
        vec2(0., 80.55),
        vec2(0.6, 80.55),
        vec2(0.6, FIELD),
    ];
    sweep(m, w, &path, &steps);
    sweep(g, w, &path, &roll(-0.42, 0.3, 80.08, 0.2));
    sweep(g, w, &path, &roll(0.6, 0.18, 80.3, 0.2));
    for i in (1..28).step_by(2) {
        let way = (arch[i] - ROSE).normalize();
        let at = ROSE + way * 10.35;
        bud(g, w.at(at.x, at.y, 80.35), way.extend(0.2), 0.42);
    }
    for side in [-1., 1.] {
        foil(&mut b.thin, w, vec2(side * 8., 24.), 0.95, FIELD, 4);
        foil(&mut b.thin, w, vec2(side * 11.75, 40.2), 0.75, FIELD, 4);
    }
    // The wheel itself, with a slender roll round its heart and one against the frame.
    let (_, radius, glass) = GREAT_ROSE;
    wheel(g, w, ROSE, radius, [glass, glass + 0.32]);
    for share in [0.318, 0.995] {
        let path = ring(ROSE, share * radius, 48);
        hoop(g, w, &path, &roll(-0.08, 0.16, glass + 0.3, 0.12));
    }
    for side in [-1., 1.] {
        for x in [11.05, 12.45] {
            let u = beside(0., side, [x - 0.6, x + 0.6]);
            framed(b, w, u, [SILL + 0.3, 38.6], FIELD, false);
        }
    }
}

/// The gable between the towers, standing free over the roof of the nave.
fn great_gable(b: &mut Works) {
    let w = &front();
    Gable {
        c: 0.,
        half: 14.2,
        foot: EAVES,
        tip: 64.4,
        d: [78.7, FIELD],
        buds: 13,
        size: 0.52,
        finial: true,
    }
    .raise(b, w, &[]);
    let g = &mut b.fine;
    let (at, r, glass) = GABLE_ROSE;
    wheel(g, w, at, r, [glass, glass + 0.13]);
    hoop(g, w, &ring(at, r, 24), &roll(-0.05, 0.5, FIELD, 0.36));
    foil(&mut b.thin, w, vec2(0., 59.4), 0.6, FIELD, 3);
    // A second rake within the coping, and under it arches that climb with the gable.
    let rake = [
        vec2(-12.3, EAVES + 0.9),
        vec2(0., 61.6),
        vec2(12.3, EAVES + 0.9),
    ];
    sweep(g, w, &rake, &roll(-0.2, 0.4, FIELD - 0.02, 0.34));
    for side in [-1., 1.] {
        foil(&mut b.thin, w, vec2(side * 10.75, 42.95), 0.5, FIELD, 3);
    }
    for side in [-1., 1.] {
        for i in 0..6 {
            let x = 3.65 + i as f32 * 1.2;
            let top = 61.6 - (x + 0.55) * 1.56 - 0.75;
            let low = (ROSE.y + (10.9_f32 * 10.9 - x * x).sqrt()).max(EAVES + 0.4);
            if top - low < 2. {
                continue;
            }
            let u = beside(0., side, [x - 0.55, x + 0.55]);
            framed(b, w, u, [low, top], FIELD, false);
            let foot = w.at(side * (x + 0.6), 0., FIELD + 0.06);
            hanging(&mut b.thin, foot, 0.1, [low + 0.3, top - 1.3], 5);
        }
    }
    tabernacle(b, w, vec2(0., 52.7), FIELD, 7, 2.9);
}

fn cornices(b: &mut Works) {
    let w = &front();
    for side in [-1., 1.] {
        let (m, g) = (&mut b.stone, &mut b.fine);
        // The ledge of the towers runs round their buttresses.
        let u = beside(0., side, BAY);
        moulding(g, w, u, [28.7, LEDGE], BAND, 0.72, CORNICE);
        corbels(g, w, u, 28.7, BAND);
        shelf(m, w, u, LEDGE, [78., BAND], 1.);
        for u in [beside(0., side, B3), beside(0., side, B4)] {
            let wide = [u[0] - 0.1, u[1] + 0.1];
            moulding(g, w, wide, [28.7, LEDGE], 80.75, 0.5, CORNICE);
            shelf(m, w, u, LEDGE, [78., 79.], 1.);
        }
        let u = beside(0., side, AISLE);
        moulding(g, w, u, [39., 40.3], BAND, 0.72, CORNICE);
        corbels(g, w, u, 39., BAND);
        shelf(m, w, u, 40.3, [78., BAND], 1.);
        parapet(g, w, u, [40.3, 41.65], 81., 5);
    }
}

/// A parapet of small open arches.
pub(super) fn parapet(g: &mut Carving, w: &Wall, u: Span, y: Span, d: f32, n: usize) {
    let [low, top] = y;
    block(g, w, u, [low, low + 0.22], [d - 0.3, d]);
    block(g, w, u, [top - 0.26, top], [d - 0.34, d + 0.06]);
    let rear = Wall::new(w.at(0., 0., d - 0.34), -w.out);
    panel(g, &rear, [-u[1], -u[0]], [top - 0.26, top], 0., 4.);
    panel(g, &rear, [-u[1], -u[0]], [low, low + 0.22], -0.04, 4.);
    for [a, e] in split(u, (u[1] - u[0]) / n as f32) {
        for x in [a + 0.1, e - 0.1] {
            let post = [x - 0.1, x + 0.1];
            block(g, w, post, [low + 0.2, top - 0.2], [d - 0.26, d - 0.02]);
        }
        let half = (e - a) / 2. - 0.2;
        let rise = half.max(0.42);
        let arch = Arch::new((a + e) / 2., half, top - 0.31 - rise, rise);
        let path = stilted(&arch.curve(0., 4), low + 0.2);
        let edge = [
            vec2(0., d - 0.2),
            vec2(0., d - 0.06),
            vec2(0.1, d - 0.06),
            vec2(0.1, d - 0.2),
        ];
        sweep(g, w, &path, &edge);
    }
}
