//! The ring as the game builds it, against the shipped city, its navigation and the
//! export of its solids.

mod mechanisms;
mod ring;
mod whole;

use super::*;
use cathedral_sim::{
    NavData,
    terrain::{Profile as Model, Terrain},
};
use std::sync::OnceLock;

const PROFILES: [Model; 2] = [Model::Flat, Model::City];

fn nav() -> &'static NavData {
    static DATA: OnceLock<NavData> = OnceLock::new();
    DATA.get_or_init(|| {
        NavData::from_parts(
            include_str!("../../../assets/world/navigation.json"),
            include_bytes!("../../../assets/world/navigation.bin"),
        )
        .unwrap()
    })
}

fn city() -> &'static CityPlan {
    static DATA: OnceLock<CityPlan> = OnceLock::new();
    DATA.get_or_init(crate::city::plan::load)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.00005, "{a} vs {b}");
}

fn key(part: Part) -> Option<SolidId> {
    Some(SolidId(match part {
        Part::Curtain { edge, run, bay } => {
            10_000 + 1_000_000 * edge as u64 + 1_000 * run as u64 + bay as u64
        }
        Part::Tower(n) => n.into(),
        Part::Flank(g, n) => 100 + 10 * g as u64 + n as u64,
        Part::Store(g) => 200 + g as u64,
        Part::Barrier(g) => 300 + g as u64,
    }))
}

/// The middle of the street through a gate.
fn line(gate: Gate) -> f64 {
    match gate {
        Gate::River => -94.625,
        Gate::Stone => 94.625,
        _ => gate.center()[0],
    }
}

fn request(gate: Gate) -> GateRequest {
    let c = line(gate);
    GateRequest {
        gate,
        lane: (gate != Gate::Reed).then_some([c - 1.312, c + 1.312]),
    }
}

fn input(gates: &[GateRequest], ring: bool) -> WallInput<'_> {
    WallInput {
        city: city(),
        gates,
        ring,
        solid_id: &key,
    }
}

fn prepare(gate: Gate, model: Model) -> WallPlan {
    let terrain = Terrain::new(model).unwrap();
    plan(&input(&[request(gate)], false), |p| terrain.sample(p)).unwrap()
}

fn gate_at(gate: Gate) -> GateFit {
    prepare(gate, Model::Flat).gates[0].place()
}

fn square([x, z]: Xz, r: f64) -> Rect {
    Rect {
        min: [x - r, z - r],
        max: [x + r, z + r],
    }
}

/// What goes straight through a gate in X.
#[derive(Clone, Copy, Debug)]
struct Load {
    z: f64,
    half_width: f64,
    height: f64,
}

fn foot(z: f64) -> Load {
    Load {
        z,
        half_width: 0.352,
        height: 1.804,
    }
}

/// With the companion 0.96 m beside it. The height is a reserve over the horse and
/// what lies on the wagon.
fn wagon(z: f64) -> Load {
    Load {
        z,
        half_width: 1.312,
        height: 2.25,
    }
}

/// Ten metres long, on its own carriage.
fn timber(z: f64) -> Load {
    Load {
        z,
        half_width: 1.2,
        height: 3.8,
    }
}
