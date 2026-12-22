use super::*;
use crate::{NavData, Vec3};
use std::sync::OnceLock;

mod airspace;
mod bracken;
mod cats;
mod food;
mod hen;
mod paws;
mod pigeons;
mod raven;
mod routes;
mod street_animals;
mod swallows;

const KEY: SampleKey = SampleKey {
    model: 45,
    load: 7,
    animal: 9,
    sequence: 101,
};
const NORTH: Xz = [1., 0.];
const EAST: Xz = [0., -1.];
const UP: Xyz = [0., 1., 0.];
const STREET: u32 = 1;
const ABOVE: u32 = 2;

fn near(a: f64, b: f64, error: f64) {
    assert!(
        (a - b).abs() <= error,
        "{a} differs from {b} by more than {error}"
    );
}

fn flight(curve: Curve, body: Body<'_>) -> Flight<'_, u32> {
    Flight {
        key: KEY,
        index: 4,
        curve,
        ends: [End::Free; 2],
        forward: EAST,
        turn_rad: 0.,
        body,
        fraction: 0.5,
    }
}

const BIRD: Body<'static> = Body {
    scale: 1.,
    parts: &[
        Part {
            id: 1,
            min: [-0.05, 0., -0.12],
            max: [0.05, 0.22, 0.12],
        },
        Part {
            id: 2,
            min: [-0.42, 0.08, -0.05],
            max: [-0.04, 0.19, 0.08],
        },
        Part {
            id: 3,
            min: [0.04, 0.08, -0.05],
            max: [0.42, 0.19, 0.08],
        },
    ],
};

fn nav() -> &'static NavData {
    static DATA: OnceLock<NavData> = OnceLock::new();
    DATA.get_or_init(|| {
        NavData::from_parts(
            include_str!("../../../../assets/world/navigation.json"),
            include_bytes!("../../../../assets/world/navigation.bin"),
        )
        .unwrap()
    })
}

fn mark(support: u32, xz: Xz) -> Mark<u32> {
    Mark { support, xz }
}

fn hit(support: u32, xz: Xz, y: f64) -> Hit<u32> {
    Hit {
        support,
        at: WorldPoint::new(xz, y),
        triangle: 1,
        normal: UP,
    }
}

fn located(support: u32, xz: Xz, y: f64, height: f64) -> Located<u32> {
    Located {
        floor: hit(support, xz, y),
        at: WorldPoint::new(xz, y + height),
    }
}

fn fixture(owner: u32, kind: Kind, at: WorldPoint) -> Anchor {
    Anchor {
        key: AnchorKey {
            owner,
            part: 2,
            outlet: 1,
        },
        kind,
        at,
        normal: UP,
    }
}

fn rectangle([x, z]: Xz, [u, v]: Xz) -> [Xz; 4] {
    [[x, z], [x, v], [u, v], [u, z]]
}

fn solid(id: u32, footprint: &[Xz], lo: f64, hi: f64) -> Solid<'_> {
    Solid {
        id,
        footprint,
        top: Plane::level(hi),
        lower: Lower::Underside(Plane::level(lo)),
    }
}

fn earth(id: u32, footprint: &[Xz], y: f64) -> Solid<'_> {
    Solid {
        id,
        footprint,
        top: Plane::level(y),
        lower: Lower::Earth,
    }
}

/// Explicitly surveyed point readings, including measured terrain
/// counterexamples. These provide contact data, never a traversable face.
struct Readings<'a>(&'a [Hit<u32>]);

impl Surface<u32> for Readings<'_> {
    fn point_on(&self, s: u32, p: Xz) -> Option<Hit<u32>> {
        self.0
            .iter()
            .find(|h| h.support == s && (0..2).all(|i| (h.at.xz[i] - p[i]).abs() < 1e-8))
            .map(|&h| Hit {
                at: WorldPoint::new(p, h.at.world_y),
                ..h
            })
    }
    fn visit_bounds(&self, _: u32, _: Xz, _: Xz, _: &mut dyn FnMut(Triangle<u32>)) {
        panic!("point readings do not prove a continuous street");
    }
}

struct Yard<'a> {
    faces: Vec<Triangle<u32>>,
    volumes: Vec<Solid<'a>>,
    known: bool,
    seam: bool,
    links: Vec<(u32, u32, u32, Xz, Join)>,
    street_mask: bool,
}

