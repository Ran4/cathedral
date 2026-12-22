//! A bent wall of its own and the trial beside the Cut, first as stone and then
//! as something that the body of the player runs into and jumps at.
use super::flights;
use super::town::{self, Town};
use super::trial::{
    self, CORNER_Z, FOOT_Z, HEAD_Z, HOUSE_X, Heights, LANDING_Z, LANE_X, STAIR_X, STEPS, TREAD_M,
};
use super::*;
use crate::city::terrain_trial::original_barrier;
use crate::city::{CUT_FURNITURE, CutBank, CutProp, plan};
use crate::controller::terrain_trial::{Walker, quay};
use crate::controller::{DynamicBarrier, compare_and_time};
use cathedral_sim::street_surface::{
    Boundary, EdgeKind, EdgeRef, LinkId, Patch, Profile, StreetInput, StreetSurface, SupportId,
};
use cathedral_sim::terrain::{self, Profile as Model, Stair, Terrain};
use std::sync::OnceLock;

const LAND: SupportId = SupportId(3);
/// The tops of the walls. No body is ever to stand there.
const TOP: SupportId = SupportId(40);
/// Half the body, and its feet below its middle.
const BODY_M: f64 = 0.35;
const FEET_M: f32 = 0.902;
/// Upwards from the houses that the collision of the whole city has.
const BASE_M: f64 = 60.0;

/// Where the bent wall starts.
const BENT: [f64; 2] = [-230.0, -175.0];

/// Three parts with one turn each way, the first along an axis and the others
/// not, from a house that does not stand square to it.
fn bent() -> TerraceWall {
    let at = |[x, z]: Xz| [BENT[0] + x, BENT[1] + z];
    TerraceWall {
        line: [[0.3, 0.0], [9.0, 0.0], [13.0, 6.0], [21.0, 4.0]]
            .map(at)
            .to_vec(),
        ends: [End::House([at([0.5, -5.0]), at([-0.5, 5.0])]), End::Open],
        buttresses: vec![(0, 4.0), (1, 3.6)],
        open: Vec::new(),
    }
}

/// The same with a rail on its oblique middle part.
fn bent_open() -> TerraceWall {
    TerraceWall {
        buttresses: Vec::new(),
        open: vec![1],
        ..bent()
    }
}

/// The rail of an open part, and not the stone under it.
fn is_rail((_, [bottom, top]): &Solid) -> bool {
    top - bottom < 0.5
}

/// Is a place on the upper side of that wall?
fn above_bent(at: Vec2) -> bool {
    let [x, z] = (at.as_dvec2() - DVec2::from_array(BENT)).to_array();
    let middle = if x < 9.0 {
        0.0
    } else if x < 13.0 {
        1.5 * (x - 9.0)
    } else {
        6.0 - 0.25 * (x - 13.0)
    };
    z > middle
}

/// Uneven ground with a step of 2.5 m in the middle of that wall.
fn uneven(at: Vec2) -> f32 {
    let x = f64::from(at.x) - BENT[0];
    let y = BASE_M + 0.02 * x + 0.03 * x.sin();
    (if above_bent(at) { y + 2.5 } else { y }) as f32
}

/// Beside the Cut in profile A, with its bank a quarter of a metre high.
fn beside_the_cut(at: Vec2) -> f32 {
    static HILL: OnceLock<Terrain> = OnceLock::new();
    let hill = HILL.get_or_init(|| Terrain::new(Model::A).unwrap());
    let bank = if at.x < -218.5 { 0.25 } else { 0.0 };
    hill.sample(at.as_dvec2().to_array()).unwrap()[0] as f32 + bank
}

fn within(outline: &[[f32; 2]; 4], p: DVec2) -> bool {
    let corner = |i: usize| Vec2::from_array(outline[i % 4]).as_dvec2();
    (0..4).all(|i| {
        let edge = corner(i + 1) - corner(i);
        edge.perp_dot(p - corner(i)) > -1e-4 * edge.length()
    })
}

/// The flat sides of a mesh with their normals.
fn sides(mesh: &MeshData) -> impl Iterator<Item = ([Vec3; 4], Vec3)> {
    let corners = mesh.positions.chunks_exact(4);
    corners.zip(mesh.normals.chunks_exact(4)).map(|(p, n)| {
        let p = [0, 1, 2, 3].map(|i| Vec3::from_array(p[i]));
        (p, Vec3::from_array(n[0]))
    })
}

/// The upward side over a place in the plan, the lowest or the highest of them.
fn top_at(mesh: &MeshData, p: Vec2, pick: fn(f32, f32) -> f32) -> Option<f32> {
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    let mut found: Option<f32> = None;
    // A rail over a steep flight still lies flatter than this.
    for (q, _) in sides(mesh).filter(|(_, normal)| normal.y > 0.8) {
        for [a, b, c] in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            let (u, v, w) = (flat(b - a), flat(c - a), p - flat(a));
            let whole = u.perp_dot(v);
            let (s, t) = (w.perp_dot(v) / whole, u.perp_dot(w) / whole);
            if s >= -1e-4 && t >= -1e-4 && s + t <= 1.0001 {
                let y = a.y + (b.y - a.y) * s + (c.y - a.y) * t;
                found = Some(found.map_or(y, |old| pick(old, y)));
            }
        }
    }
    found
}

/// From where to where the stone goes at a place on a face that looks out
/// along `away`.
fn face_at(mesh: &MeshData, p: DVec2, away: DVec2) -> Option<[f32; 2]> {
    let away = away.as_vec2();
    sides(mesh).find_map(|(q, normal)| {
        let [a, b] = [q[0], q[1]].map(|v| Vec2::new(v.x, v.z));
        let along = b - a;
        let t = (p.as_vec2() - a).dot(along) / along.length_squared();
        let on = (a + along * t).distance(p.as_vec2()) < 0.003;
        let out = Vec2::new(normal.x, normal.z).dot(away) > 0.999;
        (on && out && (-0.002..=1.002).contains(&t)).then(|| {
            [
                q[0].y + (q[1].y - q[0].y) * t,
                q[3].y + (q[2].y - q[3].y) * t,
            ]
        })
    })
}

/// Every 5 cm along a wall and at its corners: is the parapet high enough, is the
/// solid as high as what is drawn, and does the stone go down into the ground on
/// both sides?
fn faults(wall: &TerraceWall, stone: &Stone, ground: Ground) -> Vec<String> {
    let mut list = Vec::new();
    let mut seen = 0;
    let legs = wall.legs();
    for (number, leg) in legs.iter().enumerate() {
        let length = leg.length();
        // The faces at a corner end within this.
        let count = ((length - 0.7) / 0.05) as usize;
        let mut shares: Vec<f64> = (0..=count)
            .map(|k| (0.35 + 0.05 * k as f64) / length)
            .collect();
        // A post hides the corner between stone and rail.
        let open = wall.open.contains(&number);
        let alike = |other: usize| wall.open.contains(&other) == open;
        if number > 0 && alike(number - 1) {
            shares.push(0.0);
        }
        if number + 1 < legs.len() && alike(number + 1) {
            shares.push(1.0);
        }
        for share in shares {
            let middle = leg.at(share, 0.0);
            let mut fault = |what: String| list.push(format!("{number} at {share:.3}: {what}"));
            let lowest = |p: DVec2, rail: bool| {
                let there = |s: &&Solid| is_rail(s) == rail && within(&s.0, p);
                let solids = stone.solids.iter().filter(there);
                let tops = solids.map(|(_, y)| y[1]);
                tops.fold(f32::MAX, f32::min)
            };
            let solid = lowest(middle, false);
            let highest = (0..=14).map(|i| {
                let out = HALF_M + 0.01 + 0.049 * f64::from(i);
                ground(leg.at(share, out).as_vec2())
            });
            let highest = highest.fold(f32::MIN, f32::max);
            let mut parapet = solid - highest;
            if open {
                let plinth = parapet;
                if !(PLINTH_M - 0.005..PLINTH_M + 0.2).contains(&plinth) {
                    fault(format!("low stone of {plinth:.3}"));
                }
                let p = leg.at(share, (RAIL[0] + RAIL[1]) * 0.5);
                if lowest(leg.at(share, HALF_M - BEHIND_M * 0.5), false) < f32::MAX {
                    fault("stone to stand on beside the rail".into());
                }
                let rail = lowest(p, true);
                parapet = rail - highest;
                let oak = top_at(&stone.oak, p.as_vec2(), f32::max).unwrap_or(f32::MIN);
                if !(-0.001..PLAY_M + 0.02).contains(&(rail - oak)) {
                    fault(format!("a solid {:.3} over the rail", rail - oak));
                }
            }
            if !(PARAPET_M - 0.005..PARAPET_M + 0.2).contains(&parapet) {
                fault(format!("a parapet of {parapet:.3}"));
            }
            // Nothing is drawn in the joints.
            let Some(coping) = top_at(&stone.copings, middle.as_vec2(), f32::min) else {
                continue;
            };
            seen += 1;
            if !(-0.001..PLAY_M + 0.02).contains(&(solid - coping)) {
                fault(format!("a solid {:.3} over the coping", solid - coping));
            }
            for side in [-1.0, 1.0] {
                let away = leg.way().perp() * side;
                let p = leg.at(share, side * HALF_M);
                let low = ground(leg.at(share, side * (HALF_M + 0.01)).as_vec2());
                match face_at(&stone.faces, p, away) {
                    Some([foot, head]) => {
                        if foot > low - 0.3 || head < coping - COPING_M - 0.02 {
                            fault(format!("stone {foot:.2}..{head:.2} over {low:.2}"));
                        }
                    }
                    None => fault(format!("no stone on side {side}")),
                }
            }
        }
    }
    assert!(seen > 100, "{seen}");
    list
}

