//! Small, deterministic surveys for the integrated test runner. The caller
//! supplies geometry in the same precision as the final mesh. The independent
//! point query below uses barycentric areas rather than the walker's planes.

use super::*;
use crate::nav::local_tests::surface as grid;
use std::sync::OnceLock;

type Pose = super::Pose<u32>;
type Leg = super::Leg<u32, u32>;
type Kind = super::Kind<u32>;
type Scene<'a> = super::Scene<'a, u32, u32>;
type Triangle = super::Triangle<u32, u32>;
type Edge = super::Edge<u32>;

mod advance;
mod clearance;
mod crossings;
mod cut;
mod residents;
mod stops;
mod streets;
mod tallage;

const NAVIGATION: &str = include_str!("../../../../../assets/world/navigation.json");
const CELLS: &[u8] = include_bytes!("../../../../../assets/world/navigation.bin");
const FOOTPRINTS: &str = include_str!("../../../../../assets/world/collision_footprints.json");
const ROOMS: &str = include_str!("../../../../../assets/world/rooms.json");
const ROUNDS: &str = include_str!("../../../../../assets/world/rounds.json");
const HOMES: &str = include_str!("../../../../../assets/world/homes.json");

fn nav() -> &'static NavData {
    static CITY: OnceLock<NavData> = OnceLock::new();
    CITY.get_or_init(|| NavData::from_parts(NAVIGATION, CELLS).unwrap())
}

fn footprints() -> &'static [Vec<[f64; 2]>] {
    #[derive(serde::Deserialize)]
    struct Doc {
        footprints: Vec<Vec<[f64; 2]>>,
    }
    static DOC: OnceLock<Doc> = OnceLock::new();
    &DOC.get_or_init(|| serde_json::from_str(FOOTPRINTS).unwrap())
        .footprints
}

fn block(id: u32, min: [f64; 3], max: [f64; 3]) -> Solid {
    Solid::from_box(id, Vec3::from_array(min), Vec3::from_array(max)).unwrap()
}

fn near(a: f64, b: f64, tolerance: f64) {
    assert!(
        (a - b).abs() <= tolerance,
        "{a} vs {b}, tolerance {tolerance}"
    );
}

fn leg(from: Pose, to: Pose, kind: Kind) -> Leg {
    Leg { from, to, kind }
}

fn street(scene: &Scene<'_>, from: [f64; 2], to: [f64; 2]) -> Leg {
    leg(
        scene.pose(1, from).unwrap(),
        scene.pose(1, to).unwrap(),
        Kind::Street,
    )
}

fn nodes(scene: &Scene<'_>, a: usize, b: usize) -> Leg {
    street(scene, scene.nav.node_xz(a), scene.nav.node_xz(b))
}

#[derive(Default)]
struct Tiles(Vec<Triangle>);

impl Surface<u32, u32> for Tiles {
    fn point_on(&self, support: u32, at: [f64; 2]) -> Option<Hit> {
        let p = DVec2::from_array(at);
        self.0.iter().enumerate().find_map(|(id, tri)| {
            if tri.support != support {
                return None;
            }
            let [a, b, c] = tri.corners.map(|[x, _, z]| DVec2::new(x.into(), z.into()));
            let twice = (b - a).perp_dot(c - a);
            let u = (b - p).perp_dot(c - p) / twice;
            let v = (c - p).perp_dot(a - p) / twice;
            let w = (a - p).perp_dot(b - p) / twice;
            if [u, v, w].iter().any(|&r| !r.is_finite() || r < -1e-13) {
                return None;
            }
            let [ya, yb, yc] = tri.corners.map(|q| f64::from(q[1]));
            Some(Hit {
                triangle: id as u32,
                world_y: ya + v * (yb - ya) + w * (yc - ya),
            })
        })
    }

    fn triangle(&self, id: u32) -> Option<Triangle> {
        self.0.get(id as usize).copied()
    }
}

// Rectangles have diagonal bottom left to top right. Index the outside
// edges by physical side to avoid invisible assumptions about corner ties.
#[derive(Clone, Copy)]
struct Tile {
    left: EdgeSlot,
    top: EdgeSlot,
    right: EdgeSlot,
    bottom: EdgeSlot,
}

