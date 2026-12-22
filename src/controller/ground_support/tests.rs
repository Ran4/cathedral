//! No private measurements are loaded at runtime. Expected coordinates and
//! heights are independent regression anchors. Integrate with the ordinary
//! test-only city constructor for Bellfoot, and Tallage's own solid builder.
use super::*;
use crate::controller::{self, EYE_OFFSET, FIXED_HZ, GRAVITY};
use bevy::math::{vec2, vec3};
use cathedral_sim::street_surface::{Boundary, EdgeRef, Link, Patch, Profile, StreetInput, Xz};
use cathedral_sim::terrain::{Profile as Model, Terrain};

mod bellfoot;
mod cut;
mod footprint;
mod pilot;
mod tallage;
mod transitions;

const ROAD: SupportId = SupportId(7);
const DECK: SupportId = SupportId(19);
const INCLINE: SupportId = SupportId(23);
const DT: f32 = 1. / FIXED_HZ as f32;
const GRAVITY_STEP: f32 = -GRAVITY * DT * DT;

struct Fixture {
    street: StreetSurface,
    world: CollisionWorld,
    bindings: Bindings,
}

impl Fixture {
    fn new(street: StreetSurface, world: CollisionWorld) -> Self {
        let bindings = Bindings::new(&street, &world, |id| {
            street.triangles()[id as usize].support == INCLINE
        })
        .unwrap();
        Self {
            street,
            world,
            bindings,
        }
    }

    fn scene(&self) -> Scene<'_> {
        Scene {
            street: &self.street,
            world: &self.world,
            active: &[],
            bindings: &self.bindings,
        }
    }

    // Only the test table uses slots for fixture names. Production keys
    // are assigned by the host. A wall also has a physical underside.
    fn bind(&mut self, collider: Collider, id: u32, support: Option<SupportId>) {
        self.bindings
            .bind(
                collider,
                Owner {
                    id: SolidId(id),
                    support,
                },
            )
            .unwrap();
    }
}

fn edge(id: u32, xz: &[Xz], kind: EdgeKind) -> Boundary<'_> {
    Boundary { id, xz, kind }
}

fn patch(id: u32, support: SupportId, outer: &[EdgeRef], spacing_m: f64) -> Patch<'_> {
    Patch {
        id,
        support,
        outer,
        spacing_m,
        profile: Profile::Ground,
        holes: &[],
    }
}

fn rectangle(lo: Xz, hi: Xz) -> [Xz; 5] {
    [lo, [hi[0], lo[1]], hi, [lo[0], hi[1]], lo]
}

fn tile(ring: &[Xz], spacing: f64, sample: impl Fn(Xz) -> [f64; 3]) -> StreetSurface {
    StreetSurface::build(
        &StreetInput {
            patches: &[patch(1, ROAD, &[EdgeRef::forward(1)], spacing)],
            edges: &[edge(1, ring, EdgeKind::Limit)],
            ..Default::default()
        },
        |q| Some(sample(q)),
    )
    .unwrap()
}

fn plane(y: f64) -> StreetSurface {
    tile(&rectangle([-8., -8.], [8., 8.]), 2., |_| [y, 0., 0.])
}

/// The height of a ground and how it falls.
type Land = fn(Xz) -> [f64; 3];

fn level(_: Xz) -> [f64; 3] {
    [0.; 3]
}

fn slope([x, z]: Xz) -> [f64; 3] {
    [3. + 0.04 * x - 0.02 * z, 0.04, -0.02]
}

/// The ground of the terraced city, without its streets and stairs.
fn terraces(q: Xz) -> [f64; 3] {
    Terrain::new(Model::City).unwrap().sample(q).unwrap()
}

fn centre(q: Vec2, body_y: f32) -> Vec3 {
    vec3(q.x, body_y, q.y)
}

#[track_caller]
fn near(y: f32, expected: f32, tolerance: f32) {
    assert!(
        (y - expected).abs() <= tolerance,
        "{y:.9} vs {expected:.9} (limit {tolerance:.9})"
    );
}

