//! Private fixed-step fixture. No rendering, OS input or world swap.
//! Tests get the unchanged controller, except for the choice of swept
//! geometry. A missing Trial resource always takes the ordinary sweep.
use super::ground_support as g;
use super::*;
use crate::city::terrain_trial::{self as city, STREET};
use cathedral_sim::{
    NavData,
    street_surface::{LinkId, StreetSurface, SupportId},
    terrain::Profile,
};

mod checks;
mod coverage;
pub(crate) mod quay;
mod solids;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Reading {
    pub support: SupportId,
    pub via: Option<LinkId>,
    pub triangle: u32,
    pub patch: u32,
    pub floor: f32,
    pub middle: f64,
    pub ceiling: Option<f32>,
    pub hit: Option<(u32, f32, Vec3)>,
    pub triangles: usize,
    pub sweeps: usize,
    pub grade: f64,
}

#[derive(Resource, Default)]
pub(super) struct Requested(pub Vec3);

#[derive(Resource)]
pub(super) struct Trial {
    street: &'static StreetSurface,
    reach: [Vec2; 2],
    bindings: g::Bindings,
    scratch: g::Scratch,
    proof: g::Scratch,
    active: Option<SolidBox>,
    foot: g::Footing,
    /// Two supports and their links. Its owner checks the covered ground.
    quay: Option<quay::Keys>,
    /// The body can also jump and fall. Its caller judges every step.
    free: bool,
    tick: usize,
    last: Option<Reading>,
}

fn contact(scene: &g::Scene<'_>, at: Vec3, scratch: &mut g::Scratch) -> g::Standing {
    contact_on(scene, at, STREET, scratch)
}

fn contact_on(
    scene: &g::Scene<'_>,
    at: Vec3,
    support: SupportId,
    scratch: &mut g::Scratch,
) -> g::Standing {
    match g::locate(scene, at, Some(support), scratch) {
        Ok(g::Location::Contact(c)) => {
            assert!(at.y >= c.contact_min && at.y <= c.contact_max);
            c.standing
        }
        other => panic!("unverified contact at {at:?}: {other:?}"),
    }
}

fn placement(scene: &g::Scene<'_>, xz: Vec2, scratch: &mut g::Scratch) -> (Vec3, g::Footing) {
    coverage::require(scene.street, xz, xz, 0);
    let at = g::column(scene, xz, STREET, scratch)
        .unwrap_or_else(|e| panic!("start column {xz:?}: {e:?}"))
        .standing;
    let pos = Vec3::new(xz.x, at.body_y, xz.y);
    g::clearance(scene, pos, scratch).unwrap_or_else(|e| panic!("start volume {pos:?}: {e:?}"));
    let live = contact(scene, pos, scratch);
    assert_eq!(live.footing.support, STREET);
    assert_eq!(live.body_y, at.body_y);
    (pos, live.footing)
}

// Every moving solid the trial street could meet. In the whole game the Stone
// Gate, the mill and doors across town are active as well, but a body that
// cannot leave the street never sweeps them.
fn reach(street: &StreetSurface) -> [Vec2; 2] {
    let half = PLAYER_HALF_SIZE.xz() + Vec2::splat(1.);
    let (lo, hi) =
        street
            .vertices()
            .iter()
            .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), p| {
                let xz = Vec2::new(p[0], p[2]);
                (lo.min(xz), hi.max(xz))
            });
    [lo - half, hi + half]
}

fn within(reach: [Vec2; 2], active: &[SolidBox]) -> Vec<SolidBox> {
    let [lo, hi] = reach;
    active
        .iter()
        .copied()
        .filter(|b| b.min.x <= hi.x && b.max.x >= lo.x && b.min.z <= hi.y && b.max.z >= lo.y)
        .collect()
}

