//! A bent wall of its own and the walls of the city, first as stone and then as
//! something that the body of the player runs into and jumps at.
use super::flights;
use super::town::{self, Town};
use super::*;
use crate::city::{plan, stair_lanterns};
use crate::controller::{Game, compare_and_time};
use cathedral_sim::street_surface::{
    Boundary, EdgeKind, EdgeRef, Patch, Profile, StreetInput, StreetSurface, SupportId,
};
use cathedral_sim::terrain::{self, Profile as Model, Stair, Terrain};
use std::sync::OnceLock;

const LAND: SupportId = SupportId(3);
/// Half the body, and its feet below its middle.
const BODY_M: f64 = 0.35;
const FEET_M: f32 = 0.902;
/// Higher than any street of the city, so that f32 is no finer here than there.
const BASE_M: f64 = 60.0;

/// An end with nothing beside it.
const CUT: End = End::On(0.0);
/// Where the bent wall starts.
const BENT: [f64; 2] = [-230.0, -175.0];

/// A place given from there.
fn at_bent([x, z]: Xz) -> DVec2 {
    DVec2::from_array(BENT) + DVec2::new(x, z)
}

/// A wall that stands by itself, in no town, and the straight parts of it that have a
/// rail. No jump from the lower street may reach the stone there.
struct Alone {
    wall: TerraceWall,
    open: Vec<usize>,
}

impl Alone {
    /// The stone on the ground as it is with the wall in it.
    fn raise(&self, ground: Ground) -> Stone {
        let legs = self.wall.legs();
        let mut pieces: Vec<Piece> = Vec::new();
        for (i, leg) in legs.iter().enumerate() {
            let open = self.open.contains(&i);
            let edge = if open { Edge::Rail } else { Edge::Stone };
            let spans = divide(i, leg, &[]).into_iter();
            pieces.extend(spans.map(|span| Piece::new(i, leg, span, edge, PARAPET_M, [ground; 2])));
            if open {
                clear_of_jumps(leg, ground);
            }
        }
        let mut stone = Stone::default();
        even(&mut pieces, &legs);
        self.wall.build(&mut stone, &legs, &pieces, [false; 2]);
        for &(leg, along) in &self.wall.buttresses {
            stone.buttress(&legs[leg], along, BUTTRESS_M, ground);
        }
        stone
    }
}

/// The low stone below a rail is out of reach from the lower street.
fn clear_of_jumps(leg: &Leg, ground: Ground) {
    for share in samples(leg.length(), [0.0, 1.0]) {
        let [low, up] = [-1.0, 1.0].map(|side| {
            let beside = leg.beside(share, side, ground);
            beside.into_iter().fold(f32::MIN, f32::max)
        });
        assert!(
            up + PLINTH_M - low >= PARAPET_M,
            "a jump from {low} gets up on the open part at {:?}",
            leg.at(share, 0.0)
        );
    }
}

/// Three parts with one turn each way, the first along an axis and the others
/// not, from a house that does not stand square to it.
fn bent() -> Alone {
    let at = |place: Xz| at_bent(place).to_array();
    let wall = TerraceWall {
        line: [[0.3, 0.0], [9.0, 0.0], [13.0, 6.0], [21.0, 4.0]]
            .map(at)
            .to_vec(),
        ends: [End::House([at([0.5, -5.0]), at([-0.5, 5.0])]), CUT],
        buttresses: vec![(0, 4.0), (1, 3.6)],
    };
    Alone {
        wall,
        open: Vec::new(),
    }
}

