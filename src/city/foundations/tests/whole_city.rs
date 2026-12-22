//! Every ordinary house of the city on its own lot: its windows, its door and the walls
//! that show. delivered.rs has the street that they all stand on.

use super::{
    addresses::try_street,
    city_street::{Lot, lots, terraced_ground},
    table::terraced,
    *,
};
use city::street_ground::{Stairs, StreetGround};

pub(super) static LOTS: LazyLock<Vec<Lot<'static>>> = LazyLock::new(|| lots(&CITY, &NAV));

impl Lot<'_> {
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
        _ if profile == GroundProfile::City => return terraced_ground().clone(),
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

fn lot(id: &str) -> &'static Lot<'static> {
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
