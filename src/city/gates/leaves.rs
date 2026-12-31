//! What the leaves of the Stone Gate and the River Gate wait for in the evening.
//!
//! The simulation gives nobody a place in their way (`cathedral_sim::gate_leaves`, with the measures), and it has no
//! leaves. But people walk there, and the player goes where they like. So:
//!
//! * The leaves do not swing against whoever is in their way. They stand still until the way is free.
//! * The Stone Gate stays open for Lantern Road's wagon when it is near, and opens again if it has shut. Neither gate
//!   shuts anybody else out who stands right before it. From the Watch on only the player has them wait.
//! * What stops a body does not come into the player.

#[cfg(test)]
mod tests;

use super::{GateBarrier, GateKind, GateRuntime, animate_gate_mechanisms, grates::WAGON_M};
use crate::{
    controller::{DynamicBarrier, PlayerController},
    smart_actors::{WorldClockState, actors::ActorView, dogs::StreetDog, model::WorldMirror},
};
use bevy::{math::Vec3Swizzles, prelude::*};
use cathedral_sim::{Office, gate_leaves};

/// Who goes home through the Stone Gate with a wagon.
const PARTY: &str = "lantern_stone_gate";
/// So high over the ground of the gate, and so far below it, somebody can be in the way.
const HIGH_M: std::ops::Range<f32> = -1.0..3.0;
/// From a player's middle to the side, and what is left of it for whoever leans on the leaves.
const HALF_BROAD_M: f32 = 0.35;
const LEAN_M: f32 = 0.03;

/// How it is about the leaves of a gate in this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Waits {
    /// Somebody is in their way, or would be shut out.
    pub(super) for_a_body: bool,
    pub(super) for_a_wagon: bool,
    /// The player is where what stops a body stands when they are shut.
    pub(super) in_the_wood: bool,
}

impl GateKind {
    fn leaves(self) -> &'static gate_leaves::Leaves {
        &gate_leaves::LEAVES[match self {
            Self::Stone => 0,
            Self::River => 1,
        }]
    }
}

pub(in crate::city) fn install(app: &mut App) {
    app.add_systems(Update, look_out.before(animate_gate_mechanisms));
}

#[allow(clippy::type_complexity)]
fn look_out(
    clock: Option<Res<WorldClockState>>,
    mirror: Option<Res<WorldMirror>>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    others: Query<&GlobalTransform, Or<(With<ActorView>, With<StreetDog>)>>,
    gates: Query<(&GateBarrier, &DynamicBarrier, &Transform)>,
    mut runtime: ResMut<GateRuntime>,
) {
    let office = clock
        .as_deref()
        .filter(|clock| clock.present)
        .map(|clock| clock.office);
    let night = office.is_some_and(Office::gates_are_shut);
    let evening = office == Some(Office::Snuffing);
    let player = players.single().ok().map(GlobalTransform::translation);
    for (GateBarrier(kind), barrier, at) in &gates {
        let mut waits = Waits::default();
        let leaves = kind.leaves();
        let foot = at.translation.y - barrier.half_size.y;
        let there = |p: Vec3| HIGH_M.contains(&(p.y - foot));
        let in_their_way = |p: Vec3| {
            let on_the_plan = cathedral_sim::Vec3::new(f64::from(p.x), 0.0, f64::from(p.z));
            (
                leaves.sweep(on_the_plan, gate_leaves::ROOM_M),
                leaves.shut_out(on_the_plan),
            )
        };
        if night && let Some(player) = player.filter(|player| there(*player)) {
            waits.for_a_body = in_their_way(player).0;
            let into = barrier.half_size + Vec3::splat(HALF_BROAD_M - LEAN_M);
            waits.in_the_wood = (player - at.translation).abs().cmplt(into).all();
        }
        if evening && !runtime.are_shut(*kind) {
            waits.for_a_body |= others.iter().any(|other| {
                let other = other.translation();
                let (in_the_way, shut_out) = in_their_way(other);
                (in_the_way || shut_out) && there(other)
            });
        }
        if evening && *kind == GateKind::Stone {
            waits.for_a_wagon = mirror.as_deref().is_some_and(|mirror| {
                let mut wagons = mirror
                    .road_carts()
                    .filter(|cart| cart.party_id.as_str() == PARTY)
                    .filter_map(|cart| mirror.actor(&cart.leader_id));
                wagons.any(|leader| {
                    let leader = Vec3::from(leader.position_m).xz();
                    leader.distance(at.translation.xz()) < WAGON_M
                })
            });
        }
        runtime.waits[*kind as usize] = waits;
    }
}
