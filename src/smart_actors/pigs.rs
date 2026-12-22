//! Petronel's evening drove. Only the swineherd is an actor. Her
//! destination comes from the live round and her footprints from the
//! interpolated puppet, just like the road teams.
mod model;
mod route;
#[cfg(test)]
mod tests;

use super::{
    WorldClockState, actors::ActorView, local_engine::LocalEngine, model::ActorId,
    saving::WorldLoaded,
};
use crate::{
    city::{CobbleRoadNetwork, CutMarginProfile, terrain_trial::View},
    ground::Land,
};
use bevy::prelude::*;
use cathedral_sim::{self as sim, NavData, Office, Vec3 as Point, WALK_Y};
use route::{COUNT, Drive, Way};

const PETRONEL: &str = "p007x";

pub(super) fn install(app: &mut App) {
    app.init_resource::<Procession>()
        .add_systems(Startup, model::setup)
        .add_systems(
            PostUpdate,
            (follow_petronel, show_pigs)
                .chain_ignore_deferred()
                .after_ignore_deferred(super::actors::drive_npc_bodies)
                .in_set(super::SmartActorSet::ReconcileMirror),
        );
}

#[derive(Resource, Default)]
struct Procession {
    day: Option<i64>,
    drive: Option<Drive>,
}

impl Procession {
    fn evening(&mut self, clock: &WorldClockState, loaded: bool) -> bool {
        if loaded || !clock.present || clock.office != Office::Lamplight {
            *self = Self::default();
            return false;
        }
        true
    }

    fn observe(
        &mut self,
        nav: &NavData,
        day: i64,
        leader: Point,
        destination: Option<Point>,
        dt: f32,
    ) {
        if self.day != Some(day) {
            self.drive = None;
            let (Some(gate), Some(well), Some(goal)) = (
                nav.place("The River Gate"),
                nav.place("Chain Well"),
                destination,
            ) else {
                return;
            };
            if leader.distance(nav.node_point(gate.node)) > 4.
                || goal.distance(nav.node_point(well.node)) > 0.1
                || !nav.segment_walkable_exact(leader, leader)
            {
                return;
            }
            self.day = Some(day);
            self.drive = Drive::towards(nav, leader, goal);
        }
        if let Some(drive) = self.drive.as_mut()
            && drive.advance(nav, leader, dt).is_none()
        {
            // A jump is not a walk. Never reissue this evening's pigs.
            self.drive = None;
        }
    }
}

/// A player's direction to the well or a shelter visit is not a drive.
fn round_destination(world: &sim::World, round: &sim::Round) -> Option<Point> {
    let actor = world.characters.get(PETRONEL)?;
    let movement = actor.state.movement.as_ref()?;
    if round.motion_cause(world, actor.id()) != sim::round::motion::MotionCause::Round {
        return None;
    }
    movement.path.last().copied()
}

fn follow_petronel(
    time: Res<Time>,
    clock: Res<WorldClockState>,
    engine: NonSend<LocalEngine>,
    mut loads: MessageReader<WorldLoaded>,
    people: Query<(&ActorId, &Transform), With<ActorView>>,
    mut procession: ResMut<Procession>,
) {
    if !procession.evening(&clock, loads.read().count() > 0) {
        return;
    }
    let live = || {
        let world = engine.world()?;
        let actor = world.characters.get(PETRONEL)?;
        if !world.is_present(actor.id()) || world.custody.holds(actor.id()) {
            return None;
        }
        let goal = round_destination(world, engine.round()?);
        let (_, body) = people.iter().find(|(id, _)| id.0 == PETRONEL)?;
        let p = body.translation.as_dvec3();
        Some((world.nav.as_deref()?, Point::new(p.x, WALK_Y, p.z), goal))
    };
    if let Some((nav, at, goal)) = live() {
        let next = procession.drive.as_ref().map_or(0, |drive| drive.next);
        procession.observe(nav, clock.day, at, goal, time.delta_secs());
        if let Some(drive) = &procession.drive {
            for i in next..drive.next {
                let p = drive.pigs[i].at;
                debug!(
                    "pig leaves file {} at {:.2}s near {:.2}, {:.2}",
                    drive.home(i),
                    time.elapsed_secs(),
                    p.x,
                    p.z
                );
            }
        }
    } else {
        procession.drive = None;
    }
}

#[derive(Component)]
struct PigView(usize);

// Onsets, duration and strength shared by the snout and the mono clip.
pub(crate) const GRUNTS: [(f32, f32, f32); 2] = [(0.06, 0.38, 1.), (0.82, 0.32, 0.8)];

/// Added exactly once on the final step. The soundscape listens for this
/// even if several pigs are already standing at other doors.
#[derive(Component)]
pub(crate) struct AtDoor {
    pub pitch: f32,
}

#[allow(clippy::too_many_arguments)]
fn show_pigs(
    mut commands: Commands,
    time: Res<Time>,
    procession: Res<Procession>,
    forms: Res<model::Forms>,
    margin: Option<Res<CutMarginProfile>>,
    roads: Option<Res<CobbleRoadNetwork>>,
    (land, trial): (Land, Option<Res<View>>),
    roots: Query<(Entity, &PigView, Has<AtDoor>)>,
    mut parts: Query<(&model::Part, &mut Transform)>,
) {
    let Some(drive) = &procession.drive else {
        for (root, ..) in &roots {
            commands.entity(root).despawn();
        }
        return;
    };

    let now = time.elapsed_secs();
    let poses: [_; COUNT] = std::array::from_fn(|i| {
        let pig = &drive.pigs[i];
        let p = pig.at.as_vec3();
        let bank = trial.as_ref().map_or(0., |view| view.bank(p.xz()));
        let lift = margin.as_ref().map_or(0., |m| m.ground_lift(p.x, p.z));
        let paving = if lift > 0. {
            lift
        } else if bank > 0. {
            0. // The land has it already.
        } else if roads.as_ref().is_some_and(|r| r.contains(p.xz())) {
            0.024
        } else {
            -0.035
        };
        let ahead = pig.forward.as_vec3().xz();
        let climb = land.rise(p.xz(), ahead, 0.4 * pig.size);
        model::Pose::new(pig, land.y(p.xz()) + paving, climb, now + i as f32 * 0.81)
    });

    let mut visible = [false; COUNT];
    for (root, &PigView(i), settled) in &roots {
        let pig = &drive.pigs[i];
        if matches!(pig.way, Way::AtGate) {
            commands.entity(root).despawn();
            continue;
        }
        visible[i] = true;
        if !settled && matches!(pig.way, Way::Home(_)) {
            commands.entity(root).insert(AtDoor { pitch: pig.pitch() });
            debug!("pig home {} at {:.2}s", drive.home(i), now);
        }
    }
    for (part, mut transform) in &mut parts {
        transform.set_if_neq(part.pose(&poses));
    }
    for (i, pig) in drive.pigs.iter().enumerate() {
        if !visible[i] && !matches!(pig.way, Way::AtGate) {
            forms.spawn(&mut commands, i, drive.home(i), &poses[i]);
            debug!("pig in file {} at {:.2}s", drive.home(i), now);
        }
    }
}
