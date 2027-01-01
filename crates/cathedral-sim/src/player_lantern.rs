//! The player's own lantern (`features/implemented/egen_lykta.md`).
//!
//! The host swings it, blows at its flame and sets it down. What is kept here
//! is where it is, whether it burns, and who has seen it: whoever stands
//! within a hand's reach is told of it on their sheet, and whoever of them has
//! a flame of their own can give the player a light from it ([`give_light`]).
//!
//! Nothing here is on any sheet in a world where the lantern was never taken up.

use serde::{Deserialize, Serialize};

use crate::{
    actions::within_hands_reach,
    clock::{Office, WorldTime},
    error::{ActionError, ActionErrorCode},
    ids::ActorId,
    math::Vec3,
    perception::{cap_first, identify, identify_ids},
    round::ox_room,
    world::World,
};

/// The host lets go of it within arm's length, and this allows for its being a step ahead.
const ARMS_LENGTH_M: f64 = 4.0;
/// A named place this near is where the lantern stands. Farther off it is near it.
const BY_THE_PLACE_M: f64 = 25.0;

/// Everything about the lantern that is the world's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlayerLantern {
    place: LanternPlace,
    lit: bool,
    /// Who gave the last light. Not saved: it is for the host to show as it happens.
    #[serde(skip)]
    gift: Option<(ActorId, u64)>,
    #[serde(skip)]
    gifts: u64,
    /// What the host has done with it, counted, so that it knows an old answer from a new one.
    #[serde(skip)]
    acts: u64,
}

/// Where it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum LanternPlace {
    /// Hanging there unlit, out of the way.
    #[default]
    Belt,
    Hand,
    /// On the ground, since then in game days.
    Standing {
        at: Vec3,
        yaw: f64,
        since: f64,
    },
}

/// What the player does with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LanternAct {
    /// From the belt or from where it stands.
    TakeUp,
    SetDown {
        at: Vec3,
        yaw: f64,
    },
    /// Blown out and hung at the belt.
    PutAway,
    /// Lit at a fire that burns somewhere within reach.
    Kindle,
    /// The wind has put it out, or a run.
    GoOut,
}

impl PlayerLantern {
    pub fn place(&self) -> LanternPlace {
        self.place
    }

    pub fn is_lit(&self) -> bool {
        self.lit
    }

    /// The host has forgotten all it knew, as after a load: it counts its acts
    /// from nothing again, and an old gift is no news.
    pub(crate) fn tell_anew(&mut self) {
        (self.gift, self.gifts, self.acts) = (None, 0, 0);
    }

    fn is_held(&self) -> bool {
        self.place == LanternPlace::Hand
    }
}

/// The player does this with it. What cannot be done is let be, and the host
/// sees that in the next [`LanternView`].
pub fn act(world: &mut World, act: LanternAct) {
    let Some(player) = world.player_id().cloned() else {
        return;
    };
    let here = world.characters[&player].position_m();
    let within = |at: Vec3| f64::hypot(at.x - here.x, at.z - here.z) <= ARMS_LENGTH_M;
    let now = world.current_time.map_or(0.0, |time| time.game_days());
    let time = world.current_time;
    let lantern = &mut world.player_lantern;
    lantern.acts += 1;
    match act {
        LanternAct::TakeUp => match lantern.place {
            LanternPlace::Hand => {}
            LanternPlace::Belt => lantern.place = LanternPlace::Hand,
            LanternPlace::Standing { at, .. } if within(at) => lantern.place = LanternPlace::Hand,
            LanternPlace::Standing { since, .. } => {
                if is_over(since, time) {
                    (lantern.place, lantern.lit) = (LanternPlace::Hand, false);
                }
            }
        },
        LanternAct::SetDown { at, yaw } => {
            if lantern.is_held() && at.is_finite() && yaw.is_finite() && within(at) {
                lantern.place = LanternPlace::Standing {
                    at,
                    yaw,
                    since: now,
                };
            }
        }
        LanternAct::PutAway => {
            if lantern.is_held() {
                (lantern.place, lantern.lit) = (LanternPlace::Belt, false);
            }
        }
        LanternAct::Kindle => lantern.lit |= lantern.is_held(),
        LanternAct::GoOut => lantern.lit = false,
    }
}

/// Nobody has come back for it before the morning. Its wick has burnt down,
/// and somebody has sent it after the player.
fn is_over(since: f64, time: Option<WorldTime>) -> bool {
    let morning = (since - Office::Dayspring.start_fraction()).floor()
        + 1.0
        + Office::Dayspring.start_fraction();
    time.is_some_and(|time| time.game_days() >= morning)
}

