//! A raven: +X points along the bill, +Z across the wings. Colours are linear.

use super::{
    BatchScratch,
    plumage::{ARCH, Cut, Detail, Feather, Plumage, Ring, SHINGLED, smooth},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};

const COAL: Vec3 = vec3(0.0085, 0.0096, 0.0140);
const MANTLE: Vec3 = vec3(0.0110, 0.0135, 0.0210);
const INK: Vec3 = vec3(0.0052, 0.0058, 0.0085);
const HORN: Vec3 = vec3(0.0200, 0.0205, 0.0230);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pose {
    pub feet: Vec3,
    pub facing: Vec2,
    pub pitch: f32,
    /// How far it leans in a turn, positive to its left.
    pub roll: f32,
    pub spread: f32,
    pub beat: f32,
    /// How hard the wings press down just now, or with a minus how lightly they are lifted.
    pub drive: f32,
    pub look: f32,
    pub call: f32,
    pub peck: f32,
    /// How a dead bird has turned over in its fall, about its middle, and how limp it is.
    pub tumble: Quat,
    pub limp: f32,
}

/// A little glossy, and blue in the gloss. It is seen from both sides, for a vane is thin. In the
/// dream the light comes from all round and would make a gloss of everything, so there it is duller.
pub(crate) fn looks(dreaming: bool) -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: if dreaming { 0.96 } else { 0.52 },
        reflectance: if dreaming { 0.02 } else { 0.44 },
        specular_tint: Color::linear_rgb(0.34, 0.47, 1.0),
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Who looks at a bird, and how.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sight {
    pub eye: Vec3,
    /// In the dream everything is glass.
    pub glass: bool,
}

/// How a wing is held: how far it is open, how high it is, and how hard it presses down.
#[derive(Clone, Copy, Debug)]
struct Held {
    spread: f32,
    beat: f32,
    drive: f32,
}

/// From the shoulder to the elbow, on to the wrist, and to the end of the hand.
const BONES: [f32; 3] = [0.080, 0.118, 0.092];
/// The ten feathers of the hand, from the wrist outwards.
const HAND: [f32; 10] = [
    0.210, 0.218, 0.228, 0.246, 0.282, 0.322, 0.346, 0.340, 0.300, 0.215,
];

/// The trunk from the tail to the root of the neck: how far along, where its middle is, and how far
/// it reaches up, down and out to the sides.
const TRUNK: [[f32; 5]; 7] = [
    [-0.222, 0.014, 0.0, 0.0, 0.0],
    [-0.185, 0.014, 0.020, 0.018, 0.032],
    [-0.115, 0.008, 0.045, 0.047, 0.055],
    [-0.030, 0.002, 0.065, 0.076, 0.075],
    [0.052, 0.002, 0.070, 0.083, 0.080],
    [0.118, 0.010, 0.062, 0.072, 0.073],
    // Only for what lies over the breast: from here on the neck is turned another way.
    [0.200, 0.030, 0.036, 0.040, 0.040],
];

/// The trunk at this place along it: its middle, and its reach up, down and out.
fn girth(x: f32) -> [f32; 4] {
    let n = TRUNK
        .partition_point(|row| row[0] <= x)
        .clamp(1, TRUNK.len() - 1);
    let (a, b) = (TRUNK[n - 1], TRUNK[n]);
    let share = ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    // Rounder than a straight line, as the skin is.
    let more = share * (1.0 - share) * 0.16;
    std::array::from_fn(|k| {
        let own = a[k + 1] + (b[k + 1] - a[k + 1]) * share;
        if k == 0 {
            own
        } else {
            (own + (b[k + 1] - a[k + 1]).abs() * more).max(0.012)
        }
    })
}

/// A place on the body: so far along it, and so far round from the top. 1 is the skin.
fn on_it(x: f32, round: f32, side: f32, by: f32) -> Vec3 {
    let [middle, up, down, wide] = girth(x);
    let rise = if round.cos() > 0.0 { up } else { down };
    vec3(
        x,
        middle + round.cos() * rise * by,
        side * round.sin() * wide * by,
    )
}

/// The way out of the body there.
fn outwards(at: Vec3) -> Vec3 {
    let [middle, up, down, wide] = girth(at.x);
    let over = at.y - middle;
    let rise = if over > 0.0 { up } else { down };
    let out = vec3(0.0, over / (rise * rise), at.z / (wide * wide));
    (out.normalize_or(Vec3::Y) + Vec3::X * 0.35 * smooth((at.x - 0.04) / 0.14)).normalize()
}

/// Outside the body, so many times as far out as the skin is.
fn hug(at: Vec3, by: f32) -> Vec3 {
    let [middle, up, down, wide] = girth(at.x);
    let over = at.y - middle;
    let rise = if over > 0.0 { up } else { down };
    let own = vec2(over / rise, at.z / wide);
    let far = own.length().max(0.05);
    if far >= by {
        return at;
    }
    let out = own * (by / far);
    vec3(at.x, out.x * rise + middle, out.y * wide)
}