/// The middle of every beam and from where to where it goes in height. Each has six
/// sides, and all of them look outwards.
fn beams(name: &str, oak: &MeshData) -> Vec<(Vec3, [f32; 2])> {
    let sides: Vec<([Vec3; 4], Vec3)> = sides(oak).collect();
    assert_eq!(sides.len() % 6, 0, "{name}");
    let beam = |beam: &[([Vec3; 4], Vec3)]| {
        let middle = |q: &[Vec3; 4]| (q[0] + q[1] + q[2] + q[3]) * 0.25;
        let heart = beam.iter().map(|(q, _)| middle(q)).sum::<Vec3>() / 6.0;
        for (q, normal) in beam {
            let out = (middle(q) - heart).dot(*normal);
            assert!(out > 0.02, "{name} {q:?} looks along {normal}");
        }
        let ys = beam.iter().flat_map(|(q, _)| q.map(|v| v.y));
        let y = ys.fold([f32::MAX, f32::MIN], |[low, high], y| {
            [low.min(y), high.max(y)]
        });
        (heart, y)
    };
    sides.chunks(6).map(beam).collect()
}

/// Both trial walls and the bent one, with the ground each stands on. The bent one
/// and the one along the Cut come once more with a rail.
fn all(check: &mut dyn FnMut(&str, &TerraceWall, Ground)) {
    check("bent", &bent(), &uneven);
    check("bent open", &bent_open(), &uneven);
    let heights = Heights::new(&beside_the_cut);
    let ground = |at: Vec2| heights.ground(at);
    for (name, wall) in ["lane", "cut"].into_iter().zip(trial::walls(Edge::Stone)) {
        check(name, &wall, &ground);
    }
    let [_, cut] = trial::walls(Edge::Rail);
    check("cut open", &cut, &ground);
}

#[test]
fn the_stone_follows_the_ground_on_both_sides() {
    all(&mut |name, wall, ground| {
        let stone = wall.raise(ground);
        let list = faults(wall, &stone, ground);
        eprintln!(
            "TERRACE_STONE {name} legs={} solids={} sides={} faults={}",
            wall.legs().len(),
            stone.solids.len(),
            sides(&stone.faces).count() + sides(&stone.copings).count(),
            list.len()
        );
        assert!(list.is_empty(), "{name} {list:#?}");
        // Made for other ground the same wall is too low, or hangs over it.
        let sunk = wall.raise(&|at| ground(at) - 0.3);
        let list = faults(wall, &sunk, ground);
        assert!(list.iter().any(|fault| fault.contains("parapet")), "{name}");
        let hung = wall.raise(&|at| ground(at) + 0.5);
        let list = faults(wall, &hung, ground);
        assert!(list.iter().any(|fault| fault.contains("stone")), "{name}");
    });
}

/// A side that looked inwards would not be drawn, and the wall would be open.
fn look(name: &str, mesh: &MeshData, solids: &[Solid]) {
    for (q, normal) in sides(mesh) {
        // Less than the thinnest stone, and more than a solid stands over a coping.
        let inner = (q[0] + q[1] + q[2] + q[3]) * 0.25 - normal * 0.12;
        let p = DVec2::new(f64::from(inner.x), f64::from(inner.z));
        let covered = solids.iter().any(|(outline, [bottom, top])| {
            within(outline, p) && bottom - 0.01 < inner.y && inner.y < top + 0.01
        });
        assert!(covered, "{name} {q:?} looks along {normal}");
    }
}

#[test]
fn every_side_looks_out_of_the_stone() {
    all(&mut |name, wall, ground| {
        let stone = wall.raise(ground);
        look(name, &stone.faces, &stone.solids);
        look(name, &stone.copings, &stone.solids);
        let light = |color: &[f32; 4]| color[..3] == FIELDSTONE;
        assert!(stone.faces.colors.iter().all(light), "{name}");
        // A rail, a post and two rods to a coping stone.
        let oak = beams(name, &stone.oak);
        assert_eq!(oak.is_empty(), wall.open.is_empty(), "{name}");
        assert_eq!(oak.len() % 4, 0, "{name}");
        for (number, (heart, [low, high])) in oak.into_iter().enumerate() {
            if number % 4 == 0 {
                continue;
            }
            // What stands under the rail goes into the stone and into the rail.
            let at = Vec2::new(heart.x, heart.z);
            let bed = top_at(&stone.copings, at, f32::min).unwrap();
            let rail = top_at(&stone.oak, at, f32::max).unwrap() - RAIL_THICK_M;
            assert!(low < bed && high > rail, "{name} {low}..{high} at {at}");
        }
        // Between stone and rail stands a post, higher than both.
        let legs = wall.legs();
        for &number in &wall.open {
            for (end, next) in [(0, number.checked_sub(1)), (1, Some(number + 1))] {
                if next.is_none_or(|i| i >= legs.len() || wall.open.contains(&i)) {
                    continue;
                }
                let leg = legs[number];
                let inward = if end == 0 { leg.way() } else { -leg.way() };
                let at = (leg.0[end].at + inward * 0.2).as_vec2();
                let [low, high] = [f32::min, f32::max]
                    .map(|pick: fn(f32, f32) -> f32| top_at(&stone.copings, at, pick).unwrap());
                assert!(high - low > PARAPET_M - PLINTH_M, "{name} no post at {at}");
            }
        }
    });
    let trial = trial::raise(&beside_the_cut, Edge::Stone);
    let stones = trial.walls.iter().flat_map(|stone| &stone.solids);
    let solids: Vec<Solid> = stones.chain(&trial.floors).copied().collect();
    for stone in &trial.walls {
        look("trial", &stone.faces, &solids);
        look("trial", &stone.copings, &solids);
    }
    look("stair", &trial.steps, &solids);
    look("street", &trial.paving, &solids);
    assert!(sides(&trial.paving).all(|(_, normal)| normal.y > 0.99));
}

