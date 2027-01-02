//! What the player does of an evening at the Hungry Ox (`crate::evening`), on its way to the engine.

use bevy::prelude::*;

use super::{
    SmartActorRuntime,
    interaction::{InteractionState, PendingKind, PlayerIntent, PlayerSpatialState},
};
use crate::{controller::PlayerController, evening::Press};

/// Every press becomes a command, with where the player is.
pub(super) fn send_the_presses(
    mut presses: MessageReader<Press>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    runtime: Res<SmartActorRuntime>,
    mut spatial: ResMut<PlayerSpatialState>,
    mut state: ResMut<InteractionState>,
    mut intents: MessageWriter<PlayerIntent>,
) {
    for Press(act) in presses.read() {
        let (Ok(player), true) = (players.single(), runtime.interactions_enabled()) else {
            continue;
        };
        let position = player.translation();
        let request_id = state.request_id();
        state.insert_pending(
            request_id.clone(),
            PendingKind::Evening,
            runtime.mirror_revision.unwrap_or(0),
        );
        intents.write(PlayerIntent::Evening {
            request_id,
            act: *act,
            spatial_seq: spatial.position_for_action(position),
            position,
        });
    }
}
