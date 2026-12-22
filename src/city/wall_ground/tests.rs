//! The harness uses the shipped city, navigation and collision export and the
//! two production builders. No private terrain tables, bake or saved game.

mod crossings;
mod joins;
mod mechanisms;
mod ring;
mod towers;
mod whole;

use super::*;
use cathedral_sim::{
    NavData,
    street_surface::{Boundary, EdgeKind, EdgeRef, Link, LinkId, Patch, Profile, StreetInput},
    terrain::{Profile as Model, Terrain},
};
use std::sync::OnceLock;

const STREET: SupportId = SupportId(42);
const DECK: SupportId = SupportId(5);
const PROFILES: [Model; 3] = [Model::Flat, Model::A, Model::B];
const OPEN: Drive = Drive {
    openness: 1.0,
    bar_lift: 1.0,
    active: false,
};
const SHUT: Drive = Drive {
    openness: 0.0,
    bar_lift: 0.0,
    active: true,
};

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

fn request(gate: Gate) -> GateRequest {
    let c = match gate {
        Gate::River => -94.625,
        Gate::Stone => 94.625,
        _ => gate.center()[0],
    };
    GateRequest {
        gate,
        support: STREET,
        pad_id: gate as u32 + 1,
        blend_m: 5.0,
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

fn closed([a, b, c, d]: [Xz; 4]) -> [Xz; 5] {
    [a, b, c, d, a]
}

fn border(id: u32, xz: &[Xz], kind: EdgeKind) -> Boundary<'_> {
    Boundary { id, xz, kind }
}

fn ground(id: u32, outer: &[EdgeRef], spacing_m: f64) -> Patch<'_> {
    Patch {
        id,
        support: STREET,
        outer,
        holes: &[],
        profile: Profile::Ground,
        spacing_m,
    }
}

/// Real rectangles at the individual gatehouses, with separate holes for
/// the towers. Deliberately reverse every second input chain.
fn around(
    plan: &WallPlan,
    bounds: Rect,
    spacing: f64,
    install_pads: bool,
    sample: impl Fn(Xz) -> Option<[f64; 3]>,
) -> (StreetSurface, Vec<Frontage>) {
    around_polygon(
        plan,
        &closed(bounds.corners()),
        spacing,
        install_pads,
        sample,
    )
}

fn around_polygon(
    plan: &WallPlan,
    outline: &[Xz],
    spacing: f64,
    install_pads: bool,
    sample: impl Fn(Xz) -> Option<[f64; 3]>,
) -> (StreetSurface, Vec<Frontage>) {
    let mut chains = Vec::new();
    let mut hole_ids = Vec::new();
    let mut rows = Vec::new();
    for (i, body) in plan.masonry.iter().enumerate() {
        let id = (i + 2) as u32;
        let reverse = i % 2 == 1;
        let mut polygon = closed(body.outline);
        if reverse {
            polygon.reverse();
        }
        chains.push(polygon);
        hole_ids.push([EdgeRef {
            id,
            reverse: !reverse,
        }]);
        for face in body.faces() {
            let segment = if reverse { 3 - face.edge } else { face.edge };
            rows.push(Frontage {
                face,
                solid: body.solid,
                along: [0., 1.],
                contact: Contact::Street {
                    support: STREET,
                    boundary: id,
                    segment: segment as u32,
                    interval: [0., 1.],
                    reverse,
                },
            });
        }
    }
    let mut edges = vec![border(1, outline, EdgeKind::Limit)];
    for (i, polygon) in chains.iter().enumerate() {
        edges.push(border((i + 2) as u32, polygon, EdgeKind::Wall));
    }
    let holes: Vec<&[EdgeRef]> = hole_ids.iter().map(|ring| ring.as_slice()).collect();
    let pads = if install_pads {
        plan.pads().collect()
    } else {
        Vec::new()
    };
    let street = StreetSurface::build(
        &StreetInput {
            patches: &[Patch {
                holes: &holes,
                ..ground(1, &[EdgeRef::forward(1)], spacing)
            }],
            edges: &edges,
            pads: &pads,
            links: &[],
        },
        sample,
    )
    .unwrap();
    rows.reverse();
    (street, rows)
}

fn district(gate: Gate) -> Rect {
    match gate {
        Gate::River => Rect {
            min: [-383., -140.],
            max: [-324., -49.],
        },
        Gate::Stone => Rect {
            min: [322., 54.],
            max: [370., 133.],
        },
        Gate::Wool => Rect {
            min: [-60., 329.],
            max: [12., 375.],
        },
        Gate::Harne => Rect {
            min: [-26., -483.],
            max: [48., -447.],
        },
        Gate::Reed => Rect {
            min: [-340., -396.],
            max: [-295., -350.],
        },
    }
}

fn approach(gate: Gate, model: Model) -> (WallFit, StreetSurface) {
    let terrain = Terrain::new(model).unwrap();
    let p = prepare(gate, model);
    let (surface, rows) = around(&p, district(gate), 2., true, |xz| terrain.sample(xz));
    let out = fit(
        &p,
        &SurfaceView {
            surface: &surface,
            frontages: &rows,
        },
    )
    .unwrap();
    (out, surface)
}

fn foot(z: f64) -> Envelope {
    Envelope {
        z,
        half_width: 0.352,
        front: 0.352,
        rear: 0.352,
        height: 1.804,
    }
}

/// Allow the companion at 0.96, the 5.55 m trail and the last 1.55 m of
/// wagon. Height is a conservative reserve over the horse and load.
fn load(z: f64) -> Envelope {
    Envelope {
        z,
        half_width: 1.312,
        front: 0.352,
        rear: 7.10,
        height: 2.25,
    }
}
