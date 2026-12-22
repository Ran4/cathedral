//! Build just the two adjacent dry patches for this test. River supplies
//! the towers and the entrance, the street builder owns all tessellation.
//! No hidden tables, cached street or game state.

mod coverage;
mod faults;
mod fixtures;
mod image;
mod river;
mod shore;
mod walk;
mod water;

use super::*;
use crate::city::{CityPlan, terrain_mesh as dry, wall_ground as wall};
use cathedral_sim::{
    NavData,
    street_surface::{ErrorKind, SurfaceError},
    terrain::{Profile as Model, Terrain},
};
use std::sync::OnceLock;

const LAND: SupportId = SupportId(42);
const BED: SupportId = SupportId(41);
const PAIR: Reach = Reach::FiveSix;
const MODELS: [Model; 3] = [Model::A, Model::B, Model::Flat];
const R: f64 = 0.352;
const HEIGHT: f64 = 1.804;
const OUTSIDE: [Xz; 2] = [[-366., -96.625], [-366., -92.625]];
const OPEN: wall::Drive = wall::Drive {
    openness: 1.,
    bar_lift: 1.,
    active: false,
};
const SHUT: wall::Drive = wall::Drive {
    openness: 0.,
    bar_lift: 0.,
    active: true,
};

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

fn keys(reach: Reach) -> LandingKeys {
    let n = u32::from(reach.decks()[0]);
    let wood_edge = 100 + 2 * n;
    LandingKeys {
        reach,
        wood: SupportId(100 + n),
        land: LAND,
        wood_edge,
        land_edge: wood_edge + 1,
        ashore: LinkId(wood_edge),
        aboard: LinkId(wood_edge + 1),
    }
}

fn patch(p: Platform) -> u32 {
    match p {
        Platform::Deck(n) => 100 + u32::from(n),
        Platform::Cross(r) => 200 + u32::from(r.decks()[0]),
        Platform::Arm(r) => 300 + u32::from(r.decks()[0]),
    }
}

fn border(b: Border) -> u32 {
    match b {
        Border::Neck(n) => 200 + u32::from(n),
        Border::Elbow(r) => 300 + u32::from(r.decks()[0]),
        Border::Bank(r, i) => 400 + u32::from(r.decks()[0]) * 5 + u32::from(i),
        Border::Shed(n, i) => 500 + 3 * u32::from(n) + u32::from(i),
        Border::Berth(n) => 600 + u32::from(n),
        Border::Rim(p, i) => 1000 + 5 * patch(p) + u32::from(i),
    }
}

fn solid(part: Part) -> Option<SolidId> {
    // Distinct fixture keys even for the same part in a smaller selection.
    // The test opening IDs are positive and fit in sixteen bits.
    let key = match part {
        Part::Slab(p, panel) => {
            let start = panel
                .start_x
                .map_or(0, |(id, upper)| 2 * u64::from(id) + u64::from(upper));
            let after = u64::from(panel.after_z.unwrap_or(0));
            assert!(start < 65536 && after < 65536);
            (u64::from(patch(p)) << 32) | (start << 16) | after
        }
        Part::Beam(p, i) => 1_000_000 + 100 * u64::from(patch(p)) + u64::from(i),
        Part::Pile(p, i, j) => {
            2_000_000 + 100 * u64::from(patch(p)) + 10 * u64::from(i) + u64::from(j)
        }
        Part::Abutment(r) => 100 + u64::from(r.decks()[0]),
        Part::Bank(r, i) => 200 + 5 * u64::from(r.decks()[0]) + u64::from(i),
        Part::Shed(n) => 300 + u64::from(n),
        Part::Post(n, j) => 400 + 2 * u64::from(n) + u64::from(j),
        Part::CraneBase(i) => 500 + u64::from(i),
        Part::Mast(i) => 600 + u64::from(i),
        Part::Arm(i) => 700 + u64::from(i),
        Part::Chain(i) => 800 + u64::from(i),
    };
    Some(SolidId(key))
}

fn input<'a>(landings: &'a [LandingKeys], openings: &'a [Opening]) -> QuayInput<'a> {
    QuayInput {
        water: WaterRef::SERLE,
        footing_y: -2.175,
        landings,
        openings,
        spacing_m: 4.,
        patch_id: &|p| Some(patch(p)),
        edge_id: &|b| Some(border(b)),
        solid_id: &solid,
    }
}

fn make(reaches: &[Reach], openings: &[Opening]) -> QuayPlan {
    let ids: Vec<_> = reaches.iter().copied().map(keys).collect();
    plan(&input(&ids, openings)).unwrap()
}

fn city() -> &'static CityPlan {
    static CITY: OnceLock<CityPlan> = OnceLock::new();
    CITY.get_or_init(crate::city::plan::load)
}

