//! Every ordinary house of the city on its own lot: its windows, its door and the walls
//! that show. delivered.rs has the street that they all stand on.

use super::{
    addresses::{CUTS, try_street},
    table::terraced,
    *,
};
use city::{
    OpeningKind,
    street_ground::{Stairs, StreetGround},
};

/// The street comes down or up to a landing over this distance. Agreed with
/// the owner of the street, who builds the same.
const BLEND_M: f64 = 3.;
/// Wall left between the ground and a window, measured below that window.
const BELOW_WINDOW: f32 = 0.60;
/// Without a window: 2.10 m left under a jetty or gallery at 3.15 m.
const BLIND_WALL: f32 = 1.05;

/// Ground and street continue below these four.
const PASSABLE: [&str; 4] = [
    "named_malt_house",
    "named_chain_bridge",
    "named_tally_bridge",
    "named_eel_bridge",
];

#[derive(Clone)]
pub(super) struct Lot {
    pub building: &'static city::plan::Building,
    pub door: StreetDoor,
    pub node: usize,
    /// Highest ground against each original edge, above the shell base.
    pub clear: Vec<f64>,
    /// Edge, stretch and highest ground below each ground-floor window.
    pub windows: Vec<(usize, [f64; 2], f64)>,
    /// Boundary of the ground at each original edge.
    pub ids: Vec<u32>,
    /// Edges that stand partly or wholly in another house, and what shows.
    pub shown: Vec<(usize, Vec<(BoundaryKey, [Xz; 2])>)>,
    /// Outlines of the houses that a landing might reach.
    pub facing: Vec<&'static [Xz]>,
}

/// Every house that fills its plot down to the ground. The number is its
/// place in the plan, from one.
pub(super) fn solid() -> impl Iterator<Item = (u32, &'static city::plan::Building, &'static [Xz])> {
    static RINGS: LazyLock<Vec<Vec<Xz>>> = LazyLock::new(|| {
        let ring = |b: &city::plan::Building| b.polygon.iter().map(|p| p.map(f64::from)).collect();
        CITY.buildings.iter().map(ring).collect()
    });
    (1..)
        .zip(CITY.buildings.iter().zip(RINGS.iter()))
        .map(|(id, (b, ring))| (id, b, ring.as_slice()))
        .filter(|(_, b, _)| !PASSABLE.contains(&b.id.as_str()))
}

/// Could a landing at one house reach the other?
fn within_reach(a: &[Xz], b: &[Xz]) -> bool {
    let low = |ring: &[Xz], k: usize| ring.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
    let high = |ring: &[Xz], k: usize| ring.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
    (0..2).all(|k| low(a, k) <= high(b, k) + 3. && low(b, k) <= high(a, k) + 3.)
}

pub(super) static LOTS: LazyLock<Vec<Lot>> = LazyLock::new(|| {
    let edges = city::door_edges();
    let lots = CITY.buildings.iter().filter_map(|building| {
        // The cathedral has its own builder and floor.
        if building.id == "named_lanthorn" {
            return None;
        }
        let node = NAV.door(&building.id)?.node;
        let door = *CUTS.get(&node)?;
        let (base, eave) = city::building_verticals(building);
        let edge = edges.get(&building.id).copied();
        let facade = city::plan_facade_openings(building, edge, base, eave);
        let mut windows = Vec::new();
        for (edge, wall) in facade.iter().enumerate() {
            for o in wall {
                let most = o.min_y() - base - BELOW_WINDOW;
                if matches!(o.kind, OpeningKind::Window { .. }) && most < BLIND_WALL {
                    let stretch = [-0.5, 0.5].map(|side| f64::from(o.along + o.width * side));
                    windows.push((edge, stretch, f64::from(most)));
                }
            }
        }
        let (.., own) = solid().find(|(_, b, _)| b.id == building.id)?;
        Some(Lot {
            building,
            door,
            node,
            clear: vec![f64::from(BLIND_WALL); facade.len()],
            windows,
            ids: (10..).take(facade.len()).collect(),
            shown: Vec::new(),
            facing: solid()
                .filter(|(_, b, ring)| b.id != building.id && within_reach(own, ring))
                .map(|(.., ring)| ring)
                .collect(),
        })
    });
    lots.collect()
});