impl Plumage<'_> {
    /// `body` has the shoulders in front of it, and `own` how the wing is held.
    fn wing(&mut self, body: Transform, side: f32, own: Held) {
        let Held {
            spread,
            beat,
            drive,
        } = own;
        let open = smooth(spread);
        let shut = 1.0 - open;
        let shoulder = vec3(0.082 - 0.016 * shut, 0.044 - 0.006 * shut, side * 0.056);
        // Lifted, it folds at the wrist. Pressed down it is as long as it goes.
        let lifts = (-drive).max(0.0) * open;
        let presses = drive.max(0.0) * open;
        let blend = |folded: f32, held: f32| folded + (held - folded) * open;
        let sweeps = [
            blend(-1.36, -0.34 - 0.10 * lifts),
            blend(1.22, 0.34 + 0.42 * lifts),
            blend(-1.50, -0.20 - 0.72 * lifts + 0.10 * presses),
        ];
        // Each joint hangs a little after the one before it.
        let rises = [
            blend(-1.22, beat),
            blend(-1.25, beat * 1.05 - 0.10 * lifts),
            blend(-1.28, beat * 1.10 - 0.07 - 0.46 * lifts + 0.10 * presses),
        ];
        // The front edge goes down with the stroke, and up when it is lifted.
        let twist = (-0.24 * presses + 0.26 * lifts) * open;
        let ahead = vec3(1.0, twist * beat.cos(), 0.0).normalize();
        let ahead = ahead.lerp(vec3(1.0, -0.125, side * 0.10), shut).normalize();
        // How a place in the wing lies in the body: so far ahead and so far out, at this rise.
        let out = |rise: f32| vec3(0.0, rise.sin(), side * rise.cos());
        let way = |sweep: f32, rise: f32| ahead * sweep.sin() + out(rise) * sweep.cos();
        let face = |rise: f32| out(rise).cross(ahead).normalize() * side;
        let elbow = shoulder + way(sweeps[0], rises[0]) * BONES[0];
        let wrist = elbow + way(sweeps[1], rises[1]) * BONES[1];
        let end = wrist + way(sweeps[2], rises[2]) * BONES[2];
        let lies = |at: Vec3, layer: f32| at.lerp(hug(at, 1.02 + layer), shut);
        let detail = self.detail;
        let mut lay = |from: Vec3, to: Vec3, face: Vec3, layer: f32, own: Feather| {
            let (from, to) = (lies(from, layer * 0.25), lies(to, layer * 0.75));
            self.feather(Feather {
                from: body * from,
                to: body * to,
                face: body.rotation * face,
                skin: [body.rotation * outwards(from), body.rotation * outwards(to)],
                soft: own.soft * shut,
                round: 12.0,
                ..own
            });
        };
        let plain = Feather {
            from: Vec3::ZERO,
            to: Vec3::ZERO,
            face: Vec3::Y,
            bulge: 0.03,
            bend: 0.0,
            width: 0.04,
            // The narrow vane is the one in front.
            before: 0.5,
            cut: Cut::Round,
            tint: MANTLE,
            skin: [Vec3::Y; 2],
            soft: 0.85,
            round: 12.0,
            arch: ARCH,
        };
        let narrow = |share: f32| if side > 0.0 { 1.0 - share } else { share };

        // The feathers of the hand, the outermost first, so that the inner ones lie on them.
        let up = face(rises[2]);
        let few = detail == Detail::Afar;
        for n in (0..HAND.len()).rev() {
            let u = n as f32 / 9.0;
            let long = HAND[n];
            let fans = -1.34 + 1.20 * u.powf(0.85) + sweeps[2] + 0.20;
            let sweep = blend(-1.50 - 0.045 * u, fans);
            let rise = rises[2];
            let from = wrist.lerp(end, 0.06 + 0.94 * u) - up * (0.0012 * n as f32) * open
                + vec3(0.0, 0.040 - 0.0044 * n as f32, side * -0.0010 * n as f32) * shut;
            // Shut, the long ones cross over the rump and lie along the tail, one tip before the next.
            let beyond = [
                0.0, 0.016, 0.036, 0.062, 0.094, 0.130, 0.160, 0.176, 0.166, 0.110,
            ][n];
            let folded = vec3(
                -0.205 - beyond,
                0.044 - 0.0046 * n as f32 - 0.07 * beyond + 0.003 * side,
                side * (0.045 - 0.0014 * n as f32 - 0.09 * beyond),
            );
            let to = (from + way(sweep, rise) * long).lerp(folded, shut);
            // The air bends the long ones up, and most of all when they press on it.
            let bend = (0.05 + 0.13 * u) * (1.0 + 1.5 * presses - 1.5 * lifts) * open;
            let finger = n >= 4;
            lay(
                from,
                to,
                (up - out(rise) * 0.06).lerp(outwards(from) + Vec3::Y * 0.4, shut),
                0.01 + 0.011 * (9 - n) as f32,
                Feather {
                    bend: bend - 0.02 * shut,
                    bulge: 0.02 + 0.05 * shut,
                    width: if n == 9 {
                        0.030
                    } else if finger {
                        0.043
                    } else {
                        0.046
                    },
                    before: narrow(0.30),
                    cut: if finger && open > 0.5 {
                        Cut::Finger
                    } else {
                        Cut::Round
                    },
                    tint: INK.lerp(MANTLE, 0.35 + 0.4 * (1.0 - u)),
                    soft: 0.30,
                    arch: ARCH * (1.0 - 0.85 * shut),
                    ..plain
                },
            );
        }
        // Those of the arm, from the wrist in to the body.
        let arm = if few { 6 } else { 11 };
        let over = face(rises[1]);
        for n in 0..arm {
            let u = n as f32 / (arm - 1) as f32;
            let from = if u < 0.75 {
                wrist.lerp(elbow, u / 0.75)
            } else {
                elbow.lerp(shoulder, (u - 0.75) / 0.36)
            };
            let long = 0.200 + 0.012 * (u * 6.0).sin() - 0.022 * smooth((u - 0.7) / 0.3);
            let sweep = blend(-1.55 + 0.05 * u, -1.38 - 0.26 * u);
            let from = from + over * 0.0010 * n as f32;
            // Shut, they end one after the other before the tail, and the hand reaches on past them.
            let last = smooth((u - 0.55) / 0.45);
            let folded = on_it(
                -0.172 + 0.062 * last - 0.006 * (n % 2) as f32,
                1.80 - 1.25 * u,
                side,
                1.12 + 0.08 * u,
            );
            // There they lie on those of the hand.
            let least = 0.064 - 0.028 * smooth((u - 0.5) / 0.5);
            let folded = folded.with_z(side * folded.z.abs().max(least));
            let to = (from + way(sweep, rises[1]) * long).lerp(folded, shut);
            lay(
                from,
                to,
                (over - out(rises[1]) * 0.05).lerp(outwards(to), shut),
                0.075 + 0.011 * n as f32,
                Feather {
                    bend: 0.03 * open - 0.03 * shut - 0.05 * lifts,
                    bulge: 0.045,
                    width: if few { 0.085 } else { 0.056 },
                    before: narrow(0.40),
                    tint: INK.lerp(MANTLE, 0.7),
                    soft: 0.60,
                    arch: ARCH * (1.0 - 0.60 * shut),
                    ..plain
                },
            );
        }
        if few {
            return;
        }
        // The front edge. The skin between the shoulder and the wrist fills the bend of the elbow.
        let web = wrist.lerp(shoulder, 0.55) + ahead * (0.020 * open + 0.004);
        let front = [
            end + way(sweeps[2], rises[2]) * 0.03,
            end + ahead * 0.006,
            wrist + ahead * 0.012,
            web,
            shoulder + ahead * 0.022 * open,
            shoulder + ahead * 0.010 - way(sweeps[0], rises[0]) * 0.03,
        ];
        let edge = |u: f32| {
            let along = 1.0 + u * 3.0;
            let n = (along as usize).min(3);
            let t = along - n as f32;
            let [p, q, r, s] = [front[n - 1], front[n], front[n + 1], front[(n + 2).min(5)]];
            let (one, two) = ((r - p) * 0.5, (s - q) * 0.5);
            q + t * (one + t * ((r - q) * 3.0 - one * 2.0 - two + t * (one + two - (r - q) * 2.0)))
        };
        let lifted = |u: f32| {
            let hand = smooth(u / 0.45);
            let rise = rises[2] + (rises[1] - rises[2]) * hand;
            (rise + (rises[0] - rise) * smooth((u - 0.6) / 0.4), hand)
        };
        // How thick the arm is there.
        let arm_at = |u: f32| 0.0045 + 0.0105 * u;
        // Two rows that cover the roots of the long ones, and the small ones along the edge.
        for (row, count) in [(0, 13), (1, 12), (2, 13), (3, 14)] {
            let long = [0.112, 0.070, 0.046, 0.034][row];
            for n in 0..count {
                let u = (n as f32 + 0.5 * (row % 2) as f32) / (count as f32 - 0.5);
                let (rise, hand) = lifted(u);
                // The edge of the hand is bare bone, and runs out into the first long feather.
                if row == 3 && hand < 0.6 && open > 0.5 {
                    continue;
                }
                let up = face(rise);
                let back = [0.053, 0.030, 0.008, -0.9 * arm_at(u) * open][row]
                    * (0.35 + 0.65 * hand.max([0.0, 0.0, 0.0, open][row]));
                // The smallest ones come out from under the edge itself and bend over it.
                let from = edge(u) - ahead * back + up * [0.004, 0.006, 0.006, -0.002][row];
                let held = (sweeps[2] - 0.22) * (1.0 - hand) - 1.54 * hand;
                let sweep = blend(-1.52, held);
                let drop = [-0.003, -0.003, -0.002, 0.010 * open][row];
                let to = from + way(sweep, rise) * long * (0.8 + 0.2 * hand) + up * drop;
                lay(
                    from,
                    to,
                    up - out(rise) * SHINGLED,
                    0.15 + 0.022 * row as f32,
                    Feather {
                        bulge: [0.07, 0.07, 0.10, 0.20][row] * (0.4 + 0.6 * hand.max(shut)),
                        bend: -0.04,
                        width: [0.048, 0.042, 0.038, 0.034][row] * (0.62 + 0.38 * hand.max(shut)),
                        // Along the hand nothing stands out before the edge.
                        before: narrow(0.10 + 0.40 * hand.max(shut)),
                        cut: Cut::Tile,
                        tint: MANTLE * [0.95, 1.05, 1.15, 1.2][row],
                        ..plain
                    },
                );
            }
        }
        // Below they come out of the same edge and close the arm in.
        if open > 0.3 {
            for (row, count) in [(0, 12), (1, 14)] {
                let long = [0.088, 0.046][row];
                for n in 0..count {
                    let u = (n as f32 + 0.5 * row as f32) / (count as f32 - 0.5);
                    let (rise, hand) = lifted(u);
                    if row == 1 && hand < 0.6 {
                        continue;
                    }
                    let down = -face(rise);
                    let thick = arm_at(u);
                    let from = edge(u)
                        + ahead * [-0.012, 0.9 * thick][row]
                        + down * [thick * 0.9, 0.001][row];
                    let sweep = (sweeps[2] - 0.22) * (1.0 - hand) - 1.54 * hand;
                    let to = from
                        + way(sweep, rise) * long * (0.75 + 0.25 * hand)
                        + down * [0.001, thick * 1.1][row];
                    let own = Feather {
                        bulge: [0.05, 0.16][row],
                        width: [0.046, 0.034][row] * (0.62 + 0.38 * hand),
                        before: 1.0 - narrow(0.10 + 0.40 * hand),
                        cut: Cut::Tile,
                        tint: INK.lerp(MANTLE, 0.8),
                        ..plain
                    };
                    lay(from, to, down - out(rise) * SHINGLED, 0.0, own);
                }
            }
        }
        // The thumb has three small feathers of its own, over the bend of the hand.
        for n in 0..3 {
            let u = n as f32 / 2.0;
            let up = face(rises[2]);
            let from = wrist + ahead * (0.006 - 0.004 * u) + up * (0.003 + 0.002 * u);
            let to = from
                + way(blend(-1.50, sweeps[2] - 0.06 - 0.16 * u), rises[2]) * (0.070 - 0.014 * u);
            let lance = Feather {
                bulge: 0.05,
                width: 0.021,
                before: narrow(0.35),
                tint: INK.lerp(MANTLE, 0.6),
                ..plain
            };
            lay(from, to, up, 0.21 + 0.01 * u, lance);
        }
        // The bones and the flesh about them, under it all.
        let rings: Vec<Ring> = (0..=10)
            .map(|n| {
                let u = n as f32 / 10.0;
                let (rise, _) = lifted(u);
                let (inwards, up) = (-out(rise), face(rise));
                let turn = Quat::from_mat3(&Mat3::from_cols(inwards, up, inwards.cross(up)));
                // Nothing is seen of the arm in a wing that is shut.
                let thick = arm_at(u) * smooth(u / 0.08) * smooth(open * 1.6);
                let at = lies(edge(u), 0.0) - up * thick * 0.15;
                Ring::new(
                    body * Transform::from_translation(at).with_rotation(turn.normalize()),
                    Vec3::ZERO,
                    [thick * 0.75, thick * 0.8, thick * 1.1],
                    MANTLE,
                )
            })
            .collect();
        if open > 0.05 {
            self.body(&rings, 1, if detail == Detail::Own { 12 } else { 7 }, 0.5);
        }
        if detail == Detail::Own {
            return;
        }
        // Those of the shoulder close the back between the wings and lie over their roots. Each row
        // comes out of the skin under the one before it.
        let mut cover = |from: Vec3, to: Vec3, width: f32, bulge: f32, tint: f32| {
            self.feather(Feather {
                from: body * from,
                to: body * to,
                face: body.rotation
                    * (outwards(from.lerp(to, 0.5))
                        + (to - from).normalize().cross(outwards(from)) * SHINGLED),
                bulge,
                bend: -0.02,
                width,
                cut: Cut::Tile,
                tint: MANTLE * tint,
                round: 12.5,
                skin: [body.rotation * outwards(from), body.rotation * outwards(to)],
                soft: 0.94,
                ..plain
            });
        };
        for (row, count) in [(0, 4), (1, 5), (2, 5), (3, 4), (4, 3), (5, 2)] {
            // Before that the back of a bird that sits is already its neck.
            let x = 0.108 - 0.034 * shut - (0.038 - 0.006 * shut) * row as f32;
            for n in (0..count).rev() {
                let round =
                    (0.14 + 0.27 * n as f32 + 0.13 * (row % 2) as f32) * (1.0 - 0.42 * open);
                let long = 0.078 + 0.006 * row as f32;
                // The outer ones lie on the wing, which is over the skin.
                let over = smooth((round - 0.45) / 0.5) * 0.16 * shut;
                let from = on_it(x, round, side, 0.97 + over * 0.6 * smooth(row as f32));
                let to = on_it(x - long, round + 0.04 * open, side, 1.045 + over);
                cover(from, to, 0.037, 0.09, 1.1);
            }
        }
        // And those of the breast lie over its front edge, when it is shut.
        for (row, count) in [(0, 8), (1, 8), (2, 7)] {
            if open > 0.5 {
                break;
            }
            for n in 0..count {
                let u = (n as f32 + 0.5 * (row % 2) as f32) / 7.5;
                let round = 0.70 + 1.65 * u;
                let x = 0.146 - 0.026 * row as f32 - 0.010 * u;
                let from = on_it(x, round, side, 0.97);
                let over = (1.0 - u * 0.4) * shut * (0.10 + 0.045 * row as f32);
                let to = on_it(x - 0.066, round + 0.03, side, 1.03 + over);
                cover(from, to, 0.034, 0.10, 1.0);
            }
        }
    }

    fn tail(&mut self, body: Transform, spread: f32, lean: f32) {
        let root = vec3(-0.170, 0.016, 0.0);
        let few = self.detail == Detail::Afar;
        let count = if few { 5 } else { 12 };
        for n in 0..count {
            // From the outermost in, by turns, for the middle pair lies on top.
            let pair = (n / 2) as f32 / ((count - 1) / 2) as f32;
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let u = side * (1.0 - pair + 0.06);
            let fan = u * (0.050 + 0.435 * spread);
            let long = 0.290 - 0.068 * u.abs().powf(1.3);
            let way = vec3(-fan.cos(), -0.05 * u.abs() + 0.10 * spread, fan.sin());
            let from = root + vec3(0.0, 0.0012 * (n as f32), u * (0.020 + 0.010 * spread));
            let face = vec3(0.0, 1.0, lean * 0.5 + 0.10 * u);
            self.feather(Feather {
                from: body * from,
                to: body * (from + way * long),
                face: body.rotation * face,
                bulge: 0.01,
                bend: -0.02 + 0.03 * spread,
                width: if few { 0.085 } else { 0.048 + 0.006 * spread },
                before: if u > 0.0 { 0.34 } else { 0.66 },
                cut: Cut::Round,
                tint: INK.lerp(MANTLE, 0.4 + 0.4 * (1.0 - u.abs())),
                skin: [body.rotation * Vec3::Y; 2],
                soft: 0.0,
                round: 0.0,
                arch: ARCH,
            });
        }
        if few {
            return;
        }
        // The rump runs out over its root, above and below.
        for (over, row) in [(1.0, 0), (1.0, 1), (-1.0, 0), (-1.0, 1)] {
            for n in 0..5 {
                let u = (n as f32 - 2.0) / 2.6;
                let x = -0.172 + 0.040 * row as f32;
                let [middle, up, down, wide] = girth(x);
                let rise = if over > 0.0 { up } else { down };
                let from = vec3(
                    x,
                    middle + over * rise * (0.90 - 0.22 * u * u),
                    u * wide * 0.72,
                );
                let fan = u * (0.10 + 0.34 * spread);
                let long = 0.104 - 0.018 * u.abs();
                let to = root
                    + vec3(
                        x + 0.170 - long * fan.cos(),
                        over * 0.007,
                        u * 0.030 + long * fan.sin(),
                    );
                let out = vec3(0.0, over, 0.5 * u);
                self.feather(Feather {
                    from: body * from,
                    to: body * to,
                    face: body.rotation * out,
                    bulge: 0.02,
                    bend: -0.01,
                    width: 0.038,
                    before: 0.5,
                    cut: Cut::Tile,
                    tint: MANTLE,
                    skin: [body.rotation * out.normalize(); 2],
                    soft: 0.9,
                    round: 14.0,
                    arch: ARCH,
                });
            }
        }
    }

    /// The bill, with its bent ridge, and the bristles that lie over its root. `own` looks along it.
    fn bill(&mut self, own: Transform, gape: f32) {
        // Seen from the eyes it would be as blunt as a thumb, so there it is longer.
        let longer = if self.detail == Detail::Own {
            OWN_BILL
        } else {
            1.0
        };
        let row = |x: f32, y: f32, up: f32, down: f32, side: f32| {
            let ridge = 0.34 * smooth((x - 0.030) / 0.03);
            let x = x + (x - 0.06).max(0.0) * (longer - 1.0);
            Ring::new(own, vec3(x, y, 0.0), [up, down, side], HORN).ridged(ridge)
        };
        let upper = [
            row(0.022, 0.002, 0.0, 0.0, 0.0),
            row(0.030, 0.002, 0.0200, 0.007, 0.0172),
            row(0.060, 0.002, 0.0195, 0.006, 0.0142),
            row(0.085, 0.001, 0.0165, 0.005, 0.0112),
            row(0.103, -0.002, 0.0122, 0.004, 0.0080),
            row(0.1140, -0.0055, 0.0074, 0.004, 0.0046),
            row(0.1195, -0.0100, 0.0030, 0.002, 0.0020),
            row(0.1206, -0.0122, 0.0, 0.0, 0.0),
        ];
        let (between, around) = match self.detail {
            Detail::Own => (4, 24),
            Detail::Near => (2, 14),
            Detail::Middling => (1, 8),
            Detail::Afar => (1, 5),
        };
        self.body(&upper, between, around, 0.55);
        let jaw = own
            * Transform::from_xyz(0.020, -0.005, 0.0)
                .with_rotation(Quat::from_rotation_z(-0.44 * gape));
        let row = |x: f32, y: f32, up: f32, down: f32, side: f32| {
            Ring::new(jaw, vec3(x, y, 0.0), [up, down, side], HORN * 0.5)
        };
        let lower = [
            row(-0.006, 0.0, 0.0, 0.0, 0.0),
            row(0.006, 0.0, 0.0045, 0.0135, 0.0150),
            row(0.040, 0.0, 0.0045, 0.0118, 0.0122),
            row(0.066, 0.001, 0.0040, 0.0080, 0.0084),
            row(0.082, 0.002, 0.002, 0.0040, 0.0040),
            row(0.089, 0.003, 0.0, 0.0, 0.0),
        ];
        self.body(&lower, between.div_ceil(2), around, 0.4);
        if self.detail < Detail::Near {
            return;
        }
        if gape > 0.05 {
            let tongue = |x: f32, up: f32, side: f32| {
                Ring::new(
                    jaw,
                    vec3(x, 0.0025, 0.0),
                    [up, 0.002, side],
                    vec3(0.050, 0.014, 0.017),
                )
            };
            let tongue = [
                tongue(0.004, 0.0, 0.0),
                tongue(0.012, 0.0042, 0.0112),
                tongue(0.040, 0.0032, 0.0082),
                tongue(0.060, 0.0016, 0.0040),
                tongue(0.064, 0.0, 0.0),
            ];
            self.body(&tongue, 2, 10, 0.0);
            // The throat is dark behind it.
            let half = (0.44 * gape * 0.5).tan();
            let throat = |x: f32, side: f32| {
                let way = own
                    * Transform::from_xyz(0.020, -0.005, 0.0)
                        .with_rotation(Quat::from_rotation_z(-0.22 * gape));
                let reach = (x * half + 0.002) * (side > 0.0) as u8 as f32;
                Ring::new(
                    way,
                    vec3(x, 0.0, 0.0),
                    [reach, reach, side],
                    vec3(0.012, 0.0030, 0.0036),
                )
            };
            let throat = [
                throat(0.0, 0.0),
                throat(0.006, 0.0168),
                throat(0.022, 0.0140),
                throat(0.027, 0.0),
            ];
            self.body(&throat, 1, 12, 0.0);
        }
        // Those of the chin run out over the root of the lower one.
        if self.detail == Detail::Near {
            for side in [-1.0, 1.0] {
                for n in 0..7 {
                    let round = 1.62 + 0.235 * n as f32;
                    let (down, wide) = (round.cos(), side * round.sin());
                    let long = 0.040 + 0.005 * ((n * 3) % 4) as f32;
                    let from = own * vec3(0.026, -0.002 + 0.0215 * down, 0.0240 * wide);
                    let to = jaw * vec3(long, 0.0112 * down, 0.0122 * wide);
                    let out = own.rotation * vec3(0.0, down, wide);
                    self.feather(Feather {
                        from,
                        to,
                        face: out,
                        bulge: 0.01,
                        bend: 0.0,
                        width: 0.0105,
                        before: 0.5,
                        cut: Cut::Lance,
                        tint: COAL,
                        skin: [out; 2],
                        soft: 0.6,
                        round: 50.0,
                        arch: ARCH,
                    });
                }
            }
        }
        // The bristles start between the eyes and lie forward over half the bill. Of its own ones a
        // raven sees the tips.
        let count = if self.detail == Detail::Own { 27 } else { 36 };
        let behind = if self.detail == Detail::Own {
            -0.020
        } else {
            0.0
        };
        for side in [-1.0, 1.0] {
            for n in 0..count {
                let (row, u) = ((n / 9) as f32, (n % 9) as f32 / 8.0);
                if self.detail == Detail::Own && u > 0.6 {
                    continue;
                }
                let round = 0.06 + 1.36 * u + 0.08 * (row % 2.0);
                // On the bill, or on the skin that runs out over its root.
                let skin = |x: f32, over: f32| {
                    let share = ((x - 0.040) / 0.018).clamp(0.0, 1.0);
                    let (up, wide) = (0.0248 - 0.0044 * share, 0.0212 - 0.0060 * share);
                    let bare = (x - 0.060).max(0.0);
                    let up = up - (bare * 0.12 + bare * bare * 1.3) + over;
                    let wide = wide - bare * 0.12 + over;
                    let ridge = 0.34 * smooth((x - 0.030) / 0.03) * round.cos().max(0.0);
                    vec3(
                        x,
                        0.002 + round.cos() * up,
                        side * round.sin() * wide * (1.0 - ridge),
                    )
                };
                let start = 0.032 + 0.007 * row - 0.004 * u + behind;
                let long = 0.024 + 0.003 * ((n * 7) % 5) as f32 - 0.006 * u - behind * 0.5;
                let (from, to) = (
                    skin(start, -0.0006),
                    skin(start + long, 0.0008 - 0.0010 * round.cos().max(0.0)),
                );
                let out = own.rotation * vec3(0.0, round.cos(), side * round.sin());
                self.feather(Feather {
                    from: own * from,
                    to: own * to,
                    face: out,
                    bulge: 0.05,
                    bend: 0.0,
                    width: 0.0062,
                    before: 0.5,
                    cut: Cut::Lance,
                    tint: COAL,
                    skin: [out; 2],
                    soft: 0.4,
                    round: 50.0,
                    arch: ARCH,
                });
            }
        }
    }

    fn eyes(&mut self, skull: Transform, shut: bool) {
        for side in [-1.0, 1.0] {
            let out = skull
                * Transform::from_xyz(0.016, 0.006, side * 0.0298)
                    .with_rotation(Quat::from_rotation_y(-side * 1.25));
            // +X is out of the head here.
            let ball = |p: &mut Self, at: Vec3, wide: f32, deep: f32, tint: Vec3| {
                let row = |x: f32, wide: f32| Ring::new(out, at + Vec3::X * x, [wide; 3], tint);
                let rings = [
                    row(-0.3 * deep, wide * 0.9),
                    row(0.45 * deep, wide * 0.82),
                    row(0.85 * deep, wide * 0.45),
                    row(deep, 0.0),
                ];
                p.body(&rings, 1, 22, 0.0);
            };
            if shut {
                ball(self, Vec3::ZERO, 0.0084, 0.0030, MANTLE);
                continue;
            }
            ball(self, Vec3::ZERO, 0.0082, 0.0024, INK * 0.4);
            ball(
                self,
                vec3(0.0006, 0.0, 0.0),
                0.0062,
                0.0038,
                vec3(0.0060, 0.0036, 0.0028),
            );
            ball(
                self,
                vec3(0.0030, 0.0, 0.0),
                0.0038,
                0.0016,
                Vec3::splat(0.002),
            );
            // The glint, which in the dream is as large as a star.
            let star = if self.glass { 0.0021 } else { 0.0014 };
            ball(
                self,
                vec3(0.0036, 0.0026, side * 0.0013),
                star,
                0.0012,
                Vec3::splat(0.75),
            );
        }
    }

    /// One leg, from under the belly to the toes. `root` has its feet at the origin. In the air
    /// they are drawn up under the tail.
    fn leg(&mut self, body: Transform, root: Transform, side: f32, tucked: f32, limp: f32) {
        let close = self.detail > Detail::Afar;
        let hip = body * vec3(-0.020, -0.052 + 0.020 * tucked, side * 0.040);
        let thread = |p: &mut Self, line: &[(Vec3, f32)], tint: Vec3, around: usize, gloss: f32| {
            let rings: Vec<Ring> = (0..line.len())
                .map(|n| {
                    let (before, after) = (n.saturating_sub(1), (n + 1).min(line.len() - 1));
                    let way = (line[after].0 - line[before].0).normalize_or(Vec3::X);
                    let turn = Quat::from_rotation_arc(Vec3::X, way);
                    let frame = Transform::from_translation(line[n].0).with_rotation(turn);
                    Ring::new(frame, Vec3::ZERO, [line[n].1; 3], tint)
                })
                .collect();
            p.body(&rings, 1, around, gloss)
        };
        let hock = (root * vec3(-0.036, 0.082, side * 0.042))
            .lerp(body * vec3(-0.098, -0.052, side * 0.030), tucked);
        let foot = (root * vec3(0.004, 0.008, side * 0.044))
            .lerp(body * vec3(-0.172, -0.024, side * 0.020), tucked);
        let knee = hip.lerp(hock, 0.35);
        let thigh = [
            (hip + (hip - hock) * 0.25, 0.0),
            (hip, 0.029 - 0.007 * tucked),
            (knee, 0.027 - 0.007 * tucked),
            (hip.lerp(hock, 0.72), 0.016),
            (hock, 0.0085),
            (hock.lerp(foot, 0.12), 0.0),
        ];
        thread(self, &thigh, INK, if close { 10 } else { 5 }, 0.0);
        if self.detail >= Detail::Near {
            // The breeches hang down over the hock, so these lie the other way.
            for n in 0..40 {
                let angle = n as f32 / 10.0 * std::f32::consts::TAU + (n / 10) as f32 * 0.31;
                let at = hip.lerp(hock, [-0.22, 0.05, 0.36, 0.64][n / 10]);
                let out = root.rotation * vec3(angle.cos(), 0.0, angle.sin());
                // Shaggy: no two are turned quite alike.
                let ruffled = |k: usize| ((n * k) % 11) as f32 / 11.0 - 0.5;
                let face = out + vec3(ruffled(3), ruffled(7), ruffled(5)) * 1.1;
                let wide = [0.024, 0.034, 0.031, 0.020][n / 10] * (1.0 - 0.2 * tucked);
                self.feather(Feather {
                    from: at + out * wide,
                    to: at + (hock - hip) * 0.46 + out * (wide * 0.80),
                    face,
                    bulge: 0.06,
                    bend: 0.0,
                    width: 0.023,
                    before: 0.5,
                    cut: Cut::Lance,
                    tint: INK,
                    skin: [out; 2],
                    soft: 0.0,
                    round: 30.0,
                    arch: ARCH,
                });
            }
        }
        if self.detail >= Detail::Near {
            // The flank runs down over the thigh.
            for n in 0..16 {
                let (row, u) = ((n / 8) as f32, (n % 8) as f32 / 7.0);
                let x = 0.040 - 0.105 * u - 0.006 * row;
                let from = on_it(x, 1.72 + 0.16 * row, side, 0.985);
                let way = hip.lerp(hock, 0.42 + 0.14 * row - 0.20 * (u - 0.5).abs());
                let ahead = body.rotation * Vec3::X * (0.5 - u) * 0.052;
                let out = body.rotation * vec3(0.0, -0.1, side);
                let to = way + ahead + out * (0.034 - 0.006 * row - 0.016 * tucked);
                let lies = body.rotation * outwards(from);
                self.feather(Feather {
                    from: body * from,
                    to,
                    face: out + body.rotation * Vec3::X * (0.9 - 1.8 * u) * 0.5,
                    bulge: 0.10,
                    bend: -0.03,
                    width: 0.026,
                    before: 0.5,
                    cut: Cut::Tile,
                    tint: MANTLE,
                    skin: [
                        lies,
                        (lies + body.rotation * Vec3::X * (0.5 - u)).normalize(),
                    ],
                    soft: 0.8,
                    round: 14.0,
                    arch: ARCH,
                });
            }
        }
        // Plates all down the front of it, and a joint at either end.
        let plates = if self.detail >= Detail::Near { 9 } else { 1 };
        let mut shank = vec![(hock + (hock - foot) * 0.10, 0.0), (hock, 0.0074)];
        for n in 1..=plates * 2 {
            let u = n as f32 / (plates * 2 + 1) as f32;
            let thick = 0.0054 + 0.0016 * (u * 2.0 - 1.0).powi(4);
            shank.push((
                hock.lerp(foot, u),
                thick * if n % 2 == 0 { 1.10 } else { 0.94 },
            ));
        }
        shank.extend([(foot, 0.0072), (foot + (foot - hock) * 0.06, 0.0)]);
        thread(self, &shank, HORN, if close { 8 } else { 4 }, 0.5);
        if !close {
            return;
        }
        // Three toes ahead and one back, each with its claw.
        for (yaw, long) in [(0.42, 0.040), (0.0, 0.050), (-0.42, 0.040), (3.14, 0.034)] {
            let way = Quat::from_rotation_y(yaw * (1.0 - 0.6 * tucked * (yaw < 3.0) as u8 as f32));
            let lies = Quat::from_rotation_z(-2.75 * tucked);
            // Drawn up, they are half closed. Those of a dead bird are shut.
            let shuts = 0.9 * tucked + 0.9 * limp;
            let place = |x: f32, y: f32| {
                let curls = Quat::from_rotation_z(-shuts * (x / long).max(0.0) * 1.05);
                foot + root.rotation * (lies * (way * (curls * vec3(x, y, 0.0))))
            };
            let toe = [
                (place(-0.004, 0.0), 0.0),
                (place(0.004, 0.0), 0.0052),
                (place(long * 0.45, 0.0035), 0.0044),
                (place(long * 0.52, -0.0005), 0.0036),
                (place(long * 0.92, -0.0005), 0.0042),
                (place(long * 1.08, 0.0030), 0.0030),
                (place(long * 1.28, 0.0005), 0.0016),
                (place(long * 1.36, -0.0062), 0.0),
            ];
            thread(self, &toe, HORN * 0.8, 6, 0.4);
        }
    }
}