fn river_plan(model: Model) -> wall::WallPlan {
    let t = Terrain::new(model).unwrap();
    let river = wall::GateRequest {
        gate: wall::Gate::River,
        support: LAND,
        pad_id: 1,
        blend_m: 5.,
        lane: Some([-96.625, -92.625]),
    };
    wall::plan(
        &wall::WallInput {
            city: city(),
            gates: &[river],
            ring: false,
            solid_id: &|part| {
                Some(wall::SolidId(match part {
                    wall::Part::Flank(_, n) => 50_000 + u64::from(n),
                    wall::Part::Store(_) => 50_100,
                    wall::Part::Barrier(_) => 50_101,
                    _ => return None,
                }))
            },
        },
        |p| t.sample(p),
    )
    .unwrap()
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
    w: &wall::WallPlan,
    model: Model,
    edit: Edit,
) -> Result<StreetSurface, SurfaceError> {
    ground(p, w, None, model, edit)
}

/// With the river bed the dry strip follows the whole shore.
fn ground(
    p: &QuayPlan,
    w: &wall::WallPlan,
    river: Option<&Bed>,
    model: Model,
    edit: Edit,
) -> Result<StreetSurface, SurfaceError> {
    let t = Terrain::new(model).unwrap();
    let outside = w.gates[0].approaches().unwrap().outside;
    assert_eq!(outside, OUTSIDE);
    let mut lo = p.landings().first().unwrap().ends[0];
    let mut hi = p.landings().last().unwrap().ends[1];
    if river.is_some() {
        [lo[1], hi[1]] = bed::SHORE_Z;
    }
    let [a, b] = outside;
    let left = [a[0], -140.];
    let right = [b[0], -49.];
    let start = [left, a];
    let end = [b, right];
    let north = [hi, [-380., hi[1]], [-380., -49.], right];
    let south = [left, [-380., -140.], [-380., lo[1]], lo];
    let inside = [right, [-324., -49.], [-324., -140.], left];
    let towers: Vec<_> = w
        .masonry
        .iter()
        .map(|m| {
            let [a, b, c, d] = m.outline;
            [a, b, c, d, a]
        })
        .collect();
    assert_eq!(towers.len(), 2);
    let holes: [&[EdgeRef]; 2] = [&[EdgeRef::reversed(7)], &[EdgeRef::reversed(8)]];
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
    let gate = [f(1), f(2), f(3), f(6)];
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
        let mut pads: Vec<_> = w.pads().collect();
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
        for (i, xz) in [start.as_slice(), &outside, &end, &north, &south, &inside]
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
        for (i, xz) in towers.iter().enumerate() {
            edges.push(Boundary {
                id: i as u32 + 7,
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
            outer: &gate,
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

fn gate_fit(w: &wall::WallPlan, surface: &StreetSurface) -> wall::WallFit {
    let mut frontages = Vec::new();
    for (i, tower) in w.masonry.iter().enumerate() {
        for face in tower.faces() {
            frontages.push(wall::Frontage {
                face,
                solid: tower.solid,
                along: [0., 1.],
                contact: wall::Contact::Street {
                    support: LAND,
                    boundary: 7 + i as u32,
                    segment: u32::from(face.edge),
                    interval: [0., 1.],
                    reverse: false,
                },
            });
        }
    }
    wall::fit(
        w,
        &wall::SurfaceView {
            surface,
            frontages: &frontages,
        },
    )
    .unwrap()
}

struct Scene {
    plan: QuayPlan,
    bed: Option<Bed>,
    surface: StreetSurface,
    sides: Vec<Side>,
    quay: QuayFit,
    wall: wall::WallFit,
    outside: [Xz; 2],
}

impl Scene {
    fn new(model: Model, reaches: &[Reach], openings: &[Opening]) -> Self {
        Self::build(model, reaches, openings, None)
    }

    fn build(model: Model, reaches: &[Reach], openings: &[Opening], bed: Option<Bed>) -> Self {
        let w = river_plan(model);
        let outside = w.gates[0].approaches().unwrap().outside;
        let plan = make(reaches, openings);
        let surface = ground(&plan, &w, bed.as_ref(), model, Edit::None).unwrap();
        let wall = gate_fit(&w, &surface);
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
            wall,
            outside,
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
        let mut v = self.landing(n).approach(n, self.outside).unwrap();
        v.extend([nav().node_xz(28), nav().node_xz(29)]);
        v
    }

    fn solid(&self, part: Part) -> &Solid {
        self.quay.solids.iter().find(|s| s.part == part).unwrap()
    }

    fn fixture(&self, anchor: Anchor) -> &Fixture {
        self.quay
            .fixtures
            .iter()
            .find(|s| s.anchor == anchor)
            .unwrap()
    }
}

// Reuse the read-only delivery within this test binary.
fn scene(model: Model, all: bool) -> &'static Scene {
    static DATA: [OnceLock<Scene>; 6] = [const { OnceLock::new() }; 6];
    let i = match model {
        Model::A => 0,
        Model::B => 1,
        Model::Flat => 2,
    };
    let reaches: &[Reach] = if all { &Reach::ALL } else { &[PAIR] };
    DATA[i + 3 * usize::from(all)].get_or_init(|| Scene::new(model, reaches, &[]))
}
