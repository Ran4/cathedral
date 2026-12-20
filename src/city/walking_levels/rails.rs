//! Open guards collide at the handrail and posts. Keeping the space between
//! them open to rays matters when watching somebody on the street below.
use super::{
    joinery::{Builder, at, beam, block},
    layout::{Run, Strip},
};
use bevy::math::Vec2;

mod turn_lantern;
pub(in crate::city) use turn_lantern::turn_lantern;

const WIDTH: f32 = 0.15;
const TOP: f32 = 1.30;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Rail {
    Watch,
    Turn,
    Gallery,
    Truss,
}

impl Builder<'_> {
    /// Freestanding edge of a landing, or the upper and lower chords of the
    /// bridge truss. The diagonal bridge ends are cut parallel to the houses.
    pub fn rail(&mut self, p: Strip, y: f32, style: Rail) {
        let along_x = p.length(true) > p.length(false);
        let len = p.length(along_x);
        let turn = style == Rail::Turn;
        let watch = style == Rail::Watch || turn;
        let truss = style == Rail::Truss;
        let sill = if watch { 0.26 } else { 0.16 };
        let grip_start = self.wood.positions.len();
        self.oak_tint(0.86);
        self.stone.set_brush([0.72, 0.70, 0.65]);
        if watch {
            block(self.stone, p, y, y + sill, 0.02);
        } else {
            block(self.wood, p, y, y + sill, 0.012);
        }
        p.solid(self.world, y, y + sill);
        self.oak_tint(1.38);
        block(self.wood, p, y + TOP - 0.125, y + TOP, 0.019);
        p.solid(self.world, y + TOP - 0.125, y + TOP);

        let bays = if truss {
            7
        } else {
            (len / 1.45).ceil().max(1.) as usize
        };
        let pitch = (len - WIDTH) / bays as f32;
        if turn {
            // Only the grip is oak above the stone sill at these two turns.
            watch::rubbed_end(self.wood, grip_start, p, y + TOP);
        }
        let station = |i: usize| {
            let start = i as f32 * pitch;
            p.slice(along_x, start, start + WIDTH)
        };
        for i in 0..=bays {
            let band = station(i);
            let post =
                band.slice(along_x, 0.008, WIDTH - 0.008)
                    .slice(!along_x, 0.008, WIDTH - 0.008);
            if turn && i == bays {
                watch::newel(self, post, y + sill, y + TOP - 0.125);
            } else {
                self.oak_tint(if i == 0 || i == bays { 0.92 } else { 1.03 });
                block(self.wood, post, y + sill, y + TOP - 0.125, 0.);
            }
            post.solid(self.world, y + sill, y + TOP - 0.125);
            block(self.iron, band, y + TOP - 0.205, y + TOP - 0.14, 0.005);
            if i == 0 {
                continue;
            }
            let a = station(i - 1).centre();
            let b = post.centre();
            if truss {
                // Short braces face the bearings. Leave a diamond in the
                // middle bay where the square is visible through the bridge.
                let lo = y + 0.09;
                let hi = y + TOP - 0.06;
                if i == 4 {
                    let mid = (a + b) * 0.5;
                    for p in [a, b] {
                        for h in [lo, hi] {
                            beam(self.wood, at(p, (lo + hi) * 0.5), at(mid, h), 0.105, 0.105);
                        }
                    }
                } else {
                    let (foot, head) = if i < 4 { (a, b) } else { (b, a) };
                    beam(self.wood, at(foot, lo), at(head, hi), 0.12, 0.15);
                    let knee = head.lerp(foot, 0.36);
                    beam(
                        self.iron,
                        at(head, lo),
                        at(knee, hi - (hi - lo) * 0.36),
                        0.055,
                        0.055,
                    );
                }
            } else if watch {
                // One fork between each pair of posts leaves an open view
                // between the two rails where the path turns at the well.
                let stem = a.lerp(b, 0.5);
                beam(
                    self.iron,
                    at(stem, y + sill),
                    at(stem, y + 1.20),
                    0.04,
                    0.04,
                );
                for t in [0.27, 0.73] {
                    beam(
                        self.iron,
                        at(stem, y + 0.82),
                        at(a.lerp(b, t), y + 1.20),
                        0.028,
                        0.028,
                    );
                }
            } else {
                beam(self.wood, at(a, y + 0.55), at(b, y + 0.55), 0.09, 0.095);
                for t in [0.33, 0.67] {
                    let rod = a.lerp(b, t);
                    beam(self.wood, at(rod, y + sill), at(rod, y + 1.20), 0.05, 0.062);
                }
            }
        }
    }

    /// The two low market cheeks are deliberately part of the street
    /// export. Each of the first five pairs on each side starts at grade.
    /// Bellfoot adds no contacts below or at 1.81 m.
    pub fn flight_rails(&mut self, run: Run) {
        for high_side in [false, true] {
            match run {
                Run::Porch => {
                    self.grip(run, high_side, 3, 9);
                    watch::parapet(self, run, high_side, 9);
                }
                Run::Tower if high_side => watch::parapet(self, run, true, 0),
                Run::Tower | Run::Outside => self.grip(run, high_side, 0, run.count()),
                Run::Market => self.parapet(run, high_side, 0, run.count()),
                Run::Shop => {
                    self.parapet(run, high_side, 0, 10);
                    self.grip(run, high_side, 10, run.count());
                }
            }
        }
    }

    fn parapet(&mut self, run: Run, side: bool, first: usize, end: usize) {
        for i in (first..end).step_by(2) {
            let next = (i + 2).min(end);
            let p = run.edge(side, i, next);
            let top = run.tread(next - 1).y + TOP;
            let base = if matches!(run, Run::Shop | Run::Market) && i < 10 {
                0.
            } else {
                run.tread(i).y
            };
            p.solid(self.world, base, top);
            let wear = if i % 4 == 0 { 0.08 } else { 0. };
            self.stone
                .set_brush([0.66 + wear, 0.64 + wear, 0.58 + wear]);
            block(self.stone, p, base, top - 0.105, 0.009);
            self.stone.set_brush([0.98, 0.92, 0.83]);
            block(self.stone, p, top - 0.105, top, 0.022);
        }
    }

    fn grip(&mut self, run: Run, side: bool, first: usize, end: usize) {
        let porch = run == Run::Porch;
        let height = |i: usize| {
            if i < run.count() {
                run.tread(i).y
            } else {
                run.tread(i - 1).y + if run == Run::Shop { 0.18 } else { 0.205 }
            }
        };
        // One continuous rail in the mesh. Keep the space between uprights
        // open for sight lines down into the passage.
        let a = run.rail_point(side, first);
        let b = run.rail_point(side, end);
        if run == Run::Shop {
            self.oak_tint(1.55);
            beam(
                self.wood,
                at(a, height(first) + TOP),
                at(b, height(end) + TOP),
                0.145,
                0.14,
            );
        } else {
            watch::handrail(
                self,
                run,
                side,
                first..end,
                [height(first) + TOP, height(end) + TOP],
            );
        }
        if !porch {
            self.oak_tint(0.8);
            beam(
                self.wood,
                at(a, height(first) + 0.08),
                at(b, height(end) + 0.08),
                0.135,
                0.16,
            );
        }
        let upper_flight = matches!(run, Run::Tower | Run::Outside);
        if upper_flight {
            // These three beams rise continuously by 4.305 m. Partition
            // by beam rise, independently of the 21 steps and their posts.
            // A 14 cm beam at this pitch has 8.3 cm half-depth on a
            // vertical cut. Nineteen boxes follow the axis everywhere,
            // with <15 cm worst edge error (formerly 16.7 cm below it).
            let rail = run.edge(side, first, end);
            let rise = height(end) - height(first);
            let count = (rise / 0.23).ceil() as usize;
            let axis = |t: f32| height(first) + TOP + rise * t;
            // Overlap by the skin at internal seams. A horizontal ray
            // exactly on the end face of a box runs parallel to that face.
            let length = rail.length(false);
            for n in 0..count {
                let t0 = n as f32 / count as f32;
                let t1 = (n + 1) as f32 / count as f32;
                rail.slice(
                    false,
                    (length * (1. - t1) - 0.002).max(0.),
                    (length * (1. - t0) + 0.002).min(length),
                )
                .solid(self.world, axis(t0) - 0.002, axis(t1) + 0.002);
            }
        }
        for i in first..end {
            let p = run.edge(side, i, i + 1);
            let y = height(i);
            if !upper_flight {
                p.solid(self.world, y + TOP - 0.045, y + TOP + 0.20);
            }
            if porch {
                continue;
            }
            if (i - first).is_multiple_of(3) || i + 1 == end {
                let t = p.length(false);
                let post = p.slice(false, t * 0.5 - 0.062, t * 0.5 + 0.062).slice(
                    true,
                    0.008,
                    WIDTH - 0.008,
                );
                self.oak_tint(1.04);
                block(self.wood, post, y, y + TOP + 0.08, 0.);
                post.solid(self.world, y, y + TOP + 0.08);
                let band = p.slice(false, t * 0.5 - 0.075, t * 0.5 + 0.075);
                block(self.iron, band, y + 1.13, y + 1.21, 0.004);
            } else {
                let point = p.centre();
                beam(
                    self.iron,
                    at(point, y + 0.14),
                    at(point, y + TOP + 0.08),
                    0.035,
                    0.035,
                );
            }
        }
    }
}