pub(super) fn draw(batch: &mut BatchScratch, pose: Pose, detail: Detail, sight: Sight) {
    let mut p = Plumage {
        batch,
        detail,
        eye: sight.eye,
        glass: sight.glass,
        panes: 0,
    };
    let Pose {
        peck,
        spread,
        beat,
        limp,
        ..
    } = pose;
    let upright = Transform::from_translation(pose.feet)
        .with_rotation(Quat::from_rotation_y(-pose.facing.to_angle()));
    let middle = Vec3::Y * 0.2;
    let turned = Quat::from_rotation_x(-pose.roll * spread) * pose.tumble;
    let root = upright
        * Transform::from_translation(middle).with_rotation(turned)
        * Transform::from_translation(-middle);
    // It sits up, lies flat in the air, and bows to what it picks at. The body rises on each
    // stroke that presses down.
    let body = root
        * Transform::from_xyz(0.0, 0.216 - 0.034 * peck + 0.016 * pose.drive * spread, 0.0)
            .with_rotation(Quat::from_rotation_z(
                0.42 * (1.0 - spread) + pose.pitch - 0.68 * peck,
            ));
    // The head of a dead bird hangs back and to the side.
    let crown = (root * vec3(0.150, 0.366 + pose.call * 0.016, 0.0))
        .lerp(body * vec3(0.236, 0.040, 0.0), spread)
        .lerp(root * vec3(0.226, 0.150, 0.0), peck)
        .lerp(body * vec3(0.168, 0.118, 0.062), limp);
    let skull = Transform::from_translation(crown).with_rotation(
        root.rotation
            * Quat::from_rotation_y(pose.look - 0.9 * limp)
            * Quat::from_rotation_z(
                pose.call * 0.30 - peck * 1.02 + pose.pitch * 0.5 - 0.06 * (1.0 - spread)
                    + 1.25 * limp,
            ),
    );

    // The tail first, and the body over its roots.
    let tail = body
        * Transform::from_xyz(-0.17, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_z(0.14 * (1.0 - spread)))
        * Transform::from_xyz(0.17, 0.0, 0.0);
    p.tail(tail, spread, pose.roll);

    let of = |x: f32, y: f32, reach: [f32; 3]| Ring::new(body, vec3(x, y, 0.0), reach, MANTLE);
    let on = |x: f32, y: f32, reach: [f32; 3]| Ring::new(skull, vec3(x, y, 0.0), reach, MANTLE);
    let sits = 1.0 - spread;
    // Of a bird that sits the neck runs down to the back in one curve.
    let breast = of(0.118, 0.010, [0.062 + 0.018 * sits, 0.072, 0.073]);
    let nape = on(
        -0.046,
        -0.012,
        [0.043 + 0.005 * sits, 0.046, 0.038 + 0.008 * sits],
    );
    let up_the_neck = (nape.at - breast.at).normalize_or(Vec3::X);
    let across = root.rotation * Vec3::Z;
    let neck = Quat::from_mat3(&Mat3::from_cols(
        up_the_neck,
        across.cross(up_the_neck).normalize_or(Vec3::Y),
        across.reject_from(up_the_neck).normalize_or(Vec3::Z),
    ));
    let neck = if neck.is_finite() {
        neck.normalize()
    } else {
        body.rotation
    };
    let fluffs = 0.0045 * (1.0 - spread) + 0.011 * pose.call;
    let trunk = |n: usize| {
        let [x, y, up, down, side] = TRUNK[n];
        of(x, y, [up, down, side])
    };
    let rings = [
        trunk(0),
        trunk(1),
        trunk(2),
        trunk(3),
        trunk(4),
        breast.turned(body.rotation.slerp(neck, 0.45)),
        Ring {
            at: breast.at.lerp(nape.at, 0.55),
            // Not quite across the neck, or the skin of the nape would fold.
            turn: body.rotation.slerp(neck, 0.56),
            reach: vec3(0.053 + 0.016 * sits, 0.060 + fluffs, 0.046 + 0.012 * sits),
            ..nape
        },
        nape.turned(neck.slerp(skull.rotation, 0.25)),
        on(-0.008, 0.000, [0.0385, 0.037, 0.0410 - 0.0030 * sits])
            .turned(neck.slerp(skull.rotation, 0.6)),
        on(0.020, 0.000, [0.0318, 0.029, 0.0335 - 0.0040 * sits]),
        on(0.040, 0.001, [0.0248, 0.0185, 0.0212]),
        on(0.058, 0.002, [0.0204, 0.0100, 0.0152]),
        on(0.066, 0.002, [0.0, 0.0, 0.0]),
    ];
    let (between, around) = match detail {
        Detail::Near | Detail::Own => (3, 18),
        Detail::Middling => (2, 10),
        Detail::Afar => (1, 7),
    };
    let skin = p.body(&rings, between, around, 0.9);
    if detail >= Detail::Near {
        // The belly and the back in small tiles, smaller towards the head, and long ones over the
        // root of the tail.
        let tailward = body.rotation * Vec3::NEG_X;
        p.dress(
            &skin,
            [1, 15],
            Cut::Tile,
            MANTLE,
            tailward,
            0.075,
            |along, turn| {
                let small = smooth((along - 0.30) / 0.22);
                // On the back they go on up the neck.
                let above = (turn.rem_euclid(1.0) - 0.5).abs() > 0.28;
                let up_to = if above { 0.58 } else { 0.50 };
                (0.11..up_to).contains(&along).then_some([
                    0.052 - 0.014 * small,
                    0.036 - 0.010 * small,
                    0.0030 - 0.0018 * small,
                ])
            },
        );
        // Narrow ones on the neck, and the finest on the head, up to the eyes and the bill.
        p.dress(
            &skin,
            [1, 19],
            Cut::Lance,
            MANTLE,
            tailward,
            0.045,
            |along, turn| {
                let small = smooth((along - 0.56) / 0.16);
                let under = (turn.rem_euclid(1.0) - 0.5).abs();
                // The beard has its own.
                let neck =
                    (if under > 0.28 { 0.56 } else { 0.47 }..0.62).contains(&along) && under > 0.14;
                (neck || ((0.62..0.90).contains(&along) && under > 0.10)).then_some([
                    0.036 - 0.016 * small + 0.008 * (1.0 - small) * smooth(under * 4.0 - 1.0),
                    0.020 - 0.008 * small,
                    0.0016 - 0.0010 * small,
                ])
            },
        );
        // And the beard of the throat, which stands out when it calls.
        p.dress(
            &skin,
            [1, 30],
            Cut::Lance,
            COAL,
            tailward,
            0.05,
            |along, turn| {
                let aside = (turn.rem_euclid(1.0) - 0.5).abs() / 0.17;
                let long = 0.060 - 0.018 * aside;
                ((0.51..0.74).contains(&along) && aside < 1.0).then_some([
                    long,
                    0.017,
                    0.0030 + 1.1 * fluffs * (1.0 - aside * aside),
                ])
            },
        );
    }
    if detail == Detail::Middling && p.glass {
        p.dress(
            &skin,
            [2, 9],
            Cut::Tile,
            MANTLE,
            body.rotation * Vec3::NEG_X,
            0.07,
            |along, _| {
                (0.14..0.86)
                    .contains(&along)
                    .then_some([0.075, 0.052, 0.004])
            },
        );
    }
    p.bill(skull, pose.call);
    if detail >= Detail::Near && pose.call < 0.05 {
        for side in [-1.0, 1.0] {
            // The corner of the mouth goes back to under the eye.
            p.feather(Feather {
                from: skull * vec3(0.060, -0.0048, side * 0.0130),
                to: skull * vec3(0.018, -0.0108, side * 0.0278),
                face: skull.rotation * vec3(0.30, -0.25, side),
                bulge: -0.030,
                bend: 0.0,
                width: 0.0030,
                before: 0.5,
                cut: Cut::Lance,
                tint: INK * 0.15,
                skin: [Vec3::Y; 2],
                soft: 0.0,
                round: 0.0,
                arch: ARCH,
            });
        }
    }
    if detail > Detail::Afar {
        p.eyes(skull, limp > 0.5);
    }
    for side in [-1.0, 1.0] {
        // No two wings of a dead bird hang alike.
        let held = Held {
            spread: spread + (0.88 - 0.06 * side - spread) * limp,
            beat: beat + (0.20 * side - 0.55) * limp,
            drive: pose.drive - (0.30 + 0.1 * side) * limp,
        };
        p.wing(body, side, held);
        p.leg(
            body,
            root,
            side,
            (spread * (1.0 - limp)).max((0.42 + 0.16 * side) * limp),
            limp,
        );
    }
}

