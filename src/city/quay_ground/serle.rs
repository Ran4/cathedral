//! The Serle of one whole city: the wharves, the bed and the water, fitted to
//! the ground the host answers for. It replaces the river, the eleven sheds
//! and the floor west of the bank in `build_ground_context`, and all of
//! `build_wharf_cranes`.
//!
//! This is a surface of its own, with a strip of land that only bears the
//! sheds and is never drawn. In the single street build of the city the same
//! `QuayPlan`, `Bed` and `fit` give the same parts.

use super::*;
use crate::city::terrain_mesh as dry;
use crate::city::{CityMaterials, add_surface_quad, spawn_batch};
use crate::controller::CollisionWorld;
use bevy::prelude::{Assets, Commands, Mesh, Vec2, Vec3};

pub(super) const LAND: SupportId = SupportId(42);
pub(super) const BED: SupportId = SupportId(41);
/// Behind the sheds, where the strip of land may end.
const BACK_X: f64 = -380.;
/// A host has the bank if all of it is this close to the height of the decks. One
/// that is fitted to other ground too can miss the height by a fraction of a
/// millimetre.
const OWN_BANK_M: f32 = 0.01;
/// The bank is asked for at points this far apart.
const BANK_STEP_M: f64 = 0.5;
/// The city's own division of its ground takes the numbers below this for
/// patches, edges, links and pads.
const FREE_ID: u32 = 0x4000_0000;
pub(super) const BED_KEYS: BedKeys = BedKeys {
    support: BED,
    land: LAND,
    patch: FREE_ID + 400,
    edge: FREE_ID + 3000,
    link: FREE_ID + 3000,
};

