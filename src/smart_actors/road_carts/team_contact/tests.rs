//! Analytic supports, explicit contact boundaries and a handful of measured
//! route coordinates. No assets, simulator, renderer or external data files.
use super::*;

#[path = "tests/contacts.rs"]
mod contacts;
#[path = "tests/movement.rs"]
mod movement;
#[path = "tests/obstacles.rs"]
mod obstacles;
#[path = "tests/restore.rs"]
mod restore;

type Mark = Knot<u8, u8>;
type Pose = TeamPose<u8>;
type Fault = TeamFault<u8, u8>;
const LOADED: &[CartLoadKind] = &[
    CartLoadKind::GrainSacks,
    CartLoadKind::WoolBales,
    CartLoadKind::ClothBolts,
];

#[derive(Default)]
struct Floor {
    faces: Vec<Face<u8, u8>>,
    portal: Option<Crossing<u8, u8>>,
    block: Option<Part>,
    hide_faces: bool,
    wrong_y: bool,
}

impl Floor {
    fn plane(y: f64, dx: f64, dz: f64) -> Self {
        let mut f = Self::default();
        f.rect(
            1,
            [-410., 410.],
            [-410., 410.],
            |x, z| y + dx * x + dz * z,
            [Edge::Shared; 4],
        );
        f
    }

    fn flat() -> Self {
        Self::plane(0., 0., 0.)
    }

    // Clockwise in XZ. Exterior edges left, far Z, right, near Z.
    fn rect(
        &mut self,
        support: u8,
        [l, r]: Xz,
        [a, b]: Xz,
        y: impl Fn(f64, f64) -> f64,
        edges: [Edge<u8>; 4],
    ) {
        let p = |x, z| [x, y(x, z), z];
        self.quad(support, [p(l, a), p(l, b), p(r, b), p(r, a)], edges);
    }

    fn quad(&mut self, support: u8, [a, b, c, d]: [Xyz; 4], edges: [Edge<u8>; 4]) {
        for (xyz, borders) in [
            ([a, b, c], [edges[0], edges[1], Edge::Shared]),
            ([a, c, d], [Edge::Shared, edges[2], edges[3]]),
        ] {
            self.faces.push(Face {
                support,
                triangle: self.faces.len() as u32,
                xyz,
                edges: borders,
            });
        }
    }
}

impl Contacts<u8, u8> for Floor {
    fn point(&self, support: u8, [x, z]: Xz) -> Option<Hit<u8>> {
        // Independent barycentric height. Pick the lowest face id on seams.
        let mut answer = None;
        for face in &self.faces {
            if support != face.support {
                continue;
            }
            let [a, b, c] = face.xyz.map(DVec3::from);
            let u = xz(b - a);
            let v = xz(c - a);
            let p = DVec2::new(x - a.x, z - a.z);
            let s = p.perp_dot(v) / u.perp_dot(v);
            let t = u.perp_dot(p) / u.perp_dot(v);
            if s >= -1e-12
                && t >= -1e-12
                && s + t <= 1. + 1e-12
                && answer.is_none_or(|h: Hit<u8>| face.triangle < h.triangle)
            {
                let h = a.y + (b.y - a.y) * s + (c.y - a.y) * t;
                answer = Some(Hit {
                    support,
                    triangle: face.triangle,
                    xyz: [x, if self.wrong_y { h + 0.91 } else { h }, z],
                    normal: (b - a).cross(c - a).normalize().to_array(),
                });
            }
        }
        answer
    }

    fn visit(&self, s: u8, lo: Xz, hi: Xz, mut emit: impl FnMut(Face<u8, u8>)) {
        if self.hide_faces {
            return;
        }
        for &face in &self.faces {
            let p = face.xyz.map(|v| xz(v.into()));
            let min = p[0].min(p[1]).min(p[2]);
            let max = p[0].max(p[1]).max(p[2]);
            if face.support == s && max.cmpge(lo.into()).all() && min.cmple(hi.into()).all() {
                emit(face);
            }
        }
    }

    fn passage(&self, r: Request<u8, u8>) -> Result<Span<u8, u8>, Denied<u8>> {
        if self.block == Some(r.part) {
            return Err(Denied {
                triangle: Some(467),
                edge: Some(2),
                link: Some(19),
            });
        }
        let support = if self.portal.is_some() {
            if r.xz[0] < 0. { 1 } else { 2 }
        } else {
            r.anchor.support
        };
        Ok(Span {
            support,
            crossing: self.portal,
        })
    }
}