impl Tiles {
    fn rect(
        &mut self,
        support: u32,
        mask: Mask,
        [x, end]: [f32; 2],
        [z, far]: [f32; 2],
        y: impl Fn(f32, f32) -> f32,
    ) -> Tile {
        let [a, b, c, d] = [[x, z], [x, far], [end, far], [end, z]].map(|[u, v]| [u, y(u, v), v]);
        let id = self.0.len() as u32;
        let slot = |triangle, edge| EdgeSlot { triangle, edge };
        for (corners, other) in [([a, b, c], id + 1), ([c, d, a], id)] {
            self.0.push(Triangle {
                corners,
                support,
                mask,
                edges: [Edge::Boundary, Edge::Boundary, Edge::Seam(slot(other, 2))],
            });
        }
        Tile {
            left: slot(id, 0),
            top: slot(id, 1),
            right: slot(id + 1, 0),
            bottom: slot(id + 1, 1),
        }
    }

    fn set(&mut self, slot: EdgeSlot, edge: Edge) {
        self.0[slot.triangle as usize].edges[slot.edge as usize] = edge;
    }

    fn join(&mut self, a: EdgeSlot, b: EdgeSlot) {
        self.set(a, Edge::Seam(b));
        self.set(b, Edge::Seam(a));
    }

    fn portal(&mut self, a: EdgeSlot, b: EdgeSlot, outward: u32, back: Option<u32>) {
        self.set(
            a,
            Edge::Portal {
                other: b,
                outgoing: Some(outward),
            },
        );
        self.set(
            b,
            Edge::Portal {
                other: a,
                outgoing: back,
            },
        );
    }

    fn step(&mut self, a: EdgeSlot, b: EdgeSlot, tread: Option<u32>) {
        self.set(
            a,
            Edge::Step {
                other: b,
                outgoing: Some(11),
                tread,
            },
        );
        self.set(
            b,
            Edge::Step {
                other: a,
                outgoing: Some(12),
                tread,
            },
        );
    }

    fn strip(knots: &[(f32, f32)], z: [f32; 2]) -> Self {
        let mut tiles = Self::default();
        let mut previous = None;
        for pair in knots.windows(2) {
            let ((x, y), (end, high)) = (pair[0], pair[1]);
            let tile = tiles.rect(
                1,
                Mask::Street,
                [x, end],
                z,
                |u, _| if u == x { y } else { high },
            );
            if let Some(right) = previous {
                tiles.join(right, tile.left);
            }
            previous = Some(tile.right);
        }
        tiles
    }

    fn level(y: f32) -> Self {
        Self::strip(&[(-400., y), (400., y)], [-490., 390.])
    }

    fn scene<'a>(&'a self, nav: &'a NavData) -> Scene<'a> {
        Scene {
            nav,
            surface: self,
            fixed: &[],
            active: &[],
        }
    }
}

// Small test domains use the real delivery code. Their rectangular limits
// and spacing are not claims about the final outline of a street.
use crate::street_surface as mesh;
use crate::terrain::{Profile, Terrain};

type Survey<'a> = super::Scene<'a>;
type Position = super::Pose;
type Journey = super::Leg;
type Travel = super::Kind;
const ROAD: SupportId = SupportId(10);
const PROFILES: [Profile; 3] = [Profile::A, Profile::B, Profile::Flat];

fn terrain_mesh(
    terrain: Terrain,
    [x, end]: [f64; 2],
    [z, far]: [f64; 2],
    spacing_m: f64,
    pads: &[mesh::Pad<'_>],
) -> mesh::StreetSurface {
    let border = [[x, z], [end, z], [end, far], [x, far], [x, z]];
    mesh::StreetSurface::build(
        &mesh::StreetInput {
            patches: &[mesh::Patch {
                id: 1,
                support: ROAD,
                outer: &[mesh::EdgeRef::forward(2)],
                holes: &[],
                profile: mesh::Profile::Ground,
                spacing_m,
            }],
            edges: &[mesh::Boundary {
                id: 2,
                xz: &border,
                kind: mesh::EdgeKind::Limit,
            }],
            pads,
            links: &[],
        },
        |p| terrain.sample(p),
    )
    .unwrap()
}

fn delivery(mesh: &mesh::StreetSurface) -> Delivery<'_> {
    Delivery {
        mesh,
        mask: &|_| Some(Mask::Street),
        tread: &|_| None,
    }
}

fn survey<'a>(view: &'a Delivery<'_>) -> Survey<'a> {
    Survey {
        nav: nav(),
        surface: view,
        fixed: &[],
        active: &[],
    }
}

fn travel(from: Position, to: Position, kind: Travel) -> Journey {
    Journey { from, to, kind }
}

fn marked(scene: &Survey<'_>, point: Vec3) -> Position {
    scene.pose(ROAD, xz(point).to_array()).unwrap()
}

fn city_node(scene: &Survey<'_>, node: usize) -> Position {
    scene.pose(ROAD, scene.nav.node_xz(node)).unwrap()
}
