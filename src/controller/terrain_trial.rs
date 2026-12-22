//! Private fixed-step fixture. No rendering, OS input or world swap.
//! Tests get the unchanged controller, except for the choice of swept
//! geometry. A missing Trial resource always takes the ordinary sweep.
use super::ground_support as g;
use super::*;
use cathedral_sim::street_surface::{LinkId, StreetSurface, SupportId};

pub(crate) mod quay;
mod solids;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Reading {
    pub support: SupportId,
    pub via: Option<LinkId>,
    pub floor: f32,
    pub hit: Option<(u32, f32, Vec3)>,
}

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
    quay: quay::Keys,
    /// The body can also jump and fall. Its caller judges every step.
    free: bool,
    tick: usize,
    last: Option<Reading>,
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

// The gate can stand beyond all the ground there is, and is then never swept.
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
        let foot = out
            .footing
            .unwrap_or_else(|| panic!("tick {tick}: lost support at {next:?}"));
        self.quay.permit(foot, tick);
        let centre = next.xz().as_dvec2().to_array();
        let middle = self.quay.middle(self.street, foot.support, centre);
        assert!(middle.is_some(), "tick {tick}: no ground below {next:?}");
        let stand = contact_on(&scene, next, foot.support, &mut self.proof);
        assert_eq!(stand.footing.support, foot.support);
        let hit = out.hit.map(|h| {
            let id = match h.source {
                g::Source::Solid(_, Some(solid)) => solid.0,
                g::Source::Edge(_) => quay::SHUT,
                _ => panic!("tick {tick}: unassigned obstruction {h:?} at {next:?}"),
            };
            (id, h.time, h.normal)
        });
        self.last = Some(Reading {
            support: foot.support,
            via: foot.via,
            floor: stand.ground_y,
            hit,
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
    pub tick: usize,
    pub previous: Vec3,
    pub at: Vec3,
    pub reading: Option<Reading>,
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
        .add_systems(Startup, spawn_player)
        .add_systems(FixedUpdate, fixed_player_movement)
        .add_systems(
            PostUpdate,
            interpolate_player.before(bevy::transform::TransformSystems::Propagate),
        );
    app
}

impl Walker {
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

    pub(crate) fn position(&self) -> Vec3 {
        self.app
            .world()
            .get::<PhysicalPosition>(self.entity)
            .unwrap()
            .current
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
        self.advance(forward, yaw, pitch);
        let w = self.app.world_mut();
        let c = w.get::<PlayerController>(self.entity).unwrap();
        assert!(c.grounded);
        // No accumulator remainder in this caller. The rendered transform
        // therefore interpolates at alpha zero, distinct from physical XYZ.
        w.run_schedule(PostUpdate);
        let pos = w.get::<PhysicalPosition>(self.entity).unwrap();
        let camera = w.get::<GlobalTransform>(self.camera).unwrap();
        assert_eq!(camera.translation(), pos.previous + Vec3::Y * EYE_OFFSET);
        let trial = w.resource::<Trial>();
        assert_eq!(trial.tick, self.tick);
        Sample {
            tick: self.tick,
            previous: pos.previous,
            at: pos.current,
            reading: trial.last,
        }
    }
}
