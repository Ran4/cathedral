//! A body that slides along a wall which is not parallel to an axis. f32 can
//! round it into such a side. The wall stands in short stones, in the direction
//! and nearly in the place of the one at the West Approach, on the real ground.
use super::*;
use cathedral_sim::terrain::{Profile as Land, Terrain};
use std::collections::BTreeSet;

/// One tick at walking speed.
const STRIDE_M: f64 = 8. / 120.;
const FALL_M: f32 = -22. / (120. * 120.);
const STONE_M: f64 = 0.7;
const WALL_M: f64 = 12. * STONE_M;
const HALF_M: f64 = 0.175;
const ANGLES: [f64; 7] = [10., 20., 35., 45., 60., 80., 90.];
/// A body that the end of a stone turns away from the wall gets two to six
/// millimetres from it in one tick here. One that follows it stays within a
/// twentieth of a millimetre.
const ASIDE_M: f64 = 0.001;

/// The first end of the wall, the way along it and the way across.
fn frame() -> [DVec2; 3] {
    let along = DVec2::new(0.2095, -0.9778).normalize();
    [DVec2::new(-14.1, 220.6), along, along.perp()]
}

fn place(s: f64, q: f64) -> Vec2 {
    let [origin, along, across] = frame();
    (origin + along * s + across * q).as_vec2()
}

fn street(model: Land) -> StreetSurface {
    let field = Terrain::new(model).unwrap();
    let ring = [
        [-18., 209.],
        [-8., 209.],
        [-8., 224.],
        [-18., 224.],
        [-18., 209.],
    ];
    StreetSurface::build(
        &StreetInput {
            patches: &[Patch {
                id: 1,
                support: ROAD,
                outer: &[EdgeRef::forward(1)],
                holes: &[],
                profile: Profile::Ground,
                spacing_m: 1.,
            }],
            edges: &[Boundary {
                id: 1,
                xz: &ring,
                kind: EdgeKind::Limit,
            }],
            ..Default::default()
        },
        |q| field.sample(q),
    )
    .unwrap()
}

fn stand(street: StreetSurface, world: CollisionWorld) -> Host {
    let mut host = Host::new(street, world);
    host.bindings.classify(|_| Below::Solid);
    for i in 0..host.world.convex_prisms.len() {
        host.bind(Collider::Prism(i), i as u32, None);
    }
    host
}

/// Each stone rises `height` over the highest ground beside it.
fn walled(open: &Host, model: Land, height: f32) -> Host {
    let mut world = CollisionWorld::default();
    let mut scratch = Scratch::default();
    let count = (WALL_M / STONE_M).round() as usize;
    for i in 0..count {
        let [a, b] = [i, i + 1].map(|k| k as f64 * STONE_M);
        let mut ground = f32::MIN;
        for s in [a, (a + b) * 0.5, b] {
            for q in [-0.6, 0., 0.6] {
                let under = column(&open.scene(), place(s, q), ROAD, &mut scratch).unwrap();
                ground = ground.max(under.standing.ground_y);
            }
        }
        let corners = [(a, -HALF_M), (b, -HALF_M), (b, HALF_M), (a, HALF_M)];
        let corners = corners.map(|(s, q)| place(s, q).to_array());
        world.add_convex_prism(&corners, ground - 1., ground + height);
    }
    assert_eq!(world.convex_prisms.len(), count);
    stand(street(model), world)
}

/// How far along the wall the body is and how far from its side, tick by tick.
struct Path {
    steps: Vec<[f64; 2]>,
    stones: BTreeSet<usize>,
}