/// The rail stands on the treads, is nowhere lower over them than a jump is high,
/// and stops a body where it is seen. It ends in a post at the foot and another
/// at the head.
#[test]
fn the_stair_has_a_rail_along_its_open_side() {
    let trial = trial::raise(&beside_the_cut, Edge::Stone);
    let heights = Heights::new(&beside_the_cut);
    let lane = &trial.walls[0];
    let oak = beams("stair", &lane.oak);
    // One is the rail, and there is none on the lowest tread.
    assert_eq!(oak.len(), STEPS);
    let over = |at: Vec2| top_at(&lane.oak, at, f32::max).unwrap();
    for (heart, [low, high]) in &oak[1..] {
        let at = Vec2::new(heart.x, heart.z);
        let [tread, rail] = [heights.ground(at), over(at) - RAIL_THICK_M];
        assert!(*low < tread && *high > rail, "{low}..{high} at {at}");
    }
    let mut range = [f32::MAX, f32::MIN];
    let rails: Vec<&Solid> = lane.solids.iter().filter(|solid| is_rail(solid)).collect();
    for i in 0..10 * STEPS {
        let z = FOOT_Z - TREAD_M * (0.1 * i as f64 + 0.05);
        let p = DVec2::new(STAIR_X + (RAIL[1] - RAIL[0]) * 0.5, z);
        let there = rails.iter().filter(|solid| within(&solid.0, p));
        let tops: Vec<f32> = there.map(|(_, y)| y[1]).collect();
        let &[top] = tops.as_slice() else {
            panic!("{tops:?} at {z}");
        };
        let (tread, rail) = (heights.ground(p.as_vec2()), over(p.as_vec2()));
        range = [range[0].min(rail - tread), range[1].max(rail - tread)];
        assert!(top - tread > 1.2, "{top} over {tread} at {z}");
        assert!((top - rail).abs() < 0.08, "{top} for {rail} at {z}");
    }
    eprintln!("TERRACE_STAIR_RAIL beams={} over={range:.3?}", oak.len());
    assert!(range[0] > 1.15 && range[1] < PARAPET_M, "{range:?}");
    for (z, stone, rail) in [
        (FOOT_Z + 0.05, lane, heights.rail(0.0)),
        (HEAD_Z - 0.05, &trial.walls[1], heights.rail(STEPS as f64)),
    ] {
        let at = DVec2::new(STAIR_X, z).as_vec2();
        let post = top_at(&stone.copings, at, f32::max).unwrap();
        assert!((0.05..0.2).contains(&(post - rail)), "{post} for {rail}");
    }
}

/// Three lines as the town has them: a long one, a bastion before it and one behind
/// it. The long one holds a terrace as far as the third, and beyond that it only
/// has a kerb. The bastion is nearly as high as the terrace.
fn lines() -> Vec<Vec<Xz>> {
    vec![
        vec![[-240.0, -170.0], [-214.0, -170.0]],
        vec![
            [-232.0, -170.0],
            [-232.0, -180.0],
            [-228.0, -180.0],
            [-228.0, -170.0],
        ],
        vec![[-224.5, -170.0], [-224.5, -160.0]],
    ]
}

/// What the terraces add to the street there.
fn terraces(at: Vec2) -> f32 {
    let terrace = at.y > -170.0 && at.x < -224.5;
    let bastion = (-180.0..-170.0).contains(&at.y) && (-232.0..-228.0).contains(&at.x);
    if terrace {
        4.0
    } else if bastion {
        3.3
    } else {
        0.0
    }
}

fn terraced(at: Vec2) -> f32 {
    plain(at) + terraces(at)
}

/// Along the whole of every line there is stone, drawn and solid and as high as the
/// fall there asks for. Returns what is wrong, and how much of it is kerb.
fn gaps(walls: &[TerraceWall], stone: &Stone, ground: Ground) -> (Vec<String>, f64) {
    let (mut list, mut seen, mut low) = (Vec::new(), 0, 0);
    for leg in walls.iter().flat_map(TerraceWall::legs) {
        let count = (leg.length() / 0.05) as usize;
        let plan = leg.outline([0.0, 1.0], [-HALF_M, HALF_M]);
        let plan = plan.map(|p| p.to_array());
        for i in 1..count {
            let share = i as f64 / count as f64;
            let highest = |side: f64| leg.beside(share, side, ground).into_iter();
            let [lower, upper] = [-1.0, 1.0].map(|side| highest(side).fold(f32::MIN, f32::max));
            let least = if upper - lower >= 1.0 {
                PARAPET_M
            } else {
                KERB_M
            };
            // Where a rail is, and all stone too. At a corner that is beyond the end.
            let p = leg.at(share, (RAIL[0] + RAIL[1]) * 0.5);
            if !within(&plan, p) {
                continue;
            }
            let there = stone.floors.iter().chain(&stone.solids);
            let tops = there.filter(|solid| within(&solid.0, p)).map(|(_, y)| y[1]);
            let top = tops.fold(f32::MIN, f32::max);
            let over = top - upper.max(lower);
            if over < least - 0.005 {
                list.push(format!("{over:.3} for {least} at {p:.2}"));
            }
            low += usize::from(over < 0.5);
            seen += 1;
            // The lip of a post hangs over the kerb beside it. Nothing is drawn in the
            // joints.
            let drawn = [&stone.copings, &stone.oak].map(|mesh| {
                [f32::min, f32::max]
                    .map(|pick: fn(f32, f32) -> f32| top_at(mesh, p.as_vec2(), pick))
            });
            let mut drawn = drawn.into_iter().flatten().flatten().peekable();
            let near = |y: f32| (-POST_TOP_M..PLAY_M + 0.02).contains(&(top - y));
            if drawn.peek().is_some() && !drawn.any(near) {
                list.push(format!("a solid up to {top:.3} is not drawn at {p:.2}"));
            }
        }
    }
    (list, low as f64 / seen as f64)
}

#[test]
fn the_town_has_stone_along_all_its_lines() {
    let mut walls = town::walls(&lines(), &[]);
    let stone = town::stone(&mut walls, &Town::new(&[], &terraced));
    let (list, low) = gaps(&walls, &stone, &terraced);
    let buttresses: Vec<usize> = walls.iter().map(|wall| wall.buttresses.len()).collect();
    eprintln!(
        "TERRACE_LINES solids={} kerbs={} low={low:.2} buttresses={buttresses:?} faults={}",
        stone.solids.len(),
        stone.floors.len(),
        list.len()
    );
    assert!(list.is_empty(), "{list:#?}");
    // Ten metres beyond the third line and three behind the bastion.
    assert!((0.2..0.26).contains(&low), "{low}");
    assert_eq!(buttresses, [1, 5, 2]);
    // Beside the kerb the bastion has stone, and only then a rail.
    let leg = walls[1].legs()[0];
    let [near, far] = [0.9, 5.0].map(|along| {
        let p = leg.at(along / leg.length(), (RAIL[0] + RAIL[1]) * 0.5);
        top_at(&stone.oak, p.as_vec2(), f32::max)
    });
    assert!(near.is_none() && far.is_some(), "{near:?} {far:?}");

    let solids: Vec<Solid> = stone.floors.iter().chain(&stone.solids).copied().collect();
    look("town", &stone.faces, &solids);
    look("town", &stone.copings, &solids);
    beams("town", &stone.oak);

    // For lower ground the same walls are not high enough.
    let sunk = |at: Vec2| terraced(at) - 0.3;
    let stone = town::stone(&mut walls, &Town::new(&[], &sunk));
    let (list, _) = gaps(&walls, &stone, &terraced);
    assert!(list.iter().any(|fault| fault.contains("for 1.3")));
    assert!(list.iter().any(|fault| fault.contains("for 0.08")));
}

/// The bare field of the terraced city.
fn field(at: Vec2) -> f32 {
    let city = Terrain::new(Model::City).unwrap();
    city.sample(at.as_dvec2().to_array()).unwrap()[0] as f32
}

/// All the walls of that city beside these stairs and the stone beside them, built for a
/// field so much lower.
fn city(lower: f32, stairs: &[Stair]) -> (Vec<TerraceWall>, Stone) {
    let houses = town::houses(&plan::load());
    let mut walls = town::walls(terrain::walls(), &houses);
    let ground = |at: Vec2| field(at) - lower;
    let town = Town::new(&houses, &ground).with(stairs, terrain::shoulders());
    let stone = town::stone(&mut walls, &town);
    (walls, stone)
}

/// All that stops or carries a body.
fn solid_parts(stone: &Stone) -> Vec<Solid> {
    let all = stone.floors.iter().chain(&stone.solids);
    all.copied().collect()
}

