//! The player's side of the room above the Ox (`features/implemented/eget_rum.md`): what the engine says of it
//! (`cathedral_sim::tenancy`), and P, the one key that it all goes by. What a press does is for the
//! engine to say, in words, and the focus line repeats it.

use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::{Lodging, tenancy::Chance};

use super::{
    SmartActorRuntime,
    hud::SmartActorHudState,
    interaction::{InteractionState, PendingKind, PlayerIntent, PlayerSpatialState},
    keepsakes::Keepsakes,
};
use crate::{
    controller::PlayerController,
    map::MapState,
    sleep::{Sleep, SleepRequest},
};

/// The last `EngineMessage::Lodging`. A new world has none until there is something to say.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub(crate) struct PlayerLodging {
    /// What P does here.
    pub chance: Option<Chance>,
    /// Whether the player stands by the bed, and may lie down in it (`crate::sleep`).
    pub bed: bool,
    /// Whether the room is let, so that no board hangs on its door.
    pub is_let: bool,
    /// Whether it is the player's to live in, and whether they may at least fetch their things.
    pub is_home: bool,
    pub is_fetching: bool,
    /// What stands in chalk on the door, line by line.
    pub chalked: Option<String>,
    /// Whether the licence hangs by the door, and whether clean linen lies on the stool.
    pub is_licensed: bool,
    pub is_washed: bool,
    /// What the journal says of it.
    pub account: Vec<String>,
    /// How many notices there have been, once any message has come. The first after a load brings
    /// an old one along, and that is no news.
    heard: Option<u32>,
}

impl PlayerLodging {
    /// Take in what the engine says, and return what the player is to be told of it.
    pub(super) fn take(&mut self, lodging: Lodging) -> Option<String> {
        let Lodging {
            chance,
            bed,
            is_let,
            is_home,
            is_fetching,
            chalked,
            is_licensed,
            is_washed,
            account,
            notice,
        } = lodging;
        self.chance = chance;
        self.bed = bed;
        self.is_let = is_let;
        (self.is_home, self.is_fetching) = (is_home, is_fetching);
        self.chalked = chalked;
        (self.is_licensed, self.is_washed) = (is_licensed, is_washed);
        self.account = account;
        let (count, line) = notice.unwrap_or_default();
        let before = self.heard.replace(count);
        (before.is_some_and(|before| count > before)).then_some(line)
    }

    /// Nothing is known any more, but what has been told before. A notice of the night is news in
    /// the morning.
    pub(super) fn forget(&mut self) {
        *self = Self {
            heard: self.heard,
            ..default()
        };
    }

    /// The words of P on the focus line, or why it does nothing, and those of H.
    pub(super) fn hint(&self) -> Option<String> {
        let Some(chance) = &self.chance else {
            return self.bed.then(|| "P: lie down".into());
        };
        let key = if chance.act.is_some() { "P: " } else { "" };
        let press = (!chance.line.is_empty()).then(|| format!("{key}{}", chance.line));
        let aside = chance.aside.as_ref().map(|(_, line)| format!("H: {line}"));
        let lines: Vec<String> = [press, aside].into_iter().flatten().collect();
        Some(lines.join(" · "))
    }
}