impl Default for Yard<'_> {
    fn default() -> Self {
        Self {
            faces: vec![],
            volumes: vec![],
            known: true,
            seam: true,
            links: vec![],
            street_mask: false,
        }
    }
}

impl Yard<'_> {
    fn patch(&mut self, s: u32, lo: Xz, hi: Xz, height: impl Fn(Xz) -> f64) {
        let [a, b, c, d] = rectangle(lo, hi).map(|p| [p[0] as f32, height(p) as f32, p[1] as f32]);
        for vertices in [[a, b, c], [a, c, d]] {
            let id = self.faces.len() as u32 + 1;
            self.faces.push(Triangle {
                support: s,
                id,
                vertices,
            });
        }
    }

    fn flat(y: f64) -> Self {
        let mut scene = Self::default();
        scene.patch(STREET, [-8., -8.], [8., 8.], |_| y);
        scene
    }
}

impl Surface<u32> for Yard<'_> {
    fn point_on(&self, s: u32, p: Xz) -> Option<Hit<u32>> {
        for t in self.faces.iter().filter(|t| t.support == s) {
            let [a, b, c] = t.vertices.map(|xyz| Vec3::from_array(xyz.map(f64::from)));
            let v = Vec3::new(p[0], 0., p[1]);
            if [(a, b), (b, c), (c, a)]
                .into_iter()
                .any(|(i, j)| (j - i).cross(v - i).y < 0.)
            {
                continue;
            }
            let n = (b - a).cross(c - a).normalize();
            let y = a.y - ((p[0] - a.x) * n.x + (p[1] - a.z) * n.z) / n.y;
            return Some(Hit {
                support: s,
                triangle: t.id,
                at: WorldPoint::new(p, y),
                normal: n.to_array(),
            });
        }
        None
    }

    fn visit_bounds(&self, s: u32, _: Xz, _: Xz, visit: &mut dyn FnMut(Triangle<u32>)) {
        for &face in &self.faces {
            if face.support == s {
                visit(face);
            }
        }
    }
}

impl Space for Yard<'_> {
    fn visit_solids(&self, bounds: Bounds, visit: &mut dyn FnMut(Solid<'_>)) -> Coverage {
        for &v in &self.volumes {
            let outside = (0..2).any(|i| {
                v.footprint.iter().all(|p| p[i] < bounds.lo[i])
                    || v.footprint.iter().all(|p| p[i] > bounds.hi[i])
            });
            if !outside {
                visit(v);
            }
        }
        if self.known {
            Coverage::Complete
        } else {
            Coverage::Unknown
        }
    }
}

impl Scene<u32, u32> for Yard<'_> {
    fn mask_clear(&self, s: u32, a: Xz, b: Xz) -> bool {
        let at = |[x, z]: Xz| Vec3::new(x, crate::WALK_Y, z);
        !self.street_mask || s != STREET || nav().segment_walkable_exact(at(a), at(b))
    }
    fn seam(&self, _: u32, _: u32, _: u32, _: Xz) -> bool {
        self.seam
    }

    fn link(&self, id: u32, from: u32, to: u32, p: Xz, _: Xz) -> Option<Join> {
        self.links
            .iter()
            .find(|&&(k, s, d, xz, _)| (k, s, d, xz) == (id, from, to, p))
            .map(|l| l.4)
    }
}

fn leg(index: usize, xz: Xz) -> Leg<'static, u32, u32> {
    Leg {
        index,
        to: mark(STREET, xz),
        forward: NORTH,
        crossings: &[],
    }
}

fn track<'a>(start: Xz, legs: &'a [Leg<'a, u32, u32>]) -> Track<'a, u32, u32> {
    Track {
        key: KEY,
        start: mark(STREET, start),
        forward: NORTH,
        legs,
        limits: Limits::default(),
    }
}

fn foot(id: u32, local: Xz) -> Foot<u32> {
    Foot {
        id,
        on: Footing::Same(local),
        phase: Phase::Plant,
        joint_y: 0.,
        sole_y: 0.,
        reach: None,
    }
}

fn pose<'a>(root: Site<u32>, feet: &'a [Foot<u32>]) -> PoseInput<'a, u32> {
    PoseInput {
        key: KEY,
        root,
        forward: EAST,
        scale: 1.,
        feet,
    }
}