/// From the foot of a flight along a wall to the wall at the end of its landing there is
/// a rail or stone, drawn and solid, and as high over the treads as a parapet.
#[test]
fn a_stair_along_a_wall_has_a_rail_round_its_open_side() {
    let mut stone = Stone::default();
    assert_eq!(flights::rails(&mut stone, terrain::stairs(), &field), 4);
    let solids = solid_parts(&stone);
    look("flights", &stone.faces, &solids);
    look("flights", &stone.copings, &solids);
    let oak = beams("flights", &stone.oak);

    let faults = |solids: &[Solid]| {
        let mut list = Vec::new();
        for climb in flights::climbs(terrain::stairs()) {
            let middle = (RAIL[1] - RAIL[0]) * 0.5;
            let [rail, last] = [climb.edge - middle, climb.landing[1] - middle];
            let turns = [
                climb.at(0.0, rail),
                climb.at(last, rail),
                climb.at(last, climb.inner + HALF_M),
            ];
            for way in turns.windows(2) {
                for i in 0..=200 {
                    let p = way[0].lerp(way[1], f64::from(i) / 200.0);
                    let floor = climb.flight.tread(p.to_array()) as f32;
                    let there = solids.iter().filter(|solid| within(&solid.0, p));
                    let top = there.map(|(_, y)| y[1]).fold(f32::MIN, f32::max);
                    let seen = [&stone.oak, &stone.copings]
                        .into_iter()
                        .filter_map(|mesh| top_at(mesh, p.as_vec2(), f32::max))
                        .fold(f32::MIN, f32::max);
                    let over = top - floor;
                    // The stone post at the foot is as high as the rail behind it, and the
                    // caps of the posts reach out over the rails.
                    if !(PARAPET_M - 0.01..1.9).contains(&over) || (seen - top).abs() > 0.14 {
                        list.push(format!(
                            "{over:.3} over {floor:.2}, seen {seen:.2} at {p:.2}"
                        ));
                    }
                }
            }
        }
        list
    };
    let list = faults(&solids);
    eprintln!(
        "TERRACE_FLIGHTS beams={} solids={} faults={}",
        oak.len(),
        solids.len(),
        list.len()
    );
    assert!(list.is_empty(), "{list:#?}");
    let open: Vec<Solid> = solids.into_iter().filter(|solid| !is_rail(solid)).collect();
    assert!(faults(&open).len() > 800);
}

/// No stone of a wall stands on a stair, and that takes asking where the stairs are.
#[test]
fn the_walls_leave_the_stairs_free() {
    let met = |stone: &Stone| {
        let solids = solid_parts(stone);
        let mut list = Vec::new();
        for stair in terrain::stairs() {
            for i in 0..400 {
                let share = (f64::from(i / 10) + 0.5) / 40.0;
                let [left, right] = stair.reach(share);
                let part = (f64::from(i % 10) + 0.5) / 10.0;
                let p = stair.place(share * stair.length(), left + (right - left) * part);
                let over = stair.tread(p) as f32 + 0.25;
                let p = DVec2::from_array(p);
                if solids
                    .iter()
                    .any(|(plan, y)| y[1] > over && within(plan, p))
                {
                    list.push(p);
                }
            }
        }
        list
    };
    let list = met(&city(0.0, terrain::stairs()).1);
    assert!(list.is_empty(), "{list:.2?}");
    let list = met(&city(0.0, &[]).1);
    assert!(list.len() > 4, "{list:.2?}");
}

/// The rail before the cathedral, where one sees the river, goes on beside the lower steps
/// of the stair there. By the upper ones it is stone.
#[test]
fn a_rail_goes_on_where_the_steps_beside_it_are_low() {
    let (_, stone) = city(0.0, terrain::stairs());
    let oak = |x: f32, z: f32| {
        let there = stone.oak.positions.iter();
        let mut away = there.map(|p| Vec2::new(p[0], p[2]).distance(Vec2::new(x, z)));
        away.any(|away| away < 0.4)
    };
    assert!(oak(-72.9, -50.6) && oak(-72.7, -51.6) && oak(-72.3, -53.7));
    assert!(!oak(-72.3, -48.5));
}

/// How little there is over the field along the walls, where the fall is a metre or more
/// and where it is less. A place inside another wall counts for that one only.
fn least(walls: &[TerraceWall], stone: &Stone) -> [f32; 2] {
    let whole = |leg: &Leg| leg.outline([0.0, 1.0], [-HALF_M, HALF_M]);
    let mut legs: Vec<(usize, Leg)> = Vec::new();
    for (number, wall) in walls.iter().enumerate() {
        legs.extend(wall.legs().into_iter().map(|leg| (number, leg)));
    }
    let mut least = [f32::MAX; 2];
    for (number, leg) in &legs {
        let [lo, hi] = bounds(whole(leg));
        let near = |plan: &[Vec2; 4]| {
            let [from, to] = bounds(*plan);
            from.cmple(hi).all() && to.cmpge(lo).all()
        };
        let others: Vec<[[f32; 2]; 4]> = legs
            .iter()
            .filter(|(other, _)| other != number)
            .map(|(_, leg)| whole(leg))
            .filter(near)
            .map(|plan| plan.map(|p| p.to_array()))
            .collect();
        let there: Vec<&Solid> = stone
            .floors
            .iter()
            .chain(&stone.solids)
            .filter(|solid| near(&solid.0.map(Vec2::from_array)))
            .collect();
        let own = whole(leg).map(|p| p.to_array());
        let count = (leg.length() / 0.05) as usize;
        for i in 1..count {
            let share = i as f64 / count as f64;
            let p = leg.at(share, (RAIL[0] + RAIL[1]) * 0.5);
            if !within(&own, p) || others.iter().any(|plan| within(plan, p)) {
                continue;
            }
            let [lower, upper] = [-1.0, 1.0].map(|side| {
                let beside = leg.beside(share, side, &field);
                beside.into_iter().fold(f32::MIN, f32::max)
            });
            let tops = there.iter().filter(|solid| within(&solid.0, p));
            let top = tops.map(|solid| solid.1[1]).fold(f32::MIN, f32::max);
            let low = &mut least[usize::from(upper - lower < 1.0)];
            *low = low.min(top - upper.max(lower));
        }
    }
    least
}

/// The highest jump on a street that is nearly level comes 1.28 m up.
#[test]
fn no_wall_of_the_city_is_too_low() {
    let (walls, stone) = city(0.0, terrain::stairs());
    let [parapet, kerb] = least(&walls, &stone);
    eprintln!(
        "TERRACE_CITY walls={} buttresses={} kerbs={} solids={} least={parapet:.3}/{kerb:.3}",
        walls.len(),
        walls
            .iter()
            .map(|wall| wall.buttresses.len())
            .sum::<usize>(),
        stone.floors.len(),
        stone.solids.len(),
    );
    assert!(parapet > 1.28 && kerb > 0.0, "{parapet} {kerb}");
    // Those for lower ground are.
    let (walls, stone) = city(0.3, terrain::stairs());
    let [parapet, kerb] = least(&walls, &stone);
    assert!(parapet < 1.28 && kerb < 0.0, "{parapet} {kerb}");
}

/// The solids of today's city and those of all the walls, searched through the grid and
/// one by one.
fn the_grid_finds_the_walls(bodies: usize) {
    let mut world = crate::city::built_collision_world();
    let (_, stone) = city(0.0, terrain::stairs());
    for solid in stone.floors.iter().chain(&stone.solids) {
        stop(&mut world, solid);
    }
    compare_and_time("walls", &world, bodies);
}

#[test]
fn a_body_among_all_the_walls_meets_the_same_solids() {
    the_grid_finds_the_walls(500);
}

/// From a street 0.9 m down a jump would reach the low stone.
#[test]
#[should_panic(expected = "gets up on the open part")]
fn a_rail_needs_a_street_well_below_it() {
    let step = |at: Vec2| if above_bent(at) { 0.9_f32 } else { 0.0 };
    bent_open().raise(&|at| plain(at) + step(at));
}

