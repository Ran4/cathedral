//! Domain events (`sim.py:133-157`): the structured history an authoritative
//! action produces. Emitted by [`crate::World::emit`], drained by the host
//! every poll. The sim never drops or filters them.

use serde::{Deserialize, Serialize};

use crate::{
    delivery::Delivery,
    ids::{ActorId, ItemId, SpeechEventId},
    math::Vec3,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    Speech,
    WorldEvent,
    Sound,
    /// A deliberate body-language act (`features/npc_bodies.md` §7). Like
    /// speech it is transient — witnesses get a percept and the host gets a
    /// trigger — and never public state.
    Gesture,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DomainEvent {
    /// 1-based; assigned by `World::emit`.
    pub sequence: i64,
    pub event_type: EventType,
    /// `say`, a world-event verb, or the sound's class.
    pub kind: String,
    /// `None` only for world sounds (the town bell).
    pub actor_id: Option<ActorId>,
    pub target_id: Option<ActorId>,
    /// The player's inferred addressee, separate from an explicit `say` target.
    pub conversation: Option<crate::conversation::SpeechSelection>,
    pub item_id: Option<ItemId>,
    /// How many units the item event moved (offer/accept/eat). 1 for every
    /// non-item event and for single-unit item traffic, so the HUD toast can
    /// pluralize ("You accept the 3 sparks").
    pub quantity: u32,
    /// Stripped speech text, or what a hand moved in or out of furniture
    /// ("the deed from the chest") on a `take_thing` or `put_thing`.
    pub text: Option<String>,
    /// The voice a line is said in, for a voice that can make something of it.
    pub how: Option<Delivery>,
    /// Actor position for speech/world events, origin for sounds.
    pub position_m: Option<Vec3>,
    /// Everyone in radius, in distance-then-id order, players included.
    pub recipient_ids: Vec<ActorId>,
    pub sound_id: Option<String>,
    pub audible_distance: Option<f64>,
    /// Who *saw* it, not merely who was in range — a subsequence of
    /// `recipient_ids`. Sounds fill it with those inside the seen radius; the
    /// body-pocket verbs fill it with the watchers at arm's length, and the
    /// engine hands one of them the next turn. Empty everywhere else.
    pub witness_ids: Vec<ActorId>,
}

impl DomainEvent {
    /// `speech-{n}` / `sound-{n}` / `world-{n}` — note that the `world_event`
    /// type gets the `world` prefix, not `world_event`.
    pub fn event_id(&self) -> String {
        let prefix = match self.event_type {
            EventType::Speech => "speech",
            EventType::Sound => "sound",
            EventType::WorldEvent => "world",
            EventType::Gesture => "gesture",
        };
        format!("{prefix}-{}", self.sequence)
    }

    /// The typed id of a speech event. Panics on any other event type.
    pub fn speech_event_id(&self) -> SpeechEventId {
        assert_eq!(
            self.event_type,
            EventType::Speech,
            "speech_event_id on a non-speech event"
        );
        SpeechEventId(self.event_id())
    }

    fn blank(event_type: EventType, kind: impl Into<String>) -> Self {
        Self {
            sequence: 0,
            event_type,
            kind: kind.into(),
            actor_id: None,
            target_id: None,
            conversation: None,
            item_id: None,
            quantity: 1,
            text: None,
            how: None,
            position_m: None,
            recipient_ids: Vec::new(),
            sound_id: None,
            audible_distance: None,
            witness_ids: Vec::new(),
        }
    }

    pub fn speech(
        actor_id: ActorId,
        target_id: Option<ActorId>,
        text: String,
        position_m: Vec3,
        recipient_ids: Vec<ActorId>,
    ) -> Self {
        Self {
            actor_id: Some(actor_id),
            target_id,
            text: Some(text),
            position_m: Some(position_m),
            recipient_ids,
            ..Self::blank(EventType::Speech, "say")
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn world_event(
        kind: impl Into<String>,
        actor_id: ActorId,
        target_id: Option<ActorId>,
        item_id: Option<ItemId>,
        quantity: u32,
        position_m: Vec3,
        recipient_ids: Vec<ActorId>,
    ) -> Self {
        Self {
            actor_id: Some(actor_id),
            target_id,
            item_id,
            quantity,
            position_m: Some(position_m),
            recipient_ids,
            ..Self::blank(EventType::WorldEvent, kind)
        }
    }

    /// A gesture (`features/npc_bodies.md` §7): the `kind` is the gesture verb
    /// string (`"wave"`, `"dance"`, …); `target_id` is `Some` only for a person
    /// target (a place-pointed gesture carries none). `recipient_ids` are the
    /// witnesses within the social radius — the host presents it like speech,
    /// the player included only when they are among them.
    pub fn gesture(
        actor_id: ActorId,
        target_id: Option<ActorId>,
        kind: impl Into<String>,
        position_m: Vec3,
        recipient_ids: Vec<ActorId>,
    ) -> Self {
        Self {
            actor_id: Some(actor_id),
            target_id,
            position_m: Some(position_m),
            recipient_ids,
            ..Self::blank(EventType::Gesture, kind)
        }
    }

    pub fn sound(
        sound_class: impl Into<String>,
        actor_id: Option<ActorId>,
        sound_id: impl Into<String>,
        audible_distance: f64,
        position_m: Vec3,
        recipient_ids: Vec<ActorId>,
        witness_ids: Vec<ActorId>,
    ) -> Self {
        Self {
            actor_id,
            position_m: Some(position_m),
            recipient_ids,
            sound_id: Some(sound_id.into()),
            audible_distance: Some(audible_distance),
            witness_ids,
            ..Self::blank(EventType::Sound, sound_class)
        }
    }
}
