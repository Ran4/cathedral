//! What stops the player at the Alder Moorings and on the Eel Bridge, and what carries them up
//! the outside stair. Heights are over the floor of the bridge's house or of the warehouse.

use super::{
    bridge::{self, BASKETS, FLOOR, HALF, LANDING, LONG, PLATE, RAIL, RIDGE, ROOT, STAIR, STAIR_X},
    goods::{LEANING, LOADS, Stand},
    walls::LOFTS,
    yard::{self, DECK, DECK_V, DECK_Y, Floors, GATE, PIER, TURN, TURN_V},
};
use crate::city::{
    cathedral::carve::{Span, Wall, split},
    ilvane::{Solid, solid},
};
use bevy::prelude::*;

/// A wall whose places are counted as those of the bridge: across, up and along.
fn deck() -> Wall {
    Wall::new(bridge::at(0., 0., 0.), Vec3::Z)
}

/// A square post in the ground.
fn post(w: &Wall, [u, d]: Span, half: f32, y: Span) -> Solid {
    solid(w, [[u - half, u + half], y, [d - half, d + half]])
}

/// The bridge itself, in the place of the house that the plan has in the air.
pub(super) fn span() -> Vec<Solid> {
    let w = &deck();
    let whole = [ROOT, LONG];
    let right = -0.28;
    let mut all = vec![
        solid(w, [[-HALF, HALF], [3.54, FLOOR], whole]),
        solid(
            w,
            [[-HALF, right], [FLOOR - 0.24, FLOOR], [LONG, LANDING[1]]],
        ),
        // The gable beside the door, over it, and the rails of the landing.
        solid(
            w,
            [[-HALF, STAIR_X[0]], [FLOOR, PLATE], [LONG - 0.12, LONG]],
        ),
        solid(
            w,
            [
                [STAIR_X[1] + 0.1, HALF],
                [FLOOR, PLATE],
                [LONG - 0.12, LONG],
            ],
        ),
        solid(
            w,
            [[-HALF, HALF], [PLATE, PLATE + 0.6], [LONG - 0.12, LONG]],
        ),
        solid(
            w,
            [
                [right - 0.14, right],
                [FLOOR, FLOOR + 1.08],
                [LONG, LANDING[1]],
            ],
        ),
        solid(
            w,
            [
                [STAIR_X[1], right],
                [FLOOR, FLOOR + 1.08],
                [LANDING[1] - 0.14, LANDING[1]],
            ],
        ),
        solid(
            w,
            [
                [-HALF, STAIR_X[0]],
                [FLOOR, FLOOR + 1.08],
                [LONG, LANDING[1]],
            ],
        ),
    ];
    for side in [-1_f32, 1.] {
        let u = if side > 0. {
            [HALF - 0.1, HALF + 0.12]
        } else {
            [-HALF - 0.12, -HALF + 0.1]
        };
        all.push(solid(w, [u, [FLOOR, RAIL], whole]));
        for run in bridge::walled(side) {
            all.push(solid(w, [u, [RAIL, PLATE], run]));
        }
    }
    for (share, reach) in [(0.35, 1.), (0.7, 0.62), (0.98, 0.28)] {
        let half = (HALF + bridge::OVER) * reach;
        let y = [PLATE, PLATE + (RIDGE - PLATE) * share];
        all.push(solid(w, [[-half, half], y, [ROOT, LONG + 0.7]]));
    }
    all
}

/// The outside stair with its rails and legs, and the baskets under it. One walks up it.
pub(super) fn stair() -> Vec<Solid> {
    let w = &deck();
    let rise = FLOOR / bridge::STEPS as f32;
    let tread = (STAIR[1] - STAIR[0]) / bridge::STEPS as f32;
    let step = |i: usize| {
        let s = STAIR[0] + tread * (i as f32 - 1.);
        (FLOOR - rise * i as f32, [s, s + tread])
    };
    let mut all = Vec::new();
    for i in 1..bridge::STEPS {
        let (top, run) = step(i);
        all.push(solid(w, [STAIR_X, [top - 0.26, top], run]));
        for u in STAIR_X {
            let y = [top - 0.36, top + 1.05];
            all.push(solid(w, [[u - 0.05, u + 0.05], y, run]));
        }
    }
    for u in STAIR_X {
        for s in [STAIR[0] + 1.5, STAIR[0] + 3.2] {
            all.push(post(w, [u, s], 0.08, [-0.4, FLOOR * 0.5]));
        }
    }
    for u in [-HALF + 0.08, -0.36] {
        all.push(post(w, [u, LANDING[1] - 0.1], 0.1, [-0.4, FLOOR + 1.05]));
    }
    // The posts against the warehouse.
    for u in [-HALF + 0.16, HALF - 0.16] {
        all.push(post(w, [u, 0.02], 0.13, [-0.4, 3.6]));
    }
    for [u, s, r, tall] in BASKETS {
        all.push(post(w, [u, s], r * 0.85, [-0.3, tall]));
    }
    all
}