fn knot(s_m: f64, xz: Xz) -> Mark {
    Mark {
        s_m,
        xz,
        support: 1,
        incoming: None,
    }
}

fn straight(leader: Xz, bearing: Xz, s: f64) -> [Mark; 2] {
    let a = DVec2::from(leader) - DVec2::from(bearing).normalize() * 8.;
    [knot(s - 8., a.to_array()), knot(s, leader)]
}

/// Only for these explicit route examples. Include every bend.
fn trace(path: &[Xz], inward: Xz, station: f64) -> Vec<Mark> {
    let mut out = straight(path[0], inward, 0.).to_vec();
    let mut walked = 0.;
    for segment in path.windows(2) {
        if station <= walked {
            break;
        }
        let a = DVec2::from(segment[0]);
        let b = DVec2::from(segment[1]);
        let length = a.distance(b);
        if station < walked + length {
            out.push(knot(
                station,
                a.lerp(b, (station - walked) / length).to_array(),
            ));
            return out;
        }
        walked += length;
        out.push(knot(walked, b.to_array()));
    }
    assert!(station <= walked + 1e-8);
    out
}

fn input<'a>(trail: &'a [Mark], previous: Option<&'a Pose>) -> TeamInput<'a, u8, u8> {
    TeamInput {
        trail,
        origin: if previous.is_some() {
            Origin::Follow
        } else {
            Origin::Entry
        },
        dimensions: Dimensions::default(),
        gait: Gait::default(),
        load: LOADED,
        previous,
        initial_roll: [0.; 2],
        dt_s: 0.05,
    }
}
fn attempt(frame: &TeamInput<'_, u8, u8>, floor: &Floor) -> Result<Pose, Fault> {
    pose(frame, floor, &mut Scratch::default())
}
fn place(trail: &[Mark], floor: &Floor) -> Pose {
    attempt(&input(trail, None), floor).unwrap()
}
fn near(a: f64, b: f64, e: f64) {
    assert!((a - b).abs() <= e, "{a} differs from {b} by more than {e}");
}
fn close(a: DVec3, b: DVec3) {
    near(a.distance(b), 0., 1e-7);
}
fn volume(p: &Pose, part: Part) -> Envelope {
    let mut out = None;
    p.visit_volumes(|e| {
        if e.part == part {
            out = Some(e)
        }
    });
    out.unwrap()
}
fn box_at(id: u32, center: Xyz, half: Xyz) -> Envelope {
    Envelope {
        part: Part::Probe(id),
        frame: Frame {
            origin: center.into(),
            rotation: DQuat::IDENTITY,
        },
        half: half.into(),
        extent: Extent::Cuboid,
    }
}
fn obstacle(id: u64, e: Envelope) -> Obstacle {
    Obstacle {
        id,
        motion: Motion::fixed(e),
    }
}
fn check(a: Envelope, b: Envelope) -> Encounter {
    sweep(Motion::fixed(a), obstacle(1, b)).unwrap()
}

const STONE: Xz = [344.125, 94.625];
const SL: &[Xz] = &[
    STONE,
    [331.75, 105.5],
    [330.75, 120.5],
    [270.5, 188.],
    [269.5, 221.5],
    [268.5, 230.5],
    [265.375, 234.625],
    [252.125, 234.625],
];
const ST: &[Xz] = &[
    STONE,
    [232., 99.5],
    [215., 113.],
    [103., 111.],
    [74., 99.5],
    [66., 105.],
    [-183., 98.5],
    [-199., 95.5],
    [-212., 83.],
    [-214., 68.],
];
const CUT: &[Xz] = &[
    [-213.79109760, 69.56676799],
    [-212.625, 68.25],
    [-211., 67.5],
    [-209.25, 67.75],
    [-207.75, 69.],
    [-207.375, 70.75],
    [-207.75, 72.5],
    [-209., 74.625],
    [-212., 83.],
];
fn cut(s: f64) -> Vec<Mark> {
    let t = DVec2::from(CUT[0]) - DVec2::new(-212., 83.);
    trace(CUT, t.to_array(), s)
}