impl Lot {
    /// The same lot after the changes agreed for proposal A.
    pub fn rebuilt(&self) -> Self {
        let mut lot = self.clone();
        for &change in changes(&self.building.id) {
            match change {
                Change::NoWindow { edge, along } => {
                    let count = lot.windows.len();
                    lot.windows
                        .retain(|w| w.0 != edge || along < w.1[0] || along > w.1[1]);
                    assert_eq!(lot.windows.len() + 1, count, "{}", self.building.id);
                }
                Change::StoneWall { edge, ground } => {
                    lot.windows.retain(|w| w.0 != edge);
                    lot.clear[edge] = ground;
                }
                Change::TallDoor(drop) => {
                    lot.door.bottom -= drop;
                    lot.door.height += drop;
                }
                Change::Drain { .. } => {}
            }
        }
        lot
    }

    /// The house at its place in the table.
    pub fn seated(
        &self,
        place: Place,
        terrain: Terrain,
    ) -> Result<FoundationPlan, FoundationError> {
        let (base, eave) = city::building_verticals(self.building);
        let approaches: Vec<_> = NAV.adjacency()[self.node]
            .iter()
            .map(|edge| Approach {
                target: stop(edge.to),
                way: Way::Street,
                local_rise: 0.,
            })
            .collect();
        let access = Access {
            blend_m: BLEND_M,
            stop: Some(stop(self.node)),
            approaches: &approaches,
            ..entrance(StreetDoor {
                local_rise: (place.landing - f64::from(self.door.bottom)) as f32,
                ..self.door
            })
        };
        let walls: Vec<_> = self
            .clear
            .iter()
            .zip(&self.ids)
            .map(|(&max_local_y, &id)| Wall::Ground {
                boundary: BoundaryKey { support: ROAD, id },
                solid: HOUSE,
                max_local_y,
            })
            .collect();
        let mut house = plan(
            &HouseInput {
                building: &self.building.id,
                polygon: &self.building.polygon,
                shell: [base, eave],
                datum: Datum::Fixed(place.floor),
                walls: &walls,
                accesses: &[access],
                ..house()
            },
            |q| terrain.sample(q),
        )?;
        for &(edge, along, most) in &self.windows {
            house.keep_below(edge, along, most)?;
        }
        for ring in &self.facing {
            house.end_landings_at(ring)?;
        }
        for (edge, stretches) in &self.shown {
            house.show_wall(*edge, stretches)?;
        }
        Ok(house)
    }
}

/// The regional ground less the agreed drains. The gradient is the terrain's.
pub(super) fn drained(terrain: Terrain, drains: &[Drain], q: Xz) -> Option<[f64; 3]> {
    let [h, x, z] = terrain.sample(q)?;
    Some([h - drains.iter().map(|d| d.at(q)).sum::<f64>(), x, z])
}

/// The one ground of a city, without any height. The river side is straight. Between the
/// walls of the terraced city it has no trial steps.
pub(super) fn street_ground(profile: GroundProfile, steps: Option<Stairs>) -> StreetGround {
    let ramps = std::array::from_fn(|i| SupportId(900 + i as u32));
    match steps {
        _ if profile == GroundProfile::City => StreetGround::terraced(&CITY, ROAD, ramps, &[]),
        Some(which) => StreetGround::with_steps(&CITY, ROAD, ramps, &[], which, STEPS),
        None => StreetGround::new(&CITY, ROAD, ramps, &[]),
    }
    .unwrap_or_else(|e| panic!("{e}"))
}

/// The drains that belong to the agreed rebuilds.
pub(super) fn drains(lots: &[Lot]) -> Vec<Drain> {
    let mut drains = Vec::new();
    for lot in lots {
        for &change in changes(&lot.building.id) {
            drains.extend(Drain::new(&lot.building.polygon, change));
        }
    }
    drains
}

/// Largest gap between the flat landing and the street under the stone.
pub(super) fn under_the_stone(pad: &Pad, s: &street::StreetSurface) -> f64 {
    let door = pad.door.unwrap();
    let mut gap = 0_f64;
    for across in [-0.72, 0., 0.72] {
        for ahead in [0.01, 0.19, 0.37] {
            let q = [
                door.center[0] - door.out[1] * across + door.out[0] * ahead,
                door.center[1] + door.out[0] * across + door.out[1] * ahead,
            ];
            let y = s.point_on(ROAD, q).map_or(f64::INFINITY, |h| h.world_y);
            gap = gap.max((y - pad.world_y).abs());
        }
    }
    gap
}

