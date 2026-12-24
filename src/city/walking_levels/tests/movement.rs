//! Run the actual fixed schedule with an in-memory movement vector. No
//! Startup, devices, renderer, winit or door automation. Each route keeps a
//! single PhysicalPosition and never writes to the controller after spawn.
use super::*;
use crate::{
    controller::{
        CollisionWorld, ControllerInput, ControllerPlugin, PhysicalPosition, PlayerController,
    },
    smart_actors::custody::PlayerCustodyState,
};
use bevy::math::{vec2, vec3};
use std::time::Duration;

pub(super) struct Walk {
    app: App,
    entity: Entity,
}

impl Walk {
    pub(super) fn new(mut world: CollisionWorld, start: Vec3) -> Self {
        world.add_box(vec3(-60., -1., -205.), vec3(60., 0., 190.));
        let mut app = App::new();
        app.insert_resource(world)
            .init_resource::<PlayerCustodyState>()
            .add_plugins(ControllerPlugin);
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_secs_f64(1. / 120.));
        let entity = app
            .world_mut()
            .spawn((
                PlayerController::default(),
                PhysicalPosition {
                    current: start,
                    previous: start,
                },
            ))
            .id();
        let mut walker = Self { app, entity };
        walker.hold(Vec2::ZERO, 12);
        walker
    }

    fn pos(&self) -> Vec3 {
        self.app
            .world()
            .get::<PhysicalPosition>(self.entity)
            .unwrap()
            .current
    }

    fn player(&self) -> &PlayerController {
        self.app
            .world()
            .get::<PlayerController>(self.entity)
            .unwrap()
    }

    fn tick(&mut self, direction: Vec2) {
        let local =
            Quat::from_rotation_y(-self.player().yaw()) * vec3(direction.x, 0., direction.y);
        let world = self.app.world_mut();
        world.resource_mut::<ControllerInput>().movement = vec2(local.x, -local.z);
        world.run_schedule(FixedUpdate);
        assert!(!self.player().flying);
        assert!(self.pos().is_finite());
    }

    pub(super) fn hold(&mut self, dir: Vec2, ticks: usize) -> Vec3 {
        for _ in 0..ticks {
            self.tick(dir);
        }
        self.pos()
    }

    /// Release at stopping distance, including at the two turns where a
    /// steep descent can keep the player in the air for several treads.
    pub(super) fn reach(&mut self, p: Vec2, y: f32) {
        for _ in 0..900 {
            let at = self.pos();
            let delta = p - at.xz();
            let speed = self.player().horizontal_speed();
            if delta.length() < 0.095 && speed < 0.08 && self.player().is_grounded() {
                assert!(
                    (at.y - y - 0.902).abs() < 0.006,
                    "wrong floor {at:?} at {p:?}, want {y}"
                );
                return;
            }
            let wish = if delta.length() <= speed / 8. + 0.045 {
                Vec2::ZERO
            } else {
                delta.normalize_or_zero() * (delta.length() * 1.5).min(1.)
            };
            self.tick(wish);
        }
        panic!("walking to {p:?} on {y}, stopped at {:?}", self.pos());
    }
}

fn bell_street() -> CollisionWorld {
    let (mut world, _) = bell_geometry();
    let plan = plan::load();
    let tower = plan.buildings.iter().find(|h| h.id == TOWER).unwrap();
    city::add_footprint_colliders(
        &mut world,
        &tower.polygon,
        0.,
        city::building_verticals(tower).1,
    );
    world
}

#[test]
fn the_post_stops_the_old_centre_line_but_both_new_lines_go_all_the_way() {
    // Reproduce P03_1 with the old blocker, so the positive cases cannot
    // accidentally pass by omitting the fixed-step controller or the post.
    let mut before = bell_street();
    before.add_box(vec3(40.10, 0., -163.70), vec3(40.50, 3.85, -163.30));
    let mut old = Walk::new(before, vec3(40.50, 0.91, -155.20));
    let stop = old.hold(Vec2::NEG_Y, 240);
    assert!(
        (stop.z + 162.948).abs() < 0.01 && (stop.y - 3.462).abs() < 0.01,
        "{stop:?}"
    );
    for x in [40.50, 41.40] {
        let mut walk = Walk::new(bell_street(), vec3(x, 0.91, -155.2));
        let above = walk.hold(Vec2::NEG_Y, 360);
        assert!(
            (above.x - x).abs() < 0.005 && above.z <= -175.86 && (above.y - 9.612).abs() < 0.005,
            "up on {x} to {above:?}"
        );
        let below = walk.hold(Vec2::Y, 360);
        assert!(
            (below.x - x).abs() < 0.005 && below.z > -155.2 && (below.y - 0.902).abs() < 0.005,
            "down on {x} to {below:?}"
        );
    }
}

#[test]
fn watch_walk_returns_by_either_stair_and_has_a_real_outside_guard() {
    let mut walk = Walk::new(bell_street(), vec3(40.50, 0.91, -155.2));
    let circuit = [
        (vec2(40.50, -167.), MID),
        (vec2(40.50, -175.60), WATCH),
        (vec2(33.20, -175.60), WATCH),
        (vec2(33.20, -167.), MID),
        (vec2(40.50, -167.), MID),
        (vec2(40.50, -155.2), 0.),
    ];
    for &(p, y) in &circuit {
        walk.reach(p, y);
        if p.x < 34. && y == WATCH {
            let at = walk.hold(Vec2::NEG_X, 45);
            assert!(
                at.x >= 32.64 && at.x < 32.70 && at.y > 9.6,
                "through guard: {at:?}"
            );
            walk.reach(p, y);
        }
    }
    for &(p, y) in circuit.iter().rev() {
        walk.reach(p, y);
    }
    walk.reach(vec2(40.50, -155.2), 0.);
}

/// In from Bell Way under the stair, out to the square by the arch, and through both openings from
/// the yard. The wall of edicts used to end this.
#[test]
fn one_walks_through_the_porch_to_the_square_and_to_the_yard() {
    let mut walk = Walk::new(bell_street(), vec3(37.5, 0.91, -160.));
    for (x, z) in [
        (37.5, -167.),
        (32.5, -167.),
        (37.5, -167.),
        (37.5, -169.),
        (43., -169.),
        // Straight through, as one looks from the yard to the platform.
        (32.5, -167.6),
        (37.5, -167.),
        (37.5, -160.),
    ] {
        walk.reach(vec2(x, z), 0.);
    }
    // Control: the walls as they were.
    let mut shut = bell_street();
    for wall in &PORCH[..2] {
        wall.solid(&mut shut);
    }
    let mut walk = Walk::new(shut, vec3(37.5, 0.91, -167.));
    let stop = walk.hold(Vec2::NEG_X, 240);
    assert!((stop.x - 35.502).abs() < 0.01, "{stop:?}");
    walk.reach(vec2(37.5, -169.56), 0.);
    let stop = walk.hold(Vec2::X, 240);
    assert!((stop.x - 39.598).abs() < 0.01, "{stop:?}");
}

#[test]
fn underneath_the_same_landings_the_square_stays_level() {
    for x in [28., 33., 37.5] {
        let mut walk = Walk::new(bell_street(), vec3(x, 0.91, -155.));
        walk.reach(vec2(x, -174.4), 0.);
        walk.reach(vec2(x, -155.), 0.);
    }
    // The thin slot below tread 10 still goes from side to side.
    let mut walk = Walk::new(bell_street(), vec3(37.5, 0.91, -162.82));
    walk.reach(vec2(43., -162.82), 0.);
    walk.reach(vec2(37.5, -162.82), 0.);
}