/// Whether this one sees the lantern in the player's hand, near enough to put a hand to it.
fn sees(world: &World, actor: &ActorId) -> bool {
    let Some(player) = world.player_id() else {
        return false;
    };
    world.player_lantern.is_held()
        && player != actor
        && within_hands_reach(
            world,
            world.characters[player].position_m(),
            world.characters[actor].position_m(),
        )
}

/// Whether this one has a flame to give of: whoever is about after dark has a
/// lantern of their own, and there is a fire in the room of the Hungry Ox.
fn has_fire(world: &World, actor: &ActorId) -> bool {
    world.current_time.is_some_and(|time| time.is_dark())
        || ox_room::inside(world.characters[actor].position_m())
}

/// Whether they could give the player a light now.
pub(crate) fn may_give_light(world: &World, actor: &ActorId) -> bool {
    !world.player_lantern.lit && sees(world, actor) && has_fire(world, actor)
}

/// The sheet's line for whoever sees it.
pub(crate) fn sheet_line(world: &World, reader: &ActorId) -> Option<String> {
    if !sees(world, reader) {
        return None;
    }
    let who = cap_first(&identify_ids(world, reader, world.player_id()?));
    Some(if world.player_lantern.lit {
        format!("{who} holds up a horn lantern, and it burns.")
    } else if has_fire(world, reader) {
        format!("{who} holds a horn lantern that has gone out. You have a flame to light it from.")
    } else {
        format!("{who} holds a horn lantern that is not lit.")
    })
}

/// `give_light`: their flame to the player's wick.
pub(crate) fn give_light(world: &mut World, actor: &ActorId) -> Result<String, ActionError> {
    let refuse = |code, why: &str| Err(ActionError::new(code, why));
    if !sees(world, actor) {
        return refuse(
            ActionErrorCode::OutOfRange,
            "nobody holds a lantern before you that you can reach",
        );
    }
    if world.player_lantern.lit {
        return refuse(
            ActionErrorCode::InvalidAction,
            "their lantern burns already",
        );
    }
    if !has_fire(world, actor) {
        return refuse(
            ActionErrorCode::InvalidAction,
            "you have no flame about you to give of",
        );
    }
    let player = world.player_id().cloned().expect("they hold the lantern");
    let lantern = &mut world.player_lantern;
    lantern.lit = true;
    lantern.gifts += 1;
    lantern.gift = Some((actor.clone(), lantern.gifts));
    let whom = identify_ids(world, actor, &player);
    world
        .characters
        .get_mut(actor)
        .expect("the actor is here")
        .remember_percept(format!("You gave {whom} a light for their lantern."));
    Ok(format!(
        "{} gives {} a light",
        world.characters[actor].name(),
        world.characters[&player].name()
    ))
}

/// What the host shows. Places are those of the plan, which is flat.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LanternView {
    pub place: LanternPlace,
    pub lit: bool,
    /// "The Bellstand", "near The Bellstand": where it stands, if it does.
    pub by: String,
    pub gift: Option<LightGiven>,
    /// It is the answer to so many acts.
    pub acts: u64,
}

/// Somebody has given the player a light.
#[derive(Debug, Clone, PartialEq)]
pub struct LightGiven {
    pub actor_id: ActorId,
    /// As the player knows them.
    pub who: String,
    /// Counts up, so that the host sees two from one giver as two.
    pub number: u64,
}

pub fn view(world: &World, player: &ActorId) -> LanternView {
    let lantern = &world.player_lantern;
    let by = match lantern.place {
        LanternPlace::Standing { at, .. } => crate::city_map::nearest_public(world, at.x, at.z)
            .map(|(entry, far)| {
                if far <= BY_THE_PLACE_M {
                    entry.name.clone()
                } else {
                    format!("near {}", entry.name)
                }
            }),
        _ => None,
    };
    let gift = lantern.gift.as_ref().and_then(|(giver, number)| {
        let character = world.characters.get(giver)?;
        Some(LightGiven {
            actor_id: giver.clone(),
            who: identify(world.characters.get(player)?, character),
            number: *number,
        })
    });
    LanternView {
        place: lantern.place,
        lit: lantern.lit,
        by: by.unwrap_or_default(),
        gift,
        acts: lantern.acts,
    }
}