/// A lowered door reaches the street through the base of its wall. The base
/// must be open between the jambs and closed right beside them, for the five
/// centimetres that the stone is wider. A street builder may divide the wall
/// anywhere, so measure the wall and count no parts.
pub(super) fn open_doorway(p: &FoundationPlan, f: &FoundationFit) -> Result<(), String> {
    if p.pads[0].world_y >= p.shell_world[0] - 1e-6 {
        return Ok(());
    }
    let door = p.pads[0].door.unwrap();
    let jamb = f64::from(door.opening.width) * 0.5;
    let stone = jamb + 0.05;
    let strips = [[-jamb, jamb], [-stone, -jamb], [jamb, stone]];
    let mut base = [0.; 3];
    for face in &f.faces {
        let line = p.boundaries.iter().find(|b| b.key == face.key).unwrap();
        if line.edge != Some(door.opening.edge) {
            continue;
        }
        let [a, b] = face
            .foot
            .map(|v| geometry::cross(door.out, geometry::sub(geometry::xz(v), door.center)));
        for (metres, [from, to]) in base.iter_mut().zip(strips) {
            *metres += (a.max(b).min(to) - a.min(b).max(from)).max(0.);
        }
    }
    let wanted = [0., 0.05, 0.05];
    if base.iter().zip(wanted).all(|(m, w)| (m - w).abs() < 1e-3) {
        return Ok(());
    }
    let [across, left, right] = base;
    Err(format!(
        "doorway: {across:.4} m of base across it, {left:.4} and {right:.4} beside it"
    ))
}

fn lot(id: &str) -> &'static Lot {
    LOTS.iter().find(|lot| lot.building.id == id).unwrap()
}

fn seated(id: &str, terrain: Terrain) -> FoundationPlan {
    let plan = lot(id).seated(terraced()[id], terrain);
    plan.unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_base_across_a_lowered_door_or_missing_beside_it_is_found() {
    let terrain = Terrain::new(GroundProfile::City).unwrap();
    let p = seated("named_old_sluice", terrain);
    let good = finish(&p, &try_street(&p, |q| terrain.sample(q)).unwrap(), &[]).unwrap();
    assert_eq!(open_doorway(&p, &good), Ok(()));

    let door = p.pads[0].door.unwrap();
    let front = p
        .boundaries
        .iter()
        .find(|b| b.edge == Some(door.opening.edge))
        .unwrap();
    let across = |v| geometry::cross(door.out, geometry::sub(geometry::xz(v), door.center));
    let beside: Vec<_> = (0..good.faces.len())
        .filter(|&i| {
            let face = &good.faces[i];
            let [a, b] = face.foot.map(across);
            face.key == front.key && (0.675..0.725).contains(&((a + b) * 0.5).abs())
        })
        .collect();
    assert!(beside.len() >= 2, "{}", beside.len());
    for &i in &beside {
        let mut open = good.clone();
        open.faces.remove(i);
        assert!(open_doorway(&p, &open).is_err());
    }
    // One of the same parts, moved in front of the door.
    let mut face = good.faces[beside[0]].clone();
    let [a, b] = face.foot.map(across);
    let shift = (a + b) * 0.5;
    for v in &mut face.foot {
        v[0] += (door.out[1] * shift) as f32;
        v[2] -= (door.out[0] * shift) as f32;
    }
    let mut shut = good;
    shut.faces.push(face);
    assert!(open_doorway(&p, &shut).is_err());
}

#[test]
fn a_house_pushed_past_its_window_or_its_door_travel_is_refused() {
    let terrain = Terrain::new(GroundProfile::City).unwrap();
    let id = "omb_f0082";
    let good = terraced()[id];
    let result = |by: f64| {
        let place = Place {
            floor: good.floor + by,
            landing: good.landing - by,
        };
        let p = lot(id).seated(place, terrain)?;
        finish(&p, &try_street(&p, |q| terrain.sample(q)).unwrap(), &[])
    };
    assert!(result(0.).is_ok());
    assert_eq!(result(-0.50).unwrap_err().fault, Fault::GroundTooHigh);
    assert_eq!(result(0.30).unwrap_err().fault, Fault::InvalidOpening);
}