/// Walks with one heading, `degrees` in towards the wall. The body must have
/// the street under it all the way, at the height it has there without a wall.
fn walk(host: &Host, open: &Host, side: f64, way: f64, degrees: f64) -> Result<Path, String> {
    let [origin, along, across] = frame();
    let (sin, cos) = degrees.to_radians().sin_cos();
    let heading = (along * way * cos - across * side * sin) * STRIDE_M;
    let delta = centre(heading.as_vec2(), FALL_M);
    let reach = f64::from(expansion().x) * (across.x.abs() + across.y.abs());
    let scene = host.scene();
    let bare = open.scene();
    let mut scratch = Scratch::default();
    let from = place(if way > 0. { 1. } else { WALL_M - 1. }, side * 0.8);
    let first = column(&scene, from, ROAD, &mut scratch).unwrap().standing;
    let mut at = centre(from, first.body_y);
    let mut foot = first.footing;
    let mut path = Path {
        steps: Vec::new(),
        stones: BTreeSet::new(),
    };
    for tick in 0..400 {
        let mode = Mode::Walk(foot);
        let out = solve(&scene, Motion { at, delta, mode }, &mut scratch)
            .map_err(|fault| format!("tick {tick} at {at:?}: {fault:?}"))?;
        at = out.movement.position;
        foot = out
            .footing
            .filter(|f| f.support == ROAD)
            .ok_or_else(|| format!("tick {tick} at {at:?}: {:?}", out.footing))?;
        let ground = column(&bare, at.xz(), ROAD, &mut scratch).unwrap();
        let lift = at.y - ground.standing.body_y;
        if lift.abs() > 0.001 {
            return Err(format!("tick {tick} at {at:?}: {lift} over the street"));
        }
        if let Some(Contact {
            source: Source::Solid(Collider::Prism(i), _),
            ..
        }) = out.hit
        {
            path.stones.insert(i);
        }
        let local = at.xz().as_dvec2() - origin;
        let s = local.dot(along);
        let gap = local.dot(across) * side - HALF_M - reach;
        path.steps.push([s, gap]);
        if !(0.6..WALL_M - 0.6).contains(&s) || gap < -1.5 {
            break;
        }
    }
    Ok(path)
}

/// What is wrong with a walk that should have followed the wall.
fn judge(path: &Path, degrees: f64) -> Option<String> {
    let nearest = path.steps.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
    if nearest < -2e-5 {
        return Some(format!("{nearest} from the side"));
    }
    let Some(met) = path.steps.iter().position(|p| p[1] < 1e-4) else {
        return Some(format!("never nearer than {nearest}"));
    };
    let after = &path.steps[met..];
    let farthest = after.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    if farthest > ASIDE_M {
        return Some(format!("{farthest} from the side after touching it"));
    }
    let gone = (after[after.len() - 1][0] - after[0][0]).abs();
    let wanted = degrees.to_radians().cos() * STRIDE_M * (after.len() - 1) as f64;
    // A millimetre for the walk straight at the wall, which wants nothing.
    if gone < 0.98 * wanted - 0.001 {
        return Some(format!("{gone} m along the wall of {wanted}"));
    }
    // Straight at the wall the body stays at one or two stones.
    if degrees < 90. && path.stones.len() < 5 {
        return Some(format!("only the stones {:?}", path.stones));
    }
    None
}

#[test]
fn a_body_slides_past_the_joints_of_an_oblique_wall() {
    let mut faults = Vec::new();
    let mut trips = 0;
    for model in [Land::A, Land::B] {
        let open = stand(street(model), CollisionWorld::default());
        // The lower one is far too high to step on, and as low as the real one.
        for height in [1.2, 0.43] {
            let host = walled(&open, model, height);
            for side in [-1., 1.] {
                for way in [-1., 1.] {
                    for degrees in ANGLES {
                        trips += 1;
                        let fault = match walk(&host, &open, side, way, degrees) {
                            Ok(path) => judge(&path, degrees),
                            Err(fault) => Some(fault),
                        };
                        if let Some(fault) = fault {
                            faults.push(format!(
                                "{model:?} height {height} side {side} way {way} at {degrees}: {fault}"
                            ));
                        }
                    }
                }
            }
        }
    }
    eprintln!("OBLIQUE_WALL trips={trips} faults={}", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// If these walks stayed on their side here too, the ones above would prove
/// nothing.
#[test]
fn the_same_walks_cross_the_line_without_the_wall() {
    for model in [Land::A, Land::B] {
        let open = stand(street(model), CollisionWorld::default());
        for side in [-1., 1.] {
            for way in [-1., 1.] {
                for degrees in ANGLES {
                    let path = walk(&open, &open, side, way, degrees).unwrap();
                    let gap = path.steps[path.steps.len() - 1][1];
                    assert!(gap < -0.7, "{model:?} {side} {way} {degrees}: {gap}");
                    assert!(judge(&path, degrees).is_some());
                }
            }
        }
    }
}
