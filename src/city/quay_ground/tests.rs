//! Build just the two adjacent dry patches for this test. River supplies
//! the towers and the entrance, the street builder owns all tessellation.
//! No hidden tables, cached street or game state.

mod coverage;
mod faults;
mod gate;
mod image;
mod outland;
mod river;
mod sheds;
mod shore;
mod walk;
mod water;

use super::serle::{BED, BED_KEYS, LAND, border, keys, patch, solid};
use super::*;
use crate::city::{CityPlan, terrain_mesh as dry, wall_ground as wall};
use cathedral_sim::{
    NavData,
    street_surface::{ErrorKind, SurfaceError},
    terrain::{Profile as Model, Terrain},
};
use gate::{Gate, Stone};
use std::sync::OnceLock;

const PAIR: Reach = Reach::FiveSix;
const MODELS: [Model; 2] = [Model::City, Model::Flat];
const R: f64 = 0.352;
const HEIGHT: f64 = 1.804;
/// Where the street meets the level ground of River Gate.
const OUTSIDE: [Xz; 2] = [[-366., -96.625], [-366., -92.625]];
const TOWERS: [&str; 2] = ["gate_river_1", "gate_river_2"];
/// The edges of the street around them.
const TOWER_EDGES: [u32; 2] = [7, 8];
const STORE: &str = "the store of River Gate";

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.00005, "{a} vs {b}");
}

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

fn footprints() -> &'static [Vec<Xz>] {
    #[derive(serde::Deserialize)]
    struct Export {
        footprints: Vec<Vec<Xz>>,
    }
    static DATA: OnceLock<Export> = OnceLock::new();
    &DATA
        .get_or_init(|| {
            serde_json::from_str(include_str!(
                "../../../assets/world/collision_footprints.json"
            ))
            .unwrap()
        })
        .footprints
}

fn input(landings: &[LandingKeys]) -> QuayInput<'_> {
    QuayInput {
        water: WaterRef::SERLE,
        footing_y: -2.175,
        landings,
        spacing_m: 4.,
        patch_id: &|p| Some(patch(p)),
        edge_id: &|b| Some(border(b)),
        solid_id: &solid,
    }
}

fn make(reaches: &[Reach]) -> QuayPlan {
    let ids: Vec<_> = reaches.iter().copied().map(keys).collect();
    plan(&input(&ids)).unwrap()
}

/// From the middle of a deck along the wood and between the sheds to the level ground of
/// River Gate.
fn approach(landing: &Landing, deck: u8) -> Vec<Xz> {
    let reach = landing.keys.reach;
    assert!(reach.decks().contains(&deck));
    let z = reach.landing_z();
    let back = SHED_X + 12.;
    let [[x, z0], [_, z1]] = OUTSIDE;
    let gate = [x, (z0 + z1) * 0.5];
    let mut path = vec![[DECK_X, deck_z(deck)], [DECK_X, z], [BANK_X, z]];
    if reach == PAIR {
        path.push([back, z]);
    } else {
        let direct = PAIR.landing_z();
        path.push([-383., z]);
        path.push([
            -383.,
            direct + (gate[1] - direct) * (-383. - back) / (x - back),
        ]);
    }
    path.push(gate);
    path
}

fn city() -> &'static CityPlan {
    static CITY: OnceLock<CityPlan> = OnceLock::new();
    CITY.get_or_init(crate::city::plan::load)
}

#[derive(Clone, Copy, PartialEq)]
enum Edit {
    None,
    NoReturn,
    NoSeat,
    OldBoxHeight,
    ExtraFloor,
    TwoForecourts,
    NoSlope,
}

fn street(
    p: &QuayPlan,
    gate: &Gate,
    model: Model,
    edit: Edit,
) -> Result<StreetSurface, SurfaceError> {
    ground(p, gate, None, model, edit)
}

