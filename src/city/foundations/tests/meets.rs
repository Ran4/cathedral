//! Does the street that was built meet a house? It has to reach every wall without a gap, stay
//! below the windows and lie level all over the landing.

use super::{geometry::*, shapes::*, *};
use cathedral_sim::street_surface::EdgeKind;
use city::OpeningKind;

/// Wall left between the ground and a window, measured below that window.
const BELOW_WINDOW: f32 = 0.60;
/// Without a window: 2.10 m left under a jetty or gallery at 3.15 m.
const BLIND_WALL: f64 = 1.05;
/// Rounding moves a point by half a step of f32 along each axis, and a point between two
/// stations by one more. The steps are 2^-15 m so far out.
const ON_THE_WALL_M: f64 = 6.5e-5;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Gap {
    /// The street does not follow this wall from end to end.
    Open { edge: usize, at: Xz },
    /// The ground comes too near a window, or too high up a wall.
    TooHigh { over: f64 },
    /// Part of the landing has another height.
    NotLevel { at: Xz, y: f64 },
    /// A hole in the landing, or two layers.
    Uncovered { square_metres: [f64; 2] },
}

/// The ground along the walls of a house. For each stretch its wall, and the corners of the
/// street there as metres along that wall and a height.
pub(super) type Ground = Vec<(usize, Vec<[f64; 2]>)>;

/// Follow the triangles of the street along every wall.
pub(super) fn follow(lot: &Lot, seat: &Seat, street: &StreetSurface) -> Result<Ground, Gap> {
    let stretches = lot.walls.iter().enumerate();
    let edges = stretches.flat_map(|(edge, parts)| parts.iter().map(move |_| edge));
    // Two walls that meet have one corner of the street there, and so one height.
    let mut corners_at = BTreeMap::new();
    let mut ground = Vec::new();
    for (edge, line) in edges.zip(&seat.walls) {
        let open = |at: Xz| Gap::Open { edge, at };
        let [a, b] = lot.wall(edge);
        let way = sub(b, a);
        let chain = street.boundary(ROAD, line.boundary);
        let chain = chain.filter(|chain| chain.kind == EdgeKind::Wall);
        let chain = chain.ok_or_else(|| open(a))?;
        let corners = chain.corners.iter().map(|&i| street.vertices()[i as usize]);
        let corners: Vec<[f32; 3]> = corners.collect();

        // It has every station of the wall, in the same order, and begins and ends there.
        let mut next = corners.iter().map(|&v| xz(v));
        if let Some(&lost) = line.xz.iter().find(|&&p| !next.any(|q| q == delivered(p))) {
            return Err(open(lost));
        }
        if xz(corners[0]) != delivered(line.xz[0]) || next.next().is_some() {
            return Err(open(b));
        }

        let mut stations = Vec::new();
        let mut passed = 0;
        for (&id, &corner) in chain.corners.iter().zip(&corners) {
            let p = xz(corner);
            if passed + 2 < line.xz.len() && p == delivered(line.xz[passed + 1]) {
                passed += 1;
            }
            let [from, to] = [line.xz[passed], line.xz[passed + 1]];
            let aside = side(from, to, p).abs() / len(sub(to, from));
            let other = corners_at.insert(p.map(f64::to_bits), id);
            if aside > ON_THE_WALL_M || other.is_some_and(|i| i != id) {
                return Err(open(p));
            }
            stations.push([dot(sub(p, a), way) / len(way), f64::from(corner[1])]);
        }
        if let Some(pair) = stations.windows(2).find(|pair| pair[0][0] >= pair[1][0]) {
            return Err(open(lerp(a, b, pair[0][0] / len(way))));
        }
        // Between two corners there is a side of one triangle, and no street behind the wall.
        if chain.parts.len() + 1 != corners.len() {
            return Err(open(a));
        }
        for (part, pair) in chain.parts.iter().zip(chain.corners.windows(2)) {
            let (slot, wanted) = match (part.forward, part.reverse) {
                (Some(slot), None) => (slot, [pair[0], pair[1]]),
                (None, Some(slot)) => (slot, [pair[1], pair[0]]),
                _ => return Err(open(a)),
            };
            let of = street.triangles()[slot.triangle as usize].corners;
            let from = slot.edge as usize;
            if [of[from], of[(from + 1) % 3]] != wanted {
                return Err(open(a));
            }
        }
        ground.push((edge, stations));
    }
    Ok(ground)
}