#[test]
fn the_trial_has_its_measures_and_keeps_clear_of_what_is_there() {
    let plan = plan::load();
    let [[_, slit_from], [_, slit_to]] = trial::SLIT;
    for (id, z, slit) in [
        ("omb_f0018", CORNER_Z, slit_from),
        ("omb_f0017", trial::END_Z, slit_to),
    ] {
        let house = plan.buildings.iter().find(|b| b.id == id).unwrap();
        let front = |k: usize, pick: fn(f32, f32) -> f32| {
            let all = house.polygon.iter().map(|p| p[k]);
            f64::from(all.reduce(pick).unwrap())
        };
        assert!((front(0, f32::max) - HOUSE_X).abs() < 0.001, "{id}");
        let along = front(1, f32::min) + HALF_M..front(1, f32::max) - HALF_M;
        assert!(along.contains(&z), "the wall at {z} misses {id} {along:?}");
        // What closes the slit between the two goes into both.
        let whole = front(1, f32::min)..front(1, f32::max);
        assert!(whole.contains(&slit), "{slit} misses {id} {whole:?}");
    }
    // The hatch in the lane can still be opened.
    let hatch = |(prop, bank, z): (CutProp, CutBank, f32)| {
        (prop == CutProp::CellarHatch && bank == CutBank::West && z == -155.4).then_some(z)
    };
    let hatch = CUT_FURNITURE.into_iter().find_map(hatch).unwrap();
    assert!(f64::from(hatch) + 1.0 < CORNER_Z - HALF_M - 0.2);

    let heights = Heights::new(&beside_the_cut);
    let riser = heights.tread(1) - heights.tread(0);
    assert!((0.14..0.15).contains(&riser), "{riser}");
    assert!((heights.tread(STEPS) - heights.upper(HEAD_Z)).abs() < 1e-4);
    let mut range = [f32::MAX, f32::MIN];
    for i in 0..=100 {
        let z = FOOT_Z + (CORNER_Z - HALF_M - 0.05 - FOOT_Z) * f64::from(i) / 100.0;
        let lane = beside_the_cut(DVec2::new(LANE_X - 0.3, z).as_vec2());
        let rise = heights.upper(z) - lane;
        range = [range[0].min(rise), range[1].max(rise)];
    }
    let slope = (heights.upper(CORNER_Z) - heights.upper(HEAD_Z)) / (CORNER_Z - HEAD_Z) as f32;
    eprintln!("TERRACE_TRIAL riser={riser:.4} wall={range:.3?} slope={slope:.4}");
    assert!(range[0] > 2.5 && range[1] < 2.9, "{range:?}");
    assert!(slope.abs() < 0.04, "{slope}");
    // No buttress is a step on the way over the wall.
    for wall in trial::walls(Edge::Rail) {
        let stone = wall.raise(&|at| heights.ground(at));
        let first = stone.solids.len() - wall.buttresses.len();
        for (outline, [_, top]) in &stone.solids[first..] {
            let below = beside_the_cut(Vec2::from_array(outline[0]));
            assert!(top - below > PARAPET_M, "{top} over {below}");
            let coping = heights.upper(f64::from(outline[0][1])) + PARAPET_M;
            assert!(coping - top > PARAPET_M, "{top} under {coping}");
        }
    }
}

/// The steepest that a terrace may be, 5 %, and nothing else in the world but
/// what a test puts on it.
const FALL: [f64; 2] = [0.0375, 0.0325];

fn slope([x, z]: Xz) -> f64 {
    BASE_M + FALL[0] * (x + 220.0) + FALL[1] * (z + 170.0)
}

fn plain(at: Vec2) -> f32 {
    slope(at.as_dvec2().to_array()) as f32
}

fn street() -> &'static StreetSurface {
    static STREET: OnceLock<StreetSurface> = OnceLock::new();
    STREET.get_or_init(|| {
        let [x0, x1, z0, z1] = [-260.0, -190.0, -215.0, -120.0];
        let ring = [[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]];
        let input = StreetInput {
            patches: &[Patch {
                id: 1,
                support: LAND,
                outer: &[EdgeRef::forward(1)],
                holes: &[],
                profile: Profile::Ground,
                spacing_m: 2.0,
            }],
            edges: &[Boundary {
                id: 1,
                xz: &ring,
                kind: EdgeKind::Limit,
            }],
            ..Default::default()
        };
        let ground = |at: Xz| Some([slope(at), FALL[0], FALL[1]]);
        StreetSurface::build(&input, ground).unwrap()
    })
}

struct Scene {
    ground: quay::Ground,
    walls: Vec<TerraceWall>,
    /// The sides that a body can stand on, 1 for the upper.
    sides: &'static [f64],
    /// The plan of every straight part. A body is never over any of them.
    closed: Vec<[Vec2; 4]>,
    /// The River Gate of the city that every body brings with it.
    gate: (DynamicBarrier, Transform),
}

impl Scene {
    /// The highest floor under any part of a body, and nothing where it only has the
    /// street under it.
    fn floor(&self, at: DVec2) -> Option<f32> {
        let floors = self.ground.bodies.iter();
        let under = floors.filter(|body| {
            let corners = [0, 1, 2, 3].map(|i| Vec2::from_array(body.outline[i]));
            let [lo, hi] = bounds(corners).map(|p| p.as_dvec2());
            let over = (at + BODY_M).cmpgt(lo).all() && (at - BODY_M).cmplt(hi).all();
            body.lid == Some(LAND) && over
        });
        under.map(|body| body.y[1]).reduce(f32::max)
    }
}

/// What becomes of each solid of a wall.
type Change<'a> = &'a dyn Fn(Solid) -> Vec<Solid>;
const AS_BUILT: Change = &|solid| vec![solid];

/// The bent wall with one street on both sides of it, the same with the upper
/// one out of reach, some walls of the town over a street, or the trial. The upper street of the trial is nearly level
/// here too. With a rail the bent wall can only stand over a lower street, which
/// is out of reach.
fn scene(which: &str, change: Change) -> Scene {
    let built = |stone: Stone| stone.solids.into_iter().map(|solid| (solid, false));
    let (walls, solids): (_, Vec<(Solid, bool)>) = match which {
        "bent" => {
            let mut wall = bent();
            wall.buttresses.clear();
            let solids = built(wall.raise(&plain)).collect();
            (vec![wall], solids)
        }
        "bent from below" => {
            let step = |at: Vec2| if above_bent(at) { 2.5_f32 } else { 0.0 };
            let stone = bent().raise(&|at| plain(at) + step(at));
            (vec![bent()], built(stone).collect())
        }
        "bent open" => {
            let step = |at: Vec2| if above_bent(at) { 0.0_f32 } else { 2.5 };
            let stone = bent_open().raise(&|at| plain(at) - step(at));
            (vec![bent_open()], built(stone).collect())
        }
        "trial" | "trial open" => {
            let edge = if which == "trial" {
                Edge::Stone
            } else {
                Edge::Rail
            };
            let trial = trial::raise(&plain, edge);
            (trial::walls(edge).to_vec(), trial.solids().collect())
        }
        "town" => {
            let mut walls = town::walls(&lines(), &[]);
            let stone = town::stone(&mut walls, &Town::new(&[], &terraced));
            let floors = stone.floors.iter().map(|&solid| (solid, true));
            let solids = floors.collect::<Vec<_>>().into_iter().chain(built(stone));
            let solids = solids.collect();
            // The long one is there on both sides of the bastion.
            let part = |from: f64, to: f64, end: End| TerraceWall {
                line: vec![[from, -170.0], [to, -170.0]],
                ends: [end, End::Open],
                buttresses: Vec::new(),
                open: Vec::new(),
            };
            let mut long = part(-240.0, -232.5, End::Post);
            long.buttresses = walls[0].buttresses.clone();
            let short = part(-227.5, -224.5, End::Open);
            walls[0] = long;
            walls.insert(1, short);
            (walls, solids)
        }
        _ => panic!("no scene {which}"),
    };
    let sides: &[f64] = match which {
        "bent from below" | "town" => &[-1.0],
        "bent open" => &[1.0],
        _ => &[1.0, -1.0],
    };
    let mut bodies: Vec<(Solid, Option<SupportId>)> = Vec::new();
    for (solid, floor) in solids {
        if floor {
            bodies.push((solid, Some(LAND)));
        } else {
            bodies.extend(change(solid).into_iter().map(|s| (s, Some(TOP))));
        }
    }
    if which.starts_with("trial") {
        let fronts = trial::corners([[-235.0, -173.5], [HOUSE_X, -139.1]]);
        bodies.push(((fronts.map(|p| p.to_array()), [50.0, 85.0]), None));
    }
    let bodies = (2000..).zip(bodies).map(|(id, (solid, lid))| quay::Body {
        id,
        outline: solid.0.to_vec(),
        square: as_box(&solid).is_some(),
        y: solid.1,
        lid,
    });
    let legs = walls.iter().flat_map(TerraceWall::legs);
    Scene {
        ground: quay::Ground {
            street: street(),
            // Only a body that must stay on the ground is held to these.
            keys: quay::Keys {
                wood: TOP,
                land: LAND,
                ashore: LinkId(1),
                aboard: LinkId(2),
            },
            open: Vec::new(),
            bodies: bodies.collect(),
            gate: 1_000,
            old_boxes: Vec::new(),
            old_prisms: Vec::new(),
        },
        closed: legs
            .map(|leg| leg.outline([0.0, 1.0], [-HALF_M, HALF_M]))
            .collect(),
        gate: original_barrier(false),
        sides,
        walls,
    }
}