/// The same with a rail on its oblique middle part.
fn bent_open() -> Alone {
    let mut alone = bent();
    alone.wall.buttresses.clear();
    alone.open.push(1);
    alone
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
fn faults(alone: &Alone, stone: &Stone, ground: Ground) -> Vec<String> {
    let mut list = Vec::new();
    let mut seen = 0;
    let legs = alone.wall.legs();
    for (number, leg) in legs.iter().enumerate() {
        let length = leg.length();
        // The faces at a corner end within this.
        let count = ((length - 0.7) / 0.05) as usize;
        let mut shares: Vec<f64> = (0..=count)
            .map(|k| (0.35 + 0.05 * k as f64) / length)
            .collect();
        // A post hides the corner between stone and rail.
        let open = alone.open.contains(&number);
        let alike = |other: usize| alone.open.contains(&other) == open;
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

/// The bent wall and the ground it stands on, as stone and with a rail.
fn all(check: &mut dyn FnMut(&str, &Alone, Ground)) {
    check("bent", &bent(), &uneven);
    check("bent open", &bent_open(), &uneven);
}

#[test]
fn the_stone_follows_the_ground_on_both_sides() {
    all(&mut |name, alone, ground| {
        let stone = alone.raise(ground);
        let list = faults(alone, &stone, ground);
        eprintln!(
            "TERRACE_STONE {name} legs={} solids={} sides={} faults={}",
            alone.wall.legs().len(),
            stone.solids.len(),
            sides(&stone.faces).count() + sides(&stone.copings).count(),
            list.len()
        );
        assert!(list.is_empty(), "{name} {list:#?}");
        // Made for other ground the same wall is too low, or hangs over it.
        let sunk = alone.raise(&|at| ground(at) - 0.3);
        let list = faults(alone, &sunk, ground);
        assert!(list.iter().any(|fault| fault.contains("parapet")), "{name}");
        let hung = alone.raise(&|at| ground(at) + 0.5);
        let list = faults(alone, &hung, ground);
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
    all(&mut |name, alone, ground| {
        let stone = alone.raise(ground);
        look(name, &stone.faces, &stone.solids);
        look(name, &stone.copings, &stone.solids);
        let light = |color: &[f32; 4]| color[..3] == FIELDSTONE;
        assert!(stone.faces.colors.iter().all(light), "{name}");
        // A rail, a post and two rods to a coping stone.
        let oak = beams(name, &stone.oak);
        assert_eq!(oak.is_empty(), alone.open.is_empty(), "{name}");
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
        let legs = alone.wall.legs();
        for &number in &alone.open {
            for (end, next) in [(0, number.checked_sub(1)), (1, Some(number + 1))] {
                if next.is_none_or(|i| i >= legs.len() || alone.open.contains(&i)) {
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
    // Two more of the bastion would stand right beside a post.
    assert_eq!(buttresses, [1, 3, 2]);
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

/// Where a stair has nothing beside it and the street a metre below, it gets a rail. That
/// stands outside its steps, and then no such side is left.
#[test]
fn no_side_of_a_stair_is_open_over_a_deep_fall() {
    let (_, walls) = city(0.0, terrain::stairs());
    let mut stone = Stone {
        solids: walls.solids,
        floors: walls.floors,
        ..Stone::default()
    };
    let count = stone.solids.len();
    let sides = sides::rails(&mut stone, terrain::stairs(), &field);
    eprintln!(
        "TERRACE_SIDES sides={sides} solids={}",
        stone.solids.len() - count
    );
    // One today. Look at any new one, for the rule knows nothing of houses and doors.
    assert_eq!(sides, 1);
    beams("sides", &stone.oak);
    for (plan, _) in &stone.solids[count..] {
        let middle = plan.map(Vec2::from_array).iter().sum::<Vec2>() * 0.25;
        let middle = middle.as_dvec2().to_array();
        assert!(!terrain::stairs().iter().any(|stair| stair.holds(middle)));
    }
    assert_eq!(sides::rails(&mut stone, terrain::stairs(), &field), 0);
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

/// Whoever comes down a stair with a wall beside it, and a street a metre below that, has
/// a parapet there as high over the steps. The ground under the stair would not do.
#[test]
fn a_wall_beside_a_stair_is_as_high_over_its_steps() {
    let least = |stairs: &[Stair]| {
        let (walls, stone) = city(0.0, stairs);
        let solids = solid_parts(&stone);
        let (mut asked, mut least) = (0, f32::MAX);
        for leg in walls.iter().flat_map(TerraceWall::legs) {
            for share in samples(leg.length(), [0.0, 1.0]) {
                let beside = leg.at(share, HALF_M + 0.35).to_array();
                let there = terrain::stairs().iter().filter(|stair| stair.holds(beside));
                let steps = there.map(|stair| {
                    let [along, side] = stair.local(beside);
                    stair.at((along / stair.length()).clamp(0.0, 1.0), side) as f32
                });
                let Some(step) = steps.reduce(f32::max) else {
                    continue;
                };
                let street = leg.beside(share, -1.0, &field);
                if step - street.into_iter().fold(f32::MIN, f32::max) < 1.0 {
                    continue;
                }
                asked += 1;
                // In the middle of the stone, and of a rail.
                let across = [0.0, (RAIL[0] + RAIL[1]) * 0.5].map(|out| leg.at(share, out));
                let there = solids
                    .iter()
                    .filter(|solid| across.iter().any(|&p| within(&solid.0, p)));
                let top = there.map(|(_, y)| y[1]).fold(f32::MIN, f32::max);
                least = least.min(top - step);
            }
        }
        (asked, least)
    };
    let (asked, over) = least(terrain::stairs());
    eprintln!("TERRACE_BESIDE asked={asked} least={over:.3}");
    assert!(asked > 100, "{asked}");
    assert!(over > PARAPET_M - 0.03, "{over}");
    assert!(least(&[]).1 < 1.0);
}

/// Two posts side by side look like a mistake, and so does a rail that ends in the air.
#[test]
fn posts_stand_alone_and_where_a_rail_ends() {
    let (walls, stone) = city(0.0, terrain::stairs());
    let mut close: Vec<DVec2> = Vec::new();
    let posts: Vec<DVec2> = stone.posts.iter().map(|&(post, _)| post).collect();
    for (i, a) in posts.iter().enumerate() {
        close.extend(posts[..i].iter().filter(|b| a.distance(**b) < 1.0));
    }
    let houses = town::houses(&plan::load());
    let bare = |solids: &[Solid]| {
        let top = |p: DVec2, rail: Option<&Leg>| {
            let own = |leg: &Leg, solid: &Solid| {
                let across = |corner: [f32; 2]| {
                    let away = Vec2::from_array(corner).as_dvec2() - leg.0[0].at;
                    away.dot(leg.way().perp())
                };
                let mut corners = solid.0.into_iter().map(across);
                is_rail(solid) && corners.all(|out| (0.05..0.3).contains(&out))
            };
            let there = solids
                .iter()
                .filter(|solid| rail.is_none_or(|leg| own(leg, solid)) && within(&solid.0, p));
            there.map(|(_, y)| y[1]).fold(f32::MIN, f32::max)
        };
        let mut list = Vec::new();
        for wall in &walls {
            let legs = wall.legs();
            let ends = [(&legs[0], 0.0, -1.0), (&legs[legs.len() - 1], 1.0, 1.0)];
            for (leg, share, out) in ends {
                let at = |across: f64, out: f64| leg.at(share, across) + leg.way() * out;
                let rail = top(at((RAIL[0] + RAIL[1]) * 0.5, -0.5 * out), Some(leg));
                let holds = |across: f64| {
                    let p = at(across, 0.05 * out);
                    top(p, None) > rail - JUMP_M
                        || houses.iter().any(|house| town::inside(house, p))
                };
                if rail > f32::MIN && ![-0.15, 0.0, 0.17].into_iter().any(holds) {
                    list.push(at(0.0, 0.0));
                }
            }
        }
        list
    };
    let solids = solid_parts(&stone);
    let list = bare(&solids);
    eprintln!(
        "TERRACE_POSTS posts={} close={close:.1?} bare={list:.1?}",
        posts.len()
    );
    assert!(close.len() < 3, "{close:.1?}");
    assert!(list.is_empty(), "{list:.1?}");
    // Without the posts some rails would.
    let post = |(plan, _): &Solid| {
        let middle = plan.map(Vec2::from_array).iter().sum::<Vec2>().as_dvec2() * 0.25;
        posts.iter().any(|post| post.distance(middle) < 0.01)
    };
    let rest: Vec<Solid> = solids.into_iter().filter(|solid| !post(solid)).collect();
    assert!(bare(&rest).len() > 2);
}

/// Whoever goes up or down the great stair, or the long one of the South Service with its two
/// flights, has the light of a lantern on the first step. It reaches ten metres.
#[test]
fn a_lantern_stands_at_both_ends_of_the_great_stairs() {
    let stairs = terrain::stairs();
    let (_, stone) = city(0.0, stairs);
    let lanterns = stair_lanterns::places(&stone.heads(), stairs);
    eprintln!("STAIR_LANTERNS count={} at={lanterns:.1?}", lanterns.len());
    let heads = [[0.0, 156.6], [-75.7, -59.0], [-75.3, -44.8]];
    for head in heads.map(DVec2::from_array) {
        let mut same = stairs.iter();
        let same = same.find(|stair| DVec2::from_array(stair.head).distance(head) < 0.1);
        let stair = same.expect("a great stair");
        for (end, share) in [(stair.foot, 0.0), (stair.head, 1.0)] {
            let tread = stair.at(share, 0.0) as f32;
            let end = DVec2::from_array(end).as_vec2().extend(tread).xzy();
            let away = lanterns.iter().map(|at| at.distance(end));
            let away = away.fold(f32::MAX, f32::min);
            assert!(away < 8.0, "{away} m from {end}");
        }
    }
    assert!(lanterns.len() <= 24, "{}", lanterns.len());
}

/// What is short has to fit in with what it stands at. The single stone that is left of a
/// wall beside a stair is level, and without a coping. A wall that is no more than a pier is
/// the post of the rail that comes to it. And what fills a notch goes on in the line of the
/// wall beside it.
#[test]
fn short_walls_fit_in_with_what_they_stand_at() {
    let (_, stone) = city(0.0, terrain::stairs());
    let top = |mesh: &MeshData, at: [f32; 2]| top_at(mesh, Vec2::from_array(at), f32::max);
    // In the corner between the stair and the high wall along it.
    let ends = [[74.4, -12.0], [74.9, -12.0]];
    assert!(ends.iter().all(|&at| top(&stone.copings, at).is_none()));
    let [a, b] = ends.map(|at| top(&stone.faces, at).unwrap());
    assert!((a - b).abs() < 0.001, "{a} {b}");
    // Up beside the great stair.
    let pier = DVec2::new(-6.0, 217.0);
    let near = |p: &DVec2| p.distance(pier) < 1.0;
    let oak = stone.oak.positions.iter();
    let mut oak = oak.map(|p| Vec2::new(p[0], p[2]).as_dvec2());
    assert!(oak.any(|p| near(&p)));
    assert!(!stone.posts.iter().any(|(post, _)| near(post)));
    // Between a rail and the corner of a lower wall.
    let [fill, beside] =
        [[-255.2, -290.6], [-255.0, -291.5]].map(|at| top(&stone.copings, at).unwrap());
    assert!((fill - beside).abs() < 0.03, "{fill} {beside}");
}

/// The paths over the streets go round the buttresses of a table that is not made here.
#[test]
fn the_table_of_the_paths_has_the_buttresses_that_stand() {
    let table = include_str!("../../../scripts/terrain/buttresses.tsv");
    let row = |row: &str| {
        let at: Vec<f64> = row.split('\t').map(|v| v.parse().unwrap()).collect();
        [0, 2, 4, 6].map(|i| DVec2::new(at[i], at[i + 1]))
    };
    let rows: Vec<[DVec2; 4]> = table.lines().skip(1).map(row).collect();
    let (walls, stone) = city(0.0, terrain::stairs());
    let stand: usize = walls.iter().map(|wall| wall.buttresses.len()).sum();
    let same = |(plan, _): &Solid, row: &[DVec2; 4]| {
        let mut corners = plan.iter().zip(row);
        corners.all(|(p, q)| Vec2::from_array(*p).as_dvec2().distance(*q) < 0.02)
    };
    let gone = rows
        .iter()
        .filter(|&row| !stone.solids.iter().any(|solid| same(solid, row)));
    let gone: Vec<DVec2> = gone.map(|row| row[0]).collect();
    eprintln!(
        "TERRACE_TABLE rows={} stand={stand} gone={gone:.1?}",
        rows.len()
    );
    assert!(gone.is_empty(), "{gone:.1?}");
    assert_eq!(rows.len(), stand);
}

/// The rail before the cathedral, where one sees the river, goes on beside the steps of the
/// stair there. Beside the last of them it is stone. One sees out from the head of the lower
/// great stair too, where the street below is hardly more than a metre down. Behind the
/// parapet of another wall there is nothing to see.
#[test]
fn a_rail_goes_on_where_the_steps_beside_it_are_low() {
    let (_, stone) = city(0.0, terrain::stairs());
    let oak = |x: f32, z: f32| {
        let there = stone.oak.positions.iter();
        let mut away = there.map(|p| Vec2::new(p[0], p[2]).distance(Vec2::new(x, z)));
        away.any(|away| away < 0.4)
    };
    assert!(oak(-72.9, -50.6) && oak(-72.7, -51.6) && oak(-72.3, -53.7));
    assert!(!oak(-72.0, -48.0));
    assert!(oak(-3.6, 207.9) && oak(-143.6, -228.0) && oak(16.3, -122.9));
    assert!(!oak(-122.0, 38.0));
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
    /// Every stone, and whether it is a floor that one walks over.
    solids: Vec<(Solid, bool)>,
    walls: Vec<TerraceWall>,
    /// The sides that a body can stand on, 1 for the upper.
    sides: &'static [f64],
    /// The plan of every straight part. A body is never over any of them.
    closed: Vec<[Vec2; 4]>,
}

impl Scene {
    /// The highest floor under any part of a body, and nothing where it only has the
    /// street under it.
    fn floor(&self, at: DVec2) -> Option<f32> {
        let under = self.solids.iter().filter(|((outline, _), floor)| {
            let [lo, hi] = bounds(outline.map(Vec2::from_array)).map(|p| p.as_dvec2());
            let over = (at + BODY_M).cmpgt(lo).all() && (at - BODY_M).cmplt(hi).all();
            *floor && over
        });
        under.map(|((_, [_, top]), _)| *top).reduce(f32::max)
    }
}

/// What becomes of each solid of a wall.
type Change<'a> = &'a dyn Fn(Solid) -> Vec<Solid>;
const AS_BUILT: Change = &|solid| vec![solid];

/// The bent wall with one street on both sides of it, the same with the upper one out
/// of reach, or some walls of the town over a street. With a rail the bent wall can only
/// stand over a lower street, which is out of reach.
fn scene(which: &str, change: Change) -> Scene {
    let built = |stone: Stone| stone.solids.into_iter().map(|solid| (solid, false));
    let (walls, solids): (_, Vec<(Solid, bool)>) = match which {
        "bent" => {
            let mut alone = bent();
            alone.wall.buttresses.clear();
            let solids = built(alone.raise(&plain)).collect();
            (vec![alone.wall], solids)
        }
        "bent from below" => {
            let step = |at: Vec2| if above_bent(at) { 2.5_f32 } else { 0.0 };
            let stone = bent().raise(&|at| plain(at) + step(at));
            (vec![bent().wall], built(stone).collect())
        }
        "bent open" => {
            let step = |at: Vec2| if above_bent(at) { 0.0_f32 } else { 2.5 };
            let stone = bent_open().raise(&|at| plain(at) - step(at));
            (vec![bent_open().wall], built(stone).collect())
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
                ends: [end, CUT],
                buttresses: Vec::new(),
            };
            let mut long = part(-240.0, -232.5, End::Post);
            long.buttresses = walls[0].buttresses.clone();
            let short = part(-227.5, -224.5, CUT);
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
    let solids = solids.into_iter().flat_map(|(solid, floor)| {
        let stones = if floor { vec![solid] } else { change(solid) };
        stones.into_iter().map(move |solid| (solid, floor))
    });
    let legs = walls.iter().flat_map(TerraceWall::legs);
    Scene {
        solids: solids.collect(),
        closed: legs
            .map(|leg| leg.outline([0.0, 1.0], [-HALF_M, HALF_M]))
            .collect(),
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
    game: Game,
    at: DVec2,
    y: f32,
    stands: bool,
    /// The closest it has been to any wall.
    nearest: f64,
}

impl<'a> Climber<'a> {
    fn new(scene: &'a Scene, at: DVec2) -> Self {
        let mut stones = CollisionWorld::default();
        for (solid, _) in &scene.solids {
            stop(&mut stones, solid);
        }
        let land = crate::ground::Ground::on(plain);
        let mut game = Game::on(street(), land, stones, None);
        let place = at.as_vec2();
        let feet = scene.floor(at).unwrap_or_else(|| plain(place));
        let y = game.stand(Vec3::new(place.x, feet, place.y)).at.y;
        Self {
            scene,
            game,
            at,
            y,
            stands: true,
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
        let now = self.game.walk(1.0, yaw, jump);
        self.at = DVec2::new(f64::from(now.at.x), f64::from(now.at.z));
        self.y = now.at.y;
        self.stands = now.on.is_some();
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
                    End::Post | End::On(_) => 0.4,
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
/// closer to each other than the body is wide. Returns how many there were.
fn leap(scene: &Scene, stretch: Stretch) -> Result<usize, Fault> {
    let mut run = Run::new(scene, stretch);
    let far = (stretch.span[1] - stretch.span[0]).abs();
    let count = (far / 0.5) as usize + 1;
    let (mut highest, mut last) = (0.0_f32, 0.0);
    for i in 0..count {
        let place = 0.5 * i as f64;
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
    for which in ["bent", "bent from below", "bent open", "town"] {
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
        let solids = scene.solids.len();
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

/// Straight into both corners from either side, between the wall and its house, and
/// beside a buttress.
#[test]
fn no_corner_and_no_end_lets_a_body_in() {
    let mut list = Vec::new();
    for which in ["bent", "bent from below", "bent open"] {
        let mut scene = scene(which, AS_BUILT);
        let house = [[0.5, -5.0], [-0.5, 5.0], [-6.0, 5.0], [-5.0, -5.0]];
        let house = house.map(|p| at_bent(p).as_vec2().to_array());
        scene.solids.push(((house, [50.0, 85.0]), false));
        for (name, side, from, to) in [
            ("the first corner", 1.0, [7.9, 2.1], [8.9, 0.3]),
            ("the first corner", -1.0, [10.1, -2.1], [9.1, -0.3]),
            ("the second corner", 1.0, [12.1, 8.2], [12.9, 6.3]),
            ("the second corner", -1.0, [13.9, 3.8], [13.1, 5.7]),
            ("the house", 1.0, [2.2, 2.0], [0.4, 0.35]),
            ("the house", -1.0, [2.2, -2.0], [0.5, -0.35]),
            ("a buttress", -1.0, [6.3, -2.0], [4.7, -0.3]),
        ] {
            if !scene.sides.contains(&side) {
                continue;
            }
            let [from, to] = [from, to].map(at_bent);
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
                Ok([nearest, left]) if nearest < 0.02 && left < 1.0 => {}
                Ok([nearest, left]) => list.push(format!(
                    "{which}, {name} {side}: {nearest:.3} from a wall, {left:.3} from the place"
                )),
                Err(fault) => list.push(format!("{which}, {name} {side}: {fault:?}")),
            }
        }
    }
    assert!(list.is_empty(), "{list:#?}");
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
    let off = bent().wall.legs()[1].way().perp() * (RAIL[0] + RAIL[1]) * 0.5;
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

/// Where the fall is low one walks over the kerb. A step of 0.3 m would stop whoever comes.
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
    for ((_, [_, top]), floor) in &mut scene.solids {
        if *floor {
            *top += 0.3 - kerb;
        }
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
        for ((_, [bottom, _]), _) in &mut scene.solids {
            *bottom = 50.0;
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

/// Through an opening of 0.9 m or over a parapet 0.4 m lower the same body does get in,
/// and just there.
#[test]
fn a_gap_and_a_low_parapet_do_let_a_body_in() {
    let middle = at_bent([5.0, 0.0]);
    let gap = scene("bent", &|(outline, y)| {
        let [lo, hi] = bounds(outline.map(Vec2::from_array));
        let [from, to] = [-0.45, 0.45].map(|half| (middle.x + half) as f32);
        if hi.x < from || lo.x > to {
            return vec![(outline, y)];
        }
        let left = [[lo.x, from], [to, hi.x]];
        let left = left.into_iter().filter(|[a, b]| a < b);
        left.map(|[a, b]| ([[a, lo.y], [b, lo.y], [b, hi.y], [a, hi.y]], y))
            .collect()
    });
    let low = scene("bent", &|(outline, [bottom, top])| {
        vec![(outline, [bottom, top - 0.4])]
    });
    let whole = scene("bent", AS_BUILT);
    let mut tried = Vec::new();
    for stretch in stretches(&whole) {
        let leg = whole.walls[stretch.wall].legs()[stretch.leg];
        let along = (middle - leg.0[0].at).dot(leg.way());
        let over = (stretch.span[0]..stretch.span[1]).contains(&along);
        if stretch.leg != 0 || !over {
            continue;
        }
        tried.push(stretch.side);
        slide(&whole, stretch).unwrap();
        let fault = slide(&gap, stretch).unwrap_err();
        let near = fault.at.distance(middle) < 1.2;
        assert!(fault.inside && near, "{stretch:?} {fault:?}");
        let fault = leap(&low, stretch).unwrap_err();
        assert!(fault.inside, "{stretch:?} {fault:?}");
    }
    assert_eq!(tried, [1.0, -1.0]);
}

mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn a_body_among_all_the_walls_meets_the_same_solids() {
        super::the_grid_finds_the_walls(5000);
    }
}