/// P and H do what the focus line says that they do. Gated as the door keys are.
pub(super) fn collect_lodging_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    runtime: Res<SmartActorRuntime>,
    lodging: Res<PlayerLodging>,
    (keepsakes, map): (Option<Res<Keepsakes>>, Option<Res<MapState>>),
    players: Query<&GlobalTransform, With<PlayerController>>,
    mut spatial: ResMut<PlayerSpatialState>,
    mut state: ResMut<InteractionState>,
    mut hud: ResMut<SmartActorHudState>,
    mut intents: MessageWriter<PlayerIntent>,
) {
    let aside = lodging
        .chance
        .as_ref()
        .and_then(|chance| chance.aside.as_ref())
        .filter(|_| keyboard.just_pressed(KeyCode::KeyH))
        .map(|(act, _)| *act);
    if !(keyboard.just_pressed(KeyCode::KeyP) || aside.is_some())
        || !runtime.interactions_enabled()
        || cursor
            .single()
            .map_or(true, |cursor| cursor.grab_mode == CursorGrabMode::None)
        // Nobody counts out sparks with the map in both hands.
        || map.is_some_and(|map| map.open)
        // It lights the candle that one looks at.
        || aside.is_none() && keepsakes.is_some_and(|keepsakes| keepsakes.burns().is_some())
    {
        return;
    }
    let (Ok(player), Some(chance)) = (players.single(), &lodging.chance) else {
        return;
    };
    let Some(act) = aside.or(chance.act) else {
        if !chance.line.is_empty() {
            hud.toast(chance.line.clone());
        }
        return;
    };
    let position = player.translation();
    let request_id = state.request_id();
    state.insert_pending(
        request_id.clone(),
        PendingKind::Lodging,
        runtime.mirror_revision.unwrap_or(0),
    );
    intents.write(PlayerIntent::Lodging {
        request_id,
        act,
        spatial_seq: spatial.position_for_action(position),
        position,
    });
}

/// Where the player is and what has been asked of the engine, for something asked of it.
#[derive(SystemParam)]
pub(super) struct Asking<'w, 's> {
    players: Query<'w, 's, &'static GlobalTransform, With<PlayerController>>,
    runtime: Res<'w, SmartActorRuntime>,
    spatial: ResMut<'w, PlayerSpatialState>,
    state: ResMut<'w, InteractionState>,
}

/// Go to sleep, or wake. Without an engine there is nobody to ask, and the eyes open again.
pub(super) fn ask_for_sleep(
    mut asks: MessageReader<SleepRequest>,
    mut asking: Asking,
    mut sleep: ResMut<Sleep>,
    mut intents: MessageWriter<PlayerIntent>,
) {
    for ask in asks.read() {
        let SleepRequest::Until(until) = *ask else {
            intents.write(PlayerIntent::Wake);
            continue;
        };
        let (Ok(player), true) = (
            asking.players.single(),
            asking.runtime.interactions_enabled(),
        ) else {
            sleep.refused();
            continue;
        };
        let position = player.translation();
        let request_id = asking.state.request_id();
        asking.state.insert_pending(
            request_id.clone(),
            PendingKind::Sleep,
            asking.runtime.mirror_revision.unwrap_or(0),
        );
        intents.write(PlayerIntent::Sleep {
            request_id,
            until,
            spatial_seq: asking.spatial.position_for_action(position),
            position,
        });
    }
}

#[cfg(test)]
mod tests {
    use cathedral_sim::tenancy::LodgingAct;

    use super::*;

    fn told(count: u32, line: &str) -> Lodging {
        Lodging {
            notice: Some((count, line.into())),
            ..default()
        }
    }

    #[test]
    fn a_notice_is_news_once_and_not_after_a_load() {
        let mut lodging = PlayerLodging::default();
        assert_eq!(lodging.take(Lodging::default()), None);
        assert_eq!(lodging.take(told(1, "rent day")), Some("rent day".into()));
        assert_eq!(lodging.take(told(1, "rent day")), None);
        assert_eq!(lodging.take(told(2, "again")), Some("again".into()));
        // A loaded world starts from nothing, and brings its last one along.
        let mut lodging = PlayerLodging::default();
        assert_eq!(lodging.take(told(2, "again")), None);
        assert_eq!(lodging.take(told(3, "late")), Some("late".into()));
    }

    #[test]
    fn the_line_names_the_key_only_where_it_does_something() {
        let mut lodging = PlayerLodging::default();
        assert_eq!(lodging.hint(), None);
        let things = || Some((LodgingAct::Fetch, "ask for your things".to_string()));
        for (act, line, aside, hint) in [
            (Some(LodgingAct::Ask), "ask", None, "P: ask"),
            (None, "ask", None, "ask"),
            (
                Some(LodgingAct::Pay),
                "pay",
                things(),
                "P: pay · H: ask for your things",
            ),
            (None, "", things(), "H: ask for your things"),
        ] {
            lodging.chance = Some(Chance {
                act,
                line: line.into(),
                aside,
            });
            assert_eq!(lodging.hint().as_deref(), Some(hint));
        }
    }
}
