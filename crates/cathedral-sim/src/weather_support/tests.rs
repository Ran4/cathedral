//! Small, deterministic cuts in delivered coordinates. No plan, save, GPU,
//! generated city or external table is needed by these tests.

use super::*;

mod bellfoot;
mod columns;
mod gallery;
mod gates;
mod index;
mod light;
mod waiting;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Level(u32);

const GROUND: Level = Level(1);
const DECK: Level = Level(2);
const STONE: u32 = 1;
const TIMBER: u32 = 2;
const SLATE: u32 = 3;
const TILE: u32 = 4;
const CANVAS: u32 = 5;
const ROAD: u32 = 6;
const DOWN: Point = [0., -40., 0.];

fn bounds(x0: f64, x1: f64, z0: f64, z1: f64) -> Bounds {
    Bounds {
        lo: [x0, z0],
        hi: [x1, z1],
    }
}

fn required(_: Xz) -> Column<Level> {
    Column::Required(GROUND)
}

fn input<'a>(bounds: Bounds, fixed: &'a [Mesh<'a, Level>]) -> CoverInput<'a, Level> {
    CoverInput {
        revision: 43,
        bounds,
        supports: &[GROUND, DECK],
        street: None,
        fixed,
        openings: &[],
        column: &required,
    }
}

fn f32_y(y: f64) -> f64 {
    f64::from(y as f32)
}
fn close(actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "got {actual:.12}, expected {expected:.12} within {tol}"
    );
}

#[derive(Default, Clone)]
struct Shape {
    vertices: Vec<[f32; 3]>,
    triangles: Vec<Triangle<Level>>,
}

impl Shape {
    fn mesh(&self, source: u32) -> Mesh<'_, Level> {
        Mesh {
            source,
            vertices: &self.vertices,
            triangles: &self.triangles,
        }
    }

    fn quad(&mut self, points: [Point; 4], receiver: Receiver<Level>, material: u32, roles: Roles) {
        let first = self.vertices.len() as u32;
        self.vertices.extend(points.map(|v| v.map(|x| x as f32)));
        let patch = self.triangles.len() as u32;
        for corners in [[0, 1, 2], [0, 2, 3]] {
            self.triangles.push(Triangle {
                corners: corners.map(|i| i + first),
                receiver,
                patch,
                material,
                roles,
                edges: [None; 3],
            });
        }
    }

    fn plate(&mut self, r: Bounds, y: f64, receiver: Receiver<Level>, material: u32, roles: Roles) {
        let [a, b] = r.lo;
        let [c, d] = r.hi;
        let mut points = [[a, y, b], [a, y, d], [c, y, d], [c, y, b]];
        if roles == Roles::SOFFIT {
            points.reverse();
        }
        self.quad(points, receiver, material, roles);
    }

    fn floor(r: Bounds, y: f64) -> Self {
        let mut shape = Self::default();
        shape.plate(r, y, Receiver::Support(GROUND), ROAD, Roles::TOP);
        shape
    }
}

fn sky(p: Xz, top: f64, end: f64) -> Drop {
    Drop {
        from: [p[0], top, p[1]],
        to: [p[0], end, p[1]],
        origin: Origin::Sky,
    }
}

fn vertical(index: &CoverIndex<Level>, frame: &Frame<'_, Level>, p: Xz) -> Hit<Level> {
    match index.fall(frame, sky(p, 100., -20.)).unwrap() {
        Fall::Hit(hit) => hit,
        other => panic!("expected a rain receiver at {p:?}, got {other:?}"),
    }
}

fn eye(p: Xz, level: Level, y: f64) -> Probe<Level> {
    let y = f32_y(y);
    Probe {
        point: [p[0], y + 1.552, p[1]],
        contact: Some(Contact {
            support: level,
            point: [p[0], y, p[1]],
        }),
    }
}

fn body(p: Xz, level: Level, y: f64) -> WaitingBody<Level> {
    let y = f32_y(y);
    WaitingBody {
        contact: Contact {
            support: level,
            point: [p[0], y, p[1]],
        },
        footprint: bounds(p[0] - 0.35, p[0] + 0.35, p[1] - 0.35, p[1] + 0.35),
        bottom_y: y + 0.002,
        top_y: y + 1.802,
    }
}