// The one start used by the bare walker and by the whole game.
fn start(
    site: &'static city::Site,
    xz: Vec2,
    active: &[SolidBox],
) -> (CollisionWorld, Trial, Vec3) {
    let (world, bindings) = solids::prepare(site);
    let reach = reach(&site.street);
    let near = within(reach, active);
    assert!(near.len() <= 1, "unmeasured moving solids {near:?}");
    let mut proof = g::Scratch::default();
    let scene = g::Scene {
        street: &site.street,
        world: &world,
        active: &near,
        bindings: &bindings,
    };
    let (at, foot) = placement(&scene, xz, &mut proof);
    let trial = Trial {
        street: &site.street,
        reach,
        bindings,
        active: near.first().copied(),
        proof,
        foot,
        quay: None,
        free: false,
        tick: 0,
        last: None,
        scratch: g::Scratch::default(),
    };
    (world, trial, at)
}

impl Trial {
    pub(super) fn advance(
        &mut self,
        world: &CollisionWorld,
        active: &[SolidBox],
        at: Vec3,
        delta: Vec3,
        controller: &PlayerController,
    ) -> MovementResult {
        self.tick += 1;
        let tick = self.tick;
        // Fixed mechanisms at verified phases. A change to this list or to a
        // physical extent must be bound before another step can be attempted.
        let near = within(self.reach, active);
        assert_eq!(near.len(), usize::from(self.active.is_some()));
        if let Some(b) = self.active {
            assert_eq!((near[0].min, near[0].max), (b.min, b.max))
        }
        let scene = g::Scene {
            street: self.street,
            world,
            active: &near,
            bindings: &self.bindings,
        };
        if self.free {
            let foot = &mut self.foot;
            return quay::roam(&scene, at, delta, controller, foot, &mut self.scratch);
        }
        assert!(!controller.flying && controller.grounded && controller.velocity.y <= 0.);
        let motion = g::Motion {
            at,
            delta,
            mode: g::Mode::Walk(self.foot),
        };
        let out = g::solve(&scene, motion, &mut self.scratch)
            .unwrap_or_else(|e| panic!("tick {tick}: {motion:?} -> {e:?}"));
        let next = out.movement.position;
        if self.quay.is_none() {
            coverage::require(self.street, at.xz(), next.xz(), tick);
        }
        // Inspect both sides of the reported first contact, including the
        // possible slide. Reconstruct the XZ fraction on the same rounded
        // target as trace::walk. This is diagnostic only, never a new wish.
        if let Some(hit) = out.hit
            && self.quay.is_none()
        {
            assert!((0.0..=1.0).contains(&hit.time));
            let q = at.xz().as_dvec2();
            let d = (at + delta).xz().as_dvec2() - q;
            let turn = (q + f64::from(hit.time) * d).as_vec2();
            coverage::require(self.street, at.xz(), turn, tick);
            coverage::require(self.street, turn, next.xz(), tick);
        }
        let foot = out
            .footing
            .unwrap_or_else(|| panic!("tick {tick}: lost support at {next:?}"));
        let centre = next.xz().as_dvec2().to_array();
        let middle = if let Some(keys) = self.quay {
            keys.permit(foot, tick);
            keys.middle(self.street, foot.support, centre)
        } else {
            assert_eq!(foot.support, STREET);
            assert!(foot.via.is_none());
            self.street.point_on(STREET, centre)
        }
        .unwrap();
        let id = match foot.bearing {
            g::Face::Triangle(id) => id,
            // The lid of a timber slab carries as the same wood.
            g::Face::SolidTop(_) if self.quay.is_some() => middle.triangle,
            _ => panic!("tick {tick}: unexpected top {foot:?}"),
        };
        let stand = contact_on(&scene, next, foot.support, &mut self.proof);
        assert_eq!(stand.footing.support, foot.support);
        let stats = self.scratch.stats;
        let hit = out.hit.map(|h| {
            let id = match h.source {
                g::Source::Solid(_, Some(solid)) => solid.0,
                g::Source::Edge(_) if self.quay.is_some() => quay::SHUT,
                _ => panic!("tick {tick}: unassigned obstruction {h:?} at {next:?}"),
            };
            (id, h.time, h.normal)
        });
        self.last = Some(Reading {
            support: foot.support,
            via: foot.via,
            triangle: id,
            patch: self.street.triangles()[middle.triangle as usize].patch,
            floor: stand.ground_y,
            middle: middle.world_y,
            ceiling: stand.ceiling.map(|c| c.0),
            hit,
            triangles: stats.candidate_triangles,
            sweeps: stats.solid_sweeps,
            grade: stats.max_grade,
        });
        self.foot = foot;
        out.movement
    }
}

