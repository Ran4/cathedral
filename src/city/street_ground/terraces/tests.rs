//! The ground of the terraced city at its walls, beside the same city without
//! holes for them, which has to fail.
use super::*;
use crate::city::plan;
use bevy::math::Vec2;
use cathedral_sim::terrain::{Profile as Model, Terrain};

const LAND: SupportId = SupportId(3);
/// From the middle of a wall, so 2 cm in front of its face.
const BESIDE_M: f64 = 0.27;

fn supports() -> [SupportId; 7] {
    std::array::from_fn(|i| SupportId(21 + i as u32))
}

fn mesh(ground: &StreetGround) -> StreetSurface {
    let field = Terrain::new(Model::City).unwrap();
    let mesh = ground.build(|p| field.sample(p), &StreetInput::default());
    let mesh = mesh.unwrap();
    eprintln!(
        "T1B_TERRACES patches={} walls={} cuts={} ramps={} {:?}",
        ground.city().areas().len(),
        ground.city().walls().len(),
        ground.city().cuts().len(),
        ground.ramps().len(),
        mesh.stats()
    );
    mesh
}

/// Along every wall, a metre apart: how often there is ground in the middle of
/// it, how often its fall is asked for, and how often that is not the fall
/// between the streets at its two faces.
fn along(walls: &[Quad], ground: &StreetGround, mesh: &StreetSurface) -> [usize; 3] {
    let field = Terrain::new(Model::City).unwrap();
    let asked = |p: Xz| {
        let street = ground.street_y(|p| Some(field.sample(p)?[0]), p).unwrap();
        street + ground.bank_y(p)
    };
    let mut found = [0; 3];
    for [a, b, c, d] in walls {
        let way = [b[0] - a[0], b[1] - a[1]];
        let long = way[0].hypot(way[1]);
        let count = long as usize;
        for i in 0..count {
            let t = (i as f64 + 0.5) / count as f64;
            let middle = [0, 1].map(|k| {
                let (low, up) = (a[k] + (b[k] - a[k]) * t, d[k] + (c[k] - d[k]) * t);
                (low + up) * 0.5
            });
            found[0] += usize::from(mesh.point_on(LAND, middle).is_some());
            let faces = [-BESIDE_M, BESIDE_M].map(|out| {
                let p = [
                    middle[0] - way[1] / long * out,
                    middle[1] + way[0] / long * out,
                ];
                Some((mesh.point_on(LAND, p)?.world_y, asked(p)))
            });
            // A house or another wall can stand at one of them.
            let [Some(low), Some(up)] = faces else {
                continue;
            };
            if up.1 - low.1 >= 0.5 {
                found[1] += 1;
                let missed = (up.0 - low.0) - (up.1 - low.1);
                found[2] += usize::from(missed.abs() > 0.3);
            }
        }
    }
    found
}

#[test]
fn the_street_ends_at_both_faces_of_every_wall() {
    let plan = plan::load();
    let ground = StreetGround::terraced(&plan, LAND, supports(), &[]).unwrap();
    let surface = mesh(&ground);
    let [inside, asked, missed] = along(&ground.walls, &ground, &surface);
    eprintln!("T1B_WALLS inside={inside} asked={asked} missed={missed}");
    // Beside the end of a wall the street still has to make up its mind.
    assert_eq!(inside, 0, "there is ground in a wall");
    assert!(asked > 4_000, "{asked}");
    assert!(missed * 100 < asked, "{missed} of {asked}");

    // The three ramps that are left are no steeper than a street may be.
    let steepest = ground.ramps().iter().map(|ramp| {
        let faces = surface.triangles().iter();
        let faces = faces.filter(|face| face.support == ramp.support());
        let slope = faces.map(|face| {
            let [a, b, c] = face
                .corners
                .map(|i| surface.vertices()[i as usize].map(f64::from));
            let [u, v] = [b, c].map(|p| [0, 1, 2].map(|k| p[k] - a[k]));
            let whole = u[0] * v[2] - u[2] * v[0];
            let along_x = (u[1] * v[2] - u[2] * v[1]) / whole;
            let along_z = (u[0] * v[1] - u[1] * v[0]) / whole;
            along_x.hypot(along_z)
        });
        slope.fold(0.0, f64::max)
    });
    let steepest: Vec<f64> = steepest.collect();
    eprintln!("T1B_RAMPS {steepest:.4?}");
    assert!(steepest.iter().all(|slope| (0.1..0.16).contains(slope)));

    // Control: without holes the ground runs through the walls as a slope.
    let whole = StreetGround::new(&plan, LAND, supports(), &[]).unwrap();
    let [inside, asked, missed] = along(&ground.walls, &whole, &mesh(&whole));
    eprintln!("T1B_NO_WALLS inside={inside} asked={asked} missed={missed}");
    assert!(inside > 4_000, "{inside}");
    assert!(missed * 2 > asked, "{missed} of {asked}");
}