/// How far the square of a body is from an outline, below zero inside it.
fn apart(at: DVec2, outline: &[Vec2; 4]) -> f64 {
    let corners = outline.map(|p| p.as_dvec2());
    let across = [0, 1, 2, 3].map(|i| {
        let edge = corners[(i + 1) % 4] - corners[i];
        DVec2::new(edge.y, -edge.x).normalize()
    });
    let axes = [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y];
    let gaps = across.into_iter().chain(axes).map(|n| {
        let far = corners.iter().map(|c| c.dot(n)).fold(f64::MIN, f64::max);
        at.dot(n) - far - BODY_M * (n.x.abs() + n.y.abs())
    });
    gaps.fold(f64::MIN, f64::max)
}

/// Where a body went wrong, and how.
struct Fault {
    at: DVec2,
    inside: bool,
    what: String,
}

impl std::fmt::Debug for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} at {:.2}", self.what, self.at)
    }
}

struct Climber<'a> {
    scene: &'a Scene,
    body: Walker,
    at: DVec2,
    y: f32,
    stands: bool,
    /// Has it come down on a wall, a post or a rail?
    topped: bool,
    /// The closest it has been to any wall.
    nearest: f64,
}

impl<'a> Climber<'a> {
    fn new(scene: &'a Scene, at: DVec2) -> Self {
        let body = Walker::free(&scene.ground, LAND, at.as_vec2(), scene.gate);
        let y = body.position().y;
        Self {
            scene,
            body,
            at,
            y,
            stands: true,
            topped: false,
            nearest: f64::MAX,
        }
    }

    fn fault(&self, inside: bool, what: String) -> Fault {
        Fault {
            at: self.at,
            inside,
            what,
        }
    }

    /// One step that way. Yaw 0 faces -Z, and turns left.
    fn step(&mut self, wish: DVec2, jump: bool) -> Result<(), Fault> {
        let yaw = (-wish.x).atan2(-wish.y) as f32;
        let now = self.body.roam(1, yaw, jump);
        self.at = DVec2::new(f64::from(now.at.x), f64::from(now.at.z));
        self.y = now.at.y;
        self.stands = now.on.is_some();
        self.topped |= now.on.is_some_and(|(support, _)| support == TOP);
        let gaps = self.scene.closed.iter().map(|o| apart(self.at, o));
        let gap = gaps.fold(f64::MAX, f64::min);
        self.nearest = self.nearest.min(gap);
        if gap < -0.001 {
            let feet = self.y - FEET_M;
            return Err(self.fault(true, format!("{gap:.3} in, feet {feet:.2}")));
        }
        Ok(())
    }

    fn go(&mut self, goal: DVec2) -> Result<(), Fault> {
        for _ in 0..1200 {
            self.step(goal - self.at, false)?;
            if self.at.distance(goal) < 0.12 {
                return Ok(());
            }
        }
        Err(self.fault(false, format!("stuck on the way to {goal:.2}")))
    }
}

/// One side of a straight part, from one place to another along it.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    wall: usize,
    leg: usize,
    /// 1 for the upper side and -1 for the lower.
    side: f64,
    span: [f64; 2],
}

/// Everything that a body can run along between corners, posts and buttresses.
fn stretches(scene: &Scene) -> Vec<Stretch> {
    let mut list = Vec::new();
    for (number, wall) in scene.walls.iter().enumerate() {
        let legs = wall.legs();
        for (i, leg) in legs.iter().enumerate() {
            for &side in scene.sides {
                // The room that a body needs to the end of a leg. Outside a
                // corner it would slip round it.
                let end = |end: End| match end {
                    End::House(_) => INTO_M + 0.6,
                    End::Post | End::On(_) | End::Open => 0.4,
                };
                let turn = |a: &Leg, b: &Leg| {
                    let inner = a.way().perp_dot(b.way()) * side > 0.0;
                    if inner { 1.15 } else { 0.4 }
                };
                let from = match i {
                    0 => end(wall.ends[0]),
                    _ => turn(&legs[i - 1], leg),
                };
                let to = match legs.get(i + 1) {
                    None => end(wall.ends[1]),
                    Some(next) => turn(leg, next),
                };
                let mut cuts = vec![from];
                for &(at, along) in &wall.buttresses {
                    if at == i && side < 0.0 {
                        cuts.extend([along - 0.95, along + 0.95]);
                    }
                }
                cuts.push(leg.length() - to);
                list.extend(cuts.chunks_exact(2).map(|span| Stretch {
                    wall: number,
                    leg: i,
                    side,
                    span: [span[0], span[1]],
                }));
            }
        }
    }
    list
}

struct Run<'a> {
    climber: Climber<'a>,
    foot: DVec2,
    way: DVec2,
    into: DVec2,
}

impl<'a> Run<'a> {
    /// Stands 0.3 m from the face, at the first place of a stretch.
    fn new(scene: &'a Scene, stretch: Stretch) -> Self {
        let leg = scene.walls[stretch.wall].legs()[stretch.leg];
        let [from, to] = stretch.span;
        let into = -leg.way().perp() * stretch.side;
        let reach = BODY_M * (into.x.abs() + into.y.abs());
        let foot = leg.0[0].at;
        let start = foot + leg.way() * from - into * (HALF_M + reach + 0.3);
        Self {
            climber: Climber::new(scene, start),
            foot,
            way: leg.way() * (to - from).signum(),
            into,
        }
    }

    fn along(&self, stretch: Stretch) -> f64 {
        let along = (self.climber.at - self.foot).dot(self.way);
        along - stretch.span[0] * (stretch.span[1] - stretch.span[0]).signum()
    }
}

/// Along a face, leaning into it all the way.
fn slide(scene: &Scene, stretch: Stretch) -> Result<(), Fault> {
    let mut run = Run::new(scene, stretch);
    let far = (stretch.span[1] - stretch.span[0]).abs();
    let wish = run.way + run.into;
    for _ in 0..240 + (far * 120.0) as usize {
        run.climber.step(wish, false)?;
        if run.along(stretch) > far {
            let nearest = run.climber.nearest;
            return if nearest < 0.02 {
                Ok(())
            } else {
                Err(run
                    .climber
                    .fault(false, format!("never closer than {nearest:.3}")))
            };
        }
    }
    Err(run.climber.fault(false, "held".into()))
}

/// Straight at a face with a jump, again and again along it. The places are
/// closer to each other than the body is wide. None is at the edge of a step, for a
/// body that stops there goes over it and back. Returns how many there were.
fn leap(scene: &Scene, stretch: Stretch) -> Result<usize, Fault> {
    let mut run = Run::new(scene, stretch);
    let far = (stretch.span[1] - stretch.span[0]).abs();
    let count = (far / 0.5) as usize + 1;
    let (first, way) = (run.climber.at + run.into * 0.3, run.way);
    let floor = |along: f64| scene.floor(first + way * along);
    let (mut highest, mut last) = (0.0_f32, 0.0);
    for i in 0..count {
        let mut place = 0.5 * i as f64;
        while floor(place - 0.1) != floor(place + 0.05) {
            place += 0.01;
        }
        let mut patience = 480;
        while run.along(stretch) < place {
            run.climber.step(run.way + run.into, false)?;
            patience -= 1;
            if patience == 0 {
                return Err(run.climber.fault(false, "held".into()));
            }
        }
        // It rolls on a little and has to come back. Unless it stands still there,
        // the jump takes it on along the wall.
        let mut patience = 480;
        loop {
            let was = run.along(stretch);
            let back = (4.0 * (place - was)).clamp(-1.0, 1.0);
            run.climber.step(run.into + run.way * back, false)?;
            let now = run.along(stretch);
            let still = run.climber.stands && (now - was).abs() < 0.0005;
            if still && (now - place).abs() < 0.02 {
                break;
            }
            patience -= 1;
            if patience == 0 {
                let off = now - place;
                return Err(run.climber.fault(false, format!("{off:.2} off its place")));
            }
        }
        let gap = run.along(stretch) - last;
        if gap >= 2.0 * BODY_M {
            return Err(run.climber.fault(false, format!("{gap:.2} without a jump")));
        }
        last += gap;
        let from = run.climber.y;
        run.climber.step(run.into, true)?;
        for _ in 0..90 {
            run.climber.step(run.into, false)?;
            highest = highest.max(run.climber.y - from);
        }
        if !run.climber.stands {
            return Err(run.climber.fault(false, "still in the air".into()));
        }
    }
    if highest < 1.0 {
        return Err(run
            .climber
            .fault(false, format!("jumped only {highest:.2}")));
    }
    Ok(count)
}