/// What stands on the ground of the yard. `ground` is the height of the street over the floor
/// of the first warehouse.
pub(super) fn goods(floors: Floors, ground: &dyn Fn(Vec2) -> f32) -> Vec<Solid> {
    let [_, out] = yard::ways();
    let w = &Wall::new(yard::at(0., 0., 0.), out);
    // Along this wall one counts the other way.
    let run = |[a, z]: Span| [-z, -a];
    let foot = |s: f32, v: f32| ground(yard::spot(v, s));
    let mut all = vec![
        solid(w, [run(GATE), [-0.8, yard::STONE_TOP], PIER]),
        solid(w, [run([8.2, 12.4]), [-0.4, 3.], [PIER[0] - 0.25, PIER[0]]]),
    ];
    for s in yard::POSTS {
        let y = [foot(s, yard::POST_V) - 0.4, DECK_Y];
        all.push(post(w, [-s, yard::POST_V], 0.17, y));
    }
    for [s, v] in LEANING {
        let low = foot(s[0], v[1]);
        all.push(solid(w, [run(s), [low - 0.3, low + 2.5], v]));
    }
    for (p, turn, [a, z], [half, high], _) in LOADS {
        let stand = Stand::new(p.into(), turn, ground);
        let corners = [[a, -half], [z, -half], [z, half], [a, half]];
        let ring = corners.map(|[a, c]| stand.at(a, 0., c).xz().to_array());
        let feet = ring.map(|p| ground(p.into()));
        let low = feet.into_iter().fold(f32::MAX, f32::min);
        all.push((ring, [low - 0.3, stand.foot.y + high]));
    }
    // The masts, and the posts at the corner before the great loft.
    for ([x, z], top) in yard::MASTS.into_iter().zip(yard::MAST_TOP) {
        let p = Vec2::new(x, z);
        let mast = &Wall::new(Vec3::new(x, 0., z), Vec3::Z);
        all.push(post(mast, [0., 0.], 0.09, [ground(p) - 0.3, top]));
    }
    let loft = &LOFTS[0].wall();
    for at in yard::CORNER_POSTS {
        let foot = ground(loft.at(at[0], 0., at[1]).xz());
        let y = [foot - 0.3, floors.deck(TURN[1]) - 0.3];
        all.push(post(loft, at, 0.15, y));
    }
    all
}

/// The arches and the floor over them, the gallery, and the loft: all over people's heads.
pub(super) fn overhead(floors: Floors) -> Vec<Solid> {
    let [_, out] = yard::ways();
    let w = &Wall::new(yard::at(0., 0., 0.), out);
    let run = |[a, z]: Span| [-z, -a];
    let across = [0., yard::ACROSS];
    let lean = [GATE[0] - 0.4, GATE[1] + 0.4];
    let mut all = vec![
        solid(w, [run(GATE), [5., yard::STONE_TOP], across]),
        solid(w, [run(lean), [yard::STONE_TOP, yard::GATE_PLATE], across]),
        solid(
            w,
            [
                run([GATE[0] + 0.7, GATE[1] - 0.7]),
                [yard::GATE_PLATE, yard::GATE_RIDGE - 0.4],
                across,
            ],
        ),
        solid(w, [run(DECK), [DECK_Y - 0.55, DECK_Y], DECK_V]),
        solid(
            w,
            [
                run([DECK[0], 23.8]),
                [DECK_Y, DECK_Y + 1.02],
                [yard::POST_V - 0.08, yard::POST_V + 0.08],
            ],
        ),
    ];
    // The haunches of the arches, in steps up to the crown.
    for [middle, half, spring, rise] in yard::ARCHES {
        for (share, up) in [(1., 0.42), (0.82, 0.72), (0.6, 0.9)] {
            let y = [spring + rise * up, 5.];
            for side in [-1_f32, 1.] {
                let ends = [
                    middle + side * half * share,
                    middle + side * half * (share - 0.22),
                ];
                let v = [ends[0].min(ends[1]), ends[0].max(ends[1])];
                if y[0] > 2.6 {
                    all.push(solid(w, [run(GATE), y, v]));
                }
            }
        }
    }
    // The gallery that goes on, in pieces no higher than a step where it climbs, and its turn
    // round the corner.
    for [from, to] in split(TURN, 0.7) {
        let (low, high) = (floors.deck(from), floors.deck(to));
        all.push(solid(w, [run([from, to]), [low - 0.45, high], TURN_V]));
        let rail = [TURN_V[1] - 0.14, TURN_V[1] - 0.02];
        all.push(solid(w, [run([from, to]), [low, high + 1.03], rail]));
    }
    let floor = floors.deck(TURN[1]);
    let loft = &LOFTS[0].wall();
    let (u, d) = (yard::CORNER_U, yard::CORNER_D);
    all.push(solid(loft, [u, [floor - 0.45, floor], d]));
    let rail = [u[0], u[1] - yard::CORNER_WAY];
    let y = [floor, floor + 1.03];
    all.push(solid(loft, [rail, y, [d[1] - 0.14, d[1] - 0.02]]));
    for (i, loft) in LOFTS.iter().enumerate() {
        let up = if i < 2 {
            floors.fourth - floors.first
        } else {
            0.
        };
        let [low, _, eaves, ridge] = loft.y.map(|y| y + up);
        let (wall, half) = (&loft.wall(), loft.half);
        all.push(solid(
            wall,
            [[-half, half], [low - 0.2, eaves], [0., loft.reach]],
        ));
        for (share, part) in [(0.5, 0.6), (0.95, 0.2)] {
            let y = [eaves, eaves + (ridge - eaves) * share];
            let u = [-half * part, half * part];
            all.push(solid(wall, [u, y, [-4., loft.reach]]));
        }
    }
    all
}