pub(crate) struct Walker {
    app: App,
    entity: Entity,
    camera: Entity,
    tick: usize,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sample {
    pub requested: Vec3,
    pub tick: usize,
    pub previous: Vec3,
    pub at: Vec3,
    pub velocity: Vec3,
    pub eye: Vec3,
    pub facing: Vec3,
    pub reading: Option<Reading>,
}

pub(crate) fn at_node(nav: &NavData, node: usize) -> Vec2 {
    Vec2::from_array(nav.node_xz(node).map(|v| v as f32))
}

// A separate cache per profile. No cache of the actor, active colliders,
// bindings, run state or an answer to a support query survives a new walk.
pub(crate) fn site(profile: Profile, nav: &NavData) -> &'static city::Site {
    use std::sync::OnceLock;
    static N: OnceLock<city::Site> = OnceLock::new();
    static A: OnceLock<city::Site> = OnceLock::new();
    static B: OnceLock<city::Site> = OnceLock::new();
    let cell = match profile {
        Profile::Flat => &N,
        Profile::A => &A,
        Profile::B => &B,
    };
    cell.get_or_init(|| city::build(profile, nav, false))
}

type Gate = (DynamicBarrier, Transform);

fn active_box((barrier, transform): &Gate) -> Option<SolidBox> {
    barrier.active.then_some(SolidBox {
        min: transform.translation - barrier.half_size,
        max: transform.translation + barrier.half_size,
    })
}

fn fixed_app() -> App {
    let mut app = App::new();
    app.add_plugins(TransformPlugin)
        .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .init_resource::<crate::smart_actors::custody::PlayerCustodyState>()
        .init_resource::<ControllerInput>()
        .init_resource::<Requested>()
        .add_systems(Startup, spawn_player)
        .add_systems(FixedUpdate, fixed_player_movement)
        .add_systems(
            PostUpdate,
            interpolate_player.before(bevy::transform::TransformSystems::Propagate),
        );
    app
}

impl Walker {
    pub(crate) fn new(site: Option<&'static city::Site>, xz: Vec2, closed: bool) -> Self {
        let gate = match site {
            Some(s) => city::barrier(closed, s.gate),
            None => city::original_barrier(closed),
        };
        let active = active_box(&gate);
        let mut app = fixed_app();
        let (world, at) = if site.is_none() {
            // Compare against a separately spawned old world with both
            // original ground and virtual Cut margin, no trial hook active.
            let world = solids::original();
            let margin = city::original_margin();
            assert_eq!(margin.ground_lift(xz.x, xz.y), 0.);
            let at = Vec3::new(xz.x, PLAYER_HALF_SIZE.y + COLLISION_SKIN, xz.y);
            let stationary = move_aabb(
                at,
                PLAYER_HALF_SIZE,
                Vec3::ZERO,
                &world.boxes,
                active.as_slice(),
                &world.convex_prisms,
            );
            assert_eq!(stationary.position, at);
            app.insert_resource(margin);
            (world, at)
        } else {
            let (world, trial, at) = start(site.unwrap(), xz, active.as_slice());
            assert_eq!(trial.active.is_some(), active.is_some());
            app.insert_resource(trial);
            (world, at)
        };
        Self::start(app, gate, world, at)
    }

    fn start(mut app: App, gate: Gate, world: CollisionWorld, at: Vec3) -> Self {
        app.insert_resource(world);
        let w = app.world_mut();
        w.spawn(gate);
        w.run_schedule(Startup);
        let entity = w
            .query_filtered::<Entity, With<PlayerController>>()
            .single(w)
            .unwrap();
        let camera = w
            .query_filtered::<Entity, With<PlayerCamera>>()
            .single(w)
            .unwrap();
        // Exactly one pre-step placement. The table contains only wishes.
        w.entity_mut(entity).insert((
            PlayerController {
                grounded: true,
                ..default()
            },
            PhysicalPosition {
                previous: at,
                current: at,
            },
            Transform::from_translation(at),
        ));
        Self {
            app,
            entity,
            camera,
            tick: 0,
        }
    }

