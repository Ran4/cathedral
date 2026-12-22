//! Inventory of spatial values. Deliberately typed: a direction, e.g. the
//! Needle claim, is also a Vec3 but never appears in this traversal.

use super::MigrationError;
use crate::{
    ActorId, Dog, DogId, IntentTarget, PlaceRegistry, Presence, Round, Vec3, World,
    custody::Custody,
};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Stable key of a saved occurrence. Use a semantic owner and ordinal within
/// that owner, never the transient array index that is about to be remapped.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Field {
    pub role: Role,
    pub owner: String,
    pub ordinal: usize,
}

impl Field {
    pub fn new(role: Role, owner: impl ToString, ordinal: usize) -> Self {
        Self {
            role,
            owner: owner.to_string(),
            ordinal,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Role {
    Player,
    Body,
    Dormant,
    Sheet,
    RoadOrigin,
    Cart,
    IntentPlace,
    LastSeen,
    HouseholdDoor,
    Dog,
    DogBase,
    Station,
    Lead,
    Place,
    Pillory,
    WaterSource,
    Tavern,
    Stall,
    Base,
    Home,
    Schedule,
    Evening,
    TravelTarget,
    DeferredDuty,
    WeatherTarget,
    Lamp,
    Gate,
    RoadLeg,
    Worksite,
    Counter,
    Production,
    ShadowHead,
    ShadowOrigin,
    ShadowMark,
    Reservation,
    Index(IndexKind),
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum IndexKind {
    HomeOwner,
    Patch,
    PreferredSpot,
    CurrentSpot,
    TargetSpot,
    DepartingPatch,
    ShelterPatch,
    ShelterSpot,
    Shelter,
    WeatherSlot,
    Lamp,
    Node,
}

/// Private owners call these operations in both passes. A point may only
/// change its Y. Use index for both values and map keys, preserving pair
/// order and rejecting collisions when rebuilding a map. Only rebuild maps
/// during application. Both planning and a marked reread leave slots intact.
pub trait Fields {
    fn applying(&self) -> bool;
    fn point(&mut self, field: Field, at: &mut Vec3) -> Result<(), MigrationError>;
    fn index(&mut self, field: Field, slot: &mut usize) -> Result<(), MigrationError>;
}

/// Visit all private positions/indices, validate their ownership before any
/// reindexing, and identify every road member (including active travellers).
/// Their *sheet* origins are outside the city even while their bodies walk.
pub(crate) type VisitPrivate = fn(
    &mut PlaceRegistry,
    &mut Custody,
    &mut Round,
    &mut dyn Fields,
) -> Result<BTreeSet<ActorId>, MigrationError>;

#[derive(Clone, Copy)]
pub(crate) struct PrivateFields {
    pub(crate) visit: VisitPrivate,
    pub(crate) dog_path: fn(&mut Dog) -> &mut [Vec3],
}

pub(super) trait Visit: Fields {
    fn track(
        &mut self,
        field: Field,
        body: &mut Vec3,
        path: &mut [Vec3],
        exact_local: bool,
    ) -> Result<(), MigrationError>;
}

/// The v8 whole-world check never sees the private drift path. Visit the
/// entire remaining queue by the same rules as the first, partial leg.
pub(super) fn dog<V: Visit>(
    id: &DogId,
    base: &mut Vec3,
    body: &mut Vec3,
    path: &mut [Vec3],
    visitor: &mut V,
) -> Result<(), MigrationError> {
    visitor.point(Field::new(Role::DogBase, id, 0), base)?;
    visitor.track(Field::new(Role::Dog, id, 0), body, path, false)
}

pub(super) fn visit<V: Visit>(
    world: &mut World,
    round: &mut Round,
    player: &ActorId,
    private: PrivateFields,
    visitor: &mut V,
) -> Result<(), MigrationError> {
    use MigrationError::InvalidState;
    if world.player_id() != Some(player) || !world.is_present(player) {
        return Err(InvalidState("missing or inactive player".into()));
    }
    let road = (private.visit)(&mut world.places, &mut world.custody, round, visitor)?;
    if road
        .iter()
        .any(|id| !world.characters.contains_key(id) || id == player)
    {
        return Err(InvalidState("invalid road party".into()));
    }
    for (id, character) in &mut world.characters {
        let state = &mut character.state;
        let dormant = state.presence == Presence::BeyondTheWalls;
        let origin = if dormant || road.contains(id) {
            Role::RoadOrigin
        } else {
            Role::Sheet
        };
        visitor.point(Field::new(origin, id, 0), &mut character.sheet.position_m)?;
        if !state.facing_yaw.is_finite()
            || !character.sheet.facing_yaw.is_finite()
            || (id == player && !(state.facing_yaw as f32).is_finite())
        {
            return Err(InvalidState(format!("invalid facing for {id}")));
        }
        let role = if dormant {
            Role::Dormant
        } else if id == player {
            Role::Player
        } else {
            Role::Body
        };
        let field = Field::new(role, id, 0);
        if let Some(walk) = &mut state.movement {
            if !walk.speed.is_finite()
                || !walk.gait_phase.is_finite()
                || !walk.choke_wait.is_finite()
                || (role != Role::Body && !walk.path.is_empty())
            {
                return Err(InvalidState(format!("invalid movement for {id}")));
            }
            visitor.track(
                field,
                &mut state.position_m,
                &mut walk.path,
                walk.exact_local,
            )?;
        } else {
            visitor.point(field, &mut state.position_m)?;
        }
        if let Some(intent) = &mut state.intent {
            match &mut intent.target {
                IntentTarget::Place { point, .. } => {
                    visitor.point(Field::new(Role::IntentPlace, id, 0), point)?
                }
                IntentTarget::Person { last_seen, .. } => {
                    visitor.point(Field::new(Role::LastSeen, id, 0), last_seen)?
                }
            }
        }
    }

    for animal in &mut world.dogs {
        if !animal.facing_yaw.is_finite()
            || !animal.gait_phase.is_finite()
            || !animal.speed.is_finite()
        {
            return Err(InvalidState(format!("invalid movement for {}", animal.id)));
        }
        let id = animal.id.clone();
        let mut base = animal.base;
        let mut body = animal.position_m;
        dog(
            &id,
            &mut base,
            &mut body,
            (private.dog_path)(animal),
            visitor,
        )?;
        if visitor.applying() {
            animal.base = base;
            animal.position_m = body;
        }
    }

    if visitor.applying() {
        for (owner, point) in Arc::make_mut(&mut world.household_doors) {
            visitor.point(Field::new(Role::HouseholdDoor, owner, 0), point)?;
        }
    } else {
        for (owner, &saved) in world.household_doors.iter() {
            let mut point = saved;
            visitor.point(Field::new(Role::HouseholdDoor, owner, 0), &mut point)?;
        }
    }
    let prisoners: Vec<_> = world.custody.iter().map(|(id, _)| id.clone()).collect();
    for id in prisoners {
        let record = world
            .custody
            .get_mut(&id)
            .ok_or(MigrationError::IncompleteFields)?;
        visitor.point(Field::new(Role::Station, id, 0), &mut record.station.point)?;
    }
    let orders: Vec<_> = world
        .notices
        .live()
        .iter()
        .filter(|notice| notice.order.is_some())
        .map(|notice| notice.id)
        .collect();
    for id in orders {
        let order = world
            .notices
            .get_mut(id)
            .and_then(|notice| notice.order.as_mut())
            .ok_or(MigrationError::IncompleteFields)?;
        for (i, lead) in order.leads.iter_mut().enumerate() {
            visitor.point(Field::new(Role::Lead, id, i), &mut lead.at)?;
        }
    }
    Ok(())
}