#[test]
fn a_body_neither_passes_nor_climbs_any_part_of_a_wall() {
    let mut list = Vec::new();
    for which in [
        "bent",
        "bent from below",
        "bent open",
        "town",
        "trial",
        "trial open",
    ] {
        let scene = scene(which, AS_BUILT);
        let (mut metres, mut leaps) = (0.0, 0);
        for stretch in stretches(&scene) {
            let [from, to] = stretch.span;
            let back = Stretch {
                span: [to, from],
                ..stretch
            };
            metres += to - from;
            let mut note = |what: &str, fault: Fault| {
                list.push(format!("{which} {what} {stretch:?}: {fault:?}"));
            };
            for (what, stretch) in [("slide", stretch), ("slide back", back)] {
                if let Err(fault) = slide(&scene, stretch) {
                    note(what, fault);
                }
            }
            match leap(&scene, stretch) {
                Ok(count) => leaps += count,
                Err(fault) => note("leap", fault),
            }
        }
        let solids = scene.ground.bodies.len();
        eprintln!("TERRACE_BODY {which} solids={solids} metres={metres:.1} leaps={leaps}");
        assert!(leaps as f64 > metres, "{leaps} leaps on {metres:.1} m");
    }
    assert!(
        list.is_empty(),
        "{} faults\n{}",
        list.len(),
        list.join("\n")
    );
}

/// Straight into every corner, at the ends of the walls and beside a buttress.
#[test]
fn no_corner_and_no_end_lets_a_body_in() {
    let mut list = Vec::new();
    for which in ["trial", "trial open"] {
        let scene = scene(which, AS_BUILT);
        for (name, from, to) in [
            ("the corner in the lane", [-221.8, -155.9], [-220.3, -154.2]),
            ("the house in the lane", [-223.6, -155.9], [-225.2, -154.2]),
            ("the corner from above", [-218.4, -152.4], [-219.9, -153.8]),
            ("beside a buttress", [-222.0, -160.6], [-220.3, -159.0]),
            ("the head of the stair", [-219.2, -182.4], [-220.0, -180.4]),
            ("the landing", [-221.2, -182.0], [-222.8, -183.5]),
            ("its post", [-223.4, -178.4], [-223.1, -180.4]),
            ("the street at the Cut", [-216.4, -152.7], [-214.8, -151.3]),
            ("the landing at the Cut", [-216.4, -182.3], [-214.8, -183.5]),
            ("the corner at the Cut", [-212.6, -185.4], [-214.2, -184.1]),
        ] {
            let [from, to] = [from, to].map(DVec2::from_array);
            let mut climber = Climber::new(&scene, from);
            let mut press = || -> Result<[f64; 2], Fault> {
                let mut left = f64::MAX;
                for tick in 0..400 {
                    climber.step(to - from, tick % 130 == 60)?;
                    left = left.min(climber.at.distance(to));
                }
                Ok([climber.nearest, left])
            };
            match press() {
                // A post stands 6 cm out of its wall.
                Ok([nearest, left]) if nearest < 0.08 && left < 1.0 => {}
                Ok([nearest, left]) => list.push(format!(
                    "{which}, {name}: {nearest:.3} from a wall, {left:.3} from the place"
                )),
                Err(fault) => list.push(format!("{which}, {name}: {fault:?}")),
            }
        }
    }
    assert!(list.is_empty(), "{list:#?}");
}

/// A run down the stair makes a jump far higher over the treads than one from
/// level ground. Out of it the body turns to the wall or over the rail on the other
/// side. A few come down on the rail or its post, as they would on any rail that is
/// seen, and from there a body can go up along it.
#[test]
fn no_jump_down_the_stair_ends_on_a_wall() {
    let scene = scene("trial", AS_BUILT);
    let mut list = Vec::new();
    let heights = Heights::new(&plain);
    let (mut highest, mut on_rail) = (0.0_f32, 0);
    for x in [-222.4, -221.5, -220.7] {
        for turn in [1.0, -1.0] {
            for i in 0..10 {
                let edge = HEAD_Z - 0.6 + 0.4 * f64::from(i);
                let mut climber = Climber::new(&scene, DVec2::new(x, HEAD_Z - 2.2));
                let mut jump = || -> Result<(), Fault> {
                    let mut patience = 480;
                    while climber.at.y < edge {
                        climber.step(DVec2::Y, false)?;
                        patience -= 1;
                        if patience == 0 {
                            return Err(climber.fault(false, "held".into()));
                        }
                    }
                    climber.step(DVec2::Y, true)?;
                    for tick in 0..150 {
                        let aside = if tick < 20 { 0.0 } else { turn };
                        climber.step(DVec2::new(aside, 1.0), false)?;
                        let tread = heights.ground(climber.at.as_vec2());
                        // Beyond the rail it is far above the lane anyway.
                        if turn > 0.0 {
                            highest = highest.max(climber.y - FEET_M - tread);
                        }
                    }
                    Ok(())
                };
                if let Err(fault) = jump() {
                    list.push(format!("{x} {turn} {edge:.2}: {fault:?}"));
                }
                assert!(!climber.topped || turn < 0.0, "{x} {edge:.2}");
                on_rail += usize::from(climber.topped);
            }
        }
    }
    eprintln!(
        "TERRACE_STAIR jumps=60 highest={highest:.2} on_rail={on_rail} faults={}",
        list.len()
    );
    assert!(highest > 2.0, "{highest}");
    assert!(list.is_empty(), "{list:#?}");
}

/// Down and up the stair leaning on the rail, and straight at it with a jump from
/// every half tread between the two posts. Without the rail every one of them ends
/// in the lane, and with one 15 cm lower all the jumps do.
#[test]
fn the_rail_of_the_stair_holds_a_body() {
    let limit = STAIR_X + (RAIL[1] - RAIL[0]) + BODY_M - 0.005;
    let places = 2..2 * STEPS - 3;
    let past = |change: Change| {
        let scene = scene("trial", change);
        let mut past = [0, 0];
        for [from, to] in [[HEAD_Z - 1.0, FOOT_Z + 0.3], [FOOT_Z + 0.1, HEAD_Z - 1.0]] {
            for along in [0.3, 1.0, 3.0] {
                let mut climber = Climber::new(&scene, DVec2::new(-222.3, from));
                let wish = DVec2::new(-1.0, along * (to - from).signum());
                let mut ticks = 0;
                while (climber.at.y - to) * (to - from) < 0.0 {
                    climber.step(wish, false).unwrap();
                    if climber.at.x < limit {
                        past[0] += 1;
                        break;
                    }
                    ticks += 1;
                    assert!(ticks < 1000, "held at {:.2}", climber.at);
                }
            }
        }
        for i in places.clone() {
            let z = FOOT_Z - TREAD_M * (0.5 * i as f64 + 0.5);
            let mut climber = Climber::new(&scene, DVec2::new(-222.3, z));
            let mut left = false;
            for tick in 0..150 {
                let back = if tick < 60 { z - climber.at.y } else { 0.0 };
                climber
                    .step(DVec2::new(-1.0, 4.0 * back), tick == 60)
                    .unwrap();
                left |= climber.at.x < limit;
            }
            assert!(left || !climber.topped, "on the rail at {z:.2}");
            past[1] += usize::from(left);
        }
        past
    };
    let open: Change = &|solid| if is_rail(&solid) { vec![] } else { vec![solid] };
    let sunk: Change = &|(outline, y)| {
        let by = if is_rail(&(outline, y)) { 0.15 } else { 0.0 };
        vec![(outline, y.map(|y| y - by))]
    };
    let (kept, without, lower) = (past(AS_BUILT), past(open), past(sunk));
    eprintln!("TERRACE_STAIR_BODY past={kept:?} without={without:?} lower={lower:?}");
    assert_eq!(kept, [0, 0]);
    assert_eq!(without, [6, places.len()]);
    assert_eq!(lower, [0, places.len()]);
}

