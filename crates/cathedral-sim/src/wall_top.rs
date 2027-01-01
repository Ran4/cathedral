//! Up on the wall of the city (`features/uppe_pa_stadsmuren.md`): who is there, what covers them, and how far a voice goes
//! up and down.
//!
//! The way there is on the rooms layer, as a room upstairs is, and `scripts/wall/wall_nodes.py` writes its nodes. To the
//! simulation the city is flat, and the wall stands fourteen metres over its streets. So this says who is over whom.

use crate::{
    math::Vec3,
    rooms::{LayerNode, Rooms},
    world::World,
};

/// To and from the wall a voice that is not raised goes no farther than this up or down. From the top nobody in the street is
/// heard, and from a stair the lower half is.
pub const VOICE_CARRIES_UP_M: f64 = 8.0;
/// The nodes along the top are higher than this, and those of the stairs are not.
const TOP_M: f64 = 15.1;
/// Whoever is at a node that has a name is this near to it.
const THERE_M: f64 = 3.0;

/// Whether one of the two is on the wall, and so far over the other that only a shout gets there.
pub fn is_over_the_voice(rooms: &Rooms, a: Vec3, b: Vec3) -> bool {
    (a.y - b.y).abs() >= VOICE_CARRIES_UP_M && [a, b].iter().any(|at| node(rooms, *at).is_some())
}

/// The nearest node on the wall, for whoever is up there or on the way up.
fn node(rooms: &Rooms, at: Vec3) -> Option<&LayerNode> {
    let node = &rooms.nodes[rooms.layer_node(at, |_| false)?];
    node.is_on_the_wall().then_some(node)
}

/// Whether somebody is up on top of it, and not on a stair.
pub fn is_up(rooms: &Rooms, at: Vec3) -> bool {
    node(rooms, at).is_some_and(|node| node.at.y > TOP_M)
}

/// Whether it does not rain on them there: in the rooms of the towers, and where the walk has a roof.
pub fn is_under_a_roof(rooms: &Rooms, at: Vec3) -> bool {
    let covers = |node: &LayerNode| ["wall_room", "wall_roof", ROOF].iter().any(|word| node.id.starts_with(word));
    node(rooms, at).is_some_and(covers)
}

/// The place under the roof in the corner.
pub const ROOF: &str = "the roof on the wall";

/// What a place on it is called, if it has a name.
pub fn name_of(rooms: &Rooms, at: Vec3) -> Option<&str> {
    let node = node(rooms, at)?;
    (node.id.starts_with("the ") && node.at.distance(at) < THERE_M).then_some(node.id.as_str())
}

/// The layer that somebody in this world walks on.
pub(crate) fn rooms(world: &World) -> Option<&Rooms> {
    world.nav.as_deref().map(|nav| nav.rooms())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rooms::ROOMS_JSON;

    #[test]
    fn who_is_up_there_is_known_by_their_height() {
        let rooms = Rooms::parse(ROOMS_JSON).unwrap();
        let find = |id: &str| rooms.nodes.iter().find(|node| node.id == id).unwrap().at;
        let [stone, harne, roof] = ["the wall by the Stone Gate", "the wall by the Harne Gate", ROOF].map(find);
        for (at, covered) in [(stone, false), (harne, false), (roof, true)] {
            assert!(is_up(&rooms, at));
            assert_eq!(is_under_a_roof(&rooms, at), covered);
            assert!(name_of(&rooms, at).is_some());
            // Nobody in the street under it is.
            let street = Vec3::new(at.x, crate::WALK_Y, at.z);
            assert!(!is_up(&rooms, street) && !is_under_a_roof(&rooms, street));
            assert!(is_over_the_voice(&rooms, at, street) && is_over_the_voice(&rooms, street, at));
        }
        for id in ["wall_stone_landing", "wall_sleeper_timber"] {
            assert!(!is_up(&rooms, find(id)) && name_of(&rooms, find(id)).is_none(), "{id}");
        }
        // Seven towers have a room, and there is no other roof.
        let covered = rooms.nodes.iter().filter(|node| is_under_a_roof(&rooms, node.at));
        assert!(covered.clone().all(LayerNode::is_on_the_wall));
        println!("WALL_TOP covered={} of {}", covered.count(), rooms.nodes.len());
    }
}