/// With the river bed the dry strip follows the whole shore.
fn ground(
    p: &QuayPlan,
    gate: &Gate,
    river: Option<&Bed>,
    model: Model,
    edit: Edit,
) -> Result<StreetSurface, SurfaceError> {
    let t = Terrain::new(model).unwrap();
    let plate = gate.plate();
    assert_eq!(plate.min[0], OUTSIDE[0][0]);
    let seat = plate.corners();
    let mut lo = p.landings().first().unwrap().ends[0];
    let mut hi = p.landings().last().unwrap().ends[1];
    if river.is_some() {
        [lo[1], hi[1]] = bed::SHORE_Z;
    }
    let [a, b] = OUTSIDE;
    let left = [a[0], -140.];
    let right = [b[0], -49.];
    let start = [left, a];
    let end = [b, right];
    let north = [hi, [-380., hi[1]], [-380., -49.], right];
    let south = [left, [-380., -140.], [-380., lo[1]], lo];
    let inside = [right, [-324., -49.], [-324., -140.], left];
    let towers = gate.towers.map(|[a, b, c, d]| [a, b, c, d, a]);
    let holes = TOWER_EDGES.map(|id| [EdgeRef::reversed(id)]);
    let holes = holes.each_ref().map(|ring| ring.as_slice());
    let mut forecourt: Vec<_> = p
        .landings()
        .iter()
        .flat_map(|l| l.shore.iter().copied())
        .collect();
    if let Some(river) = river {
        let [low, high] = river.shore();
        forecourt.splice(..0, low.iter().copied());
        forecourt.extend(high);
    }
    let f = EdgeRef::forward;
    let r = EdgeRef::reversed;
    forecourt.extend([f(4), r(3), r(2), r(1), f(5)]);
    // A division of the whole city can end a seam at a corner behind a shed.
    let across = [[SHED_X + 12., deck_z(5) - 13.5], a];
    let mut second = Vec::new();
    if edit == Edit::TwoForecourts {
        let behind = border(Border::Shed(5, 1));
        let k = forecourt.iter().position(|e| e.id == behind).unwrap();
        let end = forecourt.split_off(forecourt.len() - 2);
        second = forecourt.split_off(k);
        second.push(r(10));
        forecourt.push(f(10));
        forecourt.extend(end);
    }
    let inner = [f(1), f(2), f(3), f(6)];
    let obsolete = [
        [-416., -86.],
        [-414., -86.],
        [-414., -85.],
        [-416., -85.],
        [-416., -86.],
    ];
    let floor = [f(9)];

    p.with_input(|wood| {
        let mut edges = wood.edges.to_vec();
        let mut patches = wood.patches.to_vec();
        let mut links = wood.links.to_vec();
        let mut pads = vec![Pad {
            id: 1,
            support: LAND,
            xz: &seat,
            world_y: gate.river.gate.bottom_y.into(),
            blend_m: 5.,
        }];
        if let Some(river) = river {
            patches.extend(river.patches());
            edges.extend(river.edges());
            // One way is left, so both sides still know their partner.
            let kept = |l: &&Link| edit != Edit::NoSlope || l.from == LAND;
            links.extend(river.links().iter().filter(kept));
            if model == Model::Flat {
                pads.extend(river.flat_pads([2, 3]));
            }
        } else if model == Model::Flat && edit != Edit::NoSeat {
            let mut bank = p.flat_pads(|_| 2);
            assert_eq!(bank.len(), 1);
            if edit == Edit::OldBoxHeight {
                bank[0].world_y = f64::from(0.18_f32 + 0.35 / 2.);
            }
            pads.extend(bank);
        }
        for (i, xz) in [start.as_slice(), &OUTSIDE, &end, &north, &south, &inside]
            .into_iter()
            .enumerate()
        {
            edges.push(Boundary {
                id: i as u32 + 1,
                xz,
                kind: if i < 3 {
                    EdgeKind::Seam
                } else {
                    EdgeKind::Limit
                },
            });
        }
        for (id, xz) in TOWER_EDGES.into_iter().zip(&towers) {
            edges.push(Boundary {
                id,
                xz,
                kind: EdgeKind::Wall,
            });
        }
        patches.push(Patch {
            id: 1,
            support: LAND,
            outer: &forecourt,
            holes: &[],
            profile: Profile::Ground,
            spacing_m: if river.is_some() { 2. } else { 1.75 },
        });
        patches.push(Patch {
            id: 2,
            support: LAND,
            outer: &inner,
            holes: &holes,
            profile: Profile::Ground,
            spacing_m: 2.,
        });
        if edit == Edit::TwoForecourts {
            edges.push(Boundary {
                id: 10,
                xz: &across,
                kind: EdgeKind::Seam,
            });
            patches.push(Patch {
                id: 4,
                support: LAND,
                outer: &second,
                holes: &[],
                profile: Profile::Ground,
                spacing_m: 1.75,
            });
        }
        if edit == Edit::NoReturn {
            links.retain(|l| l.id != keys(PAIR).aboard);
        }
        if edit == Edit::ExtraFloor {
            edges.push(Boundary {
                id: 9,
                xz: &obsolete,
                kind: EdgeKind::Limit,
            });
            patches.push(Patch {
                id: 3,
                support: LAND,
                outer: &floor,
                holes: &[],
                profile: Profile::Level { world_y: 0. },
                spacing_m: 1.,
            });
        }
        let input = StreetInput {
            patches: &patches,
            edges: &edges,
            pads: &pads,
            links: &links,
        };
        let land = |xz: Xz| {
            assert!(xz[0] >= -402.5, "sample beyond the bank {xz:?}");
            t.sample(xz)
        };
        if river.is_some() {
            // As for the whole city.
            StreetSurface::build_even(&input, |xz| Bed::sample(xz, land))
        } else {
            StreetSurface::build(&input, land)
        }
    })
}

