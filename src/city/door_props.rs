//! What stands beside the doors: barrels, crates, sacks and firewood. The player walks through
//! it, for it is in no `CollisionWorld`, but the people of the city go round it. So the bakes of
//! the streets read where each thing stands in `assets/world/door_props.json`, and tell in the
//! streets which of them leave no room to get by, or take the last place where the people of a house
//! can stand (`scripts/door_props.py`). Those are not put out.
use bevy::math::Vec2;

/// One of them.
pub(super) struct DoorProp {
    /// The middle of it, or of the place where it would stand.
    pub(super) at: Vec2,
    /// The house, which of its things it is, and a plus for the second barrel of two.
    #[cfg(test)]
    name: String,
    /// Its corners in plan. None if it is not drawn.
    #[cfg(test)]
    ring: Option<[Vec2; 4]>,
}

impl DoorProp {
    #[cfg_attr(not(test), allow(unused_variables))]
    pub(super) fn new(name: &str, at: Vec2) -> Self {
        Self {
            at,
            #[cfg(test)]
            name: name.to_owned(),
            #[cfg(test)]
            ring: None,
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