    // Only the deliberate domain-exhaustion control uses this read-only
    // prediction. Never feed an answer back as a shorter step.
    pub(crate) fn forecast(&self, forward: i8, yaw: f32, pitch: f32) -> Result<f32, f32> {
        let world = self.app.world();
        let original = world.get::<PlayerController>(self.entity).unwrap();
        let mut next = PlayerController {
            flying: original.flying,
            velocity: original.velocity,
            grounded: original.grounded,
            jump_buffer_remaining: original.jump_buffer_remaining,
            coyote_remaining: original.coyote_remaining,
            yaw,
            pitch,
        };
        let row = ControllerInput {
            movement: Vec2::new(0., f32::from(forward)),
            ..default()
        };
        let dt = world.resource::<Time<Fixed>>().timestep().as_secs_f32();
        update_walking_velocity(&mut next, &row, dt);
        let at = self.position();
        let wish = at + tethered_delta(at, next.velocity * dt, None);
        let edge = coverage::bounds(wish.xz())[1].y;
        coverage::coverage(world.resource::<Trial>().street, at.xz(), wish.xz())
            .map(|_| edge)
            .map_err(|_| edge)
    }

    pub(crate) fn position(&self) -> Vec3 {
        self.app
            .world()
            .get::<PhysicalPosition>(self.entity)
            .unwrap()
            .current
    }

    pub(crate) fn fixed(&mut self, forward: i8, yaw: f32, pitch: f32) {
        self.advance(forward, yaw, pitch);
        let c = self.app.world().get::<PlayerController>(self.entity);
        assert!(c.unwrap().grounded);
    }

    fn advance(&mut self, forward: i8, yaw: f32, pitch: f32) {
        assert!((-1..=1).contains(&forward) && yaw.is_finite() && pitch.is_finite());
        let start = self.position();
        let w = self.app.world_mut();
        w.resource_mut::<ControllerInput>().movement = Vec2::new(0., f32::from(forward));
        {
            let mut c = w.get_mut::<PlayerController>(self.entity).unwrap();
            c.yaw = yaw;
            c.pitch = pitch;
        }
        w.get_mut::<Transform>(self.entity).unwrap().rotation = Quat::from_rotation_y(yaw);
        w.get_mut::<Transform>(self.camera).unwrap().rotation = Quat::from_rotation_x(pitch);
        let mut time = w.resource_mut::<Time<Fixed>>();
        let dt = time.timestep();
        assert_eq!(dt, Duration::from_nanos(8_333_333));
        time.advance_by(dt);
        w.run_schedule(FixedUpdate);
        self.tick += 1;
        let pos = w.get::<PhysicalPosition>(self.entity).unwrap();
        assert_eq!(pos.previous, start);
        let c = w.get::<PlayerController>(self.entity).unwrap();
        assert!(!c.flying && c.velocity.is_finite() && pos.current.is_finite());
    }

    pub(crate) fn step(&mut self, forward: i8, yaw: f32, pitch: f32) -> Sample {
        self.fixed(forward, yaw, pitch);
        self.publish()
    }

    pub(crate) fn publish(&mut self) -> Sample {
        let w = self.app.world_mut();
        // No accumulator remainder in this caller. The rendered transform
        // therefore interpolates at alpha zero, distinct from physical XYZ.
        w.run_schedule(PostUpdate);
        let pos = w.get::<PhysicalPosition>(self.entity).unwrap();
        let c = w.get::<PlayerController>(self.entity).unwrap();
        let start = pos.previous;
        let camera = w.get::<GlobalTransform>(self.camera).unwrap();
        let eye = camera.translation();
        assert_eq!(eye, start + Vec3::Y * EYE_OFFSET);
        let facing = camera.affine().transform_vector3(Vec3::NEG_Z);
        let reading = w.get_resource::<Trial>().and_then(|t| {
            assert_eq!(t.tick, self.tick);
            // The first render interval may be shorter than one fixed step.
            assert_eq!(t.last.is_some(), self.tick != 0);
            t.last
        });
        Sample {
            requested: w.resource::<Requested>().0,
            tick: self.tick,
            previous: start,
            at: pos.current,
            velocity: c.velocity,
            eye,
            facing,
            reading,
        }
    }
}