struct Scene {
    plan: QuayPlan,
    bed: Option<Bed>,
    surface: StreetSurface,
    sides: Vec<Side>,
    quay: QuayFit,
    gate: wall::Barrier,
    stones: Vec<Stone>,
}

impl Scene {
    fn new(model: Model, reaches: &[Reach]) -> Self {
        Self::build(model, reaches, None)
    }

    fn build(model: Model, reaches: &[Reach], bed: Option<Bed>) -> Self {
        let gate = Gate::new(model);
        let plan = make(reaches);
        let surface = ground(&plan, &gate, bed.as_ref(), model, Edit::None).unwrap();
        let stones = gate.stones(&surface);
        let mut sides = plan.sides(&surface).unwrap();
        sides.reverse();
        let quay = fit(
            &plan,
            &SurfaceView {
                surface: &surface,
                sides: &sides,
            },
        )
        .unwrap();
        Self {
            plan,
            bed,
            surface,
            sides,
            quay,
            gate: gate.river.gate,
            stones,
        }
    }

    fn landing(&self, n: u8) -> &Landing {
        self.plan
            .landings()
            .iter()
            .find(|l| l.keys.reach.decks().contains(&n))
            .unwrap()
    }

    fn route(&self, n: u8) -> Vec<Xz> {
        let mut v = approach(self.landing(n), n);
        v.extend([nav().node_xz(28), nav().node_xz(29)]);
        v
    }

    fn solid(&self, part: Part) -> &Solid {
        self.quay.solids.iter().find(|s| s.part == part).unwrap()
    }
}

// Reuse the read-only delivery within this test binary.
fn scene(model: Model, all: bool) -> &'static Scene {
    static DATA: [[OnceLock<Scene>; 2]; 2] = [const { [const { OnceLock::new() }; 2] }; 2];
    let i = MODELS.iter().position(|&m| m == model).unwrap();
    let reaches: &[Reach] = if all { &Reach::ALL } else { &[PAIR] };
    DATA[i][usize::from(all)].get_or_init(|| Scene::new(model, reaches))
}