/// How the sleeper's own raven holds itself.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct OwnBody {
    pub spread: f32,
    pub beat: f32,
    pub drive: f32,
    pub peck: f32,
}

/// What a raven sees of itself: its own bill, and its wings. `eye` looks along +X.
pub(super) fn draw_own(batch: &mut BatchScratch, eye: Transform, bird: OwnBody) {
    let mut p = Plumage {
        batch,
        detail: Detail::Own,
        eye: eye.translation,
        glass: true,
        panes: 0,
    };
    p.bill(eye * own_bill(bird.peck), 0.0);
    if bird.spread < 0.02 {
        return;
    }
    // The wings are smaller and reach further forward than they do on the bird, or nobody would
    // see them without turning the head. They keep to the sides: the middle is for the way ahead.
    let body = eye
        * Transform::from_xyz(0.125, -0.225 + 0.012 * bird.drive, 0.0)
            .with_scale(Vec3::splat(0.70));
    for side in [-1.0, 1.0] {
        let held = Held {
            spread: bird.spread,
            beat: 0.22 + 0.33 * bird.beat,
            drive: bird.drive,
        };
        let out = Transform::from_xyz(0.0, 0.0, side * 0.10)
            .with_rotation(Quat::from_rotation_y(side * 0.50));
        p.wing(body * out, side, held);
    }
}

/// How much longer the front of its bill is than that of the others.
const OWN_BILL: f32 = 1.45;

fn own_bill(peck: f32) -> Transform {
    Transform::from_xyz(0.036 + 0.05 * peck, -0.068 - 0.010 * peck, 0.)
        .with_rotation(Quat::from_rotation_z(-0.10 - 0.30 * peck))
}

/// Where something lies that the sleeper's own raven holds by the edge, with the end of its bill.
/// It sticks out before the bill and is turned up towards the eye, or the bill would hide it.
/// `eye` looks along +X.
pub(crate) fn in_own_bill(eye: Transform, peck: f32) -> Transform {
    let held = Transform::from_xyz(0.060 + 0.068 * OWN_BILL, -0.004, 0.);
    eye * own_bill(peck) * held.with_rotation(Quat::from_rotation_z(0.6))
}
