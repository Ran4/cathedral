//! A back and a boot need the same unbroken piece of ground-floor wall.
//! Resolve resident spots once, while both the city plan and the actual
//! obstacles are available. Nothing here changes the walkable surface.

use super::*;
use cathedral_sim::{NavData, nav::residents::StandingSpot};

#[cfg(test)]
pub(crate) mod tests;

const LANES: f32 = 30.;

/// The support plane passes through `point` and faces the street.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wall {
    pub point: Vec2,
    pub out: Vec2,
    pub ground: f32,
    pub plaster: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Spot {
    pub patch: String,
    pub at: Vec2,
    pub lane: usize,
    // Keep unsuitable spots in the street count.
    pub wall: Option<Wall>,
}

#[derive(Resource, Clone, Default)]
pub(crate) struct Frontages(pub HashMap<String, Spot>);

impl Frontages {
    pub(super) fn new(
        plan: &CityPlan,
        nav: &NavData,
        doors: &HashMap<String, usize>,
        collision: &CollisionWorld,
        clutter: &[Vec2],
        // The height of the street at a place, and of the floor of a house.
        street: &dyn Fn(Vec2) -> f32,
        lift: &dyn Fn(&str) -> f32,
    ) -> Self {
        let mut places = Self::default();
        let Some(yard) = plan.sites.iter().find(|s| s.id == "bellfounders") else {
            return places;
        };
        let houses: HashMap<_, _> = plan.buildings.iter().map(|b| (&b.id, b)).collect();
        let mut openings = HashMap::new();
        let roads = CobbleRoadNetwork::from_roads(&plan.roads);
        // Discard whole streets before testing the individual steps. A
        // long range can cross the box even if every corner is outside.
        let (lo, hi) = yard
            .polygon
            .iter()
            .map(|&v| Vec2::from_array(v))
            .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        let margin = Vec2::splat(LANES + 3.);
        let mut solids = collision.solids();
        solids.retain(|(v, ..)| {
            (0..2).all(|i| {
                v.iter().any(|p| p[i] >= lo[i] - margin[i])
                    && v.iter().any(|p| p[i] <= hi[i] + margin[i])
            })
        });
        let clutter: Vec<_> = clutter
            .iter()
            .copied()
            .filter(|p| p.cmpge(lo - margin).all() && p.cmple(hi + margin).all())
            .collect();
        for patch in &nav.resident_places().patches {
            let Some(&house) = houses.get(&patch.building) else {
                continue;
            };
            for spot in &patch.spots {
                let at = Vec2::from_array(spot.xz.map(|x| x as f32));
                let Some(lane) = lane_at(at, yard) else {
                    continue;
                };
                let (base, eaves) = building_verticals(house);
                let cuts = openings.entry(&house.id).or_insert_with(|| {
                    plan_facade_openings(house, doors.get(&house.id).copied(), base, eaves)
                });
                // What stands beside a body here, and how high up the house is.
                let level = street(at);
                let beside = solids
                    .iter()
                    .filter(|(_, bottom, top)| *top >= level + 0.03 && *bottom <= level + 1.95);
                let beside: Vec<&[Vec2]> = beside.map(|(v, ..)| v.as_slice()).collect();
                let rise = lift(&house.id) - level;
                let wall = support(house, spot, cuts, rise, &beside, &clutter);
                let wall = wall.map(|(point, out)| {
                    // Same surfaces as build_sites_and_roads. Sample under
                    // the planted shoe, not at the door or the nav node.
                    let foot = point + out * 0.41;
                    let ground = if roads.contains(foot) {
                        0.024
                    } else if plan
                        .sites
                        .iter()
                        .any(|s| point_in_polygon(foot, &s.polygon))
                    {
                        0.012
                    } else {
                        -0.035
                    };
                    // Half-timber interiors only show plaster upstairs.
                    // At shoulder height a jettied range is still stone.
                    Wall {
                        point,
                        out,
                        ground: ground + street(foot),
                        plaster: wall_kind(&house.material) == WallKind::Plaster,
                    }
                });
                places.0.insert(
                    spot.id.clone(),
                    Spot {
                        patch: patch.id.clone(),
                        at,
                        lane,
                        wall,
                    },
                );
            }
        }
        places
    }
}