#[test]
fn no_level_place_reaches_into_a_wall() {
    let plan = plan::load();
    let ground = StreetGround::terraced(&plan, LAND, supports(), &[]).unwrap();
    for (level, place) in ground.levels().iter().zip(LEVELS) {
        let left = beside(&ground.walls, level.outline());
        assert!(left.is_none(), "the place at {:?}", place.0);
    }
}

#[test]
fn the_kerb_goes_on_where_a_wall_shuts_an_opening() {
    let plan = plan::load();
    let ground = StreetGround::terraced(&plan, LAND, supports(), &[]).unwrap();
    // All on the west bank, where the houses are below the street.
    let wanted = [
        (CutProp::KerbBreak, 152.9),
        (CutProp::KerbBreak, 141.3),
        (CutProp::WaterStair, -40.0),
        (CutProp::KerbBreak, -45.8),
        (CutProp::WaterStair, -168.0),
        (CutProp::KerbBreak, -203.1),
        (CutProp::WaterStair, -330.0),
    ];
    assert_eq!(
        ground.shut,
        wanted.map(|(prop, z)| (prop, CutBank::West, z))
    );
    assert_eq!(ground.ramps().len(), 3);
    let before = kerb_lines(&plan, &[]);
    let after = kerb_lines(&plan, &ground.shut);
    assert_eq!(before.len(), after.len() + ground.shut.len());
    for run in kerb(&ground.shut) {
        let over =
            |line: &CutKerbRun| line.bank == run.bank && line.z0 < run.z0 && run.z1 < line.z1;
        assert!(after.iter().any(over) && !before.iter().any(over));
    }
}

/// Across a wall a flag would hang from the upper street down to the lower one.
#[test]
fn the_flags_of_the_bank_end_at_the_walls() {
    let plan = plan::load();
    let field = Terrain::new(Model::City).unwrap();
    let mut ground = StreetGround::terraced(&plan, LAND, supports(), &[]).unwrap();
    let hanging = |ground: &StreetGround| {
        let street = |p: Vec2| {
            let level = |p: Xz| Some(field.sample(p)?[0]);
            let p = p.to_array().map(f64::from);
            ground.street_y(level, p).unwrap() as f32
        };
        let flags = cut::cut_stone(&plan, ground, &street).margin;
        let faces = flags.indices.chunks_exact(3);
        let steep = faces.filter(|face| {
            let [a, b, c] = [face[0], face[1], face[2]].map(|i| flags.positions[i as usize]);
            // The sides of a flag are upright and hidden.
            let plan_area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
            let [low, high] =
                [f32::min, f32::max].map(|pick: fn(f32, f32) -> f32| pick(pick(a[1], b[1]), c[1]));
            plan_area.abs() > 1e-4 && high - low > 0.5
        });
        steep.count()
    };
    assert_eq!(hanging(&ground), 0);
    // Control: the same flags whole.
    ground.walls.clear();
    let whole = hanging(&ground);
    eprintln!("T1B_FLAGS whole={whole}");
    assert!(whole > 200, "{whole}");
}
