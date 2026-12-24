//! The game's own walk, one fixed step at a time. The tests in here take a whole city, and
//! those of the walls and the wharves a small street of their own.

use super::*;
use crate::smart_actors::custody::PlayerCustodyState;
use cathedral_sim::street_surface::LinkId;

/// A city that somebody plays in.
pub(crate) struct Game {
    pub(super) app: App,
    pub(super) player: Entity,
}

/// What a step came to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Step {
    pub at: Vec3,
    /// What bears the body, and the link that it stands across. Nothing in the air.
    pub on: Option<(SupportId, Option<LinkId>)>,
    /// What was first in the way.
    pub met: Option<Met>,
}

/// A solid goes by its place among those of its kind.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Met {
    Box(usize),
    Prism(usize),
    /// What a door or a gate has in the way while it is shut.
    Barrier,
    /// The side of the street itself.
    Street,
    /// An edge of the street that leads nowhere.
    Edge,
}

fn met(source: g::Source) -> Met {
    match source {
        g::Source::Solid(g::Collider::Box(i), _) => Met::Box(i),
        g::Source::Solid(g::Collider::Prism(i), _) => Met::Prism(i),
        g::Source::Solid(g::Collider::Active(_), _) => Met::Barrier,
        g::Source::Surface(_) => Met::Street,
        g::Source::Edge(_) => Met::Edge,
    }
}

impl Game {
    pub(super) fn start(mut app: App) -> Self {
        app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .init_resource::<PlayerCustodyState>()
            .init_resource::<ControllerInput>()
            .add_systems(Startup, spawn_player)
            .add_systems(PostStartup, lay_streets);
        app.update();
        app.add_systems(FixedUpdate, fixed_player_movement);
        let world = app.world_mut();
        let mut players = world.query_filtered::<Entity, With<PlayerController>>();
        let player = players.single(world).unwrap();
        Self { app, player }
    }

    /// A street with these solids on it, perhaps a barrier, and nothing else.
    pub(crate) fn on(
        street: &'static StreetSurface,
        land: Ground,
        solids: CollisionWorld,
        barrier: Option<(DynamicBarrier, Transform)>,
    ) -> Self {
        let streets = Streets::new(street, None, &solids, land).unwrap();
        let mut app = App::new();
        app.insert_resource(solids);
        let mut game = Self::start(app);
        game.app.insert_resource(streets);
        if let Some(barrier) = barrier {
            game.app.world_mut().spawn(barrier);
        }
        game
    }

    pub(super) fn streets(&self) -> &Streets {
        self.app.world().resource::<Streets>()
    }

    pub(super) fn controller(&self) -> &PlayerController {
        self.app.world().get(self.player).unwrap()
    }

    pub(super) fn at(&self) -> Vec3 {
        let physical: &PhysicalPosition = self.app.world().get(self.player).unwrap();
        physical.current
    }

    /// As a jump on the map does it.
    pub(super) fn put(&mut self, at: Vec3) {
        let mut player = self.app.world_mut().entity_mut(self.player);
        let mut controller = player.get_mut::<PlayerController>().unwrap();
        controller.velocity = Vec3::ZERO;
        controller.flying = false;
        let mut physical = player.get_mut::<PhysicalPosition>().unwrap();
        (physical.previous, physical.current) = (at, at);
    }

    pub(super) fn step(&mut self, ahead: f32, yaw: f32, running: bool, jump: bool) -> Vec3 {
        let before = self.at();
        let world = self.app.world_mut();
        if let Some(mut streets) = world.get_resource_mut::<Streets>() {
            streets.said = None;
        }
        let mut input = world.resource_mut::<ControllerInput>();
        input.movement = Vec2::new(0.0, ahead);
        input.running = running;
        let mut controller = world.get_mut::<PlayerController>(self.player).unwrap();
        controller.yaw = yaw;
        if jump {
            controller.jump_buffer_remaining = JUMP_BUFFER_SECONDS;
        }
        let mut time = world.resource_mut::<Time<Fixed>>();
        let step = time.timestep();
        time.advance_by(step);
        world.run_schedule(FixedUpdate);
        // The camera rides from there.
        let physical = world.get::<PhysicalPosition>(self.player).unwrap();
        assert_eq!(physical.previous, before);
        physical.current
    }

    /// A step at a walk. The game has a way out of every place where the solver has no
    /// answer. Here it must not need one.
    pub(crate) fn walk(&mut self, ahead: f32, yaw: f32, jump: bool) -> Step {
        let at = self.step(ahead, yaw, false, jump);
        let streets = self.streets();
        let hit = match streets.said {
            Some(Err(fault)) => panic!("{fault:?} on the way to {at}"),
            Some(Ok(hit)) => hit,
            None => None,
        };
        assert_eq!(streets.refused, [0; 2], "{at}");
        let foot = streets.foot.filter(|_| self.controller().grounded);
        Step {
            at,
            on: foot.map(|foot| (foot.support, foot.via)),
            met: hit.map(|hit| met(hit.source)),
        }
    }

    /// Put down with the feet here. It lands by itself, and right below.
    pub(crate) fn stand(&mut self, feet: Vec3) -> Step {
        self.put(feet + Vec3::Y * (standing() + DROP_M));
        for _ in 0..60 {
            let now = self.walk(0.0, 0.0, false);
            if now.on.is_some() {
                assert_eq!(now.at.xz(), feet.xz());
                // It rests on the highest corner of its foot. On the steepest ground there
                // is, the bed of the river beside the quay, that is 0.11 m over the middle.
                let up = now.at.y - standing() - feet.y;
                assert!(up.abs() < 0.12, "{up} over {feet}");
                return now;
            }
        }
        panic!("in the air at {}", self.at());
    }
}
