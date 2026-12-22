//! Independent, in-memory fixtures. The planes and short local street samples
//! stand in for the host binding. No save files, baked city, game or renderer.

use std::cell::Cell;
use std::f64::consts::{PI, TAU};

use super::*;

mod crossings;
mod people;
mod strides;
mod surfaces;

type Support = u16;
type Link = u32;
const ROAD: Support = 17;
const UPPER: Support = 31;
const UP: Link = 104;
const DOWN: Link = 105;

#[derive(Clone, Copy)]
struct Exit<L> {
    link: L,
    other: Slot,
    kind: JoinKind,
}

#[derive(Default)]
struct Scene {
    revision: u64,
    faces: Vec<Face<Support>>,
    links: Vec<(Slot, Exit<Link>)>,
    points: Cell<usize>,
    visits: Cell<usize>,
    candidates: Cell<usize>,
}

impl Scene {
    fn rect(&mut self, support: Support, lo: [f64; 2], hi: [f64; 2], y: impl Fn(f64, f64) -> f64) {
        let p = |x: f64, z: f64| [x as f32, y(x, z) as f32, z as f32];
        let a = p(lo[0], lo[1]);
        let b = p(lo[0], hi[1]);
        let c = p(hi[0], hi[1]);
        let d = p(hi[0], lo[1]);
        self.faces.push(Face {
            support,
            corners: [a, b, c],
        });
        self.faces.push(Face {
            support,
            corners: [a, c, d],
        });
    }

    fn plane(y: f64, dx: f64, dz: f64) -> Self {
        let mut scene = Self::default();
        scene.rect(ROAD, [-8.0; 2], [8.0; 2], |x, z| y + dx * x + dz * z);
        scene
    }

    fn flat(y: f64) -> Self {
        Self::plane(y, 0.0, 0.0)
    }
}

impl Contacts<Support, Link> for Scene {
    fn revision(&self) -> u64 {
        self.revision
    }

    fn point_on(&self, support: Support, [x, z]: [f64; 2]) -> Option<Hit<Support>> {
        self.points.set(self.points.get() + 1);
        for (i, face) in self.faces.iter().enumerate() {
            if face.support != support {
                continue;
            }
            let [a, b, c] = face.corners.map(|p| DVec3::from_array(p.map(f64::from)));
            let ab = b - a;
            let ac = c - a;
            let determinant = ab.x * ac.z - ab.z * ac.x;
            let u = ((x - a.x) * ac.z - (z - a.z) * ac.x) / determinant;
            let v = (ab.x * (z - a.z) - ab.z * (x - a.x)) / determinant;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                return Some(Hit {
                    support,
                    triangle: i as u32,
                    world_y: a.y + u * ab.y + v * ac.y,
                    normal: ab.cross(ac).normalize().to_array(),
                });
            }
        }
        None
    }

    fn face(&self, triangle: u32) -> Option<Face<Support>> {
        self.faces.get(triangle as usize).copied()
    }

    fn visit_bounds(
        &self,
        support: Support,
        lo: [f64; 2],
        hi: [f64; 2],
        mut visit: impl FnMut(u32),
    ) {
        self.visits.set(self.visits.get() + 1);
        for (id, face) in self.faces.iter().enumerate() {
            if face.support == support
                && [0, 2].into_iter().enumerate().all(|(i, k)| {
                    face.corners.iter().any(|p| f64::from(p[k]) >= lo[i])
                        && face.corners.iter().any(|p| f64::from(p[k]) <= hi[i])
                })
            {
                self.candidates.set(self.candidates.get() + 1);
                visit(id as u32);
            }
        }
    }

    fn edge(&self, slot: Slot) -> Edge<Link> {
        if let Some((_, exit)) = self.links.iter().find(|(s, _)| *s == slot) {
            return Edge::Pair {
                other: exit.other,
                kind: exit.kind,
                link: Some(exit.link),
            };
        }
        if let Some((s, exit)) = self.links.iter().find(|(_, e)| e.other == slot) {
            return Edge::Pair {
                other: *s,
                kind: exit.kind,
                link: None,
            };
        }
        let face = self.faces[slot.triangle as usize];
        let i = usize::from(slot.edge);
        let (a, b) = (face.corners[i], face.corners[(i + 1) % 3]);
        if self.faces.iter().any(|f| {
            f.support == face.support
                && (0..3).any(|j| f.corners[j] == b && f.corners[(j + 1) % 3] == a)
        }) {
            Edge::Inside
        } else {
            Edge::Closed
        }
    }
}

fn street(x: f64, z: f64) -> RootInput<Support, Link> {
    RootInput {
        sim: DVec3::new(x, 0.91, z),
        xz: [x, z],
        yaw: 0.0,
        binding: Binding::Street {
            support: ROAD,
            crossing: None,
        },
        bearing: None,
    }
}

fn boot() -> Sole {
    Sole::turnshoe(0.08)
}

fn stand(stature: f64, width: f64) -> Stance<Support> {
    Stance {
        translation: DVec3::Y * (-0.91 * (1.0 - stature)),
        rotation: DQuat::IDENTITY,
        scale: DVec3::new(width, 1.0, width) * stature,
        feet: [(-1.0, 1), (1.0, 2)].map(|(sign, id)| {
            let hip = DVec3::new(sign * 0.093, -0.02, 0.0);
            FootInput {
                support: ROAD,
                plant_xz: None,
                previous: None,
                load: Load::Plant { id, pitch: 0.0 },
                sole: boot(),
                leg: Leg::new(hip, DQuat::IDENTITY, 0.42, 0.39),
                ankle: hip - DVec3::Y * 0.81,
                rotation: DQuat::IDENTITY,
            }
        }),
    }
}

fn plan(
    scene: &Scene,
    input: &RootInput<Support, Link>,
    stance: &Stance<Support>,
    phase: f64,
) -> Result<Feet<Support>, PoseFault<Support, Link>> {
    let root = resolve(input, scene)?;
    let display = place(
        &PoseInput {
            root: &root,
            phase,
            stance: Some(stance),
        },
        scene,
    )?;
    assert_eq!(display.phase, phase);
    assert_eq!(display.world, root.world());
    Ok(display.feet.expect("a street pose owns both legs"))
}

fn close(got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "got {got:.12}, wanted {want:.12} ± {tolerance}"
    );
}

fn same(a: DVec3, b: DVec3) {
    assert!(a.distance(b) < 1.0e-7, "{a:?} differs from {b:?}");
}

/// Forward the returned rotations through the authored hierarchy independently
/// of the inverse solver. This catches sign, order, scale and double-drop errors.
fn forward(
    stance: &Stance<Support>,
    index: usize,
    target: &FootTarget<Support>,
    drop_m: f64,
    material: DVec3,
) -> DVec3 {
    let leg = stance.feet[index].leg;
    let r = target.rotations(drop_m).expect("reachable leg");
    let knee = leg.hip + r.thigh * (DVec3::NEG_Y * leg.upper);
    let ankle = knee + r.thigh * (r.shin * (DVec3::NEG_Y * leg.lower));
    let local = |v| stance.translation - DVec3::Y * drop_m + stance.rotation * (stance.scale * v);
    same(local(ankle), target.ankle_local);
    local(ankle + r.thigh * (r.shin * (r.foot * material)))
}