pub(super) fn keys(reach: Reach) -> LandingKeys {
    let n = u32::from(reach.decks()[0]);
    let wood_edge = FREE_ID + 100 + 2 * n;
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

pub(super) fn patch(p: Platform) -> u32 {
    FREE_ID + place(p)
}

fn place(p: Platform) -> u32 {
    match p {
        Platform::Deck(n) => 100 + u32::from(n),
        Platform::Cross(r) => 200 + u32::from(r.decks()[0]),
        Platform::Arm(r) => 300 + u32::from(r.decks()[0]),
    }
}

pub(super) fn border(b: Border) -> u32 {
    let n = match b {
        Border::Neck(n) => 200 + u32::from(n),
        Border::Elbow(r) => 300 + u32::from(r.decks()[0]),
        Border::Bank(r, i) => 400 + u32::from(r.decks()[0]) * 5 + u32::from(i),
        Border::Shed(n, i) => 500 + 3 * u32::from(n) + u32::from(i),
        Border::Berth(n) => 600 + u32::from(n),
        Border::Rim(p, i) => 1000 + 5 * place(p) + u32::from(i),
    };
    FREE_ID + n
}

pub(super) fn solid(part: Part) -> Option<SolidId> {
    // The same part keeps its key in a smaller selection. The boundary IDs
    // of openings are positive and fit in sixteen bits.
    let key = match part {
        Part::Slab(p, panel) => {
            let start = panel
                .start_x
                .map_or(0, |(id, upper)| 2 * u64::from(id) + u64::from(upper));
            let after = u64::from(panel.after_z.unwrap_or(0));
            assert!(start < 65536 && after < 65536);
            (u64::from(place(p)) << 32) | (start << 16) | after
        }
        Part::Beam(p, i) => 1_000_000 + 100 * u64::from(place(p)) + u64::from(i),
        Part::Pile(p, i, j) => {
            2_000_000 + 100 * u64::from(place(p)) + 10 * u64::from(i) + u64::from(j)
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

pub(crate) struct Serle {
    pub surface: StreetSurface,
    pub quay: QuayFit,
    pub(super) tops: dry::TerrainMesh,
}

impl Serle {
    /// Ask for the bare ground, on level terrain too. A bank which is not
    /// exactly at the height of the decks gets it here. The strip of land is
    /// only drawn if the bank of the host is too low somewhere, over its ground.
    pub(in crate::city) fn new(ground: &dyn Fn(Vec2) -> f32) -> Self {
        let landings = Reach::ALL.map(keys);
        let quay = plan(&QuayInput {
            water: WaterRef::SERLE,
            footing_y: -2.175,
            landings: &landings,
            openings: &[],
            spacing_m: 4.,
            patch_id: &|p| Some(patch(p)),
            edge_id: &|b| Some(border(b)),
            solid_id: &solid,
        })
        .unwrap();
        let bed = Bed::new(BED_KEYS);
        let deck = WaterRef::SERLE.deck_y() as f32;
        let [lo, hi] = bed::SHORE_Z;
        let stops = ((hi - lo) / BANK_STEP_M) as u32;
        let off = (0..=stops)
            .map(|i| (lo + BANK_STEP_M * f64::from(i)) as f32)
            .map(|z| (ground(Vec2::new(BANK_X as f32, z)) - deck).abs())
            .fold(0., f32::max);
        let raised = off < OWN_BANK_M;
        let surface = lay(&quay, &bed, ground, off == 0.);
        let sides = quay.sides(&surface).unwrap();
        let view = SurfaceView {
            surface: &surface,
            sides: &sides,
        };
        Self {
            quay: fit(&quay, &view).unwrap(),
            tops: finish(&quay, &bed, &view, raised),
            surface,
        }
    }

    /// What is left is the surface that the player's solver walks on.
    #[allow(dead_code)] // Called from `build_city` in the private picture host.
    pub(in crate::city) fn spawn(
        self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &CityMaterials,
    ) -> StreetSurface {
        let parts = self.quay.batches;
        for (material, data) in [
            (&materials.timber, parts.timber),
            (&materials.dark_wood, parts.dark_wood),
            (&materials.fieldstone, parts.fieldstone),
            (&materials.terracotta, parts.terracotta),
            (&materials.iron, parts.iron),
        ] {
            spawn_batch(commands, meshes, material, data, "Serle wharves");
        }
        for (finish, data) in self.tops.groups {
            let material = finish.handle(materials);
            spawn_batch(commands, meshes, material, data, "Bed of the Serle");
        }
        let WaterRef { bounds, world_y } = self.quay.water;
        let [x0, z0] = bounds.min.map(|v| v as f32);
        let [x1, z1] = bounds.max.map(|v| v as f32);
        let mut water = MeshData::default();
        add_surface_quad(&mut water, x0, x1, z0, z1, world_y as f32, 18.);
        spawn_batch(commands, meshes, &materials.river, water, "The Serle");
        outland::spawn(commands, meshes, materials);
        self.surface
    }

    /// The sheds, the timber and the cranes. The bed is no box: only the
    /// player's solver on `surface` knows it.
    pub(in crate::city) fn add_solids(&self, world: &mut CollisionWorld) {
        for s in &self.quay.solids {
            match &s.footprint {
                Footprint::Box(r) => {
                    let [lo, hi] = [r.min, r.max].map(|p| p.map(|v| v as f32));
                    world.add_box(
                        Vec3::new(lo[0], s.bottom_y, lo[1]),
                        Vec3::new(hi[0], s.top_y, hi[1]),
                    );
                }
                Footprint::Prism(points) => {
                    world.add_convex_prism(points, s.bottom_y, s.top_y);
                }
            }
        }
    }
}

fn lay(quay: &QuayPlan, bed: &Bed, ground: &dyn Fn(Vec2) -> f32, exact: bool) -> StreetSurface {
    let [lo, hi] = bed::SHORE_Z;
    let inland = [[BANK_X, hi], [BACK_X, hi], [BACK_X, lo], [BANK_X, lo]];
    let [low, high] = bed.shore();
    let mut strip = low.clone();
    strip.extend(quay.landings().iter().flat_map(|l| &l.shore));
    strip.extend(high);
    strip.push(EdgeRef::forward(1));
    let seats = bed.flat_pads([1, 2]);
    quay.with_input(|wood| {
        let mut patches = wood.patches.to_vec();
        patches.push(Patch {
            id: 1,
            support: LAND,
            outer: &strip,
            holes: &[],
            profile: Profile::Ground,
            spacing_m: 2.,
        });
        patches.extend(bed.patches());
        let mut edges = wood.edges.to_vec();
        edges.push(Boundary {
            id: 1,
            kind: EdgeKind::Limit,
            xz: &inland,
        });
        edges.extend(bed.edges());
        let land = |p: Xz| {
            let y = ground(Vec2::from_array(p.map(|v| v as f32)));
            Some([f64::from(y), 0., 0.])
        };
        StreetSurface::build_even(
            &StreetInput {
                patches: &patches,
                edges: &edges,
                links: &[wood.links, bed.links()].concat(),
                pads: if exact { &[] } else { &seats },
            },
            |xz| Bed::sample(xz, land),
        )
    })
    .unwrap()
}

/// The bed belongs to the terrain here, with a bank that had to be raised.
/// The timber draws itself.
fn finish(quay: &QuayPlan, bed: &Bed, view: &SurfaceView<'_>, raised: bool) -> dry::TerrainMesh {
    let surface = view.surface;
    let mut patches: Vec<_> = quay
        .platforms()
        .map(|(_, support, patch)| dry::PatchFinish {
            support,
            patch,
            owner: dry::TopOwner::External,
            material: dry::FinishMaterial::Ground,
        })
        .collect();
    patches.push(dry::PatchFinish {
        support: LAND,
        patch: 1,
        owner: if raised {
            dry::TopOwner::External
        } else {
            dry::TopOwner::Terrain
        },
        material: dry::FinishMaterial::Ground,
    });
    patches.extend(
        bed.finishes()
            .map(|(support, patch, material)| dry::PatchFinish {
                support,
                patch,
                owner: dry::TopOwner::Terrain,
                material,
            }),
    );
    let solids: BTreeMap<_, _> = view.sides.iter().map(|s| (s.slot, s.solid.0)).collect();
    let mut edges = Vec::new();
    for chain in surface.boundaries().filter(|c| c.kind != EdgeKind::Seam) {
        for part in &chain.parts {
            let slot = part.forward.or(part.reverse).unwrap();
            let other = surface.edge(slot).unwrap().other;
            if other.is_some_and(|other| other < slot) {
                continue;
            }
            let solid = solids.get(&slot).copied();
            edges.push(dry::EdgeFinish {
                slot,
                owner: if solid.is_some() {
                    dry::EdgeOwner::External
                } else {
                    dry::EdgeOwner::Open
                },
                solid,
            });
        }
    }
    let plan = dry::FinishPlan {
        patches: &patches,
        edges: &edges,
    };
    dry::build(surface, &plan).unwrap()
}