#[track_caller]
fn checked(scene: &Scene<'_>, motion: Motion, scratch: &mut Scratch) -> Outcome {
    solve(scene, motion, scratch).unwrap_or_else(|fault| {
        panic!(
            "{fault:?} for {motion:?}, wanted {:?}, skin {:?}..{:?}, eye {}, cost {:?}",
            motion.at + motion.delta,
            motion.at - expansion(),
            motion.at + expansion(),
            motion.at.y + EYE_OFFSET,
            scratch.stats
        )
    })
}

#[derive(Clone, Copy, Debug)]
struct Pose {
    at: Vec3,
    foot: Footing,
}

impl Pose {
    #[track_caller]
    fn on(scene: &Scene<'_>, q: Vec2, support: SupportId) -> Self {
        let s = bearing(scene, q, support, &mut Scratch::default())
            .unwrap()
            .unwrap_or_else(|| panic!("missing {support:?} at {q:?}"));
        Self {
            at: centre(q, s.body_y),
            foot: s.footing,
        }
    }

    #[track_caller]
    fn at(scene: &Scene<'_>, at: Vec3, support: SupportId) -> Self {
        let s = probe(scene, at, Some(support), &mut Scratch::default())
            .unwrap()
            .unwrap_or_else(|| panic!("no contact at {at:?} on {support:?}"));
        Self {
            at,
            foot: s.footing,
        }
    }

    #[track_caller]
    fn walk(self, scene: &Scene<'_>, d: Vec2, scratch: &mut Scratch) -> Outcome {
        checked(
            scene,
            Motion {
                at: self.at,
                mode: Mode::Walk(self.foot),
                delta: centre(d, GRAVITY_STEP),
            },
            scratch,
        )
    }

    #[track_caller]
    fn to(self, scene: &Scene<'_>, goal: Vec2) -> Self {
        let out = self.walk(scene, goal - self.at.xz(), &mut Scratch::default());
        let at = out.movement.position;
        assert!(
            at.xz().distance(goal) <= 0.00004 && out.movement.contacts.ground,
            "from {self:?} to {goal:?} got {out:?}"
        );
        Self {
            at,
            foot: out.footing.unwrap(),
        }
    }
}

fn airborne(scene: &Scene<'_>, at: Vec3, delta: Vec3, mode: Mode) -> Outcome {
    checked(scene, Motion { at, delta, mode }, &mut Scratch::default())
}

/// The unchanged narrow phase and old step trial are the comparison path.
fn legacy(scene: &Scene<'_>, at: Vec3, d: Vec3, grounded: bool) -> MovementResult {
    let boxes = &scene.world.boxes;
    let prisms = &scene.world.convex_prisms;
    let plain = controller::move_aabb(at, PLAYER_HALF_SIZE, d, boxes, scene.active, prisms);
    if grounded && (plain.contacts.blocked_x || plain.contacts.blocked_z) {
        controller::step_up(at, d, &plain, boxes, scene.active, prisms).unwrap_or(plain)
    } else {
        plain
    }
}

/// Fixed-step horizontal drive for traversing a flight. Losing the final
/// nosing must leave normal gravity in charge until a real landing.
fn walk_leg(scene: &Scene<'_>, start: Pose, goal: Vec2, speed: f32) -> (Pose, usize) {
    let mut scratch = Scratch::default();
    let mut at = start.at;
    let mut foot = Some(start.foot);
    let mut last = start.foot.support;
    let mut vy = 0.;
    let mut air = 0;
    for tick in 0..((goal - at.xz()).length() / (speed * DT)) as usize + 150 {
        let d = (goal - at.xz()).clamp_length_max(speed * DT);
        vy -= GRAVITY * DT;
        let mode = foot.map_or(Mode::Fall(Some(last)), Mode::Walk);
        let motion = Motion {
            at,
            mode,
            delta: centre(d, vy * DT),
        };
        let out = checked(scene, motion, &mut scratch);
        let wanted = at + motion.delta;
        at = out.movement.position;
        assert!(
            at.xz().distance(wanted.xz()) < 0.00004,
            "tick {tick} to {goal:?} from {motion:?} got {out:?}"
        );
        foot = out.footing;
        if let Some(f) = foot {
            last = f.support;
            vy = 0.;
            if (at.xz() - goal).length() < 0.00004 {
                return (Pose { at, foot: f }, air);
            }
        } else {
            air += 1;
        }
    }
    panic!("flight from {start:?} did not reach {goal:?}, last {at:?}");
}