/// Wall, stretch and the highest ground over the floor, for each low window.
fn windows(lot: &Lot) -> Vec<(usize, [f64; 2], f64)> {
    let (base, eave) = city::building_verticals(lot.building);
    let facade = city::plan_facade_openings(lot.building, Some(lot.door.edge), base, eave);
    let mut windows = Vec::new();
    for (edge, wall) in facade.iter().enumerate() {
        for o in wall {
            let most = f64::from(o.min_y() - base - BELOW_WINDOW);
            if matches!(o.kind, OpeningKind::Window { .. }) && most < BLIND_WALL {
                let stretch = [-0.5, 0.5].map(|side| f64::from(o.along + o.width * side));
                windows.push((edge, stretch, most));
            }
        }
    }
    windows
}

/// The lowest floor that keeps this ground off the walls and the windows, and the lowest
/// ground.
pub(super) fn least_floor_and_foot(lot: &Lot, ground: &Ground) -> [f64; 2] {
    let windows = windows(lot);
    let (mut least, mut foot) = (f64::NEG_INFINITY, f64::INFINITY);
    for (edge, stations) in ground {
        for &[_, y] in stations {
            least = least.max(y - BLIND_WALL);
            foot = foot.min(y);
        }
        // The ground is straight between two corners, also below a window.
        for pair in stations.windows(2) {
            let [[from, a], [to, b]] = [pair[0], pair[1]];
            for (_, stretch, most) in windows.iter().filter(|window| window.0 == *edge) {
                let ends = [stretch[0].max(from), stretch[1].min(to)];
                if ends[0] <= ends[1] {
                    let y = ends.map(|at| a + (b - a) * (at - from) / (to - from));
                    least = least.max(y[0].max(y[1]) - most);
                }
            }
        }
    }
    [least, foot]
}

/// The street is level all over a landing, and covers it once. Probes at its corners alone
/// would miss a hole, or a point that stands up in the middle.
pub(super) fn covers(landing: &Landing, street: &StreetSurface) -> Result<(), Gap> {
    let Landing { outline, world_y } = landing;
    let level = *world_y as f32;
    let rounded: Vec<Xz> = outline.iter().copied().map(delivered).collect();
    let wanted = area(&rounded).abs();
    // An error bound for the areas, never for a height.
    let roundoff = 1e-10 * wanted;
    let along = |k: usize| outline.iter().chain(&rounded).map(move |p| p[k]);
    let low = [0, 1].map(|k| along(k).fold(f64::INFINITY, f64::min));
    let high = [0, 1].map(|k| along(k).fold(f64::NEG_INFINITY, f64::max));
    let mut ids = Vec::new();
    street.visit_bounds(ROAD, low, high, |id| ids.push(id));

    let (mut covered, mut pieces) = (0., Vec::<Vec<Xz>>::new());
    for id in ids {
        let corners = street.triangles()[id as usize].corners;
        let corners = corners.map(|i| street.vertices()[i as usize]);
        let mut flat = corners.map(xz);
        for (p, corner) in flat.iter_mut().zip(corners) {
            // A long side that is rounded point by point is no longer straight. For the area
            // alone, a corner within the rounding of a side counts as on it.
            let mut sides = edges(outline).zip(edges(&rounded));
            let Some((_, (s, t))) = sides.find(|&((a, b), _)| on_edge(*p, a, b)) else {
                continue;
            };
            if corner[1] != level {
                let y = f64::from(corner[1]);
                return Err(Gap::NotLevel { at: *p, y });
            }
            let way = sub(t, s);
            let share = dot(sub(*p, s), way) / dot(way, way);
            *p = lerp(s, t, share.clamp(0., 1.));
        }
        let piece = clip(&flat, &rounded);
        let size = area(&piece).abs();
        if size == 0. || (size <= roundoff && size < area(&flat).abs() * 1e-8) {
            continue;
        }
        // Two layers must not make up for a hole of the same size.
        let twice = |other: &Vec<Xz>| area(&clip(other, &piece)).abs() > roundoff;
        if pieces.iter().any(twice) {
            let square_metres = [wanted, covered + size];
            return Err(Gap::Uncovered { square_metres });
        }
        for &p in &piece {
            let y = height(corners, flat, p);
            if y as f32 != level {
                return Err(Gap::NotLevel { at: p, y });
            }
        }
        covered += size;
        pieces.push(piece);
    }
    if (covered - wanted).abs() > roundoff {
        let square_metres = [wanted, covered];
        return Err(Gap::Uncovered { square_metres });
    }
    Ok(())
}

/// Does the street meet the house on this floor? Then how deep its lowest wall goes.
pub(super) fn check(
    lot: &Lot,
    floor: f64,
    seat: &Seat,
    street: &StreetSurface,
) -> Result<f64, Gap> {
    let [least, foot] = least_floor_and_foot(lot, &follow(lot, seat, street)?);
    if least > floor {
        return Err(Gap::TooHigh {
            over: least - floor,
        });
    }
    covers(&seat.landing, street)?;
    Ok(floor - foot)
}