/// Steering rows for the whole game's own fixed step, and what each did. The
/// host holds the clock still when it has no row, so none can run unsteered.
#[derive(Resource, Default)]
pub(crate) struct Steering {
    pub rows: std::collections::VecDeque<(i8, f32, f32)>,
    pub samples: Vec<Sample>,
    tick: usize,
}

fn steer(
    mut steering: ResMut<Steering>,
    mut input: ResMut<ControllerInput>,
    player: Single<(&mut PlayerController, &mut Transform), Without<PlayerCamera>>,
    mut camera: Single<&mut Transform, (With<PlayerCamera>, Without<PlayerController>)>,
) {
    let (forward, yaw, pitch) = steering
        .rows
        .pop_front()
        .expect("a fixed step without a steering row");
    *input = ControllerInput {
        movement: Vec2::new(0., f32::from(forward)),
        ..default()
    };
    let (mut controller, mut body) = player.into_inner();
    controller.yaw = yaw;
    controller.pitch = pitch;
    body.rotation = Quat::from_rotation_y(yaw);
    camera.rotation = Quat::from_rotation_x(pitch);
}

fn record(
    mut steering: ResMut<Steering>,
    requested: Res<Requested>,
    trial: Option<Res<Trial>>,
    player: Single<(&PlayerController, &PhysicalPosition)>,
) {
    let (controller, place) = player.into_inner();
    assert!(controller.grounded && !controller.flying);
    assert!(controller.velocity.is_finite() && place.current.is_finite());
    steering.tick += 1;
    let tick = steering.tick;
    let reading = trial.and_then(|t| {
        assert_eq!(t.tick, tick);
        t.last
    });
    let gaze = Quat::from_rotation_y(controller.yaw) * Quat::from_rotation_x(controller.pitch);
    steering.samples.push(Sample {
        requested: requested.0,
        tick,
        previous: place.previous,
        at: place.current,
        velocity: controller.velocity,
        eye: place.previous + Vec3::Y * EYE_OFFSET,
        facing: gaze * Vec3::NEG_Z,
        reading,
    });
}

/// Register the steering beside the game's own movement. Nothing runs until
/// [`enter`] has put the player on the street.
pub(crate) fn install(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (
            steer.before(fixed_player_movement),
            record.after(fixed_player_movement),
        )
            .run_if(resource_exists::<Steering>),
    );
}

/// Build the shared original obstacles ahead of the game's own city, so that
/// the two are never in memory at once.
pub(crate) fn warm() {
    drop(solids::original());
}

/// Seat the game's own player on its first node, once. Without a site this is
/// the unchanged city with its ordinary sweep and Cut margin.
pub(crate) fn enter(world: &mut World, site: Option<&'static city::Site>, xz: Vec2) -> Vec3 {
    let at = if let Some(site) = site {
        let active = world
            .query::<(&DynamicBarrier, &Transform)>()
            .iter(world)
            .filter(|(barrier, _)| barrier.active)
            .map(|(barrier, transform)| SolidBox {
                min: transform.translation - barrier.half_size,
                max: transform.translation + barrier.half_size,
            })
            .collect::<Vec<_>>();
        let (solids, trial, at) = start(site, xz, &active);
        world.insert_resource(solids);
        world.insert_resource(trial);
        at
    } else {
        Vec3::new(xz.x, PLAYER_HALF_SIZE.y + COLLISION_SKIN, xz.y)
    };
    let player = world
        .query_filtered::<Entity, With<PlayerController>>()
        .single(world)
        .unwrap();
    world.entity_mut(player).insert((
        PlayerController {
            grounded: true,
            ..default()
        },
        PhysicalPosition {
            previous: at,
            current: at,
        },
        Transform::from_translation(at),
    ));
    world.init_resource::<Requested>();
    world.init_resource::<Steering>();
    at
}