fn edges(polygon: &[[f32; 2]]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .map(|(&a, &b)| (Vec2::from_array(a), Vec2::from_array(b)))
}

/// One street group per side of the tilted yard, out to the next block.
fn lane_at(at: Vec2, yard: &Site) -> Option<usize> {
    let (lane, distance_sq) = edges(&yard.polygon)
        .map(|(a, b)| segment_distance_squared(at, a, b))
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    (distance_sq <= LANES * LANES || point_in_polygon(at, &yard.polygon)).then_some(lane)
}

fn support(
    house: &Building,
    spot: &StandingSpot,
    openings: &[Vec<FacadeOpening>],
    rise: f32,
    solids: &[&[Vec2]],
    clutter: &[Vec2],
) -> Option<(Vec2, Vec2)> {
    if building_verticals(house).0 > 0.1 || house.id == "named_lanthorn" {
        return None;
    }
    let at = Vec2::from_array(spot.xz.map(|x| x as f32));
    let (sin, cos) = (spot.facing_yaw as f32).sin_cos();
    let facing = vec2(-sin, -cos);
    let winding = plan::signed_area(&house.polygon).signum();
    let mut faces = edges(&house.polygon).enumerate().filter_map(|(i, (a, b))| {
        let along = (b - a).try_normalize()?;
        let out = -along.perp() * winding;
        let d = (at - a).dot(out);
        let s = (at - a).dot(along);
        // The 1.25 m bake has up to half a grid diagonal of rounding
        // error. The yaw selects an edge, not the last direction of travel.
        (out.dot(facing) > 0.99999 && (d - 1.25).abs() < 0.18 && (0.0..=a.distance(b)).contains(&s))
            .then_some((i, a, along, out, s, a.distance(b)))
    });
    let (edge, a, along, out, centre, length) = faces.next()?;
    if faces.next().is_some() {
        return None;
    }

    // A small sideways step can clear a sill. Stay in the spot's own
    // strip even when two neighbours step towards one another.
    for offset in [0., 0.1, -0.1, 0.2, -0.2, 0.3, -0.3, 0.4, -0.4] {
        let s = centre + offset;
        if s.min(length - s) < 0.65
            || openings[edge].iter().any(|cut| {
                if cut.min_y() + rise > 1.95 {
                    return false;
                }
                let clearance = match cut.kind {
                    // Both the door approach and the projecting trade sign.
                    OpeningKind::Door | OpeningKind::HomeDoor => 1.65,
                    // Sill overhang or the entire swept arc of each shutter,
                    // plus shoulder and head clearance.
                    OpeningKind::Window { shutters: false } => cut.width * 0.5 + 0.08 + 0.30,
                    OpeningKind::Window { shutters: true } => cut.width * 1.02 + 0.04 + 0.30,
                };
                (cut.along - s).abs() < clearance
            })
        {
            continue;
        }
        let point = a + s * along;
        // Room for the second sack (0.42 m offset plus 0.30 m radius)
        // or a log pile, and the sweep of a stepping body.
        if clutter
            .iter()
            .any(|&p| segment_distance_squared(p, at, point) < 1.2 * 1.2)
        {
            continue;
        }
        // Reject any other solid projecting into the step, including
        // stair feet and returns on a concave frontage. Leave only the
        // wall plane behind the shoe. Do this once, never per frame.
        let left = (centre - s).min(0.) - 0.47;
        let right = (centre - s).max(0.) + 0.47;
        if solids.iter().any(|vertices| {
            !vertices.iter().all(|v| (*v - point).dot(out) < 0.005)
                && !vertices.iter().all(|v| (*v - point).dot(out) > 1.90)
                && !vertices.iter().all(|v| (*v - point).dot(along) < left)
                && !vertices.iter().all(|v| (*v - point).dot(along) > right)
        }) {
            continue;
        }
        return Some((point, out));
    }
    None
}