/// Down a street that falls 5 % a jump comes higher over the ground than from a
/// stand. That is what the parapet is measured for, so with solids 15 cm lower
/// the same jumps have to get in over the wall. With a rail along the middle of
/// the wall they end on the stone in front of it, and the next jump from there
/// would go over. The body cannot run here, only walk.
#[test]
fn no_jump_along_a_falling_street_gets_over() {
    let count = |which: &str, change: Change| {
        let scene = scene(which, change);
        let leg = scene.walls[0].legs()[1];
        let way = -leg.way();
        let into = -leg.way().perp();
        let out = HALF_M + BODY_M * (into.x.abs() + into.y.abs()) + 0.1;
        let start = leg.0[1].at - way * 3.0 - into * out;
        let (mut over, mut highest) = (0, 0.0_f32);
        for after in (0..60).step_by(4) {
            for from in [3.2, 4.1, 5.0] {
                let mut climber = Climber::new(&scene, start);
                let mut jump = || -> Result<(), Fault> {
                    for _ in 0..240 {
                        if (climber.at - start).dot(way) > from {
                            break;
                        }
                        climber.step(way, false)?;
                    }
                    climber.step(way, true)?;
                    for tick in 0..100 {
                        let wish = if tick < after { way } else { way + into };
                        climber.step(wish, false)?;
                        let feet = climber.y - FEET_M;
                        highest = highest.max(feet - plain(climber.at.as_vec2()));
                    }
                    Ok(())
                };
                if let Err(fault) = jump() {
                    assert!(fault.inside, "{after} {from} {fault:?}");
                    over += 1;
                }
            }
        }
        (over, highest)
    };
    let off = bent().legs()[1].way().perp() * (RAIL[0] + RAIL[1]) * 0.5;
    let off = off.as_vec2();
    let aside = |solid: Solid| {
        let (outline, y) = solid;
        if is_rail(&solid) {
            let moved = outline.map(|p| (Vec2::from_array(p) - off).to_array());
            vec![(moved, y)]
        } else {
            vec![solid]
        }
    };
    let aside: Change = &aside;
    let lower: Change = &|(outline, [bottom, top])| vec![(outline, [bottom, top - 0.15])];
    for (which, worse) in [("bent", lower), ("bent open", aside)] {
        let (over, highest) = count(which, AS_BUILT);
        let (over_worse, _) = count(which, worse);
        eprintln!("TERRACE_FALL {which} highest={highest:.3} over={over} worse={over_worse}");
        assert!(highest > 1.12, "{which} {highest}");
        assert_eq!(over, 0, "{which}");
        assert!(over_worse > 0, "{which}");
    }
}

/// Where the fall is low one walks over the kerb. Were it a wall like the others, it
/// would stop whoever comes.
#[test]
fn a_body_walks_over_a_kerb() {
    let mut scene = scene("town", AS_BUILT);
    let walk = |scene: &Scene| {
        let [below, above] = [-172.0, -168.0].map(|z| DVec2::new(-218.0, z));
        let mut climber = Climber::new(scene, below);
        climber.go(above)?;
        climber.go(below)
    };
    let middle = DVec2::new(-218.0, -170.0);
    let kerb = scene.floor(middle).unwrap() - plain(middle.as_vec2());
    assert!((KERB_M..0.2).contains(&kerb), "{kerb}");
    walk(&scene).unwrap();
    for body in &mut scene.ground.bodies {
        body.lid = Some(TOP);
    }
    walk(&scene).unwrap_err();
}

/// The kerb behind the bastion is higher than the street of the bastion, and its wall
/// is as high over the one as over the other where they meet. This is for whoever
/// stands there, not for a run over the terrace and a jump off the kerb.
#[test]
fn nobody_jumps_from_a_kerb_over_the_parapet_beside_it() {
    let low: Change = &|(outline, [bottom, top])| vec![(outline, [bottom, top - 0.7])];
    for (change, stops) in [(AS_BUILT, true), (low, false)] {
        let mut scene = scene("town", change);
        // The street there has no terraces, so the stone goes down to it.
        for body in &mut scene.ground.bodies {
            body.y[0] = 50.0;
        }
        for side in [-0.2, -1.0] {
            let wish = DVec2::new(-1.0, side);
            let mut climber = Climber::new(&scene, DVec2::new(-231.0, -170.0));
            let mut jump = || -> Result<(), Fault> {
                climber.step(wish, true)?;
                (0..60).try_for_each(|_| climber.step(wish, false))
            };
            let fault = jump().err();
            assert_eq!(fault.is_none(), stops, "{side} {fault:?}");
        }
    }
}

/// Through an opening of 0.9 m or over a parapet a foot lower the same body does
/// get in, and just there.
#[test]
fn a_gap_and_a_low_parapet_do_let_a_body_in() {
    let middle = DVec2::new(LANE_X, -161.5);
    let gap = scene("trial", &|solid| {
        let ([a, _, c, _], y) = solid;
        if !within(&solid.0, middle) {
            return vec![solid];
        }
        let z = middle.y as f32;
        [[a[1], z - 0.45], [z + 0.45, c[1]]]
            .into_iter()
            .filter(|[from, to]| from < to)
            .map(|[from, to]| ([[a[0], from], [c[0], from], [c[0], to], [a[0], to]], y))
            .collect()
    });
    let low = scene("trial", &|(outline, [bottom, top])| {
        vec![(outline, [bottom, top - 0.3])]
    });
    let whole = scene("trial", AS_BUILT);
    let mut tried = Vec::new();
    for stretch in stretches(&whole) {
        let leg = whole.walls[stretch.wall].legs()[stretch.leg];
        let along = (middle - leg.0[0].at).dot(leg.way());
        let over = (stretch.span[0]..stretch.span[1]).contains(&along);
        if stretch.wall != 0 || stretch.leg != 1 || !over {
            continue;
        }
        tried.push(stretch.side);
        slide(&whole, stretch).unwrap();
        let fault = slide(&gap, stretch).unwrap_err();
        let near = fault.at.distance(middle) < 1.2;
        assert!(fault.inside && near, "{stretch:?} {fault:?}");
        if stretch.side > 0.0 {
            let fault = leap(&low, stretch).unwrap_err();
            assert!(fault.inside, "{stretch:?} {fault:?}");
        }
    }
    assert_eq!(tried, [1.0, -1.0]);
}

#[test]
fn a_body_walks_from_the_lane_up_to_the_houses_and_back() {
    let scene = scene("trial", AS_BUILT);
    let heights = Heights::new(&plain);
    let way = [
        [-221.55, -171.5],
        [-221.55, -182.7],
        [-217.25, -182.7],
        [-217.25, -152.45],
        [-224.4, -152.45],
    ]
    .map(DVec2::from_array);
    let mut climber = Climber::new(&scene, way[0]);
    for goal in way.into_iter().chain(way.into_iter().rev()) {
        climber.go(goal).unwrap();
        for _ in 0..60 {
            climber.go(goal).unwrap();
        }
        let feet = climber.y - FEET_M;
        let ground = heights.ground(climber.at.as_vec2());
        assert!(climber.stands, "in the air at {goal}");
        assert!(
            (feet - ground).abs() < 0.03,
            "{feet} over {ground} at {goal}"
        );
    }
    let climbed = heights.upper(LANDING_Z) - plain(way[0].as_vec2());
    assert!(climbed > 2.6, "{climbed}");
}

mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn a_body_among_all_the_walls_meets_the_same_solids() {
        super::the_grid_finds_the_walls(5000);
    }
}