impl Run {
    fn rail_point(self, high: bool, station: usize) -> Vec2 {
        let p = self.bounds();
        let uphill = if station < self.count() {
            self.tread(station).plan
        } else {
            p
        };
        let end = station == self.count();
        let edge = |lo: f32, hi: f32| {
            if high {
                hi - WIDTH * 0.5
            } else {
                lo + WIDTH * 0.5
            }
        };
        match self {
            Self::Market => Vec2::new(if end { p.x0 } else { uphill.x1 }, edge(p.z0, p.z1)),
            Self::Shop => Vec2::new(edge(p.x0, p.x1), if end { p.z1 } else { uphill.z0 }),
            _ => Vec2::new(edge(p.x0, p.x1), if end { p.z0 } else { uphill.z1 }),
        }
    }

    fn edge(self, high: bool, first: usize, end: usize) -> Strip {
        let a = self.rail_point(high, first);
        let b = self.rail_point(high, end);
        let p = self.bounds();
        let cut = |lo: f32, hi: f32| {
            if high {
                (hi - WIDTH, hi)
            } else {
                (lo, lo + WIDTH)
            }
        };
        if self == Self::Market {
            let (z0, z1) = cut(p.z0, p.z1);
            Strip::rect(b.x, a.x, z0, z1)
        } else {
            let (x0, x1) = cut(p.x0, p.x1);
            Strip::rect(x0, x1, a.y.min(b.y), a.y.max(b.y))
        }
    }
}

// Fitted stone copings and the oak turns above the Bellfoot passage.
mod watch;
